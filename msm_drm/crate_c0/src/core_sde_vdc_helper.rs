// ===========================================================================
// LAYER 1: Module Core Logic — sde_vdc_helper
// Source: qcom/opensource/display-drivers/msm/sde_vdc_helper.c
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
    pub static mut sde_vdc_mppf_bpc_r_y: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((1 as i32)) as u8);
__init[6] = (((3 as i32)) as u8);
__init[7] = (((2 as i32)) as u8);
__init[8] = (((2 as i32)) as u8);
__init[9] = (((4 as i32)) as u8);
__init[10] = (((3 as i32)) as u8);
__init[11] = (((2 as i32)) as u8);
__init[12] = (((2 as i32)) as u8);
__init } };
    pub static mut sde_vdc_mppf_bpc_g_cb: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((2 as i32)) as u8);
__init[6] = (((2 as i32)) as u8);
__init[7] = (((2 as i32)) as u8);
__init[8] = (((1 as i32)) as u8);
__init[9] = (((3 as i32)) as u8);
__init[10] = (((2 as i32)) as u8);
__init[11] = (((2 as i32)) as u8);
__init[12] = (((2 as i32)) as u8);
__init } };
    pub static mut sde_vdc_mppf_bpc_b_cr: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((1 as i32)) as u8);
__init[6] = (((2 as i32)) as u8);
__init[7] = (((2 as i32)) as u8);
__init[8] = (((1 as i32)) as u8);
__init[9] = (((3 as i32)) as u8);
__init[10] = (((2 as i32)) as u8);
__init[11] = (((2 as i32)) as u8);
__init[12] = (((2 as i32)) as u8);
__init } };
    pub static mut sde_vdc_mppf_bpc_y: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((2 as i32)) as u8);
__init[6] = (0 as u8);
__init[7] = (0 as u8);
__init[8] = (0 as u8);
__init[9] = (0 as u8);
__init[10] = (0 as u8);
__init[11] = (0 as u8);
__init[12] = (0 as u8);
__init } };
    pub static mut sde_vdc_mppf_bpc_co: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((1 as i32)) as u8);
__init[6] = (0 as u8);
__init[7] = (0 as u8);
__init[8] = (0 as u8);
__init[9] = (0 as u8);
__init[10] = (0 as u8);
__init[11] = (0 as u8);
__init[12] = (0 as u8);
__init } };
    pub static mut sde_vdc_mppf_bpc_cg: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((1 as i32)) as u8);
__init[6] = (0 as u8);
__init[7] = (0 as u8);
__init[8] = (0 as u8);
__init[9] = (0 as u8);
__init[10] = (0 as u8);
__init[11] = (0 as u8);
__init[12] = (0 as u8);
__init } };
    pub static mut sde_vdc_flat_qp_vf_fbls: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((20 as i32)) as u8);
__init[1] = (((24 as i32)) as u8);
__init[2] = (((24 as i32)) as u8);
__init[3] = (((24 as i32)) as u8);
__init[4] = (((24 as i32)) as u8);
__init[5] = (((24 as i32)) as u8);
__init[6] = (((24 as i32)) as u8);
__init[7] = (((24 as i32)) as u8);
__init[8] = (((24 as i32)) as u8);
__init[9] = (((8 as i32)) as u8);
__init[10] = (((20 as i32)) as u8);
__init[11] = (((18 as i32)) as u8);
__init[12] = (((24 as i32)) as u8);
__init } };
    pub static mut sde_vdc_flat_qp_vf_nfbls: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((24 as i32)) as u8);
__init[1] = (((28 as i32)) as u8);
__init[2] = (((28 as i32)) as u8);
__init[3] = (((28 as i32)) as u8);
__init[4] = (((28 as i32)) as u8);
__init[5] = (((28 as i32)) as u8);
__init[6] = (((28 as i32)) as u8);
__init[7] = (((28 as i32)) as u8);
__init[8] = (((28 as i32)) as u8);
__init[9] = (((16 as i32)) as u8);
__init[10] = (((24 as i32)) as u8);
__init[11] = (((20 as i32)) as u8);
__init[12] = (((28 as i32)) as u8);
__init } };
    pub static mut sde_vdc_flat_qp_sf_fbls: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((24 as i32)) as u8);
