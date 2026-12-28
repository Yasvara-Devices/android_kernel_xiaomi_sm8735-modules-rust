// ===========================================================================
// LAYER 1: Module Core Logic — dsi_phy_timing_calc
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_phy_timing_calc.c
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
    pub static bits_per_pixel: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((16 as i32)) as u32);
__init[1] = (((18 as i32)) as u32);
__init[2] = (((18 as i32)) as u32);
__init[3] = (((24 as i32)) as u32);
__init[4] = (((3 as i32)) as u32);
__init[5] = (((8 as i32)) as u32);
__init[6] = (((12 as i32)) as u32);
__init[7] = (((30 as i32)) as u32);
__init } };
}
use __globals::bits_per_pixel;

// source line 12
unsafe extern "C" fn dsi_phy_cmn_validate_and_set(mut t: *mut timing_entry, mut t_name: *const u8) -> i32 {
    if ((((((*(t)).rec) as u32)) & ((4294967040 as u32)))) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Incorrect %s rec value - %d\n\0".as_ptr()) as *const u8), t_name, (*(t)).rec);
        return ((22 as i32)).wrapping_neg();
    }
    (*(t)).reg_value = (((*(t)).rec) as u8);
    return (0 as i32);
}

// source line 27
unsafe extern "C" fn calc_clk_prepare(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc, mut actual_frac: *mut i32, mut actual_intermediate: *mut i64) -> i32 {
    let mut multiplier: u64 = 0 as u64;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    let mut rc: i32 = 0 as i32;
    let mut dividend: u64 = 0 as u64;
    let mut temp: u64 = 0 as u64;
    let mut temp_multiple: u64 = 0 as u64;
    let mut frac: i32 = 0 as i32;
    let mut intermediate: i64 = 0 as i64;
    let mut clk_prep_actual: i64 = 0 as i64;
    let mut __x: u32 = 0 as u32;
    let mut x_: u32 = 0 as u32;
    let mut n_: i32 = 0 as i32;
    let mut d_: u32 = 0 as u32;
    let mut q: u32 = 0 as u32;
    let mut r: u32 = 0 as u32;
    let mut __y: u64 = 0 as u64;
    '__lbl_error: {
        multiplier = (1048576 as u64);
        t = (((&raw mut (*(desc)).clk_prepare)) as *mut timing_entry);
        rc = (0 as i32);
        frac = (0 as i32);
        (*(t)).rec_min = (({ let __a: u32 = (((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_add((((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        (*(t)).rec_max = (({ let mut __x: u32 = { let mut x_: u32 = (((((*(t)).mipi_max) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps));
let mut n_: i32 = (1 as i32);
let mut d_: u32 = (((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns));
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u32)))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(((n_) as u32))); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
((__x).wrapping_sub({ let __a: u32 = __x; let __b: u32 = (((1 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }) as i32);
        dividend = (((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).clk_prep_buf))) as u64)).wrapping_mul(multiplier));
        temp = { let mut __y: u64 = multiplier;
(({ let __a: u64 = ((((div_s64(((dividend) as i64), (100 as i32))) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
        { let __old = temp; let __nv = __old.wrapping_add((((((*(t)).rec_min) as u64)).wrapping_mul(multiplier))); temp = __nv; __nv };
        (*(t)).rec = ((div_s64(((temp) as i64), ((multiplier) as i32))) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"clk_prepare\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        temp_multiple = (((((((((((8 as i32)).wrapping_mul((((*(t)).reg_value) as i32)))) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))) as u64)).wrapping_mul(multiplier));
        intermediate = div_s64(((temp_multiple) as i64), (((*(clk_params)).bitclk_mbps) as i32));
        div_s64_rem(((temp_multiple) as i64), (((*(clk_params)).bitclk_mbps) as i32), (((&raw mut (frac))) as *mut i32));
        clk_prep_actual = div_s64(((intermediate).wrapping_add(((frac) as i64))), ((multiplier) as i32));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: CLK_PREPARE:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d:  reg_value=%d, actual=%lld\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(t)).reg_value) as i32), clk_prep_actual);
        (*(actual_frac)) = frac;
        (*(actual_intermediate)) = intermediate;
    } // label: error
    return rc;
    0 as i32
}

// source line 79
unsafe extern "C" fn calc_clk_zero(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc, mut actual_frac: i32, mut actual_intermediate: i64) -> i32 {
    let mut multiplier: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    let mut mipi_min: i64 = 0 as i64;
    let mut rec_temp1: i64 = 0 as i64;
    let mut ops: *mut phy_timing_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut phy_timing_ops);
    '__lbl_error: {
        multiplier = (1048576 as u64);
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).clk_zero)) as *mut timing_entry);
        ops = ((((*(phy)).ops).timing_ops) as *mut phy_timing_ops);
        mipi_min = (((((((((300 as i32)) as u64)).wrapping_mul(multiplier))).wrapping_sub(((((actual_intermediate).wrapping_add(((actual_frac) as i64)))) as u64)))) as i64);
        (*(t)).mipi_min = ((div_s64(mipi_min, ((multiplier) as i32))) as i32);
        rec_temp1 = div_s64(((mipi_min).wrapping_mul((((*(clk_params)).bitclk_mbps) as i64))), (((*(clk_params)).tlpx_numer_ns) as i32));
        if ((*(ops)).calc_clk_zero).is_some() {
            (*(t)).rec_min = (((*(ops)).calc_clk_zero).unwrap_unchecked())(rec_temp1, ((multiplier) as i64));
        } else {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(t)).rec_max = (if (((*(t)).rec_min) > ((255 as i32))) { (511 as i32) } else { (255 as i32) });
        (*(t)).rec = (({ let __a: u32 = (((((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).clk_zero_buf))).wrapping_add((((((*(t)).rec_min).wrapping_mul((100 as i32)))) as u32)))).wrapping_add((((100 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"clk_zero\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: CLK_ZERO:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 122
unsafe extern "C" fn calc_clk_trail(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc, mut teot_clk_lane: *mut i64) -> i32 {
    let mut multiplier: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    let mut temp_multiple: u64 = 0 as u64;
    let mut frac: i32 = 0 as i32;
    let mut mipi_max_tr: i64 = 0 as i64;
    let mut rec_temp1: i64 = 0 as i64;
    let mut mipi_max: i64 = 0 as i64;
    let mut teot_clk_lane1: i64 = 0 as i64;
    let mut ops: *mut phy_timing_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut phy_timing_ops);
    '__lbl_error: {
        multiplier = (1048576 as u64);
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).clk_trail)) as *mut timing_entry);
        ops = ((((*(phy)).ops).timing_ops) as *mut phy_timing_ops);
        temp_multiple = ((div_s64((((((((((12 as i32)) as u64)).wrapping_mul(multiplier))).wrapping_mul((((*(clk_params)).tlpx_numer_ns) as u64)))) as i64), (((*(clk_params)).bitclk_mbps) as i32))) as u64);
        div_s64_rem(((temp_multiple) as i64), ((multiplier) as i32), (((&raw mut (frac))) as *mut i32));
        mipi_max_tr = (((((((((105 as i32)) as u64)).wrapping_mul(multiplier))).wrapping_add(((temp_multiple).wrapping_add(((frac) as u64)))))) as i64);
        teot_clk_lane1 = div_s64(mipi_max_tr, ((multiplier) as i32));
        mipi_max = ((((((mipi_max_tr) as u64)).wrapping_sub((((((*(clk_params)).treot_ns) as u64)).wrapping_mul(multiplier))))) as i64);
        (*(t)).mipi_max = ((div_s64(mipi_max, ((multiplier) as i32))) as i32);
        temp_multiple = ((div_s64((((((((((*(t)).mipi_min) as u64)).wrapping_mul(multiplier))).wrapping_mul((((*(clk_params)).bitclk_mbps) as u64)))) as i64), (((*(clk_params)).tlpx_numer_ns) as i32))) as u64);
        div_s64_rem(((temp_multiple) as i64), ((multiplier) as i32), (((&raw mut (frac))) as *mut i32));
        if ((*(ops)).calc_clk_trail_rec_min).is_some() {
            (*(t)).rec_min = (((*(ops)).calc_clk_trail_rec_min).unwrap_unchecked())(((temp_multiple) as i64), ((frac) as i64), ((multiplier) as i64));
        } else {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rec_temp1 = div_s64(((mipi_max).wrapping_mul((((*(clk_params)).bitclk_mbps) as i64))), (((*(clk_params)).tlpx_numer_ns) as i32));
        if ((*(ops)).calc_clk_trail_rec_max).is_some() {
            (*(t)).rec_max = (((*(ops)).calc_clk_trail_rec_max).unwrap_unchecked())(rec_temp1, ((multiplier) as i64));
        } else {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(t)).rec = (({ let __a: u32 = (((((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).clk_trail_buf))).wrapping_add((((((*(t)).rec_min).wrapping_mul((100 as i32)))) as u32)))).wrapping_add((((100 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"clk_trail\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        (*(teot_clk_lane)) = teot_clk_lane1;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: CLK_TRAIL:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 192
unsafe extern "C" fn calc_hs_prepare(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc, mut temp_mul: *mut u64) -> i32 {
    let mut multiplier: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    let mut temp_multiple: u64 = 0 as u64;
    let mut dividend: u64 = 0 as u64;
    let mut temp: u64 = 0 as u64;
    let mut frac: i32 = 0 as i32;
    let mut rec_temp1: i64 = 0 as i64;
    let mut rec_temp2: i64 = 0 as i64;
    let mut mipi_max: i64 = 0 as i64;
    let mut mipi_min: i64 = 0 as i64;
    let mut low_clk_multiplier: u32 = 0 as u32;
    let mut __y: u64 = 0 as u64;
    let mut __x: u64 = 0 as u64;
    let mut __y__1: u64 = 0 as u64;
    '__lbl_error: {
        multiplier = (1048576 as u64);
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).hs_prepare)) as *mut timing_entry);
        low_clk_multiplier = (0 as u32);
        if (((*(clk_params)).bitclk_mbps) <= ((((120 as i32)) as u32))) {
            low_clk_multiplier = (((2 as i32)) as u32);
        }
        temp_multiple = ((div_s64((((((((((4 as i32)) as u64)).wrapping_mul(multiplier))).wrapping_mul((((*(clk_params)).tlpx_numer_ns) as u64)))) as i64), (((*(clk_params)).bitclk_mbps) as i32))) as u64);
        div_s64_rem(((temp_multiple) as i64), ((multiplier) as i32), (((&raw mut (frac))) as *mut i32));
        mipi_min = (((((((((40 as i32)) as u64)).wrapping_mul(multiplier))).wrapping_add(((temp_multiple).wrapping_add(((frac) as u64)))))) as i64);
        (*(t)).mipi_min = ((div_s64(mipi_min, ((multiplier) as i32))) as i32);
        temp_multiple = ((div_s64((((((((((6 as i32)) as u64)).wrapping_mul(multiplier))).wrapping_mul((((*(clk_params)).tlpx_numer_ns) as u64)))) as i64), (((*(clk_params)).bitclk_mbps) as i32))) as u64);
        div_s64_rem(((temp_multiple) as i64), ((multiplier) as i32), (((&raw mut (frac))) as *mut i32));
        mipi_max = (((((((((85 as i32)) as u64)).wrapping_mul(multiplier))).wrapping_add(temp_multiple))) as i64);
        (*(t)).mipi_max = ((div_s64(mipi_max, ((multiplier) as i32))) as i32);
        temp_multiple = ((div_s64(((mipi_min).wrapping_mul((((*(clk_params)).bitclk_mbps) as i64))), (((*(clk_params)).tlpx_numer_ns) as i32))) as u64);
        { let __old = temp_multiple; let __nv = __old.wrapping_sub(((((low_clk_multiplier) as u64)).wrapping_mul(multiplier))); temp_multiple = __nv; __nv };
        div_s64_rem(((temp_multiple) as i64), ((multiplier) as i32), (((&raw mut (frac))) as *mut i32));
        rec_temp1 = (({ let mut __y: u64 = multiplier;
(({ let __a: u64 = (({ let __a: u64 = ((temp_multiple).wrapping_add(((frac) as u64))); let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as i64);
        (*(t)).rec_min = ((div_s64(rec_temp1, ((multiplier) as i32))) as i32);
        temp_multiple = ((div_s64(((mipi_max).wrapping_mul((((*(clk_params)).bitclk_mbps) as i64))), (((*(clk_params)).tlpx_numer_ns) as i32))) as u64);
        { let __old = temp_multiple; let __nv = __old.wrapping_sub(((((low_clk_multiplier) as u64)).wrapping_mul(multiplier))); temp_multiple = __nv; __nv };
        div_s64_rem(((temp_multiple) as i64), ((multiplier) as i32), (((&raw mut (frac))) as *mut i32));
        rec_temp2 = (({ let mut __x: u64 = { let __a: u64 = temp_multiple; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = multiplier; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }) as i64);
        (*(t)).rec_max = ((div_s64(rec_temp2, ((multiplier) as i32))) as i32);
        dividend = ((((((rec_temp2).wrapping_sub(rec_temp1))).wrapping_mul((((*(clk_params)).hs_prep_buf) as i64)))) as u64);
        temp = { let mut __y__1: u64 = multiplier;
(({ let __a: u64 = ((div_u64(dividend, (((100 as i32)) as u32))).wrapping_add(((__y__1).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y__1; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y__1)) };
        (*(t)).rec = ((div_s64(((((temp).wrapping_add(((rec_temp1) as u64)))) as i64), ((multiplier) as i32))) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"hs_prepare\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        temp_multiple = ((div_s64((((((((((8 as i32)) as u64)).wrapping_mul(((temp).wrapping_add(((rec_temp1) as u64)))))).wrapping_mul((((*(clk_params)).tlpx_numer_ns) as u64)))) as i64), (((*(clk_params)).bitclk_mbps) as i32))) as u64);
        (*(temp_mul)) = temp_multiple;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: HS_PREP:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 262
unsafe extern "C" fn calc_hs_zero(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc, mut temp_multiple: u64) -> i32 {
    let mut multiplier: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    let mut rec_temp1: i64 = 0 as i64;
    let mut mipi_min: i64 = 0 as i64;
    let mut ops: *mut phy_timing_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut phy_timing_ops);
    '__lbl_error: {
        multiplier = (1048576 as u64);
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).hs_zero)) as *mut timing_entry);
        ops = ((((*(phy)).ops).timing_ops) as *mut phy_timing_ops);
        mipi_min = div_s64((((((((((((10 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))) as u64)).wrapping_mul(multiplier))) as i64), (((*(clk_params)).bitclk_mbps) as i32));
        rec_temp1 = (((((((((((145 as i32)) as u64)).wrapping_mul(multiplier))).wrapping_add(((mipi_min) as u64)))).wrapping_sub(temp_multiple))) as i64);
        (*(t)).mipi_min = ((div_s64(rec_temp1, ((multiplier) as i32))) as i32);
        rec_temp1 = div_s64(((rec_temp1).wrapping_mul((((*(clk_params)).bitclk_mbps) as i64))), (((*(clk_params)).tlpx_numer_ns) as i32));
        if ((*(ops)).calc_hs_zero).is_some() {
            (*(t)).rec_min = (((*(ops)).calc_hs_zero).unwrap_unchecked())(rec_temp1, ((multiplier) as i64));
        } else {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(t)).rec_max = (if (((*(t)).rec_min) > ((255 as i32))) { (511 as i32) } else { (255 as i32) });
        (*(t)).rec = (({ let __a: u32 = (((((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).hs_zero_buf))).wrapping_add((((((*(t)).rec_min).wrapping_mul((100 as i32)))) as u32)))).wrapping_add((((100 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"hs_zero\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: HS_ZERO:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 310
unsafe extern "C" fn calc_hs_trail(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc, mut teot_clk_lane: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    let mut rec_temp1: i64 = 0 as i64;
    let mut ops: *mut phy_timing_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut phy_timing_ops);
    let mut x_: u32 = 0 as u32;
    let mut n_: i32 = 0 as i32;
    let mut d_: u32 = 0 as u32;
    let mut q: u32 = 0 as u32;
    let mut r: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).hs_trail)) as *mut timing_entry);
        ops = ((((*(phy)).ops).timing_ops) as *mut phy_timing_ops);
        (*(t)).mipi_min = (((((((60 as i32)) as u32)).wrapping_add({ let mut x_: u32 = (*(clk_params)).tlpx_numer_ns;
let mut n_: i32 = (4 as i32);
let mut d_: u32 = (*(clk_params)).bitclk_mbps;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u32)))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(((n_) as u32))); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }))) as i32);
        (*(t)).mipi_max = ((((teot_clk_lane).wrapping_sub((((*(clk_params)).treot_ns) as u64)))) as i32);
        if ((*(ops)).calc_hs_trail).is_some() {
            (((*(ops)).calc_hs_trail).unwrap_unchecked())(clk_params, desc);
        } else {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rec_temp1 = (({ let __a: u32 = (((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).hs_trail_buf))).wrapping_add((((100 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i64);
        (*(t)).rec = ((((rec_temp1).wrapping_add((((*(t)).rec_min) as i64)))) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"hs_trail\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: HS_TRAIL:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 353
unsafe extern "C" fn calc_hs_rqst(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    '__lbl_error: {
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).hs_rqst)) as *mut timing_entry);
        (*(t)).rec = (({ let __a: u32 = (((((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_sub((((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_add((((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"hs_rqst\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: HS_RQST:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 380
unsafe extern "C" fn calc_hs_exit(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    '__lbl_error: {
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).hs_exit)) as *mut timing_entry);
        (*(t)).rec_min = (((({ let __a: u32 = (((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_add((((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)))) as i32);
        (*(t)).rec = (({ let __a: u32 = (((((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).hs_exit_buf))).wrapping_add((((((*(t)).rec_min).wrapping_mul((100 as i32)))) as u32)))).wrapping_add((((100 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"hs_exit\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: HS_EXIT:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 411
unsafe extern "C" fn calc_hs_rqst_clk(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    '__lbl_error: {
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).hs_rqst_clk)) as *mut timing_entry);
        (*(t)).rec = (({ let __a: u32 = (((((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_sub((((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_add((((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((8 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"hs_rqst_clk\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: HS_RQST_CLK:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 438
unsafe extern "C" fn cal_clk_pulse_time(mut inp1: u32, mut inp2: u32, mut bitclk_mbps: u32) -> i64 {
    let mut multiplier: u64 = (1048576 as u64);
    let mut clk_multiple: u64 = 0 as u64;
    let mut frac: i32 = 0 as i32;
    let mut temp: i64 = 0 as i64;
    let mut result: i64 = 0 as i64;
    clk_multiple = ((div_s64(((((((((inp1) as u64)).wrapping_mul(multiplier))).wrapping_mul((((1000 as i32)) as u64)))) as i64), ((bitclk_mbps) as i32))) as u64);
    div_s64_rem(((clk_multiple) as i64), ((multiplier) as i32), (((&raw mut (frac))) as *mut i32));
    temp = ((((((((inp2) as u64)).wrapping_mul(multiplier))).wrapping_add(((clk_multiple).wrapping_add(((frac) as u64)))))) as i64);
    result = div_s64(temp, ((multiplier) as i32));
    return result;
}

// source line 456
unsafe extern "C" fn calc_clk_post(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    let mut rec_cal1: i64 = 0 as i64;
    let mut rec_cal2: i64 = 0 as i64;
    let mut input1: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).clk_post)) as *mut timing_entry);
        (*(t)).mipi_min = ((cal_clk_pulse_time((((52 as i32)) as u32), (((60 as i32)) as u32), (*(clk_params)).bitclk_mbps)) as i32);
        rec_cal1 = cal_clk_pulse_time((((16 as i32)) as u32), (0 as u32), (*(clk_params)).bitclk_mbps);
        input1 = ((((((((((*(desc)).hs_trail).reg_value) as i32)).wrapping_add((1 as i32)))).wrapping_mul((8 as i32)))) as u32);
        rec_cal2 = cal_clk_pulse_time(input1, (0 as u32), (*(clk_params)).bitclk_mbps);
        { let __old = rec_cal2; let __nv = __old.wrapping_add((((*(t)).mipi_min) as i64)); rec_cal2 = __nv; __nv };
        (*(t)).rec_min = ((((div_s64(rec_cal2, ((rec_cal1) as i32))).wrapping_sub((((1 as i32)) as i64)))) as i32);
        (*(t)).rec_max = (255 as i32);
        (*(t)).rec = (({ let __a: u32 = (((((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).clk_post_buf))).wrapping_add((((((*(t)).rec_min).wrapping_mul((100 as i32)))) as u32)))).wrapping_add((((100 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        rc = dsi_phy_cmn_validate_and_set(t, ((b"clk_post\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: CLK_POST:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 500
unsafe extern "C" fn calc_clk_pre(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut t: *mut timing_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timing_entry);
    let mut rec_temp1: i64 = 0 as i64;
    let mut clk_prepare: i64 = 0 as i64;
    let mut clk_zero: i64 = 0 as i64;
    let mut clk_16: i64 = 0 as i64;
    let mut input1: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        t = (((&raw mut (*(desc)).clk_pre)) as *mut timing_entry);
        (*(t)).mipi_min = ((cal_clk_pulse_time((((8 as i32)) as u32), (0 as u32), (*(clk_params)).bitclk_mbps)) as i32);
        input1 = ((((((((*(desc)).clk_prepare).reg_value) as i32)).wrapping_mul((8 as i32)))) as u32);
        clk_prepare = cal_clk_pulse_time(input1, (0 as u32), (*(clk_params)).bitclk_mbps);
        input1 = ((((((((((*(desc)).clk_zero).reg_value) as i32)).wrapping_add((1 as i32)))).wrapping_mul((8 as i32)))) as u32);
        clk_zero = cal_clk_pulse_time(input1, (0 as u32), (*(clk_params)).bitclk_mbps);
        clk_16 = cal_clk_pulse_time((((16 as i32)) as u32), (0 as u32), (*(clk_params)).bitclk_mbps);
        rec_temp1 = (((((((((52 as i32)) as i64)).wrapping_add(clk_prepare))).wrapping_add(clk_zero))).wrapping_add((((54 as i32)) as i64)));
        (*(t)).rec_min = ((((div_s64(rec_temp1, ((clk_16) as i32))).wrapping_sub((((1 as i32)) as i64)))) as i32);
        (*(t)).rec_max = (255 as i32);
        (*(t)).rec = { let __a: i32 = (((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))).wrapping_mul((125 as i32)))).wrapping_add((((((*(t)).rec_min).wrapping_mul((100 as i32)))).wrapping_mul((100 as i32)))))).wrapping_add((10000 as i32)))).wrapping_sub((1 as i32))); let __b: i32 = (10000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        rc = dsi_phy_cmn_validate_and_set(t, ((b"clk_pre\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: CLK_PRE:mipi_min=%d, mipi_max=%d, rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(t)).mipi_min, (*(t)).mipi_max, (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    } // label: error
    return rc;
    0 as i32
}

// source line 550
unsafe extern "C" fn dsi_phy_cmn_calc_timing_params(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut actual_frac: i32 = 0 as i32;
    let mut actual_intermediate: i64 = 0 as i64;
    let mut temp_multiple: u64 = 0 as u64;
    let mut teot_clk_lane: i64 = 0 as i64;
    '__lbl_error: {
        rc = (0 as i32);
        actual_frac = (0 as i32);
        actual_intermediate = (0 as i64);
        rc = calc_clk_prepare(phy, clk_params, desc, (((&raw mut (actual_frac))) as *mut i32), (((&raw mut (actual_intermediate))) as *mut i64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: clk_prepare calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_clk_zero(phy, clk_params, desc, actual_frac, actual_intermediate);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: clk_zero calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_clk_trail(phy, clk_params, desc, (((&raw mut (teot_clk_lane))) as *mut i64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: clk_trail calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_hs_prepare(phy, clk_params, desc, (((&raw mut (temp_multiple))) as *mut u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: hs_prepare calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_hs_zero(phy, clk_params, desc, temp_multiple);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: hs_zero calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_hs_trail(phy, clk_params, desc, ((teot_clk_lane) as u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: hs_trail calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_hs_rqst(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: hs_rqst calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_hs_exit(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: hs_exit calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_hs_rqst_clk(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: hs_rqst_clk calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_clk_post(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: clk_post calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        rc = calc_clk_pre(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: clk_pre calculations failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 635
unsafe extern "C" fn calc_cphy_clk_prepare(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut multiplier: u64 = (1048576 as u64);
    let mut t: *mut timing_entry = (((&raw mut (*(desc)).clk_prepare)) as *mut timing_entry);
    let mut rc: i32 = (0 as i32);
    let mut dividend: u64 = 0 as u64;
    let mut temp: u64 = 0 as u64;
    (*(t)).rec_min = (({ let __a: u32 = (((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_add((((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    (*(t)).rec_max = (({ let mut __x: u32 = { let mut x_: u32 = (((((*(t)).mipi_max) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps));
let mut n_: i32 = (1 as i32);
let mut d_: u32 = (((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns));
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u32)))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(((n_) as u32))); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
((__x).wrapping_sub({ let __a: u32 = __x; let __b: u32 = (((1 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }) as i32);
    dividend = (((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).clk_prep_buf))) as u64)).wrapping_mul(multiplier));
    temp = { let mut __y: u64 = multiplier;
(({ let __a: u64 = ((((div_s64(((dividend) as i64), (100 as i32))) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    { let __old = temp; let __nv = __old.wrapping_add((((((*(t)).rec_min) as u64)).wrapping_mul(multiplier))); temp = __nv; __nv };
    (*(t)).rec = ((div_s64(((temp) as i64), ((multiplier) as i32))) as i32);
    rc = dsi_phy_cmn_validate_and_set(t, ((b"cphy_clk_prepare\0".as_ptr()) as *const u8));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: CPHY_CLK_PREPARE: rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    return rc;
}

// source line 667
unsafe extern "C" fn calc_cphy_clk_pre(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut multiplier: u64 = (1048576 as u64);
    let mut t: *mut timing_entry = (((&raw mut (*(desc)).clk_pre)) as *mut timing_entry);
    let mut rc: i32 = (0 as i32);
    let mut dividend: u64 = 0 as u64;
    let mut temp: u64 = 0 as u64;
    (*(t)).mipi_min = (({ let mut __UNIQUE_ID_x__719: u32 = (((((262 as i32)) as u32)).wrapping_sub({ let mut x_: i32 = (7 as i32);
let mut n_: u32 = (*(clk_params)).tlpx_numer_ns;
let mut d_: u32 = (*(clk_params)).bitclk_mbps;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }));
let mut __UNIQUE_ID_y__720: u32 = { let mut x_: i32 = (448 as i32);
let mut n_: u32 = (*(clk_params)).tlpx_numer_ns;
let mut d_: u32 = (*(clk_params)).bitclk_mbps;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) }) as i32);
    (*(t)).mipi_max = (({ let mut x_: i32 = (448 as i32);
let mut n_: u32 = (*(clk_params)).tlpx_numer_ns;
let mut d_: u32 = (*(clk_params)).bitclk_mbps;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
    (*(t)).rec_min = (({ let __a: u32 = (((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_add((((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    (*(t)).rec_max = (({ let mut __x: u32 = { let mut x_: u32 = (((((*(t)).mipi_max) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps));
let mut n_: i32 = (1 as i32);
let mut d_: u32 = (((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns));
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u32)))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(((n_) as u32))); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
((__x).wrapping_sub({ let __a: u32 = __x; let __b: u32 = (((1 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }) as i32);
    dividend = (((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).clk_pre_buf))) as u64)).wrapping_mul(multiplier));
    temp = { let mut __y: u64 = multiplier;
(({ let __a: u64 = ((((div_s64(((dividend) as i64), (100 as i32))) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    { let __old = temp; let __nv = __old.wrapping_add((((((*(t)).rec_min) as u64)).wrapping_mul(multiplier))); temp = __nv; __nv };
    (*(t)).rec = ((div_s64(((temp) as i64), ((multiplier) as i32))) as i32);
    rc = dsi_phy_cmn_validate_and_set(t, ((b"cphy_clk_pre\0".as_ptr()) as *const u8));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: CPHY_CLK_PRE: rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    return rc;
}

// source line 706
unsafe extern "C" fn calc_cphy_clk_post(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut multiplier: u64 = (1048576 as u64);
    let mut t: *mut timing_entry = (((&raw mut (*(desc)).clk_post)) as *mut timing_entry);
    let mut rc: i32 = (0 as i32);
    let mut dividend: u64 = 0 as u64;
    let mut temp: u64 = 0 as u64;
    (*(t)).mipi_min = (({ let mut x_: i32 = (7 as i32);
let mut n_: u32 = (*(clk_params)).tlpx_numer_ns;
let mut d_: u32 = (*(clk_params)).bitclk_mbps;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
    (*(t)).mipi_max = (({ let mut x_: i32 = (224 as i32);
let mut n_: u32 = (*(clk_params)).tlpx_numer_ns;
let mut d_: u32 = (*(clk_params)).bitclk_mbps;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
    (*(t)).rec_min = (({ let __a: u32 = (((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_add((((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    (*(t)).rec_max = (({ let mut __x: u32 = { let mut x_: u32 = (((((*(t)).mipi_max) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps));
let mut n_: i32 = (1 as i32);
let mut d_: u32 = (((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns));
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u32)))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(((n_) as u32))); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
((__x).wrapping_sub({ let __a: u32 = __x; let __b: u32 = (((1 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }) as i32);
    dividend = (((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).clk_post_buf))) as u64)).wrapping_mul(multiplier));
    temp = { let mut __y: u64 = multiplier;
(({ let __a: u64 = ((((div_s64(((dividend) as i64), (100 as i32))) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    { let __old = temp; let __nv = __old.wrapping_add((((((*(t)).rec_min) as u64)).wrapping_mul(multiplier))); temp = __nv; __nv };
    (*(t)).rec = ((div_s64(((temp) as i64), ((multiplier) as i32))) as i32);
    rc = dsi_phy_cmn_validate_and_set(t, ((b"cphy_clk_post\0".as_ptr()) as *const u8));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: CPHY_CLK_POST: rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    return rc;
}

// source line 743
unsafe extern "C" fn calc_cphy_hs_rqst(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut multiplier: u64 = (1048576 as u64);
    let mut t: *mut timing_entry = (((&raw mut (*(desc)).hs_rqst)) as *mut timing_entry);
    let mut rc: i32 = (0 as i32);
    let mut dividend: u64 = 0 as u64;
    let mut temp: u64 = 0 as u64;
    (*(t)).rec_min = (({ let __a: u32 = (((((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_sub((((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_add((((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    dividend = (((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).hs_rqst_buf))) as u64)).wrapping_mul(multiplier));
    temp = { let mut __y: u64 = multiplier;
(({ let __a: u64 = ((((div_s64(((dividend) as i64), (100 as i32))) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    { let __old = temp; let __nv = __old.wrapping_add((((((*(t)).rec_min) as u64)).wrapping_mul(multiplier))); temp = __nv; __nv };
    (*(t)).rec = ((div_s64(((temp) as i64), ((multiplier) as i32))) as i32);
    rc = dsi_phy_cmn_validate_and_set(t, ((b"cphy_hs_rqst\0".as_ptr()) as *const u8));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: CPHY_HS_RQST: rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    return rc;
}

// source line 774
unsafe extern "C" fn calc_cphy_hs_exit(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut multiplier: u64 = (1048576 as u64);
    let mut dividend: u64 = 0 as u64;
    let mut temp: u64 = 0 as u64;
    let mut t: *mut timing_entry = (((&raw mut (*(desc)).hs_exit)) as *mut timing_entry);
    (*(t)).rec_min = (((({ let __a: u32 = (((((((((*(t)).mipi_min) as u32)).wrapping_mul((*(clk_params)).bitclk_mbps))).wrapping_add((((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((7 as i32)) as u32)).wrapping_mul((*(clk_params)).tlpx_numer_ns)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)))) as i32);
    dividend = (((((((((((*(t)).rec_max).wrapping_sub((*(t)).rec_min))) as u32)).wrapping_mul((*(clk_params)).hs_exit_buf))) as u64)).wrapping_mul(multiplier));
    temp = { let mut __y: u64 = multiplier;
(({ let __a: u64 = ((((div_s64(((dividend) as i64), (100 as i32))) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    { let __old = temp; let __nv = __old.wrapping_add((((((*(t)).rec_min) as u64)).wrapping_mul(multiplier))); temp = __nv; __nv };
    (*(t)).rec = ((div_s64(((temp) as i64), ((multiplier) as i32))) as i32);
    rc = dsi_phy_cmn_validate_and_set(t, ((b"cphy_hs_exit\0".as_ptr()) as *const u8));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: CPHY_HS_EXIT: rec_min=%d, rec_max=%d, reg_val=%d\n\0".as_ptr()) as *const u8), (*(t)).rec_min, (*(t)).rec_max, (((*(t)).reg_value) as i32));
    return rc;
}

// source line 805
unsafe extern "C" fn dsi_phy_cmn_calc_cphy_timing_params(mut phy: *mut dsi_phy_hw, mut clk_params: *mut phy_clk_params, mut desc: *mut phy_timing_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        rc = calc_cphy_clk_prepare(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: clk_prepare calculations failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = calc_cphy_clk_pre(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: clk_pre calculations failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = calc_cphy_clk_post(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: clk_zero calculations failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = calc_cphy_hs_rqst(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: hs_rqst calculations failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
        rc = calc_cphy_hs_exit(phy, clk_params, desc);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: hs_exit calculations failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_hw_calculate_timing_params(mut phy: *mut dsi_phy_hw, mut mode: *mut dsi_mode_info, mut host: *mut dsi_host_common_cfg, mut timing: *mut dsi_phy_per_lane_cfgs, mut use_mode_bit_clk: bool) -> i32 {
    let mut esc_clk_mhz: u32 = 0 as u32;
    let mut esc_clk_mmss_cc_prediv: u32 = 0 as u32;
    let mut tlpx_numer: u32 = 0 as u32;
    let mut tr_eot: u32 = 0 as u32;
    let mut clk_prepare_spec_min: u32 = 0 as u32;
    let mut clk_prepare_spec_max: u32 = 0 as u32;
    let mut clk_trail_spec_min: u32 = 0 as u32;
    let mut hs_exit_spec_min: u32 = 0 as u32;
    let mut hs_exit_reco_max: u32 = 0 as u32;
    let mut hs_rqst_spec_min: u32 = 0 as u32;
    let mut hs_rqst_reco_max: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut h_total: u32 = 0 as u32;
    let mut v_total: u32 = 0 as u32;
    let mut inter_num: u32 = 0 as u32;
    let mut num_of_lanes: u32 = 0 as u32;
    let mut bpp: u32 = 0 as u32;
    let mut x: u64 = 0 as u64;
    let mut y: u64 = 0 as u64;
    let mut desc: phy_timing_desc = core::mem::zeroed::<phy_timing_desc>();
    let mut clk_params: phy_clk_params = core::mem::zeroed::<phy_clk_params>();
    let mut ops: *mut phy_timing_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut phy_timing_ops);
    let mut phy_type: u32 = 0 as u32;
    let mut x_: u32 = 0 as u32;
    let mut n_: u32 = 0 as u32;
    let mut d_: u32 = 0 as u32;
    let mut q: u32 = 0 as u32;
    let mut r: u32 = 0 as u32;
    let mut x___1: u64 = 0 as u64;
    let mut n___2: i32 = 0 as i32;
    let mut d___3: i32 = 0 as i32;
    let mut q__4: u64 = 0 as u64;
    let mut r__5: u64 = 0 as u64;
    let mut __x: u64 = 0 as u64;
    let mut __x__6: u64 = 0 as u64;
    let mut _tmp: u64 = 0 as u64;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    '__lbl_error: {
        esc_clk_mhz = (((192 as i32)) as u32);
        esc_clk_mmss_cc_prediv = (((10 as i32)) as u32);
        tlpx_numer = (((1000 as i32)) as u32);
        tr_eot = (((20 as i32)) as u32);
        clk_prepare_spec_min = (((38 as i32)) as u32);
        clk_prepare_spec_max = (((95 as i32)) as u32);
        clk_trail_spec_min = (((60 as i32)) as u32);
        hs_exit_spec_min = (((100 as i32)) as u32);
        hs_exit_reco_max = (((255 as i32)) as u32);
        hs_rqst_spec_min = (((50 as i32)) as u32);
        hs_rqst_reco_max = (((255 as i32)) as u32);
        rc = (0 as i32);
        num_of_lanes = (0 as u32);
        clk_params = { let mut __init: phy_clk_params = core::mem::zeroed();
__init.bitclk_mbps = (0 as u32);
__init };
        ops = ((((*(phy)).ops).timing_ops) as *mut phy_timing_ops);
        phy_type = (*(host)).phy_type;
        memset((((((&raw mut (desc))) as *mut phy_timing_desc)) as *mut core::ffi::c_void), (0 as i32), (336u64));
        h_total = ((dsi_h_total_dce(mode)) as u32);
        v_total = (((((((*(mode)).v_active).wrapping_add((*(mode)).v_back_porch))).wrapping_add((*(mode)).v_sync_width))).wrapping_add((*(mode)).v_front_porch));
        bpp = (*((((&raw const (bits_per_pixel))) as *const u32)).wrapping_offset(((*(host)).dst_format) as isize));
        inter_num = ((bpp).wrapping_mul((*(mode)).refresh_rate));
        if ((((*(host)).data_lanes) & ((((1 as i32)) as u32)))) != 0 {
            { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
        }
        if ((((*(host)).data_lanes) & ((((2 as i32)) as u32)))) != 0 {
            { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
        }
        if ((((*(host)).data_lanes) & ((((4 as i32)) as u32)))) != 0 {
            { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
        }
        if ((((*(host)).data_lanes) & ((((8 as i32)) as u32)))) != 0 {
            { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
        }
        if use_mode_bit_clk {
            x = (*(mode)).clk_rate_hz;
        } else {
            x = (({ let mut x_: u32 = ((v_total).wrapping_mul(h_total));
let mut n_: u32 = inter_num;
let mut d_: u32 = num_of_lanes;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as u64);
            if ((phy_type) == ((((1 as i32)) as u32))) {
                x = { let mut x___1: u64 = x;
let mut n___2: i32 = (7 as i32);
let mut d___3: i32 = (16 as i32);
let mut q__4: u64 = { let __a: u64 = x___1; let __b: u64 = ((d___3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r__5: u64 = { let __a: u64 = x___1; let __b: u64 = ((d___3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q__4).wrapping_mul(((n___2) as u64)))).wrapping_add({ let __a: u64 = ((r__5).wrapping_mul(((n___2) as u64))); let __b: u64 = ((d___3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
            }
        }
        y = { let mut __x: u64 = x;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (((1 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
        (clk_params).bitclk_mbps = (({ let mut __x__6: u64 = { let mut _tmp: u64 = ((((y).wrapping_add((((1000000 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)));
{ let mut __base: u32 = (((1000000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
_tmp = { let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
_tmp };
((__x__6).wrapping_sub({ let __a: u64 = __x__6; let __b: u64 = (((1 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }) as u32);
        (clk_params).escclk_numer = esc_clk_mhz;
        (clk_params).escclk_denom = esc_clk_mmss_cc_prediv;
        (clk_params).tlpx_numer_ns = tlpx_numer;
        (clk_params).treot_ns = tr_eot;
        ((desc).clk_prepare).mipi_min = ((clk_prepare_spec_min) as i32);
        ((desc).clk_prepare).mipi_max = ((clk_prepare_spec_max) as i32);
        ((desc).clk_trail).mipi_min = ((clk_trail_spec_min) as i32);
        ((desc).hs_exit).mipi_min = ((hs_exit_spec_min) as i32);
        ((desc).hs_exit).rec_max = ((hs_exit_reco_max) as i32);
        ((desc).hs_rqst).mipi_min = ((hs_rqst_spec_min) as i32);
        ((desc).hs_rqst_clk).mipi_min = ((hs_rqst_spec_min) as i32);
        ((desc).hs_rqst).rec_max = ((hs_rqst_reco_max) as i32);
        if ((*(ops)).get_default_phy_params).is_some() {
            (((*(ops)).get_default_phy_params).unwrap_unchecked())((((&raw mut (clk_params))) as *mut phy_clk_params), phy_type);
        } else {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_%d: BIT CLOCK = %d, tlpx_numer_ns=%d, treot_ns=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (clk_params).bitclk_mbps, (clk_params).tlpx_numer_ns, (clk_params).treot_ns);
        if ((phy_type) == ((((1 as i32)) as u32))) {
            rc = dsi_phy_cmn_calc_cphy_timing_params(phy, (((&raw mut (clk_params))) as *mut phy_clk_params), (((&raw mut (desc))) as *mut phy_timing_desc));
        } else {
            rc = dsi_phy_cmn_calc_timing_params(phy, (((&raw mut (clk_params))) as *mut phy_clk_params), (((&raw mut (desc))) as *mut phy_timing_desc));
        }
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Timing calc failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
            break '__lbl_error;
        }
        if ((*(ops)).update_timing_params).is_some() {
            (((*(ops)).update_timing_params).unwrap_unchecked())(timing, (((&raw mut (desc))) as *mut phy_timing_desc), phy_type);
        } else {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_phy_timing_calc_init(mut phy: *mut dsi_phy_hw, mut version: u32) -> i32 {
    let mut ops: *mut phy_timing_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut phy_timing_ops);
    if ((((((version) == ((0 as u32)))) || (((version) >= ((((9 as i32)) as u32)))))) || ((!(!(phy).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_%d: Unsupported version: %d\n\0".as_ptr()) as *const u8), (if !(phy).is_null() { (*(phy)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), version);
        return ((524 as i32)).wrapping_neg();
    }
    ops = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut phy_timing_ops);
    if (!(!(ops).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ((*(phy)).ops).timing_ops = ((ops) as *mut core::ffi::c_void);
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            (*(ops)).get_default_phy_params = Some(dsi_phy_hw_v3_0_get_default_phy_params);
            (*(ops)).calc_clk_zero = Some(dsi_phy_hw_v3_0_calc_clk_zero);
            (*(ops)).calc_clk_trail_rec_min = Some(dsi_phy_hw_v3_0_calc_clk_trail_rec_min);
            (*(ops)).calc_clk_trail_rec_max = Some(dsi_phy_hw_v3_0_calc_clk_trail_rec_max);
            (*(ops)).calc_hs_zero = Some(dsi_phy_hw_v3_0_calc_hs_zero);
            (*(ops)).calc_hs_trail = Some(dsi_phy_hw_v3_0_calc_hs_trail);
            (*(ops)).update_timing_params = Some(dsi_phy_hw_v3_0_update_timing_params);
            break '__kf_sw_1;
        },
        2 | 3 | 4 | 5 | 6 | 7 | 8 => '__kf_sw_1: {
            (*(ops)).get_default_phy_params = Some(dsi_phy_hw_v4_0_get_default_phy_params);
            (*(ops)).calc_clk_zero = Some(dsi_phy_hw_v4_0_calc_clk_zero);
            (*(ops)).calc_clk_trail_rec_min = Some(dsi_phy_hw_v4_0_calc_clk_trail_rec_min);
            (*(ops)).calc_clk_trail_rec_max = Some(dsi_phy_hw_v4_0_calc_clk_trail_rec_max);
            (*(ops)).calc_hs_zero = Some(dsi_phy_hw_v4_0_calc_hs_zero);
            (*(ops)).calc_hs_trail = Some(dsi_phy_hw_v4_0_calc_hs_trail);
            (*(ops)).update_timing_params = Some(dsi_phy_hw_v4_0_update_timing_params);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            kfree(((ops) as *const core::ffi::c_void));
            return ((524 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

