// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_link_force
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/src/wlan_mlo_link_force.c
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
    pub static disallow_mlo_mode_table_sbs_low_share: [[disallow_mlo_modes; 10]; 17] = unsafe { { let mut __init: [[disallow_mlo_modes; 10]; 17] = core::mem::zeroed();
__init[7][0].allow_mcc = (0 as u32);
__init[7][0].disallow_mcc = (0 as u32);
__init[7][1].allow_mcc = (0 as u32);
__init[7][1].disallow_mcc = (0 as u32);
__init[7][2].allow_mcc = (0 as u32);
__init[7][2].disallow_mcc = (0 as u32);
__init[7][3].allow_mcc = (0 as u32);
__init[7][3].disallow_mcc = (((64 as i32)) as u32);
__init[7][4].allow_mcc = (0 as u32);
__init[7][4].disallow_mcc = (0 as u32);
__init[7][5].allow_mcc = (((64 as i32)) as u32);
__init[7][5].disallow_mcc = (((64 as i32)) as u32);
__init[7][6].allow_mcc = (0 as u32);
__init[7][6].disallow_mcc = (0 as u32);
__init[7][7].allow_mcc = (0 as u32);
__init[7][7].disallow_mcc = (0 as u32);
__init[7][8].allow_mcc = (0 as u32);
__init[7][8].disallow_mcc = (0 as u32);
__init[7][9].allow_mcc = (0 as u32);
__init[7][9].disallow_mcc = (0 as u32);
__init[8][0].allow_mcc = (0 as u32);
__init[8][0].disallow_mcc = (0 as u32);
__init[8][1].allow_mcc = (0 as u32);
__init[8][1].disallow_mcc = (0 as u32);
__init[8][2].allow_mcc = (0 as u32);
__init[8][2].disallow_mcc = (((128 as i32)) as u32);
__init[8][3].allow_mcc = (0 as u32);
__init[8][3].disallow_mcc = (0 as u32);
__init[8][4].allow_mcc = (0 as u32);
__init[8][4].disallow_mcc = (0 as u32);
__init[8][5].allow_mcc = (0 as u32);
__init[8][5].disallow_mcc = (0 as u32);
__init[8][6].allow_mcc = (((128 as i32)) as u32);
__init[8][6].disallow_mcc = (((128 as i32)) as u32);
__init[8][7].allow_mcc = (0 as u32);
__init[8][7].disallow_mcc = (0 as u32);
__init[8][8].allow_mcc = (0 as u32);
__init[8][8].disallow_mcc = (0 as u32);
__init[8][9].allow_mcc = (0 as u32);
__init[8][9].disallow_mcc = (0 as u32);
__init[4][0].allow_mcc = (0 as u32);
__init[4][0].disallow_mcc = (0 as u32);
__init[4][1].allow_mcc = (0 as u32);
__init[4][1].disallow_mcc = (((8 as i32)) as u32);
__init[4][2].allow_mcc = (((1 as i32)) as u32);
__init[4][2].disallow_mcc = (((1 as i32)) as u32);
__init[4][3].allow_mcc = (((1 as i32)) as u32);
__init[4][3].disallow_mcc = (((1 as i32)) as u32);
__init[4][4].allow_mcc = (((1 as i32)) as u32);
__init[4][4].disallow_mcc = (((1 as i32)) as u32);
__init[4][5].allow_mcc = (((1 as i32)) as u32);
__init[4][5].disallow_mcc = (((1 as i32)) as u32);
__init[4][6].allow_mcc = (((1 as i32)) as u32);
__init[4][6].disallow_mcc = (((1 as i32)) as u32);
__init[4][7].allow_mcc = (((1 as i32)) as u32);
__init[4][7].disallow_mcc = (((1 as i32)) as u32);
__init[4][8].allow_mcc = (((1 as i32)) as u32);
__init[4][8].disallow_mcc = (((1 as i32)) as u32);
__init[4][9].allow_mcc = (((8 as i32)) as u32);
__init[4][9].disallow_mcc = (((8 as i32)) as u32);
__init[5][0].allow_mcc = (((16 as i32)) as u32);
__init[5][0].disallow_mcc = (((16 as i32)) as u32);
__init[5][1].allow_mcc = (((16 as i32)) as u32);
__init[5][1].disallow_mcc = (((16 as i32)) as u32);
__init[5][2].allow_mcc = (((16 as i32)) as u32);
__init[5][2].disallow_mcc = (((16 as i32)) as u32);
__init[5][3].allow_mcc = (((18 as i32)) as u32);
__init[5][3].disallow_mcc = (((18 as i32)) as u32);
__init[5][4].allow_mcc = (((18 as i32)) as u32);
__init[5][4].disallow_mcc = (((18 as i32)) as u32);
__init[5][5].allow_mcc = (((18 as i32)) as u32);
__init[5][5].disallow_mcc = (((18 as i32)) as u32);
__init[5][6].allow_mcc = (((16 as i32)) as u32);
__init[5][6].disallow_mcc = (((16 as i32)) as u32);
__init[5][7].allow_mcc = (((16 as i32)) as u32);
__init[5][7].disallow_mcc = (((16 as i32)) as u32);
__init[5][8].allow_mcc = (((18 as i32)) as u32);
__init[5][8].disallow_mcc = (((18 as i32)) as u32);
__init[5][9].allow_mcc = (((16 as i32)) as u32);
__init[5][9].disallow_mcc = (((16 as i32)) as u32);
__init[6][0].allow_mcc = (((32 as i32)) as u32);
__init[6][0].disallow_mcc = (((32 as i32)) as u32);
__init[6][1].allow_mcc = (((32 as i32)) as u32);
__init[6][1].disallow_mcc = (((32 as i32)) as u32);
__init[6][2].allow_mcc = (((36 as i32)) as u32);
__init[6][2].disallow_mcc = (((36 as i32)) as u32);
__init[6][3].allow_mcc = (((36 as i32)) as u32);
__init[6][3].disallow_mcc = (((36 as i32)) as u32);
__init[6][4].allow_mcc = (((36 as i32)) as u32);
__init[6][4].disallow_mcc = (((36 as i32)) as u32);
__init[6][5].allow_mcc = (((36 as i32)) as u32);
__init[6][5].disallow_mcc = (((36 as i32)) as u32);
__init[6][6].allow_mcc = (((36 as i32)) as u32);
__init[6][6].disallow_mcc = (((36 as i32)) as u32);
__init[6][7].allow_mcc = (((36 as i32)) as u32);
__init[6][7].disallow_mcc = (((36 as i32)) as u32);
__init[6][8].allow_mcc = (((36 as i32)) as u32);
__init[6][8].disallow_mcc = (((36 as i32)) as u32);
__init[6][9].allow_mcc = (((32 as i32)) as u32);
__init[6][9].disallow_mcc = (((32 as i32)) as u32);
__init } };
    pub static disallow_mlo_mode_table_sbs_upper_share: [[disallow_mlo_modes; 10]; 17] = unsafe { { let mut __init: [[disallow_mlo_modes; 10]; 17] = core::mem::zeroed();
__init[7][0].allow_mcc = (0 as u32);
__init[7][0].disallow_mcc = (0 as u32);
__init[7][1].allow_mcc = (0 as u32);
__init[7][1].disallow_mcc = (0 as u32);
__init[7][2].allow_mcc = (0 as u32);
__init[7][2].disallow_mcc = (0 as u32);
__init[7][3].allow_mcc = (0 as u32);
__init[7][3].disallow_mcc = (((64 as i32)) as u32);
__init[7][4].allow_mcc = (0 as u32);
__init[7][4].disallow_mcc = (0 as u32);
__init[7][5].allow_mcc = (((64 as i32)) as u32);
__init[7][5].disallow_mcc = (((64 as i32)) as u32);
__init[7][6].allow_mcc = (0 as u32);
__init[7][6].disallow_mcc = (0 as u32);
__init[7][7].allow_mcc = (0 as u32);
__init[7][7].disallow_mcc = (0 as u32);
__init[7][8].allow_mcc = (0 as u32);
__init[7][8].disallow_mcc = (0 as u32);
__init[7][9].allow_mcc = (0 as u32);
__init[7][9].disallow_mcc = (0 as u32);
__init[8][0].allow_mcc = (0 as u32);
__init[8][0].disallow_mcc = (0 as u32);
__init[8][1].allow_mcc = (0 as u32);
__init[8][1].disallow_mcc = (0 as u32);
__init[8][2].allow_mcc = (0 as u32);
__init[8][2].disallow_mcc = (((128 as i32)) as u32);
__init[8][3].allow_mcc = (0 as u32);
__init[8][3].disallow_mcc = (0 as u32);
__init[8][4].allow_mcc = (0 as u32);
__init[8][4].disallow_mcc = (0 as u32);
__init[8][5].allow_mcc = (0 as u32);
__init[8][5].disallow_mcc = (0 as u32);
__init[8][6].allow_mcc = (((128 as i32)) as u32);
__init[8][6].disallow_mcc = (((128 as i32)) as u32);
__init[8][7].allow_mcc = (0 as u32);
__init[8][7].disallow_mcc = (0 as u32);
__init[8][8].allow_mcc = (0 as u32);
__init[8][8].disallow_mcc = (0 as u32);
__init[8][9].allow_mcc = (0 as u32);
__init[8][9].disallow_mcc = (0 as u32);
__init[4][0].allow_mcc = (0 as u32);
__init[4][0].disallow_mcc = (0 as u32);
__init[4][1].allow_mcc = (0 as u32);
__init[4][1].disallow_mcc = (((8 as i32)) as u32);
__init[4][2].allow_mcc = (((1 as i32)) as u32);
__init[4][2].disallow_mcc = (((1 as i32)) as u32);
__init[4][3].allow_mcc = (((1 as i32)) as u32);
__init[4][3].disallow_mcc = (((1 as i32)) as u32);
__init[4][4].allow_mcc = (((1 as i32)) as u32);
__init[4][4].disallow_mcc = (((1 as i32)) as u32);
__init[4][5].allow_mcc = (((1 as i32)) as u32);
__init[4][5].disallow_mcc = (((1 as i32)) as u32);
__init[4][6].allow_mcc = (((1 as i32)) as u32);
__init[4][6].disallow_mcc = (((1 as i32)) as u32);
__init[4][7].allow_mcc = (((1 as i32)) as u32);
__init[4][7].disallow_mcc = (((1 as i32)) as u32);
__init[4][8].allow_mcc = (((1 as i32)) as u32);
__init[4][8].disallow_mcc = (((1 as i32)) as u32);
__init[4][9].allow_mcc = (((8 as i32)) as u32);
__init[4][9].disallow_mcc = (((8 as i32)) as u32);
__init[5][0].allow_mcc = (((16 as i32)) as u32);
__init[5][0].disallow_mcc = (((16 as i32)) as u32);
__init[5][1].allow_mcc = (((16 as i32)) as u32);
__init[5][1].disallow_mcc = (((16 as i32)) as u32);
__init[5][2].allow_mcc = (((18 as i32)) as u32);
__init[5][2].disallow_mcc = (((18 as i32)) as u32);
__init[5][3].allow_mcc = (((18 as i32)) as u32);
__init[5][3].disallow_mcc = (((18 as i32)) as u32);
__init[5][4].allow_mcc = (((18 as i32)) as u32);
__init[5][4].disallow_mcc = (((18 as i32)) as u32);
__init[5][5].allow_mcc = (((18 as i32)) as u32);
__init[5][5].disallow_mcc = (((18 as i32)) as u32);
__init[5][6].allow_mcc = (((18 as i32)) as u32);
__init[5][6].disallow_mcc = (((18 as i32)) as u32);
__init[5][7].allow_mcc = (((18 as i32)) as u32);
__init[5][7].disallow_mcc = (((18 as i32)) as u32);
__init[5][8].allow_mcc = (((18 as i32)) as u32);
__init[5][8].disallow_mcc = (((18 as i32)) as u32);
__init[5][9].allow_mcc = (((16 as i32)) as u32);
__init[5][9].disallow_mcc = (((16 as i32)) as u32);
__init[6][0].allow_mcc = (((32 as i32)) as u32);
__init[6][0].disallow_mcc = (((32 as i32)) as u32);
__init[6][1].allow_mcc = (((32 as i32)) as u32);
__init[6][1].disallow_mcc = (((32 as i32)) as u32);
__init[6][2].allow_mcc = (((36 as i32)) as u32);
__init[6][2].disallow_mcc = (((36 as i32)) as u32);
__init[6][3].allow_mcc = (((32 as i32)) as u32);
__init[6][3].disallow_mcc = (((32 as i32)) as u32);
__init[6][4].allow_mcc = (((36 as i32)) as u32);
__init[6][4].disallow_mcc = (((36 as i32)) as u32);
__init[6][5].allow_mcc = (((32 as i32)) as u32);
__init[6][5].disallow_mcc = (((32 as i32)) as u32);
__init[6][6].allow_mcc = (((36 as i32)) as u32);
__init[6][6].disallow_mcc = (((36 as i32)) as u32);
__init[6][7].allow_mcc = (((36 as i32)) as u32);
__init[6][7].disallow_mcc = (((36 as i32)) as u32);
__init[6][8].allow_mcc = (((32 as i32)) as u32);
__init[6][8].disallow_mcc = (((32 as i32)) as u32);
__init[6][9].allow_mcc = (((32 as i32)) as u32);
__init[6][9].disallow_mcc = (((32 as i32)) as u32);
__init } };
    pub static disallow_mlo_mode_table_sbs_switchable: [[disallow_mlo_modes; 10]; 17] = unsafe { { let mut __init: [[disallow_mlo_modes; 10]; 17] = core::mem::zeroed();
__init[7][0].allow_mcc = (0 as u32);
__init[7][0].disallow_mcc = (0 as u32);
__init[7][1].allow_mcc = (0 as u32);
__init[7][1].disallow_mcc = (0 as u32);
__init[7][2].allow_mcc = (0 as u32);
__init[7][2].disallow_mcc = (0 as u32);
__init[7][3].allow_mcc = (0 as u32);
__init[7][3].disallow_mcc = (((64 as i32)) as u32);
__init[7][4].allow_mcc = (0 as u32);
__init[7][4].disallow_mcc = (0 as u32);
__init[7][5].allow_mcc = (((64 as i32)) as u32);
__init[7][5].disallow_mcc = (((64 as i32)) as u32);
__init[7][6].allow_mcc = (0 as u32);
__init[7][6].disallow_mcc = (0 as u32);
__init[7][7].allow_mcc = (0 as u32);
__init[7][7].disallow_mcc = (0 as u32);
__init[7][8].allow_mcc = (0 as u32);
__init[7][8].disallow_mcc = (0 as u32);
__init[7][9].allow_mcc = (0 as u32);
__init[7][9].disallow_mcc = (0 as u32);
__init[8][0].allow_mcc = (0 as u32);
__init[8][0].disallow_mcc = (0 as u32);
__init[8][1].allow_mcc = (0 as u32);
__init[8][1].disallow_mcc = (0 as u32);
__init[8][2].allow_mcc = (0 as u32);
__init[8][2].disallow_mcc = (((128 as i32)) as u32);
__init[8][3].allow_mcc = (0 as u32);
__init[8][3].disallow_mcc = (0 as u32);
__init[8][4].allow_mcc = (0 as u32);
__init[8][4].disallow_mcc = (0 as u32);
__init[8][5].allow_mcc = (0 as u32);
__init[8][5].disallow_mcc = (0 as u32);
__init[8][6].allow_mcc = (((128 as i32)) as u32);
__init[8][6].disallow_mcc = (((128 as i32)) as u32);
__init[8][7].allow_mcc = (0 as u32);
__init[8][7].disallow_mcc = (0 as u32);
__init[8][8].allow_mcc = (0 as u32);
__init[8][8].disallow_mcc = (0 as u32);
__init[8][9].allow_mcc = (0 as u32);
__init[8][9].disallow_mcc = (0 as u32);
__init[4][0].allow_mcc = (0 as u32);
__init[4][0].disallow_mcc = (0 as u32);
__init[4][1].allow_mcc = (0 as u32);
__init[4][1].disallow_mcc = (((8 as i32)) as u32);
__init[4][2].allow_mcc = (((1 as i32)) as u32);
__init[4][2].disallow_mcc = (((1 as i32)) as u32);
__init[4][3].allow_mcc = (((1 as i32)) as u32);
__init[4][3].disallow_mcc = (((1 as i32)) as u32);
__init[4][4].allow_mcc = (((1 as i32)) as u32);
__init[4][4].disallow_mcc = (((1 as i32)) as u32);
__init[4][5].allow_mcc = (((1 as i32)) as u32);
__init[4][5].disallow_mcc = (((1 as i32)) as u32);
__init[4][6].allow_mcc = (((1 as i32)) as u32);
__init[4][6].disallow_mcc = (((1 as i32)) as u32);
__init[4][7].allow_mcc = (((1 as i32)) as u32);
__init[4][7].disallow_mcc = (((1 as i32)) as u32);
__init[4][8].allow_mcc = (((1 as i32)) as u32);
__init[4][8].disallow_mcc = (((1 as i32)) as u32);
__init[4][9].allow_mcc = (((8 as i32)) as u32);
__init[4][9].disallow_mcc = (((8 as i32)) as u32);
__init[5][0].allow_mcc = (((16 as i32)) as u32);
__init[5][0].disallow_mcc = (((16 as i32)) as u32);
__init[5][1].allow_mcc = (((16 as i32)) as u32);
__init[5][1].disallow_mcc = (((16 as i32)) as u32);
__init[5][2].allow_mcc = (((16 as i32)) as u32);
__init[5][2].disallow_mcc = (((16 as i32)) as u32);
__init[5][3].allow_mcc = (((18 as i32)) as u32);
__init[5][3].disallow_mcc = (((18 as i32)) as u32);
__init[5][4].allow_mcc = (((18 as i32)) as u32);
__init[5][4].disallow_mcc = (((18 as i32)) as u32);
__init[5][5].allow_mcc = (((18 as i32)) as u32);
__init[5][5].disallow_mcc = (((18 as i32)) as u32);
__init[5][6].allow_mcc = (((16 as i32)) as u32);
__init[5][6].disallow_mcc = (((16 as i32)) as u32);
__init[5][7].allow_mcc = (((16 as i32)) as u32);
__init[5][7].disallow_mcc = (((16 as i32)) as u32);
__init[5][8].allow_mcc = (((18 as i32)) as u32);
__init[5][8].disallow_mcc = (((18 as i32)) as u32);
__init[5][9].allow_mcc = (((16 as i32)) as u32);
__init[5][9].disallow_mcc = (((16 as i32)) as u32);
__init[6][0].allow_mcc = (((32 as i32)) as u32);
__init[6][0].disallow_mcc = (((32 as i32)) as u32);
__init[6][1].allow_mcc = (((32 as i32)) as u32);
__init[6][1].disallow_mcc = (((32 as i32)) as u32);
__init[6][2].allow_mcc = (((36 as i32)) as u32);
__init[6][2].disallow_mcc = (((36 as i32)) as u32);
__init[6][3].allow_mcc = (((32 as i32)) as u32);
__init[6][3].disallow_mcc = (((32 as i32)) as u32);
__init[6][4].allow_mcc = (((36 as i32)) as u32);
__init[6][4].disallow_mcc = (((36 as i32)) as u32);
__init[6][5].allow_mcc = (((32 as i32)) as u32);
__init[6][5].disallow_mcc = (((32 as i32)) as u32);
__init[6][6].allow_mcc = (((36 as i32)) as u32);
__init[6][6].disallow_mcc = (((36 as i32)) as u32);
__init[6][7].allow_mcc = (((36 as i32)) as u32);
__init[6][7].disallow_mcc = (((36 as i32)) as u32);
__init[6][8].allow_mcc = (((32 as i32)) as u32);
__init[6][8].disallow_mcc = (((32 as i32)) as u32);
__init[6][9].allow_mcc = (((32 as i32)) as u32);
__init[6][9].disallow_mcc = (((32 as i32)) as u32);
__init } };
    pub static disallow_mlo_mode_table_dbs: [[disallow_mlo_modes; 10]; 17] = unsafe { { let mut __init: [[disallow_mlo_modes; 10]; 17] = core::mem::zeroed();
__init[7][0].allow_mcc = (0 as u32);
__init[7][0].disallow_mcc = (0 as u32);
__init[7][1].allow_mcc = (0 as u32);
__init[7][1].disallow_mcc = (0 as u32);
__init[7][2].allow_mcc = (0 as u32);
__init[7][2].disallow_mcc = (0 as u32);
__init[7][3].allow_mcc = (0 as u32);
__init[7][3].disallow_mcc = (((64 as i32)) as u32);
__init[7][4].allow_mcc = (0 as u32);
__init[7][4].disallow_mcc = (0 as u32);
__init[7][5].allow_mcc = (((64 as i32)) as u32);
__init[7][5].disallow_mcc = (((64 as i32)) as u32);
__init[7][6].allow_mcc = (0 as u32);
__init[7][6].disallow_mcc = (0 as u32);
__init[7][7].allow_mcc = (0 as u32);
__init[7][7].disallow_mcc = (0 as u32);
__init[7][8].allow_mcc = (0 as u32);
__init[7][8].disallow_mcc = (0 as u32);
__init[7][9].allow_mcc = (0 as u32);
__init[7][9].disallow_mcc = (0 as u32);
__init[8][0].allow_mcc = (0 as u32);
__init[8][0].disallow_mcc = (0 as u32);
__init[8][1].allow_mcc = (0 as u32);
__init[8][1].disallow_mcc = (0 as u32);
__init[8][2].allow_mcc = (0 as u32);
__init[8][2].disallow_mcc = (((128 as i32)) as u32);
__init[8][3].allow_mcc = (0 as u32);
__init[8][3].disallow_mcc = (0 as u32);
__init[8][4].allow_mcc = (0 as u32);
__init[8][4].disallow_mcc = (0 as u32);
__init[8][5].allow_mcc = (0 as u32);
__init[8][5].disallow_mcc = (0 as u32);
__init[8][6].allow_mcc = (((128 as i32)) as u32);
__init[8][6].disallow_mcc = (((128 as i32)) as u32);
__init[8][7].allow_mcc = (0 as u32);
__init[8][7].disallow_mcc = (0 as u32);
__init[8][8].allow_mcc = (0 as u32);
__init[8][8].disallow_mcc = (0 as u32);
__init[8][9].allow_mcc = (0 as u32);
__init[8][9].disallow_mcc = (0 as u32);
__init[4][0].allow_mcc = (((8 as i32)) as u32);
__init[4][0].disallow_mcc = (((8 as i32)) as u32);
__init[4][1].allow_mcc = (((8 as i32)) as u32);
__init[4][1].disallow_mcc = (((8 as i32)) as u32);
__init[4][2].allow_mcc = (((9 as i32)) as u32);
__init[4][2].disallow_mcc = (((9 as i32)) as u32);
__init[4][3].allow_mcc = (((9 as i32)) as u32);
__init[4][3].disallow_mcc = (((9 as i32)) as u32);
__init[4][4].allow_mcc = (((9 as i32)) as u32);
__init[4][4].disallow_mcc = (((9 as i32)) as u32);
__init[4][5].allow_mcc = (((9 as i32)) as u32);
__init[4][5].disallow_mcc = (((9 as i32)) as u32);
__init[4][6].allow_mcc = (((9 as i32)) as u32);
__init[4][6].disallow_mcc = (((9 as i32)) as u32);
__init[4][7].allow_mcc = (((9 as i32)) as u32);
__init[4][7].disallow_mcc = (((9 as i32)) as u32);
__init[4][8].allow_mcc = (((9 as i32)) as u32);
__init[4][8].disallow_mcc = (((9 as i32)) as u32);
__init[4][9].allow_mcc = (((8 as i32)) as u32);
__init[4][9].disallow_mcc = (((8 as i32)) as u32);
__init[5][0].allow_mcc = (((16 as i32)) as u32);
__init[5][0].disallow_mcc = (((16 as i32)) as u32);
__init[5][1].allow_mcc = (((16 as i32)) as u32);
__init[5][1].disallow_mcc = (((16 as i32)) as u32);
__init[5][2].allow_mcc = (((18 as i32)) as u32);
__init[5][2].disallow_mcc = (((18 as i32)) as u32);
__init[5][3].allow_mcc = (((18 as i32)) as u32);
__init[5][3].disallow_mcc = (((18 as i32)) as u32);
__init[5][4].allow_mcc = (((18 as i32)) as u32);
__init[5][4].disallow_mcc = (((18 as i32)) as u32);
__init[5][5].allow_mcc = (((18 as i32)) as u32);
__init[5][5].disallow_mcc = (((18 as i32)) as u32);
__init[5][6].allow_mcc = (((18 as i32)) as u32);
__init[5][6].disallow_mcc = (((18 as i32)) as u32);
__init[5][7].allow_mcc = (((18 as i32)) as u32);
__init[5][7].disallow_mcc = (((18 as i32)) as u32);
__init[5][8].allow_mcc = (((18 as i32)) as u32);
__init[5][8].disallow_mcc = (((18 as i32)) as u32);
__init[5][9].allow_mcc = (((16 as i32)) as u32);
__init[5][9].disallow_mcc = (((16 as i32)) as u32);
__init[6][0].allow_mcc = (((32 as i32)) as u32);
__init[6][0].disallow_mcc = (((32 as i32)) as u32);
__init[6][1].allow_mcc = (((32 as i32)) as u32);
__init[6][1].disallow_mcc = (((32 as i32)) as u32);
__init[6][2].allow_mcc = (((36 as i32)) as u32);
__init[6][2].disallow_mcc = (((36 as i32)) as u32);
__init[6][3].allow_mcc = (((36 as i32)) as u32);
__init[6][3].disallow_mcc = (((36 as i32)) as u32);
__init[6][4].allow_mcc = (((36 as i32)) as u32);
__init[6][4].disallow_mcc = (((36 as i32)) as u32);
__init[6][5].allow_mcc = (((36 as i32)) as u32);
__init[6][5].disallow_mcc = (((36 as i32)) as u32);
__init[6][6].allow_mcc = (((36 as i32)) as u32);
__init[6][6].disallow_mcc = (((36 as i32)) as u32);
__init[6][7].allow_mcc = (((36 as i32)) as u32);
__init[6][7].disallow_mcc = (((36 as i32)) as u32);
__init[6][8].allow_mcc = (((36 as i32)) as u32);
__init[6][8].disallow_mcc = (((36 as i32)) as u32);
__init[6][9].allow_mcc = (((32 as i32)) as u32);
__init[6][9].disallow_mcc = (((32 as i32)) as u32);
__init } };
    pub static home_channel_maps: [u32; 17] = unsafe { { let mut __init: [u32; 17] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((1 as i32)) as u32);
__init[2] = (((256 as i32)) as u32);
__init[3] = (((65536 as i32)) as u32);
__init[4] = (((65792 as i32)) as u32);
__init[5] = (((131072 as i32)) as u32);
__init[6] = (((512 as i32)) as u32);
__init[7] = (((257 as i32)) as u32);
__init[8] = (((65537 as i32)) as u32);
__init[9] = (((2 as i32)) as u32);
__init[10] = (((65793 as i32)) as u32);
__init[11] = (((513 as i32)) as u32);
__init[12] = (((131073 as i32)) as u32);
__init[13] = (((66048 as i32)) as u32);
__init[14] = (((131328 as i32)) as u32);
__init[15] = (((768 as i32)) as u32);
__init[16] = (((196608 as i32)) as u32);
__init } };
    pub static sap_force_inactive_table_lowshare_rd: [[force_inactive_modes; 10]; 17] = unsafe { { let mut __init: [[force_inactive_modes; 10]; 17] = core::mem::zeroed();
__init[4][0].force_inactive_hc_id = (0 as u32);
__init[4][0].force_inactive_num_hc_id = (0 as u32);
__init[4][1].force_inactive_hc_id = (0 as u32);
__init[4][1].force_inactive_num_hc_id = (0 as u32);
__init[4][2].force_inactive_hc_id = (0 as u32);
__init[4][2].force_inactive_num_hc_id = (0 as u32);
__init[4][3].force_inactive_hc_id = (0 as u32);
__init[4][3].force_inactive_num_hc_id = (0 as u32);
__init[6][0].force_inactive_hc_id = (0 as u32);
__init[6][0].force_inactive_num_hc_id = (0 as u32);
__init[6][1].force_inactive_hc_id = (0 as u32);
__init[6][1].force_inactive_num_hc_id = (0 as u32);
__init[6][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[6][2].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[6][3].force_inactive_hc_id = (0 as u32);
__init[6][3].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[5][0].force_inactive_hc_id = (0 as u32);
__init[5][0].force_inactive_num_hc_id = (0 as u32);
__init[5][1].force_inactive_hc_id = (0 as u32);
__init[5][1].force_inactive_num_hc_id = (0 as u32);
__init[5][2].force_inactive_hc_id = (0 as u32);
__init[5][2].force_inactive_num_hc_id = (0 as u32);
__init[5][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[5][3].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[10][0].force_inactive_hc_id = (0 as u32);
__init[10][0].force_inactive_num_hc_id = (0 as u32);
__init[10][1].force_inactive_hc_id = (0 as u32);
__init[10][1].force_inactive_num_hc_id = (0 as u32);
__init[10][2].force_inactive_hc_id = (0 as u32);
__init[10][2].force_inactive_num_hc_id = (((8 as i32)) as u32);
__init[10][3].force_inactive_hc_id = (0 as u32);
__init[10][3].force_inactive_num_hc_id = (((7 as i32)) as u32);
__init[11][0].force_inactive_hc_id = (0 as u32);
__init[11][0].force_inactive_num_hc_id = (0 as u32);
__init[11][1].force_inactive_hc_id = (0 as u32);
__init[11][1].force_inactive_num_hc_id = (0 as u32);
__init[11][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[11][2].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[11][3].force_inactive_hc_id = (0 as u32);
__init[11][3].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[12][0].force_inactive_hc_id = (0 as u32);
__init[12][0].force_inactive_num_hc_id = (0 as u32);
__init[12][1].force_inactive_hc_id = (0 as u32);
__init[12][1].force_inactive_num_hc_id = (0 as u32);
__init[12][2].force_inactive_hc_id = (0 as u32);
__init[12][2].force_inactive_num_hc_id = (0 as u32);
__init[12][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[12][3].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[13][0].force_inactive_hc_id = (0 as u32);
__init[13][0].force_inactive_num_hc_id = (0 as u32);
__init[13][1].force_inactive_hc_id = (0 as u32);
__init[13][1].force_inactive_num_hc_id = (0 as u32);
__init[13][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[13][2].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[13][3].force_inactive_hc_id = (0 as u32);
__init[13][3].force_inactive_num_hc_id = (0 as u32);
__init[14][0].force_inactive_hc_id = (0 as u32);
__init[14][0].force_inactive_num_hc_id = (0 as u32);
__init[14][1].force_inactive_hc_id = (0 as u32);
__init[14][1].force_inactive_num_hc_id = (0 as u32);
__init[14][2].force_inactive_hc_id = (0 as u32);
__init[14][2].force_inactive_num_hc_id = (0 as u32);
__init[14][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[14][3].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[15][0].force_inactive_hc_id = (0 as u32);
__init[15][0].force_inactive_num_hc_id = (0 as u32);
__init[15][1].force_inactive_hc_id = (0 as u32);
__init[15][1].force_inactive_num_hc_id = (0 as u32);
__init[15][2].force_inactive_hc_id = (((15 as i32)) as u32);
__init[15][2].force_inactive_num_hc_id = (((15 as i32)) as u32);
__init[15][3].force_inactive_hc_id = (((15 as i32)) as u32);
__init[15][3].force_inactive_num_hc_id = (((15 as i32)) as u32);
__init[16][0].force_inactive_hc_id = (0 as u32);
__init[16][0].force_inactive_num_hc_id = (0 as u32);
__init[16][1].force_inactive_hc_id = (0 as u32);
__init[16][1].force_inactive_num_hc_id = (0 as u32);
__init[16][2].force_inactive_hc_id = (0 as u32);
__init[16][2].force_inactive_num_hc_id = (0 as u32);
__init[16][3].force_inactive_hc_id = (((16 as i32)) as u32);
__init[16][3].force_inactive_num_hc_id = (((16 as i32)) as u32);
__init } };
    pub static sap_force_inactive_table_dbs_rd: [[force_inactive_modes; 10]; 17] = unsafe { { let mut __init: [[force_inactive_modes; 10]; 17] = core::mem::zeroed();
__init[4][0].force_inactive_hc_id = (0 as u32);
__init[4][0].force_inactive_num_hc_id = (0 as u32);
__init[4][1].force_inactive_hc_id = (0 as u32);
__init[4][1].force_inactive_num_hc_id = (0 as u32);
__init[4][2].force_inactive_hc_id = (((4 as i32)) as u32);
__init[4][2].force_inactive_num_hc_id = (((4 as i32)) as u32);
__init[4][3].force_inactive_hc_id = (((4 as i32)) as u32);
__init[4][3].force_inactive_num_hc_id = (((4 as i32)) as u32);
__init[6][0].force_inactive_hc_id = (0 as u32);
__init[6][0].force_inactive_num_hc_id = (0 as u32);
__init[6][1].force_inactive_hc_id = (0 as u32);
__init[6][1].force_inactive_num_hc_id = (0 as u32);
__init[6][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[6][2].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[6][3].force_inactive_hc_id = (((6 as i32)) as u32);
__init[6][3].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[5][0].force_inactive_hc_id = (0 as u32);
__init[5][0].force_inactive_num_hc_id = (0 as u32);
__init[5][1].force_inactive_hc_id = (0 as u32);
__init[5][1].force_inactive_num_hc_id = (0 as u32);
__init[5][2].force_inactive_hc_id = (((5 as i32)) as u32);
__init[5][2].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[5][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[5][3].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[10][0].force_inactive_hc_id = (0 as u32);
__init[10][0].force_inactive_num_hc_id = (0 as u32);
__init[10][1].force_inactive_hc_id = (0 as u32);
__init[10][1].force_inactive_num_hc_id = (0 as u32);
__init[10][2].force_inactive_hc_id = (((4 as i32)) as u32);
__init[10][2].force_inactive_num_hc_id = (((4 as i32)) as u32);
__init[10][3].force_inactive_hc_id = (((4 as i32)) as u32);
__init[10][3].force_inactive_num_hc_id = (((4 as i32)) as u32);
__init[11][0].force_inactive_hc_id = (0 as u32);
__init[11][0].force_inactive_num_hc_id = (0 as u32);
__init[11][1].force_inactive_hc_id = (0 as u32);
__init[11][1].force_inactive_num_hc_id = (0 as u32);
__init[11][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[11][2].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[11][3].force_inactive_hc_id = (0 as u32);
__init[11][3].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[12][0].force_inactive_hc_id = (0 as u32);
__init[12][0].force_inactive_num_hc_id = (0 as u32);
__init[12][1].force_inactive_hc_id = (0 as u32);
__init[12][1].force_inactive_num_hc_id = (0 as u32);
__init[12][2].force_inactive_hc_id = (0 as u32);
__init[12][2].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[12][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[12][3].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[13][0].force_inactive_hc_id = (0 as u32);
__init[13][0].force_inactive_num_hc_id = (0 as u32);
__init[13][1].force_inactive_hc_id = (0 as u32);
__init[13][1].force_inactive_num_hc_id = (0 as u32);
__init[13][2].force_inactive_hc_id = (((13 as i32)) as u32);
__init[13][2].force_inactive_num_hc_id = (((13 as i32)) as u32);
__init[13][3].force_inactive_hc_id = (((13 as i32)) as u32);
__init[13][3].force_inactive_num_hc_id = (((13 as i32)) as u32);
__init[14][0].force_inactive_hc_id = (0 as u32);
__init[14][0].force_inactive_num_hc_id = (0 as u32);
__init[14][1].force_inactive_hc_id = (0 as u32);
__init[14][1].force_inactive_num_hc_id = (0 as u32);
__init[14][2].force_inactive_hc_id = (((14 as i32)) as u32);
__init[14][2].force_inactive_num_hc_id = (((14 as i32)) as u32);
__init[14][3].force_inactive_hc_id = (((14 as i32)) as u32);
__init[14][3].force_inactive_num_hc_id = (((14 as i32)) as u32);
__init[15][0].force_inactive_hc_id = (0 as u32);
__init[15][0].force_inactive_num_hc_id = (0 as u32);
__init[15][1].force_inactive_hc_id = (0 as u32);
__init[15][1].force_inactive_num_hc_id = (0 as u32);
__init[15][2].force_inactive_hc_id = (((15 as i32)) as u32);
__init[15][2].force_inactive_num_hc_id = (((15 as i32)) as u32);
__init[15][3].force_inactive_hc_id = (((15 as i32)) as u32);
__init[15][3].force_inactive_num_hc_id = (((15 as i32)) as u32);
__init[16][0].force_inactive_hc_id = (0 as u32);
__init[16][0].force_inactive_num_hc_id = (0 as u32);
__init[16][1].force_inactive_hc_id = (0 as u32);
__init[16][1].force_inactive_num_hc_id = (0 as u32);
__init[16][2].force_inactive_hc_id = (((16 as i32)) as u32);
__init[16][2].force_inactive_num_hc_id = (((16 as i32)) as u32);
__init[16][3].force_inactive_hc_id = (((16 as i32)) as u32);
__init[16][3].force_inactive_num_hc_id = (((16 as i32)) as u32);
__init } };
    pub static sta_p2p_force_inactive_table_lowshare_rd: [[force_inactive_modes; 10]; 17] = unsafe { { let mut __init: [[force_inactive_modes; 10]; 17] = core::mem::zeroed();
__init[7][0].force_inactive_hc_id = (0 as u32);
__init[7][0].force_inactive_num_hc_id = (0 as u32);
__init[7][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[7][1].force_inactive_num_hc_id = (0 as u32);
__init[7][2].force_inactive_hc_id = (((2 as i32)) as u32);
__init[7][2].force_inactive_num_hc_id = (0 as u32);
__init[7][3].force_inactive_hc_id = (0 as u32);
__init[7][3].force_inactive_num_hc_id = (((7 as i32)) as u32);
__init[8][0].force_inactive_hc_id = (0 as u32);
__init[8][0].force_inactive_num_hc_id = (0 as u32);
__init[8][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[8][1].force_inactive_num_hc_id = (0 as u32);
__init[8][2].force_inactive_hc_id = (0 as u32);
__init[8][2].force_inactive_num_hc_id = (((8 as i32)) as u32);
__init[8][3].force_inactive_hc_id = (((3 as i32)) as u32);
__init[8][3].force_inactive_num_hc_id = (0 as u32);
__init[4][0].force_inactive_hc_id = (0 as u32);
__init[4][0].force_inactive_num_hc_id = (0 as u32);
__init[4][1].force_inactive_hc_id = (0 as u32);
__init[4][1].force_inactive_num_hc_id = (0 as u32);
__init[4][2].force_inactive_hc_id = (((2 as i32)) as u32);
__init[4][2].force_inactive_num_hc_id = (0 as u32);
__init[4][3].force_inactive_hc_id = (((3 as i32)) as u32);
__init[4][3].force_inactive_num_hc_id = (0 as u32);
__init[6][0].force_inactive_hc_id = (0 as u32);
__init[6][0].force_inactive_num_hc_id = (0 as u32);
__init[6][1].force_inactive_hc_id = (0 as u32);
__init[6][1].force_inactive_num_hc_id = (0 as u32);
__init[6][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[6][2].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[6][3].force_inactive_hc_id = (0 as u32);
__init[6][3].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[5][0].force_inactive_hc_id = (0 as u32);
__init[5][0].force_inactive_num_hc_id = (0 as u32);
__init[5][1].force_inactive_hc_id = (0 as u32);
__init[5][1].force_inactive_num_hc_id = (0 as u32);
__init[5][2].force_inactive_hc_id = (0 as u32);
__init[5][2].force_inactive_num_hc_id = (0 as u32);
__init[5][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[5][3].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[10][0].force_inactive_hc_id = (0 as u32);
__init[10][0].force_inactive_num_hc_id = (0 as u32);
__init[10][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[10][1].force_inactive_num_hc_id = (0 as u32);
__init[10][2].force_inactive_hc_id = (((2 as i32)) as u32);
__init[10][2].force_inactive_num_hc_id = (((8 as i32)) as u32);
__init[10][3].force_inactive_hc_id = (((3 as i32)) as u32);
__init[10][3].force_inactive_num_hc_id = (((7 as i32)) as u32);
__init[11][0].force_inactive_hc_id = (0 as u32);
__init[11][0].force_inactive_num_hc_id = (0 as u32);
__init[11][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[11][1].force_inactive_num_hc_id = (0 as u32);
__init[11][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[11][2].force_inactive_num_hc_id = (0 as u32);
__init[11][3].force_inactive_hc_id = (0 as u32);
__init[11][3].force_inactive_num_hc_id = (((11 as i32)) as u32);
__init[12][0].force_inactive_hc_id = (0 as u32);
__init[12][0].force_inactive_num_hc_id = (0 as u32);
__init[12][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[12][1].force_inactive_num_hc_id = (0 as u32);
__init[12][2].force_inactive_hc_id = (((1 as i32)) as u32);
__init[12][2].force_inactive_num_hc_id = (0 as u32);
__init[12][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[12][3].force_inactive_num_hc_id = (0 as u32);
__init[13][0].force_inactive_hc_id = (0 as u32);
__init[13][0].force_inactive_num_hc_id = (0 as u32);
__init[13][1].force_inactive_hc_id = (0 as u32);
__init[13][1].force_inactive_num_hc_id = (0 as u32);
__init[13][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[13][2].force_inactive_num_hc_id = (0 as u32);
__init[13][3].force_inactive_hc_id = (((3 as i32)) as u32);
__init[13][3].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[14][0].force_inactive_hc_id = (0 as u32);
__init[14][0].force_inactive_num_hc_id = (0 as u32);
__init[14][1].force_inactive_hc_id = (0 as u32);
__init[14][1].force_inactive_num_hc_id = (0 as u32);
__init[14][2].force_inactive_hc_id = (((2 as i32)) as u32);
__init[14][2].force_inactive_num_hc_id = (0 as u32);
__init[14][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[14][3].force_inactive_num_hc_id = (0 as u32);
__init[15][0].force_inactive_hc_id = (0 as u32);
__init[15][0].force_inactive_num_hc_id = (0 as u32);
__init[15][1].force_inactive_hc_id = (0 as u32);
__init[15][1].force_inactive_num_hc_id = (0 as u32);
__init[15][2].force_inactive_hc_id = (((15 as i32)) as u32);
__init[15][2].force_inactive_num_hc_id = (((15 as i32)) as u32);
__init[15][3].force_inactive_hc_id = (0 as u32);
__init[15][3].force_inactive_num_hc_id = (((15 as i32)) as u32);
__init[16][0].force_inactive_hc_id = (0 as u32);
__init[16][0].force_inactive_num_hc_id = (0 as u32);
__init[16][1].force_inactive_hc_id = (0 as u32);
__init[16][1].force_inactive_num_hc_id = (0 as u32);
__init[16][2].force_inactive_hc_id = (0 as u32);
__init[16][2].force_inactive_num_hc_id = (0 as u32);
__init[16][3].force_inactive_hc_id = (((16 as i32)) as u32);
__init[16][3].force_inactive_num_hc_id = (((16 as i32)) as u32);
__init } };
    pub static sta_p2p_force_inactive_table_dbs_rd: [[force_inactive_modes; 10]; 17] = unsafe { { let mut __init: [[force_inactive_modes; 10]; 17] = core::mem::zeroed();
__init[7][0].force_inactive_hc_id = (0 as u32);
__init[7][0].force_inactive_num_hc_id = (0 as u32);
__init[7][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[7][1].force_inactive_num_hc_id = (0 as u32);
__init[7][2].force_inactive_hc_id = (((2 as i32)) as u32);
__init[7][2].force_inactive_num_hc_id = (0 as u32);
__init[7][3].force_inactive_hc_id = (((2 as i32)) as u32);
__init[7][3].force_inactive_num_hc_id = (0 as u32);
__init[8][0].force_inactive_hc_id = (0 as u32);
__init[8][0].force_inactive_num_hc_id = (0 as u32);
__init[8][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[8][1].force_inactive_num_hc_id = (0 as u32);
__init[8][2].force_inactive_hc_id = (((3 as i32)) as u32);
__init[8][2].force_inactive_num_hc_id = (0 as u32);
__init[8][3].force_inactive_hc_id = (((3 as i32)) as u32);
__init[8][3].force_inactive_num_hc_id = (0 as u32);
__init[4][0].force_inactive_hc_id = (0 as u32);
__init[4][0].force_inactive_num_hc_id = (0 as u32);
__init[4][1].force_inactive_hc_id = (0 as u32);
__init[4][1].force_inactive_num_hc_id = (0 as u32);
__init[4][2].force_inactive_hc_id = (((4 as i32)) as u32);
__init[4][2].force_inactive_num_hc_id = (((4 as i32)) as u32);
__init[4][3].force_inactive_hc_id = (((4 as i32)) as u32);
__init[4][3].force_inactive_num_hc_id = (((4 as i32)) as u32);
__init[6][0].force_inactive_hc_id = (0 as u32);
__init[6][0].force_inactive_num_hc_id = (0 as u32);
__init[6][1].force_inactive_hc_id = (0 as u32);
__init[6][1].force_inactive_num_hc_id = (0 as u32);
__init[6][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[6][2].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[6][3].force_inactive_hc_id = (0 as u32);
__init[6][3].force_inactive_num_hc_id = (((6 as i32)) as u32);
__init[5][0].force_inactive_hc_id = (0 as u32);
__init[5][0].force_inactive_num_hc_id = (0 as u32);
__init[5][1].force_inactive_hc_id = (0 as u32);
__init[5][1].force_inactive_num_hc_id = (0 as u32);
__init[5][2].force_inactive_hc_id = (0 as u32);
__init[5][2].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[5][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[5][3].force_inactive_num_hc_id = (((5 as i32)) as u32);
__init[10][0].force_inactive_hc_id = (0 as u32);
__init[10][0].force_inactive_num_hc_id = (0 as u32);
__init[10][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[10][1].force_inactive_num_hc_id = (0 as u32);
__init[10][2].force_inactive_hc_id = (((4 as i32)) as u32);
__init[10][2].force_inactive_num_hc_id = (0 as u32);
__init[10][3].force_inactive_hc_id = (((4 as i32)) as u32);
__init[10][3].force_inactive_num_hc_id = (0 as u32);
__init[11][0].force_inactive_hc_id = (0 as u32);
__init[11][0].force_inactive_num_hc_id = (0 as u32);
__init[11][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[11][1].force_inactive_num_hc_id = (0 as u32);
__init[11][2].force_inactive_hc_id = (((6 as i32)) as u32);
__init[11][2].force_inactive_num_hc_id = (0 as u32);
__init[11][3].force_inactive_hc_id = (((6 as i32)) as u32);
__init[11][3].force_inactive_num_hc_id = (0 as u32);
__init[12][0].force_inactive_hc_id = (0 as u32);
__init[12][0].force_inactive_num_hc_id = (0 as u32);
__init[12][1].force_inactive_hc_id = (((1 as i32)) as u32);
__init[12][1].force_inactive_num_hc_id = (0 as u32);
__init[12][2].force_inactive_hc_id = (((5 as i32)) as u32);
__init[12][2].force_inactive_num_hc_id = (0 as u32);
__init[12][3].force_inactive_hc_id = (((5 as i32)) as u32);
__init[12][3].force_inactive_num_hc_id = (0 as u32);
__init[13][0].force_inactive_hc_id = (0 as u32);
__init[13][0].force_inactive_num_hc_id = (0 as u32);
__init[13][1].force_inactive_hc_id = (0 as u32);
__init[13][1].force_inactive_num_hc_id = (0 as u32);
__init[13][2].force_inactive_hc_id = (((13 as i32)) as u32);
__init[13][2].force_inactive_num_hc_id = (((13 as i32)) as u32);
__init[13][3].force_inactive_hc_id = (((13 as i32)) as u32);
__init[13][3].force_inactive_num_hc_id = (((13 as i32)) as u32);
__init[14][0].force_inactive_hc_id = (0 as u32);
__init[14][0].force_inactive_num_hc_id = (0 as u32);
__init[14][1].force_inactive_hc_id = (0 as u32);
__init[14][1].force_inactive_num_hc_id = (0 as u32);
__init[14][2].force_inactive_hc_id = (((14 as i32)) as u32);
__init[14][2].force_inactive_num_hc_id = (((14 as i32)) as u32);
__init[14][3].force_inactive_hc_id = (((14 as i32)) as u32);
__init[14][3].force_inactive_num_hc_id = (((14 as i32)) as u32);
__init[15][0].force_inactive_hc_id = (0 as u32);
__init[15][0].force_inactive_num_hc_id = (0 as u32);
__init[15][1].force_inactive_hc_id = (0 as u32);
__init[15][1].force_inactive_num_hc_id = (0 as u32);
__init[15][2].force_inactive_hc_id = (((15 as i32)) as u32);
__init[15][2].force_inactive_num_hc_id = (((15 as i32)) as u32);
__init[15][3].force_inactive_hc_id = (0 as u32);
__init[15][3].force_inactive_num_hc_id = (((15 as i32)) as u32);
__init[16][0].force_inactive_hc_id = (0 as u32);
__init[16][0].force_inactive_num_hc_id = (0 as u32);
__init[16][1].force_inactive_hc_id = (0 as u32);
__init[16][1].force_inactive_num_hc_id = (0 as u32);
__init[16][2].force_inactive_hc_id = (0 as u32);
__init[16][2].force_inactive_num_hc_id = (((16 as i32)) as u32);
__init[16][3].force_inactive_hc_id = (((16 as i32)) as u32);
__init[16][3].force_inactive_num_hc_id = (((16 as i32)) as u32);
__init } };
    pub static mut sap_tbl: [*mut [[force_inactive_modes; 10]; 17]; 5] = unsafe { { let mut __init: [*mut [[force_inactive_modes; 10]; 17]; 5] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[force_inactive_modes; 10]; 17]);
__init[1] = (((&raw const (sap_force_inactive_table_dbs_rd))) as *mut [[force_inactive_modes; 10]; 17]);
__init[2] = (((&raw const (sap_force_inactive_table_lowshare_rd))) as *mut [[force_inactive_modes; 10]; 17]);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[force_inactive_modes; 10]; 17]);
__init[4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[force_inactive_modes; 10]; 17]);
__init } };
    pub static mut sta_p2p_tbl: [*mut [[force_inactive_modes; 10]; 17]; 5] = unsafe { { let mut __init: [*mut [[force_inactive_modes; 10]; 17]; 5] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[force_inactive_modes; 10]; 17]);
__init[1] = (((&raw const (sta_p2p_force_inactive_table_dbs_rd))) as *mut [[force_inactive_modes; 10]; 17]);
__init[2] = (((&raw const (sta_p2p_force_inactive_table_lowshare_rd))) as *mut [[force_inactive_modes; 10]; 17]);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[force_inactive_modes; 10]; 17]);
__init[4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[force_inactive_modes; 10]; 17]);
__init } };
}
use __globals::disallow_mlo_mode_table_sbs_low_share;
use __globals::disallow_mlo_mode_table_sbs_upper_share;
use __globals::disallow_mlo_mode_table_sbs_switchable;
use __globals::disallow_mlo_mode_table_dbs;
use __globals::home_channel_maps;
use __globals::sap_force_inactive_table_lowshare_rd;
use __globals::sap_force_inactive_table_dbs_rd;
use __globals::sta_p2p_force_inactive_table_lowshare_rd;
use __globals::sta_p2p_force_inactive_table_dbs_rd;
use __globals::sap_tbl;
use __globals::sta_p2p_tbl;

// source line 92
#[inline(always)]
unsafe extern "C" fn hc_id_to_string(mut idx: u32) -> *const u8 {
    match ((idx) as i128) {
        0 => '__kf_sw_1: {
            return ((b"HC_NONE\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"HC_2G\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"HC_5GL\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"HC_5GH\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"HC_5GL_5GH\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"HC_5GH_5GH\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"HC_5GL_5GL\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"HC_2G_5GL\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"HC_2G_5GH\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"HC_2G_2G\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"HC_2G_5GL_5GH\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"HC_2G_5GL_5GL\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"HC_2G_5GH_5GH\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"HC_5GL_5GL_5GH\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"HC_5GL_5GH_5GH\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"HC_5GL_5GL_5GL\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"HC_5GH_5GH_5GH\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 131
#[inline(always)]
unsafe extern "C" fn disallow_to_string(mut disallow_id: u32) -> *const u8 {
    match ((disallow_id) as i128) {
        0 => '__kf_sw_1: {
            return ((b"NO_RESTRICTION\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"EMLSR_5GL_5GH\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"EMLSR_5GH_5GH\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"EMLSR_5GL_5GL\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"MLMR_5GL_5GH\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"MLMR_5GH_5GH\0".as_ptr()) as *const u8);
        },
        32 => '__kf_sw_1: {
            return ((b"MLMR_5GL_5GL\0".as_ptr()) as *const u8);
        },
        64 => '__kf_sw_1: {
            return ((b"MLMR_2G_5GL\0".as_ptr()) as *const u8);
        },
        128 => '__kf_sw_1: {
            return ((b"MLMR_2G_5GH\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 462
unsafe extern "C" fn get_hc_id(mut psoc: *mut wlan_objmgr_psoc, mut num_freq: u8, mut freq_lst: *mut u32) -> u32 {
    let mut hc: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut hc_map: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut sbs_cut_off_freq: u32 = policy_mgr_get_5g_low_high_cut_freq(psoc);
    qdf_mem_zero((((((&raw mut (hc))) as *mut u8)) as *mut core::ffi::c_void), (((4u64)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_freq) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq((*(freq_lst).wrapping_offset((i) as isize))) {
                { let __lp = ((((((&raw mut (hc))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                if (((*(freq_lst).wrapping_offset((i) as isize))) <= (sbs_cut_off_freq)) {
                    { let __lp = ((((((&raw mut (hc))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } else {
                    { let __lp = ((((((&raw mut (hc))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
    }
    hc_map = (((((((((((*((((&raw mut (hc))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((255 as i32)))) | ((((((((*((((&raw mut (hc))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut (hc))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((16 as i32)) as u32))))) as u32);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_2; }
            if (((*((((&raw const (home_channel_maps))) as *const u32)).wrapping_offset((i) as isize))) == (hc_map)) {
                return ((i) as u32);
            }
        }
    }
    return (((17 as i32)) as u32);
}

// source line 490
unsafe extern "C" fn disallow_mode_2_link_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut ml_num_link: u8, mut ml_freq_lst: *mut u32, mut ml_linkid_lst: *mut u8, mut mode: u32, mut mlo_mode: *mut u32) -> u32 {
    let mut link_map: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut i: u8 = 0 as u8;
    let mut sbs_cut_off_freq: u32 = policy_mgr_get_5g_low_high_cut_freq(psoc);
    qdf_mem_zero((((((&raw mut (link_map))) as *mut u32)) as *mut core::ffi::c_void), (((16u64)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq((*(ml_freq_lst).wrapping_offset((i) as isize))) {
                { let __lp = ((((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*(ml_linkid_lst).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            } else {
                if (((*(ml_freq_lst).wrapping_offset((i) as isize))) <= (sbs_cut_off_freq)) {
                    { let __lp = ((((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*(ml_linkid_lst).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*(ml_linkid_lst).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
        }
    }
    (*(mlo_mode)) = (((1 as i32)) as u32);
    let __kf_sw_s_2: usize = match ((mode) as i128) {
        1 => 0,
        8 => 1,
        2 => 2,
        16 => 3,
        4 => 4,
        32 => 5,
        64 => 6,
        128 => 7,
        _ => 8,
    };
    '__kf_sw_2: {
        if __kf_sw_s_2 <= 0 {
            (*(mlo_mode)) = (((2 as i32)) as u32);
        }
        if __kf_sw_s_2 <= 1 {
            return (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
        }
        if __kf_sw_s_2 <= 2 {
            (*(mlo_mode)) = (((2 as i32)) as u32);
        }
        if __kf_sw_s_2 <= 3 {
            return (*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
        }
        if __kf_sw_s_2 <= 4 {
            (*(mlo_mode)) = (((2 as i32)) as u32);
        }
        if __kf_sw_s_2 <= 5 {
            return (*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
        }
        if __kf_sw_s_2 <= 6 {
            return (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))));
        }
        if __kf_sw_s_2 <= 7 {
            return (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
        }
        if __kf_sw_s_2 <= 8 {
            (*(mlo_mode)) = (0 as u32);
            return (((((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
        }
    }
    0 as u32
}

// source line 548
unsafe extern "C" fn extract_disallow_mode(mut disallow_mode_bitmap: u32, mut disallow_mode: *mut u32) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut n: u8 = (0 as u8);
    '__kf_loop_1: while (disallow_mode_bitmap) != 0 {
        if (((disallow_mode_bitmap) & ((((1 as i32)) as u32)))) != 0 {
            if ((((n) as i32)) >= ((5 as i32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected disallow_mode_bitmap 0x%x\0".as_ptr()) as *const u8), disallow_mode_bitmap);
                return n;
            }
            (*(disallow_mode).wrapping_offset(({ let __old = n; let __nv = (__old).wrapping_add(1); n = __nv; __old }) as isize)) = (((((1 as i32)) << ((((i) as i32)) as u32))) as u32);
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        { let __old = disallow_mode_bitmap; let __nv = (__old >> (((1 as i32)) as u32)); disallow_mode_bitmap = __nv; __nv };
    }
    return n;
}

// source line 571
unsafe extern "C" fn get_disallow_mlo_mode_table(mut psoc: *mut wlan_objmgr_psoc) -> *mut [[disallow_mlo_modes; 10]; 17] {
    let mut rd_type: u32 = 0 as u32;
    let mut disallow_mlo_mode_table: *mut [[disallow_mlo_modes; 10]; 17] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[disallow_mlo_modes; 10]; 17]);
    rd_type = policy_mgr_get_rd_type(psoc);
    if wlan_nan_is_disc_active(psoc) {
        rd_type = (((1 as i32)) as u32);
    }
    match ((rd_type) as i128) {
        1 => '__kf_sw_1: {
            disallow_mlo_mode_table = (((&raw const (disallow_mlo_mode_table_dbs))) as *mut [[disallow_mlo_modes; 10]; 17]);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            disallow_mlo_mode_table = (((&raw const (disallow_mlo_mode_table_sbs_upper_share))) as *mut [[disallow_mlo_modes; 10]; 17]);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            disallow_mlo_mode_table = (((&raw const (disallow_mlo_mode_table_sbs_switchable))) as *mut [[disallow_mlo_modes; 10]; 17]);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            disallow_mlo_mode_table = (((&raw const (disallow_mlo_mode_table_sbs_low_share))) as *mut [[disallow_mlo_modes; 10]; 17]);
            break '__kf_sw_1;
        },
    }
    return disallow_mlo_mode_table;
}

// source line 607
unsafe extern "C" fn mlo_get_num_5gh_links(mut ml_freq_lst: *mut u32, mut num_link: u8) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut num_5g_links: u8 = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_link) as i32)))) { break '__kf_loop_1; }
            if (!(wlan_reg_is_24ghz_ch_freq((*(ml_freq_lst).wrapping_offset((i) as isize))))) {
                { let __old = num_5g_links; let __nv = (__old).wrapping_add(1); num_5g_links = __nv; __old };
            }
        }
    }
    return num_5g_links;
}

// source line 619
unsafe extern "C" fn override_mlmr_disallow_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut ml_num_link: u8, mut ml_freq_lst: *mut u32, mut ml_linkid_lst: *mut u8, mut disallow_mode_bitmap: u32, mut force_active_bitmap: u32) -> u32 {
    let mut force_active_5g_num: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq((*(ml_freq_lst).wrapping_offset((i) as isize))) {
                continue '__kf_loop_1;
            }
            if (((force_active_bitmap) & ((((((1 as i32)) << (((((*(ml_linkid_lst).wrapping_offset((i) as isize))) as i32)) as u32))) as u32)))) != 0 {
                { let __old = force_active_5g_num; let __nv = (__old).wrapping_add(1); force_active_5g_num = __nv; __old };
            }
        }
    }
    if (((((((((disallow_mode_bitmap) & ((((1 as i32)) as u32)))) != 0) || ((((disallow_mode_bitmap) & ((((2 as i32)) as u32)))) != 0))) || ((((disallow_mode_bitmap) & ((((4 as i32)) as u32)))) != 0))) && ((((((((disallow_mode_bitmap) & ((((8 as i32)) as u32)))) != 0) || ((((disallow_mode_bitmap) & ((((16 as i32)) as u32)))) != 0))) || ((((disallow_mode_bitmap) & ((((32 as i32)) as u32)))) != 0)))) {
        if ((((force_active_5g_num) as i32)) > ((1 as i32))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"disallow bitmap 0x%x conflict with force active bitmap 0x%x, allow MLMR\0".as_ptr()) as *const u8), disallow_mode_bitmap, force_active_bitmap);
            { let __old = disallow_mode_bitmap; let __nv = (__old & ((((!((56 as i32)))) as u32))); disallow_mode_bitmap = __nv; __nv };
            return disallow_mode_bitmap;
        }
    }
    if (((*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).emlsr_mode_req) != ((((1 as i32)) as u32))) {
        return disallow_mode_bitmap;
    }
    if (((((((disallow_mode_bitmap) & ((((1 as i32)) as u32)))) != 0) || ((((disallow_mode_bitmap) & ((((2 as i32)) as u32)))) != 0))) || ((((disallow_mode_bitmap) & ((((4 as i32)) as u32)))) != 0)) {
        return disallow_mode_bitmap;
    }
    if (((((((disallow_mode_bitmap) & ((((8 as i32)) as u32)))) != 0) || ((((disallow_mode_bitmap) & ((((16 as i32)) as u32)))) != 0))) || ((((disallow_mode_bitmap) & ((((32 as i32)) as u32)))) != 0)) {
        return disallow_mode_bitmap;
    }
    if ((((mlo_get_num_5gh_links(ml_freq_lst, ml_num_link)) as i32)) < ((2 as i32))) {
        return disallow_mode_bitmap;
    }
    { let __old = disallow_mode_bitmap; let __nv = (__old | ((((8 as i32)) as u32))); disallow_mode_bitmap = __nv; __nv };
    __qdf_trace_noop((((143 as i32)) as u32), ((b"disallow_mode_bitmap 0x%x user emlsr_mode_req 0x%x\0".as_ptr()) as *const u8), disallow_mode_bitmap, (*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).emlsr_mode_req);
    return disallow_mode_bitmap;
}

// source line 693
unsafe extern "C" fn override_emlsr_disallow_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut ml_num_link: u8, mut ml_freq_lst: *mut u32, mut disallow_mode_bitmap: u32, mut conc_emlsr_allow: *mut bool) -> u32 {
    let mut emlsr_disable_req_flags: u32 = 0 as u32;
    if (((((((disallow_mode_bitmap) & ((((1 as i32)) as u32)))) != 0) || ((((disallow_mode_bitmap) & ((((2 as i32)) as u32)))) != 0))) || ((((disallow_mode_bitmap) & ((((4 as i32)) as u32)))) != 0)) {
        (*(conc_emlsr_allow)) = ((0 as i32)) != 0;
        return disallow_mode_bitmap;
    }
    if ((((mlo_get_num_5gh_links(ml_freq_lst, ml_num_link)) as i32)) < ((2 as i32))) {
        return disallow_mode_bitmap;
    }
    emlsr_disable_req_flags = ml_nlink_get_emlsr_mode_disable_req(psoc, vdev);
    { let __old = emlsr_disable_req_flags; let __nv = (__old & ((((511 as i32)) as u32))); emlsr_disable_req_flags = __nv; __nv };
    if (((emlsr_disable_req_flags) & ((((!((1 as i32)))) as u32)))) != 0 {
        { let __old = disallow_mode_bitmap; let __nv = (__old | ((((1 as i32)) as u32))); disallow_mode_bitmap = __nv; __nv };
        __qdf_trace_noop((((143 as i32)) as u32), ((b"disallow_mode_bitmap 0x%x req 0x%x\0".as_ptr()) as *const u8), disallow_mode_bitmap, emlsr_disable_req_flags);
    }
    return disallow_mode_bitmap;
}

// source line 730
unsafe extern "C" fn populate_disallow_modes(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut initial_connected: bool, mut mlo_disallow_mode: *mut u32, mut disallow_link_bitmap: *mut u32, mut conc_emlsr_allow: *mut bool, mut ml_num_link: u8, mut ml_freq_lst: *mut u32, mut ml_linkid_lst: *mut u8, mut force_active_bitmap: u32) -> u8 {
    let mut mlo_modes: disallow_mlo_modes = core::mem::zeroed::<disallow_mlo_modes>();
    let mut num_of_modes: u8 = 0 as u8;
    let mut disallow_mode: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut disallow_mode_bitmap: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut ml_hc_id: u32 = 0 as u32;
    let mut legacy_hc_id: u32 = 0 as u32;
    let mut disallow_tbl: *mut [[disallow_mlo_modes; 10]; 17] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[disallow_mlo_modes; 10]; 17]);
    let mut legacy_num: u8 = 0 as u8;
    let mut legacy_freq_lst: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut legacy_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut mode_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut allow_mcc: u8 = 0 as u8;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    '__lbl_end: {
        '__lbl_no_legacy_intf: {
            num_of_modes = (0 as u8);
            disallow_mode_bitmap = (0 as u32);
            pm_ctx = policy_mgr_get_context(psoc);
            if (!(!(pm_ctx).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"populate_disallow_modes\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u8);
            }
            legacy_num = policy_mgr_get_legacy_conn_info(psoc, (((&raw mut (legacy_vdev_lst))) as *mut u8), (((&raw mut (legacy_freq_lst))) as *mut u32), (((&raw mut (mode_lst))) as *mut u32), (((4 as u64)) as u8));
            if initial_connected {
                if (((!(policy_mgr_is_hw_dbs_capable(psoc)))) && ((((legacy_num) as i32)) != 0)) {
                    disallow_mode_bitmap = (((1 as i32)) as u32);
                }
                break '__lbl_no_legacy_intf;
            }
            if wlan_nan_is_disc_active(psoc) {
                if ((((((legacy_num) as i32)) < ((2 as i32)))) && ((wlan_nan_get_5ghz_social_ch_freq((*(pm_ctx)).pdev)) != 0)) {
                    (*((((&raw mut (legacy_freq_lst))) as *mut u32)).wrapping_offset((legacy_num) as isize)) = wlan_nan_get_5ghz_social_ch_freq((*(pm_ctx)).pdev);
                    (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(({ let __old = legacy_num; let __nv = (__old).wrapping_add(1); legacy_num = __nv; __old }) as isize)) = (((5 as i32)) as u32);
                }
                if ((((((legacy_num) as i32)) < ((2 as i32)))) && ((wlan_nan_get_24ghz_social_ch_freq((*(pm_ctx)).pdev)) != 0)) {
                    (*((((&raw mut (legacy_freq_lst))) as *mut u32)).wrapping_offset((legacy_num) as isize)) = wlan_nan_get_24ghz_social_ch_freq((*(pm_ctx)).pdev);
                    (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(({ let __old = legacy_num; let __nv = (__old).wrapping_add(1); legacy_num = __nv; __old }) as isize)) = (((5 as i32)) as u32);
                }
            }
            if (!((legacy_num) != 0)) {
                break '__lbl_no_legacy_intf;
            }
            allow_mcc = (((1 as i32)) as u8);
            let __kf_sw_s_1: usize = match (((*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
                2 => 0,
                3 => 1,
                0 => 2,
                1 => 3,
                _ => 4,
            };
            '__kf_sw_1: {
                if __kf_sw_s_1 <= 1 {
                    if (!(policy_mgr_is_vdev_high_tput_or_low_latency(psoc, (*((((&raw mut (legacy_vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))))) {
                        break '__kf_sw_1;
                    }
                }
                if __kf_sw_s_1 <= 3 {
                    allow_mcc = (0 as u8);
                    break '__kf_sw_1;
                }
                if __kf_sw_s_1 <= 4 {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"mode type %d\0".as_ptr()) as *const u8), (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                    break '__kf_sw_1;
                }
            }
            if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
                disallow_mode_bitmap = (((1 as i32)) as u32);
                break '__lbl_no_legacy_intf;
            }
            ml_hc_id = get_hc_id(psoc, ml_num_link, ml_freq_lst);
            if ((ml_hc_id) >= ((((17 as i32)) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid ml_hc_id, %d\0".as_ptr()) as *const u8), ml_hc_id);
                break '__lbl_end;
            }
            legacy_hc_id = get_hc_id(psoc, legacy_num, (((&raw mut (legacy_freq_lst))) as *mut u32));
            if ((legacy_hc_id) >= ((((10 as i32)) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid legacy_hc_id %d\0".as_ptr()) as *const u8), legacy_hc_id);
                break '__lbl_end;
            }
            disallow_tbl = get_disallow_mlo_mode_table(psoc);
            if (!(!(disallow_tbl).is_null())) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid disallow_tbl rd %d\0".as_ptr()) as *const u8), policy_mgr_get_rd_type(psoc));
                break '__lbl_end;
            }
            mlo_modes = (*(((((((disallow_tbl) as *mut [disallow_mlo_modes; 10])).wrapping_offset((ml_hc_id) as isize))) as *const disallow_mlo_modes)).wrapping_offset((legacy_hc_id) as isize));
            if (allow_mcc) != 0 {
                disallow_mode_bitmap = (mlo_modes).allow_mcc;
            } else {
                disallow_mode_bitmap = (mlo_modes).disallow_mcc;
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"ml %s legacy %s allow_mcc %d rd %d disallow_mode_bitmap 0x%x\0".as_ptr()) as *const u8), hc_id_to_string(ml_hc_id), hc_id_to_string(legacy_hc_id), ((allow_mcc) as i32), policy_mgr_get_rd_type(psoc), disallow_mode_bitmap);
        } // label: no_legacy_intf
        disallow_mode_bitmap = override_emlsr_disallow_mode(psoc, vdev, ml_num_link, ml_freq_lst, disallow_mode_bitmap, conc_emlsr_allow);
        disallow_mode_bitmap = override_mlmr_disallow_mode(psoc, vdev, ml_num_link, ml_freq_lst, ml_linkid_lst, disallow_mode_bitmap, force_active_bitmap);
        num_of_modes = extract_disallow_mode(disallow_mode_bitmap, (((&raw mut (disallow_mode))) as *mut u32));
        if (!((num_of_modes) != 0)) {
            num_of_modes = (((1 as i32)) as u8);
            (*((((&raw mut (disallow_mode))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
        }
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num_of_modes) as i32)))) { break '__kf_loop_2; }
                (*(disallow_link_bitmap).wrapping_offset((i) as isize)) = disallow_mode_2_link_bitmap(psoc, ml_num_link, ml_freq_lst, ml_linkid_lst, (*((((&raw mut (disallow_mode))) as *mut u32)).wrapping_offset((i) as isize)), ((((mlo_disallow_mode).wrapping_offset((i) as isize))) as *mut u32));
                __qdf_trace_noop((((143 as i32)) as u32), ((b"[%d] disallow_mode 0x%x %s link bitmap 0x%x\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (disallow_mode))) as *mut u32)).wrapping_offset((i) as isize)), disallow_to_string((*((((&raw mut (disallow_mode))) as *mut u32)).wrapping_offset((i) as isize))), (*(disallow_link_bitmap).wrapping_offset((i) as isize)));
            }
        }
    } // label: end
    return num_of_modes;
    0 as u8
}

// source line 890
unsafe extern "C" fn ml_nlink_update_disallow_modes(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut initial_connected: bool, mut disallow_changed: *mut bool, mut force_active_bitmap: u32) {
    let mut mlo_disallow_mode: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut tmp_mlo_disallow_mode: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut disallow_link_bitmap: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut tmp_disallow_link_bitmap: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut num_of_modes: u8 = (0 as u8);
    let mut tmp_num_of_modes: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut k: u8 = 0 as u8;
    let mut ml_link_disallow: *mut ml_link_disallow_mode_bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_disallow_mode_bitmap);
    let mut link_ids: [u8; 15] = core::mem::zeroed::<[u8; 15]>();
    let mut num_ids: u8 = 0 as u8;
    let mut num_disallow_mode_comb: u32 = (0 as u32);
    let mut disallow_mode_link_bmap: [ml_link_disallow_mode_bitmap; 4] = core::mem::zeroed::<[ml_link_disallow_mode_bitmap; 4]>();
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_force_ctx: *mut wlan_link_force_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_link_force_context);
    let mut disallow_mode_changed: bool = ((0 as i32)) != 0;
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut dual_freq_lst: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut dual_linkid_lst: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    let mut conc_emlsr_allow: bool = ((1 as i32)) != 0;
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_update_disallow_modes\0".as_ptr()) as *const u8));
        return;
    }
    if (!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) {
        return;
    }
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            {
                j = ((((((i) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (dual_freq_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize));
                    (*((((&raw mut (dual_freq_lst))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((j) as isize));
                    (*((((&raw mut (dual_linkid_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize));
                    (*((((&raw mut (dual_linkid_lst))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((j) as isize));
                    tmp_num_of_modes = populate_disallow_modes(psoc, vdev, initial_connected, (((&raw mut (tmp_mlo_disallow_mode))) as *mut u32), (((&raw mut (tmp_disallow_link_bitmap))) as *mut u32), (((&raw mut (conc_emlsr_allow))) as *mut bool), (((2 as i32)) as u8), (((&raw mut (dual_freq_lst))) as *mut u32), (((&raw mut (dual_linkid_lst))) as *mut u8), force_active_bitmap);
                    tmp_num_of_modes = (((if ((((tmp_num_of_modes) as i32)) < ((5 as i32))) { ((tmp_num_of_modes) as i32) } else { (5 as i32) })) as u8);
                    {
                        k = (0 as u8);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((((k) as i32)) < (((tmp_num_of_modes) as i32)))) { break '__kf_loop_3; }
                            if ((((num_of_modes) as i32)) < ((5 as i32))) {
                                (*((((&raw mut (disallow_link_bitmap))) as *mut u32)).wrapping_offset((num_of_modes) as isize)) = (*((((&raw mut (tmp_disallow_link_bitmap))) as *mut u32)).wrapping_offset((k) as isize));
                                (*((((&raw mut (mlo_disallow_mode))) as *mut u32)).wrapping_offset((num_of_modes) as isize)) = (*((((&raw mut (tmp_mlo_disallow_mode))) as *mut u32)).wrapping_offset((k) as isize));
                                { let __old = num_of_modes; let __nv = (__old).wrapping_add(1); num_of_modes = __nv; __old };
                            } else {
                                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max disallowed modes exceeded limits\0".as_ptr()) as *const u8), ((b"ml_nlink_update_disallow_modes\0".as_ptr()) as *const u8));
                                break '__kf_loop_3;
                            }
                        }
                    }
                }
            }
        }
    }
    if conc_emlsr_allow {
        ml_nlink_clr_emlsr_mode_disable_req(psoc, vdev, (((1 as i32)) as u32));
    } else {
        ml_nlink_set_emlsr_mode_disable_req(psoc, vdev, (((1 as i32)) as u32));
    }
    qdf_mem_zero((((((((((&raw mut (disallow_mode_link_bmap))) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset(((0 as i32)) as isize))) as *mut ml_link_disallow_mode_bitmap)) as *mut core::ffi::c_void), (((32u64)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_of_modes) as i32)))) { break '__kf_loop_4; }
            if (!(((*((((&raw mut (disallow_link_bitmap))) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_4;
            }
            if ((num_disallow_mode_comb) >= ((((4 as i32)) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected num_disallow_mode_comb %d\0".as_ptr()) as *const u8), num_disallow_mode_comb);
                break '__kf_loop_4;
            }
            {
                j = ((((((i) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((num_of_modes) as i32)))) { break '__kf_loop_5; }
                    if (((*((((&raw mut (disallow_link_bitmap))) as *mut u32)).wrapping_offset((i) as isize))) != ((*((((&raw mut (disallow_link_bitmap))) as *mut u32)).wrapping_offset((j) as isize)))) {
                        continue '__kf_loop_5;
                    }
                    if (((((((*((((&raw mut (mlo_disallow_mode))) as *mut u32)).wrapping_offset((i) as isize))) == ((((1 as i32)) as u32)))) && ((((*((((&raw mut (mlo_disallow_mode))) as *mut u32)).wrapping_offset((j) as isize))) == ((((2 as i32)) as u32)))))) || ((((((*((((&raw mut (mlo_disallow_mode))) as *mut u32)).wrapping_offset((i) as isize))) == ((((2 as i32)) as u32)))) && ((((*((((&raw mut (mlo_disallow_mode))) as *mut u32)).wrapping_offset((j) as isize))) == ((((1 as i32)) as u32))))))) {
                        (*((((&raw mut (mlo_disallow_mode))) as *mut u32)).wrapping_offset((i) as isize)) = (((3 as i32)) as u32);
                        (*((((&raw mut (disallow_link_bitmap))) as *mut u32)).wrapping_offset((j) as isize)) = (0 as u32);
                    }
                }
            }
            ml_link_disallow = (((((((&raw mut (disallow_mode_link_bmap))) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset((num_disallow_mode_comb) as isize))) as *mut ml_link_disallow_mode_bitmap);
            (*(ml_link_disallow)).disallowed_mode = (*((((&raw mut (mlo_disallow_mode))) as *mut u32)).wrapping_offset((i) as isize));
            num_ids = ((convert_link_bitmap_to_link_ids((*((((&raw mut (disallow_link_bitmap))) as *mut u32)).wrapping_offset((i) as isize)), (((15 as u64)) as u8), (((&raw mut (link_ids))) as *mut u8))) as u8);
            {
                k = (0 as u8);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((((k) as i32)) < ((4 as i32)))) { break '__kf_loop_6; }
                    if ((((k) as i32)) >= (((num_ids) as i32))) {
                        (*((((&raw mut (*(ml_link_disallow)).ieee_link_id)) as *mut u8)).wrapping_offset((k) as isize)) = (((255 as i32)) as u8);
                    } else {
                        (*((((&raw mut (*(ml_link_disallow)).ieee_link_id)) as *mut u8)).wrapping_offset((k) as isize)) = (*((((&raw mut (link_ids))) as *mut u8)).wrapping_offset((k) as isize));
                    }
                }
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"[%d] mode %d ieee_link_id_comb 0x%0x\0".as_ptr()) as *const u8), num_disallow_mode_comb, (*(ml_link_disallow)).disallowed_mode, ml_link_disallow_mode_bitmap::__fld_get_ieee_link_id_comb(((ml_link_disallow) as *const ml_link_disallow_mode_bitmap)));
            { let __old = num_disallow_mode_comb; let __nv = (__old).wrapping_add(1); num_disallow_mode_comb = __nv; __old };
        }
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    link_force_ctx = (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx)) as *mut wlan_link_force_context);
    if ((num_disallow_mode_comb) != ((*(link_force_ctx)).num_disallow_mode_comb)) {
        disallow_mode_changed = ((1 as i32)) != 0;
    }
    if (qdf_mem_cmp((((((((((&raw mut (disallow_mode_link_bmap))) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset(((0 as i32)) as isize))) as *mut ml_link_disallow_mode_bitmap)) as *const core::ffi::c_void), (((((((((&raw mut (*(link_force_ctx)).disallow_mode_link_bmap)) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset(((0 as i32)) as isize))) as *mut ml_link_disallow_mode_bitmap)) as *const core::ffi::c_void), (32u64))) != 0 {
        disallow_mode_changed = ((1 as i32)) != 0;
    }
    (*(link_force_ctx)).num_disallow_mode_comb = num_disallow_mode_comb;
    qdf_mem_copy((((((((((&raw mut (*(link_force_ctx)).disallow_mode_link_bmap)) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset(((0 as i32)) as isize))) as *mut ml_link_disallow_mode_bitmap)) as *mut core::ffi::c_void), (((((((((&raw mut (disallow_mode_link_bmap))) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset(((0 as i32)) as isize))) as *mut ml_link_disallow_mode_bitmap)) as *const core::ffi::c_void), (((32u64)) as u32));
    mlo_dev_lock_release(mlo_dev_ctx);
    if !(disallow_changed).is_null() {
        (*(disallow_changed)) = disallow_mode_changed;
    }
}

// source line 1057
unsafe extern "C" fn ml_nlink_reset_disallow_modes(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_force_ctx: *mut wlan_link_force_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_link_force_context);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    link_force_ctx = (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx)) as *mut wlan_link_force_context);
    qdf_mem_zero((((((((((&raw mut (*(link_force_ctx)).disallow_mode_link_bmap)) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset(((0 as i32)) as isize))) as *mut ml_link_disallow_mode_bitmap)) as *mut core::ffi::c_void), (((32u64)) as u32));
    (*(link_force_ctx)).num_disallow_mode_comb = (0 as u32);
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_populate_disallow_modes(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut mlo_link_set_active_req, mut link_control_flags: u32) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_force_ctx: *mut wlan_link_force_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_link_force_context);
    let mut force_active_bitmap: u32 = 0 as u32;
    let mut curr_force_state: ml_link_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_populate_disallow_modes\0".as_ptr()) as *const u8));
        return;
    }
    ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
    force_active_bitmap = (((curr_force_state).force_active_bitmap) as u32);
    if ((((((*(req)).param).force_mode) == ((((6 as i32)) as u32)))) || (((((*(req)).param).force_mode) == ((((1 as i32)) as u32))))) {
        force_active_bitmap = (((((*(req)).param).force_cmd).ieee_link_id_bitmap) as u32);
    }
    if (!((((link_control_flags) & ((((32 as i32)) as u32)))) != 0)) {
        ml_nlink_update_disallow_modes(psoc, vdev, ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), force_active_bitmap);
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    link_force_ctx = (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx)) as *mut wlan_link_force_context);
    ((*(req)).param).num_disallow_mode_comb = (*(link_force_ctx)).num_disallow_mode_comb;
    qdf_mem_copy((((((((((&raw mut ((*(req)).param).disallow_mode_link_bmap)) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset(((0 as i32)) as isize))) as *mut ml_link_disallow_mode_bitmap)) as *mut core::ffi::c_void), (((((((((&raw mut (*(link_force_ctx)).disallow_mode_link_bmap)) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset(((0 as i32)) as isize))) as *mut ml_link_disallow_mode_bitmap)) as *const core::ffi::c_void), (((32u64)) as u32));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1113
unsafe extern "C" fn ml_nlink_init_disallow_modes(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_freq_lst: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ml_linkid_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_link_info: [ml_link_info; 3] = core::mem::zeroed::<[ml_link_info; 3]>();
    if (!(mlo_is_mld_sta(vdev))) {
        return;
    }
    if (((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) || ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
        return;
    }
    if mlo_mgr_is_link_switch_in_progress(vdev) {
        return;
    }
    ml_nlink_get_link_info(psoc, vdev, (((8 as i32)) as u8), (((3 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    if (((((policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as i32)) != 0) && ((((wlan_mlme_is_aux_emlsr_support(psoc)) as i32)) != 0)) {
        ml_nlink_update_disallow_modes(psoc, vdev, ((1 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (0 as u32));
    }
}

// source line 1150
unsafe extern "C" fn ml_nlink_is_support_emlsr_with_freq(mut psoc: *mut wlan_objmgr_psoc, mut ml_freq_lst: *mut u32, mut legacy_intf_freq: u32) -> bool {
    let mut ml_hc_id: u32 = 0 as u32;
    let mut legacy_hc_id: u32 = 0 as u32;
    let mut disallow_tbl: *mut [[disallow_mlo_modes; 10]; 17] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[disallow_mlo_modes; 10]; 17]);
    let mut mlo_modes: disallow_mlo_modes = core::mem::zeroed::<disallow_mlo_modes>();
    let mut disallow_mode_bitmap: u32 = 0 as u32;
    ml_hc_id = get_hc_id(psoc, (((2 as i32)) as u8), ml_freq_lst);
    if ((ml_hc_id) >= ((((17 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid ml_hc_id, %d\0".as_ptr()) as *const u8), ml_hc_id);
        return ((0 as i32)) != 0;
    }
    if ((((((ml_hc_id) != ((((4 as i32)) as u32)))) && (((ml_hc_id) != ((((5 as i32)) as u32)))))) && (((ml_hc_id) != ((((6 as i32)) as u32))))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"ml %s no emlsr support\0".as_ptr()) as *const u8), hc_id_to_string(ml_hc_id));
        return ((0 as i32)) != 0;
    }
    legacy_hc_id = get_hc_id(psoc, (((1 as i32)) as u8), (((&raw mut (legacy_intf_freq))) as *mut u32));
    if ((legacy_hc_id) >= ((((10 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid legacy_hc_id %d\0".as_ptr()) as *const u8), legacy_hc_id);
        return ((0 as i32)) != 0;
    }
    disallow_tbl = get_disallow_mlo_mode_table(psoc);
    if (!(!(disallow_tbl).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid disallow_tbl rd %d\0".as_ptr()) as *const u8), policy_mgr_get_rd_type(psoc));
        return ((0 as i32)) != 0;
    }
    mlo_modes = (*(((((((disallow_tbl) as *mut [disallow_mlo_modes; 10])).wrapping_offset((ml_hc_id) as isize))) as *const disallow_mlo_modes)).wrapping_offset((legacy_hc_id) as isize));
    disallow_mode_bitmap = (mlo_modes).allow_mcc;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"ml %s legacy %s rd %d disallow_mode_bitmap 0x%x\0".as_ptr()) as *const u8), hc_id_to_string(ml_hc_id), hc_id_to_string(legacy_hc_id), policy_mgr_get_rd_type(psoc), disallow_mode_bitmap);
    if (((((((disallow_mode_bitmap) & ((((1 as i32)) as u32)))) != 0) || ((((disallow_mode_bitmap) & ((((2 as i32)) as u32)))) != 0))) || ((((disallow_mode_bitmap) & ((((4 as i32)) as u32)))) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_convert_linkid_bitmap_to_vdev_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut link_bitmap: u32, mut associated_bitmap: *mut u32, mut vdev_id_bitmap_sz: *mut u32, mut vdev_id_bitmap: *mut u32, mut vdev_id_num: *mut u8, mut vdev_ids: *mut u8) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut bitmap_sz: u8 = (0 as u8);
    let mut num_vdev: u8 = (0 as u8);
    let mut link_id: u16 = 0 as u16;
    let mut vdev_id: u8 = 0 as u8;
    let mut associated_link_bitmap: u32 = (0 as u32);
    let mut vdev_per_bitmap: u8 = (((32 as u64)) as u8);
    (*(vdev_id_bitmap_sz)) = (0 as u32);
    (*(vdev_id_num)) = (0 as u8);
    qdf_mem_zero(((vdev_id_bitmap) as *mut core::ffi::c_void), (((8 as u64)) as u32));
    qdf_mem_zero(((vdev_ids) as *mut core::ffi::c_void), (((2 as u64)) as u32));
    if !(associated_bitmap).is_null() {
        (*(associated_bitmap)) = (0 as u32);
    }
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_convert_linkid_bitmap_to_vdev_bitmap\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            vdev_id = wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            if (!(__qdf_test_bit(((i) as u32), (((&raw mut (*(sta_ctx)).wlan_connected_links)) as *mut u64)))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev %d is not connected\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            link_id = ((wlan_vdev_get_link_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as u16);
            if ((((link_id) as i32)) >= ((15 as i32))) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link id %d\0".as_ptr()) as *const u8), ((b"ml_nlink_convert_linkid_bitmap_to_vdev_bitmap\0".as_ptr()) as *const u8), ((link_id) as i32));
                continue '__kf_loop_1;
            }
            { let __old = associated_link_bitmap; let __nv = (__old | ((((((1 as i32)) << ((((link_id) as i32)) as u32))) as u32))); associated_link_bitmap = __nv; __nv };
            if (!((((link_bitmap) & ((((((1 as i32)) << ((((link_id) as i32)) as u32))) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            j = (({ let __a: i32 = ((vdev_id) as i32); let __b: i32 = ((vdev_per_bitmap) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            if ((((j) as i32)) >= ((2 as i32))) {
                break '__kf_loop_1;
            }
            { let __lp = (((vdev_id_bitmap).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (({ let __a: i32 = ((vdev_id) as i32); let __b: i32 = ((vdev_per_bitmap) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u32))); *__lp = __nv; __nv };
            if ((((((j) as i32)).wrapping_add((1 as i32)))) > (((bitmap_sz) as i32))) {
                bitmap_sz = ((((((j) as i32)).wrapping_add((1 as i32)))) as u8);
            }
            if ((((num_vdev) as i32)) >= ((2 as i32))) {
                break '__kf_loop_1;
            }
            (*(vdev_ids).wrapping_offset(({ let __old = num_vdev; let __nv = (__old).wrapping_add(1); num_vdev = __nv; __old }) as isize)) = vdev_id;
        }
    }
    mlo_dev_lock_release(mlo_dev_ctx);
    (*(vdev_id_bitmap_sz)) = ((bitmap_sz) as u32);
    (*(vdev_id_num)) = num_vdev;
    if !(associated_bitmap).is_null() {
        (*(associated_bitmap)) = associated_link_bitmap;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev %d link bitmap 0x%x vdev_bitmap 0x%x sz %d num %d assoc 0x%x for bitmap 0x%x\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((link_bitmap) & (associated_link_bitmap)), (*(vdev_id_bitmap).wrapping_offset(((0 as i32)) as isize)), (*(vdev_id_bitmap_sz)), ((num_vdev) as i32), associated_link_bitmap, link_bitmap);
}

// source line 1286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_convert_vdev_bitmap_to_linkid_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut vdev_id_bitmap_sz: u32, mut vdev_id_bitmap: *mut u32, mut link_bitmap: *mut u32, mut associated_bitmap: *mut u32) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut link_id: u16 = 0 as u16;
    let mut vdev_id: u8 = 0 as u8;
    let mut associated_link_bitmap: u32 = (0 as u32);
    let mut vdev_per_bitmap: u8 = (((32 as u64)) as u8);
    (*(link_bitmap)) = (0 as u32);
    if !(associated_bitmap).is_null() {
        (*(associated_bitmap)) = (0 as u32);
    }
    if (!((vdev_id_bitmap_sz) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev_id_bitmap_sz 0\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_convert_vdev_bitmap_to_linkid_bitmap\0".as_ptr()) as *const u8));
        return;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    mlo_dev_lock_acquire(mlo_dev_ctx);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            vdev_id = wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            if (!(__qdf_test_bit(((i) as u32), (((&raw mut (*(sta_ctx)).wlan_connected_links)) as *mut u64)))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev %d is not connected\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            link_id = ((wlan_vdev_get_link_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as u16);
            if ((((link_id) as i32)) >= ((15 as i32))) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link id %d\0".as_ptr()) as *const u8), ((b"ml_nlink_convert_vdev_bitmap_to_linkid_bitmap\0".as_ptr()) as *const u8), ((link_id) as i32));
                continue '__kf_loop_1;
            }
            { let __old = associated_link_bitmap; let __nv = (__old | ((((((1 as i32)) << ((((link_id) as i32)) as u32))) as u32))); associated_link_bitmap = __nv; __nv };
            j = (({ let __a: i32 = ((vdev_id) as i32); let __b: i32 = ((vdev_per_bitmap) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            if ((((j) as u32)) >= (vdev_id_bitmap_sz)) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev id %d\0".as_ptr()) as *const u8), ((b"ml_nlink_convert_vdev_bitmap_to_linkid_bitmap\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            if (!(((((*(vdev_id_bitmap).wrapping_offset((j) as isize))) & ((((((1 as i32)) << (({ let __a: i32 = ((vdev_id) as i32); let __b: i32 = ((vdev_per_bitmap) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            { let __lp = (link_bitmap) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((link_id) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        }
    }
    mlo_dev_lock_release(mlo_dev_ctx);
    if !(associated_bitmap).is_null() {
        (*(associated_bitmap)) = associated_link_bitmap;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev %d link bitmap 0x%x vdev_bitmap 0x%x sz %d assoc 0x%x\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(link_bitmap)), (*(vdev_id_bitmap).wrapping_offset(((0 as i32)) as isize)), vdev_id_bitmap_sz, associated_link_bitmap);
}

// source line 1357
unsafe extern "C" fn ml_nlink_set_emlsr_mode_disable_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req_source: u32) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut old_flags: u32 = (0 as u32);
    let mut link_force_ctx: *mut wlan_link_force_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_link_force_context);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_set_emlsr_mode_disable_req\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    link_force_ctx = (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx)) as *mut wlan_link_force_context);
    old_flags = (*(link_force_ctx)).emlsr_disable_req_flags;
    { let __lp = ((&raw mut (*(link_force_ctx)).emlsr_disable_req_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (req_source)); *__lp = __nv; __nv };
    __qdf_trace_noop((((143 as i32)) as u32), ((b"set disable_req to 0x%x from 0x%x by req 0x%x\0".as_ptr()) as *const u8), (*(link_force_ctx)).emlsr_disable_req_flags, old_flags, req_source);
    mlo_dev_lock_release(mlo_dev_ctx);
    return old_flags;
}

// source line 1384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_clr_emlsr_mode_disable_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req_source: u32) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut old_flags: u32 = (0 as u32);
    let mut link_force_ctx: *mut wlan_link_force_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_link_force_context);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return (0 as u32);
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    link_force_ctx = (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx)) as *mut wlan_link_force_context);
    old_flags = (*(link_force_ctx)).emlsr_disable_req_flags;
    { let __lp = ((&raw mut (*(link_force_ctx)).emlsr_disable_req_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(req_source)))); *__lp = __nv; __nv };
    __qdf_trace_noop((((143 as i32)) as u32), ((b"clr disable_req to 0x%x from 0x%x by req 0x%x\0".as_ptr()) as *const u8), (*(link_force_ctx)).emlsr_disable_req_flags, old_flags, req_source);
    mlo_dev_lock_release(mlo_dev_ctx);
    return old_flags;
}

// source line 1409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_get_emlsr_mode_disable_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut req_flags: u32 = (0 as u32);
    let mut link_force_ctx: *mut wlan_link_force_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_link_force_context);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return (0 as u32);
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    link_force_ctx = (((&raw mut (*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx)) as *mut wlan_link_force_context);
    req_flags = (*(link_force_ctx)).emlsr_disable_req_flags;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"disable_req 0x%x\0".as_ptr()) as *const u8), req_flags);
    mlo_dev_lock_release(mlo_dev_ctx);
    return req_flags;
}

// source line 1430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_get_curr_force_state(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_get_curr_force_state\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    qdf_mem_copy(((force_cmd) as *mut core::ffi::c_void), (((((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).force_state)) as *mut ml_link_force_state)) as *const core::ffi::c_void), (((18u64)) as u32));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_clr_force_state(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut force_state: *mut ml_link_force_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_force_state);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    force_state = (((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).force_state)) as *mut ml_link_force_state);
    qdf_mem_zero(((force_state) as *mut core::ffi::c_void), (((18u64)) as u32));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x\0".as_ptr()) as *const u8), (((*(force_state)).force_inactive_bitmap) as i32), (((*(force_state)).force_active_bitmap) as i32), (((*(force_state)).force_inactive_num) as i32), (((*(force_state)).force_inactive_num_bitmap) as i32), (((*(force_state)).force_active_num) as i32), (((*(force_state)).force_active_num_bitmap) as i32), (((*(force_state)).curr_dynamic_inactive_bitmap) as i32));
    qdf_mem_zero((((((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).reqs)) as *mut set_link_req)) as *mut core::ffi::c_void), (((80u64)) as u32));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_clr_requested_emlsr_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    mlo_sta_reset_requested_emlsr_mode(mlo_dev_ctx);
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1485
unsafe extern "C" fn ml_nlink_update_link_bitmap(mut curr_link_bitmap: *mut u16, mut link_bitmap: u16, mut ctrl: u32) {
    match ((ctrl) as i128) {
        0 => '__kf_sw_1: {
            (*(curr_link_bitmap)) = link_bitmap;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = (curr_link_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!(((link_bitmap) as i32)))) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = (curr_link_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | (((((link_bitmap) as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown update ctrl %d\0".as_ptr()) as *const u8), ((b"ml_nlink_update_link_bitmap\0".as_ptr()) as *const u8), ctrl);
            return;
        },
    }
}

// source line 1506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_set_curr_force_active_state(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut link_bitmap: u16, mut ctrl: u32) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut force_state: *mut ml_link_force_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_force_state);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_set_curr_force_active_state\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    force_state = (((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).force_state)) as *mut ml_link_force_state);
    ml_nlink_update_link_bitmap((((&raw mut (*(force_state)).force_active_bitmap)) as *mut u16), link_bitmap, ctrl);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x:ctrl %d bitmap 0x%x\0".as_ptr()) as *const u8), (((*(force_state)).force_inactive_bitmap) as i32), (((*(force_state)).force_active_bitmap) as i32), (((*(force_state)).force_inactive_num) as i32), (((*(force_state)).force_inactive_num_bitmap) as i32), (((*(force_state)).force_active_num) as i32), (((*(force_state)).force_active_num_bitmap) as i32), (((*(force_state)).curr_dynamic_inactive_bitmap) as i32), ctrl, ((link_bitmap) as i32));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_set_curr_force_inactive_state(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut link_bitmap: u16, mut ctrl: u32) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut force_state: *mut ml_link_force_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_force_state);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_set_curr_force_inactive_state\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    force_state = (((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).force_state)) as *mut ml_link_force_state);
    ml_nlink_update_link_bitmap((((&raw mut (*(force_state)).force_inactive_bitmap)) as *mut u16), link_bitmap, ctrl);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x:ctrl %d bitmap 0x%x\0".as_ptr()) as *const u8), (((*(force_state)).force_inactive_bitmap) as i32), (((*(force_state)).force_active_bitmap) as i32), (((*(force_state)).force_inactive_num) as i32), (((*(force_state)).force_inactive_num_bitmap) as i32), (((*(force_state)).force_active_num) as i32), (((*(force_state)).force_active_num_bitmap) as i32), (((*(force_state)).curr_dynamic_inactive_bitmap) as i32), ctrl, ((link_bitmap) as i32));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_set_curr_force_active_num_state(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut link_num: u8, mut link_bitmap: u16) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut force_state: *mut ml_link_force_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_force_state);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_set_curr_force_active_num_state\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    force_state = (((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).force_state)) as *mut ml_link_force_state);
    (*(force_state)).force_active_num = link_num;
    (*(force_state)).force_active_num_bitmap = link_bitmap;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x:num %d bitmap 0x%x\0".as_ptr()) as *const u8), (((*(force_state)).force_inactive_bitmap) as i32), (((*(force_state)).force_active_bitmap) as i32), (((*(force_state)).force_inactive_num) as i32), (((*(force_state)).force_inactive_num_bitmap) as i32), (((*(force_state)).force_active_num) as i32), (((*(force_state)).force_active_num_bitmap) as i32), (((*(force_state)).curr_dynamic_inactive_bitmap) as i32), ((link_num) as i32), ((link_bitmap) as i32));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_set_curr_force_inactive_num_state(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut link_num: u8, mut link_bitmap: u16) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut force_state: *mut ml_link_force_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_force_state);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_set_curr_force_inactive_num_state\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    force_state = (((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).force_state)) as *mut ml_link_force_state);
    (*(force_state)).force_inactive_num = link_num;
    (*(force_state)).force_inactive_num_bitmap = link_bitmap;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x:num %d bitmap 0x%x\0".as_ptr()) as *const u8), (((*(force_state)).force_inactive_bitmap) as i32), (((*(force_state)).force_active_bitmap) as i32), (((*(force_state)).force_inactive_num) as i32), (((*(force_state)).force_inactive_num_bitmap) as i32), (((*(force_state)).force_active_num) as i32), (((*(force_state)).force_active_num_bitmap) as i32), (((*(force_state)).curr_dynamic_inactive_bitmap) as i32), ((link_num) as i32), ((link_bitmap) as i32));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_set_dynamic_inactive_links(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut dynamic_link_bitmap: u16) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut force_state: *mut ml_link_force_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_force_state);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_set_dynamic_inactive_links\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    force_state = (((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).force_state)) as *mut ml_link_force_state);
    (*(force_state)).curr_dynamic_inactive_bitmap = dynamic_link_bitmap;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x:dynamic bitmap 0x%x\0".as_ptr()) as *const u8), (((*(force_state)).force_inactive_bitmap) as i32), (((*(force_state)).force_active_bitmap) as i32), (((*(force_state)).force_inactive_num) as i32), (((*(force_state)).force_inactive_num_bitmap) as i32), (((*(force_state)).force_active_num) as i32), (((*(force_state)).force_active_num_bitmap) as i32), (((*(force_state)).curr_dynamic_inactive_bitmap) as i32), ((dynamic_link_bitmap) as i32));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_update_force_link_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut set_link_req, mut source: u32) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut old: *mut set_link_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut set_link_req);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_update_force_link_request\0".as_ptr()) as *const u8));
        return;
    }
    if ((((source) >= ((((4 as i32)) as u32)))) || (((source) < ((0 as u32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid source %d\0".as_ptr()) as *const u8), ((b"ml_nlink_update_force_link_request\0".as_ptr()) as *const u8), source);
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    old = (((((((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).reqs)) as *mut set_link_req)).wrapping_offset((source) as isize))) as *mut set_link_req);
    (*(old)) = (*(req));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1648
unsafe extern "C" fn ml_nlink_update_concurrency_link_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_state: *mut ml_link_force_state, mut reason: u32) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut req: *mut set_link_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut set_link_req);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_update_concurrency_link_request\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    req = (((((((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).reqs)) as *mut set_link_req)).wrapping_offset(((0 as i32)) as isize))) as *mut set_link_req);
    (*(req)).reason = reason;
    (*(req)).force_active_bitmap = (*(force_state)).force_active_bitmap;
    (*(req)).force_inactive_bitmap = (*(force_state)).force_inactive_bitmap;
    (*(req)).force_active_num = (*(force_state)).force_active_num;
    (*(req)).force_inactive_num = (*(force_state)).force_inactive_num;
    (*(req)).force_inactive_num_bitmap = (*(force_state)).force_inactive_num_bitmap;
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_init_concurrency_link_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut req: *mut set_link_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut set_link_req);
    let mut force_state: *mut ml_link_force_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_force_state);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_init_concurrency_link_request\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    force_state = (((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).force_state)) as *mut ml_link_force_state);
    req = (((((((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).reqs)) as *mut set_link_req)).wrapping_offset(((0 as i32)) as isize))) as *mut set_link_req);
    (*(req)).reason = (((1 as i32)) as u32);
    (*(req)).force_active_bitmap = (*(force_state)).force_active_bitmap;
    (*(req)).force_inactive_bitmap = (*(force_state)).force_inactive_bitmap;
    (*(req)).force_active_num = (*(force_state)).force_active_num;
    (*(req)).force_inactive_num = (*(force_state)).force_inactive_num;
    (*(req)).force_inactive_num_bitmap = (*(force_state)).force_inactive_num_bitmap;
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1704
unsafe extern "C" fn ml_nlink_get_force_link_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut set_link_req, mut source: u32) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut old: *mut set_link_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut set_link_req);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_get_force_link_request\0".as_ptr()) as *const u8));
        return;
    }
    if ((((source) >= ((((4 as i32)) as u32)))) || (((source) < ((0 as u32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid source %d\0".as_ptr()) as *const u8), ((b"ml_nlink_get_force_link_request\0".as_ptr()) as *const u8), source);
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    old = (((((((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).reqs)) as *mut set_link_req)).wrapping_offset((source) as isize))) as *mut set_link_req);
    (*(req)) = (*(old));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1728
unsafe extern "C" fn ml_nlink_clr_force_link_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut source: u32) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut req: *mut set_link_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut set_link_req);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_clr_force_link_request\0".as_ptr()) as *const u8));
        return;
    }
    if ((((source) >= ((((4 as i32)) as u32)))) || (((source) < ((0 as u32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid source %d\0".as_ptr()) as *const u8), ((b"ml_nlink_clr_force_link_request\0".as_ptr()) as *const u8), source);
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    req = (((((((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).reqs)) as *mut set_link_req)).wrapping_offset((source) as isize))) as *mut set_link_req);
    qdf_mem_zero(((req) as *mut core::ffi::c_void), (((20u64)) as u32));
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_get_dynamic_inactive_links(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut dynamic_link_bitmap: *mut u16, mut force_link_bitmap: *mut u16) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut force_state: *mut ml_link_force_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_force_state);
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_get_dynamic_inactive_links\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    force_state = (((&raw mut ((*((*(mlo_dev_ctx)).sta_ctx)).link_force_ctx).force_state)) as *mut ml_link_force_state);
    (*(dynamic_link_bitmap)) = (*(force_state)).curr_dynamic_inactive_bitmap;
    (*(force_link_bitmap)) = (*(force_state)).force_inactive_bitmap;
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 1786
unsafe extern "C" fn ml_nlink_get_affect_ml_sta(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_objmgr_vdev {
    let mut num_ml_sta: u8 = (0 as u8);
    let mut num_disabled_ml_sta: u8 = (0 as u8);
    let mut ml_sta_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ml_freq_lst: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    policy_mgr_get_ml_sta_info_psoc(psoc, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (num_disabled_ml_sta))) as *mut u8), (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (ml_freq_lst))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (((!((num_ml_sta) != 0))) || (((((num_ml_sta) as i32)) > ((4 as i32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if ((((num_ml_sta) as i32)) > ((4 as i32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected num_ml_sta %d\0".as_ptr()) as *const u8), ((num_ml_sta) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (((90 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"ml_nlink_get_affect_ml_sta\0".as_ptr()) as *const u8), (((*((((&raw mut (ml_sta_vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    return vdev;
}

// source line 1815
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_is_nlink_service_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"ml_is_nlink_service_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((296 as i32)) as u32));
}

// source line 1830
unsafe extern "C" fn ml_nlink_get_standby_link_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut flag: u8, mut ml_num_link_sz: u8, mut ml_link_info: *mut ml_link_info, mut ml_freq_lst: *mut u32, mut ml_vdev_lst: *mut u8, mut ml_linkid_lst: *mut u8, mut ml_num_link: *mut u8, mut ml_link_bitmap: *mut u32) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    link_info = mlo_mgr_get_ap_link(vdev);
    if (!(!(link_info).is_null())) {
        return;
    }
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                break '__kf_loop_1;
            }
            if (((((*(link_info)).vdev_id) as i32)) == ((255 as i32))) {
                if (((((*(ml_num_link))) as i32)) >= (((ml_num_link_sz) as i32))) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"link lst overflow\0".as_ptr()) as *const u8));
                    break '__kf_loop_1;
                }
                if (!(((*((*(link_info)).link_chan_info)).ch_freq) != 0)) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"link freq 0!\0".as_ptr()) as *const u8));
                    break '__kf_loop_1;
                }
                if ((((*(ml_link_bitmap))) & ((((((1 as i32)) << (((((*(link_info)).link_id) as i32)) as u32))) as u32)))) != 0 {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected standby linkid %d\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32));
                    break '__kf_loop_1;
                }
                if (((((*(link_info)).link_id) as i32)) >= ((15 as i32))) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid standby link id %d\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32));
                    break '__kf_loop_1;
                }
                if (((((((flag) as i32)) & ((1 as i32)))) != 0) && ((qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(link_info)).link_status_flags)) as *mut u64)) as *mut u64))) != 0)) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"standby link %d is removed\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32));
                    continue '__kf_loop_1;
                }
                if (((((((flag) as i32)) & ((2 as i32)))) != 0) && ((!((qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(link_info)).link_status_flags)) as *mut u64)) as *mut u64))) != 0)))) {
                    continue '__kf_loop_1;
                }
                (*(ml_freq_lst).wrapping_offset(((*(ml_num_link))) as isize)) = (((*((*(link_info)).link_chan_info)).ch_freq) as u32);
                (*(ml_vdev_lst).wrapping_offset(((*(ml_num_link))) as isize)) = (((255 as i32)) as u8);
                (*(ml_linkid_lst).wrapping_offset(((*(ml_num_link))) as isize)) = (*(link_info)).link_id;
                { let __lp = (ml_link_bitmap) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*(link_info)).link_id) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                if (((((flag) as i32)) & ((16 as i32)))) != 0 {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev %d link %d freq %d bitmap 0x%x flag 0x%x\0".as_ptr()) as *const u8), (((*(ml_vdev_lst).wrapping_offset(((*(ml_num_link))) as isize))) as i32), (((*(ml_linkid_lst).wrapping_offset(((*(ml_num_link))) as isize))) as i32), (*(ml_freq_lst).wrapping_offset(((*(ml_num_link))) as isize)), (*(ml_link_bitmap)), ((flag) as i32));
                }
                { let __lp = (ml_num_link) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
}

// source line 1907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_get_standby_link_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ml_num_link: u8 = (0 as u8);
    let mut standby_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_freq_lst: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ml_linkid_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_link_info: [ml_link_info; 3] = core::mem::zeroed::<[ml_link_info; 3]>();
    ml_nlink_get_standby_link_info(psoc, vdev, (((16 as i32)) as u8), (((3 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (standby_link_bitmap))) as *mut u32));
    return standby_link_bitmap;
}

// source line 1927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_get_standby_link_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut standby_link_bmap: u32) -> u32 {
    let mut ml_num_link: u8 = (0 as u8);
    let mut standby_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_freq_lst: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ml_linkid_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_link_info: [ml_link_info; 3] = core::mem::zeroed::<[ml_link_info; 3]>();
    let mut freq: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    ml_nlink_get_standby_link_info(psoc, vdev, (0 as u8), (((3 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (standby_link_bitmap))) as *mut u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if (((standby_link_bmap) & ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32)))) != 0 {
                freq = (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize));
                break '__kf_loop_1;
            }
        }
    }
    return freq;
}

// source line 1971
unsafe extern "C" fn ml_nlink_get_link_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut flag: u8, mut ml_num_link_sz: u8, mut ml_link_info: *mut ml_link_info, mut ml_freq_lst: *mut u32, mut ml_vdev_lst: *mut u8, mut ml_linkid_lst: *mut u8, mut ml_num_link: *mut u8, mut ml_link_bitmap: *mut u32) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: u8 = 0 as u8;
    let mut num_link: u8 = (0 as u8);
    let mut link_bitmap: u32 = (0 as u32);
    let mut link_id: u16 = 0 as u16;
    let mut vdev_id: u8 = 0 as u8;
    let mut connected: bool = ((0 as i32)) != 0;
    (*(ml_num_link)) = (0 as u8);
    (*(ml_link_bitmap)) = (0 as u32);
    qdf_mem_zero(((ml_link_info) as *mut core::ffi::c_void), (((((8u64)).wrapping_mul(((ml_num_link_sz) as u64)))) as u32));
    qdf_mem_zero(((ml_freq_lst) as *mut core::ffi::c_void), (((((4u64)).wrapping_mul(((ml_num_link_sz) as u64)))) as u32));
    qdf_mem_zero(((ml_linkid_lst) as *mut core::ffi::c_void), (((((1u64)).wrapping_mul(((ml_num_link_sz) as u64)))) as u32));
    qdf_mem_zero(((ml_vdev_lst) as *mut core::ffi::c_void), (((((1u64)).wrapping_mul(((ml_num_link_sz) as u64)))) as u32));
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_get_link_info\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_lock_acquire(mlo_dev_ctx);
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    link_bitmap = (0 as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (!(__qdf_test_bit(((i) as u32), (((&raw mut (*(sta_ctx)).wlan_connected_links)) as *mut u64)))) {
                continue '__kf_loop_1;
            }
            if (!(wlan_cm_is_vdev_connected((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Vdev id %d is not in connected state\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32));
                continue '__kf_loop_1;
            }
            connected = ((1 as i32)) != 0;
            vdev_id = wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            link_id = ((wlan_vdev_get_link_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as u16);
            if ((((link_id) as i32)) >= ((15 as i32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid link id %x for vdev %d\0".as_ptr()) as *const u8), ((link_id) as i32), ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            if (((((((flag) as i32)) & ((1 as i32)))) != 0) && ((((wlan_get_vdev_link_removed_flag_by_vdev_id(psoc, vdev_id)) as i32)) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev id %d link %d is removed\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((link_id) as i32));
                continue '__kf_loop_1;
            }
            if (((((((flag) as i32)) & ((2 as i32)))) != 0) && ((!(wlan_get_vdev_link_removed_flag_by_vdev_id(psoc, vdev_id))))) {
                continue '__kf_loop_1;
            }
            if (((((((flag) as i32)) & ((4 as i32)))) != 0) && ((((mlo_is_sta_in_quiet_status(mlo_dev_ctx, ((link_id) as u8))) as i32)) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev id %d link %d is quiet\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((link_id) as i32));
                continue '__kf_loop_1;
            }
            if ((((num_link) as i32)) >= (((ml_num_link_sz) as i32))) {
                break '__kf_loop_1;
            }
            (*(ml_freq_lst).wrapping_offset((num_link) as isize)) = wlan_get_operation_chan_freq((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            (*(ml_vdev_lst).wrapping_offset((num_link) as isize)) = vdev_id;
            (*(ml_linkid_lst).wrapping_offset((num_link) as isize)) = ((link_id) as u8);
            { let __old = link_bitmap; let __nv = (__old | ((((((1 as i32)) << ((((link_id) as i32)) as u32))) as u32))); link_bitmap = __nv; __nv };
            if (((((flag) as i32)) & ((16 as i32)))) != 0 {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev %d link %d freq %d bitmap 0x%x flag 0x%x\0".as_ptr()) as *const u8), (((*(ml_vdev_lst).wrapping_offset((num_link) as isize))) as i32), (((*(ml_linkid_lst).wrapping_offset((num_link) as isize))) as i32), (*(ml_freq_lst).wrapping_offset((num_link) as isize)), link_bitmap, ((flag) as i32));
            }
            { let __old = num_link; let __nv = (__old).wrapping_add(1); num_link = __nv; __old };
        }
    }
    if (((((connected) as i32)) != 0) && ((!((((((flag) as i32)) & ((8 as i32)))) != 0)))) {
        ml_nlink_get_standby_link_info(psoc, vdev, flag, ml_num_link_sz, ml_link_info, ml_freq_lst, ml_vdev_lst, ml_linkid_lst, (((&raw mut (num_link))) as *mut u8), (((&raw mut (link_bitmap))) as *mut u32));
    }
    mlo_dev_lock_release(mlo_dev_ctx);
    (*(ml_num_link)) = num_link;
    (*(ml_link_bitmap)) = link_bitmap;
}

// source line 2081
unsafe extern "C" fn ml_nlink_get_available_link_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    return ml_link_bitmap;
}

// source line 2108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_link_bitmap_to_link_ids(mut link_bitmap: u32, mut link_id_sz: u8, mut link_ids: *mut u8) -> u32 {
    let mut i: u32 = (0 as u32);
    let mut id: u8 = (0 as u8);
    '__kf_loop_1: while (link_bitmap) != 0 {
        if (((link_bitmap) & ((((1 as i32)) as u32)))) != 0 {
            if ((((id) as i32)) >= ((15 as i32))) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkid invalid %d 0x%x\0".as_ptr()) as *const u8), ((b"convert_link_bitmap_to_link_ids\0".as_ptr()) as *const u8), ((id) as i32), link_bitmap);
                break '__kf_loop_1;
            }
            if !(link_ids).is_null() {
                if ((i) >= (((link_id_sz) as u32))) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkid buff overflow 0x%x\0".as_ptr()) as *const u8), ((b"convert_link_bitmap_to_link_ids\0".as_ptr()) as *const u8), link_bitmap);
                    break '__kf_loop_1;
                }
                (*(link_ids).wrapping_offset((i) as isize)) = id;
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        { let __old = link_bitmap; let __nv = (__old >> (((1 as i32)) as u32)); link_bitmap = __nv; __nv };
        { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old };
    }
    return i;
}

// source line 2142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_convert_link_bitmap_to_ids(mut link_bitmap: u32, mut link_id_sz: u8, mut link_ids: *mut u8) -> u32 {
    return convert_link_bitmap_to_link_ids(link_bitmap, link_id_sz, link_ids);
}

// source line 2151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_convert_vdev_ids_to_link_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut mlo_vdev_lst: *mut u8, mut num_ml_vdev: u8) -> u32 {
    let mut tmp_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u8 = 0 as u8;
    let mut link_id: u8 = 0 as u8;
    let mut link_bitmap: u32 = (0 as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_ml_vdev) as i32)))) { break '__kf_loop_1; }
            tmp_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(mlo_vdev_lst).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
            if (!(!(tmp_vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev not found for vdev_id %d \0".as_ptr()) as *const u8), ((b"ml_nlink_convert_vdev_ids_to_link_bitmap\0".as_ptr()) as *const u8), (((*(mlo_vdev_lst).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_1;
            }
            link_id = wlan_vdev_get_link_id(tmp_vdev);
            if ((((link_id) as i32)) == ((255 as i32))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d has invalid link id %d\0".as_ptr()) as *const u8), ((b"ml_nlink_convert_vdev_ids_to_link_bitmap\0".as_ptr()) as *const u8), (((*(mlo_vdev_lst).wrapping_offset((i) as isize))) as i32), ((link_id) as i32));
            } else {
                { let __old = link_bitmap; let __nv = (__old | ((((((1 as i32)) << ((((link_id) as i32)) as u32))) as u32))); link_bitmap = __nv; __nv };
            }
            wlan_objmgr_vdev_release_ref(tmp_vdev, (((24 as i32)) as u32));
        }
    }
    return link_bitmap;
}

// source line 2194
unsafe extern "C" fn ml_nlink_sta_inactivity_allowed_with_quiet(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_inactive_bitmap: u16) -> bool {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    ml_nlink_get_link_info(psoc, vdev, (((5 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    { let __old = ml_link_bitmap; let __nv = (__old & ((((!(((force_inactive_bitmap) as i32)))) as u32))); ml_link_bitmap = __nv; __nv };
    if (!((ml_link_bitmap) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"not allow - no active link after force inactive 0x%x\0".as_ptr()) as *const u8), ((force_inactive_bitmap) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2235
unsafe extern "C" fn ml_nlink_allow_conc(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut no_forced_bitmap: u16, mut force_inactive_bitmap: u16) -> bool {
    if (!(ml_nlink_sta_inactivity_allowed_with_quiet(psoc, vdev, force_inactive_bitmap))) {
        return ((0 as i32)) != 0;
    }
    return policy_mgr_allow_non_force_link_bitmap(psoc, vdev, no_forced_bitmap, force_inactive_bitmap);
}

// source line 2474
unsafe extern "C" fn get_force_inactive_table(mut psoc: *mut wlan_objmgr_psoc, mut pm_mode: u32) -> *mut [[force_inactive_modes; 10]; 17] {
    let mut rd_type: u32 = 0 as u32;
    let mut force_inactive_table: *mut [[force_inactive_modes; 10]; 17] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[force_inactive_modes; 10]; 17]);
    rd_type = policy_mgr_get_rd_type(psoc);
    if ((pm_mode) == ((((1 as i32)) as u32))) {
        force_inactive_table = (*((((&raw mut (sap_tbl))) as *mut *mut [[force_inactive_modes; 10]; 17])).wrapping_offset((rd_type) as isize));
    } else {
        if ((((((pm_mode) == ((0 as u32)))) || (((pm_mode) == ((((2 as i32)) as u32)))))) || (((pm_mode) == ((((3 as i32)) as u32))))) {
            force_inactive_table = (*((((&raw mut (sta_p2p_tbl))) as *mut *mut [[force_inactive_modes; 10]; 17])).wrapping_offset((rd_type) as isize));
        }
    }
    return force_inactive_table;
}

// source line 2491
unsafe extern "C" fn hc_id_2_link_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut ml_num_link: u8, mut ml_freq_lst: *mut u32, mut ml_linkid_lst: *mut u8, mut hc_id: u32, mut link_bitmap: *mut u32) {
    let mut link_map: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut i: u8 = 0 as u8;
    let mut sbs_cut_off_freq: u32 = policy_mgr_get_5g_low_high_cut_freq(psoc);
    qdf_mem_zero((((((&raw mut (link_map))) as *mut u32)) as *mut core::ffi::c_void), (((16u64)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq((*(ml_freq_lst).wrapping_offset((i) as isize))) {
                { let __lp = ((((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*(ml_linkid_lst).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            } else {
                if (((*(ml_freq_lst).wrapping_offset((i) as isize))) <= (sbs_cut_off_freq)) {
                    { let __lp = ((((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*(ml_linkid_lst).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*(ml_linkid_lst).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
        }
    }
    match ((hc_id) as i128) {
        1 => '__kf_sw_2: {
            (*(link_bitmap)) = (*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            (*(link_bitmap)) = (*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            (*(link_bitmap)) = (*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            break '__kf_sw_2;
        },
        4 => '__kf_sw_2: {
            (*(link_bitmap)) = (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
            break '__kf_sw_2;
        },
        5 => '__kf_sw_2: {
            (*(link_bitmap)) = (*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            break '__kf_sw_2;
        },
        6 => '__kf_sw_2: {
            (*(link_bitmap)) = (*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        7 => '__kf_sw_2: {
            (*(link_bitmap)) = (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))));
            break '__kf_sw_2;
        },
        8 => '__kf_sw_2: {
            (*(link_bitmap)) = (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
            break '__kf_sw_2;
        },
        10 => '__kf_sw_2: {
            (*(link_bitmap)) = (((((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
            break '__kf_sw_2;
        },
        11 => '__kf_sw_2: {
            (*(link_bitmap)) = (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))));
            break '__kf_sw_2;
        },
        12 => '__kf_sw_2: {
            (*(link_bitmap)) = (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
            break '__kf_sw_2;
        },
        13 => '__kf_sw_2: {
            (*(link_bitmap)) = (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
            break '__kf_sw_2;
        },
        14 => '__kf_sw_2: {
            (*(link_bitmap)) = (((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) | ((*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
            break '__kf_sw_2;
        },
        15 => '__kf_sw_2: {
            (*(link_bitmap)) = (*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        16 => '__kf_sw_2: {
            (*(link_bitmap)) = (*((((&raw mut (link_map))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            return;
        },
    }
}

// source line 2567
unsafe extern "C" fn ml_nlink_handle_removal_links(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state) {
    let mut ml_num_link: u8 = (0 as u8);
    let mut force_inactive_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    ml_nlink_get_link_info(psoc, vdev, (((18 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (force_inactive_link_bitmap))) as *mut u32));
    if (force_inactive_link_bitmap) != 0 {
        (*(force_cmd)).force_inactive_bitmap = ((force_inactive_link_bitmap) as u16);
        __qdf_trace_noop((((143 as i32)) as u32), ((b"AP removed link 0x%x\0".as_ptr()) as *const u8), force_inactive_link_bitmap);
    }
}

// source line 2592
unsafe extern "C" fn ml_nlink_handle_comm_intf_emlsr(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state, mut legacy_vdev_id: u8, mut legacy_freq: u32, mut pm_mode: u32) {
    let mut ml_link_hc_id: u32 = 0 as u32;
    let mut non_ml_hc_id: u32 = 0 as u32;
    let mut force_inactive_hc_id: u32 = 0 as u32;
    let mut force_inactive_num_hc_id: u32 = 0 as u32;
    let mut force_inactive_bitmap: u32 = (0 as u32);
    let mut force_inactive_num_bitmap: u32 = (0 as u32);
    let mut scc_link_bitmap: u32 = (0 as u32);
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_freq_lst: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ml_linkid_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_link_info: [ml_link_info; 3] = core::mem::zeroed::<[ml_link_info; 3]>();
    let mut force_modes: force_inactive_modes = core::mem::zeroed::<force_inactive_modes>();
    let mut i: u8 = 0 as u8;
    let mut force_inactive_tlb: *mut [[force_inactive_modes; 10]; 17] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[force_inactive_modes; 10]; 17]);
    let mut force_link_required: bool = ((0 as i32)) != 0;
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((3 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    let __kf_sw_s_1: usize = match ((pm_mode) as i128) {
        2 => 0,
        3 => 1,
        0 => 2,
        1 => 3,
        _ => 4,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            if (!(policy_mgr_is_vdev_high_tput_or_low_latency(psoc, legacy_vdev_id))) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 3 {
            force_link_required = ((1 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected legacy intf mode %d\0".as_ptr()) as *const u8), pm_mode);
            return;
        }
    }
    if (((!(force_link_required))) && ((((policy_mgr_is_ml_sta_links_in_mcc(psoc, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), ml_num_link, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32)) != 0)) {
        force_link_required = ((1 as i32)) != 0;
    }
    if (!(force_link_required)) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_2; }
            if (((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (legacy_freq)) {
                scc_link_bitmap = (((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32);
                break '__kf_loop_2;
            }
        }
    }
    ml_link_hc_id = get_hc_id(psoc, ml_num_link, (((&raw mut (ml_freq_lst))) as *mut u32));
    if ((ml_link_hc_id) >= ((((17 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid ml_link_hc_id\0".as_ptr()) as *const u8));
        return;
    }
    non_ml_hc_id = get_hc_id(psoc, (((1 as i32)) as u8), (((&raw mut (legacy_freq))) as *mut u32));
    if ((non_ml_hc_id) >= ((((10 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid non_ml_hc_id\0".as_ptr()) as *const u8));
        return;
    }
    force_inactive_tlb = get_force_inactive_table(psoc, pm_mode);
    if (!(!(force_inactive_tlb).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"unable to get force inactive tbl for %s rd %d\0".as_ptr()) as *const u8), device_mode_to_string(pm_mode), policy_mgr_get_rd_type(psoc));
        return;
    }
    force_modes = (*(((((((force_inactive_tlb) as *mut [force_inactive_modes; 10])).wrapping_offset((ml_link_hc_id) as isize))) as *const force_inactive_modes)).wrapping_offset((non_ml_hc_id) as isize));
    force_inactive_hc_id = (force_modes).force_inactive_hc_id;
    force_inactive_num_hc_id = (force_modes).force_inactive_num_hc_id;
    hc_id_2_link_bitmap(psoc, ml_num_link, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_linkid_lst))) as *mut u8), force_inactive_hc_id, (((&raw mut (force_inactive_bitmap))) as *mut u32));
    hc_id_2_link_bitmap(psoc, ml_num_link, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_linkid_lst))) as *mut u8), force_inactive_num_hc_id, (((&raw mut (force_inactive_num_bitmap))) as *mut u32));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"ml %s legacy %s %s inactive mcc %s inactive num %s rd %d\0".as_ptr()) as *const u8), hc_id_to_string(ml_link_hc_id), hc_id_to_string(non_ml_hc_id), device_mode_to_string(pm_mode), hc_id_to_string(force_inactive_hc_id), hc_id_to_string(force_inactive_num_hc_id), policy_mgr_get_rd_type(psoc));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"scc link 0x%x force_inactive_bitmap 0x%x force_inactive_num_bitmap 0x%x\0".as_ptr()) as *const u8), scc_link_bitmap, force_inactive_bitmap, force_inactive_num_bitmap);
    if (force_inactive_bitmap) != 0 {
        if (scc_link_bitmap) != 0 {
            force_inactive_bitmap = ((force_inactive_bitmap) & ((!(scc_link_bitmap))));
        }
        if (((ml_link_bitmap) & ((!(force_inactive_bitmap))))) != 0 {
            (*(force_cmd)).force_inactive_bitmap = ((force_inactive_bitmap) as u16);
        }
    }
    if (force_inactive_num_bitmap) != 0 {
        (*(force_cmd)).force_inactive_num = ((convert_link_bitmap_to_link_ids(force_inactive_num_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as u8);
        if (((((*(force_cmd)).force_inactive_num) as i32)) > ((1 as i32))) {
            { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(force_cmd)).force_inactive_num_bitmap = ((force_inactive_num_bitmap) as u16);
        } else {
            (*(force_cmd)).force_inactive_num = (0 as u8);
        }
    }
}

// source line 2744
unsafe extern "C" fn ml_nlink_handle_mcc_links(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state) {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut affected_link_bitmap: u32 = (0 as u32);
    let mut force_inactive_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    ml_nlink_get_link_info(psoc, vdev, (((18 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (force_inactive_link_bitmap))) as *mut u32));
    if (force_inactive_link_bitmap) != 0 {
        (*(force_cmd)).force_inactive_bitmap = ((force_inactive_link_bitmap) as u16);
        __qdf_trace_noop((((143 as i32)) as u32), ((b"AP removed link 0x%x\0".as_ptr()) as *const u8), force_inactive_link_bitmap);
    }
    ml_nlink_get_link_info(psoc, vdev, (((17 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    policy_mgr_is_ml_sta_links_in_mcc(psoc, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), ml_num_link, (((&raw mut (affected_link_bitmap))) as *mut u32));
    if (affected_link_bitmap) != 0 {
        (*(force_cmd)).force_inactive_num = ((convert_link_bitmap_to_link_ids(affected_link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as u8);
        if (((((*(force_cmd)).force_inactive_num) as i32)) > ((1 as i32))) {
            { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(force_cmd)).force_inactive_num_bitmap = ((affected_link_bitmap) as u16);
        } else {
            (*(force_cmd)).force_inactive_num = (0 as u8);
        }
    }
    if (((force_inactive_link_bitmap) != 0) || ((affected_link_bitmap) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x\0".as_ptr()) as *const u8), (((*(force_cmd)).force_inactive_bitmap) as i32), (((*(force_cmd)).force_active_bitmap) as i32), (((*(force_cmd)).force_inactive_num) as i32), (((*(force_cmd)).force_inactive_num_bitmap) as i32), (((*(force_cmd)).force_active_num) as i32), (((*(force_cmd)).force_active_num_bitmap) as i32), (((*(force_cmd)).curr_dynamic_inactive_bitmap) as i32));
    }
}

// source line 2799
unsafe extern "C" fn ml_nlink_handle_comm_intf_non_dbs(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state, mut legacy_vdev_id: u8, mut legacy_freq: u32, mut pm_mode: u32) {
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut force_inactive_link_bitmap: u32 = 0 as u32;
    let mut scc_link_bitmap: u32 = 0 as u32;
    let mut ml_num_link: u8 = 0 as u8;
    let mut ml_link_bitmap: u32 = 0 as u32;
    let mut ml_vdev_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_freq_lst: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ml_linkid_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_link_info: [ml_link_info; 3] = core::mem::zeroed::<[ml_link_info; 3]>();
    let mut i: u8 = 0 as u8;
    let mut force_link_required: bool = false;
    let mut mcc_to_scc_switch: u32 = 0 as u32;
    '__lbl_force_inactive_num: {
        force_inactive_link_bitmap = (0 as u32);
        scc_link_bitmap = (0 as u32);
        ml_num_link = (0 as u8);
        ml_link_bitmap = (0 as u32);
        force_link_required = ((0 as i32)) != 0;
        ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((3 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
        if ((((ml_num_link) as i32)) < ((2 as i32))) {
            return;
        }
        match ((pm_mode) as i128) {
            2 | 3 | 0 => '__kf_sw_1: {
                break '__lbl_force_inactive_num;
            },
            1 => '__kf_sw_1: {
                mcc_to_scc_switch = policy_mgr_get_mcc_to_scc_switch_mode(psoc);
                if ((mcc_to_scc_switch) != ((((6 as i32)) as u32))) {
                    force_link_required = ((1 as i32)) != 0;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected legacy intf mode %d\0".as_ptr()) as *const u8), pm_mode);
                return;
            },
        }
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_2; }
                if (((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (legacy_freq)) {
                    scc_link_bitmap = (((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32);
                } else {
                    { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
                }
            }
        }
        if (!((((ml_link_bitmap) & ((!(force_inactive_link_bitmap))))) != 0)) {
            force_inactive_link_bitmap = (0 as u32);
            {
                i = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_3; }
                    link_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (ml_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize)), (((90 as i32)) as u32));
                    if (!(!(link_vdev).is_null())) {
                        { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
                        continue '__kf_loop_3;
                    }
                    if (!(wlan_vdev_mlme_is_mlo_link_vdev(link_vdev))) {
                        wlan_objmgr_vdev_release_ref(link_vdev, (((90 as i32)) as u32));
                        continue '__kf_loop_3;
                    }
                    wlan_objmgr_vdev_release_ref(link_vdev, (((90 as i32)) as u32));
                    { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
                }
            }
        }
        if (((force_inactive_link_bitmap) != 0) && ((((force_link_required) as i32)) != 0)) {
            (*(force_cmd)).force_inactive_bitmap = ((force_inactive_link_bitmap) as u16);
        }
        return;
    } // label: force_inactive_num
    ml_nlink_handle_mcc_links(psoc, vdev, force_cmd);
}

// source line 2909
unsafe extern "C" fn ml_nlink_handle_legacy_sta_intf(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state, mut sta_vdev_id: u8, mut non_ml_sta_freq: u32) {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut affected_link_bitmap: u32 = (0 as u32);
    let mut force_inactive_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    let mut i: u8 = (0 as u8);
    let mut scc_link_bitmap: u32 = (0 as u32);
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (non_ml_sta_freq)) {
                scc_link_bitmap = (((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32);
            } else {
                if policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), non_ml_sta_freq) {
                    { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
                } else {
                    if (((((!(wlan_cm_same_band_sta_allowed(psoc)))) && (((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) == (((wlan_reg_is_24ghz_ch_freq(non_ml_sta_freq)) as i32)))))) && ((!(policy_mgr_are_sbs_chan(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), non_ml_sta_freq))))) {
                        { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
                    }
                }
            }
        }
    }
    if (!((((ml_link_bitmap) & ((!(force_inactive_link_bitmap))))) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected ML conc with legacy STA freq %d\0".as_ptr()) as *const u8), non_ml_sta_freq);
        return;
    }
    if (force_inactive_link_bitmap) != 0 {
        (*(force_cmd)).force_inactive_bitmap = ((force_inactive_link_bitmap) as u16);
        affected_link_bitmap = ((ml_link_bitmap) & ((!(force_inactive_link_bitmap))));
        { let __old = affected_link_bitmap; let __nv = (__old & ((!(scc_link_bitmap)))); affected_link_bitmap = __nv; __nv };
        (*(force_cmd)).force_inactive_num = ((convert_link_bitmap_to_link_ids(affected_link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as u8);
        if (((((*(force_cmd)).force_inactive_num) as i32)) > ((1 as i32))) {
            { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(force_cmd)).force_inactive_num_bitmap = ((affected_link_bitmap) as u16);
        } else {
            (*(force_cmd)).force_inactive_num = (0 as u8);
        }
    } else {
        affected_link_bitmap = ml_link_bitmap;
        { let __old = affected_link_bitmap; let __nv = (__old & ((!(scc_link_bitmap)))); affected_link_bitmap = __nv; __nv };
        (*(force_cmd)).force_inactive_num = ((convert_link_bitmap_to_link_ids(affected_link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as u8);
        if (((((*(force_cmd)).force_inactive_num) as i32)) > ((1 as i32))) {
            { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(force_cmd)).force_inactive_num_bitmap = ((affected_link_bitmap) as u16);
        } else {
            (*(force_cmd)).force_inactive_num = (0 as u8);
        }
    }
}

// source line 3032
unsafe extern "C" fn ml_nlink_handle_legacy_sap_intf(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state, mut sap_vdev_id: u8, mut sap_freq: u32) {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut affected_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    let mut i: u8 = (0 as u8);
    let mut sap_2g_only: bool = ((0 as i32)) != 0;
    let mut is_nan_present: bool = ((0 as i32)) != 0;
    let mut list_nan_disc: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    if policy_mgr_check_2ghz_only_sap_affected_link(psoc, sap_vdev_id, sap_freq, ml_num_link, (((&raw mut (ml_freq_lst))) as *mut u32)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"2G only SAP vdev %d ch freq %d is not SCC with any MLO STA link\0".as_ptr()) as *const u8), ((sap_vdev_id) as i32), sap_freq);
        sap_2g_only = ((1 as i32)) != 0;
    }
    is_nan_present = (policy_mgr_mode_specific_connection_count(psoc, (((5 as i32)) as u32), (((&raw mut (list_nan_disc))) as *mut u32))) != 0;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if (((((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) != ((((2437 as i32)) as u32)))))) && ((((is_nan_present) as i32)) != 0)) {
                { let __lp = ((&raw mut (*(force_cmd)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            }
        }
    }
    if (!(sap_2g_only)) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_2; }
            if (!(wlan_reg_is_24ghz_ch_freq((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))))) {
                { let __old = affected_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); affected_link_bitmap = __nv; __nv };
            }
        }
    }
    if (affected_link_bitmap) != 0 {
        (*(force_cmd)).force_inactive_num = ((convert_link_bitmap_to_link_ids(affected_link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as u8);
        if (((((*(force_cmd)).force_inactive_num) as i32)) > ((1 as i32))) {
            { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(force_cmd)).force_inactive_num_bitmap = ((affected_link_bitmap) as u16);
        } else {
            (*(force_cmd)).force_inactive_num = (0 as u8);
        }
    }
}

// source line 3137
unsafe extern "C" fn ml_nlink_handle_legacy_p2p_intf(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state, mut p2p_vdev_id: u8, mut p2p_freq: u32) {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut affected_link_bitmap: u32 = (0 as u32);
    let mut force_inactive_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    let mut i: u8 = (0 as u8);
    let mut scc_link_bitmap: u32 = (0 as u32);
    if (!(policy_mgr_is_vdev_high_tput_or_low_latency(psoc, p2p_vdev_id))) {
        return;
    }
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (p2p_freq)) {
                scc_link_bitmap = (((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32);
            } else {
                if policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), p2p_freq) {
                    { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
                }
            }
        }
    }
    if (!((((ml_link_bitmap) & ((!(force_inactive_link_bitmap))))) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected ML conc with legacy P2P freq %d\0".as_ptr()) as *const u8), p2p_freq);
        return;
    }
    if (force_inactive_link_bitmap) != 0 {
        (*(force_cmd)).force_inactive_bitmap = ((force_inactive_link_bitmap) as u16);
        affected_link_bitmap = ((ml_link_bitmap) & ((!(force_inactive_link_bitmap))));
        { let __old = affected_link_bitmap; let __nv = (__old & ((!(scc_link_bitmap)))); affected_link_bitmap = __nv; __nv };
        (*(force_cmd)).force_inactive_num = ((convert_link_bitmap_to_link_ids(affected_link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as u8);
        if (((((*(force_cmd)).force_inactive_num) as i32)) > ((1 as i32))) {
            { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(force_cmd)).force_inactive_num_bitmap = ((affected_link_bitmap) as u16);
        } else {
            (*(force_cmd)).force_inactive_num = (0 as u8);
        }
    } else {
        affected_link_bitmap = ml_link_bitmap;
        { let __old = affected_link_bitmap; let __nv = (__old & ((!(scc_link_bitmap)))); affected_link_bitmap = __nv; __nv };
        (*(force_cmd)).force_inactive_num = ((convert_link_bitmap_to_link_ids(affected_link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as u8);
        if (((((*(force_cmd)).force_inactive_num) as i32)) > ((1 as i32))) {
            { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(force_cmd)).force_inactive_num_bitmap = ((affected_link_bitmap) as u16);
        } else {
            (*(force_cmd)).force_inactive_num = (0 as u8);
        }
    }
}

// source line 3240
unsafe extern "C" fn ml_nlink_handle_legacy_nan_intf(mut psoc: *mut wlan_objmgr_psoc, mut force_cmd: *mut ml_link_force_state, mut vdev: *mut wlan_objmgr_vdev) {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    if (!(wlan_nan_is_disc_active(psoc))) {
        return;
    }
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if (!((policy_mgr_get_sap_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)) {
                break '__kf_loop_1;
            }
            if (((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) != ((((2437 as i32)) as u32))))) {
                { let __lp = ((&raw mut (*(force_cmd)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_2; }
            {
                j = ((((((i) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_3; }
                    if (((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0) || ((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((j) as isize)))) as i32)) != 0)) {
                        continue '__kf_loop_3;
                    }
                    if policy_mgr_2_freq_same_mac_in_dbs(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((j) as isize))) {
                        { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((j) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
        }
    }
    if (((((*(force_cmd)).force_inactive_num) as i32)) >= (((mlo_get_num_5gh_links((((&raw mut (ml_freq_lst))) as *mut u32), ml_num_link)) as i32))) {
        (*(force_cmd)).force_inactive_num = ((((((mlo_get_num_5gh_links((((&raw mut (ml_freq_lst))) as *mut u32), ml_num_link)) as i32)).wrapping_sub((1 as i32)))) as u8);
    }
}

// source line 3307
unsafe extern "C" fn ml_nlink_handle_legacy_intf_3_ports(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state, mut emlsr_conn_with_aux: bool, mut num_legacy_vdev: u8, mut vdev_lst: *mut u8, mut freq_lst: *mut u32, mut mode_lst: *mut u32) {
    let mut ml_link_hc_id: u32 = (0 as u32);
    let mut non_ml_hc_id: u32 = (0 as u32);
    let mut force_inactive_hc_id: u32 = (0 as u32);
    let mut force_inactive_num_hc_id: u32 = (0 as u32);
    let mut force_modes: force_inactive_modes = core::mem::zeroed::<force_inactive_modes>();
    let mut force_inactive_tlb: *mut [[force_inactive_modes; 10]; 17] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[force_inactive_modes; 10]; 17]);
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut force_inactive_link_bitmap: u32 = (0 as u32);
    let mut force_inactive_link_bitmap2: u32 = (0 as u32);
    let mut force_inactive_link_bitmap3: u32 = (0 as u32);
    let mut force_inactive_num_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    let mut scc_link_bitmap: u32 = (0 as u32);
    let mut vdev_inactive_links: u32 = (0 as u32);
    let mut disallow_mcc: bool = ((0 as i32)) != 0;
    let mut legacy_intf_freq1: u32 = 0 as u32;
    let mut legacy_intf_freq2: u32 = 0 as u32;
    let mut legacy_pm_mode: u32 = 0 as u32;
    let mut legacy_vdev_id: u8 = 0 as u8;
    let mut force_inact_hc_id: u32 = 0 as u32;
    let mut force_inact_hc_id2: u32 = 0 as u32;
    let mut rd_type: u32 = policy_mgr_get_rd_type(psoc);
    let mut legacy_2_intf_mcc_scc: bool = false;
    if ((((num_legacy_vdev) as i32)) < ((2 as i32))) {
        return;
    }
    legacy_intf_freq1 = (*(freq_lst).wrapping_offset(((0 as i32)) as isize));
    legacy_intf_freq2 = (*(freq_lst).wrapping_offset(((1 as i32)) as isize));
    legacy_pm_mode = (*(mode_lst).wrapping_offset(((0 as i32)) as isize));
    legacy_vdev_id = (*(vdev_lst).wrapping_offset(((0 as i32)) as isize));
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    let __kf_sw_s_1: usize = match ((legacy_pm_mode) as i128) {
        2 => 0,
        3 => 1,
        0 => 2,
        1 => 3,
        5 => 4,
        _ => 5,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            if (!(policy_mgr_is_vdev_high_tput_or_low_latency(psoc, legacy_vdev_id))) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 2 {
            disallow_mcc = ((1 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            ml_nlink_handle_legacy_nan_intf(psoc, force_cmd, vdev);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected legacy intf mode %d\0".as_ptr()) as *const u8), legacy_pm_mode);
            return;
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_2; }
            if (((((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (legacy_intf_freq1))) || ((((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (legacy_intf_freq2)))) {
                { let __old = scc_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); scc_link_bitmap = __nv; __nv };
            } else {
                if (((((policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), legacy_intf_freq1)) as i32)) != 0) || ((((policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), legacy_intf_freq2)) as i32)) != 0)) {
                    { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
                }
            }
            if policy_mgr_vdev_is_force_inactive(psoc, (*((((&raw mut (ml_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) {
                { let __old = vdev_inactive_links; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); vdev_inactive_links = __nv; __nv };
            }
        }
    }
    ml_link_hc_id = get_hc_id(psoc, ml_num_link, (((&raw mut (ml_freq_lst))) as *mut u32));
    if ((ml_link_hc_id) >= ((((17 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid ml_link_hc_id\0".as_ptr()) as *const u8));
        return;
    }
    legacy_2_intf_mcc_scc = policy_mgr_2_freq_always_on_same_mac(psoc, legacy_intf_freq1, legacy_intf_freq2);
    if legacy_2_intf_mcc_scc {
        if emlsr_conn_with_aux {
            non_ml_hc_id = get_hc_id(psoc, (((1 as i32)) as u8), freq_lst);
            if ((non_ml_hc_id) >= ((((4 as i32)) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"invalid non_ml_hc_id %d\0".as_ptr()) as *const u8), non_ml_hc_id);
                return;
            }
            force_inactive_tlb = get_force_inactive_table(psoc, (0 as u32));
            if (!(!(force_inactive_tlb).is_null())) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"unable to get force inactive tbl\0".as_ptr()) as *const u8));
                return;
            }
            force_modes = (*(((((((force_inactive_tlb) as *mut [force_inactive_modes; 10])).wrapping_offset((ml_link_hc_id) as isize))) as *const force_inactive_modes)).wrapping_offset((non_ml_hc_id) as isize));
            force_inactive_hc_id = (force_modes).force_inactive_hc_id;
            force_inactive_num_hc_id = (force_modes).force_inactive_num_hc_id;
            force_inactive_link_bitmap = (0 as u32);
            hc_id_2_link_bitmap(psoc, ml_num_link, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_linkid_lst))) as *mut u8), force_inactive_hc_id, (((&raw mut (force_inactive_link_bitmap))) as *mut u32));
            hc_id_2_link_bitmap(psoc, ml_num_link, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_linkid_lst))) as *mut u8), force_inactive_num_hc_id, (((&raw mut (force_inactive_num_bitmap))) as *mut u32));
            __qdf_trace_noop((((143 as i32)) as u32), ((b"ml %s legacy %s mode %s %s inact %s inact num %s rd %d\0".as_ptr()) as *const u8), hc_id_to_string(ml_link_hc_id), hc_id_to_string(non_ml_hc_id), device_mode_to_string((*(mode_lst).wrapping_offset(((0 as i32)) as isize))), device_mode_to_string((*(mode_lst).wrapping_offset(((1 as i32)) as isize))), hc_id_to_string(force_inactive_hc_id), hc_id_to_string(force_inactive_num_hc_id), policy_mgr_get_rd_type(psoc));
        } else {
            { let __old = force_inactive_link_bitmap; let __nv = (__old | (scc_link_bitmap)); force_inactive_link_bitmap = __nv; __nv };
            force_inactive_num_bitmap = ((ml_link_bitmap) & ((!(force_inactive_link_bitmap))));
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"scc link 0x%x force inact 0x%x force inact num 0x%x\0".as_ptr()) as *const u8), scc_link_bitmap, force_inactive_link_bitmap, force_inactive_num_bitmap);
        if (force_inactive_link_bitmap) != 0 {
            if ((legacy_intf_freq1) != (legacy_intf_freq2)) {
                { let __old = force_inactive_link_bitmap; let __nv = (__old | (scc_link_bitmap)); force_inactive_link_bitmap = __nv; __nv };
            } else {
                if (((scc_link_bitmap) != 0) && ((!(ml_nlink_allow_conc(psoc, vdev, ((scc_link_bitmap) as u16), ((((force_inactive_link_bitmap) & ((!(scc_link_bitmap))))) as u16)))))) {
                    { let __old = force_inactive_link_bitmap; let __nv = (__old | (scc_link_bitmap)); force_inactive_link_bitmap = __nv; __nv };
                } else {
                    { let __old = force_inactive_link_bitmap; let __nv = (__old & ((!(scc_link_bitmap)))); force_inactive_link_bitmap = __nv; __nv };
                }
            }
            if (((ml_link_bitmap) & ((!(force_inactive_link_bitmap))))) != 0 {
                { let __lp = ((&raw mut (*(force_cmd)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | (((force_inactive_link_bitmap) as u16))); *__lp = __nv; __nv };
            } else {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected no left links: avail 0x%x inact 0x%x\0".as_ptr()) as *const u8), ml_link_bitmap, force_inactive_link_bitmap);
            }
        }
        if (force_inactive_num_bitmap) != 0 {
            (*(force_cmd)).force_inactive_num = ((convert_link_bitmap_to_link_ids(force_inactive_num_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as u8);
            if (((((*(force_cmd)).force_inactive_num) as i32)) > ((1 as i32))) {
                { let __lp = ((&raw mut (*(force_cmd)).force_inactive_num)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                (*(force_cmd)).force_inactive_num_bitmap = ((force_inactive_num_bitmap) as u16);
            } else {
                (*(force_cmd)).force_inactive_num = (0 as u8);
            }
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"avail 0x%x disallow_mcc %d final 0x%x inact num 0x%x\0".as_ptr()) as *const u8), ml_link_bitmap, ((disallow_mcc) as i32), (((*(force_cmd)).force_inactive_bitmap) as i32), (((*(force_cmd)).force_inactive_num_bitmap) as i32));
        return;
    }
    force_inactive_link_bitmap = (0 as u32);
    if emlsr_conn_with_aux {
        ml_nlink_handle_mcc_links(psoc, vdev, force_cmd);
    }
    non_ml_hc_id = get_hc_id(psoc, num_legacy_vdev, freq_lst);
    if ((non_ml_hc_id) >= ((((10 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected non_ml_hc_id %d\0".as_ptr()) as *const u8), non_ml_hc_id);
        return;
    }
    force_inact_hc_id = (0 as u32);
    force_inact_hc_id2 = (0 as u32);
    if ((((((rd_type) == ((((2 as i32)) as u32)))) || (((rd_type) == ((((3 as i32)) as u32)))))) || (((rd_type) == ((((4 as i32)) as u32))))) {
        if (((((*(mode_lst).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32)))) && ((((*(mode_lst).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))))) {
            if ((non_ml_hc_id) == ((((4 as i32)) as u32))) {
                force_inact_hc_id2 = (((1 as i32)) as u32);
            } else {
                if ((non_ml_hc_id) == ((((7 as i32)) as u32))) {
                    force_inact_hc_id2 = (((3 as i32)) as u32);
                } else {
                    if ((non_ml_hc_id) == ((((8 as i32)) as u32))) {
                        if ((ml_link_hc_id) == ((((7 as i32)) as u32))) {
                            __qdf_trace_noop((((143 as i32)) as u32), ((b"Skip nlink force for STA(2G+5GL)+SAP(2G+5GH)\0".as_ptr()) as *const u8));
                        } else {
                            force_inact_hc_id2 = (((2 as i32)) as u32);
                        }
                    } else {
                        __qdf_trace_noop((((143 as i32)) as u32), ((b"SAP+SAP, unexpected non_ml_hc_id %d\0".as_ptr()) as *const u8), non_ml_hc_id);
                    }
                }
            }
        } else {
            if disallow_mcc {
                force_inact_hc_id = get_hc_id(psoc, (((1 as i32)) as u8), freq_lst);
                if ((force_inact_hc_id) >= ((((10 as i32)) as u32))) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"disallow_mcc %d invalid force_inact_hc_id %d\0".as_ptr()) as *const u8), ((disallow_mcc) as i32), force_inact_hc_id);
                    return;
                }
                if ((non_ml_hc_id) == ((((4 as i32)) as u32))) {
                    force_inact_hc_id2 = (((1 as i32)) as u32);
                } else {
                    if ((non_ml_hc_id) == ((((7 as i32)) as u32))) {
                        force_inact_hc_id2 = (((3 as i32)) as u32);
                    } else {
                        if ((non_ml_hc_id) == ((((8 as i32)) as u32))) {
                            force_inact_hc_id2 = (((2 as i32)) as u32);
                        } else {
                            __qdf_trace_noop((((143 as i32)) as u32), ((b"disallow_mcc %d unexpected non_ml_hc_id %d\0".as_ptr()) as *const u8), ((disallow_mcc) as i32), non_ml_hc_id);
                        }
                    }
                }
            } else {
                if (((((*(mode_lst).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32)))) || ((((*(mode_lst).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))))) {
                    if ((non_ml_hc_id) == ((((4 as i32)) as u32))) {
                        force_inact_hc_id2 = (((1 as i32)) as u32);
                    } else {
                        if ((non_ml_hc_id) == ((((7 as i32)) as u32))) {
                            force_inact_hc_id2 = (((3 as i32)) as u32);
                        } else {
                            if ((non_ml_hc_id) == ((((8 as i32)) as u32))) {
                                force_inact_hc_id2 = (((2 as i32)) as u32);
                            } else {
                                __qdf_trace_noop((((143 as i32)) as u32), ((b"one SAP unexpected non_ml_hc_id %d\0".as_ptr()) as *const u8), non_ml_hc_id);
                            }
                        }
                    }
                } else {
                }
            }
        }
    } else {
        if (((((*(mode_lst).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32)))) && ((((*(mode_lst).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))))) {
            if ((non_ml_hc_id) == ((((7 as i32)) as u32))) {
                force_inact_hc_id2 = (0 as u32);
            } else {
                if ((non_ml_hc_id) == ((((8 as i32)) as u32))) {
                    force_inact_hc_id2 = (0 as u32);
                } else {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"SAP+SAP, unexpected non_ml_hc_id %d\0".as_ptr()) as *const u8), non_ml_hc_id);
                }
            }
        } else {
            if disallow_mcc {
                force_inact_hc_id = get_hc_id(psoc, (((1 as i32)) as u8), freq_lst);
                if ((force_inact_hc_id) >= ((((10 as i32)) as u32))) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"disallow_mcc %d invalid force_inact_hc_id %d\0".as_ptr()) as *const u8), ((disallow_mcc) as i32), force_inact_hc_id);
                    return;
                }
                if ((non_ml_hc_id) == ((((7 as i32)) as u32))) {
                    force_inact_hc_id2 = (0 as u32);
                } else {
                    if ((non_ml_hc_id) == ((((8 as i32)) as u32))) {
                        force_inact_hc_id2 = (0 as u32);
                    } else {
                        __qdf_trace_noop((((143 as i32)) as u32), ((b"disallow_mcc %d unexpected non_ml_hc_id %d\0".as_ptr()) as *const u8), ((disallow_mcc) as i32), non_ml_hc_id);
                    }
                }
            } else {
                if (((((*(mode_lst).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32)))) || ((((*(mode_lst).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))))) {
                    if ((non_ml_hc_id) == ((((7 as i32)) as u32))) {
                        force_inact_hc_id2 = (0 as u32);
                    } else {
                        if ((non_ml_hc_id) == ((((8 as i32)) as u32))) {
                            force_inact_hc_id2 = (0 as u32);
                        } else {
                            __qdf_trace_noop((((143 as i32)) as u32), ((b"one SAP unexpected non_ml_hc_id %d\0".as_ptr()) as *const u8), non_ml_hc_id);
                        }
                    }
                } else {
                }
            }
        }
    }
    hc_id_2_link_bitmap(psoc, ml_num_link, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_linkid_lst))) as *mut u8), force_inact_hc_id, (((&raw mut (force_inactive_link_bitmap))) as *mut u32));
    hc_id_2_link_bitmap(psoc, ml_num_link, (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_linkid_lst))) as *mut u8), force_inact_hc_id2, (((&raw mut (force_inactive_link_bitmap2))) as *mut u32));
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_legacy_vdev) as i32)))) { break '__kf_loop_3; }
            if (((((*(mode_lst).wrapping_offset((i) as isize))) != ((((1 as i32)) as u32)))) || ((!(wlan_reg_is_5ghz_ch_freq((*(freq_lst).wrapping_offset((i) as isize))))))) {
                continue '__kf_loop_3;
            }
            {
                j = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_4; }
                    if (((((wlan_reg_is_6ghz_chan_freq((((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((j) as isize))) as u16))) as i32)) != 0) && ((((policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((j) as isize)), (*(freq_lst).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                        { let __old = force_inactive_link_bitmap3; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((j) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap3 = __nv; __nv };
                        break '__kf_loop_4;
                    }
                }
            }
            if (force_inactive_link_bitmap3) != 0 {
                break '__kf_loop_3;
            }
        }
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"ml %s legacy %s mode %s %s inact %s inact2 %s rd %d\0".as_ptr()) as *const u8), hc_id_to_string(ml_link_hc_id), hc_id_to_string(non_ml_hc_id), device_mode_to_string((*(mode_lst).wrapping_offset(((0 as i32)) as isize))), device_mode_to_string((*(mode_lst).wrapping_offset(((1 as i32)) as isize))), hc_id_to_string(force_inact_hc_id), hc_id_to_string(force_inact_hc_id2), policy_mgr_get_rd_type(psoc));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"scc link 0x%x force inact 0x%x inact2 0x%x inact3 0x%x\0".as_ptr()) as *const u8), scc_link_bitmap, force_inactive_link_bitmap, force_inactive_link_bitmap2, force_inactive_link_bitmap3);
    { let __old = force_inactive_link_bitmap; let __nv = (__old & ((!(scc_link_bitmap)))); force_inactive_link_bitmap = __nv; __nv };
    { let __old = force_inactive_link_bitmap2; let __nv = (__old & ((!(scc_link_bitmap)))); force_inactive_link_bitmap2 = __nv; __nv };
    { let __old = force_inactive_link_bitmap3; let __nv = (__old & ((!(scc_link_bitmap)))); force_inactive_link_bitmap3 = __nv; __nv };
    if (((ml_link_bitmap) & ((!(force_inactive_link_bitmap))))) != 0 {
        { let __lp = ((&raw mut (*(force_cmd)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | (((force_inactive_link_bitmap) as u16))); *__lp = __nv; __nv };
    }
    if (((((ml_link_bitmap) & ((((!((((*(force_cmd)).force_inactive_bitmap) as i32)))) as u32)))) & ((!(force_inactive_link_bitmap2))))) != 0 {
        { let __lp = ((&raw mut (*(force_cmd)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | (((force_inactive_link_bitmap2) as u16))); *__lp = __nv; __nv };
    }
    if (((((ml_link_bitmap) & ((((!((((*(force_cmd)).force_inactive_bitmap) as i32)))) as u32)))) & ((!(force_inactive_link_bitmap3))))) != 0 {
        { let __lp = ((&raw mut (*(force_cmd)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | (((force_inactive_link_bitmap3) as u16))); *__lp = __nv; __nv };
    }
    if (((((vdev_inactive_links) != 0) && ((!(((((((*(force_cmd)).force_inactive_bitmap) as u32)) & (vdev_inactive_links))) != 0))))) && ((!(ml_nlink_allow_conc(psoc, vdev, ((vdev_inactive_links) as u16), (*(force_cmd)).force_inactive_bitmap))))) {
        { let __lp = ((&raw mut (*(force_cmd)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | (((vdev_inactive_links) as u16))); *__lp = __nv; __nv };
        { let __old = force_inactive_link_bitmap; let __nv = (__old | (vdev_inactive_links)); force_inactive_link_bitmap = __nv; __nv };
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"avail 0x%x disallow_mcc %d inact vdev link 0x%x final 0x%x inact num 0x%x\0".as_ptr()) as *const u8), ml_link_bitmap, ((disallow_mcc) as i32), vdev_inactive_links, (((*(force_cmd)).force_inactive_bitmap) as i32), (((*(force_cmd)).force_inactive_num_bitmap) as i32));
}

// source line 3786
unsafe extern "C" fn ml_nlink_handle_standby_link_3_ports(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state, mut num_legacy_vdev: u8, mut vdev_lst: *mut u8, mut freq_lst: *mut u32, mut mode_lst: *mut u32) {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut force_inactive_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    if ((((num_legacy_vdev) as i32)) < ((2 as i32))) {
        return;
    }
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    if policy_mgr_2_freq_always_on_same_mac(psoc, (*(freq_lst).wrapping_offset(((0 as i32)) as isize)), (*(freq_lst).wrapping_offset(((1 as i32)) as isize))) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (ml_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((255 as i32))) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((num_legacy_vdev) as i32)))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == ((*(freq_lst).wrapping_offset((j) as isize)))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((j) as i32)) == (((num_legacy_vdev) as i32))) {
                { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
            }
        }
    }
    if (((((ml_link_bitmap) & ((((!((((*(force_cmd)).force_inactive_bitmap) as i32)))) as u32)))) & ((!(force_inactive_link_bitmap))))) != 0 {
        { let __lp = ((&raw mut (*(force_cmd)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | (((force_inactive_link_bitmap) as u16))); *__lp = __nv; __nv };
    }
}

// source line 3850
unsafe extern "C" fn ml_nlink_handle_legacy_intf_emlsr(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state) {
    let mut vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut mode_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut num_legacy_vdev: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    num_legacy_vdev = policy_mgr_get_legacy_conn_info(psoc, (((&raw mut (vdev_lst))) as *mut u8), (((&raw mut (freq_lst))) as *mut u32), (((&raw mut (mode_lst))) as *mut u32), (((4 as u64)) as u8));
    if wlan_nan_is_disc_active(psoc) {
        if ((((((num_legacy_vdev) as i32)) < ((2 as i32)))) && ((wlan_nan_get_5ghz_social_ch_freq(pdev)) != 0)) {
            (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset((num_legacy_vdev) as isize)) = wlan_nan_get_5ghz_social_ch_freq(pdev);
            (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(({ let __old = num_legacy_vdev; let __nv = (__old).wrapping_add(1); num_legacy_vdev = __nv; __old }) as isize)) = (((5 as i32)) as u32);
        }
        if ((((((num_legacy_vdev) as i32)) < ((2 as i32)))) && ((wlan_nan_get_24ghz_social_ch_freq(pdev)) != 0)) {
            (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset((num_legacy_vdev) as isize)) = wlan_nan_get_24ghz_social_ch_freq(pdev);
            (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(({ let __old = num_legacy_vdev; let __nv = (__old).wrapping_add(1); num_legacy_vdev = __nv; __old }) as isize)) = (((5 as i32)) as u32);
        }
    }
    if (!((num_legacy_vdev) != 0)) {
        return;
    }
    if ((((num_legacy_vdev) as i32)) == ((1 as i32))) {
        match (((*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
            2 | 3 | 0 | 1 => '__kf_sw_1: {
                if policy_mgr_is_hw_dbs_capable(psoc) {
                    ml_nlink_handle_comm_intf_emlsr(psoc, vdev, force_cmd, (*((((&raw mut (vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                } else {
                    ml_nlink_handle_comm_intf_non_dbs(psoc, vdev, force_cmd, (*((((&raw mut (vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected legacy intf mode %d\0".as_ptr()) as *const u8), (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                return;
            },
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x\0".as_ptr()) as *const u8), (((*(force_cmd)).force_inactive_bitmap) as i32), (((*(force_cmd)).force_active_bitmap) as i32), (((*(force_cmd)).force_inactive_num) as i32), (((*(force_cmd)).force_inactive_num_bitmap) as i32), (((*(force_cmd)).force_active_num) as i32), (((*(force_cmd)).force_active_num_bitmap) as i32), (((*(force_cmd)).curr_dynamic_inactive_bitmap) as i32));
        return;
    }
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return;
    }
    match (((*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
        2 | 3 | 0 | 1 | 5 => '__kf_sw_2: {
            ml_nlink_handle_legacy_intf_3_ports(psoc, vdev, force_cmd, ((1 as i32)) != 0, num_legacy_vdev, (((&raw mut (vdev_lst))) as *mut u8), (((&raw mut (freq_lst))) as *mut u32), (((&raw mut (mode_lst))) as *mut u32));
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected legacy intf mode %d\0".as_ptr()) as *const u8), (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            return;
        },
    }
    ml_nlink_handle_standby_link_3_ports(psoc, vdev, force_cmd, num_legacy_vdev, (((&raw mut (vdev_lst))) as *mut u8), (((&raw mut (freq_lst))) as *mut u32), (((&raw mut (mode_lst))) as *mut u32));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x\0".as_ptr()) as *const u8), (((*(force_cmd)).force_inactive_bitmap) as i32), (((*(force_cmd)).force_active_bitmap) as i32), (((*(force_cmd)).force_inactive_num) as i32), (((*(force_cmd)).force_inactive_num_bitmap) as i32), (((*(force_cmd)).force_active_num) as i32), (((*(force_cmd)).force_active_num_bitmap) as i32), (((*(force_cmd)).curr_dynamic_inactive_bitmap) as i32));
}

// source line 3954
unsafe extern "C" fn mlo_is_valid_nan_p2p_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut mode_lst: *mut u32, mut vdev_lst: *mut u8, mut num_legacy_vdev: u8) -> bool {
    let mut i: u8 = 0 as u8;
    if (((!(wlan_nan_is_sta_p2p_ndp_supported(psoc)))) || ((!(wlan_nan_is_disc_active(psoc))))) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_legacy_vdev) as i32)))) { break '__kf_loop_1; }
            if (((((((*(mode_lst).wrapping_offset((i) as isize))) == ((((3 as i32)) as u32)))) || ((((*(mode_lst).wrapping_offset((i) as isize))) == ((((2 as i32)) as u32)))))) && ((!(policy_mgr_is_vdev_high_tput_or_low_latency(psoc, (*(vdev_lst).wrapping_offset((i) as isize))))))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3984
unsafe extern "C" fn ml_nlink_handle_legacy_intf(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state) {
    let mut vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut mode_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut num_legacy_vdev: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    num_legacy_vdev = policy_mgr_get_legacy_conn_info(psoc, (((&raw mut (vdev_lst))) as *mut u8), (((&raw mut (freq_lst))) as *mut u32), (((&raw mut (mode_lst))) as *mut u32), (((4 as u64)) as u8));
    if mlo_is_valid_nan_p2p_concurrency(psoc, (((&raw mut (mode_lst))) as *mut u32), (((&raw mut (vdev_lst))) as *mut u8), num_legacy_vdev) {
        return;
    }
    if wlan_nan_is_disc_active(psoc) {
        if ((((((num_legacy_vdev) as i32)) < ((2 as i32)))) && ((wlan_nan_get_5ghz_social_ch_freq(pdev)) != 0)) {
            (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset((num_legacy_vdev) as isize)) = wlan_nan_get_5ghz_social_ch_freq(pdev);
            (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(({ let __old = num_legacy_vdev; let __nv = (__old).wrapping_add(1); num_legacy_vdev = __nv; __old }) as isize)) = (((5 as i32)) as u32);
        }
        if ((((((num_legacy_vdev) as i32)) < ((2 as i32)))) && ((wlan_nan_get_24ghz_social_ch_freq(pdev)) != 0)) {
            (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset((num_legacy_vdev) as isize)) = wlan_nan_get_24ghz_social_ch_freq(pdev);
            (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(({ let __old = num_legacy_vdev; let __nv = (__old).wrapping_add(1); num_legacy_vdev = __nv; __old }) as isize)) = (((5 as i32)) as u32);
        }
    }
    if (!((num_legacy_vdev) != 0)) {
        return;
    }
    if ((((num_legacy_vdev) as i32)) == ((1 as i32))) {
        match (((*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
            0 => '__kf_sw_1: {
                ml_nlink_handle_legacy_sta_intf(psoc, vdev, force_cmd, (*((((&raw mut (vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ml_nlink_handle_legacy_sap_intf(psoc, vdev, force_cmd, (*((((&raw mut (vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                break '__kf_sw_1;
            },
            2 | 3 => '__kf_sw_1: {
                ml_nlink_handle_legacy_p2p_intf(psoc, vdev, force_cmd, (*((((&raw mut (vdev_lst))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected legacy intf mode %d\0".as_ptr()) as *const u8), (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                return;
            },
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x\0".as_ptr()) as *const u8), (((*(force_cmd)).force_inactive_bitmap) as i32), (((*(force_cmd)).force_active_bitmap) as i32), (((*(force_cmd)).force_inactive_num) as i32), (((*(force_cmd)).force_inactive_num_bitmap) as i32), (((*(force_cmd)).force_active_num) as i32), (((*(force_cmd)).force_active_num_bitmap) as i32), (((*(force_cmd)).curr_dynamic_inactive_bitmap) as i32));
        return;
    }
    match (((*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
        2 | 3 | 0 | 1 | 5 => '__kf_sw_2: {
            ml_nlink_handle_legacy_intf_3_ports(psoc, vdev, force_cmd, ((0 as i32)) != 0, num_legacy_vdev, (((&raw mut (vdev_lst))) as *mut u8), (((&raw mut (freq_lst))) as *mut u32), (((&raw mut (mode_lst))) as *mut u32));
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected legacy intf mode %d\0".as_ptr()) as *const u8), (*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
            return;
        },
    }
    ml_nlink_handle_standby_link_3_ports(psoc, vdev, force_cmd, num_legacy_vdev, (((&raw mut (vdev_lst))) as *mut u8), (((&raw mut (freq_lst))) as *mut u32), (((&raw mut (mode_lst))) as *mut u32));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x\0".as_ptr()) as *const u8), (((*(force_cmd)).force_inactive_bitmap) as i32), (((*(force_cmd)).force_active_bitmap) as i32), (((*(force_cmd)).force_inactive_num) as i32), (((*(force_cmd)).force_inactive_num_bitmap) as i32), (((*(force_cmd)).force_active_num) as i32), (((*(force_cmd)).force_active_num_bitmap) as i32), (((*(force_cmd)).curr_dynamic_inactive_bitmap) as i32));
}

// source line 4130
unsafe extern "C" fn ml_nlink_handle_dynamic_inactive(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut curr: *mut ml_link_force_state, mut new: *mut ml_link_force_state) {
    let mut vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut mode_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut num: u8 = 0 as u8;
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = 0 as u32;
    let mut force_inactive_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    if (((((!(((*(curr)).force_inactive_num) != 0))) || ((!(((*(curr)).force_inactive_num_bitmap) != 0))))) || ((!(((*(curr)).curr_dynamic_inactive_bitmap) != 0)))) {
        return;
    }
    if (((((((*(curr)).force_inactive_num) as i32)) != ((((*(new)).force_inactive_num) as i32)))) || ((((((*(curr)).force_inactive_num_bitmap) as i32)) != ((((*(new)).force_inactive_num_bitmap) as i32))))) {
        return;
    }
    if (((((((*(new)).force_inactive_bitmap) as i32)) & ((((*(curr)).curr_dynamic_inactive_bitmap) as i32)))) == ((((*(curr)).curr_dynamic_inactive_bitmap) as i32))) {
        return;
    }
    num = policy_mgr_get_legacy_conn_info(psoc, (((&raw mut (vdev_lst))) as *mut u8), (((&raw mut (freq_lst))) as *mut u32), (((&raw mut (mode_lst))) as *mut u32), (((4 as u64)) as u8));
    if (!((num) != 0)) {
        return;
    }
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((ml_num_link) as u32)))) { break '__kf_loop_1; }
            if (!(((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) & ((((*(curr)).curr_dynamic_inactive_bitmap) as i32)))) != 0)) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((num) as u32)))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (mode_lst))) as *mut u32)).wrapping_offset((j) as isize))) != ((((1 as i32)) as u32))) {
                        continue '__kf_loop_2;
                    }
                    if policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) {
                        { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
                        __qdf_trace_noop((((143 as i32)) as u32), ((b"force dynamic inactive link id %d freq %d for sap freq %d\0".as_ptr()) as *const u8), (((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32), (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset((j) as isize)));
                    } else {
                        if ((((((num) as i32)) > ((1 as i32)))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                            { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
                            __qdf_trace_noop((((143 as i32)) as u32), ((b"force dynamic inactive link id %d freq %d for sap freq %d\0".as_ptr()) as *const u8), (((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32), (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (freq_lst))) as *mut u32)).wrapping_offset((j) as isize)));
                        }
                    }
                }
            }
        }
    }
    if (force_inactive_link_bitmap) != 0 {
        { let __lp = ((&raw mut (*(new)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | (((force_inactive_link_bitmap) as u16))); *__lp = __nv; __nv };
        __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x\0".as_ptr()) as *const u8), (((*(new)).force_inactive_bitmap) as i32), (((*(new)).force_active_bitmap) as i32), (((*(new)).force_inactive_num) as i32), (((*(new)).force_inactive_num_bitmap) as i32), (((*(new)).force_active_num) as i32), (((*(new)).force_active_num_bitmap) as i32), (((*(new)).curr_dynamic_inactive_bitmap) as i32));
    }
}

// source line 4212
unsafe extern "C" fn ml_nlink_check_allow_link_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut curr: *mut ml_link_force_state, mut new: *mut set_link_req) -> bool {
    let mut no_force_links: u16 = 0 as u16;
    if (((((((((!(((*(new)).force_inactive_bitmap) != 0))) && ((!(((*(new)).force_inactive_num) != 0))))) && ((!(((*(new)).force_active_bitmap) != 0))))) && ((!(((*(new)).force_active_num) != 0))))) && (((((((((((*(curr)).force_inactive_bitmap) as i32)) != 0) || (((((*(curr)).force_inactive_num) as i32)) != 0))) || (((((*(curr)).force_active_bitmap) as i32)) != 0))) || (((((*(curr)).force_active_num) as i32)) != 0)))) {
        no_force_links = (*(curr)).force_inactive_bitmap;
        if (!(ml_nlink_allow_conc(psoc, vdev, no_force_links, (0 as u16)))) {
            return ((0 as i32)) != 0;
        }
    }
    if (((((*(new)).force_inactive_bitmap) as i32)) != ((((*(curr)).force_inactive_bitmap) as i32))) {
        no_force_links = (((((((*(curr)).force_inactive_bitmap) as i32)) & ((((*(new)).force_inactive_bitmap) as i32)))) as u16);
        { let __old = no_force_links; let __nv = (__old ^ ((((((*(curr)).force_inactive_bitmap) as i32)) as u16))); no_force_links = __nv; __nv };
        if (!(ml_nlink_allow_conc(psoc, vdev, no_force_links, (*(new)).force_inactive_bitmap))) {
            return ((0 as i32)) != 0;
        }
    }
    if (((((*(new)).force_active_bitmap) as i32)) != ((((*(curr)).force_active_bitmap) as i32))) {
        if (!(ml_nlink_allow_conc(psoc, vdev, (*(new)).force_active_bitmap, (*(new)).force_inactive_bitmap))) {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 4261
unsafe extern "C" fn ml_nlink_validate_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut combined: *mut set_link_req, mut source: u32, mut request: *mut set_link_req, mut combined_new: *mut set_link_req) -> bool {
    let mut available_links: u32 = 0 as u32;
    let mut link_bitmap: u32 = 0 as u32;
    let mut link_num: u32 = 0 as u32;
    let mut tmp: set_link_req = core::mem::zeroed::<set_link_req>();
    let mut curr: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    if (((((((((((!(((*(request)).force_active_bitmap) != 0))) && ((!(((*(request)).force_inactive_bitmap) != 0))))) && ((!(((*(request)).force_active_num) != 0))))) && ((!(((*(request)).force_active_num_bitmap) != 0))))) && ((!(((*(request)).force_inactive_num) != 0))))) && ((!(((*(request)).force_inactive_num_bitmap) != 0)))) {
        qdf_mem_copy(((combined_new) as *mut core::ffi::c_void), ((combined) as *const core::ffi::c_void), (((20u64)) as u32));
        return ((1 as i32)) != 0;
    }
    available_links = ml_nlink_get_available_link_bitmap(psoc, vdev);
    if ((((((*(request)).force_active_bitmap) as i32)) & ((((*(request)).force_inactive_bitmap) as i32)))) != 0 {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: force_active_bitmap 0x%x inact 0x%x conflict\0".as_ptr()) as *const u8), source, (((*(request)).force_active_bitmap) as i32), (((*(request)).force_inactive_bitmap) as i32));
        return ((0 as i32)) != 0;
    }
    if ((((((*(request)).force_active_bitmap) as i32)) != 0) && (((((((((((*(request)).force_active_num) as i32)) != 0) || (((((*(request)).force_active_num_bitmap) as i32)) != 0))) || (((((*(request)).force_inactive_num) as i32)) != 0))) || (((((*(request)).force_inactive_num_bitmap) as i32)) != 0)))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: force_active_bitmap 0x%x conflict with force num\0".as_ptr()) as *const u8), source, (((*(request)).force_active_bitmap) as i32));
        return ((0 as i32)) != 0;
    }
    if ((((((*(request)).force_inactive_bitmap) as i32)) != 0) && (((((((((((*(request)).force_active_num) as i32)) != 0) || (((((*(request)).force_active_num_bitmap) as i32)) != 0))) || (((((*(request)).force_inactive_num) as i32)) != 0))) || (((((*(request)).force_inactive_num_bitmap) as i32)) != 0)))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: force_inactive_bitmap 0x%x conflict with force num\0".as_ptr()) as *const u8), source, (((*(request)).force_inactive_bitmap) as i32));
        return ((0 as i32)) != 0;
    }
    if ((((((((*(request)).force_active_num) as i32)) != 0) && ((!(((*(request)).force_active_num_bitmap) != 0))))) || ((((!(((*(request)).force_active_num) != 0))) && (((((*(request)).force_active_num_bitmap) as i32)) != 0)))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: force act num bitmap 0\0".as_ptr()) as *const u8), source);
        return ((0 as i32)) != 0;
    }
    if ((((((((*(request)).force_inactive_num) as i32)) != 0) && ((!(((*(request)).force_inactive_num_bitmap) != 0))))) || ((((!(((*(request)).force_inactive_num) != 0))) && (((((*(request)).force_inactive_num_bitmap) as i32)) != 0)))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: force inact num bitmap 0\0".as_ptr()) as *const u8), source);
        return ((0 as i32)) != 0;
    }
    if ((((((*(request)).force_inactive_num) as i32)) != 0) && (((((*(request)).force_active_num) as i32)) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: force inact num %d mix with act num %d in req\0".as_ptr()) as *const u8), source, (((*(request)).force_inactive_num) as i32), (((*(request)).force_active_num) as i32));
        return ((0 as i32)) != 0;
    }
    if ((*(request)).force_active_bitmap) != 0 {
        if ((((((*(request)).force_active_bitmap) as i32)) & ((((*(combined)).force_inactive_bitmap) as i32)))) != 0 {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: act bitmap 0x%x conflict with high priority inact bitmap 0x%x\0".as_ptr()) as *const u8), source, (((*(request)).force_active_bitmap) as i32), (((*(combined)).force_inactive_bitmap) as i32));
            return ((0 as i32)) != 0;
        }
        link_bitmap = (((((!((((*(request)).force_active_bitmap) as i32)))) & ((((*(combined)).force_inactive_num_bitmap) as i32)))) as u32);
        if ((*(combined)).force_inactive_num_bitmap) != 0 {
            if (!((link_bitmap) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: act bitmap 0x%x conflict with high priority forc inact num\0".as_ptr()) as *const u8), source, (((*(request)).force_active_bitmap) as i32));
                return ((0 as i32)) != 0;
            }
            link_num = convert_link_bitmap_to_link_ids(link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if ((link_num) < ((((*(combined)).force_inactive_num) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: act bitmap 0x%x, can't force inact num for high priority\0".as_ptr()) as *const u8), source, (((*(request)).force_active_bitmap) as i32));
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((*(request)).force_inactive_bitmap) != 0 {
        if ((((((*(request)).force_inactive_bitmap) as i32)) & ((((*(combined)).force_active_bitmap) as i32)))) != 0 {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: inact bitmap 0x%x conflict with high priority act bitmap 0x%x\0".as_ptr()) as *const u8), source, (((*(request)).force_inactive_bitmap) as i32), (((*(combined)).force_active_bitmap) as i32));
            return ((0 as i32)) != 0;
        }
        if (!((((available_links) & ((((!((((((*(request)).force_inactive_bitmap) as i32)) | ((((*(combined)).force_inactive_bitmap) as i32)))))) as u32)))) != 0)) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: no available link after force inact bitmap 0x%x\0".as_ptr()) as *const u8), source, (((*(request)).force_inactive_bitmap) as i32));
            return ((0 as i32)) != 0;
        }
        link_bitmap = (((((!((((*(request)).force_inactive_bitmap) as i32)))) & ((((*(combined)).force_active_num_bitmap) as i32)))) as u32);
        if ((*(combined)).force_active_num_bitmap) != 0 {
            if (!((link_bitmap) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: can't force act number bitmap 0x%x for high priority\0".as_ptr()) as *const u8), source, (((*(combined)).force_active_num_bitmap) as i32));
                return ((0 as i32)) != 0;
            }
            link_num = convert_link_bitmap_to_link_ids(link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if ((link_num) < ((((*(combined)).force_active_num) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: no available link to force act num\0".as_ptr()) as *const u8), source);
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((*(request)).force_active_num_bitmap) != 0 {
        if (!(((*(request)).force_active_num) != 0)) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: req force act num 0\0".as_ptr()) as *const u8), source);
            return ((0 as i32)) != 0;
        }
        link_bitmap = (((((((*(request)).force_active_num_bitmap) as i32)) & ((!((((*(combined)).force_inactive_bitmap) as i32)))))) as u32);
        if ((*(combined)).force_inactive_bitmap) != 0 {
            if (!((link_bitmap) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: no available link to force act num bitmap 0x%x\0".as_ptr()) as *const u8), source, (((*(request)).force_active_num_bitmap) as i32));
                return ((0 as i32)) != 0;
            }
            link_num = convert_link_bitmap_to_link_ids(link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if ((link_num) < ((((*(request)).force_active_num) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: no available link to force act num %d\0".as_ptr()) as *const u8), source, (((*(request)).force_active_num) as i32));
                return ((0 as i32)) != 0;
            }
        }
        if (((((*(request)).force_active_num) as i32)) > ((2 as i32))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: force_active_num %d > 2\0".as_ptr()) as *const u8), source, (((*(request)).force_active_num) as i32));
            return ((0 as i32)) != 0;
        }
        if (((((((*(request)).force_active_num) as i32)) > ((1 as i32)))) && (((((*(combined)).force_inactive_num) as i32)) != 0)) {
            link_bitmap = (((((!((((*(request)).force_active_num_bitmap) as i32)))) & ((((*(combined)).force_inactive_num_bitmap) as i32)))) as u32);
            if (!((link_bitmap) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: force act num %d conflict with inact num %d\0".as_ptr()) as *const u8), source, (((*(request)).force_active_num) as i32), (((*(combined)).force_inactive_num) as i32));
                return ((0 as i32)) != 0;
            }
            link_num = convert_link_bitmap_to_link_ids(link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if ((link_num) < ((((*(combined)).force_inactive_num) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: no available link to force inact\0".as_ptr()) as *const u8), source);
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((*(request)).force_inactive_num_bitmap) != 0 {
        if (!(((*(request)).force_inactive_num) != 0)) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: req force inact num 0\0".as_ptr()) as *const u8), source);
            return ((0 as i32)) != 0;
        }
        link_bitmap = (((((!((((*(combined)).force_active_bitmap) as i32)))) & ((((*(request)).force_inactive_num_bitmap) as i32)))) as u32);
        if ((*(combined)).force_active_bitmap) != 0 {
            if (!((link_bitmap) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: no available link to force inact num\0".as_ptr()) as *const u8), source);
                return ((0 as i32)) != 0;
            }
            link_num = convert_link_bitmap_to_link_ids(link_bitmap, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if ((link_num) < ((((*(request)).force_inactive_num) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: no available link to force inact num bitmap 0x%x\0".as_ptr()) as *const u8), source, (((*(request)).force_inactive_num_bitmap) as i32));
                return ((0 as i32)) != 0;
            }
        }
        if (((((*(request)).force_inactive_num) as i32)) > ((2 as i32))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: force_inactive_num %d\0".as_ptr()) as *const u8), source, (((*(request)).force_inactive_num) as i32));
            return ((0 as i32)) != 0;
        }
    }
    if ((((((*(combined)).force_active_num) as i32)) != 0) && (((((*(request)).force_active_num) as i32)) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: high priority force active num present\0".as_ptr()) as *const u8), source);
        return ((0 as i32)) != 0;
    }
    if ((((((*(combined)).force_inactive_num) as i32)) != 0) && (((((*(request)).force_inactive_num) as i32)) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported: high priority force inactive num present\0".as_ptr()) as *const u8), source);
        return ((0 as i32)) != 0;
    }
    qdf_mem_copy((((((&raw mut (tmp))) as *mut set_link_req)) as *mut core::ffi::c_void), ((combined) as *const core::ffi::c_void), (((20u64)) as u32));
    { let __lp = ((&raw mut (tmp).force_active_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((*(request)).force_active_bitmap) as i32)) as u16))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (tmp).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((*(request)).force_inactive_bitmap) as i32)) as u16))); *__lp = __nv; __nv };
    if (!(((tmp).force_active_num) != 0)) {
        (tmp).force_active_num = (*(request)).force_active_num;
        (tmp).force_active_num_bitmap = (*(request)).force_active_num_bitmap;
    }
    if (!(((tmp).force_inactive_num) != 0)) {
        (tmp).force_inactive_num = (*(request)).force_inactive_num;
        (tmp).force_inactive_num_bitmap = (*(request)).force_inactive_num_bitmap;
    }
    ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr))) as *mut ml_link_force_state));
    if (!(ml_nlink_check_allow_link_req(psoc, vdev, (((&raw mut (curr))) as *mut ml_link_force_state), (((&raw mut (tmp))) as *mut set_link_req)))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"req source %d not supported by conc check\0".as_ptr()) as *const u8), source);
        return ((0 as i32)) != 0;
    }
    qdf_mem_copy(((combined_new) as *mut core::ffi::c_void), (((((&raw mut (tmp))) as *mut set_link_req)) as *const core::ffi::c_void), (((20u64)) as u32));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"source %d act 0x%x inact 0x%x %d 0x%x %d 0x%x\0".as_ptr()) as *const u8), source, (((*(request)).force_active_bitmap) as i32), (((*(request)).force_inactive_bitmap) as i32), (((*(request)).force_active_num) as i32), (((*(request)).force_active_num_bitmap) as i32), (((*(request)).force_inactive_num) as i32), (((*(request)).force_inactive_num_bitmap) as i32));
    return ((1 as i32)) != 0;
}

// source line 4559
unsafe extern "C" fn ml_nlink_validate_link_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut link_request: *mut set_link_req) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut request: set_link_req = core::mem::zeroed::<set_link_req>();
    let mut combined: set_link_req = core::mem::zeroed::<set_link_req>();
    let mut combined_new: set_link_req = core::mem::zeroed::<set_link_req>();
    let mut i: u8 = 0 as u8;
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_validate_link_request\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((source) <= ((0 as u32)))) || (((source) >= ((((4 as i32)) as u32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid src %d\0".as_ptr()) as *const u8), ((b"ml_nlink_validate_link_request\0".as_ptr()) as *const u8), source);
        return ((0 as i32)) != 0;
    }
    qdf_mem_zero((((((&raw mut (combined))) as *mut set_link_req)) as *mut core::ffi::c_void), (((20u64)) as u32));
    ml_nlink_get_force_link_request(psoc, vdev, (((&raw mut (combined))) as *mut set_link_req), (0 as u32));
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (source))) { break '__kf_loop_1; }
            qdf_mem_zero((((((&raw mut (request))) as *mut set_link_req)) as *mut core::ffi::c_void), (((20u64)) as u32));
            ml_nlink_get_force_link_request(psoc, vdev, (((&raw mut (request))) as *mut set_link_req), ((i) as u32));
            if (!(ml_nlink_validate_request(psoc, vdev, (((&raw mut (combined))) as *mut set_link_req), ((i) as u32), (((&raw mut (request))) as *mut set_link_req), (((&raw mut (combined_new))) as *mut set_link_req)))) {
                continue '__kf_loop_1;
            }
            qdf_mem_copy((((((&raw mut (combined))) as *mut set_link_req)) as *mut core::ffi::c_void), (((((&raw mut (combined_new))) as *mut set_link_req)) as *const core::ffi::c_void), (((20u64)) as u32));
        }
    }
    if (!(ml_nlink_validate_request(psoc, vdev, (((&raw mut (combined))) as *mut set_link_req), source, link_request, (((&raw mut (combined_new))) as *mut set_link_req)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 4599
unsafe extern "C" fn ml_nlink_handle_all_link_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut new: *mut ml_link_force_state) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut request: set_link_req = core::mem::zeroed::<set_link_req>();
    let mut combined: set_link_req = core::mem::zeroed::<set_link_req>();
    let mut combined_new: set_link_req = core::mem::zeroed::<set_link_req>();
    let mut i: u8 = 0 as u8;
    mlo_dev_ctx = wlan_vdev_get_mlo_dev_ctx(vdev);
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_ctx or sta_ctx null\0".as_ptr()) as *const u8), ((b"ml_nlink_handle_all_link_request\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (combined))) as *mut set_link_req)) as *mut core::ffi::c_void), (((20u64)) as u32));
    ml_nlink_get_force_link_request(psoc, vdev, (((&raw mut (combined))) as *mut set_link_req), (0 as u32));
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            qdf_mem_zero((((((&raw mut (request))) as *mut set_link_req)) as *mut core::ffi::c_void), (((20u64)) as u32));
            ml_nlink_get_force_link_request(psoc, vdev, (((&raw mut (request))) as *mut set_link_req), ((i) as u32));
            if (!(ml_nlink_validate_request(psoc, vdev, (((&raw mut (combined))) as *mut set_link_req), ((i) as u32), (((&raw mut (request))) as *mut set_link_req), (((&raw mut (combined_new))) as *mut set_link_req)))) {
                continue '__kf_loop_1;
            }
            qdf_mem_copy((((((&raw mut (combined))) as *mut set_link_req)) as *mut core::ffi::c_void), (((((&raw mut (combined_new))) as *mut set_link_req)) as *const core::ffi::c_void), (((20u64)) as u32));
        }
    }
    (*(new)).force_active_bitmap = (combined).force_active_bitmap;
    (*(new)).force_inactive_bitmap = (combined).force_inactive_bitmap;
    (*(new)).force_active_num = (combined).force_active_num;
    (*(new)).force_active_num_bitmap = (combined).force_active_num_bitmap;
    (*(new)).force_inactive_num = (combined).force_inactive_num;
    (*(new)).force_inactive_num_bitmap = (combined).force_inactive_num_bitmap;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"inactive 0x%x active 0x%x inact num %d 0x%x act num %d 0x%x dyn 0x%x\0".as_ptr()) as *const u8), (((*(new)).force_inactive_bitmap) as i32), (((*(new)).force_active_bitmap) as i32), (((*(new)).force_inactive_num) as i32), (((*(new)).force_inactive_num_bitmap) as i32), (((*(new)).force_active_num) as i32), (((*(new)).force_active_num_bitmap) as i32), (((*(new)).curr_dynamic_inactive_bitmap) as i32));
}

// source line 4639
unsafe extern "C" fn ml_nlink_update_no_force_for_all(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut curr: *mut ml_link_force_state, mut new: *mut ml_link_force_state, mut reason: u32, mut link_control_flags: u32) -> u32 {
    let mut no_force_links: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        if (((((((((!(((*(new)).force_inactive_bitmap) != 0))) && ((!(((*(new)).force_inactive_num) != 0))))) && ((!(((*(new)).force_active_bitmap) != 0))))) && ((!(((*(new)).force_active_num) != 0))))) && (((((((((((*(curr)).force_inactive_bitmap) as i32)) != 0) || (((((*(curr)).force_inactive_num) as i32)) != 0))) || (((((*(curr)).force_active_bitmap) as i32)) != 0))) || (((((*(curr)).force_active_num) as i32)) != 0)))) {
            no_force_links = (*(curr)).force_inactive_bitmap;
            if (!(ml_nlink_allow_conc(psoc, vdev, no_force_links, (0 as u16)))) {
                status = (((4 as i32)) as u32);
                break '__lbl_end;
            }
            { let __old = link_control_flags; let __nv = (__old & ((((!((8 as i32)))) as u32))); link_control_flags = __nv; __nv };
            status = policy_mgr_mlo_sta_set_nlink(psoc, wlan_vdev_get_id(vdev), reason, (((5 as i32)) as u32), (0 as u8), (0 as u16), (0 as u16), link_control_flags);
            if (((((link_control_flags) & ((((16 as i32)) as u32)))) != 0) && (((status) == ((((24 as i32)) as u32))))) {
                status = policy_mgr_wait_for_set_link_update(psoc);
            }
        }
    } // label: end
    return status;
    0 as u32
}

// source line 4688
unsafe extern "C" fn ml_nlink_update_force_active_inactive(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut curr: *mut ml_link_force_state, mut new: *mut ml_link_force_state, mut reason: u32, mut link_control_flags: u32, mut evt: u32) -> u32 {
    let mut no_force_links: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut update: bool = false;
    let mut new_force_inactive_bitmap: u16 = 0 as u16;
    let mut new_force_active_bitmap: u16 = 0 as u16;
    '__lbl_end: {
        status = (0 as u32);
        update = ((0 as i32)) != 0;
        new_force_inactive_bitmap = (*(curr)).force_inactive_bitmap;
        new_force_active_bitmap = (*(curr)).force_active_bitmap;
        if (((((*(new)).force_inactive_bitmap) as i32)) != ((((*(curr)).force_inactive_bitmap) as i32))) {
            no_force_links = (((((((*(curr)).force_inactive_bitmap) as i32)) & ((((*(new)).force_inactive_bitmap) as i32)))) as u16);
            { let __old = no_force_links; let __nv = (__old ^ ((((((*(curr)).force_inactive_bitmap) as i32)) as u16))); no_force_links = __nv; __nv };
            if ml_nlink_allow_conc(psoc, vdev, no_force_links, (*(new)).force_inactive_bitmap) {
                update = ((1 as i32)) != 0;
                new_force_inactive_bitmap = (*(new)).force_inactive_bitmap;
            } else {
                status = (((11 as i32)) as u32);
            }
        }
        if (((((*(new)).force_active_bitmap) as i32)) != ((((*(curr)).force_active_bitmap) as i32))) {
            if ml_nlink_allow_conc(psoc, vdev, (*(new)).force_active_bitmap, (*(new)).force_inactive_bitmap) {
                update = ((1 as i32)) != 0;
                new_force_active_bitmap = (*(new)).force_active_bitmap;
            } else {
                status = (((11 as i32)) as u32);
            }
        }
        if ((((evt) == ((((18 as i32)) as u32)))) && (((status) == ((0 as u32))))) {
            update = ((1 as i32)) != 0;
        }
        if (!(update)) {
            break '__lbl_end;
        }
        status = policy_mgr_mlo_sta_set_nlink(psoc, wlan_vdev_get_id(vdev), reason, (((6 as i32)) as u32), (0 as u8), new_force_active_bitmap, new_force_inactive_bitmap, ((((link_control_flags) | ((((1 as i32)) as u32)))) | ((((2 as i32)) as u32))));
        if (((((link_control_flags) & ((((16 as i32)) as u32)))) != 0) && (((status) == ((((24 as i32)) as u32))))) {
            status = policy_mgr_wait_for_set_link_update(psoc);
        }
    } // label: end
    return status;
    0 as u32
}

// source line 4757
unsafe extern "C" fn ml_nlink_update_force_inactive_num(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut curr: *mut ml_link_force_state, mut new: *mut ml_link_force_state, mut reason: u32, mut link_control_flags: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((((((*(new)).force_inactive_num) as i32)) != ((((*(curr)).force_inactive_num) as i32)))) || ((((((*(new)).force_inactive_num_bitmap) as i32)) != ((((*(curr)).force_inactive_num_bitmap) as i32))))) {
        status = policy_mgr_mlo_sta_set_nlink(psoc, wlan_vdev_get_id(vdev), reason, (((4 as i32)) as u32), (*(new)).force_inactive_num, (*(new)).force_inactive_num_bitmap, (0 as u16), ((link_control_flags) | ((((4 as i32)) as u32))));
        if (((((link_control_flags) & ((((16 as i32)) as u32)))) != 0) && (((status) == ((((24 as i32)) as u32))))) {
            status = policy_mgr_wait_for_set_link_update(psoc);
        }
    }
    return status;
}

// source line 4788
unsafe extern "C" fn ml_nlink_update_force_active_num(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut curr: *mut ml_link_force_state, mut new: *mut ml_link_force_state, mut reason: u32, mut link_control_flags: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((((((*(new)).force_active_num) as i32)) != ((((*(curr)).force_active_num) as i32)))) || ((((((*(new)).force_active_num_bitmap) as i32)) != ((((*(curr)).force_active_num_bitmap) as i32))))) {
        status = policy_mgr_mlo_sta_set_nlink(psoc, wlan_vdev_get_id(vdev), reason, (((3 as i32)) as u32), (*(new)).force_active_num, (*(new)).force_active_num_bitmap, (0 as u16), ((link_control_flags) | ((((4 as i32)) as u32))));
        if (((((link_control_flags) & ((((16 as i32)) as u32)))) != 0) && (((status) == ((((24 as i32)) as u32))))) {
            status = policy_mgr_wait_for_set_link_update(psoc);
        }
    }
    return status;
}

// source line 4819
unsafe extern "C" fn ml_nlink_update_non_force_disallow_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event, mut reason: u32, mut link_control_flags: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut disallow_mode_changed: bool = ((0 as i32)) != 0;
    let mut force_active_bitmap: u32 = 0 as u32;
    let mut curr_force_state: ml_link_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
    ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
    force_active_bitmap = (((curr_force_state).force_active_bitmap) as u32);
    ml_nlink_update_disallow_modes(psoc, vdev, ((0 as i32)) != 0, (((&raw mut (disallow_mode_changed))) as *mut bool), force_active_bitmap);
    { let __old = link_control_flags; let __nv = (__old | ((((32 as i32)) as u32))); link_control_flags = __nv; __nv };
    if ((evt) == ((((21 as i32)) as u32))) {
        { let __old = link_control_flags; let __nv = (__old | ((((16 as i32)) as u32))); link_control_flags = __nv; __nv };
    }
    if ((((((((((((((((evt) == ((((10 as i32)) as u32)))) || (((evt) == ((((14 as i32)) as u32)))))) || (((evt) == ((((11 as i32)) as u32)))))) || (((evt) == ((((15 as i32)) as u32)))))) || (((evt) == ((((4 as i32)) as u32)))))) || (((evt) == ((((7 as i32)) as u32)))))) || (((evt) == ((((21 as i32)) as u32)))))) || (((evt) == ((((24 as i32)) as u32))))) {
        { let __old = link_control_flags; let __nv = (__old | ((((64 as i32)) as u32))); link_control_flags = __nv; __nv };
    }
    if disallow_mode_changed {
        status = policy_mgr_mlo_sta_set_nlink(psoc, wlan_vdev_get_id(vdev), reason, (((7 as i32)) as u32), (0 as u8), (0 as u16), (0 as u16), link_control_flags);
        if (((((link_control_flags) & ((((16 as i32)) as u32)))) != 0) && (((status) == ((((24 as i32)) as u32))))) {
            status = policy_mgr_wait_for_set_link_update(psoc);
        }
    }
    return status;
}

// source line 4874
unsafe extern "C" fn ml_nlink_all_links_ready_for_state_change(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32) -> bool {
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    if (!(mlo_check_if_all_links_up(vdev))) {
        return ((0 as i32)) != 0;
    }
    if (((((mlo_mgr_is_link_switch_in_progress(vdev)) as i32)) != 0) && (((evt) != ((((6 as i32)) as u32))))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"mlo vdev %d link switch in progress!\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return ((0 as i32)) != 0;
    }
    if policy_mgr_is_set_link_in_progress(psoc) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"mlo vdev %d not ready due to set link in progress\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return ((0 as i32)) != 0;
    }
    if (((!(mlo_mgr_is_link_switch_in_progress(vdev)))) && (((evt) == ((((6 as i32)) as u32))))) {
        ml_nlink_get_link_info(psoc, vdev, (((8 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
        if ((((ml_num_link) as i32)) < ((2 as i32))) {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 4921
unsafe extern "C" fn ml_nlink_update_force_command_target(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut reason: u32, mut evt: u32, mut data: *mut ml_nlink_change_event, mut curr: *mut ml_link_force_state, mut new: *mut ml_link_force_state) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut link_control_flags: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        link_control_flags = (0 as u32);
        if ((((evt) == ((((19 as i32)) as u32)))) && (!(data).is_null())) {
            { let __old = link_control_flags; let __nv = (__old & ((((!(((-1073741824i128) as i32)))) as u32))); link_control_flags = __nv; __nv };
            { let __old = link_control_flags; let __nv = (__old | ((((((((((((*(data)).evt).post_set_link).post_re_evaluate_loops) as i32)) & ((3 as i32)))) << (((30 as i32)) as u32))) as u32))); link_control_flags = __nv; __nv };
        }
        if ((((((((((evt) == ((((10 as i32)) as u32)))) || (((evt) == ((((14 as i32)) as u32)))))) || (((evt) == ((((21 as i32)) as u32)))))) || (((evt) == ((((4 as i32)) as u32)))))) || (((evt) == ((((24 as i32)) as u32))))) {
            { let __old = link_control_flags; let __nv = (__old | ((((16 as i32)) as u32))); link_control_flags = __nv; __nv };
        } else {
            { let __old = link_control_flags; let __nv = (__old | ((((8 as i32)) as u32))); link_control_flags = __nv; __nv };
        }
        if ((((((((((((((((evt) == ((((10 as i32)) as u32)))) || (((evt) == ((((14 as i32)) as u32)))))) || (((evt) == ((((11 as i32)) as u32)))))) || (((evt) == ((((15 as i32)) as u32)))))) || (((evt) == ((((4 as i32)) as u32)))))) || (((evt) == ((((7 as i32)) as u32)))))) || (((evt) == ((((21 as i32)) as u32)))))) || (((evt) == ((((24 as i32)) as u32))))) {
            { let __old = link_control_flags; let __nv = (__old | ((((64 as i32)) as u32))); link_control_flags = __nv; __nv };
        }
        status = ml_nlink_update_no_force_for_all(psoc, vdev, curr, new, reason, link_control_flags);
        if ((((status) == ((((24 as i32)) as u32)))) || (((status) != ((0 as u32))))) {
            break '__lbl_end;
        }
        status = ml_nlink_update_force_active_inactive(psoc, vdev, curr, new, reason, link_control_flags, evt);
        if ((((status) == ((((24 as i32)) as u32)))) || (((((status) != ((0 as u32)))) && (((status) != ((((11 as i32)) as u32))))))) {
            break '__lbl_end;
        }
        status = ml_nlink_update_force_inactive_num(psoc, vdev, curr, new, reason, link_control_flags);
        if ((((status) == ((((24 as i32)) as u32)))) || (((status) != ((0 as u32))))) {
            break '__lbl_end;
        }
        status = ml_nlink_update_force_active_num(psoc, vdev, curr, new, reason, link_control_flags);
    } // label: end
    return status;
    0 as u32
}

// source line 5012
unsafe extern "C" fn ml_nlink_handle_passthru_intf(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut force_cmd: *mut ml_link_force_state) {
    let mut passthru_freq: u32 = (0 as u32);
    let mut passthru_vdev_id: u8 = (0 as u8);
    let mut ml_num_link: u8 = (0 as u8);
    let mut ml_link_bitmap: u32 = (0 as u32);
    let mut force_inactive_link_bitmap: u32 = (0 as u32);
    let mut ml_vdev_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_freq_lst: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_linkid_lst: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ml_link_info: [ml_link_info; 4] = core::mem::zeroed::<[ml_link_info; 4]>();
    let mut i: u8 = 0 as u8;
    if (!((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (passthru_freq))) as *mut u32), (((&raw mut (passthru_vdev_id))) as *mut u8), (((7 as i32)) as u32))) != 0)) {
        return;
    }
    ml_nlink_get_link_info(psoc, vdev, (((1 as i32)) as u8), (((4 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
    if ((((ml_num_link) as i32)) < ((2 as i32))) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (passthru_freq)) {
                continue '__kf_loop_1;
            }
            if policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), passthru_freq) {
                { let __old = force_inactive_link_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_link_bitmap = __nv; __nv };
            }
        }
    }
    if (!((force_inactive_link_bitmap) != 0)) {
        return;
    }
    if (!((((ml_link_bitmap) & ((!(force_inactive_link_bitmap))))) != 0)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"unexpected ML conc with PASSTHRU freq %d\0".as_ptr()) as *const u8), passthru_freq);
        return;
    }
    { let __lp = ((&raw mut (*(force_cmd)).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | (((force_inactive_link_bitmap) as u16))); *__lp = __nv; __nv };
    __qdf_trace_noop((((143 as i32)) as u32), ((b"PASSTHRU vdev %d freq %d force inactive link bitmap 0x%x\0".as_ptr()) as *const u8), ((passthru_vdev_id) as i32), passthru_freq, force_inactive_link_bitmap);
}

// source line 5086
unsafe extern "C" fn ml_nlink_state_change_emlsr(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut force_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut legacy_intf_force_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut curr_force_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
        legacy_intf_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
        curr_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        status = (0 as u32);
        vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(vdev).is_null())) {
            break '__lbl_end;
        }
        if (!(ml_nlink_all_links_ready_for_state_change(psoc, vdev, evt))) {
            break '__lbl_end;
        }
        ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
        ml_nlink_handle_removal_links(psoc, vdev, (((&raw mut (force_state))) as *mut ml_link_force_state));
        ml_nlink_handle_legacy_intf_emlsr(psoc, vdev, (((&raw mut (legacy_intf_force_state))) as *mut ml_link_force_state));
        ml_nlink_handle_passthru_intf(psoc, vdev, (((&raw mut (legacy_intf_force_state))) as *mut ml_link_force_state));
        { let __lp = ((&raw mut (force_state).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((legacy_intf_force_state).force_inactive_bitmap) as i32)) as u16))); *__lp = __nv; __nv };
        if ((((((legacy_intf_force_state).force_inactive_num) as i32)) != 0) && ((((((legacy_intf_force_state).force_inactive_num) as i32)) >= ((((force_state).force_inactive_num) as i32))))) {
            (force_state).force_inactive_num = (legacy_intf_force_state).force_inactive_num;
            (force_state).force_inactive_num_bitmap = (legacy_intf_force_state).force_inactive_num_bitmap;
        }
        ml_nlink_handle_dynamic_inactive(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state), (((&raw mut (force_state))) as *mut ml_link_force_state));
        ml_nlink_update_concurrency_link_request(psoc, vdev, (((&raw mut (force_state))) as *mut ml_link_force_state), reason);
        ml_nlink_handle_all_link_request(psoc, vdev, (((&raw mut (force_state))) as *mut ml_link_force_state));
        status = ml_nlink_update_force_command_target(psoc, vdev, reason, evt, data, (((&raw mut (curr_force_state))) as *mut ml_link_force_state), (((&raw mut (force_state))) as *mut ml_link_force_state));
        if ((((status) == ((((24 as i32)) as u32)))) || (((status) != ((0 as u32))))) {
            break '__lbl_end;
        }
        status = ml_nlink_update_non_force_disallow_bitmap(psoc, vdev, evt, data, reason, (0 as u32));
    } // label: end
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        if ((status) == ((0 as u32))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"exit no force state change\0".as_ptr()) as *const u8));
        } else {
            if ((status) == ((((24 as i32)) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"exit pending force state change\0".as_ptr()) as *const u8));
            } else {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: exit err %d state change\0".as_ptr()) as *const u8), ((b"ml_nlink_state_change_emlsr\0".as_ptr()) as *const u8), status);
            }
        }
    }
    return status;
    0 as u32
}

// source line 5182
unsafe extern "C" fn ml_nlink_state_change_emlsr_no_conc(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut force_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut curr_force_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
        curr_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        status = (0 as u32);
        match ((evt) as i128) {
            18 | 19 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Don't disable eMLSR links\0".as_ptr()) as *const u8));
                return (0 as u32);
            },
        }
        if policy_mgr_is_emlsr_sta_concurrency_present(psoc) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"eMLSR concurrency not allow to set link\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(vdev).is_null())) {
            break '__lbl_end;
        }
        if (!(ml_nlink_all_links_ready_for_state_change(psoc, vdev, evt))) {
            break '__lbl_end;
        }
        ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
        ml_nlink_handle_all_link_request(psoc, vdev, (((&raw mut (force_state))) as *mut ml_link_force_state));
        status = ml_nlink_update_force_command_target(psoc, vdev, reason, evt, data, (((&raw mut (curr_force_state))) as *mut ml_link_force_state), (((&raw mut (force_state))) as *mut ml_link_force_state));
    } // label: end
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        if ((status) == ((0 as u32))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"exit no force state change\0".as_ptr()) as *const u8));
        } else {
            if ((status) == ((((24 as i32)) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"exit pending force state change\0".as_ptr()) as *const u8));
            } else {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: exit err %d state change\0".as_ptr()) as *const u8), ((b"ml_nlink_state_change_emlsr_no_conc\0".as_ptr()) as *const u8), status);
            }
        }
    }
    return status;
    0 as u32
}

// source line 5258
unsafe extern "C" fn ml_nlink_state_change_mlmr(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut force_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut legacy_intf_force_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut curr_force_state: ml_link_force_state = core::mem::zeroed::<ml_link_force_state>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
        legacy_intf_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
        curr_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        status = (0 as u32);
        vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(vdev).is_null())) {
            break '__lbl_end;
        }
        if (!(ml_nlink_all_links_ready_for_state_change(psoc, vdev, evt))) {
            break '__lbl_end;
        }
        ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
        ml_nlink_handle_mcc_links(psoc, vdev, (((&raw mut (force_state))) as *mut ml_link_force_state));
        ml_nlink_handle_legacy_intf(psoc, vdev, (((&raw mut (legacy_intf_force_state))) as *mut ml_link_force_state));
        ml_nlink_handle_passthru_intf(psoc, vdev, (((&raw mut (legacy_intf_force_state))) as *mut ml_link_force_state));
        { let __lp = ((&raw mut (force_state).force_inactive_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((legacy_intf_force_state).force_inactive_bitmap) as i32)) as u16))); *__lp = __nv; __nv };
        if ((((((legacy_intf_force_state).force_inactive_num) as i32)) != 0) && ((((((legacy_intf_force_state).force_inactive_num) as i32)) >= ((((force_state).force_inactive_num) as i32))))) {
            (force_state).force_inactive_num = (legacy_intf_force_state).force_inactive_num;
            (force_state).force_inactive_num_bitmap = (legacy_intf_force_state).force_inactive_num_bitmap;
        }
        ml_nlink_handle_dynamic_inactive(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state), (((&raw mut (force_state))) as *mut ml_link_force_state));
        ml_nlink_update_concurrency_link_request(psoc, vdev, (((&raw mut (force_state))) as *mut ml_link_force_state), reason);
        ml_nlink_handle_all_link_request(psoc, vdev, (((&raw mut (force_state))) as *mut ml_link_force_state));
        status = ml_nlink_update_force_command_target(psoc, vdev, reason, evt, data, (((&raw mut (curr_force_state))) as *mut ml_link_force_state), (((&raw mut (force_state))) as *mut ml_link_force_state));
    } // label: end
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        if ((status) == ((0 as u32))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"exit no force state change\0".as_ptr()) as *const u8));
        } else {
            if ((status) == ((((24 as i32)) as u32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"exit pending force state change\0".as_ptr()) as *const u8));
            } else {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: exit err %d state change\0".as_ptr()) as *const u8), ((b"ml_nlink_state_change_mlmr\0".as_ptr()) as *const u8), status);
            }
        }
    }
    return status;
    0 as u32
}

// source line 5334
unsafe extern "C" fn ml_nlink_state_change(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut status: u32 = 0 as u32;
    if policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) {
        if wlan_mlme_is_aux_emlsr_support(psoc) {
            status = ml_nlink_state_change_emlsr(psoc, reason, evt, data);
        } else {
            status = ml_nlink_state_change_emlsr_no_conc(psoc, reason, evt, data);
        }
    } else {
        if policy_mgr_is_hw_dbs_capable(psoc) {
            status = ml_nlink_state_change_mlmr(psoc, reason, evt, data);
        } else {
            status = ml_nlink_state_change_emlsr(psoc, reason, evt, data);
        }
    }
    return status;
}

// source line 5373
unsafe extern "C" fn ml_nlink_state_change_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut reason: u32, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut status: u32 = (0 as u32);
    if ml_is_nlink_service_supported(psoc) {
        status = ml_nlink_state_change(psoc, reason, evt, data);
    } else {
        if ((reason) == ((((1 as i32)) as u32))) {
            policy_mgr_handle_ml_sta_links_on_vdev_up_csa(psoc, mode, vdev_id);
        } else {
            policy_mgr_handle_ml_sta_links_on_vdev_down(psoc, mode, vdev_id);
        }
    }
    return status;
}

// source line 5403
unsafe extern "C" fn ml_nlink_emlsr_downgrade_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut req: set_link_req = core::mem::zeroed::<set_link_req>();
    let mut status: u32 = 0 as u32;
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ml_num_link: u8 = 0 as u8;
    let mut ml_link_bitmap: u32 = 0 as u32;
    let mut ml_vdev_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_freq_lst: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ml_linkid_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_link_info: [ml_link_info; 3] = core::mem::zeroed::<[ml_link_info; 3]>();
    let mut i: u8 = 0 as u8;
    let mut force_inactive_num: u8 = 0 as u8;
    let mut force_inactive_num_bitmap: u32 = 0 as u32;
    let mut force_inactive_bitmap: u32 = 0 as u32;
    let mut op_mode: u32 = 0 as u32;
    let mut old_emlsr_disable_req: u32 = 0 as u32;
    let mut disable_request: u32 = 0 as u32;
    let mut tgt_ch_freq: u32 = 0 as u32;
    let mut csa_to_scc: bool = false;
    '__lbl_end: {
        status = (0 as u32);
        ml_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        ml_num_link = (0 as u8);
        ml_link_bitmap = (0 as u32);
        force_inactive_num = (0 as u8);
        force_inactive_num_bitmap = (0 as u32);
        force_inactive_bitmap = (0 as u32);
        disable_request = (0 as u32);
        tgt_ch_freq = (0 as u32);
        csa_to_scc = ((0 as i32)) != 0;
        if mlo_is_mld_sta(vdev) {
            return (0 as u32);
        }
        if (((!(wlan_mlme_is_aux_emlsr_support(psoc)))) || ((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))))) {
            return (0 as u32);
        }
        op_mode = wlan_vdev_mlme_get_opmode(vdev);
        if (!(((((((((((op_mode) == ((((1 as i32)) as u32)))) || (((op_mode) == ((((3 as i32)) as u32)))))) || (((op_mode) == ((0 as u32)))))) || (((op_mode) == ((((2 as i32)) as u32)))))) || (((op_mode) == ((((16 as i32)) as u32))))))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"op_mode: %d\0".as_ptr()) as *const u8), op_mode);
            break '__lbl_end;
        }
        ml_vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(ml_vdev).is_null())) {
            break '__lbl_end;
        }
        ml_nlink_get_link_info(psoc, ml_vdev, (((1 as i32)) as u8), (((3 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
        if ((((ml_num_link) as i32)) < ((2 as i32))) {
            break '__lbl_end;
        }
        if ((evt) == ((((14 as i32)) as u32))) {
            tgt_ch_freq = (((*(data)).evt).csa_start).tgt_ch_freq;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
                { let __old = force_inactive_num_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_num_bitmap = __nv; __nv };
                { let __old = force_inactive_num; let __nv = (__old).wrapping_add(1); force_inactive_num = __nv; __old };
                if ((((((((ml_num_link) as i32)) > ((2 as i32)))) || ((((((*((((&raw mut (ml_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((255 as i32)))))) || ((((policy_mgr_vdev_is_force_inactive(psoc, (*((((&raw mut (ml_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                    continue '__kf_loop_1;
                }
                if (!(wlan_reg_is_24ghz_ch_freq((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))))) {
                    if (((tgt_ch_freq) != 0) && ((((policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), tgt_ch_freq)) as i32)) != 0)) {
                        if (((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (tgt_ch_freq)) {
                            csa_to_scc = ((1 as i32)) != 0;
                        } else {
                            { let __old = force_inactive_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_bitmap = __nv; __nv };
                        }
                    }
                }
            }
        }
        if ((((force_inactive_num) as i32)) < ((2 as i32))) {
            break '__lbl_end;
        }
        if ((evt) == ((((14 as i32)) as u32))) {
            if (!((((*(data)).evt).csa_start).wait_set_link)) {
                status = (((24 as i32)) as u32);
                break '__lbl_end;
            }
            disable_request = (((4 as i32)) as u32);
            if (!(csa_to_scc)) {
                force_inactive_bitmap = (0 as u32);
            }
        } else {
            if ((evt) == ((((10 as i32)) as u32))) {
                disable_request = (((8 as i32)) as u32);
            } else {
                if ((evt) == ((((24 as i32)) as u32))) {
                    disable_request = (((256 as i32)) as u32);
                } else {
                    if ((evt) == ((((4 as i32)) as u32))) {
                        disable_request = (((16 as i32)) as u32);
                    } else {
                        __qdf_trace_noop((((143 as i32)) as u32), ((b"not handled for evt %d\0".as_ptr()) as *const u8), evt);
                        break '__lbl_end;
                    }
                }
            }
        }
        status = policy_mgr_wait_for_set_link_update(psoc);
        if (((((0 as u32)) != (status))) && (((status) != ((((35 as i32)) as u32))))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"wait for set link completion status %d\0".as_ptr()) as *const u8), status);
            break '__lbl_end;
        }
        status = (0 as u32);
        old_emlsr_disable_req = ml_nlink_set_emlsr_mode_disable_req(psoc, ml_vdev, disable_request);
        qdf_mem_zero((((((&raw mut (req))) as *mut set_link_req)) as *mut core::ffi::c_void), (((20u64)) as u32));
        ml_nlink_get_force_link_request(psoc, ml_vdev, (((&raw mut (req))) as *mut set_link_req), (((1 as i32)) as u32));
        if ((((((req).force_inactive_num_bitmap) as i32)) != 0) || (((((req).force_inactive_bitmap) as i32)) != 0)) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"eMLSR downgrade req is present\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        qdf_mem_zero((((((&raw mut (req))) as *mut set_link_req)) as *mut core::ffi::c_void), (((20u64)) as u32));
        if (force_inactive_bitmap) != 0 {
            (req).mode = (((2 as i32)) as u32);
            (req).reason = (((1 as i32)) as u32);
            (req).force_inactive_bitmap = ((force_inactive_bitmap) as u16);
        } else {
            { let __old = force_inactive_num; let __nv = (__old).wrapping_sub(1); force_inactive_num = __nv; __old };
            (req).mode = (((4 as i32)) as u32);
            (req).reason = (((1 as i32)) as u32);
            (req).force_inactive_num = force_inactive_num;
            (req).force_inactive_num_bitmap = ((force_inactive_num_bitmap) as u16);
        }
        ml_nlink_update_force_link_request(psoc, ml_vdev, (((&raw mut (req))) as *mut set_link_req), (((1 as i32)) as u32));
        status = ml_nlink_state_change(psoc, (((1 as i32)) as u32), evt, data);
        if ((status) == ((((24 as i32)) as u32))) {
            status = (0 as u32);
        }
    } // label: end
    if !(ml_vdev).is_null() {
        wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 5559
unsafe extern "C" fn ml_nlink_undo_emlsr_downgrade_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut op_mode: u32 = 0 as u32;
    let mut old_emlsr_disable_req: u32 = 0 as u32;
    let mut request: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        ml_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        request = (0 as u32);
        if mlo_is_mld_sta(vdev) {
            return (0 as u32);
        }
        if (((!(wlan_mlme_is_aux_emlsr_support(psoc)))) || ((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))))) {
            return (0 as u32);
        }
        op_mode = wlan_vdev_mlme_get_opmode(vdev);
        if (!(((((((((((op_mode) == ((((1 as i32)) as u32)))) || (((op_mode) == ((((3 as i32)) as u32)))))) || (((op_mode) == ((0 as u32)))))) || (((op_mode) == ((((2 as i32)) as u32)))))) || (((op_mode) == ((((16 as i32)) as u32))))))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"op_mode: %d\0".as_ptr()) as *const u8), op_mode);
            break '__lbl_end;
        }
        ml_vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(ml_vdev).is_null())) {
            break '__lbl_end;
        }
        if ((((((evt) == ((((12 as i32)) as u32)))) || (((evt) == ((((11 as i32)) as u32)))))) || (((evt) == ((((13 as i32)) as u32))))) {
            request = (((8 as i32)) as u32);
        } else {
            if ((evt) == ((((25 as i32)) as u32))) {
                request = (((256 as i32)) as u32);
            } else {
                if ((((evt) == ((((6 as i32)) as u32)))) || (((evt) == ((((7 as i32)) as u32))))) {
                    request = (((16 as i32)) as u32);
                } else {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"not handled for evt %d\0".as_ptr()) as *const u8), evt);
                    break '__lbl_end;
                }
            }
        }
        old_emlsr_disable_req = ml_nlink_clr_emlsr_mode_disable_req(psoc, ml_vdev, request);
        if (((old_emlsr_disable_req) & (request))) != 0 {
            ml_nlink_set_emlsr_mode_disable_req(psoc, ml_vdev, (((64 as i32)) as u32));
        }
    } // label: end
    if !(ml_vdev).is_null() {
        wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 5621
unsafe extern "C" fn ml_nlink_tdls_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut curr_force_state: ml_link_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    let mut vendor_req: set_link_req = { let mut __init: set_link_req = core::mem::zeroed();
__init.mode = (0 as u32);
__init };
    ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
    match (((((*(data)).evt).tdls).mode) as i128) {
        1 => '__kf_sw_1: {
            if (((((((*(data)).evt).tdls).link_bitmap) & ((((curr_force_state).force_active_bitmap) as u32)))) == ((((*(data)).evt).tdls).link_bitmap)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"link_bitmap 0x%x already active, 0x%x\0".as_ptr()) as *const u8), (((*(data)).evt).tdls).link_bitmap, (((curr_force_state).force_active_bitmap) as i32));
                return (0 as u32);
            }
            if ((((((*(data)).evt).tdls).link_bitmap) & ((((((((curr_force_state).force_inactive_bitmap) as i32)) | ((((curr_force_state).curr_dynamic_inactive_bitmap) as i32)))) as u32)))) != 0 {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"link_bitmap 0x%x can't be active due to concurrency, 0x%x 0x%x\0".as_ptr()) as *const u8), (((*(data)).evt).tdls).link_bitmap, (((curr_force_state).force_inactive_bitmap) as i32), (((curr_force_state).curr_dynamic_inactive_bitmap) as i32));
                return (((4 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((((((*(data)).evt).tdls).link_bitmap) & ((((curr_force_state).force_inactive_bitmap) as u32)))) != 0 {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"link_bitmap 0x%x can't be no_force due to concurrency, 0x%x\0".as_ptr()) as *const u8), (((*(data)).evt).tdls).link_bitmap, (((curr_force_state).force_inactive_bitmap) as i32));
                return (((4 as i32)) as u32);
            }
            if (!(((((((*(data)).evt).tdls).link_bitmap) & ((((curr_force_state).force_active_bitmap) as u32)))) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"link_bitmap 0x%x already no force, 0x%x\0".as_ptr()) as *const u8), (((*(data)).evt).tdls).link_bitmap, (((curr_force_state).force_active_bitmap) as i32));
                return (0 as u32);
            }
            ml_nlink_get_force_link_request(psoc, vdev, (((&raw mut (vendor_req))) as *mut set_link_req), (((2 as i32)) as u32));
            if ((((((*(data)).evt).tdls).link_bitmap) & ((((vendor_req).force_active_bitmap) as u32)))) != 0 {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"link_bitmap 0x%x active hold by vendor cmd, 0x%x\0".as_ptr()) as *const u8), (((*(data)).evt).tdls).link_bitmap, (((vendor_req).force_active_bitmap) as i32));
                return (0 as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unhandled for tdls force mode %d\0".as_ptr()) as *const u8), ((b"ml_nlink_tdls_event_handler\0".as_ptr()) as *const u8), (((*(data)).evt).tdls).mode);
            return (((4 as i32)) as u32);
        },
    }
    if ml_is_nlink_service_supported(psoc) {
        status = policy_mgr_mlo_sta_set_nlink(psoc, wlan_vdev_get_id(vdev), (((*(data)).evt).tdls).reason, (((*(data)).evt).tdls).mode, (0 as u8), (((((*(data)).evt).tdls).link_bitmap) as u16), (0 as u16), (0 as u32));
    } else {
        status = policy_mgr_mlo_sta_set_link(psoc, (((*(data)).evt).tdls).reason, (((*(data)).evt).tdls).mode, (((*(data)).evt).tdls).vdev_count, (((&raw mut (((*(data)).evt).tdls).mlo_vdev_lst)) as *mut u8));
    }
    return status;
}

// source line 5705
unsafe extern "C" fn ml_nlink_vendor_cmd_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut req: set_link_req = { let mut __init: set_link_req = core::mem::zeroed();
__init.mode = (0 as u32);
__init };
    let mut status: u32 = (0 as u32);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"link ctrl %d mode %d reason %d num %d 0x%x 0x%x\0".as_ptr()) as *const u8), (((*(data)).evt).vendor).link_ctrl_mode, (((*(data)).evt).vendor).mode, (((*(data)).evt).vendor).reason, (((((*(data)).evt).vendor).link_num) as i32), (((*(data)).evt).vendor).link_bitmap, (((*(data)).evt).vendor).link_bitmap2);
    match (((((*(data)).evt).vendor).link_ctrl_mode) as i128) {
        0 => '__kf_sw_1: {
            ml_nlink_clr_force_link_request(psoc, vdev, (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (req).mode = (((*(data)).evt).vendor).mode;
            (req).reason = (((*(data)).evt).vendor).reason;
            (req).force_active_bitmap = (((((*(data)).evt).vendor).link_bitmap) as u16);
            (req).force_inactive_bitmap = (((((*(data)).evt).vendor).link_bitmap2) as u16);
            if (!(ml_nlink_validate_link_request(psoc, vdev, (((2 as i32)) as u32), (((&raw mut (req))) as *mut set_link_req)))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"not supported\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            ml_nlink_update_force_link_request(psoc, vdev, (((&raw mut (req))) as *mut set_link_req), (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (req).mode = (((*(data)).evt).vendor).mode;
            (req).reason = (((*(data)).evt).vendor).reason;
            (req).force_active_num = (((*(data)).evt).vendor).link_num;
            (req).force_active_num_bitmap = (((((*(data)).evt).vendor).link_bitmap) as u16);
            if (!(ml_nlink_validate_link_request(psoc, vdev, (((2 as i32)) as u32), (((&raw mut (req))) as *mut set_link_req)))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"not supported\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            ml_nlink_update_force_link_request(psoc, vdev, (((&raw mut (req))) as *mut set_link_req), (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
            return status;
        },
    }
    status = ml_nlink_state_change(psoc, (((1 as i32)) as u32), evt, data);
    if ((status) == ((((24 as i32)) as u32))) {
        status = (0 as u32);
    } else {
        if ((status) != ((0 as u32))) {
            ml_nlink_clr_force_link_request(psoc, vdev, (((2 as i32)) as u32));
        }
    }
    return status;
}

// source line 5772
unsafe extern "C" fn ml_nlink_swtich_dynamic_inactive_link(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut link_id: u8 = 0 as u8;
    let mut standby_link_bitmap: u32 = 0 as u32;
    let mut dynamic_inactive_bitmap: u32 = 0 as u32;
    let mut curr_force_state: ml_link_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
    let mut link_ids: [u8; 15] = core::mem::zeroed::<[u8; 15]>();
    let mut num_ids: u8 = 0 as u8;
    link_id = wlan_vdev_get_link_id(vdev);
    if ((((link_id) as i32)) >= ((15 as i32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link id %d\0".as_ptr()) as *const u8), ((b"ml_nlink_swtich_dynamic_inactive_link\0".as_ptr()) as *const u8), ((link_id) as i32));
        return (((4 as i32)) as u32);
    }
    ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
    standby_link_bitmap = ml_nlink_get_standby_link_bitmap(psoc, vdev);
    { let __old = standby_link_bitmap; let __nv = (__old & ((((((((curr_force_state).force_inactive_num_bitmap) as i32)) & ((!((((1 as i32)) << ((((link_id) as i32)) as u32))))))) as u32))); standby_link_bitmap = __nv; __nv };
    if ((((((((((((1 as i32)) << ((((link_id) as i32)) as u32))) & ((((curr_force_state).curr_dynamic_inactive_bitmap) as i32)))) != 0) && (((((((1 as i32)) << ((((link_id) as i32)) as u32))) & ((((curr_force_state).force_inactive_num_bitmap) as i32)))) != 0))) && ((!((((standby_link_bitmap) & ((((curr_force_state).curr_dynamic_inactive_bitmap) as u32)))) != 0))))) && ((((standby_link_bitmap) & ((((curr_force_state).force_inactive_num_bitmap) as u32)))) != 0)) {
        num_ids = ((convert_link_bitmap_to_link_ids(standby_link_bitmap, (((15 as u64)) as u8), (((&raw mut (link_ids))) as *mut u8))) as u8);
        if (!((num_ids) != 0)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected 0 link ids for bitmap 0x%x\0".as_ptr()) as *const u8), ((b"ml_nlink_swtich_dynamic_inactive_link\0".as_ptr()) as *const u8), standby_link_bitmap);
            return (((4 as i32)) as u32);
        }
        dynamic_inactive_bitmap = (((((((curr_force_state).curr_dynamic_inactive_bitmap) as i32)) & ((!((((1 as i32)) << ((((link_id) as i32)) as u32))))))) as u32);
        { let __old = dynamic_inactive_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (link_ids))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32))) as u32))); dynamic_inactive_bitmap = __nv; __nv };
        __qdf_trace_noop((((143 as i32)) as u32), ((b"move out vdev %d link id %d from dynamic inactive, add standby link id %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((link_id) as i32), (((*((((&raw mut (link_ids))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
        ml_nlink_set_dynamic_inactive_links(psoc, vdev, ((dynamic_inactive_bitmap) as u16));
    }
    return (0 as u32);
}

// source line 5831
unsafe extern "C" fn ml_nlink_ap_csa_start_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut old_emlsr_disable_req: u32 = 0 as u32;
    let mut ml_num_link: u8 = 0 as u8;
    let mut ml_link_bitmap: u32 = 0 as u32;
    let mut ml_vdev_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_freq_lst: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ml_linkid_lst: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ml_link_info: [ml_link_info; 3] = core::mem::zeroed::<[ml_link_info; 3]>();
    let mut ml_5g_freq_lst: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut i: u8 = 0 as u8;
    let mut force_inactive_num: u8 = 0 as u8;
    let mut force_inactive_num_bitmap: u32 = 0 as u32;
    let mut csa_to_scc: bool = false;
    let mut tgt_ch_freq: u32 = 0 as u32;
    let mut link_5g_bitmap: u32 = 0 as u32;
    let mut link_5g_num: u32 = 0 as u32;
    let mut use_non_force_update_cmd: bool = false;
    '__lbl_end: {
        status = (0 as u32);
        ml_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        ml_num_link = (0 as u8);
        ml_link_bitmap = (0 as u32);
        force_inactive_num = (0 as u8);
        force_inactive_num_bitmap = (0 as u32);
        csa_to_scc = ((0 as i32)) != 0;
        tgt_ch_freq = (((*(data)).evt).csa_start).tgt_ch_freq;
        link_5g_bitmap = (0 as u32);
        link_5g_num = (0 as u32);
        use_non_force_update_cmd = ((1 as i32)) != 0;
        __qdf_trace_noop((((143 as i32)) as u32), ((b"csa from %d to %d wait_set_link %d\0".as_ptr()) as *const u8), (((*(data)).evt).csa_start).curr_ch_freq, (((*(data)).evt).csa_start).tgt_ch_freq, (((((*(data)).evt).csa_start).wait_set_link) as i32));
        if (((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) || ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
            return (0 as u32);
        }
        ml_vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(ml_vdev).is_null())) {
            break '__lbl_end;
        }
        ml_nlink_get_link_info(psoc, ml_vdev, (((1 as i32)) as u8), (((3 as u64)) as u8), (((&raw mut (ml_link_info))) as *mut ml_link_info), (((&raw mut (ml_freq_lst))) as *mut u32), (((&raw mut (ml_vdev_lst))) as *mut u8), (((&raw mut (ml_linkid_lst))) as *mut u8), (((&raw mut (ml_num_link))) as *mut u8), (((&raw mut (ml_link_bitmap))) as *mut u32));
        if ((((ml_num_link) as i32)) < ((2 as i32))) {
            break '__lbl_end;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((ml_num_link) as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (ml_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((255 as i32))) {
                    continue '__kf_loop_1;
                }
                if policy_mgr_vdev_is_force_inactive(psoc, (*((((&raw mut (ml_vdev_lst))) as *mut u8)).wrapping_offset((i) as isize))) {
                    continue '__kf_loop_1;
                }
                if (!(wlan_reg_is_24ghz_ch_freq((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))))) {
                    if policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize)), tgt_ch_freq) {
                        { let __old = force_inactive_num_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); force_inactive_num_bitmap = __nv; __nv };
                        { let __old = force_inactive_num; let __nv = (__old).wrapping_add(1); force_inactive_num = __nv; __old };
                        if (((*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize))) == (tgt_ch_freq)) {
                            csa_to_scc = ((1 as i32)) != 0;
                        }
                    }
                    { let __old = link_5g_bitmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (ml_linkid_lst))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); link_5g_bitmap = __nv; __nv };
                    (*((((&raw mut (ml_5g_freq_lst))) as *mut u32)).wrapping_offset((link_5g_num) as isize)) = (*((((&raw mut (ml_freq_lst))) as *mut u32)).wrapping_offset((i) as isize));
                    { let __old = link_5g_num; let __nv = (__old).wrapping_add(1); link_5g_num = __nv; __old };
                }
            }
        }
        if ((link_5g_num) < ((((2 as i32)) as u32))) {
            break '__lbl_end;
        }
        if ((((force_inactive_num) as i32)) > ((1 as i32))) {
            if (!(csa_to_scc)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Reject AP CSA to MCC chan of ML STA in same subband\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_end;
            }
            use_non_force_update_cmd = ((0 as i32)) != 0;
        }
        if (!(use_non_force_update_cmd)) {
            status = ml_nlink_emlsr_downgrade_handler(psoc, vdev, evt, data);
            break '__lbl_end;
        }
        old_emlsr_disable_req = ml_nlink_get_emlsr_mode_disable_req(psoc, ml_vdev);
        if (old_emlsr_disable_req) != 0 {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"emlsr is disabled already\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if ml_nlink_is_support_emlsr_with_freq(psoc, (((&raw mut (ml_5g_freq_lst))) as *mut u32), tgt_ch_freq) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"emlsr is allowed after CSA to %d, no need to disable\0".as_ptr()) as *const u8), tgt_ch_freq);
            break '__lbl_end;
        }
        if (!((((*(data)).evt).csa_start).wait_set_link)) {
            status = (((24 as i32)) as u32);
            break '__lbl_end;
        }
        old_emlsr_disable_req = ml_nlink_set_emlsr_mode_disable_req(psoc, ml_vdev, (((2 as i32)) as u32));
        if (old_emlsr_disable_req) != 0 {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"emlsr is disabled already\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = ml_nlink_update_non_force_disallow_bitmap(psoc, ml_vdev, evt, data, (((1 as i32)) as u32), (((16 as i32)) as u32));
        if ((status) == ((((24 as i32)) as u32))) {
            status = (0 as u32);
        }
    } // label: end
    if !(ml_vdev).is_null() {
        wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 5969
unsafe extern "C" fn ml_nlink_ap_csa_end_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut old_emlsr_disable_req: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        ml_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev %d csa result %d \0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((((*(data)).evt).csa_end).csa_failed) as i32));
        if (((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) || ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
            return (0 as u32);
        }
        ml_vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(ml_vdev).is_null())) {
            break '__lbl_end;
        }
        old_emlsr_disable_req = ml_nlink_clr_emlsr_mode_disable_req(psoc, ml_vdev, (((6 as i32)) as u32));
        if (((old_emlsr_disable_req) & ((((4 as i32)) as u32)))) != 0 {
            ml_nlink_set_emlsr_mode_disable_req(psoc, ml_vdev, (((64 as i32)) as u32));
        }
        if (((old_emlsr_disable_req) & ((((2 as i32)) as u32)))) != 0 {
            ml_nlink_set_emlsr_mode_disable_req(psoc, ml_vdev, (((32 as i32)) as u32));
        }
    } // label: end
    if !(ml_vdev).is_null() {
        wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 6022
unsafe extern "C" fn ml_nlink_nan_pre_enable_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        status = (0 as u32);
        ml_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        if (((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) || ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
            return (0 as u32);
        }
        ml_vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(ml_vdev).is_null())) {
            break '__lbl_end;
        }
        policy_mgr_wait_for_set_link_update(psoc);
        ml_nlink_set_emlsr_mode_disable_req(psoc, ml_vdev, (((128 as i32)) as u32));
    } // label: end
    if !(ml_vdev).is_null() {
        wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 6064
unsafe extern "C" fn ml_nlink_nan_post_disable_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut old_emlsr_disable_req: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        ml_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        if (((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) || ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
            return (0 as u32);
        }
        ml_vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(ml_vdev).is_null())) {
            break '__lbl_end;
        }
        old_emlsr_disable_req = ml_nlink_clr_emlsr_mode_disable_req(psoc, ml_vdev, (((128 as i32)) as u32));
    } // label: end
    if !(ml_vdev).is_null() {
        wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 6091
unsafe extern "C" fn ml_nlink_emlsr_opportunistic_timer_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut disable_req: u32 = 0 as u32;
    let mut req: set_link_req = core::mem::zeroed::<set_link_req>();
    '__lbl_end: {
        status = (0 as u32);
        ml_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc null\0".as_ptr()) as *const u8), ((b"ml_nlink_emlsr_opportunistic_timer_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) || ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
            return (0 as u32);
        }
        ml_vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(ml_vdev).is_null())) {
            break '__lbl_end;
        }
        disable_req = ml_nlink_get_emlsr_mode_disable_req(psoc, ml_vdev);
        if (((disable_req) & ((((!((225 as i32)))) as u32)))) != 0 {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"emlsr disabled by req 0x%x\0".as_ptr()) as *const u8), disable_req);
            break '__lbl_end;
        }
        disable_req = ml_nlink_clr_emlsr_mode_disable_req(psoc, ml_vdev, (((96 as i32)) as u32));
        if (((disable_req) & ((((64 as i32)) as u32)))) != 0 {
            qdf_mem_zero((((((&raw mut (req))) as *mut set_link_req)) as *mut core::ffi::c_void), (((20u64)) as u32));
            ml_nlink_update_force_link_request(psoc, ml_vdev, (((&raw mut (req))) as *mut set_link_req), (((1 as i32)) as u32));
            status = ml_nlink_state_change(psoc, (((1 as i32)) as u32), evt, data);
        } else {
            if (((((disable_req) & ((((32 as i32)) as u32)))) != 0) && ((!((((disable_req) & ((((1 as i32)) as u32)))) != 0)))) {
                status = ml_nlink_update_non_force_disallow_bitmap(psoc, ml_vdev, evt, data, (((1 as i32)) as u32), (0 as u32));
            }
        }
    } // label: end
    if !(ml_vdev).is_null() {
        wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 6154
unsafe extern "C" fn ml_nlink_check_stop_start_emlsr_timer(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut evt: u32, mut data: *mut ml_nlink_change_event) {
    let mut ml_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut old_emlsr_disable_req: u32 = 0 as u32;
    '__lbl_end: {
        ml_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        if (((!(policy_mgr_is_mlo_in_mode_emlsr(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) || ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
            return;
        }
        match ((evt) as i128) {
            2 | 3 | 4 | 5 | 8 | 9 | 7 => '__kf_sw_1: {
                if (!(mlo_is_mld_sta(vdev))) {
                    break '__kf_sw_1;
                }
                policy_mgr_stop_emlsr_opportunistic_timer(psoc);
                return;
            },
            0 | 1 | 6 | 10 | 12 | 13 | 14 | 15 | 11 | 21 | 22 | 23 | 24 | 25 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return;
            },
        }
        ml_vdev = ml_nlink_get_affect_ml_sta(psoc);
        if (!(!(ml_vdev).is_null())) {
            break '__lbl_end;
        }
        old_emlsr_disable_req = ml_nlink_get_emlsr_mode_disable_req(psoc, ml_vdev);
        if (((((old_emlsr_disable_req) & ((((511 as i32)) as u32)))) & ((((!((1 as i32)))) as u32)))) != 0 {
            policy_mgr_restart_emlsr_opportunistic_timer(psoc);
        }
    } // label: end
    if !(ml_vdev).is_null() {
        wlan_objmgr_vdev_release_ref(ml_vdev, (((90 as i32)) as u32));
    }
}

// source line 6218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_conn_change_notify(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut evt: u32, mut data: *mut ml_nlink_change_event) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mode: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    let mut curr_force_state: ml_link_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
    let mut is_set_link_in_progress: bool = policy_mgr_is_set_link_in_progress(psoc);
    let mut is_host_force: bool = false;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev %d %s(%d)\0".as_ptr()) as *const u8), ((vdev_id) as i32), link_evt_to_string(evt), evt);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((90 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev id %d \0".as_ptr()) as *const u8), ((b"ml_nlink_conn_change_notify\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    match ((evt) as i128) {
        0 => '__kf_sw_1: {
            if (((((*(data)).evt).link_switch).reason) == ((((4 as i32)) as u32))) {
                is_host_force = ((1 as i32)) != 0;
            } else {
                is_host_force = ((0 as i32)) != 0;
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"set_link_in_prog %d reason %d\0".as_ptr()) as *const u8), ((is_set_link_in_progress) as i32), (((*(data)).evt).link_switch).reason);
            if is_set_link_in_progress {
                if is_host_force {
                    status = (0 as u32);
                } else {
                    status = (((4 as i32)) as u32);
                }
                break '__kf_sw_1;
            } else {
                if is_host_force {
                    status = (((4 as i32)) as u32);
                    break '__kf_sw_1;
                }
            }
            ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (curr_force_state))) as *mut ml_link_force_state));
            if ((((((1 as i32)) << (((((((*(data)).evt).link_switch).new_ieee_link_id) as i32)) as u32))) & ((((curr_force_state).force_inactive_bitmap) as i32)))) != 0 {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"target link %d is force inactive, don't switch to it\0".as_ptr()) as *const u8), (((((*(data)).evt).link_switch).new_ieee_link_id) as i32));
                status = (((4 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = ml_nlink_swtich_dynamic_inactive_link(psoc, vdev);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ml_nlink_clr_requested_emlsr_mode(psoc, vdev);
            ml_nlink_clr_force_state(psoc, vdev);
            ml_nlink_clr_emlsr_mode_disable_req(psoc, vdev, (((511 as i32)) as u32));
            ml_nlink_reset_disallow_modes(psoc, vdev);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = ml_nlink_state_change_handler(psoc, vdev, (((1 as i32)) as u32), evt, data);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ml_nlink_clr_requested_emlsr_mode(psoc, vdev);
            ml_nlink_clr_force_state(psoc, vdev);
            ml_nlink_clr_emlsr_mode_disable_req(psoc, vdev, (((511 as i32)) as u32));
            ml_nlink_reset_disallow_modes(psoc, vdev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ml_nlink_init_disallow_modes(psoc, vdev);
            status = ml_nlink_undo_emlsr_downgrade_handler(psoc, vdev, evt, data);
            status = ml_nlink_state_change_handler(psoc, vdev, (((2 as i32)) as u32), evt, data);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ml_nlink_clr_requested_emlsr_mode(psoc, vdev);
            ml_nlink_clr_force_state(psoc, vdev);
            ml_nlink_clr_emlsr_mode_disable_req(psoc, vdev, (((511 as i32)) as u32));
            ml_nlink_reset_disallow_modes(psoc, vdev);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            status = ml_nlink_state_change_handler(psoc, vdev, (((2 as i32)) as u32), evt, data);
            break '__kf_sw_1;
        },
        4 | 10 => '__kf_sw_1: {
            status = ml_nlink_emlsr_downgrade_handler(psoc, vdev, evt, data);
            break '__kf_sw_1;
        },
        7 | 11 => '__kf_sw_1: {
            status = ml_nlink_undo_emlsr_downgrade_handler(psoc, vdev, evt, data);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if (!(policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)))) {
                status = ml_nlink_undo_emlsr_downgrade_handler(psoc, vdev, evt, data);
            }
            status = ml_nlink_state_change_handler(psoc, vdev, (((2 as i32)) as u32), evt, data);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            if policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)) {
                status = ml_nlink_undo_emlsr_downgrade_handler(psoc, vdev, evt, data);
            }
            status = ml_nlink_state_change_handler(psoc, vdev, (((2 as i32)) as u32), evt, data);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            status = ml_nlink_ap_csa_start_handler(psoc, vdev, evt, data);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            status = ml_nlink_ap_csa_end_handler(psoc, vdev, evt, data);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            status = ml_nlink_emlsr_opportunistic_timer_handler(psoc, vdev, evt, data);
            break '__kf_sw_1;
        },
        16 | 19 => '__kf_sw_1: {
            if ((((mode) == ((0 as u32)))) && (((((mlme_get_roam_state(psoc, vdev_id)) == ((((5 as i32)) as u32)))) || (((mlme_get_roam_state(psoc, vdev_id)) == ((((6 as i32)) as u32))))))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev id %d in roam sync\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__kf_sw_1;
            }
            status = ml_nlink_state_change_handler(psoc, vdev, (((1 as i32)) as u32), evt, data);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            status = ml_nlink_tdls_event_handler(psoc, vdev, evt, data);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            status = ml_nlink_vendor_cmd_handler(psoc, vdev, evt, data);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"NAN Pre-enable\0".as_ptr()) as *const u8));
            status = ml_nlink_nan_pre_enable_handler(psoc, vdev, evt, data);
            if (((0 as u32)) == (status)) {
                status = ml_nlink_state_change_handler(psoc, vdev, (((1 as i32)) as u32), evt, data);
            }
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            status = ml_nlink_state_change_handler(psoc, vdev, (((1 as i32)) as u32), evt, data);
            __qdf_trace_noop((((143 as i32)) as u32), ((b"NAN Post-enable\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            status = ml_nlink_nan_post_disable_handler(psoc, vdev, evt, data);
            status = ml_nlink_state_change_handler(psoc, vdev, (((2 as i32)) as u32), evt, data);
            __qdf_trace_noop((((143 as i32)) as u32), ((b"NAN Post-disable\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            if policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)) {
                status = ml_nlink_emlsr_downgrade_handler(psoc, vdev, evt, data);
            }
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            if policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)) {
                status = ml_nlink_undo_emlsr_downgrade_handler(psoc, vdev, evt, data);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    ml_nlink_check_stop_start_emlsr_timer(psoc, vdev, evt, data);
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    }
    return status;
}

// source line 6438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ml_nlink_vendor_command_set_link(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut link_control_mode: u32, mut reason: u32, mut mode: u32, mut link_num: u8, mut link_bitmap: u16, mut link_bitmap2: u16) -> u32 {
    let mut data: ml_nlink_change_event = core::mem::zeroed::<ml_nlink_change_event>();
    if (((((policy_mgr_is_emlsr_sta_concurrency_present(psoc)) as i32)) != 0) && ((!(wlan_mlme_is_aux_emlsr_support(psoc))))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"eMLSR concurrency not allow to set link\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (data))) as *mut ml_nlink_change_event)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (((data).evt).vendor).link_ctrl_mode = link_control_mode;
    (((data).evt).vendor).mode = mode;
    (((data).evt).vendor).reason = reason;
    (((data).evt).vendor).link_num = link_num;
    (((data).evt).vendor).link_bitmap = ((link_bitmap) as u32);
    (((data).evt).vendor).link_bitmap2 = ((link_bitmap2) as u32);
    return ml_nlink_conn_change_notify(psoc, vdev_id, (((18 as i32)) as u32), (((&raw mut (data))) as *mut ml_nlink_change_event));
}

// source line 6470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_get_curr_link_combination(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut link_info: mlo_link_info = core::mem::zeroed::<mlo_link_info>();
    let mut i: u8 = (0 as u8);
    let mut curr_link_comb: u8 = (0 as u8);
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            link_info = (*((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize));
            if qdf_is_macaddr_zero((((((&raw mut (link_info).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                break '__kf_loop_1;
            }
            if (!((link_info).is_link_active)) {
                continue '__kf_loop_1;
            }
            { let __old = curr_link_comb; let __nv = (__old | ((((((1 as i32)) << ((((i) as i32)) as u32))) as u8))); curr_link_comb = __nv; __nv };
        }
    }
    return curr_link_comb;
}