__init[1] = (((28 as i32)) as u8);
__init[2] = (((28 as i32)) as u8);
__init[3] = (((28 as i32)) as u8);
__init[4] = (((28 as i32)) as u8);
__init[5] = (((28 as i32)) as u8);
__init[6] = (((28 as i32)) as u8);
__init[7] = (((28 as i32)) as u8);
__init[8] = (((28 as i32)) as u8);
__init[9] = (((16 as i32)) as u8);
__init[10] = (((24 as i32)) as u8);
__init[11] = (((20 as i32)) as u8);
__init[12] = (((28 as i32)) as u8);
__init } };
    pub static mut sde_vdc_flat_qp_sf_nbls: [u8; 13] = unsafe { { let mut __init: [u8; 13] = core::mem::zeroed();
__init[0] = (((28 as i32)) as u8);
__init[1] = (((40 as i32)) as u8);
__init[2] = (((32 as i32)) as u8);
__init[3] = (((28 as i32)) as u8);
__init[4] = (((32 as i32)) as u8);
__init[5] = (((28 as i32)) as u8);
__init[6] = (((36 as i32)) as u8);
__init[7] = (((36 as i32)) as u8);
__init[8] = (((36 as i32)) as u8);
__init[9] = (((16 as i32)) as u8);
__init[10] = (((24 as i32)) as u8);
__init[11] = (((24 as i32)) as u8);
__init[12] = (((28 as i32)) as u8);
__init } };
    pub static mut sde_vdc_flat_qp_lut: [[u16; 8]; 13] = unsafe { { let mut __init: [[u16; 8]; 13] = core::mem::zeroed();
__init[0][0] = (((20 as i32)) as u16);
__init[0][1] = (((20 as i32)) as u16);
__init[0][2] = (((24 as i32)) as u16);
__init[0][3] = (((24 as i32)) as u16);
__init[0][4] = (((28 as i32)) as u16);
__init[0][5] = (((32 as i32)) as u16);
__init[0][6] = (((36 as i32)) as u16);
__init[0][7] = (((40 as i32)) as u16);
__init[1][0] = (((24 as i32)) as u16);
__init[1][1] = (((24 as i32)) as u16);
__init[1][2] = (((28 as i32)) as u16);
__init[1][3] = (((32 as i32)) as u16);
__init[1][4] = (((36 as i32)) as u16);
__init[1][5] = (((40 as i32)) as u16);
__init[1][6] = (((40 as i32)) as u16);
__init[1][7] = (((40 as i32)) as u16);
__init[2][0] = (((24 as i32)) as u16);
__init[2][1] = (((24 as i32)) as u16);
__init[2][2] = (((28 as i32)) as u16);
__init[2][3] = (((32 as i32)) as u16);
__init[2][4] = (((32 as i32)) as u16);
__init[2][5] = (((36 as i32)) as u16);
__init[2][6] = (((36 as i32)) as u16);
__init[2][7] = (((36 as i32)) as u16);
__init[3][0] = (((20 as i32)) as u16);
__init[3][1] = (((24 as i32)) as u16);
__init[3][2] = (((28 as i32)) as u16);
__init[3][3] = (((28 as i32)) as u16);
__init[3][4] = (((32 as i32)) as u16);
__init[3][5] = (((36 as i32)) as u16);
__init[3][6] = (((40 as i32)) as u16);
__init[3][7] = (((44 as i32)) as u16);
__init[4][0] = (((20 as i32)) as u16);
__init[4][1] = (((24 as i32)) as u16);
__init[4][2] = (((28 as i32)) as u16);
__init[4][3] = (((32 as i32)) as u16);
__init[4][4] = (((32 as i32)) as u16);
__init[4][5] = (((36 as i32)) as u16);
__init[4][6] = (((36 as i32)) as u16);
__init[4][7] = (((40 as i32)) as u16);
__init[5][0] = (((24 as i32)) as u16);
__init[5][1] = (((28 as i32)) as u16);
__init[5][2] = (((32 as i32)) as u16);
__init[5][3] = (((32 as i32)) as u16);
__init[5][4] = (((36 as i32)) as u16);
__init[5][5] = (((40 as i32)) as u16);
__init[5][6] = (((40 as i32)) as u16);
__init[5][7] = (((40 as i32)) as u16);
__init[6][0] = (((24 as i32)) as u16);
__init[6][1] = (((28 as i32)) as u16);
__init[6][2] = (((32 as i32)) as u16);
__init[6][3] = (((34 as i32)) as u16);
__init[6][4] = (((36 as i32)) as u16);
__init[6][5] = (((38 as i32)) as u16);
__init[6][6] = (((40 as i32)) as u16);
__init[6][7] = (((40 as i32)) as u16);
__init[7][0] = (((24 as i32)) as u16);
__init[7][1] = (((28 as i32)) as u16);
__init[7][2] = (((32 as i32)) as u16);
__init[7][3] = (((36 as i32)) as u16);
__init[7][4] = (((40 as i32)) as u16);
__init[7][5] = (((42 as i32)) as u16);
__init[7][6] = (((44 as i32)) as u16);
__init[7][7] = (((44 as i32)) as u16);
__init[8][0] = (((24 as i32)) as u16);
__init[8][1] = (((28 as i32)) as u16);
__init[8][2] = (((32 as i32)) as u16);
__init[8][3] = (((36 as i32)) as u16);
__init[8][4] = (((40 as i32)) as u16);
__init[8][5] = (((42 as i32)) as u16);
__init[8][6] = (((44 as i32)) as u16);
__init[8][7] = (((44 as i32)) as u16);
__init[9][0] = (0 as u16);
__init[9][1] = (((8 as i32)) as u16);
__init[9][2] = (((10 as i32)) as u16);
__init[9][3] = (((12 as i32)) as u16);
__init[9][4] = (((14 as i32)) as u16);
__init[9][5] = (((16 as i32)) as u16);
__init[9][6] = (((18 as i32)) as u16);
__init[9][7] = (((20 as i32)) as u16);
__init[10][0] = (((12 as i32)) as u16);
__init[10][1] = (((16 as i32)) as u16);
__init[10][2] = (((20 as i32)) as u16);
__init[10][3] = (((20 as i32)) as u16);
__init[10][4] = (((20 as i32)) as u16);
__init[10][5] = (((24 as i32)) as u16);
__init[10][6] = (((24 as i32)) as u16);
__init[10][7] = (((28 as i32)) as u16);
__init[11][0] = (((16 as i32)) as u16);
__init[11][1] = (((18 as i32)) as u16);
__init[11][2] = (((20 as i32)) as u16);
__init[11][3] = (((22 as i32)) as u16);
__init[11][4] = (((24 as i32)) as u16);
__init[11][5] = (((26 as i32)) as u16);
__init[11][6] = (((28 as i32)) as u16);
__init[11][7] = (((28 as i32)) as u16);
__init[12][0] = (((20 as i32)) as u16);
__init[12][1] = (((22 as i32)) as u16);
__init[12][2] = (((24 as i32)) as u16);
__init[12][3] = (((26 as i32)) as u16);
__init[12][4] = (((28 as i32)) as u16);
__init[12][5] = (((28 as i32)) as u16);
__init[12][6] = (((32 as i32)) as u16);
__init[12][7] = (((32 as i32)) as u16);
__init } };
    pub static mut sde_vdc_max_qp_lut: [[u16; 8]; 13] = unsafe { { let mut __init: [[u16; 8]; 13] = core::mem::zeroed();
__init[0][0] = (((28 as i32)) as u16);
__init[0][1] = (((28 as i32)) as u16);
__init[0][2] = (((32 as i32)) as u16);
__init[0][3] = (((32 as i32)) as u16);
__init[0][4] = (((36 as i32)) as u16);
__init[0][5] = (((42 as i32)) as u16);
__init[0][6] = (((42 as i32)) as u16);
__init[0][7] = (((48 as i32)) as u16);
__init[1][0] = (((32 as i32)) as u16);
__init[1][1] = (((32 as i32)) as u16);
__init[1][2] = (((36 as i32)) as u16);
__init[1][3] = (((40 as i32)) as u16);
__init[1][4] = (((44 as i32)) as u16);
__init[1][5] = (((48 as i32)) as u16);
__init[1][6] = (((48 as i32)) as u16);
__init[1][7] = (((52 as i32)) as u16);
__init[2][0] = (((32 as i32)) as u16);
__init[2][1] = (((32 as i32)) as u16);
__init[2][2] = (((36 as i32)) as u16);
__init[2][3] = (((36 as i32)) as u16);
__init[2][4] = (((36 as i32)) as u16);
__init[2][5] = (((40 as i32)) as u16);
__init[2][6] = (((44 as i32)) as u16);
__init[2][7] = (((48 as i32)) as u16);
__init[3][0] = (((24 as i32)) as u16);
__init[3][1] = (((28 as i32)) as u16);
__init[3][2] = (((32 as i32)) as u16);
__init[3][3] = (((32 as i32)) as u16);
__init[3][4] = (((36 as i32)) as u16);
__init[3][5] = (((40 as i32)) as u16);
__init[3][6] = (((44 as i32)) as u16);
__init[3][7] = (((48 as i32)) as u16);
__init[4][0] = (((28 as i32)) as u16);
__init[4][1] = (((28 as i32)) as u16);
__init[4][2] = (((32 as i32)) as u16);
__init[4][3] = (((32 as i32)) as u16);
__init[4][4] = (((36 as i32)) as u16);
__init[4][5] = (((42 as i32)) as u16);
__init[4][6] = (((42 as i32)) as u16);
__init[4][7] = (((48 as i32)) as u16);
__init[5][0] = (((28 as i32)) as u16);
__init[5][1] = (((32 as i32)) as u16);
__init[5][2] = (((36 as i32)) as u16);
__init[5][3] = (((40 as i32)) as u16);
__init[5][4] = (((44 as i32)) as u16);
__init[5][5] = (((44 as i32)) as u16);
__init[5][6] = (((46 as i32)) as u16);
__init[5][7] = (((52 as i32)) as u16);
__init[6][0] = (((32 as i32)) as u16);
__init[6][1] = (((32 as i32)) as u16);
__init[6][2] = (((36 as i32)) as u16);
__init[6][3] = (((40 as i32)) as u16);
__init[6][4] = (((40 as i32)) as u16);
__init[6][5] = (((44 as i32)) as u16);
__init[6][6] = (((48 as i32)) as u16);
__init[6][7] = (((48 as i32)) as u16);
__init[7][0] = (((32 as i32)) as u16);
__init[7][1] = (((32 as i32)) as u16);
__init[7][2] = (((36 as i32)) as u16);
__init[7][3] = (((40 as i32)) as u16);
__init[7][4] = (((44 as i32)) as u16);
__init[7][5] = (((48 as i32)) as u16);
__init[7][6] = (((50 as i32)) as u16);
__init[7][7] = (((52 as i32)) as u16);
__init[8][0] = (((32 as i32)) as u16);
__init[8][1] = (((32 as i32)) as u16);
__init[8][2] = (((36 as i32)) as u16);
__init[8][3] = (((40 as i32)) as u16);
__init[8][4] = (((44 as i32)) as u16);
__init[8][5] = (((48 as i32)) as u16);
__init[8][6] = (((50 as i32)) as u16);
__init[8][7] = (((52 as i32)) as u16);
__init[9][0] = (((8 as i32)) as u16);
__init[9][1] = (((12 as i32)) as u16);
__init[9][2] = (((12 as i32)) as u16);
__init[9][3] = (((16 as i32)) as u16);
__init[9][4] = (((20 as i32)) as u16);
__init[9][5] = (((24 as i32)) as u16);
__init[9][6] = (((28 as i32)) as u16);
__init[9][7] = (((28 as i32)) as u16);
__init[10][0] = (((18 as i32)) as u16);
__init[10][1] = (((20 as i32)) as u16);
__init[10][2] = (((22 as i32)) as u16);
__init[10][3] = (((24 as i32)) as u16);
__init[10][4] = (((28 as i32)) as u16);
__init[10][5] = (((30 as i32)) as u16);
__init[10][6] = (((32 as i32)) as u16);
__init[10][7] = (((40 as i32)) as u16);
__init[11][0] = (((18 as i32)) as u16);
__init[11][1] = (((20 as i32)) as u16);
__init[11][2] = (((22 as i32)) as u16);
__init[11][3] = (((24 as i32)) as u16);
__init[11][4] = (((28 as i32)) as u16);
__init[11][5] = (((30 as i32)) as u16);
__init[11][6] = (((32 as i32)) as u16);
__init[11][7] = (((40 as i32)) as u16);
__init[12][0] = (((20 as i32)) as u16);
__init[12][1] = (((20 as i32)) as u16);
__init[12][2] = (((24 as i32)) as u16);
__init[12][3] = (((24 as i32)) as u16);
__init[12][4] = (((28 as i32)) as u16);
__init[12][5] = (((28 as i32)) as u16);
__init[12][6] = (((32 as i32)) as u16);
__init[12][7] = (((36 as i32)) as u16);
__init } };
    pub static mut sde_vdc_tar_del_lut: [[u16; 16]; 13] = unsafe { { let mut __init: [[u16; 16]; 13] = core::mem::zeroed();
__init[0][0] = (((128 as i32)) as u16);
__init[0][1] = (((117 as i32)) as u16);
__init[0][2] = (((107 as i32)) as u16);
__init[0][3] = (((96 as i32)) as u16);
__init[0][4] = (((85 as i32)) as u16);
__init[0][5] = (((75 as i32)) as u16);
__init[0][6] = (((64 as i32)) as u16);
__init[0][7] = (((53 as i32)) as u16);
__init[0][8] = (((43 as i32)) as u16);
__init[0][9] = (((32 as i32)) as u16);
__init[0][10] = (((24 as i32)) as u16);
__init[0][11] = (((11 as i32)) as u16);
__init[0][12] = (0 as u16);
__init[0][13] = (0 as u16);
__init[0][14] = (0 as u16);
__init[0][15] = (0 as u16);
__init[1][0] = (((96 as i32)) as u16);
__init[1][1] = (((88 as i32)) as u16);
__init[1][2] = (((80 as i32)) as u16);
__init[1][3] = (((72 as i32)) as u16);
__init[1][4] = (((64 as i32)) as u16);
__init[1][5] = (((56 as i32)) as u16);
__init[1][6] = (((48 as i32)) as u16);
__init[1][7] = (((40 as i32)) as u16);
__init[1][8] = (((32 as i32)) as u16);
__init[1][9] = (((24 as i32)) as u16);
__init[1][10] = (((16 as i32)) as u16);
__init[1][11] = (((8 as i32)) as u16);
__init[1][12] = (0 as u16);
__init[1][13] = (0 as u16);
__init[1][14] = (0 as u16);
__init[1][15] = (0 as u16);
__init[2][0] = (((160 as i32)) as u16);
__init[2][1] = (((147 as i32)) as u16);
__init[2][2] = (((133 as i32)) as u16);
__init[2][3] = (((120 as i32)) as u16);
__init[2][4] = (((107 as i32)) as u16);
__init[2][5] = (((93 as i32)) as u16);
__init[2][6] = (((80 as i32)) as u16);
__init[2][7] = (((67 as i32)) as u16);
__init[2][8] = (((53 as i32)) as u16);
__init[2][9] = (((40 as i32)) as u16);
__init[2][10] = (((27 as i32)) as u16);
__init[2][11] = (((13 as i32)) as u16);
__init[2][12] = (0 as u16);
__init[2][13] = (0 as u16);
__init[2][14] = (0 as u16);
__init[2][15] = (0 as u16);
__init[3][0] = (((128 as i32)) as u16);
__init[3][1] = (((117 as i32)) as u16);
__init[3][2] = (((107 as i32)) as u16);
__init[3][3] = (((96 as i32)) as u16);
__init[3][4] = (((85 as i32)) as u16);
__init[3][5] = (((75 as i32)) as u16);
__init[3][6] = (((64 as i32)) as u16);
__init[3][7] = (((53 as i32)) as u16);
__init[3][8] = (((43 as i32)) as u16);
__init[3][9] = (((32 as i32)) as u16);
__init[3][10] = (((21 as i32)) as u16);
__init[3][11] = (((11 as i32)) as u16);
__init[3][12] = (0 as u16);
__init[3][13] = (0 as u16);
__init[3][14] = (0 as u16);
__init[3][15] = (0 as u16);
__init[4][0] = (((112 as i32)) as u16);
__init[4][1] = (((103 as i32)) as u16);
__init[4][2] = (((93 as i32)) as u16);
__init[4][3] = (((84 as i32)) as u16);
__init[4][4] = (((75 as i32)) as u16);
__init[4][5] = (((95 as i32)) as u16);
__init[4][6] = (((56 as i32)) as u16);
__init[4][7] = (((47 as i32)) as u16);
__init[4][8] = (((37 as i32)) as u16);
__init[4][9] = (((28 as i32)) as u16);
__init[4][10] = (((19 as i32)) as u16);
__init[4][11] = (((9 as i32)) as u16);
__init[4][12] = (0 as u16);
__init[4][13] = (0 as u16);
__init[4][14] = (0 as u16);
__init[4][15] = (0 as u16);
__init[5][0] = (((96 as i32)) as u16);
__init[5][1] = (((88 as i32)) as u16);
__init[5][2] = (((80 as i32)) as u16);
__init[5][3] = (((72 as i32)) as u16);
__init[5][4] = (((64 as i32)) as u16);
__init[5][5] = (((56 as i32)) as u16);
__init[5][6] = (((48 as i32)) as u16);
__init[5][7] = (((40 as i32)) as u16);
__init[5][8] = (((32 as i32)) as u16);
__init[5][9] = (((24 as i32)) as u16);
__init[5][10] = (((16 as i32)) as u16);
__init[5][11] = (((8 as i32)) as u16);
__init[5][12] = (0 as u16);
__init[5][13] = (0 as u16);
__init[5][14] = (0 as u16);
__init[5][15] = (0 as u16);
__init[6][0] = (((96 as i32)) as u16);
__init[6][1] = (((88 as i32)) as u16);
__init[6][2] = (((80 as i32)) as u16);
__init[6][3] = (((72 as i32)) as u16);
__init[6][4] = (((64 as i32)) as u16);
__init[6][5] = (((56 as i32)) as u16);
__init[6][6] = (((48 as i32)) as u16);
__init[6][7] = (((40 as i32)) as u16);
__init[6][8] = (((32 as i32)) as u16);
__init[6][9] = (((24 as i32)) as u16);
__init[6][10] = (((16 as i32)) as u16);
__init[6][11] = (((8 as i32)) as u16);
__init[6][12] = (0 as u16);
__init[6][13] = (0 as u16);
__init[6][14] = (0 as u16);
__init[6][15] = (0 as u16);
__init[7][0] = (((80 as i32)) as u16);
__init[7][1] = (((73 as i32)) as u16);
__init[7][2] = (((67 as i32)) as u16);
__init[7][3] = (((60 as i32)) as u16);
__init[7][4] = (((53 as i32)) as u16);
__init[7][5] = (((47 as i32)) as u16);
__init[7][6] = (((40 as i32)) as u16);
__init[7][7] = (((33 as i32)) as u16);
__init[7][8] = (((27 as i32)) as u16);
__init[7][9] = (((20 as i32)) as u16);
__init[7][10] = (((13 as i32)) as u16);
__init[7][11] = (((7 as i32)) as u16);
__init[7][12] = (0 as u16);
__init[7][13] = (0 as u16);
__init[7][14] = (0 as u16);
__init[7][15] = (0 as u16);
__init[8][0] = (((76 as i32)) as u16);
__init[8][1] = (((70 as i32)) as u16);
__init[8][2] = (((63 as i32)) as u16);
__init[8][3] = (((57 as i32)) as u16);
__init[8][4] = (((51 as i32)) as u16);
__init[8][5] = (((44 as i32)) as u16);
__init[8][6] = (((38 as i32)) as u16);
__init[8][7] = (((32 as i32)) as u16);
__init[8][8] = (((25 as i32)) as u16);
__init[8][9] = (((19 as i32)) as u16);
__init[8][10] = (((13 as i32)) as u16);
__init[8][11] = (((6 as i32)) as u16);
__init[8][12] = (0 as u16);
__init[8][13] = (0 as u16);
__init[8][14] = (0 as u16);
__init[8][15] = (0 as u16);
__init[9][0] = (((128 as i32)) as u16);
__init[9][1] = (((117 as i32)) as u16);
__init[9][2] = (((107 as i32)) as u16);
__init[9][3] = (((96 as i32)) as u16);
__init[9][4] = (((85 as i32)) as u16);
__init[9][5] = (((75 as i32)) as u16);
__init[9][6] = (((64 as i32)) as u16);
__init[9][7] = (((53 as i32)) as u16);
__init[9][8] = (((43 as i32)) as u16);
__init[9][9] = (((32 as i32)) as u16);
__init[9][10] = (((21 as i32)) as u16);
__init[9][11] = (((11 as i32)) as u16);
__init[9][12] = (0 as u16);
__init[9][13] = (0 as u16);
__init[9][14] = (0 as u16);
__init[9][15] = (0 as u16);
__init[10][0] = (((96 as i32)) as u16);
__init[10][1] = (((88 as i32)) as u16);
__init[10][2] = (((80 as i32)) as u16);
__init[10][3] = (((72 as i32)) as u16);
__init[10][4] = (((64 as i32)) as u16);
__init[10][5] = (((56 as i32)) as u16);
__init[10][6] = (((48 as i32)) as u16);
__init[10][7] = (((40 as i32)) as u16);
__init[10][8] = (((32 as i32)) as u16);
__init[10][9] = (((24 as i32)) as u16);
__init[10][10] = (((16 as i32)) as u16);
__init[10][11] = (((8 as i32)) as u16);
__init[10][12] = (0 as u16);
__init[10][13] = (0 as u16);
__init[10][14] = (0 as u16);
__init[10][15] = (0 as u16);
__init[11][0] = (((88 as i32)) as u16);
__init[11][1] = (((81 as i32)) as u16);
__init[11][2] = (((73 as i32)) as u16);
__init[11][3] = (((66 as i32)) as u16);
__init[11][4] = (((59 as i32)) as u16);
__init[11][5] = (((51 as i32)) as u16);
__init[11][6] = (((44 as i32)) as u16);
__init[11][7] = (((37 as i32)) as u16);
__init[11][8] = (((29 as i32)) as u16);
__init[11][9] = (((22 as i32)) as u16);
__init[11][10] = (((15 as i32)) as u16);
__init[11][11] = (((7 as i32)) as u16);
__init[11][12] = (0 as u16);
__init[11][13] = (0 as u16);
__init[11][14] = (0 as u16);
__init[11][15] = (0 as u16);
__init[12][0] = (((80 as i32)) as u16);
__init[12][1] = (((73 as i32)) as u16);
__init[12][2] = (((67 as i32)) as u16);
__init[12][3] = (((60 as i32)) as u16);
__init[12][4] = (((53 as i32)) as u16);
__init[12][5] = (((47 as i32)) as u16);
__init[12][6] = (((40 as i32)) as u16);
__init[12][7] = (((33 as i32)) as u16);
__init[12][8] = (((27 as i32)) as u16);
__init[12][9] = (((20 as i32)) as u16);
__init[12][10] = (((13 as i32)) as u16);
__init[12][11] = (((7 as i32)) as u16);
__init[12][12] = (0 as u16);
__init[12][13] = (0 as u16);
__init[12][14] = (0 as u16);
__init[12][15] = (0 as u16);
__init } };
    pub static mut sde_vdc_lbda_brate_lut: [[u16; 16]; 13] = unsafe { { let mut __init: [[u16; 16]; 13] = core::mem::zeroed();
__init[0][0] = (((4 as i32)) as u16);
__init[0][1] = (((6 as i32)) as u16);
__init[0][2] = (((10 as i32)) as u16);
__init[0][3] = (((16 as i32)) as u16);
__init[0][4] = (((25 as i32)) as u16);
__init[0][5] = (((40 as i32)) as u16);
__init[0][6] = (((64 as i32)) as u16);
__init[0][7] = (((102 as i32)) as u16);
__init[0][8] = (((161 as i32)) as u16);
__init[0][9] = (((256 as i32)) as u16);
__init[0][10] = (((406 as i32)) as u16);
__init[0][11] = (((645 as i32)) as u16);
__init[0][12] = (((1024 as i32)) as u16);
__init[0][13] = (((1625 as i32)) as u16);
__init[0][14] = (((2580 as i32)) as u16);
__init[0][15] = (((4095 as i32)) as u16);
__init[1][0] = (((8 as i32)) as u16);
__init[1][1] = (((12 as i32)) as u16);
__init[1][2] = (((18 as i32)) as u16);
__init[1][3] = (((28 as i32)) as u16);
__init[1][4] = (((42 as i32)) as u16);
__init[1][5] = (((64 as i32)) as u16);
__init[1][6] = (((97 as i32)) as u16);
__init[1][7] = (((147 as i32)) as u16);
__init[1][8] = (((223 as i32)) as u16);
__init[1][9] = (((338 as i32)) as u16);
__init[1][10] = (((512 as i32)) as u16);
__init[1][11] = (((776 as i32)) as u16);
__init[1][12] = (((1176 as i32)) as u16);
__init[1][13] = (((1782 as i32)) as u16);
__init[1][14] = (((2702 as i32)) as u16);
__init[1][15] = (((4095 as i32)) as u16);
__init[2][0] = (((16 as i32)) as u16);
__init[2][1] = (((23 as i32)) as u16);
__init[2][2] = (((34 as i32)) as u16);
__init[2][3] = (((48 as i32)) as u16);
__init[2][4] = (((70 as i32)) as u16);
__init[2][5] = (((102 as i32)) as u16);
__init[2][6] = (((147 as i32)) as u16);
__init[2][7] = (((213 as i32)) as u16);
__init[2][8] = (((308 as i32)) as u16);
__init[2][9] = (((446 as i32)) as u16);
__init[2][10] = (((645 as i32)) as u16);
__init[2][11] = (((933 as i32)) as u16);
__init[2][12] = (((1351 as i32)) as u16);
__init[2][13] = (((1955 as i32)) as u16);
__init[2][14] = (((2829 as i32)) as u16);
__init[2][15] = (((4095 as i32)) as u16);
__init[3][0] = (((8 as i32)) as u16);
__init[3][1] = (((12 as i32)) as u16);
__init[3][2] = (((18 as i32)) as u16);
__init[3][3] = (((28 as i32)) as u16);
__init[3][4] = (((42 as i32)) as u16);
__init[3][5] = (((64 as i32)) as u16);
__init[3][6] = (((97 as i32)) as u16);
__init[3][7] = (((147 as i32)) as u16);
__init[3][8] = (((223 as i32)) as u16);
__init[3][9] = (((338 as i32)) as u16);
__init[3][10] = (((512 as i32)) as u16);
__init[3][11] = (((776 as i32)) as u16);
__init[3][12] = (((1176 as i32)) as u16);
__init[3][13] = (((1782 as i32)) as u16);
__init[3][14] = (((2702 as i32)) as u16);
__init[3][15] = (((4095 as i32)) as u16);
__init[4][0] = (((32 as i32)) as u16);
__init[4][1] = (((44 as i32)) as u16);
__init[4][2] = (((61 as i32)) as u16);
__init[4][3] = (((84 as i32)) as u16);
__init[4][4] = (((117 as i32)) as u16);
__init[4][5] = (((161 as i32)) as u16);
__init[4][6] = (((223 as i32)) as u16);
__init[4][7] = (((308 as i32)) as u16);
__init[4][8] = (((425 as i32)) as u16);
__init[4][9] = (((588 as i32)) as u16);
__init[4][10] = (((813 as i32)) as u16);
__init[4][11] = (((1123 as i32)) as u16);
__init[4][12] = (((1552 as i32)) as u16);
__init[4][13] = (((2144 as i32)) as u16);
__init[4][14] = (((2963 as i32)) as u16);
__init[4][15] = (((4095 as i32)) as u16);
__init[5][0] = (((64 as i32)) as u16);
__init[5][1] = (((84 as i32)) as u16);
__init[5][2] = (((111 as i32)) as u16);
__init[5][3] = (((147 as i32)) as u16);
__init[5][4] = (((194 as i32)) as u16);
__init[5][5] = (((256 as i32)) as u16);
__init[5][6] = (((338 as i32)) as u16);
__init[5][7] = (((446 as i32)) as u16);
__init[5][8] = (((588 as i32)) as u16);
__init[5][9] = (((776 as i32)) as u16);
__init[5][10] = (((1024 as i32)) as u16);
__init[5][11] = (((1351 as i32)) as u16);
__init[5][12] = (((1782 as i32)) as u16);
__init[5][13] = (((2352 as i32)) as u16);
__init[5][14] = (((3103 as i32)) as u16);
__init[5][15] = (((4095 as i32)) as u16);
__init[6][0] = (((1 as i32)) as u16);
__init[6][1] = (((2 as i32)) as u16);
__init[6][2] = (((3 as i32)) as u16);
__init[6][3] = (((5 as i32)) as u16);
__init[6][4] = (((9 as i32)) as u16);
__init[6][5] = (((16 as i32)) as u16);
__init[6][6] = (((28 as i32)) as u16);
__init[6][7] = (((48 as i32)) as u16);
__init[6][8] = (((84 as i32)) as u16);
__init[6][9] = (((147 as i32)) as u16);
__init[6][10] = (((256 as i32)) as u16);
__init[6][11] = (((446 as i32)) as u16);
__init[6][12] = (((776 as i32)) as u16);
__init[6][13] = (((1351 as i32)) as u16);
__init[6][14] = (((2352 as i32)) as u16);
__init[6][15] = (((4095 as i32)) as u16);
__init[7][0] = (((4 as i32)) as u16);
__init[7][1] = (((6 as i32)) as u16);
__init[7][2] = (((10 as i32)) as u16);
__init[7][3] = (((16 as i32)) as u16);
__init[7][4] = (((25 as i32)) as u16);
__init[7][5] = (((40 as i32)) as u16);
__init[7][6] = (((64 as i32)) as u16);
__init[7][7] = (((102 as i32)) as u16);
__init[7][8] = (((161 as i32)) as u16);
__init[7][9] = (((256 as i32)) as u16);
__init[7][10] = (((406 as i32)) as u16);
__init[7][11] = (((645 as i32)) as u16);
__init[7][12] = (((1024 as i32)) as u16);
__init[7][13] = (((1625 as i32)) as u16);
__init[7][14] = (((2580 as i32)) as u16);
__init[7][15] = (((4095 as i32)) as u16);
__init[8][0] = (((4 as i32)) as u16);
__init[8][1] = (((6 as i32)) as u16);
__init[8][2] = (((10 as i32)) as u16);
__init[8][3] = (((16 as i32)) as u16);
__init[8][4] = (((25 as i32)) as u16);
__init[8][5] = (((40 as i32)) as u16);
__init[8][6] = (((64 as i32)) as u16);
__init[8][7] = (((102 as i32)) as u16);
__init[8][8] = (((161 as i32)) as u16);
__init[8][9] = (((256 as i32)) as u16);
__init[8][10] = (((406 as i32)) as u16);
__init[8][11] = (((645 as i32)) as u16);
__init[8][12] = (((1024 as i32)) as u16);
__init[8][13] = (((1625 as i32)) as u16);
__init[8][14] = (((2580 as i32)) as u16);
__init[8][15] = (((4095 as i32)) as u16);
__init[9][0] = (((1 as i32)) as u16);
__init[9][1] = (((2 as i32)) as u16);
__init[9][2] = (((3 as i32)) as u16);
__init[9][3] = (((5 as i32)) as u16);
__init[9][4] = (((9 as i32)) as u16);
__init[9][5] = (((16 as i32)) as u16);
__init[9][6] = (((28 as i32)) as u16);
__init[9][7] = (((48 as i32)) as u16);
__init[9][8] = (((84 as i32)) as u16);
__init[9][9] = (((147 as i32)) as u16);
__init[9][10] = (((256 as i32)) as u16);
__init[9][11] = (((446 as i32)) as u16);
__init[9][12] = (((776 as i32)) as u16);
__init[9][13] = (((1351 as i32)) as u16);
__init[9][14] = (((2352 as i32)) as u16);
__init[9][15] = (((4095 as i32)) as u16);
__init[10][0] = (((1 as i32)) as u16);
__init[10][1] = (((2 as i32)) as u16);
__init[10][2] = (((3 as i32)) as u16);
__init[10][3] = (((5 as i32)) as u16);
__init[10][4] = (((9 as i32)) as u16);
__init[10][5] = (((16 as i32)) as u16);
__init[10][6] = (((28 as i32)) as u16);
__init[10][7] = (((48 as i32)) as u16);
__init[10][8] = (((84 as i32)) as u16);
__init[10][9] = (((147 as i32)) as u16);
__init[10][10] = (((256 as i32)) as u16);
__init[10][11] = (((446 as i32)) as u16);
__init[10][12] = (((776 as i32)) as u16);
__init[10][13] = (((1351 as i32)) as u16);
__init[10][14] = (((2352 as i32)) as u16);
__init[10][15] = (((4095 as i32)) as u16);
__init[11][0] = (((1 as i32)) as u16);
__init[11][1] = (((2 as i32)) as u16);
__init[11][2] = (((3 as i32)) as u16);
__init[11][3] = (((5 as i32)) as u16);
__init[11][4] = (((9 as i32)) as u16);
__init[11][5] = (((16 as i32)) as u16);
__init[11][6] = (((28 as i32)) as u16);
__init[11][7] = (((48 as i32)) as u16);
__init[11][8] = (((84 as i32)) as u16);
__init[11][9] = (((147 as i32)) as u16);
__init[11][10] = (((256 as i32)) as u16);
__init[11][11] = (((446 as i32)) as u16);
__init[11][12] = (((776 as i32)) as u16);
__init[11][13] = (((1351 as i32)) as u16);
__init[11][14] = (((2352 as i32)) as u16);
__init[11][15] = (((4095 as i32)) as u16);
__init[12][0] = (((1 as i32)) as u16);
__init[12][1] = (((2 as i32)) as u16);
__init[12][2] = (((3 as i32)) as u16);
__init[12][3] = (((5 as i32)) as u16);
__init[12][4] = (((9 as i32)) as u16);
__init[12][5] = (((16 as i32)) as u16);
__init[12][6] = (((28 as i32)) as u16);
__init[12][7] = (((48 as i32)) as u16);
__init[12][8] = (((84 as i32)) as u16);
__init[12][9] = (((147 as i32)) as u16);
__init[12][10] = (((256 as i32)) as u16);
__init[12][11] = (((446 as i32)) as u16);
__init[12][12] = (((776 as i32)) as u16);
__init[12][13] = (((1351 as i32)) as u16);
__init[12][14] = (((2352 as i32)) as u16);
__init[12][15] = (((4095 as i32)) as u16);
__init } };
    pub static mut sde_vdc_lbda_bf_lut: [[u16; 16]; 13] = unsafe { { let mut __init: [[u16; 16]; 13] = core::mem::zeroed();
__init[0][0] = (((1 as i32)) as u16);
__init[0][1] = (((1 as i32)) as u16);
__init[0][2] = (((2 as i32)) as u16);
__init[0][3] = (((3 as i32)) as u16);
__init[0][4] = (((4 as i32)) as u16);
__init[0][5] = (((6 as i32)) as u16);
__init[0][6] = (((9 as i32)) as u16);
__init[0][7] = (((13 as i32)) as u16);
__init[0][8] = (((19 as i32)) as u16);
__init[0][9] = (((28 as i32)) as u16);
__init[0][10] = (((40 as i32)) as u16);
__init[0][11] = (((58 as i32)) as u16);
__init[0][12] = (((84 as i32)) as u16);
__init[0][13] = (((122 as i32)) as u16);
__init[0][14] = (((176 as i32)) as u16);
__init[0][15] = (((255 as i32)) as u16);
__init[1][0] = (((1 as i32)) as u16);
__init[1][1] = (((1 as i32)) as u16);
__init[1][2] = (((2 as i32)) as u16);
__init[1][3] = (((3 as i32)) as u16);
__init[1][4] = (((4 as i32)) as u16);
__init[1][5] = (((6 as i32)) as u16);
__init[1][6] = (((9 as i32)) as u16);
__init[1][7] = (((13 as i32)) as u16);
__init[1][8] = (((19 as i32)) as u16);
__init[1][9] = (((28 as i32)) as u16);
__init[1][10] = (((40 as i32)) as u16);
__init[1][11] = (((58 as i32)) as u16);
__init[1][12] = (((84 as i32)) as u16);
__init[1][13] = (((122 as i32)) as u16);
__init[1][14] = (((176 as i32)) as u16);
__init[1][15] = (((255 as i32)) as u16);
__init[2][0] = (((1 as i32)) as u16);
__init[2][1] = (((1 as i32)) as u16);
__init[2][2] = (((2 as i32)) as u16);
__init[2][3] = (((3 as i32)) as u16);
__init[2][4] = (((4 as i32)) as u16);
__init[2][5] = (((6 as i32)) as u16);
__init[2][6] = (((9 as i32)) as u16);
__init[2][7] = (((13 as i32)) as u16);
__init[2][8] = (((19 as i32)) as u16);
__init[2][9] = (((28 as i32)) as u16);
__init[2][10] = (((40 as i32)) as u16);
__init[2][11] = (((58 as i32)) as u16);
__init[2][12] = (((84 as i32)) as u16);
__init[2][13] = (((122 as i32)) as u16);
__init[2][14] = (((176 as i32)) as u16);
__init[2][15] = (((255 as i32)) as u16);
__init[3][0] = (((1 as i32)) as u16);
__init[3][1] = (((1 as i32)) as u16);
__init[3][2] = (((2 as i32)) as u16);
__init[3][3] = (((3 as i32)) as u16);
__init[3][4] = (((4 as i32)) as u16);
__init[3][5] = (((6 as i32)) as u16);
__init[3][6] = (((9 as i32)) as u16);
__init[3][7] = (((13 as i32)) as u16);
__init[3][8] = (((19 as i32)) as u16);
__init[3][9] = (((28 as i32)) as u16);
__init[3][10] = (((40 as i32)) as u16);
__init[3][11] = (((58 as i32)) as u16);
__init[3][12] = (((84 as i32)) as u16);
__init[3][13] = (((122 as i32)) as u16);
__init[3][14] = (((176 as i32)) as u16);
__init[3][15] = (((255 as i32)) as u16);
__init[4][0] = (((4 as i32)) as u16);
__init[4][1] = (((5 as i32)) as u16);
__init[4][2] = (((7 as i32)) as u16);
__init[4][3] = (((9 as i32)) as u16);
__init[4][4] = (((12 as i32)) as u16);
__init[4][5] = (((16 as i32)) as u16);
__init[4][6] = (((21 as i32)) as u16);
__init[4][7] = (((28 as i32)) as u16);
__init[4][8] = (((37 as i32)) as u16);
__init[4][9] = (((48 as i32)) as u16);
__init[4][10] = (((64 as i32)) as u16);
__init[4][11] = (((84 as i32)) as u16);
__init[4][12] = (((111 as i32)) as u16);
__init[4][13] = (((146 as i32)) as u16);
__init[4][14] = (((193 as i32)) as u16);
__init[4][15] = (((255 as i32)) as u16);
__init[5][0] = (((1 as i32)) as u16);
__init[5][1] = (((1 as i32)) as u16);
__init[5][2] = (((1 as i32)) as u16);
__init[5][3] = (((2 as i32)) as u16);
__init[5][4] = (((3 as i32)) as u16);
__init[5][5] = (((4 as i32)) as u16);
__init[5][6] = (((6 as i32)) as u16);
__init[5][7] = (((9 as i32)) as u16);
__init[5][8] = (((14 as i32)) as u16);
__init[5][9] = (((21 as i32)) as u16);
__init[5][10] = (((32 as i32)) as u16);
__init[5][11] = (((48 as i32)) as u16);
__init[5][12] = (((73 as i32)) as u16);
__init[5][13] = (((111 as i32)) as u16);
__init[5][14] = (((168 as i32)) as u16);
__init[5][15] = (((255 as i32)) as u16);
__init[6][0] = (((1 as i32)) as u16);
__init[6][1] = (((1 as i32)) as u16);
__init[6][2] = (((1 as i32)) as u16);
__init[6][3] = (((1 as i32)) as u16);
__init[6][4] = (((2 as i32)) as u16);
__init[6][5] = (((3 as i32)) as u16);
__init[6][6] = (((4 as i32)) as u16);
__init[6][7] = (((6 as i32)) as u16);
__init[6][8] = (((10 as i32)) as u16);
__init[6][9] = (((16 as i32)) as u16);
__init[6][10] = (((25 as i32)) as u16);
__init[6][11] = (((40 as i32)) as u16);
__init[6][12] = (((64 as i32)) as u16);
__init[6][13] = (((101 as i32)) as u16);
__init[6][14] = (((161 as i32)) as u16);
__init[6][15] = (((255 as i32)) as u16);
__init[7][0] = (((1 as i32)) as u16);
__init[7][1] = (((1 as i32)) as u16);
__init[7][2] = (((1 as i32)) as u16);
__init[7][3] = (((1 as i32)) as u16);
__init[7][4] = (((2 as i32)) as u16);
__init[7][5] = (((3 as i32)) as u16);
__init[7][6] = (((4 as i32)) as u16);
__init[7][7] = (((6 as i32)) as u16);
__init[7][8] = (((10 as i32)) as u16);
__init[7][9] = (((16 as i32)) as u16);
__init[7][10] = (((25 as i32)) as u16);
__init[7][11] = (((40 as i32)) as u16);
__init[7][12] = (((64 as i32)) as u16);
__init[7][13] = (((101 as i32)) as u16);
__init[7][14] = (((161 as i32)) as u16);
__init[7][15] = (((255 as i32)) as u16);
__init[8][0] = (((1 as i32)) as u16);
__init[8][1] = (((1 as i32)) as u16);
__init[8][2] = (((1 as i32)) as u16);
__init[8][3] = (((1 as i32)) as u16);
__init[8][4] = (((2 as i32)) as u16);
__init[8][5] = (((3 as i32)) as u16);
__init[8][6] = (((4 as i32)) as u16);
__init[8][7] = (((6 as i32)) as u16);
__init[8][8] = (((10 as i32)) as u16);
__init[8][9] = (((16 as i32)) as u16);
__init[8][10] = (((25 as i32)) as u16);
__init[8][11] = (((40 as i32)) as u16);
__init[8][12] = (((64 as i32)) as u16);
__init[8][13] = (((101 as i32)) as u16);
__init[8][14] = (((161 as i32)) as u16);
__init[8][15] = (((255 as i32)) as u16);
__init[9][0] = (((1 as i32)) as u16);
__init[9][1] = (((1 as i32)) as u16);
__init[9][2] = (((1 as i32)) as u16);
__init[9][3] = (((1 as i32)) as u16);
__init[9][4] = (((2 as i32)) as u16);
__init[9][5] = (((3 as i32)) as u16);
__init[9][6] = (((4 as i32)) as u16);
__init[9][7] = (((6 as i32)) as u16);
__init[9][8] = (((10 as i32)) as u16);
__init[9][9] = (((16 as i32)) as u16);
__init[9][10] = (((25 as i32)) as u16);
__init[9][11] = (((40 as i32)) as u16);
__init[9][12] = (((64 as i32)) as u16);
__init[9][13] = (((101 as i32)) as u16);
__init[9][14] = (((161 as i32)) as u16);
__init[9][15] = (((255 as i32)) as u16);
__init[10][0] = (((1 as i32)) as u16);
__init[10][1] = (((1 as i32)) as u16);
__init[10][2] = (((1 as i32)) as u16);
__init[10][3] = (((1 as i32)) as u16);
__init[10][4] = (((2 as i32)) as u16);
__init[10][5] = (((3 as i32)) as u16);
__init[10][6] = (((4 as i32)) as u16);
__init[10][7] = (((6 as i32)) as u16);
__init[10][8] = (((10 as i32)) as u16);
__init[10][9] = (((16 as i32)) as u16);
__init[10][10] = (((25 as i32)) as u16);
__init[10][11] = (((40 as i32)) as u16);
__init[10][12] = (((64 as i32)) as u16);
__init[10][13] = (((101 as i32)) as u16);
__init[10][14] = (((161 as i32)) as u16);
__init[10][15] = (((255 as i32)) as u16);
__init[11][0] = (((1 as i32)) as u16);
__init[11][1] = (((1 as i32)) as u16);
__init[11][2] = (((1 as i32)) as u16);
__init[11][3] = (((1 as i32)) as u16);
__init[11][4] = (((2 as i32)) as u16);
__init[11][5] = (((3 as i32)) as u16);
__init[11][6] = (((4 as i32)) as u16);
__init[11][7] = (((6 as i32)) as u16);
__init[11][8] = (((10 as i32)) as u16);
__init[11][9] = (((16 as i32)) as u16);
__init[11][10] = (((25 as i32)) as u16);
__init[11][11] = (((40 as i32)) as u16);
__init[11][12] = (((64 as i32)) as u16);
__init[11][13] = (((101 as i32)) as u16);
__init[11][14] = (((161 as i32)) as u16);
__init[11][15] = (((255 as i32)) as u16);
__init[12][0] = (((1 as i32)) as u16);
__init[12][1] = (((1 as i32)) as u16);
__init[12][2] = (((1 as i32)) as u16);
__init[12][3] = (((1 as i32)) as u16);
__init[12][4] = (((2 as i32)) as u16);
__init[12][5] = (((3 as i32)) as u16);
__init[12][6] = (((4 as i32)) as u16);
__init[12][7] = (((6 as i32)) as u16);
__init[12][8] = (((10 as i32)) as u16);
__init[12][9] = (((16 as i32)) as u16);
__init[12][10] = (((25 as i32)) as u16);
__init[12][11] = (((40 as i32)) as u16);
__init[12][12] = (((64 as i32)) as u16);
__init[12][13] = (((101 as i32)) as u16);
__init[12][14] = (((161 as i32)) as u16);
__init[12][15] = (((255 as i32)) as u16);
__init } };
}
use __globals::sde_vdc_mppf_bpc_r_y;
use __globals::sde_vdc_mppf_bpc_g_cb;
use __globals::sde_vdc_mppf_bpc_b_cr;
use __globals::sde_vdc_mppf_bpc_y;
use __globals::sde_vdc_mppf_bpc_co;
use __globals::sde_vdc_mppf_bpc_cg;
use __globals::sde_vdc_flat_qp_vf_fbls;
use __globals::sde_vdc_flat_qp_vf_nfbls;
use __globals::sde_vdc_flat_qp_sf_fbls;
use __globals::sde_vdc_flat_qp_sf_nbls;
use __globals::sde_vdc_flat_qp_lut;
use __globals::sde_vdc_max_qp_lut;
use __globals::sde_vdc_tar_del_lut;
use __globals::sde_vdc_lbda_brate_lut;
use __globals::sde_vdc_lbda_bf_lut;

