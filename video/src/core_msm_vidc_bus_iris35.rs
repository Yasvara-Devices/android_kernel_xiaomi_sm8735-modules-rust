// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_bus_iris35
// Source: qcom/opensource/video-driver/driver/variant/iris35/src/msm_vidc_bus_iris35.c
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
    pub static mut dpbopb_ubwc30_cr_table_cratio_iris35: [[u32; 18]; 7] = unsafe { { let mut __init: [[u32; 18]; 7] = core::mem::zeroed();
__init[0][0] = (((237 as i32)) as u32);
__init[0][1] = (((399 as i32)) as u32);
__init[0][2] = (((272 as i32)) as u32);
__init[0][3] = (((137 as i32)) as u32);
__init[0][4] = (((225 as i32)) as u32);
__init[0][5] = (((158 as i32)) as u32);
__init[0][6] = (((185 as i32)) as u32);
__init[0][7] = (((259 as i32)) as u32);
__init[0][8] = (((203 as i32)) as u32);
__init[0][9] = (((138 as i32)) as u32);
__init[0][10] = (((167 as i32)) as u32);
__init[0][11] = (((152 as i32)) as u32);
__init[0][12] = (((262 as i32)) as u32);
__init[0][13] = (((363 as i32)) as u32);
__init[0][14] = (((285 as i32)) as u32);
__init[0][15] = (((202 as i32)) as u32);
__init[0][16] = (((240 as i32)) as u32);
__init[0][17] = (((220 as i32)) as u32);
__init[1][0] = (((269 as i32)) as u32);
__init[1][1] = (((404 as i32)) as u32);
__init[1][2] = (((302 as i32)) as u32);
__init[1][3] = (((202 as i32)) as u32);
__init[1][4] = (((367 as i32)) as u32);
__init[1][5] = (((238 as i32)) as u32);
__init[1][6] = (((210 as i32)) as u32);
__init[1][7] = (((299 as i32)) as u32);
__init[1][8] = (((232 as i32)) as u32);
__init[1][9] = (((134 as i32)) as u32);
__init[1][10] = (((181 as i32)) as u32);
__init[1][11] = (((149 as i32)) as u32);
__init[1][12] = (((297 as i32)) as u32);
__init[1][13] = (((420 as i32)) as u32);
__init[1][14] = (((325 as i32)) as u32);
__init[1][15] = (((196 as i32)) as u32);
__init[1][16] = (((260 as i32)) as u32);
__init[1][17] = (((215 as i32)) as u32);
__init[2][0] = (((269 as i32)) as u32);
__init[2][1] = (((404 as i32)) as u32);
__init[2][2] = (((302 as i32)) as u32);
__init[2][3] = (((202 as i32)) as u32);
__init[2][4] = (((367 as i32)) as u32);
__init[2][5] = (((238 as i32)) as u32);
__init[2][6] = (((210 as i32)) as u32);
__init[2][7] = (((299 as i32)) as u32);
__init[2][8] = (((232 as i32)) as u32);
__init[2][9] = (((134 as i32)) as u32);
__init[2][10] = (((181 as i32)) as u32);
__init[2][11] = (((149 as i32)) as u32);
__init[2][12] = (((297 as i32)) as u32);
__init[2][13] = (((420 as i32)) as u32);
__init[2][14] = (((325 as i32)) as u32);
__init[2][15] = (((196 as i32)) as u32);
__init[2][16] = (((260 as i32)) as u32);
__init[2][17] = (((215 as i32)) as u32);
__init[3][0] = (((269 as i32)) as u32);
__init[3][1] = (((404 as i32)) as u32);
__init[3][2] = (((302 as i32)) as u32);
__init[3][3] = (((202 as i32)) as u32);
__init[3][4] = (((367 as i32)) as u32);
__init[3][5] = (((238 as i32)) as u32);
__init[3][6] = (((210 as i32)) as u32);
__init[3][7] = (((299 as i32)) as u32);
__init[3][8] = (((232 as i32)) as u32);
__init[3][9] = (((134 as i32)) as u32);
__init[3][10] = (((181 as i32)) as u32);
__init[3][11] = (((149 as i32)) as u32);
__init[3][12] = (((297 as i32)) as u32);
__init[3][13] = (((420 as i32)) as u32);
__init[3][14] = (((325 as i32)) as u32);
__init[3][15] = (((196 as i32)) as u32);
__init[3][16] = (((260 as i32)) as u32);
__init[3][17] = (((215 as i32)) as u32);
__init[4][0] = (((237 as i32)) as u32);
__init[4][1] = (((399 as i32)) as u32);
__init[4][2] = (((272 as i32)) as u32);
__init[4][3] = (((137 as i32)) as u32);
__init[4][4] = (((225 as i32)) as u32);
__init[4][5] = (((158 as i32)) as u32);
__init[4][6] = (((185 as i32)) as u32);
__init[4][7] = (((259 as i32)) as u32);
__init[4][8] = (((203 as i32)) as u32);
__init[4][9] = (((138 as i32)) as u32);
__init[4][10] = (((167 as i32)) as u32);
__init[4][11] = (((152 as i32)) as u32);
__init[4][12] = (((262 as i32)) as u32);
__init[4][13] = (((363 as i32)) as u32);
__init[4][14] = (((285 as i32)) as u32);
__init[4][15] = (((202 as i32)) as u32);
__init[4][16] = (((240 as i32)) as u32);
__init[4][17] = (((220 as i32)) as u32);
__init[5][0] = (((269 as i32)) as u32);
__init[5][1] = (((404 as i32)) as u32);
__init[5][2] = (((302 as i32)) as u32);
__init[5][3] = (((202 as i32)) as u32);
__init[5][4] = (((367 as i32)) as u32);
__init[5][5] = (((238 as i32)) as u32);
__init[5][6] = (((210 as i32)) as u32);
__init[5][7] = (((299 as i32)) as u32);
__init[5][8] = (((232 as i32)) as u32);
__init[5][9] = (((134 as i32)) as u32);
__init[5][10] = (((181 as i32)) as u32);
__init[5][11] = (((149 as i32)) as u32);
__init[5][12] = (((297 as i32)) as u32);
__init[5][13] = (((420 as i32)) as u32);
__init[5][14] = (((325 as i32)) as u32);
__init[5][15] = (((196 as i32)) as u32);
__init[5][16] = (((260 as i32)) as u32);
__init[5][17] = (((215 as i32)) as u32);
__init[6][0] = (((269 as i32)) as u32);
__init[6][1] = (((404 as i32)) as u32);
__init[6][2] = (((302 as i32)) as u32);
__init[6][3] = (((202 as i32)) as u32);
__init[6][4] = (((367 as i32)) as u32);
__init[6][5] = (((238 as i32)) as u32);
__init[6][6] = (((210 as i32)) as u32);
__init[6][7] = (((299 as i32)) as u32);
__init[6][8] = (((232 as i32)) as u32);
__init[6][9] = (((134 as i32)) as u32);
__init[6][10] = (((181 as i32)) as u32);
__init[6][11] = (((149 as i32)) as u32);
__init[6][12] = (((297 as i32)) as u32);
__init[6][13] = (((420 as i32)) as u32);
__init[6][14] = (((325 as i32)) as u32);
__init[6][15] = (((196 as i32)) as u32);
__init[6][16] = (((260 as i32)) as u32);
__init[6][17] = (((215 as i32)) as u32);
__init } };
    pub static mut rpb_ubwc30_cr_table_cratio_iris35: [[u32; 18]; 7] = unsafe { { let mut __init: [[u32; 18]; 7] = core::mem::zeroed();
__init[0][0] = (((193 as i32)) as u32);
__init[0][1] = (((294 as i32)) as u32);
__init[0][2] = (((218 as i32)) as u32);
__init[0][3] = (((135 as i32)) as u32);
__init[0][4] = (((214 as i32)) as u32);
__init[0][5] = (((155 as i32)) as u32);
__init[0][6] = (((175 as i32)) as u32);
__init[0][7] = (((241 as i32)) as u32);
__init[0][8] = (((191 as i32)) as u32);
__init[0][9] = (((139 as i32)) as u32);
__init[0][10] = (((162 as i32)) as u32);
__init[0][11] = (((149 as i32)) as u32);
__init[0][12] = (((262 as i32)) as u32);
__init[0][13] = (((363 as i32)) as u32);
__init[0][14] = (((285 as i32)) as u32);
__init[0][15] = (((202 as i32)) as u32);
__init[0][16] = (((240 as i32)) as u32);
__init[0][17] = (((220 as i32)) as u32);
__init[1][0] = (((285 as i32)) as u32);
__init[1][1] = (((406 as i32)) as u32);
__init[1][2] = (((316 as i32)) as u32);
__init[1][3] = (((207 as i32)) as u32);
__init[1][4] = (((373 as i32)) as u32);
__init[1][5] = (((243 as i32)) as u32);
__init[1][6] = (((201 as i32)) as u32);
__init[1][7] = (((280 as i32)) as u32);
__init[1][8] = (((221 as i32)) as u32);
__init[1][9] = (((139 as i32)) as u32);
__init[1][10] = (((177 as i32)) as u32);
__init[1][11] = (((152 as i32)) as u32);
__init[1][12] = (((297 as i32)) as u32);
__init[1][13] = (((420 as i32)) as u32);
__init[1][14] = (((325 as i32)) as u32);
__init[1][15] = (((196 as i32)) as u32);
__init[1][16] = (((260 as i32)) as u32);
__init[1][17] = (((215 as i32)) as u32);
__init[2][0] = (((285 as i32)) as u32);
__init[2][1] = (((406 as i32)) as u32);
__init[2][2] = (((316 as i32)) as u32);
__init[2][3] = (((207 as i32)) as u32);
__init[2][4] = (((373 as i32)) as u32);
__init[2][5] = (((243 as i32)) as u32);
__init[2][6] = (((201 as i32)) as u32);
__init[2][7] = (((280 as i32)) as u32);
__init[2][8] = (((221 as i32)) as u32);
__init[2][9] = (((139 as i32)) as u32);
__init[2][10] = (((177 as i32)) as u32);
__init[2][11] = (((152 as i32)) as u32);
__init[2][12] = (((297 as i32)) as u32);
__init[2][13] = (((420 as i32)) as u32);
__init[2][14] = (((325 as i32)) as u32);
__init[2][15] = (((196 as i32)) as u32);
__init[2][16] = (((260 as i32)) as u32);
__init[2][17] = (((215 as i32)) as u32);
__init[3][0] = (((285 as i32)) as u32);
__init[3][1] = (((406 as i32)) as u32);
__init[3][2] = (((316 as i32)) as u32);
__init[3][3] = (((207 as i32)) as u32);
__init[3][4] = (((373 as i32)) as u32);
__init[3][5] = (((243 as i32)) as u32);
__init[3][6] = (((201 as i32)) as u32);
__init[3][7] = (((280 as i32)) as u32);
__init[3][8] = (((221 as i32)) as u32);
__init[3][9] = (((139 as i32)) as u32);
__init[3][10] = (((177 as i32)) as u32);
__init[3][11] = (((152 as i32)) as u32);
__init[3][12] = (((297 as i32)) as u32);
__init[3][13] = (((420 as i32)) as u32);
__init[3][14] = (((325 as i32)) as u32);
__init[3][15] = (((196 as i32)) as u32);
__init[3][16] = (((260 as i32)) as u32);
__init[3][17] = (((215 as i32)) as u32);
__init[4][0] = (((193 as i32)) as u32);
__init[4][1] = (((294 as i32)) as u32);
__init[4][2] = (((218 as i32)) as u32);
__init[4][3] = (((135 as i32)) as u32);
__init[4][4] = (((214 as i32)) as u32);
__init[4][5] = (((155 as i32)) as u32);
__init[4][6] = (((175 as i32)) as u32);
__init[4][7] = (((241 as i32)) as u32);
__init[4][8] = (((191 as i32)) as u32);
__init[4][9] = (((139 as i32)) as u32);
__init[4][10] = (((162 as i32)) as u32);
__init[4][11] = (((149 as i32)) as u32);
__init[4][12] = (((262 as i32)) as u32);
__init[4][13] = (((363 as i32)) as u32);
__init[4][14] = (((285 as i32)) as u32);
__init[4][15] = (((202 as i32)) as u32);
__init[4][16] = (((240 as i32)) as u32);
__init[4][17] = (((220 as i32)) as u32);
__init[5][0] = (((285 as i32)) as u32);
__init[5][1] = (((406 as i32)) as u32);
__init[5][2] = (((316 as i32)) as u32);
__init[5][3] = (((207 as i32)) as u32);
__init[5][4] = (((373 as i32)) as u32);
__init[5][5] = (((243 as i32)) as u32);
__init[5][6] = (((201 as i32)) as u32);
__init[5][7] = (((280 as i32)) as u32);
__init[5][8] = (((221 as i32)) as u32);
__init[5][9] = (((139 as i32)) as u32);
__init[5][10] = (((177 as i32)) as u32);
__init[5][11] = (((152 as i32)) as u32);
__init[5][12] = (((297 as i32)) as u32);
__init[5][13] = (((420 as i32)) as u32);
__init[5][14] = (((325 as i32)) as u32);
__init[5][15] = (((196 as i32)) as u32);
__init[5][16] = (((260 as i32)) as u32);
__init[5][17] = (((215 as i32)) as u32);
__init[6][0] = (((285 as i32)) as u32);
__init[6][1] = (((406 as i32)) as u32);
__init[6][2] = (((316 as i32)) as u32);
__init[6][3] = (((207 as i32)) as u32);
__init[6][4] = (((373 as i32)) as u32);
__init[6][5] = (((243 as i32)) as u32);
__init[6][6] = (((201 as i32)) as u32);
__init[6][7] = (((280 as i32)) as u32);
__init[6][8] = (((221 as i32)) as u32);
__init[6][9] = (((139 as i32)) as u32);
__init[6][10] = (((177 as i32)) as u32);
__init[6][11] = (((152 as i32)) as u32);
__init[6][12] = (((297 as i32)) as u32);
__init[6][13] = (((420 as i32)) as u32);
__init[6][14] = (((325 as i32)) as u32);
__init[6][15] = (((196 as i32)) as u32);
__init[6][16] = (((260 as i32)) as u32);
__init[6][17] = (((215 as i32)) as u32);
__init } };
    pub static mut ipblossy_ubwc30_cr_table_cratio_iris35: [[u32; 18]; 7] = unsafe { { let mut __init: [[u32; 18]; 7] = core::mem::zeroed();
__init[0][0] = (((215 as i32)) as u32);
__init[0][1] = (((215 as i32)) as u32);
__init[0][2] = (((215 as i32)) as u32);
__init[0][3] = (((174 as i32)) as u32);
__init[0][4] = (((174 as i32)) as u32);
__init[0][5] = (((174 as i32)) as u32);
__init[0][6] = (((266 as i32)) as u32);
__init[0][7] = (((266 as i32)) as u32);
__init[0][8] = (((266 as i32)) as u32);
__init[0][9] = (((231 as i32)) as u32);
__init[0][10] = (((231 as i32)) as u32);
__init[0][11] = (((231 as i32)) as u32);
__init[0][12] = (((229 as i32)) as u32);
__init[0][13] = (((254 as i32)) as u32);
__init[0][14] = (((237 as i32)) as u32);
__init[0][15] = (((202 as i32)) as u32);
__init[0][16] = (((231 as i32)) as u32);
__init[0][17] = (((211 as i32)) as u32);
__init[1][0] = (((254 as i32)) as u32);
__init[1][1] = (((254 as i32)) as u32);
__init[1][2] = (((254 as i32)) as u32);
__init[1][3] = (((219 as i32)) as u32);
__init[1][4] = (((219 as i32)) as u32);
__init[1][5] = (((219 as i32)) as u32);
__init[1][6] = (((292 as i32)) as u32);
__init[1][7] = (((292 as i32)) as u32);
__init[1][8] = (((292 as i32)) as u32);
__init[1][9] = (((249 as i32)) as u32);
__init[1][10] = (((249 as i32)) as u32);
__init[1][11] = (((249 as i32)) as u32);
__init[1][12] = (((232 as i32)) as u32);
__init[1][13] = (((255 as i32)) as u32);
__init[1][14] = (((238 as i32)) as u32);
__init[1][15] = (((205 as i32)) as u32);
__init[1][16] = (((241 as i32)) as u32);
__init[1][17] = (((214 as i32)) as u32);
__init[2][0] = (((254 as i32)) as u32);
__init[2][1] = (((254 as i32)) as u32);
__init[2][2] = (((254 as i32)) as u32);
__init[2][3] = (((219 as i32)) as u32);
__init[2][4] = (((219 as i32)) as u32);
__init[2][5] = (((219 as i32)) as u32);
__init[2][6] = (((292 as i32)) as u32);
__init[2][7] = (((292 as i32)) as u32);
__init[2][8] = (((292 as i32)) as u32);
__init[2][9] = (((249 as i32)) as u32);
__init[2][10] = (((249 as i32)) as u32);
__init[2][11] = (((249 as i32)) as u32);
__init[2][12] = (((232 as i32)) as u32);
__init[2][13] = (((255 as i32)) as u32);
__init[2][14] = (((238 as i32)) as u32);
__init[2][15] = (((205 as i32)) as u32);
__init[2][16] = (((241 as i32)) as u32);
__init[2][17] = (((214 as i32)) as u32);
__init[3][0] = (((254 as i32)) as u32);
__init[3][1] = (((254 as i32)) as u32);
__init[3][2] = (((254 as i32)) as u32);
__init[3][3] = (((219 as i32)) as u32);
__init[3][4] = (((219 as i32)) as u32);
__init[3][5] = (((219 as i32)) as u32);
__init[3][6] = (((292 as i32)) as u32);
__init[3][7] = (((292 as i32)) as u32);
__init[3][8] = (((292 as i32)) as u32);
__init[3][9] = (((249 as i32)) as u32);
__init[3][10] = (((249 as i32)) as u32);
__init[3][11] = (((249 as i32)) as u32);
__init[3][12] = (((232 as i32)) as u32);
__init[3][13] = (((255 as i32)) as u32);
__init[3][14] = (((238 as i32)) as u32);
__init[3][15] = (((205 as i32)) as u32);
__init[3][16] = (((241 as i32)) as u32);
__init[3][17] = (((214 as i32)) as u32);
__init[4][0] = (((215 as i32)) as u32);
__init[4][1] = (((215 as i32)) as u32);
__init[4][2] = (((215 as i32)) as u32);
__init[4][3] = (((174 as i32)) as u32);
__init[4][4] = (((174 as i32)) as u32);
__init[4][5] = (((174 as i32)) as u32);
__init[4][6] = (((266 as i32)) as u32);
__init[4][7] = (((266 as i32)) as u32);
__init[4][8] = (((266 as i32)) as u32);
__init[4][9] = (((231 as i32)) as u32);
__init[4][10] = (((231 as i32)) as u32);
__init[4][11] = (((231 as i32)) as u32);
__init[4][12] = (((229 as i32)) as u32);
__init[4][13] = (((254 as i32)) as u32);
__init[4][14] = (((237 as i32)) as u32);
__init[4][15] = (((202 as i32)) as u32);
__init[4][16] = (((231 as i32)) as u32);
__init[4][17] = (((211 as i32)) as u32);
__init[5][0] = (((254 as i32)) as u32);
__init[5][1] = (((254 as i32)) as u32);
__init[5][2] = (((254 as i32)) as u32);
__init[5][3] = (((219 as i32)) as u32);
__init[5][4] = (((219 as i32)) as u32);
__init[5][5] = (((219 as i32)) as u32);
__init[5][6] = (((292 as i32)) as u32);
__init[5][7] = (((292 as i32)) as u32);
__init[5][8] = (((292 as i32)) as u32);
__init[5][9] = (((249 as i32)) as u32);
__init[5][10] = (((249 as i32)) as u32);
__init[5][11] = (((249 as i32)) as u32);
__init[5][12] = (((232 as i32)) as u32);
__init[5][13] = (((255 as i32)) as u32);
__init[5][14] = (((238 as i32)) as u32);
__init[5][15] = (((205 as i32)) as u32);
__init[5][16] = (((241 as i32)) as u32);
__init[5][17] = (((214 as i32)) as u32);
__init[6][0] = (((254 as i32)) as u32);
__init[6][1] = (((254 as i32)) as u32);
__init[6][2] = (((254 as i32)) as u32);
__init[6][3] = (((219 as i32)) as u32);
__init[6][4] = (((219 as i32)) as u32);
__init[6][5] = (((219 as i32)) as u32);
__init[6][6] = (((292 as i32)) as u32);
__init[6][7] = (((292 as i32)) as u32);
__init[6][8] = (((292 as i32)) as u32);
__init[6][9] = (((249 as i32)) as u32);
__init[6][10] = (((249 as i32)) as u32);
__init[6][11] = (((249 as i32)) as u32);
__init[6][12] = (((232 as i32)) as u32);
__init[6][13] = (((255 as i32)) as u32);
__init[6][14] = (((238 as i32)) as u32);
__init[6][15] = (((205 as i32)) as u32);
__init[6][16] = (((241 as i32)) as u32);
__init[6][17] = (((214 as i32)) as u32);
__init } };
    pub static mut ipblossless_ubwc30_cr_table_cratio_iris35: [[u32; 18]; 7] = unsafe { { let mut __init: [[u32; 18]; 7] = core::mem::zeroed();
__init[0][0] = (((185 as i32)) as u32);
__init[0][1] = (((215 as i32)) as u32);
__init[0][2] = (((194 as i32)) as u32);
__init[0][3] = (((147 as i32)) as u32);
__init[0][4] = (((178 as i32)) as u32);
__init[0][5] = (((159 as i32)) as u32);
__init[0][6] = (((162 as i32)) as u32);
__init[0][7] = (((181 as i32)) as u32);
__init[0][8] = (((169 as i32)) as u32);
__init[0][9] = (((138 as i32)) as u32);
__init[0][10] = (((161 as i32)) as u32);
__init[0][11] = (((146 as i32)) as u32);
__init[0][12] = (((229 as i32)) as u32);
__init[0][13] = (((254 as i32)) as u32);
__init[0][14] = (((237 as i32)) as u32);
__init[0][15] = (((202 as i32)) as u32);
__init[0][16] = (((231 as i32)) as u32);
__init[0][17] = (((211 as i32)) as u32);
__init[1][0] = (((186 as i32)) as u32);
__init[1][1] = (((217 as i32)) as u32);
__init[1][2] = (((195 as i32)) as u32);
__init[1][3] = (((151 as i32)) as u32);
__init[1][4] = (((183 as i32)) as u32);
__init[1][5] = (((161 as i32)) as u32);
__init[1][6] = (((164 as i32)) as u32);
__init[1][7] = (((182 as i32)) as u32);
__init[1][8] = (((170 as i32)) as u32);
__init[1][9] = (((140 as i32)) as u32);
__init[1][10] = (((168 as i32)) as u32);
__init[1][11] = (((148 as i32)) as u32);
__init[1][12] = (((232 as i32)) as u32);
__init[1][13] = (((255 as i32)) as u32);
__init[1][14] = (((238 as i32)) as u32);
__init[1][15] = (((205 as i32)) as u32);
__init[1][16] = (((241 as i32)) as u32);
__init[1][17] = (((214 as i32)) as u32);
__init[2][0] = (((186 as i32)) as u32);
__init[2][1] = (((217 as i32)) as u32);
__init[2][2] = (((195 as i32)) as u32);
__init[2][3] = (((151 as i32)) as u32);
__init[2][4] = (((183 as i32)) as u32);
__init[2][5] = (((161 as i32)) as u32);
__init[2][6] = (((164 as i32)) as u32);
__init[2][7] = (((182 as i32)) as u32);
__init[2][8] = (((170 as i32)) as u32);
__init[2][9] = (((140 as i32)) as u32);
__init[2][10] = (((168 as i32)) as u32);
__init[2][11] = (((148 as i32)) as u32);
__init[2][12] = (((232 as i32)) as u32);
__init[2][13] = (((255 as i32)) as u32);
__init[2][14] = (((238 as i32)) as u32);
__init[2][15] = (((205 as i32)) as u32);
__init[2][16] = (((241 as i32)) as u32);
__init[2][17] = (((214 as i32)) as u32);
__init[3][0] = (((186 as i32)) as u32);
__init[3][1] = (((217 as i32)) as u32);
__init[3][2] = (((195 as i32)) as u32);
__init[3][3] = (((151 as i32)) as u32);
__init[3][4] = (((183 as i32)) as u32);
__init[3][5] = (((161 as i32)) as u32);
__init[3][6] = (((164 as i32)) as u32);
__init[3][7] = (((182 as i32)) as u32);
__init[3][8] = (((170 as i32)) as u32);
__init[3][9] = (((140 as i32)) as u32);
__init[3][10] = (((168 as i32)) as u32);
__init[3][11] = (((148 as i32)) as u32);
__init[3][12] = (((232 as i32)) as u32);
__init[3][13] = (((255 as i32)) as u32);
__init[3][14] = (((238 as i32)) as u32);
__init[3][15] = (((205 as i32)) as u32);
__init[3][16] = (((241 as i32)) as u32);
__init[3][17] = (((214 as i32)) as u32);
__init[4][0] = (((185 as i32)) as u32);
__init[4][1] = (((215 as i32)) as u32);
__init[4][2] = (((194 as i32)) as u32);
__init[4][3] = (((147 as i32)) as u32);
__init[4][4] = (((178 as i32)) as u32);
__init[4][5] = (((159 as i32)) as u32);
__init[4][6] = (((162 as i32)) as u32);
__init[4][7] = (((181 as i32)) as u32);
__init[4][8] = (((169 as i32)) as u32);
__init[4][9] = (((138 as i32)) as u32);
__init[4][10] = (((161 as i32)) as u32);
__init[4][11] = (((146 as i32)) as u32);
__init[4][12] = (((229 as i32)) as u32);
__init[4][13] = (((254 as i32)) as u32);
__init[4][14] = (((237 as i32)) as u32);
__init[4][15] = (((202 as i32)) as u32);
__init[4][16] = (((231 as i32)) as u32);
__init[4][17] = (((211 as i32)) as u32);
__init[5][0] = (((186 as i32)) as u32);
__init[5][1] = (((217 as i32)) as u32);
__init[5][2] = (((195 as i32)) as u32);
__init[5][3] = (((151 as i32)) as u32);
__init[5][4] = (((183 as i32)) as u32);
__init[5][5] = (((161 as i32)) as u32);
__init[5][6] = (((164 as i32)) as u32);
__init[5][7] = (((182 as i32)) as u32);
__init[5][8] = (((170 as i32)) as u32);
__init[5][9] = (((140 as i32)) as u32);
__init[5][10] = (((168 as i32)) as u32);
__init[5][11] = (((148 as i32)) as u32);
__init[5][12] = (((232 as i32)) as u32);
__init[5][13] = (((255 as i32)) as u32);
__init[5][14] = (((238 as i32)) as u32);
__init[5][15] = (((205 as i32)) as u32);
__init[5][16] = (((241 as i32)) as u32);
__init[5][17] = (((214 as i32)) as u32);
__init[6][0] = (((186 as i32)) as u32);
__init[6][1] = (((217 as i32)) as u32);
__init[6][2] = (((195 as i32)) as u32);
__init[6][3] = (((151 as i32)) as u32);
__init[6][4] = (((183 as i32)) as u32);
__init[6][5] = (((161 as i32)) as u32);
__init[6][6] = (((164 as i32)) as u32);
__init[6][7] = (((182 as i32)) as u32);
__init[6][8] = (((170 as i32)) as u32);
__init[6][9] = (((140 as i32)) as u32);
__init[6][10] = (((168 as i32)) as u32);
__init[6][11] = (((148 as i32)) as u32);
__init[6][12] = (((232 as i32)) as u32);
__init[6][13] = (((255 as i32)) as u32);
__init[6][14] = (((238 as i32)) as u32);
__init[6][15] = (((205 as i32)) as u32);
__init[6][16] = (((241 as i32)) as u32);
__init[6][17] = (((214 as i32)) as u32);
__init } };
    pub static en_original_compression_factor_rgba_pwd_iris35: u32 = (((120 as i32)) as u32);
    pub static en_original_compression_factor_rgba_avg_iris35: u32 = (((257 as i32)) as u32);
    pub static mut av1_num_tiles_iris35: [[u32; 3]; 7] = unsafe { { let mut __init: [[u32; 3]; 7] = core::mem::zeroed();
__init[0][0] = (((2 as i32)) as u32);
__init[0][1] = (((1 as i32)) as u32);
__init[0][2] = (((1 as i32)) as u32);
__init[1][0] = (((4 as i32)) as u32);
__init[1][1] = (((2 as i32)) as u32);
__init[1][2] = (((2 as i32)) as u32);
__init[2][0] = (((4 as i32)) as u32);
__init[2][1] = (((2 as i32)) as u32);
__init[2][2] = (((2 as i32)) as u32);
__init[3][0] = (((4 as i32)) as u32);
__init[3][1] = (((2 as i32)) as u32);
__init[3][2] = (((2 as i32)) as u32);
__init[4][0] = (((1 as i32)) as u32);
__init[4][1] = (((1 as i32)) as u32);
__init[4][2] = (((1 as i32)) as u32);
__init[5][0] = (((2 as i32)) as u32);
__init[5][1] = (((1 as i32)) as u32);
__init[5][2] = (((1 as i32)) as u32);
__init[6][0] = (((16 as i32)) as u32);
__init[6][1] = (((4 as i32)) as u32);
__init[6][2] = (((4 as i32)) as u32);
__init } };
    pub static mut sun_en_readfactor: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((1000 as i32)) as u32);
