// ===========================================================================
// LAYER 1: Module Core Logic — dp_stats
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_stats.c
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
    pub static dp_ppdu_rate_string: [[cdp_rate_debug; 17]; 6] = unsafe { { let mut __init: [[cdp_rate_debug; 17]; 6] = core::mem::zeroed();
__init[0][0].mcs_type[0] = 72u8;
__init[0][0].mcs_type[1] = 69u8;
__init[0][0].mcs_type[2] = 32u8;
__init[0][0].mcs_type[3] = 77u8;
__init[0][0].mcs_type[4] = 67u8;
__init[0][0].mcs_type[5] = 83u8;
__init[0][0].mcs_type[6] = 32u8;
__init[0][0].mcs_type[7] = 48u8;
__init[0][0].mcs_type[8] = 32u8;
__init[0][0].mcs_type[9] = 40u8;
__init[0][0].mcs_type[10] = 66u8;
__init[0][0].mcs_type[11] = 80u8;
__init[0][0].mcs_type[12] = 83u8;
__init[0][0].mcs_type[13] = 75u8;
__init[0][0].mcs_type[14] = 32u8;
__init[0][0].mcs_type[15] = 49u8;
__init[0][0].mcs_type[16] = 47u8;
__init[0][0].mcs_type[17] = 50u8;
__init[0][0].mcs_type[18] = 41u8;
__init[0][0].mcs_type[19] = 32u8;
__init[0][0].mcs_type[20] = 32u8;
__init[0][0].mcs_type[21] = 32u8;
__init[0][0].mcs_type[22] = 32u8;
__init[0][0].mcs_type[23] = 32u8;
__init[0][0].valid = (((1 as i32)) as u8);
__init[0][1].mcs_type[0] = 72u8;
__init[0][1].mcs_type[1] = 69u8;
__init[0][1].mcs_type[2] = 32u8;
__init[0][1].mcs_type[3] = 77u8;
__init[0][1].mcs_type[4] = 67u8;
__init[0][1].mcs_type[5] = 83u8;
__init[0][1].mcs_type[6] = 32u8;
__init[0][1].mcs_type[7] = 49u8;
__init[0][1].mcs_type[8] = 32u8;
__init[0][1].mcs_type[9] = 40u8;
__init[0][1].mcs_type[10] = 81u8;
__init[0][1].mcs_type[11] = 80u8;
__init[0][1].mcs_type[12] = 83u8;
__init[0][1].mcs_type[13] = 75u8;
__init[0][1].mcs_type[14] = 32u8;
__init[0][1].mcs_type[15] = 49u8;
__init[0][1].mcs_type[16] = 47u8;
__init[0][1].mcs_type[17] = 50u8;
__init[0][1].mcs_type[18] = 41u8;
__init[0][1].mcs_type[19] = 32u8;
__init[0][1].mcs_type[20] = 32u8;
__init[0][1].mcs_type[21] = 32u8;
__init[0][1].mcs_type[22] = 32u8;
__init[0][1].mcs_type[23] = 32u8;
__init[0][1].valid = (((1 as i32)) as u8);
__init[0][2].mcs_type[0] = 72u8;
__init[0][2].mcs_type[1] = 69u8;
__init[0][2].mcs_type[2] = 32u8;
__init[0][2].mcs_type[3] = 77u8;
__init[0][2].mcs_type[4] = 67u8;
__init[0][2].mcs_type[5] = 83u8;
__init[0][2].mcs_type[6] = 32u8;
__init[0][2].mcs_type[7] = 50u8;
__init[0][2].mcs_type[8] = 32u8;
__init[0][2].mcs_type[9] = 40u8;
__init[0][2].mcs_type[10] = 81u8;
__init[0][2].mcs_type[11] = 80u8;
__init[0][2].mcs_type[12] = 83u8;
__init[0][2].mcs_type[13] = 75u8;
__init[0][2].mcs_type[14] = 32u8;
__init[0][2].mcs_type[15] = 51u8;
__init[0][2].mcs_type[16] = 47u8;
__init[0][2].mcs_type[17] = 52u8;
__init[0][2].mcs_type[18] = 41u8;
__init[0][2].mcs_type[19] = 32u8;
__init[0][2].mcs_type[20] = 32u8;
__init[0][2].mcs_type[21] = 32u8;
__init[0][2].mcs_type[22] = 32u8;
__init[0][2].mcs_type[23] = 32u8;
__init[0][2].valid = (((1 as i32)) as u8);
__init[0][3].mcs_type[0] = 72u8;
__init[0][3].mcs_type[1] = 69u8;
__init[0][3].mcs_type[2] = 32u8;
__init[0][3].mcs_type[3] = 77u8;
__init[0][3].mcs_type[4] = 67u8;
__init[0][3].mcs_type[5] = 83u8;
__init[0][3].mcs_type[6] = 32u8;
__init[0][3].mcs_type[7] = 51u8;
__init[0][3].mcs_type[8] = 32u8;
__init[0][3].mcs_type[9] = 40u8;
__init[0][3].mcs_type[10] = 49u8;
__init[0][3].mcs_type[11] = 54u8;
__init[0][3].mcs_type[12] = 45u8;
__init[0][3].mcs_type[13] = 81u8;
__init[0][3].mcs_type[14] = 65u8;
__init[0][3].mcs_type[15] = 77u8;
__init[0][3].mcs_type[16] = 32u8;
__init[0][3].mcs_type[17] = 49u8;
__init[0][3].mcs_type[18] = 47u8;
__init[0][3].mcs_type[19] = 50u8;
__init[0][3].mcs_type[20] = 41u8;
__init[0][3].mcs_type[21] = 32u8;
__init[0][3].mcs_type[22] = 32u8;
__init[0][3].mcs_type[23] = 32u8;
__init[0][3].valid = (((1 as i32)) as u8);
__init[0][4].mcs_type[0] = 72u8;
__init[0][4].mcs_type[1] = 69u8;
__init[0][4].mcs_type[2] = 32u8;
__init[0][4].mcs_type[3] = 77u8;
__init[0][4].mcs_type[4] = 67u8;
__init[0][4].mcs_type[5] = 83u8;
__init[0][4].mcs_type[6] = 32u8;
__init[0][4].mcs_type[7] = 52u8;
__init[0][4].mcs_type[8] = 32u8;
__init[0][4].mcs_type[9] = 40u8;
__init[0][4].mcs_type[10] = 49u8;
__init[0][4].mcs_type[11] = 54u8;
__init[0][4].mcs_type[12] = 45u8;
__init[0][4].mcs_type[13] = 81u8;
__init[0][4].mcs_type[14] = 65u8;
__init[0][4].mcs_type[15] = 77u8;
__init[0][4].mcs_type[16] = 32u8;
__init[0][4].mcs_type[17] = 51u8;
__init[0][4].mcs_type[18] = 47u8;
__init[0][4].mcs_type[19] = 52u8;
__init[0][4].mcs_type[20] = 41u8;
__init[0][4].mcs_type[21] = 32u8;
__init[0][4].mcs_type[22] = 32u8;
__init[0][4].mcs_type[23] = 32u8;
__init[0][4].valid = (((1 as i32)) as u8);
__init[0][5].mcs_type[0] = 72u8;
__init[0][5].mcs_type[1] = 69u8;
__init[0][5].mcs_type[2] = 32u8;
__init[0][5].mcs_type[3] = 77u8;
__init[0][5].mcs_type[4] = 67u8;
__init[0][5].mcs_type[5] = 83u8;
__init[0][5].mcs_type[6] = 32u8;
__init[0][5].mcs_type[7] = 53u8;
__init[0][5].mcs_type[8] = 32u8;
__init[0][5].mcs_type[9] = 40u8;
__init[0][5].mcs_type[10] = 54u8;
__init[0][5].mcs_type[11] = 52u8;
__init[0][5].mcs_type[12] = 45u8;
__init[0][5].mcs_type[13] = 81u8;
__init[0][5].mcs_type[14] = 65u8;
__init[0][5].mcs_type[15] = 77u8;
__init[0][5].mcs_type[16] = 32u8;
__init[0][5].mcs_type[17] = 50u8;
__init[0][5].mcs_type[18] = 47u8;
__init[0][5].mcs_type[19] = 51u8;
__init[0][5].mcs_type[20] = 41u8;
__init[0][5].mcs_type[21] = 32u8;
__init[0][5].mcs_type[22] = 32u8;
__init[0][5].mcs_type[23] = 32u8;
__init[0][5].valid = (((1 as i32)) as u8);
__init[0][6].mcs_type[0] = 72u8;
__init[0][6].mcs_type[1] = 69u8;
__init[0][6].mcs_type[2] = 32u8;
__init[0][6].mcs_type[3] = 77u8;
__init[0][6].mcs_type[4] = 67u8;
__init[0][6].mcs_type[5] = 83u8;
__init[0][6].mcs_type[6] = 32u8;
__init[0][6].mcs_type[7] = 54u8;
__init[0][6].mcs_type[8] = 32u8;
__init[0][6].mcs_type[9] = 40u8;
__init[0][6].mcs_type[10] = 54u8;
__init[0][6].mcs_type[11] = 52u8;
__init[0][6].mcs_type[12] = 45u8;
__init[0][6].mcs_type[13] = 81u8;
__init[0][6].mcs_type[14] = 65u8;
__init[0][6].mcs_type[15] = 77u8;
__init[0][6].mcs_type[16] = 32u8;
__init[0][6].mcs_type[17] = 51u8;
__init[0][6].mcs_type[18] = 47u8;
__init[0][6].mcs_type[19] = 52u8;
__init[0][6].mcs_type[20] = 41u8;
__init[0][6].mcs_type[21] = 32u8;
__init[0][6].mcs_type[22] = 32u8;
__init[0][6].mcs_type[23] = 32u8;
__init[0][6].valid = (((1 as i32)) as u8);
__init[0][7].mcs_type[0] = 72u8;
__init[0][7].mcs_type[1] = 69u8;
__init[0][7].mcs_type[2] = 32u8;
__init[0][7].mcs_type[3] = 77u8;
__init[0][7].mcs_type[4] = 67u8;
__init[0][7].mcs_type[5] = 83u8;
__init[0][7].mcs_type[6] = 32u8;
__init[0][7].mcs_type[7] = 55u8;
__init[0][7].mcs_type[8] = 32u8;
__init[0][7].mcs_type[9] = 40u8;
__init[0][7].mcs_type[10] = 54u8;
__init[0][7].mcs_type[11] = 52u8;
__init[0][7].mcs_type[12] = 45u8;
__init[0][7].mcs_type[13] = 81u8;
__init[0][7].mcs_type[14] = 65u8;
__init[0][7].mcs_type[15] = 77u8;
__init[0][7].mcs_type[16] = 32u8;
__init[0][7].mcs_type[17] = 53u8;
__init[0][7].mcs_type[18] = 47u8;
__init[0][7].mcs_type[19] = 54u8;
__init[0][7].mcs_type[20] = 41u8;
__init[0][7].mcs_type[21] = 32u8;
__init[0][7].mcs_type[22] = 32u8;
__init[0][7].mcs_type[23] = 32u8;
__init[0][7].valid = (((1 as i32)) as u8);
__init[0][8].mcs_type[0] = 72u8;
__init[0][8].mcs_type[1] = 69u8;
__init[0][8].mcs_type[2] = 32u8;
__init[0][8].mcs_type[3] = 77u8;
__init[0][8].mcs_type[4] = 67u8;
__init[0][8].mcs_type[5] = 83u8;
__init[0][8].mcs_type[6] = 32u8;
__init[0][8].mcs_type[7] = 56u8;
__init[0][8].mcs_type[8] = 32u8;
__init[0][8].mcs_type[9] = 40u8;
__init[0][8].mcs_type[10] = 50u8;
__init[0][8].mcs_type[11] = 53u8;
__init[0][8].mcs_type[12] = 54u8;
__init[0][8].mcs_type[13] = 45u8;
__init[0][8].mcs_type[14] = 81u8;
__init[0][8].mcs_type[15] = 65u8;
__init[0][8].mcs_type[16] = 77u8;
__init[0][8].mcs_type[17] = 32u8;
__init[0][8].mcs_type[18] = 51u8;
__init[0][8].mcs_type[19] = 47u8;
__init[0][8].mcs_type[20] = 52u8;
__init[0][8].mcs_type[21] = 41u8;
__init[0][8].mcs_type[22] = 32u8;
__init[0][8].mcs_type[23] = 32u8;
__init[0][8].valid = (((1 as i32)) as u8);
__init[0][9].mcs_type[0] = 72u8;
__init[0][9].mcs_type[1] = 69u8;
__init[0][9].mcs_type[2] = 32u8;
__init[0][9].mcs_type[3] = 77u8;
__init[0][9].mcs_type[4] = 67u8;
__init[0][9].mcs_type[5] = 83u8;
__init[0][9].mcs_type[6] = 32u8;
__init[0][9].mcs_type[7] = 57u8;
__init[0][9].mcs_type[8] = 32u8;
__init[0][9].mcs_type[9] = 40u8;
__init[0][9].mcs_type[10] = 50u8;
__init[0][9].mcs_type[11] = 53u8;
__init[0][9].mcs_type[12] = 54u8;
__init[0][9].mcs_type[13] = 45u8;
__init[0][9].mcs_type[14] = 81u8;
__init[0][9].mcs_type[15] = 65u8;
__init[0][9].mcs_type[16] = 77u8;
__init[0][9].mcs_type[17] = 32u8;
__init[0][9].mcs_type[18] = 53u8;
__init[0][9].mcs_type[19] = 47u8;
__init[0][9].mcs_type[20] = 54u8;
__init[0][9].mcs_type[21] = 41u8;
__init[0][9].mcs_type[22] = 32u8;
__init[0][9].mcs_type[23] = 32u8;
__init[0][9].valid = (((1 as i32)) as u8);
__init[0][10].mcs_type[0] = 72u8;
__init[0][10].mcs_type[1] = 69u8;
__init[0][10].mcs_type[2] = 32u8;
__init[0][10].mcs_type[3] = 77u8;
__init[0][10].mcs_type[4] = 67u8;
__init[0][10].mcs_type[5] = 83u8;
__init[0][10].mcs_type[6] = 32u8;
__init[0][10].mcs_type[7] = 49u8;
__init[0][10].mcs_type[8] = 48u8;
__init[0][10].mcs_type[9] = 32u8;
__init[0][10].mcs_type[10] = 40u8;
__init[0][10].mcs_type[11] = 49u8;
__init[0][10].mcs_type[12] = 48u8;
__init[0][10].mcs_type[13] = 50u8;
__init[0][10].mcs_type[14] = 52u8;
__init[0][10].mcs_type[15] = 45u8;
__init[0][10].mcs_type[16] = 81u8;
__init[0][10].mcs_type[17] = 65u8;
__init[0][10].mcs_type[18] = 77u8;
__init[0][10].mcs_type[19] = 32u8;
__init[0][10].mcs_type[20] = 51u8;
__init[0][10].mcs_type[21] = 47u8;
__init[0][10].mcs_type[22] = 52u8;
__init[0][10].mcs_type[23] = 41u8;
__init[0][10].valid = (((1 as i32)) as u8);
__init[0][11].mcs_type[0] = 72u8;
__init[0][11].mcs_type[1] = 69u8;
__init[0][11].mcs_type[2] = 32u8;
__init[0][11].mcs_type[3] = 77u8;
__init[0][11].mcs_type[4] = 67u8;
__init[0][11].mcs_type[5] = 83u8;
__init[0][11].mcs_type[6] = 32u8;
__init[0][11].mcs_type[7] = 49u8;
__init[0][11].mcs_type[8] = 49u8;
__init[0][11].mcs_type[9] = 32u8;
__init[0][11].mcs_type[10] = 40u8;
__init[0][11].mcs_type[11] = 49u8;
__init[0][11].mcs_type[12] = 48u8;
__init[0][11].mcs_type[13] = 50u8;
__init[0][11].mcs_type[14] = 52u8;
__init[0][11].mcs_type[15] = 45u8;
__init[0][11].mcs_type[16] = 81u8;
__init[0][11].mcs_type[17] = 65u8;
__init[0][11].mcs_type[18] = 77u8;
__init[0][11].mcs_type[19] = 32u8;
__init[0][11].mcs_type[20] = 53u8;
__init[0][11].mcs_type[21] = 47u8;
__init[0][11].mcs_type[22] = 54u8;
__init[0][11].mcs_type[23] = 41u8;
__init[0][11].valid = (((1 as i32)) as u8);
__init[0][12].mcs_type[0] = 72u8;
__init[0][12].mcs_type[1] = 69u8;
__init[0][12].mcs_type[2] = 32u8;
__init[0][12].mcs_type[3] = 77u8;
__init[0][12].mcs_type[4] = 67u8;
__init[0][12].mcs_type[5] = 83u8;
__init[0][12].mcs_type[6] = 32u8;
__init[0][12].mcs_type[7] = 49u8;
__init[0][12].mcs_type[8] = 50u8;
__init[0][12].mcs_type[9] = 32u8;
__init[0][12].mcs_type[10] = 40u8;
__init[0][12].mcs_type[11] = 52u8;
__init[0][12].mcs_type[12] = 48u8;
__init[0][12].mcs_type[13] = 57u8;
__init[0][12].mcs_type[14] = 54u8;
__init[0][12].mcs_type[15] = 45u8;
__init[0][12].mcs_type[16] = 81u8;
__init[0][12].mcs_type[17] = 65u8;
__init[0][12].mcs_type[18] = 77u8;
__init[0][12].mcs_type[19] = 32u8;
__init[0][12].mcs_type[20] = 51u8;
__init[0][12].mcs_type[21] = 47u8;
__init[0][12].mcs_type[22] = 52u8;
__init[0][12].mcs_type[23] = 41u8;
__init[0][12].valid = (((1 as i32)) as u8);
__init[0][13].mcs_type[0] = 72u8;
__init[0][13].mcs_type[1] = 69u8;
__init[0][13].mcs_type[2] = 32u8;
__init[0][13].mcs_type[3] = 77u8;
__init[0][13].mcs_type[4] = 67u8;
__init[0][13].mcs_type[5] = 83u8;
__init[0][13].mcs_type[6] = 32u8;
__init[0][13].mcs_type[7] = 49u8;
__init[0][13].mcs_type[8] = 51u8;
__init[0][13].mcs_type[9] = 32u8;
__init[0][13].mcs_type[10] = 40u8;
__init[0][13].mcs_type[11] = 52u8;
__init[0][13].mcs_type[12] = 48u8;
__init[0][13].mcs_type[13] = 57u8;
__init[0][13].mcs_type[14] = 54u8;
__init[0][13].mcs_type[15] = 45u8;
__init[0][13].mcs_type[16] = 81u8;
__init[0][13].mcs_type[17] = 65u8;
__init[0][13].mcs_type[18] = 77u8;
__init[0][13].mcs_type[19] = 32u8;
__init[0][13].mcs_type[20] = 53u8;
__init[0][13].mcs_type[21] = 47u8;
__init[0][13].mcs_type[22] = 54u8;
__init[0][13].mcs_type[23] = 41u8;
__init[0][13].valid = (((1 as i32)) as u8);
__init[0][14].mcs_type[0] = 73u8;
__init[0][14].mcs_type[1] = 78u8;
__init[0][14].mcs_type[2] = 86u8;
__init[0][14].mcs_type[3] = 65u8;
__init[0][14].mcs_type[4] = 76u8;
__init[0][14].mcs_type[5] = 73u8;
__init[0][14].mcs_type[6] = 68u8;
__init[0][14].mcs_type[7] = 32u8;
__init[0][14].valid = (0 as u8);
__init[0][15].mcs_type[0] = 73u8;
__init[0][15].mcs_type[1] = 78u8;
__init[0][15].mcs_type[2] = 86u8;
__init[0][15].mcs_type[3] = 65u8;
__init[0][15].mcs_type[4] = 76u8;
__init[0][15].mcs_type[5] = 73u8;
__init[0][15].mcs_type[6] = 68u8;
__init[0][15].mcs_type[7] = 32u8;
__init[0][15].valid = (0 as u8);
__init[0][16].mcs_type[0] = 73u8;
__init[0][16].mcs_type[1] = 78u8;
__init[0][16].mcs_type[2] = 86u8;
__init[0][16].mcs_type[3] = 65u8;
__init[0][16].mcs_type[4] = 76u8;
__init[0][16].mcs_type[5] = 73u8;
__init[0][16].mcs_type[6] = 68u8;
__init[0][16].mcs_type[7] = 32u8;
__init[0][16].valid = (0 as u8);
__init[1][0].mcs_type[0] = 69u8;
__init[1][0].mcs_type[1] = 72u8;
__init[1][0].mcs_type[2] = 84u8;
__init[1][0].mcs_type[3] = 32u8;
__init[1][0].mcs_type[4] = 77u8;
__init[1][0].mcs_type[5] = 67u8;
__init[1][0].mcs_type[6] = 83u8;
__init[1][0].mcs_type[7] = 32u8;
__init[1][0].mcs_type[8] = 48u8;
__init[1][0].mcs_type[9] = 32u8;
__init[1][0].mcs_type[10] = 40u8;
__init[1][0].mcs_type[11] = 66u8;
__init[1][0].mcs_type[12] = 80u8;
__init[1][0].mcs_type[13] = 83u8;
__init[1][0].mcs_type[14] = 75u8;
__init[1][0].mcs_type[15] = 32u8;
__init[1][0].mcs_type[16] = 49u8;
__init[1][0].mcs_type[17] = 47u8;
__init[1][0].mcs_type[18] = 50u8;
__init[1][0].mcs_type[19] = 41u8;
__init[1][0].mcs_type[20] = 32u8;
__init[1][0].mcs_type[21] = 32u8;
__init[1][0].mcs_type[22] = 32u8;
__init[1][0].mcs_type[23] = 32u8;
__init[1][0].mcs_type[24] = 32u8;
__init[1][0].valid = (((1 as i32)) as u8);
__init[1][1].mcs_type[0] = 69u8;
__init[1][1].mcs_type[1] = 72u8;
__init[1][1].mcs_type[2] = 84u8;
__init[1][1].mcs_type[3] = 32u8;
__init[1][1].mcs_type[4] = 77u8;
__init[1][1].mcs_type[5] = 67u8;
__init[1][1].mcs_type[6] = 83u8;
__init[1][1].mcs_type[7] = 32u8;
__init[1][1].mcs_type[8] = 49u8;
__init[1][1].mcs_type[9] = 32u8;
__init[1][1].mcs_type[10] = 40u8;
__init[1][1].mcs_type[11] = 81u8;
__init[1][1].mcs_type[12] = 80u8;
__init[1][1].mcs_type[13] = 83u8;
__init[1][1].mcs_type[14] = 75u8;
__init[1][1].mcs_type[15] = 32u8;
__init[1][1].mcs_type[16] = 49u8;
__init[1][1].mcs_type[17] = 47u8;
__init[1][1].mcs_type[18] = 50u8;
__init[1][1].mcs_type[19] = 41u8;
__init[1][1].mcs_type[20] = 32u8;
__init[1][1].mcs_type[21] = 32u8;
__init[1][1].mcs_type[22] = 32u8;
__init[1][1].mcs_type[23] = 32u8;
__init[1][1].mcs_type[24] = 32u8;
__init[1][1].valid = (((1 as i32)) as u8);
__init[1][2].mcs_type[0] = 69u8;
__init[1][2].mcs_type[1] = 72u8;
__init[1][2].mcs_type[2] = 84u8;
__init[1][2].mcs_type[3] = 32u8;
__init[1][2].mcs_type[4] = 77u8;
__init[1][2].mcs_type[5] = 67u8;
__init[1][2].mcs_type[6] = 83u8;
__init[1][2].mcs_type[7] = 32u8;
__init[1][2].mcs_type[8] = 50u8;
__init[1][2].mcs_type[9] = 32u8;
__init[1][2].mcs_type[10] = 40u8;
__init[1][2].mcs_type[11] = 81u8;
__init[1][2].mcs_type[12] = 80u8;
__init[1][2].mcs_type[13] = 83u8;
__init[1][2].mcs_type[14] = 75u8;
__init[1][2].mcs_type[15] = 32u8;
__init[1][2].mcs_type[16] = 51u8;
__init[1][2].mcs_type[17] = 47u8;
__init[1][2].mcs_type[18] = 52u8;
__init[1][2].mcs_type[19] = 41u8;
__init[1][2].mcs_type[20] = 32u8;
__init[1][2].mcs_type[21] = 32u8;
__init[1][2].mcs_type[22] = 32u8;
__init[1][2].mcs_type[23] = 32u8;
__init[1][2].mcs_type[24] = 32u8;
__init[1][2].valid = (((1 as i32)) as u8);
__init[1][3].mcs_type[0] = 69u8;
__init[1][3].mcs_type[1] = 72u8;
__init[1][3].mcs_type[2] = 84u8;
__init[1][3].mcs_type[3] = 32u8;
__init[1][3].mcs_type[4] = 77u8;
__init[1][3].mcs_type[5] = 67u8;
__init[1][3].mcs_type[6] = 83u8;
__init[1][3].mcs_type[7] = 32u8;
__init[1][3].mcs_type[8] = 51u8;
__init[1][3].mcs_type[9] = 32u8;
__init[1][3].mcs_type[10] = 40u8;
__init[1][3].mcs_type[11] = 49u8;
__init[1][3].mcs_type[12] = 54u8;
__init[1][3].mcs_type[13] = 45u8;
__init[1][3].mcs_type[14] = 81u8;
__init[1][3].mcs_type[15] = 65u8;
__init[1][3].mcs_type[16] = 77u8;
__init[1][3].mcs_type[17] = 32u8;
__init[1][3].mcs_type[18] = 49u8;
__init[1][3].mcs_type[19] = 47u8;
__init[1][3].mcs_type[20] = 50u8;
__init[1][3].mcs_type[21] = 41u8;
__init[1][3].mcs_type[22] = 32u8;
__init[1][3].mcs_type[23] = 32u8;
__init[1][3].mcs_type[24] = 32u8;
__init[1][3].valid = (((1 as i32)) as u8);
__init[1][4].mcs_type[0] = 69u8;
__init[1][4].mcs_type[1] = 72u8;
__init[1][4].mcs_type[2] = 84u8;
__init[1][4].mcs_type[3] = 32u8;
__init[1][4].mcs_type[4] = 77u8;
__init[1][4].mcs_type[5] = 67u8;
__init[1][4].mcs_type[6] = 83u8;
__init[1][4].mcs_type[7] = 32u8;
__init[1][4].mcs_type[8] = 52u8;
__init[1][4].mcs_type[9] = 32u8;
__init[1][4].mcs_type[10] = 40u8;
__init[1][4].mcs_type[11] = 49u8;
__init[1][4].mcs_type[12] = 54u8;
__init[1][4].mcs_type[13] = 45u8;
__init[1][4].mcs_type[14] = 81u8;
__init[1][4].mcs_type[15] = 65u8;
__init[1][4].mcs_type[16] = 77u8;
__init[1][4].mcs_type[17] = 32u8;
__init[1][4].mcs_type[18] = 51u8;
__init[1][4].mcs_type[19] = 47u8;
__init[1][4].mcs_type[20] = 52u8;
__init[1][4].mcs_type[21] = 41u8;
__init[1][4].mcs_type[22] = 32u8;
__init[1][4].mcs_type[23] = 32u8;
__init[1][4].mcs_type[24] = 32u8;
__init[1][4].valid = (((1 as i32)) as u8);
__init[1][5].mcs_type[0] = 69u8;
__init[1][5].mcs_type[1] = 72u8;
__init[1][5].mcs_type[2] = 84u8;
__init[1][5].mcs_type[3] = 32u8;
__init[1][5].mcs_type[4] = 77u8;
__init[1][5].mcs_type[5] = 67u8;
__init[1][5].mcs_type[6] = 83u8;
__init[1][5].mcs_type[7] = 32u8;
__init[1][5].mcs_type[8] = 53u8;
__init[1][5].mcs_type[9] = 32u8;
__init[1][5].mcs_type[10] = 40u8;
__init[1][5].mcs_type[11] = 54u8;
__init[1][5].mcs_type[12] = 52u8;
__init[1][5].mcs_type[13] = 45u8;
__init[1][5].mcs_type[14] = 81u8;
__init[1][5].mcs_type[15] = 65u8;
__init[1][5].mcs_type[16] = 77u8;
__init[1][5].mcs_type[17] = 32u8;
__init[1][5].mcs_type[18] = 50u8;
__init[1][5].mcs_type[19] = 47u8;
__init[1][5].mcs_type[20] = 51u8;
__init[1][5].mcs_type[21] = 41u8;
__init[1][5].mcs_type[22] = 32u8;
__init[1][5].mcs_type[23] = 32u8;
__init[1][5].mcs_type[24] = 32u8;
__init[1][5].valid = (((1 as i32)) as u8);
__init[1][6].mcs_type[0] = 69u8;
__init[1][6].mcs_type[1] = 72u8;
__init[1][6].mcs_type[2] = 84u8;
__init[1][6].mcs_type[3] = 32u8;
__init[1][6].mcs_type[4] = 77u8;
__init[1][6].mcs_type[5] = 67u8;
__init[1][6].mcs_type[6] = 83u8;
__init[1][6].mcs_type[7] = 32u8;
__init[1][6].mcs_type[8] = 54u8;
__init[1][6].mcs_type[9] = 32u8;
__init[1][6].mcs_type[10] = 40u8;
__init[1][6].mcs_type[11] = 54u8;
__init[1][6].mcs_type[12] = 52u8;
__init[1][6].mcs_type[13] = 45u8;
__init[1][6].mcs_type[14] = 81u8;
__init[1][6].mcs_type[15] = 65u8;
__init[1][6].mcs_type[16] = 77u8;
__init[1][6].mcs_type[17] = 32u8;
__init[1][6].mcs_type[18] = 51u8;
__init[1][6].mcs_type[19] = 47u8;
__init[1][6].mcs_type[20] = 52u8;
__init[1][6].mcs_type[21] = 41u8;
__init[1][6].mcs_type[22] = 32u8;
__init[1][6].mcs_type[23] = 32u8;
__init[1][6].mcs_type[24] = 32u8;
__init[1][6].valid = (((1 as i32)) as u8);
__init[1][7].mcs_type[0] = 69u8;
__init[1][7].mcs_type[1] = 72u8;
__init[1][7].mcs_type[2] = 84u8;
__init[1][7].mcs_type[3] = 32u8;
__init[1][7].mcs_type[4] = 77u8;
__init[1][7].mcs_type[5] = 67u8;
__init[1][7].mcs_type[6] = 83u8;
__init[1][7].mcs_type[7] = 32u8;
__init[1][7].mcs_type[8] = 55u8;
__init[1][7].mcs_type[9] = 32u8;
__init[1][7].mcs_type[10] = 40u8;
__init[1][7].mcs_type[11] = 54u8;
__init[1][7].mcs_type[12] = 52u8;
__init[1][7].mcs_type[13] = 45u8;
__init[1][7].mcs_type[14] = 81u8;
__init[1][7].mcs_type[15] = 65u8;
__init[1][7].mcs_type[16] = 77u8;
__init[1][7].mcs_type[17] = 32u8;
__init[1][7].mcs_type[18] = 53u8;
__init[1][7].mcs_type[19] = 47u8;
__init[1][7].mcs_type[20] = 54u8;
__init[1][7].mcs_type[21] = 41u8;
__init[1][7].mcs_type[22] = 32u8;
__init[1][7].mcs_type[23] = 32u8;
__init[1][7].mcs_type[24] = 32u8;
__init[1][7].valid = (((1 as i32)) as u8);
__init[1][8].mcs_type[0] = 69u8;
__init[1][8].mcs_type[1] = 72u8;
__init[1][8].mcs_type[2] = 84u8;
__init[1][8].mcs_type[3] = 32u8;
__init[1][8].mcs_type[4] = 77u8;
__init[1][8].mcs_type[5] = 67u8;
__init[1][8].mcs_type[6] = 83u8;
__init[1][8].mcs_type[7] = 32u8;
__init[1][8].mcs_type[8] = 56u8;
__init[1][8].mcs_type[9] = 32u8;
__init[1][8].mcs_type[10] = 40u8;
__init[1][8].mcs_type[11] = 50u8;
__init[1][8].mcs_type[12] = 53u8;
__init[1][8].mcs_type[13] = 54u8;
__init[1][8].mcs_type[14] = 45u8;
__init[1][8].mcs_type[15] = 81u8;
__init[1][8].mcs_type[16] = 65u8;
__init[1][8].mcs_type[17] = 77u8;
__init[1][8].mcs_type[18] = 32u8;
__init[1][8].mcs_type[19] = 51u8;
__init[1][8].mcs_type[20] = 47u8;
__init[1][8].mcs_type[21] = 52u8;
__init[1][8].mcs_type[22] = 41u8;
__init[1][8].mcs_type[23] = 32u8;
__init[1][8].mcs_type[24] = 32u8;
__init[1][8].valid = (((1 as i32)) as u8);
__init[1][9].mcs_type[0] = 69u8;
__init[1][9].mcs_type[1] = 72u8;
__init[1][9].mcs_type[2] = 84u8;
__init[1][9].mcs_type[3] = 32u8;
__init[1][9].mcs_type[4] = 77u8;
__init[1][9].mcs_type[5] = 67u8;
__init[1][9].mcs_type[6] = 83u8;
__init[1][9].mcs_type[7] = 32u8;
__init[1][9].mcs_type[8] = 57u8;
__init[1][9].mcs_type[9] = 32u8;
__init[1][9].mcs_type[10] = 40u8;
__init[1][9].mcs_type[11] = 50u8;
__init[1][9].mcs_type[12] = 53u8;
__init[1][9].mcs_type[13] = 54u8;
__init[1][9].mcs_type[14] = 45u8;
__init[1][9].mcs_type[15] = 81u8;
__init[1][9].mcs_type[16] = 65u8;
__init[1][9].mcs_type[17] = 77u8;
__init[1][9].mcs_type[18] = 32u8;
__init[1][9].mcs_type[19] = 53u8;
__init[1][9].mcs_type[20] = 47u8;
__init[1][9].mcs_type[21] = 54u8;
__init[1][9].mcs_type[22] = 41u8;
__init[1][9].mcs_type[23] = 32u8;
__init[1][9].mcs_type[24] = 32u8;
__init[1][9].valid = (((1 as i32)) as u8);
__init[1][10].mcs_type[0] = 69u8;
__init[1][10].mcs_type[1] = 72u8;
__init[1][10].mcs_type[2] = 84u8;
__init[1][10].mcs_type[3] = 32u8;
__init[1][10].mcs_type[4] = 77u8;
__init[1][10].mcs_type[5] = 67u8;
__init[1][10].mcs_type[6] = 83u8;
__init[1][10].mcs_type[7] = 32u8;
__init[1][10].mcs_type[8] = 49u8;
__init[1][10].mcs_type[9] = 48u8;
__init[1][10].mcs_type[10] = 32u8;
__init[1][10].mcs_type[11] = 40u8;
__init[1][10].mcs_type[12] = 49u8;
__init[1][10].mcs_type[13] = 48u8;
__init[1][10].mcs_type[14] = 50u8;
__init[1][10].mcs_type[15] = 52u8;
__init[1][10].mcs_type[16] = 45u8;
__init[1][10].mcs_type[17] = 81u8;
__init[1][10].mcs_type[18] = 65u8;
__init[1][10].mcs_type[19] = 77u8;
__init[1][10].mcs_type[20] = 32u8;
__init[1][10].mcs_type[21] = 51u8;
__init[1][10].mcs_type[22] = 47u8;
__init[1][10].mcs_type[23] = 52u8;
__init[1][10].mcs_type[24] = 41u8;
__init[1][10].valid = (((1 as i32)) as u8);
__init[1][11].mcs_type[0] = 69u8;
__init[1][11].mcs_type[1] = 72u8;
__init[1][11].mcs_type[2] = 84u8;
__init[1][11].mcs_type[3] = 32u8;
__init[1][11].mcs_type[4] = 77u8;
__init[1][11].mcs_type[5] = 67u8;
__init[1][11].mcs_type[6] = 83u8;
__init[1][11].mcs_type[7] = 32u8;
__init[1][11].mcs_type[8] = 49u8;
__init[1][11].mcs_type[9] = 49u8;
__init[1][11].mcs_type[10] = 32u8;
__init[1][11].mcs_type[11] = 40u8;
__init[1][11].mcs_type[12] = 49u8;
__init[1][11].mcs_type[13] = 48u8;
__init[1][11].mcs_type[14] = 50u8;
__init[1][11].mcs_type[15] = 52u8;
__init[1][11].mcs_type[16] = 45u8;
__init[1][11].mcs_type[17] = 81u8;
__init[1][11].mcs_type[18] = 65u8;
__init[1][11].mcs_type[19] = 77u8;
__init[1][11].mcs_type[20] = 32u8;
__init[1][11].mcs_type[21] = 53u8;
__init[1][11].mcs_type[22] = 47u8;
__init[1][11].mcs_type[23] = 54u8;
__init[1][11].mcs_type[24] = 41u8;
__init[1][11].valid = (((1 as i32)) as u8);
__init[1][12].mcs_type[0] = 69u8;
__init[1][12].mcs_type[1] = 72u8;
__init[1][12].mcs_type[2] = 84u8;
__init[1][12].mcs_type[3] = 32u8;
__init[1][12].mcs_type[4] = 77u8;
__init[1][12].mcs_type[5] = 67u8;
__init[1][12].mcs_type[6] = 83u8;
__init[1][12].mcs_type[7] = 32u8;
__init[1][12].mcs_type[8] = 49u8;
__init[1][12].mcs_type[9] = 50u8;
__init[1][12].mcs_type[10] = 32u8;
__init[1][12].mcs_type[11] = 40u8;
__init[1][12].mcs_type[12] = 52u8;
__init[1][12].mcs_type[13] = 48u8;
__init[1][12].mcs_type[14] = 57u8;
__init[1][12].mcs_type[15] = 54u8;
__init[1][12].mcs_type[16] = 45u8;
__init[1][12].mcs_type[17] = 81u8;
__init[1][12].mcs_type[18] = 65u8;
__init[1][12].mcs_type[19] = 77u8;
__init[1][12].mcs_type[20] = 32u8;
__init[1][12].mcs_type[21] = 51u8;
__init[1][12].mcs_type[22] = 47u8;
__init[1][12].mcs_type[23] = 52u8;
__init[1][12].mcs_type[24] = 41u8;
__init[1][12].valid = (((1 as i32)) as u8);
__init[1][13].mcs_type[0] = 69u8;
__init[1][13].mcs_type[1] = 72u8;
__init[1][13].mcs_type[2] = 84u8;
__init[1][13].mcs_type[3] = 32u8;
__init[1][13].mcs_type[4] = 77u8;
__init[1][13].mcs_type[5] = 67u8;
__init[1][13].mcs_type[6] = 83u8;
__init[1][13].mcs_type[7] = 32u8;
__init[1][13].mcs_type[8] = 49u8;
__init[1][13].mcs_type[9] = 51u8;
__init[1][13].mcs_type[10] = 32u8;
__init[1][13].mcs_type[11] = 40u8;
__init[1][13].mcs_type[12] = 52u8;
__init[1][13].mcs_type[13] = 48u8;
__init[1][13].mcs_type[14] = 57u8;
__init[1][13].mcs_type[15] = 54u8;
__init[1][13].mcs_type[16] = 45u8;
__init[1][13].mcs_type[17] = 81u8;
__init[1][13].mcs_type[18] = 65u8;
__init[1][13].mcs_type[19] = 77u8;
__init[1][13].mcs_type[20] = 32u8;
__init[1][13].mcs_type[21] = 53u8;
__init[1][13].mcs_type[22] = 47u8;
__init[1][13].mcs_type[23] = 54u8;
__init[1][13].mcs_type[24] = 41u8;
__init[1][13].valid = (((1 as i32)) as u8);
__init[1][14].mcs_type[0] = 69u8;
__init[1][14].mcs_type[1] = 72u8;
__init[1][14].mcs_type[2] = 84u8;
__init[1][14].mcs_type[3] = 32u8;
__init[1][14].mcs_type[4] = 77u8;
__init[1][14].mcs_type[5] = 67u8;
__init[1][14].mcs_type[6] = 83u8;
__init[1][14].mcs_type[7] = 32u8;
__init[1][14].mcs_type[8] = 49u8;
__init[1][14].mcs_type[9] = 52u8;
__init[1][14].mcs_type[10] = 32u8;
__init[1][14].mcs_type[11] = 40u8;
__init[1][14].mcs_type[12] = 66u8;
__init[1][14].mcs_type[13] = 80u8;
__init[1][14].mcs_type[14] = 83u8;
__init[1][14].mcs_type[15] = 75u8;
__init[1][14].mcs_type[16] = 45u8;
__init[1][14].mcs_type[17] = 68u8;
__init[1][14].mcs_type[18] = 67u8;
__init[1][14].mcs_type[19] = 77u8;
__init[1][14].mcs_type[20] = 32u8;
__init[1][14].mcs_type[21] = 49u8;
__init[1][14].mcs_type[22] = 47u8;
__init[1][14].mcs_type[23] = 50u8;
__init[1][14].mcs_type[24] = 41u8;
__init[1][14].valid = (((1 as i32)) as u8);
__init[1][15].mcs_type[0] = 69u8;
__init[1][15].mcs_type[1] = 72u8;
__init[1][15].mcs_type[2] = 84u8;
__init[1][15].mcs_type[3] = 32u8;
__init[1][15].mcs_type[4] = 77u8;
__init[1][15].mcs_type[5] = 67u8;
__init[1][15].mcs_type[6] = 83u8;
__init[1][15].mcs_type[7] = 32u8;
__init[1][15].mcs_type[8] = 49u8;
__init[1][15].mcs_type[9] = 53u8;
__init[1][15].mcs_type[10] = 32u8;
__init[1][15].mcs_type[11] = 40u8;
__init[1][15].mcs_type[12] = 66u8;
__init[1][15].mcs_type[13] = 80u8;
__init[1][15].mcs_type[14] = 83u8;
__init[1][15].mcs_type[15] = 75u8;
__init[1][15].mcs_type[16] = 45u8;
__init[1][15].mcs_type[17] = 68u8;
__init[1][15].mcs_type[18] = 67u8;
__init[1][15].mcs_type[19] = 77u8;
__init[1][15].mcs_type[20] = 32u8;
__init[1][15].mcs_type[21] = 49u8;
__init[1][15].mcs_type[22] = 47u8;
__init[1][15].mcs_type[23] = 50u8;
__init[1][15].mcs_type[24] = 41u8;
__init[1][15].valid = (((1 as i32)) as u8);
__init[1][16].mcs_type[0] = 73u8;
__init[1][16].mcs_type[1] = 78u8;
__init[1][16].mcs_type[2] = 86u8;
__init[1][16].mcs_type[3] = 65u8;
__init[1][16].mcs_type[4] = 76u8;
__init[1][16].mcs_type[5] = 73u8;
__init[1][16].mcs_type[6] = 68u8;
__init[1][16].mcs_type[7] = 32u8;
__init[1][16].valid = (0 as u8);
__init } };
    pub static dp_mu_rate_string: [[cdp_rate_debug; 17]; 2] = unsafe { { let mut __init: [[cdp_rate_debug; 17]; 2] = core::mem::zeroed();
__init[0][0].mcs_type[0] = 72u8;
__init[0][0].mcs_type[1] = 69u8;
__init[0][0].mcs_type[2] = 32u8;
__init[0][0].mcs_type[3] = 77u8;
__init[0][0].mcs_type[4] = 85u8;
__init[0][0].mcs_type[5] = 45u8;
__init[0][0].mcs_type[6] = 77u8;
__init[0][0].mcs_type[7] = 73u8;
__init[0][0].mcs_type[8] = 77u8;
__init[0][0].mcs_type[9] = 79u8;
__init[0][0].mcs_type[10] = 32u8;
__init[0][0].mcs_type[11] = 77u8;
__init[0][0].mcs_type[12] = 67u8;
__init[0][0].mcs_type[13] = 83u8;
__init[0][0].mcs_type[14] = 32u8;
__init[0][0].mcs_type[15] = 48u8;
__init[0][0].mcs_type[16] = 32u8;
__init[0][0].mcs_type[17] = 40u8;
__init[0][0].mcs_type[18] = 66u8;
__init[0][0].mcs_type[19] = 80u8;
__init[0][0].mcs_type[20] = 83u8;
__init[0][0].mcs_type[21] = 75u8;
__init[0][0].mcs_type[22] = 32u8;
__init[0][0].mcs_type[23] = 49u8;
__init[0][0].mcs_type[24] = 47u8;
__init[0][0].mcs_type[25] = 50u8;
__init[0][0].mcs_type[26] = 41u8;
__init[0][0].mcs_type[27] = 32u8;
__init[0][0].mcs_type[28] = 32u8;
__init[0][0].mcs_type[29] = 32u8;
__init[0][0].mcs_type[30] = 32u8;
__init[0][0].mcs_type[31] = 32u8;
__init[0][0].valid = (((1 as i32)) as u8);
__init[0][1].mcs_type[0] = 72u8;
__init[0][1].mcs_type[1] = 69u8;
__init[0][1].mcs_type[2] = 32u8;
__init[0][1].mcs_type[3] = 77u8;
__init[0][1].mcs_type[4] = 85u8;
__init[0][1].mcs_type[5] = 45u8;
__init[0][1].mcs_type[6] = 77u8;
__init[0][1].mcs_type[7] = 73u8;
__init[0][1].mcs_type[8] = 77u8;
__init[0][1].mcs_type[9] = 79u8;
__init[0][1].mcs_type[10] = 32u8;
__init[0][1].mcs_type[11] = 77u8;
__init[0][1].mcs_type[12] = 67u8;
__init[0][1].mcs_type[13] = 83u8;
__init[0][1].mcs_type[14] = 32u8;
__init[0][1].mcs_type[15] = 49u8;
__init[0][1].mcs_type[16] = 32u8;
__init[0][1].mcs_type[17] = 40u8;
__init[0][1].mcs_type[18] = 81u8;
__init[0][1].mcs_type[19] = 80u8;
__init[0][1].mcs_type[20] = 83u8;
__init[0][1].mcs_type[21] = 75u8;
__init[0][1].mcs_type[22] = 32u8;
__init[0][1].mcs_type[23] = 49u8;
__init[0][1].mcs_type[24] = 47u8;
__init[0][1].mcs_type[25] = 50u8;
__init[0][1].mcs_type[26] = 41u8;
__init[0][1].mcs_type[27] = 32u8;
__init[0][1].mcs_type[28] = 32u8;
__init[0][1].mcs_type[29] = 32u8;
__init[0][1].mcs_type[30] = 32u8;
__init[0][1].mcs_type[31] = 32u8;
__init[0][1].valid = (((1 as i32)) as u8);
__init[0][2].mcs_type[0] = 72u8;
__init[0][2].mcs_type[1] = 69u8;
__init[0][2].mcs_type[2] = 32u8;
__init[0][2].mcs_type[3] = 77u8;
__init[0][2].mcs_type[4] = 85u8;
__init[0][2].mcs_type[5] = 45u8;
__init[0][2].mcs_type[6] = 77u8;
__init[0][2].mcs_type[7] = 73u8;
__init[0][2].mcs_type[8] = 77u8;
__init[0][2].mcs_type[9] = 79u8;
__init[0][2].mcs_type[10] = 32u8;
__init[0][2].mcs_type[11] = 77u8;
__init[0][2].mcs_type[12] = 67u8;
__init[0][2].mcs_type[13] = 83u8;
__init[0][2].mcs_type[14] = 32u8;
__init[0][2].mcs_type[15] = 50u8;
__init[0][2].mcs_type[16] = 32u8;
__init[0][2].mcs_type[17] = 40u8;
__init[0][2].mcs_type[18] = 81u8;
__init[0][2].mcs_type[19] = 80u8;
__init[0][2].mcs_type[20] = 83u8;
__init[0][2].mcs_type[21] = 75u8;
__init[0][2].mcs_type[22] = 32u8;
__init[0][2].mcs_type[23] = 51u8;
__init[0][2].mcs_type[24] = 47u8;
__init[0][2].mcs_type[25] = 52u8;
__init[0][2].mcs_type[26] = 41u8;
__init[0][2].mcs_type[27] = 32u8;
__init[0][2].mcs_type[28] = 32u8;
__init[0][2].mcs_type[29] = 32u8;
__init[0][2].mcs_type[30] = 32u8;
__init[0][2].mcs_type[31] = 32u8;
__init[0][2].valid = (((1 as i32)) as u8);
__init[0][3].mcs_type[0] = 72u8;
__init[0][3].mcs_type[1] = 69u8;
__init[0][3].mcs_type[2] = 32u8;
__init[0][3].mcs_type[3] = 77u8;
__init[0][3].mcs_type[4] = 85u8;
__init[0][3].mcs_type[5] = 45u8;
__init[0][3].mcs_type[6] = 77u8;
__init[0][3].mcs_type[7] = 73u8;
__init[0][3].mcs_type[8] = 77u8;
__init[0][3].mcs_type[9] = 79u8;
__init[0][3].mcs_type[10] = 32u8;
__init[0][3].mcs_type[11] = 77u8;
__init[0][3].mcs_type[12] = 67u8;
__init[0][3].mcs_type[13] = 83u8;
__init[0][3].mcs_type[14] = 32u8;
__init[0][3].mcs_type[15] = 51u8;
__init[0][3].mcs_type[16] = 32u8;
__init[0][3].mcs_type[17] = 40u8;
__init[0][3].mcs_type[18] = 49u8;
__init[0][3].mcs_type[19] = 54u8;
__init[0][3].mcs_type[20] = 45u8;
__init[0][3].mcs_type[21] = 81u8;
__init[0][3].mcs_type[22] = 65u8;
__init[0][3].mcs_type[23] = 77u8;
__init[0][3].mcs_type[24] = 32u8;
__init[0][3].mcs_type[25] = 49u8;
__init[0][3].mcs_type[26] = 47u8;
__init[0][3].mcs_type[27] = 50u8;
__init[0][3].mcs_type[28] = 41u8;
__init[0][3].mcs_type[29] = 32u8;
__init[0][3].mcs_type[30] = 32u8;
__init[0][3].mcs_type[31] = 32u8;
__init[0][3].valid = (((1 as i32)) as u8);
__init[0][4].mcs_type[0] = 72u8;
__init[0][4].mcs_type[1] = 69u8;
__init[0][4].mcs_type[2] = 32u8;
__init[0][4].mcs_type[3] = 77u8;
__init[0][4].mcs_type[4] = 85u8;
__init[0][4].mcs_type[5] = 45u8;
__init[0][4].mcs_type[6] = 77u8;
__init[0][4].mcs_type[7] = 73u8;
__init[0][4].mcs_type[8] = 77u8;
__init[0][4].mcs_type[9] = 79u8;
__init[0][4].mcs_type[10] = 32u8;
__init[0][4].mcs_type[11] = 77u8;
__init[0][4].mcs_type[12] = 67u8;
__init[0][4].mcs_type[13] = 83u8;
__init[0][4].mcs_type[14] = 32u8;
__init[0][4].mcs_type[15] = 52u8;
__init[0][4].mcs_type[16] = 32u8;
__init[0][4].mcs_type[17] = 40u8;
__init[0][4].mcs_type[18] = 49u8;
__init[0][4].mcs_type[19] = 54u8;
__init[0][4].mcs_type[20] = 45u8;
__init[0][4].mcs_type[21] = 81u8;
__init[0][4].mcs_type[22] = 65u8;
__init[0][4].mcs_type[23] = 77u8;
__init[0][4].mcs_type[24] = 32u8;
__init[0][4].mcs_type[25] = 51u8;
__init[0][4].mcs_type[26] = 47u8;
__init[0][4].mcs_type[27] = 52u8;
__init[0][4].mcs_type[28] = 41u8;
__init[0][4].mcs_type[29] = 32u8;
__init[0][4].mcs_type[30] = 32u8;
__init[0][4].mcs_type[31] = 32u8;
__init[0][4].valid = (((1 as i32)) as u8);
__init[0][5].mcs_type[0] = 72u8;
__init[0][5].mcs_type[1] = 69u8;
__init[0][5].mcs_type[2] = 32u8;
__init[0][5].mcs_type[3] = 77u8;
__init[0][5].mcs_type[4] = 85u8;
__init[0][5].mcs_type[5] = 45u8;
__init[0][5].mcs_type[6] = 77u8;
__init[0][5].mcs_type[7] = 73u8;
__init[0][5].mcs_type[8] = 77u8;
__init[0][5].mcs_type[9] = 79u8;
__init[0][5].mcs_type[10] = 32u8;
__init[0][5].mcs_type[11] = 77u8;
__init[0][5].mcs_type[12] = 67u8;
__init[0][5].mcs_type[13] = 83u8;
__init[0][5].mcs_type[14] = 32u8;
__init[0][5].mcs_type[15] = 53u8;
__init[0][5].mcs_type[16] = 32u8;
__init[0][5].mcs_type[17] = 40u8;
__init[0][5].mcs_type[18] = 54u8;
__init[0][5].mcs_type[19] = 52u8;
__init[0][5].mcs_type[20] = 45u8;
__init[0][5].mcs_type[21] = 81u8;
__init[0][5].mcs_type[22] = 65u8;
__init[0][5].mcs_type[23] = 77u8;
__init[0][5].mcs_type[24] = 32u8;
__init[0][5].mcs_type[25] = 50u8;
__init[0][5].mcs_type[26] = 47u8;
__init[0][5].mcs_type[27] = 51u8;
__init[0][5].mcs_type[28] = 41u8;
__init[0][5].mcs_type[29] = 32u8;
__init[0][5].mcs_type[30] = 32u8;
__init[0][5].mcs_type[31] = 32u8;
__init[0][5].valid = (((1 as i32)) as u8);
__init[0][6].mcs_type[0] = 72u8;
__init[0][6].mcs_type[1] = 69u8;
__init[0][6].mcs_type[2] = 32u8;
__init[0][6].mcs_type[3] = 77u8;
__init[0][6].mcs_type[4] = 85u8;
__init[0][6].mcs_type[5] = 45u8;
__init[0][6].mcs_type[6] = 77u8;
__init[0][6].mcs_type[7] = 73u8;
__init[0][6].mcs_type[8] = 77u8;
__init[0][6].mcs_type[9] = 79u8;
__init[0][6].mcs_type[10] = 32u8;
__init[0][6].mcs_type[11] = 77u8;
__init[0][6].mcs_type[12] = 67u8;
__init[0][6].mcs_type[13] = 83u8;
__init[0][6].mcs_type[14] = 32u8;
__init[0][6].mcs_type[15] = 54u8;
__init[0][6].mcs_type[16] = 32u8;
__init[0][6].mcs_type[17] = 40u8;
__init[0][6].mcs_type[18] = 54u8;
__init[0][6].mcs_type[19] = 52u8;
__init[0][6].mcs_type[20] = 45u8;
__init[0][6].mcs_type[21] = 81u8;
__init[0][6].mcs_type[22] = 65u8;
__init[0][6].mcs_type[23] = 77u8;
__init[0][6].mcs_type[24] = 32u8;
__init[0][6].mcs_type[25] = 51u8;
__init[0][6].mcs_type[26] = 47u8;
__init[0][6].mcs_type[27] = 52u8;
__init[0][6].mcs_type[28] = 41u8;
__init[0][6].mcs_type[29] = 32u8;
__init[0][6].mcs_type[30] = 32u8;
__init[0][6].mcs_type[31] = 32u8;
__init[0][6].valid = (((1 as i32)) as u8);
__init[0][7].mcs_type[0] = 72u8;
__init[0][7].mcs_type[1] = 69u8;
__init[0][7].mcs_type[2] = 32u8;
__init[0][7].mcs_type[3] = 77u8;
__init[0][7].mcs_type[4] = 85u8;
__init[0][7].mcs_type[5] = 45u8;
__init[0][7].mcs_type[6] = 77u8;
__init[0][7].mcs_type[7] = 73u8;
__init[0][7].mcs_type[8] = 77u8;
__init[0][7].mcs_type[9] = 79u8;
__init[0][7].mcs_type[10] = 32u8;
__init[0][7].mcs_type[11] = 77u8;
__init[0][7].mcs_type[12] = 67u8;
__init[0][7].mcs_type[13] = 83u8;
__init[0][7].mcs_type[14] = 32u8;
__init[0][7].mcs_type[15] = 55u8;
__init[0][7].mcs_type[16] = 32u8;
__init[0][7].mcs_type[17] = 40u8;
__init[0][7].mcs_type[18] = 54u8;
__init[0][7].mcs_type[19] = 52u8;
__init[0][7].mcs_type[20] = 45u8;
__init[0][7].mcs_type[21] = 81u8;
__init[0][7].mcs_type[22] = 65u8;
__init[0][7].mcs_type[23] = 77u8;
__init[0][7].mcs_type[24] = 32u8;
__init[0][7].mcs_type[25] = 53u8;
__init[0][7].mcs_type[26] = 47u8;
__init[0][7].mcs_type[27] = 54u8;
__init[0][7].mcs_type[28] = 41u8;
__init[0][7].mcs_type[29] = 32u8;
__init[0][7].mcs_type[30] = 32u8;
__init[0][7].mcs_type[31] = 32u8;
__init[0][7].valid = (((1 as i32)) as u8);
__init[0][8].mcs_type[0] = 72u8;
__init[0][8].mcs_type[1] = 69u8;
__init[0][8].mcs_type[2] = 32u8;
__init[0][8].mcs_type[3] = 77u8;
__init[0][8].mcs_type[4] = 85u8;
__init[0][8].mcs_type[5] = 45u8;
__init[0][8].mcs_type[6] = 77u8;
__init[0][8].mcs_type[7] = 73u8;
__init[0][8].mcs_type[8] = 77u8;
__init[0][8].mcs_type[9] = 79u8;
__init[0][8].mcs_type[10] = 32u8;
__init[0][8].mcs_type[11] = 77u8;
__init[0][8].mcs_type[12] = 67u8;
__init[0][8].mcs_type[13] = 83u8;
__init[0][8].mcs_type[14] = 32u8;
__init[0][8].mcs_type[15] = 56u8;
__init[0][8].mcs_type[16] = 32u8;
__init[0][8].mcs_type[17] = 40u8;
__init[0][8].mcs_type[18] = 50u8;
__init[0][8].mcs_type[19] = 53u8;
__init[0][8].mcs_type[20] = 54u8;
__init[0][8].mcs_type[21] = 45u8;
__init[0][8].mcs_type[22] = 81u8;
__init[0][8].mcs_type[23] = 65u8;
__init[0][8].mcs_type[24] = 77u8;
__init[0][8].mcs_type[25] = 32u8;
__init[0][8].mcs_type[26] = 51u8;
__init[0][8].mcs_type[27] = 47u8;
__init[0][8].mcs_type[28] = 52u8;
__init[0][8].mcs_type[29] = 41u8;
__init[0][8].mcs_type[30] = 32u8;
__init[0][8].mcs_type[31] = 32u8;
__init[0][8].valid = (((1 as i32)) as u8);
__init[0][9].mcs_type[0] = 72u8;
__init[0][9].mcs_type[1] = 69u8;
__init[0][9].mcs_type[2] = 32u8;
__init[0][9].mcs_type[3] = 77u8;
__init[0][9].mcs_type[4] = 85u8;
__init[0][9].mcs_type[5] = 45u8;
__init[0][9].mcs_type[6] = 77u8;
__init[0][9].mcs_type[7] = 73u8;
__init[0][9].mcs_type[8] = 77u8;
__init[0][9].mcs_type[9] = 79u8;
__init[0][9].mcs_type[10] = 32u8;
__init[0][9].mcs_type[11] = 77u8;
__init[0][9].mcs_type[12] = 67u8;
__init[0][9].mcs_type[13] = 83u8;
__init[0][9].mcs_type[14] = 32u8;
__init[0][9].mcs_type[15] = 57u8;
__init[0][9].mcs_type[16] = 32u8;
__init[0][9].mcs_type[17] = 40u8;
__init[0][9].mcs_type[18] = 50u8;
__init[0][9].mcs_type[19] = 53u8;
__init[0][9].mcs_type[20] = 54u8;
__init[0][9].mcs_type[21] = 45u8;
__init[0][9].mcs_type[22] = 81u8;
__init[0][9].mcs_type[23] = 65u8;
__init[0][9].mcs_type[24] = 77u8;
__init[0][9].mcs_type[25] = 32u8;
__init[0][9].mcs_type[26] = 53u8;
__init[0][9].mcs_type[27] = 47u8;
__init[0][9].mcs_type[28] = 54u8;
__init[0][9].mcs_type[29] = 41u8;
__init[0][9].mcs_type[30] = 32u8;
__init[0][9].mcs_type[31] = 32u8;
__init[0][9].valid = (((1 as i32)) as u8);
__init[0][10].mcs_type[0] = 72u8;
__init[0][10].mcs_type[1] = 69u8;
__init[0][10].mcs_type[2] = 32u8;
__init[0][10].mcs_type[3] = 77u8;
__init[0][10].mcs_type[4] = 85u8;
__init[0][10].mcs_type[5] = 45u8;
__init[0][10].mcs_type[6] = 77u8;
__init[0][10].mcs_type[7] = 73u8;
__init[0][10].mcs_type[8] = 77u8;
__init[0][10].mcs_type[9] = 79u8;
__init[0][10].mcs_type[10] = 32u8;
__init[0][10].mcs_type[11] = 77u8;
__init[0][10].mcs_type[12] = 67u8;
__init[0][10].mcs_type[13] = 83u8;
__init[0][10].mcs_type[14] = 32u8;
__init[0][10].mcs_type[15] = 49u8;
__init[0][10].mcs_type[16] = 48u8;
__init[0][10].mcs_type[17] = 32u8;
__init[0][10].mcs_type[18] = 40u8;
__init[0][10].mcs_type[19] = 49u8;
__init[0][10].mcs_type[20] = 48u8;
__init[0][10].mcs_type[21] = 50u8;
__init[0][10].mcs_type[22] = 52u8;
__init[0][10].mcs_type[23] = 45u8;
__init[0][10].mcs_type[24] = 81u8;
__init[0][10].mcs_type[25] = 65u8;
__init[0][10].mcs_type[26] = 77u8;
__init[0][10].mcs_type[27] = 32u8;
__init[0][10].mcs_type[28] = 51u8;
__init[0][10].mcs_type[29] = 47u8;
__init[0][10].mcs_type[30] = 52u8;
__init[0][10].mcs_type[31] = 41u8;
__init[0][10].valid = (((1 as i32)) as u8);
__init[0][11].mcs_type[0] = 72u8;
__init[0][11].mcs_type[1] = 69u8;
__init[0][11].mcs_type[2] = 32u8;
__init[0][11].mcs_type[3] = 77u8;
__init[0][11].mcs_type[4] = 85u8;
__init[0][11].mcs_type[5] = 45u8;
__init[0][11].mcs_type[6] = 77u8;
__init[0][11].mcs_type[7] = 73u8;
__init[0][11].mcs_type[8] = 77u8;
__init[0][11].mcs_type[9] = 79u8;
__init[0][11].mcs_type[10] = 32u8;
__init[0][11].mcs_type[11] = 77u8;
__init[0][11].mcs_type[12] = 67u8;
__init[0][11].mcs_type[13] = 83u8;
__init[0][11].mcs_type[14] = 32u8;
__init[0][11].mcs_type[15] = 49u8;
__init[0][11].mcs_type[16] = 49u8;
__init[0][11].mcs_type[17] = 32u8;
__init[0][11].mcs_type[18] = 40u8;
__init[0][11].mcs_type[19] = 49u8;
__init[0][11].mcs_type[20] = 48u8;
__init[0][11].mcs_type[21] = 50u8;
__init[0][11].mcs_type[22] = 52u8;
__init[0][11].mcs_type[23] = 45u8;
__init[0][11].mcs_type[24] = 81u8;
__init[0][11].mcs_type[25] = 65u8;
__init[0][11].mcs_type[26] = 77u8;
__init[0][11].mcs_type[27] = 32u8;
__init[0][11].mcs_type[28] = 53u8;
__init[0][11].mcs_type[29] = 47u8;
__init[0][11].mcs_type[30] = 54u8;
__init[0][11].mcs_type[31] = 41u8;
__init[0][11].valid = (((1 as i32)) as u8);
__init[0][12].mcs_type[0] = 72u8;
__init[0][12].mcs_type[1] = 69u8;
__init[0][12].mcs_type[2] = 32u8;
__init[0][12].mcs_type[3] = 77u8;
__init[0][12].mcs_type[4] = 85u8;
__init[0][12].mcs_type[5] = 45u8;
__init[0][12].mcs_type[6] = 77u8;
__init[0][12].mcs_type[7] = 73u8;
__init[0][12].mcs_type[8] = 77u8;
__init[0][12].mcs_type[9] = 79u8;
__init[0][12].mcs_type[10] = 32u8;
__init[0][12].mcs_type[11] = 77u8;
__init[0][12].mcs_type[12] = 67u8;
__init[0][12].mcs_type[13] = 83u8;
__init[0][12].mcs_type[14] = 32u8;
__init[0][12].mcs_type[15] = 49u8;
__init[0][12].mcs_type[16] = 50u8;
__init[0][12].mcs_type[17] = 32u8;
__init[0][12].mcs_type[18] = 40u8;
__init[0][12].mcs_type[19] = 52u8;
__init[0][12].mcs_type[20] = 48u8;
__init[0][12].mcs_type[21] = 57u8;
__init[0][12].mcs_type[22] = 54u8;
__init[0][12].mcs_type[23] = 45u8;
__init[0][12].mcs_type[24] = 81u8;
__init[0][12].mcs_type[25] = 65u8;
__init[0][12].mcs_type[26] = 77u8;
__init[0][12].mcs_type[27] = 32u8;
__init[0][12].mcs_type[28] = 51u8;
__init[0][12].mcs_type[29] = 47u8;
__init[0][12].mcs_type[30] = 52u8;
__init[0][12].mcs_type[31] = 41u8;
__init[0][12].valid = (((1 as i32)) as u8);
__init[0][13].mcs_type[0] = 72u8;
__init[0][13].mcs_type[1] = 69u8;
__init[0][13].mcs_type[2] = 32u8;
__init[0][13].mcs_type[3] = 77u8;
__init[0][13].mcs_type[4] = 85u8;
__init[0][13].mcs_type[5] = 45u8;
__init[0][13].mcs_type[6] = 77u8;
__init[0][13].mcs_type[7] = 73u8;
__init[0][13].mcs_type[8] = 77u8;
__init[0][13].mcs_type[9] = 79u8;
__init[0][13].mcs_type[10] = 32u8;
__init[0][13].mcs_type[11] = 77u8;
__init[0][13].mcs_type[12] = 67u8;
__init[0][13].mcs_type[13] = 83u8;
__init[0][13].mcs_type[14] = 32u8;
__init[0][13].mcs_type[15] = 49u8;
__init[0][13].mcs_type[16] = 51u8;
__init[0][13].mcs_type[17] = 32u8;
__init[0][13].mcs_type[18] = 40u8;
__init[0][13].mcs_type[19] = 52u8;
__init[0][13].mcs_type[20] = 48u8;
__init[0][13].mcs_type[21] = 57u8;
__init[0][13].mcs_type[22] = 54u8;
__init[0][13].mcs_type[23] = 45u8;
__init[0][13].mcs_type[24] = 81u8;
__init[0][13].mcs_type[25] = 65u8;
__init[0][13].mcs_type[26] = 77u8;
__init[0][13].mcs_type[27] = 32u8;
__init[0][13].mcs_type[28] = 53u8;
__init[0][13].mcs_type[29] = 47u8;
__init[0][13].mcs_type[30] = 54u8;
__init[0][13].mcs_type[31] = 41u8;
__init[0][13].valid = (((1 as i32)) as u8);
__init[0][14].mcs_type[0] = 73u8;
__init[0][14].mcs_type[1] = 78u8;
__init[0][14].mcs_type[2] = 86u8;
__init[0][14].mcs_type[3] = 65u8;
__init[0][14].mcs_type[4] = 76u8;
__init[0][14].mcs_type[5] = 73u8;
__init[0][14].mcs_type[6] = 68u8;
__init[0][14].mcs_type[7] = 32u8;
__init[0][14].valid = (0 as u8);
__init[0][15].mcs_type[0] = 73u8;
__init[0][15].mcs_type[1] = 78u8;
__init[0][15].mcs_type[2] = 86u8;
__init[0][15].mcs_type[3] = 65u8;
__init[0][15].mcs_type[4] = 76u8;
__init[0][15].mcs_type[5] = 73u8;
__init[0][15].mcs_type[6] = 68u8;
__init[0][15].mcs_type[7] = 32u8;
__init[0][15].valid = (0 as u8);
__init[0][16].mcs_type[0] = 73u8;
__init[0][16].mcs_type[1] = 78u8;
__init[0][16].mcs_type[2] = 86u8;
__init[0][16].mcs_type[3] = 65u8;
__init[0][16].mcs_type[4] = 76u8;
__init[0][16].mcs_type[5] = 73u8;
__init[0][16].mcs_type[6] = 68u8;
__init[0][16].mcs_type[7] = 32u8;
__init[0][16].valid = (0 as u8);
__init[1][0].mcs_type[0] = 72u8;
__init[1][0].mcs_type[1] = 69u8;
__init[1][0].mcs_type[2] = 32u8;
__init[1][0].mcs_type[3] = 79u8;
__init[1][0].mcs_type[4] = 70u8;
__init[1][0].mcs_type[5] = 68u8;
__init[1][0].mcs_type[6] = 77u8;
__init[1][0].mcs_type[7] = 65u8;
__init[1][0].mcs_type[8] = 32u8;
__init[1][0].mcs_type[9] = 77u8;
__init[1][0].mcs_type[10] = 67u8;
__init[1][0].mcs_type[11] = 83u8;
__init[1][0].mcs_type[12] = 32u8;
__init[1][0].mcs_type[13] = 48u8;
__init[1][0].mcs_type[14] = 32u8;
__init[1][0].mcs_type[15] = 40u8;
__init[1][0].mcs_type[16] = 66u8;
__init[1][0].mcs_type[17] = 80u8;
__init[1][0].mcs_type[18] = 83u8;
__init[1][0].mcs_type[19] = 75u8;
__init[1][0].mcs_type[20] = 32u8;
__init[1][0].mcs_type[21] = 49u8;
__init[1][0].mcs_type[22] = 47u8;
__init[1][0].mcs_type[23] = 50u8;
__init[1][0].mcs_type[24] = 41u8;
__init[1][0].mcs_type[25] = 32u8;
__init[1][0].mcs_type[26] = 32u8;
__init[1][0].mcs_type[27] = 32u8;
__init[1][0].mcs_type[28] = 32u8;
__init[1][0].mcs_type[29] = 32u8;
__init[1][0].valid = (((1 as i32)) as u8);
__init[1][1].mcs_type[0] = 72u8;
__init[1][1].mcs_type[1] = 69u8;
__init[1][1].mcs_type[2] = 32u8;
__init[1][1].mcs_type[3] = 79u8;
__init[1][1].mcs_type[4] = 70u8;
__init[1][1].mcs_type[5] = 68u8;
__init[1][1].mcs_type[6] = 77u8;
__init[1][1].mcs_type[7] = 65u8;
__init[1][1].mcs_type[8] = 32u8;
__init[1][1].mcs_type[9] = 77u8;
__init[1][1].mcs_type[10] = 67u8;
__init[1][1].mcs_type[11] = 83u8;
__init[1][1].mcs_type[12] = 32u8;
__init[1][1].mcs_type[13] = 49u8;
__init[1][1].mcs_type[14] = 32u8;
__init[1][1].mcs_type[15] = 40u8;
__init[1][1].mcs_type[16] = 81u8;
__init[1][1].mcs_type[17] = 80u8;
__init[1][1].mcs_type[18] = 83u8;
__init[1][1].mcs_type[19] = 75u8;
__init[1][1].mcs_type[20] = 32u8;
__init[1][1].mcs_type[21] = 49u8;
__init[1][1].mcs_type[22] = 47u8;
__init[1][1].mcs_type[23] = 50u8;
__init[1][1].mcs_type[24] = 41u8;
__init[1][1].mcs_type[25] = 32u8;
__init[1][1].mcs_type[26] = 32u8;
__init[1][1].mcs_type[27] = 32u8;
__init[1][1].mcs_type[28] = 32u8;
__init[1][1].mcs_type[29] = 32u8;
__init[1][1].valid = (((1 as i32)) as u8);
__init[1][2].mcs_type[0] = 72u8;
__init[1][2].mcs_type[1] = 69u8;
__init[1][2].mcs_type[2] = 32u8;
__init[1][2].mcs_type[3] = 79u8;
__init[1][2].mcs_type[4] = 70u8;
__init[1][2].mcs_type[5] = 68u8;
__init[1][2].mcs_type[6] = 77u8;
__init[1][2].mcs_type[7] = 65u8;
__init[1][2].mcs_type[8] = 32u8;
__init[1][2].mcs_type[9] = 77u8;
__init[1][2].mcs_type[10] = 67u8;
__init[1][2].mcs_type[11] = 83u8;
__init[1][2].mcs_type[12] = 32u8;
__init[1][2].mcs_type[13] = 50u8;
__init[1][2].mcs_type[14] = 32u8;
__init[1][2].mcs_type[15] = 40u8;
__init[1][2].mcs_type[16] = 81u8;
__init[1][2].mcs_type[17] = 80u8;
__init[1][2].mcs_type[18] = 83u8;
__init[1][2].mcs_type[19] = 75u8;
__init[1][2].mcs_type[20] = 32u8;
__init[1][2].mcs_type[21] = 51u8;
__init[1][2].mcs_type[22] = 47u8;
__init[1][2].mcs_type[23] = 52u8;
__init[1][2].mcs_type[24] = 41u8;
__init[1][2].mcs_type[25] = 32u8;
__init[1][2].mcs_type[26] = 32u8;
__init[1][2].mcs_type[27] = 32u8;
__init[1][2].mcs_type[28] = 32u8;
__init[1][2].mcs_type[29] = 32u8;
__init[1][2].valid = (((1 as i32)) as u8);
__init[1][3].mcs_type[0] = 72u8;
__init[1][3].mcs_type[1] = 69u8;
__init[1][3].mcs_type[2] = 32u8;
__init[1][3].mcs_type[3] = 79u8;
__init[1][3].mcs_type[4] = 70u8;
__init[1][3].mcs_type[5] = 68u8;
__init[1][3].mcs_type[6] = 77u8;
__init[1][3].mcs_type[7] = 65u8;
__init[1][3].mcs_type[8] = 32u8;
__init[1][3].mcs_type[9] = 77u8;
__init[1][3].mcs_type[10] = 67u8;
__init[1][3].mcs_type[11] = 83u8;
__init[1][3].mcs_type[12] = 32u8;
__init[1][3].mcs_type[13] = 51u8;
__init[1][3].mcs_type[14] = 32u8;
__init[1][3].mcs_type[15] = 40u8;
__init[1][3].mcs_type[16] = 49u8;
__init[1][3].mcs_type[17] = 54u8;
__init[1][3].mcs_type[18] = 45u8;
__init[1][3].mcs_type[19] = 81u8;
__init[1][3].mcs_type[20] = 65u8;
__init[1][3].mcs_type[21] = 77u8;
__init[1][3].mcs_type[22] = 32u8;
__init[1][3].mcs_type[23] = 49u8;
__init[1][3].mcs_type[24] = 47u8;
__init[1][3].mcs_type[25] = 50u8;
__init[1][3].mcs_type[26] = 41u8;
__init[1][3].mcs_type[27] = 32u8;
__init[1][3].mcs_type[28] = 32u8;
__init[1][3].mcs_type[29] = 32u8;
__init[1][3].valid = (((1 as i32)) as u8);
__init[1][4].mcs_type[0] = 72u8;
__init[1][4].mcs_type[1] = 69u8;
__init[1][4].mcs_type[2] = 32u8;
__init[1][4].mcs_type[3] = 79u8;
__init[1][4].mcs_type[4] = 70u8;
__init[1][4].mcs_type[5] = 68u8;
__init[1][4].mcs_type[6] = 77u8;
__init[1][4].mcs_type[7] = 65u8;
__init[1][4].mcs_type[8] = 32u8;
__init[1][4].mcs_type[9] = 77u8;
__init[1][4].mcs_type[10] = 67u8;
__init[1][4].mcs_type[11] = 83u8;
__init[1][4].mcs_type[12] = 32u8;
__init[1][4].mcs_type[13] = 52u8;
__init[1][4].mcs_type[14] = 32u8;
__init[1][4].mcs_type[15] = 40u8;
__init[1][4].mcs_type[16] = 49u8;
__init[1][4].mcs_type[17] = 54u8;
__init[1][4].mcs_type[18] = 45u8;
__init[1][4].mcs_type[19] = 81u8;
__init[1][4].mcs_type[20] = 65u8;
__init[1][4].mcs_type[21] = 77u8;
__init[1][4].mcs_type[22] = 32u8;
__init[1][4].mcs_type[23] = 51u8;
__init[1][4].mcs_type[24] = 47u8;
__init[1][4].mcs_type[25] = 52u8;
__init[1][4].mcs_type[26] = 41u8;
__init[1][4].mcs_type[27] = 32u8;
__init[1][4].mcs_type[28] = 32u8;
__init[1][4].mcs_type[29] = 32u8;
__init[1][4].valid = (((1 as i32)) as u8);
__init[1][5].mcs_type[0] = 72u8;
__init[1][5].mcs_type[1] = 69u8;
__init[1][5].mcs_type[2] = 32u8;
__init[1][5].mcs_type[3] = 79u8;
__init[1][5].mcs_type[4] = 70u8;
__init[1][5].mcs_type[5] = 68u8;
__init[1][5].mcs_type[6] = 77u8;
__init[1][5].mcs_type[7] = 65u8;
__init[1][5].mcs_type[8] = 32u8;
__init[1][5].mcs_type[9] = 77u8;
__init[1][5].mcs_type[10] = 67u8;
__init[1][5].mcs_type[11] = 83u8;
__init[1][5].mcs_type[12] = 32u8;
__init[1][5].mcs_type[13] = 53u8;
__init[1][5].mcs_type[14] = 32u8;
__init[1][5].mcs_type[15] = 40u8;
__init[1][5].mcs_type[16] = 54u8;
__init[1][5].mcs_type[17] = 52u8;
__init[1][5].mcs_type[18] = 45u8;
__init[1][5].mcs_type[19] = 81u8;
__init[1][5].mcs_type[20] = 65u8;
__init[1][5].mcs_type[21] = 77u8;
__init[1][5].mcs_type[22] = 32u8;
__init[1][5].mcs_type[23] = 50u8;
__init[1][5].mcs_type[24] = 47u8;
__init[1][5].mcs_type[25] = 51u8;
__init[1][5].mcs_type[26] = 41u8;
__init[1][5].mcs_type[27] = 32u8;
__init[1][5].mcs_type[28] = 32u8;
__init[1][5].mcs_type[29] = 32u8;
__init[1][5].valid = (((1 as i32)) as u8);
__init[1][6].mcs_type[0] = 72u8;
__init[1][6].mcs_type[1] = 69u8;
__init[1][6].mcs_type[2] = 32u8;
__init[1][6].mcs_type[3] = 79u8;
__init[1][6].mcs_type[4] = 70u8;
__init[1][6].mcs_type[5] = 68u8;
__init[1][6].mcs_type[6] = 77u8;
__init[1][6].mcs_type[7] = 65u8;
__init[1][6].mcs_type[8] = 32u8;
__init[1][6].mcs_type[9] = 77u8;
__init[1][6].mcs_type[10] = 67u8;
__init[1][6].mcs_type[11] = 83u8;
__init[1][6].mcs_type[12] = 32u8;
__init[1][6].mcs_type[13] = 54u8;
__init[1][6].mcs_type[14] = 32u8;
__init[1][6].mcs_type[15] = 40u8;
__init[1][6].mcs_type[16] = 54u8;
__init[1][6].mcs_type[17] = 52u8;
__init[1][6].mcs_type[18] = 45u8;
__init[1][6].mcs_type[19] = 81u8;
__init[1][6].mcs_type[20] = 65u8;
__init[1][6].mcs_type[21] = 77u8;
__init[1][6].mcs_type[22] = 32u8;
__init[1][6].mcs_type[23] = 51u8;
__init[1][6].mcs_type[24] = 47u8;
__init[1][6].mcs_type[25] = 52u8;
__init[1][6].mcs_type[26] = 41u8;
__init[1][6].mcs_type[27] = 32u8;
__init[1][6].mcs_type[28] = 32u8;
__init[1][6].mcs_type[29] = 32u8;
__init[1][6].valid = (((1 as i32)) as u8);
__init[1][7].mcs_type[0] = 72u8;
__init[1][7].mcs_type[1] = 69u8;
__init[1][7].mcs_type[2] = 32u8;
__init[1][7].mcs_type[3] = 79u8;
__init[1][7].mcs_type[4] = 70u8;
__init[1][7].mcs_type[5] = 68u8;
__init[1][7].mcs_type[6] = 77u8;
__init[1][7].mcs_type[7] = 65u8;
__init[1][7].mcs_type[8] = 32u8;
__init[1][7].mcs_type[9] = 77u8;
__init[1][7].mcs_type[10] = 67u8;
__init[1][7].mcs_type[11] = 83u8;
__init[1][7].mcs_type[12] = 32u8;
__init[1][7].mcs_type[13] = 55u8;
__init[1][7].mcs_type[14] = 32u8;
__init[1][7].mcs_type[15] = 40u8;
__init[1][7].mcs_type[16] = 54u8;
__init[1][7].mcs_type[17] = 52u8;
__init[1][7].mcs_type[18] = 45u8;
__init[1][7].mcs_type[19] = 81u8;
__init[1][7].mcs_type[20] = 65u8;
__init[1][7].mcs_type[21] = 77u8;
__init[1][7].mcs_type[22] = 32u8;
__init[1][7].mcs_type[23] = 53u8;
__init[1][7].mcs_type[24] = 47u8;
__init[1][7].mcs_type[25] = 54u8;
__init[1][7].mcs_type[26] = 41u8;
__init[1][7].mcs_type[27] = 32u8;
__init[1][7].mcs_type[28] = 32u8;
__init[1][7].mcs_type[29] = 32u8;
__init[1][7].valid = (((1 as i32)) as u8);
__init[1][8].mcs_type[0] = 72u8;
__init[1][8].mcs_type[1] = 69u8;
__init[1][8].mcs_type[2] = 32u8;
__init[1][8].mcs_type[3] = 79u8;
__init[1][8].mcs_type[4] = 70u8;
__init[1][8].mcs_type[5] = 68u8;
__init[1][8].mcs_type[6] = 77u8;
__init[1][8].mcs_type[7] = 65u8;
__init[1][8].mcs_type[8] = 32u8;
__init[1][8].mcs_type[9] = 77u8;
__init[1][8].mcs_type[10] = 67u8;
__init[1][8].mcs_type[11] = 83u8;
__init[1][8].mcs_type[12] = 32u8;
__init[1][8].mcs_type[13] = 56u8;
__init[1][8].mcs_type[14] = 32u8;
__init[1][8].mcs_type[15] = 40u8;
__init[1][8].mcs_type[16] = 50u8;
__init[1][8].mcs_type[17] = 53u8;
__init[1][8].mcs_type[18] = 54u8;
__init[1][8].mcs_type[19] = 45u8;
__init[1][8].mcs_type[20] = 81u8;
__init[1][8].mcs_type[21] = 65u8;
__init[1][8].mcs_type[22] = 77u8;
__init[1][8].mcs_type[23] = 32u8;
__init[1][8].mcs_type[24] = 51u8;
__init[1][8].mcs_type[25] = 47u8;
__init[1][8].mcs_type[26] = 52u8;
__init[1][8].mcs_type[27] = 41u8;
__init[1][8].mcs_type[28] = 32u8;
__init[1][8].mcs_type[29] = 32u8;
__init[1][8].valid = (((1 as i32)) as u8);
__init[1][9].mcs_type[0] = 72u8;
__init[1][9].mcs_type[1] = 69u8;
__init[1][9].mcs_type[2] = 32u8;
__init[1][9].mcs_type[3] = 79u8;
__init[1][9].mcs_type[4] = 70u8;
__init[1][9].mcs_type[5] = 68u8;
__init[1][9].mcs_type[6] = 77u8;
__init[1][9].mcs_type[7] = 65u8;
__init[1][9].mcs_type[8] = 32u8;
__init[1][9].mcs_type[9] = 77u8;
__init[1][9].mcs_type[10] = 67u8;
__init[1][9].mcs_type[11] = 83u8;
__init[1][9].mcs_type[12] = 32u8;
__init[1][9].mcs_type[13] = 57u8;
__init[1][9].mcs_type[14] = 32u8;
__init[1][9].mcs_type[15] = 40u8;
__init[1][9].mcs_type[16] = 50u8;
__init[1][9].mcs_type[17] = 53u8;
__init[1][9].mcs_type[18] = 54u8;
__init[1][9].mcs_type[19] = 45u8;
__init[1][9].mcs_type[20] = 81u8;
__init[1][9].mcs_type[21] = 65u8;
__init[1][9].mcs_type[22] = 77u8;
__init[1][9].mcs_type[23] = 32u8;
__init[1][9].mcs_type[24] = 53u8;
__init[1][9].mcs_type[25] = 47u8;
__init[1][9].mcs_type[26] = 54u8;
__init[1][9].mcs_type[27] = 41u8;
__init[1][9].mcs_type[28] = 32u8;
__init[1][9].mcs_type[29] = 32u8;
__init[1][9].valid = (((1 as i32)) as u8);
__init[1][10].mcs_type[0] = 72u8;
__init[1][10].mcs_type[1] = 69u8;
__init[1][10].mcs_type[2] = 32u8;
__init[1][10].mcs_type[3] = 79u8;
__init[1][10].mcs_type[4] = 70u8;
__init[1][10].mcs_type[5] = 68u8;
__init[1][10].mcs_type[6] = 77u8;
__init[1][10].mcs_type[7] = 65u8;
__init[1][10].mcs_type[8] = 32u8;
__init[1][10].mcs_type[9] = 77u8;
__init[1][10].mcs_type[10] = 67u8;
__init[1][10].mcs_type[11] = 83u8;
__init[1][10].mcs_type[12] = 32u8;
__init[1][10].mcs_type[13] = 49u8;
__init[1][10].mcs_type[14] = 48u8;
__init[1][10].mcs_type[15] = 32u8;
__init[1][10].mcs_type[16] = 40u8;
__init[1][10].mcs_type[17] = 49u8;
__init[1][10].mcs_type[18] = 48u8;
__init[1][10].mcs_type[19] = 50u8;
__init[1][10].mcs_type[20] = 52u8;
__init[1][10].mcs_type[21] = 45u8;
__init[1][10].mcs_type[22] = 81u8;
__init[1][10].mcs_type[23] = 65u8;
__init[1][10].mcs_type[24] = 77u8;
__init[1][10].mcs_type[25] = 32u8;
__init[1][10].mcs_type[26] = 51u8;
__init[1][10].mcs_type[27] = 47u8;
__init[1][10].mcs_type[28] = 52u8;
__init[1][10].mcs_type[29] = 41u8;
__init[1][10].valid = (((1 as i32)) as u8);
__init[1][11].mcs_type[0] = 72u8;
__init[1][11].mcs_type[1] = 69u8;
__init[1][11].mcs_type[2] = 32u8;
__init[1][11].mcs_type[3] = 79u8;
__init[1][11].mcs_type[4] = 70u8;
__init[1][11].mcs_type[5] = 68u8;
__init[1][11].mcs_type[6] = 77u8;
__init[1][11].mcs_type[7] = 65u8;
__init[1][11].mcs_type[8] = 32u8;
__init[1][11].mcs_type[9] = 77u8;
__init[1][11].mcs_type[10] = 67u8;
__init[1][11].mcs_type[11] = 83u8;
__init[1][11].mcs_type[12] = 32u8;
__init[1][11].mcs_type[13] = 49u8;
__init[1][11].mcs_type[14] = 49u8;
__init[1][11].mcs_type[15] = 32u8;
__init[1][11].mcs_type[16] = 40u8;
__init[1][11].mcs_type[17] = 49u8;
__init[1][11].mcs_type[18] = 48u8;
__init[1][11].mcs_type[19] = 50u8;
__init[1][11].mcs_type[20] = 52u8;
__init[1][11].mcs_type[21] = 45u8;
__init[1][11].mcs_type[22] = 81u8;
__init[1][11].mcs_type[23] = 65u8;
__init[1][11].mcs_type[24] = 77u8;
__init[1][11].mcs_type[25] = 32u8;
__init[1][11].mcs_type[26] = 53u8;
__init[1][11].mcs_type[27] = 47u8;
__init[1][11].mcs_type[28] = 54u8;
__init[1][11].mcs_type[29] = 41u8;
__init[1][11].valid = (((1 as i32)) as u8);
__init[1][12].mcs_type[0] = 72u8;
__init[1][12].mcs_type[1] = 69u8;
__init[1][12].mcs_type[2] = 32u8;
__init[1][12].mcs_type[3] = 79u8;
__init[1][12].mcs_type[4] = 70u8;
__init[1][12].mcs_type[5] = 68u8;
__init[1][12].mcs_type[6] = 77u8;
__init[1][12].mcs_type[7] = 65u8;
__init[1][12].mcs_type[8] = 32u8;
__init[1][12].mcs_type[9] = 77u8;
__init[1][12].mcs_type[10] = 67u8;
__init[1][12].mcs_type[11] = 83u8;
__init[1][12].mcs_type[12] = 32u8;
__init[1][12].mcs_type[13] = 49u8;
__init[1][12].mcs_type[14] = 50u8;
__init[1][12].mcs_type[15] = 32u8;
__init[1][12].mcs_type[16] = 40u8;
__init[1][12].mcs_type[17] = 52u8;
__init[1][12].mcs_type[18] = 48u8;
__init[1][12].mcs_type[19] = 57u8;
__init[1][12].mcs_type[20] = 54u8;
__init[1][12].mcs_type[21] = 45u8;
__init[1][12].mcs_type[22] = 81u8;
__init[1][12].mcs_type[23] = 65u8;
__init[1][12].mcs_type[24] = 77u8;
__init[1][12].mcs_type[25] = 32u8;
__init[1][12].mcs_type[26] = 51u8;
__init[1][12].mcs_type[27] = 47u8;
__init[1][12].mcs_type[28] = 52u8;
__init[1][12].mcs_type[29] = 41u8;
__init[1][12].valid = (((1 as i32)) as u8);
__init[1][13].mcs_type[0] = 72u8;
__init[1][13].mcs_type[1] = 69u8;
__init[1][13].mcs_type[2] = 32u8;
__init[1][13].mcs_type[3] = 79u8;
__init[1][13].mcs_type[4] = 70u8;
__init[1][13].mcs_type[5] = 68u8;
__init[1][13].mcs_type[6] = 77u8;
__init[1][13].mcs_type[7] = 65u8;
__init[1][13].mcs_type[8] = 32u8;
__init[1][13].mcs_type[9] = 77u8;
__init[1][13].mcs_type[10] = 67u8;
__init[1][13].mcs_type[11] = 83u8;
__init[1][13].mcs_type[12] = 32u8;
__init[1][13].mcs_type[13] = 49u8;
__init[1][13].mcs_type[14] = 51u8;
__init[1][13].mcs_type[15] = 32u8;
__init[1][13].mcs_type[16] = 40u8;
__init[1][13].mcs_type[17] = 52u8;
__init[1][13].mcs_type[18] = 48u8;
__init[1][13].mcs_type[19] = 57u8;
__init[1][13].mcs_type[20] = 54u8;
__init[1][13].mcs_type[21] = 45u8;
__init[1][13].mcs_type[22] = 81u8;
__init[1][13].mcs_type[23] = 65u8;
__init[1][13].mcs_type[24] = 77u8;
__init[1][13].mcs_type[25] = 32u8;
__init[1][13].mcs_type[26] = 53u8;
__init[1][13].mcs_type[27] = 47u8;
__init[1][13].mcs_type[28] = 54u8;
__init[1][13].mcs_type[29] = 41u8;
__init[1][13].valid = (((1 as i32)) as u8);
__init[1][14].mcs_type[0] = 73u8;
__init[1][14].mcs_type[1] = 78u8;
__init[1][14].mcs_type[2] = 86u8;
__init[1][14].mcs_type[3] = 65u8;
__init[1][14].mcs_type[4] = 76u8;
__init[1][14].mcs_type[5] = 73u8;
__init[1][14].mcs_type[6] = 68u8;
__init[1][14].mcs_type[7] = 32u8;
__init[1][14].valid = (0 as u8);
__init[1][15].mcs_type[0] = 73u8;
__init[1][15].mcs_type[1] = 78u8;
__init[1][15].mcs_type[2] = 86u8;
__init[1][15].mcs_type[3] = 65u8;
__init[1][15].mcs_type[4] = 76u8;
__init[1][15].mcs_type[5] = 73u8;
__init[1][15].mcs_type[6] = 68u8;
__init[1][15].mcs_type[7] = 32u8;
__init[1][15].valid = (0 as u8);
__init[1][16].mcs_type[0] = 73u8;
__init[1][16].mcs_type[1] = 78u8;
__init[1][16].mcs_type[2] = 86u8;
__init[1][16].mcs_type[3] = 65u8;
__init[1][16].mcs_type[4] = 76u8;
__init[1][16].mcs_type[5] = 73u8;
__init[1][16].mcs_type[6] = 68u8;
__init[1][16].mcs_type[7] = 32u8;
__init[1][16].valid = (0 as u8);
__init } };
    pub static dp_mu_be_rate_string: [[cdp_rate_debug; 17]; 2] = unsafe { { let mut __init: [[cdp_rate_debug; 17]; 2] = core::mem::zeroed();
__init[0][0].mcs_type[0] = 69u8;
__init[0][0].mcs_type[1] = 72u8;
__init[0][0].mcs_type[2] = 84u8;
__init[0][0].mcs_type[3] = 32u8;
__init[0][0].mcs_type[4] = 77u8;
__init[0][0].mcs_type[5] = 85u8;
__init[0][0].mcs_type[6] = 45u8;
__init[0][0].mcs_type[7] = 77u8;
__init[0][0].mcs_type[8] = 73u8;
__init[0][0].mcs_type[9] = 77u8;
__init[0][0].mcs_type[10] = 79u8;
__init[0][0].mcs_type[11] = 32u8;
__init[0][0].mcs_type[12] = 77u8;
__init[0][0].mcs_type[13] = 67u8;
__init[0][0].mcs_type[14] = 83u8;
__init[0][0].mcs_type[15] = 32u8;
__init[0][0].mcs_type[16] = 48u8;
__init[0][0].mcs_type[17] = 32u8;
__init[0][0].mcs_type[18] = 40u8;
__init[0][0].mcs_type[19] = 66u8;
__init[0][0].mcs_type[20] = 80u8;
__init[0][0].mcs_type[21] = 83u8;
__init[0][0].mcs_type[22] = 75u8;
__init[0][0].mcs_type[23] = 32u8;
__init[0][0].mcs_type[24] = 49u8;
__init[0][0].mcs_type[25] = 47u8;
__init[0][0].mcs_type[26] = 50u8;
__init[0][0].mcs_type[27] = 41u8;
__init[0][0].mcs_type[28] = 32u8;
__init[0][0].mcs_type[29] = 32u8;
__init[0][0].mcs_type[30] = 32u8;
__init[0][0].mcs_type[31] = 32u8;
__init[0][0].mcs_type[32] = 32u8;
__init[0][0].valid = (((1 as i32)) as u8);
__init[0][1].mcs_type[0] = 69u8;
__init[0][1].mcs_type[1] = 72u8;
__init[0][1].mcs_type[2] = 84u8;
__init[0][1].mcs_type[3] = 32u8;
__init[0][1].mcs_type[4] = 77u8;
__init[0][1].mcs_type[5] = 85u8;
__init[0][1].mcs_type[6] = 45u8;
__init[0][1].mcs_type[7] = 77u8;
__init[0][1].mcs_type[8] = 73u8;
__init[0][1].mcs_type[9] = 77u8;
__init[0][1].mcs_type[10] = 79u8;
__init[0][1].mcs_type[11] = 32u8;
__init[0][1].mcs_type[12] = 77u8;
__init[0][1].mcs_type[13] = 67u8;
__init[0][1].mcs_type[14] = 83u8;
__init[0][1].mcs_type[15] = 32u8;
__init[0][1].mcs_type[16] = 49u8;
__init[0][1].mcs_type[17] = 32u8;
__init[0][1].mcs_type[18] = 40u8;
__init[0][1].mcs_type[19] = 81u8;
__init[0][1].mcs_type[20] = 80u8;
__init[0][1].mcs_type[21] = 83u8;
__init[0][1].mcs_type[22] = 75u8;
__init[0][1].mcs_type[23] = 32u8;
__init[0][1].mcs_type[24] = 49u8;
__init[0][1].mcs_type[25] = 47u8;
__init[0][1].mcs_type[26] = 50u8;
__init[0][1].mcs_type[27] = 41u8;
__init[0][1].mcs_type[28] = 32u8;
__init[0][1].mcs_type[29] = 32u8;
__init[0][1].mcs_type[30] = 32u8;
__init[0][1].mcs_type[31] = 32u8;
__init[0][1].mcs_type[32] = 32u8;
__init[0][1].valid = (((1 as i32)) as u8);
__init[0][2].mcs_type[0] = 69u8;
__init[0][2].mcs_type[1] = 72u8;
__init[0][2].mcs_type[2] = 84u8;
__init[0][2].mcs_type[3] = 32u8;
__init[0][2].mcs_type[4] = 77u8;
__init[0][2].mcs_type[5] = 85u8;
__init[0][2].mcs_type[6] = 45u8;
__init[0][2].mcs_type[7] = 77u8;
__init[0][2].mcs_type[8] = 73u8;
__init[0][2].mcs_type[9] = 77u8;
__init[0][2].mcs_type[10] = 79u8;
__init[0][2].mcs_type[11] = 32u8;
__init[0][2].mcs_type[12] = 77u8;
__init[0][2].mcs_type[13] = 67u8;
__init[0][2].mcs_type[14] = 83u8;
__init[0][2].mcs_type[15] = 32u8;
__init[0][2].mcs_type[16] = 50u8;
__init[0][2].mcs_type[17] = 32u8;
__init[0][2].mcs_type[18] = 40u8;
__init[0][2].mcs_type[19] = 81u8;
__init[0][2].mcs_type[20] = 80u8;
__init[0][2].mcs_type[21] = 83u8;
__init[0][2].mcs_type[22] = 75u8;
__init[0][2].mcs_type[23] = 32u8;
__init[0][2].mcs_type[24] = 51u8;
__init[0][2].mcs_type[25] = 47u8;
__init[0][2].mcs_type[26] = 52u8;
__init[0][2].mcs_type[27] = 41u8;
__init[0][2].mcs_type[28] = 32u8;
__init[0][2].mcs_type[29] = 32u8;
__init[0][2].mcs_type[30] = 32u8;
__init[0][2].mcs_type[31] = 32u8;
__init[0][2].mcs_type[32] = 32u8;
__init[0][2].valid = (((1 as i32)) as u8);
__init[0][3].mcs_type[0] = 69u8;
__init[0][3].mcs_type[1] = 72u8;
__init[0][3].mcs_type[2] = 84u8;
__init[0][3].mcs_type[3] = 32u8;
__init[0][3].mcs_type[4] = 77u8;
__init[0][3].mcs_type[5] = 85u8;
__init[0][3].mcs_type[6] = 45u8;
__init[0][3].mcs_type[7] = 77u8;
__init[0][3].mcs_type[8] = 73u8;
__init[0][3].mcs_type[9] = 77u8;
__init[0][3].mcs_type[10] = 79u8;
__init[0][3].mcs_type[11] = 32u8;
__init[0][3].mcs_type[12] = 77u8;
__init[0][3].mcs_type[13] = 67u8;
__init[0][3].mcs_type[14] = 83u8;
__init[0][3].mcs_type[15] = 32u8;
__init[0][3].mcs_type[16] = 51u8;
__init[0][3].mcs_type[17] = 32u8;
__init[0][3].mcs_type[18] = 40u8;
__init[0][3].mcs_type[19] = 49u8;
__init[0][3].mcs_type[20] = 54u8;
__init[0][3].mcs_type[21] = 45u8;
__init[0][3].mcs_type[22] = 81u8;
__init[0][3].mcs_type[23] = 65u8;
__init[0][3].mcs_type[24] = 77u8;
__init[0][3].mcs_type[25] = 32u8;
__init[0][3].mcs_type[26] = 49u8;
__init[0][3].mcs_type[27] = 47u8;
__init[0][3].mcs_type[28] = 50u8;
__init[0][3].mcs_type[29] = 41u8;
__init[0][3].mcs_type[30] = 32u8;
__init[0][3].mcs_type[31] = 32u8;
__init[0][3].mcs_type[32] = 32u8;
__init[0][3].valid = (((1 as i32)) as u8);
__init[0][4].mcs_type[0] = 69u8;
__init[0][4].mcs_type[1] = 72u8;
__init[0][4].mcs_type[2] = 84u8;
__init[0][4].mcs_type[3] = 32u8;
__init[0][4].mcs_type[4] = 77u8;
__init[0][4].mcs_type[5] = 85u8;
__init[0][4].mcs_type[6] = 45u8;
__init[0][4].mcs_type[7] = 77u8;
__init[0][4].mcs_type[8] = 73u8;
__init[0][4].mcs_type[9] = 77u8;
__init[0][4].mcs_type[10] = 79u8;
__init[0][4].mcs_type[11] = 32u8;
__init[0][4].mcs_type[12] = 77u8;
__init[0][4].mcs_type[13] = 67u8;
__init[0][4].mcs_type[14] = 83u8;
__init[0][4].mcs_type[15] = 32u8;
__init[0][4].mcs_type[16] = 52u8;
__init[0][4].mcs_type[17] = 32u8;
__init[0][4].mcs_type[18] = 40u8;
__init[0][4].mcs_type[19] = 49u8;
__init[0][4].mcs_type[20] = 54u8;
__init[0][4].mcs_type[21] = 45u8;
__init[0][4].mcs_type[22] = 81u8;
__init[0][4].mcs_type[23] = 65u8;
__init[0][4].mcs_type[24] = 77u8;
__init[0][4].mcs_type[25] = 32u8;
__init[0][4].mcs_type[26] = 51u8;
__init[0][4].mcs_type[27] = 47u8;
__init[0][4].mcs_type[28] = 52u8;
__init[0][4].mcs_type[29] = 41u8;
__init[0][4].mcs_type[30] = 32u8;
__init[0][4].mcs_type[31] = 32u8;
__init[0][4].mcs_type[32] = 32u8;
__init[0][4].valid = (((1 as i32)) as u8);
__init[0][5].mcs_type[0] = 69u8;
__init[0][5].mcs_type[1] = 72u8;
__init[0][5].mcs_type[2] = 84u8;
__init[0][5].mcs_type[3] = 32u8;
__init[0][5].mcs_type[4] = 77u8;
__init[0][5].mcs_type[5] = 85u8;
__init[0][5].mcs_type[6] = 45u8;
__init[0][5].mcs_type[7] = 77u8;
__init[0][5].mcs_type[8] = 73u8;
__init[0][5].mcs_type[9] = 77u8;
__init[0][5].mcs_type[10] = 79u8;
__init[0][5].mcs_type[11] = 32u8;
__init[0][5].mcs_type[12] = 77u8;
__init[0][5].mcs_type[13] = 67u8;
__init[0][5].mcs_type[14] = 83u8;
__init[0][5].mcs_type[15] = 32u8;
__init[0][5].mcs_type[16] = 53u8;
__init[0][5].mcs_type[17] = 32u8;
__init[0][5].mcs_type[18] = 40u8;
__init[0][5].mcs_type[19] = 54u8;
__init[0][5].mcs_type[20] = 52u8;
__init[0][5].mcs_type[21] = 45u8;
__init[0][5].mcs_type[22] = 81u8;
__init[0][5].mcs_type[23] = 65u8;
__init[0][5].mcs_type[24] = 77u8;
__init[0][5].mcs_type[25] = 32u8;
__init[0][5].mcs_type[26] = 50u8;
__init[0][5].mcs_type[27] = 47u8;
__init[0][5].mcs_type[28] = 51u8;
__init[0][5].mcs_type[29] = 41u8;
__init[0][5].mcs_type[30] = 32u8;
__init[0][5].mcs_type[31] = 32u8;
__init[0][5].mcs_type[32] = 32u8;
__init[0][5].valid = (((1 as i32)) as u8);
__init[0][6].mcs_type[0] = 69u8;
__init[0][6].mcs_type[1] = 72u8;
__init[0][6].mcs_type[2] = 84u8;
__init[0][6].mcs_type[3] = 32u8;
__init[0][6].mcs_type[4] = 77u8;
__init[0][6].mcs_type[5] = 85u8;
__init[0][6].mcs_type[6] = 45u8;
__init[0][6].mcs_type[7] = 77u8;
__init[0][6].mcs_type[8] = 73u8;
__init[0][6].mcs_type[9] = 77u8;
__init[0][6].mcs_type[10] = 79u8;
__init[0][6].mcs_type[11] = 32u8;
__init[0][6].mcs_type[12] = 77u8;
__init[0][6].mcs_type[13] = 67u8;
__init[0][6].mcs_type[14] = 83u8;
__init[0][6].mcs_type[15] = 32u8;
__init[0][6].mcs_type[16] = 54u8;
__init[0][6].mcs_type[17] = 32u8;
__init[0][6].mcs_type[18] = 40u8;
__init[0][6].mcs_type[19] = 54u8;
__init[0][6].mcs_type[20] = 52u8;
__init[0][6].mcs_type[21] = 45u8;
__init[0][6].mcs_type[22] = 81u8;
__init[0][6].mcs_type[23] = 65u8;
__init[0][6].mcs_type[24] = 77u8;
__init[0][6].mcs_type[25] = 32u8;
__init[0][6].mcs_type[26] = 51u8;
__init[0][6].mcs_type[27] = 47u8;
__init[0][6].mcs_type[28] = 52u8;
__init[0][6].mcs_type[29] = 41u8;
__init[0][6].mcs_type[30] = 32u8;
__init[0][6].mcs_type[31] = 32u8;
__init[0][6].mcs_type[32] = 32u8;
__init[0][6].valid = (((1 as i32)) as u8);
__init[0][7].mcs_type[0] = 69u8;
__init[0][7].mcs_type[1] = 72u8;
__init[0][7].mcs_type[2] = 84u8;
__init[0][7].mcs_type[3] = 32u8;
__init[0][7].mcs_type[4] = 77u8;
__init[0][7].mcs_type[5] = 85u8;
__init[0][7].mcs_type[6] = 45u8;
__init[0][7].mcs_type[7] = 77u8;
__init[0][7].mcs_type[8] = 73u8;
__init[0][7].mcs_type[9] = 77u8;
__init[0][7].mcs_type[10] = 79u8;
__init[0][7].mcs_type[11] = 32u8;
__init[0][7].mcs_type[12] = 77u8;
__init[0][7].mcs_type[13] = 67u8;
__init[0][7].mcs_type[14] = 83u8;
__init[0][7].mcs_type[15] = 32u8;
__init[0][7].mcs_type[16] = 55u8;
__init[0][7].mcs_type[17] = 32u8;
__init[0][7].mcs_type[18] = 40u8;
__init[0][7].mcs_type[19] = 54u8;
__init[0][7].mcs_type[20] = 52u8;
__init[0][7].mcs_type[21] = 45u8;
__init[0][7].mcs_type[22] = 81u8;
__init[0][7].mcs_type[23] = 65u8;
__init[0][7].mcs_type[24] = 77u8;
__init[0][7].mcs_type[25] = 32u8;
__init[0][7].mcs_type[26] = 53u8;
__init[0][7].mcs_type[27] = 47u8;
__init[0][7].mcs_type[28] = 54u8;
__init[0][7].mcs_type[29] = 41u8;
__init[0][7].mcs_type[30] = 32u8;
__init[0][7].mcs_type[31] = 32u8;
__init[0][7].mcs_type[32] = 32u8;
__init[0][7].valid = (((1 as i32)) as u8);
__init[0][8].mcs_type[0] = 69u8;
__init[0][8].mcs_type[1] = 72u8;
__init[0][8].mcs_type[2] = 84u8;
__init[0][8].mcs_type[3] = 32u8;
__init[0][8].mcs_type[4] = 77u8;
__init[0][8].mcs_type[5] = 85u8;
__init[0][8].mcs_type[6] = 45u8;
__init[0][8].mcs_type[7] = 77u8;
__init[0][8].mcs_type[8] = 73u8;
__init[0][8].mcs_type[9] = 77u8;
__init[0][8].mcs_type[10] = 79u8;
__init[0][8].mcs_type[11] = 32u8;
__init[0][8].mcs_type[12] = 77u8;
__init[0][8].mcs_type[13] = 67u8;
__init[0][8].mcs_type[14] = 83u8;
__init[0][8].mcs_type[15] = 32u8;
__init[0][8].mcs_type[16] = 56u8;
__init[0][8].mcs_type[17] = 32u8;
__init[0][8].mcs_type[18] = 40u8;
__init[0][8].mcs_type[19] = 50u8;
__init[0][8].mcs_type[20] = 53u8;
__init[0][8].mcs_type[21] = 54u8;
__init[0][8].mcs_type[22] = 45u8;
__init[0][8].mcs_type[23] = 81u8;
__init[0][8].mcs_type[24] = 65u8;
__init[0][8].mcs_type[25] = 77u8;
__init[0][8].mcs_type[26] = 32u8;
__init[0][8].mcs_type[27] = 51u8;
__init[0][8].mcs_type[28] = 47u8;
__init[0][8].mcs_type[29] = 52u8;
__init[0][8].mcs_type[30] = 41u8;
__init[0][8].mcs_type[31] = 32u8;
__init[0][8].mcs_type[32] = 32u8;
__init[0][8].valid = (((1 as i32)) as u8);
__init[0][9].mcs_type[0] = 69u8;
__init[0][9].mcs_type[1] = 72u8;
__init[0][9].mcs_type[2] = 84u8;
__init[0][9].mcs_type[3] = 32u8;
__init[0][9].mcs_type[4] = 77u8;
__init[0][9].mcs_type[5] = 85u8;
__init[0][9].mcs_type[6] = 45u8;
__init[0][9].mcs_type[7] = 77u8;
__init[0][9].mcs_type[8] = 73u8;
__init[0][9].mcs_type[9] = 77u8;
__init[0][9].mcs_type[10] = 79u8;
__init[0][9].mcs_type[11] = 32u8;
__init[0][9].mcs_type[12] = 77u8;
__init[0][9].mcs_type[13] = 67u8;
__init[0][9].mcs_type[14] = 83u8;
__init[0][9].mcs_type[15] = 32u8;
__init[0][9].mcs_type[16] = 57u8;
__init[0][9].mcs_type[17] = 32u8;
__init[0][9].mcs_type[18] = 40u8;
__init[0][9].mcs_type[19] = 50u8;
__init[0][9].mcs_type[20] = 53u8;
__init[0][9].mcs_type[21] = 54u8;
__init[0][9].mcs_type[22] = 45u8;
__init[0][9].mcs_type[23] = 81u8;
__init[0][9].mcs_type[24] = 65u8;
__init[0][9].mcs_type[25] = 77u8;
__init[0][9].mcs_type[26] = 32u8;
__init[0][9].mcs_type[27] = 53u8;
__init[0][9].mcs_type[28] = 47u8;
__init[0][9].mcs_type[29] = 54u8;
__init[0][9].mcs_type[30] = 41u8;
__init[0][9].mcs_type[31] = 32u8;
__init[0][9].mcs_type[32] = 32u8;
__init[0][9].valid = (((1 as i32)) as u8);
__init[0][10].mcs_type[0] = 69u8;
__init[0][10].mcs_type[1] = 72u8;
__init[0][10].mcs_type[2] = 84u8;
__init[0][10].mcs_type[3] = 32u8;
__init[0][10].mcs_type[4] = 77u8;
__init[0][10].mcs_type[5] = 85u8;
__init[0][10].mcs_type[6] = 45u8;
__init[0][10].mcs_type[7] = 77u8;
__init[0][10].mcs_type[8] = 73u8;
__init[0][10].mcs_type[9] = 77u8;
__init[0][10].mcs_type[10] = 79u8;
__init[0][10].mcs_type[11] = 32u8;
__init[0][10].mcs_type[12] = 77u8;
__init[0][10].mcs_type[13] = 67u8;
__init[0][10].mcs_type[14] = 83u8;
__init[0][10].mcs_type[15] = 32u8;
__init[0][10].mcs_type[16] = 49u8;
__init[0][10].mcs_type[17] = 48u8;
__init[0][10].mcs_type[18] = 32u8;
__init[0][10].mcs_type[19] = 40u8;
__init[0][10].mcs_type[20] = 49u8;
__init[0][10].mcs_type[21] = 48u8;
__init[0][10].mcs_type[22] = 50u8;
__init[0][10].mcs_type[23] = 52u8;
__init[0][10].mcs_type[24] = 45u8;
__init[0][10].mcs_type[25] = 81u8;
__init[0][10].mcs_type[26] = 65u8;
__init[0][10].mcs_type[27] = 77u8;
__init[0][10].mcs_type[28] = 32u8;
__init[0][10].mcs_type[29] = 51u8;
__init[0][10].mcs_type[30] = 47u8;
__init[0][10].mcs_type[31] = 52u8;
__init[0][10].mcs_type[32] = 41u8;
__init[0][10].valid = (((1 as i32)) as u8);
__init[0][11].mcs_type[0] = 69u8;
__init[0][11].mcs_type[1] = 72u8;
__init[0][11].mcs_type[2] = 84u8;
__init[0][11].mcs_type[3] = 32u8;
__init[0][11].mcs_type[4] = 77u8;
__init[0][11].mcs_type[5] = 85u8;
__init[0][11].mcs_type[6] = 45u8;
__init[0][11].mcs_type[7] = 77u8;
__init[0][11].mcs_type[8] = 73u8;
__init[0][11].mcs_type[9] = 77u8;
__init[0][11].mcs_type[10] = 79u8;
__init[0][11].mcs_type[11] = 32u8;
__init[0][11].mcs_type[12] = 77u8;
__init[0][11].mcs_type[13] = 67u8;
__init[0][11].mcs_type[14] = 83u8;
__init[0][11].mcs_type[15] = 32u8;
__init[0][11].mcs_type[16] = 49u8;
__init[0][11].mcs_type[17] = 49u8;
__init[0][11].mcs_type[18] = 32u8;
__init[0][11].mcs_type[19] = 40u8;
__init[0][11].mcs_type[20] = 49u8;
__init[0][11].mcs_type[21] = 48u8;
__init[0][11].mcs_type[22] = 50u8;
__init[0][11].mcs_type[23] = 52u8;
__init[0][11].mcs_type[24] = 45u8;
__init[0][11].mcs_type[25] = 81u8;
__init[0][11].mcs_type[26] = 65u8;
__init[0][11].mcs_type[27] = 77u8;
__init[0][11].mcs_type[28] = 32u8;
__init[0][11].mcs_type[29] = 53u8;
__init[0][11].mcs_type[30] = 47u8;
__init[0][11].mcs_type[31] = 54u8;
__init[0][11].mcs_type[32] = 41u8;
__init[0][11].valid = (((1 as i32)) as u8);
__init[0][12].mcs_type[0] = 69u8;
__init[0][12].mcs_type[1] = 72u8;
__init[0][12].mcs_type[2] = 84u8;
__init[0][12].mcs_type[3] = 32u8;
__init[0][12].mcs_type[4] = 77u8;
__init[0][12].mcs_type[5] = 85u8;
__init[0][12].mcs_type[6] = 45u8;
__init[0][12].mcs_type[7] = 77u8;
__init[0][12].mcs_type[8] = 73u8;
__init[0][12].mcs_type[9] = 77u8;
__init[0][12].mcs_type[10] = 79u8;
__init[0][12].mcs_type[11] = 32u8;
__init[0][12].mcs_type[12] = 77u8;
__init[0][12].mcs_type[13] = 67u8;
__init[0][12].mcs_type[14] = 83u8;
__init[0][12].mcs_type[15] = 32u8;
__init[0][12].mcs_type[16] = 49u8;
__init[0][12].mcs_type[17] = 50u8;
__init[0][12].mcs_type[18] = 32u8;
__init[0][12].mcs_type[19] = 40u8;
__init[0][12].mcs_type[20] = 52u8;
__init[0][12].mcs_type[21] = 48u8;
__init[0][12].mcs_type[22] = 57u8;
__init[0][12].mcs_type[23] = 54u8;
__init[0][12].mcs_type[24] = 45u8;
__init[0][12].mcs_type[25] = 81u8;
__init[0][12].mcs_type[26] = 65u8;
__init[0][12].mcs_type[27] = 77u8;
__init[0][12].mcs_type[28] = 32u8;
__init[0][12].mcs_type[29] = 51u8;
__init[0][12].mcs_type[30] = 47u8;
__init[0][12].mcs_type[31] = 52u8;
__init[0][12].mcs_type[32] = 41u8;
__init[0][12].valid = (((1 as i32)) as u8);
__init[0][13].mcs_type[0] = 69u8;
__init[0][13].mcs_type[1] = 72u8;
__init[0][13].mcs_type[2] = 84u8;
__init[0][13].mcs_type[3] = 32u8;
__init[0][13].mcs_type[4] = 77u8;
__init[0][13].mcs_type[5] = 85u8;
__init[0][13].mcs_type[6] = 45u8;
__init[0][13].mcs_type[7] = 77u8;
__init[0][13].mcs_type[8] = 73u8;
__init[0][13].mcs_type[9] = 77u8;
__init[0][13].mcs_type[10] = 79u8;
__init[0][13].mcs_type[11] = 32u8;
__init[0][13].mcs_type[12] = 77u8;
__init[0][13].mcs_type[13] = 67u8;
__init[0][13].mcs_type[14] = 83u8;
__init[0][13].mcs_type[15] = 32u8;
__init[0][13].mcs_type[16] = 49u8;
__init[0][13].mcs_type[17] = 51u8;
__init[0][13].mcs_type[18] = 32u8;
__init[0][13].mcs_type[19] = 40u8;
__init[0][13].mcs_type[20] = 52u8;
__init[0][13].mcs_type[21] = 48u8;
__init[0][13].mcs_type[22] = 57u8;
__init[0][13].mcs_type[23] = 54u8;
__init[0][13].mcs_type[24] = 45u8;
__init[0][13].mcs_type[25] = 81u8;
__init[0][13].mcs_type[26] = 65u8;
__init[0][13].mcs_type[27] = 77u8;
__init[0][13].mcs_type[28] = 32u8;
__init[0][13].mcs_type[29] = 53u8;
__init[0][13].mcs_type[30] = 47u8;
__init[0][13].mcs_type[31] = 54u8;
__init[0][13].mcs_type[32] = 41u8;
__init[0][13].valid = (((1 as i32)) as u8);
__init[0][14].mcs_type[0] = 69u8;
__init[0][14].mcs_type[1] = 72u8;
__init[0][14].mcs_type[2] = 84u8;
__init[0][14].mcs_type[3] = 32u8;
__init[0][14].mcs_type[4] = 77u8;
__init[0][14].mcs_type[5] = 85u8;
__init[0][14].mcs_type[6] = 45u8;
__init[0][14].mcs_type[7] = 77u8;
__init[0][14].mcs_type[8] = 73u8;
__init[0][14].mcs_type[9] = 77u8;
__init[0][14].mcs_type[10] = 79u8;
__init[0][14].mcs_type[11] = 32u8;
__init[0][14].mcs_type[12] = 77u8;
__init[0][14].mcs_type[13] = 67u8;
__init[0][14].mcs_type[14] = 83u8;
__init[0][14].mcs_type[15] = 32u8;
__init[0][14].mcs_type[16] = 49u8;
__init[0][14].mcs_type[17] = 52u8;
__init[0][14].mcs_type[18] = 32u8;
__init[0][14].mcs_type[19] = 40u8;
__init[0][14].mcs_type[20] = 66u8;
__init[0][14].mcs_type[21] = 80u8;
__init[0][14].mcs_type[22] = 83u8;
__init[0][14].mcs_type[23] = 75u8;
__init[0][14].mcs_type[24] = 45u8;
__init[0][14].mcs_type[25] = 68u8;
__init[0][14].mcs_type[26] = 67u8;
__init[0][14].mcs_type[27] = 77u8;
__init[0][14].mcs_type[28] = 32u8;
__init[0][14].mcs_type[29] = 49u8;
__init[0][14].mcs_type[30] = 47u8;
__init[0][14].mcs_type[31] = 50u8;
__init[0][14].mcs_type[32] = 41u8;
__init[0][14].valid = (((1 as i32)) as u8);
__init[0][15].mcs_type[0] = 69u8;
__init[0][15].mcs_type[1] = 72u8;
__init[0][15].mcs_type[2] = 84u8;
__init[0][15].mcs_type[3] = 32u8;
__init[0][15].mcs_type[4] = 77u8;
__init[0][15].mcs_type[5] = 85u8;
__init[0][15].mcs_type[6] = 45u8;
__init[0][15].mcs_type[7] = 77u8;
__init[0][15].mcs_type[8] = 73u8;
__init[0][15].mcs_type[9] = 77u8;
__init[0][15].mcs_type[10] = 79u8;
__init[0][15].mcs_type[11] = 32u8;
__init[0][15].mcs_type[12] = 77u8;
__init[0][15].mcs_type[13] = 67u8;
__init[0][15].mcs_type[14] = 83u8;
__init[0][15].mcs_type[15] = 32u8;
__init[0][15].mcs_type[16] = 49u8;
__init[0][15].mcs_type[17] = 53u8;
__init[0][15].mcs_type[18] = 32u8;
__init[0][15].mcs_type[19] = 40u8;
__init[0][15].mcs_type[20] = 66u8;
__init[0][15].mcs_type[21] = 80u8;
__init[0][15].mcs_type[22] = 83u8;
__init[0][15].mcs_type[23] = 75u8;
__init[0][15].mcs_type[24] = 45u8;
__init[0][15].mcs_type[25] = 68u8;
__init[0][15].mcs_type[26] = 67u8;
__init[0][15].mcs_type[27] = 77u8;
__init[0][15].mcs_type[28] = 32u8;
__init[0][15].mcs_type[29] = 49u8;
__init[0][15].mcs_type[30] = 47u8;
__init[0][15].mcs_type[31] = 50u8;
__init[0][15].mcs_type[32] = 41u8;
__init[0][15].valid = (((1 as i32)) as u8);
__init[0][16].mcs_type[0] = 73u8;
__init[0][16].mcs_type[1] = 78u8;
__init[0][16].mcs_type[2] = 86u8;
__init[0][16].mcs_type[3] = 65u8;
__init[0][16].mcs_type[4] = 76u8;
__init[0][16].mcs_type[5] = 73u8;
__init[0][16].mcs_type[6] = 68u8;
__init[0][16].mcs_type[7] = 32u8;
__init[0][16].valid = (0 as u8);
__init[1][0].mcs_type[0] = 69u8;
__init[1][0].mcs_type[1] = 72u8;
__init[1][0].mcs_type[2] = 84u8;
__init[1][0].mcs_type[3] = 32u8;
__init[1][0].mcs_type[4] = 79u8;
__init[1][0].mcs_type[5] = 70u8;
__init[1][0].mcs_type[6] = 68u8;
__init[1][0].mcs_type[7] = 77u8;
__init[1][0].mcs_type[8] = 65u8;
__init[1][0].mcs_type[9] = 32u8;
__init[1][0].mcs_type[10] = 77u8;
__init[1][0].mcs_type[11] = 67u8;
__init[1][0].mcs_type[12] = 83u8;
__init[1][0].mcs_type[13] = 32u8;
__init[1][0].mcs_type[14] = 48u8;
__init[1][0].mcs_type[15] = 32u8;
__init[1][0].mcs_type[16] = 40u8;
__init[1][0].mcs_type[17] = 66u8;
__init[1][0].mcs_type[18] = 80u8;
__init[1][0].mcs_type[19] = 83u8;
__init[1][0].mcs_type[20] = 75u8;
__init[1][0].mcs_type[21] = 32u8;
__init[1][0].mcs_type[22] = 49u8;
__init[1][0].mcs_type[23] = 47u8;
__init[1][0].mcs_type[24] = 50u8;
__init[1][0].mcs_type[25] = 41u8;
__init[1][0].mcs_type[26] = 32u8;
__init[1][0].mcs_type[27] = 32u8;
__init[1][0].mcs_type[28] = 32u8;
__init[1][0].mcs_type[29] = 32u8;
__init[1][0].mcs_type[30] = 32u8;
__init[1][0].valid = (((1 as i32)) as u8);
__init[1][1].mcs_type[0] = 69u8;
__init[1][1].mcs_type[1] = 72u8;
__init[1][1].mcs_type[2] = 84u8;
__init[1][1].mcs_type[3] = 32u8;
__init[1][1].mcs_type[4] = 79u8;
__init[1][1].mcs_type[5] = 70u8;
__init[1][1].mcs_type[6] = 68u8;
__init[1][1].mcs_type[7] = 77u8;
__init[1][1].mcs_type[8] = 65u8;
__init[1][1].mcs_type[9] = 32u8;
__init[1][1].mcs_type[10] = 77u8;
__init[1][1].mcs_type[11] = 67u8;
__init[1][1].mcs_type[12] = 83u8;
__init[1][1].mcs_type[13] = 32u8;
__init[1][1].mcs_type[14] = 49u8;
__init[1][1].mcs_type[15] = 32u8;
__init[1][1].mcs_type[16] = 40u8;
__init[1][1].mcs_type[17] = 81u8;
__init[1][1].mcs_type[18] = 80u8;
__init[1][1].mcs_type[19] = 83u8;
__init[1][1].mcs_type[20] = 75u8;
__init[1][1].mcs_type[21] = 32u8;
__init[1][1].mcs_type[22] = 49u8;
__init[1][1].mcs_type[23] = 47u8;
__init[1][1].mcs_type[24] = 50u8;
__init[1][1].mcs_type[25] = 41u8;
__init[1][1].mcs_type[26] = 32u8;
__init[1][1].mcs_type[27] = 32u8;
__init[1][1].mcs_type[28] = 32u8;
__init[1][1].mcs_type[29] = 32u8;
__init[1][1].mcs_type[30] = 32u8;
__init[1][1].valid = (((1 as i32)) as u8);
__init[1][2].mcs_type[0] = 69u8;
__init[1][2].mcs_type[1] = 72u8;
__init[1][2].mcs_type[2] = 84u8;
__init[1][2].mcs_type[3] = 32u8;
__init[1][2].mcs_type[4] = 79u8;
__init[1][2].mcs_type[5] = 70u8;
__init[1][2].mcs_type[6] = 68u8;
__init[1][2].mcs_type[7] = 77u8;
__init[1][2].mcs_type[8] = 65u8;
__init[1][2].mcs_type[9] = 32u8;
__init[1][2].mcs_type[10] = 77u8;
__init[1][2].mcs_type[11] = 67u8;
__init[1][2].mcs_type[12] = 83u8;
__init[1][2].mcs_type[13] = 32u8;
__init[1][2].mcs_type[14] = 50u8;
__init[1][2].mcs_type[15] = 32u8;
__init[1][2].mcs_type[16] = 40u8;
__init[1][2].mcs_type[17] = 81u8;
__init[1][2].mcs_type[18] = 80u8;
__init[1][2].mcs_type[19] = 83u8;
__init[1][2].mcs_type[20] = 75u8;
__init[1][2].mcs_type[21] = 32u8;
__init[1][2].mcs_type[22] = 51u8;
__init[1][2].mcs_type[23] = 47u8;
__init[1][2].mcs_type[24] = 52u8;
__init[1][2].mcs_type[25] = 41u8;
__init[1][2].mcs_type[26] = 32u8;
__init[1][2].mcs_type[27] = 32u8;
__init[1][2].mcs_type[28] = 32u8;
__init[1][2].mcs_type[29] = 32u8;
__init[1][2].mcs_type[30] = 32u8;
__init[1][2].valid = (((1 as i32)) as u8);
__init[1][3].mcs_type[0] = 69u8;
__init[1][3].mcs_type[1] = 72u8;
__init[1][3].mcs_type[2] = 84u8;
__init[1][3].mcs_type[3] = 32u8;
__init[1][3].mcs_type[4] = 79u8;
__init[1][3].mcs_type[5] = 70u8;
__init[1][3].mcs_type[6] = 68u8;
__init[1][3].mcs_type[7] = 77u8;
__init[1][3].mcs_type[8] = 65u8;
__init[1][3].mcs_type[9] = 32u8;
__init[1][3].mcs_type[10] = 77u8;
__init[1][3].mcs_type[11] = 67u8;
__init[1][3].mcs_type[12] = 83u8;
__init[1][3].mcs_type[13] = 32u8;
__init[1][3].mcs_type[14] = 51u8;
__init[1][3].mcs_type[15] = 32u8;
__init[1][3].mcs_type[16] = 40u8;
__init[1][3].mcs_type[17] = 49u8;
__init[1][3].mcs_type[18] = 54u8;
__init[1][3].mcs_type[19] = 45u8;
__init[1][3].mcs_type[20] = 81u8;
__init[1][3].mcs_type[21] = 65u8;
__init[1][3].mcs_type[22] = 77u8;
__init[1][3].mcs_type[23] = 32u8;
__init[1][3].mcs_type[24] = 49u8;
__init[1][3].mcs_type[25] = 47u8;
__init[1][3].mcs_type[26] = 50u8;
__init[1][3].mcs_type[27] = 41u8;
__init[1][3].mcs_type[28] = 32u8;
__init[1][3].mcs_type[29] = 32u8;
__init[1][3].mcs_type[30] = 32u8;
__init[1][3].valid = (((1 as i32)) as u8);
__init[1][4].mcs_type[0] = 69u8;
__init[1][4].mcs_type[1] = 72u8;
__init[1][4].mcs_type[2] = 84u8;
__init[1][4].mcs_type[3] = 32u8;
__init[1][4].mcs_type[4] = 79u8;
__init[1][4].mcs_type[5] = 70u8;
__init[1][4].mcs_type[6] = 68u8;
__init[1][4].mcs_type[7] = 77u8;
__init[1][4].mcs_type[8] = 65u8;
__init[1][4].mcs_type[9] = 32u8;
__init[1][4].mcs_type[10] = 77u8;
__init[1][4].mcs_type[11] = 67u8;
__init[1][4].mcs_type[12] = 83u8;
__init[1][4].mcs_type[13] = 32u8;
__init[1][4].mcs_type[14] = 52u8;
__init[1][4].mcs_type[15] = 32u8;
__init[1][4].mcs_type[16] = 40u8;
__init[1][4].mcs_type[17] = 49u8;
__init[1][4].mcs_type[18] = 54u8;
__init[1][4].mcs_type[19] = 45u8;
__init[1][4].mcs_type[20] = 81u8;
__init[1][4].mcs_type[21] = 65u8;
__init[1][4].mcs_type[22] = 77u8;
__init[1][4].mcs_type[23] = 32u8;
__init[1][4].mcs_type[24] = 51u8;
__init[1][4].mcs_type[25] = 47u8;
__init[1][4].mcs_type[26] = 52u8;
__init[1][4].mcs_type[27] = 41u8;
__init[1][4].mcs_type[28] = 32u8;
__init[1][4].mcs_type[29] = 32u8;
__init[1][4].mcs_type[30] = 32u8;
__init[1][4].valid = (((1 as i32)) as u8);
__init[1][5].mcs_type[0] = 69u8;
__init[1][5].mcs_type[1] = 72u8;
__init[1][5].mcs_type[2] = 84u8;
__init[1][5].mcs_type[3] = 32u8;
__init[1][5].mcs_type[4] = 79u8;
__init[1][5].mcs_type[5] = 70u8;
__init[1][5].mcs_type[6] = 68u8;
__init[1][5].mcs_type[7] = 77u8;
__init[1][5].mcs_type[8] = 65u8;
__init[1][5].mcs_type[9] = 32u8;
__init[1][5].mcs_type[10] = 77u8;
__init[1][5].mcs_type[11] = 67u8;
__init[1][5].mcs_type[12] = 83u8;
__init[1][5].mcs_type[13] = 32u8;
__init[1][5].mcs_type[14] = 53u8;
__init[1][5].mcs_type[15] = 32u8;
__init[1][5].mcs_type[16] = 40u8;
__init[1][5].mcs_type[17] = 54u8;
__init[1][5].mcs_type[18] = 52u8;
__init[1][5].mcs_type[19] = 45u8;
__init[1][5].mcs_type[20] = 81u8;
__init[1][5].mcs_type[21] = 65u8;
__init[1][5].mcs_type[22] = 77u8;
__init[1][5].mcs_type[23] = 32u8;
__init[1][5].mcs_type[24] = 50u8;
__init[1][5].mcs_type[25] = 47u8;
__init[1][5].mcs_type[26] = 51u8;
__init[1][5].mcs_type[27] = 41u8;
__init[1][5].mcs_type[28] = 32u8;
__init[1][5].mcs_type[29] = 32u8;
__init[1][5].mcs_type[30] = 32u8;
__init[1][5].valid = (((1 as i32)) as u8);
__init[1][6].mcs_type[0] = 69u8;
__init[1][6].mcs_type[1] = 72u8;
__init[1][6].mcs_type[2] = 84u8;
__init[1][6].mcs_type[3] = 32u8;
__init[1][6].mcs_type[4] = 79u8;
__init[1][6].mcs_type[5] = 70u8;
__init[1][6].mcs_type[6] = 68u8;
__init[1][6].mcs_type[7] = 77u8;
__init[1][6].mcs_type[8] = 65u8;
__init[1][6].mcs_type[9] = 32u8;
__init[1][6].mcs_type[10] = 77u8;
__init[1][6].mcs_type[11] = 67u8;
__init[1][6].mcs_type[12] = 83u8;
__init[1][6].mcs_type[13] = 32u8;
__init[1][6].mcs_type[14] = 54u8;
__init[1][6].mcs_type[15] = 32u8;
__init[1][6].mcs_type[16] = 40u8;
__init[1][6].mcs_type[17] = 54u8;
__init[1][6].mcs_type[18] = 52u8;
__init[1][6].mcs_type[19] = 45u8;
__init[1][6].mcs_type[20] = 81u8;
__init[1][6].mcs_type[21] = 65u8;
__init[1][6].mcs_type[22] = 77u8;
__init[1][6].mcs_type[23] = 32u8;
__init[1][6].mcs_type[24] = 51u8;
__init[1][6].mcs_type[25] = 47u8;
__init[1][6].mcs_type[26] = 52u8;
__init[1][6].mcs_type[27] = 41u8;
__init[1][6].mcs_type[28] = 32u8;
__init[1][6].mcs_type[29] = 32u8;
__init[1][6].mcs_type[30] = 32u8;
__init[1][6].valid = (((1 as i32)) as u8);
__init[1][7].mcs_type[0] = 69u8;
__init[1][7].mcs_type[1] = 72u8;
__init[1][7].mcs_type[2] = 84u8;
__init[1][7].mcs_type[3] = 32u8;
__init[1][7].mcs_type[4] = 79u8;
__init[1][7].mcs_type[5] = 70u8;
__init[1][7].mcs_type[6] = 68u8;
__init[1][7].mcs_type[7] = 77u8;
__init[1][7].mcs_type[8] = 65u8;
__init[1][7].mcs_type[9] = 32u8;
__init[1][7].mcs_type[10] = 77u8;
__init[1][7].mcs_type[11] = 67u8;
__init[1][7].mcs_type[12] = 83u8;
__init[1][7].mcs_type[13] = 32u8;
__init[1][7].mcs_type[14] = 55u8;
__init[1][7].mcs_type[15] = 32u8;
__init[1][7].mcs_type[16] = 40u8;
__init[1][7].mcs_type[17] = 54u8;
__init[1][7].mcs_type[18] = 52u8;
__init[1][7].mcs_type[19] = 45u8;
__init[1][7].mcs_type[20] = 81u8;
__init[1][7].mcs_type[21] = 65u8;
__init[1][7].mcs_type[22] = 77u8;
__init[1][7].mcs_type[23] = 32u8;
__init[1][7].mcs_type[24] = 53u8;
__init[1][7].mcs_type[25] = 47u8;
__init[1][7].mcs_type[26] = 54u8;
__init[1][7].mcs_type[27] = 41u8;
__init[1][7].mcs_type[28] = 32u8;
__init[1][7].mcs_type[29] = 32u8;
__init[1][7].mcs_type[30] = 32u8;
__init[1][7].valid = (((1 as i32)) as u8);
__init[1][8].mcs_type[0] = 69u8;
__init[1][8].mcs_type[1] = 72u8;
__init[1][8].mcs_type[2] = 84u8;
__init[1][8].mcs_type[3] = 32u8;
__init[1][8].mcs_type[4] = 79u8;
__init[1][8].mcs_type[5] = 70u8;
__init[1][8].mcs_type[6] = 68u8;
__init[1][8].mcs_type[7] = 77u8;
__init[1][8].mcs_type[8] = 65u8;
__init[1][8].mcs_type[9] = 32u8;
__init[1][8].mcs_type[10] = 77u8;
__init[1][8].mcs_type[11] = 67u8;
__init[1][8].mcs_type[12] = 83u8;
__init[1][8].mcs_type[13] = 32u8;
__init[1][8].mcs_type[14] = 56u8;
__init[1][8].mcs_type[15] = 32u8;
__init[1][8].mcs_type[16] = 40u8;
__init[1][8].mcs_type[17] = 50u8;
__init[1][8].mcs_type[18] = 53u8;
__init[1][8].mcs_type[19] = 54u8;
__init[1][8].mcs_type[20] = 45u8;
__init[1][8].mcs_type[21] = 81u8;
__init[1][8].mcs_type[22] = 65u8;
__init[1][8].mcs_type[23] = 77u8;
__init[1][8].mcs_type[24] = 32u8;
__init[1][8].mcs_type[25] = 51u8;
__init[1][8].mcs_type[26] = 47u8;
__init[1][8].mcs_type[27] = 52u8;
__init[1][8].mcs_type[28] = 41u8;
__init[1][8].mcs_type[29] = 32u8;
__init[1][8].mcs_type[30] = 32u8;
__init[1][8].valid = (((1 as i32)) as u8);
__init[1][9].mcs_type[0] = 69u8;
__init[1][9].mcs_type[1] = 72u8;
__init[1][9].mcs_type[2] = 84u8;
__init[1][9].mcs_type[3] = 32u8;
__init[1][9].mcs_type[4] = 79u8;
__init[1][9].mcs_type[5] = 70u8;
__init[1][9].mcs_type[6] = 68u8;
__init[1][9].mcs_type[7] = 77u8;
__init[1][9].mcs_type[8] = 65u8;
__init[1][9].mcs_type[9] = 32u8;
__init[1][9].mcs_type[10] = 77u8;
__init[1][9].mcs_type[11] = 67u8;
__init[1][9].mcs_type[12] = 83u8;
__init[1][9].mcs_type[13] = 32u8;
__init[1][9].mcs_type[14] = 57u8;
__init[1][9].mcs_type[15] = 32u8;
__init[1][9].mcs_type[16] = 40u8;
__init[1][9].mcs_type[17] = 50u8;
__init[1][9].mcs_type[18] = 53u8;
__init[1][9].mcs_type[19] = 54u8;
__init[1][9].mcs_type[20] = 45u8;
__init[1][9].mcs_type[21] = 81u8;
__init[1][9].mcs_type[22] = 65u8;
__init[1][9].mcs_type[23] = 77u8;
__init[1][9].mcs_type[24] = 32u8;
__init[1][9].mcs_type[25] = 53u8;
__init[1][9].mcs_type[26] = 47u8;
__init[1][9].mcs_type[27] = 54u8;
__init[1][9].mcs_type[28] = 41u8;
__init[1][9].mcs_type[29] = 32u8;
__init[1][9].mcs_type[30] = 32u8;
__init[1][9].valid = (((1 as i32)) as u8);
__init[1][10].mcs_type[0] = 69u8;
__init[1][10].mcs_type[1] = 72u8;
__init[1][10].mcs_type[2] = 84u8;
__init[1][10].mcs_type[3] = 32u8;
__init[1][10].mcs_type[4] = 79u8;
__init[1][10].mcs_type[5] = 70u8;
__init[1][10].mcs_type[6] = 68u8;
__init[1][10].mcs_type[7] = 77u8;
__init[1][10].mcs_type[8] = 65u8;
__init[1][10].mcs_type[9] = 32u8;
__init[1][10].mcs_type[10] = 77u8;
__init[1][10].mcs_type[11] = 67u8;
__init[1][10].mcs_type[12] = 83u8;
__init[1][10].mcs_type[13] = 32u8;
__init[1][10].mcs_type[14] = 49u8;
__init[1][10].mcs_type[15] = 48u8;
__init[1][10].mcs_type[16] = 32u8;
__init[1][10].mcs_type[17] = 40u8;
__init[1][10].mcs_type[18] = 49u8;
__init[1][10].mcs_type[19] = 48u8;
__init[1][10].mcs_type[20] = 50u8;
__init[1][10].mcs_type[21] = 52u8;
__init[1][10].mcs_type[22] = 45u8;
__init[1][10].mcs_type[23] = 81u8;
__init[1][10].mcs_type[24] = 65u8;
__init[1][10].mcs_type[25] = 77u8;
__init[1][10].mcs_type[26] = 32u8;
__init[1][10].mcs_type[27] = 51u8;
__init[1][10].mcs_type[28] = 47u8;
__init[1][10].mcs_type[29] = 52u8;
__init[1][10].mcs_type[30] = 41u8;
__init[1][10].valid = (((1 as i32)) as u8);
__init[1][11].mcs_type[0] = 69u8;
__init[1][11].mcs_type[1] = 72u8;
__init[1][11].mcs_type[2] = 84u8;
__init[1][11].mcs_type[3] = 32u8;
__init[1][11].mcs_type[4] = 79u8;
__init[1][11].mcs_type[5] = 70u8;
__init[1][11].mcs_type[6] = 68u8;
__init[1][11].mcs_type[7] = 77u8;
__init[1][11].mcs_type[8] = 65u8;
__init[1][11].mcs_type[9] = 32u8;
__init[1][11].mcs_type[10] = 77u8;
__init[1][11].mcs_type[11] = 67u8;
__init[1][11].mcs_type[12] = 83u8;
__init[1][11].mcs_type[13] = 32u8;
__init[1][11].mcs_type[14] = 49u8;
__init[1][11].mcs_type[15] = 49u8;
__init[1][11].mcs_type[16] = 32u8;
__init[1][11].mcs_type[17] = 40u8;
__init[1][11].mcs_type[18] = 49u8;
__init[1][11].mcs_type[19] = 48u8;
__init[1][11].mcs_type[20] = 50u8;
__init[1][11].mcs_type[21] = 52u8;
__init[1][11].mcs_type[22] = 45u8;
__init[1][11].mcs_type[23] = 81u8;
__init[1][11].mcs_type[24] = 65u8;
__init[1][11].mcs_type[25] = 77u8;
__init[1][11].mcs_type[26] = 32u8;
__init[1][11].mcs_type[27] = 53u8;
__init[1][11].mcs_type[28] = 47u8;
__init[1][11].mcs_type[29] = 54u8;
__init[1][11].mcs_type[30] = 41u8;
__init[1][11].valid = (((1 as i32)) as u8);
__init[1][12].mcs_type[0] = 69u8;
__init[1][12].mcs_type[1] = 72u8;
__init[1][12].mcs_type[2] = 84u8;
__init[1][12].mcs_type[3] = 32u8;
__init[1][12].mcs_type[4] = 79u8;
__init[1][12].mcs_type[5] = 70u8;
__init[1][12].mcs_type[6] = 68u8;
__init[1][12].mcs_type[7] = 77u8;
__init[1][12].mcs_type[8] = 65u8;
__init[1][12].mcs_type[9] = 32u8;
__init[1][12].mcs_type[10] = 77u8;
__init[1][12].mcs_type[11] = 67u8;
__init[1][12].mcs_type[12] = 83u8;
__init[1][12].mcs_type[13] = 32u8;
__init[1][12].mcs_type[14] = 49u8;
__init[1][12].mcs_type[15] = 50u8;
__init[1][12].mcs_type[16] = 32u8;
__init[1][12].mcs_type[17] = 40u8;
__init[1][12].mcs_type[18] = 52u8;
__init[1][12].mcs_type[19] = 48u8;
__init[1][12].mcs_type[20] = 57u8;
__init[1][12].mcs_type[21] = 54u8;
__init[1][12].mcs_type[22] = 45u8;
__init[1][12].mcs_type[23] = 81u8;
__init[1][12].mcs_type[24] = 65u8;
__init[1][12].mcs_type[25] = 77u8;
__init[1][12].mcs_type[26] = 32u8;
__init[1][12].mcs_type[27] = 51u8;
__init[1][12].mcs_type[28] = 47u8;
__init[1][12].mcs_type[29] = 52u8;
__init[1][12].mcs_type[30] = 41u8;
__init[1][12].valid = (((1 as i32)) as u8);
__init[1][13].mcs_type[0] = 69u8;
__init[1][13].mcs_type[1] = 72u8;
__init[1][13].mcs_type[2] = 84u8;
__init[1][13].mcs_type[3] = 32u8;
__init[1][13].mcs_type[4] = 79u8;
__init[1][13].mcs_type[5] = 70u8;
__init[1][13].mcs_type[6] = 68u8;
__init[1][13].mcs_type[7] = 77u8;
__init[1][13].mcs_type[8] = 65u8;
__init[1][13].mcs_type[9] = 32u8;
__init[1][13].mcs_type[10] = 77u8;
__init[1][13].mcs_type[11] = 67u8;
__init[1][13].mcs_type[12] = 83u8;
__init[1][13].mcs_type[13] = 32u8;
__init[1][13].mcs_type[14] = 49u8;
__init[1][13].mcs_type[15] = 51u8;
__init[1][13].mcs_type[16] = 32u8;
__init[1][13].mcs_type[17] = 40u8;
__init[1][13].mcs_type[18] = 52u8;
__init[1][13].mcs_type[19] = 48u8;
__init[1][13].mcs_type[20] = 57u8;
__init[1][13].mcs_type[21] = 54u8;
__init[1][13].mcs_type[22] = 45u8;
__init[1][13].mcs_type[23] = 81u8;
__init[1][13].mcs_type[24] = 65u8;
__init[1][13].mcs_type[25] = 77u8;
__init[1][13].mcs_type[26] = 32u8;
__init[1][13].mcs_type[27] = 53u8;
__init[1][13].mcs_type[28] = 47u8;
__init[1][13].mcs_type[29] = 54u8;
__init[1][13].mcs_type[30] = 41u8;
__init[1][13].valid = (((1 as i32)) as u8);
__init[1][14].mcs_type[0] = 69u8;
__init[1][14].mcs_type[1] = 72u8;
__init[1][14].mcs_type[2] = 84u8;
__init[1][14].mcs_type[3] = 32u8;
__init[1][14].mcs_type[4] = 79u8;
__init[1][14].mcs_type[5] = 70u8;
__init[1][14].mcs_type[6] = 68u8;
__init[1][14].mcs_type[7] = 77u8;
__init[1][14].mcs_type[8] = 65u8;
__init[1][14].mcs_type[9] = 32u8;
__init[1][14].mcs_type[10] = 77u8;
__init[1][14].mcs_type[11] = 67u8;
__init[1][14].mcs_type[12] = 83u8;
__init[1][14].mcs_type[13] = 32u8;
__init[1][14].mcs_type[14] = 49u8;
__init[1][14].mcs_type[15] = 52u8;
__init[1][14].mcs_type[16] = 32u8;
__init[1][14].mcs_type[17] = 40u8;
__init[1][14].mcs_type[18] = 66u8;
__init[1][14].mcs_type[19] = 80u8;
__init[1][14].mcs_type[20] = 83u8;
__init[1][14].mcs_type[21] = 75u8;
__init[1][14].mcs_type[22] = 45u8;
__init[1][14].mcs_type[23] = 68u8;
__init[1][14].mcs_type[24] = 67u8;
__init[1][14].mcs_type[25] = 77u8;
__init[1][14].mcs_type[26] = 32u8;
__init[1][14].mcs_type[27] = 49u8;
__init[1][14].mcs_type[28] = 47u8;
__init[1][14].mcs_type[29] = 50u8;
__init[1][14].mcs_type[30] = 41u8;
__init[1][14].valid = (((1 as i32)) as u8);
__init[1][15].mcs_type[0] = 69u8;
__init[1][15].mcs_type[1] = 72u8;
__init[1][15].mcs_type[2] = 84u8;
__init[1][15].mcs_type[3] = 32u8;
__init[1][15].mcs_type[4] = 79u8;
__init[1][15].mcs_type[5] = 70u8;
__init[1][15].mcs_type[6] = 68u8;
__init[1][15].mcs_type[7] = 77u8;
__init[1][15].mcs_type[8] = 65u8;
__init[1][15].mcs_type[9] = 32u8;
__init[1][15].mcs_type[10] = 77u8;
__init[1][15].mcs_type[11] = 67u8;
__init[1][15].mcs_type[12] = 83u8;
__init[1][15].mcs_type[13] = 32u8;
__init[1][15].mcs_type[14] = 49u8;
__init[1][15].mcs_type[15] = 53u8;
__init[1][15].mcs_type[16] = 32u8;
__init[1][15].mcs_type[17] = 40u8;
__init[1][15].mcs_type[18] = 66u8;
__init[1][15].mcs_type[19] = 80u8;
__init[1][15].mcs_type[20] = 83u8;
__init[1][15].mcs_type[21] = 75u8;
__init[1][15].mcs_type[22] = 45u8;
__init[1][15].mcs_type[23] = 68u8;
__init[1][15].mcs_type[24] = 67u8;
__init[1][15].mcs_type[25] = 77u8;
__init[1][15].mcs_type[26] = 32u8;
__init[1][15].mcs_type[27] = 49u8;
__init[1][15].mcs_type[28] = 47u8;
__init[1][15].mcs_type[29] = 50u8;
__init[1][15].mcs_type[30] = 41u8;
__init[1][15].valid = (((1 as i32)) as u8);
__init[1][16].mcs_type[0] = 73u8;
__init[1][16].mcs_type[1] = 78u8;
__init[1][16].mcs_type[2] = 86u8;
__init[1][16].mcs_type[3] = 65u8;
__init[1][16].mcs_type[4] = 76u8;
__init[1][16].mcs_type[5] = 73u8;
__init[1][16].mcs_type[6] = 68u8;
__init[1][16].mcs_type[7] = 32u8;
__init[1][16].valid = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut mu_reception_mode: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"MU MIMO\0".as_ptr()) as *const u8);
__init[1] = ((b"MU OFDMA\0".as_ptr()) as *const u8);
__init } };
    pub static cdp_rate_string: [[cdp_rate_debug; 17]; 6] = unsafe { { let mut __init: [[cdp_rate_debug; 17]; 6] = core::mem::zeroed();
__init[0][0].mcs_type[0] = 79u8;
__init[0][0].mcs_type[1] = 70u8;
__init[0][0].mcs_type[2] = 68u8;
__init[0][0].mcs_type[3] = 77u8;
__init[0][0].mcs_type[4] = 32u8;
__init[0][0].mcs_type[5] = 52u8;
__init[0][0].mcs_type[6] = 56u8;
__init[0][0].mcs_type[7] = 32u8;
__init[0][0].mcs_type[8] = 77u8;
__init[0][0].mcs_type[9] = 98u8;
__init[0][0].mcs_type[10] = 112u8;
__init[0][0].mcs_type[11] = 115u8;
__init[0][0].valid = (((1 as i32)) as u8);
__init[0][1].mcs_type[0] = 79u8;
__init[0][1].mcs_type[1] = 70u8;
__init[0][1].mcs_type[2] = 68u8;
__init[0][1].mcs_type[3] = 77u8;
__init[0][1].mcs_type[4] = 32u8;
__init[0][1].mcs_type[5] = 50u8;
__init[0][1].mcs_type[6] = 52u8;
__init[0][1].mcs_type[7] = 32u8;
__init[0][1].mcs_type[8] = 77u8;
__init[0][1].mcs_type[9] = 98u8;
__init[0][1].mcs_type[10] = 112u8;
__init[0][1].mcs_type[11] = 115u8;
__init[0][1].valid = (((1 as i32)) as u8);
__init[0][2].mcs_type[0] = 79u8;
__init[0][2].mcs_type[1] = 70u8;
__init[0][2].mcs_type[2] = 68u8;
__init[0][2].mcs_type[3] = 77u8;
__init[0][2].mcs_type[4] = 32u8;
__init[0][2].mcs_type[5] = 49u8;
__init[0][2].mcs_type[6] = 50u8;
__init[0][2].mcs_type[7] = 32u8;
__init[0][2].mcs_type[8] = 77u8;
__init[0][2].mcs_type[9] = 98u8;
__init[0][2].mcs_type[10] = 112u8;
__init[0][2].mcs_type[11] = 115u8;
__init[0][2].valid = (((1 as i32)) as u8);
__init[0][3].mcs_type[0] = 79u8;
__init[0][3].mcs_type[1] = 70u8;
__init[0][3].mcs_type[2] = 68u8;
__init[0][3].mcs_type[3] = 77u8;
__init[0][3].mcs_type[4] = 32u8;
__init[0][3].mcs_type[5] = 54u8;
__init[0][3].mcs_type[6] = 32u8;
__init[0][3].mcs_type[7] = 77u8;
__init[0][3].mcs_type[8] = 98u8;
__init[0][3].mcs_type[9] = 112u8;
__init[0][3].mcs_type[10] = 115u8;
__init[0][3].mcs_type[11] = 32u8;
__init[0][3].valid = (((1 as i32)) as u8);
__init[0][4].mcs_type[0] = 79u8;
__init[0][4].mcs_type[1] = 70u8;
__init[0][4].mcs_type[2] = 68u8;
__init[0][4].mcs_type[3] = 77u8;
__init[0][4].mcs_type[4] = 32u8;
__init[0][4].mcs_type[5] = 53u8;
__init[0][4].mcs_type[6] = 52u8;
__init[0][4].mcs_type[7] = 32u8;
__init[0][4].mcs_type[8] = 77u8;
__init[0][4].mcs_type[9] = 98u8;
__init[0][4].mcs_type[10] = 112u8;
__init[0][4].mcs_type[11] = 115u8;
__init[0][4].valid = (((1 as i32)) as u8);
__init[0][5].mcs_type[0] = 79u8;
__init[0][5].mcs_type[1] = 70u8;
__init[0][5].mcs_type[2] = 68u8;
__init[0][5].mcs_type[3] = 77u8;
__init[0][5].mcs_type[4] = 32u8;
__init[0][5].mcs_type[5] = 51u8;
__init[0][5].mcs_type[6] = 54u8;
__init[0][5].mcs_type[7] = 32u8;
__init[0][5].mcs_type[8] = 77u8;
__init[0][5].mcs_type[9] = 98u8;
__init[0][5].mcs_type[10] = 112u8;
__init[0][5].mcs_type[11] = 115u8;
__init[0][5].valid = (((1 as i32)) as u8);
__init[0][6].mcs_type[0] = 79u8;
__init[0][6].mcs_type[1] = 70u8;
__init[0][6].mcs_type[2] = 68u8;
__init[0][6].mcs_type[3] = 77u8;
__init[0][6].mcs_type[4] = 32u8;
__init[0][6].mcs_type[5] = 49u8;
__init[0][6].mcs_type[6] = 56u8;
__init[0][6].mcs_type[7] = 32u8;
__init[0][6].mcs_type[8] = 77u8;
__init[0][6].mcs_type[9] = 98u8;
__init[0][6].mcs_type[10] = 112u8;
__init[0][6].mcs_type[11] = 115u8;
__init[0][6].valid = (((1 as i32)) as u8);
__init[0][7].mcs_type[0] = 79u8;
__init[0][7].mcs_type[1] = 70u8;
__init[0][7].mcs_type[2] = 68u8;
__init[0][7].mcs_type[3] = 77u8;
__init[0][7].mcs_type[4] = 32u8;
__init[0][7].mcs_type[5] = 57u8;
__init[0][7].mcs_type[6] = 32u8;
__init[0][7].mcs_type[7] = 77u8;
__init[0][7].mcs_type[8] = 98u8;
__init[0][7].mcs_type[9] = 112u8;
__init[0][7].mcs_type[10] = 115u8;
__init[0][7].mcs_type[11] = 32u8;
__init[0][7].valid = (((1 as i32)) as u8);
__init[0][8].mcs_type[0] = 73u8;
__init[0][8].mcs_type[1] = 78u8;
__init[0][8].mcs_type[2] = 86u8;
__init[0][8].mcs_type[3] = 65u8;
__init[0][8].mcs_type[4] = 76u8;
__init[0][8].mcs_type[5] = 73u8;
__init[0][8].mcs_type[6] = 68u8;
__init[0][8].mcs_type[7] = 32u8;
__init[0][8].valid = (0 as u8);
__init[0][9].mcs_type[0] = 73u8;
__init[0][9].mcs_type[1] = 78u8;
__init[0][9].mcs_type[2] = 86u8;
__init[0][9].mcs_type[3] = 65u8;
__init[0][9].mcs_type[4] = 76u8;
__init[0][9].mcs_type[5] = 73u8;
__init[0][9].mcs_type[6] = 68u8;
__init[0][9].mcs_type[7] = 32u8;
__init[0][9].valid = (0 as u8);
__init[0][10].mcs_type[0] = 73u8;
__init[0][10].mcs_type[1] = 78u8;
__init[0][10].mcs_type[2] = 86u8;
__init[0][10].mcs_type[3] = 65u8;
__init[0][10].mcs_type[4] = 76u8;
__init[0][10].mcs_type[5] = 73u8;
__init[0][10].mcs_type[6] = 68u8;
__init[0][10].mcs_type[7] = 32u8;
__init[0][10].valid = (0 as u8);
__init[0][11].mcs_type[0] = 73u8;
__init[0][11].mcs_type[1] = 78u8;
__init[0][11].mcs_type[2] = 86u8;
__init[0][11].mcs_type[3] = 65u8;
__init[0][11].mcs_type[4] = 76u8;
__init[0][11].mcs_type[5] = 73u8;
__init[0][11].mcs_type[6] = 68u8;
__init[0][11].mcs_type[7] = 32u8;
__init[0][11].valid = (0 as u8);
__init[0][12].mcs_type[0] = 73u8;
__init[0][12].mcs_type[1] = 78u8;
__init[0][12].mcs_type[2] = 86u8;
__init[0][12].mcs_type[3] = 65u8;
__init[0][12].mcs_type[4] = 76u8;
__init[0][12].mcs_type[5] = 73u8;
__init[0][12].mcs_type[6] = 68u8;
__init[0][12].mcs_type[7] = 32u8;
__init[0][12].valid = (0 as u8);
__init[0][13].mcs_type[0] = 73u8;
__init[0][13].mcs_type[1] = 78u8;
__init[0][13].mcs_type[2] = 86u8;
__init[0][13].mcs_type[3] = 65u8;
__init[0][13].mcs_type[4] = 76u8;
__init[0][13].mcs_type[5] = 73u8;
__init[0][13].mcs_type[6] = 68u8;
__init[0][13].mcs_type[7] = 32u8;
__init[0][13].valid = (0 as u8);
__init[0][14].mcs_type[0] = 73u8;
__init[0][14].mcs_type[1] = 78u8;
__init[0][14].mcs_type[2] = 86u8;
__init[0][14].mcs_type[3] = 65u8;
__init[0][14].mcs_type[4] = 76u8;
__init[0][14].mcs_type[5] = 73u8;
__init[0][14].mcs_type[6] = 68u8;
__init[0][14].mcs_type[7] = 32u8;
__init[0][14].valid = (0 as u8);
__init[0][15].mcs_type[0] = 73u8;
__init[0][15].mcs_type[1] = 78u8;
__init[0][15].mcs_type[2] = 86u8;
__init[0][15].mcs_type[3] = 65u8;
__init[0][15].mcs_type[4] = 76u8;
__init[0][15].mcs_type[5] = 73u8;
__init[0][15].mcs_type[6] = 68u8;
__init[0][15].mcs_type[7] = 32u8;
__init[0][15].valid = (0 as u8);
__init[0][16].mcs_type[0] = 73u8;
__init[0][16].mcs_type[1] = 78u8;
__init[0][16].mcs_type[2] = 86u8;
__init[0][16].mcs_type[3] = 65u8;
__init[0][16].mcs_type[4] = 76u8;
__init[0][16].mcs_type[5] = 73u8;
__init[0][16].mcs_type[6] = 68u8;
__init[0][16].mcs_type[7] = 32u8;
__init[0][16].valid = (0 as u8);
__init[1][0].mcs_type[0] = 67u8;
__init[1][0].mcs_type[1] = 67u8;
__init[1][0].mcs_type[2] = 75u8;
__init[1][0].mcs_type[3] = 32u8;
__init[1][0].mcs_type[4] = 49u8;
__init[1][0].mcs_type[5] = 49u8;
__init[1][0].mcs_type[6] = 32u8;
__init[1][0].mcs_type[7] = 77u8;
__init[1][0].mcs_type[8] = 98u8;
__init[1][0].mcs_type[9] = 112u8;
__init[1][0].mcs_type[10] = 115u8;
__init[1][0].mcs_type[11] = 32u8;
__init[1][0].mcs_type[12] = 76u8;
__init[1][0].mcs_type[13] = 111u8;
__init[1][0].mcs_type[14] = 110u8;
__init[1][0].mcs_type[15] = 103u8;
__init[1][0].mcs_type[16] = 32u8;
__init[1][0].mcs_type[17] = 32u8;
__init[1][0].valid = (((1 as i32)) as u8);
__init[1][1].mcs_type[0] = 67u8;
__init[1][1].mcs_type[1] = 67u8;
__init[1][1].mcs_type[2] = 75u8;
__init[1][1].mcs_type[3] = 32u8;
__init[1][1].mcs_type[4] = 53u8;
__init[1][1].mcs_type[5] = 46u8;
__init[1][1].mcs_type[6] = 53u8;
__init[1][1].mcs_type[7] = 32u8;
__init[1][1].mcs_type[8] = 77u8;
__init[1][1].mcs_type[9] = 98u8;
__init[1][1].mcs_type[10] = 112u8;
__init[1][1].mcs_type[11] = 115u8;
__init[1][1].mcs_type[12] = 32u8;
__init[1][1].mcs_type[13] = 76u8;
__init[1][1].mcs_type[14] = 111u8;
__init[1][1].mcs_type[15] = 110u8;
__init[1][1].mcs_type[16] = 103u8;
__init[1][1].mcs_type[17] = 32u8;
__init[1][1].valid = (((1 as i32)) as u8);
__init[1][2].mcs_type[0] = 67u8;
__init[1][2].mcs_type[1] = 67u8;
__init[1][2].mcs_type[2] = 75u8;
__init[1][2].mcs_type[3] = 32u8;
__init[1][2].mcs_type[4] = 50u8;
__init[1][2].mcs_type[5] = 32u8;
__init[1][2].mcs_type[6] = 77u8;
__init[1][2].mcs_type[7] = 98u8;
__init[1][2].mcs_type[8] = 112u8;
__init[1][2].mcs_type[9] = 115u8;
__init[1][2].mcs_type[10] = 32u8;
__init[1][2].mcs_type[11] = 76u8;
__init[1][2].mcs_type[12] = 111u8;
__init[1][2].mcs_type[13] = 110u8;
__init[1][2].mcs_type[14] = 103u8;
__init[1][2].mcs_type[15] = 32u8;
__init[1][2].mcs_type[16] = 32u8;
__init[1][2].mcs_type[17] = 32u8;
__init[1][2].valid = (((1 as i32)) as u8);
__init[1][3].mcs_type[0] = 67u8;
__init[1][3].mcs_type[1] = 67u8;
__init[1][3].mcs_type[2] = 75u8;
__init[1][3].mcs_type[3] = 32u8;
__init[1][3].mcs_type[4] = 49u8;
__init[1][3].mcs_type[5] = 32u8;
__init[1][3].mcs_type[6] = 77u8;
__init[1][3].mcs_type[7] = 98u8;
__init[1][3].mcs_type[8] = 112u8;
__init[1][3].mcs_type[9] = 115u8;
__init[1][3].mcs_type[10] = 32u8;
__init[1][3].mcs_type[11] = 76u8;
__init[1][3].mcs_type[12] = 111u8;
__init[1][3].mcs_type[13] = 110u8;
__init[1][3].mcs_type[14] = 103u8;
__init[1][3].mcs_type[15] = 32u8;
__init[1][3].mcs_type[16] = 32u8;
__init[1][3].mcs_type[17] = 32u8;
__init[1][3].valid = (((1 as i32)) as u8);
__init[1][4].mcs_type[0] = 67u8;
__init[1][4].mcs_type[1] = 67u8;
__init[1][4].mcs_type[2] = 75u8;
__init[1][4].mcs_type[3] = 32u8;
__init[1][4].mcs_type[4] = 49u8;
__init[1][4].mcs_type[5] = 49u8;
__init[1][4].mcs_type[6] = 32u8;
__init[1][4].mcs_type[7] = 77u8;
__init[1][4].mcs_type[8] = 98u8;
__init[1][4].mcs_type[9] = 112u8;
__init[1][4].mcs_type[10] = 115u8;
__init[1][4].mcs_type[11] = 32u8;
__init[1][4].mcs_type[12] = 83u8;
__init[1][4].mcs_type[13] = 104u8;
__init[1][4].mcs_type[14] = 111u8;
__init[1][4].mcs_type[15] = 114u8;
__init[1][4].mcs_type[16] = 116u8;
__init[1][4].mcs_type[17] = 32u8;
__init[1][4].valid = (((1 as i32)) as u8);
__init[1][5].mcs_type[0] = 67u8;
__init[1][5].mcs_type[1] = 67u8;
__init[1][5].mcs_type[2] = 75u8;
__init[1][5].mcs_type[3] = 32u8;
__init[1][5].mcs_type[4] = 53u8;
__init[1][5].mcs_type[5] = 46u8;
__init[1][5].mcs_type[6] = 53u8;
__init[1][5].mcs_type[7] = 32u8;
__init[1][5].mcs_type[8] = 77u8;
__init[1][5].mcs_type[9] = 98u8;
__init[1][5].mcs_type[10] = 112u8;
__init[1][5].mcs_type[11] = 115u8;
__init[1][5].mcs_type[12] = 32u8;
__init[1][5].mcs_type[13] = 83u8;
__init[1][5].mcs_type[14] = 104u8;
__init[1][5].mcs_type[15] = 111u8;
__init[1][5].mcs_type[16] = 114u8;
__init[1][5].mcs_type[17] = 116u8;
__init[1][5].valid = (((1 as i32)) as u8);
__init[1][6].mcs_type[0] = 67u8;
__init[1][6].mcs_type[1] = 67u8;
__init[1][6].mcs_type[2] = 75u8;
__init[1][6].mcs_type[3] = 32u8;
__init[1][6].mcs_type[4] = 50u8;
__init[1][6].mcs_type[5] = 32u8;
__init[1][6].mcs_type[6] = 77u8;
__init[1][6].mcs_type[7] = 98u8;
__init[1][6].mcs_type[8] = 112u8;
__init[1][6].mcs_type[9] = 115u8;
__init[1][6].mcs_type[10] = 32u8;
__init[1][6].mcs_type[11] = 83u8;
__init[1][6].mcs_type[12] = 104u8;
__init[1][6].mcs_type[13] = 111u8;
__init[1][6].mcs_type[14] = 114u8;
__init[1][6].mcs_type[15] = 116u8;
__init[1][6].mcs_type[16] = 32u8;
__init[1][6].mcs_type[17] = 32u8;
__init[1][6].valid = (((1 as i32)) as u8);
__init[1][7].mcs_type[0] = 73u8;
__init[1][7].mcs_type[1] = 78u8;
__init[1][7].mcs_type[2] = 86u8;
__init[1][7].mcs_type[3] = 65u8;
__init[1][7].mcs_type[4] = 76u8;
__init[1][7].mcs_type[5] = 73u8;
__init[1][7].mcs_type[6] = 68u8;
__init[1][7].mcs_type[7] = 32u8;
__init[1][7].valid = (0 as u8);
__init[1][8].mcs_type[0] = 73u8;
__init[1][8].mcs_type[1] = 78u8;
__init[1][8].mcs_type[2] = 86u8;
__init[1][8].mcs_type[3] = 65u8;
__init[1][8].mcs_type[4] = 76u8;
__init[1][8].mcs_type[5] = 73u8;
__init[1][8].mcs_type[6] = 68u8;
__init[1][8].mcs_type[7] = 32u8;
__init[1][8].valid = (0 as u8);
__init[1][9].mcs_type[0] = 73u8;
__init[1][9].mcs_type[1] = 78u8;
__init[1][9].mcs_type[2] = 86u8;
__init[1][9].mcs_type[3] = 65u8;
__init[1][9].mcs_type[4] = 76u8;
__init[1][9].mcs_type[5] = 73u8;
__init[1][9].mcs_type[6] = 68u8;
__init[1][9].mcs_type[7] = 32u8;
__init[1][9].valid = (0 as u8);
__init[1][10].mcs_type[0] = 73u8;
__init[1][10].mcs_type[1] = 78u8;
__init[1][10].mcs_type[2] = 86u8;
__init[1][10].mcs_type[3] = 65u8;
__init[1][10].mcs_type[4] = 76u8;
__init[1][10].mcs_type[5] = 73u8;
__init[1][10].mcs_type[6] = 68u8;
__init[1][10].mcs_type[7] = 32u8;
__init[1][10].valid = (0 as u8);
__init[1][11].mcs_type[0] = 73u8;
__init[1][11].mcs_type[1] = 78u8;
__init[1][11].mcs_type[2] = 86u8;
__init[1][11].mcs_type[3] = 65u8;
__init[1][11].mcs_type[4] = 76u8;
__init[1][11].mcs_type[5] = 73u8;
__init[1][11].mcs_type[6] = 68u8;
__init[1][11].mcs_type[7] = 32u8;
__init[1][11].valid = (0 as u8);
__init[1][12].mcs_type[0] = 73u8;
__init[1][12].mcs_type[1] = 78u8;
__init[1][12].mcs_type[2] = 86u8;
__init[1][12].mcs_type[3] = 65u8;
__init[1][12].mcs_type[4] = 76u8;
__init[1][12].mcs_type[5] = 73u8;
__init[1][12].mcs_type[6] = 68u8;
__init[1][12].mcs_type[7] = 32u8;
__init[1][12].valid = (0 as u8);
__init[1][13].mcs_type[0] = 73u8;
__init[1][13].mcs_type[1] = 78u8;
__init[1][13].mcs_type[2] = 86u8;
__init[1][13].mcs_type[3] = 65u8;
__init[1][13].mcs_type[4] = 76u8;
__init[1][13].mcs_type[5] = 73u8;
__init[1][13].mcs_type[6] = 68u8;
__init[1][13].mcs_type[7] = 32u8;
__init[1][13].valid = (0 as u8);
__init[1][14].mcs_type[0] = 73u8;
__init[1][14].mcs_type[1] = 78u8;
__init[1][14].mcs_type[2] = 86u8;
__init[1][14].mcs_type[3] = 65u8;
__init[1][14].mcs_type[4] = 76u8;
__init[1][14].mcs_type[5] = 73u8;
__init[1][14].mcs_type[6] = 68u8;
__init[1][14].mcs_type[7] = 32u8;
__init[1][14].valid = (0 as u8);
__init[1][15].mcs_type[0] = 73u8;
__init[1][15].mcs_type[1] = 78u8;
__init[1][15].mcs_type[2] = 86u8;
__init[1][15].mcs_type[3] = 65u8;
__init[1][15].mcs_type[4] = 76u8;
__init[1][15].mcs_type[5] = 73u8;
__init[1][15].mcs_type[6] = 68u8;
__init[1][15].mcs_type[7] = 32u8;
__init[1][15].valid = (0 as u8);
__init[1][16].mcs_type[0] = 73u8;
__init[1][16].mcs_type[1] = 78u8;
__init[1][16].mcs_type[2] = 86u8;
__init[1][16].mcs_type[3] = 65u8;
__init[1][16].mcs_type[4] = 76u8;
__init[1][16].mcs_type[5] = 73u8;
__init[1][16].mcs_type[6] = 68u8;
__init[1][16].mcs_type[7] = 32u8;
__init[1][16].valid = (0 as u8);
__init[2][0].mcs_type[0] = 72u8;
__init[2][0].mcs_type[1] = 84u8;
__init[2][0].mcs_type[2] = 32u8;
__init[2][0].mcs_type[3] = 77u8;
__init[2][0].mcs_type[4] = 67u8;
__init[2][0].mcs_type[5] = 83u8;
__init[2][0].mcs_type[6] = 32u8;
__init[2][0].mcs_type[7] = 48u8;
__init[2][0].mcs_type[8] = 32u8;
__init[2][0].mcs_type[9] = 40u8;
__init[2][0].mcs_type[10] = 66u8;
__init[2][0].mcs_type[11] = 80u8;
__init[2][0].mcs_type[12] = 83u8;
__init[2][0].mcs_type[13] = 75u8;
__init[2][0].mcs_type[14] = 32u8;
__init[2][0].mcs_type[15] = 49u8;
__init[2][0].mcs_type[16] = 47u8;
__init[2][0].mcs_type[17] = 50u8;
__init[2][0].mcs_type[18] = 41u8;
__init[2][0].mcs_type[19] = 32u8;
__init[2][0].mcs_type[20] = 32u8;
__init[2][0].valid = (((1 as i32)) as u8);
__init[2][1].mcs_type[0] = 72u8;
__init[2][1].mcs_type[1] = 84u8;
__init[2][1].mcs_type[2] = 32u8;
__init[2][1].mcs_type[3] = 77u8;
__init[2][1].mcs_type[4] = 67u8;
__init[2][1].mcs_type[5] = 83u8;
__init[2][1].mcs_type[6] = 32u8;
__init[2][1].mcs_type[7] = 49u8;
__init[2][1].mcs_type[8] = 32u8;
__init[2][1].mcs_type[9] = 40u8;
__init[2][1].mcs_type[10] = 81u8;
__init[2][1].mcs_type[11] = 80u8;
__init[2][1].mcs_type[12] = 83u8;
__init[2][1].mcs_type[13] = 75u8;
__init[2][1].mcs_type[14] = 32u8;
__init[2][1].mcs_type[15] = 49u8;
__init[2][1].mcs_type[16] = 47u8;
__init[2][1].mcs_type[17] = 50u8;
__init[2][1].mcs_type[18] = 41u8;
__init[2][1].mcs_type[19] = 32u8;
__init[2][1].mcs_type[20] = 32u8;
__init[2][1].valid = (((1 as i32)) as u8);
__init[2][2].mcs_type[0] = 72u8;
__init[2][2].mcs_type[1] = 84u8;
__init[2][2].mcs_type[2] = 32u8;
__init[2][2].mcs_type[3] = 77u8;
__init[2][2].mcs_type[4] = 67u8;
__init[2][2].mcs_type[5] = 83u8;
__init[2][2].mcs_type[6] = 32u8;
__init[2][2].mcs_type[7] = 50u8;
__init[2][2].mcs_type[8] = 32u8;
__init[2][2].mcs_type[9] = 40u8;
__init[2][2].mcs_type[10] = 81u8;
__init[2][2].mcs_type[11] = 80u8;
__init[2][2].mcs_type[12] = 83u8;
__init[2][2].mcs_type[13] = 75u8;
__init[2][2].mcs_type[14] = 32u8;
__init[2][2].mcs_type[15] = 51u8;
__init[2][2].mcs_type[16] = 47u8;
__init[2][2].mcs_type[17] = 52u8;
__init[2][2].mcs_type[18] = 41u8;
__init[2][2].mcs_type[19] = 32u8;
__init[2][2].mcs_type[20] = 32u8;
__init[2][2].valid = (((1 as i32)) as u8);
__init[2][3].mcs_type[0] = 72u8;
__init[2][3].mcs_type[1] = 84u8;
__init[2][3].mcs_type[2] = 32u8;
__init[2][3].mcs_type[3] = 77u8;
__init[2][3].mcs_type[4] = 67u8;
__init[2][3].mcs_type[5] = 83u8;
__init[2][3].mcs_type[6] = 32u8;
__init[2][3].mcs_type[7] = 51u8;
__init[2][3].mcs_type[8] = 32u8;
__init[2][3].mcs_type[9] = 40u8;
__init[2][3].mcs_type[10] = 49u8;
__init[2][3].mcs_type[11] = 54u8;
__init[2][3].mcs_type[12] = 45u8;
__init[2][3].mcs_type[13] = 81u8;
__init[2][3].mcs_type[14] = 65u8;
__init[2][3].mcs_type[15] = 77u8;
__init[2][3].mcs_type[16] = 32u8;
__init[2][3].mcs_type[17] = 49u8;
__init[2][3].mcs_type[18] = 47u8;
__init[2][3].mcs_type[19] = 50u8;
__init[2][3].mcs_type[20] = 41u8;
__init[2][3].valid = (((1 as i32)) as u8);
__init[2][4].mcs_type[0] = 72u8;
__init[2][4].mcs_type[1] = 84u8;
__init[2][4].mcs_type[2] = 32u8;
__init[2][4].mcs_type[3] = 77u8;
__init[2][4].mcs_type[4] = 67u8;
__init[2][4].mcs_type[5] = 83u8;
__init[2][4].mcs_type[6] = 32u8;
__init[2][4].mcs_type[7] = 52u8;
__init[2][4].mcs_type[8] = 32u8;
__init[2][4].mcs_type[9] = 40u8;
__init[2][4].mcs_type[10] = 49u8;
__init[2][4].mcs_type[11] = 54u8;
__init[2][4].mcs_type[12] = 45u8;
__init[2][4].mcs_type[13] = 81u8;
__init[2][4].mcs_type[14] = 65u8;
__init[2][4].mcs_type[15] = 77u8;
__init[2][4].mcs_type[16] = 32u8;
__init[2][4].mcs_type[17] = 51u8;
__init[2][4].mcs_type[18] = 47u8;
__init[2][4].mcs_type[19] = 52u8;
__init[2][4].mcs_type[20] = 41u8;
__init[2][4].valid = (((1 as i32)) as u8);
__init[2][5].mcs_type[0] = 72u8;
__init[2][5].mcs_type[1] = 84u8;
__init[2][5].mcs_type[2] = 32u8;
__init[2][5].mcs_type[3] = 77u8;
__init[2][5].mcs_type[4] = 67u8;
__init[2][5].mcs_type[5] = 83u8;
__init[2][5].mcs_type[6] = 32u8;
__init[2][5].mcs_type[7] = 53u8;
__init[2][5].mcs_type[8] = 32u8;
__init[2][5].mcs_type[9] = 40u8;
__init[2][5].mcs_type[10] = 54u8;
__init[2][5].mcs_type[11] = 52u8;
__init[2][5].mcs_type[12] = 45u8;
__init[2][5].mcs_type[13] = 81u8;
__init[2][5].mcs_type[14] = 65u8;
__init[2][5].mcs_type[15] = 77u8;
__init[2][5].mcs_type[16] = 32u8;
__init[2][5].mcs_type[17] = 50u8;
__init[2][5].mcs_type[18] = 47u8;
__init[2][5].mcs_type[19] = 51u8;
__init[2][5].mcs_type[20] = 41u8;
__init[2][5].valid = (((1 as i32)) as u8);
__init[2][6].mcs_type[0] = 72u8;
__init[2][6].mcs_type[1] = 84u8;
__init[2][6].mcs_type[2] = 32u8;
__init[2][6].mcs_type[3] = 77u8;
__init[2][6].mcs_type[4] = 67u8;
__init[2][6].mcs_type[5] = 83u8;
__init[2][6].mcs_type[6] = 32u8;
__init[2][6].mcs_type[7] = 54u8;
__init[2][6].mcs_type[8] = 32u8;
__init[2][6].mcs_type[9] = 40u8;
__init[2][6].mcs_type[10] = 54u8;
__init[2][6].mcs_type[11] = 52u8;
__init[2][6].mcs_type[12] = 45u8;
__init[2][6].mcs_type[13] = 81u8;
__init[2][6].mcs_type[14] = 65u8;
__init[2][6].mcs_type[15] = 77u8;
__init[2][6].mcs_type[16] = 32u8;
__init[2][6].mcs_type[17] = 51u8;
__init[2][6].mcs_type[18] = 47u8;
__init[2][6].mcs_type[19] = 52u8;
__init[2][6].mcs_type[20] = 41u8;
__init[2][6].valid = (((1 as i32)) as u8);
__init[2][7].mcs_type[0] = 72u8;
__init[2][7].mcs_type[1] = 84u8;
__init[2][7].mcs_type[2] = 32u8;
__init[2][7].mcs_type[3] = 77u8;
__init[2][7].mcs_type[4] = 67u8;
__init[2][7].mcs_type[5] = 83u8;
__init[2][7].mcs_type[6] = 32u8;
__init[2][7].mcs_type[7] = 55u8;
__init[2][7].mcs_type[8] = 32u8;
__init[2][7].mcs_type[9] = 40u8;
__init[2][7].mcs_type[10] = 54u8;
__init[2][7].mcs_type[11] = 52u8;
__init[2][7].mcs_type[12] = 45u8;
__init[2][7].mcs_type[13] = 81u8;
__init[2][7].mcs_type[14] = 65u8;
__init[2][7].mcs_type[15] = 77u8;
__init[2][7].mcs_type[16] = 32u8;
__init[2][7].mcs_type[17] = 53u8;
__init[2][7].mcs_type[18] = 47u8;
__init[2][7].mcs_type[19] = 54u8;
__init[2][7].mcs_type[20] = 41u8;
__init[2][7].valid = (((1 as i32)) as u8);
__init[2][8].mcs_type[0] = 73u8;
__init[2][8].mcs_type[1] = 78u8;
__init[2][8].mcs_type[2] = 86u8;
__init[2][8].mcs_type[3] = 65u8;
__init[2][8].mcs_type[4] = 76u8;
__init[2][8].mcs_type[5] = 73u8;
__init[2][8].mcs_type[6] = 68u8;
__init[2][8].mcs_type[7] = 32u8;
__init[2][8].valid = (0 as u8);
__init[2][9].mcs_type[0] = 73u8;
__init[2][9].mcs_type[1] = 78u8;
__init[2][9].mcs_type[2] = 86u8;
__init[2][9].mcs_type[3] = 65u8;
__init[2][9].mcs_type[4] = 76u8;
__init[2][9].mcs_type[5] = 73u8;
__init[2][9].mcs_type[6] = 68u8;
__init[2][9].mcs_type[7] = 32u8;
__init[2][9].valid = (0 as u8);
__init[2][10].mcs_type[0] = 73u8;
__init[2][10].mcs_type[1] = 78u8;
__init[2][10].mcs_type[2] = 86u8;
__init[2][10].mcs_type[3] = 65u8;
__init[2][10].mcs_type[4] = 76u8;
__init[2][10].mcs_type[5] = 73u8;
__init[2][10].mcs_type[6] = 68u8;
__init[2][10].mcs_type[7] = 32u8;
__init[2][10].valid = (0 as u8);
__init[2][11].mcs_type[0] = 73u8;
__init[2][11].mcs_type[1] = 78u8;
__init[2][11].mcs_type[2] = 86u8;
__init[2][11].mcs_type[3] = 65u8;
__init[2][11].mcs_type[4] = 76u8;
__init[2][11].mcs_type[5] = 73u8;
__init[2][11].mcs_type[6] = 68u8;
__init[2][11].mcs_type[7] = 32u8;
__init[2][11].valid = (0 as u8);
__init[2][12].mcs_type[0] = 73u8;
__init[2][12].mcs_type[1] = 78u8;
__init[2][12].mcs_type[2] = 86u8;
__init[2][12].mcs_type[3] = 65u8;
__init[2][12].mcs_type[4] = 76u8;
__init[2][12].mcs_type[5] = 73u8;
__init[2][12].mcs_type[6] = 68u8;
__init[2][12].mcs_type[7] = 32u8;
__init[2][12].valid = (0 as u8);
__init[2][13].mcs_type[0] = 73u8;
__init[2][13].mcs_type[1] = 78u8;
__init[2][13].mcs_type[2] = 86u8;
__init[2][13].mcs_type[3] = 65u8;
__init[2][13].mcs_type[4] = 76u8;
__init[2][13].mcs_type[5] = 73u8;
__init[2][13].mcs_type[6] = 68u8;
__init[2][13].mcs_type[7] = 32u8;
__init[2][13].valid = (0 as u8);
__init[2][14].mcs_type[0] = 73u8;
__init[2][14].mcs_type[1] = 78u8;
__init[2][14].mcs_type[2] = 86u8;
__init[2][14].mcs_type[3] = 65u8;
__init[2][14].mcs_type[4] = 76u8;
__init[2][14].mcs_type[5] = 73u8;
__init[2][14].mcs_type[6] = 68u8;
__init[2][14].mcs_type[7] = 32u8;
__init[2][14].valid = (0 as u8);
__init[2][15].mcs_type[0] = 73u8;
__init[2][15].mcs_type[1] = 78u8;
__init[2][15].mcs_type[2] = 86u8;
__init[2][15].mcs_type[3] = 65u8;
__init[2][15].mcs_type[4] = 76u8;
__init[2][15].mcs_type[5] = 73u8;
__init[2][15].mcs_type[6] = 68u8;
__init[2][15].mcs_type[7] = 32u8;
__init[2][15].valid = (0 as u8);
__init[2][16].mcs_type[0] = 73u8;
__init[2][16].mcs_type[1] = 78u8;
__init[2][16].mcs_type[2] = 86u8;
__init[2][16].mcs_type[3] = 65u8;
__init[2][16].mcs_type[4] = 76u8;
__init[2][16].mcs_type[5] = 73u8;
__init[2][16].mcs_type[6] = 68u8;
__init[2][16].mcs_type[7] = 32u8;
__init[2][16].valid = (0 as u8);
__init[3][0].mcs_type[0] = 86u8;
__init[3][0].mcs_type[1] = 72u8;
__init[3][0].mcs_type[2] = 84u8;
__init[3][0].mcs_type[3] = 32u8;
__init[3][0].mcs_type[4] = 77u8;
__init[3][0].mcs_type[5] = 67u8;
__init[3][0].mcs_type[6] = 83u8;
__init[3][0].mcs_type[7] = 32u8;
__init[3][0].mcs_type[8] = 48u8;
__init[3][0].mcs_type[9] = 32u8;
__init[3][0].mcs_type[10] = 40u8;
__init[3][0].mcs_type[11] = 66u8;
__init[3][0].mcs_type[12] = 80u8;
__init[3][0].mcs_type[13] = 83u8;
__init[3][0].mcs_type[14] = 75u8;
__init[3][0].mcs_type[15] = 32u8;
__init[3][0].mcs_type[16] = 49u8;
__init[3][0].mcs_type[17] = 47u8;
__init[3][0].mcs_type[18] = 50u8;
__init[3][0].mcs_type[19] = 41u8;
__init[3][0].mcs_type[20] = 32u8;
__init[3][0].mcs_type[21] = 32u8;
__init[3][0].mcs_type[22] = 32u8;
__init[3][0].mcs_type[23] = 32u8;
__init[3][0].mcs_type[24] = 32u8;
__init[3][0].valid = (((1 as i32)) as u8);
__init[3][1].mcs_type[0] = 86u8;
__init[3][1].mcs_type[1] = 72u8;
__init[3][1].mcs_type[2] = 84u8;
__init[3][1].mcs_type[3] = 32u8;
__init[3][1].mcs_type[4] = 77u8;
__init[3][1].mcs_type[5] = 67u8;
__init[3][1].mcs_type[6] = 83u8;
__init[3][1].mcs_type[7] = 32u8;
__init[3][1].mcs_type[8] = 49u8;
__init[3][1].mcs_type[9] = 32u8;
__init[3][1].mcs_type[10] = 40u8;
__init[3][1].mcs_type[11] = 81u8;
__init[3][1].mcs_type[12] = 80u8;
__init[3][1].mcs_type[13] = 83u8;
__init[3][1].mcs_type[14] = 75u8;
__init[3][1].mcs_type[15] = 32u8;
__init[3][1].mcs_type[16] = 49u8;
__init[3][1].mcs_type[17] = 47u8;
__init[3][1].mcs_type[18] = 50u8;
__init[3][1].mcs_type[19] = 41u8;
__init[3][1].mcs_type[20] = 32u8;
__init[3][1].mcs_type[21] = 32u8;
__init[3][1].mcs_type[22] = 32u8;
__init[3][1].mcs_type[23] = 32u8;
__init[3][1].mcs_type[24] = 32u8;
__init[3][1].valid = (((1 as i32)) as u8);
__init[3][2].mcs_type[0] = 86u8;
__init[3][2].mcs_type[1] = 72u8;
__init[3][2].mcs_type[2] = 84u8;
__init[3][2].mcs_type[3] = 32u8;
__init[3][2].mcs_type[4] = 77u8;
__init[3][2].mcs_type[5] = 67u8;
__init[3][2].mcs_type[6] = 83u8;
__init[3][2].mcs_type[7] = 32u8;
__init[3][2].mcs_type[8] = 50u8;
__init[3][2].mcs_type[9] = 32u8;
__init[3][2].mcs_type[10] = 40u8;
__init[3][2].mcs_type[11] = 81u8;
__init[3][2].mcs_type[12] = 80u8;
__init[3][2].mcs_type[13] = 83u8;
__init[3][2].mcs_type[14] = 75u8;
__init[3][2].mcs_type[15] = 32u8;
__init[3][2].mcs_type[16] = 51u8;
__init[3][2].mcs_type[17] = 47u8;
__init[3][2].mcs_type[18] = 52u8;
__init[3][2].mcs_type[19] = 41u8;
__init[3][2].mcs_type[20] = 32u8;
__init[3][2].mcs_type[21] = 32u8;
__init[3][2].mcs_type[22] = 32u8;
__init[3][2].mcs_type[23] = 32u8;
__init[3][2].mcs_type[24] = 32u8;
__init[3][2].valid = (((1 as i32)) as u8);
__init[3][3].mcs_type[0] = 86u8;
__init[3][3].mcs_type[1] = 72u8;
__init[3][3].mcs_type[2] = 84u8;
__init[3][3].mcs_type[3] = 32u8;
__init[3][3].mcs_type[4] = 77u8;
__init[3][3].mcs_type[5] = 67u8;
__init[3][3].mcs_type[6] = 83u8;
__init[3][3].mcs_type[7] = 32u8;
__init[3][3].mcs_type[8] = 51u8;
__init[3][3].mcs_type[9] = 32u8;
__init[3][3].mcs_type[10] = 40u8;
__init[3][3].mcs_type[11] = 49u8;
__init[3][3].mcs_type[12] = 54u8;
__init[3][3].mcs_type[13] = 45u8;
__init[3][3].mcs_type[14] = 81u8;
__init[3][3].mcs_type[15] = 65u8;
__init[3][3].mcs_type[16] = 77u8;
__init[3][3].mcs_type[17] = 32u8;
__init[3][3].mcs_type[18] = 49u8;
__init[3][3].mcs_type[19] = 47u8;
__init[3][3].mcs_type[20] = 50u8;
__init[3][3].mcs_type[21] = 41u8;
__init[3][3].mcs_type[22] = 32u8;
__init[3][3].mcs_type[23] = 32u8;
__init[3][3].mcs_type[24] = 32u8;
__init[3][3].valid = (((1 as i32)) as u8);
__init[3][4].mcs_type[0] = 86u8;
__init[3][4].mcs_type[1] = 72u8;
__init[3][4].mcs_type[2] = 84u8;
__init[3][4].mcs_type[3] = 32u8;
__init[3][4].mcs_type[4] = 77u8;
__init[3][4].mcs_type[5] = 67u8;
__init[3][4].mcs_type[6] = 83u8;
__init[3][4].mcs_type[7] = 32u8;
__init[3][4].mcs_type[8] = 52u8;
__init[3][4].mcs_type[9] = 32u8;
__init[3][4].mcs_type[10] = 40u8;
__init[3][4].mcs_type[11] = 49u8;
__init[3][4].mcs_type[12] = 54u8;
__init[3][4].mcs_type[13] = 45u8;
__init[3][4].mcs_type[14] = 81u8;
__init[3][4].mcs_type[15] = 65u8;
__init[3][4].mcs_type[16] = 77u8;
__init[3][4].mcs_type[17] = 32u8;
__init[3][4].mcs_type[18] = 51u8;
__init[3][4].mcs_type[19] = 47u8;
__init[3][4].mcs_type[20] = 52u8;
__init[3][4].mcs_type[21] = 41u8;
__init[3][4].mcs_type[22] = 32u8;
__init[3][4].mcs_type[23] = 32u8;
__init[3][4].mcs_type[24] = 32u8;
__init[3][4].valid = (((1 as i32)) as u8);
__init[3][5].mcs_type[0] = 86u8;
__init[3][5].mcs_type[1] = 72u8;
__init[3][5].mcs_type[2] = 84u8;
__init[3][5].mcs_type[3] = 32u8;
__init[3][5].mcs_type[4] = 77u8;
__init[3][5].mcs_type[5] = 67u8;
__init[3][5].mcs_type[6] = 83u8;
__init[3][5].mcs_type[7] = 32u8;
__init[3][5].mcs_type[8] = 53u8;
__init[3][5].mcs_type[9] = 32u8;
__init[3][5].mcs_type[10] = 40u8;
__init[3][5].mcs_type[11] = 54u8;
__init[3][5].mcs_type[12] = 52u8;
__init[3][5].mcs_type[13] = 45u8;
__init[3][5].mcs_type[14] = 81u8;
__init[3][5].mcs_type[15] = 65u8;
__init[3][5].mcs_type[16] = 77u8;
__init[3][5].mcs_type[17] = 32u8;
__init[3][5].mcs_type[18] = 50u8;
__init[3][5].mcs_type[19] = 47u8;
__init[3][5].mcs_type[20] = 51u8;
__init[3][5].mcs_type[21] = 41u8;
__init[3][5].mcs_type[22] = 32u8;
__init[3][5].mcs_type[23] = 32u8;
__init[3][5].mcs_type[24] = 32u8;
__init[3][5].valid = (((1 as i32)) as u8);
__init[3][6].mcs_type[0] = 86u8;
__init[3][6].mcs_type[1] = 72u8;
__init[3][6].mcs_type[2] = 84u8;
__init[3][6].mcs_type[3] = 32u8;
__init[3][6].mcs_type[4] = 77u8;
__init[3][6].mcs_type[5] = 67u8;
__init[3][6].mcs_type[6] = 83u8;
__init[3][6].mcs_type[7] = 32u8;
__init[3][6].mcs_type[8] = 54u8;
__init[3][6].mcs_type[9] = 32u8;
__init[3][6].mcs_type[10] = 40u8;
__init[3][6].mcs_type[11] = 54u8;
__init[3][6].mcs_type[12] = 52u8;
__init[3][6].mcs_type[13] = 45u8;
__init[3][6].mcs_type[14] = 81u8;
__init[3][6].mcs_type[15] = 65u8;
__init[3][6].mcs_type[16] = 77u8;
__init[3][6].mcs_type[17] = 32u8;
__init[3][6].mcs_type[18] = 51u8;
__init[3][6].mcs_type[19] = 47u8;
__init[3][6].mcs_type[20] = 52u8;
__init[3][6].mcs_type[21] = 41u8;
__init[3][6].mcs_type[22] = 32u8;
__init[3][6].mcs_type[23] = 32u8;
__init[3][6].mcs_type[24] = 32u8;
__init[3][6].valid = (((1 as i32)) as u8);
__init[3][7].mcs_type[0] = 86u8;
__init[3][7].mcs_type[1] = 72u8;
__init[3][7].mcs_type[2] = 84u8;
__init[3][7].mcs_type[3] = 32u8;
__init[3][7].mcs_type[4] = 77u8;
__init[3][7].mcs_type[5] = 67u8;
__init[3][7].mcs_type[6] = 83u8;
__init[3][7].mcs_type[7] = 32u8;
__init[3][7].mcs_type[8] = 55u8;
__init[3][7].mcs_type[9] = 32u8;
__init[3][7].mcs_type[10] = 40u8;
__init[3][7].mcs_type[11] = 54u8;
__init[3][7].mcs_type[12] = 52u8;
__init[3][7].mcs_type[13] = 45u8;
__init[3][7].mcs_type[14] = 81u8;
__init[3][7].mcs_type[15] = 65u8;
__init[3][7].mcs_type[16] = 77u8;
__init[3][7].mcs_type[17] = 32u8;
__init[3][7].mcs_type[18] = 53u8;
__init[3][7].mcs_type[19] = 47u8;
__init[3][7].mcs_type[20] = 54u8;
__init[3][7].mcs_type[21] = 41u8;
__init[3][7].mcs_type[22] = 32u8;
__init[3][7].mcs_type[23] = 32u8;
__init[3][7].mcs_type[24] = 32u8;
__init[3][7].valid = (((1 as i32)) as u8);
__init[3][8].mcs_type[0] = 86u8;
__init[3][8].mcs_type[1] = 72u8;
__init[3][8].mcs_type[2] = 84u8;
__init[3][8].mcs_type[3] = 32u8;
__init[3][8].mcs_type[4] = 77u8;
__init[3][8].mcs_type[5] = 67u8;
__init[3][8].mcs_type[6] = 83u8;
__init[3][8].mcs_type[7] = 32u8;
__init[3][8].mcs_type[8] = 56u8;
__init[3][8].mcs_type[9] = 32u8;
__init[3][8].mcs_type[10] = 40u8;
__init[3][8].mcs_type[11] = 50u8;
__init[3][8].mcs_type[12] = 53u8;
__init[3][8].mcs_type[13] = 54u8;
__init[3][8].mcs_type[14] = 45u8;
__init[3][8].mcs_type[15] = 81u8;
__init[3][8].mcs_type[16] = 65u8;
__init[3][8].mcs_type[17] = 77u8;
__init[3][8].mcs_type[18] = 32u8;
__init[3][8].mcs_type[19] = 51u8;
__init[3][8].mcs_type[20] = 47u8;
__init[3][8].mcs_type[21] = 52u8;
__init[3][8].mcs_type[22] = 41u8;
__init[3][8].mcs_type[23] = 32u8;
__init[3][8].mcs_type[24] = 32u8;
__init[3][8].valid = (((1 as i32)) as u8);
__init[3][9].mcs_type[0] = 86u8;
__init[3][9].mcs_type[1] = 72u8;
__init[3][9].mcs_type[2] = 84u8;
__init[3][9].mcs_type[3] = 32u8;
__init[3][9].mcs_type[4] = 77u8;
__init[3][9].mcs_type[5] = 67u8;
__init[3][9].mcs_type[6] = 83u8;
__init[3][9].mcs_type[7] = 32u8;
__init[3][9].mcs_type[8] = 57u8;
__init[3][9].mcs_type[9] = 32u8;
__init[3][9].mcs_type[10] = 40u8;
__init[3][9].mcs_type[11] = 50u8;
__init[3][9].mcs_type[12] = 53u8;
__init[3][9].mcs_type[13] = 54u8;
__init[3][9].mcs_type[14] = 45u8;
__init[3][9].mcs_type[15] = 81u8;
__init[3][9].mcs_type[16] = 65u8;
__init[3][9].mcs_type[17] = 77u8;
__init[3][9].mcs_type[18] = 32u8;
__init[3][9].mcs_type[19] = 53u8;
__init[3][9].mcs_type[20] = 47u8;
__init[3][9].mcs_type[21] = 54u8;
__init[3][9].mcs_type[22] = 41u8;
__init[3][9].mcs_type[23] = 32u8;
__init[3][9].mcs_type[24] = 32u8;
__init[3][9].valid = (((1 as i32)) as u8);
__init[3][10].mcs_type[0] = 86u8;
__init[3][10].mcs_type[1] = 72u8;
__init[3][10].mcs_type[2] = 84u8;
__init[3][10].mcs_type[3] = 32u8;
__init[3][10].mcs_type[4] = 77u8;
__init[3][10].mcs_type[5] = 67u8;
__init[3][10].mcs_type[6] = 83u8;
__init[3][10].mcs_type[7] = 32u8;
__init[3][10].mcs_type[8] = 49u8;
__init[3][10].mcs_type[9] = 48u8;
__init[3][10].mcs_type[10] = 32u8;
__init[3][10].mcs_type[11] = 40u8;
__init[3][10].mcs_type[12] = 49u8;
__init[3][10].mcs_type[13] = 48u8;
__init[3][10].mcs_type[14] = 50u8;
__init[3][10].mcs_type[15] = 52u8;
__init[3][10].mcs_type[16] = 45u8;
__init[3][10].mcs_type[17] = 81u8;
__init[3][10].mcs_type[18] = 65u8;
__init[3][10].mcs_type[19] = 77u8;
__init[3][10].mcs_type[20] = 32u8;
__init[3][10].mcs_type[21] = 51u8;
__init[3][10].mcs_type[22] = 47u8;
__init[3][10].mcs_type[23] = 52u8;
__init[3][10].mcs_type[24] = 41u8;
__init[3][10].valid = (((1 as i32)) as u8);
__init[3][11].mcs_type[0] = 86u8;
__init[3][11].mcs_type[1] = 72u8;
__init[3][11].mcs_type[2] = 84u8;
__init[3][11].mcs_type[3] = 32u8;
__init[3][11].mcs_type[4] = 77u8;
__init[3][11].mcs_type[5] = 67u8;
__init[3][11].mcs_type[6] = 83u8;
__init[3][11].mcs_type[7] = 32u8;
__init[3][11].mcs_type[8] = 49u8;
__init[3][11].mcs_type[9] = 49u8;
__init[3][11].mcs_type[10] = 32u8;
__init[3][11].mcs_type[11] = 40u8;
__init[3][11].mcs_type[12] = 49u8;
__init[3][11].mcs_type[13] = 48u8;
__init[3][11].mcs_type[14] = 50u8;
__init[3][11].mcs_type[15] = 52u8;
__init[3][11].mcs_type[16] = 45u8;
__init[3][11].mcs_type[17] = 81u8;
__init[3][11].mcs_type[18] = 65u8;
__init[3][11].mcs_type[19] = 77u8;
__init[3][11].mcs_type[20] = 32u8;
__init[3][11].mcs_type[21] = 53u8;
__init[3][11].mcs_type[22] = 47u8;
__init[3][11].mcs_type[23] = 54u8;
__init[3][11].mcs_type[24] = 41u8;
__init[3][11].valid = (((1 as i32)) as u8);
__init[3][12].mcs_type[0] = 73u8;
__init[3][12].mcs_type[1] = 78u8;
__init[3][12].mcs_type[2] = 86u8;
__init[3][12].mcs_type[3] = 65u8;
__init[3][12].mcs_type[4] = 76u8;
__init[3][12].mcs_type[5] = 73u8;
__init[3][12].mcs_type[6] = 68u8;
__init[3][12].mcs_type[7] = 32u8;
__init[3][12].valid = (0 as u8);
__init[3][13].mcs_type[0] = 73u8;
__init[3][13].mcs_type[1] = 78u8;
__init[3][13].mcs_type[2] = 86u8;
__init[3][13].mcs_type[3] = 65u8;
__init[3][13].mcs_type[4] = 76u8;
__init[3][13].mcs_type[5] = 73u8;
__init[3][13].mcs_type[6] = 68u8;
__init[3][13].mcs_type[7] = 32u8;
__init[3][13].valid = (0 as u8);
__init[3][14].mcs_type[0] = 73u8;
__init[3][14].mcs_type[1] = 78u8;
__init[3][14].mcs_type[2] = 86u8;
__init[3][14].mcs_type[3] = 65u8;
__init[3][14].mcs_type[4] = 76u8;
__init[3][14].mcs_type[5] = 73u8;
__init[3][14].mcs_type[6] = 68u8;
__init[3][14].mcs_type[7] = 32u8;
__init[3][14].valid = (0 as u8);
__init[3][15].mcs_type[0] = 73u8;
__init[3][15].mcs_type[1] = 78u8;
__init[3][15].mcs_type[2] = 86u8;
__init[3][15].mcs_type[3] = 65u8;
__init[3][15].mcs_type[4] = 76u8;
__init[3][15].mcs_type[5] = 73u8;
__init[3][15].mcs_type[6] = 68u8;
__init[3][15].mcs_type[7] = 32u8;
__init[3][15].valid = (0 as u8);
__init[4][0].mcs_type[0] = 72u8;
__init[4][0].mcs_type[1] = 69u8;
__init[4][0].mcs_type[2] = 32u8;
__init[4][0].mcs_type[3] = 77u8;
__init[4][0].mcs_type[4] = 67u8;
__init[4][0].mcs_type[5] = 83u8;
__init[4][0].mcs_type[6] = 32u8;
__init[4][0].mcs_type[7] = 48u8;
__init[4][0].mcs_type[8] = 32u8;
__init[4][0].mcs_type[9] = 40u8;
__init[4][0].mcs_type[10] = 66u8;
__init[4][0].mcs_type[11] = 80u8;
__init[4][0].mcs_type[12] = 83u8;
__init[4][0].mcs_type[13] = 75u8;
__init[4][0].mcs_type[14] = 32u8;
__init[4][0].mcs_type[15] = 49u8;
__init[4][0].mcs_type[16] = 47u8;
__init[4][0].mcs_type[17] = 50u8;
__init[4][0].mcs_type[18] = 41u8;
__init[4][0].mcs_type[19] = 32u8;
__init[4][0].mcs_type[20] = 32u8;
__init[4][0].mcs_type[21] = 32u8;
__init[4][0].mcs_type[22] = 32u8;
__init[4][0].mcs_type[23] = 32u8;
__init[4][0].valid = (((1 as i32)) as u8);
__init[4][1].mcs_type[0] = 72u8;
__init[4][1].mcs_type[1] = 69u8;
__init[4][1].mcs_type[2] = 32u8;
__init[4][1].mcs_type[3] = 77u8;
__init[4][1].mcs_type[4] = 67u8;
__init[4][1].mcs_type[5] = 83u8;
__init[4][1].mcs_type[6] = 32u8;
__init[4][1].mcs_type[7] = 49u8;
__init[4][1].mcs_type[8] = 32u8;
__init[4][1].mcs_type[9] = 40u8;
__init[4][1].mcs_type[10] = 81u8;
__init[4][1].mcs_type[11] = 80u8;
__init[4][1].mcs_type[12] = 83u8;
__init[4][1].mcs_type[13] = 75u8;
__init[4][1].mcs_type[14] = 32u8;
__init[4][1].mcs_type[15] = 49u8;
__init[4][1].mcs_type[16] = 47u8;
__init[4][1].mcs_type[17] = 50u8;
__init[4][1].mcs_type[18] = 41u8;
__init[4][1].mcs_type[19] = 32u8;
__init[4][1].mcs_type[20] = 32u8;
__init[4][1].mcs_type[21] = 32u8;
__init[4][1].mcs_type[22] = 32u8;
__init[4][1].mcs_type[23] = 32u8;
__init[4][1].valid = (((1 as i32)) as u8);
__init[4][2].mcs_type[0] = 72u8;
__init[4][2].mcs_type[1] = 69u8;
__init[4][2].mcs_type[2] = 32u8;
__init[4][2].mcs_type[3] = 77u8;
__init[4][2].mcs_type[4] = 67u8;
__init[4][2].mcs_type[5] = 83u8;
__init[4][2].mcs_type[6] = 32u8;
__init[4][2].mcs_type[7] = 50u8;
__init[4][2].mcs_type[8] = 32u8;
__init[4][2].mcs_type[9] = 40u8;
__init[4][2].mcs_type[10] = 81u8;
__init[4][2].mcs_type[11] = 80u8;
__init[4][2].mcs_type[12] = 83u8;
__init[4][2].mcs_type[13] = 75u8;
__init[4][2].mcs_type[14] = 32u8;
__init[4][2].mcs_type[15] = 51u8;
__init[4][2].mcs_type[16] = 47u8;
__init[4][2].mcs_type[17] = 52u8;
__init[4][2].mcs_type[18] = 41u8;
__init[4][2].mcs_type[19] = 32u8;
__init[4][2].mcs_type[20] = 32u8;
__init[4][2].mcs_type[21] = 32u8;
__init[4][2].mcs_type[22] = 32u8;
__init[4][2].mcs_type[23] = 32u8;
__init[4][2].valid = (((1 as i32)) as u8);
__init[4][3].mcs_type[0] = 72u8;
__init[4][3].mcs_type[1] = 69u8;
__init[4][3].mcs_type[2] = 32u8;
__init[4][3].mcs_type[3] = 77u8;
__init[4][3].mcs_type[4] = 67u8;
__init[4][3].mcs_type[5] = 83u8;
__init[4][3].mcs_type[6] = 32u8;
__init[4][3].mcs_type[7] = 51u8;
__init[4][3].mcs_type[8] = 32u8;
__init[4][3].mcs_type[9] = 40u8;
__init[4][3].mcs_type[10] = 49u8;
__init[4][3].mcs_type[11] = 54u8;
__init[4][3].mcs_type[12] = 45u8;
__init[4][3].mcs_type[13] = 81u8;
__init[4][3].mcs_type[14] = 65u8;
__init[4][3].mcs_type[15] = 77u8;
__init[4][3].mcs_type[16] = 32u8;
__init[4][3].mcs_type[17] = 49u8;
__init[4][3].mcs_type[18] = 47u8;
__init[4][3].mcs_type[19] = 50u8;
__init[4][3].mcs_type[20] = 41u8;
__init[4][3].mcs_type[21] = 32u8;
__init[4][3].mcs_type[22] = 32u8;
__init[4][3].mcs_type[23] = 32u8;
__init[4][3].valid = (((1 as i32)) as u8);
__init[4][4].mcs_type[0] = 72u8;
__init[4][4].mcs_type[1] = 69u8;
__init[4][4].mcs_type[2] = 32u8;
__init[4][4].mcs_type[3] = 77u8;
__init[4][4].mcs_type[4] = 67u8;
__init[4][4].mcs_type[5] = 83u8;
__init[4][4].mcs_type[6] = 32u8;
__init[4][4].mcs_type[7] = 52u8;
__init[4][4].mcs_type[8] = 32u8;
__init[4][4].mcs_type[9] = 40u8;
__init[4][4].mcs_type[10] = 49u8;
__init[4][4].mcs_type[11] = 54u8;
__init[4][4].mcs_type[12] = 45u8;
__init[4][4].mcs_type[13] = 81u8;
__init[4][4].mcs_type[14] = 65u8;
__init[4][4].mcs_type[15] = 77u8;
__init[4][4].mcs_type[16] = 32u8;
__init[4][4].mcs_type[17] = 51u8;
__init[4][4].mcs_type[18] = 47u8;
__init[4][4].mcs_type[19] = 52u8;
__init[4][4].mcs_type[20] = 41u8;
__init[4][4].mcs_type[21] = 32u8;
__init[4][4].mcs_type[22] = 32u8;
__init[4][4].mcs_type[23] = 32u8;
__init[4][4].valid = (((1 as i32)) as u8);
__init[4][5].mcs_type[0] = 72u8;
__init[4][5].mcs_type[1] = 69u8;
__init[4][5].mcs_type[2] = 32u8;
__init[4][5].mcs_type[3] = 77u8;
__init[4][5].mcs_type[4] = 67u8;
__init[4][5].mcs_type[5] = 83u8;
__init[4][5].mcs_type[6] = 32u8;
__init[4][5].mcs_type[7] = 53u8;
__init[4][5].mcs_type[8] = 32u8;
__init[4][5].mcs_type[9] = 40u8;
__init[4][5].mcs_type[10] = 54u8;
__init[4][5].mcs_type[11] = 52u8;
__init[4][5].mcs_type[12] = 45u8;
__init[4][5].mcs_type[13] = 81u8;
__init[4][5].mcs_type[14] = 65u8;
__init[4][5].mcs_type[15] = 77u8;
__init[4][5].mcs_type[16] = 32u8;
__init[4][5].mcs_type[17] = 50u8;
__init[4][5].mcs_type[18] = 47u8;
__init[4][5].mcs_type[19] = 51u8;
__init[4][5].mcs_type[20] = 41u8;
__init[4][5].mcs_type[21] = 32u8;
__init[4][5].mcs_type[22] = 32u8;
__init[4][5].mcs_type[23] = 32u8;
__init[4][5].valid = (((1 as i32)) as u8);
__init[4][6].mcs_type[0] = 72u8;
__init[4][6].mcs_type[1] = 69u8;
__init[4][6].mcs_type[2] = 32u8;
__init[4][6].mcs_type[3] = 77u8;
__init[4][6].mcs_type[4] = 67u8;
__init[4][6].mcs_type[5] = 83u8;
__init[4][6].mcs_type[6] = 32u8;
__init[4][6].mcs_type[7] = 54u8;
__init[4][6].mcs_type[8] = 32u8;
__init[4][6].mcs_type[9] = 40u8;
__init[4][6].mcs_type[10] = 54u8;
__init[4][6].mcs_type[11] = 52u8;
__init[4][6].mcs_type[12] = 45u8;
__init[4][6].mcs_type[13] = 81u8;
__init[4][6].mcs_type[14] = 65u8;
__init[4][6].mcs_type[15] = 77u8;
__init[4][6].mcs_type[16] = 32u8;
__init[4][6].mcs_type[17] = 51u8;
__init[4][6].mcs_type[18] = 47u8;
__init[4][6].mcs_type[19] = 52u8;
__init[4][6].mcs_type[20] = 41u8;
__init[4][6].mcs_type[21] = 32u8;
__init[4][6].mcs_type[22] = 32u8;
__init[4][6].mcs_type[23] = 32u8;
__init[4][6].valid = (((1 as i32)) as u8);
__init[4][7].mcs_type[0] = 72u8;
__init[4][7].mcs_type[1] = 69u8;
__init[4][7].mcs_type[2] = 32u8;
__init[4][7].mcs_type[3] = 77u8;
__init[4][7].mcs_type[4] = 67u8;
__init[4][7].mcs_type[5] = 83u8;
__init[4][7].mcs_type[6] = 32u8;
__init[4][7].mcs_type[7] = 55u8;
__init[4][7].mcs_type[8] = 32u8;
__init[4][7].mcs_type[9] = 40u8;
__init[4][7].mcs_type[10] = 54u8;
__init[4][7].mcs_type[11] = 52u8;
__init[4][7].mcs_type[12] = 45u8;
__init[4][7].mcs_type[13] = 81u8;
__init[4][7].mcs_type[14] = 65u8;
__init[4][7].mcs_type[15] = 77u8;
__init[4][7].mcs_type[16] = 32u8;
__init[4][7].mcs_type[17] = 53u8;
__init[4][7].mcs_type[18] = 47u8;
__init[4][7].mcs_type[19] = 54u8;
__init[4][7].mcs_type[20] = 41u8;
__init[4][7].mcs_type[21] = 32u8;
__init[4][7].mcs_type[22] = 32u8;
__init[4][7].mcs_type[23] = 32u8;
__init[4][7].valid = (((1 as i32)) as u8);
__init[4][8].mcs_type[0] = 72u8;
__init[4][8].mcs_type[1] = 69u8;
__init[4][8].mcs_type[2] = 32u8;
__init[4][8].mcs_type[3] = 77u8;
__init[4][8].mcs_type[4] = 67u8;
__init[4][8].mcs_type[5] = 83u8;
__init[4][8].mcs_type[6] = 32u8;
__init[4][8].mcs_type[7] = 56u8;
__init[4][8].mcs_type[8] = 32u8;
__init[4][8].mcs_type[9] = 40u8;
__init[4][8].mcs_type[10] = 50u8;
__init[4][8].mcs_type[11] = 53u8;
__init[4][8].mcs_type[12] = 54u8;
__init[4][8].mcs_type[13] = 45u8;
__init[4][8].mcs_type[14] = 81u8;
__init[4][8].mcs_type[15] = 65u8;
__init[4][8].mcs_type[16] = 77u8;
__init[4][8].mcs_type[17] = 32u8;
__init[4][8].mcs_type[18] = 51u8;
__init[4][8].mcs_type[19] = 47u8;
__init[4][8].mcs_type[20] = 52u8;
__init[4][8].mcs_type[21] = 41u8;
__init[4][8].mcs_type[22] = 32u8;
__init[4][8].mcs_type[23] = 32u8;
__init[4][8].valid = (((1 as i32)) as u8);
__init[4][9].mcs_type[0] = 72u8;
__init[4][9].mcs_type[1] = 69u8;
__init[4][9].mcs_type[2] = 32u8;
__init[4][9].mcs_type[3] = 77u8;
__init[4][9].mcs_type[4] = 67u8;
__init[4][9].mcs_type[5] = 83u8;
__init[4][9].mcs_type[6] = 32u8;
__init[4][9].mcs_type[7] = 57u8;
__init[4][9].mcs_type[8] = 32u8;
__init[4][9].mcs_type[9] = 40u8;
__init[4][9].mcs_type[10] = 50u8;
__init[4][9].mcs_type[11] = 53u8;
__init[4][9].mcs_type[12] = 54u8;
__init[4][9].mcs_type[13] = 45u8;
__init[4][9].mcs_type[14] = 81u8;
__init[4][9].mcs_type[15] = 65u8;
__init[4][9].mcs_type[16] = 77u8;
__init[4][9].mcs_type[17] = 32u8;
__init[4][9].mcs_type[18] = 53u8;
__init[4][9].mcs_type[19] = 47u8;
__init[4][9].mcs_type[20] = 54u8;
__init[4][9].mcs_type[21] = 41u8;
__init[4][9].mcs_type[22] = 32u8;
__init[4][9].mcs_type[23] = 32u8;
__init[4][9].valid = (((1 as i32)) as u8);
__init[4][10].mcs_type[0] = 72u8;
__init[4][10].mcs_type[1] = 69u8;
__init[4][10].mcs_type[2] = 32u8;
__init[4][10].mcs_type[3] = 77u8;
__init[4][10].mcs_type[4] = 67u8;
__init[4][10].mcs_type[5] = 83u8;
__init[4][10].mcs_type[6] = 32u8;
__init[4][10].mcs_type[7] = 49u8;
__init[4][10].mcs_type[8] = 48u8;
__init[4][10].mcs_type[9] = 32u8;
__init[4][10].mcs_type[10] = 40u8;
__init[4][10].mcs_type[11] = 49u8;
__init[4][10].mcs_type[12] = 48u8;
__init[4][10].mcs_type[13] = 50u8;
__init[4][10].mcs_type[14] = 52u8;
__init[4][10].mcs_type[15] = 45u8;
__init[4][10].mcs_type[16] = 81u8;
__init[4][10].mcs_type[17] = 65u8;
__init[4][10].mcs_type[18] = 77u8;
__init[4][10].mcs_type[19] = 32u8;
__init[4][10].mcs_type[20] = 51u8;
__init[4][10].mcs_type[21] = 47u8;
__init[4][10].mcs_type[22] = 52u8;
__init[4][10].mcs_type[23] = 41u8;
__init[4][10].valid = (((1 as i32)) as u8);
__init[4][11].mcs_type[0] = 72u8;
__init[4][11].mcs_type[1] = 69u8;
__init[4][11].mcs_type[2] = 32u8;
__init[4][11].mcs_type[3] = 77u8;
__init[4][11].mcs_type[4] = 67u8;
__init[4][11].mcs_type[5] = 83u8;
__init[4][11].mcs_type[6] = 32u8;
__init[4][11].mcs_type[7] = 49u8;
__init[4][11].mcs_type[8] = 49u8;
__init[4][11].mcs_type[9] = 32u8;
__init[4][11].mcs_type[10] = 40u8;
__init[4][11].mcs_type[11] = 49u8;
__init[4][11].mcs_type[12] = 48u8;
__init[4][11].mcs_type[13] = 50u8;
__init[4][11].mcs_type[14] = 52u8;
__init[4][11].mcs_type[15] = 45u8;
__init[4][11].mcs_type[16] = 81u8;
__init[4][11].mcs_type[17] = 65u8;
__init[4][11].mcs_type[18] = 77u8;
__init[4][11].mcs_type[19] = 32u8;
__init[4][11].mcs_type[20] = 53u8;
__init[4][11].mcs_type[21] = 47u8;
__init[4][11].mcs_type[22] = 54u8;
__init[4][11].mcs_type[23] = 41u8;
__init[4][11].valid = (((1 as i32)) as u8);
__init[4][12].mcs_type[0] = 72u8;
__init[4][12].mcs_type[1] = 69u8;
__init[4][12].mcs_type[2] = 32u8;
__init[4][12].mcs_type[3] = 77u8;
__init[4][12].mcs_type[4] = 67u8;
__init[4][12].mcs_type[5] = 83u8;
__init[4][12].mcs_type[6] = 32u8;
__init[4][12].mcs_type[7] = 49u8;
__init[4][12].mcs_type[8] = 50u8;
__init[4][12].mcs_type[9] = 32u8;
__init[4][12].mcs_type[10] = 40u8;
__init[4][12].mcs_type[11] = 52u8;
__init[4][12].mcs_type[12] = 48u8;
__init[4][12].mcs_type[13] = 57u8;
__init[4][12].mcs_type[14] = 54u8;
__init[4][12].mcs_type[15] = 45u8;
__init[4][12].mcs_type[16] = 81u8;
__init[4][12].mcs_type[17] = 65u8;
__init[4][12].mcs_type[18] = 77u8;
__init[4][12].mcs_type[19] = 32u8;
__init[4][12].mcs_type[20] = 51u8;
__init[4][12].mcs_type[21] = 47u8;
__init[4][12].mcs_type[22] = 52u8;
__init[4][12].mcs_type[23] = 41u8;
__init[4][12].valid = (((1 as i32)) as u8);
__init[4][13].mcs_type[0] = 72u8;
__init[4][13].mcs_type[1] = 69u8;
__init[4][13].mcs_type[2] = 32u8;
__init[4][13].mcs_type[3] = 77u8;
__init[4][13].mcs_type[4] = 67u8;
__init[4][13].mcs_type[5] = 83u8;
__init[4][13].mcs_type[6] = 32u8;
__init[4][13].mcs_type[7] = 49u8;
__init[4][13].mcs_type[8] = 51u8;
__init[4][13].mcs_type[9] = 32u8;
__init[4][13].mcs_type[10] = 40u8;
__init[4][13].mcs_type[11] = 52u8;
__init[4][13].mcs_type[12] = 48u8;
__init[4][13].mcs_type[13] = 57u8;
__init[4][13].mcs_type[14] = 54u8;
__init[4][13].mcs_type[15] = 45u8;
__init[4][13].mcs_type[16] = 81u8;
__init[4][13].mcs_type[17] = 65u8;
__init[4][13].mcs_type[18] = 77u8;
__init[4][13].mcs_type[19] = 32u8;
__init[4][13].mcs_type[20] = 53u8;
__init[4][13].mcs_type[21] = 47u8;
__init[4][13].mcs_type[22] = 54u8;
__init[4][13].mcs_type[23] = 41u8;
__init[4][13].valid = (((1 as i32)) as u8);
__init[4][14].mcs_type[0] = 73u8;
__init[4][14].mcs_type[1] = 78u8;
__init[4][14].mcs_type[2] = 86u8;
__init[4][14].mcs_type[3] = 65u8;
__init[4][14].mcs_type[4] = 76u8;
__init[4][14].mcs_type[5] = 73u8;
__init[4][14].mcs_type[6] = 68u8;
__init[4][14].mcs_type[7] = 32u8;
__init[4][14].valid = (0 as u8);
__init[4][15].mcs_type[0] = 73u8;
__init[4][15].mcs_type[1] = 78u8;
__init[4][15].mcs_type[2] = 86u8;
__init[4][15].mcs_type[3] = 65u8;
__init[4][15].mcs_type[4] = 76u8;
__init[4][15].mcs_type[5] = 73u8;
__init[4][15].mcs_type[6] = 68u8;
__init[4][15].mcs_type[7] = 32u8;
__init[4][15].valid = (0 as u8);
__init[4][16].mcs_type[0] = 73u8;
__init[4][16].mcs_type[1] = 78u8;
__init[4][16].mcs_type[2] = 86u8;
__init[4][16].mcs_type[3] = 65u8;
__init[4][16].mcs_type[4] = 76u8;
__init[4][16].mcs_type[5] = 73u8;
__init[4][16].mcs_type[6] = 68u8;
__init[4][16].mcs_type[7] = 32u8;
__init[4][16].valid = (0 as u8);
__init[5][0].mcs_type[0] = 69u8;
__init[5][0].mcs_type[1] = 72u8;
__init[5][0].mcs_type[2] = 84u8;
__init[5][0].mcs_type[3] = 32u8;
__init[5][0].mcs_type[4] = 77u8;
__init[5][0].mcs_type[5] = 67u8;
__init[5][0].mcs_type[6] = 83u8;
__init[5][0].mcs_type[7] = 32u8;
__init[5][0].mcs_type[8] = 48u8;
__init[5][0].mcs_type[9] = 32u8;
__init[5][0].mcs_type[10] = 40u8;
__init[5][0].mcs_type[11] = 66u8;
__init[5][0].mcs_type[12] = 80u8;
__init[5][0].mcs_type[13] = 83u8;
__init[5][0].mcs_type[14] = 75u8;
__init[5][0].mcs_type[15] = 32u8;
__init[5][0].mcs_type[16] = 49u8;
__init[5][0].mcs_type[17] = 47u8;
__init[5][0].mcs_type[18] = 50u8;
__init[5][0].mcs_type[19] = 41u8;
__init[5][0].mcs_type[20] = 32u8;
__init[5][0].mcs_type[21] = 32u8;
__init[5][0].mcs_type[22] = 32u8;
__init[5][0].mcs_type[23] = 32u8;
__init[5][0].mcs_type[24] = 32u8;
__init[5][0].valid = (((1 as i32)) as u8);
__init[5][1].mcs_type[0] = 69u8;
__init[5][1].mcs_type[1] = 72u8;
__init[5][1].mcs_type[2] = 84u8;
__init[5][1].mcs_type[3] = 32u8;
__init[5][1].mcs_type[4] = 77u8;
__init[5][1].mcs_type[5] = 67u8;
__init[5][1].mcs_type[6] = 83u8;
__init[5][1].mcs_type[7] = 32u8;
__init[5][1].mcs_type[8] = 49u8;
__init[5][1].mcs_type[9] = 32u8;
__init[5][1].mcs_type[10] = 40u8;
__init[5][1].mcs_type[11] = 81u8;
__init[5][1].mcs_type[12] = 80u8;
__init[5][1].mcs_type[13] = 83u8;
__init[5][1].mcs_type[14] = 75u8;
__init[5][1].mcs_type[15] = 32u8;
__init[5][1].mcs_type[16] = 49u8;
__init[5][1].mcs_type[17] = 47u8;
__init[5][1].mcs_type[18] = 50u8;
__init[5][1].mcs_type[19] = 41u8;
__init[5][1].mcs_type[20] = 32u8;
__init[5][1].mcs_type[21] = 32u8;
__init[5][1].mcs_type[22] = 32u8;
__init[5][1].mcs_type[23] = 32u8;
__init[5][1].mcs_type[24] = 32u8;
__init[5][1].valid = (((1 as i32)) as u8);
__init[5][2].mcs_type[0] = 69u8;
__init[5][2].mcs_type[1] = 72u8;
__init[5][2].mcs_type[2] = 84u8;
__init[5][2].mcs_type[3] = 32u8;
__init[5][2].mcs_type[4] = 77u8;
__init[5][2].mcs_type[5] = 67u8;
__init[5][2].mcs_type[6] = 83u8;
__init[5][2].mcs_type[7] = 32u8;
__init[5][2].mcs_type[8] = 50u8;
__init[5][2].mcs_type[9] = 32u8;
__init[5][2].mcs_type[10] = 40u8;
__init[5][2].mcs_type[11] = 81u8;
__init[5][2].mcs_type[12] = 80u8;
__init[5][2].mcs_type[13] = 83u8;
__init[5][2].mcs_type[14] = 75u8;
__init[5][2].mcs_type[15] = 32u8;
__init[5][2].mcs_type[16] = 51u8;
__init[5][2].mcs_type[17] = 47u8;
__init[5][2].mcs_type[18] = 52u8;
__init[5][2].mcs_type[19] = 41u8;
__init[5][2].mcs_type[20] = 32u8;
__init[5][2].mcs_type[21] = 32u8;
__init[5][2].mcs_type[22] = 32u8;
__init[5][2].mcs_type[23] = 32u8;
__init[5][2].mcs_type[24] = 32u8;
__init[5][2].valid = (((1 as i32)) as u8);
__init[5][3].mcs_type[0] = 69u8;
__init[5][3].mcs_type[1] = 72u8;
__init[5][3].mcs_type[2] = 84u8;
__init[5][3].mcs_type[3] = 32u8;
__init[5][3].mcs_type[4] = 77u8;
__init[5][3].mcs_type[5] = 67u8;
__init[5][3].mcs_type[6] = 83u8;
__init[5][3].mcs_type[7] = 32u8;
__init[5][3].mcs_type[8] = 51u8;
__init[5][3].mcs_type[9] = 32u8;
__init[5][3].mcs_type[10] = 40u8;
__init[5][3].mcs_type[11] = 49u8;
__init[5][3].mcs_type[12] = 54u8;
__init[5][3].mcs_type[13] = 45u8;
__init[5][3].mcs_type[14] = 81u8;
__init[5][3].mcs_type[15] = 65u8;
__init[5][3].mcs_type[16] = 77u8;
__init[5][3].mcs_type[17] = 32u8;
__init[5][3].mcs_type[18] = 49u8;
__init[5][3].mcs_type[19] = 47u8;
__init[5][3].mcs_type[20] = 50u8;
__init[5][3].mcs_type[21] = 41u8;
__init[5][3].mcs_type[22] = 32u8;
__init[5][3].mcs_type[23] = 32u8;
__init[5][3].mcs_type[24] = 32u8;
__init[5][3].valid = (((1 as i32)) as u8);
__init[5][4].mcs_type[0] = 69u8;
__init[5][4].mcs_type[1] = 72u8;
__init[5][4].mcs_type[2] = 84u8;
__init[5][4].mcs_type[3] = 32u8;
__init[5][4].mcs_type[4] = 77u8;
__init[5][4].mcs_type[5] = 67u8;
__init[5][4].mcs_type[6] = 83u8;
__init[5][4].mcs_type[7] = 32u8;
__init[5][4].mcs_type[8] = 52u8;
__init[5][4].mcs_type[9] = 32u8;
__init[5][4].mcs_type[10] = 40u8;
__init[5][4].mcs_type[11] = 49u8;
__init[5][4].mcs_type[12] = 54u8;
__init[5][4].mcs_type[13] = 45u8;
__init[5][4].mcs_type[14] = 81u8;
__init[5][4].mcs_type[15] = 65u8;
__init[5][4].mcs_type[16] = 77u8;
__init[5][4].mcs_type[17] = 32u8;
__init[5][4].mcs_type[18] = 51u8;
__init[5][4].mcs_type[19] = 47u8;
__init[5][4].mcs_type[20] = 52u8;
__init[5][4].mcs_type[21] = 41u8;
__init[5][4].mcs_type[22] = 32u8;
__init[5][4].mcs_type[23] = 32u8;
__init[5][4].mcs_type[24] = 32u8;
__init[5][4].valid = (((1 as i32)) as u8);
__init[5][5].mcs_type[0] = 69u8;
__init[5][5].mcs_type[1] = 72u8;
__init[5][5].mcs_type[2] = 84u8;
__init[5][5].mcs_type[3] = 32u8;
__init[5][5].mcs_type[4] = 77u8;
__init[5][5].mcs_type[5] = 67u8;
__init[5][5].mcs_type[6] = 83u8;
__init[5][5].mcs_type[7] = 32u8;
__init[5][5].mcs_type[8] = 53u8;
__init[5][5].mcs_type[9] = 32u8;
__init[5][5].mcs_type[10] = 40u8;
__init[5][5].mcs_type[11] = 54u8;
__init[5][5].mcs_type[12] = 52u8;
__init[5][5].mcs_type[13] = 45u8;
__init[5][5].mcs_type[14] = 81u8;
__init[5][5].mcs_type[15] = 65u8;
__init[5][5].mcs_type[16] = 77u8;
__init[5][5].mcs_type[17] = 32u8;
__init[5][5].mcs_type[18] = 50u8;
__init[5][5].mcs_type[19] = 47u8;
__init[5][5].mcs_type[20] = 51u8;
__init[5][5].mcs_type[21] = 41u8;
__init[5][5].mcs_type[22] = 32u8;
__init[5][5].mcs_type[23] = 32u8;
__init[5][5].mcs_type[24] = 32u8;
__init[5][5].valid = (((1 as i32)) as u8);
__init[5][6].mcs_type[0] = 69u8;
__init[5][6].mcs_type[1] = 72u8;
__init[5][6].mcs_type[2] = 84u8;
__init[5][6].mcs_type[3] = 32u8;
__init[5][6].mcs_type[4] = 77u8;
__init[5][6].mcs_type[5] = 67u8;
__init[5][6].mcs_type[6] = 83u8;
__init[5][6].mcs_type[7] = 32u8;
__init[5][6].mcs_type[8] = 54u8;
__init[5][6].mcs_type[9] = 32u8;
__init[5][6].mcs_type[10] = 40u8;
__init[5][6].mcs_type[11] = 54u8;
__init[5][6].mcs_type[12] = 52u8;
__init[5][6].mcs_type[13] = 45u8;
__init[5][6].mcs_type[14] = 81u8;
__init[5][6].mcs_type[15] = 65u8;
__init[5][6].mcs_type[16] = 77u8;
__init[5][6].mcs_type[17] = 32u8;
__init[5][6].mcs_type[18] = 51u8;
__init[5][6].mcs_type[19] = 47u8;
__init[5][6].mcs_type[20] = 52u8;
__init[5][6].mcs_type[21] = 41u8;
__init[5][6].mcs_type[22] = 32u8;
__init[5][6].mcs_type[23] = 32u8;
__init[5][6].mcs_type[24] = 32u8;
__init[5][6].valid = (((1 as i32)) as u8);
__init[5][7].mcs_type[0] = 69u8;
__init[5][7].mcs_type[1] = 72u8;
__init[5][7].mcs_type[2] = 84u8;
__init[5][7].mcs_type[3] = 32u8;
__init[5][7].mcs_type[4] = 77u8;
__init[5][7].mcs_type[5] = 67u8;
__init[5][7].mcs_type[6] = 83u8;
__init[5][7].mcs_type[7] = 32u8;
__init[5][7].mcs_type[8] = 55u8;
__init[5][7].mcs_type[9] = 32u8;
__init[5][7].mcs_type[10] = 40u8;
__init[5][7].mcs_type[11] = 54u8;
__init[5][7].mcs_type[12] = 52u8;
__init[5][7].mcs_type[13] = 45u8;
__init[5][7].mcs_type[14] = 81u8;
__init[5][7].mcs_type[15] = 65u8;
__init[5][7].mcs_type[16] = 77u8;
__init[5][7].mcs_type[17] = 32u8;
__init[5][7].mcs_type[18] = 53u8;
__init[5][7].mcs_type[19] = 47u8;
__init[5][7].mcs_type[20] = 54u8;
__init[5][7].mcs_type[21] = 41u8;
__init[5][7].mcs_type[22] = 32u8;
__init[5][7].mcs_type[23] = 32u8;
__init[5][7].mcs_type[24] = 32u8;
__init[5][7].valid = (((1 as i32)) as u8);
__init[5][8].mcs_type[0] = 69u8;
__init[5][8].mcs_type[1] = 72u8;
__init[5][8].mcs_type[2] = 84u8;
__init[5][8].mcs_type[3] = 32u8;
__init[5][8].mcs_type[4] = 77u8;
__init[5][8].mcs_type[5] = 67u8;
__init[5][8].mcs_type[6] = 83u8;
__init[5][8].mcs_type[7] = 32u8;
__init[5][8].mcs_type[8] = 56u8;
__init[5][8].mcs_type[9] = 32u8;
__init[5][8].mcs_type[10] = 40u8;
__init[5][8].mcs_type[11] = 50u8;
__init[5][8].mcs_type[12] = 53u8;
__init[5][8].mcs_type[13] = 54u8;
__init[5][8].mcs_type[14] = 45u8;
__init[5][8].mcs_type[15] = 81u8;
__init[5][8].mcs_type[16] = 65u8;
__init[5][8].mcs_type[17] = 77u8;
__init[5][8].mcs_type[18] = 32u8;
__init[5][8].mcs_type[19] = 51u8;
__init[5][8].mcs_type[20] = 47u8;
__init[5][8].mcs_type[21] = 52u8;
__init[5][8].mcs_type[22] = 41u8;
__init[5][8].mcs_type[23] = 32u8;
__init[5][8].mcs_type[24] = 32u8;
__init[5][8].valid = (((1 as i32)) as u8);
__init[5][9].mcs_type[0] = 69u8;
__init[5][9].mcs_type[1] = 72u8;
__init[5][9].mcs_type[2] = 84u8;
__init[5][9].mcs_type[3] = 32u8;
__init[5][9].mcs_type[4] = 77u8;
__init[5][9].mcs_type[5] = 67u8;
__init[5][9].mcs_type[6] = 83u8;
__init[5][9].mcs_type[7] = 32u8;
__init[5][9].mcs_type[8] = 57u8;
__init[5][9].mcs_type[9] = 32u8;
__init[5][9].mcs_type[10] = 40u8;
__init[5][9].mcs_type[11] = 50u8;
__init[5][9].mcs_type[12] = 53u8;
__init[5][9].mcs_type[13] = 54u8;
__init[5][9].mcs_type[14] = 45u8;
__init[5][9].mcs_type[15] = 81u8;
__init[5][9].mcs_type[16] = 65u8;
__init[5][9].mcs_type[17] = 77u8;
__init[5][9].mcs_type[18] = 32u8;
__init[5][9].mcs_type[19] = 53u8;
__init[5][9].mcs_type[20] = 47u8;
__init[5][9].mcs_type[21] = 54u8;
__init[5][9].mcs_type[22] = 41u8;
__init[5][9].mcs_type[23] = 32u8;
__init[5][9].mcs_type[24] = 32u8;
__init[5][9].valid = (((1 as i32)) as u8);
__init[5][10].mcs_type[0] = 69u8;
__init[5][10].mcs_type[1] = 72u8;
__init[5][10].mcs_type[2] = 84u8;
__init[5][10].mcs_type[3] = 32u8;
__init[5][10].mcs_type[4] = 77u8;
__init[5][10].mcs_type[5] = 67u8;
__init[5][10].mcs_type[6] = 83u8;
__init[5][10].mcs_type[7] = 32u8;
__init[5][10].mcs_type[8] = 49u8;
__init[5][10].mcs_type[9] = 48u8;
__init[5][10].mcs_type[10] = 32u8;
__init[5][10].mcs_type[11] = 40u8;
__init[5][10].mcs_type[12] = 49u8;
__init[5][10].mcs_type[13] = 48u8;
__init[5][10].mcs_type[14] = 50u8;
__init[5][10].mcs_type[15] = 52u8;
__init[5][10].mcs_type[16] = 45u8;
__init[5][10].mcs_type[17] = 81u8;
__init[5][10].mcs_type[18] = 65u8;
__init[5][10].mcs_type[19] = 77u8;
__init[5][10].mcs_type[20] = 32u8;
__init[5][10].mcs_type[21] = 51u8;
__init[5][10].mcs_type[22] = 47u8;
__init[5][10].mcs_type[23] = 52u8;
__init[5][10].mcs_type[24] = 41u8;
__init[5][10].valid = (((1 as i32)) as u8);
__init[5][11].mcs_type[0] = 69u8;
__init[5][11].mcs_type[1] = 72u8;
__init[5][11].mcs_type[2] = 84u8;
__init[5][11].mcs_type[3] = 32u8;
__init[5][11].mcs_type[4] = 77u8;
__init[5][11].mcs_type[5] = 67u8;
__init[5][11].mcs_type[6] = 83u8;
__init[5][11].mcs_type[7] = 32u8;
__init[5][11].mcs_type[8] = 49u8;
__init[5][11].mcs_type[9] = 49u8;
__init[5][11].mcs_type[10] = 32u8;
__init[5][11].mcs_type[11] = 40u8;
__init[5][11].mcs_type[12] = 49u8;
__init[5][11].mcs_type[13] = 48u8;
__init[5][11].mcs_type[14] = 50u8;
__init[5][11].mcs_type[15] = 52u8;
__init[5][11].mcs_type[16] = 45u8;
__init[5][11].mcs_type[17] = 81u8;
__init[5][11].mcs_type[18] = 65u8;
__init[5][11].mcs_type[19] = 77u8;
__init[5][11].mcs_type[20] = 32u8;
__init[5][11].mcs_type[21] = 53u8;
__init[5][11].mcs_type[22] = 47u8;
__init[5][11].mcs_type[23] = 54u8;
__init[5][11].mcs_type[24] = 41u8;
__init[5][11].valid = (((1 as i32)) as u8);
__init[5][12].mcs_type[0] = 69u8;
__init[5][12].mcs_type[1] = 72u8;
__init[5][12].mcs_type[2] = 84u8;
__init[5][12].mcs_type[3] = 32u8;
__init[5][12].mcs_type[4] = 77u8;
__init[5][12].mcs_type[5] = 67u8;
__init[5][12].mcs_type[6] = 83u8;
__init[5][12].mcs_type[7] = 32u8;
__init[5][12].mcs_type[8] = 49u8;
__init[5][12].mcs_type[9] = 50u8;
__init[5][12].mcs_type[10] = 32u8;
__init[5][12].mcs_type[11] = 40u8;
__init[5][12].mcs_type[12] = 52u8;
__init[5][12].mcs_type[13] = 48u8;
__init[5][12].mcs_type[14] = 57u8;
__init[5][12].mcs_type[15] = 54u8;
__init[5][12].mcs_type[16] = 45u8;
__init[5][12].mcs_type[17] = 81u8;
__init[5][12].mcs_type[18] = 65u8;
__init[5][12].mcs_type[19] = 77u8;
__init[5][12].mcs_type[20] = 32u8;
__init[5][12].mcs_type[21] = 51u8;
__init[5][12].mcs_type[22] = 47u8;
__init[5][12].mcs_type[23] = 52u8;
__init[5][12].mcs_type[24] = 41u8;
__init[5][12].valid = (((1 as i32)) as u8);
__init[5][13].mcs_type[0] = 69u8;
__init[5][13].mcs_type[1] = 72u8;
__init[5][13].mcs_type[2] = 84u8;
__init[5][13].mcs_type[3] = 32u8;
__init[5][13].mcs_type[4] = 77u8;
__init[5][13].mcs_type[5] = 67u8;
__init[5][13].mcs_type[6] = 83u8;
__init[5][13].mcs_type[7] = 32u8;
__init[5][13].mcs_type[8] = 49u8;
__init[5][13].mcs_type[9] = 51u8;
__init[5][13].mcs_type[10] = 32u8;
__init[5][13].mcs_type[11] = 40u8;
__init[5][13].mcs_type[12] = 52u8;
__init[5][13].mcs_type[13] = 48u8;
__init[5][13].mcs_type[14] = 57u8;
__init[5][13].mcs_type[15] = 54u8;
__init[5][13].mcs_type[16] = 45u8;
__init[5][13].mcs_type[17] = 81u8;
__init[5][13].mcs_type[18] = 65u8;
__init[5][13].mcs_type[19] = 77u8;
__init[5][13].mcs_type[20] = 32u8;
__init[5][13].mcs_type[21] = 53u8;
__init[5][13].mcs_type[22] = 47u8;
__init[5][13].mcs_type[23] = 54u8;
__init[5][13].mcs_type[24] = 41u8;
__init[5][13].valid = (((1 as i32)) as u8);
__init[5][14].mcs_type[0] = 69u8;
__init[5][14].mcs_type[1] = 72u8;
__init[5][14].mcs_type[2] = 84u8;
__init[5][14].mcs_type[3] = 32u8;
__init[5][14].mcs_type[4] = 77u8;
__init[5][14].mcs_type[5] = 67u8;
__init[5][14].mcs_type[6] = 83u8;
__init[5][14].mcs_type[7] = 32u8;
__init[5][14].mcs_type[8] = 49u8;
__init[5][14].mcs_type[9] = 52u8;
__init[5][14].mcs_type[10] = 32u8;
__init[5][14].mcs_type[11] = 40u8;
__init[5][14].mcs_type[12] = 66u8;
__init[5][14].mcs_type[13] = 80u8;
__init[5][14].mcs_type[14] = 83u8;
__init[5][14].mcs_type[15] = 75u8;
__init[5][14].mcs_type[16] = 45u8;
__init[5][14].mcs_type[17] = 68u8;
__init[5][14].mcs_type[18] = 67u8;
__init[5][14].mcs_type[19] = 77u8;
__init[5][14].mcs_type[20] = 32u8;
__init[5][14].mcs_type[21] = 49u8;
__init[5][14].mcs_type[22] = 47u8;
__init[5][14].mcs_type[23] = 50u8;
__init[5][14].mcs_type[24] = 41u8;
__init[5][14].valid = (((1 as i32)) as u8);
__init[5][15].mcs_type[0] = 69u8;
__init[5][15].mcs_type[1] = 72u8;
__init[5][15].mcs_type[2] = 84u8;
__init[5][15].mcs_type[3] = 32u8;
__init[5][15].mcs_type[4] = 77u8;
__init[5][15].mcs_type[5] = 67u8;
__init[5][15].mcs_type[6] = 83u8;
__init[5][15].mcs_type[7] = 32u8;
__init[5][15].mcs_type[8] = 49u8;
__init[5][15].mcs_type[9] = 53u8;
__init[5][15].mcs_type[10] = 32u8;
__init[5][15].mcs_type[11] = 40u8;
__init[5][15].mcs_type[12] = 66u8;
__init[5][15].mcs_type[13] = 80u8;
__init[5][15].mcs_type[14] = 83u8;
__init[5][15].mcs_type[15] = 75u8;
__init[5][15].mcs_type[16] = 45u8;
__init[5][15].mcs_type[17] = 68u8;
__init[5][15].mcs_type[18] = 67u8;
__init[5][15].mcs_type[19] = 77u8;
__init[5][15].mcs_type[20] = 32u8;
__init[5][15].mcs_type[21] = 49u8;
__init[5][15].mcs_type[22] = 47u8;
__init[5][15].mcs_type[23] = 50u8;
__init[5][15].mcs_type[24] = 41u8;
__init[5][15].valid = (((1 as i32)) as u8);
__init[5][16].mcs_type[0] = 73u8;
__init[5][16].mcs_type[1] = 78u8;
__init[5][16].mcs_type[2] = 86u8;
__init[5][16].mcs_type[3] = 65u8;
__init[5][16].mcs_type[4] = 76u8;
__init[5][16].mcs_type[5] = 73u8;
__init[5][16].mcs_type[6] = 68u8;
__init[5][16].mcs_type[7] = 32u8;
__init[5][16].valid = (0 as u8);
__init } };
    pub static cdp_ru_string: [cdp_ru_debug; 16] = unsafe { { let mut __init: [cdp_ru_debug; 16] = core::mem::zeroed();
__init[0].ru_type = ((b"RU_26\0".as_ptr()) as *mut u8);
__init[1].ru_type = ((b"RU_52\0".as_ptr()) as *mut u8);
__init[2].ru_type = ((b"RU_52_26\0".as_ptr()) as *mut u8);
__init[3].ru_type = ((b"RU_106\0".as_ptr()) as *mut u8);
__init[4].ru_type = ((b"RU_106_26\0".as_ptr()) as *mut u8);
__init[5].ru_type = ((b"RU_242\0".as_ptr()) as *mut u8);
__init[6].ru_type = ((b"RU_484\0".as_ptr()) as *mut u8);
__init[7].ru_type = ((b"RU_484_242\0".as_ptr()) as *mut u8);
__init[8].ru_type = ((b"RU_996\0".as_ptr()) as *mut u8);
__init[9].ru_type = ((b"RU_996_484\0".as_ptr()) as *mut u8);
__init[10].ru_type = ((b"RU_996_484_242\0".as_ptr()) as *mut u8);
__init[11].ru_type = ((b"RU_2x996\0".as_ptr()) as *mut u8);
__init[12].ru_type = ((b"RU_2x996_484\0".as_ptr()) as *mut u8);
__init[13].ru_type = ((b"RU_3x996\0".as_ptr()) as *mut u8);
__init[14].ru_type = ((b"RU_3x996_484\0".as_ptr()) as *mut u8);
__init[15].ru_type = ((b"RU_4x996\0".as_ptr()) as *mut u8);
__init } };
}
use __globals::dp_ppdu_rate_string;
use __globals::dp_mu_rate_string;
use __globals::dp_mu_be_rate_string;
pub use __globals::mu_reception_mode;
use __globals::cdp_rate_string;
use __globals::cdp_ru_string;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_print_ring_stat_from_hal: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_print_ring_stat_from_hal ; .previous");

// source line 448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DP_PRINT_STATS(mut fmt: *const u8, mut __kforge_va: ...) {
    let mut soc_void: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: __va_list = core::mem::zeroed::<__va_list>();
    let mut buf_written: u16 = 0 as u16;
    let mut curr_len: u16 = 0 as u16;
    let mut max_len: u16 = 0 as u16;
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    '__lbl_fail: {
        '__lbl_rel_lock: {
            soc_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            buf_written = (0 as u16);
            curr_len = (0 as u16);
            max_len = (0 as u16);
            soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
            soc_void = __cds_get_context((((71 as i32)) as u32), ((b"DP_PRINT_STATS\0".as_ptr()) as *const u8));
            if (!(!(soc_void).is_null())) {
                return;
            }
            soc = cdp_soc_t_to_dp_soc(((soc_void) as *mut cdp_soc_t));
            { let __dst = ((&raw mut (val))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
            qdf_vtrace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((((fmt) as *mut u8)) as *const u8), val);
            if ((!((*(soc)).sysfs_config).is_null()) && ((((*((*(soc)).sysfs_config)).printing_mode) == ((((1 as i32)) as u32))))) {
                if (((*((*(soc)).sysfs_config)).process_id) == (qdf_get_current_pid())) {
                    curr_len = (*((*(soc)).sysfs_config)).curr_buffer_length;
                    max_len = (*((*(soc)).sysfs_config)).max_buffer_length;
                    if ((((((max_len) as i32)).wrapping_sub(((curr_len) as i32)))) <= ((1 as i32))) {
                        break '__lbl_fail;
                    }
                    qdf_spinlock_acquire((((&raw mut (*((*(soc)).sysfs_config)).sysfs_write_user_buffer)) as *mut qdf_spinlock));
                    if !((*((*(soc)).sysfs_config)).buf).is_null() {
                        buf_written = ((vscnprintf(((*((*(soc)).sysfs_config)).buf).wrapping_offset((((curr_len) as i32)) as isize), ((((((max_len) as i32)).wrapping_sub(((curr_len) as i32)))) as u64), fmt, val)) as u16);
                        { let __old = curr_len; let __nv = __old.wrapping_add(((((buf_written) as i32)) as u16)); curr_len = __nv; __nv };
                        if ((((((max_len) as i32)).wrapping_sub(((curr_len) as i32)))) <= ((1 as i32))) {
                            break '__lbl_rel_lock;
                        }
                        { let __old = buf_written; let __nv = __old.wrapping_add(((scnprintf(((*((*(soc)).sysfs_config)).buf).wrapping_offset((((curr_len) as i32)) as isize), ((((((max_len) as i32)).wrapping_sub(((curr_len) as i32)))) as u64), ((b"\n\0".as_ptr()) as *const u8))) as u16)); buf_written = __nv; __nv };
                        { let __lp = ((&raw mut (*((*(soc)).sysfs_config)).curr_buffer_length)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((buf_written) as i32)) as u16)); *__lp = __nv; __nv };
                    }
                    qdf_spinlock_release((((&raw mut (*((*(soc)).sysfs_config)).sysfs_write_user_buffer)) as *mut qdf_spinlock));
                }
            }
            ();
            return;
        } // label: rel_lock
        qdf_spinlock_release((((&raw mut (*((*(soc)).sysfs_config)).sysfs_write_user_buffer)) as *mut qdf_spinlock));
    } // label: fail
    ();
}

// source line 503
unsafe extern "C" fn dp_print_stats_string_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_string_tlv = ((tag_buf) as *mut htt_stats_string_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut data: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_stats_string_tlv\0".as_ptr()) as *const u8), (((510 as i32)) as u32))) as *mut u8);
    if (!(!(data).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_stats_string_tlv\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_STATS_STRING_TLV:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((data).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).data)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"data = %s\n\0".as_ptr()) as *const u8), data);
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
}

// source line 534
unsafe extern "C" fn dp_print_tx_pdev_stats_cmn_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_pdev_cmn_tlv = ((tag_buf) as *mut htt_stats_tx_pdev_cmn_tlv);
    DP_PRINT_STATS(((b"HTT_TX_PDEV_STATS_CMN_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"hw_queued = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).hw_queued);
    DP_PRINT_STATS(((b"hw_reaped = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).hw_reaped);
    DP_PRINT_STATS(((b"underrun = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).underrun);
    DP_PRINT_STATS(((b"hw_paused = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).hw_paused);
    DP_PRINT_STATS(((b"hw_flush = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).hw_flush);
    DP_PRINT_STATS(((b"hw_filt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).hw_filt);
    DP_PRINT_STATS(((b"tx_abort = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_abort);
    DP_PRINT_STATS(((b"mpdu_requeued = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_requed);
    DP_PRINT_STATS(((b"tx_xretry = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_xretry);
    DP_PRINT_STATS(((b"data_rc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).data_rc);
    DP_PRINT_STATS(((b"mpdu_dropped_xretry = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_dropped_xretry);
    DP_PRINT_STATS(((b"illegal_rate_phy_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).illgl_rate_phy_err);
    DP_PRINT_STATS(((b"cont_xretry = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cont_xretry);
    DP_PRINT_STATS(((b"tx_timeout = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_timeout);
    DP_PRINT_STATS(((b"pdev_resets = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).pdev_resets);
    DP_PRINT_STATS(((b"phy_underrun = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).phy_underrun);
    DP_PRINT_STATS(((b"txop_ovf = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).txop_ovf);
    DP_PRINT_STATS(((b"seq_posted = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).seq_posted);
    DP_PRINT_STATS(((b"seq_failed_queueing = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).seq_failed_queueing);
    DP_PRINT_STATS(((b"seq_completed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).seq_completed);
    DP_PRINT_STATS(((b"seq_restarted = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).seq_restarted);
    DP_PRINT_STATS(((b"mu_seq_posted = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_seq_posted);
    DP_PRINT_STATS(((b"seq_switch_hw_paused = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).seq_switch_hw_paused);
    DP_PRINT_STATS(((b"next_seq_posted_dsr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).next_seq_posted_dsr);
    DP_PRINT_STATS(((b"seq_posted_isr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).seq_posted_isr);
    DP_PRINT_STATS(((b"seq_ctrl_cached = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).seq_ctrl_cached);
    DP_PRINT_STATS(((b"mpdu_count_tqm = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_count_tqm);
    DP_PRINT_STATS(((b"msdu_count_tqm = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).msdu_count_tqm);
    DP_PRINT_STATS(((b"mpdu_removed_tqm = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_removed_tqm);
    DP_PRINT_STATS(((b"msdu_removed_tqm = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).msdu_removed_tqm);
    DP_PRINT_STATS(((b"mpdus_sw_flush = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdus_sw_flush);
    DP_PRINT_STATS(((b"mpdus_hw_filter = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdus_hw_filter);
    DP_PRINT_STATS(((b"mpdus_truncated = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdus_truncated);
    DP_PRINT_STATS(((b"mpdus_ack_failed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdus_ack_failed);
    DP_PRINT_STATS(((b"mpdus_expired = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdus_expired);
    DP_PRINT_STATS(((b"mpdus_seq_hw_retry = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdus_seq_hw_retry);
    DP_PRINT_STATS(((b"ack_tlv_proc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ack_tlv_proc);
    DP_PRINT_STATS(((b"coex_abort_mpdu_cnt_valid = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).coex_abort_mpdu_cnt_valid);
    DP_PRINT_STATS(((b"coex_abort_mpdu_cnt = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).coex_abort_mpdu_cnt);
}

// source line 628
unsafe extern "C" fn dp_print_tx_pdev_stats_urrn_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_pdev_underrun_tlv = ((tag_buf) as *mut htt_stats_tx_pdev_underrun_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut urrn_stats: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_stats_urrn_tlv_v\0".as_ptr()) as *const u8), (((635 as i32)) as u32))) as *mut u8);
    if (!(!(urrn_stats).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_pdev_stats_urrn_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1212: u32 = tag_len;
let mut __UNIQUE_ID_y__1213: u32 = (((3 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1212) < (__UNIQUE_ID_y__1213)) { __UNIQUE_ID_x__1212 } else { __UNIQUE_ID_y__1213 }) };
    DP_PRINT_STATS(((b"HTT_TX_PDEV_STATS_URRN_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((urrn_stats).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).urrn_stats)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"urrn_stats = %s\n\0".as_ptr()) as *const u8), urrn_stats);
    __qdf_mem_free(((urrn_stats) as *mut core::ffi::c_void));
}

// source line 659
unsafe extern "C" fn dp_print_tx_pdev_stats_flush_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_pdev_flush_tlv = ((tag_buf) as *mut htt_stats_tx_pdev_flush_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut flush_errs: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_stats_flush_tlv_v\0".as_ptr()) as *const u8), (((666 as i32)) as u32))) as *mut u8);
    if (!(!(flush_errs).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_pdev_stats_flush_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1215: u32 = tag_len;
let mut __UNIQUE_ID_y__1216: u32 = (((150 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1215) < (__UNIQUE_ID_y__1216)) { __UNIQUE_ID_x__1215 } else { __UNIQUE_ID_y__1216 }) };
    DP_PRINT_STATS(((b"HTT_TX_PDEV_STATS_FLUSH_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((flush_errs).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).flush_errs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"flush_errs = %s\n\0".as_ptr()) as *const u8), flush_errs);
    __qdf_mem_free(((flush_errs) as *mut core::ffi::c_void));
}

// source line 692
unsafe extern "C" fn dp_print_tx_pdev_stats_sifs_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_pdev_sifs_tlv = ((tag_buf) as *mut htt_stats_tx_pdev_sifs_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut sifs_status: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_stats_sifs_tlv_v\0".as_ptr()) as *const u8), (((699 as i32)) as u32))) as *mut u8);
    if (!(!(sifs_status).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_pdev_stats_sifs_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1218: u32 = tag_len;
let mut __UNIQUE_ID_y__1219: u32 = (((9 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1218) < (__UNIQUE_ID_y__1219)) { __UNIQUE_ID_x__1218 } else { __UNIQUE_ID_y__1219 }) };
    DP_PRINT_STATS(((b"HTT_TX_PDEV_STATS_SIFS_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((sifs_status).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).sifs_status)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"sifs_status = %s\n\0".as_ptr()) as *const u8), sifs_status);
    __qdf_mem_free(((sifs_status) as *mut core::ffi::c_void));
}

// source line 724
unsafe extern "C" fn dp_print_tx_pdev_stats_phy_err_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_pdev_phy_err_tlv = ((tag_buf) as *mut htt_stats_tx_pdev_phy_err_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut phy_errs: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_stats_phy_err_tlv_v\0".as_ptr()) as *const u8), (((731 as i32)) as u32))) as *mut u8);
    if (!(!(phy_errs).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_pdev_stats_phy_err_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1221: u32 = tag_len;
let mut __UNIQUE_ID_y__1222: u32 = (((18 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1221) < (__UNIQUE_ID_y__1222)) { __UNIQUE_ID_x__1221 } else { __UNIQUE_ID_y__1222 }) };
    DP_PRINT_STATS(((b"HTT_TX_PDEV_STATS_PHY_ERR_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((phy_errs).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).phy_errs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"phy_errs = %s\n\0".as_ptr()) as *const u8), phy_errs);
    __qdf_mem_free(((phy_errs) as *mut core::ffi::c_void));
}

// source line 756
unsafe extern "C" fn dp_print_hw_stats_intr_misc_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_hw_intr_misc_tlv = ((tag_buf) as *mut htt_stats_hw_intr_misc_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut hw_intr_name: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_hw_stats_intr_misc_tlv\0".as_ptr()) as *const u8), (((762 as i32)) as u32))) as *mut u8);
    if (!(!(hw_intr_name).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_hw_stats_intr_misc_tlv\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_HW_STATS_INTR_MISC_TLV:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((hw_intr_name).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (((*((((&raw mut (*(dp_stats_buf)).hw_intr_name)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"hw_intr_name = %s \0".as_ptr()) as *const u8), hw_intr_name);
    DP_PRINT_STATS(((b"mask = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mask);
    DP_PRINT_STATS(((b"count = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).count);
    __qdf_mem_free(((hw_intr_name) as *mut core::ffi::c_void));
}

// source line 789
unsafe extern "C" fn dp_print_hw_stats_wd_timeout_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_hw_wd_timeout_tlv = ((tag_buf) as *mut htt_stats_hw_wd_timeout_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut hw_module_name: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_hw_stats_wd_timeout_tlv\0".as_ptr()) as *const u8), (((795 as i32)) as u32))) as *mut u8);
    if (!(!(hw_module_name).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_hw_stats_wd_timeout_tlv\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_HW_STATS_WD_TIMEOUT_TLV:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((hw_module_name).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (((*((((&raw mut (*(dp_stats_buf)).hw_module_name)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"hw_module_name = %s \0".as_ptr()) as *const u8), hw_module_name);
    DP_PRINT_STATS(((b"count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).count);
    __qdf_mem_free(((hw_module_name) as *mut core::ffi::c_void));
}

// source line 820
unsafe extern "C" fn dp_print_hw_stats_pdev_errs_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_hw_pdev_errs_tlv = ((tag_buf) as *mut htt_stats_hw_pdev_errs_tlv);
    DP_PRINT_STATS(((b"HTT_HW_STATS_PDEV_ERRS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"tx_abort = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_abort);
    DP_PRINT_STATS(((b"tx_abort_fail_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_abort_fail_count);
    DP_PRINT_STATS(((b"rx_abort = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_abort);
    DP_PRINT_STATS(((b"rx_abort_fail_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_abort_fail_count);
    DP_PRINT_STATS(((b"warm_reset = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).warm_reset);
    DP_PRINT_STATS(((b"cold_reset = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cold_reset);
    DP_PRINT_STATS(((b"tx_flush = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_flush);
    DP_PRINT_STATS(((b"tx_glb_reset = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_glb_reset);
    DP_PRINT_STATS(((b"tx_txq_reset = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_txq_reset);
    DP_PRINT_STATS(((b"rx_timeout_reset = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_timeout_reset);
}

// source line 856
unsafe extern "C" fn dp_print_msdu_flow_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut _htt_msdu_flow_stats_tlv = ((tag_buf) as *mut _htt_msdu_flow_stats_tlv);
    DP_PRINT_STATS(((b"HTT_MSDU_FLOW_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"last_update_timestamp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_update_timestamp);
    DP_PRINT_STATS(((b"last_add_timestamp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_add_timestamp);
    DP_PRINT_STATS(((b"last_remove_timestamp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_remove_timestamp);
    DP_PRINT_STATS(((b"total_processed_msdu_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).total_processed_msdu_count);
    DP_PRINT_STATS(((b"cur_msdu_count_in_flowq = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cur_msdu_count_in_flowq);
    DP_PRINT_STATS(((b"sw_peer_id = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sw_peer_id);
    DP_PRINT_STATS(((b"tx_flow_no__tid_num__drop_rule = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_flow_no__tid_num__drop_rule);
}

// source line 884
unsafe extern "C" fn dp_print_tx_tid_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut _htt_tx_tid_stats_tlv = ((tag_buf) as *mut _htt_tx_tid_stats_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tid_name: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_tid_stats_tlv\0".as_ptr()) as *const u8), (((890 as i32)) as u32))) as *mut u8);
    if (!(!(tid_name).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_tid_stats_tlv\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_TX_TID_STATS_TLV:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((tid_name).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (((*((((&raw mut (*(dp_stats_buf)).tid_name)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"tid_name = %s \0".as_ptr()) as *const u8), tid_name);
    DP_PRINT_STATS(((b"sw_peer_id__tid_num = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sw_peer_id__tid_num);
    DP_PRINT_STATS(((b"num_sched_pending__num_ppdu_in_hwq = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_sched_pending__num_ppdu_in_hwq);
    DP_PRINT_STATS(((b"tid_flags = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tid_flags);
    DP_PRINT_STATS(((b"hw_queued = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).hw_queued);
    DP_PRINT_STATS(((b"hw_reaped = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).hw_reaped);
    DP_PRINT_STATS(((b"mpdus_hw_filter = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdus_hw_filter);
    DP_PRINT_STATS(((b"qdepth_bytes = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qdepth_bytes);
    DP_PRINT_STATS(((b"qdepth_num_msdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qdepth_num_msdu);
    DP_PRINT_STATS(((b"qdepth_num_mpdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qdepth_num_mpdu);
    DP_PRINT_STATS(((b"last_scheduled_tsmp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_scheduled_tsmp);
    DP_PRINT_STATS(((b"pause_module_id = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).pause_module_id);
    DP_PRINT_STATS(((b"block_module_id = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).block_module_id);
    DP_PRINT_STATS(((b"tid_tx_airtime = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tid_tx_airtime);
    __qdf_mem_free(((tid_name) as *mut core::ffi::c_void));
}

// source line 939
unsafe extern "C" fn dp_print_tx_tid_stats_v1_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut _htt_tx_tid_stats_v1_tlv = ((tag_buf) as *mut _htt_tx_tid_stats_v1_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tid_name: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_tid_stats_v1_tlv\0".as_ptr()) as *const u8), (((945 as i32)) as u32))) as *mut u8);
    if (!(!(tid_name).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_tid_stats_v1_tlv\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_TX_TID_STATS_V1_TLV:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((tid_name).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (((*((((&raw mut (*(dp_stats_buf)).tid_name)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"tid_name = %s \0".as_ptr()) as *const u8), tid_name);
    DP_PRINT_STATS(((b"sw_peer_id__tid_num = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sw_peer_id__tid_num);
    DP_PRINT_STATS(((b"num_sched_pending__num_ppdu_in_hwq = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_sched_pending__num_ppdu_in_hwq);
    DP_PRINT_STATS(((b"tid_flags = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tid_flags);
    DP_PRINT_STATS(((b"max_qdepth_bytes = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).max_qdepth_bytes);
    DP_PRINT_STATS(((b"max_qdepth_n_msdus = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).max_qdepth_n_msdus);
    DP_PRINT_STATS(((b"rsvd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rsvd);
    DP_PRINT_STATS(((b"qdepth_bytes = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qdepth_bytes);
    DP_PRINT_STATS(((b"qdepth_num_msdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qdepth_num_msdu);
    DP_PRINT_STATS(((b"qdepth_num_mpdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qdepth_num_mpdu);
    DP_PRINT_STATS(((b"last_scheduled_tsmp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_scheduled_tsmp);
    DP_PRINT_STATS(((b"pause_module_id = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).pause_module_id);
    DP_PRINT_STATS(((b"block_module_id = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).block_module_id);
    DP_PRINT_STATS(((b"tid_tx_airtime = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tid_tx_airtime);
    __qdf_mem_free(((tid_name) as *mut core::ffi::c_void));
}

// source line 994
unsafe extern "C" fn dp_print_rx_tid_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut _htt_rx_tid_stats_tlv = ((tag_buf) as *mut _htt_rx_tid_stats_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tid_name: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_tid_stats_tlv\0".as_ptr()) as *const u8), (((1000 as i32)) as u32))) as *mut u8);
    if (!(!(tid_name).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_rx_tid_stats_tlv\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_RX_TID_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"sw_peer_id__tid_num = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sw_peer_id__tid_num);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((tid_name).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (((*((((&raw mut (*(dp_stats_buf)).tid_name)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"tid_name = %s \0".as_ptr()) as *const u8), tid_name);
    DP_PRINT_STATS(((b"dup_in_reorder = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).dup_in_reorder);
    DP_PRINT_STATS(((b"dup_past_outside_window = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).dup_past_outside_window);
    DP_PRINT_STATS(((b"dup_past_within_window = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).dup_past_within_window);
    DP_PRINT_STATS(((b"rxdesc_err_decrypt = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rxdesc_err_decrypt);
    __qdf_mem_free(((tid_name) as *mut core::ffi::c_void));
}

// source line 1033
unsafe extern "C" fn dp_print_counter_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_counter_name_tlv = ((tag_buf) as *mut htt_stats_counter_name_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut counter_name: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_counter_tlv\0".as_ptr()) as *const u8), (((1039 as i32)) as u32))) as *mut u8);
    if (!(!(counter_name).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_counter_tlv\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_COUNTER_TLV:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((counter_name).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (((*((((&raw mut (*(dp_stats_buf)).counter_name)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"counter_name = %s \0".as_ptr()) as *const u8), counter_name);
    DP_PRINT_STATS(((b"count = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).count);
    __qdf_mem_free(((counter_name) as *mut core::ffi::c_void));
}

// source line 1064
unsafe extern "C" fn dp_print_peer_stats_cmn_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_peer_stats_cmn_tlv = ((tag_buf) as *mut htt_stats_peer_stats_cmn_tlv);
    DP_PRINT_STATS(((b"HTT_PEER_STATS_CMN_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"ppdu_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ppdu_cnt);
    DP_PRINT_STATS(((b"mpdu_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_cnt);
    DP_PRINT_STATS(((b"msdu_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).msdu_cnt);
    DP_PRINT_STATS(((b"pause_bitmap = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).pause_bitmap);
    DP_PRINT_STATS(((b"block_bitmap = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).block_bitmap);
    DP_PRINT_STATS(((b"current_timestamp = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).current_timestamp);
    DP_PRINT_STATS(((b"inactive_time = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).inactive_time);
}

// source line 1092
unsafe extern "C" fn dp_print_peer_details_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_peer_details_tlv = ((tag_buf) as *mut htt_stats_peer_details_tlv);
    DP_PRINT_STATS(((b"HTT_PEER_DETAILS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"peer_type = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).peer_type);
    DP_PRINT_STATS(((b"sw_peer_id = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sw_peer_id);
    DP_PRINT_STATS(((b"vdev_pdev_ast_idx = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).vdev_pdev_ast_idx);
    DP_PRINT_STATS(((b"mac_addr(upper 4 bytes) = %u\0".as_ptr()) as *const u8), ((*(dp_stats_buf)).mac_addr).mac_addr31to0);
    DP_PRINT_STATS(((b"mac_addr(lower 2 bytes) = %u\0".as_ptr()) as *const u8), ((*(dp_stats_buf)).mac_addr).mac_addr47to32);
    DP_PRINT_STATS(((b"peer_flags = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).peer_flags);
    DP_PRINT_STATS(((b"qpeer_flags = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qpeer_flags);
}

// source line 1120
unsafe extern "C" fn dp_print_tx_peer_rate_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut _htt_tx_peer_rate_stats_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _htt_tx_peer_rate_stats_tlv);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut index: u16 = 0 as u16;
    let mut tx_gi: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut tx_gi_ext: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut str_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_fail1: {
        dp_stats_buf = ((tag_buf) as *mut _htt_tx_peer_rate_stats_tlv);
        index = (0 as u16);
        tx_gi = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        tx_gi_ext = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        str_buf = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_peer_rate_stats_tlv\0".as_ptr()) as *const u8), (((1128 as i32)) as u32))) as *mut u8);
        if (!(!(str_buf).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_peer_rate_stats_tlv\0".as_ptr()) as *const u8));
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_peer_rate_stats_tlv\0".as_ptr()) as *const u8), (((1137 as i32)) as u32))) as *mut u8);
                (*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_peer_rate_stats_tlv\0".as_ptr()) as *const u8), (((1138 as i32)) as u32))) as *mut u8);
                if (((!(!((*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null()))) || ((!(!((*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for tx_gi\0".as_ptr()) as *const u8), ((b"dp_print_tx_peer_rate_stats_tlv\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                }
            }
        }
        DP_PRINT_STATS(((b"HTT_TX_PEER_RATE_STATS_TLV:\0".as_ptr()) as *const u8));
        DP_PRINT_STATS(((b"tx_ldpc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_ldpc);
        DP_PRINT_STATS(((b"rts_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rts_cnt);
        DP_PRINT_STATS(((b"ack_rssi = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ack_rssi);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_2; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_3; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((12 as i32))), (*((((&raw mut (*(dp_stats_buf)).tx_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_4; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_su_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_5; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((12 as i32))), (*((((&raw mut (*(dp_stats_buf)).tx_su_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_su_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_6; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_mu_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_7; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((12 as i32))), (*((((&raw mut (*(dp_stats_buf)).tx_mu_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_mu_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_8; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((1 as i32))), (*((((&raw mut (*(dp_stats_buf)).tx_nss)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_nss = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_9: bool = true;
            '__kf_loop_9: loop {
                if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_9; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_bw)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_bw = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_10: bool = true;
            '__kf_loop_10: loop {
                if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_10; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_stbc)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_11: bool = true;
            '__kf_loop_11: loop {
                if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_11; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((12 as i32))), (*((((&raw mut (*(dp_stats_buf)).tx_stbc_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_stbc = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_12: bool = true;
            '__kf_loop_12: loop {
                if __kf_first_12 { __kf_first_12 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_12; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_pream)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_pream = %s \0".as_ptr()) as *const u8), str_buf);
        {
            j = (0 as u8);
            let mut __kf_first_13: bool = true;
            '__kf_loop_13: loop {
                if __kf_first_13 { __kf_first_13 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_13; }
                index = (0 as u16);
                {
                    i = (0 as u8);
                    let mut __kf_first_14: bool = true;
                    '__kf_loop_14: loop {
                        if __kf_first_14 { __kf_first_14 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_14; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).tx_gi)) as *mut [u32; 12])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"tx_gi[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        {
            j = (0 as u8);
            let mut __kf_first_15: bool = true;
            '__kf_loop_15: loop {
                if __kf_first_15 { __kf_first_15 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_15; }
                index = (0 as u16);
                {
                    i = (0 as u8);
                    let mut __kf_first_16: bool = true;
                    '__kf_loop_16: loop {
                        if __kf_first_16 { __kf_first_16 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_16; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).tx_gi_ext)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"tx_gi_ext[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_17: bool = true;
            '__kf_loop_17: loop {
                if __kf_first_17 { __kf_first_17 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_17; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_dcm)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_dcm = %s\n\0".as_ptr()) as *const u8), str_buf);
    } // label: fail1
    {
        i = (0 as u8);
        let mut __kf_first_18: bool = true;
        '__kf_loop_18: loop {
            if __kf_first_18 { __kf_first_18 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_18; }
            if !((*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
            if !((*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
        }
    }
    __qdf_mem_free(((str_buf) as *mut core::ffi::c_void));
}

// source line 1291
unsafe extern "C" fn dp_print_rx_peer_rate_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut _htt_rx_peer_rate_stats_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _htt_rx_peer_rate_stats_tlv);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut index: u16 = 0 as u16;
    let mut rssi_chain: [*mut u8; 8] = core::mem::zeroed::<[*mut u8; 8]>();
    let mut rx_gi: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut rx_gi_ext: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut str_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_fail1: {
        dp_stats_buf = ((tag_buf) as *mut _htt_rx_peer_rate_stats_tlv);
        index = (0 as u16);
        rssi_chain = { let mut __init: [*mut u8; 8] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        rx_gi = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        rx_gi_ext = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        str_buf = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_peer_rate_stats_tlv\0".as_ptr()) as *const u8), (((1300 as i32)) as u32))) as *mut u8);
        if (!(!(str_buf).is_null())) {
            qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_rx_peer_rate_stats_tlv\0".as_ptr()) as *const u8));
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_peer_rate_stats_tlv\0".as_ptr()) as *const u8), (((1308 as i32)) as u32))) as *mut u8);
                if (!(!((*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for rssi_chain\0".as_ptr()) as *const u8), ((b"dp_print_rx_peer_rate_stats_tlv\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                }
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_peer_rate_stats_tlv\0".as_ptr()) as *const u8), (((1316 as i32)) as u32))) as *mut u8);
                (*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_peer_rate_stats_tlv\0".as_ptr()) as *const u8), (((1317 as i32)) as u32))) as *mut u8);
                if (((!(!((*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null()))) || ((!(!((*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for rx_gi\0".as_ptr()) as *const u8), ((b"dp_print_rx_peer_rate_stats_tlv\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                }
            }
        }
        DP_PRINT_STATS(((b"HTT_RX_PEER_RATE_STATS_TLV:\0".as_ptr()) as *const u8));
        DP_PRINT_STATS(((b"nsts = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).nsts);
        DP_PRINT_STATS(((b"rx_ldpc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_ldpc);
        DP_PRINT_STATS(((b"rts_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rts_cnt);
        DP_PRINT_STATS(((b"rssi_mgmt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rssi_mgmt);
        DP_PRINT_STATS(((b"rssi_data = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rssi_data);
        DP_PRINT_STATS(((b"rssi_comb = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rssi_comb);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_3; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_4; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((12 as i32))), (*((((&raw mut (*(dp_stats_buf)).rx_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_5; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((1 as i32))), (*((((&raw mut (*(dp_stats_buf)).rx_nss)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_nss = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_6; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_dcm)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_dcm = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_7; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_stbc)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_8; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((12 as i32))), (*((((&raw mut (*(dp_stats_buf)).rx_stbc_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_stbc = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_9: bool = true;
            '__kf_loop_9: loop {
                if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_9; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_bw)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_bw = %s \0".as_ptr()) as *const u8), str_buf);
        {
            j = (0 as u8);
            let mut __kf_first_10: bool = true;
            '__kf_loop_10: loop {
                if __kf_first_10 { __kf_first_10 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((8 as i32)))) { break '__kf_loop_10; }
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                index = (0 as u16);
                {
                    i = (0 as u8);
                    let mut __kf_first_11: bool = true;
                    '__kf_loop_11: loop {
                        if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_11; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (((*((((((((&raw mut (*(dp_stats_buf)).rssi_chain)) as *mut [u8; 4])).wrapping_offset((j) as isize))) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rssi_chain[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        {
            j = (0 as u8);
            let mut __kf_first_12: bool = true;
            '__kf_loop_12: loop {
                if __kf_first_12 { __kf_first_12 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_12; }
                index = (0 as u16);
                {
                    i = (0 as u8);
                    let mut __kf_first_13: bool = true;
                    '__kf_loop_13: loop {
                        if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_13; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).rx_gi)) as *mut [u32; 12])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_gi[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        {
            j = (0 as u8);
            let mut __kf_first_14: bool = true;
            '__kf_loop_14: loop {
                if __kf_first_14 { __kf_first_14 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_14; }
                index = (0 as u16);
                {
                    i = (0 as u8);
                    let mut __kf_first_15: bool = true;
                    '__kf_loop_15: loop {
                        if __kf_first_15 { __kf_first_15 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_15; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).rx_gi_ext)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_gi_ext[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_16: bool = true;
            '__kf_loop_16: loop {
                if __kf_first_16 { __kf_first_16 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_16; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_pream)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_pream = %s\n\0".as_ptr()) as *const u8), str_buf);
    } // label: fail1
    {
        i = (0 as u8);
        let mut __kf_first_17: bool = true;
        '__kf_loop_17: loop {
            if __kf_first_17 { __kf_first_17 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_17; }
            if (!(!((*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                break '__kf_loop_17;
            }
            __qdf_mem_free((((*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_18: bool = true;
        '__kf_loop_18: loop {
            if __kf_first_18 { __kf_first_18 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_18; }
            if !((*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
            if !((*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
        }
    }
    __qdf_mem_free(((str_buf) as *mut core::ffi::c_void));
}

// source line 1461
unsafe extern "C" fn dp_print_tx_hwq_mu_mimo_sch_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_hwq_mumimo_sch_stats_tlv = ((tag_buf) as *mut htt_stats_tx_hwq_mumimo_sch_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_HWQ_MU_MIMO_SCH_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mu_mimo_sch_posted = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_sch_posted);
    DP_PRINT_STATS(((b"mu_mimo_sch_failed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_sch_failed);
    DP_PRINT_STATS(((b"mu_mimo_ppdu_posted = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_ppdu_posted);
}

// source line 1481
unsafe extern "C" fn dp_print_tx_hwq_mu_mimo_mpdu_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_hwq_mumimo_mpdu_stats_tlv = ((tag_buf) as *mut htt_stats_tx_hwq_mumimo_mpdu_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_HWQ_MU_MIMO_MPDU_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mu_mimo_mpdus_queued_usr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_mpdus_queued_usr);
    DP_PRINT_STATS(((b"mu_mimo_mpdus_tried_usr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_mpdus_tried_usr);
    DP_PRINT_STATS(((b"mu_mimo_mpdus_failed_usr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_mpdus_failed_usr);
    DP_PRINT_STATS(((b"mu_mimo_mpdus_requeued_usr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_mpdus_requeued_usr);
    DP_PRINT_STATS(((b"mu_mimo_err_no_ba_usr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_err_no_ba_usr);
    DP_PRINT_STATS(((b"mu_mimo_mpdu_underrun_usr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_mpdu_underrun_usr);
    DP_PRINT_STATS(((b"mu_mimo_ampdu_underrun_usr = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_ampdu_underrun_usr);
}

// source line 1509
#[inline(always)]
unsafe extern "C" fn dp_print_tx_hwq_mu_mimo_cmn_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_hwq_mumimo_cmn_stats_tlv = ((tag_buf) as *mut htt_stats_tx_hwq_mumimo_cmn_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_HWQ_MU_MIMO_CMN_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__hwq_id__word = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__hwq_id__word);
}

// source line 1525
unsafe extern "C" fn dp_print_tx_hwq_stats_cmn_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_hwq_cmn_tlv = ((tag_buf) as *mut htt_stats_tx_hwq_cmn_tlv);
    DP_PRINT_STATS(((b"HTT_TX_HWQ_STATS_CMN_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__hwq_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__hwq_id__word);
    DP_PRINT_STATS(((b"xretry = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).xretry);
    DP_PRINT_STATS(((b"underrun_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).underrun_cnt);
    DP_PRINT_STATS(((b"flush_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).flush_cnt);
    DP_PRINT_STATS(((b"filt_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).filt_cnt);
    DP_PRINT_STATS(((b"null_mpdu_bmap = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).null_mpdu_bmap);
    DP_PRINT_STATS(((b"user_ack_failure = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_ack_failure);
    DP_PRINT_STATS(((b"ack_tlv_proc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ack_tlv_proc);
    DP_PRINT_STATS(((b"sched_id_proc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sched_id_proc);
    DP_PRINT_STATS(((b"null_mpdu_tx_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).null_mpdu_tx_count);
    DP_PRINT_STATS(((b"mpdu_bmap_not_recvd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_bmap_not_recvd);
    DP_PRINT_STATS(((b"num_bar = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_bar);
    DP_PRINT_STATS(((b"rts = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rts);
    DP_PRINT_STATS(((b"cts2self = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cts2self);
    DP_PRINT_STATS(((b"qos_null = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qos_null);
    DP_PRINT_STATS(((b"mpdu_tried_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_tried_cnt);
    DP_PRINT_STATS(((b"mpdu_queued_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_queued_cnt);
    DP_PRINT_STATS(((b"mpdu_ack_fail_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_ack_fail_cnt);
    DP_PRINT_STATS(((b"mpdu_filt_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_filt_cnt);
    DP_PRINT_STATS(((b"false_mpdu_ack_count = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).false_mpdu_ack_count);
}

// source line 1580
unsafe extern "C" fn dp_print_tx_hwq_difs_latency_stats_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_hwq_difs_latency_tlv = ((tag_buf) as *mut htt_stats_tx_hwq_difs_latency_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut difs_latency_hist: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_hwq_difs_latency_stats_tlv_v\0".as_ptr()) as *const u8), (((1587 as i32)) as u32))) as *mut u8);
    if (!(!(difs_latency_hist).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_hwq_difs_latency_stats_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1224: u32 = tag_len;
let mut __UNIQUE_ID_y__1225: u32 = (((10 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1224) < (__UNIQUE_ID_y__1225)) { __UNIQUE_ID_x__1224 } else { __UNIQUE_ID_y__1225 }) };
    DP_PRINT_STATS(((b"HTT_TX_HWQ_DIFS_LATENCY_STATS_TLV_V:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"hist_intvl = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).hist_intvl);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((difs_latency_hist).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).difs_latency_hist)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"difs_latency_hist = %s\n\0".as_ptr()) as *const u8), difs_latency_hist);
    __qdf_mem_free(((difs_latency_hist) as *mut core::ffi::c_void));
}

// source line 1617
unsafe extern "C" fn dp_print_tx_hwq_cmd_result_stats_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_hwq_cmd_result_tlv = ((tag_buf) as *mut htt_stats_tx_hwq_cmd_result_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut cmd_result: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_hwq_cmd_result_stats_tlv_v\0".as_ptr()) as *const u8), (((1624 as i32)) as u32))) as *mut u8);
    if (!(!(cmd_result).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_hwq_cmd_result_stats_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1227: u32 = tag_len;
let mut __UNIQUE_ID_y__1228: u32 = (((13 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1227) < (__UNIQUE_ID_y__1228)) { __UNIQUE_ID_x__1227 } else { __UNIQUE_ID_y__1228 }) };
    DP_PRINT_STATS(((b"HTT_TX_HWQ_CMD_RESULT_STATS_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((cmd_result).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).cmd_result)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"cmd_result = %s \0".as_ptr()) as *const u8), cmd_result);
    __qdf_mem_free(((cmd_result) as *mut core::ffi::c_void));
}

// source line 1649
unsafe extern "C" fn dp_print_tx_hwq_cmd_stall_stats_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_hwq_cmd_stall_tlv = ((tag_buf) as *mut htt_stats_tx_hwq_cmd_stall_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut cmd_stall_status: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_hwq_cmd_stall_stats_tlv_v\0".as_ptr()) as *const u8), (((1656 as i32)) as u32))) as *mut u8);
    if (!(!(cmd_stall_status).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_hwq_cmd_stall_stats_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1230: u32 = tag_len;
let mut __UNIQUE_ID_y__1231: u32 = (((5 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1230) < (__UNIQUE_ID_y__1231)) { __UNIQUE_ID_x__1230 } else { __UNIQUE_ID_y__1231 }) };
    DP_PRINT_STATS(((b"HTT_TX_HWQ_CMD_STALL_STATS_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((cmd_stall_status).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).cmd_stall_status)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"cmd_stall_status = %s\n\0".as_ptr()) as *const u8), cmd_stall_status);
    __qdf_mem_free(((cmd_stall_status) as *mut core::ffi::c_void));
}

// source line 1682
unsafe extern "C" fn dp_print_tx_hwq_fes_result_stats_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_hwq_fes_status_tlv = ((tag_buf) as *mut htt_stats_tx_hwq_fes_status_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut fes_result: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_hwq_fes_result_stats_tlv_v\0".as_ptr()) as *const u8), (((1689 as i32)) as u32))) as *mut u8);
    if (!(!(fes_result).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_hwq_fes_result_stats_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1233: u32 = tag_len;
let mut __UNIQUE_ID_y__1234: u32 = (((10 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1233) < (__UNIQUE_ID_y__1234)) { __UNIQUE_ID_x__1233 } else { __UNIQUE_ID_y__1234 }) };
    DP_PRINT_STATS(((b"HTT_TX_HWQ_FES_RESULT_STATS_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((fes_result).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).fes_result)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"fes_result = %s \0".as_ptr()) as *const u8), fes_result);
    __qdf_mem_free(((fes_result) as *mut core::ffi::c_void));
}

// source line 1714
unsafe extern "C" fn dp_print_tx_selfgen_cmn_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_selfgen_cmn_stats_tlv = ((tag_buf) as *mut htt_stats_tx_selfgen_cmn_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_SELFGEN_CMN_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"su_bar = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).su_bar);
    DP_PRINT_STATS(((b"rts = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rts);
    DP_PRINT_STATS(((b"cts2self = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cts2self);
    DP_PRINT_STATS(((b"qos_null = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qos_null);
    DP_PRINT_STATS(((b"delayed_bar_1 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).delayed_bar_1);
    DP_PRINT_STATS(((b"delayed_bar_2 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).delayed_bar_2);
    DP_PRINT_STATS(((b"delayed_bar_3 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).delayed_bar_3);
    DP_PRINT_STATS(((b"delayed_bar_4 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).delayed_bar_4);
    DP_PRINT_STATS(((b"delayed_bar_5 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).delayed_bar_5);
    DP_PRINT_STATS(((b"delayed_bar_6 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).delayed_bar_6);
    DP_PRINT_STATS(((b"delayed_bar_7 = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).delayed_bar_7);
}

// source line 1751
unsafe extern "C" fn dp_print_tx_selfgen_ac_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_selfgen_ac_stats_tlv = ((tag_buf) as *mut htt_stats_tx_selfgen_ac_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_SELFGEN_AC_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"ac_su_ndpa = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_su_ndpa);
    DP_PRINT_STATS(((b"ac_su_ndp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_su_ndp);
    DP_PRINT_STATS(((b"ac_mu_mimo_ndpa = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_ndpa);
    DP_PRINT_STATS(((b"ac_mu_mimo_ndp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_ndp);
    DP_PRINT_STATS(((b"ac_mu_mimo_brpoll_1 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_brpoll_1);
    DP_PRINT_STATS(((b"ac_mu_mimo_brpoll_2 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_brpoll_2);
    DP_PRINT_STATS(((b"ac_mu_mimo_brpoll_3 = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_brpoll_3);
}

// source line 1779
unsafe extern "C" fn dp_print_tx_selfgen_ax_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_selfgen_ax_stats_tlv = ((tag_buf) as *mut htt_stats_tx_selfgen_ax_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_SELFGEN_AX_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"ax_su_ndpa = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_su_ndpa);
    DP_PRINT_STATS(((b"ax_su_ndp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_su_ndp);
    DP_PRINT_STATS(((b"ax_mu_mimo_ndpa = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_ndpa);
    DP_PRINT_STATS(((b"ax_mu_mimo_ndp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_ndp);
    DP_PRINT_STATS(((b"ax_mu_mimo_brpoll_1 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brpoll_1);
    DP_PRINT_STATS(((b"ax_mu_mimo_brpoll_2 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brpoll_2);
    DP_PRINT_STATS(((b"ax_mu_mimo_brpoll_3 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brpoll_3);
    DP_PRINT_STATS(((b"ax_mu_mimo_brpoll_4 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brpoll_4);
    DP_PRINT_STATS(((b"ax_mu_mimo_brpoll_5 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brpoll_5);
    DP_PRINT_STATS(((b"ax_mu_mimo_brpoll_6 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brpoll_6);
    DP_PRINT_STATS(((b"ax_mu_mimo_brpoll_7 = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brpoll_7);
    DP_PRINT_STATS(((b"ax_basic_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_basic_trigger);
    DP_PRINT_STATS(((b"ax_bsr_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_bsr_trigger);
    DP_PRINT_STATS(((b"ax_mu_bar_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_bar_trigger);
    DP_PRINT_STATS(((b"ax_mu_rts_trigger = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_rts_trigger);
}

// source line 1823
unsafe extern "C" fn dp_print_tx_selfgen_ac_err_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_selfgen_ac_err_stats_tlv = ((tag_buf) as *mut htt_stats_tx_selfgen_ac_err_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_SELFGEN_AC_ERR_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"ac_su_ndp_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_su_ndp_err);
    DP_PRINT_STATS(((b"ac_su_ndpa_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_su_ndpa_err);
    DP_PRINT_STATS(((b"ac_mu_mimo_ndpa_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_ndpa_err);
    DP_PRINT_STATS(((b"ac_mu_mimo_ndp_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_ndp_err);
    DP_PRINT_STATS(((b"ac_mu_mimo_brp1_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_brp1_err);
    DP_PRINT_STATS(((b"ac_mu_mimo_brp2_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_brp2_err);
    DP_PRINT_STATS(((b"ac_mu_mimo_brp3_err = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_brp3_err);
}

// source line 1850
unsafe extern "C" fn dp_print_tx_selfgen_be_err_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_selfgen_be_err_stats_tlv = ((tag_buf) as *mut htt_stats_tx_selfgen_be_err_stats_tlv);
    let mut i: u16 = 0 as u16;
    DP_PRINT_STATS(((b"HTT_TX_SELFGEN_BE_ERR_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"be_su_ndp_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_su_ndp_err);
    DP_PRINT_STATS(((b"be_su_ndpa_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_su_ndpa_err);
    DP_PRINT_STATS(((b"be_mu_mimo_ndpa_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_mimo_ndpa_err);
    DP_PRINT_STATS(((b"be_mu_mimo_ndp_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_mimo_ndp_err);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_1; }
            DP_PRINT_STATS(((b"be_mu_mimo_brp_err_%d: %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).be_mu_mimo_brp_err)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    DP_PRINT_STATS(((b"be_basic_trigger_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_basic_trigger_err);
    DP_PRINT_STATS(((b"be_bsr_trigger_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_bsr_trigger_err);
    DP_PRINT_STATS(((b"be_mu_bar_trigger_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_bar_trigger_err);
    DP_PRINT_STATS(((b"be_mu_rts_trigger_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_rts_trigger_err);
    DP_PRINT_STATS(((b"be_ulmumimo_trigger_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_ulmumimo_trigger_err);
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_2; }
            DP_PRINT_STATS(((b"be_mu_mimo_brp_err_num_cbf_received _%d: %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).be_mu_mimo_brp_err_num_cbf_received)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    DP_PRINT_STATS(((b"be_su_ndpa_flushed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_su_ndpa_flushed);
    DP_PRINT_STATS(((b"be_su_ndp_flushed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_su_ndp_flushed);
    DP_PRINT_STATS(((b"be_mu_mimo_ndpa_flushed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_mimo_ndpa_flushed);
    DP_PRINT_STATS(((b"be_mu_mimo_ndp_flushed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_mimo_ndp_flushed);
    {
        i = (0 as u16);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_3; }
            DP_PRINT_STATS(((b"be_mu_mimo_brpoll_flushed_%d: %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).be_mu_mimo_brpoll_flushed)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    {
        i = (0 as u16);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_4; }
            DP_PRINT_STATS(((b"be_ul_mumimo_trigger_err_%d: %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).be_ul_mumimo_trigger_err)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 1903
unsafe extern "C" fn dp_print_tx_selfgen_be_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_selfgen_be_stats_tlv = ((tag_buf) as *mut htt_stats_tx_selfgen_be_stats_tlv);
    let mut i: u16 = 0 as u16;
    DP_PRINT_STATS(((b"HTT_TX_SELFGEN_BE_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"be_su_ndpa = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_su_ndpa);
    DP_PRINT_STATS(((b"be_su_ndp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_su_ndp);
    DP_PRINT_STATS(((b"be_mu_mimo_ndpa = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_mimo_ndpa);
    DP_PRINT_STATS(((b"be_mu_mimo_ndp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_mimo_ndp);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_1; }
            DP_PRINT_STATS(((b"be_mu_mimo_brpoll_%d = %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).be_mu_mimo_brpoll)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    DP_PRINT_STATS(((b"be_basic_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_basic_trigger);
    DP_PRINT_STATS(((b"be_bsr_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_bsr_trigger);
    DP_PRINT_STATS(((b"be_mu_bar_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_bar_trigger);
    DP_PRINT_STATS(((b"be_mu_rts_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_rts_trigger);
    DP_PRINT_STATS(((b"be_ulmumimo_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_ulmumimo_trigger);
    DP_PRINT_STATS(((b"be_su_ndpa_queued = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_su_ndpa_queued);
    DP_PRINT_STATS(((b"be_su_ndp_queued = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_su_ndp_queued);
    DP_PRINT_STATS(((b"be_mu_mimo_ndpa_queued = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_mimo_ndpa_queued);
    DP_PRINT_STATS(((b"be_mu_mimo_ndp_queued = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).be_mu_mimo_ndp_queued);
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_2; }
            DP_PRINT_STATS(((b"be_mu_mimo_brpoll_queued_%d = %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).be_mu_mimo_brpoll_queued)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    {
        i = (0 as u16);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_3; }
            DP_PRINT_STATS(((b"be_ul_mumimo_trigger_%d = %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).be_ul_mumimo_trigger)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 1953
unsafe extern "C" fn dp_print_tx_selfgen_ax_err_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_selfgen_ax_err_stats_tlv = ((tag_buf) as *mut htt_stats_tx_selfgen_ax_err_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_SELFGEN_AX_ERR_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"ax_su_ndp_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_su_ndp_err);
    DP_PRINT_STATS(((b"ax_su_ndpa_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_su_ndpa_err);
    DP_PRINT_STATS(((b"ax_mu_mimo_ndpa_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_ndpa_err);
    DP_PRINT_STATS(((b"ax_mu_mimo_ndp_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_ndp_err);
    DP_PRINT_STATS(((b"ax_mu_mimo_brp1_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brp1_err);
    DP_PRINT_STATS(((b"ax_mu_mimo_brp2_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brp2_err);
    DP_PRINT_STATS(((b"ax_mu_mimo_brp3_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brp3_err);
    DP_PRINT_STATS(((b"ax_mu_mimo_brp4_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brp4_err);
    DP_PRINT_STATS(((b"ax_mu_mimo_brp5_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brp5_err);
    DP_PRINT_STATS(((b"ax_mu_mimo_brp6_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brp6_err);
    DP_PRINT_STATS(((b"ax_mu_mimo_brp7_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_brp7_err);
    DP_PRINT_STATS(((b"ax_basic_trigger_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_basic_trigger_err);
    DP_PRINT_STATS(((b"ax_bsr_trigger_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_bsr_trigger_err);
    DP_PRINT_STATS(((b"ax_mu_bar_trigger_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_bar_trigger_err);
    DP_PRINT_STATS(((b"ax_mu_rts_trigger_err = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_rts_trigger_err);
}

// source line 1997
unsafe extern "C" fn dp_print_tx_sounding_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_sounding_stats_tlv = ((tag_buf) as *mut htt_stats_tx_sounding_stats_tlv);
    let mut i: u16 = 0 as u16;
    let mut max_bw: u16 = (((4 as i32)) as u16);
    match (((*(dp_stats_buf)).tx_sounding_mode) as i128) {
        0 => '__kf_sw_1: {
            DP_PRINT_STATS(((b"\n HTT_TX_AC_SOUNDING_STATS_TLV: \0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"ac_cbf_20 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"ac_cbf_40 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"ac_cbf_80 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"ac_cbf_160 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                    DP_PRINT_STATS(((b"Sounding User %d = 20MHz: %d, 40MHz : %d, 80MHz: %d, 160MHz: %d\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((i) as i32)).wrapping_mul(((max_bw) as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((((i) as i32)).wrapping_mul(((max_bw) as i32)))).wrapping_add((1 as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((((i) as i32)).wrapping_mul(((max_bw) as i32)))).wrapping_add((2 as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((((i) as i32)).wrapping_mul(((max_bw) as i32)))).wrapping_add((3 as i32)))) as isize)));
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            DP_PRINT_STATS(((b"\n HTT_TX_AX_SOUNDING_STATS_TLV: \0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"ax_cbf_20 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"ax_cbf_40 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"ax_cbf_80 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"ax_cbf_160 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            {
                i = (0 as u16);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_3; }
                    DP_PRINT_STATS(((b"Sounding User %d = 20MHz: %d, 40MHz : %d, 80MHz: %d, 160MHz: %d\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((i) as i32)).wrapping_mul(((max_bw) as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((((i) as i32)).wrapping_mul(((max_bw) as i32)))).wrapping_add((1 as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((((i) as i32)).wrapping_mul(((max_bw) as i32)))).wrapping_add((2 as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((((i) as i32)).wrapping_mul(((max_bw) as i32)))).wrapping_add((3 as i32)))) as isize)));
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            DP_PRINT_STATS(((b"\n HTT_TX_BE_SOUNDING_STATS_TLV: \0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"be_cbf_20 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_20)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"be_cbf_40 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_40)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"be_cbf_80 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_80)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"be_cbf_160 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_160)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            DP_PRINT_STATS(((b"be_cbf_320 =  IBF : %d, SU_SIFS : %d, SU_RBO : %d, MU_SIFS : %d, MU_RBO : %d:\0".as_ptr()) as *const u8), (*((((&raw mut (*(dp_stats_buf)).cbf_320)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_320)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_320)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_320)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(dp_stats_buf)).cbf_320)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
            {
                i = (0 as u16);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_4; }
                    DP_PRINT_STATS(((b"Sounding User %d = 20MHz: %d, 40MHz : %d, 80MHz: %d, 160MHz: %d, 320MHz: %d\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((i) as i32)).wrapping_mul(((max_bw) as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((((i) as i32)).wrapping_mul(((max_bw) as i32)))).wrapping_add((1 as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((((i) as i32)).wrapping_mul(((max_bw) as i32)))).wrapping_add((2 as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding)) as *mut u32)).wrapping_offset((((((((i) as i32)).wrapping_mul(((max_bw) as i32)))).wrapping_add((3 as i32)))) as isize)), (*((((&raw mut (*(dp_stats_buf)).sounding_320)) as *mut u32)).wrapping_offset((i) as isize)));
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            DP_PRINT_STATS(((b"\n CV UPLOAD HANDLER STATS:\0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"cv_nc_mismatch_err         : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_nc_mismatch_err);
            DP_PRINT_STATS(((b"cv_fcs_err                 : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_fcs_err);
            DP_PRINT_STATS(((b"cv_frag_idx_mismatch       : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_frag_idx_mismatch);
            DP_PRINT_STATS(((b"cv_invalid_peer_id         : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_invalid_peer_id);
            DP_PRINT_STATS(((b"cv_no_txbf_setup           : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_no_txbf_setup);
            DP_PRINT_STATS(((b"cv_expiry_in_update        : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_expiry_in_update);
            DP_PRINT_STATS(((b"cv_pkt_bw_exceed           : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_pkt_bw_exceed);
            DP_PRINT_STATS(((b"cv_dma_not_done_err        : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_dma_not_done_err);
            DP_PRINT_STATS(((b"cv_update_failed           : %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_update_failed);
            DP_PRINT_STATS(((b"\n CV QUERY STATS:\0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"cv_total_query             : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_total_query);
            DP_PRINT_STATS(((b"cv_total_pattern_query     : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_total_pattern_query);
            DP_PRINT_STATS(((b"cv_total_bw_query          : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_total_bw_query);
            DP_PRINT_STATS(((b"cv_total_query             : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_total_query);
            DP_PRINT_STATS(((b"cv_invalid_bw_coding       : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_invalid_bw_coding);
            DP_PRINT_STATS(((b"cv_forced_sounding         : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_forced_sounding);
            DP_PRINT_STATS(((b"cv_standalone_sounding     : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_standalone_sounding);
            DP_PRINT_STATS(((b"cv_nc_mismatch             : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_nc_mismatch);
            DP_PRINT_STATS(((b"cv_fb_type_mismatch        : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_fb_type_mismatch);
            DP_PRINT_STATS(((b"cv_ofdma_bw_mismatch       : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_ofdma_bw_mismatch);
            DP_PRINT_STATS(((b"cv_bw_mismatch             : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_bw_mismatch);
            DP_PRINT_STATS(((b"cv_pattern_mismatch        : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_pattern_mismatch);
            DP_PRINT_STATS(((b"cv_preamble_mismatch       : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_preamble_mismatch);
            DP_PRINT_STATS(((b"cv_nr_mismatch             : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_nr_mismatch);
            DP_PRINT_STATS(((b"cv_in_use_cnt_exceeded     : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_in_use_cnt_exceeded);
            DP_PRINT_STATS(((b"cv_found                   : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_found);
            DP_PRINT_STATS(((b"cv_not found               : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_not_found);
            DP_PRINT_STATS(((b"cv_ntbr_sounding           : %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_ntbr_sounding);
            DP_PRINT_STATS(((b"cv_found_upload_in_progress: %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_found_upload_in_progress);
            DP_PRINT_STATS(((b"cv_expired_during_query    : %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cv_expired_during_query);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 2186
unsafe extern "C" fn dp_print_tx_pdev_mu_mimo_sch_stats_tlv(mut tag_buf: *mut u32) {
    let mut i: u8 = 0 as u8;
    let mut dp_stats_buf: *mut htt_stats_tx_pdev_mu_mimo_stats_tlv = ((tag_buf) as *mut htt_stats_tx_pdev_mu_mimo_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_PDEV_MU_MIMO_SCH_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mu_mimo_sch_posted = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_sch_posted);
    DP_PRINT_STATS(((b"mu_mimo_sch_failed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_sch_failed);
    DP_PRINT_STATS(((b"mu_mimo_ppdu_posted = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mu_mimo_ppdu_posted);
    DP_PRINT_STATS(((b"\n11ac MU_MIMO SCH STATS:\n\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            DP_PRINT_STATS(((b"ac_mu_mimo_sch_nusers_%u = %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ac_mu_mimo_sch_nusers)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    DP_PRINT_STATS(((b"\n11ax MU_MIMO SCH STATS:\n\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
            DP_PRINT_STATS(((b"ax_mu_mimo_sch_nusers_%u = %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ax_mu_mimo_sch_nusers)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    DP_PRINT_STATS(((b"\n11ax OFDMA SCH STATS:\n\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_3; }
            DP_PRINT_STATS(((b"ax_ofdma_sch_nusers_%u = %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ax_ofdma_sch_nusers)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 2229
unsafe extern "C" fn dp_print_tx_pdev_mu_mimo_mpdu_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_pdev_mpdu_stats_tlv = ((tag_buf) as *mut htt_stats_tx_pdev_mpdu_stats_tlv);
    if (((*(dp_stats_buf)).tx_sched_mode) == ((((1 as i32)) as u32))) {
        if (!(((*(dp_stats_buf)).user_index) != 0)) {
            DP_PRINT_STATS(((b"\nHTT_TX_PDEV_MU_MIMO_AC_MPDU_STATS:\n\0".as_ptr()) as *const u8));
        }
        if (((*(dp_stats_buf)).user_index) < ((((4 as i32)) as u32))) {
            DP_PRINT_STATS(((b"ac_mu_mimo_mpdus_queued_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_queued_usr);
            DP_PRINT_STATS(((b"ac_mu_mimo_mpdus_tried_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_tried_usr);
            DP_PRINT_STATS(((b"ac_mu_mimo_mpdus_failed_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_failed_usr);
            DP_PRINT_STATS(((b"ac_mu_mimo_mpdus_requeued_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_requeued_usr);
            DP_PRINT_STATS(((b"ac_mu_mimo_err_no_ba_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).err_no_ba_usr);
            DP_PRINT_STATS(((b"ac_mu_mimo_mpdu_underrun_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdu_underrun_usr);
            DP_PRINT_STATS(((b"ac_mu_mimo_ampdu_underrun_usr_%u = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).ampdu_underrun_usr);
        }
    }
    if (((*(dp_stats_buf)).tx_sched_mode) == ((((2 as i32)) as u32))) {
        if (!(((*(dp_stats_buf)).user_index) != 0)) {
            DP_PRINT_STATS(((b"\nHTT_TX_PDEV_MU_MIMO_AX_MPDU_STATS:\n\0".as_ptr()) as *const u8));
        }
        if (((*(dp_stats_buf)).user_index) < ((((8 as i32)) as u32))) {
            DP_PRINT_STATS(((b"ax_mu_mimo_mpdus_queued_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_queued_usr);
            DP_PRINT_STATS(((b"ax_mu_mimo_mpdus_tried_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_tried_usr);
            DP_PRINT_STATS(((b"ax_mu_mimo_mpdus_failed_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_failed_usr);
            DP_PRINT_STATS(((b"ax_mu_mimo_mpdus_requeued_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_requeued_usr);
            DP_PRINT_STATS(((b"ax_mu_mimo_err_no_ba_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).err_no_ba_usr);
            DP_PRINT_STATS(((b"ax_mu_mimo_mpdu_underrun_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdu_underrun_usr);
            DP_PRINT_STATS(((b"ax_mu_mimo_ampdu_underrun_usr_%u = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).ampdu_underrun_usr);
        }
    }
    if (((*(dp_stats_buf)).tx_sched_mode) == ((((3 as i32)) as u32))) {
        if (!(((*(dp_stats_buf)).user_index) != 0)) {
            DP_PRINT_STATS(((b"\nHTT_TX_PDEV_AX_MU_OFDMA_MPDU_STATS:\n\0".as_ptr()) as *const u8));
        }
        if (((*(dp_stats_buf)).user_index) < ((((74 as i32)) as u32))) {
            DP_PRINT_STATS(((b"ax_mu_ofdma_mpdus_queued_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_queued_usr);
            DP_PRINT_STATS(((b"ax_mu_ofdma_mpdus_tried_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_tried_usr);
            DP_PRINT_STATS(((b"ax_mu_ofdma_mpdus_failed_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_failed_usr);
            DP_PRINT_STATS(((b"ax_mu_ofdma_mpdus_requeued_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdus_requeued_usr);
            DP_PRINT_STATS(((b"ax_mu_ofdma_err_no_ba_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).err_no_ba_usr);
            DP_PRINT_STATS(((b"ax_mu_ofdma_mpdu_underrun_usr_%u = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).mpdu_underrun_usr);
            DP_PRINT_STATS(((b"ax_mu_ofdma_ampdu_underrun_usr_%u = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).user_index, (*(dp_stats_buf)).ampdu_underrun_usr);
        }
    }
}

// source line 2357
unsafe extern "C" fn dp_print_sched_txq_cmd_posted_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_sched_txq_cmd_posted_tlv = ((tag_buf) as *mut htt_stats_sched_txq_cmd_posted_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut sched_cmd_posted: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_sched_txq_cmd_posted_tlv_v\0".as_ptr()) as *const u8), (((2364 as i32)) as u32))) as *mut u8);
    if (!(!(sched_cmd_posted).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_sched_txq_cmd_posted_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1236: u32 = tag_len;
let mut __UNIQUE_ID_y__1237: u32 = (((4 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1236) < (__UNIQUE_ID_y__1237)) { __UNIQUE_ID_x__1236 } else { __UNIQUE_ID_y__1237 }) };
    DP_PRINT_STATS(((b"HTT_SCHED_TXQ_CMD_POSTED_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((sched_cmd_posted).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).sched_cmd_posted)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"sched_cmd_posted = %s\n\0".as_ptr()) as *const u8), sched_cmd_posted);
    __qdf_mem_free(((sched_cmd_posted) as *mut core::ffi::c_void));
}

// source line 2390
unsafe extern "C" fn dp_print_sched_txq_cmd_reaped_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_sched_txq_cmd_reaped_tlv = ((tag_buf) as *mut htt_stats_sched_txq_cmd_reaped_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut sched_cmd_reaped: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_sched_txq_cmd_reaped_tlv_v\0".as_ptr()) as *const u8), (((2397 as i32)) as u32))) as *mut u8);
    if (!(!(sched_cmd_reaped).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_sched_txq_cmd_reaped_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1239: u32 = tag_len;
let mut __UNIQUE_ID_y__1240: u32 = (((4 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1239) < (__UNIQUE_ID_y__1240)) { __UNIQUE_ID_x__1239 } else { __UNIQUE_ID_y__1240 }) };
    DP_PRINT_STATS(((b"HTT_SCHED_TXQ_CMD_REAPED_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((sched_cmd_reaped).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).sched_cmd_reaped)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"sched_cmd_reaped = %s\n\0".as_ptr()) as *const u8), sched_cmd_reaped);
    __qdf_mem_free(((sched_cmd_reaped) as *mut core::ffi::c_void));
}

// source line 2424
unsafe extern "C" fn dp_print_tx_pdev_stats_sched_per_txq_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_pdev_scheduler_txq_stats_tlv = ((tag_buf) as *mut htt_stats_tx_pdev_scheduler_txq_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_PDEV_STATS_SCHED_PER_TXQ_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__txq_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__txq_id__word);
    DP_PRINT_STATS(((b"sched_policy = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sched_policy);
    DP_PRINT_STATS(((b"last_sched_cmd_posted_timestamp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_sched_cmd_posted_timestamp);
    DP_PRINT_STATS(((b"last_sched_cmd_compl_timestamp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_sched_cmd_compl_timestamp);
    DP_PRINT_STATS(((b"sched_2_tac_lwm_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sched_2_tac_lwm_count);
    DP_PRINT_STATS(((b"sched_2_tac_ring_full = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sched_2_tac_ring_full);
    DP_PRINT_STATS(((b"sched_cmd_post_failure = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sched_cmd_post_failure);
    DP_PRINT_STATS(((b"num_active_tids = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_active_tids);
    DP_PRINT_STATS(((b"num_ps_schedules = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_ps_schedules);
    DP_PRINT_STATS(((b"sched_cmds_pending = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sched_cmds_pending);
    DP_PRINT_STATS(((b"num_tid_register = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_tid_register);
    DP_PRINT_STATS(((b"num_tid_unregister = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_tid_unregister);
    DP_PRINT_STATS(((b"num_qstats_queried = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_qstats_queried);
    DP_PRINT_STATS(((b"qstats_update_pending = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qstats_update_pending);
    DP_PRINT_STATS(((b"last_qstats_query_timestamp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_qstats_query_timestamp);
    DP_PRINT_STATS(((b"num_tqm_cmdq_full = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_tqm_cmdq_full);
    DP_PRINT_STATS(((b"num_de_sched_algo_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_de_sched_algo_trigger);
    DP_PRINT_STATS(((b"num_rt_sched_algo_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_rt_sched_algo_trigger);
    DP_PRINT_STATS(((b"num_tqm_sched_algo_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_tqm_sched_algo_trigger);
    DP_PRINT_STATS(((b"notify_sched = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).notify_sched);
}

// source line 2478
unsafe extern "C" fn dp_print_stats_tx_sched_cmn_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_sched_cmn_tlv = ((tag_buf) as *mut htt_stats_tx_sched_cmn_tlv);
    DP_PRINT_STATS(((b"HTT_STATS_TX_SCHED_CMN_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"current_timestamp = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).current_timestamp);
}

// source line 2496
unsafe extern "C" fn dp_print_tx_tqm_gen_mpdu_stats_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_tqm_gen_mpdu_tlv = ((tag_buf) as *mut htt_stats_tx_tqm_gen_mpdu_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut gen_mpdu_end_reason: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_tqm_gen_mpdu_stats_tlv_v\0".as_ptr()) as *const u8), (((2503 as i32)) as u32))) as *mut u8);
    if (!(!(gen_mpdu_end_reason).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_tqm_gen_mpdu_stats_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1242: u32 = tag_len;
let mut __UNIQUE_ID_y__1243: u32 = (((17 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1242) < (__UNIQUE_ID_y__1243)) { __UNIQUE_ID_x__1242 } else { __UNIQUE_ID_y__1243 }) };
    DP_PRINT_STATS(((b"HTT_TX_TQM_GEN_MPDU_STATS_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((gen_mpdu_end_reason).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).gen_mpdu_end_reason)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"gen_mpdu_end_reason = %s\n\0".as_ptr()) as *const u8), gen_mpdu_end_reason);
    __qdf_mem_free(((gen_mpdu_end_reason) as *mut core::ffi::c_void));
}

// source line 2530
unsafe extern "C" fn dp_print_tx_tqm_list_mpdu_stats_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_tqm_list_mpdu_tlv = ((tag_buf) as *mut htt_stats_tx_tqm_list_mpdu_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut list_mpdu_end_reason: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_tqm_list_mpdu_stats_tlv_v\0".as_ptr()) as *const u8), (((2537 as i32)) as u32))) as *mut u8);
    if (!(!(list_mpdu_end_reason).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_tqm_list_mpdu_stats_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1245: u32 = tag_len;
let mut __UNIQUE_ID_y__1246: u32 = (((16 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1245) < (__UNIQUE_ID_y__1246)) { __UNIQUE_ID_x__1245 } else { __UNIQUE_ID_y__1246 }) };
    DP_PRINT_STATS(((b"HTT_TX_TQM_LIST_MPDU_STATS_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((list_mpdu_end_reason).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).list_mpdu_end_reason)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"list_mpdu_end_reason = %s\n\0".as_ptr()) as *const u8), list_mpdu_end_reason);
    __qdf_mem_free(((list_mpdu_end_reason) as *mut core::ffi::c_void));
}

// source line 2565
unsafe extern "C" fn dp_print_tx_tqm_list_mpdu_cnt_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_tqm_list_mpdu_cnt_tlv = ((tag_buf) as *mut htt_stats_tx_tqm_list_mpdu_cnt_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut list_mpdu_cnt_hist: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_tqm_list_mpdu_cnt_tlv_v\0".as_ptr()) as *const u8), (((2572 as i32)) as u32))) as *mut u8);
    if (!(!(list_mpdu_cnt_hist).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_tqm_list_mpdu_cnt_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1248: u32 = tag_len;
let mut __UNIQUE_ID_y__1249: u32 = (((16 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1248) < (__UNIQUE_ID_y__1249)) { __UNIQUE_ID_x__1248 } else { __UNIQUE_ID_y__1249 }) };
    DP_PRINT_STATS(((b"HTT_TX_TQM_LIST_MPDU_CNT_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((list_mpdu_cnt_hist).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).list_mpdu_cnt_hist)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"list_mpdu_cnt_hist = %s\n\0".as_ptr()) as *const u8), list_mpdu_cnt_hist);
    __qdf_mem_free(((list_mpdu_cnt_hist) as *mut core::ffi::c_void));
}

// source line 2599
unsafe extern "C" fn dp_print_tx_tqm_pdev_stats_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_tqm_pdev_tlv = ((tag_buf) as *mut htt_stats_tx_tqm_pdev_tlv);
    DP_PRINT_STATS(((b"HTT_TX_TQM_PDEV_STATS_TLV_V:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"msdu_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).msdu_count);
    DP_PRINT_STATS(((b"mpdu_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_count);
    DP_PRINT_STATS(((b"remove_msdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).remove_msdu);
    DP_PRINT_STATS(((b"remove_mpdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).remove_mpdu);
    DP_PRINT_STATS(((b"remove_msdu_ttl = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).remove_msdu_ttl);
    DP_PRINT_STATS(((b"send_bar = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).send_bar);
    DP_PRINT_STATS(((b"bar_sync = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).bar_sync);
    DP_PRINT_STATS(((b"notify_mpdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).notify_mpdu);
    DP_PRINT_STATS(((b"sync_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sync_cmd);
    DP_PRINT_STATS(((b"write_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).write_cmd);
    DP_PRINT_STATS(((b"hwsch_trigger = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).hwsch_trigger);
    DP_PRINT_STATS(((b"ack_tlv_proc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ack_tlv_proc);
    DP_PRINT_STATS(((b"gen_mpdu_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).gen_mpdu_cmd);
    DP_PRINT_STATS(((b"gen_list_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).gen_list_cmd);
    DP_PRINT_STATS(((b"remove_mpdu_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).remove_mpdu_cmd);
    DP_PRINT_STATS(((b"remove_mpdu_tried_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).remove_mpdu_tried_cmd);
    DP_PRINT_STATS(((b"mpdu_queue_stats_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_queue_stats_cmd);
    DP_PRINT_STATS(((b"mpdu_head_info_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_head_info_cmd);
    DP_PRINT_STATS(((b"msdu_flow_stats_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).msdu_flow_stats_cmd);
    DP_PRINT_STATS(((b"remove_msdu_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).remove_msdu_cmd);
    DP_PRINT_STATS(((b"remove_msdu_ttl_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).remove_msdu_ttl_cmd);
    DP_PRINT_STATS(((b"flush_cache_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).flush_cache_cmd);
    DP_PRINT_STATS(((b"update_mpduq_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).update_mpduq_cmd);
    DP_PRINT_STATS(((b"enqueue = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).enqueue);
    DP_PRINT_STATS(((b"enqueue_notify = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).enqueue_notify);
    DP_PRINT_STATS(((b"notify_mpdu_at_head = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).notify_mpdu_at_head);
    DP_PRINT_STATS(((b"notify_mpdu_state_valid = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).notify_mpdu_state_valid);
}

// source line 2667
unsafe extern "C" fn dp_print_tx_tqm_cmn_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_tqm_cmn_tlv = ((tag_buf) as *mut htt_stats_tx_tqm_cmn_tlv);
    DP_PRINT_STATS(((b"HTT_TX_TQM_CMN_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"max_cmdq_id = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).max_cmdq_id);
    DP_PRINT_STATS(((b"list_mpdu_cnt_hist_intvl = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).list_mpdu_cnt_hist_intvl);
    DP_PRINT_STATS(((b"add_msdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).add_msdu);
    DP_PRINT_STATS(((b"q_empty = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).q_empty);
    DP_PRINT_STATS(((b"q_not_empty = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).q_not_empty);
    DP_PRINT_STATS(((b"drop_notification = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).drop_notification);
    DP_PRINT_STATS(((b"desc_threshold = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).desc_threshold);
}

// source line 2697
unsafe extern "C" fn dp_print_tx_tqm_error_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_tqm_error_stats_tlv = ((tag_buf) as *mut htt_stats_tx_tqm_error_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_TQM_ERROR_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"q_empty_failure = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).q_empty_failure);
    DP_PRINT_STATS(((b"q_not_empty_failure = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).q_not_empty_failure);
    DP_PRINT_STATS(((b"add_msdu_failure = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).add_msdu_failure);
}

// source line 2717
unsafe extern "C" fn dp_print_tx_tqm_cmdq_status_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_tqm_cmdq_status_tlv = ((tag_buf) as *mut htt_stats_tx_tqm_cmdq_status_tlv);
    DP_PRINT_STATS(((b"HTT_TX_TQM_CMDQ_STATUS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__cmdq_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__cmdq_id__word);
    DP_PRINT_STATS(((b"sync_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sync_cmd);
    DP_PRINT_STATS(((b"write_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).write_cmd);
    DP_PRINT_STATS(((b"gen_mpdu_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).gen_mpdu_cmd);
    DP_PRINT_STATS(((b"mpdu_queue_stats_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_queue_stats_cmd);
    DP_PRINT_STATS(((b"mpdu_head_info_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_head_info_cmd);
    DP_PRINT_STATS(((b"msdu_flow_stats_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).msdu_flow_stats_cmd);
    DP_PRINT_STATS(((b"remove_mpdu_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).remove_mpdu_cmd);
    DP_PRINT_STATS(((b"remove_msdu_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).remove_msdu_cmd);
    DP_PRINT_STATS(((b"flush_cache_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).flush_cache_cmd);
    DP_PRINT_STATS(((b"update_mpduq_cmd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).update_mpduq_cmd);
    DP_PRINT_STATS(((b"update_msduq_cmd = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).update_msduq_cmd);
}

// source line 2755
unsafe extern "C" fn dp_print_tx_de_eapol_packets_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_de_eapol_packets_tlv = ((tag_buf) as *mut htt_stats_tx_de_eapol_packets_tlv);
    DP_PRINT_STATS(((b"HTT_TX_DE_EAPOL_PACKETS_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"m1_packets = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).m1_packets);
    DP_PRINT_STATS(((b"m2_packets = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).m2_packets);
    DP_PRINT_STATS(((b"m3_packets = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).m3_packets);
    DP_PRINT_STATS(((b"m4_packets = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).m4_packets);
    DP_PRINT_STATS(((b"g1_packets = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).g1_packets);
    DP_PRINT_STATS(((b"g2_packets = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).g2_packets);
}

// source line 2782
unsafe extern "C" fn dp_print_tx_de_classify_failed_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_de_classify_failed_tlv = ((tag_buf) as *mut htt_stats_tx_de_classify_failed_tlv);
    DP_PRINT_STATS(((b"HTT_TX_DE_CLASSIFY_FAILED_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"ap_bss_peer_not_found = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ap_bss_peer_not_found);
    DP_PRINT_STATS(((b"ap_bcast_mcast_no_peer = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ap_bcast_mcast_no_peer);
    DP_PRINT_STATS(((b"sta_delete_in_progress = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).sta_delete_in_progress);
    DP_PRINT_STATS(((b"ibss_no_bss_peer = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ibss_no_bss_peer);
    DP_PRINT_STATS(((b"invaild_vdev_type = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).invaild_vdev_type);
    DP_PRINT_STATS(((b"invalid_ast_peer_entry = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).invalid_ast_peer_entry);
    DP_PRINT_STATS(((b"peer_entry_invalid = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).peer_entry_invalid);
    DP_PRINT_STATS(((b"ethertype_not_ip = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ethertype_not_ip);
    DP_PRINT_STATS(((b"eapol_lookup_failed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).eapol_lookup_failed);
    DP_PRINT_STATS(((b"qpeer_not_allow_data = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).qpeer_not_allow_data);
    DP_PRINT_STATS(((b"fse_tid_override = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_tid_override);
}

// source line 2818
unsafe extern "C" fn dp_print_tx_de_classify_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_de_classify_stats_tlv = ((tag_buf) as *mut htt_stats_tx_de_classify_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_DE_CLASSIFY_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"arp_packets = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).arp_packets);
    DP_PRINT_STATS(((b"igmp_packets = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).igmp_packets);
    DP_PRINT_STATS(((b"dhcp_packets = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).dhcp_packets);
    DP_PRINT_STATS(((b"host_inspected = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).host_inspected);
    DP_PRINT_STATS(((b"htt_included = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_included);
    DP_PRINT_STATS(((b"htt_valid_mcs = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_mcs);
    DP_PRINT_STATS(((b"htt_valid_nss = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_nss);
    DP_PRINT_STATS(((b"htt_valid_preamble_type = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_preamble_type);
    DP_PRINT_STATS(((b"htt_valid_chainmask = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_chainmask);
    DP_PRINT_STATS(((b"htt_valid_guard_interval = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_guard_interval);
    DP_PRINT_STATS(((b"htt_valid_retries = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_retries);
    DP_PRINT_STATS(((b"htt_valid_bw_info = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_bw_info);
    DP_PRINT_STATS(((b"htt_valid_power = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_power);
    DP_PRINT_STATS(((b"htt_valid_key_flags = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_key_flags);
    DP_PRINT_STATS(((b"htt_valid_no_encryption = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).htt_valid_no_encryption);
    DP_PRINT_STATS(((b"fse_entry_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_entry_count);
    DP_PRINT_STATS(((b"fse_priority_be = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_priority_be);
    DP_PRINT_STATS(((b"fse_priority_high = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_priority_high);
    DP_PRINT_STATS(((b"fse_priority_low = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_priority_low);
    DP_PRINT_STATS(((b"fse_traffic_ptrn_be = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_traffic_ptrn_be);
    DP_PRINT_STATS(((b"fse_traffic_ptrn_over_sub = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_traffic_ptrn_over_sub);
    DP_PRINT_STATS(((b"fse_traffic_ptrn_bursty = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_traffic_ptrn_bursty);
    DP_PRINT_STATS(((b"fse_traffic_ptrn_interactive = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_traffic_ptrn_interactive);
    DP_PRINT_STATS(((b"fse_traffic_ptrn_periodic = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_traffic_ptrn_periodic);
    DP_PRINT_STATS(((b"fse_hwqueue_alloc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_hwqueue_alloc);
    DP_PRINT_STATS(((b"fse_hwqueue_created = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_hwqueue_created);
    DP_PRINT_STATS(((b"fse_hwqueue_send_to_host = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fse_hwqueue_send_to_host);
    DP_PRINT_STATS(((b"mcast_entry = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mcast_entry);
    DP_PRINT_STATS(((b"bcast_entry = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).bcast_entry);
}

// source line 2891
unsafe extern "C" fn dp_print_tx_de_classify_status_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_de_classify_status_tlv = ((tag_buf) as *mut htt_stats_tx_de_classify_status_tlv);
    DP_PRINT_STATS(((b"HTT_TX_DE_CLASSIFY_STATUS_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"eok = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).eok);
    DP_PRINT_STATS(((b"classify_done = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).classify_done);
    DP_PRINT_STATS(((b"lookup_failed = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).lookup_failed);
    DP_PRINT_STATS(((b"send_host_dhcp = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).send_host_dhcp);
    DP_PRINT_STATS(((b"send_host_mcast = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).send_host_mcast);
    DP_PRINT_STATS(((b"send_host_unknown_dest = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).send_host_unknown_dest);
    DP_PRINT_STATS(((b"send_host = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).send_host);
    DP_PRINT_STATS(((b"status_invalid = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).status_invalid);
}

// source line 2922
unsafe extern "C" fn dp_print_tx_de_enqueue_packets_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_de_enqueue_packets_tlv = ((tag_buf) as *mut htt_stats_tx_de_enqueue_packets_tlv);
    DP_PRINT_STATS(((b"HTT_TX_DE_ENQUEUE_PACKETS_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"enqueued_pkts = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).enqueued_pkts);
    DP_PRINT_STATS(((b"to_tqm = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).to_tqm);
    DP_PRINT_STATS(((b"to_tqm_bypass = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).to_tqm_bypass);
}

// source line 2943
unsafe extern "C" fn dp_print_tx_de_enqueue_discard_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_de_enqueue_discard_tlv = ((tag_buf) as *mut htt_stats_tx_de_enqueue_discard_tlv);
    DP_PRINT_STATS(((b"HTT_TX_DE_ENQUEUE_DISCARD_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"discarded_pkts = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).discarded_pkts);
    DP_PRINT_STATS(((b"local_frames = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).local_frames);
    DP_PRINT_STATS(((b"is_ext_msdu = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).is_ext_msdu);
}

// source line 2963
unsafe extern "C" fn dp_print_tx_de_compl_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_de_compl_stats_tlv = ((tag_buf) as *mut htt_stats_tx_de_compl_stats_tlv);
    DP_PRINT_STATS(((b"HTT_TX_DE_COMPL_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"tcl_dummy_frame = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tcl_dummy_frame);
    DP_PRINT_STATS(((b"tqm_dummy_frame = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tqm_dummy_frame);
    DP_PRINT_STATS(((b"tqm_notify_frame = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tqm_notify_frame);
    DP_PRINT_STATS(((b"fw2wbm_enq = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw2wbm_enq);
    DP_PRINT_STATS(((b"tqm_bypass_frame = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tqm_bypass_frame);
}

// source line 2987
unsafe extern "C" fn dp_print_tx_de_cmn_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_de_cmn_tlv = ((tag_buf) as *mut htt_stats_tx_de_cmn_tlv);
    DP_PRINT_STATS(((b"HTT_TX_DE_CMN_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"tcl2fw_entry_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tcl2fw_entry_count);
    DP_PRINT_STATS(((b"not_to_fw = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).not_to_fw);
    DP_PRINT_STATS(((b"invalid_pdev_vdev_peer = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).invalid_pdev_vdev_peer);
    DP_PRINT_STATS(((b"tcl_res_invalid_addrx = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tcl_res_invalid_addrx);
    DP_PRINT_STATS(((b"wbm2fw_entry_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).wbm2fw_entry_count);
    DP_PRINT_STATS(((b"invalid_pdev = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).invalid_pdev);
}

// source line 3015
unsafe extern "C" fn dp_print_ring_if_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_ring_if_tlv = ((tag_buf) as *mut htt_stats_ring_if_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut wm_hit_count: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_ring_if_stats_tlv\0".as_ptr()) as *const u8), (((3021 as i32)) as u32))) as *mut u8);
    if (!(!(wm_hit_count).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_ring_if_stats_tlv\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_RING_IF_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"base_addr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).base_addr);
    DP_PRINT_STATS(((b"elem_size = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).elem_size);
    DP_PRINT_STATS(((b"num_elems__prefetch_tail_idx = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_elems__prefetch_tail_idx);
    DP_PRINT_STATS(((b"head_idx__tail_idx = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).head_idx__tail_idx);
    DP_PRINT_STATS(((b"shadow_head_idx__shadow_tail_idx = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).shadow_head_idx__shadow_tail_idx);
    DP_PRINT_STATS(((b"num_tail_incr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_tail_incr);
    DP_PRINT_STATS(((b"lwm_thresh__hwm_thresh = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).lwm_thresh__hwm_thresh);
    DP_PRINT_STATS(((b"overrun_hit_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).overrun_hit_count);
    DP_PRINT_STATS(((b"underrun_hit_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).underrun_hit_count);
    DP_PRINT_STATS(((b"prod_blockwait_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).prod_blockwait_count);
    DP_PRINT_STATS(((b"cons_blockwait_count = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).cons_blockwait_count);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((wm_hit_count).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).low_wm_hit_count)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"low_wm_hit_count = %s \0".as_ptr()) as *const u8), wm_hit_count);
    qdf_mem_zero(((wm_hit_count) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
    index = (0 as u16);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_2; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((wm_hit_count).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).high_wm_hit_count)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"high_wm_hit_count = %s\n\0".as_ptr()) as *const u8), wm_hit_count);
    __qdf_mem_free(((wm_hit_count) as *mut core::ffi::c_void));
}

// source line 3079
unsafe extern "C" fn dp_print_ring_if_cmn_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_ring_if_cmn_tlv = ((tag_buf) as *mut htt_stats_ring_if_cmn_tlv);
    DP_PRINT_STATS(((b"HTT_RING_IF_CMN_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"num_records = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_records);
}

// source line 3097
unsafe extern "C" fn dp_print_sfm_client_user_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_sfm_client_user_tlv = ((tag_buf) as *mut htt_stats_sfm_client_user_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut dwords_used_by_user_n: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_sfm_client_user_tlv_v\0".as_ptr()) as *const u8), (((3104 as i32)) as u32))) as *mut u8);
    if (!(!(dwords_used_by_user_n).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_sfm_client_user_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_SFM_CLIENT_USER_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((dwords_used_by_user_n).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).dwords_used_by_user_n)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"dwords_used_by_user_n = %s\n\0".as_ptr()) as *const u8), dwords_used_by_user_n);
    __qdf_mem_free(((dwords_used_by_user_n) as *mut core::ffi::c_void));
}

// source line 3129
unsafe extern "C" fn dp_print_sfm_client_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_sfm_client_tlv = ((tag_buf) as *mut htt_stats_sfm_client_tlv);
    DP_PRINT_STATS(((b"HTT_SFM_CLIENT_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"client_id = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).client_id);
    DP_PRINT_STATS(((b"buf_min = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).buf_min);
    DP_PRINT_STATS(((b"buf_max = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).buf_max);
    DP_PRINT_STATS(((b"buf_busy = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).buf_busy);
    DP_PRINT_STATS(((b"buf_alloc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).buf_alloc);
    DP_PRINT_STATS(((b"buf_avail = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).buf_avail);
    DP_PRINT_STATS(((b"num_users = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_users);
}

// source line 3157
unsafe extern "C" fn dp_print_sfm_cmn_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_sfm_cmn_tlv = ((tag_buf) as *mut htt_stats_sfm_cmn_tlv);
    DP_PRINT_STATS(((b"HTT_SFM_CMN_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"buf_total = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).buf_total);
    DP_PRINT_STATS(((b"mem_empty = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mem_empty);
    DP_PRINT_STATS(((b"deallocate_bufs = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).deallocate_bufs);
    DP_PRINT_STATS(((b"num_records = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_records);
}

// source line 3181
unsafe extern "C" fn dp_print_sring_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_sring_stats_tlv = ((tag_buf) as *mut htt_stats_sring_stats_tlv);
    DP_PRINT_STATS(((b"HTT_SRING_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__ring_id__arena__ep = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__ring_id__arena__ep);
    DP_PRINT_STATS(((b"base_addr_lsb = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).base_addr_lsb);
    DP_PRINT_STATS(((b"base_addr_msb = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).base_addr_msb);
    DP_PRINT_STATS(((b"ring_size = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ring_size);
    DP_PRINT_STATS(((b"elem_size = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).elem_size);
    DP_PRINT_STATS(((b"num_avail_words__num_valid_words = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_avail_words__num_valid_words);
    DP_PRINT_STATS(((b"head_ptr__tail_ptr = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).head_ptr__tail_ptr);
    DP_PRINT_STATS(((b"consumer_empty__producer_full = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).consumer_empty__producer_full);
    DP_PRINT_STATS(((b"prefetch_count__internal_tail_ptr = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).prefetch_count__internal_tail_ptr);
}

// source line 3213
unsafe extern "C" fn dp_print_sring_cmn_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_sring_cmn_tlv = ((tag_buf) as *mut htt_stats_sring_cmn_tlv);
    DP_PRINT_STATS(((b"HTT_SRING_CMN_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"num_records = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).num_records);
}

// source line 3229
unsafe extern "C" fn dp_print_tx_pdev_rate_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_tx_pdev_rate_stats_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_stats_tx_pdev_rate_stats_tlv);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut index: u16 = 0 as u16;
    let mut tx_gi: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut tx_gi_ext: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut ac_mu_mimo_tx_gi: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut ax_mu_mimo_tx_gi: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut ofdma_tx_gi: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut str_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_fail1: {
        dp_stats_buf = ((tag_buf) as *mut htt_stats_tx_pdev_rate_stats_tlv);
        index = (0 as u16);
        tx_gi = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        tx_gi_ext = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        ac_mu_mimo_tx_gi = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        ax_mu_mimo_tx_gi = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        ofdma_tx_gi = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        str_buf = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3240 as i32)) as u32))) as *mut u8);
        if (!(!(str_buf).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8));
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3248 as i32)) as u32))) as *mut u8);
                (*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3249 as i32)) as u32))) as *mut u8);
                if (((!(!((*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null()))) || ((!(!((*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for tx_gi\0".as_ptr()) as *const u8), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                }
                (*((((&raw mut (ac_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3254 as i32)) as u32))) as *mut u8);
                if (!(!((*((((&raw mut (ac_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for ac_mu_mimo_tx_gi\0".as_ptr()) as *const u8), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                }
                (*((((&raw mut (ax_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3259 as i32)) as u32))) as *mut u8);
                if (!(!((*((((&raw mut (ax_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for ax_mu_mimo_tx_gi\0".as_ptr()) as *const u8), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                }
                (*((((&raw mut (ofdma_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3264 as i32)) as u32))) as *mut u8);
                if (!(!((*((((&raw mut (ofdma_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for ofdma_tx_gi\0".as_ptr()) as *const u8), ((b"dp_print_tx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                }
            }
        }
        DP_PRINT_STATS(((b"HTT_TX_PDEV_RATE_STATS_TLV:\0".as_ptr()) as *const u8));
        DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
        DP_PRINT_STATS(((b"tx_ldpc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_ldpc);
        DP_PRINT_STATS(((b"rts_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rts_cnt);
        DP_PRINT_STATS(((b"rts_success = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rts_success);
        DP_PRINT_STATS(((b"ack_rssi = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ack_rssi);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_2; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_3; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((12 as i32))), (*((((&raw mut (*(dp_stats_buf)).tx_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_4; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((((i) as i32)).wrapping_add((12 as i32)))).wrapping_add((2 as i32))), (*((((&raw mut (*(dp_stats_buf)).tx_mcs_ext_2)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_5; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_su_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_su_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_6; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_mu_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_mu_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_7; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((1 as i32))), (*((((&raw mut (*(dp_stats_buf)).tx_nss)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_nss = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_8; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_bw)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_bw = %s \0".as_ptr()) as *const u8), str_buf);
        DP_PRINT_STATS(((b"tx_bw_320mhz = %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).tx_bw_320mhz);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_9: bool = true;
            '__kf_loop_9: loop {
                if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_9; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_stbc)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_10: bool = true;
            '__kf_loop_10: loop {
                if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_10; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((12 as i32))), (*((((&raw mut (*(dp_stats_buf)).tx_stbc_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_stbc = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_11: bool = true;
            '__kf_loop_11: loop {
                if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_11; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_pream)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_pream = %s \0".as_ptr()) as *const u8), str_buf);
        {
            j = (0 as u8);
            let mut __kf_first_12: bool = true;
            '__kf_loop_12: loop {
                if __kf_first_12 { __kf_first_12 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_12; }
                index = (0 as u16);
                qdf_mem_zero((((*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_13: bool = true;
                    '__kf_loop_13: loop {
                        if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_13; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).tx_gi)) as *mut [u32; 12])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"tx_gi[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        {
            j = (0 as u8);
            let mut __kf_first_14: bool = true;
            '__kf_loop_14: loop {
                if __kf_first_14 { __kf_first_14 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_14; }
                index = (0 as u16);
                qdf_mem_zero((((*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_15: bool = true;
                    '__kf_loop_15: loop {
                        if __kf_first_15 { __kf_first_15 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_15; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).tx_gi_ext)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"tx_gi_ext[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_16: bool = true;
            '__kf_loop_16: loop {
                if __kf_first_16 { __kf_first_16 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_16; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_dcm)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_dcm = %s\0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_17: bool = true;
            '__kf_loop_17: loop {
                if __kf_first_17 { __kf_first_17 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_17; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_su_punctured_mode)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_su_punctured_mode = %s\n\0".as_ptr()) as *const u8), str_buf);
        DP_PRINT_STATS(((b"rts_success = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rts_success);
        DP_PRINT_STATS(((b"ac_mu_mimo_tx_ldpc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ac_mu_mimo_tx_ldpc);
        DP_PRINT_STATS(((b"ax_mu_mimo_tx_ldpc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ax_mu_mimo_tx_ldpc);
        DP_PRINT_STATS(((b"ofdma_tx_ldpc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ofdma_tx_ldpc);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_18: bool = true;
            '__kf_loop_18: loop {
                if __kf_first_18 { __kf_first_18 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_18; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_legacy_cck_rate)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_legacy_cck_rate = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_19: bool = true;
            '__kf_loop_19: loop {
                if __kf_first_19 { __kf_first_19 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_19; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_legacy_ofdm_rate)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_legacy_ofdm_rate = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_20: bool = true;
            '__kf_loop_20: loop {
                if __kf_first_20 { __kf_first_20 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_20; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).tx_he_ltf)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"tx_he_ltf = %s \0".as_ptr()) as *const u8), str_buf);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_21: bool = true;
            '__kf_loop_21: loop {
                if __kf_first_21 { __kf_first_21 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_21; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ofdma_tx_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ofdma_tx_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_22: bool = true;
            '__kf_loop_22: loop {
                if __kf_first_22 { __kf_first_22 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_22; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ac_mu_mimo_tx_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ac_mu_mimo_tx_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_23: bool = true;
            '__kf_loop_23: loop {
                if __kf_first_23 { __kf_first_23 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_23; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ax_mu_mimo_tx_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ax_mu_mimo_tx_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_24: bool = true;
            '__kf_loop_24: loop {
                if __kf_first_24 { __kf_first_24 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_24; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ofdma_tx_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ofdma_tx_mcs = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_25: bool = true;
            '__kf_loop_25: loop {
                if __kf_first_25 { __kf_first_25 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_25; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ac_mu_mimo_tx_nss)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ac_mu_mimo_tx_nss = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_26: bool = true;
            '__kf_loop_26: loop {
                if __kf_first_26 { __kf_first_26 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_26; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ax_mu_mimo_tx_nss)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ax_mu_mimo_tx_nss = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_27: bool = true;
            '__kf_loop_27: loop {
                if __kf_first_27 { __kf_first_27 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_27; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ofdma_tx_nss)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ofdma_tx_nss = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_28: bool = true;
            '__kf_loop_28: loop {
                if __kf_first_28 { __kf_first_28 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_28; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ac_mu_mimo_tx_bw)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ac_mu_mimo_tx_bw = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_29: bool = true;
            '__kf_loop_29: loop {
                if __kf_first_29 { __kf_first_29 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_29; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ax_mu_mimo_tx_bw)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ax_mu_mimo_tx_bw = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_30: bool = true;
            '__kf_loop_30: loop {
                if __kf_first_30 { __kf_first_30 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_30; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ofdma_tx_bw)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ofdma_tx_bw = %s \0".as_ptr()) as *const u8), str_buf);
        {
            j = (0 as u8);
            let mut __kf_first_31: bool = true;
            '__kf_loop_31: loop {
                if __kf_first_31 { __kf_first_31 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_31; }
                index = (0 as u16);
                qdf_mem_zero((((*((((&raw mut (ac_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_32: bool = true;
                    '__kf_loop_32: loop {
                        if __kf_first_32 { __kf_first_32 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_32; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (ac_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).ac_mu_mimo_tx_gi)) as *mut [u32; 12])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"ac_mu_mimo_tx_gi[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (ac_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        {
            j = (0 as u8);
            let mut __kf_first_33: bool = true;
            '__kf_loop_33: loop {
                if __kf_first_33 { __kf_first_33 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_33; }
                index = (0 as u16);
                qdf_mem_zero((((*((((&raw mut (ax_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_34: bool = true;
                    '__kf_loop_34: loop {
                        if __kf_first_34 { __kf_first_34 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_34; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (ax_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).ax_mu_mimo_tx_gi)) as *mut [u32; 12])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"ax_mu_mimo_tx_gi[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (ax_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        {
            j = (0 as u8);
            let mut __kf_first_35: bool = true;
            '__kf_loop_35: loop {
                if __kf_first_35 { __kf_first_35 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_35; }
                index = (0 as u16);
                qdf_mem_zero((((*((((&raw mut (ofdma_tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_36: bool = true;
                    '__kf_loop_36: loop {
                        if __kf_first_36 { __kf_first_36 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_36; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (ofdma_tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).ofdma_tx_gi)) as *mut [u32; 12])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"ofdma_tx_gi[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (ofdma_tx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
    } // label: fail1
    {
        i = (0 as u8);
        let mut __kf_first_37: bool = true;
        '__kf_loop_37: loop {
            if __kf_first_37 { __kf_first_37 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_37; }
            if !((*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
            if !((*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (tx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
            if !((*((((&raw mut (ac_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (ac_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
            if !((*((((&raw mut (ax_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (ax_mu_mimo_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
            if !((*((((&raw mut (ofdma_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (ofdma_tx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
        }
    }
    __qdf_mem_free(((str_buf) as *mut core::ffi::c_void));
}

// source line 3617
unsafe extern "C" fn dp_print_rx_pdev_rate_ext_stats_tlv(mut pdev: *mut dp_pdev, mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_pdev_rate_ext_stats_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_stats_rx_pdev_rate_ext_stats_tlv);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut index: u16 = 0 as u16;
    let mut rx_gi_ext: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut ul_ofdma_rx_gi_ext: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut str_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_fail1: {
        dp_stats_buf = ((tag_buf) as *mut htt_stats_rx_pdev_rate_ext_stats_tlv);
        index = (0 as u16);
        rx_gi_ext = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        ul_ofdma_rx_gi_ext = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        str_buf = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_pdev_rate_ext_stats_tlv\0".as_ptr()) as *const u8), (((3626 as i32)) as u32))) as *mut u8);
        if (!(!(str_buf).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_rx_pdev_rate_ext_stats_tlv\0".as_ptr()) as *const u8));
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_pdev_rate_ext_stats_tlv\0".as_ptr()) as *const u8), (((3634 as i32)) as u32))) as *mut u8);
                if (!(!((*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for rx_gi_ext\0".as_ptr()) as *const u8), ((b"dp_print_rx_pdev_rate_ext_stats_tlv\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                }
                (*((((&raw mut (ul_ofdma_rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_pdev_rate_ext_stats_tlv\0".as_ptr()) as *const u8), (((3640 as i32)) as u32))) as *mut u8);
                if (!(!((*((((&raw mut (ul_ofdma_rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for ul_ofdma_rx_gi_ext\0".as_ptr()) as *const u8), ((b"dp_print_rx_pdev_rate_ext_stats_tlv\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                }
            }
        }
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((14 as i32)))) { break '__kf_loop_2; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_3; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((14 as i32))), (*((((&raw mut (*(dp_stats_buf)).rx_mcs_ext_2)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_mcs_ext = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((14 as i32)))) { break '__kf_loop_4; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_stbc_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_stbc_ext = %s \0".as_ptr()) as *const u8), str_buf);
        {
            j = (0 as u8);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_5; }
                index = (0 as u16);
                qdf_mem_zero((((*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((14 as i32)))) { break '__kf_loop_6; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).rx_gi_ext)) as *mut [u32; 14])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_gi_ext[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((14 as i32)))) { break '__kf_loop_7; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ul_ofdma_rx_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"ul_ofdma_rx_mcs_ext = %s\0".as_ptr()) as *const u8), str_buf);
        {
            j = (0 as u8);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_8; }
                index = (0 as u16);
                qdf_mem_zero((((*((((&raw mut (ul_ofdma_rx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((14 as i32)))) { break '__kf_loop_9; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (ul_ofdma_rx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).ul_ofdma_rx_gi_ext)) as *mut [u32; 14])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"ul_ofdma_rx_gi_ext[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (ul_ofdma_rx_gi_ext))) as *mut *mut u8)).wrapping_offset((j) as isize)));
            }
        }
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_10: bool = true;
            '__kf_loop_10: loop {
                if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((14 as i32)))) { break '__kf_loop_10; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_11ax_su_txbf_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_11ax_su_txbf_mcs_ext = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_11: bool = true;
            '__kf_loop_11: loop {
                if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((14 as i32)))) { break '__kf_loop_11; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_11ax_mu_txbf_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_11ax_mu_txbf_mcs_ext = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_12: bool = true;
            '__kf_loop_12: loop {
                if __kf_first_12 { __kf_first_12 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((14 as i32)))) { break '__kf_loop_12; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_11ax_dl_ofdma_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_11ax_dl_ofdma_mcs_ext = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_13: bool = true;
            '__kf_loop_13: loop {
                if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_13; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_bw_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_bw_ext = %s \0".as_ptr()) as *const u8), str_buf);
        index = (0 as u16);
        qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_14: bool = true;
            '__kf_loop_14: loop {
                if __kf_first_14 { __kf_first_14 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_14; }
                { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_su_punctured_mode)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            }
        }
        DP_PRINT_STATS(((b"rx_su_punctured_mode = %s \0".as_ptr()) as *const u8), str_buf);
    } // label: fail1
    {
        i = (0 as u8);
        let mut __kf_first_15: bool = true;
        '__kf_loop_15: loop {
            if __kf_first_15 { __kf_first_15 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_15; }
            if !((*((((&raw mut (ul_ofdma_rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (ul_ofdma_rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
            if !((*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (rx_gi_ext))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
        }
    }
    __qdf_mem_free(((str_buf) as *mut core::ffi::c_void));
}

// source line 3776
unsafe extern "C" fn dp_print_rx_pdev_rate_stats_tlv(mut pdev: *mut dp_pdev, mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_pdev_rate_stats_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_stats_rx_pdev_rate_stats_tlv);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut index: u16 = 0 as u16;
    let mut rssi_chain: [*mut u8; 8] = core::mem::zeroed::<[*mut u8; 8]>();
    let mut rx_gi: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut str_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ul_ofdma_rx_gi: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    '__lbl_fail1: {
        '__lbl_fail2: {
            '__lbl_fail3: {
                dp_stats_buf = ((tag_buf) as *mut htt_stats_rx_pdev_rate_stats_tlv);
                index = (0 as u16);
                str_buf = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3785 as i32)) as u32))) as *mut u8);
                if (!(!(str_buf).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_rx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8));
                    return;
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
                        (*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3794 as i32)) as u32))) as *mut u8);
                        if (!(!((*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for rssi_chain\0".as_ptr()) as *const u8), ((b"dp_print_rx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8));
                            break '__lbl_fail1;
                        }
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                        (*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3801 as i32)) as u32))) as *mut u8);
                        if (!(!((*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for rx_gi\0".as_ptr()) as *const u8), ((b"dp_print_rx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8));
                            break '__lbl_fail2;
                        }
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_3; }
                        (*((((&raw mut (ul_ofdma_rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8), (((3808 as i32)) as u32))) as *mut u8);
                        if (!(!((*((((&raw mut (ul_ofdma_rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate buffer for ul_ofdma_rx_gi\0".as_ptr()) as *const u8), ((b"dp_print_rx_pdev_rate_stats_tlv\0".as_ptr()) as *const u8));
                            break '__lbl_fail3;
                        }
                    }
                }
                DP_PRINT_STATS(((b"ul_ofdma_data_rx_ppdu = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).ul_ofdma).data_rx_ppdu);
                {
                    i = (0 as u8);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((37 as i32)))) { break '__kf_loop_4; }
                        DP_PRINT_STATS(((b"ul_ofdma data %d user = %d\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (((*(pdev)).stats).ul_ofdma).data_users)) as *mut u32)).wrapping_offset((i) as isize)));
                    }
                }
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_5; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (((*(pdev)).stats).ul_ofdma).data_rx_ru_size)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"ul_ofdma_data_rx_ru_size= %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_6; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (((*(pdev)).stats).ul_ofdma).nondata_rx_ru_size)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"ul_ofdma_nondata_rx_ru_size= %s\0".as_ptr()) as *const u8), str_buf);
                DP_PRINT_STATS(((b"HTT_RX_PDEV_RATE_STATS_TLV:\0".as_ptr()) as *const u8));
                DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
                DP_PRINT_STATS(((b"nsts = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).nsts);
                DP_PRINT_STATS(((b"rx_ldpc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_ldpc);
                DP_PRINT_STATS(((b"rts_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rts_cnt);
                DP_PRINT_STATS(((b"rssi_mgmt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rssi_mgmt);
                DP_PRINT_STATS(((b"rssi_data = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rssi_data);
                DP_PRINT_STATS(((b"rssi_comb = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rssi_comb);
                DP_PRINT_STATS(((b"rssi_in_dbm = %d\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rssi_in_dbm);
                DP_PRINT_STATS(((b"rx_11ax_su_ext = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_11ax_su_ext);
                DP_PRINT_STATS(((b"rx_11ac_mumimo = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_11ac_mumimo);
                DP_PRINT_STATS(((b"rx_11ax_mumimo = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_11ax_mumimo);
                DP_PRINT_STATS(((b"rx_11ax_ofdma = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_11ax_ofdma);
                DP_PRINT_STATS(((b"txbf = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).txbf);
                DP_PRINT_STATS(((b"rx_su_ndpa = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_su_ndpa);
                DP_PRINT_STATS(((b"rx_br_poll = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_br_poll);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_7; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_8; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((12 as i32))), (*((((&raw mut (*(dp_stats_buf)).rx_mcs_ext)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_mcs = %s \0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_9; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((1 as i32))), (*((((&raw mut (*(dp_stats_buf)).rx_nss)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_nss = %s \0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_10: bool = true;
                    '__kf_loop_10: loop {
                        if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_10; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_dcm)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_dcm = %s \0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_11: bool = true;
                    '__kf_loop_11: loop {
                        if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_11; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_stbc)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_stbc = %s \0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_12: bool = true;
                    '__kf_loop_12: loop {
                        if __kf_first_12 { __kf_first_12 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_12; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_bw)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_bw = %s \0".as_ptr()) as *const u8), str_buf);
                {
                    j = (0 as u8);
                    let mut __kf_first_13: bool = true;
                    '__kf_loop_13: loop {
                        if __kf_first_13 { __kf_first_13 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((8 as i32)))) { break '__kf_loop_13; }
                        index = (0 as u16);
                        {
                            i = (0 as u8);
                            let mut __kf_first_14: bool = true;
                            '__kf_loop_14: loop {
                                if __kf_first_14 { __kf_first_14 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_14; }
                                { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (((*((((((((&raw mut (*(dp_stats_buf)).rssi_chain)) as *mut [u8; 4])).wrapping_offset((j) as isize))) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u16)); index = __nv; __nv };
                            }
                        }
                        DP_PRINT_STATS(((b"rssi_chain[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((j) as isize)));
                    }
                }
                {
                    j = (0 as u8);
                    let mut __kf_first_15: bool = true;
                    '__kf_loop_15: loop {
                        if __kf_first_15 { __kf_first_15 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_15; }
                        index = (0 as u16);
                        qdf_mem_zero((((*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                        {
                            i = (0 as u8);
                            let mut __kf_first_16: bool = true;
                            '__kf_loop_16: loop {
                                if __kf_first_16 { __kf_first_16 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_16; }
                                { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).rx_gi)) as *mut [u32; 12])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                            }
                        }
                        DP_PRINT_STATS(((b"rx_gi[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize)));
                    }
                }
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_17: bool = true;
                    '__kf_loop_17: loop {
                        if __kf_first_17 { __kf_first_17 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_17; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_pream)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_pream = %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_18: bool = true;
                    '__kf_loop_18: loop {
                        if __kf_first_18 { __kf_first_18 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_18; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_legacy_cck_rate)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_legacy_cck_rate = %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_19: bool = true;
                    '__kf_loop_19: loop {
                        if __kf_first_19 { __kf_first_19 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_19; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_legacy_ofdm_rate)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_legacy_ofdm_rate = %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_20: bool = true;
                    '__kf_loop_20: loop {
                        if __kf_first_20 { __kf_first_20 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_20; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ul_ofdma_rx_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"ul_ofdma_rx_mcs = %s\0".as_ptr()) as *const u8), str_buf);
                DP_PRINT_STATS(((b"rx_11ax_ul_ofdma = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_11ax_ul_ofdma);
                {
                    j = (0 as u8);
                    let mut __kf_first_21: bool = true;
                    '__kf_loop_21: loop {
                        if __kf_first_21 { __kf_first_21 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_21; }
                        index = (0 as u16);
                        qdf_mem_zero((((*((((&raw mut (ul_ofdma_rx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                        {
                            i = (0 as u8);
                            let mut __kf_first_22: bool = true;
                            '__kf_loop_22: loop {
                                if __kf_first_22 { __kf_first_22 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_22; }
                                { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((*((((&raw mut (ul_ofdma_rx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize))).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((((((&raw mut (*(dp_stats_buf)).ul_ofdma_rx_gi)) as *mut [u32; 12])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                            }
                        }
                        DP_PRINT_STATS(((b"ul_ofdma_rx_gi[%u] = %s \0".as_ptr()) as *const u8), ((j) as i32), (*((((&raw mut (ul_ofdma_rx_gi))) as *mut *mut u8)).wrapping_offset((j) as isize)));
                    }
                }
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_23: bool = true;
                    '__kf_loop_23: loop {
                        if __kf_first_23 { __kf_first_23 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_23; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ul_ofdma_rx_nss)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"ul_ofdma_rx_nss = %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_24: bool = true;
                    '__kf_loop_24: loop {
                        if __kf_first_24 { __kf_first_24 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_24; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).ul_ofdma_rx_bw)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"ul_ofdma_rx_bw = %s\0".as_ptr()) as *const u8), str_buf);
                DP_PRINT_STATS(((b"ul_ofdma_rx_stbc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ul_ofdma_rx_stbc);
                DP_PRINT_STATS(((b"ul_ofdma_rx_ldpc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ul_ofdma_rx_ldpc);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_25: bool = true;
                    '__kf_loop_25: loop {
                        if __kf_first_25 { __kf_first_25 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_25; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_ulofdma_non_data_ppdu)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_ulofdma_non_data_ppdu = %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_26: bool = true;
                    '__kf_loop_26: loop {
                        if __kf_first_26 { __kf_first_26 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_26; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_ulofdma_data_ppdu)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_ulofdma_data_ppdu = %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_27: bool = true;
                    '__kf_loop_27: loop {
                        if __kf_first_27 { __kf_first_27 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_27; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_ulofdma_mpdu_ok)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_ulofdma_mpdu_ok = %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_28: bool = true;
                    '__kf_loop_28: loop {
                        if __kf_first_28 { __kf_first_28 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_28; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_ulofdma_mpdu_fail)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_ulofdma_mpdu_fail = %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_29: bool = true;
                    '__kf_loop_29: loop {
                        if __kf_first_29 { __kf_first_29 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_29; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_11ax_su_txbf_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_11ax_su_txbf_mcs = %s\0".as_ptr()) as *const u8), str_buf);
                index = (0 as u16);
                qdf_mem_zero(((str_buf) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_30: bool = true;
                    '__kf_loop_30: loop {
                        if __kf_first_30 { __kf_first_30 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_30; }
                        { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((str_buf).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rx_11ax_mu_txbf_mcs)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
                    }
                }
                DP_PRINT_STATS(((b"rx_11ax_mu_txbf_mcs = %s\0".as_ptr()) as *const u8), str_buf);
                {
                    i = (0 as u8);
                    let mut __kf_first_31: bool = true;
                    '__kf_loop_31: loop {
                        if __kf_first_31 { __kf_first_31 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_31; }
                        __qdf_mem_free((((*((((&raw mut (ul_ofdma_rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                    }
                }
            } // label: fail3
            {
                i = (0 as u8);
                let mut __kf_first_32: bool = true;
                '__kf_loop_32: loop {
                    if __kf_first_32 { __kf_first_32 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_32; }
                    __qdf_mem_free((((*((((&raw mut (rx_gi))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                }
            }
        } // label: fail2
        {
            i = (0 as u8);
            let mut __kf_first_33: bool = true;
            '__kf_loop_33: loop {
                if __kf_first_33 { __kf_first_33 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_33; }
                __qdf_mem_free((((*((((&raw mut (rssi_chain))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            }
        }
    } // label: fail1
    __qdf_mem_free(((str_buf) as *mut core::ffi::c_void));
}

// source line 4113
unsafe extern "C" fn dp_print_rx_soc_fw_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_soc_fw_stats_tlv = ((tag_buf) as *mut htt_stats_rx_soc_fw_stats_tlv);
    DP_PRINT_STATS(((b"HTT_RX_SOC_FW_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"fw_reo_ring_data_msdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_reo_ring_data_msdu);
    DP_PRINT_STATS(((b"fw_to_host_data_msdu_bcmc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_to_host_data_msdu_bcmc);
    DP_PRINT_STATS(((b"fw_to_host_data_msdu_uc = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_to_host_data_msdu_uc);
    DP_PRINT_STATS(((b"ofld_remote_data_buf_recycle_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ofld_remote_data_buf_recycle_cnt);
    DP_PRINT_STATS(((b"ofld_remote_free_buf_indication_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ofld_remote_free_buf_indication_cnt);
    DP_PRINT_STATS(((b"ofld_buf_to_host_data_msdu_uc = %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).ofld_buf_to_host_data_msdu_uc);
    DP_PRINT_STATS(((b"reo_fw_ring_to_host_data_msdu_uc = %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).reo_fw_ring_to_host_data_msdu_uc);
    DP_PRINT_STATS(((b"wbm_sw_ring_reap = %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).wbm_sw_ring_reap);
    DP_PRINT_STATS(((b"wbm_forward_to_host_cnt = %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).wbm_forward_to_host_cnt);
    DP_PRINT_STATS(((b"wbm_target_recycle_cnt = %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).wbm_target_recycle_cnt);
    DP_PRINT_STATS(((b"target_refill_ring_recycle_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).target_refill_ring_recycle_cnt);
}

// source line 4151
unsafe extern "C" fn dp_print_rx_soc_fw_refill_ring_empty_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_soc_fw_refill_ring_empty_tlv = ((tag_buf) as *mut htt_stats_rx_soc_fw_refill_ring_empty_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut refill_ring_empty_cnt: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_soc_fw_refill_ring_empty_tlv_v\0".as_ptr()) as *const u8), (((4158 as i32)) as u32))) as *mut u8);
    if (!(!(refill_ring_empty_cnt).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_rx_soc_fw_refill_ring_empty_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1251: u32 = tag_len;
let mut __UNIQUE_ID_y__1252: u32 = (((4 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1251) < (__UNIQUE_ID_y__1252)) { __UNIQUE_ID_x__1251 } else { __UNIQUE_ID_y__1252 }) };
    DP_PRINT_STATS(((b"HTT_RX_SOC_FW_REFILL_RING_EMPTY_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((refill_ring_empty_cnt).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).refill_ring_empty_cnt)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"refill_ring_empty_cnt = %s\n\0".as_ptr()) as *const u8), refill_ring_empty_cnt);
    __qdf_mem_free(((refill_ring_empty_cnt) as *mut core::ffi::c_void));
}

// source line 4186
unsafe extern "C" fn dp_print_rx_soc_fw_refill_ring_num_refill_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_soc_fw_refill_ring_num_refill_tlv = ((tag_buf) as *mut htt_stats_rx_soc_fw_refill_ring_num_refill_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut refill_ring_num_refill: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_soc_fw_refill_ring_num_refill_tlv_v\0".as_ptr()) as *const u8), (((4194 as i32)) as u32))) as *mut u8);
    if (!(!(refill_ring_num_refill).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_rx_soc_fw_refill_ring_num_refill_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1254: u32 = tag_len;
let mut __UNIQUE_ID_y__1255: u32 = (((3 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1254) < (__UNIQUE_ID_y__1255)) { __UNIQUE_ID_x__1254 } else { __UNIQUE_ID_y__1255 }) };
    DP_PRINT_STATS(((b"HTT_RX_SOC_FW_REFILL_RING_NUM_REFILL_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((refill_ring_num_refill).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).refill_ring_num_refill)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"refill_ring_num_refill = %s\n\0".as_ptr()) as *const u8), refill_ring_num_refill);
    __qdf_mem_free(((refill_ring_num_refill) as *mut core::ffi::c_void));
}

// source line 4221
unsafe extern "C" fn dp_print_rx_pdev_fw_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_pdev_fw_stats_tlv = ((tag_buf) as *mut htt_stats_rx_pdev_fw_stats_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut fw_ring_subtype_buf: [u8; 1000] = core::mem::zeroed::<[u8; 1000]>();
    DP_PRINT_STATS(((b"HTT_RX_PDEV_FW_STATS_TLV:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id__word = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"ppdu_recvd = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ppdu_recvd);
    DP_PRINT_STATS(((b"mpdu_cnt_fcs_ok = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_cnt_fcs_ok);
    DP_PRINT_STATS(((b"mpdu_cnt_fcs_err = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mpdu_cnt_fcs_err);
    DP_PRINT_STATS(((b"tcp_msdu_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tcp_msdu_cnt);
    DP_PRINT_STATS(((b"tcp_ack_msdu_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).tcp_ack_msdu_cnt);
    DP_PRINT_STATS(((b"udp_msdu_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).udp_msdu_cnt);
    DP_PRINT_STATS(((b"other_msdu_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).other_msdu_cnt);
    DP_PRINT_STATS(((b"fw_ring_mpdu_ind = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_ring_mpdu_ind);
    qdf_mem_zero((((((&raw mut (fw_ring_subtype_buf))) as *mut u8)) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (fw_ring_subtype_buf))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).fw_ring_mgmt_subtype)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"fw_ring_mgmt_subtype = %s \0".as_ptr()) as *const u8), (((&raw mut (fw_ring_subtype_buf))) as *mut u8));
    index = (0 as u16);
    qdf_mem_zero((((((&raw mut (fw_ring_subtype_buf))) as *mut u8)) as *mut core::ffi::c_void), (((1000 as i32)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_2; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (fw_ring_subtype_buf))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).fw_ring_ctrl_subtype)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"fw_ring_ctrl_subtype = %s \0".as_ptr()) as *const u8), (((&raw mut (fw_ring_subtype_buf))) as *mut u8));
    DP_PRINT_STATS(((b"fw_ring_mcast_data_msdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_ring_mcast_data_msdu);
    DP_PRINT_STATS(((b"fw_ring_bcast_data_msdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_ring_bcast_data_msdu);
    DP_PRINT_STATS(((b"fw_ring_ucast_data_msdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_ring_ucast_data_msdu);
    DP_PRINT_STATS(((b"fw_ring_null_data_msdu = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_ring_null_data_msdu);
    DP_PRINT_STATS(((b"fw_ring_mpdu_drop = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_ring_mpdu_drop);
    DP_PRINT_STATS(((b"ofld_local_data_ind_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ofld_local_data_ind_cnt);
    DP_PRINT_STATS(((b"ofld_local_data_buf_recycle_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).ofld_local_data_buf_recycle_cnt);
    DP_PRINT_STATS(((b"drx_local_data_ind_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).drx_local_data_ind_cnt);
    DP_PRINT_STATS(((b"drx_local_data_buf_recycle_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).drx_local_data_buf_recycle_cnt);
    DP_PRINT_STATS(((b"local_nondata_ind_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).local_nondata_ind_cnt);
    DP_PRINT_STATS(((b"local_nondata_buf_recycle_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).local_nondata_buf_recycle_cnt);
    DP_PRINT_STATS(((b"fw_status_buf_ring_refill_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_status_buf_ring_refill_cnt);
    DP_PRINT_STATS(((b"fw_status_buf_ring_empty_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_status_buf_ring_empty_cnt);
    DP_PRINT_STATS(((b"fw_pkt_buf_ring_refill_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_pkt_buf_ring_refill_cnt);
    DP_PRINT_STATS(((b"fw_pkt_buf_ring_empty_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_pkt_buf_ring_empty_cnt);
    DP_PRINT_STATS(((b"fw_link_buf_ring_refill_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_link_buf_ring_refill_cnt);
    DP_PRINT_STATS(((b"fw_link_buf_ring_empty_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).fw_link_buf_ring_empty_cnt);
    DP_PRINT_STATS(((b"host_pkt_buf_ring_refill_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).host_pkt_buf_ring_refill_cnt);
    DP_PRINT_STATS(((b"host_pkt_buf_ring_empty_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).host_pkt_buf_ring_empty_cnt);
    DP_PRINT_STATS(((b"mon_pkt_buf_ring_refill_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mon_pkt_buf_ring_refill_cnt);
    DP_PRINT_STATS(((b"mon_pkt_buf_ring_empty_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mon_pkt_buf_ring_empty_cnt);
    DP_PRINT_STATS(((b"mon_status_buf_ring_refill_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mon_status_buf_ring_refill_cnt);
    DP_PRINT_STATS(((b"mon_status_buf_ring_empty_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mon_status_buf_ring_empty_cnt);
    DP_PRINT_STATS(((b"mon_desc_buf_ring_refill_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mon_desc_buf_ring_refill_cnt);
    DP_PRINT_STATS(((b"mon_desc_buf_ring_empty_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mon_desc_buf_ring_empty_cnt);
    DP_PRINT_STATS(((b"mon_dest_ring_update_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mon_dest_ring_update_cnt);
    DP_PRINT_STATS(((b"mon_dest_ring_full_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mon_dest_ring_full_cnt);
    DP_PRINT_STATS(((b"rx_suspend_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_suspend_cnt);
    DP_PRINT_STATS(((b"rx_suspend_fail_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_suspend_fail_cnt);
    DP_PRINT_STATS(((b"rx_resume_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_resume_cnt);
    DP_PRINT_STATS(((b"rx_resume_fail_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_resume_fail_cnt);
    DP_PRINT_STATS(((b"rx_ring_switch_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_ring_switch_cnt);
    DP_PRINT_STATS(((b"rx_ring_restore_cnt = %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_ring_restore_cnt);
    DP_PRINT_STATS(((b"rx_flush_cnt = %u\n\0".as_ptr()) as *const u8), (*(dp_stats_buf)).rx_flush_cnt);
}

// source line 4344
unsafe extern "C" fn dp_print_rx_pdev_fw_ring_mpdu_err_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_pdev_fw_ring_mpdu_err_tlv = ((tag_buf) as *mut htt_stats_rx_pdev_fw_ring_mpdu_err_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut fw_ring_mpdu_err: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_pdev_fw_ring_mpdu_err_tlv_v\0".as_ptr()) as *const u8), (((4350 as i32)) as u32))) as *mut u8);
    if (!(!(fw_ring_mpdu_err).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_rx_pdev_fw_ring_mpdu_err_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"HTT_RX_PDEV_FW_RING_MPDU_ERR_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((fw_ring_mpdu_err).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).fw_ring_mpdu_err)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"fw_ring_mpdu_err = %s\n\0".as_ptr()) as *const u8), fw_ring_mpdu_err);
    __qdf_mem_free(((fw_ring_mpdu_err) as *mut core::ffi::c_void));
}

// source line 4374
unsafe extern "C" fn dp_print_rx_pdev_fw_mpdu_drop_tlv_v(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_pdev_fw_mpdu_drop_tlv = ((tag_buf) as *mut htt_stats_rx_pdev_fw_mpdu_drop_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut fw_mpdu_drop: *mut u8 = ((__qdf_mem_malloc((((1000 as i32)) as u64), ((b"dp_print_rx_pdev_fw_mpdu_drop_tlv_v\0".as_ptr()) as *const u8), (((4381 as i32)) as u32))) as *mut u8);
    if (!(!(fw_mpdu_drop).is_null())) {
        qdf_trace_msg((((127 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Output buffer not allocated\0".as_ptr()) as *const u8), ((b"dp_print_rx_pdev_fw_mpdu_drop_tlv_v\0".as_ptr()) as *const u8));
        return;
    }
    tag_len = { let mut __UNIQUE_ID_x__1257: u32 = tag_len;
let mut __UNIQUE_ID_y__1258: u32 = (((16 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1257) < (__UNIQUE_ID_y__1258)) { __UNIQUE_ID_x__1257 } else { __UNIQUE_ID_y__1258 }) };
    DP_PRINT_STATS(((b"HTT_RX_PDEV_FW_MPDU_DROP_TLV_V:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((fw_mpdu_drop).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).fw_mpdu_drop)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"fw_mpdu_drop = %s\n\0".as_ptr()) as *const u8), fw_mpdu_drop);
    __qdf_mem_free(((fw_mpdu_drop) as *mut core::ffi::c_void));
}

// source line 4408
unsafe extern "C" fn dp_print_rx_soc_fw_refill_ring_num_rxdma_err_tlv(mut tag_buf: *mut u32) -> u64 {
    let mut dp_stats_buf: *mut htt_stats_rx_refill_rxdma_err_tlv = ((tag_buf) as *mut htt_stats_rx_refill_rxdma_err_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut rxdma_err_cnt: [u8; 1000] = { let mut __init: [u8; 1000] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    let mut total_rxdma_err_cnt: u64 = (0 as u64);
    tag_len = { let mut __UNIQUE_ID_x__1260: u32 = tag_len;
let mut __UNIQUE_ID_y__1261: u32 = (((16 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1260) < (__UNIQUE_ID_y__1261)) { __UNIQUE_ID_x__1260 } else { __UNIQUE_ID_y__1261 }) };
    DP_PRINT_STATS(((b"HTT_RX_SOC_FW_REFILL_RING_NUM_RXDMA_ERR_TLV_V\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (rxdma_err_cnt))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u() -%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).rxdma_err)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
            { let __old = total_rxdma_err_cnt; let __nv = __old.wrapping_add((((*((((&raw mut (*(dp_stats_buf)).rxdma_err)) as *mut u32)).wrapping_offset((i) as isize))) as u64)); total_rxdma_err_cnt = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"rxdma_err = %s\n\0".as_ptr()) as *const u8), (((&raw mut (rxdma_err_cnt))) as *mut u8));
    return total_rxdma_err_cnt;
}

// source line 4443
unsafe extern "C" fn dp_print_rx_soc_fw_refill_ring_num_reo_err_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_refill_reo_err_tlv = ((tag_buf) as *mut htt_stats_rx_refill_reo_err_tlv);
    let mut i: u8 = 0 as u8;
    let mut index: u16 = (0 as u16);
    let mut reo_err_cnt: [u8; 1000] = { let mut __init: [u8; 1000] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut tag_len: u32 = (((((((*(tag_buf))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) >> (((2 as i32)) as u32));
    tag_len = { let mut __UNIQUE_ID_x__1263: u32 = tag_len;
let mut __UNIQUE_ID_y__1264: u32 = (((16 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1263) < (__UNIQUE_ID_y__1264)) { __UNIQUE_ID_x__1263 } else { __UNIQUE_ID_y__1264 }) };
    DP_PRINT_STATS(((b"HTT_RX_SOC_FW_REFILL_RING_NUM_REO_ERR_TLV_V\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (tag_len))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (reo_err_cnt))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u() -%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).reo_err)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"reo_err = %s\n\0".as_ptr()) as *const u8), (((&raw mut (reo_err_cnt))) as *mut u8));
}

// source line 4473
unsafe extern "C" fn dp_print_rx_reo_debug_stats_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_reo_resource_stats_tlv = ((tag_buf) as *mut htt_stats_rx_reo_resource_stats_tlv);
    DP_PRINT_STATS(((b"HTT_RX_REO_RESOURCE_STATS_TLV\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"sample_id() - %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).sample_id);
    DP_PRINT_STATS(((b"total_max: %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).total_max);
    DP_PRINT_STATS(((b"total_avg: %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).total_avg);
    DP_PRINT_STATS(((b"total_sample: %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).total_sample);
    DP_PRINT_STATS(((b"non_zeros_avg: %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).non_zeros_avg);
    DP_PRINT_STATS(((b"non_zeros_sample: %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).non_zeros_sample);
    DP_PRINT_STATS(((b"last_non_zeros_max: %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_non_zeros_max);
    DP_PRINT_STATS(((b"last_non_zeros_min: %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_non_zeros_min);
    DP_PRINT_STATS(((b"last_non_zeros_avg: %u \0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_non_zeros_avg);
    DP_PRINT_STATS(((b"last_non_zeros_sample: %u\n \0".as_ptr()) as *const u8), (*(dp_stats_buf)).last_non_zeros_sample);
}

// source line 4508
unsafe extern "C" fn dp_print_rx_pdev_fw_stats_phy_err_tlv(mut tag_buf: *mut u32) {
    let mut dp_stats_buf: *mut htt_stats_rx_pdev_fw_stats_phy_err_tlv = ((tag_buf) as *mut htt_stats_rx_pdev_fw_stats_phy_err_tlv);
    let mut i: u8 = (0 as u8);
    let mut index: u16 = (0 as u16);
    let mut phy_errs: [u8; 1000] = core::mem::zeroed::<[u8; 1000]>();
    DP_PRINT_STATS(((b"HTT_RX_PDEV_FW_STATS_PHY_ERR_TLV\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"mac_id_word() - %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).mac_id__word);
    DP_PRINT_STATS(((b"total_phy_err_cnt: %u\0".as_ptr()) as *const u8), (*(dp_stats_buf)).total_phy_err_cnt);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((43 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (phy_errs))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((1000 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %u:%u,\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(dp_stats_buf)).phy_err)) as *mut u32)).wrapping_offset((i) as isize)))) as u16)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"phy_errs: %s\n\0".as_ptr()) as *const u8), (((&raw mut (phy_errs))) as *mut u8));
}

// source line 4533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_stats_print_tag(mut pdev: *mut dp_pdev, mut tag_type: u8, mut tag_buf: *mut u32) {
    match ((((tag_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            dp_print_tx_pdev_stats_cmn_tlv(tag_buf);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dp_print_tx_pdev_stats_urrn_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dp_print_tx_pdev_stats_sifs_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dp_print_tx_pdev_stats_flush_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dp_print_tx_pdev_stats_phy_err_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            dp_print_stats_string_tlv(tag_buf);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            dp_print_tx_hwq_stats_cmn_tlv(tag_buf);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            dp_print_tx_hwq_difs_latency_stats_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dp_print_tx_hwq_cmd_result_stats_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            dp_print_tx_hwq_cmd_stall_stats_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            dp_print_tx_hwq_fes_result_stats_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            dp_print_tx_tqm_gen_mpdu_stats_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            dp_print_tx_tqm_list_mpdu_stats_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            dp_print_tx_tqm_list_mpdu_cnt_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            dp_print_tx_tqm_cmn_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            dp_print_tx_tqm_pdev_stats_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            dp_print_tx_tqm_cmdq_status_tlv(tag_buf);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            dp_print_tx_de_eapol_packets_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            dp_print_tx_de_classify_failed_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            dp_print_tx_de_classify_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            dp_print_tx_de_classify_status_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            dp_print_tx_de_enqueue_packets_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            dp_print_tx_de_enqueue_discard_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            dp_print_tx_de_cmn_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            dp_print_ring_if_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            dp_print_tx_pdev_mu_mimo_sch_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            dp_print_sfm_cmn_tlv(tag_buf);
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            dp_print_sring_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            dp_print_rx_pdev_fw_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            dp_print_rx_pdev_fw_ring_mpdu_err_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            dp_print_rx_pdev_fw_mpdu_drop_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            dp_print_rx_soc_fw_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            dp_print_rx_soc_fw_refill_ring_empty_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            dp_print_rx_soc_fw_refill_ring_num_refill_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            dp_print_tx_pdev_rate_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            dp_print_rx_pdev_rate_stats_tlv(pdev, tag_buf);
            break '__kf_sw_1;
        },
        103 => '__kf_sw_1: {
            dp_print_rx_pdev_rate_ext_stats_tlv(pdev, tag_buf);
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            dp_print_tx_pdev_stats_sched_per_txq_tlv(tag_buf);
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            dp_print_stats_tx_sched_cmn_tlv(tag_buf);
            break '__kf_sw_1;
        },
        74 => '__kf_sw_1: {
            dp_print_tx_pdev_mu_mimo_mpdu_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            dp_print_sched_txq_cmd_posted_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            dp_print_ring_if_cmn_tlv(tag_buf);
            break '__kf_sw_1;
        },
        41 => '__kf_sw_1: {
            dp_print_sfm_client_user_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            dp_print_sfm_client_tlv(tag_buf);
            break '__kf_sw_1;
        },
        43 => '__kf_sw_1: {
            dp_print_tx_tqm_error_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            dp_print_sched_txq_cmd_reaped_tlv_v(tag_buf);
            break '__kf_sw_1;
        },
        45 => '__kf_sw_1: {
            dp_print_sring_cmn_tlv(tag_buf);
            break '__kf_sw_1;
        },
        46 => '__kf_sw_1: {
            dp_print_tx_selfgen_ac_err_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        47 => '__kf_sw_1: {
            dp_print_tx_selfgen_cmn_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            dp_print_tx_selfgen_ac_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        49 => '__kf_sw_1: {
            dp_print_tx_selfgen_ax_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        50 => '__kf_sw_1: {
            dp_print_tx_selfgen_ax_err_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        138 => '__kf_sw_1: {
            dp_print_tx_selfgen_be_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        137 => '__kf_sw_1: {
            dp_print_tx_selfgen_be_err_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        80 => '__kf_sw_1: {
            dp_print_tx_sounding_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        51 => '__kf_sw_1: {
            dp_print_tx_hwq_mu_mimo_sch_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        52 => '__kf_sw_1: {
            dp_print_tx_hwq_mu_mimo_mpdu_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        53 => '__kf_sw_1: {
            dp_print_tx_hwq_mu_mimo_cmn_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        54 => '__kf_sw_1: {
            dp_print_hw_stats_intr_misc_tlv(tag_buf);
            break '__kf_sw_1;
        },
        55 => '__kf_sw_1: {
            dp_print_hw_stats_wd_timeout_tlv(tag_buf);
            break '__kf_sw_1;
        },
        56 => '__kf_sw_1: {
            dp_print_hw_stats_pdev_errs_tlv(tag_buf);
            break '__kf_sw_1;
        },
        57 => '__kf_sw_1: {
            dp_print_counter_tlv(tag_buf);
            break '__kf_sw_1;
        },
        58 => '__kf_sw_1: {
            dp_print_tx_tid_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        69 => '__kf_sw_1: {
            dp_print_tx_tid_stats_v1_tlv(tag_buf);
            break '__kf_sw_1;
        },
        59 => '__kf_sw_1: {
            dp_print_rx_tid_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        60 => '__kf_sw_1: {
            dp_print_peer_stats_cmn_tlv(tag_buf);
            break '__kf_sw_1;
        },
        61 => '__kf_sw_1: {
            dp_print_peer_details_tlv(tag_buf);
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            dp_print_msdu_flow_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        62 => '__kf_sw_1: {
            dp_print_tx_peer_rate_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        63 => '__kf_sw_1: {
            dp_print_rx_peer_rate_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        65 => '__kf_sw_1: {
            dp_print_tx_de_compl_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        77 => '__kf_sw_1: {
            (((*(pdev)).stats).err).fw_reported_rxdma_error = ((dp_print_rx_soc_fw_refill_ring_num_rxdma_err_tlv(tag_buf)) as u32);
            break '__kf_sw_1;
        },
        78 => '__kf_sw_1: {
            dp_print_rx_soc_fw_refill_ring_num_reo_err_tlv(tag_buf);
            break '__kf_sw_1;
        },
        79 => '__kf_sw_1: {
            dp_print_rx_reo_debug_stats_tlv(tag_buf);
            break '__kf_sw_1;
        },
        68 => '__kf_sw_1: {
            dp_print_rx_pdev_fw_stats_phy_err_tlv(tag_buf);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 4841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_stats_copy_tag(mut pdev: *mut dp_pdev, mut tag_type: u8, mut tag_buf: *mut u32) {
    let mut dest_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u32 = (0 as u32);
    let mut size_expected: u32 = (0 as u32);
    let mut val: u64 = (((1 as i32)) as u64);
    { let __lp = ((&raw mut (*(pdev)).fw_stats_tlv_bitmap_rcvd)) as *mut u64; let __old = *__lp; let __nv = (__old | (((val) << ((((tag_type) as i32)) as u32)))); *__lp = __nv; __nv };
    match ((((tag_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut (((*(pdev)).stats).htt_tx_pdev_stats).cmn_tlv)) as *mut cdp_htt_tx_pdev_stats_cmn_tlv)) as *mut core::ffi::c_void);
            size = (((388u64)) as u32);
            size_expected = (((204u64)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut (((*(pdev)).stats).htt_tx_pdev_stats).underrun_tlv)) as *mut cdp_htt_tx_pdev_stats_urrn_tlv_v)) as *mut core::ffi::c_void);
            size = (((8u64)) as u32);
            size_expected = (((8u64)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut (((*(pdev)).stats).htt_tx_pdev_stats).sifs_tlv)) as *mut cdp_htt_tx_pdev_stats_sifs_tlv_v)) as *mut core::ffi::c_void);
            size = (((8u64)) as u32);
            size_expected = (((8u64)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut (((*(pdev)).stats).htt_tx_pdev_stats).flush_tlv)) as *mut cdp_htt_tx_pdev_stats_flush_tlv_v)) as *mut core::ffi::c_void);
            size = (((8u64)) as u32);
            size_expected = (((8u64)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut (((*(pdev)).stats).htt_tx_pdev_stats).phy_err_tlv)) as *mut cdp_htt_tx_pdev_stats_phy_err_tlv_v)) as *mut core::ffi::c_void);
            size = (((8u64)) as u32);
            size_expected = (((8u64)) as u32);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut (((*(pdev)).stats).htt_rx_pdev_stats).fw_stats_tlv)) as *mut cdp_htt_rx_pdev_fw_stats_tlv)) as *mut core::ffi::c_void);
            size = (((344u64)) as u32);
            size_expected = (((304u64)) as u32);
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut ((((*(pdev)).stats).htt_rx_pdev_stats).soc_stats).fw_tlv)) as *mut cdp_htt_rx_soc_fw_stats_tlv)) as *mut core::ffi::c_void);
            size = (((48u64)) as u32);
            size_expected = (((24u64)) as u32);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut ((((*(pdev)).stats).htt_rx_pdev_stats).soc_stats).fw_refill_ring_empty_tlv)) as *mut cdp_htt_rx_soc_fw_refill_ring_empty_tlv_v)) as *mut core::ffi::c_void);
            size = (((8u64)) as u32);
            size_expected = (((8u64)) as u32);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut ((((*(pdev)).stats).htt_rx_pdev_stats).soc_stats).fw_refill_ring_num_refill_tlv)) as *mut cdp_htt_rx_soc_fw_refill_ring_num_refill_tlv_v)) as *mut core::ffi::c_void);
            size = (((8u64)) as u32);
            size_expected = (((8u64)) as u32);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut (((*(pdev)).stats).htt_rx_pdev_stats).fw_ring_mpdu_err_tlv)) as *mut cdp_htt_rx_pdev_fw_ring_mpdu_err_tlv_v)) as *mut core::ffi::c_void);
            size = (((8u64)) as u32);
            size_expected = (((8u64)) as u32);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            dest_ptr = (((((&raw mut (((*(pdev)).stats).htt_rx_pdev_stats).fw_ring_mpdu_drop)) as *mut cdp_htt_rx_pdev_fw_mpdu_drop_tlv_v)) as *mut core::ffi::c_void);
            size = (((8u64)) as u32);
            size_expected = (((8u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if ((size_expected) < (size)) {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Buffer Overflow:FW Struct Size:%d Host Struct Size:%d\0".as_ptr()) as *const u8), ((b"dp_htt_stats_copy_tag\0".as_ptr()) as *const u8), size, size_expected);
    }
    if !(dest_ptr).is_null() {
        qdf_mem_copy(dest_ptr, ((tag_buf) as *const core::ffi::c_void), size_expected);
    }
    if (((((*(pdev)).fw_stats_tlv_bitmap_rcvd) & ((16911433743 as u64)))) == ((16911433743 as u64))) {
        qdf_event_set((((&raw mut (*(pdev)).fw_stats_event)) as *mut qdf_evt));
    }
}

// source line 5602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_get_tid_stats(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut tid_stats: *mut cdp_tid_stats_intf) -> u32 {
    return (((4 as i32)) as u32);
}

// source line 5910
#[inline(always)]
unsafe extern "C" fn dp_ipa_print_soc_cfg_params(mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 5915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_soc_cfg_params(mut soc: *mut dp_soc) {
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut index: u8 = (0 as u8);
    let mut i: u8 = (0 as u8);
    let mut ring_mask: [u8; 108] = { let mut __init: [u8; 108] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut num_of_int_contexts: i32 = 0 as i32;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Context is null\0".as_ptr()) as *const u8), ((b"dp_print_soc_cfg_params\0".as_ptr()) as *const u8));
        return;
    }
    soc_cfg_ctx = (*(soc)).wlan_cfg_ctx;
    if (!(!(soc_cfg_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Context is null\0".as_ptr()) as *const u8), ((b"dp_print_soc_cfg_params\0".as_ptr()) as *const u8));
        return;
    }
    num_of_int_contexts = wlan_cfg_get_num_contexts(soc_cfg_ctx);
    DP_PRINT_STATS(((b"No. of interrupt contexts: %u\0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).num_int_ctxts);
    DP_PRINT_STATS(((b"Max clients: %u\0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).max_clients);
    DP_PRINT_STATS(((b"Max alloc size: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).max_alloc_size);
    DP_PRINT_STATS(((b"Per pdev tx ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).per_pdev_tx_ring);
    DP_PRINT_STATS(((b"Num tcl data rings: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).num_tcl_data_rings);
    DP_PRINT_STATS(((b"Per pdev rx ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).per_pdev_rx_ring);
    DP_PRINT_STATS(((b"Per pdev lmac ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).per_pdev_lmac_ring);
    DP_PRINT_STATS(((b"Num of reo dest rings: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).num_reo_dest_rings);
    DP_PRINT_STATS(((b"Num tx desc pool: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).num_tx_desc_pool);
    DP_PRINT_STATS(((b"Num tx ext desc pool: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).num_tx_ext_desc_pool);
    DP_PRINT_STATS(((b"Num tx desc pool: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).num_tx_desc);
    DP_PRINT_STATS(((b"Num tx ext desc: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).num_tx_ext_desc);
    DP_PRINT_STATS(((b"Htt packet type: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).htt_packet_type);
    DP_PRINT_STATS(((b"Max peer_ids: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).max_peer_id);
    DP_PRINT_STATS(((b"Tx ring size: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tx_ring_size);
    DP_PRINT_STATS(((b"Tx comp ring size: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tx_comp_ring_size);
    DP_PRINT_STATS(((b"Tx comp ring size nss: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tx_comp_ring_size_nss);
    DP_PRINT_STATS(((b"Int batch threshold tx: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_batch_threshold_tx);
    DP_PRINT_STATS(((b"Int timer threshold tx: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_timer_threshold_tx);
    DP_PRINT_STATS(((b"Int batch threshold rx: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_batch_threshold_rx);
    DP_PRINT_STATS(((b"Int timer threshold rx: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_timer_threshold_rx);
    DP_PRINT_STATS(((b"Int batch threshold other: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_batch_threshold_other);
    DP_PRINT_STATS(((b"Int timer threshold other: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_timer_threshold_other);
    DP_PRINT_STATS(((b"Int batch threshold mon dest: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_batch_threshold_mon_dest);
    DP_PRINT_STATS(((b"Int timer threshold mon dest: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_timer_threshold_mon_dest);
    DP_PRINT_STATS(((b"Int batch threshold ppe2tcl: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_batch_threshold_ppe2tcl);
    DP_PRINT_STATS(((b"Int timer threshold ppe2tcl: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).int_timer_threshold_ppe2tcl);
    DP_PRINT_STATS(((b"DP NAPI scale factor: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).napi_scale_factor) as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_of_int_contexts))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (ring_mask))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((108 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(soc_cfg_ctx)).int_tx_ring_mask)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"Tx ring mask (0-%d):%s\0".as_ptr()) as *const u8), num_of_int_contexts, (((&raw mut (ring_mask))) as *mut u8));
    index = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_of_int_contexts))) { break '__kf_loop_2; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (ring_mask))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((108 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(soc_cfg_ctx)).int_rx_ring_mask)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"Rx ring mask (0-%d):%s\0".as_ptr()) as *const u8), num_of_int_contexts, (((&raw mut (ring_mask))) as *mut u8));
    index = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_of_int_contexts))) { break '__kf_loop_3; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (ring_mask))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((108 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(soc_cfg_ctx)).int_rx_mon_ring_mask)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"Rx mon ring mask (0-%d):%s\0".as_ptr()) as *const u8), num_of_int_contexts, (((&raw mut (ring_mask))) as *mut u8));
    index = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_of_int_contexts))) { break '__kf_loop_4; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (ring_mask))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((108 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(soc_cfg_ctx)).int_rx_err_ring_mask)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"Rx err ring mask (0-%d):%s\0".as_ptr()) as *const u8), num_of_int_contexts, (((&raw mut (ring_mask))) as *mut u8));
    index = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_of_int_contexts))) { break '__kf_loop_5; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (ring_mask))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((108 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(soc_cfg_ctx)).int_rx_wbm_rel_ring_mask)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"Rx wbm rel ring mask (0-%d):%s\0".as_ptr()) as *const u8), num_of_int_contexts, (((&raw mut (ring_mask))) as *mut u8));
    index = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_of_int_contexts))) { break '__kf_loop_6; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (ring_mask))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((108 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(soc_cfg_ctx)).int_reo_status_ring_mask)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"Reo ring mask (0-%d):%s\0".as_ptr()) as *const u8), num_of_int_contexts, (((&raw mut (ring_mask))) as *mut u8));
    index = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_of_int_contexts))) { break '__kf_loop_7; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (ring_mask))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((108 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(soc_cfg_ctx)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"Rxdma2host ring mask (0-%d):%s\0".as_ptr()) as *const u8), num_of_int_contexts, (((&raw mut (ring_mask))) as *mut u8));
    index = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_of_int_contexts))) { break '__kf_loop_8; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (ring_mask))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((108 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(soc_cfg_ctx)).int_host2rxdma_ring_mask)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"Host2rxdma ring mask (0-%d):%s\0".as_ptr()) as *const u8), num_of_int_contexts, (((&raw mut (ring_mask))) as *mut u8));
    DP_PRINT_STATS(((b"Rx hash: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).rx_hash) as i32));
    DP_PRINT_STATS(((b"Tso enabled: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).tso_enabled) as i32));
    DP_PRINT_STATS(((b"Lro enabled: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).lro_enabled) as i32));
    DP_PRINT_STATS(((b"Sg enabled: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).sg_enabled) as i32));
    DP_PRINT_STATS(((b"Gro enabled: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).gro_enabled) as i32));
    DP_PRINT_STATS(((b"TC based dynamic GRO: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).tc_based_dynamic_gro) as i32));
    DP_PRINT_STATS(((b"TC ingress prio: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tc_ingress_prio);
    DP_PRINT_STATS(((b"rawmode enabled: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).rawmode_enabled) as i32));
    DP_PRINT_STATS(((b"peer flow ctrl enabled: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).peer_flow_ctrl_enabled) as i32));
    DP_PRINT_STATS(((b"napi enabled: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).napi_enabled) as i32));
    DP_PRINT_STATS(((b"P2P Tcp Udp checksum offload: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).p2p_tcp_udp_checksumoffload) as i32));
    DP_PRINT_STATS(((b"NAN Tcp Udp checksum offload: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).nan_tcp_udp_checksumoffload) as i32));
    DP_PRINT_STATS(((b"Tcp Udp checksum offload: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).tcp_udp_checksumoffload) as i32));
    DP_PRINT_STATS(((b"Defrag timeout check: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).defrag_timeout_check) as i32));
    DP_PRINT_STATS(((b"Rx defrag min timeout: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).rx_defrag_min_timeout);
    DP_PRINT_STATS(((b"WBM release ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).wbm_release_ring);
    DP_PRINT_STATS(((b"TCL CMD_CREDIT ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tcl_cmd_credit_ring);
    DP_PRINT_STATS(((b"TCL Status ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tcl_status_ring);
    DP_PRINT_STATS(((b"REO Destination ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).reo_dst_ring_size);
    DP_PRINT_STATS(((b"REO Reinject ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).reo_reinject_ring);
    DP_PRINT_STATS(((b"RX release ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).rx_release_ring);
    DP_PRINT_STATS(((b"REO Exception ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).reo_exception_ring);
    DP_PRINT_STATS(((b"REO CMD ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).reo_cmd_ring);
    DP_PRINT_STATS(((b"REO STATUS ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).reo_status_ring);
    DP_PRINT_STATS(((b"RXDMA refill ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).rxdma_refill_ring);
    DP_PRINT_STATS(((b"RXDMA scan refill ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).rxdma_scan_radio_refill_ring);
    DP_PRINT_STATS(((b"TX_desc limit_0: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tx_desc_limit_0);
    DP_PRINT_STATS(((b"TX_desc limit_1: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tx_desc_limit_1);
    DP_PRINT_STATS(((b"TX_desc limit_2: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tx_desc_limit_2);
    DP_PRINT_STATS(((b"TX device limit: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tx_device_limit);
    DP_PRINT_STATS(((b"TX sw internode queue: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).tx_sw_internode_queue);
    DP_PRINT_STATS(((b"RXDMA err dst ring: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).rxdma_err_dst_ring);
    DP_PRINT_STATS(((b"RX Flow Tag Enabled: %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).is_rx_flow_tag_enabled) as i32));
    DP_PRINT_STATS(((b"RX Flow Search Table Size (# of entries): %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).rx_flow_search_table_size) as i32));
    DP_PRINT_STATS(((b"RX Flow Search Table Per PDev : %u \0".as_ptr()) as *const u8), (((*(soc_cfg_ctx)).is_rx_flow_search_table_per_pdev) as i32));
    DP_PRINT_STATS(((b"Rx desc pool size: %u \0".as_ptr()) as *const u8), (*(soc_cfg_ctx)).rx_sw_desc_num);
    dp_ipa_print_soc_cfg_params(soc_cfg_ctx);
}

// source line 6179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_pdev_cfg_params(mut pdev: *mut dp_pdev) {
    let mut pdev_cfg_ctx: *mut wlan_cfg_dp_pdev_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_pdev_ctxt);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Context is null\0".as_ptr()) as *const u8), ((b"dp_print_pdev_cfg_params\0".as_ptr()) as *const u8));
        return;
    }
    pdev_cfg_ctx = (*(pdev)).wlan_cfg_ctx;
    if (!(!(pdev_cfg_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Context is null\0".as_ptr()) as *const u8), ((b"dp_print_pdev_cfg_params\0".as_ptr()) as *const u8));
        return;
    }
    DP_PRINT_STATS(((b"Rx dma buf ring size: %d \0".as_ptr()) as *const u8), (*(pdev_cfg_ctx)).rx_dma_buf_ring_size);
    DP_PRINT_STATS(((b"DMA Mon buf ring size: %d \0".as_ptr()) as *const u8), (*(pdev_cfg_ctx)).dma_mon_buf_ring_size);
    DP_PRINT_STATS(((b"DMA Mon dest ring size: %d \0".as_ptr()) as *const u8), (*(pdev_cfg_ctx)).dma_rx_mon_dest_ring_size);
    DP_PRINT_STATS(((b"DMA Mon status ring size: %d \0".as_ptr()) as *const u8), (*(pdev_cfg_ctx)).dma_mon_status_ring_size);
    DP_PRINT_STATS(((b"Rxdma monitor desc ring: %d\0".as_ptr()) as *const u8), (*(pdev_cfg_ctx)).rxdma_monitor_desc_ring);
    DP_PRINT_STATS(((b"Num mac rings: %d \0".as_ptr()) as *const u8), (*(pdev_cfg_ctx)).num_mac_rings);
}

// source line 6210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_ring_stat_from_hal(mut soc: *mut dp_soc, mut srng: *mut dp_srng, mut ring_type: u32) {
    let mut tailp: u32 = 0 as u32;
    let mut headp: u32 = 0 as u32;
    let mut hw_headp: i32 = ((1 as i32)).wrapping_neg();
    let mut hw_tailp: i32 = ((1 as i32)).wrapping_neg();
    let mut ring_usage: u32 = 0 as u32;
    let mut ring_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    if ((((!(soc).is_null()) && (!(srng).is_null()))) && (!((*(srng)).hal_srng).is_null())) {
        ring_name = dp_srng_get_str_from_hal_ring_type(ring_type);
        hal_get_sw_hptp((((*(soc)).hal_soc) as *mut core::ffi::c_void), (*(srng)).hal_srng, (((&raw mut (tailp))) as *mut u32), (((&raw mut (headp))) as *mut u32));
        ring_usage = hal_get_ring_usage((*(srng)).hal_srng, ring_type, (((&raw mut (headp))) as *mut u32), (((&raw mut (tailp))) as *mut u32));
        DP_PRINT_STATS(((b"%s:SW: Head = %d Tail = %d Ring Usage = %u\0".as_ptr()) as *const u8), ring_name, headp, tailp, ring_usage);
        hal_get_hw_hptp((*(soc)).hal_soc, (*(srng)).hal_srng, (((((&raw mut (hw_headp))) as *mut i32)) as *mut u32), (((((&raw mut (hw_tailp))) as *mut i32)) as *mut u32), ((ring_type) as u8));
        ring_usage = (0 as u32);
        if ((((hw_headp) >= ((0 as i32)))) && (((tailp) >= ((0 as u32))))) {
            ring_usage = hal_get_ring_usage((*(srng)).hal_srng, ring_type, (((((&raw mut (hw_headp))) as *mut i32)) as *mut u32), (((((&raw mut (hw_tailp))) as *mut i32)) as *mut u32));
        }
        DP_PRINT_STATS(((b"%s:HW: Head = %d Tail = %d Ring Usage = %u\0".as_ptr()) as *const u8), ring_name, hw_headp, hw_tailp, ring_usage);
    }
}

// source line 6309
#[inline(always)]
unsafe extern "C" fn dp_print_mon_ring_stat_from_hal(mut pdev: *mut dp_pdev, mut mac_id: u8) {
    if (*((*((*(pdev)).soc)).wlan_cfg_ctx)).rxdma1_enable {
        dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng), (((16 as i32)) as u32));
        dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng), (((18 as i32)) as u32));
        dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_desc_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng), (((19 as i32)) as u32));
    }
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng), (((17 as i32)) as u32));
}

// source line 6366
#[inline(always)]
unsafe extern "C" fn dp_print_wbm2sw_ring_stats_from_hal(mut pdev: *mut dp_pdev) {
    let mut i: u8 = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*((*(pdev)).soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_1; }
            dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (((13 as i32)) as u32));
        }
    }
}

// source line 6392
unsafe extern "C" fn dp_fill_rx_interrupt_ctx_stats(mut intr_ctx: *mut dp_intr, mut buf: *mut u8, mut buf_len: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut pos: i32 = (0 as i32);
    if ((((buf_len) <= ((0 as i32)))) || ((!(!(buf).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: incorrect buf or buf_len(%d)!\0".as_ptr()) as *const u8), ((b"dp_fill_rx_interrupt_ctx_stats\0".as_ptr()) as *const u8), buf_len);
        return pos;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut ((*(intr_ctx)).intr_stats).num_rx_ring_masks)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((pos) as isize), ((((buf_len).wrapping_sub(pos))) as u64), ((b"reo[%u]:%u \0".as_ptr()) as *const u8), i, (*((((&raw mut ((*(intr_ctx)).intr_stats).num_rx_ring_masks)) as *mut u32)).wrapping_offset((i) as isize)))); pos = __nv; __nv };
            }
        }
    }
    return pos;
}

// source line 6414
unsafe extern "C" fn dp_fill_tx_interrupt_ctx_stats(mut intr_ctx: *mut dp_intr, mut buf: *mut u8, mut buf_len: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut pos: i32 = (0 as i32);
    if ((((buf_len) <= ((0 as i32)))) || ((!(!(buf).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: incorrect buf or buf_len(%d)!\0".as_ptr()) as *const u8), ((b"dp_fill_tx_interrupt_ctx_stats\0".as_ptr()) as *const u8), buf_len);
        return pos;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut ((*(intr_ctx)).intr_stats).num_tx_ring_masks)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((pos) as isize), ((((buf_len).wrapping_sub(pos))) as u64), ((b"tx_comps[%u]:%u \0".as_ptr()) as *const u8), i, (*((((&raw mut ((*(intr_ctx)).intr_stats).num_tx_ring_masks)) as *mut u32)).wrapping_offset((i) as isize)))); pos = __nv; __nv };
            }
        }
    }
    return pos;
}

// source line 6434
#[inline(always)]
unsafe extern "C" fn dp_print_umac_ring_stats(mut pdev: *mut dp_pdev) {
    let mut i: u8 = 0 as u8;
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).wbm_idle_link_ring)) as *mut dp_srng), (((11 as i32)) as u32));
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).reo_exception_ring)) as *mut dp_srng), (((1 as i32)) as u32));
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).reo_reinject_ring)) as *mut dp_srng), (((2 as i32)) as u32));
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).reo_cmd_ring)) as *mut dp_srng), (((3 as i32)) as u32));
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).reo_status_ring)) as *mut dp_srng), (((4 as i32)) as u32));
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).rx_rel_ring)) as *mut dp_srng), (((13 as i32)) as u32));
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).tcl_cmd_credit_ring)) as *mut dp_srng), (((6 as i32)) as u32));
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).tcl_status_ring)) as *mut dp_srng), (((7 as i32)) as u32));
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).wbm_desc_rel_ring)) as *mut dp_srng), (((12 as i32)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (0 as u32));
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*((*(pdev)).soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_2; }
            dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (((5 as i32)) as u32));
        }
    }
    dp_print_wbm2sw_ring_stats_from_hal(pdev);
}

// source line 6477
#[inline(always)]
unsafe extern "C" fn dp_print_ce_ring_stats(mut pdev: *mut dp_pdev) {
}

// source line 6479
#[inline(always)]
unsafe extern "C" fn dp_print_tx_ring_stats(mut soc: *mut dp_soc) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_1; }
            DP_PRINT_STATS(((b"Enqueue to SW2TCL%u: %u\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_add((1 as i32))), (*((((&raw mut (((*(soc)).stats).tx).tcl_enq)) as *mut u32)).wrapping_offset((i) as isize)));
            DP_PRINT_STATS(((b"TX completions reaped from ring %u: %u\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (((*(soc)).stats).tx).tx_comp)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 6491
#[inline(always)]
unsafe extern "C" fn dp_print_rx_ring_stats(mut pdev: *mut dp_pdev) {
    let mut dp_stats_str: [u8; 283] = { let mut __init: [u8; 283] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut buf: *mut u8 = (((&raw mut (dp_stats_str))) as *mut u8);
    let mut pos: u64 = (0 as u64);
    let mut buf_len: u64 = (((283 as i32)) as u64);
    let mut i: u8 = 0 as u8;
    { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"%s\0".as_ptr()) as *const u8), ((b"REO/msdus/bytes [\0".as_ptr()) as *mut u8))) as u64)); pos = __nv; __nv };
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num) != 0)) {
                continue '__kf_loop_1;
            }
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"%d %llu %llu, \0".as_ptr()) as *const u8), ((i) as i32), ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num, ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as u64)); pos = __nv; __nv };
        }
    }
    { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"%s\0".as_ptr()) as *const u8), ((b"]\0".as_ptr()) as *mut u8))) as u64)); pos = __nv; __nv };
    DP_PRINT_STATS(((b"%s\0".as_ptr()) as *const u8), (((&raw mut (dp_stats_str))) as *mut u8));
}

// source line 6514
#[inline(always)]
unsafe extern "C" fn dp_print_rx_err_stats(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) {
    let mut error_code: u8 = 0 as u8;
    DP_PRINT_STATS(((b"intra-bss EAPOL drops: %u\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).intrabss_eapol_drop);
    DP_PRINT_STATS(((b"mic errors %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).err).mic_err);
    DP_PRINT_STATS(((b"Invalid peer on rx path: %llu\0".as_ptr()) as *const u8), (((((*((*(pdev)).soc)).stats).rx).err).rx_invalid_peer).num);
    DP_PRINT_STATS(((b"sw_peer_id invalid %llu\0".as_ptr()) as *const u8), (((((*((*(pdev)).soc)).stats).rx).err).rx_invalid_peer_id).num);
    DP_PRINT_STATS(((b"packet_len invalid %llu\0".as_ptr()) as *const u8), (((((*((*(pdev)).soc)).stats).rx).err).rx_invalid_pkt_len).num);
    DP_PRINT_STATS(((b"sa or da idx invalid %u\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).invalid_sa_da_idx);
    DP_PRINT_STATS(((b"defrag peer uninit %u\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).defrag_peer_uninit);
    DP_PRINT_STATS(((b"pkts delivered no peer %u\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).pkt_delivered_no_peer);
    DP_PRINT_STATS(((b"RX invalid cookie: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).invalid_cookie);
    DP_PRINT_STATS(((b"RX stale cookie: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).stale_cookie);
    DP_PRINT_STATS(((b"2k jump delba sent: %u\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).rx_2k_jump_delba_sent);
    DP_PRINT_STATS(((b"2k jump msdu to stack: %u\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).rx_2k_jump_to_stack);
    DP_PRINT_STATS(((b"2k jump msdu drop: %u\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).rx_2k_jump_drop);
    DP_PRINT_STATS(((b"REO err oor msdu to stack %u\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).reo_err_oor_to_stack);
    DP_PRINT_STATS(((b"REO err oor msdu drop: %u\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).reo_err_oor_drop);
    DP_PRINT_STATS(((b"Rx err msdu rejected: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).rejected);
    DP_PRINT_STATS(((b"Rx raw frame dropped: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).raw_frm_drop);
    DP_PRINT_STATS(((b"Rx stale link desc cookie: %d\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).invalid_link_cookie);
    DP_PRINT_STATS(((b"Rx nbuf sanity fails: %d\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).nbuf_sanity_fail);
    DP_PRINT_STATS(((b"Rx refill duplicate link desc: %d\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).dup_refill_link_desc);
    DP_PRINT_STATS(((b"Rx ipa smmu map duplicate: %d\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).ipa_smmu_map_dup);
    DP_PRINT_STATS(((b"Rx ipa smmu unmap duplicate: %d\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).ipa_smmu_unmap_dup);
    DP_PRINT_STATS(((b"Rx ipa smmu unmap no pipes: %d\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).ipa_unmap_no_pipe);
    DP_PRINT_STATS(((b"PN-in-Dest error frame pn-check fail: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).pn_in_dest_check_fail);
    DP_PRINT_STATS(((b"Reo Statistics\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"near_full: %u \0".as_ptr()) as *const u8), (((*(soc)).stats).rx).near_full);
    DP_PRINT_STATS(((b"rbm error: %u msdus\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).invalid_rbm);
    DP_PRINT_STATS(((b"hal ring access fail: %u msdus\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).hal_ring_access_fail);
    DP_PRINT_STATS(((b"hal ring access full fail: %u msdus\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).rx).err).hal_ring_access_full_fail);
    {
        error_code = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = error_code; let __nv = (__old).wrapping_add(1); error_code = __nv; __old }; }
            if !(((((error_code) as i32)) < ((15 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut ((((*((*(pdev)).soc)).stats).rx).err).reo_error)) as *mut u32)).wrapping_offset((error_code) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            DP_PRINT_STATS(((b"Reo error number (%u): %u msdus\0".as_ptr()) as *const u8), ((error_code) as i32), (*((((&raw mut ((((*((*(pdev)).soc)).stats).rx).err).reo_error)) as *mut u32)).wrapping_offset((error_code) as isize)));
        }
    }
}

// source line 6596
unsafe extern "C" fn dp_print_assert_war_tx_stats(mut soc: *mut dp_soc) {
}

// source line 6637
unsafe extern "C" fn dp_print_tx_comp_stats(mut soc: *mut dp_soc) {
}

// source line 6642
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_soc_tx_stats(mut soc: *mut dp_soc) {
    let mut desc_pool_id: u8 = 0 as u8;
    let mut tx_desc_pool: *mut dp_tx_desc_pool_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_desc_pool_s);
    (((*(soc)).stats).tx).desc_in_use = (0 as u32);
    DP_PRINT_STATS(((b"SOC Tx Stats:\n\0".as_ptr()) as *const u8));
    {
        desc_pool_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = desc_pool_id; let __nv = (__old).wrapping_add(1); desc_pool_id = __nv; __old }; }
            if !(((((desc_pool_id) as i32)) < (wlan_cfg_get_num_tx_desc_pool((*(soc)).wlan_cfg_ctx)))) { break '__kf_loop_1; }
            tx_desc_pool = dp_get_tx_desc_pool(soc, desc_pool_id);
            { let __lp = ((&raw mut (((*(soc)).stats).tx).desc_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(tx_desc_pool)).num_allocated); *__lp = __nv; __nv };
            tx_desc_pool = dp_get_spcl_tx_desc_pool(soc, desc_pool_id);
            { let __lp = ((&raw mut (((*(soc)).stats).tx).desc_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(tx_desc_pool)).num_allocated); *__lp = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"Tx Descriptors In Use = %u\0".as_ptr()) as *const u8), (((*(soc)).stats).tx).desc_in_use);
    DP_PRINT_STATS(((b"Tx Invalid peer:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(soc)).stats).tx).tx_invalid_peer).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(soc)).stats).tx).tx_invalid_peer).bytes);
    DP_PRINT_STATS(((b"Packets dropped due to TCL ring full = %u %u %u %u\0".as_ptr()) as *const u8), (*((((&raw mut (((*(soc)).stats).tx).tcl_ring_full)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(soc)).stats).tx).tcl_ring_full)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((*(soc)).stats).tx).tcl_ring_full)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((*(soc)).stats).tx).tcl_ring_full)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"Tx invalid completion release = %u\0".as_ptr()) as *const u8), (((*(soc)).stats).tx).invalid_release_source);
    DP_PRINT_STATS(((b"TX invalid Desc from completion ring = %u\0".as_ptr()) as *const u8), (((*(soc)).stats).tx).invalid_tx_comp_desc);
    DP_PRINT_STATS(((b"Tx comp wbm internal error = %d : [%d %d %d %d]\0".as_ptr()) as *const u8), (*((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
    DP_PRINT_STATS(((b"Tx comp non wbm internal error = %d\0".as_ptr()) as *const u8), (((*(soc)).stats).tx).non_wbm_internal_err);
    DP_PRINT_STATS(((b"Tx comp loop pkt limit hit = %d\0".as_ptr()) as *const u8), (((*(soc)).stats).tx).tx_comp_loop_pkt_limit_hit);
    DP_PRINT_STATS(((b"Tx comp HP out of sync2 = %d\0".as_ptr()) as *const u8), (((*(soc)).stats).tx).hp_oos2);
    dp_print_tx_comp_stats(soc);
    dp_print_tx_ppeds_stats(soc);
    dp_print_assert_war_tx_stats(soc);
}

// source line 6696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_soc_interrupt_stats(mut soc: *mut dp_soc) {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut int_ctx_str: [u8; 512] = { let mut __init: [u8; 512] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = 0 as i32;
    let mut pos: i32 = 0 as i32;
    let mut buf_len: i32 = 0 as i32;
    let mut intr_stats: *mut dp_intr_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_intr_stats);
    buf = (((&raw mut (int_ctx_str))) as *mut u8);
    buf_len = (512 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((18 as i32)))) { break '__kf_loop_1; }
            pos = (0 as i32);
            qdf_mem_zero((((((&raw mut (int_ctx_str))) as *mut u8)) as *mut core::ffi::c_void), (((512u64)) as u32));
            intr_stats = (((&raw mut ((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).intr_stats)) as *mut dp_intr_stats);
            if (((!(((*(intr_stats)).num_masks) != 0))) && ((!(((*(intr_stats)).num_near_full_masks) != 0)))) {
                continue '__kf_loop_1;
            }
            { let __old = pos; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((pos) as isize), ((((buf_len).wrapping_sub(pos))) as u64), ((b"%2u[%3d] - Total:%u \0".as_ptr()) as *const u8), i, hif_get_int_ctx_irq_num((*(soc)).hif_handle, ((i) as u8)), (*(intr_stats)).num_masks)); pos = __nv; __nv };
            if (((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).tx_ring_mask) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(dp_fill_tx_interrupt_ctx_stats((((((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))) as *mut dp_intr), (buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)))); pos = __nv; __nv };
            }
            if (((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_ring_mask) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(dp_fill_rx_interrupt_ctx_stats((((((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))) as *mut dp_intr), (buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)))); pos = __nv; __nv };
            }
            if (((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_err_ring_mask) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((pos) as isize), ((((buf_len).wrapping_sub(pos))) as u64), ((b"reo_err:%u \0".as_ptr()) as *const u8), (*(intr_stats)).num_rx_err_ring_masks)); pos = __nv; __nv };
            }
            if (((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_wbm_rel_ring_mask) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((pos) as isize), ((((buf_len).wrapping_sub(pos))) as u64), ((b"wbm_rx_err:%u \0".as_ptr()) as *const u8), (*(intr_stats)).num_rx_wbm_rel_ring_masks)); pos = __nv; __nv };
            }
            if (((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rxdma2host_ring_mask) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((pos) as isize), ((((buf_len).wrapping_sub(pos))) as u64), ((b"rxdma2_host_err:%u \0".as_ptr()) as *const u8), (*(intr_stats)).num_rxdma2host_ring_masks)); pos = __nv; __nv };
            }
            if (((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_near_full_grp_1_mask) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((pos) as isize), ((((buf_len).wrapping_sub(pos))) as u64), ((b"rx_near_full_grp_1:%u \0".as_ptr()) as *const u8), (*(intr_stats)).num_near_full_masks)); pos = __nv; __nv };
            }
            if (((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).rx_near_full_grp_2_mask) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((pos) as isize), ((((buf_len).wrapping_sub(pos))) as u64), ((b"rx_near_full_grp_2:%u \0".as_ptr()) as *const u8), (*(intr_stats)).num_near_full_masks)); pos = __nv; __nv };
            }
            if (((*((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))).tx_ring_near_full_mask) != 0 {
                { let __old = pos; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((pos) as isize), ((((buf_len).wrapping_sub(pos))) as u64), ((b"tx_near_full:%u \0".as_ptr()) as *const u8), (*(intr_stats)).num_near_full_masks)); pos = __nv; __nv };
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %s\0".as_ptr()) as *const u8), ((b"dp_print_soc_interrupt_stats\0".as_ptr()) as *const u8), (((&raw mut (int_ctx_str))) as *mut u8));
        }
    }
}

// source line 6883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_ring_stats(mut pdev: *mut dp_pdev) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut i: u32 = 0 as u32;
    let mut mac_id: i32 = 0 as i32;
    let mut lmac_id: i32 = 0 as i32;
    if (hif_rtpm_get((((2 as i32)) as u8), (((5 as i32)) as u32))) != 0 {
        return;
    }
    dp_print_ce_ring_stats(pdev);
    dp_print_umac_ring_stats(pdev);
    if (dp_soc_features::__bf_get_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*((*(pdev)).soc)).features)) as *const dp_soc_features))) != 0 {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*((*(pdev)).soc)).num_rx_refill_buf_rings) as u32)))) { break '__kf_loop_1; }
                dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (((14 as i32)) as u32));
            }
        }
    } else {
        lmac_id = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, (0 as u32), (((*(pdev)).pdev_id) as u32));
        dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (((14 as i32)) as u32));
    }
    dp_print_ring_stat_from_hal((*(pdev)).soc, (((&raw mut (*((*(pdev)).soc)).rx_refill_buf_ring2)) as *mut dp_srng), (((14 as i32)) as u32));
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
            dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*(pdev)).rx_mac_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (((14 as i32)) as u32));
        }
    }
    {
        mac_id = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_status_rings_per_pdev) as i32)))) { break '__kf_loop_3; }
            lmac_id = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
            dp_print_mon_ring_stat_from_hal(pdev, ((lmac_id) as u8));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev) as u32)))) { break '__kf_loop_4; }
            lmac_id = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, i, (((*(pdev)).pdev_id) as u32));
            dp_print_ring_stat_from_hal((*(pdev)).soc, (((((((&raw mut (*((*(pdev)).soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (((15 as i32)) as u32));
        }
    }
    dp_print_txmon_ring_stat_from_hal(pdev);
    hif_rtpm_put((((4 as i32)) as u8), (((5 as i32)) as u32));
}

// source line 6954
#[inline(always)]
unsafe extern "C" fn dp_print_common_rates_info(mut pkt_type_array: *mut cdp_pkt_type) {
    let mut mcs: u8 = 0 as u8;
    let mut pkt_type: u8 = 0 as u8;
    DP_PRINT_STATS(((b"MSDU Count\0".as_ptr()) as *const u8));
    {
        pkt_type = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pkt_type; let __nv = (__old).wrapping_add(1); pkt_type = __nv; __old }; }
            if !(((((pkt_type) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            {
                mcs = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = mcs; let __nv = (__old).wrapping_add(1); mcs = __nv; __old }; }
                    if !(((((mcs) as i32)) < ((17 as i32)))) { break '__kf_loop_2; }
                    if (!((((*((((((((&raw const (cdp_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset((pkt_type) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).valid) != 0)) {
                        continue '__kf_loop_2;
                    }
                    DP_PRINT_STATS(((b"\t%s = %d\0".as_ptr()) as *const u8), (((&raw const ((*((((((((&raw const (cdp_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset((pkt_type) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).mcs_type)) as *const u8), (*((((&raw mut ((*(pkt_type_array).wrapping_offset((pkt_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((mcs) as isize)));
                }
            }
            DP_PRINT_STATS(((b"\n\0".as_ptr()) as *const u8));
        }
    }
}

// source line 6982
#[inline(always)]
unsafe extern "C" fn dp_print_common_ppdu_rates_info(mut pkt_type_array: *mut cdp_pkt_type, mut pkt_type: u32) {
    let mut mcs: u8 = 0 as u8;
    DP_PRINT_STATS(((b"PPDU Count\0".as_ptr()) as *const u8));
    {
        mcs = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mcs; let __nv = (__old).wrapping_add(1); mcs = __nv; __old }; }
            if !(((((mcs) as i32)) < ((17 as i32)))) { break '__kf_loop_1; }
            if ((pkt_type) == ((((4 as i32)) as u32))) {
                if (!((((*((((((((&raw const (dp_ppdu_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset(((0 as i32)) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).valid) != 0)) {
                    continue '__kf_loop_1;
                }
                DP_PRINT_STATS(((b"\t%s = %d\0".as_ptr()) as *const u8), (((&raw const ((*((((((((&raw const (dp_ppdu_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset(((0 as i32)) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).mcs_type)) as *const u8), (*((((&raw mut (*(pkt_type_array)).mcs_count)) as *mut u32)).wrapping_offset((mcs) as isize)));
            } else {
                if ((pkt_type) == ((((5 as i32)) as u32))) {
                    if (!((((*((((((((&raw const (dp_ppdu_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset(((1 as i32)) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).valid) != 0)) {
                        continue '__kf_loop_1;
                    }
                    DP_PRINT_STATS(((b"\t%s = %d\0".as_ptr()) as *const u8), (((&raw const ((*((((((((&raw const (dp_ppdu_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset(((1 as i32)) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).mcs_type)) as *const u8), (*((((&raw mut (*(pkt_type_array)).mcs_count)) as *mut u32)).wrapping_offset((mcs) as isize)));
                }
            }
        }
    }
    DP_PRINT_STATS(((b"\n\0".as_ptr()) as *const u8));
}

// source line 7037
#[inline(always)]
unsafe extern "C" fn dp_print_mu_be_ppdu_rates_info(mut pkt_type_array: *mut cdp_pkt_type) {
    let mut mcs: u8 = 0 as u8;
    let mut pkt_type: u8 = 0 as u8;
    DP_PRINT_STATS(((b"PPDU Count\0".as_ptr()) as *const u8));
    {
        pkt_type = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pkt_type; let __nv = (__old).wrapping_add(1); pkt_type = __nv; __old }; }
            if !(((((pkt_type) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            {
                mcs = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = mcs; let __nv = (__old).wrapping_add(1); mcs = __nv; __old }; }
                    if !(((((mcs) as i32)) < ((17 as i32)))) { break '__kf_loop_2; }
                    if (!((((*((((((((&raw const (dp_mu_be_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset((pkt_type) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).valid) != 0)) {
                        continue '__kf_loop_2;
                    }
                    DP_PRINT_STATS(((b"\t%s = %d\0".as_ptr()) as *const u8), (((&raw const ((*((((((((&raw const (dp_mu_be_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset((pkt_type) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).mcs_type)) as *const u8), (*((((&raw mut ((*(pkt_type_array).wrapping_offset((pkt_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((mcs) as isize)));
                }
            }
            DP_PRINT_STATS(((b"\n\0".as_ptr()) as *const u8));
        }
    }
}

// source line 7058
#[inline(always)]
unsafe extern "C" fn dp_print_mu_ppdu_rates_info(mut rx_mu: *mut cdp_rx_mu) {
    let mut mcs: u8 = 0 as u8;
    let mut pkt_type: u8 = 0 as u8;
    DP_PRINT_STATS(((b"PPDU Count\0".as_ptr()) as *const u8));
    {
        pkt_type = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pkt_type; let __nv = (__old).wrapping_add(1); pkt_type = __nv; __old }; }
            if !(((((pkt_type) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            {
                mcs = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = mcs; let __nv = (__old).wrapping_add(1); mcs = __nv; __old }; }
                    if !(((((mcs) as i32)) < ((17 as i32)))) { break '__kf_loop_2; }
                    if (!((((*((((((((&raw const (dp_mu_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset((pkt_type) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).valid) != 0)) {
                        continue '__kf_loop_2;
                    }
                    DP_PRINT_STATS(((b"\t%s = %d\0".as_ptr()) as *const u8), (((&raw const ((*((((((((&raw const (dp_mu_rate_string))) as *mut [cdp_rate_debug; 17])).wrapping_offset((pkt_type) as isize))) as *const cdp_rate_debug)).wrapping_offset((mcs) as isize))).mcs_type)) as *const u8), (*((((&raw mut (((*(rx_mu).wrapping_offset((pkt_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((mcs) as isize)));
                }
            }
            DP_PRINT_STATS(((b"\n\0".as_ptr()) as *const u8));
        }
    }
}

// source line 7078
#[inline(always)]
unsafe extern "C" fn dp_print_rx_bw_stats(mut pdev: *mut dp_pdev) {
    DP_PRINT_STATS(((b"BW Counts = 20MHz %d, 40MHz %d, 80MHz %d, 160MHz %d, 320MHz %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).rx).bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).bw)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
}

// source line 7086
#[inline(always)]
unsafe extern "C" fn dp_print_tx_bw_stats(mut pdev: *mut dp_pdev) {
    DP_PRINT_STATS(((b"BW Counts = 20MHz %d, 40MHz %d, 80MHz %d, 160MHz %d, 320MHz %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx).bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx).bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx).bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx).bw)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
}

// source line 7109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_rx_rates(mut vdev: *mut dp_vdev) {
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    let mut i: u8 = 0 as u8;
    let mut index: u8 = (0 as u8);
    let mut nss: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    DP_PRINT_STATS(((b"Rx Rate Info:\n\0".as_ptr()) as *const u8));
    dp_print_common_rates_info((((&raw mut (((*(pdev)).stats).rx).pkt_type)) as *mut cdp_pkt_type));
    index = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (nss))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((48 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).rx).nss)) as *mut u32)).wrapping_offset((i) as isize)))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"NSS(1-8) = %s\0".as_ptr()) as *const u8), (((&raw mut (nss))) as *mut u8));
    DP_PRINT_STATS(((b"SGI = 0.8us %d 0.4us %d 1.6us %d 3.2us %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).rx).sgi_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).sgi_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).sgi_count)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).sgi_count)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    dp_print_rx_bw_stats(pdev);
    DP_PRINT_STATS(((b"Reception Type =SU: %d MU_MIMO:%d MU_OFDMA:%d MU_OFDMA_MIMO:%d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).rx).reception_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).reception_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).reception_type)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).rx).reception_type)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"Aggregation:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Number of Msdu's Part of Ampdus = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx).ampdu_cnt);
    DP_PRINT_STATS(((b"Number of Msdu's With No Mpdu Level Aggregation : %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx).non_ampdu_cnt);
    DP_PRINT_STATS(((b"Number of Msdu's Part of Amsdu: %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx).amsdu_cnt);
    DP_PRINT_STATS(((b"Number of Msdu's With No Msdu Level Aggregation: %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx).non_amsdu_cnt);
}

// source line 7174
#[inline(always)]
unsafe extern "C" fn dp_print_tx_nss_stats(mut pdev: *mut dp_pdev) {
}

// source line 7179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_tx_rates(mut vdev: *mut dp_vdev) {
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    DP_PRINT_STATS(((b"Tx Rate Info:\n\0".as_ptr()) as *const u8));
    dp_print_common_rates_info((((&raw mut (((*(pdev)).stats).tx).pkt_type)) as *mut cdp_pkt_type));
    dp_print_tx_nss_stats(pdev);
    DP_PRINT_STATS(((b"SGI = 0.8us %d 0.4us %d 1.6us %d 3.2us %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).sgi_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx).sgi_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx).sgi_count)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx).sgi_count)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    dp_print_tx_bw_stats(pdev);
    DP_PRINT_STATS(((b"OFDMA = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).ofdma);
    DP_PRINT_STATS(((b"STBC = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).stbc);
    DP_PRINT_STATS(((b"LDPC = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).ldpc);
    DP_PRINT_STATS(((b"Retries = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).retries);
    DP_PRINT_STATS(((b"Last ack rssi = %d\n\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).last_ack_rssi);
    DP_PRINT_STATS(((b"Average ack rssi = %lu\n\0".as_ptr()) as *const u8), (if (({ let __a: u64 = (((((*(pdev)).stats).tx).avg_ack_rssi) as u64); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) >= ((128 as u64))) { { let __a: u64 = (((((((*(pdev)).stats).tx).avg_ack_rssi) as u64)).wrapping_add((255 as u64))); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: u64 = (((((*(pdev)).stats).tx).avg_ack_rssi) as u64); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } }));
    DP_PRINT_STATS(((b"Number of PPDU's with Punctured Preamble = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).pream_punct_cnt);
    DP_PRINT_STATS(((b"Aggregation:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Number of Msdu's Part of Ampdus = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).ampdu_cnt);
    DP_PRINT_STATS(((b"Number of Msdu's With No Mpdu Level Aggregation : %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).non_ampdu_cnt);
    DP_PRINT_STATS(((b"Number of Msdu's Part of Amsdu = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).amsdu_cnt);
    DP_PRINT_STATS(((b"Number of Msdu's With No Msdu Level Aggregation = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).non_amsdu_cnt);
}

// source line 7224
unsafe extern "C" fn dp_print_nss(mut nss: *mut u8, mut pnss: *mut u32, mut ss_count: u32) {
    let mut index: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    index = (0 as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ss_count))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf(((((nss).wrapping_offset((index) as isize))) as *mut u8), (((((((48 as i32)) as u32)).wrapping_sub(index))) as u64), ((b" %d\0".as_ptr()) as *const u8), (*((pnss).wrapping_offset((((i) as i32)) as isize))))) as u32)); index = __nv; __nv };
        }
    }
}

// source line 7318
unsafe extern "C" fn dp_print_jitter_stats(mut peer: *mut dp_peer, mut pdev: *mut dp_pdev) {
}

// source line 7572
#[inline(always)]
unsafe extern "C" fn dp_peer_print_tx_delay_stats(mut pdev: *mut dp_pdev, mut peer: *mut dp_peer) {
}

// source line 7577
#[inline(always)]
unsafe extern "C" fn dp_peer_print_rx_delay_stats(mut pdev: *mut dp_pdev, mut peer: *mut dp_peer) {
}

// source line 7584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_peer_txrx_stats_be(mut peer_stats: *mut cdp_peer_stats, mut stats_type: u32) {
    let mut i: u8 = 0 as u8;
    if ((stats_type) == ((0 as u32))) {
        DP_PRINT_STATS(((b"BW Counts = 20MHZ %d 40MHZ %d 80MHZ %d 160MHZ %d 320MHZ %d\n\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)));
        DP_PRINT_STATS(((b"Punctured BW Counts = NO_PUNC %d 20MHz %d 40MHz %d 80MHz %d 120MHz %d\n\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
        DP_PRINT_STATS(((b"RU Locations\0".as_ptr()) as *const u8));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
                DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset((i) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried);
            }
        }
        dp_print_common_ppdu_rates_info((((&raw mut ((*(peer_stats)).tx).su_be_ppdu_cnt)) as *mut cdp_pkt_type), (((5 as i32)) as u32));
        dp_print_mu_be_ppdu_rates_info((((((((&raw mut ((*(peer_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset(((0 as i32)) as isize))) as *mut cdp_pkt_type));
    } else {
        DP_PRINT_STATS(((b"BW Counts = 20MHZ %d 40MHZ %d 80MHZ %d 160MHZ %d 320MHZ %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)));
        DP_PRINT_STATS(((b"Punctured BW Counts = NO_PUNC %d 20MHz %d 40MHz %d 80MHz %d 120MHz %d\n\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
        dp_print_common_ppdu_rates_info((((&raw mut ((*(peer_stats)).rx).su_be_ppdu_cnt)) as *mut cdp_pkt_type), (((5 as i32)) as u32));
        dp_print_mu_be_ppdu_rates_info((((((((&raw mut ((*(peer_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset(((0 as i32)) as isize))) as *mut cdp_pkt_type));
    }
}

// source line 7638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_peer_txrx_stats_li(mut peer_stats: *mut cdp_peer_stats, mut stats_type: u32) {
    if ((stats_type) == ((0 as u32))) {
        DP_PRINT_STATS(((b"BW Counts = 20MHZ %d 40MHZ %d 80MHZ %d 160MHZ %d\n\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
        DP_PRINT_STATS(((b"RU Locations\0".as_ptr()) as *const u8));
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((0 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((1 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((3 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((5 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((5 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((5 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((5 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((6 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((6 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((6 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((6 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((8 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((8 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((8 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((8 as i32)) as isize))).mpdu_tried);
    } else {
        DP_PRINT_STATS(((b"BW Counts = 20MHZ %d 40MHZ %d 80MHZ %d 160MHZ %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    }
}

// source line 7687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_peer_txrx_stats_rh(mut peer_stats: *mut cdp_peer_stats, mut stats_type: u32) {
    if ((stats_type) == ((0 as u32))) {
        DP_PRINT_STATS(((b"BW Counts = 20MHZ %d 40MHZ %d 80MHZ %d 160MHZ %d\n\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
        DP_PRINT_STATS(((b"RU Locations\0".as_ptr()) as *const u8));
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((0 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((1 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((3 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((5 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((5 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((5 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((5 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((6 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((6 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((6 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((6 as i32)) as isize))).mpdu_tried);
        DP_PRINT_STATS(((b"%s: MSDUs Success = %d MPDUs Success = %d MPDUs Tried = %d\0".as_ptr()) as *const u8), ((*((((&raw const (cdp_ru_string))) as *const cdp_ru_debug)).wrapping_offset(((8 as i32)) as isize))).ru_type, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((8 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((8 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset(((8 as i32)) as isize))).mpdu_tried);
    } else {
        DP_PRINT_STATS(((b"BW Counts = 20MHZ %d 40MHZ %d 80MHZ %d 160MHZ %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    }
}

// source line 7786
#[inline(always)]
unsafe extern "C" fn dp_peer_print_reo_qref_table(mut peer: *mut dp_peer) {
}

// source line 7941
#[inline(always)]
unsafe extern "C" fn dp_peer_print_rx_protocol_stats(mut rx: *mut cdp_rx_stats) {
}

// source line 7946
#[inline(always)]
unsafe extern "C" fn dp_pdev_print_rx_err_protocol_stats(mut pdev: *mut dp_pdev) {
}

// source line 7951
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_peer_stats(mut peer: *mut dp_peer, mut peer_stats: *mut cdp_peer_stats) {
    let mut i: u8 = 0 as u8;
    let mut index: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut nss: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut mu_group_id: [u8; 96] = core::mem::zeroed::<[u8; 96]>();
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut pnss: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rx_mu_type: u32 = 0 as u32;
    let mut rx_mu: *mut cdp_rx_mu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_rx_mu);
    pdev = (*((*(peer)).vdev)).pdev;
    DP_PRINT_STATS(((b"Node Tx Stats:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Total Packet Completions = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).comp_pkt).num);
    DP_PRINT_STATS(((b"Total Bytes Completions = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).comp_pkt).bytes);
    DP_PRINT_STATS(((b"Success Packets = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).tx_success).num);
    DP_PRINT_STATS(((b"Success Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).tx_success).bytes);
    DP_PRINT_STATS(((b"Success Packets in TWT Session = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).tx_success_twt).num);
    DP_PRINT_STATS(((b"Success Bytes in TWT Session = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).tx_success_twt).bytes);
    DP_PRINT_STATS(((b"Unicast Success Packets = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).ucast).num);
    DP_PRINT_STATS(((b"Unicast Success Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).ucast).bytes);
    DP_PRINT_STATS(((b"Multicast Success Packets = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).mcast).num);
    DP_PRINT_STATS(((b"Multicast Success Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).mcast).bytes);
    DP_PRINT_STATS(((b"Broadcast Success Packets = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).bcast).num);
    DP_PRINT_STATS(((b"Broadcast Success Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).bcast).bytes);
    DP_PRINT_STATS(((b"Packets Successfully Sent after one or more retry = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).retry_count);
    DP_PRINT_STATS(((b"Total msdu Packets retries = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).total_msdu_retries);
    DP_PRINT_STATS(((b"Packets Successfully Sent after more than one retry = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).multiple_retry_count);
    DP_PRINT_STATS(((b"Packets Failed = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_failed);
    DP_PRINT_STATS(((b"Packets Failed due to retry threshold breach = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).failed_retry_count);
    DP_PRINT_STATS(((b"mpdu Packets Retries = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).mpdu_retries);
    DP_PRINT_STATS(((b"Total mpdu packets retries = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).total_mpdu_retries);
    DP_PRINT_STATS(((b"Packets In OFDMA = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).ofdma);
    DP_PRINT_STATS(((b"Packets In STBC = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).stbc);
    DP_PRINT_STATS(((b"Packets In LDPC = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).ldpc);
    DP_PRINT_STATS(((b"Packet Retries = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).retries);
    DP_PRINT_STATS(((b"MSDU's Part of AMSDU = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).amsdu_cnt);
    DP_PRINT_STATS(((b"Msdu's As Part of Ampdu = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).non_ampdu_cnt);
    DP_PRINT_STATS(((b"Msdu's As Ampdu = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).ampdu_cnt);
    DP_PRINT_STATS(((b"Last Packet RSSI = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).last_ack_rssi);
    DP_PRINT_STATS(((b"Average Packet RSSI = %lu\0".as_ptr()) as *const u8), (if (({ let __a: u64 = ((((*(peer_stats)).tx).avg_ack_rssi) as u64); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) >= ((128 as u64))) { { let __a: u64 = ((((((*(peer_stats)).tx).avg_ack_rssi) as u64)).wrapping_add((255 as u64))); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: u64 = ((((*(peer_stats)).tx).avg_ack_rssi) as u64); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } }));
    DP_PRINT_STATS(((b"Dropped At FW: Removed Pkts = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).tx).dropped).fw_rem).num);
    DP_PRINT_STATS(((b"Release source not TQM = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).release_src_not_tqm);
    if ((!(pdev).is_null()) && ((!((wlan_cfg_get_dp_pdev_nss_enabled((*(pdev)).wlan_cfg_ctx)) != 0)))) {
        DP_PRINT_STATS(((b"Dropped At FW: Removed bytes = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).tx).dropped).fw_rem).bytes);
    }
    DP_PRINT_STATS(((b"Dropped At FW: Removed transmitted = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).tx).dropped).fw_rem_tx).num);
    DP_PRINT_STATS(((b"Dropped At FW: Removed Untransmitted = %d\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_rem_notx);
    DP_PRINT_STATS(((b"Dropped At FW: removed untransmitted fw_reason1 = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_reason1);
    DP_PRINT_STATS(((b"Dropped At FW: removed untransmitted fw_reason2 = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_reason2);
    DP_PRINT_STATS(((b"Dropped At FW: removed untransmitted fw_reason3 = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_reason3);
    DP_PRINT_STATS(((b"Dropped At FW:removed untransmitted disable queue = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_rem_queue_disable);
    DP_PRINT_STATS(((b"Dropped At FW: removed untransmitted no match = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_rem_no_match);
    DP_PRINT_STATS(((b"Dropped due to HW threshold criteria = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).drop_threshold);
    DP_PRINT_STATS(((b"Dropped due Link desc not available drop in HW = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).drop_link_desc_na);
    DP_PRINT_STATS(((b"Drop bit set or invalid flow = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).invalid_drop);
    DP_PRINT_STATS(((b"MCAST vdev drop in HW = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).mcast_vdev_drop);
    DP_PRINT_STATS(((b"Dropped : Age Out = %d\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).age_out);
    DP_PRINT_STATS(((b"Dropped : Invalid Reason = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).invalid_rr);
    DP_PRINT_STATS(((b"NAWDS : \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Nawds multicast Drop Tx Packet = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).nawds_mcast_drop);
    DP_PRINT_STATS(((b"\tNawds multicast  Tx Packet Count = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).nawds_mcast).num);
    DP_PRINT_STATS(((b"\tNawds multicast  Tx Packet Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).nawds_mcast).bytes);
    DP_PRINT_STATS(((b"PPDU's = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_ppdus);
    DP_PRINT_STATS(((b"Number of PPDU's with Punctured Preamble = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).pream_punct_cnt);
    DP_PRINT_STATS(((b"MPDU's Successful = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_mpdus_success);
    DP_PRINT_STATS(((b"MPDU's Tried = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_mpdus_tried);
    DP_PRINT_STATS(((b"Rate Info:\0".as_ptr()) as *const u8));
    dp_print_common_rates_info((((&raw mut ((*(peer_stats)).tx).pkt_type)) as *mut cdp_pkt_type));
    DP_PRINT_STATS(((b"SGI = 0.8us %d 0.4us %d 1.6us %d 3.2us %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"Wireless Mutlimedia \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\t Best effort = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Background= %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Video = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Voice = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"Excess Retries per AC \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\t Best effort = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Background= %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Video = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Voice = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    pnss = (((((((&raw mut ((*(peer_stats)).tx).nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    dp_print_nss((((&raw mut (nss))) as *mut u8), pnss, (((8 as i32)) as u32));
    DP_PRINT_STATS(((b"NSS(1-8) = %s\0".as_ptr()) as *const u8), (((&raw mut (nss))) as *mut u8));
    DP_PRINT_STATS(((b"Transmit Type :\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"MSDUs Success: SU %d, MU_MIMO %d, MU_OFDMA %d, MU_MIMO_OFDMA %d\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((2 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).num_msdu);
    DP_PRINT_STATS(((b"MPDUs Success: SU %d, MU_MIMO %d, MU_OFDMA %d, MU_MIMO_OFDMA %d\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((2 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).num_mpdu);
    DP_PRINT_STATS(((b"MPDUs Tried: SU %d, MU_MIMO %d, MU_OFDMA %d, MU_MIMO_OFDMA %d\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).mpdu_tried, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).mpdu_tried, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((2 as i32)) as isize))).mpdu_tried, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).mpdu_tried);
    {
        i = (0 as u8);
        '__kf_loop_1: while ((((i) as i32)) < ((64 as i32))) {
            index = (0 as u32);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) < ((((16 as i32)) as u32)))) && (((((i) as i32)) < ((64 as i32)))))) { break '__kf_loop_2; }
                    { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (mu_group_id))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((((96 as i32)) as u32)).wrapping_sub(index))) as u64), ((b" %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize)))) as u32)); index = __nv; __nv };
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                }
            }
            DP_PRINT_STATS(((b"User position list for GID %02d->%d: [%s]\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_sub((16 as i32))), ((((i) as i32)).wrapping_sub((1 as i32))), (((&raw mut (mu_group_id))) as *mut u8));
        }
    }
    DP_PRINT_STATS(((b"Last Packet RU index [%d], Size [%d]\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).ru_start, ((*(peer_stats)).tx).ru_tones);
    DP_PRINT_STATS(((b"Aggregation:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Number of Msdu's Part of Amsdu = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).amsdu_cnt);
    DP_PRINT_STATS(((b"Number of Msdu's With No Msdu Level Aggregation = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).non_amsdu_cnt);
    DP_PRINT_STATS(((b"Bytes and Packets transmitted  in last one sec:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tBytes transmitted in last sec: %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_byte_rate);
    DP_PRINT_STATS(((b"\tData transmitted in last sec: %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_data_rate);
    DP_PRINT_STATS(((b"EAPOL Tx comp Success = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"EAPOL Tx comp Failures:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tFail reason:DROP = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:TTL = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:REINJECT = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:INSPECT = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:MEC NOTIFY = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:VDEVID MISMATCH = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((6 as i32)) as isize)));
    DP_PRINT_STATS(((b"Rekey EAPOL Tx comp Success = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"Rekey EAPOL Tx comp Failures:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tFail reason:DROP = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:TTL = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:REINJECT = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:INSPECT = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:MEC NOTIFY = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:VDEVID MISMATCH = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((6 as i32)) as isize)));
    if ((!(pdev).is_null()) && ((((*((*(pdev)).soc)).arch_ops).txrx_print_peer_stats).is_some())) {
        ((((*((*(pdev)).soc)).arch_ops).txrx_print_peer_stats).unwrap_unchecked())(peer_stats, (0 as u32));
    }
    DP_PRINT_STATS(((b"Tx PPDU Duration: %llu\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_ppdu_duration);
    if (!((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())))) {
        dp_print_jitter_stats(peer, pdev);
        dp_peer_print_tx_delay_stats(pdev, peer);
    }
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        DP_PRINT_STATS(((b"TX Invalid Link ID Packet Count = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).inval_link_id_pkt_cnt);
    }
    DP_PRINT_STATS(((b"Node Rx Stats:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Packets Sent To Stack = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).rx_success).num);
    DP_PRINT_STATS(((b"Bytes Sent To Stack = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).rx_success).bytes);
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_3; }
            DP_PRINT_STATS(((b"Ring Id = %d\0".as_ptr()) as *const u8), ((i) as i32));
            DP_PRINT_STATS(((b"\tPackets Received = %llu\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num);
            DP_PRINT_STATS(((b"\tBytes Received = %llu\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes);
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_4; }
            DP_PRINT_STATS(((b"Packets Received on lmac[%d] = %llu ( %llu )\0".as_ptr()) as *const u8), ((i) as i32), ((*((((&raw mut ((*(peer_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num, ((*((((&raw mut ((*(peer_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes);
        }
    }
    DP_PRINT_STATS(((b"Unicast Packets Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).unicast).num);
    DP_PRINT_STATS(((b"Unicast Bytes Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).unicast).bytes);
    DP_PRINT_STATS(((b"Multicast Packets Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).multicast).num);
    DP_PRINT_STATS(((b"Multicast Bytes Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).multicast).bytes);
    DP_PRINT_STATS(((b"Broadcast Packets Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).bcast).num);
    DP_PRINT_STATS(((b"Broadcast Bytes Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).bcast).bytes);
    DP_PRINT_STATS(((b"Packets Sent To Stack in TWT Session = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).to_stack_twt).num);
    DP_PRINT_STATS(((b"Bytes Sent To Stack in TWT Session = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).to_stack_twt).bytes);
    DP_PRINT_STATS(((b"Intra BSS Packets Received = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).rx).intra_bss).pkts).num);
    DP_PRINT_STATS(((b"Intra BSS Bytes Received = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).rx).intra_bss).pkts).bytes);
    DP_PRINT_STATS(((b"Intra BSS Packets Failed = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).rx).intra_bss).fail).num);
    DP_PRINT_STATS(((b"Intra BSS Bytes Failed = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).rx).intra_bss).fail).bytes);
    DP_PRINT_STATS(((b"Intra BSS MDNS Packets Not Forwarded  = %d\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).intra_bss).mdns_no_fwd);
    DP_PRINT_STATS(((b"Raw Packets Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).raw).num);
    DP_PRINT_STATS(((b"Raw Bytes Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).raw).bytes);
    DP_PRINT_STATS(((b"Errors: MIC Errors = %d\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).mic_err);
    DP_PRINT_STATS(((b"Errors: Decryption Errors = %d\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).decrypt_err);
    DP_PRINT_STATS(((b"Errors: PN Errors = %d\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).pn_err);
    DP_PRINT_STATS(((b"Errors: OOR Errors = %d\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).oor_err);
    DP_PRINT_STATS(((b"Errors: 2k Jump Errors = %d\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).jump_2k_err);
    DP_PRINT_STATS(((b"Errors: RXDMA Wifi Parse Errors = %d\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).rxdma_wifi_parse_err);
    DP_PRINT_STATS(((b"Msdu's Received As Part of Ampdu = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).non_ampdu_cnt);
    DP_PRINT_STATS(((b"Msdu's Received As Ampdu = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).ampdu_cnt);
    DP_PRINT_STATS(((b"Msdu's Received Not Part of Amsdu's = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).non_amsdu_cnt);
    DP_PRINT_STATS(((b"MSDUs Received As Part of Amsdu = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).amsdu_cnt);
    DP_PRINT_STATS(((b"MSDU Rx Retries= %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_retries);
    DP_PRINT_STATS(((b"MPDU Rx Retries= %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).mpdu_retry_cnt);
    DP_PRINT_STATS(((b"NAWDS : \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tNawds multicast Drop Rx Packet = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).nawds_mcast_drop);
    DP_PRINT_STATS(((b" 3address multicast Drop Rx Packet = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).mcast_3addr_drop);
    DP_PRINT_STATS(((b"SGI = 0.8us %d 0.4us %d 1.6us %d 3.2us %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"Wireless Mutlimedia \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\t Best effort = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Background= %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Video = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Voice = %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b" Total Rx PPDU Count = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_ppdus);
    DP_PRINT_STATS(((b" Total Rx MPDU Count = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_mpdus);
    DP_PRINT_STATS(((b"MSDU Reception Type\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"SU %d MU_MIMO %d MU_OFDMA %d MU_OFDMA_MIMO %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"PPDU Reception Type\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"SU %d MU_MIMO %d MU_OFDMA %d MU_OFDMA_MIMO %d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    dp_print_common_rates_info((((&raw mut ((*(peer_stats)).rx).pkt_type)) as *mut cdp_pkt_type));
    dp_print_common_ppdu_rates_info((((&raw mut ((*(peer_stats)).rx).su_ax_ppdu_cnt)) as *mut cdp_pkt_type), (((4 as i32)) as u32));
    dp_print_mu_ppdu_rates_info((((((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset(((0 as i32)) as isize))) as *mut cdp_rx_mu));
    pnss = (((((((&raw mut ((*(peer_stats)).rx).nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    dp_print_nss((((&raw mut (nss))) as *mut u8), pnss, (((8 as i32)) as u32));
    DP_PRINT_STATS(((b"MSDU Count\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tNSS(1-8) = %s\0".as_ptr()) as *const u8), (((&raw mut (nss))) as *mut u8));
    DP_PRINT_STATS(((b"reception mode SU\0".as_ptr()) as *const u8));
    pnss = (((((((&raw mut ((*(peer_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    dp_print_nss((((&raw mut (nss))) as *mut u8), pnss, (((8 as i32)) as u32));
    DP_PRINT_STATS(((b"\tPPDU Count\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tNSS(1-8) = %s\0".as_ptr()) as *const u8), (((&raw mut (nss))) as *mut u8));
    DP_PRINT_STATS(((b"\tMPDU OK = %d, MPDU Fail = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).mpdu_cnt_fcs_ok, ((*(peer_stats)).rx).mpdu_cnt_fcs_err);
    {
        rx_mu_type = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = rx_mu_type; let __nv = (__old).wrapping_add(1); rx_mu_type = __nv; __old }; }
            if !(((rx_mu_type) < ((((2 as i32)) as u32)))) { break '__kf_loop_5; }
            DP_PRINT_STATS(((b"reception mode %s\0".as_ptr()) as *const u8), (*((((&raw mut (mu_reception_mode))) as *mut *const u8)).wrapping_offset((rx_mu_type) as isize)));
            rx_mu = (((((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((rx_mu_type) as isize))) as *mut cdp_rx_mu);
            pnss = (((((((&raw mut (*(rx_mu)).ppdu_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
            dp_print_nss((((&raw mut (nss))) as *mut u8), pnss, (((8 as i32)) as u32));
            DP_PRINT_STATS(((b"\tPPDU Count\0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"\tNSS(1-8) = %s\0".as_ptr()) as *const u8), (((&raw mut (nss))) as *mut u8));
            DP_PRINT_STATS(((b"\tMPDU OK = %d, MPDU Fail = %d\0".as_ptr()) as *const u8), (*(rx_mu)).mpdu_cnt_fcs_ok, (*(rx_mu)).mpdu_cnt_fcs_err);
        }
    }
    DP_PRINT_STATS(((b"Aggregation:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tMsdu's Part of Ampdu = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).ampdu_cnt);
    DP_PRINT_STATS(((b"\tMsdu's With No Mpdu Level Aggregation = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).non_ampdu_cnt);
    DP_PRINT_STATS(((b"\tMsdu's Part of Amsdu = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).amsdu_cnt);
    DP_PRINT_STATS(((b"\tMsdu's With No Msdu Level Aggregation = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).non_amsdu_cnt);
    DP_PRINT_STATS(((b"Bytes and Packets received in last one sec:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tBytes received in last sec: %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_byte_rate);
    DP_PRINT_STATS(((b"\tData received in last sec: %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_data_rate);
    DP_PRINT_STATS(((b"MEC Packet Drop = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).mec_drop).num);
    DP_PRINT_STATS(((b"MEC Byte Drop = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).mec_drop).bytes);
    DP_PRINT_STATS(((b"Multipass Rx Packet Drop = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).multipass_rx_pkt_drop);
    DP_PRINT_STATS(((b"Peer Unauth Rx Packet Drop = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).peer_unauth_rx_pkt_drop);
    DP_PRINT_STATS(((b"Policy Check Rx Packet Drop = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).policy_check_drop);
    if ((!(pdev).is_null()) && ((((*((*(pdev)).soc)).arch_ops).txrx_print_peer_stats).is_some())) {
        ((((*((*(pdev)).soc)).arch_ops).txrx_print_peer_stats).unwrap_unchecked())(peer_stats, (((1 as i32)) as u32));
    }
    DP_PRINT_STATS(((b"Rx PPDU Duration: %llu\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_ppdu_duration);
    if (!((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())))) {
        dp_peer_print_rx_delay_stats(pdev, peer);
    }
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        DP_PRINT_STATS(((b"RX Invalid Link ID Packet Count = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).inval_link_id_pkt_cnt);
    }
    if ((!(pdev).is_null()) && ((((wlan_cfg_get_dp_proto_stats((*((*(pdev)).soc)).wlan_cfg_ctx)) as i32)) != 0)) {
        dp_peer_print_rx_protocol_stats((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats));
    }
    dp_peer_print_reo_qref_table(peer);
}

// source line 8388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_per_ring_stats(mut soc: *mut dp_soc) {
    let mut ring: u8 = 0 as u8;
    let mut core: u16 = 0 as u16;
    let mut total_packets: u64 = 0 as u64;
    DP_PRINT_STATS(((b"Rx packets per ring:\0".as_ptr()) as *const u8));
    {
        ring = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ring; let __nv = (__old).wrapping_add(1); ring = __nv; __old }; }
            if !(((((ring) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            total_packets = (0 as u64);
            DP_PRINT_STATS(((b"Packets on ring %u:\0".as_ptr()) as *const u8), ((ring) as i32));
            {
                core = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = core; let __nv = (__old).wrapping_add(1); core = __nv; __old }; }
                    if !(((((core) as u32)) < (num_possible_cpus()))) { break '__kf_loop_2; }
                    if (!(((*((((((((&raw mut (((*(soc)).stats).rx).ring_packets)) as *mut [u64; 8])).wrapping_offset((core) as isize))) as *mut u64)).wrapping_offset((ring) as isize))) != 0)) {
                        continue '__kf_loop_2;
                    }
                    DP_PRINT_STATS(((b"Packets arriving on core %u: %llu\0".as_ptr()) as *const u8), ((core) as i32), (*((((((((&raw mut (((*(soc)).stats).rx).ring_packets)) as *mut [u64; 8])).wrapping_offset((core) as isize))) as *mut u64)).wrapping_offset((ring) as isize)));
                    { let __old = total_packets; let __nv = __old.wrapping_add((*((((((((&raw mut (((*(soc)).stats).rx).ring_packets)) as *mut [u64; 8])).wrapping_offset((core) as isize))) as *mut u64)).wrapping_offset((ring) as isize))); total_packets = __nv; __nv };
                }
            }
            DP_PRINT_STATS(((b"Total packets on ring %u: %llu\0".as_ptr()) as *const u8), ((ring) as i32), total_packets);
        }
    }
}

// source line 8411
unsafe extern "C" fn dp_pdev_print_tx_rx_rates(mut pdev: *mut dp_pdev) {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut vdev_array: *mut *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_vdev);
    let mut index: i32 = (0 as i32);
    let mut num_vdev: i32 = (0 as i32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_pdev_print_tx_rx_rates\0".as_ptr()) as *const u8));
        return;
    }
    vdev_array = ((__qdf_mem_malloc((48 as u64), ((b"dp_pdev_print_tx_rx_rates\0".as_ptr()) as *const u8), (((8423 as i32)) as u32))) as *mut *mut dp_vdev);
    if (!(!(vdev_array).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_pdev_print_tx_rx_rates\0".as_ptr()) as *const u8));
    {
        vdev = (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_vdev = ((*(vdev)).vdev_list_elem).tqe_next; vdev = __v; __v }; }
            if !(!(vdev).is_null()) { break '__kf_loop_1; }
            if (dp_vdev_get_ref((*(pdev)).soc, vdev, (((8 as i32)) as u32))) != 0 {
                continue '__kf_loop_1;
            }
            (*(vdev_array).wrapping_offset((index) as isize)) = vdev;
            index = ((index).wrapping_add((1 as i32)));
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
    num_vdev = index;
    {
        index = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (num_vdev))) { break '__kf_loop_2; }
            vdev = (*(vdev_array).wrapping_offset((index) as isize));
            dp_print_rx_rates(vdev);
            dp_print_tx_rates(vdev);
            dp_vdev_unref_delete((*(pdev)).soc, vdev, (((8 as i32)) as u32));
        }
    }
    __qdf_mem_free(((vdev_array) as *mut core::ffi::c_void));
}

// source line 8447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_path_stats(mut soc: *mut dp_soc) {
    let mut error_code: u8 = 0 as u8;
    let mut loop_pdev: u8 = 0 as u8;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut i: u8 = 0 as u8;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pos: u64 = 0 as u64;
    let mut buf_len: u64 = 0 as u64;
    let mut dp_stats_str: [u8; 283] = { let mut __init: [u8; 283] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid access\0".as_ptr()) as *const u8), ((b"dp_txrx_path_stats\0".as_ptr()) as *const u8));
        return;
    }
    {
        loop_pdev = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = loop_pdev; let __nv = (__old).wrapping_add(1); loop_pdev = __nv; __old }; }
            if !(((((loop_pdev) as i32)) < ((((*(soc)).pdev_count) as i32)))) { break '__kf_loop_1; }
            pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((loop_pdev) as isize));
            dp_aggregate_pdev_stats(pdev);
            DP_PRINT_STATS(((b"Tx path Statistics:\0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"from stack: %llu msdus (%llu bytes)\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).rcvd).num, ((((*(pdev)).stats).tx_i).rcvd).bytes);
            DP_PRINT_STATS(((b"processed from host: %llu msdus (%llu bytes)\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).processed).num, ((((*(pdev)).stats).tx_i).processed).bytes);
            DP_PRINT_STATS(((b"successfully transmitted: %llu msdus (%llu bytes)\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).tx_success).num, ((((*(pdev)).stats).tx).tx_success).bytes);
            dp_print_tx_ring_stats(soc);
            DP_PRINT_STATS(((b"Invalid release source: %u\0".as_ptr()) as *const u8), (((*(soc)).stats).tx).invalid_release_source);
            DP_PRINT_STATS(((b"Invalid TX desc from completion ring: %u\0".as_ptr()) as *const u8), (((*(soc)).stats).tx).invalid_tx_comp_desc);
            DP_PRINT_STATS(((b"Dropped in host:\0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"Total packets dropped: %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).dropped).dropped_pkt).num);
            DP_PRINT_STATS(((b"Descriptor not available: %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).dropped).desc_na).num);
            DP_PRINT_STATS(((b"Ring full: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).ring_full);
            DP_PRINT_STATS(((b"Enqueue fail: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).enqueue_fail);
            DP_PRINT_STATS(((b"Pkt dropped in vdev-id check: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).fail_per_pkt_vdev_id_check);
            DP_PRINT_STATS(((b"DMA Error: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).dma_error);
            DP_PRINT_STATS(((b"Drop Ingress: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).drop_ingress);
            DP_PRINT_STATS(((b"Resources full: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).res_full);
            DP_PRINT_STATS(((b"Headroom insufficient: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).headroom_insufficient);
            DP_PRINT_STATS(((b"Invalid peer id in exception path: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).invalid_peer_id_in_exc_path);
            DP_PRINT_STATS(((b"Tx Mcast Drop: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).tx_mcast_drop);
            DP_PRINT_STATS(((b"FW2WBM Tx Drop: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).fw2wbm_tx_drop);
            DP_PRINT_STATS(((b"Dropped in hardware:\0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"total packets dropped: %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).tx_failed);
            DP_PRINT_STATS(((b"mpdu age out: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).age_out);
            DP_PRINT_STATS(((b"firmware removed packets: %llu (%llu bytes)\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx).dropped).fw_rem).num, (((((*(pdev)).stats).tx).dropped).fw_rem).bytes);
            DP_PRINT_STATS(((b"firmware removed tx: %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx).dropped).fw_rem_tx).num);
            DP_PRINT_STATS(((b"firmware removed notx %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).fw_rem_notx);
            DP_PRINT_STATS(((b"Invalid peer on tx path: %llu\0".as_ptr()) as *const u8), ((((*((*(pdev)).soc)).stats).tx).tx_invalid_peer).num);
            DP_PRINT_STATS(((b"Tx desc freed in non-completion path: %u\0".as_ptr()) as *const u8), (((*((*(pdev)).soc)).stats).tx).tx_comp_exception);
            DP_PRINT_STATS(((b"Tx desc duplicate: %u\0".as_ptr()) as *const u8), (((*((*(pdev)).soc)).stats).tx).tx_desc_duplicate);
            DP_PRINT_STATS(((b"Tx desc unused: %u\0".as_ptr()) as *const u8), (((*((*(pdev)).soc)).stats).tx).tx_desc_unused);
            DP_PRINT_STATS(((b"Tx desc when pdev is down: %u\0".as_ptr()) as *const u8), (((*((*(pdev)).soc)).stats).tx).tx_desc_pdev_down);
            DP_PRINT_STATS(((b"Tx desc force freed: %u\0".as_ptr()) as *const u8), (((*((*(pdev)).soc)).stats).tx).tx_comp_force_freed);
            DP_PRINT_STATS(((b"SW tso pkt cnt: %u\0".as_ptr()) as *const u8), (((*((*(pdev)).soc)).stats).tx).sw_tso_pkts);
            DP_PRINT_STATS(((b"SW tso fail cnt: %u\0".as_ptr()) as *const u8), (((*((*(pdev)).soc)).stats).tx).sw_tso_fail);
            buf = (((&raw mut (dp_stats_str))) as *mut u8);
            buf_len = (((283 as i32)) as u64);
            pos = (0 as u64);
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"%s\0".as_ptr()) as *const u8), ((b"Tx/IRQ [Range:Pkts] [\0".as_ptr()) as *mut u8))) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"1: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_comp_histogram).pkts_1)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"2-20: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_comp_histogram).pkts_2_20)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"21-40: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_comp_histogram).pkts_21_40)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"41-60: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_comp_histogram).pkts_41_60)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"61-80: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_comp_histogram).pkts_61_80)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"81-100: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_comp_histogram).pkts_81_100)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"101-200: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_comp_histogram).pkts_101_200)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"201+: %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_comp_histogram).pkts_201_plus)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"%s\0".as_ptr()) as *const u8), ((b"]\0".as_ptr()) as *mut u8))) as u64)); pos = __nv; __nv };
            DP_PRINT_STATS(((b"%s\0".as_ptr()) as *const u8), (((&raw mut (dp_stats_str))) as *mut u8));
            DP_PRINT_STATS(((b"Rx path statistics:\0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"delivered %llu msdus ( %llu bytes)\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).to_stack).num, ((((*(pdev)).stats).rx).to_stack).bytes);
            dp_print_rx_ring_stats(pdev);
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                    DP_PRINT_STATS(((b"received on lmac[%d] %llu msdus (%llu bytes)\0".as_ptr()) as *const u8), ((i) as i32), ((*((((&raw mut (((*(pdev)).stats).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num, ((*((((&raw mut (((*(pdev)).stats).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes);
                }
            }
            DP_PRINT_STATS(((b"intra-bss packets %llu msdus ( %llu bytes)\0".as_ptr()) as *const u8), (((((*(pdev)).stats).rx).intra_bss).pkts).num, (((((*(pdev)).stats).rx).intra_bss).pkts).bytes);
            DP_PRINT_STATS(((b"intra-bss fails %llu msdus ( %llu bytes)\0".as_ptr()) as *const u8), (((((*(pdev)).stats).rx).intra_bss).fail).num, (((((*(pdev)).stats).rx).intra_bss).fail).bytes);
            DP_PRINT_STATS(((b"intra-bss no mdns fwds %u msdus\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).intra_bss).mdns_no_fwd);
            DP_PRINT_STATS(((b"raw packets %llu msdus ( %llu bytes)\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).raw).num, ((((*(pdev)).stats).rx).raw).bytes);
            DP_PRINT_STATS(((b"Rx BAR frames:%d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).bar_frame);
            dp_print_rx_err_stats(soc, pdev);
            {
                error_code = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = error_code; let __nv = (__old).wrapping_add(1); error_code = __nv; __old }; }
                    if !(((((error_code) as i32)) < ((32 as i32)))) { break '__kf_loop_3; }
                    if (!(((*((((&raw mut ((((*((*(pdev)).soc)).stats).rx).err).rxdma_error)) as *mut u32)).wrapping_offset((error_code) as isize))) != 0)) {
                        continue '__kf_loop_3;
                    }
                    DP_PRINT_STATS(((b"Rxdma error number (%u): %u msdus\0".as_ptr()) as *const u8), ((error_code) as i32), (*((((&raw mut ((((*((*(pdev)).soc)).stats).rx).err).rxdma_error)) as *mut u32)).wrapping_offset((error_code) as isize)));
                }
            }
            pos = (0 as u64);
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"%s\0".as_ptr()) as *const u8), ((b"Rx/IRQ [Range:Pkts] [\0".as_ptr()) as *mut u8))) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"1: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_ind_histogram).pkts_1)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"2-20: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_ind_histogram).pkts_2_20)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"21-40: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_ind_histogram).pkts_21_40)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"41-60: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_ind_histogram).pkts_41_60)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"61-80: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_ind_histogram).pkts_61_80)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"81-100: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_ind_histogram).pkts_81_100)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"101-200: %u, \0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_ind_histogram).pkts_101_200)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"201+: %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_ind_histogram).pkts_201_plus)) as u64)); pos = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((pos) as isize), ((buf_len).wrapping_sub(pos)), ((b"%s\0".as_ptr()) as *const u8), ((b"]\0".as_ptr()) as *mut u8))) as u64)); pos = __nv; __nv };
            DP_PRINT_STATS(((b"%s\0".as_ptr()) as *const u8), (((&raw mut (dp_stats_str))) as *mut u8));
            DP_PRINT_STATS(((b"%s: tso_enable: %u lro_enable: %u rx_hash: %u napi_enable: %u\0".as_ptr()) as *const u8), ((b"dp_txrx_path_stats\0".as_ptr()) as *const u8), (((*((*((*(pdev)).soc)).wlan_cfg_ctx)).tso_enabled) as i32), (((*((*((*(pdev)).soc)).wlan_cfg_ctx)).lro_enabled) as i32), (((*((*((*(pdev)).soc)).wlan_cfg_ctx)).rx_hash) as i32), (((*((*((*(pdev)).soc)).wlan_cfg_ctx)).napi_enabled) as i32));
            DP_PRINT_STATS(((b"%s: Tx flow stop queue: %u tx flow start queue offset: %u\0".as_ptr()) as *const u8), ((b"dp_txrx_path_stats\0".as_ptr()) as *const u8), (*((*((*(pdev)).soc)).wlan_cfg_ctx)).tx_flow_stop_queue_threshold, (*((*((*(pdev)).soc)).wlan_cfg_ctx)).tx_flow_start_queue_offset);
            dp_pdev_print_tx_rx_rates(pdev);
        }
    }
}

// source line 8656
unsafe extern "C" fn dp_peer_ctrl_frames_stats_get(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut arg: *mut core::ffi::c_void) {
    let mut waitcnt: u32 = 0 as u32;
    let mut tgt_peer: *mut dp_peer = dp_get_tgt_peer_from_peer(peer);
    let mut pdev: *mut dp_pdev = (*((*(tgt_peer)).vdev)).pdev;
    waitcnt = (0 as u32);
    dp_peer_rxtid_stats(tgt_peer, Some(dp_rx_bar_stats_cb), ((pdev) as *mut core::ffi::c_void));
    '__kf_loop_1: while (((!((qdf_atomic_read((((&raw mut (*(pdev)).stats_cmd_complete)) as *mut atomic_t))) != 0))) && (((waitcnt) < ((((10 as i32)) as u32))))) {
        schedule_timeout_interruptible((0 as i64));
        { let __old = waitcnt; let __nv = (__old).wrapping_add(1); waitcnt = __nv; __old };
    }
    qdf_atomic_set((((&raw mut (*(pdev)).stats_cmd_complete)) as *mut atomic_t), (0 as i32));
}

// source line 8807
#[inline(always)]
unsafe extern "C" fn dp_pdev_print_tx_protocol_stats(mut pdev: *mut dp_pdev) {
}

// source line 8812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_pdev_tx_stats(mut pdev: *mut dp_pdev) {
    let mut i: u8 = (0 as u8);
    let mut index: u8 = (0 as u8);
    DP_PRINT_STATS(((b"PDEV Tx Stats:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Received From Stack:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).rcvd).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).rcvd).bytes);
    DP_PRINT_STATS(((b"Received from Stack in FP:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_i).rcvd_in_fast_xmit_flow);
    DP_PRINT_STATS(((b"Received from Stack per core:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %u %u %u %u\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx_i).rcvd_per_core)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx_i).rcvd_per_core)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx_i).rcvd_per_core)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((*(pdev)).stats).tx_i).rcvd_per_core)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"Processed:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).processed).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).processed).bytes);
    DP_PRINT_STATS(((b"Total Completions:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).comp_pkt).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).comp_pkt).bytes);
    DP_PRINT_STATS(((b"Successful Completions:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).tx_success).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).tx_success).bytes);
    DP_PRINT_STATS(((b"Dropped:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tTotal = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).dropped).dropped_pkt).num);
    DP_PRINT_STATS(((b"\tDma_map_error = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).dma_error);
    DP_PRINT_STATS(((b"\tRing Full = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).ring_full);
    DP_PRINT_STATS(((b"\tDescriptor Not available = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).dropped).desc_na).num);
    DP_PRINT_STATS(((b"\tHW enqueue failed= %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).enqueue_fail);
    DP_PRINT_STATS(((b"        Descriptor alloc fail = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).dropped).desc_na_exc_alloc_fail).num);
    DP_PRINT_STATS(((b"        Tx outstanding too many = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).dropped).desc_na_exc_outstand).num);
    DP_PRINT_STATS(((b"\tPkt dropped in vdev-id check= %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).fail_per_pkt_vdev_id_check);
    DP_PRINT_STATS(((b"\tResources Full = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).res_full);
    DP_PRINT_STATS(((b"\tDrop Ingress = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).drop_ingress);
    DP_PRINT_STATS(((b"\tinvalid peer id in exception path = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).invalid_peer_id_in_exc_path);
    DP_PRINT_STATS(((b"\tTx Mcast Drop = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).tx_mcast_drop);
    DP_PRINT_STATS(((b"\tPPE-DS FW2WBM Tx Drop = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).fw2wbm_tx_drop);
    DP_PRINT_STATS(((b"Tx failed = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx).tx_failed);
    DP_PRINT_STATS(((b"\tFW removed Pkts = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx).dropped).fw_rem).num);
    DP_PRINT_STATS(((b"\tFW removed bytes= %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx).dropped).fw_rem).bytes);
    DP_PRINT_STATS(((b"\tFW removed transmitted = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx).dropped).fw_rem_tx).num);
    DP_PRINT_STATS(((b"\tFW removed untransmitted = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).fw_rem_notx);
    DP_PRINT_STATS(((b"\tFW removed untransmitted fw_reason1 = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).fw_reason1);
    DP_PRINT_STATS(((b"\tFW removed untransmitted fw_reason2 = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).fw_reason2);
    DP_PRINT_STATS(((b"\tFW removed untransmitted fw_reason3 = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).fw_reason3);
    DP_PRINT_STATS(((b"\tFW removed untransmitted disable queue = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).fw_rem_queue_disable);
    DP_PRINT_STATS(((b"\tFW removed untransmitted no match = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).fw_rem_no_match);
    DP_PRINT_STATS(((b"\tDropped due to HW threshold criteria = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).drop_threshold);
    DP_PRINT_STATS(((b"\tLink desc not available drop = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).drop_link_desc_na);
    DP_PRINT_STATS(((b"\tDrop bit set or invalid flow = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).invalid_drop);
    DP_PRINT_STATS(((b"\tMCAST vdev drop in HW = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).mcast_vdev_drop);
    DP_PRINT_STATS(((b"\tDropped with invalid reason = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).invalid_rr);
    DP_PRINT_STATS(((b"\tAged Out from msdu/mpdu queues = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).dropped).age_out);
    DP_PRINT_STATS(((b"\theadroom insufficient = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).dropped).headroom_insufficient);
    DP_PRINT_STATS(((b"Multicast:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets: %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).mcast).num);
    DP_PRINT_STATS(((b"\tBytes: %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx).mcast).bytes);
    DP_PRINT_STATS(((b"Scatter Gather:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).sg).sg_pkt).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).sg).sg_pkt).bytes);
    DP_PRINT_STATS(((b"\tDropped By Host = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).sg).dropped_host).num);
    DP_PRINT_STATS(((b"\tDropped By Target = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).sg).dropped_target);
    DP_PRINT_STATS(((b"Mcast Enhancement:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).mcast_en).mcast_pkt).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).mcast_en).mcast_pkt).bytes);
    DP_PRINT_STATS(((b"\tDropped: Map Errors = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).mcast_en).dropped_map_error);
    DP_PRINT_STATS(((b"\tDropped: Self Mac = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).mcast_en).dropped_self_mac);
    DP_PRINT_STATS(((b"\tDropped: Send Fail = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).mcast_en).dropped_send_fail);
    DP_PRINT_STATS(((b"\tUnicast sent = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).mcast_en).ucast);
    DP_PRINT_STATS(((b"EAPOL Packets dropped:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"        Dropped: TX desc errors = %u\0".as_ptr()) as *const u8), (((((*(pdev)).stats).eap_drop_stats).tx_desc_err) as i32));
    DP_PRINT_STATS(((b"        Dropped: Tx HAL ring access errors = %u\0".as_ptr()) as *const u8), (((((*(pdev)).stats).eap_drop_stats).tx_hal_ring_access_err) as i32));
    DP_PRINT_STATS(((b"        Dropped: TX DMA map errors = %u\0".as_ptr()) as *const u8), (((((*(pdev)).stats).eap_drop_stats).tx_dma_map_err) as i32));
    DP_PRINT_STATS(((b"        Dropped: Tx HW enqueue errors = %u\0".as_ptr()) as *const u8), (((((*(pdev)).stats).eap_drop_stats).tx_hw_enqueue) as i32));
    DP_PRINT_STATS(((b"        Dropped: TX SW enqueue errors= %u\0".as_ptr()) as *const u8), (((((*(pdev)).stats).eap_drop_stats).tx_sw_enqueue) as i32));
    DP_PRINT_STATS(((b"IGMP Mcast Enhancement:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tIGMP packets received = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).igmp_mcast_en).igmp_rcvd);
    DP_PRINT_STATS(((b"\tConverted to uncast = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).igmp_mcast_en).igmp_ucast_converted);
    DP_PRINT_STATS(((b"Raw:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).raw).raw_pkt).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), (((((*(pdev)).stats).tx_i).raw).raw_pkt).bytes);
    DP_PRINT_STATS(((b"\tDMA map error = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).raw).dma_map_error);
    DP_PRINT_STATS(((b"        RAW pkt type[!data] error = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).raw).invalid_raw_pkt_datatype);
    DP_PRINT_STATS(((b"        Frags count overflow  error = %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).raw).num_frags_overflow_err);
    DP_PRINT_STATS(((b"Reinjected:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).reinject_pkts).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\n\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).reinject_pkts).bytes);
    DP_PRINT_STATS(((b"Inspected:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).inspect_pkts).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).inspect_pkts).bytes);
    DP_PRINT_STATS(((b"Nawds Multicast:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).nawds_mcast).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).nawds_mcast).bytes);
    DP_PRINT_STATS(((b"CCE Classified:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tCCE Classified Packets: %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_i).cce_classified);
    DP_PRINT_STATS(((b"\tRAW CCE Classified Packets: %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).tx_i).cce_classified_raw);
    DP_PRINT_STATS(((b"Mesh stats:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tframes to firmware: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).mesh).exception_fw);
    DP_PRINT_STATS(((b"\tcompletions from fw: %u\0".as_ptr()) as *const u8), ((((*(pdev)).stats).tx_i).mesh).completion_fw);
    DP_PRINT_STATS(((b"PPDU stats counter\0".as_ptr()) as *const u8));
    {
        index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as i32)) < ((14 as i32)))) { break '__kf_loop_1; }
            DP_PRINT_STATS(((b"\tTag[%d] = %llu\0".as_ptr()) as *const u8), ((index) as i32), (*((((&raw mut ((*(pdev)).stats).ppdu_stats_counter)) as *mut u64)).wrapping_offset((index) as isize)));
        }
    }
    DP_PRINT_STATS(((b"BA not received for delayed_ba: %u\0".as_ptr()) as *const u8), ((*(pdev)).stats).cdp_delayed_ba_not_recev);
    dp_monitor_print_tx_stats(pdev);
    DP_PRINT_STATS(((b"tx_ppdu_proc: %llu\0".as_ptr()) as *const u8), ((*(pdev)).stats).tx_ppdu_proc);
    DP_PRINT_STATS(((b"ack ba comes twice: %llu\0".as_ptr()) as *const u8), ((*(pdev)).stats).ack_ba_comes_twice);
    DP_PRINT_STATS(((b"ppdu dropped because of incomplete tlv: %llu\0".as_ptr()) as *const u8), ((*(pdev)).stats).ppdu_drop);
    DP_PRINT_STATS(((b"ppdu dropped because of wrap around: %llu\0".as_ptr()) as *const u8), ((*(pdev)).stats).ppdu_wrap_drop);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((51 as i32)))) { break '__kf_loop_2; }
            if ((*((((&raw mut ((*(pdev)).stats).wdi_event)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                DP_PRINT_STATS(((b"Wdi msgs received for event ID[%d]:%d\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut ((*(pdev)).stats).wdi_event)) as *mut u32)).wrapping_offset((i) as isize)));
            }
        }
    }
    dp_monitor_print_pdev_tx_capture_stats(pdev);
    DP_PRINT_STATS(((b"EAPOL Tx comp Success = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"EAPOL Tx comp Failures:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tFail reason:DROP = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:TTL = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:REINJECT = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:INSPECT = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:MEC NOTIFY = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:VDEVID MISMATCH = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset(((6 as i32)) as isize)));
    DP_PRINT_STATS(((b"Rekey EAPOL Tx comp Success = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"Rekey EAPOL Tx comp Failures:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tFail reason:DROP = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:TTL = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:REINJECT = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:INSPECT = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:MEC NOTIFY = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)));
    DP_PRINT_STATS(((b"\tFail reason:VDEVID MISMATCH = %d\0".as_ptr()) as *const u8), (*((((&raw mut (((*(pdev)).stats).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset(((6 as i32)) as isize)));
    dp_pdev_print_tx_protocol_stats(pdev);
}

// source line 9083
#[inline(always)]
unsafe extern "C" fn dp_rx_basic_fst_stats(mut pdev: *mut dp_pdev) {
}

// source line 9089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_pdev_rx_stats(mut pdev: *mut dp_pdev) {
    let mut i: u8 = 0 as u8;
    DP_PRINT_STATS(((b"PDEV Rx Stats:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Received From HW (Per Rx Ring):\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu %llu %llu %llu\0".as_ptr()) as *const u8), ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset(((0 as i32)) as isize))).num, ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset(((1 as i32)) as isize))).num, ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset(((2 as i32)) as isize))).num, ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset(((3 as i32)) as isize))).num);
    DP_PRINT_STATS(((b"\tBytes = %llu %llu %llu %llu\0".as_ptr()) as *const u8), ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset(((0 as i32)) as isize))).bytes, ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset(((1 as i32)) as isize))).bytes, ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset(((2 as i32)) as isize))).bytes, ((*((((&raw mut (((*(pdev)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset(((3 as i32)) as isize))).bytes);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            DP_PRINT_STATS(((b"Packets Received on lmac[%d] = %llu (%llu)\0".as_ptr()) as *const u8), ((i) as i32), ((*((((&raw mut (((*(pdev)).stats).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num, ((*((((&raw mut (((*(pdev)).stats).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes);
        }
    }
    DP_PRINT_STATS(((b"Replenished:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).replenish).pkts).num);
    DP_PRINT_STATS(((b"\tBuffers Added To Freelist = %u\0".as_ptr()) as *const u8), ((*(pdev)).stats).buf_freelist);
    DP_PRINT_STATS(((b"\tLow threshold intr = %d\0".as_ptr()) as *const u8), (((*(pdev)).stats).replenish).low_thresh_intrs);
    DP_PRINT_STATS(((b"Dropped:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tmsdu_not_done = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).dropped).msdu_not_done);
    DP_PRINT_STATS(((b"        wifi parse = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).dropped).wifi_parse);
    DP_PRINT_STATS(((b"        mon_rx_drop = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).dropped).mon_rx_drop);
    DP_PRINT_STATS(((b"        mon_radiotap_update_err = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).dropped).mon_radiotap_update_err);
    DP_PRINT_STATS(((b"        mon_ver_err = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).dropped).mon_ver_err);
    DP_PRINT_STATS(((b"        mec_drop = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).mec_drop).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).mec_drop).bytes);
    DP_PRINT_STATS(((b"\tpeer_unauth_drop = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx).peer_unauth_rx_pkt_drop);
    DP_PRINT_STATS(((b"\tpolicy_check_drop = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx).policy_check_drop);
    DP_PRINT_STATS(((b"Sent To Stack:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).to_stack).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).to_stack).bytes);
    DP_PRINT_STATS(((b"        vlan_tag_stp_cnt = %u\0".as_ptr()) as *const u8), ((*(pdev)).stats).vlan_tag_stp_cnt);
    DP_PRINT_STATS(((b"Multicast/Broadcast:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tPackets = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).multicast).num);
    DP_PRINT_STATS(((b"\tBytes = %llu\0".as_ptr()) as *const u8), ((((*(pdev)).stats).rx).multicast).bytes);
    DP_PRINT_STATS(((b"Errors:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tRxdma Ring Un-inititalized = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).replenish).rxdma_err);
    DP_PRINT_STATS(((b"\tDesc Alloc Failed: = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).err).desc_alloc_fail);
    DP_PRINT_STATS(((b"        Low threshold Desc Alloc Failed: = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).err).desc_lt_alloc_fail);
    DP_PRINT_STATS(((b"\tIP checksum error = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).err).ip_csum_err);
    DP_PRINT_STATS(((b"\tTCP/UDP checksum error = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).err).tcp_udp_csum_err);
    DP_PRINT_STATS(((b"\tFailed frag alloc = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).replenish).frag_alloc_fail);
    dp_pdev_iterate_peer_lock_safe(pdev, Some(dp_peer_ctrl_frames_stats_get), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((8 as i32)) as u32));
    DP_PRINT_STATS(((b"BAR Received Count: = %u\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx).bar_recv_cnt);
    DP_PRINT_STATS(((b"RX Buffer Pool Stats:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tBuffers consumed during refill = %llu\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_buffer_pool).num_bufs_consumed);
    DP_PRINT_STATS(((b"\tSuccessful allocations during refill = %llu\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_buffer_pool).num_bufs_alloc_success);
    DP_PRINT_STATS(((b"\tAllocations from the pool during replenish = %llu\0".as_ptr()) as *const u8), (((*(pdev)).stats).rx_buffer_pool).num_pool_bufs_replenish);
    DP_PRINT_STATS(((b"Invalid MSDU count = %u\0".as_ptr()) as *const u8), ((*(pdev)).stats).invalid_msdu_cnt);
    dp_rx_basic_fst_stats(pdev);
    if wlan_cfg_get_dp_proto_stats((*((*(pdev)).soc)).wlan_cfg_ctx) {
        dp_peer_print_rx_protocol_stats((((&raw mut ((*(pdev)).stats).rx)) as *mut cdp_rx_stats));
        dp_pdev_print_rx_err_protocol_stats(pdev);
    }
}

// source line 9199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_tx_ppeds_stats(mut soc: *mut dp_soc) {
}

// source line 9276
unsafe extern "C" fn dp_print_assert_war_rx_stats(mut soc: *mut dp_soc) {
}

// source line 9281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_soc_rx_stats(mut soc: *mut dp_soc) {
    let mut i: u32 = 0 as u32;
    let mut reo_error: [u8; 90] = core::mem::zeroed::<[u8; 90]>();
    let mut rxdma_error: [u8; 192] = core::mem::zeroed::<[u8; 192]>();
    let mut index: u8 = (0 as u8);
    DP_PRINT_STATS(((b"No of AST Entries = %d\0".as_ptr()) as *const u8), (*(soc)).num_ast_entries);
    DP_PRINT_STATS(((b"SOC Rx Stats:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Fast recycled packets: %llu\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).fast_recycled);
    DP_PRINT_STATS(((b"Fragmented packets: %u\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).rx_frags);
    DP_PRINT_STATS(((b"Reo reinjected packets: %u\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).reo_reinject);
    DP_PRINT_STATS(((b"Errors:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Rx Decrypt Errors = %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((((*(soc)).stats).rx).err).rxdma_error)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))).wrapping_add((*((((&raw mut ((((*(soc)).stats).rx).err).rxdma_error)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)))));
    DP_PRINT_STATS(((b"Invalid RBM = %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).invalid_rbm);
    DP_PRINT_STATS(((b"Invalid Vdev = %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).invalid_vdev);
    DP_PRINT_STATS(((b"Invalid sa_idx or da_idx = %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).invalid_sa_da_idx);
    DP_PRINT_STATS(((b"Defrag peer uninit = %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).defrag_peer_uninit);
    DP_PRINT_STATS(((b"Pkts delivered no peer = %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).pkt_delivered_no_peer);
    DP_PRINT_STATS(((b"Invalid Pdev = %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).invalid_pdev);
    DP_PRINT_STATS(((b"Invalid Peer = %llu\0".as_ptr()) as *const u8), (((((*(soc)).stats).rx).err).rx_invalid_peer).num);
    DP_PRINT_STATS(((b"HAL Ring Access Fail = %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).hal_ring_access_fail);
    DP_PRINT_STATS(((b"HAL Ring Access Full Fail = %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).hal_ring_access_full_fail);
    DP_PRINT_STATS(((b"MSDU Done failures = %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).msdu_done_fail);
    DP_PRINT_STATS(((b"RX frags: %d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).rx_frags);
    DP_PRINT_STATS(((b"RX frag wait: %d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).rx_frag_wait);
    DP_PRINT_STATS(((b"RX frag err: %d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).rx_frag_err);
    DP_PRINT_STATS(((b"RX frag OOR: %d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).rx_frag_oor);
    DP_PRINT_STATS(((b"RX HP out_of_sync: %d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).hp_oos2);
    DP_PRINT_STATS(((b"RX Ring Near Full: %d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).near_full);
    DP_PRINT_STATS(((b"RX Reap Loop Pkt Limit Hit: %d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).reap_loop_pkt_limit_hit);
    DP_PRINT_STATS(((b"RX DESC invalid magic: %u\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).rx_desc_invalid_magic);
    DP_PRINT_STATS(((b"RX DUP DESC: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).hal_reo_dest_dup);
    DP_PRINT_STATS(((b"RX REL DUP DESC: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).hal_wbm_rel_dup);
    DP_PRINT_STATS(((b"RXDMA ERR DUP DESC: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).hal_rxdma_err_dup);
    DP_PRINT_STATS(((b"RX scatter msdu: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).scatter_msdu);
    DP_PRINT_STATS(((b"RX invalid cookie: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).invalid_cookie);
    DP_PRINT_STATS(((b"RX stale cookie: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).stale_cookie);
    DP_PRINT_STATS(((b"RX wait completed msdu break: %d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).msdu_scatter_wait_break);
    DP_PRINT_STATS(((b"2k jump delba sent: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).rx_2k_jump_delba_sent);
    DP_PRINT_STATS(((b"2k jump msdu to stack: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).rx_2k_jump_to_stack);
    DP_PRINT_STATS(((b"2k jump msdu drop: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).rx_2k_jump_drop);
    DP_PRINT_STATS(((b"REO err oor msdu to stack %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).reo_err_oor_to_stack);
    DP_PRINT_STATS(((b"REO err oor msdu drop: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).reo_err_oor_drop);
    DP_PRINT_STATS(((b"Rx err msdu rejected: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).rejected);
    DP_PRINT_STATS(((b"Rx stale link desc cookie: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).invalid_link_cookie);
    DP_PRINT_STATS(((b"Rx nbuf sanity fail: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).nbuf_sanity_fail);
    DP_PRINT_STATS(((b"Rx err msdu continuation err: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).msdu_continuation_err);
    DP_PRINT_STATS(((b"ssn update count: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).ssn_update_count);
    DP_PRINT_STATS(((b"bar handle update fail count: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).bar_handle_fail_count);
    DP_PRINT_STATS(((b"PN-in-Dest error frame pn-check fail: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).pn_in_dest_check_fail);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (rxdma_error))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((192 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (*((((&raw mut ((((*(soc)).stats).rx).err).rxdma_error)) as *mut u32)).wrapping_offset((i) as isize)))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"RXDMA Error (0-31):%s\0".as_ptr()) as *const u8), (((&raw mut (rxdma_error))) as *mut u8));
    index = (0 as u8);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((15 as i32)) as u32)))) { break '__kf_loop_2; }
            { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (reo_error))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((90 as i32)).wrapping_sub(((index) as i32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), (*((((&raw mut ((((*(soc)).stats).rx).err).reo_error)) as *mut u32)).wrapping_offset((i) as isize)))) as u8)); index = __nv; __nv };
        }
    }
    DP_PRINT_STATS(((b"REO Error(0-14):%s\0".as_ptr()) as *const u8), (((&raw mut (reo_error))) as *mut u8));
    DP_PRINT_STATS(((b"REO CMD SEND FAIL: %d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).reo_cmd_send_fail);
    DP_PRINT_STATS(((b"Rx BAR frames:%d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).bar_frame);
    DP_PRINT_STATS(((b"Rxdma2rel route drop:%d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).rxdma2rel_route_drop);
    DP_PRINT_STATS(((b"Reo2rel route drop:%d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).reo2rel_route_drop);
    DP_PRINT_STATS(((b"Rx Flush count:%d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).rx_flush_count);
    DP_PRINT_STATS(((b"RX HW stats request count:%d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).rx_hw_stats_requested);
    DP_PRINT_STATS(((b"RX HW stats request timeout:%d\0".as_ptr()) as *const u8), (((*(soc)).stats).rx).rx_hw_stats_timeout);
    DP_PRINT_STATS(((b"Rx invalid TID count:%d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).rx_invalid_tid_err);
    DP_PRINT_STATS(((b"Rx Defrag Address1 Invalid:%d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).defrag_ad1_invalid);
    DP_PRINT_STATS(((b"Rx decrypt error frame for valid peer:%d\0".as_ptr()) as *const u8), ((((*(soc)).stats).rx).err).decrypt_err_drop);
    dp_print_assert_war_rx_stats(soc);
}

// source line 9583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_get_peer_per_pkt_stats_param(mut peer: *mut dp_peer, mut r#type: u32, mut buf: *mut cdp_peer_stats_buf) -> u32 {
    let mut ret: u32 = (0 as u32);
    let mut tgt_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut peer_stats: *mut dp_peer_per_pkt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_per_pkt_stats);
    let mut link_id: u8 = (0 as u8);
    let mut idx: u8 = (0 as u8);
    let mut stats_arr_size: u8 = 0 as u8;
    let mut pkt_info: cdp_pkt_info = { let mut __init: cdp_pkt_info = core::mem::zeroed();
__init.num = (0 as u64);
__init };
    let mut soc: *mut dp_soc = (*((*((*(peer)).vdev)).pdev)).soc;
    let mut pdev: *mut dp_pdev = (*((*(peer)).vdev)).pdev;
    txrx_peer = dp_get_txrx_peer(peer);
    if (!(!(txrx_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    stats_arr_size = (*(txrx_peer)).stats_arr_size;
    if (((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())) {
        link_id = ((dp_get_peer_hw_link_id(soc, pdev)) as u8);
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            if ((((link_id) as i32)) > ((0 as i32))) {
                peer_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
                (*(buf)).tx_ucast = ((*(peer_stats)).tx).ucast;
            } else {
                {
                    idx = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((((idx) as i32)) < (((stats_arr_size) as i32)))) { break '__kf_loop_2; }
                        peer_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((idx) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
                        { let __lp = ((&raw mut (pkt_info).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(peer_stats)).tx).ucast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (pkt_info).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(peer_stats)).tx).ucast).bytes); *__lp = __nv; __nv };
                    }
                }
                (*(buf)).tx_ucast = pkt_info;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((((link_id) as i32)) > ((0 as i32))) {
                peer_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
                (*(buf)).tx_mcast = ((*(peer_stats)).tx).mcast;
            } else {
                {
                    idx = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((((idx) as i32)) < (((stats_arr_size) as i32)))) { break '__kf_loop_3; }
                        peer_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((idx) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
                        { let __lp = ((&raw mut (pkt_info).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(peer_stats)).tx).mcast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (pkt_info).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(peer_stats)).tx).mcast).bytes); *__lp = __nv; __nv };
                    }
                }
                (*(buf)).tx_mcast = pkt_info;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            tgt_peer = dp_get_tgt_peer_from_peer(peer);
            if !(tgt_peer).is_null() {
                (*(buf)).tx_inactive_time = (((*(tgt_peer)).stats).tx).inactive_time;
            } else {
                ret = (((16 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((link_id) as i32)) > ((0 as i32))) {
                peer_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((link_id) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
                (*(buf)).rx_ucast = ((*(peer_stats)).rx).unicast;
            } else {
                {
                    idx = (0 as u8);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((((idx) as i32)) < (((stats_arr_size) as i32)))) { break '__kf_loop_4; }
                        peer_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((idx) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
                        { let __lp = ((&raw mut (pkt_info).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(peer_stats)).rx).unicast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (pkt_info).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(peer_stats)).rx).unicast).bytes); *__lp = __nv; __nv };
                    }
                }
                (*(buf)).rx_ucast = pkt_info;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 9711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_get_peer_extd_stats_param(mut peer: *mut dp_peer, mut r#type: u32, mut buf: *mut cdp_peer_stats_buf) -> u32 {
    let mut ret: u32 = (0 as u32);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut peer_stats: *mut dp_peer_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_extd_stats);
    txrx_peer = dp_get_txrx_peer(peer);
    if (!(!(txrx_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    peer_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset(((0 as i32)) as isize))).extd_stats)) as *mut dp_peer_extd_stats);
    match ((r#type) as i128) {
        5 => '__kf_sw_1: {
            (*(buf)).tx_rate = ((*(peer_stats)).tx).tx_rate;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(buf)).last_tx_rate = ((*(peer_stats)).tx).last_tx_rate;
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(buf)).tx_ratecode = ((*(peer_stats)).tx).tx_ratecode;
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            (*(buf)).rx_rate = ((*(peer_stats)).rx).rx_rate;
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            (*(buf)).last_rx_rate = ((*(peer_stats)).rx).last_rx_rate;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            (*(buf)).rx_ratecode = ((*(peer_stats)).rx).rx_ratecode;
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            (*(buf)).rx_avg_snr = ((*(peer_stats)).rx).avg_snr;
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            (*(buf)).rx_snr = ((((*(peer_stats)).rx).snr) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 9777
#[inline(always)]
unsafe extern "C" fn dp_is_wds_extended(mut txrx_peer: *mut dp_txrx_peer) -> bool {
    return ((0 as i32)) != 0;
}

// source line 9797
#[inline(always)]
unsafe extern "C" fn dp_peer_get_hw_txrx_stats_en(mut txrx_peer: *mut dp_txrx_peer) -> bool {
    return ((0 as i32)) != 0;
}

// source line 9819
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_vdev_be_basic_stats(mut txrx_peer: *mut dp_txrx_peer, mut tgtobj: *mut dp_vdev_stats) {
    if core::hint::unlikely((((!(!(txrx_peer).is_null()))) || ((!(!(tgtobj).is_null()))))) {
        return;
    }
    if (!(dp_peer_get_hw_txrx_stats_en(txrx_peer))) {
        { let __lp = ((&raw mut (((*(tgtobj)).tx).comp_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).comp_pkt).num); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (((*(tgtobj)).tx).comp_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).comp_pkt).bytes); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(tgtobj)).tx).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(txrx_peer)).tx_failed); *__lp = __nv; __nv };
    }
    { let __lp = ((&raw mut (((*(tgtobj)).rx).to_stack).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).to_stack).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).rx).to_stack).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).to_stack).bytes); *__lp = __nv; __nv };
}

// source line 9834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_vdev_basic_stats(mut txrx_peer: *mut dp_txrx_peer, mut tgtobj: *mut cdp_vdev_stats) {
    if core::hint::unlikely((((!(!(txrx_peer).is_null()))) || ((!(!(tgtobj).is_null()))))) {
        return;
    }
    if (!(dp_peer_get_hw_txrx_stats_en(txrx_peer))) {
        { let __lp = ((&raw mut (((*(tgtobj)).tx).comp_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).comp_pkt).num); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (((*(tgtobj)).tx).comp_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).comp_pkt).bytes); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(tgtobj)).tx).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(txrx_peer)).tx_failed); *__lp = __nv; __nv };
    }
    { let __lp = ((&raw mut (((*(tgtobj)).rx).to_stack).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).to_stack).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).rx).to_stack).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).to_stack).bytes); *__lp = __nv; __nv };
}

// source line 9912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_vdev_stats(mut soc: *mut dp_soc, mut srcobj: *mut dp_peer, mut arg: *mut core::ffi::c_void) {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut vdev_stats: *mut cdp_vdev_stats = ((arg) as *mut cdp_vdev_stats);
    let mut per_pkt_stats: *mut dp_peer_per_pkt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_per_pkt_stats);
    let mut extd_stats: *mut dp_peer_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_extd_stats);
    let mut inx: u8 = (0 as u8);
    let mut stats_arr_size: u8 = (0 as u8);
    txrx_peer = dp_get_txrx_peer(srcobj);
    if core::hint::unlikely((!(!(txrx_peer).is_null()))) {
        return;
    }
    if core::hint::unlikely(dp_is_wds_extended(txrx_peer)) {
        return;
    }
    if (!(dp_peer_is_primary_link_peer(srcobj))) {
        return;
    }
    stats_arr_size = (*(txrx_peer)).stats_arr_size;
    dp_update_vdev_basic_stats(txrx_peer, vdev_stats);
    {
        inx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = inx; let __nv = (__old).wrapping_add(1); inx = __nv; __old }; }
            if !(((((inx) as i32)) < (((stats_arr_size) as i32)))) { break '__kf_loop_1; }
            per_pkt_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((inx) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
            extd_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((inx) as isize))).extd_stats)) as *mut dp_peer_extd_stats);
            {
                let mut i: u8 = 0 as u8;
                let mut pream_type: u8 = 0 as u8;
                let mut mu_type: u8 = 0 as u8;
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).stbc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).stbc); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).ldpc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).ldpc); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).retries); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).ampdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).non_ampdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).num_ppdu_cookie_valid)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).num_ppdu_cookie_valid); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).tx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_ppdus); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).tx_mpdus_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_mpdus_success); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).tx_mpdus_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_mpdus_tried); *__lp = __nv; __nv };
                ((*(vdev_stats)).tx).tx_rate = ((*(extd_stats)).tx).tx_rate;
                ((*(vdev_stats)).tx).last_tx_rate = ((*(extd_stats)).tx).last_tx_rate;
                ((*(vdev_stats)).tx).last_tx_rate_mcs = ((*(extd_stats)).tx).last_tx_rate_mcs;
                ((*(vdev_stats)).tx).mcast_last_tx_rate = ((*(extd_stats)).tx).mcast_last_tx_rate;
                ((*(vdev_stats)).tx).mcast_last_tx_rate_mcs = ((*(extd_stats)).tx).mcast_last_tx_rate_mcs;
                ((*(vdev_stats)).tx).rnd_avg_tx_rate = ((*(extd_stats)).tx).rnd_avg_tx_rate;
                ((*(vdev_stats)).tx).avg_tx_rate = ((*(extd_stats)).tx).avg_tx_rate;
                ((*(vdev_stats)).tx).tx_ratecode = ((*(extd_stats)).tx).tx_ratecode;
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).pream_punct_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).pream_punct_cnt); *__lp = __nv; __nv };
                ((*(vdev_stats)).tx).ru_start = ((*(extd_stats)).tx).ru_start;
                ((*(vdev_stats)).tx).ru_tones = ((*(extd_stats)).tx).ru_tones;
                ((*(vdev_stats)).tx).last_ack_rssi = ((*(extd_stats)).tx).last_ack_rssi;
                ((*(vdev_stats)).tx).avg_ack_rssi = ((*(extd_stats)).tx).avg_ack_rssi;
                cdp_tx_stats::__bf_set_nss_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_nss_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                cdp_tx_stats::__bf_set_mcs_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_mcs_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                cdp_tx_stats::__bf_set_bw_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_bw_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                cdp_tx_stats::__bf_set_gi_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_gi_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                cdp_tx_stats::__bf_set_preamble_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_preamble_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).retries_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).retries_mpdu); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).mpdu_success_with_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).mpdu_success_with_retries); *__lp = __nv; __nv };
                ((*(vdev_stats)).tx).rts_success = ((*(extd_stats)).tx).rts_success;
                ((*(vdev_stats)).tx).rts_failure = ((*(extd_stats)).tx).rts_failure;
                ((*(vdev_stats)).tx).bar_cnt = ((*(extd_stats)).tx).bar_cnt;
                ((*(vdev_stats)).tx).ndpa_cnt = ((*(extd_stats)).tx).ndpa_cnt;
                {
                    pream_type = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = pream_type; let __nv = (__old).wrapping_add(1); pream_type = __nv; __old }; }
                        if !(((((pream_type) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
                        {
                            i = (0 as u8);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_3; }
                                { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_4; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_5; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_6; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_7; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_8; }
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((9 as i32)))) { break '__kf_loop_9; }
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_10: bool = true;
                    '__kf_loop_10: loop {
                        if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_10; }
                        (*((((&raw mut ((*(vdev_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(extd_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
                { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_ucast_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_total).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_ucast_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_total).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_ucast_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_success).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_ucast_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_success).bytes); *__lp = __nv; __nv };
                {
                    i = (0 as u8);
                    let mut __kf_first_11: bool = true;
                    '__kf_loop_11: loop {
                        if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_11; }
                        (*((((&raw mut ((*(vdev_stats)).tx).rssi_chain)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(extd_stats)).tx).rssi_chain)) as *mut i32)).wrapping_offset((i) as isize));
                    }
                }
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).tx_ppdu_duration)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_ppdu_duration); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).rx).rx_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).rx).rx_total).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).rx).rx_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).rx).rx_total).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).non_ampdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).ampdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).rx_mpdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_mpdus); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).rx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_ppdus); *__lp = __nv; __nv };
                ((*(vdev_stats)).rx).rx_rate = ((*(extd_stats)).rx).rx_rate;
                ((*(vdev_stats)).rx).last_rx_rate = ((*(extd_stats)).rx).last_rx_rate;
                ((*(vdev_stats)).rx).rnd_avg_rx_rate = ((*(extd_stats)).rx).rnd_avg_rx_rate;
                ((*(vdev_stats)).rx).avg_rx_rate = ((*(extd_stats)).rx).avg_rx_rate;
                ((*(vdev_stats)).rx).rx_ratecode = ((*(extd_stats)).rx).rx_ratecode;
                ((*(vdev_stats)).rx).avg_snr = ((*(extd_stats)).rx).avg_snr;
                ((*(vdev_stats)).rx).rx_snr_measured_time = ((*(extd_stats)).rx).rx_snr_measured_time;
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).retried_msdu_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).retried_msdu_count); *__lp = __nv; __nv };
                ((*(vdev_stats)).rx).snr = ((*(extd_stats)).rx).snr;
                ((*(vdev_stats)).rx).last_snr = ((*(extd_stats)).rx).last_snr;
                cdp_rx_stats::__bf_set_nss_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_nss_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                cdp_rx_stats::__bf_set_mcs_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_mcs_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                cdp_rx_stats::__bf_set_bw_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_bw_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                cdp_rx_stats::__bf_set_gi_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_gi_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                cdp_rx_stats::__bf_set_preamble_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_preamble_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).mpdu_retry_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_retry_cnt); *__lp = __nv; __nv };
                ((*(vdev_stats)).rx).bar_cnt = ((*(extd_stats)).rx).bar_cnt;
                ((*(vdev_stats)).rx).ndpa_cnt = ((*(extd_stats)).rx).ndpa_cnt;
                {
                    pream_type = (0 as u8);
                    let mut __kf_first_12: bool = true;
                    '__kf_loop_12: loop {
                        if __kf_first_12 { __kf_first_12 = false; } else { { let __old = pream_type; let __nv = (__old).wrapping_add(1); pream_type = __nv; __old }; }
                        if !(((((pream_type) as i32)) < ((6 as i32)))) { break '__kf_loop_12; }
                        {
                            i = (0 as u8);
                            let mut __kf_first_13: bool = true;
                            '__kf_loop_13: loop {
                                if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_13; }
                                { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_14: bool = true;
                    '__kf_loop_14: loop {
                        if __kf_first_14 { __kf_first_14 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_14; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_15: bool = true;
                    '__kf_loop_15: loop {
                        if __kf_first_15 { __kf_first_15 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_15; }
                        { let __lp = ((((((&raw mut (((*(vdev_stats)).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    mu_type = (0 as u8);
                    let mut __kf_first_16: bool = true;
                    '__kf_loop_16: loop {
                        if __kf_first_16 { __kf_first_16 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
                        if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_16; }
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
                        {
                            i = (0 as u8);
                            let mut __kf_first_17: bool = true;
                            '__kf_loop_17: loop {
                                if __kf_first_17 { __kf_first_17 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_17; }
                                { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                        {
                            i = (0 as u8);
                            let mut __kf_first_18: bool = true;
                            '__kf_loop_18: loop {
                                if __kf_first_18 { __kf_first_18 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_18; }
                                { let __lp = ((((((&raw mut (((*((((&raw mut ((*(vdev_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_19: bool = true;
                    '__kf_loop_19: loop {
                        if __kf_first_19 { __kf_first_19 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_19; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_20: bool = true;
                    '__kf_loop_20: loop {
                        if __kf_first_20 { __kf_first_20 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_20; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_21: bool = true;
                    '__kf_loop_21: loop {
                        if __kf_first_21 { __kf_first_21 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_21; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_22: bool = true;
                    '__kf_loop_22: loop {
                        if __kf_first_22 { __kf_first_22 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_22; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).rx_ppdu_duration)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_ppdu_duration); *__lp = __nv; __nv };
                {
                    let mut i: u8 = 0 as u8;
                    let mut mu_type: u8 = 0 as u8;
                    {
                        i = (0 as u8);
                        let mut __kf_first_23: bool = true;
                        '__kf_loop_23: loop {
                            if __kf_first_23 { __kf_first_23 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_23; }
                            { let __lp = ((((((&raw mut (((*(vdev_stats)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut (((*(vdev_stats)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        mu_type = (0 as u8);
                        let mut __kf_first_24: bool = true;
                        '__kf_loop_24: loop {
                            if __kf_first_24 { __kf_first_24 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
                            if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_24; }
                            {
                                i = (0 as u8);
                                let mut __kf_first_25: bool = true;
                                '__kf_loop_25: loop {
                                    if __kf_first_25 { __kf_first_25 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_25; }
                                    { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                    { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_26: bool = true;
                        '__kf_loop_26: loop {
                            if __kf_first_26 { __kf_first_26 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_26; }
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            {
                {
                    let mut i: u8 = 0 as u8;
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).ucast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).ucast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).ucast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).ucast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).mcast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).mcast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).bcast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).bcast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).nawds_mcast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).nawds_mcast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).nawds_mcast_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).ofdma)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).ofdma); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).non_amsdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).amsdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).mpdu_retries); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).total_mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).total_mpdu_retries); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).failed_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).failed_retry_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).inval_link_id_pkt_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).inval_link_id_pkt_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).retry_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).total_msdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).total_msdu_retries); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).multiple_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).multiple_retry_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_success_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success_twt).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_success_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success_twt).bytes); *__lp = __nv; __nv };
                    ((*(vdev_stats)).tx).last_tx_ts = ((*(per_pkt_stats)).tx).last_tx_ts;
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).release_src_not_tqm)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).release_src_not_tqm); *__lp = __nv; __nv };
                    {
                        i = (0 as u8);
                        let mut __kf_first_27: bool = true;
                        '__kf_loop_27: loop {
                            if __kf_first_27 { __kf_first_27 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((62 as i32)))) { break '__kf_loop_27; }
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_28: bool = true;
                        '__kf_loop_28: loop {
                            if __kf_first_28 { __kf_first_28 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_28; }
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_29: bool = true;
                        '__kf_loop_29: loop {
                            if __kf_first_29 { __kf_first_29 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_29; }
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).multicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).multicast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).multicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).multicast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).rx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).rx_success).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).rx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).rx_success).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).bcast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).bcast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).unicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).unicast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).unicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).unicast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).raw).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).raw).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).raw).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).raw).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).nawds_mcast_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).mcast_3addr_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).mcast_3addr_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).mec_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).mec_drop).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).mec_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).mec_drop).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).ppeds_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).ppeds_drop).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).ppeds_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).ppeds_drop).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).rx).intra_bss).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).pkts).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).rx).intra_bss).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).pkts).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).rx).intra_bss).fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).fail).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).rx).intra_bss).fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).fail).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).intra_bss).mdns_no_fwd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).intra_bss).mdns_no_fwd); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).mic_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).mic_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).decrypt_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).decrypt_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).fcserr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).fcserr); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).pn_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).pn_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).oor_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).oor_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).jump_2k_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).jump_2k_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).rxdma_wifi_parse_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).rxdma_wifi_parse_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).non_amsdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).amsdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).rx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).rx_retries); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).multipass_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).multipass_rx_pkt_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).peer_unauth_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).peer_unauth_rx_pkt_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).policy_check_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).policy_check_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).to_stack_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).to_stack_twt).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).to_stack_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).to_stack_twt).bytes); *__lp = __nv; __nv };
                    ((*(vdev_stats)).rx).last_rx_ts = ((*(per_pkt_stats)).rx).last_rx_ts;
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).inval_link_id_pkt_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).inval_link_id_pkt_cnt); *__lp = __nv; __nv };
                    {
                        i = (0 as u8);
                        let mut __kf_first_30: bool = true;
                        '__kf_loop_30: loop {
                            if __kf_first_30 { __kf_first_30 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_30; }
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut (((*(vdev_stats)).rx).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut (((*(vdev_stats)).rx).rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_31: bool = true;
                        '__kf_loop_31: loop {
                            if __kf_first_31 { __kf_first_31 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_31; }
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    { let __lp = ((&raw mut ((((*(vdev_stats)).tx).dropped).fw_rem).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem) as u64)); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).tx).dropped).fw_rem).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_rem_notx)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_notx); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).tx).dropped).fw_rem_tx).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_tx) as u64)); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).tx).dropped).fw_rem_tx).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_tx_bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).age_out)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).age_out); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_reason1)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason1); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_reason2)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason2); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_reason3)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason3); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_rem_queue_disable)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_queue_disable); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_rem_no_match)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_no_match); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).drop_threshold)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).drop_threshold); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).drop_link_desc_na)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).drop_link_desc_na); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).invalid_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).invalid_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).mcast_vdev_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).mcast_vdev_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).invalid_rr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).invalid_rr); *__lp = __nv; __nv };
                }
            }
        }
    }
}

// source line 9943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_vdev_stats_on_peer_unmap(mut vdev: *mut dp_vdev, mut peer: *mut dp_peer) {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut per_pkt_stats: *mut dp_peer_per_pkt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_per_pkt_stats);
    let mut extd_stats: *mut dp_peer_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_extd_stats);
    let mut vdev_stats: *mut dp_vdev_stats = (((&raw mut (*(vdev)).stats)) as *mut dp_vdev_stats);
    let mut inx: u8 = (0 as u8);
    let mut stats_arr_size: u8 = (0 as u8);
    txrx_peer = dp_get_txrx_peer(peer);
    if (!(!(txrx_peer).is_null())) {
        return;
    }
    stats_arr_size = (*(txrx_peer)).stats_arr_size;
    dp_update_vdev_be_basic_stats(txrx_peer, vdev_stats);
    {
        inx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = inx; let __nv = (__old).wrapping_add(1); inx = __nv; __old }; }
            if !(((((inx) as i32)) < (((stats_arr_size) as i32)))) { break '__kf_loop_1; }
            per_pkt_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((inx) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
            extd_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((inx) as isize))).extd_stats)) as *mut dp_peer_extd_stats);
            {
                let mut i: u8 = 0 as u8;
                let mut pream_type: u8 = 0 as u8;
                let mut mu_type: u8 = 0 as u8;
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).stbc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).stbc); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).ldpc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).ldpc); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).retries); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).ampdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).non_ampdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).num_ppdu_cookie_valid)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).num_ppdu_cookie_valid); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).tx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_ppdus); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).tx_mpdus_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_mpdus_success); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).tx_mpdus_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_mpdus_tried); *__lp = __nv; __nv };
                ((*(vdev_stats)).tx).tx_rate = ((*(extd_stats)).tx).tx_rate;
                ((*(vdev_stats)).tx).last_tx_rate = ((*(extd_stats)).tx).last_tx_rate;
                ((*(vdev_stats)).tx).last_tx_rate_mcs = ((*(extd_stats)).tx).last_tx_rate_mcs;
                ((*(vdev_stats)).tx).mcast_last_tx_rate = ((*(extd_stats)).tx).mcast_last_tx_rate;
                ((*(vdev_stats)).tx).mcast_last_tx_rate_mcs = ((*(extd_stats)).tx).mcast_last_tx_rate_mcs;
                ((*(vdev_stats)).tx).rnd_avg_tx_rate = ((*(extd_stats)).tx).rnd_avg_tx_rate;
                ((*(vdev_stats)).tx).avg_tx_rate = ((*(extd_stats)).tx).avg_tx_rate;
                ((*(vdev_stats)).tx).tx_ratecode = ((*(extd_stats)).tx).tx_ratecode;
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).pream_punct_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).pream_punct_cnt); *__lp = __nv; __nv };
                ((*(vdev_stats)).tx).ru_start = ((*(extd_stats)).tx).ru_start;
                ((*(vdev_stats)).tx).ru_tones = ((*(extd_stats)).tx).ru_tones;
                ((*(vdev_stats)).tx).last_ack_rssi = ((*(extd_stats)).tx).last_ack_rssi;
                ((*(vdev_stats)).tx).avg_ack_rssi = ((*(extd_stats)).tx).avg_ack_rssi;
                cdp_tx_stats::__bf_set_nss_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_nss_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                cdp_tx_stats::__bf_set_mcs_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_mcs_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                cdp_tx_stats::__bf_set_bw_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_bw_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                cdp_tx_stats::__bf_set_gi_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_gi_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                cdp_tx_stats::__bf_set_preamble_info((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_preamble_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).retries_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).retries_mpdu); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).mpdu_success_with_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).mpdu_success_with_retries); *__lp = __nv; __nv };
                ((*(vdev_stats)).tx).rts_success = ((*(extd_stats)).tx).rts_success;
                ((*(vdev_stats)).tx).rts_failure = ((*(extd_stats)).tx).rts_failure;
                ((*(vdev_stats)).tx).bar_cnt = ((*(extd_stats)).tx).bar_cnt;
                ((*(vdev_stats)).tx).ndpa_cnt = ((*(extd_stats)).tx).ndpa_cnt;
                {
                    pream_type = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = pream_type; let __nv = (__old).wrapping_add(1); pream_type = __nv; __old }; }
                        if !(((((pream_type) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
                        {
                            i = (0 as u8);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_3; }
                                { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_4; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_5; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_6; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_7; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_8; }
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((9 as i32)))) { break '__kf_loop_9; }
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_10: bool = true;
                    '__kf_loop_10: loop {
                        if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_10; }
                        (*((((&raw mut ((*(vdev_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(extd_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
                { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_ucast_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_total).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_ucast_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_total).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_ucast_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_success).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_ucast_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_success).bytes); *__lp = __nv; __nv };
                {
                    i = (0 as u8);
                    let mut __kf_first_11: bool = true;
                    '__kf_loop_11: loop {
                        if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_11; }
                        (*((((&raw mut ((*(vdev_stats)).tx).rssi_chain)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(extd_stats)).tx).rssi_chain)) as *mut i32)).wrapping_offset((i) as isize));
                    }
                }
                { let __lp = ((&raw mut ((*(vdev_stats)).tx).tx_ppdu_duration)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_ppdu_duration); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).rx).rx_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).rx).rx_total).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).rx).rx_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).rx).rx_total).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).non_ampdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).ampdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).rx_mpdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_mpdus); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).rx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_ppdus); *__lp = __nv; __nv };
                ((*(vdev_stats)).rx).rx_rate = ((*(extd_stats)).rx).rx_rate;
                ((*(vdev_stats)).rx).last_rx_rate = ((*(extd_stats)).rx).last_rx_rate;
                ((*(vdev_stats)).rx).rnd_avg_rx_rate = ((*(extd_stats)).rx).rnd_avg_rx_rate;
                ((*(vdev_stats)).rx).avg_rx_rate = ((*(extd_stats)).rx).avg_rx_rate;
                ((*(vdev_stats)).rx).rx_ratecode = ((*(extd_stats)).rx).rx_ratecode;
                ((*(vdev_stats)).rx).avg_snr = ((*(extd_stats)).rx).avg_snr;
                ((*(vdev_stats)).rx).rx_snr_measured_time = ((*(extd_stats)).rx).rx_snr_measured_time;
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).retried_msdu_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).retried_msdu_count); *__lp = __nv; __nv };
                ((*(vdev_stats)).rx).snr = ((*(extd_stats)).rx).snr;
                ((*(vdev_stats)).rx).last_snr = ((*(extd_stats)).rx).last_snr;
                cdp_rx_stats::__bf_set_nss_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_nss_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                cdp_rx_stats::__bf_set_mcs_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_mcs_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                cdp_rx_stats::__bf_set_bw_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_bw_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                cdp_rx_stats::__bf_set_gi_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_gi_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                cdp_rx_stats::__bf_set_preamble_info((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_preamble_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).mpdu_retry_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_retry_cnt); *__lp = __nv; __nv };
                ((*(vdev_stats)).rx).bar_cnt = ((*(extd_stats)).rx).bar_cnt;
                ((*(vdev_stats)).rx).ndpa_cnt = ((*(extd_stats)).rx).ndpa_cnt;
                {
                    pream_type = (0 as u8);
                    let mut __kf_first_12: bool = true;
                    '__kf_loop_12: loop {
                        if __kf_first_12 { __kf_first_12 = false; } else { { let __old = pream_type; let __nv = (__old).wrapping_add(1); pream_type = __nv; __old }; }
                        if !(((((pream_type) as i32)) < ((6 as i32)))) { break '__kf_loop_12; }
                        {
                            i = (0 as u8);
                            let mut __kf_first_13: bool = true;
                            '__kf_loop_13: loop {
                                if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_13; }
                                { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_14: bool = true;
                    '__kf_loop_14: loop {
                        if __kf_first_14 { __kf_first_14 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_14; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_15: bool = true;
                    '__kf_loop_15: loop {
                        if __kf_first_15 { __kf_first_15 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_15; }
                        { let __lp = ((((((&raw mut (((*(vdev_stats)).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    mu_type = (0 as u8);
                    let mut __kf_first_16: bool = true;
                    '__kf_loop_16: loop {
                        if __kf_first_16 { __kf_first_16 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
                        if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_16; }
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
                        {
                            i = (0 as u8);
                            let mut __kf_first_17: bool = true;
                            '__kf_loop_17: loop {
                                if __kf_first_17 { __kf_first_17 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_17; }
                                { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                        {
                            i = (0 as u8);
                            let mut __kf_first_18: bool = true;
                            '__kf_loop_18: loop {
                                if __kf_first_18 { __kf_first_18 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_18; }
                                { let __lp = ((((((&raw mut (((*((((&raw mut ((*(vdev_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_19: bool = true;
                    '__kf_loop_19: loop {
                        if __kf_first_19 { __kf_first_19 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_19; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_20: bool = true;
                    '__kf_loop_20: loop {
                        if __kf_first_20 { __kf_first_20 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_20; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_21: bool = true;
                    '__kf_loop_21: loop {
                        if __kf_first_21 { __kf_first_21 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_21; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_22: bool = true;
                    '__kf_loop_22: loop {
                        if __kf_first_22 { __kf_first_22 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_22; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                { let __lp = ((&raw mut ((*(vdev_stats)).rx).rx_ppdu_duration)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_ppdu_duration); *__lp = __nv; __nv };
                {
                    let mut i: u8 = 0 as u8;
                    let mut mu_type: u8 = 0 as u8;
                    {
                        i = (0 as u8);
                        let mut __kf_first_23: bool = true;
                        '__kf_loop_23: loop {
                            if __kf_first_23 { __kf_first_23 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_23; }
                            { let __lp = ((((((&raw mut (((*(vdev_stats)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut (((*(vdev_stats)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        mu_type = (0 as u8);
                        let mut __kf_first_24: bool = true;
                        '__kf_loop_24: loop {
                            if __kf_first_24 { __kf_first_24 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
                            if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_24; }
                            {
                                i = (0 as u8);
                                let mut __kf_first_25: bool = true;
                                '__kf_loop_25: loop {
                                    if __kf_first_25 { __kf_first_25 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_25; }
                                    { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                    { let __lp = ((((((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_26: bool = true;
                        '__kf_loop_26: loop {
                            if __kf_first_26 { __kf_first_26 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_26; }
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            {
                {
                    let mut i: u8 = 0 as u8;
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).ucast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).ucast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).ucast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).ucast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).mcast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).mcast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).bcast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).bcast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).nawds_mcast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).nawds_mcast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).nawds_mcast_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).ofdma)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).ofdma); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).non_amsdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).amsdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).mpdu_retries); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).total_mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).total_mpdu_retries); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).failed_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).failed_retry_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).inval_link_id_pkt_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).inval_link_id_pkt_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).retry_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).total_msdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).total_msdu_retries); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).multiple_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).multiple_retry_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_success_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success_twt).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).tx_success_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success_twt).bytes); *__lp = __nv; __nv };
                    ((*(vdev_stats)).tx).last_tx_ts = ((*(per_pkt_stats)).tx).last_tx_ts;
                    { let __lp = ((&raw mut ((*(vdev_stats)).tx).release_src_not_tqm)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).release_src_not_tqm); *__lp = __nv; __nv };
                    {
                        i = (0 as u8);
                        let mut __kf_first_27: bool = true;
                        '__kf_loop_27: loop {
                            if __kf_first_27 { __kf_first_27 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((62 as i32)))) { break '__kf_loop_27; }
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_28: bool = true;
                        '__kf_loop_28: loop {
                            if __kf_first_28 { __kf_first_28 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_28; }
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_29: bool = true;
                        '__kf_loop_29: loop {
                            if __kf_first_29 { __kf_first_29 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_29; }
                            { let __lp = ((((((&raw mut ((*(vdev_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).multicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).multicast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).multicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).multicast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).rx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).rx_success).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).rx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).rx_success).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).bcast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).bcast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).unicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).unicast).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).unicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).unicast).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).raw).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).raw).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).raw).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).raw).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).nawds_mcast_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).mcast_3addr_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).mcast_3addr_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).mec_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).mec_drop).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).mec_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).mec_drop).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).ppeds_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).ppeds_drop).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).ppeds_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).ppeds_drop).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).rx).intra_bss).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).pkts).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).rx).intra_bss).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).pkts).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).rx).intra_bss).fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).fail).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).rx).intra_bss).fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).fail).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).intra_bss).mdns_no_fwd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).intra_bss).mdns_no_fwd); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).mic_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).mic_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).decrypt_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).decrypt_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).fcserr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).fcserr); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).pn_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).pn_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).oor_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).oor_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).jump_2k_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).jump_2k_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).err).rxdma_wifi_parse_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).rxdma_wifi_parse_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).non_amsdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).amsdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).rx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).rx_retries); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).multipass_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).multipass_rx_pkt_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).peer_unauth_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).peer_unauth_rx_pkt_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).policy_check_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).policy_check_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).to_stack_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).to_stack_twt).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).rx).to_stack_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).to_stack_twt).bytes); *__lp = __nv; __nv };
                    ((*(vdev_stats)).rx).last_rx_ts = ((*(per_pkt_stats)).rx).last_rx_ts;
                    { let __lp = ((&raw mut ((*(vdev_stats)).rx).inval_link_id_pkt_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).inval_link_id_pkt_cnt); *__lp = __nv; __nv };
                    {
                        i = (0 as u8);
                        let mut __kf_first_30: bool = true;
                        '__kf_loop_30: loop {
                            if __kf_first_30 { __kf_first_30 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_30; }
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut (((*(vdev_stats)).rx).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut (((*(vdev_stats)).rx).rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_31: bool = true;
                        '__kf_loop_31: loop {
                            if __kf_first_31 { __kf_first_31 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_31; }
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(vdev_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    { let __lp = ((&raw mut ((((*(vdev_stats)).tx).dropped).fw_rem).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem) as u64)); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).tx).dropped).fw_rem).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_rem_notx)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_notx); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).tx).dropped).fw_rem_tx).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_tx) as u64)); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((((*(vdev_stats)).tx).dropped).fw_rem_tx).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_tx_bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).age_out)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).age_out); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_reason1)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason1); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_reason2)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason2); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_reason3)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason3); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_rem_queue_disable)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_queue_disable); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).fw_rem_no_match)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_no_match); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).drop_threshold)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).drop_threshold); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).drop_link_desc_na)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).drop_link_desc_na); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).invalid_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).invalid_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).mcast_vdev_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).mcast_vdev_drop); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(vdev_stats)).tx).dropped).invalid_rr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).invalid_rr); *__lp = __nv; __nv };
                }
            }
        }
    }
}

// source line 9968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_vdev_stats_for_unmap_peer_legacy(mut vdev: *mut dp_vdev, mut peer: *mut dp_peer) {
}

// source line 9974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_pdev_stats(mut tgtobj: *mut dp_pdev, mut srcobj: *mut cdp_vdev_stats) {
    let mut i: u8 = 0 as u8;
    let mut pream_type: u8 = 0 as u8;
    let mut mu_type: u8 = 0 as u8;
    let mut pdev_stats: *mut cdp_pdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_pdev_stats);
    pdev_stats = (((&raw mut (*(tgtobj)).stats)) as *mut cdp_pdev_stats);
    {
        pream_type = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pream_type; let __nv = (__old).wrapping_add(1); pream_type = __nv; __old }; }
            if !(((((pream_type) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_2; }
                    { let __lp = ((((((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(srcobj)).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    { let __lp = ((((((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(srcobj)).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_3; }
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_4; }
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_5; }
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_6; }
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_7; }
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((9 as i32)))) { break '__kf_loop_8; }
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_9: bool = true;
        '__kf_loop_9: loop {
            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((62 as i32)))) { break '__kf_loop_9; }
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_10: bool = true;
        '__kf_loop_10: loop {
            if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_10; }
            (*((((&raw mut (((*(tgtobj)).stats).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(srcobj)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_11: bool = true;
        '__kf_loop_11: loop {
            if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_11; }
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
        }
    }
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).tx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).tx_ppdus); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).tx_mpdus_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).tx_mpdus_success); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).tx_mpdus_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).tx_mpdus_tried); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).retries_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).retries_mpdu); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).mpdu_success_with_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).mpdu_success_with_retries); *__lp = __nv; __nv };
    (((*(tgtobj)).stats).tx).last_tx_ts = ((*(srcobj)).tx).last_tx_ts;
    (((*(tgtobj)).stats).tx).tx_rate = ((*(srcobj)).tx).tx_rate;
    (((*(tgtobj)).stats).tx).last_tx_rate = ((*(srcobj)).tx).last_tx_rate;
    (((*(tgtobj)).stats).tx).last_tx_rate_mcs = ((*(srcobj)).tx).last_tx_rate_mcs;
    (((*(tgtobj)).stats).tx).mcast_last_tx_rate = ((*(srcobj)).tx).mcast_last_tx_rate;
    (((*(tgtobj)).stats).tx).mcast_last_tx_rate_mcs = ((*(srcobj)).tx).mcast_last_tx_rate_mcs;
    (((*(tgtobj)).stats).tx).rnd_avg_tx_rate = ((*(srcobj)).tx).rnd_avg_tx_rate;
    (((*(tgtobj)).stats).tx).avg_tx_rate = ((*(srcobj)).tx).avg_tx_rate;
    (((*(tgtobj)).stats).tx).tx_ratecode = ((*(srcobj)).tx).tx_ratecode;
    (((*(tgtobj)).stats).tx).ru_start = ((*(srcobj)).tx).ru_start;
    (((*(tgtobj)).stats).tx).ru_tones = ((*(srcobj)).tx).ru_tones;
    (((*(tgtobj)).stats).tx).last_ack_rssi = ((*(srcobj)).tx).last_ack_rssi;
    (((*(tgtobj)).stats).tx).avg_ack_rssi = ((*(srcobj)).tx).avg_ack_rssi;
    cdp_tx_stats::__bf_set_nss_info((((&raw mut ((*(tgtobj)).stats).tx)) as *mut cdp_tx_stats), cdp_tx_stats::__bf_get_nss_info((((&raw mut (*(srcobj)).tx)) as *const cdp_tx_stats)));
    cdp_tx_stats::__bf_set_mcs_info((((&raw mut ((*(tgtobj)).stats).tx)) as *mut cdp_tx_stats), cdp_tx_stats::__bf_get_mcs_info((((&raw mut (*(srcobj)).tx)) as *const cdp_tx_stats)));
    cdp_tx_stats::__bf_set_bw_info((((&raw mut ((*(tgtobj)).stats).tx)) as *mut cdp_tx_stats), cdp_tx_stats::__bf_get_bw_info((((&raw mut (*(srcobj)).tx)) as *const cdp_tx_stats)));
    cdp_tx_stats::__bf_set_gi_info((((&raw mut ((*(tgtobj)).stats).tx)) as *mut cdp_tx_stats), cdp_tx_stats::__bf_get_gi_info((((&raw mut (*(srcobj)).tx)) as *const cdp_tx_stats)));
    cdp_tx_stats::__bf_set_preamble_info((((&raw mut ((*(tgtobj)).stats).tx)) as *mut cdp_tx_stats), cdp_tx_stats::__bf_get_preamble_info((((&raw mut (*(srcobj)).tx)) as *const cdp_tx_stats)));
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).comp_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).comp_pkt).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).comp_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).comp_pkt).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).ucast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).ucast).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).ucast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).ucast).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).mcast).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).mcast).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).bcast).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).bcast).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).tx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).tx_success).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).tx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).tx_success).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).tx_ucast_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).tx_ucast_success).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).tx_ucast_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).tx_ucast_success).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).tx_ucast_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).tx_ucast_total).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).tx_ucast_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).tx_ucast_total).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).nawds_mcast).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).nawds_mcast).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).nawds_mcast_drop); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).num_ppdu_cookie_valid)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).num_ppdu_cookie_valid); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).tx_failed); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).ofdma)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).ofdma); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).stbc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).stbc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).ldpc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).ldpc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).pream_punct_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).pream_punct_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).retries); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).non_amsdu_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).amsdu_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).non_ampdu_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).tx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).tx).ampdu_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx).dropped).fw_rem).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).tx).dropped).fw_rem).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx).dropped).fw_rem).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).tx).dropped).fw_rem).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx).dropped).fw_rem_tx).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).tx).dropped).fw_rem_tx).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx).dropped).fw_rem_tx).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).tx).dropped).fw_rem_tx).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).fw_rem_notx)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).fw_rem_notx); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).fw_reason1)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).fw_reason1); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).fw_reason2)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).fw_reason2); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).fw_reason3)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).fw_reason3); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).fw_rem_queue_disable)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).fw_rem_queue_disable); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).fw_rem_no_match)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).fw_rem_no_match); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).drop_threshold)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).drop_threshold); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).drop_link_desc_na)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).drop_link_desc_na); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).invalid_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).invalid_drop); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).mcast_vdev_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).mcast_vdev_drop); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).invalid_rr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).invalid_rr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx).dropped).age_out)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).tx).dropped).age_out); *__lp = __nv; __nv };
    {
        i = (0 as u8);
        let mut __kf_first_12: bool = true;
        '__kf_loop_12: loop {
            if __kf_first_12 { __kf_first_12 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_12; }
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_13: bool = true;
        '__kf_loop_13: loop {
            if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_13; }
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).err).mic_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).err).mic_err); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).err).decrypt_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).err).decrypt_err); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).err).fcserr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).err).fcserr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).err).pn_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).err).pn_err); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).err).oor_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).err).oor_err); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).err).jump_2k_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).err).jump_2k_err); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).err).rxdma_wifi_parse_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).err).rxdma_wifi_parse_err); *__lp = __nv; __nv };
    if ((((((*(srcobj)).rx).snr) as i32)) != ((0 as i32))) {
        (((*(tgtobj)).stats).rx).snr = ((*(srcobj)).rx).snr;
    }
    (((*(tgtobj)).stats).rx).rx_rate = ((*(srcobj)).rx).rx_rate;
    (((*(tgtobj)).stats).rx).last_rx_rate = ((*(srcobj)).rx).last_rx_rate;
    (((*(tgtobj)).stats).rx).rnd_avg_rx_rate = ((*(srcobj)).rx).rnd_avg_rx_rate;
    (((*(tgtobj)).stats).rx).avg_rx_rate = ((*(srcobj)).rx).avg_rx_rate;
    (((*(tgtobj)).stats).rx).rx_ratecode = ((*(srcobj)).rx).rx_ratecode;
    (((*(tgtobj)).stats).rx).avg_snr = ((*(srcobj)).rx).avg_snr;
    (((*(tgtobj)).stats).rx).rx_snr_measured_time = ((*(srcobj)).rx).rx_snr_measured_time;
    (((*(tgtobj)).stats).rx).last_snr = ((*(srcobj)).rx).last_snr;
    cdp_rx_stats::__bf_set_nss_info((((&raw mut ((*(tgtobj)).stats).rx)) as *mut cdp_rx_stats), cdp_rx_stats::__bf_get_nss_info((((&raw mut (*(srcobj)).rx)) as *const cdp_rx_stats)));
    cdp_rx_stats::__bf_set_mcs_info((((&raw mut ((*(tgtobj)).stats).rx)) as *mut cdp_rx_stats), cdp_rx_stats::__bf_get_mcs_info((((&raw mut (*(srcobj)).rx)) as *const cdp_rx_stats)));
    cdp_rx_stats::__bf_set_bw_info((((&raw mut ((*(tgtobj)).stats).rx)) as *mut cdp_rx_stats), cdp_rx_stats::__bf_get_bw_info((((&raw mut (*(srcobj)).rx)) as *const cdp_rx_stats)));
    cdp_rx_stats::__bf_set_gi_info((((&raw mut ((*(tgtobj)).stats).rx)) as *mut cdp_rx_stats), cdp_rx_stats::__bf_get_gi_info((((&raw mut (*(srcobj)).rx)) as *const cdp_rx_stats)));
    cdp_rx_stats::__bf_set_preamble_info((((&raw mut ((*(tgtobj)).stats).rx)) as *mut cdp_rx_stats), cdp_rx_stats::__bf_get_preamble_info((((&raw mut (*(srcobj)).rx)) as *const cdp_rx_stats)));
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).non_ampdu_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).ampdu_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).non_amsdu_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).amsdu_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).nawds_mcast_drop); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).mcast_3addr_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).mcast_3addr_drop); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).to_stack).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).to_stack).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).to_stack).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).to_stack).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).rx_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).rx_total).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).rx_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).rx_total).bytes); *__lp = __nv; __nv };
    {
        i = (0 as u8);
        let mut __kf_first_14: bool = true;
        '__kf_loop_14: loop {
            if __kf_first_14 { __kf_first_14 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_14; }
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_15: bool = true;
        '__kf_loop_15: loop {
            if __kf_first_15 { __kf_first_15 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_15; }
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
        }
    }
    if (((((*(srcobj)).rx).to_stack).num) >= ((((*(srcobj)).rx).multicast).num)) {
        (((*(srcobj)).rx).unicast).num = (((((*(srcobj)).rx).to_stack).num).wrapping_sub((((*(srcobj)).rx).multicast).num));
    }
    if (((((*(srcobj)).rx).to_stack).bytes) >= ((((*(srcobj)).rx).multicast).bytes)) {
        (((*(srcobj)).rx).unicast).bytes = (((((*(srcobj)).rx).to_stack).bytes).wrapping_sub((((*(srcobj)).rx).multicast).bytes));
    }
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).unicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).unicast).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).unicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).unicast).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).multicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).multicast).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).multicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).multicast).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).bcast).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).bcast).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).raw).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).raw).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).raw).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).raw).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((((*(tgtobj)).stats).rx).intra_bss).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).rx).intra_bss).pkts).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).retried_msdu_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).retried_msdu_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((((*(tgtobj)).stats).rx).intra_bss).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).rx).intra_bss).pkts).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((((*(tgtobj)).stats).rx).intra_bss).fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).rx).intra_bss).fail).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((((*(tgtobj)).stats).rx).intra_bss).fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).rx).intra_bss).fail).bytes); *__lp = __nv; __nv };
    (((*(tgtobj)).stats).tx).last_ack_rssi = ((*(srcobj)).tx).last_ack_rssi;
    (((*(tgtobj)).stats).tx).avg_ack_rssi = ((*(srcobj)).tx).avg_ack_rssi;
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).mec_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).mec_drop).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).mec_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).mec_drop).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).ppeds_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).ppeds_drop).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx).ppeds_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(srcobj)).rx).ppeds_drop).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).multipass_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).multipass_rx_pkt_drop); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).peer_unauth_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).peer_unauth_rx_pkt_drop); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).policy_check_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).policy_check_drop); *__lp = __nv; __nv };
    {
        mu_type = (0 as u8);
        let mut __kf_first_16: bool = true;
        '__kf_loop_16: loop {
            if __kf_first_16 { __kf_first_16 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
            if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_16; }
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
            {
                i = (0 as u8);
                let mut __kf_first_17: bool = true;
                '__kf_loop_17: loop {
                    if __kf_first_17 { __kf_first_17 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_17; }
                    { let __lp = ((((((&raw mut ((*((((&raw mut (((*(tgtobj)).stats).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(srcobj)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_18: bool = true;
                '__kf_loop_18: loop {
                    if __kf_first_18 { __kf_first_18 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_18; }
                    { let __lp = ((((((&raw mut (((*((((&raw mut (((*(tgtobj)).stats).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*((((&raw mut ((*(srcobj)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_19: bool = true;
        '__kf_loop_19: loop {
            if __kf_first_19 { __kf_first_19 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_19; }
            { let __lp = ((((((&raw mut ((((*(tgtobj)).stats).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(srcobj)).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (((*(tgtobj)).stats).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).rx_mpdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).rx_mpdus); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).rx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).rx_ppdus); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).mpdu_retry_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).mpdu_retry_cnt); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(tgtobj)).stats).rx).rx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(srcobj)).rx).rx_retries); *__lp = __nv; __nv };
    {
        let mut i: u8 = 0 as u8;
        let mut mu_type: u8 = 0 as u8;
        {
            i = (0 as u8);
            let mut __kf_first_20: bool = true;
            '__kf_loop_20: loop {
                if __kf_first_20 { __kf_first_20 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_20; }
                { let __lp = ((((((&raw mut (((*(pdev_stats)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(srcobj)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (((*(pdev_stats)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(srcobj)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            }
        }
        {
            mu_type = (0 as u8);
            let mut __kf_first_21: bool = true;
            '__kf_loop_21: loop {
                if __kf_first_21 { __kf_first_21 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
                if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_21; }
                {
                    i = (0 as u8);
                    let mut __kf_first_22: bool = true;
                    '__kf_loop_22: loop {
                        if __kf_first_22 { __kf_first_22 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_22; }
                        { let __lp = ((((((&raw mut ((*((((&raw mut ((*(pdev_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(srcobj)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*((((&raw mut ((*(pdev_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(srcobj)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
            }
        }
        {
            i = (0 as u8);
            let mut __kf_first_23: bool = true;
            '__kf_loop_23: loop {
                if __kf_first_23 { __kf_first_23 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_23; }
                { let __lp = ((((((&raw mut ((*(pdev_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut ((*(pdev_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(srcobj)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 10276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_vdev_ingress_stats(mut tgtobj: *mut dp_vdev) {
    let mut idx: u8 = 0 as u8;
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((1 as i32)))) { break '__kf_loop_1; }
            { let __lp = ((&raw mut ((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).dropped_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((((((((((((((((((((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).dma_error).wrapping_add((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).ring_full))).wrapping_add((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).enqueue_fail))).wrapping_add((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).fail_per_pkt_vdev_id_check))) as u64)).wrapping_add(((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).desc_na).num))).wrapping_add((((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).res_full) as u64)))).wrapping_add((((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).drop_ingress) as u64)))).wrapping_add((((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).headroom_insufficient) as u64)))).wrapping_add((((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).invalid_peer_id_in_exc_path) as u64)))).wrapping_add((((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).tx_mcast_drop) as u64)))).wrapping_add((((((*((((&raw mut ((*(tgtobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).fw2wbm_tx_drop) as u64)))); *__lp = __nv; __nv };
        }
    }
}

// source line 10308
#[inline(always)]
unsafe extern "C" fn dp_update_hw_tx_delay_stats(mut vdev_stats: *mut cdp_vdev_stats, mut stats: *mut dp_vdev_stats) {
}

// source line 10314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_copy_vdev_stats_to_tgt_buf(mut vdev_stats: *mut cdp_vdev_stats, mut stats: *mut dp_vdev_stats, mut xmit_type: u32) {
    {
        let mut i: u8 = (0 as u8);
        let mut idx: u8 = (0 as u8);
        let mut temp_xmit_type: u32 = xmit_type;
        if ((temp_xmit_type) == ((((1 as i32)) as u32))) {
            idx = (0 as u8);
            temp_xmit_type = (0 as u32);
        } else {
            if ((temp_xmit_type) == ((((2 as i32)) as u32))) {
                temp_xmit_type = (0 as u32);
            }
        }
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as u32)) <= (temp_xmit_type))) { break '__kf_loop_1; }
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx_i).rcvd_in_fast_xmit_flow)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd_in_fast_xmit_flow); *__lp = __nv; __nv };
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_2; }
                        { let __lp = ((((((&raw mut ((*(vdev_stats)).tx_i).rcvd_per_core)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd_per_core)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).processed).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).processed).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).processed).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).processed).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).reinject_pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).reinject_pkts).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).reinject_pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).reinject_pkts).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).inspect_pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).inspect_pkts).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).inspect_pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).inspect_pkts).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).nawds_mcast).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).nawds_mcast).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).bcast).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).bcast).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).raw).raw_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).raw).raw_pkt).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).raw).raw_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).raw).raw_pkt).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).raw).dma_map_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).raw).dma_map_error); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).raw).invalid_raw_pkt_datatype)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).raw).invalid_raw_pkt_datatype); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).raw).num_frags_overflow_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).raw).num_frags_overflow_err); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).sg).sg_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).sg_pkt).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).sg).sg_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).sg_pkt).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).sg).non_sg_pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).non_sg_pkts).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).sg).non_sg_pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).non_sg_pkts).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).sg).dropped_host).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).dropped_host).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).sg).dropped_host).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).dropped_host).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).sg).dropped_target)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).dropped_target); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).sg).dma_map_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).dma_map_error); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).mcast_en).mcast_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).mcast_pkt).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).mcast_en).mcast_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).mcast_pkt).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).mcast_en).dropped_map_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).dropped_map_error); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).mcast_en).dropped_self_mac)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).dropped_self_mac); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).mcast_en).dropped_send_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).dropped_send_fail); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).mcast_en).ucast)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).ucast); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).mcast_en).fail_seg_alloc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).fail_seg_alloc); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).mcast_en).clone_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).clone_fail); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).igmp_mcast_en).igmp_rcvd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).igmp_mcast_en).igmp_rcvd); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).igmp_mcast_en).igmp_ucast_converted)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).igmp_mcast_en).igmp_ucast_converted); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).dropped).desc_na).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).desc_na).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).dropped).desc_na).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).desc_na).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).dropped).desc_na_exc_alloc_fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).desc_na_exc_alloc_fail).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).dropped).desc_na_exc_alloc_fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).desc_na_exc_alloc_fail).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).dropped).desc_na_exc_outstand).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).desc_na_exc_outstand).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).dropped).desc_na_exc_outstand).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).desc_na_exc_outstand).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).dropped).exc_desc_na).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).exc_desc_na).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).dropped).exc_desc_na).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).exc_desc_na).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).ring_full)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).ring_full); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).enqueue_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).enqueue_fail); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).dma_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).dma_error); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).res_full)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).res_full); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).headroom_insufficient)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).headroom_insufficient); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).fail_per_pkt_vdev_id_check)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).fail_per_pkt_vdev_id_check); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).drop_ingress)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).drop_ingress); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).invalid_peer_id_in_exc_path)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).invalid_peer_id_in_exc_path); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).tx_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).tx_mcast_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).dropped).fw2wbm_tx_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).fw2wbm_tx_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(vdev_stats)).tx_i).dropped).dropped_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).dropped_pkt).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).mesh).exception_fw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mesh).exception_fw); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).mesh).completion_fw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mesh).completion_fw); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx_i).cce_classified)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).cce_classified); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(vdev_stats)).tx_i).cce_classified_raw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).cce_classified_raw); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).sniffer_rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sniffer_rcvd).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(vdev_stats)).tx_i).sniffer_rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(stats)).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sniffer_rcvd).bytes); *__lp = __nv; __nv };
            }
        }
        ((((*(vdev_stats)).tx_i).dropped).dropped_pkt).num = (((((((((((((((((((((((((*(vdev_stats)).tx_i).dropped).dma_error).wrapping_add((((*(vdev_stats)).tx_i).dropped).ring_full))).wrapping_add((((*(vdev_stats)).tx_i).dropped).enqueue_fail))).wrapping_add((((*(vdev_stats)).tx_i).dropped).fail_per_pkt_vdev_id_check))) as u64)).wrapping_add(((((*(vdev_stats)).tx_i).dropped).desc_na).num))).wrapping_add((((((*(vdev_stats)).tx_i).dropped).res_full) as u64)))).wrapping_add((((((*(vdev_stats)).tx_i).dropped).drop_ingress) as u64)))).wrapping_add((((((*(vdev_stats)).tx_i).dropped).headroom_insufficient) as u64)))).wrapping_add((((((*(vdev_stats)).tx_i).dropped).invalid_peer_id_in_exc_path) as u64)))).wrapping_add((((((*(vdev_stats)).tx_i).dropped).tx_mcast_drop) as u64)))).wrapping_add((((((*(vdev_stats)).tx_i).dropped).fw2wbm_tx_drop) as u64)));
        {
            { let __lp = ((&raw mut (((*(vdev_stats)).rx_i).reo_rcvd_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(stats)).rx_i).reo_rcvd_pkt).num); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(vdev_stats)).rx_i).reo_rcvd_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(stats)).rx_i).reo_rcvd_pkt).bytes); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(vdev_stats)).rx_i).null_q_desc_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(stats)).rx_i).null_q_desc_pkt).num); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(vdev_stats)).rx_i).null_q_desc_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(stats)).rx_i).null_q_desc_pkt).bytes); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(vdev_stats)).rx_i).routed_eapol_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(stats)).rx_i).routed_eapol_pkt).num); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(vdev_stats)).rx_i).routed_eapol_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(stats)).rx_i).routed_eapol_pkt).bytes); *__lp = __nv; __nv };
        }
    }
    qdf_mem_copy((((((&raw mut (*(vdev_stats)).rx_i)) as *mut cdp_rx_ingress_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(stats)).rx_i)) as *mut cdp_rx_ingress_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(vdev_stats)).tx)) as *mut cdp_tx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(stats)).tx)) as *mut cdp_tx_stats)) as *const core::ffi::c_void), (((2232u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(vdev_stats)).rx)) as *mut cdp_rx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(stats)).rx)) as *mut cdp_rx_stats)) as *const core::ffi::c_void), (((1792u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(vdev_stats)).tso_stats)) as *mut cdp_tso_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(stats)).tso_stats)) as *mut cdp_tso_stats)) as *const core::ffi::c_void), (((64u64)) as u32));
    dp_update_hw_tx_delay_stats(vdev_stats, stats);
}

// source line 10328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_vdev_rate_stats(mut tgtobj: *mut cdp_vdev_stats, mut srcobj: *mut dp_vdev_stats) {
    ((*(tgtobj)).tx).last_tx_rate = ((*(srcobj)).tx).last_tx_rate;
    ((*(tgtobj)).tx).last_tx_rate_mcs = ((*(srcobj)).tx).last_tx_rate_mcs;
    ((*(tgtobj)).tx).mcast_last_tx_rate = ((*(srcobj)).tx).mcast_last_tx_rate;
    ((*(tgtobj)).tx).mcast_last_tx_rate_mcs = ((*(srcobj)).tx).mcast_last_tx_rate_mcs;
    ((*(tgtobj)).rx).last_rx_rate = ((*(srcobj)).rx).last_rx_rate;
}

// source line 10338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_pdev_ingress_stats(mut tgtobj: *mut dp_pdev, mut srcobj: *mut dp_vdev) {
    let mut idx: i32 = 0 as i32;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((1 as i32)))) { break '__kf_loop_1; }
            {
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).nawds_mcast).num); *__lp = __nv; __nv };
                }
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).nawds_mcast).bytes); *__lp = __nv; __nv };
                }
            }
            {
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd).num); *__lp = __nv; __nv };
                }
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd).bytes); *__lp = __nv; __nv };
                }
            }
            {
                { let __lp = ((&raw mut (((*(tgtobj)).stats).tx_i).rcvd_in_fast_xmit_flow)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd_in_fast_xmit_flow); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx_i).rcvd_per_core)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd_per_core)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx_i).rcvd_per_core)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd_per_core)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx_i).rcvd_per_core)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd_per_core)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (((*(tgtobj)).stats).tx_i).rcvd_per_core)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).rcvd_per_core)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))); *__lp = __nv; __nv };
            }
            {
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).processed).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).processed).num); *__lp = __nv; __nv };
                }
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).processed).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).processed).bytes); *__lp = __nv; __nv };
                }
            }
            {
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).reinject_pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).reinject_pkts).num); *__lp = __nv; __nv };
                }
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).reinject_pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).reinject_pkts).bytes); *__lp = __nv; __nv };
                }
            }
            {
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).inspect_pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).inspect_pkts).num); *__lp = __nv; __nv };
                }
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).inspect_pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).inspect_pkts).bytes); *__lp = __nv; __nv };
                }
            }
            {
                {
                    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx_i).raw).raw_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).raw).raw_pkt).num); *__lp = __nv; __nv };
                }
                {
                    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx_i).raw).raw_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).raw).raw_pkt).bytes); *__lp = __nv; __nv };
                }
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).raw).dma_map_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).raw).dma_map_error); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).raw).num_frags_overflow_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).raw).num_frags_overflow_err); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx_i).sg).dropped_host).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).dropped_host).num); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).sg).dropped_target)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).dropped_target); *__lp = __nv; __nv };
            }
            {
                {
                    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx_i).sg).sg_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).sg_pkt).num); *__lp = __nv; __nv };
                }
                {
                    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx_i).sg).sg_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sg).sg_pkt).bytes); *__lp = __nv; __nv };
                }
            }
            {
                {
                    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx_i).mcast_en).mcast_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).mcast_pkt).num); *__lp = __nv; __nv };
                }
                {
                    { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx_i).mcast_en).mcast_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).mcast_pkt).bytes); *__lp = __nv; __nv };
                }
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).mcast_en).dropped_map_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).dropped_map_error); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).mcast_en).dropped_self_mac)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).dropped_self_mac); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).mcast_en).dropped_send_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).dropped_send_fail); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).mcast_en).ucast)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mcast_en).ucast); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).igmp_mcast_en).igmp_rcvd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).igmp_mcast_en).igmp_rcvd); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).igmp_mcast_en).igmp_ucast_converted)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).igmp_mcast_en).igmp_ucast_converted); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).dma_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).dma_error); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).ring_full)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).ring_full); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).enqueue_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).enqueue_fail); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).fail_per_pkt_vdev_id_check)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).fail_per_pkt_vdev_id_check); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (((((*(tgtobj)).stats).tx_i).dropped).desc_na).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).desc_na).num); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).res_full)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).res_full); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).drop_ingress)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).drop_ingress); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).headroom_insufficient)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).headroom_insufficient); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).invalid_peer_id_in_exc_path)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).invalid_peer_id_in_exc_path); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).tx_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).tx_mcast_drop); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).dropped).fw2wbm_tx_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).dropped).fw2wbm_tx_drop); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (((*(tgtobj)).stats).tx_i).cce_classified)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).cce_classified); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (((*(tgtobj)).stats).tx_i).cce_classified_raw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).cce_classified_raw); *__lp = __nv; __nv };
            }
            {
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).sniffer_rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sniffer_rcvd).num); *__lp = __nv; __nv };
                }
                {
                    { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).sniffer_rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).sniffer_rcvd).bytes); *__lp = __nv; __nv };
                }
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).mesh).exception_fw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mesh).exception_fw); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((((*(tgtobj)).stats).tx_i).mesh).completion_fw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut ((*(srcobj)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((idx) as isize))).mesh).completion_fw); *__lp = __nv; __nv };
            }
        }
    }
    {
        {
            { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx_i).reo_rcvd_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).stats).rx_i).reo_rcvd_pkt).num); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx_i).reo_rcvd_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).stats).rx_i).reo_rcvd_pkt).bytes); *__lp = __nv; __nv };
        }
    }
    {
        {
            { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx_i).null_q_desc_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).stats).rx_i).null_q_desc_pkt).num); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx_i).null_q_desc_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).stats).rx_i).null_q_desc_pkt).bytes); *__lp = __nv; __nv };
        }
    }
    {
        {
            { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx_i).routed_eapol_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).stats).rx_i).routed_eapol_pkt).num); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut ((((*(tgtobj)).stats).rx_i).routed_eapol_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(srcobj)).stats).rx_i).routed_eapol_pkt).bytes); *__lp = __nv; __nv };
        }
    }
    (((((*(tgtobj)).stats).tx_i).dropped).dropped_pkt).num = ((((((((((((((((((((((((*(tgtobj)).stats).tx_i).dropped).dma_error).wrapping_add(((((*(tgtobj)).stats).tx_i).dropped).ring_full))).wrapping_add(((((*(tgtobj)).stats).tx_i).dropped).enqueue_fail))).wrapping_add(((((*(tgtobj)).stats).tx_i).dropped).fail_per_pkt_vdev_id_check))) as u64)).wrapping_add((((((*(tgtobj)).stats).tx_i).dropped).desc_na).num))).wrapping_add(((((((*(tgtobj)).stats).tx_i).dropped).res_full) as u64)))).wrapping_add(((((((*(tgtobj)).stats).tx_i).dropped).drop_ingress) as u64)))).wrapping_add(((((((*(tgtobj)).stats).tx_i).dropped).headroom_insufficient) as u64)))).wrapping_add(((((((*(tgtobj)).stats).tx_i).dropped).invalid_peer_id_in_exc_path) as u64)))).wrapping_add(((((((*(tgtobj)).stats).tx_i).dropped).tx_mcast_drop) as u64)));
}

// source line 10421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_get_soc_stats(mut soc_hdl: *mut cdp_soc_t, mut soc_stats: *mut cdp_soc_stats) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut inx: u8 = 0 as u8;
    let mut cpus: u8 = 0 as u8;
    ((*(soc_stats)).tx).egress = (*((((&raw mut (((*(soc)).stats).tx).egress)) as *mut cdp_pkt_info)).wrapping_offset(((0 as i32)) as isize));
    ((*(soc_stats)).tx).tx_invalid_peer = (((*(soc)).stats).tx).tx_invalid_peer;
    {
        inx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = inx; let __nv = (__old).wrapping_add(1); inx = __nv; __old }; }
            if !(((((inx) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(soc_stats)).tx).tx_hw_enq)) as *mut u32)).wrapping_offset((inx) as isize)) = (*((((&raw mut (((*(soc)).stats).tx).tcl_enq)) as *mut u32)).wrapping_offset((inx) as isize));
            (*((((&raw mut ((*(soc_stats)).tx).tx_hw_ring_full)) as *mut u32)).wrapping_offset((inx) as isize)) = (*((((&raw mut (((*(soc)).stats).tx).tcl_ring_full)) as *mut u32)).wrapping_offset((inx) as isize));
        }
    }
    ((*(soc_stats)).tx).desc_in_use = (((*(soc)).stats).tx).desc_in_use;
    ((*(soc_stats)).tx).dropped_fw_removed = (((*(soc)).stats).tx).dropped_fw_removed;
    ((*(soc_stats)).tx).invalid_release_source = (((*(soc)).stats).tx).invalid_release_source;
    ((*(soc_stats)).tx).invalid_tx_comp_desc = (((*(soc)).stats).tx).invalid_tx_comp_desc;
    {
        inx = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = inx; let __nv = (__old).wrapping_add(1); inx = __nv; __old }; }
            if !(((((inx) as i32)) < ((5 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut ((*(soc_stats)).tx).wifi_internal_error)) as *mut u32)).wrapping_offset((inx) as isize)) = (*((((&raw mut (((*(soc)).stats).tx).wbm_internal_error)) as *mut u32)).wrapping_offset((inx) as isize));
        }
    }
    ((*(soc_stats)).tx).non_wifi_internal_err = (((*(soc)).stats).tx).non_wbm_internal_err;
    ((*(soc_stats)).tx).tx_comp_loop_pkt_limit_hit = (((*(soc)).stats).tx).tx_comp_loop_pkt_limit_hit;
    ((*(soc_stats)).tx).hp_oos2 = (((*(soc)).stats).tx).hp_oos2;
    ((*(soc_stats)).tx).tx_comp_exception = (((*(soc)).stats).tx).tx_comp_exception;
    ((*(soc_stats)).rx).ingress = (((*(soc)).stats).rx).ingress;
    ((*(soc_stats)).rx).err_ring_pkts = (((*(soc)).stats).rx).err_ring_pkts;
    ((*(soc_stats)).rx).rx_frags = (((*(soc)).stats).rx).rx_frags;
    ((*(soc_stats)).rx).rx_hw_reinject = (((*(soc)).stats).rx).reo_reinject;
    ((*(soc_stats)).rx).bar_frame = (((*(soc)).stats).rx).bar_frame;
    ((*(soc_stats)).rx).rx_frag_err_len_error = (((*(soc)).stats).rx).rx_frag_err_len_error;
    ((*(soc_stats)).rx).rx_frag_err_no_peer = (((*(soc)).stats).rx).rx_frag_err_no_peer;
    ((*(soc_stats)).rx).rx_frag_wait = (((*(soc)).stats).rx).rx_frag_wait;
    ((*(soc_stats)).rx).rx_frag_err = (((*(soc)).stats).rx).rx_frag_err;
    ((*(soc_stats)).rx).rx_frag_oor = (((*(soc)).stats).rx).rx_frag_oor;
    ((*(soc_stats)).rx).reap_loop_pkt_limit_hit = (((*(soc)).stats).rx).reap_loop_pkt_limit_hit;
    ((*(soc_stats)).rx).hp_oos2 = (((*(soc)).stats).rx).hp_oos2;
    ((*(soc_stats)).rx).near_full = (((*(soc)).stats).rx).near_full;
    ((*(soc_stats)).rx).msdu_scatter_wait_break = (((*(soc)).stats).rx).msdu_scatter_wait_break;
    ((*(soc_stats)).rx).rx_sw_route_drop = (((*(soc)).stats).rx).rxdma2rel_route_drop;
    ((*(soc_stats)).rx).rx_hw_route_drop = (((*(soc)).stats).rx).reo2rel_route_drop;
    (((*(soc_stats)).rx).rx_packets).num_cpus = (({ let mut __UNIQUE_ID_x__1267: u32 = (((8 as i32)) as u32);
let mut __UNIQUE_ID_y__1268: u32 = num_possible_cpus();
{
    {
    }
}
(if ((__UNIQUE_ID_x__1267) < (__UNIQUE_ID_y__1268)) { __UNIQUE_ID_x__1267 } else { __UNIQUE_ID_y__1268 }) }) as u8);
    {
        cpus = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
            if !(((((cpus) as i32)) < ((((((*(soc_stats)).rx).rx_packets).num_cpus) as i32)))) { break '__kf_loop_3; }
            {
                inx = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = inx; let __nv = (__old).wrapping_add(1); inx = __nv; __old }; }
                    if !(((((inx) as i32)) < ((8 as i32)))) { break '__kf_loop_4; }
                    (*((((((((&raw mut (((*(soc_stats)).rx).rx_packets).pkts)) as *mut [u64; 8])).wrapping_offset((cpus) as isize))) as *mut u64)).wrapping_offset((inx) as isize)) = (*((((((((&raw mut (((*(soc)).stats).rx).ring_packets)) as *mut [u64; 8])).wrapping_offset((cpus) as isize))) as *mut u64)).wrapping_offset((inx) as isize));
                }
            }
        }
    }
    (((*(soc_stats)).rx).err).rx_rejected = ((((*(soc)).stats).rx).err).rejected;
    (((*(soc_stats)).rx).err).rx_raw_frm_drop = ((((*(soc)).stats).rx).err).raw_frm_drop;
    (((*(soc_stats)).rx).err).phy_ring_access_fail = ((((*(soc)).stats).rx).err).hal_ring_access_fail;
    (((*(soc_stats)).rx).err).phy_ring_access_full_fail = ((((*(soc)).stats).rx).err).hal_ring_access_full_fail;
    {
        inx = (0 as u8);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = inx; let __nv = (__old).wrapping_add(1); inx = __nv; __old }; }
            if !(((((inx) as i32)) < ((8 as i32)))) { break '__kf_loop_5; }
            (*((((&raw mut (((*(soc_stats)).rx).err).phy_rx_hw_error)) as *mut u32)).wrapping_offset((inx) as isize)) = (*((((&raw mut ((((*(soc)).stats).rx).err).hal_reo_error)) as *mut u32)).wrapping_offset((inx) as isize));
        }
    }
    (((*(soc_stats)).rx).err).phy_rx_hw_dest_dup = ((((*(soc)).stats).rx).err).hal_reo_dest_dup;
    (((*(soc_stats)).rx).err).phy_wifi_rel_dup = ((((*(soc)).stats).rx).err).hal_wbm_rel_dup;
    (((*(soc_stats)).rx).err).phy_rx_sw_err_dup = ((((*(soc)).stats).rx).err).hal_rxdma_err_dup;
    (((*(soc_stats)).rx).err).invalid_rbm = ((((*(soc)).stats).rx).err).invalid_rbm;
    (((*(soc_stats)).rx).err).invalid_vdev = ((((*(soc)).stats).rx).err).invalid_vdev;
    (((*(soc_stats)).rx).err).invalid_pdev = ((((*(soc)).stats).rx).err).invalid_pdev;
    (((*(soc_stats)).rx).err).pkt_delivered_no_peer = ((((*(soc)).stats).rx).err).pkt_delivered_no_peer;
    (((*(soc_stats)).rx).err).defrag_peer_uninit = ((((*(soc)).stats).rx).err).defrag_peer_uninit;
    (((*(soc_stats)).rx).err).invalid_sa_da_idx = ((((*(soc)).stats).rx).err).invalid_sa_da_idx;
    (((*(soc_stats)).rx).err).msdu_done_fail = ((((*(soc)).stats).rx).err).msdu_done_fail;
    (((*(soc_stats)).rx).err).rx_invalid_peer = ((((*(soc)).stats).rx).err).rx_invalid_peer;
    (((*(soc_stats)).rx).err).rx_invalid_peer_id = ((((*(soc)).stats).rx).err).rx_invalid_peer_id;
    (((*(soc_stats)).rx).err).rx_invalid_pkt_len = ((((*(soc)).stats).rx).err).rx_invalid_pkt_len;
    {
        inx = (0 as u8);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = inx; let __nv = (__old).wrapping_add(1); inx = __nv; __old }; }
            if !(((((inx) as u32)) < ({ let mut __UNIQUE_ID_x__1270: u32 = (((32 as i32)) as u32);
let mut __UNIQUE_ID_y__1271: u32 = (((32 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1270) < (__UNIQUE_ID_y__1271)) { __UNIQUE_ID_x__1270 } else { __UNIQUE_ID_y__1271 }) }))) { break '__kf_loop_6; }
            (*((((&raw mut (((*(soc_stats)).rx).err).rx_sw_error)) as *mut u32)).wrapping_offset((inx) as isize)) = (*((((&raw mut ((((*(soc)).stats).rx).err).rxdma_error)) as *mut u32)).wrapping_offset((inx) as isize));
        }
    }
    {
        inx = (0 as u8);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = inx; let __nv = (__old).wrapping_add(1); inx = __nv; __old }; }
            if !(((((inx) as u32)) < ({ let mut __UNIQUE_ID_x__1273: u32 = (((15 as i32)) as u32);
let mut __UNIQUE_ID_y__1274: u32 = (((15 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1273) < (__UNIQUE_ID_y__1274)) { __UNIQUE_ID_x__1273 } else { __UNIQUE_ID_y__1274 }) }))) { break '__kf_loop_7; }
            (*((((&raw mut (((*(soc_stats)).rx).err).rx_hw_error)) as *mut u32)).wrapping_offset((inx) as isize)) = (*((((&raw mut ((((*(soc)).stats).rx).err).reo_error)) as *mut u32)).wrapping_offset((inx) as isize));
        }
    }
    (((*(soc_stats)).rx).err).rx_desc_invalid_magic = ((((*(soc)).stats).rx).err).rx_desc_invalid_magic;
    (((*(soc_stats)).rx).err).rx_hw_cmd_send_fail = ((((*(soc)).stats).rx).err).reo_cmd_send_fail;
    (((*(soc_stats)).rx).err).rx_hw_cmd_send_drain = ((((*(soc)).stats).rx).err).reo_cmd_send_drain;
    (((*(soc_stats)).rx).err).scatter_msdu = ((((*(soc)).stats).rx).err).scatter_msdu;
    (((*(soc_stats)).rx).err).invalid_cookie = ((((*(soc)).stats).rx).err).invalid_cookie;
    (((*(soc_stats)).rx).err).stale_cookie = ((((*(soc)).stats).rx).err).stale_cookie;
    (((*(soc_stats)).rx).err).rx_2k_jump_delba_sent = ((((*(soc)).stats).rx).err).rx_2k_jump_delba_sent;
    (((*(soc_stats)).rx).err).rx_2k_jump_to_stack = ((((*(soc)).stats).rx).err).rx_2k_jump_to_stack;
    (((*(soc_stats)).rx).err).rx_2k_jump_drop = ((((*(soc)).stats).rx).err).rx_2k_jump_drop;
    (((*(soc_stats)).rx).err).rx_hw_err_msdu_buf_rcved = ((((*(soc)).stats).rx).err).reo_err_msdu_buf_rcved;
    (((*(soc_stats)).rx).err).rx_hw_err_msdu_buf_invalid_cookie = ((((*(soc)).stats).rx).err).reo_err_msdu_buf_invalid_cookie;
    (((*(soc_stats)).rx).err).rx_hw_err_oor_drop = ((((*(soc)).stats).rx).err).reo_err_oor_drop;
    (((*(soc_stats)).rx).err).rx_hw_err_oor_to_stack = ((((*(soc)).stats).rx).err).reo_err_oor_to_stack;
    (((*(soc_stats)).rx).err).rx_hw_err_oor_sg_count = ((((*(soc)).stats).rx).err).reo_err_oor_sg_count;
    (((*(soc_stats)).rx).err).msdu_count_mismatch = ((((*(soc)).stats).rx).err).msdu_count_mismatch;
    (((*(soc_stats)).rx).err).invalid_link_cookie = ((((*(soc)).stats).rx).err).invalid_link_cookie;
    (((*(soc_stats)).rx).err).nbuf_sanity_fail = ((((*(soc)).stats).rx).err).nbuf_sanity_fail;
    (((*(soc_stats)).rx).err).dup_refill_link_desc = ((((*(soc)).stats).rx).err).dup_refill_link_desc;
    (((*(soc_stats)).rx).err).msdu_continuation_err = ((((*(soc)).stats).rx).err).msdu_continuation_err;
    (((*(soc_stats)).rx).err).ssn_update_count = ((((*(soc)).stats).rx).err).ssn_update_count;
    (((*(soc_stats)).rx).err).bar_handle_fail_count = ((((*(soc)).stats).rx).err).bar_handle_fail_count;
    (((*(soc_stats)).rx).err).intrabss_eapol_drop = ((((*(soc)).stats).rx).err).intrabss_eapol_drop;
    (((*(soc_stats)).rx).err).pn_in_dest_check_fail = ((((*(soc)).stats).rx).err).pn_in_dest_check_fail;
    (((*(soc_stats)).rx).err).msdu_len_err = ((((*(soc)).stats).rx).err).msdu_len_err;
    (((*(soc_stats)).rx).err).rx_flush_count = ((((*(soc)).stats).rx).err).rx_flush_count;
    ((*(soc_stats)).ast).added = (((*(soc)).stats).ast).added;
    ((*(soc_stats)).ast).deleted = (((*(soc)).stats).ast).deleted;
    ((*(soc_stats)).ast).aged_out = (((*(soc)).stats).ast).aged_out;
    ((*(soc_stats)).ast).map_err = (((*(soc)).stats).ast).map_err;
    ((*(soc_stats)).ast).ast_mismatch = (((*(soc)).stats).ast).ast_mismatch;
    ((*(soc_stats)).mec).added = (((*(soc)).stats).mec).added;
    ((*(soc_stats)).mec).deleted = (((*(soc)).stats).mec).deleted;
    return (0 as u32);
}

// source line 10629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_get_peer_delay_stats(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut delay_stats: *mut cdp_delay_tid_stats) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 10711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_get_peer_jitter_stats(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut vdev_id: u8, mut peer_mac: *mut u8, mut tid_stats: *mut cdp_peer_tid_stats) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 10753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_get_tx_capture_stats(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut stats: *mut cdp_peer_tx_capture_stats) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 10761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_get_tx_capture_stats(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut stats: *mut cdp_pdev_tx_capture_stats) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 11022
#[inline(always)]
unsafe extern "C" fn dp_print_per_link_peer_txrx_stats(mut peer_stats: *mut cdp_peer_stats, mut pdev: *mut dp_pdev) {
    let mut i: u8 = 0 as u8;
    let mut index: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut nss: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut mu_group_id: [u8; 96] = core::mem::zeroed::<[u8; 96]>();
    let mut pnss: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rx_mu_type: u32 = 0 as u32;
    let mut rx_mu: *mut cdp_rx_mu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_rx_mu);
    DP_PRINT_STATS(((b"peer_mac_addr = %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(peer_stats)).mac_addr).bytes)) as *mut u8));
    DP_PRINT_STATS(((b"Node Tx Stats:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Success Packets = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).tx_success).num);
    DP_PRINT_STATS(((b"Success Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).tx_success).bytes);
    DP_PRINT_STATS(((b"Success Packets in TWT Session = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).tx_success_twt).num);
    DP_PRINT_STATS(((b"Success Bytes in TWT Session = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).tx_success_twt).bytes);
    DP_PRINT_STATS(((b"Unicast Success Packets = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).ucast).num);
    DP_PRINT_STATS(((b"Unicast Success Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).ucast).bytes);
    DP_PRINT_STATS(((b"Multicast Success Packets = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).mcast).num);
    DP_PRINT_STATS(((b"Multicast Success Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).mcast).bytes);
    DP_PRINT_STATS(((b"Broadcast Success Packets = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).bcast).num);
    DP_PRINT_STATS(((b"Broadcast Success Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).bcast).bytes);
    DP_PRINT_STATS(((b"Packets Successfully Sent after one or more retry = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).retry_count);
    DP_PRINT_STATS(((b"Total msdu Packets retries = %d\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).total_msdu_retries);
    DP_PRINT_STATS(((b"Packets  Sent Success after more than one retry = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).multiple_retry_count);
    DP_PRINT_STATS(((b"Packets Failed due to retry threshold breach = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).failed_retry_count);
    DP_PRINT_STATS(((b"mpdu Packets Retries = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).mpdu_retries);
    DP_PRINT_STATS(((b"Total mpdu packets retries = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).total_mpdu_retries);
    DP_PRINT_STATS(((b"Packets In OFDMA = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).ofdma);
    DP_PRINT_STATS(((b"Packets In STBC = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).stbc);
    DP_PRINT_STATS(((b"Packets In LDPC = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).ldpc);
    DP_PRINT_STATS(((b"Packet Retries = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).retries);
    DP_PRINT_STATS(((b"MSDU's Part of AMSDU = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).amsdu_cnt);
    DP_PRINT_STATS(((b"Msdu's As Part of Ampdu = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).non_ampdu_cnt);
    DP_PRINT_STATS(((b"Msdu's As Ampdu = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).ampdu_cnt);
    DP_PRINT_STATS(((b"Last Packet RSSI = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).last_ack_rssi);
    DP_PRINT_STATS(((b"Average Packet RSSI = %u\0".as_ptr()) as *const u8), (if (({ let __a: u64 = ((((*(peer_stats)).tx).avg_ack_rssi) as u64); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) >= ((128 as u64))) { { let __a: u64 = ((((((*(peer_stats)).tx).avg_ack_rssi) as u64)).wrapping_add((255 as u64))); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: u64 = ((((*(peer_stats)).tx).avg_ack_rssi) as u64); let __b: u64 = (256 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } }));
    DP_PRINT_STATS(((b"Dropped At FW: Removed Pkts = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).tx).dropped).fw_rem).num);
    DP_PRINT_STATS(((b"Release source not TQM = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).release_src_not_tqm);
    if ((!(pdev).is_null()) && ((!((wlan_cfg_get_dp_pdev_nss_enabled((*(pdev)).wlan_cfg_ctx)) != 0)))) {
        DP_PRINT_STATS(((b"Dropped At FW: Removed bytes = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).tx).dropped).fw_rem).bytes);
    }
    DP_PRINT_STATS(((b"Dropped At FW: Removed transmitted = %u\0".as_ptr()) as *const u8), ((((*(peer_stats)).tx).dropped).fw_rem_tx).num);
    DP_PRINT_STATS(((b"Dropped At FW: Removed Untransmitted = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_rem_notx);
    DP_PRINT_STATS(((b"Dropped At FW: removed untransmitted fw_reason1 = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_reason1);
    DP_PRINT_STATS(((b"Dropped At FW: removed untransmitted fw_reason2 = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_reason2);
    DP_PRINT_STATS(((b"Dropped At FW: removed untransmitted fw_reason3 = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_reason3);
    DP_PRINT_STATS(((b"Dropped At FW:removed untransmitted disable queue = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_rem_queue_disable);
    DP_PRINT_STATS(((b"Dropped At FW: removed untransmitted no match = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).fw_rem_no_match);
    DP_PRINT_STATS(((b"Dropped due to HW threshold criteria = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).drop_threshold);
    DP_PRINT_STATS(((b"Dropped due Link desc not available drop in HW = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).drop_link_desc_na);
    DP_PRINT_STATS(((b"Drop bit set or invalid flow = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).invalid_drop);
    DP_PRINT_STATS(((b"MCAST vdev drop in HW = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).mcast_vdev_drop);
    DP_PRINT_STATS(((b"Dropped : Age Out = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).age_out);
    DP_PRINT_STATS(((b"Dropped : Invalid Reason = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).dropped).invalid_rr);
    DP_PRINT_STATS(((b"NAWDS : \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Nawds multicast Drop Tx Packet = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).nawds_mcast_drop);
    DP_PRINT_STATS(((b"\tNawds multicast  Tx Packet Count = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).nawds_mcast).num);
    DP_PRINT_STATS(((b"\tNawds multicast Tx Packet Bytes = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).nawds_mcast).bytes);
    DP_PRINT_STATS(((b"PPDU's = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_ppdus);
    DP_PRINT_STATS(((b"Number of PPDU's with Punctured Preamble = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).pream_punct_cnt);
    DP_PRINT_STATS(((b"MPDU's Successful = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_mpdus_success);
    DP_PRINT_STATS(((b"MPDU's Tried = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_mpdus_tried);
    DP_PRINT_STATS(((b"Rate Info:\0".as_ptr()) as *const u8));
    dp_print_common_rates_info((((&raw mut ((*(peer_stats)).tx).pkt_type)) as *mut cdp_pkt_type));
    DP_PRINT_STATS(((b"SGI = 0.8us %u 0.4us %u 1.6us %u 3.2us %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"Wireless Mutlimedia \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\t Best effort = %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Background= %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Video = %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Voice = %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"Excess Retries per AC \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\t Best effort = %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Background= %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Video = %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Voice = %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    pnss = (((((((&raw mut ((*(peer_stats)).tx).nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    dp_print_nss((((&raw mut (nss))) as *mut u8), pnss, (((8 as i32)) as u32));
    DP_PRINT_STATS(((b"NSS(1-8) = %s\0".as_ptr()) as *const u8), (((&raw mut (nss))) as *mut u8));
    DP_PRINT_STATS(((b"Transmit Type :\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"MSDUs Success: SU %u, MU_MIMO %u, MU_OFDMA %u, MU_MIMO_OFDMA %u\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((2 as i32)) as isize))).num_msdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).num_msdu);
    DP_PRINT_STATS(((b"MPDUs Success: SU %u, MU_MIMO %u, MU_OFDMA %u, MU_MIMO_OFDMA %u\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((2 as i32)) as isize))).num_mpdu, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).num_mpdu);
    DP_PRINT_STATS(((b"MPDUs Tried: SU %u, MU_MIMO %u, MU_OFDMA %u, MU_MIMO_OFDMA %u\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((0 as i32)) as isize))).mpdu_tried, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((1 as i32)) as isize))).mpdu_tried, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((2 as i32)) as isize))).mpdu_tried, ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset(((3 as i32)) as isize))).mpdu_tried);
    {
        i = (0 as u8);
        '__kf_loop_1: while ((((i) as i32)) < ((64 as i32))) {
            index = (0 as u32);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) < ((((16 as i32)) as u32)))) && (((((i) as i32)) < ((64 as i32)))))) { break '__kf_loop_2; }
                    { let __old = index; let __nv = __old.wrapping_add(((snprintf((((((((&raw mut (mu_group_id))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((((((96 as i32)) as u32)).wrapping_sub(index))) as u64), ((b" %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize)))) as u32)); index = __nv; __nv };
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                }
            }
            DP_PRINT_STATS(((b"User position list for GID %02d->%u: [%s]\0".as_ptr()) as *const u8), ((((i) as i32)).wrapping_sub((16 as i32))), ((((i) as i32)).wrapping_sub((1 as i32))), (((&raw mut (mu_group_id))) as *mut u8));
        }
    }
    DP_PRINT_STATS(((b"Last Packet RU index [%u], Size [%u]\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).ru_start, ((*(peer_stats)).tx).ru_tones);
    DP_PRINT_STATS(((b"Aggregation:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Number of Msdu's Part of Amsdu = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).amsdu_cnt);
    DP_PRINT_STATS(((b"Number of Msdu's With No Msdu Level Aggregation = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).non_amsdu_cnt);
    if ((!(pdev).is_null()) && ((((*((*(pdev)).soc)).arch_ops).txrx_print_peer_stats).is_some())) {
        ((((*((*(pdev)).soc)).arch_ops).txrx_print_peer_stats).unwrap_unchecked())(peer_stats, (0 as u32));
    }
    DP_PRINT_STATS(((b"Node Rx Stats:\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_3; }
            DP_PRINT_STATS(((b"Ring Id = %u\0".as_ptr()) as *const u8), ((i) as i32));
            DP_PRINT_STATS(((b"\tPackets Received = %llu\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num);
            DP_PRINT_STATS(((b"\tBytes Received = %llu\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(peer_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes);
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_4; }
            DP_PRINT_STATS(((b"Packets Received on lmac[%u] = %llu ( %llu ),\0".as_ptr()) as *const u8), ((i) as i32), ((*((((&raw mut ((*(peer_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num, ((*((((&raw mut ((*(peer_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes);
        }
    }
    DP_PRINT_STATS(((b"Unicast Packets Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).unicast).num);
    DP_PRINT_STATS(((b"Unicast Bytes Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).unicast).bytes);
    DP_PRINT_STATS(((b"Multicast Packets Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).multicast).num);
    DP_PRINT_STATS(((b"Multicast Bytes Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).multicast).bytes);
    DP_PRINT_STATS(((b"Broadcast Packets Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).bcast).num);
    DP_PRINT_STATS(((b"Broadcast Bytes Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).bcast).bytes);
    DP_PRINT_STATS(((b"Packets Sent To Stack in TWT Session = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).to_stack_twt).num);
    DP_PRINT_STATS(((b"Bytes Sent To Stack in TWT Session = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).to_stack_twt).bytes);
    DP_PRINT_STATS(((b"Intra BSS Packets Received = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).rx).intra_bss).pkts).num);
    DP_PRINT_STATS(((b"Intra BSS Bytes Received = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).rx).intra_bss).pkts).bytes);
    DP_PRINT_STATS(((b"Intra BSS Packets Failed = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).rx).intra_bss).fail).num);
    DP_PRINT_STATS(((b"Intra BSS Bytes Failed = %llu\0".as_ptr()) as *const u8), ((((*(peer_stats)).rx).intra_bss).fail).bytes);
    DP_PRINT_STATS(((b"Intra BSS MDNS Packets Not Forwarded  = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).intra_bss).mdns_no_fwd);
    DP_PRINT_STATS(((b"Raw Packets Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).raw).num);
    DP_PRINT_STATS(((b"Raw Bytes Received = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).raw).bytes);
    DP_PRINT_STATS(((b"Errors: MIC Errors = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).mic_err);
    DP_PRINT_STATS(((b"Errors: Decryption Errors = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).decrypt_err);
    DP_PRINT_STATS(((b"Errors: PN Errors = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).pn_err);
    DP_PRINT_STATS(((b"Errors: OOR Errors = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).oor_err);
    DP_PRINT_STATS(((b"Errors: 2k Jump Errors = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).jump_2k_err);
    DP_PRINT_STATS(((b"Errors: RXDMA Wifi Parse Errors = %u\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).err).rxdma_wifi_parse_err);
    DP_PRINT_STATS(((b"Msdu's Received As Part of Ampdu = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).non_ampdu_cnt);
    DP_PRINT_STATS(((b"Msdu's Received As Ampdu = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).ampdu_cnt);
    DP_PRINT_STATS(((b"Msdu's Received Not Part of Amsdu's = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).non_amsdu_cnt);
    DP_PRINT_STATS(((b"MSDUs Received As Part of Amsdu = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).amsdu_cnt);
    DP_PRINT_STATS(((b"MSDU Rx Retries= %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_retries);
    DP_PRINT_STATS(((b"MPDU Rx Retries= %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).mpdu_retry_cnt);
    DP_PRINT_STATS(((b"NAWDS : \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tNawds multicast Drop Rx Packet = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).nawds_mcast_drop);
    DP_PRINT_STATS(((b" 3address multicast Drop Rx Packet = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).mcast_3addr_drop);
    DP_PRINT_STATS(((b"SGI = 0.8us %u 0.4us %u 1.6us %u 3.2us %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"Wireless Mutlimedia \0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\t Best effort = %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Background= %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Video = %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    DP_PRINT_STATS(((b"\t Voice = %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b" Total Rx PPDU Count = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_ppdus);
    DP_PRINT_STATS(((b" Total Rx MPDU Count = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_mpdus);
    DP_PRINT_STATS(((b"MSDU Reception Type\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"SU %u MU_MIMO %u MU_OFDMA %u MU_OFDMA_MIMO %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    DP_PRINT_STATS(((b"PPDU Reception Type\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"SU %u MU_MIMO %u MU_OFDMA %u MU_OFDMA_MIMO %u\0".as_ptr()) as *const u8), (*((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    dp_print_common_rates_info((((&raw mut ((*(peer_stats)).rx).pkt_type)) as *mut cdp_pkt_type));
    dp_print_common_ppdu_rates_info((((&raw mut ((*(peer_stats)).rx).su_ax_ppdu_cnt)) as *mut cdp_pkt_type), (((4 as i32)) as u32));
    dp_print_mu_ppdu_rates_info((((((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset(((0 as i32)) as isize))) as *mut cdp_rx_mu));
    pnss = (((((((&raw mut ((*(peer_stats)).rx).nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    dp_print_nss((((&raw mut (nss))) as *mut u8), pnss, (((8 as i32)) as u32));
    DP_PRINT_STATS(((b"MSDU Count\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tNSS(1-8) = %s\0".as_ptr()) as *const u8), (((&raw mut (nss))) as *mut u8));
    DP_PRINT_STATS(((b"reception mode SU\0".as_ptr()) as *const u8));
    pnss = (((((((&raw mut ((*(peer_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    dp_print_nss((((&raw mut (nss))) as *mut u8), pnss, (((8 as i32)) as u32));
    DP_PRINT_STATS(((b"\tPPDU Count\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tNSS(1-8) = %s\0".as_ptr()) as *const u8), (((&raw mut (nss))) as *mut u8));
    DP_PRINT_STATS(((b"\tMPDU OK = %u, MPDU Fail = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).mpdu_cnt_fcs_ok, ((*(peer_stats)).rx).mpdu_cnt_fcs_err);
    {
        rx_mu_type = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = rx_mu_type; let __nv = (__old).wrapping_add(1); rx_mu_type = __nv; __old }; }
            if !(((rx_mu_type) < ((((2 as i32)) as u32)))) { break '__kf_loop_5; }
            DP_PRINT_STATS(((b"reception mode %s\0".as_ptr()) as *const u8), (*((((&raw mut (mu_reception_mode))) as *mut *const u8)).wrapping_offset((rx_mu_type) as isize)));
            rx_mu = (((((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((rx_mu_type) as isize))) as *mut cdp_rx_mu);
            pnss = (((((((&raw mut (*(rx_mu)).ppdu_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
            dp_print_nss((((&raw mut (nss))) as *mut u8), pnss, (((8 as i32)) as u32));
            DP_PRINT_STATS(((b"\tPPDU Count\0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"\tNSS(1-8) = %s\0".as_ptr()) as *const u8), (((&raw mut (nss))) as *mut u8));
            DP_PRINT_STATS(((b"\tMPDU OK = %u, MPDU Fail = %u\0".as_ptr()) as *const u8), (*(rx_mu)).mpdu_cnt_fcs_ok, (*(rx_mu)).mpdu_cnt_fcs_err);
        }
    }
    DP_PRINT_STATS(((b"Aggregation:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"   Msdu's Part of Ampdu = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).ampdu_cnt);
    DP_PRINT_STATS(((b"   Msdu's With No Mpdu Level Aggregation = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).non_ampdu_cnt);
    DP_PRINT_STATS(((b"   Msdu's Part of Amsdu = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).amsdu_cnt);
    DP_PRINT_STATS(((b"   Msdu's With No Msdu Level Aggregation = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).non_amsdu_cnt);
    DP_PRINT_STATS(((b"MEC Packet Drop = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).mec_drop).num);
    DP_PRINT_STATS(((b"MEC Byte Drop = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).mec_drop).bytes);
    DP_PRINT_STATS(((b"Multipass Rx Packet Drop = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).multipass_rx_pkt_drop);
    DP_PRINT_STATS(((b"Peer Unauth Rx Packet Drop = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).peer_unauth_rx_pkt_drop);
    DP_PRINT_STATS(((b"Policy Check Rx Packet Drop = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).policy_check_drop);
    if ((!(pdev).is_null()) && ((((*((*(pdev)).soc)).arch_ops).txrx_print_peer_stats).is_some())) {
        ((((*((*(pdev)).soc)).arch_ops).txrx_print_peer_stats).unwrap_unchecked())(peer_stats, (((1 as i32)) as u32));
    }
}

// source line 11398
unsafe extern "C" fn dp_print_per_link_peer_stats(mut peer: *mut dp_peer, mut peer_stats: *mut cdp_peer_stats, mut num_links: u8) {
    let mut index: u8 = 0 as u8;
    let mut pdev: *mut dp_pdev = (*((*(peer)).vdev)).pdev;
    if (!((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
        return;
    }
    DP_PRINT_STATS(((b"Node Tx ML peer Stats:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Total Packet Completions = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).comp_pkt).num);
    DP_PRINT_STATS(((b"Total Bytes Completions = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).tx).comp_pkt).bytes);
    DP_PRINT_STATS(((b"Packets Failed = %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_failed);
    DP_PRINT_STATS(((b"Bytes and Packets transmitted  in last one sec:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tBytes transmitted in last sec: %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_byte_rate);
    DP_PRINT_STATS(((b"\tData transmitted in last sec: %u\0".as_ptr()) as *const u8), ((*(peer_stats)).tx).tx_data_rate);
    if (!((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())))) {
        dp_print_jitter_stats(peer, pdev);
        dp_peer_print_tx_delay_stats(pdev, peer);
    }
    DP_PRINT_STATS(((b"Node Rx ML peer Stats:\n\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"Packets Sent To Stack = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).to_stack).num);
    DP_PRINT_STATS(((b"Bytes Sent To Stack = %llu\0".as_ptr()) as *const u8), (((*(peer_stats)).rx).to_stack).bytes);
    DP_PRINT_STATS(((b"Bytes and Packets received in last one sec:\0".as_ptr()) as *const u8));
    DP_PRINT_STATS(((b"\tBytes received in last sec: %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_byte_rate);
    DP_PRINT_STATS(((b"\tData received in last sec: %u\0".as_ptr()) as *const u8), ((*(peer_stats)).rx).rx_data_rate);
    if (!((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())))) {
        dp_peer_print_rx_delay_stats(pdev, peer);
    }
    dp_peer_print_reo_qref_table(peer);
    DP_PRINT_STATS(((b"Per Link TxRx Stats:\n\0".as_ptr()) as *const u8));
    {
        index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as i32)) < (((num_links) as i32)))) { break '__kf_loop_1; }
            DP_PRINT_STATS(((b"Link %u TxRx Stats:\n\0".as_ptr()) as *const u8), ((index) as i32));
            dp_print_per_link_peer_txrx_stats(((((peer_stats).wrapping_offset((index) as isize))) as *mut cdp_peer_stats), pdev);
        }
    }
}

// source line 11447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_per_link_stats(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8) {
    let mut link_peers_info: dp_mld_link_peers = core::mem::zeroed::<dp_mld_link_peers>();
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut ml_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_fail: {
        ml_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
        soc = ((soc_hdl) as *mut dp_soc);
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((8 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %u\0".as_ptr()) as *const u8), ((b"dp_print_per_link_stats\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return;
        }
        peer = dp_vdev_bss_peer_ref_n_get(soc, vdev, (((8 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL, vdev_id: %u\0".as_ptr()) as *const u8), ((b"dp_print_per_link_stats\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            dp_vdev_unref_delete(soc, vdev, (((8 as i32)) as u32));
            return;
        }
        if (((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())) {
            ml_peer = (*(peer)).mld_peer;
        }
        if !(ml_peer).is_null() {
            dp_get_link_peers_ref_from_mld_peer(soc, ml_peer, (((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((8 as i32)) as u32));
            peer_stats = ((__qdf_mem_malloc((((4032u64)).wrapping_mul((((link_peers_info).num_links) as u64))), ((b"dp_print_per_link_stats\0".as_ptr()) as *const u8), (((11473 as i32)) as u32))) as *mut cdp_peer_stats);
            if (!(!(peer_stats).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed, vdev_id: %u, ML peer_id: %u\0".as_ptr()) as *const u8), ((b"dp_print_per_link_stats\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(ml_peer)).peer_id) as i32));
                dp_release_link_peers_ref((((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((8 as i32)) as u32));
                break '__lbl_fail;
            }
            dp_get_per_link_peer_stats(ml_peer, peer_stats, (*(ml_peer)).peer_type, (link_peers_info).num_links);
            dp_print_per_link_peer_stats(ml_peer, peer_stats, (link_peers_info).num_links);
            dp_release_link_peers_ref((((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((8 as i32)) as u32));
            __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
        } else {
            peer_stats = ((__qdf_mem_malloc((4032u64), ((b"dp_print_per_link_stats\0".as_ptr()) as *const u8), (((11491 as i32)) as u32))) as *mut cdp_peer_stats);
            if (!(!(peer_stats).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed, vdev_id: %u, peer_id: %u\0".as_ptr()) as *const u8), ((b"dp_print_per_link_stats\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(peer)).peer_id) as i32));
                break '__lbl_fail;
            }
            dp_get_peer_stats(peer, peer_stats);
            dp_print_peer_stats(peer, peer_stats);
            __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
        }
    } // label: fail
    dp_peer_unref_delete(peer, (((8 as i32)) as u32));
    dp_vdev_unref_delete(soc, vdev, (((8 as i32)) as u32));
}

// source line 11815
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_update_proto_stats(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut ring_id: u8, mut level: u8) {
}