// source line 144
unsafe extern "C" fn _get_vdc_profile_index(mut vdc_info: *mut msm_display_vdc_info) -> i32 {
    let mut bpp: i32 = 0 as i32;
    let mut bpc: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    bpp = (((((*(vdc_info)).bits_per_pixel) as i32)) >> (((4 as i32)) as u32));
    bpc = (((*(vdc_info)).bits_per_component) as i32);
    if (((((*(vdc_info)).chroma_format) as i32)) == ((0 as i32))) {
        if ((((bpc) == ((8 as i32)))) && (((bpp) == ((8 as i32))))) {
            return (0 as i32);
        } else {
            if ((((bpc) == ((8 as i32)))) && (((bpp) == ((6 as i32))))) {
                return (1 as i32);
            } else {
                if ((((bpc) == ((10 as i32)))) && (((bpp) == ((10 as i32))))) {
                    return (2 as i32);
                } else {
                    if ((((bpc) == ((10 as i32)))) && (((bpp) == ((10 as i32))))) {
                        return (2 as i32);
                    } else {
                        if ((((bpc) == ((10 as i32)))) && (((bpp) == ((8 as i32))))) {
                            return (3 as i32);
                        } else {
                            if ((((bpc) == ((10 as i32)))) && (((bpp) == ((7 as i32))))) {
                                return (4 as i32);
                            } else {
                                if ((((bpc) == ((10 as i32)))) && (((bpp) == ((6 as i32))))) {
                                    return (5 as i32);
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        if (((((*(vdc_info)).chroma_format) as i32)) == ((1 as i32))) {
            if ((((bpc) == ((8 as i32)))) && (((bpp) == ((6 as i32))))) {
                return (6 as i32);
            } else {
                if ((((bpc) == ((8 as i32)))) && (((bpp) == ((5 as i32))))) {
                    return (7 as i32);
                } else {
                    if ((((bpc) == ((10 as i32)))) && (((bpp) == ((8 as i32))))) {
                        return (9 as i32);
                    } else {
                        if ((((bpc) == ((10 as i32)))) && (((bpp) == ((6 as i32))))) {
                            return (10 as i32);
                        } else {
                            if ((((bpc) == ((10 as i32)))) && (((bpp) == ((5 as i32))))) {
                                return (12 as i32);
                            }
                        }
                    }
                }
            }
        }
    }
    { {
}
_printk(((b"\x013unsupported bpc:%d, bpp:%d\n\0".as_ptr()) as *const u8), bpc, bpp) };
    return rc;
}

// source line 185
unsafe extern "C" fn sde_vdc_dump_lut_params(mut vdc_info: *mut msm_display_vdc_info) {
    let mut i: i32 = 0 as i32;
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_3; }
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_4; }
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_5; }
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_6; }
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_7; }
            (0 as i32);
        }
    }
}