__init[1] = (((1500 as i32)) as u32);
__init[2] = (((1750 as i32)) as u32);
__init[3] = (((1875 as i32)) as u32);
__init[4] = (((1000 as i32)) as u32);
__init[5] = (((2000 as i32)) as u32);
__init[6] = (((2000 as i32)) as u32);
__init[7] = (((1000 as i32)) as u32);
__init } };
    pub static mut sun_en_writefactor: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((1000 as i32)) as u32);
__init[1] = (((500 as i32)) as u32);
__init[2] = (((500 as i32)) as u32);
__init[3] = (((500 as i32)) as u32);
__init[4] = (((1000 as i32)) as u32);
__init[5] = (0 as u32);
__init[6] = (((1000 as i32)) as u32);
__init[7] = (((1000 as i32)) as u32);
__init } };
    pub static sun_en_frame_num_parallel: u32 = (((1 as i32)) as u32);
    pub static sun_P_en_vertical_tiles_width: u32 = (((960 as i32)) as u32);
    pub static sun_B_2REFP_en_vertical_tiles_width: u32 = (((768 as i32)) as u32);
    pub static sun_P_en_search_windows_size_horizontal: u32 = (((192 as i32)) as u32);
    pub static sun_B_2REFP_en_search_windows_size_horizontal: u32 = (((96 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut compression_factor_iris35: compression_factors = unsafe { core::mem::zeroed() };
}
use __globals::dpbopb_ubwc30_cr_table_cratio_iris35;
use __globals::rpb_ubwc30_cr_table_cratio_iris35;
use __globals::ipblossy_ubwc30_cr_table_cratio_iris35;
use __globals::ipblossless_ubwc30_cr_table_cratio_iris35;
use __globals::en_original_compression_factor_rgba_pwd_iris35;
use __globals::en_original_compression_factor_rgba_avg_iris35;
use __globals::av1_num_tiles_iris35;
use __globals::sun_en_readfactor;
use __globals::sun_en_writefactor;
use __globals::sun_en_frame_num_parallel;
use __globals::sun_P_en_vertical_tiles_width;
use __globals::sun_B_2REFP_en_vertical_tiles_width;
use __globals::sun_P_en_search_windows_size_horizontal;
use __globals::sun_B_2REFP_en_search_windows_size_horizontal;
pub use __globals::compression_factor_iris35;

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn calculate_number_lcus_iris35(mut width: u32, mut height: u32, mut lcu_size: u32) -> u32 {
    let mut mbs_width: u32 = (if ({ let __a: u32 = width; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 { (({ let __a: u32 = width; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32))) } else { { let __a: u32 = width; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
    let mut mbs_height: u32 = (if ({ let __a: u32 = height; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 { (({ let __a: u32 = height; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32))) } else { { let __a: u32 = height; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
    return ((mbs_width).wrapping_mul(mbs_height));
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn calculate_number_ubwctiles_iris35(mut width: u32, mut height: u32, mut tile_w: u32, mut tile_h: u32) -> u32 {
    let mut tiles_width: u32 = (if ({ let __a: u32 = width; let __b: u32 = tile_w; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 { (({ let __a: u32 = width; let __b: u32 = tile_w; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32))) } else { { let __a: u32 = width; let __b: u32 = tile_w; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
    let mut tiles_height: u32 = (if ({ let __a: u32 = height; let __b: u32 = tile_h; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 { (({ let __a: u32 = height; let __b: u32 = tile_h; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32))) } else { { let __a: u32 = height; let __b: u32 = tile_h; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
    return ((tiles_width).wrapping_mul(tiles_height));
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_compression_factors_iris35(mut compression_factor: *mut compression_factors, mut codec_input: api_calculation_input) -> u32 {
    let mut cr_index_entry: u8 = 0 as u8;
    let mut cr_index_y: u8 = 0 as u8;
    let mut cr_index_c: u8 = 0 as u8;
    let mut cr_index_uni: u8 = 0 as u8;
    let mut frame_width: u32 = 0 as u32;
    let mut frame_height: u32 = 0 as u32;
    let mut bit_coeff: u32 = (0 as u32);
    frame_width = (codec_input).frame_width;
    frame_height = (codec_input).frame_height;
    if ((((frame_width).wrapping_mul(frame_height))) <= ((((2073600 as i32)) as u32))) {
        cr_index_entry = (0 as u8);
    } else {
        cr_index_entry = (((1 as i32)) as u8);
    }
    bit_coeff = { let __a: u32 = (((codec_input).bitdepth).wrapping_sub((((8 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (((codec_input).complexity_setting) != ((0 as u32))) {
        cr_index_y = (((((0 as u32)).wrapping_add(((bit_coeff).wrapping_mul((((((6 as i32)) as u32)).wrapping_add((({ let __a: u32 = (codec_input).format_10bpp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((((6 as i32)) as u32)))))))))) as u8);
        cr_index_c = (((((((1 as i32)) as u32)).wrapping_add(((bit_coeff).wrapping_mul((((((6 as i32)) as u32)).wrapping_add((({ let __a: u32 = (codec_input).format_10bpp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((((6 as i32)) as u32)))))))))) as u8);
        cr_index_uni = (((((((2 as i32)) as u32)).wrapping_add(((bit_coeff).wrapping_mul((((((6 as i32)) as u32)).wrapping_add((({ let __a: u32 = (codec_input).format_10bpp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((((6 as i32)) as u32)))))))))) as u8);
    } else {
        cr_index_y = (((((((3 as i32)) as u32)).wrapping_add(((bit_coeff).wrapping_mul((((((6 as i32)) as u32)).wrapping_add((({ let __a: u32 = (codec_input).format_10bpp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((((6 as i32)) as u32)))))))))) as u8);
        cr_index_c = (((((((4 as i32)) as u32)).wrapping_add(((bit_coeff).wrapping_mul((((((6 as i32)) as u32)).wrapping_add((({ let __a: u32 = (codec_input).format_10bpp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((((6 as i32)) as u32)))))))))) as u8);
        cr_index_uni = (((((((5 as i32)) as u32)).wrapping_add(((bit_coeff).wrapping_mul((((((6 as i32)) as u32)).wrapping_add((({ let __a: u32 = (codec_input).format_10bpp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((((6 as i32)) as u32)))))))))) as u8);
    }
    if (((codec_input).decoder_or_encoder) == ((((2 as i32)) as u32))) {
        (*(compression_factor)).dpb_cf_y = (*((((((((&raw mut (dpbopb_ubwc30_cr_table_cratio_iris35))) as *mut [u32; 18])).wrapping_offset((cr_index_entry) as isize))) as *mut u32)).wrapping_offset((cr_index_y) as isize));
        (*(compression_factor)).dpb_cf_cbcr = (*((((((((&raw mut (dpbopb_ubwc30_cr_table_cratio_iris35))) as *mut [u32; 18])).wrapping_offset((cr_index_entry) as isize))) as *mut u32)).wrapping_offset((cr_index_c) as isize));
        (*(compression_factor)).opb_cf_ycbcr = (*((((((((&raw mut (dpbopb_ubwc30_cr_table_cratio_iris35))) as *mut [u32; 18])).wrapping_offset((cr_index_entry) as isize))) as *mut u32)).wrapping_offset((cr_index_uni) as isize));
        if (((codec_input).regression_mode) == ((((3 as i32)) as u32))) {
            if (((codec_input).cr_dpb) != ((0 as u32))) {
                (*(compression_factor)).dpb_cf_y = (codec_input).cr_dpb;
                (*(compression_factor)).dpb_cf_cbcr = (codec_input).cr_dpb;
            }
            if (((codec_input).cr_opb) != ((0 as u32))) {
                (*(compression_factor)).opb_cf_ycbcr = (codec_input).cr_opb;
            }
        }
    } else {
        if ((frame_width) < ((((3840 as i32)) as u32))) {
            (*(compression_factor)).ipb_cr = (*((((((((&raw mut (ipblossless_ubwc30_cr_table_cratio_iris35))) as *mut [u32; 18])).wrapping_offset((cr_index_entry) as isize))) as *mut u32)).wrapping_offset((cr_index_uni) as isize));
            (*(compression_factor)).ipb_cr_y = (*((((((((&raw mut (ipblossless_ubwc30_cr_table_cratio_iris35))) as *mut [u32; 18])).wrapping_offset((cr_index_entry) as isize))) as *mut u32)).wrapping_offset((cr_index_y) as isize));
        } else {
            (*(compression_factor)).ipb_cr = (*((((((((&raw mut (ipblossy_ubwc30_cr_table_cratio_iris35))) as *mut [u32; 18])).wrapping_offset((cr_index_entry) as isize))) as *mut u32)).wrapping_offset((cr_index_uni) as isize));
            (*(compression_factor)).ipb_cr_y = (*((((((((&raw mut (ipblossy_ubwc30_cr_table_cratio_iris35))) as *mut [u32; 18])).wrapping_offset((cr_index_entry) as isize))) as *mut u32)).wrapping_offset((cr_index_y) as isize));
        }
        (*(compression_factor)).dpb_cf_y = (*((((((((&raw mut (rpb_ubwc30_cr_table_cratio_iris35))) as *mut [u32; 18])).wrapping_offset((cr_index_entry) as isize))) as *mut u32)).wrapping_offset((cr_index_y) as isize));
        (*(compression_factor)).dpb_cf_cbcr = (*((((((((&raw mut (rpb_ubwc30_cr_table_cratio_iris35))) as *mut [u32; 18])).wrapping_offset((cr_index_entry) as isize))) as *mut u32)).wrapping_offset((cr_index_c) as isize));
        if (((codec_input).regression_mode) == ((((3 as i32)) as u32))) {
            if (((codec_input).cr_rpb) != ((0 as u32))) {
                (*(compression_factor)).dpb_cf_y = (codec_input).cr_rpb;
                (*(compression_factor)).dpb_cf_cbcr = (codec_input).cr_rpb;
            }
            if (((codec_input).cr_ipb) != ((0 as u32))) {
                (*(compression_factor)).ipb_cr = (codec_input).cr_ipb;
                (*(compression_factor)).ipb_cr_y = (codec_input).cr_ipb;
            }
        }
    }
    return (0 as u32);
}

// source line 215
unsafe extern "C" fn calculate_bandwidth_decoder_iris35(mut codec_input: api_calculation_input, mut codec_output: *mut api_calculation_bw_output) -> i32 {
    let mut frame_width: u32 = 0 as u32;
    let mut frame_height: u32 = 0 as u32;
    let mut frame_lcu_size: u32 = (((16 as i32)) as u32);
    let mut lcu_per_frame: u32 = 0 as u32;
    let mut target_bitrate: u32 = 0 as u32;
    let mut collocated_bytes_per_lcu: u32 = (((16 as i32)) as u32);
    let mut av1d_segment_read_per_lcu: u32 = 0 as u32;
    let mut av1d_fe_leftlinebuffer_perlcu_tileboudary: u32 = 0 as u32;
    let mut frame420_y_bw_linear_8bpp: u32 = 0 as u32;
    let mut frame420_y_bw_no_ubwc_tile_10bpp: u32 = 0 as u32;
    let mut frame420_y_bw_linear_10bpp: u32 = 0 as u32;
    let mut ubwc_tile_w: u16 = 0 as u16;
    let mut ubwc_tile_h: u16 = 0 as u16;
    let mut dpb_compression_factor_y: u32 = 0 as u32;
    let mut dpb_compression_factor_cbcr: u32 = 0 as u32;
    let mut reconstructed_write_bw_factor_rd: u32 = 0 as u32;
    let mut reference_y_read_bw_factor: u32 = 0 as u32;
    let mut reference_cbcr_read_bw_factor: u32 = 0 as u32;
    let mut decoder_vsp_read_factor: u32 = (((6 as i32)) as u32);
    let mut bins_to_bits_factor: u32 = (((4 as i32)) as u32);
    let mut dpb_to_opb_ratios_ds: u32 = (((100 as i32)) as u32);
    let mut llc_enabled_ref_y_rd: u8 = (((1 as i32)) as u8);
    let mut llc_enable_ref_crcb_rd: u8 = (((1 as i32)) as u8);
    let mut llc_enabled_bse_tlb: u8 = (((1 as i32)) as u8);
    let mut llc_enable_probtable_av1d_21pipe: u8 = (0 as u8);
    let mut opb_compression_factor_ycbcr: u32 = 0 as u32;
    let mut dpb_ubwc_tile_width_pixels: u32 = 0 as u32;
    let mut dpb_ubwc_tile_height_pixels: u32 = 0 as u32;
    let mut decoder_frame_complexity_factor: u32 = 0 as u32;
    let mut llc_saving: u32 = (((120 as i32)) as u32);
    let mut av1_tile_numbers: u16 = 0 as u16;
    let mut av1_collated_seg_buffer_rd_wr: u32 = 0 as u32;
    let mut av1_probability_table_rdwr_bytesperframe: u32 = (((22784 as i32)) as u32);
    let mut av1_fe_left_line_buffer_rdwr: u32 = 0 as u32;
    let mut bse_tlb_byte_per_lcu: u32 = (0 as u32);
    let mut large_bw_calculation_fp: u32 = (0 as u32);
    llc_enabled_ref_y_rd = (((if ((codec_input).status_llc_onoff) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
    llc_enable_ref_crcb_rd = (((if ((codec_input).status_llc_onoff) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
    llc_enabled_bse_tlb = (((if ((codec_input).status_llc_onoff) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
    frame_width = (codec_input).frame_width;
    frame_height = (codec_input).frame_height;
    if (((((codec_input).codec) == ((((1 as i32)) as u32)))) || ((((codec_input).codec) == ((0 as u32))))) {
        frame_lcu_size = (((16 as i32)) as u32);
        collocated_bytes_per_lcu = (((16 as i32)) as u32);
        llc_saving = (((120 as i32)) as u32);
    } else {
        if (((codec_input).codec) == ((((2 as i32)) as u32))) {
            if (((codec_input).lcu_size) == ((((32 as i32)) as u32))) {
                frame_lcu_size = (((32 as i32)) as u32);
                collocated_bytes_per_lcu = (((64 as i32)) as u32);
                llc_saving = (((114 as i32)) as u32);
            } else {
                if (((codec_input).lcu_size) == ((((64 as i32)) as u32))) {
                    frame_lcu_size = (((64 as i32)) as u32);
                    collocated_bytes_per_lcu = (((256 as i32)) as u32);
                    llc_saving = (((107 as i32)) as u32);
                }
            }
        } else {
            if (((codec_input).codec) == ((((3 as i32)) as u32))) {
                if (((codec_input).lcu_size) == ((((32 as i32)) as u32))) {
                    frame_lcu_size = (((32 as i32)) as u32);
                    collocated_bytes_per_lcu = (((64 as i32)) as u32);
                    llc_saving = (((114 as i32)) as u32);
                } else {
                    if (((codec_input).lcu_size) == ((((64 as i32)) as u32))) {
                        frame_lcu_size = (((64 as i32)) as u32);
                        collocated_bytes_per_lcu = (((256 as i32)) as u32);
                        llc_saving = (((107 as i32)) as u32);
                    }
                }
            } else {
                if (((codec_input).codec) == ((((4 as i32)) as u32))) {
                    let mut av1d_leftline_cdef: u32 = (((4736 as i32)) as u32);
                    let mut av1d_leftline_scaling: u32 = (((4992 as i32)) as u32);
                    let mut av1d_leftline_fg: u32 = (((1280 as i32)) as u32);
                    let mut av1d_leftline_lr: u32 = (((3584 as i32)) as u32);
                    av1d_fe_leftlinebuffer_perlcu_tileboudary = ((((((av1d_leftline_cdef).wrapping_add(av1d_leftline_scaling))).wrapping_add(av1d_leftline_fg))).wrapping_add(av1d_leftline_lr));
                    if (((codec_input).lcu_size) == ((((128 as i32)) as u32))) {
                        frame_lcu_size = (((128 as i32)) as u32);
                        collocated_bytes_per_lcu = (((2048 as i32)) as u32);
                        av1d_segment_read_per_lcu = (((512 as i32)) as u32);
                        llc_saving = (((104 as i32)) as u32);
                    } else {
                        if (((codec_input).lcu_size) == ((((32 as i32)) as u32))) {
                            frame_lcu_size = (((32 as i32)) as u32);
                            collocated_bytes_per_lcu = (((128 as i32)) as u32);
                            av1d_segment_read_per_lcu = (((32 as i32)) as u32);
                            av1d_fe_leftlinebuffer_perlcu_tileboudary = { let __a: u32 = av1d_fe_leftlinebuffer_perlcu_tileboudary; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                            llc_saving = (((114 as i32)) as u32);
                        } else {
                            if (((codec_input).lcu_size) == ((((64 as i32)) as u32))) {
                                frame_lcu_size = (((64 as i32)) as u32);
                                collocated_bytes_per_lcu = (((512 as i32)) as u32);
                                av1d_segment_read_per_lcu = (((128 as i32)) as u32);
                                av1d_fe_leftlinebuffer_perlcu_tileboudary = { let __a: u32 = av1d_fe_leftlinebuffer_perlcu_tileboudary; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                                llc_saving = (((107 as i32)) as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    lcu_per_frame = calculate_number_lcus_iris35(frame_width, frame_height, frame_lcu_size);
    target_bitrate = (codec_input).bitrate_mbps;
    ubwc_tile_w = (((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { (32 as i32) } else { (if (({ let __a: u32 = (codec_input).format_10bpp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) { (48 as i32) } else { (32 as i32) }) })) as u16);
    ubwc_tile_h = (((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { (8 as i32) } else { (4 as i32) })) as u16);
    frame420_y_bw_linear_8bpp = { let __a: u32 = (({ let __a: u32 = ((((((calculate_number_ubwctiles_iris35(frame_width, frame_height, (((32 as i32)) as u32), (((8 as i32)) as u32))).wrapping_mul((((256 as i32)) as u32)))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    frame420_y_bw_no_ubwc_tile_10bpp = { let __a: u32 = (({ let __a: u32 = ((((((calculate_number_ubwctiles_iris35(frame_width, frame_height, ((ubwc_tile_w) as u32), ((ubwc_tile_h) as u32))).wrapping_mul((((256 as i32)) as u32)))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    frame420_y_bw_linear_10bpp = { let __a: u32 = (({ let __a: u32 = ((((((((frame_width).wrapping_mul(frame_height))).wrapping_mul((codec_input).frame_rate))).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    get_compression_factors_iris35((((&raw mut (compression_factor_iris35))) as *mut compression_factors), codec_input);
    dpb_compression_factor_y = (compression_factor_iris35).dpb_cf_y;
    dpb_compression_factor_cbcr = (compression_factor_iris35).dpb_cf_cbcr;
    opb_compression_factor_ycbcr = (compression_factor_iris35).opb_cf_ycbcr;
    dpb_ubwc_tile_width_pixels = ((ubwc_tile_w) as u32);
    dpb_ubwc_tile_height_pixels = ((ubwc_tile_h) as u32);
    decoder_frame_complexity_factor = (((if (((codec_input).complexity_setting) == ((0 as u32))) { (400 as i32) } else { (if (((codec_input).complexity_setting) == ((((1 as i32)) as u32))) { (266 as i32) } else { (100 as i32) }) })) as u32);
    reconstructed_write_bw_factor_rd = (((if (((codec_input).complexity_setting) == ((0 as u32))) { (105 as i32) } else { (100 as i32) })) as u32);
    reference_y_read_bw_factor = llc_saving;
    reference_cbcr_read_bw_factor = llc_saving;
    if (((codec_input).codec) == ((((4 as i32)) as u32))) {
        let mut av1tile_index_entry: u8 = 0 as u8;
        let mut av1tile_complexity: u8 = 0 as u8;
        if ((((frame_width).wrapping_mul(frame_height))) <= ((((921600 as i32)) as u32))) {
            av1tile_index_entry = (((4 as i32)) as u8);
        } else {
            if ((((frame_width).wrapping_mul(frame_height))) <= ((((2073600 as i32)) as u32))) {
                av1tile_index_entry = (0 as u8);
            } else {
                if ((((frame_width).wrapping_mul(frame_height))) <= ((((3686400 as i32)) as u32))) {
                    av1tile_index_entry = (((5 as i32)) as u8);
                } else {
                    if ((((frame_width).wrapping_mul(frame_height))) <= ((((9437184 as i32)) as u32))) {
                        av1tile_index_entry = (((1 as i32)) as u8);
                    } else {
                        av1tile_index_entry = (((6 as i32)) as u8);
                    }
                }
            }
        }
        if (((codec_input).complexity_setting) != ((0 as u32))) {
            av1tile_complexity = (((1 as i32)) as u8);
        } else {
            av1tile_complexity = (0 as u8);
        }
        av1_tile_numbers = (((*((((((((&raw mut (av1_num_tiles_iris35))) as *mut [u32; 3])).wrapping_offset((av1tile_index_entry) as isize))) as *mut u32)).wrapping_offset((av1tile_complexity) as isize))) as u16);
        av1_collated_seg_buffer_rd_wr = { let __a: u32 = (({ let __a: u32 = ((((((av1d_segment_read_per_lcu).wrapping_mul(lcu_per_frame))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        av1_fe_left_line_buffer_rdwr = { let __a: u32 = (({ let __a: u32 = (({ let __a: u32 = ((((((av1d_fe_leftlinebuffer_perlcu_tileboudary).wrapping_mul(frame_height))).wrapping_mul((((if ((((av1_tile_numbers) as i32)) > ((1 as i32))) { { let __a: i32 = ((av1_tile_numbers) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } } else { (0 as i32) })) as u32)))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(((frame_lcu_size).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = frame_lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    if (((codec_input).codec) == ((((2 as i32)) as u32))) {
        if (((codec_input).lcu_size) == ((((32 as i32)) as u32))) {
            bse_tlb_byte_per_lcu = (((64 as i32)) as u32);
        } else {
            if (((codec_input).lcu_size) == ((((16 as i32)) as u32))) {
                bse_tlb_byte_per_lcu = (((32 as i32)) as u32);
            } else {
                bse_tlb_byte_per_lcu = (((128 as i32)) as u32);
            }
        }
    } else {
        if (((((codec_input).codec) == ((((1 as i32)) as u32)))) || ((((codec_input).codec) == ((0 as u32))))) {
            bse_tlb_byte_per_lcu = (((64 as i32)) as u32);
        } else {
            if (((codec_input).codec) == ((((3 as i32)) as u32))) {
                bse_tlb_byte_per_lcu = (((304 as i32)) as u32);
            } else {
                if (((codec_input).codec) == ((((4 as i32)) as u32))) {
                    if (((codec_input).lcu_size) == ((((128 as i32)) as u32))) {
                        bse_tlb_byte_per_lcu = (((2064 as i32)) as u32);
                    } else {
                        if (((codec_input).lcu_size) == ((((64 as i32)) as u32))) {
                            bse_tlb_byte_per_lcu = (((1056 as i32)) as u32);
                        } else {
                            if (((codec_input).lcu_size) == ((((32 as i32)) as u32))) {
                                bse_tlb_byte_per_lcu = (((129 as i32)) as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    (*(codec_output)).noc_bw_rd = (0 as u32);
    (*(codec_output)).noc_bw_wr = (0 as u32);
    (*(codec_output)).ddr_bw_rd = (0 as u32);
    (*(codec_output)).ddr_bw_wr = (0 as u32);
    large_bw_calculation_fp = (0 as u32);
    large_bw_calculation_fp = { let __a: u32 = ((((target_bitrate).wrapping_mul(decoder_vsp_read_factor))).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).vsp_read_noc = large_bw_calculation_fp;
    (*(codec_output)).vsp_read_ddr = (*(codec_output)).vsp_read_noc;
    large_bw_calculation_fp = { let __a: u32 = ((((target_bitrate).wrapping_mul(bins_to_bits_factor))).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).vsp_write_noc = large_bw_calculation_fp;
    (*(codec_output)).vsp_write_ddr = (*(codec_output)).vsp_write_noc;
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).vsp_read_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).vsp_read_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).vsp_write_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).vsp_write_ddr); *__lp = __nv; __nv };
    large_bw_calculation_fp = (0 as u32);
    large_bw_calculation_fp = { let __a: u32 = (({ let __a: u32 = ((((((collocated_bytes_per_lcu).wrapping_mul(lcu_per_frame))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).collocated_rd_noc = large_bw_calculation_fp;
    (*(codec_output)).collocated_wr_noc = (*(codec_output)).collocated_rd_noc;
    (*(codec_output)).collocated_rd_ddr = (*(codec_output)).collocated_rd_noc;
    (*(codec_output)).collocated_wr_ddr = (*(codec_output)).collocated_wr_noc;
    (*(codec_output)).collocated_rd_wr_total_noc = (((*(codec_output)).collocated_rd_noc).wrapping_add((*(codec_output)).collocated_wr_noc));
    (*(codec_output)).collocated_rd_wr_total_ddr = (*(codec_output)).collocated_rd_wr_total_noc;
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).collocated_rd_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).collocated_wr_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).collocated_rd_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).collocated_wr_ddr); *__lp = __nv; __nv };
    large_bw_calculation_fp = (0 as u32);
    large_bw_calculation_fp = (((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { frame420_y_bw_linear_8bpp } else { frame420_y_bw_no_ubwc_tile_10bpp })).wrapping_mul(decoder_frame_complexity_factor));
    large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_add(dpb_compression_factor_y))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = dpb_compression_factor_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).dpb_rd_y_noc = large_bw_calculation_fp;
    large_bw_calculation_fp = (((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { frame420_y_bw_linear_8bpp } else { frame420_y_bw_no_ubwc_tile_10bpp })).wrapping_mul(decoder_frame_complexity_factor));
    large_bw_calculation_fp = { let __a: u32 = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_add(dpb_compression_factor_cbcr))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = dpb_compression_factor_cbcr; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).dpb_rd_crcb_noc = large_bw_calculation_fp;
    (*(codec_output)).dpb_rdwr_duetooverlap_noc = (0 as u32);
    large_bw_calculation_fp = (((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { frame420_y_bw_linear_8bpp } else { frame420_y_bw_no_ubwc_tile_10bpp })).wrapping_mul(reconstructed_write_bw_factor_rd));
    large_bw_calculation_fp = ((large_bw_calculation_fp).wrapping_mul((({ let __a: u32 = dpb_compression_factor_y; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(dpb_compression_factor_cbcr))));
    large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_add(dpb_compression_factor_y))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = dpb_compression_factor_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_add(dpb_compression_factor_cbcr))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = dpb_compression_factor_cbcr; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).dpb_wr_noc = large_bw_calculation_fp;
    (*(codec_output)).dpb_rd_y_ddr = (if (((llc_enabled_ref_y_rd) as i32)) != 0 { { let __a: u32 = (((((((*(codec_output)).dpb_rd_y_noc).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(reference_y_read_bw_factor))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = reference_y_read_bw_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (*(codec_output)).dpb_rd_y_noc });
    (*(codec_output)).dpb_rd_crcb_ddr = (if (((llc_enable_ref_crcb_rd) as i32)) != 0 { { let __a: u32 = (((((((*(codec_output)).dpb_rd_crcb_noc).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(reference_cbcr_read_bw_factor))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = reference_cbcr_read_bw_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (*(codec_output)).dpb_rd_crcb_noc });
    (*(codec_output)).dpb_rdwr_duetooverlap_ddr = (0 as u32);
    (*(codec_output)).dpb_wr_ddr = (*(codec_output)).dpb_wr_noc;
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rd_y_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rd_crcb_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rdwr_duetooverlap_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_wr_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rd_y_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rd_crcb_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rdwr_duetooverlap_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_wr_ddr); *__lp = __nv; __nv };
    if ((((codec_input).linear_opb) != 0) || (((codec_input).split_opb) != 0)) {
        if ((codec_input).linear_opb) != 0 {
            if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) {
                large_bw_calculation_fp = { let __a: u32 = ((frame420_y_bw_linear_8bpp).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_mul((((100 as i32)) as u32)))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = dpb_to_opb_ratios_ds; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(codec_output)).opb_write_total_noc = large_bw_calculation_fp;
            } else {
                large_bw_calculation_fp = { let __a: u32 = ((frame420_y_bw_linear_10bpp).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_mul((((100 as i32)) as u32)))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = dpb_to_opb_ratios_ds; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(codec_output)).opb_write_total_noc = large_bw_calculation_fp;
            }
        } else {
            if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) {
                large_bw_calculation_fp = { let __a: u32 = (((((({ let __a: u32 = ((frame420_y_bw_linear_8bpp).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(opb_compression_factor_ycbcr))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = opb_compression_factor_ycbcr; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_mul((((100 as i32)) as u32)))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = dpb_to_opb_ratios_ds; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(codec_output)).opb_write_total_noc = large_bw_calculation_fp;
            } else {
                large_bw_calculation_fp = { let __a: u32 = (((((({ let __a: u32 = ((frame420_y_bw_no_ubwc_tile_10bpp).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(opb_compression_factor_ycbcr))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = opb_compression_factor_ycbcr; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_mul((((100 as i32)) as u32)))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = dpb_to_opb_ratios_ds; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(codec_output)).opb_write_total_noc = large_bw_calculation_fp;
            }
        }
    } else {
        (*(codec_output)).opb_write_total_noc = (0 as u32);
    }
    (*(codec_output)).opb_write_total_ddr = (*(codec_output)).opb_write_total_noc;
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).opb_write_total_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).opb_write_total_ddr); *__lp = __nv; __nv };
    large_bw_calculation_fp = { let __a: u32 = (({ let __a: u32 = ((((((bse_tlb_byte_per_lcu).wrapping_mul(lcu_per_frame))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).bse_tlb_rd_noc = large_bw_calculation_fp;
    if (llc_enabled_bse_tlb) != 0 {
        (*(codec_output)).bse_tlb_rd_ddr = (0 as u32);
    } else {
        (*(codec_output)).bse_tlb_rd_ddr = (*(codec_output)).bse_tlb_rd_noc;
    }
    (*(codec_output)).bse_tlb_wr_noc = (*(codec_output)).bse_tlb_rd_noc;
    if (llc_enabled_bse_tlb) != 0 {
        (*(codec_output)).bse_tlb_wr_ddr = (0 as u32);
    } else {
        (*(codec_output)).bse_tlb_wr_ddr = (*(codec_output)).bse_tlb_wr_noc;
    }
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).bse_tlb_rd_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).bse_tlb_rd_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).bse_tlb_wr_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).bse_tlb_wr_ddr); *__lp = __nv; __nv };
    if (((codec_input).codec) == ((((4 as i32)) as u32))) {
        (*(codec_output)).statistics_rd_noc = ((((av1_collated_seg_buffer_rd_wr).wrapping_add({ let __a: u32 = { let __a: u32 = ((av1_probability_table_rdwr_bytesperframe).wrapping_mul(((av1_tile_numbers) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add(av1_fe_left_line_buffer_rdwr));
        (*(codec_output)).statistics_wr_noc = ((((av1_collated_seg_buffer_rd_wr).wrapping_add({ let __a: u32 = { let __a: u32 = ((av1_probability_table_rdwr_bytesperframe).wrapping_mul(((av1_tile_numbers) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add(av1_fe_left_line_buffer_rdwr));
        if (llc_enable_probtable_av1d_21pipe) != 0 {
            (*(codec_output)).statistics_rd_ddr = (((*(codec_output)).statistics_rd_noc).wrapping_sub({ let __a: u32 = { let __a: u32 = ((av1_probability_table_rdwr_bytesperframe).wrapping_mul(((av1_tile_numbers) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
            (*(codec_output)).statistics_wr_ddr = (((*(codec_output)).statistics_wr_noc).wrapping_sub({ let __a: u32 = { let __a: u32 = ((av1_probability_table_rdwr_bytesperframe).wrapping_mul(((av1_tile_numbers) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
        } else {
            (*(codec_output)).statistics_rd_ddr = (*(codec_output)).statistics_rd_noc;
            (*(codec_output)).statistics_wr_ddr = (*(codec_output)).statistics_wr_noc;
        }
        { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).statistics_rd_noc); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).statistics_rd_ddr); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).statistics_wr_noc); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).statistics_wr_ddr); *__lp = __nv; __nv };
    }
    (*(codec_output)).mmu_rd_ddr = (0 as u32);
    (*(codec_output)).mmu_rd_noc = (0 as u32);
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).mmu_rd_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).mmu_rd_ddr); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 642
unsafe extern "C" fn calculate_bandwidth_encoder_iris35(mut codec_input: api_calculation_input, mut codec_output: *mut api_calculation_bw_output) -> i32 {
    let mut frame_width: u32 = 0 as u32;
    let mut frame_height: u32 = 0 as u32;
    let mut frame_lcu_size: u32 = 0 as u32;
    let mut lcu_per_frame: u32 = 0 as u32;
    let mut target_bitrate: u32 = 0 as u32;
    let mut collocated_bytes_per_lcu: u32 = 0 as u32;
    let mut frame420_y_bw_linear_8bpp: u32 = 0 as u32;
    let mut frame420_y_bw_no_ubwc_tile_10bpp: u32 = 0 as u32;
    let mut frame420_y_bw_linear_10bpp: u32 = 0 as u32;
    let mut ubwc_tile_w: u16 = 0 as u16;
    let mut ubwc_tile_h: u16 = 0 as u16;
    let mut dpb_compression_factor_y: u32 = 0 as u32;
    let mut dpb_compression_factor_cbcr: u32 = 0 as u32;
    let mut reconstructed_write_bw_factor_rd: u32 = 0 as u32;
    let mut reference_y_read_bw_factor: u32 = 0 as u32;
    let mut reference_crcb_read_bw_factor: u32 = 0 as u32;
    let mut en_vertical_tiles_width: u32 = (((960 as i32)) as u32);
    let mut en_rotation_90_270: u8 = (0 as u8);
    let mut en_llc_enable_ref_rd_crcb: u8 = (0 as u8);
    let mut en_llc_enable_rec_wr_uncompleted: u8 = (0 as u8);
    let mut en_llc_enable_ref_rd_y_overlap: u8 = (0 as u8);
    let mut en_bins_to_bits_factor: u32 = (((4 as i32)) as u32);
    let mut en_search_windows_size_horizontal: u32 = (((96 as i32)) as u32);
    let mut en_tile_number: u32 = 0 as u32;
    let mut ipb_compression_factor_y: u32 = 0 as u32;
    let mut ipb_compression_factor: u32 = 0 as u32;
    let mut large_bw_calculation_fp: u32 = (0 as u32);
    let mut bse_tlb_byte_per_lcu: u32 = (0 as u32);
    let mut llc_enabled_bse_tlb: u8 = (((1 as i32)) as u8);
    llc_enabled_bse_tlb = (((if ((codec_input).status_llc_onoff) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
    frame_width = (codec_input).frame_width;
    frame_height = (codec_input).frame_height;
    if (((((codec_input).codec) == ((((1 as i32)) as u32)))) || ((((codec_input).codec) == ((0 as u32))))) {
        frame_lcu_size = (((16 as i32)) as u32);
        collocated_bytes_per_lcu = (((16 as i32)) as u32);
    } else {
        if (((codec_input).codec) == ((((2 as i32)) as u32))) {
            frame_lcu_size = (((32 as i32)) as u32);
            collocated_bytes_per_lcu = (((64 as i32)) as u32);
        } else {
            frame_lcu_size = (((16 as i32)) as u32);
            collocated_bytes_per_lcu = (((16 as i32)) as u32);
        }
    }
    lcu_per_frame = calculate_number_lcus_iris35(frame_width, frame_height, frame_lcu_size);
    bse_tlb_byte_per_lcu = (((16 as i32)) as u32);
    target_bitrate = (codec_input).bitrate_mbps;
    ubwc_tile_w = (((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { (32 as i32) } else { (if (({ let __a: u32 = (codec_input).format_10bpp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) { (48 as i32) } else { (32 as i32) }) })) as u16);
    ubwc_tile_h = (((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { (8 as i32) } else { (4 as i32) })) as u16);
    if (((codec_input).ipb_yuvrgb) == ((0 as u32))) {
        frame420_y_bw_linear_8bpp = { let __a: u32 = (({ let __a: u32 = ((((((calculate_number_ubwctiles_iris35(frame_width, frame_height, (((32 as i32)) as u32), (((8 as i32)) as u32))).wrapping_mul((((256 as i32)) as u32)))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        frame420_y_bw_linear_8bpp = { let __a: u32 = (({ let __a: u32 = ((((((calculate_number_ubwctiles_iris35(frame_width, frame_height, (((16 as i32)) as u32), (((4 as i32)) as u32))).wrapping_mul((((256 as i32)) as u32)))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    frame420_y_bw_no_ubwc_tile_10bpp = { let __a: u32 = (({ let __a: u32 = ((((((calculate_number_ubwctiles_iris35(frame_width, frame_height, (((48 as i32)) as u32), (((4 as i32)) as u32))).wrapping_mul((((256 as i32)) as u32)))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    frame420_y_bw_linear_10bpp = { let __a: u32 = (({ let __a: u32 = ((((((((frame_width).wrapping_mul(frame_height))).wrapping_mul((codec_input).frame_rate))).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    get_compression_factors_iris35((((&raw mut (compression_factor_iris35))) as *mut compression_factors), codec_input);
    dpb_compression_factor_y = (compression_factor_iris35).dpb_cf_y;
    dpb_compression_factor_cbcr = (compression_factor_iris35).dpb_cf_cbcr;
    ipb_compression_factor_y = (compression_factor_iris35).ipb_cr_y;
    ipb_compression_factor = (compression_factor_iris35).ipb_cr;
    if (((codec_input).hierachical_layer) == ((0 as u32))) {
        en_vertical_tiles_width = sun_P_en_vertical_tiles_width;
        en_search_windows_size_horizontal = sun_P_en_search_windows_size_horizontal;
    } else {
        if (((((codec_input).hierachical_layer) >= ((((1 as i32)) as u32)))) && ((((codec_input).hierachical_layer) <= ((((3 as i32)) as u32))))) {
            en_vertical_tiles_width = sun_B_2REFP_en_vertical_tiles_width;
            en_search_windows_size_horizontal = ((((sun_B_2REFP_en_search_windows_size_horizontal).wrapping_add(sun_P_en_search_windows_size_horizontal))) >> (((1 as i32)) as u32));
        }
    }
    en_tile_number = (if ({ let __a: u32 = frame_width; let __b: u32 = en_vertical_tiles_width; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 { (({ let __a: u32 = frame_width; let __b: u32 = en_vertical_tiles_width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32))) } else { { let __a: u32 = frame_width; let __b: u32 = en_vertical_tiles_width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
    en_tile_number = ((en_tile_number).wrapping_mul((((100 as i32)) as u32)));
    reconstructed_write_bw_factor_rd = (({ let __a: u32 = ((((((((((en_tile_number).wrapping_sub((((100 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul({ let __a: u32 = (((((codec_input).lcu_size).wrapping_add(((ubwc_tile_w) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ((ubwc_tile_w) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul(((ubwc_tile_w) as u32)))).wrapping_add(((frame_width).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = frame_width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((100 as i32)) as u32)));
    reference_y_read_bw_factor = (({ let __a: u32 = ((((((((((en_tile_number).wrapping_sub((((100 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul({ let __a: u32 = ((((en_search_windows_size_horizontal).wrapping_add(((ubwc_tile_w) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ((ubwc_tile_w) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul(((ubwc_tile_w) as u32)))).wrapping_add(((frame_width).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = frame_width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((100 as i32)) as u32)));
    reference_crcb_read_bw_factor = (((150 as i32)) as u32);
    (*(codec_output)).noc_bw_rd = (0 as u32);
    (*(codec_output)).noc_bw_wr = (0 as u32);
    (*(codec_output)).ddr_bw_rd = (0 as u32);
    (*(codec_output)).ddr_bw_wr = (0 as u32);
    large_bw_calculation_fp = { let __a: u32 = ((((target_bitrate).wrapping_mul(en_bins_to_bits_factor))).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).vsp_read_noc = large_bw_calculation_fp;
    (*(codec_output)).vsp_read_ddr = (*(codec_output)).vsp_read_noc;
    large_bw_calculation_fp = { let __a: u32 = ((target_bitrate).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).vsp_write_noc = (((*(codec_output)).vsp_read_noc).wrapping_add(large_bw_calculation_fp));
    (*(codec_output)).vsp_write_ddr = (*(codec_output)).vsp_write_noc;
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).vsp_read_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).vsp_read_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).vsp_write_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).vsp_write_ddr); *__lp = __nv; __nv };
    large_bw_calculation_fp = { let __a: u32 = (({ let __a: u32 = ((((((collocated_bytes_per_lcu).wrapping_mul(lcu_per_frame))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).collocated_rd_noc = large_bw_calculation_fp;
    (*(codec_output)).collocated_wr_noc = (*(codec_output)).collocated_rd_noc;
    (*(codec_output)).collocated_rd_ddr = (*(codec_output)).collocated_rd_noc;
    (*(codec_output)).collocated_wr_ddr = (*(codec_output)).collocated_wr_noc;
    (*(codec_output)).collocated_rd_wr_total_noc = (((*(codec_output)).collocated_rd_noc).wrapping_add((*(codec_output)).collocated_wr_noc));
    (*(codec_output)).collocated_rd_wr_total_ddr = (*(codec_output)).collocated_rd_wr_total_noc;
    if (((codec_input).hierachical_layer) == ((((7 as i32)) as u32))) {
        (*(codec_output)).collocated_rd_noc = (0 as u32);
        (*(codec_output)).collocated_wr_noc = (0 as u32);
        (*(codec_output)).collocated_rd_ddr = (0 as u32);
        (*(codec_output)).collocated_wr_ddr = (0 as u32);
        (*(codec_output)).collocated_rd_wr_total_noc = (0 as u32);
        (*(codec_output)).collocated_rd_wr_total_ddr = (0 as u32);
    }
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).collocated_rd_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).collocated_wr_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).collocated_rd_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).collocated_wr_ddr); *__lp = __nv; __nv };
    large_bw_calculation_fp = (0 as u32);
    large_bw_calculation_fp = (((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { frame420_y_bw_linear_8bpp } else { frame420_y_bw_no_ubwc_tile_10bpp })).wrapping_mul(reference_y_read_bw_factor));
    large_bw_calculation_fp = ((large_bw_calculation_fp).wrapping_mul((*((((&raw mut (sun_en_readfactor))) as *mut u32)).wrapping_offset(((codec_input).hierachical_layer) as isize))));
    large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_add(dpb_compression_factor_y))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = dpb_compression_factor_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    large_bw_calculation_fp = { let __a: u32 = ((large_bw_calculation_fp).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).dpb_rd_y_noc = large_bw_calculation_fp;
    large_bw_calculation_fp = (0 as u32);
    large_bw_calculation_fp = { let __a: u32 = (((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { frame420_y_bw_linear_8bpp } else { frame420_y_bw_no_ubwc_tile_10bpp })).wrapping_mul(reference_crcb_read_bw_factor)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    large_bw_calculation_fp = ((large_bw_calculation_fp).wrapping_mul((*((((&raw mut (sun_en_readfactor))) as *mut u32)).wrapping_offset(((codec_input).hierachical_layer) as isize))));
    large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_add(dpb_compression_factor_cbcr))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = dpb_compression_factor_cbcr; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    large_bw_calculation_fp = { let __a: u32 = ((large_bw_calculation_fp).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).dpb_rd_crcb_noc = large_bw_calculation_fp;
    large_bw_calculation_fp = (0 as u32);
    large_bw_calculation_fp = { let __a: u32 = (((((if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) { frame420_y_bw_linear_8bpp } else { frame420_y_bw_no_ubwc_tile_10bpp })).wrapping_mul(reconstructed_write_bw_factor_rd))).wrapping_mul((*((((&raw mut (sun_en_writefactor))) as *mut u32)).wrapping_offset(((codec_input).hierachical_layer) as isize)))); let __b: u32 = sun_en_frame_num_parallel; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    large_bw_calculation_fp = { let __a: u32 = ((large_bw_calculation_fp).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    large_bw_calculation_fp = ((large_bw_calculation_fp).wrapping_mul(((dpb_compression_factor_cbcr).wrapping_add({ let __a: u32 = dpb_compression_factor_y; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))));
    large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_add(dpb_compression_factor_y))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = dpb_compression_factor_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_add(dpb_compression_factor_cbcr))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = dpb_compression_factor_cbcr; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).dpb_wr_noc = large_bw_calculation_fp;
    if (((((codec_input).frame_rate) >= ((((120 as i32)) as u32)))) && ((((codec_input).complexity_setting) != ((0 as u32))))) {
        (*(codec_output)).dpb_wr_noc = { let __a: u32 = (*(codec_output)).dpb_wr_noc; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    if (((((((codec_input).hierachical_layer) >= ((((1 as i32)) as u32)))) && ((((codec_input).hierachical_layer) <= ((((3 as i32)) as u32)))))) && ((((codec_input).complexity_setting) != ((0 as u32))))) {
        (*(codec_output)).dpb_wr_noc = { let __a: u32 = (*(codec_output)).dpb_wr_noc; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    large_bw_calculation_fp = (0 as u32);
    large_bw_calculation_fp = (((*(codec_output)).dpb_wr_noc).wrapping_mul(((reconstructed_write_bw_factor_rd).wrapping_sub((((100 as i32)) as u32)))));
    large_bw_calculation_fp = { let __a: u32 = ((((large_bw_calculation_fp).wrapping_add(reconstructed_write_bw_factor_rd))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = reconstructed_write_bw_factor_rd; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(codec_output)).dpb_rdwr_duetooverlap_noc = large_bw_calculation_fp;
    (*(codec_output)).dpb_rd_y_ddr = (if (((en_llc_enable_ref_rd_y_overlap) as i32)) != 0 { { let __a: u32 = (((((((*(codec_output)).dpb_rd_y_noc).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(reference_y_read_bw_factor))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = reference_y_read_bw_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (*(codec_output)).dpb_rd_y_noc });
    (*(codec_output)).dpb_rd_crcb_ddr = (if (((en_llc_enable_ref_rd_crcb) as i32)) != 0 { { let __a: u32 = (((((((*(codec_output)).dpb_rd_crcb_noc).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(reference_crcb_read_bw_factor))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = reference_crcb_read_bw_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (*(codec_output)).dpb_rd_crcb_noc });
    (*(codec_output)).dpb_rdwr_duetooverlap_ddr = (if (((en_llc_enable_rec_wr_uncompleted) as i32)) != 0 { (0 as u32) } else { (*(codec_output)).dpb_rdwr_duetooverlap_noc });
    (*(codec_output)).dpb_wr_ddr = (if (((en_llc_enable_rec_wr_uncompleted) as i32)) != 0 { (0 as u32) } else { (*(codec_output)).dpb_wr_noc });
    if (((codec_input).hierachical_layer) == ((((7 as i32)) as u32))) {
        (*(codec_output)).dpb_rd_y_noc = (0 as u32);
        (*(codec_output)).dpb_rd_crcb_noc = (0 as u32);
        (*(codec_output)).dpb_rdwr_duetooverlap_noc = (0 as u32);
        (*(codec_output)).dpb_wr_noc = (0 as u32);
        (*(codec_output)).dpb_rd_y_ddr = (0 as u32);
        (*(codec_output)).dpb_rd_crcb_ddr = (0 as u32);
        (*(codec_output)).dpb_rdwr_duetooverlap_ddr = (0 as u32);
        (*(codec_output)).dpb_wr_ddr = (0 as u32);
    }
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rd_y_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rd_crcb_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rdwr_duetooverlap_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_wr_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rd_y_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rd_crcb_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_rdwr_duetooverlap_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).dpb_wr_ddr); *__lp = __nv; __nv };
    if (((codec_input).bitdepth) == ((((8 as i32)) as u32))) {
        if (((codec_input).ipb_yuvrgb) == ((0 as u32))) {
            large_bw_calculation_fp = { let __a: u32 = ((frame420_y_bw_linear_8bpp).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            (*(codec_output)).ipb_rd_total_noc = large_bw_calculation_fp;
            if (((codec_input).linear_ipb) == ((0 as u32))) {
                (*(codec_output)).ipb_rd_total_noc = { let __a: u32 = ((((((large_bw_calculation_fp).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(ipb_compression_factor))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ipb_compression_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
        } else {
            large_bw_calculation_fp = frame420_y_bw_linear_8bpp;
            (*(codec_output)).ipb_rd_total_noc = large_bw_calculation_fp;
            if (((codec_input).linear_ipb) == ((0 as u32))) {
                if (((codec_input).complexity_setting) == ((0 as u32))) {
                    (*(codec_output)).ipb_rd_total_noc = { let __a: u32 = ((((((large_bw_calculation_fp).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(en_original_compression_factor_rgba_pwd_iris35))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = en_original_compression_factor_rgba_pwd_iris35; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                } else {
                    (*(codec_output)).ipb_rd_total_noc = { let __a: u32 = ((((((large_bw_calculation_fp).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(en_original_compression_factor_rgba_avg_iris35))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = en_original_compression_factor_rgba_avg_iris35; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
            }
        }
    } else {
        if (((codec_input).linear_ipb) == ((((1 as i32)) as u32))) {
            large_bw_calculation_fp = { let __a: u32 = ((frame420_y_bw_linear_10bpp).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            (*(codec_output)).ipb_rd_total_noc = large_bw_calculation_fp;
        } else {
            large_bw_calculation_fp = { let __a: u32 = (((({ let __a: u32 = ((frame420_y_bw_no_ubwc_tile_10bpp).wrapping_mul((((300 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(ipb_compression_factor))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ipb_compression_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            (*(codec_output)).ipb_rd_total_noc = large_bw_calculation_fp;
        }
    }
    if (en_rotation_90_270) != 0 {
        if (((codec_input).codec) == ((((2 as i32)) as u32))) {
            if (((((codec_input).bitdepth) == ((((8 as i32)) as u32)))) && ((((codec_input).ipb_yuvrgb) == ((0 as u32))))) {
                (*(codec_output)).ipb_rd_total_noc = (*(codec_output)).ipb_rd_total_noc;
            } else {
                (*(codec_output)).ipb_rd_total_noc = (((*(codec_output)).ipb_rd_total_noc).wrapping_mul((((3 as i32)) as u32)));
            }
        } else {
            (*(codec_output)).ipb_rd_total_noc = (((*(codec_output)).ipb_rd_total_noc).wrapping_mul((((2 as i32)) as u32)));
        }
    }
    (*(codec_output)).ipb_rd_total_ddr = (*(codec_output)).ipb_rd_total_noc;
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).ipb_rd_total_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).ipb_rd_total_ddr); *__lp = __nv; __nv };
    (*(codec_output)).bse_tlb_rd_noc = { let __a: u32 = (({ let __a: u32 = ((((((bse_tlb_byte_per_lcu).wrapping_mul(lcu_per_frame))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (llc_enabled_bse_tlb) != 0 {
        (*(codec_output)).bse_tlb_rd_ddr = (0 as u32);
    } else {
        (*(codec_output)).bse_tlb_rd_ddr = (*(codec_output)).bse_tlb_rd_noc;
    }
    (*(codec_output)).bse_tlb_wr_noc = (*(codec_output)).bse_tlb_rd_noc;
    if (llc_enabled_bse_tlb) != 0 {
        (*(codec_output)).bse_tlb_wr_ddr = (0 as u32);
    } else {
        (*(codec_output)).bse_tlb_wr_ddr = (*(codec_output)).bse_tlb_wr_noc;
    }
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).bse_tlb_rd_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).bse_tlb_rd_ddr); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).bse_tlb_wr_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_wr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).bse_tlb_wr_ddr); *__lp = __nv; __nv };
    (*(codec_output)).mmu_rd_ddr = (0 as u32);
    (*(codec_output)).mmu_rd_noc = (0 as u32);
    { let __lp = ((&raw mut (*(codec_output)).noc_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).mmu_rd_noc); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(codec_output)).ddr_bw_rd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(codec_output)).mmu_rd_ddr); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 1027
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_calculate_bandwidth_iris35(mut codec_input: api_calculation_input, mut codec_output: *mut api_calculation_bw_output) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((codec_input).decoder_or_encoder) == ((((2 as i32)) as u32))) {
        rc = calculate_bandwidth_decoder_iris35(codec_input, codec_output);
    } else {
        if (((codec_input).decoder_or_encoder) == ((((1 as i32)) as u32))) {
            rc = calculate_bandwidth_encoder_iris35(codec_input, codec_output);
        } else {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid codec %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_calculate_bandwidth_iris35\0".as_ptr()) as *const u8), (codec_input).decoder_or_encoder) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((((codec_input).hierachical_layer) == ((((7 as i32)) as u32)))) || ((((codec_input).hierachical_layer) == ((((8 as i32)) as u32))))) {
        (*(codec_output)).noc_bw_rd = (((*(codec_output)).vsp_read_noc).wrapping_add((*(codec_output)).ipb_rd_total_noc));
        (*(codec_output)).noc_bw_wr = (*(codec_output)).vsp_write_noc;
        (*(codec_output)).ddr_bw_rd = (*(codec_output)).noc_bw_rd;
        (*(codec_output)).ddr_bw_wr = (*(codec_output)).noc_bw_wr;
    }
    return rc;
}

