// ===========================================================================
// LAYER 1: Module Core Logic — dsi_phy_timing_v4_0
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_phy_timing_v4_0.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 8
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_get_default_phy_params(mut params: *mut phy_clk_params, mut phy_type: u32) {
    if ((phy_type) == ((((1 as i32)) as u32))) {
        (*(params)).clk_prep_buf = (((50 as i32)) as u32);
        (*(params)).clk_pre_buf = (((20 as i32)) as u32);
        (*(params)).clk_post_buf = (((80 as i32)) as u32);
        (*(params)).hs_rqst_buf = (((1 as i32)) as u32);
        (*(params)).hs_exit_buf = (((10 as i32)) as u32);
    } else {
        (*(params)).clk_prep_buf = (((50 as i32)) as u32);
        (*(params)).clk_zero_buf = (((2 as i32)) as u32);
        (*(params)).clk_trail_buf = (((30 as i32)) as u32);
        (*(params)).hs_prep_buf = (((50 as i32)) as u32);
        (*(params)).hs_zero_buf = (((10 as i32)) as u32);
        (*(params)).hs_trail_buf = (((30 as i32)) as u32);
        (*(params)).hs_rqst_buf = (0 as u32);
        (*(params)).hs_exit_buf = (((10 as i32)) as u32);
        (*(params)).clk_pre_buf = (((1 as i32)) as u32);
        (*(params)).clk_post_buf = (((5 as i32)) as u32);
    }
}

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_calc_clk_zero(mut rec_temp1: i64, mut mult: i64) -> i32 {
    let mut rec_temp2: i64 = 0 as i64;
    let mut rec_temp3: i64 = 0 as i64;
    rec_temp2 = rec_temp1;
    rec_temp3 = (({ let mut _tmp: u64 = ((((((div_s64(rec_temp2, (8 as i32))).wrapping_add(mult))).wrapping_sub((((1 as i32)) as i64)))) as u64);
{ let mut __base: u32 = ((mult) as u32);
let mut __rem: u32 = (({ let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
_tmp = { let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
((_tmp).wrapping_mul(((mult) as u64))) }) as i64);
    return ((((div_s64(rec_temp3, ((mult) as i32))).wrapping_sub((((1 as i32)) as i64)))) as i32);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_calc_clk_trail_rec_min(mut temp_mul: i64, mut frac: i64, mut mult: i64) -> i32 {
    let mut rec_temp1: i64 = 0 as i64;
    let mut rec_temp2: i64 = 0 as i64;
    let mut rec_temp3: i64 = 0 as i64;
    rec_temp1 = temp_mul;
    rec_temp2 = div_s64(rec_temp1, (8 as i32));
    rec_temp3 = (({ let mut _tmp: u64 = ((((((rec_temp2).wrapping_add(mult))).wrapping_sub((((1 as i32)) as i64)))) as u64);
{ let mut __base: u32 = ((mult) as u32);
let mut __rem: u32 = (({ let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
_tmp = { let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
((_tmp).wrapping_mul(((mult) as u64))) }) as i64);
    return ((((div_s64(rec_temp3, ((mult) as i32))).wrapping_sub((((1 as i32)) as i64)))) as i32);
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_calc_clk_trail_rec_max(mut temp1: i64, mut mult: i64) -> i32 {
    let mut rec_temp2: i64 = { let __a: i64 = temp1; let __b: i64 = (((8 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    return ((((div_s64(rec_temp2, ((mult) as i32))).wrapping_sub((((1 as i32)) as i64)))) as i32);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_calc_hs_zero(mut temp1: i64, mut mult: i64) -> i32 {
    let mut rec_temp2: i64 = 0 as i64;
    let mut rec_min: i64 = 0 as i64;
    rec_temp2 = (({ let mut _tmp: u64 = (((((({ let __a: i64 = temp1; let __b: i64 = (((8 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(mult))).wrapping_sub((((1 as i32)) as i64)))) as u64);
{ let mut __base: u32 = ((mult) as u32);
let mut __rem: u32 = (({ let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
_tmp = { let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
((_tmp).wrapping_mul(((mult) as u64))) }) as i64);
    rec_min = ((rec_temp2).wrapping_sub((((((1 as i32)) as i64)).wrapping_mul(mult))));
    return ((div_s64(rec_min, ((mult) as i32))) as i32);
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_calc_hs_trail(mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) {
    let mut rec_temp1: i64 = 0 as i64;
    let mut t: *mut timing_entry = (((&raw mut (*(desc)).hs_trail)) as *mut timing_entry);
    (*(t)).rec_min = (((({ let __a: u32 = (((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_add((((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)))) as i32);
    rec_temp1 = (((((((*(t)).mipi_max) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))) as i64);
    (*(t)).rec_max = ((((div_s64(rec_temp1, (((((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))) as i32))).wrapping_sub((((1 as i32)) as i64)))) as i32);
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_v4_0_update_timing_params(mut timing: *mut dsi_phy_per_lane_cfgs, mut desc: *mut phy_timing_desc, mut phy_type: u32) {
    if ((phy_type) == ((((1 as i32)) as u32))) {
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((*(desc)).hs_exit).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((*(desc)).clk_pre).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = ((*(desc)).clk_prepare).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = ((*(desc)).clk_post).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) = ((*(desc)).hs_rqst).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((9 as i32)) as isize)) = (((2 as i32)) as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((10 as i32)) as isize)) = (((4 as i32)) as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((11 as i32)) as isize)) = (0 as u8);
    } else {
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((*(desc)).clk_zero).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((*(desc)).clk_prepare).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((*(desc)).clk_trail).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((*(desc)).hs_exit).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((*(desc)).hs_zero).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = ((*(desc)).hs_prepare).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = ((*(desc)).hs_trail).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) = ((*(desc)).hs_rqst).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((9 as i32)) as isize)) = (((2 as i32)) as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((10 as i32)) as isize)) = (((4 as i32)) as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((11 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) = ((*(desc)).clk_pre).reg_value;
        (*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((13 as i32)) as isize)) = ((*(desc)).clk_post).reg_value;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%d %d %d %d]\n\0".as_ptr()) as *const u8), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%d %d %d %d]\n\0".as_ptr()) as *const u8), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%d %d %d %d]\n\0".as_ptr()) as *const u8), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as i32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%d %d]\n\0".as_ptr()) as *const u8), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as i32), (((*((((&raw mut (*(timing)).lane_v4)) as *mut u8)).wrapping_offset(((13 as i32)) as isize))) as i32));
    (*(timing)).count_per_lane = (((14 as i32)) as u32);
}