// source line 229
unsafe extern "C" fn sde_vdc_dump_core_params(mut vdc_info: *mut msm_display_vdc_info) {
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
}

// source line 303
unsafe extern "C" fn sde_vdc_dump_ext_core_params(mut vdc_info: *mut msm_display_vdc_info) {
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
}

// source line 361
unsafe extern "C" fn sde_vdc_populate_lut_params(mut vdc_info: *mut msm_display_vdc_info) -> i32 {
    let mut bpp: i32 = 0 as i32;
    let mut bpc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut profile_idx: i32 = 0 as i32;
    let mut x_0: i32 = 0 as i32;
    let mut x_1: i32 = 0 as i32;
    let mut lambda: i32 = 0 as i32;
    let mut idx_mod: i32 = 0 as i32;
    let mut x_0_idx: i32 = 0 as i32;
    let mut x_1_idx: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    bpp = (((((*(vdc_info)).bits_per_pixel) as i32)) >> (((4 as i32)) as u32));
    bpc = (((*(vdc_info)).bits_per_component) as i32);
    profile_idx = _get_vdc_profile_index(vdc_info);
    if ((profile_idx) == (((22 as i32)).wrapping_neg())) {
        { {
}
_printk(((b"\x013no matching profile found\n\0".as_ptr()) as *const u8)) };
        return profile_idx;
    }
    (*(vdc_info)).mppf_bpc_r_y = (*((((&raw mut (sde_vdc_mppf_bpc_r_y))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    (*(vdc_info)).mppf_bpc_g_cb = (*((((&raw mut (sde_vdc_mppf_bpc_g_cb))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    (*(vdc_info)).mppf_bpc_b_cr = (*((((&raw mut (sde_vdc_mppf_bpc_b_cr))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    (*(vdc_info)).mppf_bpc_y = (*((((&raw mut (sde_vdc_mppf_bpc_y))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    (*(vdc_info)).mppf_bpc_co = (*((((&raw mut (sde_vdc_mppf_bpc_co))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    (*(vdc_info)).mppf_bpc_cg = (*((((&raw mut (sde_vdc_mppf_bpc_cg))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    (*(vdc_info)).flatqp_vf_fbls = (*((((&raw mut (sde_vdc_flat_qp_vf_fbls))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    (*(vdc_info)).flatqp_vf_nbls = (*((((&raw mut (sde_vdc_flat_qp_vf_nfbls))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    (*(vdc_info)).flatqp_sw_fbls = (*((((&raw mut (sde_vdc_flat_qp_sf_fbls))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    (*(vdc_info)).flatqp_sw_nbls = (*((((&raw mut (sde_vdc_flat_qp_sf_nbls))) as *mut u8)).wrapping_offset((profile_idx) as isize));
    idx = profile_idx;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(vdc_info)).flatness_qp_lut)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (sde_vdc_flat_qp_lut))) as *mut [u16; 8])).wrapping_offset((idx) as isize))) as *mut u16)).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(vdc_info)).max_qp_lut)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (sde_vdc_max_qp_lut))) as *mut [u16; 8])).wrapping_offset((idx) as isize))) as *mut u16)).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_3; }
            (*((((&raw mut (*(vdc_info)).tar_del_lut)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (sde_vdc_tar_del_lut))) as *mut [u16; 16])).wrapping_offset((idx) as isize))) as *mut u16)).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_4; }
            (*((((&raw mut (*(vdc_info)).lbda_brate_lut)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (sde_vdc_lbda_brate_lut))) as *mut [u16; 16])).wrapping_offset((idx) as isize))) as *mut u16)).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_5; }
            (*((((&raw mut (*(vdc_info)).lbda_bf_lut)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (sde_vdc_lbda_bf_lut))) as *mut [u16; 16])).wrapping_offset((idx) as isize))) as *mut u16)).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_6; }
            idx_mod = ((i) & ((3 as i32)));
            x_0_idx = ((i) >> (((2 as i32)) as u32));
            if ((x_0_idx) > ((15 as i32))) {
                x_0_idx = (15 as i32);
            }
            x_1_idx = ((((i) >> (((2 as i32)) as u32))).wrapping_add((1 as i32)));
            if ((x_1_idx) > ((15 as i32))) {
                x_1_idx = (15 as i32);
            }
            x_0 = (((*((((&raw mut (*(vdc_info)).lbda_brate_lut)) as *mut u16)).wrapping_offset((x_0_idx) as isize))) as i32);
            x_1 = (((*((((&raw mut (*(vdc_info)).lbda_brate_lut)) as *mut u16)).wrapping_offset((x_1_idx) as isize))) as i32);
            lambda = (((((((((((4 as i32)).wrapping_sub(idx_mod))).wrapping_mul(x_0))).wrapping_add(((idx_mod).wrapping_mul(x_1))))).wrapping_add((2 as i32)))) >> (((2 as i32)) as u32));
            (*((((&raw mut (*(vdc_info)).lbda_brate_lut_interp)) as *mut u16)).wrapping_offset((i) as isize)) = ((lambda) as u16);
            x_0 = (((*((((&raw mut (*(vdc_info)).lbda_bf_lut)) as *mut u16)).wrapping_offset((x_0_idx) as isize))) as i32);
            x_1 = (((*((((&raw mut (*(vdc_info)).lbda_bf_lut)) as *mut u16)).wrapping_offset((x_1_idx) as isize))) as i32);
            lambda = (((((((((((4 as i32)).wrapping_sub(idx_mod))).wrapping_mul(x_0))).wrapping_add(((idx_mod).wrapping_mul(x_1))))).wrapping_add((2 as i32)))) >> (((2 as i32)) as u32));
            (*((((&raw mut (*(vdc_info)).lbda_bf_lut_interp)) as *mut u16)).wrapping_offset((i) as isize)) = ((lambda) as u16);
        }
    }
    sde_vdc_dump_lut_params(vdc_info);
    return (0 as i32);
}

