// ===========================================================================
// LAYER 1: Module Core Logic — dp_panel_tu
// Source: qcom/opensource/display-drivers/msm/dp/dp_panel_tu.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 110
unsafe extern "C" fn _tu_param_compare(mut a: i64, mut b: i64) -> i32 {
    let mut a_int: u32 = 0 as u32;
    let mut a_frac: u32 = 0 as u32;
    let mut a_sign: u32 = 0 as u32;
    let mut b_int: u32 = 0 as u32;
    let mut b_frac: u32 = 0 as u32;
    let mut b_sign: u32 = 0 as u32;
    let mut a_temp: i64 = 0 as i64;
    let mut b_temp: i64 = 0 as i64;
    let mut minus_1: i64 = 0 as i64;
    if ((a) == (b)) {
        return (0 as i32);
    }
    minus_1 = drm_fixp_from_fraction(((((1 as i32)).wrapping_neg()) as i64), (((1 as i32)) as i64));
    a_int = ((((((a) >> (((32 as i32)) as u32))) & ((((2147483647 as i32)) as i64)))) as u32);
    a_frac = ((((a) & ((((4294967295 as u32)) as i64)))) as u32);
    a_sign = (((if (((((a) >> (((32 as i32)) as u32))) & ((((2147483648 as u32)) as i64)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    b_int = ((((((b) >> (((32 as i32)) as u32))) & ((((2147483647 as i32)) as i64)))) as u32);
    b_frac = ((((b) & ((((4294967295 as u32)) as i64)))) as u32);
    b_sign = (((if (((((b) >> (((32 as i32)) as u32))) & ((((2147483648 as u32)) as i64)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    if ((a_sign) > (b_sign)) {
        return (2 as i32);
    } else {
        if ((b_sign) > (a_sign)) {
            return (1 as i32);
        }
    }
    if (((!((a_sign) != 0))) && ((!((b_sign) != 0)))) {
        if ((a) > (b)) {
            return (1 as i32);
        } else {
            return (2 as i32);
        }
    } else {
        a_temp = drm_fixp_mul(a, minus_1);
        b_temp = drm_fixp_mul(b, minus_1);
        if ((a_temp) > (b_temp)) {
            return (2 as i32);
        } else {
            return (1 as i32);
        }
    }
    0 as i32
}

// source line 150
unsafe extern "C" fn fixp_subtract(mut a: i64, mut b: i64) -> i64 {
    let mut minus_1: i64 = drm_fixp_from_fraction(((((1 as i32)).wrapping_neg()) as i64), (((1 as i32)) as i64));
    if ((a) >= (b)) {
        return ((a).wrapping_sub(b));
    }
    return drm_fixp_mul(((b).wrapping_sub(a)), minus_1);
}

// source line 160
#[inline(always)]
unsafe extern "C" fn fixp2int_ceil(mut a: i64) -> i32 {
    return (if (a) != 0 { drm_fixp2int_ceil(a) } else { (0 as i32) });
}

// source line 165
unsafe extern "C" fn fixp2int_round(mut a: i64) -> i32 {
    let mut half: i64 = drm_fixp_from_fraction((((1 as i32)) as i64), (((2 as i32)) as i64));
    return (if ((a) >= ((0 as i64))) { drm_fixp2int(((a).wrapping_add(half))) } else { drm_fixp2int(((a).wrapping_sub(half))) });
}

// source line 172
unsafe extern "C" fn _tu_valid_boundary_calc(mut tu: *mut tu_algo_data) {
    let mut temp1_fp: i64 = 0 as i64;
    let mut temp2_fp: i64 = 0 as i64;
    let mut temp: i32 = 0 as i32;
    let mut temp1: i32 = 0 as i32;
    let mut temp2: i32 = 0 as i32;
    let mut compare_result_1: i32 = 0 as i32;
    let mut compare_result_2: i32 = 0 as i32;
    let mut compare_result_3: i32 = 0 as i32;
    temp1_fp = drm_fixp_from_fraction((((*(tu)).tu_size) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul((*(tu)).ratio_fp, temp1_fp);
    (*(tu)).new_valid_boundary_link = fixp2int_ceil(temp2_fp);
    temp = (((((*(tu)).i_upper_boundary_count).wrapping_mul((*(tu)).new_valid_boundary_link))).wrapping_add((((*(tu)).i_lower_boundary_count).wrapping_mul((((*(tu)).new_valid_boundary_link).wrapping_sub((1 as i32)))))));
    temp1 = (((*(tu)).i_upper_boundary_count).wrapping_add((*(tu)).i_lower_boundary_count));
    (*(tu)).average_valid2_fp = drm_fixp_from_fraction(((temp) as i64), ((temp1) as i64));
    temp1_fp = drm_fixp_from_fraction((((*(tu)).bpp) as i64), (((8 as i32)) as i64));
    temp2_fp = (*(tu)).lwidth_fp;
    temp1_fp = drm_fixp_mul(temp2_fp, temp1_fp);
    temp2_fp = drm_fixp_div(temp1_fp, (*(tu)).average_valid2_fp);
    (*(tu)).n_tus = drm_fixp2int(temp2_fp);
    if ((((temp2_fp) as u32)) > ((4294963200 as u32))) {
        { let __lp = ((&raw mut (*(tu)).n_tus)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
    }
    temp1_fp = drm_fixp_from_fraction((((*(tu)).n_tus) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul(temp1_fp, (*(tu)).average_valid2_fp);
    temp1_fp = drm_fixp_from_fraction((((*(tu)).n_symbols) as i64), (((1 as i32)) as i64));
    temp2_fp = ((temp1_fp).wrapping_sub(temp2_fp));
    temp1_fp = drm_fixp_from_fraction((((*(tu)).nlanes) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_div(temp2_fp, temp1_fp);
    (*(tu)).n_remainder_symbols_per_lane_fp = temp2_fp;
    temp1_fp = drm_fixp_from_fraction((((*(tu)).tu_size) as i64), (((1 as i32)) as i64));
    (*(tu)).last_partial_tu_fp = drm_fixp_div((*(tu)).n_remainder_symbols_per_lane_fp, temp1_fp);
    if (((*(tu)).n_remainder_symbols_per_lane_fp) != ((0 as i64))) {
        (*(tu)).remainder_symbols_exist = (1 as i32);
    } else {
        (*(tu)).remainder_symbols_exist = (0 as i32);
    }
    temp1_fp = drm_fixp_from_fraction((((*(tu)).n_tus) as i64), (((*(tu)).nlanes) as i64));
    (*(tu)).n_tus_per_lane = drm_fixp2int(temp1_fp);
    (*(tu)).paired_tus = { let __a: i32 = (*(tu)).n_tus_per_lane; let __b: i32 = temp1; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    (*(tu)).remainder_tus = (((*(tu)).n_tus_per_lane).wrapping_sub((((*(tu)).paired_tus).wrapping_mul(temp1))));
    if (((((*(tu)).remainder_tus).wrapping_sub((*(tu)).i_upper_boundary_count))) > ((0 as i32))) {
        (*(tu)).remainder_tus_upper = (*(tu)).i_upper_boundary_count;
        (*(tu)).remainder_tus_lower = (((*(tu)).remainder_tus).wrapping_sub((*(tu)).i_upper_boundary_count));
    } else {
        (*(tu)).remainder_tus_upper = (*(tu)).remainder_tus;
        (*(tu)).remainder_tus_lower = (0 as i32);
    }
    temp = (((((((*(tu)).paired_tus).wrapping_mul((((((*(tu)).i_upper_boundary_count).wrapping_mul((*(tu)).new_valid_boundary_link))).wrapping_add((((*(tu)).i_lower_boundary_count).wrapping_mul((((*(tu)).new_valid_boundary_link).wrapping_sub((1 as i32)))))))))).wrapping_add((((*(tu)).remainder_tus_upper).wrapping_mul((*(tu)).new_valid_boundary_link))))).wrapping_add((((*(tu)).remainder_tus_lower).wrapping_mul((((*(tu)).new_valid_boundary_link).wrapping_sub((1 as i32)))))));
    (*(tu)).total_valid_fp = drm_fixp_from_fraction(((temp) as i64), (((1 as i32)) as i64));
    if ((*(tu)).remainder_symbols_exist) != 0 {
        temp1_fp = (((*(tu)).total_valid_fp).wrapping_add((*(tu)).n_remainder_symbols_per_lane_fp));
        temp2_fp = drm_fixp_from_fraction((((*(tu)).n_tus_per_lane) as i64), (((1 as i32)) as i64));
        temp2_fp = ((temp2_fp).wrapping_add((*(tu)).last_partial_tu_fp));
        temp1_fp = drm_fixp_div(temp1_fp, temp2_fp);
    } else {
        temp2_fp = drm_fixp_from_fraction((((*(tu)).n_tus_per_lane) as i64), (((1 as i32)) as i64));
        temp1_fp = drm_fixp_div((*(tu)).total_valid_fp, temp2_fp);
    }
    (*(tu)).effective_valid_fp = temp1_fp;
    temp1_fp = drm_fixp_from_fraction((((*(tu)).tu_size) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul((*(tu)).ratio_fp, temp1_fp);
    (*(tu)).n_n_err_fp = fixp_subtract((*(tu)).effective_valid_fp, temp2_fp);
    temp1_fp = drm_fixp_from_fraction((((*(tu)).tu_size) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul((*(tu)).ratio_fp, temp1_fp);
    (*(tu)).n_err_fp = fixp_subtract((*(tu)).average_valid2_fp, temp2_fp);
    (*(tu)).even_distribution = (if (({ let __a: i32 = (*(tu)).n_tus; let __b: i32 = (*(tu)).nlanes; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) { (1 as i32) } else { (0 as i32) });
    temp1_fp = drm_fixp_from_fraction((((*(tu)).bpp) as i64), (((8 as i32)) as i64));
    temp2_fp = (*(tu)).lwidth_fp;
    temp1_fp = drm_fixp_mul(temp2_fp, temp1_fp);
    temp2_fp = drm_fixp_div(temp1_fp, (*(tu)).average_valid2_fp);
    (*(tu)).n_tus_incl_last_incomplete_tu = fixp2int_ceil(temp2_fp);
    temp1_fp = drm_fixp_from_fraction((((*(tu)).tu_size) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul((*(tu)).original_ratio_fp, temp1_fp);
    temp1_fp = fixp_subtract((*(tu)).average_valid2_fp, temp2_fp);
    temp2_fp = drm_fixp_from_fraction((((*(tu)).n_tus_incl_last_incomplete_tu) as i64), (((1 as i32)) as i64));
    temp1_fp = drm_fixp_mul(temp2_fp, temp1_fp);
    temp1 = fixp2int_ceil(temp1_fp);
    if ((((temp1_fp) as u32)) < ((((262144 as i32)) as u32))) {
        temp1 = drm_fixp2int(temp1_fp);
    }
    temp = (((*(tu)).i_upper_boundary_count).wrapping_mul((*(tu)).nlanes));
    temp1_fp = drm_fixp_from_fraction((((*(tu)).tu_size) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul((*(tu)).original_ratio_fp, temp1_fp);
    temp1_fp = drm_fixp_from_fraction((((*(tu)).new_valid_boundary_link) as i64), (((1 as i32)) as i64));
    temp2_fp = fixp_subtract(temp1_fp, temp2_fp);
    temp1_fp = drm_fixp_from_fraction(((temp) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul(temp1_fp, temp2_fp);
    temp2 = fixp2int_ceil(temp2_fp);
    if ((((temp2_fp) as u32)) < ((((262144 as i32)) as u32))) {
        temp2 = drm_fixp2int(temp2_fp);
    }
    (*(tu)).extra_required_bytes_new_tmp = ((temp1).wrapping_add(temp2));
    temp = (((*(tu)).extra_required_bytes_new_tmp).wrapping_mul((8 as i32)));
    temp1_fp = drm_fixp_div(((temp) as i64), (((*(tu)).bpp) as i64));
    (*(tu)).extra_pclk_cycles_tmp = fixp2int_ceil(temp1_fp);
    temp1_fp = drm_fixp_from_fraction((((*(tu)).extra_pclk_cycles_tmp) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul(temp1_fp, (*(tu)).lclk_fp);
    temp1_fp = drm_fixp_div(temp2_fp, (*(tu)).pclk_fp);
    temp = fixp2int_ceil(temp1_fp);
    if ((((temp1_fp) as u32)) < ((((262144 as i32)) as u32))) {
        temp = drm_fixp2int(temp1_fp);
    }
    (*(tu)).extra_pclk_cycles_in_link_clk_tmp = temp;
    (*(tu)).filler_size_tmp = (((*(tu)).tu_size).wrapping_sub((*(tu)).new_valid_boundary_link));
    (*(tu)).lower_filler_size_tmp = (((*(tu)).filler_size_tmp).wrapping_add((1 as i32)));
    (*(tu)).delay_start_link_tmp = (((((*(tu)).extra_pclk_cycles_in_link_clk_tmp).wrapping_add((*(tu)).lower_filler_size_tmp))).wrapping_add((*(tu)).extra_buffer_margin));
    temp1_fp = drm_fixp_from_fraction((((*(tu)).delay_start_link_tmp) as i64), (((1 as i32)) as i64));
    (*(tu)).delay_start_time_fp = drm_fixp_div(temp1_fp, (*(tu)).lclk_fp);
    if ((*(tu)).rb2) != 0 {
        temp1_fp = drm_fixp_mul((*(tu)).delay_start_time_fp, (*(tu)).lclk_fp);
        (*(tu)).delay_start_link_lclk = fixp2int_ceil(temp1_fp);
        if (((*(tu)).remainder_tus) > ((*(tu)).i_upper_boundary_count)) {
            temp = (((((*(tu)).remainder_tus).wrapping_sub((*(tu)).i_upper_boundary_count))).wrapping_mul((((*(tu)).new_valid_boundary_link).wrapping_sub((1 as i32)))));
            { let __old = temp; let __nv = __old.wrapping_add((((*(tu)).i_upper_boundary_count).wrapping_mul((*(tu)).new_valid_boundary_link))); temp = __nv; __nv };
            { let __old = temp; let __nv = __old.wrapping_mul((*(tu)).nlanes); temp = __nv; __nv };
        } else {
            temp = (((((*(tu)).nlanes).wrapping_mul((*(tu)).remainder_tus))).wrapping_mul((*(tu)).new_valid_boundary_link));
        }
        temp1 = (((*(tu)).i_lower_boundary_count).wrapping_mul((((*(tu)).new_valid_boundary_link).wrapping_sub((1 as i32)))));
        { let __old = temp1; let __nv = __old.wrapping_add((((*(tu)).i_upper_boundary_count).wrapping_mul((*(tu)).new_valid_boundary_link))); temp1 = __nv; __nv };
        { let __old = temp1; let __nv = __old.wrapping_mul((((*(tu)).paired_tus).wrapping_mul((*(tu)).nlanes))); temp1 = __nv; __nv };
        temp1_fp = drm_fixp_from_fraction((((((((*(tu)).n_symbols).wrapping_sub(temp1))).wrapping_sub(temp))) as i64), (((*(tu)).nlanes) as i64));
        (*(tu)).last_partial_lclk = fixp2int_ceil(temp1_fp);
        (*(tu)).tu_active_cycles = (((((*(tu)).n_tus_per_lane).wrapping_mul((*(tu)).tu_size))).wrapping_add((*(tu)).last_partial_lclk));
        (*(tu)).post_tu_hw_pipe_delay = (5 as i32);
        temp = (((((((*(tu)).pre_tu_hw_pipe_delay).wrapping_add((*(tu)).delay_start_link_lclk))).wrapping_add((*(tu)).tu_active_cycles))).wrapping_add((*(tu)).post_tu_hw_pipe_delay));
        if (((*(tu)).fec_en) == ((1 as i32))) {
            if (((*(tu)).nlanes) == ((1 as i32))) {
                temp1_fp = drm_fixp_from_fraction(((temp) as i64), (((500 as i32)) as i64));
                (*(tu)).parity_symbols = ((((((fixp2int_ceil(temp1_fp)).wrapping_mul((12 as i32)))).wrapping_add((1 as i32)))) as i64);
            } else {
                temp1_fp = drm_fixp_from_fraction(((temp) as i64), (((250 as i32)) as i64));
                (*(tu)).parity_symbols = ((((((fixp2int_ceil(temp1_fp)).wrapping_mul((6 as i32)))).wrapping_add((1 as i32)))) as i64);
            }
        } else {
            (*(tu)).parity_symbols = (0 as i64);
        }
        (*(tu)).link_config_hactive_time = ((((((temp) as i64)).wrapping_add((*(tu)).parity_symbols))) as i32);
        if (((*(tu)).resolution_line_time) >= ((((*(tu)).link_config_hactive_time).wrapping_add((1 as i32))))) {
            (*(tu)).hbp_delayStartCheck = (1 as i32);
        } else {
            (*(tu)).hbp_delayStartCheck = (0 as i32);
        }
    } else {
        compare_result_3 = _tu_param_compare((*(tu)).hbp_time_fp, (*(tu)).delay_start_time_fp);
        if ((compare_result_3) < ((2 as i32))) {
            (*(tu)).hbp_delayStartCheck = (1 as i32);
        } else {
            (*(tu)).hbp_delayStartCheck = (0 as i32);
        }
    }
    compare_result_1 = _tu_param_compare((*(tu)).n_n_err_fp, (*(tu)).diff_abs_fp);
    if ((compare_result_1) == ((2 as i32))) {
        compare_result_1 = (1 as i32);
    } else {
        compare_result_1 = (0 as i32);
    }
    compare_result_2 = _tu_param_compare((*(tu)).n_n_err_fp, (*(tu)).err_fp);
    if ((compare_result_2) == ((2 as i32))) {
        compare_result_2 = (1 as i32);
    } else {
        compare_result_2 = (0 as i32);
    }
    if (((((((((((((((((((*(tu)).even_distribution) == ((1 as i32)))) || ((((((*(tu)).even_distribution_BF) == ((0 as i32)))) && ((((*(tu)).even_distribution_legacy) == ((0 as i32)))))))) && ((((*(tu)).n_err_fp) >= ((0 as i64)))))) && ((((*(tu)).n_n_err_fp) >= ((0 as i64)))))) && ((compare_result_2) != 0))) && ((((compare_result_1) != 0) || ((((*(tu)).min_hblank_violated) == ((1 as i32)))))))) && ((((((*(tu)).new_valid_boundary_link).wrapping_sub((1 as i32)))) > ((0 as i32)))))) && ((((*(tu)).hbp_delayStartCheck) == ((1 as i32)))))) && ((((*(tu)).delay_start_link_tmp) <= ((1023 as i32))))) {
        (*(tu)).upper_boundary_count = (*(tu)).i_upper_boundary_count;
        (*(tu)).lower_boundary_count = (*(tu)).i_lower_boundary_count;
        (*(tu)).err_fp = (*(tu)).n_n_err_fp;
        (*(tu)).boundary_moderation_en = ((1 as i32)) != 0;
        (*(tu)).tu_size_desired = (*(tu)).tu_size;
        (*(tu)).valid_boundary_link = (*(tu)).new_valid_boundary_link;
        (*(tu)).effective_valid_recorded_fp = (*(tu)).effective_valid_fp;
        (*(tu)).even_distribution_BF = (1 as i32);
        (*(tu)).delay_start_link = (*(tu)).delay_start_link_tmp;
    } else {
        if (((*(tu)).boundary_mod_lower_err) == ((0 as i32))) {
            compare_result_1 = _tu_param_compare((*(tu)).n_n_err_fp, (*(tu)).diff_abs_fp);
            if ((compare_result_1) == ((2 as i32))) {
                (*(tu)).boundary_mod_lower_err = (1 as i32);
            }
        }
    }
}

// source line 401
unsafe extern "C" fn _dp_calc_boundary(mut tu: *mut tu_algo_data) {
    let mut temp1_fp: i64 = (0 as i64);
    let mut temp2_fp: i64 = (0 as i64);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            (*(tu)).err_fp = drm_fixp_from_fraction((((1000 as i32)) as i64), (((1 as i32)) as i64));
            temp1_fp = drm_fixp_div((*(tu)).lclk_fp, (*(tu)).pclk_fp);
            temp2_fp = drm_fixp_from_fraction((((*(tu)).delay_start_link_extra_pixclk) as i64), (((1 as i32)) as i64));
            temp1_fp = drm_fixp_mul(temp2_fp, temp1_fp);
            (*(tu)).extra_buffer_margin = fixp2int_ceil(temp1_fp);
            temp1_fp = drm_fixp_from_fraction((((*(tu)).bpp) as i64), (((8 as i32)) as i64));
            temp1_fp = drm_fixp_mul((*(tu)).lwidth_fp, temp1_fp);
            (*(tu)).n_symbols = fixp2int_ceil(temp1_fp);
            {
                (*(tu)).tu_size = (32 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __lp = ((&raw mut (*(tu)).tu_size)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }; }
                    if !((((*(tu)).tu_size) <= ((64 as i32)))) { break '__kf_loop_2; }
                    {
                        (*(tu)).i_upper_boundary_count = (1 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __lp = ((&raw mut (*(tu)).i_upper_boundary_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }; }
                            if !((((*(tu)).i_upper_boundary_count) <= ((15 as i32)))) { break '__kf_loop_3; }
                            {
                                (*(tu)).i_lower_boundary_count = (1 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __lp = ((&raw mut (*(tu)).i_lower_boundary_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }; }
                                    if !((((*(tu)).i_lower_boundary_count) <= ((15 as i32)))) { break '__kf_loop_4; }
                                    _tu_valid_boundary_calc(tu);
                                }
                            }
                        }
                    }
                }
            }
            { let __lp = ((&raw mut (*(tu)).delay_start_link_extra_pixclk)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if !((((((((!((*(tu)).boundary_moderation_en))) && ((((*(tu)).boundary_mod_lower_err) == ((1 as i32)))))) && ((((*(tu)).delay_start_link_extra_pixclk) != ((0 as u32)))))) && ((((((((*(tu)).second_loop_set) == ((0 as i32)))) && ((((*(tu)).rb2) == ((1 as i32)))))) || ((((*(tu)).rb2) == ((0 as i32)))))))) { break '__kf_loop_1; }
    }
}

// source line 435
unsafe extern "C" fn _dp_calc_extra_bytes(mut tu: *mut tu_algo_data) {
    let mut temp1_fp: i64 = (0 as i64);
    let mut temp2_fp: i64 = (0 as i64);
    temp1_fp = drm_fixp_from_fraction((((*(tu)).tu_size_desired) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul((*(tu)).original_ratio_fp, temp1_fp);
    temp1_fp = drm_fixp_from_fraction((((*(tu)).valid_boundary_link) as i64), (((1 as i32)) as i64));
    temp2_fp = fixp_subtract(temp1_fp, temp2_fp);
    if ((((temp2_fp) as u32)) <= ((((262144 as i32)) as u32))) {
        (*(tu)).extra_bytes = (0 as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]extra_bytes set to 0\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]extra_bytes set to 0\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    } else {
        temp1_fp = drm_fixp_from_fraction((((((*(tu)).n_tus).wrapping_add((1 as i32)))) as i64), (((1 as i32)) as i64));
        temp2_fp = drm_fixp_mul(temp1_fp, temp2_fp);
        (*(tu)).extra_bytes = fixp2int_ceil(temp2_fp);
    }
    temp1_fp = drm_fixp_from_fraction((((*(tu)).extra_bytes) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_from_fraction((((8 as i32)) as i64), (((*(tu)).bpp) as i64));
    temp1_fp = drm_fixp_mul(temp1_fp, temp2_fp);
    (*(tu)).extra_pclk_cycles = fixp2int_ceil(temp1_fp);
    temp1_fp = drm_fixp_div((*(tu)).lclk_fp, (*(tu)).pclk_fp);
    temp2_fp = drm_fixp_from_fraction((((*(tu)).extra_pclk_cycles) as i64), (((1 as i32)) as i64));
    temp1_fp = drm_fixp_mul(temp2_fp, temp1_fp);
    (*(tu)).extra_pclk_cycles_in_link_clk = fixp2int_ceil(temp1_fp);
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tu_update_timings(mut r#in: *mut dp_tu_calc_input, mut tu: *mut tu_algo_data) {
    let mut nlanes: i32 = 0 as i32;
    let mut dsc_num_slices: i32 = 0 as i32;
    let mut dsc_num_bytes: i32 = 0 as i32;
    let mut numerator: i32 = 0 as i32;
    let mut pclk_dsc_fp: i64 = 0 as i64;
    let mut dwidth_dsc_fp: i64 = 0 as i64;
    let mut hbp_dsc_fp: i64 = 0 as i64;
    let mut overhead_dsc_fp: i64 = 0 as i64;
    let mut tot_num_eoc_symbols: i32 = 0 as i32;
    let mut tot_num_hor_bytes: i32 = 0 as i32;
    let mut tot_num_dummy_bytes: i32 = 0 as i32;
    let mut dwidth_dsc_bytes: i32 = 0 as i32;
    let mut eoc_bytes: i32 = 0 as i32;
    let mut tot_num_hor_bytes_frac_fp: i64 = 0 as i64;
    let mut temp1_fp: i64 = 0 as i64;
    let mut temp2_fp: i64 = 0 as i64;
    let mut temp3_fp: i64 = 0 as i64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_fec_check: {
        nlanes = (*(r#in)).nlanes;
        dsc_num_slices = (*(r#in)).num_of_dsc_slices;
        dsc_num_bytes = (0 as i32);
        tot_num_eoc_symbols = (0 as i32);
        tot_num_hor_bytes = (0 as i32);
        tot_num_dummy_bytes = (0 as i32);
        dwidth_dsc_bytes = (0 as i32);
        eoc_bytes = (0 as i32);
        tot_num_hor_bytes_frac_fp = (0 as i64);
        (*(tu)).lclk_fp = drm_fixp_from_fraction((((*(r#in)).lclk) as i64), (((1 as i32)) as i64));
        (*(tu)).orig_lclk_fp = (*(tu)).lclk_fp;
        (*(tu)).pclk_fp = drm_fixp_from_fraction((((*(r#in)).pclk_khz) as i64), (((1000 as i32)) as i64));
        (*(tu)).orig_pclk_fp = (*(tu)).pclk_fp;
        (*(tu)).lwidth = (((*(r#in)).hactive) as i64);
        (*(tu)).hbp_relative_to_pclk = (((*(r#in)).hporch) as i64);
        (*(tu)).nlanes = (*(r#in)).nlanes;
        (*(tu)).bpp = (*(r#in)).bpp;
        (*(tu)).pixelEnc = (*(r#in)).pixel_enc;
        (*(tu)).dsc_en = (*(r#in)).dsc_en;
        (*(tu)).fec_en = (*(r#in)).fec_en;
        (*(tu)).async_en = (*(r#in)).async_en;
        (*(tu)).lwidth_fp = drm_fixp_from_fraction((((*(r#in)).hactive) as i64), (((1 as i32)) as i64));
        (*(tu)).orig_lwidth = (((*(r#in)).hactive) as i32);
        (*(tu)).hbp_relative_to_pclk_fp = drm_fixp_from_fraction((((*(r#in)).hporch) as i64), (((1 as i32)) as i64));
        (*(tu)).orig_hbp = (((*(r#in)).hporch) as i32);
        (*(tu)).rb2 = (if (((*(r#in)).hporch) < ((((160 as i32)) as u64))) { (1 as i32) } else { (0 as i32) });
        (*(tu)).comp_bpp = (*(r#in)).comp_bpp;
        (*(tu)).ppc_div_factor = (*(r#in)).ppc_div_factor;
        if (!(((*(r#in)).comp_bpp) != 0)) {
            (*(tu)).comp_bpp = (((8 as i32)) as i64);
        }
        if (((*(r#in)).ppc_div_factor) != ((4 as i32))) {
            (*(tu)).ppc_div_factor = (2 as i32);
        }
        if (((*(tu)).pixelEnc) == ((420 as i32))) {
            temp1_fp = drm_fixp_from_fraction((((2 as i32)) as i64), (((1 as i32)) as i64));
            (*(tu)).pclk_fp = drm_fixp_div((*(tu)).pclk_fp, temp1_fp);
            (*(tu)).lwidth_fp = drm_fixp_div((*(tu)).lwidth_fp, temp1_fp);
            (*(tu)).hbp_relative_to_pclk_fp = drm_fixp_div((*(tu)).hbp_relative_to_pclk_fp, temp1_fp);
        }
        if (((*(tu)).pixelEnc) == ((422 as i32))) {
            match (((*(tu)).bpp) as i128) {
                24 => '__kf_sw_1: {
                    (*(tu)).bpp = (16 as i32);
                    (*(tu)).bpc = (8 as i32);
                    break '__kf_sw_1;
                },
                30 => '__kf_sw_1: {
                    (*(tu)).bpp = (20 as i32);
                    (*(tu)).bpc = (10 as i32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    (*(tu)).bpp = (16 as i32);
                    (*(tu)).bpc = (8 as i32);
                    break '__kf_sw_1;
                },
            }
        } else {
            (*(tu)).bpc = { let __a: i32 = (*(tu)).bpp; let __b: i32 = (3 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        }
        if (!(((*(r#in)).dsc_en) != 0)) {
            break '__lbl_fec_check;
        }
        (*(tu)).bpp = (24 as i32);
        temp1_fp = drm_fixp_from_fraction((((*(r#in)).compress_ratio) as i64), (((100 as i32)) as i64));
        temp2_fp = drm_fixp_from_fraction((((*(r#in)).bpp) as i64), (((1 as i32)) as i64));
        temp3_fp = drm_fixp_div(temp2_fp, temp1_fp);
        temp2_fp = drm_fixp_mul((*(tu)).lwidth_fp, temp3_fp);
        temp1_fp = drm_fixp_from_fraction((((8 as i32)) as i64), (((1 as i32)) as i64));
        temp3_fp = drm_fixp_div(temp2_fp, temp1_fp);
        numerator = drm_fixp2int(temp3_fp);
        dsc_num_bytes = { let __a: i32 = numerator; let __b: i32 = dsc_num_slices; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        eoc_bytes = { let __a: i32 = dsc_num_bytes; let __b: i32 = nlanes; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
        tot_num_eoc_symbols = ((nlanes).wrapping_mul(dsc_num_slices));
        tot_num_hor_bytes = ((dsc_num_bytes).wrapping_mul(dsc_num_slices));
        tot_num_dummy_bytes = ((((nlanes).wrapping_sub(eoc_bytes))).wrapping_mul(dsc_num_slices));
        temp1_fp = drm_fixp_from_fraction((((8 as i32)) as i64), (((1 as i32)) as i64));
        temp2_fp = drm_fixp_from_fraction((((*(tu)).orig_lwidth) as i64), (((1 as i32)) as i64));
        temp3_fp = drm_fixp_div((*(tu)).comp_bpp, temp1_fp);
        tot_num_hor_bytes_frac_fp = drm_fixp_mul(temp3_fp, temp2_fp);
        if ((dsc_num_bytes) == ((0 as i32))) {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]incorrect no of bytes per slice=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dsc_num_bytes);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]incorrect no of bytes per slice=%d\n\0".as_ptr()) as *const u8), ((b"dp_tu_update_timings\0".as_ptr()) as *const u8), (*(get_current())).pid, dsc_num_bytes) };
        }
        dwidth_dsc_bytes = ((((tot_num_hor_bytes).wrapping_add(tot_num_eoc_symbols))).wrapping_add((if ((eoc_bytes) == ((0 as i32))) { (0 as i32) } else { tot_num_dummy_bytes })));
        temp1_fp = drm_fixp_from_fraction(((dwidth_dsc_bytes) as i64), (((1 as i32)) as i64));
        overhead_dsc_fp = drm_fixp_div(temp1_fp, tot_num_hor_bytes_frac_fp);
        dwidth_dsc_fp = drm_fixp_from_fraction(((dwidth_dsc_bytes) as i64), (((3 as i32)) as i64));
        temp2_fp = drm_fixp_mul((*(tu)).pclk_fp, dwidth_dsc_fp);
        temp1_fp = drm_fixp_div(temp2_fp, (*(tu)).lwidth_fp);
        pclk_dsc_fp = temp1_fp;
        temp1_fp = drm_fixp_div(pclk_dsc_fp, (*(tu)).pclk_fp);
        temp2_fp = drm_fixp_mul((*(tu)).hbp_relative_to_pclk_fp, temp1_fp);
        hbp_dsc_fp = temp2_fp;
        (*(tu)).pclk_fp = pclk_dsc_fp;
        (*(tu)).lwidth_fp = dwidth_dsc_fp;
        (*(tu)).hbp_relative_to_pclk_fp = hbp_dsc_fp;
    } // label: fec_check
    if ((*(r#in)).fec_en) != 0 {
        temp1_fp = drm_fixp_from_fraction((((976 as i32)) as i64), (((1000 as i32)) as i64));
        (*(tu)).lclk_fp = drm_fixp_mul((*(tu)).lclk_fp, temp1_fp);
    }
}

// source line 591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tu_calculate(mut r#in: *mut dp_tu_calc_input, mut tu_table: *mut dp_tu_calc_output) {
    let mut tu: tu_algo_data = core::mem::zeroed::<tu_algo_data>();
    let mut compare_result_1: i32 = 0 as i32;
    let mut compare_result_2: i32 = 0 as i32;
    let mut temp: u64 = (0 as u64);
    let mut temp1: u64 = 0 as u64;
    let mut temp_fp: i64 = (0 as i64);
    let mut temp1_fp: i64 = (0 as i64);
    let mut temp2_fp: i64 = (0 as i64);
    let mut LCLK_FAST_SKEW_fp: i64 = drm_fixp_from_fraction((((6 as i32)) as i64), (((10000 as i32)) as i64));
    let mut RATIO_SCALE_fp: i64 = drm_fixp_from_fraction((((1001 as i32)) as i64), (((1000 as i32)) as i64));
    let mut DP_BRUTE_FORCE: u8 = (((1 as i32)) as u8);
    let mut BRUTE_FORCE_THRESHOLD_fp: i64 = drm_fixp_from_fraction((((1 as i32)) as i64), (((10 as i32)) as i64));
    let mut EXTRA_PIXCLK_CYCLE_DELAY: u32 = (((4 as i32)) as u32);
    let mut HBLANK_MARGIN: i64 = drm_fixp_from_fraction((((4 as i32)) as i64), (((1 as i32)) as i64));
    let mut HBLANK_MARGIN_EXTRA: i64 = (0 as i64);
    memset((((((&raw mut (tu))) as *mut tu_algo_data)) as *mut core::ffi::c_void), (0 as i32), (496u64));
    dp_tu_update_timings(r#in, (((&raw mut (tu))) as *mut tu_algo_data));
    (tu).err_fp = drm_fixp_from_fraction((((1000 as i32)) as i64), (((1 as i32)) as i64));
    temp1_fp = drm_fixp_from_fraction((((4 as i32)) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul(temp1_fp, (tu).lclk_fp);
    temp_fp = drm_fixp_div(temp2_fp, (tu).pclk_fp);
    (tu).extra_buffer_margin = fixp2int_ceil(temp_fp);
    if (((((*(r#in)).compress_ratio) == ((375 as i32)))) && ((((tu).bpp) == ((30 as i32))))) {
        temp1_fp = drm_fixp_from_fraction((((24 as i32)) as i64), (((8 as i32)) as i64));
    } else {
        temp1_fp = drm_fixp_from_fraction((((tu).bpp) as i64), (((8 as i32)) as i64));
    }
    temp2_fp = drm_fixp_mul((tu).pclk_fp, temp1_fp);
    temp1_fp = drm_fixp_from_fraction((((tu).nlanes) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_div(temp2_fp, temp1_fp);
    (tu).ratio_fp = drm_fixp_div(temp2_fp, (tu).lclk_fp);
    (tu).original_ratio_fp = (tu).ratio_fp;
    (tu).boundary_moderation_en = ((0 as i32)) != 0;
    (tu).upper_boundary_count = (0 as i32);
    (tu).lower_boundary_count = (0 as i32);
    (tu).i_upper_boundary_count = (0 as i32);
    (tu).i_lower_boundary_count = (0 as i32);
    (tu).valid_lower_boundary_link = (0 as i32);
    (tu).even_distribution_BF = (0 as i32);
    (tu).even_distribution_legacy = (0 as i32);
    (tu).even_distribution = (0 as i32);
    (tu).hbp_delayStartCheck = (0 as i32);
    (tu).pre_tu_hw_pipe_delay = (0 as i32);
    (tu).post_tu_hw_pipe_delay = (0 as i32);
    (tu).link_config_hactive_time = (0 as i32);
    (tu).delay_start_link_lclk = (0 as i32);
    (tu).tu_active_cycles = (0 as i32);
    (tu).resolution_line_time = (0 as i32);
    (tu).last_partial_lclk = (0 as i32);
    (tu).delay_start_time_fp = (0 as i64);
    (tu).second_loop_set = (0 as i32);
    (tu).err_fp = drm_fixp_from_fraction((((1000 as i32)) as i64), (((1 as i32)) as i64));
    (tu).n_err_fp = (0 as i64);
    (tu).n_n_err_fp = (0 as i64);
    temp = ((drm_fixp2int((tu).lwidth_fp)) as u64);
    if (((((({ let __a: u32 = ((temp) as u32); let __b: u32 = (((tu).nlanes) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u32)))) && (((_tu_param_compare((tu).ratio_fp, (((4294967296 as u64)) as i64))) == ((2 as i32)))))) && ((((tu).dsc_en) == ((0 as i32))))) {
        (tu).ratio_fp = drm_fixp_mul((tu).ratio_fp, RATIO_SCALE_fp);
    }
    if ((_tu_param_compare((tu).ratio_fp, (((4294967296 as u64)) as i64))) == ((1 as i32))) {
        (tu).ratio_fp = (((4294967296 as u64)) as i64);
    }
    if ((HBLANK_MARGIN_EXTRA) != ((0 as i64))) {
        { let __old = HBLANK_MARGIN; let __nv = __old.wrapping_add(HBLANK_MARGIN_EXTRA); HBLANK_MARGIN = __nv; __nv };
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]increased HBLANK_MARGIN to %lld. (PLUS%lld)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, HBLANK_MARGIN, HBLANK_MARGIN_EXTRA);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]increased HBLANK_MARGIN to %lld. (PLUS%lld)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, HBLANK_MARGIN, HBLANK_MARGIN_EXTRA);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    {
        (tu).tu_size = (32 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __lp = ((&raw mut (tu).tu_size)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }; }
            if !((((tu).tu_size) <= ((64 as i32)))) { break '__kf_loop_1; }
            temp1_fp = drm_fixp_from_fraction((((tu).tu_size) as i64), (((1 as i32)) as i64));
            temp2_fp = drm_fixp_mul((tu).ratio_fp, temp1_fp);
            temp = ((fixp2int_ceil(temp2_fp)) as u64);
            temp1_fp = drm_fixp_from_fraction(((temp) as i64), (((1 as i32)) as i64));
            (tu).n_err_fp = fixp_subtract(temp1_fp, temp2_fp);
            if (((tu).n_err_fp) < ((tu).err_fp)) {
                (tu).err_fp = (tu).n_err_fp;
                (tu).tu_size_desired = (tu).tu_size;
            }
        }
    }
    (tu).tu_size_minus1 = (((tu).tu_size_desired).wrapping_sub((1 as i32)));
    temp1_fp = drm_fixp_from_fraction((((tu).tu_size_desired) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_mul((tu).ratio_fp, temp1_fp);
    (tu).valid_boundary_link = fixp2int_ceil(temp2_fp);
    temp1_fp = drm_fixp_from_fraction((((tu).bpp) as i64), (((8 as i32)) as i64));
    temp2_fp = (tu).lwidth_fp;
    temp2_fp = drm_fixp_mul(temp2_fp, temp1_fp);
    temp1_fp = drm_fixp_from_fraction((((tu).valid_boundary_link) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_div(temp2_fp, temp1_fp);
    (tu).n_tus = drm_fixp2int(temp2_fp);
    if ((((temp2_fp) & ((((4294967295 as u32)) as i64)))) > ((((4294963200 as u32)) as i64))) {
        { let __lp = ((&raw mut (tu).n_tus)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
    }
    (tu).even_distribution_legacy = (if (({ let __a: i32 = (tu).n_tus; let __b: i32 = (tu).nlanes; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) { (1 as i32) } else { (0 as i32) });
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]n_sym= %d, n_tus= %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (tu).valid_boundary_link, (tu).n_tus);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]n_sym= %d, n_tus= %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (tu).valid_boundary_link, (tu).n_tus);
            } else {
                (0 as i32);
            }
        }
    }
    _dp_calc_extra_bytes((((&raw mut (tu))) as *mut tu_algo_data));
    (tu).filler_size = (((tu).tu_size_desired).wrapping_sub((tu).valid_boundary_link));
    temp1_fp = drm_fixp_from_fraction((((tu).tu_size_desired) as i64), (((1 as i32)) as i64));
    (tu).ratio_by_tu_fp = drm_fixp_mul((tu).ratio_fp, temp1_fp);
    (tu).delay_start_link = (((((tu).extra_pclk_cycles_in_link_clk).wrapping_add((tu).filler_size))).wrapping_add((tu).extra_buffer_margin));
    (tu).resulting_valid_fp = drm_fixp_from_fraction((((tu).valid_boundary_link) as i64), (((1 as i32)) as i64));
    temp1_fp = drm_fixp_from_fraction((((tu).tu_size_desired) as i64), (((1 as i32)) as i64));
    temp2_fp = drm_fixp_div((tu).resulting_valid_fp, temp1_fp);
    (tu).TU_ratio_err_fp = ((temp2_fp).wrapping_sub((tu).original_ratio_fp));
    temp1_fp = drm_fixp_from_fraction((((tu).hbp_relative_to_pclk).wrapping_sub(HBLANK_MARGIN)), (((1 as i32)) as i64));
    (tu).hbp_time_fp = drm_fixp_div(temp1_fp, (tu).pclk_fp);
    temp1_fp = drm_fixp_from_fraction((((tu).delay_start_link) as i64), (((1 as i32)) as i64));
    (tu).delay_start_time_fp = drm_fixp_div(temp1_fp, (tu).lclk_fp);
    compare_result_1 = _tu_param_compare((tu).hbp_time_fp, (tu).delay_start_time_fp);
    if ((compare_result_1) == ((2 as i32))) {
        (tu).min_hblank_violated = (1 as i32);
    }
    (tu).hactive_time_fp = drm_fixp_div((tu).lwidth_fp, (tu).pclk_fp);
    compare_result_2 = _tu_param_compare((tu).hactive_time_fp, (tu).delay_start_time_fp);
    if ((compare_result_2) == ((2 as i32))) {
        (tu).min_hblank_violated = (1 as i32);
    }
    (tu).delay_start_link_extra_pixclk = EXTRA_PIXCLK_CYCLE_DELAY;
    (tu).diff_abs_fp = (((tu).resulting_valid_fp).wrapping_sub((tu).ratio_by_tu_fp));
    temp = ((drm_fixp2int((tu).diff_abs_fp)) as u64);
    if (((!((temp) != 0))) && ((((tu).diff_abs_fp) <= ((((65535 as i32)) as i64))))) {
        (tu).diff_abs_fp = (0 as i64);
    }
    if (((tu).diff_abs_fp) < ((0 as i64))) {
        (tu).diff_abs_fp = drm_fixp_mul((tu).diff_abs_fp, ((((1 as i32)).wrapping_neg()) as i64));
    }
    (tu).boundary_mod_lower_err = (0 as i32);
    temp1_fp = drm_fixp_div((tu).orig_lclk_fp, (tu).orig_pclk_fp);
    temp2_fp = drm_fixp_from_fraction((((((tu).orig_lwidth).wrapping_add((tu).orig_hbp))) as i64), (((tu).ppc_div_factor) as i64));
    temp_fp = drm_fixp_mul(temp1_fp, temp2_fp);
    (tu).resolution_line_time = drm_fixp2int(temp_fp);
    (tu).pre_tu_hw_pipe_delay = ((((((((fixp2int_ceil(temp1_fp)).wrapping_add((2 as i32)))).wrapping_add((3 as i32)))).wrapping_add((3 as i32)))).wrapping_add((1 as i32)));
    (tu).post_tu_hw_pipe_delay = (5 as i32);
    temp1_fp = drm_fixp_from_fraction((((tu).bpp) as i64), (((8 as i32)) as i64));
    temp1_fp = drm_fixp_mul((tu).lwidth_fp, temp1_fp);
    (tu).n_symbols = fixp2int_ceil(temp1_fp);
    if ((tu).rb2) != 0 {
        temp1_fp = drm_fixp_mul((tu).delay_start_time_fp, (tu).lclk_fp);
        (tu).delay_start_link_lclk = fixp2int_ceil(temp1_fp);
        (tu).new_valid_boundary_link = (tu).valid_boundary_link;
        (tu).i_upper_boundary_count = (1 as i32);
        (tu).i_lower_boundary_count = (0 as i32);
        temp1 = (((((tu).i_upper_boundary_count).wrapping_mul((tu).new_valid_boundary_link))) as u64);
        { let __old = temp1; let __nv = __old.wrapping_add((((((tu).i_lower_boundary_count).wrapping_mul((((tu).new_valid_boundary_link).wrapping_sub((1 as i32)))))) as u64)); temp1 = __nv; __nv };
        temp = (((((tu).i_upper_boundary_count).wrapping_add((tu).i_lower_boundary_count))) as u64);
        (tu).average_valid2_fp = drm_fixp_from_fraction(((temp1) as i64), ((temp) as i64));
        temp1_fp = drm_fixp_from_fraction((((tu).bpp) as i64), (((8 as i32)) as i64));
        temp1_fp = drm_fixp_mul((tu).lwidth_fp, temp1_fp);
        temp2_fp = drm_fixp_div(temp1_fp, (tu).average_valid2_fp);
        (tu).n_tus = drm_fixp2int(temp2_fp);
        (tu).n_tus_per_lane = { let __a: i32 = (tu).n_tus; let __b: i32 = (tu).nlanes; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        (tu).paired_tus = (({ let __a: u64 = (((tu).n_tus_per_lane) as u64); let __b: u64 = temp; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        (tu).remainder_tus = (((((((tu).n_tus_per_lane) as u64)).wrapping_sub((((((tu).paired_tus) as u64)).wrapping_mul(temp))))) as i32);
        if (((tu).remainder_tus) > ((tu).i_upper_boundary_count)) {
            temp = (((((((tu).remainder_tus).wrapping_sub((tu).i_upper_boundary_count))).wrapping_mul((((tu).new_valid_boundary_link).wrapping_sub((1 as i32)))))) as u64);
            { let __old = temp; let __nv = __old.wrapping_add((((((tu).i_upper_boundary_count).wrapping_mul((tu).new_valid_boundary_link))) as u64)); temp = __nv; __nv };
            { let __old = temp; let __nv = __old.wrapping_mul((((tu).nlanes) as u64)); temp = __nv; __nv };
        } else {
            temp = (((((((tu).nlanes).wrapping_mul((tu).remainder_tus))).wrapping_mul((tu).new_valid_boundary_link))) as u64);
        }
        temp1 = (((((tu).i_lower_boundary_count).wrapping_mul((((tu).new_valid_boundary_link).wrapping_sub((1 as i32)))))) as u64);
        { let __old = temp1; let __nv = __old.wrapping_add((((((tu).i_upper_boundary_count).wrapping_mul((tu).new_valid_boundary_link))) as u64)); temp1 = __nv; __nv };
        { let __old = temp1; let __nv = __old.wrapping_mul((((((tu).paired_tus).wrapping_mul((tu).nlanes))) as u64)); temp1 = __nv; __nv };
        temp1_fp = drm_fixp_from_fraction((((((((((tu).n_symbols) as u64)).wrapping_sub(temp1))).wrapping_sub(temp))) as i64), (((tu).nlanes) as i64));
        (tu).last_partial_lclk = fixp2int_ceil(temp1_fp);
        (tu).tu_active_cycles = (((((tu).n_tus_per_lane).wrapping_mul((tu).tu_size))).wrapping_add((tu).last_partial_lclk));
        temp = (((((((((tu).pre_tu_hw_pipe_delay).wrapping_add((tu).delay_start_link_lclk))).wrapping_add((tu).tu_active_cycles))).wrapping_add((tu).post_tu_hw_pipe_delay))) as u64);
        if (((tu).fec_en) == ((1 as i32))) {
            if (((tu).nlanes) == ((1 as i32))) {
                temp1_fp = drm_fixp_from_fraction(((temp) as i64), (((500 as i32)) as i64));
                (tu).parity_symbols = ((((((fixp2int_ceil(temp1_fp)).wrapping_mul((12 as i32)))).wrapping_add((1 as i32)))) as i64);
            } else {
                temp1_fp = drm_fixp_from_fraction(((temp) as i64), (((250 as i32)) as i64));
                (tu).parity_symbols = ((((((fixp2int_ceil(temp1_fp)).wrapping_mul((6 as i32)))).wrapping_add((1 as i32)))) as i64);
            }
        } else {
            (tu).parity_symbols = (0 as i64);
        }
        (tu).link_config_hactive_time = ((((temp).wrapping_add((((tu).parity_symbols) as u64)))) as i32);
        if (((((tu).link_config_hactive_time).wrapping_add((1 as i32)))) >= ((tu).resolution_line_time)) {
            (tu).min_hblank_violated = (1 as i32);
        }
    }
    (tu).delay_start_time_fp = (0 as i64);
    if (((((((tu).diff_abs_fp) != ((0 as i64)))) && ((((((((tu).diff_abs_fp) > (BRUTE_FORCE_THRESHOLD_fp))) || ((((tu).even_distribution_legacy) == ((0 as i32)))))) || (((((DP_BRUTE_FORCE) as i32)) == ((1 as i32)))))))) || ((((tu).min_hblank_violated) == ((1 as i32))))) {
        _dp_calc_boundary((((&raw mut (tu))) as *mut tu_algo_data));
        if (tu).boundary_moderation_en {
            temp1_fp = drm_fixp_from_fraction((((((((tu).upper_boundary_count).wrapping_mul((tu).valid_boundary_link))).wrapping_add((((tu).lower_boundary_count).wrapping_mul((((tu).valid_boundary_link).wrapping_sub((1 as i32)))))))) as i64), (((1 as i32)) as i64));
            temp2_fp = drm_fixp_from_fraction((((((tu).upper_boundary_count).wrapping_add((tu).lower_boundary_count))) as i64), (((1 as i32)) as i64));
            (tu).resulting_valid_fp = drm_fixp_div(temp1_fp, temp2_fp);
            temp1_fp = drm_fixp_from_fraction((((tu).tu_size_desired) as i64), (((1 as i32)) as i64));
            (tu).ratio_by_tu_fp = drm_fixp_mul((tu).original_ratio_fp, temp1_fp);
            (tu).valid_lower_boundary_link = (((tu).valid_boundary_link).wrapping_sub((1 as i32)));
            temp1_fp = drm_fixp_from_fraction((((tu).bpp) as i64), (((8 as i32)) as i64));
            temp1_fp = drm_fixp_mul((tu).lwidth_fp, temp1_fp);
            temp2_fp = drm_fixp_div(temp1_fp, (tu).resulting_valid_fp);
            (tu).n_tus = drm_fixp2int(temp2_fp);
            (tu).tu_size_minus1 = (((tu).tu_size_desired).wrapping_sub((1 as i32)));
            (tu).even_distribution_BF = (1 as i32);
            temp1_fp = drm_fixp_from_fraction((((tu).tu_size_desired) as i64), (((1 as i32)) as i64));
            temp2_fp = drm_fixp_div((tu).resulting_valid_fp, temp1_fp);
            (tu).TU_ratio_err_fp = ((temp2_fp).wrapping_sub((tu).original_ratio_fp));
        }
    }
    if ((tu).async_en) != 0 {
        temp2_fp = drm_fixp_mul(LCLK_FAST_SKEW_fp, (tu).lwidth_fp);
        temp = ((fixp2int_ceil(temp2_fp)) as u64);
        temp1_fp = drm_fixp_from_fraction((((tu).nlanes) as i64), (((1 as i32)) as i64));
        temp2_fp = drm_fixp_mul((tu).original_ratio_fp, temp1_fp);
        temp1_fp = drm_fixp_from_fraction((((tu).bpp) as i64), (((8 as i32)) as i64));
        temp2_fp = drm_fixp_div(temp1_fp, temp2_fp);
        temp1_fp = drm_fixp_from_fraction(((temp) as i64), (((1 as i32)) as i64));
        temp2_fp = drm_fixp_mul(temp1_fp, temp2_fp);
        temp = ((drm_fixp2int(temp2_fp)) as u64);
        { let __lp = ((&raw mut (tu).delay_start_link)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((temp) as i32)); *__lp = __nv; __nv };
    }
    temp1_fp = drm_fixp_from_fraction((((tu).delay_start_link) as i64), (((1 as i32)) as i64));
    (tu).delay_start_time_fp = drm_fixp_div(temp1_fp, (tu).lclk_fp);
    (*(tu_table)).valid_boundary_link = (((tu).valid_boundary_link) as u32);
    (*(tu_table)).delay_start_link = (((tu).delay_start_link) as u32);
    (*(tu_table)).boundary_moderation_en = (tu).boundary_moderation_en;
    (*(tu_table)).valid_lower_boundary_link = (((tu).valid_lower_boundary_link) as u32);
    (*(tu_table)).upper_boundary_count = (((tu).upper_boundary_count) as u32);
    (*(tu_table)).lower_boundary_count = (((tu).lower_boundary_count) as u32);
    (*(tu_table)).tu_size_minus1 = (((tu).tu_size_minus1) as u32);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]TU: %d %d %d %d %d %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(tu_table)).valid_boundary_link, (*(tu_table)).delay_start_link, (((*(tu_table)).boundary_moderation_en) as i32), (*(tu_table)).valid_lower_boundary_link, (*(tu_table)).upper_boundary_count, (*(tu_table)).lower_boundary_count, (*(tu_table)).tu_size_minus1);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]TU: %d %d %d %d %d %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(tu_table)).valid_boundary_link, (*(tu_table)).delay_start_link, (((*(tu_table)).boundary_moderation_en) as i32), (*(tu_table)).valid_lower_boundary_link, (*(tu_table)).upper_boundary_count, (*(tu_table)).lower_boundary_count, (*(tu_table)).tu_size_minus1) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]TU: %d %d %d %d %d %d %d\n\0".as_ptr()) as *const u8), ((b"dp_tu_calculate\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(tu_table)).valid_boundary_link, (*(tu_table)).delay_start_link, (((*(tu_table)).boundary_moderation_en) as i32), (*(tu_table)).valid_lower_boundary_link, (*(tu_table)).upper_boundary_count, (*(tu_table)).lower_boundary_count, (*(tu_table)).tu_size_minus1) };
            }
        }
    }
}

// source line 901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tu_dsc_get_num_extra_pclk(mut pclk_factor: u32, mut input: *mut dp_tu_compression_info) -> u32 {
    let mut extra_width: u32 = (0 as u32);
    let mut dto_n: u32 = (0 as u32);
    let mut dto_d: u32 = (0 as u32);
    let mut remainder: u32 = 0 as u32;
    let mut ack_required: i32 = 0 as i32;
    let mut last_few_ack_required: i32 = 0 as i32;
    let mut accum_ack: i32 = 0 as i32;
    let mut last_few_pclk: i32 = 0 as i32;
    let mut last_few_pclk_required: i32 = 0 as i32;
    let mut ppc_div_factor: i32 = (if (((*(input)).ppc_div_factor) == ((4 as i32))) { (4 as i32) } else { (2 as i32) });
    let mut start: i32 = 0 as i32;
    let mut temp: i32 = 0 as i32;
    let mut line_width: i32 = { let __a: i32 = (((*(input)).pic_width) as i32); let __b: i32 = ppc_div_factor; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    let mut temp1_fp: i64 = 0 as i64;
    let mut dsc_params: dp_dsc_dto_params = core::mem::zeroed::<dp_dsc_dto_params>();
    (dsc_params).src_bpp = (*(input)).src_bpp;
    (dsc_params).tgt_bpp = (*(input)).tgt_bpp;
    dp_panel_get_dto_params(pclk_factor, (((&raw mut (dsc_params))) as *mut dp_dsc_dto_params));
    dto_n = (dsc_params).num;
    dto_d = (dsc_params).denom;
    ack_required = (*(input)).pclk_per_line;
    last_few_pclk = (({ let __a: u32 = ((line_width) as u32); let __b: u32 = dto_d; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    temp1_fp = drm_fixp_from_fraction(((line_width) as i64), ((dto_d) as i64));
    temp = drm_fixp2int(temp1_fp);
    temp = ((((dto_n).wrapping_mul(((temp) as u32)))) as i32);
    last_few_ack_required = ((ack_required).wrapping_sub(temp));
    remainder = dto_n;
    accum_ack = (0 as i32);
    last_few_pclk_required = (0 as i32);
    if ((dto_n) == ((0 as u32))) {
        return (0 as u32);
    }
    '__kf_loop_1: while ((accum_ack) < (last_few_ack_required)) {
        { let __old = last_few_pclk_required; let __nv = (__old).wrapping_add(1); last_few_pclk_required = __nv; __old };
        if ((remainder) >= (dto_n)) {
            start = ((remainder) as i32);
        } else {
            start = ((((remainder).wrapping_add(dto_d))) as i32);
        }
        remainder = ((((start) as u32)).wrapping_sub(dto_n));
        if ((remainder) < (dto_n)) {
            { let __old = accum_ack; let __nv = (__old).wrapping_add(1); accum_ack = __nv; __old };
        }
    }
    if ((last_few_pclk) < (last_few_pclk_required)) {
        extra_width = ((((last_few_pclk_required).wrapping_sub(last_few_pclk))) as u32);
    } else {
        extra_width = (0 as u32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]extra pclks required: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, extra_width);
        } else {
            (0 as i32);
        }
    }
    return extra_width;
}

// source line 966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tu_dhdr_pkt_limit(mut input: *mut dp_tu_dhdr_info) -> u32 {
    let mut mdpclk_fp: i64 = drm_fixp_from_fraction((((*(input)).mdp_clk) as i64), (((1000000 as i32)) as i64));
    let mut lclk_fp: i64 = drm_fixp_from_fraction((((*(input)).lclk) as i64), (((1000 as i32)) as i64));
    let mut pclk_fp: i64 = drm_fixp_from_fraction((((*(input)).pclk) as i64), (((1000 as i32)) as i64));
    let mut nlanes_fp: i64 = drm_int2fixp((((*(input)).nlanes) as i32));
    let mut target_sc: i64 = (*(input)).mst_target_sc;
    let mut hactive_fp: i64 = drm_int2fixp((((*(input)).h_active) as i32));
    let mut i1_fp: i64 = (((4294967296 as u64)) as i64);
    let mut i2_fp: i64 = drm_int2fixp((2 as i32));
    let mut i10_fp: i64 = drm_int2fixp((10 as i32));
    let mut i56_fp: i64 = drm_int2fixp((56 as i32));
    let mut i64_fp: i64 = drm_int2fixp((64 as i32));
    let mut mst_bw_fp: i64 = i1_fp;
    let mut fec_factor_fp: i64 = i1_fp;
    let mut mst_bw64_fp: i64 = 0 as i64;
    let mut mst_bw64_ceil_fp: i64 = 0 as i64;
    let mut nlanes56_fp: i64 = 0 as i64;
    let mut f1: u32 = 0 as u32;
    let mut f2: u32 = 0 as u32;
    let mut f3: u32 = 0 as u32;
    let mut f4: u32 = 0 as u32;
    let mut f5: u32 = 0 as u32;
    let mut deploy_period: u32 = 0 as u32;
    let mut target_period: u32 = 0 as u32;
    let mut f3_f5_slot_fp: i64 = 0 as i64;
    let mut calc_pkt_limit: u32 = 0 as u32;
    let mut max_pkt_limit: u32 = (((64 as i32)) as u32);
    if ((((((*(input)).fec_en) as i32)) != 0) && (((((*(input)).mst_en) as i32)) != 0)) {
        fec_factor_fp = drm_fixp_from_fraction((((64000 as i32)) as i64), (((65537 as i32)) as i64));
    }
    if (*(input)).mst_en {
        mst_bw_fp = drm_fixp_div(target_sc, i64_fp);
    }
    f1 = ((fixp2int_ceil(drm_fixp_div(drm_fixp_mul(i10_fp, lclk_fp), mdpclk_fp))) as u32);
    f2 = ((((fixp2int_ceil(drm_fixp_div(drm_fixp_mul(i2_fp, lclk_fp), mdpclk_fp))).wrapping_add(fixp2int_ceil(drm_fixp_div(drm_fixp_mul(i1_fp, lclk_fp), mdpclk_fp))))) as u32);
    mst_bw64_fp = drm_fixp_mul(mst_bw_fp, i64_fp);
    if ((drm_fixp2int(mst_bw64_fp)) == ((0 as i32))) {
        f3_f5_slot_fp = drm_fixp_div(i1_fp, drm_int2fixp(fixp2int_ceil(drm_fixp_div(i1_fp, mst_bw64_fp))));
    } else {
        f3_f5_slot_fp = drm_int2fixp(drm_fixp2int(mst_bw64_fp));
    }
    mst_bw64_ceil_fp = drm_int2fixp(fixp2int_ceil(mst_bw64_fp));
    f3 = (((((2 as i32)).wrapping_add(drm_fixp2int(drm_fixp_mul(drm_int2fixp(((drm_fixp2int(drm_fixp_div(i2_fp, f3_f5_slot_fp))).wrapping_add((1 as i32)))), ((i64_fp).wrapping_sub(mst_bw64_ceil_fp))))))) as u32);
    if (!((*(input)).mst_en)) {
        f4 = (((((((1 as i32)).wrapping_add(drm_fixp2int(drm_fixp_div(drm_int2fixp((50 as i32)), nlanes_fp))))).wrapping_add(drm_fixp2int(drm_fixp_div(nlanes_fp, i2_fp))))) as u32);
        f5 = (0 as u32);
    } else {
        f4 = (0 as u32);
        nlanes56_fp = drm_fixp_div(i56_fp, nlanes_fp);
        f5 = ((drm_fixp2int(drm_fixp_mul(drm_int2fixp(((drm_fixp2int(drm_fixp_div(((i1_fp).wrapping_add(nlanes56_fp)), f3_f5_slot_fp))).wrapping_add((1 as i32)))), ((((((i64_fp).wrapping_sub(mst_bw64_ceil_fp))).wrapping_add(i1_fp))).wrapping_add(nlanes56_fp))))) as u32);
    }
    deploy_period = ((((((((((f1).wrapping_add(f2))).wrapping_add(f3))).wrapping_add(f4))).wrapping_add(f5))).wrapping_add((((19 as i32)) as u32)));
    target_period = ((drm_fixp2int(drm_fixp_mul(fec_factor_fp, drm_fixp_mul(hactive_fp, drm_fixp_div(lclk_fp, pclk_fp))))) as u32);
    calc_pkt_limit = { let __a: u32 = target_period; let __b: u32 = deploy_period; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]input: %d, %d, %d, %d, %d, 0x%llx, %d, %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(input)).mdp_clk, (*(input)).lclk, (*(input)).pclk, (*(input)).h_active, (*(input)).nlanes, (*(input)).mst_target_sc, (if ((((*(input)).mst_en) as i32)) != 0 { (1 as i32) } else { (0 as i32) }), (if ((((*(input)).fec_en) as i32)) != 0 { (1 as i32) } else { (0 as i32) }));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]input: %d, %d, %d, %d, %d, 0x%llx, %d, %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(input)).mdp_clk, (*(input)).lclk, (*(input)).pclk, (*(input)).h_active, (*(input)).nlanes, (*(input)).mst_target_sc, (if ((((*(input)).mst_en) as i32)) != 0 { (1 as i32) } else { (0 as i32) }), (if ((((*(input)).fec_en) as i32)) != 0 { (1 as i32) } else { (0 as i32) }));
            } else {
                (0 as i32);
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]factors: %d, %d, %d, %d, %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, f1, f2, f3, f4, f5);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]factors: %d, %d, %d, %d, %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, f1, f2, f3, f4, f5);
            } else {
                (0 as i32);
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]d_p: %d, t_p: %d, maxPkts: %d%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, deploy_period, target_period, calc_pkt_limit, (if ((calc_pkt_limit) > (max_pkt_limit)) { ((b" CAPPED\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]d_p: %d, t_p: %d, maxPkts: %d%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, deploy_period, target_period, calc_pkt_limit, (if ((calc_pkt_limit) > (max_pkt_limit)) { ((b" CAPPED\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
            } else {
                (0 as i32);
            }
        }
    }
    if ((calc_pkt_limit) > (max_pkt_limit)) {
        calc_pkt_limit = max_pkt_limit;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]packet limit per line = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, calc_pkt_limit);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]packet limit per line = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, calc_pkt_limit);
            } else {
                (0 as i32);
            }
        }
    }
    return calc_pkt_limit;
}

// source line 1043
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tu_mst_rg_calc(mut r#in: *mut dp_tu_mst_rg_in, mut out: *mut dp_tu_mst_rg_out) {
    let mut pclk: u64 = (*(r#in)).pclk_khz;
    let mut lclk: u64 = (*(r#in)).lclk_khz;
    let mut lanes: u64 = (((*(r#in)).nlanes) as u64);
    let mut bpp: u64 = (((if ((((*(r#in)).dsc_en) as i32)) != 0 { (((*(r#in)).tgt_bpp) as i32) } else { (((*(r#in)).src_bpp) as i32) })) as u64);
    let mut pbn: u64 = (*(r#in)).pbn;
    let mut min_slot_cnt_fp: u64 = 0 as u64;
    let mut max_slot_cnt_fp: u64 = 0 as u64;
    let mut raw_target_sc_fp: u64 = 0 as u64;
    let mut target_sc_fp: u64 = 0 as u64;
    let mut ts_int: u64 = 0 as u64;
    let mut x_int: u32 = 0 as u32;
    let mut y_frac_enum: u32 = 0 as u32;
    let mut target_strm_sym_fp: u64 = 0 as u64;
    let mut y_frac_enum_fp: u64 = 0 as u64;
    let mut numerator: u64 = 0 as u64;
    let mut denominator: u64 = 0 as u64;
    let mut numerator_fp: u64 = 0 as u64;
    let mut denominator_fp: u64 = 0 as u64;
    let mut temp: u64 = 0 as u64;
    let mut temp_fp: u64 = 0 as u64;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]rg calc input: %llu %llu %llu %llu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, lclk, pclk, bpp, pbn);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]rg calc input: %llu %llu %llu %llu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, lclk, pclk, bpp, pbn);
            } else {
                (0 as i32);
            }
        }
    }
    numerator = ((((((pclk).wrapping_mul(bpp))).wrapping_mul((((64 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64)));
    denominator = ((((((lclk).wrapping_mul(lanes))).wrapping_mul((((8 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64)));
    min_slot_cnt_fp = ((drm_fixp_from_fraction(((numerator) as i64), ((denominator) as i64))) as u64);
    numerator = ((((pbn).wrapping_mul((((54 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64)));
    denominator = ((lclk).wrapping_mul(lanes));
    if (*(r#in)).margin_ovrd {
        { let __old = numerator; let __nv = __old.wrapping_mul((((1000 as i32)) as u64)); numerator = __nv; __nv };
        { let __old = denominator; let __nv = __old.wrapping_mul((((1006 as i32)) as u64)); denominator = __nv; __nv };
    }
    max_slot_cnt_fp = ((drm_fixp_from_fraction(((numerator) as i64), ((denominator) as i64))) as u64);
    numerator_fp = ((max_slot_cnt_fp).wrapping_add(min_slot_cnt_fp));
    denominator_fp = ((drm_fixp_from_fraction((((2 as i32)) as i64), (((1 as i32)) as i64))) as u64);
    raw_target_sc_fp = ((drm_fixp_div(((numerator_fp) as i64), ((denominator_fp) as i64))) as u64);
    if (*(r#in)).fec_en {
        raw_target_sc_fp = ((drm_fixp_mul(((raw_target_sc_fp) as i64), (*(r#in)).fec_overhead_fp)) as u64);
    }
    if (*(r#in)).dsc_en {
        raw_target_sc_fp = ((drm_fixp_mul(((raw_target_sc_fp) as i64), (*(r#in)).dsc_overhead_fp)) as u64);
    }
    denominator_fp = ((drm_fixp_from_fraction((((((((256 as i32)) as u64)).wrapping_mul(lanes))) as i64), (((1 as i32)) as i64))) as u64);
    temp_fp = ((drm_fixp_mul(((raw_target_sc_fp) as i64), ((denominator_fp) as i64))) as u64);
    numerator_fp = ((drm_fixp_from_fraction(((fixp2int_round(((temp_fp) as i64))) as i64), (((1 as i32)) as i64))) as u64);
    target_sc_fp = ((drm_fixp_div(((numerator_fp) as i64), ((denominator_fp) as i64))) as u64);
    ts_int = ((drm_fixp2int(((target_sc_fp) as i64))) as u64);
    temp = ((drm_fixp2int_ceil(((target_sc_fp) as i64))) as u64);
    if ((temp) != (ts_int)) {
        ts_int = temp;
    }
    temp_fp = ((drm_fixp_from_fraction(((lanes) as i64), (((1 as i32)) as i64))) as u64);
    target_strm_sym_fp = ((drm_fixp_mul(((target_sc_fp) as i64), ((temp_fp) as i64))) as u64);
    x_int = ((drm_fixp2int(((target_strm_sym_fp) as i64))) as u32);
    temp_fp = ((drm_fixp_from_fraction(((x_int) as i64), (((1 as i32)) as i64))) as u64);
    temp_fp = ((fixp_subtract(((target_strm_sym_fp) as i64), ((temp_fp) as i64))) as u64);
    y_frac_enum_fp = ((drm_fixp_from_fraction((((256 as i32)) as i64), (((1 as i32)) as i64))) as u64);
    y_frac_enum_fp = ((drm_fixp_mul(((temp_fp) as i64), ((y_frac_enum_fp) as i64))) as u64);
    y_frac_enum = ((drm_fixp2int(((y_frac_enum_fp) as i64))) as u32);
    (*(out)).min_sc_fp = min_slot_cnt_fp;
    (*(out)).max_sc_fp = max_slot_cnt_fp;
    (*(out)).target_sc_fp = target_sc_fp;
    (*(out)).ts_int = ts_int;
    (*(out)).x_int = x_int;
    (*(out)).y_frac_enum = y_frac_enum;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]RG: 0x%llx 0x%llx 0x%llx %lld %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, min_slot_cnt_fp, max_slot_cnt_fp, target_sc_fp, ts_int, x_int, y_frac_enum);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]RG: 0x%llx 0x%llx 0x%llx %lld %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, min_slot_cnt_fp, max_slot_cnt_fp, target_sc_fp, ts_int, x_int, y_frac_enum) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]RG: 0x%llx 0x%llx 0x%llx %lld %d %d\n\0".as_ptr()) as *const u8), ((b"dp_tu_mst_rg_calc\0".as_ptr()) as *const u8), (*(get_current())).pid, min_slot_cnt_fp, max_slot_cnt_fp, target_sc_fp, ts_int, x_int, y_frac_enum) };
            }
        }
    }
}