// source line 434
unsafe extern "C" fn sde_vdc_populate_core_params(mut vdc_info: *mut msm_display_vdc_info, mut intf_width: i32) -> i32 {
    let mut bpp: u16 = 0 as u16;
    let mut bpc: u16 = 0 as u16;
    let mut bpp_codec: u32 = 0 as u32;
    let mut temp: u64 = 0 as u64;
    let mut diff: u64 = 0 as u64;
    if (!(!(vdc_info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!(((*(vdc_info)).slice_width) != 0))) || ((!(((*(vdc_info)).slice_height) != 0))))) || (((intf_width) < ((*(vdc_info)).slice_width)))) {
        { {
}
_printk(((b"\x013invalid input, intf_width=%d slice_width=%d\n\0".as_ptr()) as *const u8), intf_width, (*(vdc_info)).slice_width) };
        return ((22 as i32)).wrapping_neg();
    }
    bpp = (((((((*(vdc_info)).bits_per_pixel) as i32)) >> (((4 as i32)) as u32))) as u16);
    bpp_codec = (((((16 as i32)).wrapping_mul(((bpp) as i32)))) as u32);
    bpc = (((*(vdc_info)).bits_per_component) as u16);
    (*(vdc_info)).num_of_active_ss = (({ let __a: i32 = intf_width; let __b: i32 = (*(vdc_info)).slice_width; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    temp = (((((((*(vdc_info)).slice_width) as u32)).wrapping_mul(bpp_codec))) as u64);
    { let __old = temp; let __nv = __old.wrapping_add((((15 as i32)) as u64)); temp = __nv; __nv };
    { let __old = temp; let __nv = (__old >> (((4 as i32)) as u32)); temp = __nv; __nv };
    { let __old = temp; let __nv = __old.wrapping_add((((7 as i32)) as u64)); temp = __nv; __nv };
    { let __old = temp; let __nv = (__old >> (((3 as i32)) as u32)); temp = __nv; __nv };
    (*(vdc_info)).chunk_size = ((temp) as u16);
    (*(vdc_info)).chunk_size_bits = ((((temp).wrapping_mul((((8 as i32)) as u64)))) as u16);
    (*(vdc_info)).slice_num_px = (((((*(vdc_info)).slice_width).wrapping_mul((*(vdc_info)).slice_height))) as u32);
    if (((*(vdc_info)).slice_num_px) < ((((4096 as i32)) as u32))) {
        { {
}
_printk(((b"\x013insufficient slice_num_px:%d\n\0".as_ptr()) as *const u8), (*(vdc_info)).slice_num_px) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(vdc_info)).avg_block_bits = ((bpp_codec) as u16);
    temp = (((((16 as i32)).wrapping_mul((((*(vdc_info)).chunk_size) as i32)))) as u64);
    { let __old = temp; let __nv = __old.wrapping_sub((((((((((((*(vdc_info)).slice_width).wrapping_mul((2 as i32)))) as u32)).wrapping_mul(bpp_codec))) >> (((4 as i32)) as u32))) as u64)); temp = __nv; __nv };
    (*(vdc_info)).per_chunk_pad_bits = ((temp) as u16);
    (*(vdc_info)).tot_pad_bits = (((((((((*(vdc_info)).avg_block_bits) as i32)).wrapping_add((((*(vdc_info)).per_chunk_pad_bits) as i32)))).wrapping_sub((8 as i32)))) as u16);
    (*(vdc_info)).rc_stuffing_bits = (({ let __a: i32 = (((((*(vdc_info)).tot_pad_bits) as i32)).wrapping_add((8 as i32))); let __b: i32 = (9 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*(vdc_info)).slice_num_bits = (((((((8 as i32)).wrapping_mul((((*(vdc_info)).chunk_size) as i32)))).wrapping_mul((*(vdc_info)).slice_height))) as u64);
    temp = (((((16 as i32)).wrapping_mul((((*(vdc_info)).chunk_size) as i32)))) as u64);
    (*(vdc_info)).chunk_adj_bits = ((((temp).wrapping_sub((((((((((((2 as i32)).wrapping_mul((*(vdc_info)).slice_width))) as u32)).wrapping_mul(bpp_codec))) >> (((4 as i32)) as u32))) as u64)))) as u16);
    if (((*(vdc_info)).slice_width) <= ((720 as i32))) {
        (*(vdc_info)).rc_buf_init_size_temp = (((4096 as i32)) as u16);
    } else {
        if (((*(vdc_info)).slice_width) <= ((2048 as i32))) {
            (*(vdc_info)).rc_buf_init_size_temp = (((8192 as i32)) as u16);
        } else {
            (*(vdc_info)).rc_buf_init_size_temp = (((10752 as i32)) as u16);
        }
    }
    (*(vdc_info)).init_tx_delay_temp = (({ let __a: i32 = (((*(vdc_info)).rc_buf_init_size_temp) as i32); let __b: i32 = (((*(vdc_info)).avg_block_bits) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    temp = (((((((((((*(vdc_info)).init_tx_delay_temp) as i32)).wrapping_mul((16 as i32)))) as u32)).wrapping_mul(bpp_codec))) as u64);
    (*(vdc_info)).rc_buffer_init_size = ((((temp) >> (((4 as i32)) as u32))) as u16);
    (*(vdc_info)).rc_init_tx_delay = (({ let __a: i32 = (((*(vdc_info)).rc_buffer_init_size) as i32); let __b: i32 = (((*(vdc_info)).avg_block_bits) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*(vdc_info)).rc_init_tx_delay_px_times = (((((((*(vdc_info)).rc_init_tx_delay) as i32)).wrapping_mul((16 as i32)))) as u16);
    temp = (((((2 as i32)).wrapping_mul((((*(vdc_info)).rc_buffer_init_size) as i32)))) as u64);
    temp = ((temp).wrapping_add((((((((2 as i32)).wrapping_mul((*(vdc_info)).slice_width))).wrapping_mul((2 as i32)))) as u64)));
    (*(vdc_info)).rc_buffer_max_size = ((temp) as u16);
    (*(vdc_info)).rc_tar_rate_scale_temp_a = ((((__ilog2_u32((*(vdc_info)).slice_num_px)).wrapping_add((1 as i32)))) as u16);
    (*(vdc_info)).rc_tar_rate_scale_temp_b = ((__ilog2_u32((*(vdc_info)).slice_num_px)) as u16);
    (*(vdc_info)).rc_tar_rate_scale = (((((1 as i32)).wrapping_add((((*(vdc_info)).rc_tar_rate_scale_temp_a) as i32)))) as u16);
    (*(vdc_info)).rc_target_rate_threshold = (((((1 as i32)) << (((((((*(vdc_info)).rc_tar_rate_scale) as i32)).wrapping_sub((1 as i32)))) as u32))) as u32);
    if (((((*(vdc_info)).chroma_format) as i32)) == ((0 as i32))) {
        (*(vdc_info)).chroma_samples = (((16 as i32)) as u8);
    } else {
        if (((((*(vdc_info)).chroma_format) as i32)) == ((1 as i32))) {
            (*(vdc_info)).chroma_samples = (((8 as i32)) as u8);
        } else {
            (*(vdc_info)).chroma_samples = (((4 as i32)) as u8);
        }
    }
    temp = (((((((2 as i32)).wrapping_mul((((*(vdc_info)).chroma_samples) as i32)))).wrapping_add((16 as i32)))) as u64);
    (*(vdc_info)).block_max_bits = ((((((temp).wrapping_mul(((bpc) as u64)))).wrapping_add((((7 as i32)) as u64)))) as u16);
    temp = (((4096 as i32)) as u64);
    { let __old = temp; let __nv = __old.wrapping_add((((((((*(vdc_info)).block_max_bits) as i32)) >> (((1 as i32)) as u32))) as u64)); temp = __nv; __nv };
    { let __old = temp; let __nv = { let __b: u64 = (((*(vdc_info)).block_max_bits) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; temp = __nv; __nv };
    (*(vdc_info)).rc_lambda_bitrate_scale = ((temp) as u16);
    temp = (((1048576 as i32)) as u64);
    { let __old = temp; let __nv = { let __b: u64 = (((*(vdc_info)).rc_buffer_max_size) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; temp = __nv; __nv };
    (*(vdc_info)).rc_buffer_fullness_scale = ((temp) as u16);
    (*(vdc_info)).rc_fullness_offset_thresh = (({ let __a: i32 = (*(vdc_info)).slice_height; let __b: i32 = (6 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    temp = (((((*(vdc_info)).slice_width) >> (((3 as i32)) as u32))) as u64);
    temp = ((temp).wrapping_mul((((*(vdc_info)).rc_fullness_offset_thresh) as u64)));
    (*(vdc_info)).ramp_blocks = ((temp) as u16);
    temp = (((((((*(vdc_info)).rc_buffer_max_size) as i32)).wrapping_sub((((*(vdc_info)).rc_buffer_init_size) as i32)))) as u64);
    temp = ((temp) << (((16 as i32)) as u32));
    (*(vdc_info)).ramp_bits = temp;
    temp = div_u64((*(vdc_info)).ramp_bits, (((if ((((*(vdc_info)).ramp_blocks) as i32)) != 0 { (((*(vdc_info)).ramp_blocks) as i32) } else { (1 as i32) })) as u32));
    (*(vdc_info)).rc_fullness_offset_slope = ((temp) as u32);
    temp = (((254 as i32)) as u64);
    (*(vdc_info)).num_extra_mux_bits_init = ((((temp).wrapping_mul((((4 as i32)) as u64)))) as u16);
    temp = (((*(vdc_info)).slice_num_bits).wrapping_sub((((*(vdc_info)).num_extra_mux_bits_init) as u64)));
    if (({ let __a: u64 = temp; let __b: u64 = (((128 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u64))) {
        (*(vdc_info)).extra_crop_bits = (0 as u16);
    } else {
        diff = (((*(vdc_info)).slice_num_bits).wrapping_sub((((*(vdc_info)).num_extra_mux_bits_init) as u64)));
        (*(vdc_info)).extra_crop_bits = (((((((128 as i32)) as u64)).wrapping_sub({ let __a: u64 = diff; let __b: u64 = (((128 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))) as u16);
    }
    (*(vdc_info)).num_extra_mux_bits = (((((((*(vdc_info)).num_extra_mux_bits_init) as i32)).wrapping_sub((((*(vdc_info)).extra_crop_bits) as i32)))) as u16);
    (*(vdc_info)).mppf_bits_comp_0 = (((((16 as i32)).wrapping_mul((((*(vdc_info)).mppf_bpc_r_y) as i32)))) as u16);
    (*(vdc_info)).mppf_bits_comp_1 = (((((((*(vdc_info)).chroma_samples) as i32)).wrapping_mul((((*(vdc_info)).mppf_bpc_g_cb) as i32)))) as u16);
    (*(vdc_info)).mppf_bits_comp_2 = (((((((*(vdc_info)).chroma_samples) as i32)).wrapping_mul((((*(vdc_info)).mppf_bpc_b_cr) as i32)))) as u16);
    (*(vdc_info)).min_block_bits = (((((((((8 as i32)).wrapping_add((((*(vdc_info)).mppf_bits_comp_0) as i32)))).wrapping_add((((*(vdc_info)).mppf_bits_comp_1) as i32)))).wrapping_add((((*(vdc_info)).mppf_bits_comp_2) as i32)))) as u16);
    sde_vdc_dump_core_params(vdc_info);
    return (0 as i32);
}

// source line 585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vdc_intf_prog_params(mut vdc_info: *mut msm_display_vdc_info, mut intf_width: i32) {
    let mut slice_per_pkt: i32 = 0 as i32;
    let mut slice_per_intf: i32 = 0 as i32;
    let mut bytes_in_slice: i32 = 0 as i32;
    let mut total_bytes_per_intf: i32 = 0 as i32;
    let mut bpp: u16 = 0 as u16;
    slice_per_pkt = (*(vdc_info)).slice_per_pkt;
    slice_per_intf = { let __a: i32 = ((((intf_width).wrapping_add((*(vdc_info)).slice_width))).wrapping_sub((1 as i32))); let __b: i32 = (*(vdc_info)).slice_width; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    if ((slice_per_pkt) > (slice_per_intf)) {
        slice_per_pkt = (1 as i32);
    }
    bpp = (((((((*(vdc_info)).bits_per_pixel) as i32)) >> (((4 as i32)) as u32))) as u16);
    bytes_in_slice = { let __a: i32 = (((((((*(vdc_info)).slice_width).wrapping_mul(((bpp) as i32)))).wrapping_add((8 as i32)))).wrapping_sub((1 as i32))); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    total_bytes_per_intf = ((bytes_in_slice).wrapping_mul(slice_per_intf));
    (*(vdc_info)).eol_byte_num = { let __a: i32 = total_bytes_per_intf; let __b: i32 = (3 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    (*(vdc_info)).pclk_per_line = { let __a: i32 = ((((total_bytes_per_intf).wrapping_add((3 as i32)))).wrapping_sub((1 as i32))); let __b: i32 = (3 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    (*(vdc_info)).bytes_in_slice = bytes_in_slice;
    (*(vdc_info)).bytes_per_pkt = ((bytes_in_slice).wrapping_mul(slice_per_pkt));
    (*(vdc_info)).pkt_per_line = { let __a: i32 = slice_per_intf; let __b: i32 = slice_per_pkt; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    (0 as i32);
    (0 as i32);
    (0 as i32);
}

// source line 623
unsafe extern "C" fn sde_vdc_ext_core_params(mut vdc_info: *mut msm_display_vdc_info, mut traffic_mode: i32) {
    let mut temp: i32 = 0 as i32;
    let mut bpp: i32 = 0 as i32;
    let mut rc_init_tx_delay_px_times: i32 = 0 as i32;
    bpp = (((((*(vdc_info)).bits_per_pixel) as i32)) >> (((4 as i32)) as u32));
    (*(vdc_info)).min_ssm_delay = (128 as i32);
    (*(vdc_info)).max_ssm_delay = (129 as i32);
    (*(vdc_info)).input_ssm_out_latency = (((68 as i32)).wrapping_add((((8 as i32)).wrapping_mul((*(vdc_info)).max_ssm_delay))));
    (*(vdc_info)).input_ssm_out_latency_min = (((8 as i32)).wrapping_mul((*(vdc_info)).min_ssm_delay));
    temp = (10 as i32);
    { let __old = temp; let __nv = __old.wrapping_mul((128 as i32)); temp = __nv; __nv };
    { let __old = temp; let __nv = __old.wrapping_add((64 as i32)); temp = __nv; __nv };
    { let __old = temp; let __nv = { let __b: i32 = ((bpp).wrapping_mul((2 as i32))); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; temp = __nv; __nv };
    { let __old = temp; let __nv = __old.wrapping_add((1 as i32)); temp = __nv; __nv };
    (*(vdc_info)).obuf_latency = temp;
    temp = (((*(vdc_info)).input_ssm_out_latency).wrapping_add((*(vdc_info)).obuf_latency));
    rc_init_tx_delay_px_times = (((*(vdc_info)).rc_init_tx_delay_px_times) as i32);
    { let __old = rc_init_tx_delay_px_times; let __nv = { let __b: i32 = (2 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; rc_init_tx_delay_px_times = __nv; __nv };
    (*(vdc_info)).base_hs_latency = ((rc_init_tx_delay_px_times).wrapping_add(temp));
    temp = (((*(vdc_info)).rc_init_tx_delay_px_times) as i32);
    { let __old = temp; let __nv = { let __b: i32 = (2 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; temp = __nv; __nv };
    { let __old = temp; let __nv = __old.wrapping_add((*(vdc_info)).input_ssm_out_latency_min); temp = __nv; __nv };
    (*(vdc_info)).base_hs_latency_min = temp;
    (*(vdc_info)).base_hs_latency_pixels = (((*(vdc_info)).base_hs_latency).wrapping_mul((2 as i32)));
    (*(vdc_info)).base_hs_latency_pixels_min = (((2 as i32)).wrapping_mul((*(vdc_info)).base_hs_latency_min));
    temp = { let __a: i32 = (((((*(vdc_info)).base_hs_latency_pixels).wrapping_add((*(vdc_info)).slice_width))).wrapping_sub((1 as i32))); let __b: i32 = (*(vdc_info)).slice_width; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    (*(vdc_info)).base_initial_lines = temp;
    temp = (((*(vdc_info)).base_initial_lines).wrapping_mul((*(vdc_info)).slice_width));
    { let __old = temp; let __nv = __old.wrapping_sub((*(vdc_info)).base_hs_latency_pixels); temp = __nv; __nv };
    (*(vdc_info)).base_top_up = temp;
    if ((traffic_mode) == ((2 as i32))) {
        (*(vdc_info)).output_rate = (64 as i32);
    } else {
        (*(vdc_info)).output_rate = ((bpp).wrapping_mul((2 as i32)));
    }
    temp = ((((bpp).wrapping_mul((2 as i32)))).wrapping_mul((100 as i32)));
    { let __old = temp; let __nv = { let __b: i32 = (*(vdc_info)).output_rate; if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; temp = __nv; __nv };
    (*(vdc_info)).output_rate_ratio_100 = temp;
    if ((traffic_mode) == ((2 as i32))) {
        temp = (((*(vdc_info)).output_rate_ratio_100).wrapping_mul((*(vdc_info)).slice_width));
        { let __old = temp; let __nv = __old.wrapping_mul((((*(vdc_info)).num_of_active_ss) as i32)); temp = __nv; __nv };
        { let __old = temp; let __nv = { let __b: i32 = (100 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; temp = __nv; __nv };
        (*(vdc_info)).burst_accum_pixels = temp;
    } else {
        (*(vdc_info)).burst_accum_pixels = (0 as i32);
    }
    if (((((*(vdc_info)).num_of_active_ss) as i32)) > ((1 as i32))) {
        (*(vdc_info)).ss_initial_lines = (1 as i32);
    } else {
        (*(vdc_info)).ss_initial_lines = (0 as i32);
    }
    if ((traffic_mode) == ((2 as i32))) {
        if (((((*(vdc_info)).burst_accum_pixels).wrapping_add((*(vdc_info)).base_top_up))) < ((*(vdc_info)).slice_width)) {
            (*(vdc_info)).burst_initial_lines = (1 as i32);
        } else {
            (*(vdc_info)).burst_initial_lines = (0 as i32);
        }
    } else {
        (*(vdc_info)).burst_initial_lines = (0 as i32);
    }
    (*(vdc_info)).initial_lines = (((((((1 as i32)).wrapping_add((*(vdc_info)).base_initial_lines))).wrapping_add((*(vdc_info)).ss_initial_lines))).wrapping_add((*(vdc_info)).burst_initial_lines));
    temp = (((*(vdc_info)).base_initial_lines).wrapping_mul((*(vdc_info)).slice_width));
    { let __old = temp; let __nv = __old.wrapping_sub((*(vdc_info)).base_hs_latency_pixels_min); temp = __nv; __nv };
    { let __old = temp; let __nv = __old.wrapping_mul(bpp); temp = __nv; __nv };
    (*(vdc_info)).obuf_base = temp;
    if (((((*(vdc_info)).num_of_active_ss) as i32)) > ((1 as i32))) {
        (*(vdc_info)).obuf_extra_ss0 = (((2 as i32)).wrapping_mul((((*(vdc_info)).chunk_size_bits) as i32)));
        (*(vdc_info)).obuf_extra_ss1 = (((*(vdc_info)).chunk_size_bits) as i32);
    } else {
        (*(vdc_info)).obuf_extra_ss0 = (0 as i32);
        (*(vdc_info)).obuf_extra_ss1 = (0 as i32);
    }
    (*(vdc_info)).obuf_extra_burst = (((*(vdc_info)).burst_initial_lines).wrapping_mul((((*(vdc_info)).chunk_size_bits) as i32)));
    (*(vdc_info)).obuf_ss0 = (((((((((*(vdc_info)).rc_buffer_max_size) as i32)).wrapping_add((*(vdc_info)).obuf_base))).wrapping_add((*(vdc_info)).obuf_extra_ss0))).wrapping_add((*(vdc_info)).obuf_extra_burst));
    (*(vdc_info)).obuf_ss1 = (((((((((*(vdc_info)).rc_buffer_max_size) as i32)).wrapping_add((*(vdc_info)).obuf_base))).wrapping_add((*(vdc_info)).obuf_extra_ss1))).wrapping_add((*(vdc_info)).obuf_extra_burst));
    temp = (((5 as i32)).wrapping_mul((((*(vdc_info)).chunk_size_bits) as i32)));
    { let __old = temp; let __nv = { let __b: i32 = (10 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; temp = __nv; __nv };
    { let __old = temp; let __nv = { let __b: i32 = (128 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; temp = __nv; __nv };
    (*(vdc_info)).obuf_margin_words = { let mut __UNIQUE_ID_x__719: i32 = (3 as i32);
let mut __UNIQUE_ID_y__720: i32 = temp;
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) > (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
    if (((((*(vdc_info)).num_of_active_ss) as i32)) == ((2 as i32))) {
        (*(vdc_info)).ob0_max_addr = (911 as i32);
        (*(vdc_info)).ob1_max_addr = (735 as i32);
    } else {
        (*(vdc_info)).ob0_max_addr = (1471 as i32);
        (*(vdc_info)).ob1_max_addr = (0 as i32);
    }
    if ((*(vdc_info)).split_panel_enable) != 0 {
        temp = { let __a: i32 = (*(vdc_info)).frame_width; let __b: i32 = (((*(vdc_info)).num_of_active_ss) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        { let __old = temp; let __nv = { let __b: i32 = (1 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; temp = __nv; __nv };
    } else {
        temp = { let __a: i32 = (*(vdc_info)).frame_width; let __b: i32 = (((*(vdc_info)).num_of_active_ss) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    }
    (*(vdc_info)).slice_width_orig = temp;
    (*(vdc_info)).r2b0_max_addr = (1280 as i32);
    { let __lp = ((&raw mut (*(vdc_info)).r2b0_max_addr)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((3 as i32)); *__lp = __nv; __nv };
    (*(vdc_info)).r2b1_max_addr = (1280 as i32);
    { let __lp = ((&raw mut (*(vdc_info)).r2b1_max_addr)) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (2 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(vdc_info)).r2b1_max_addr)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((3 as i32)); *__lp = __nv; __nv };
    sde_vdc_dump_ext_core_params(vdc_info);
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vdc_populate_config(mut vdc_info: *mut msm_display_vdc_info, mut intf_width: i32, mut traffic_mode: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = sde_vdc_populate_core_params(vdc_info, intf_width);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013failed to populate vdc core params %d\n\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    ret = sde_vdc_populate_lut_params(vdc_info);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013failed to populate lut params %d\n\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    sde_vdc_intf_prog_params(vdc_info, intf_width);
    sde_vdc_ext_core_params(vdc_info, traffic_mode);
    return ret;
}

// source line 795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_vdc_create_pps_buf_cmd(mut vdc_info: *mut msm_display_vdc_info, mut buf: *mut u8, mut pps_id: i32, mut len: u32) -> i32 {
    let mut bp: *mut u8 = buf;
    let mut i: u32 = 0 as u32;
    let mut slice_num_bits_ub: u32 = 0 as u32;
    let mut slice_num_bits_ldw: u32 = 0 as u32;
    if ((len) < ((((128 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    memset(((buf) as *mut core::ffi::c_void), (0 as i32), ((len) as u64));
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (*(vdc_info)).version_major;
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (*(vdc_info)).version_minor;
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((*(vdc_info)).version_release) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = ((((pps_id) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).frame_width) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((*(vdc_info)).frame_width) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).frame_height) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((*(vdc_info)).frame_height) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).slice_width) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((*(vdc_info)).slice_width) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).slice_height) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((*(vdc_info)).slice_height) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).slice_num_px) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).slice_num_px) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).slice_num_px) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((*(vdc_info)).slice_num_px) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((*(vdc_info)).bits_per_pixel) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).bits_per_pixel) as i32)) & ((255 as i32)))) as u8);
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((((((((((*(vdc_info)).bits_per_component) as i32)).wrapping_sub((8 as i32)))) >> (((1 as i32)) as u32))) & ((3 as i32)))) << (((4 as i32)) as u32))) | ((((((((*(vdc_info)).source_color_space) as i32)) & ((3 as i32)))) << (((2 as i32)) as u32))))) | ((((((*(vdc_info)).chroma_format) as i32)) & ((3 as i32)))))) as u8);
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((*(vdc_info)).chunk_size) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).chunk_size) as i32)) & ((255 as i32)))) as u8);
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((*(vdc_info)).rc_buffer_init_size) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).rc_buffer_init_size) as i32)) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((*(vdc_info)).rc_stuffing_bits) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((*(vdc_info)).rc_init_tx_delay) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((*(vdc_info)).rc_buffer_max_size) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).rc_buffer_max_size) as i32)) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).rc_target_rate_threshold) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).rc_target_rate_threshold) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).rc_target_rate_threshold) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((*(vdc_info)).rc_target_rate_threshold) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((*(vdc_info)).rc_tar_rate_scale) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((*(vdc_info)).rc_buffer_fullness_scale) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((*(vdc_info)).rc_fullness_offset_thresh) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).rc_fullness_offset_thresh) as i32)) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).rc_fullness_offset_slope) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).rc_fullness_offset_slope) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((*(vdc_info)).rc_fullness_offset_slope) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((2 as i32)) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (*(vdc_info)).flatqp_vf_fbls;
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (*(vdc_info)).flatqp_vf_nbls;
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (*(vdc_info)).flatqp_sw_fbls;
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (*(vdc_info)).flatqp_sw_nbls;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((8 as i32)) as u32)))) { break '__kf_loop_1; }
            (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((*((((&raw mut (*(vdc_info)).flatness_qp_lut)) as *mut u16)).wrapping_offset((i) as isize))) as u8);
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((8 as i32)) as u32)))) { break '__kf_loop_2; }
            (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((*((((&raw mut (*(vdc_info)).max_qp_lut)) as *mut u16)).wrapping_offset((i) as isize))) as u8);
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((16 as i32)) as u32)))) { break '__kf_loop_3; }
            (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((*((((&raw mut (*(vdc_info)).tar_del_lut)) as *mut u16)).wrapping_offset((i) as isize))) as u8);
        }
    }
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((((*(vdc_info)).mppf_bpc_r_y) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) | ((((((*(vdc_info)).mppf_bpc_g_cb) as i32)) & ((15 as i32)))))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((((*(vdc_info)).mppf_bpc_b_cr) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) | ((((((*(vdc_info)).mppf_bpc_y) as i32)) & ((15 as i32)))))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((((*(vdc_info)).mppf_bpc_co) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) | ((((((*(vdc_info)).mppf_bpc_cg) as i32)) & ((15 as i32)))))) as u8);
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((128 as i32)) as u8);
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    slice_num_bits_ub = (((((*(vdc_info)).slice_num_bits) >> (((32 as i32)) as u32))) as u32);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = ((((slice_num_bits_ub) & ((((255 as i32)) as u32)))) as u8);
    slice_num_bits_ldw = (((*(vdc_info)).slice_num_bits) as u32);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = ((((((slice_num_bits_ldw) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = ((((((slice_num_bits_ldw) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = ((((((slice_num_bits_ldw) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = ((((slice_num_bits_ldw) & ((((255 as i32)) as u32)))) as u8);
    { let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old };
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((*(vdc_info)).chunk_adj_bits) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((((*(vdc_info)).num_extra_mux_bits) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    (*({ let __old = bp; let __nv = (__old).wrapping_offset(1); bp = __nv; __old })) = (((((((*(vdc_info)).num_extra_mux_bits) as i32)) & ((255 as i32)))) as u8);
    return (0 as i32);
}

