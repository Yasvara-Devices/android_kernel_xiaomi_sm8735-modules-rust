// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_top_common
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_top_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 10
unsafe extern "C" fn cam_vfe_top_clk_bw_state_to_string(mut state: u32) -> *const u8 {
    match ((state) as i128) {
        1 => '__kf_sw_1: {
            return ((b"UNCHANGED\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"INCREASE\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"DECREASE\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid State\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 23
unsafe extern "C" fn cam_vfe_top_set_axi_bw_vote(mut top_common: *mut cam_vfe_top_priv_common, mut final_bw_vote: *mut cam_axi_vote, mut total_bw_new_vote: u64, mut start_stop: bool, mut request_id: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    soc_info = (*(top_common)).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_set_axi_bw_vote\0".as_ptr()) as *const u8), (37 as i32), ((b"VFE:%d Sending final BW to cpas bw_state:%s bw_vote:%llu req_id:%ld\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), total_bw_new_vote, (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
    rc = cam_cpas_update_axi_vote((*(soc_private)).cpas_handle, final_bw_vote);
    if (!((rc) != 0)) {
        memcpy((((((&raw mut (*(top_common)).applied_axi_vote)) as *mut cam_axi_vote)) as *mut core::ffi::c_void), ((final_bw_vote) as *const core::ffi::c_void), (608u64));
        (*(top_common)).total_bw_applied = total_bw_new_vote;
    } else {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_set_axi_bw_vote\0".as_ptr()) as *const u8), (49 as i32), ((b"VFE:%d BW request failed, req_id: %ld, final num_paths: %d, rc=%d\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }), (*(final_bw_vote)).num_paths, rc);
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(final_bw_vote)).num_paths))) { break '__kf_loop_1; }
                { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_vfe_top_set_axi_bw_vote\0".as_ptr()) as *const u8), (62 as i32), ((b"ife[%d] : Applied BW Vote : [%s][%s][%s] [%llu %llu %llu]\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, cam_cpas_axi_util_path_type_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type), cam_cpas_axi_util_drv_vote_lvl_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).vote_level), ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths))) { break '__kf_loop_3; }
                        { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_vfe_top_set_axi_bw_vote\0".as_ptr()) as *const u8), (78 as i32), ((b"ife[%d] : History[%d] BW Vote : [%s][%s] [%s] [%llu %llu %llu]\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, i, cam_cpas_axi_util_path_type_to_string(((*((((&raw mut ((*((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut ((*((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).transac_type), cam_cpas_axi_util_drv_vote_lvl_to_string(((*((((&raw mut ((*((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).vote_level), ((*((((&raw mut ((*((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).camnoc_bw, ((*((((&raw mut ((*((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).mnoc_ab_bw, ((*((((&raw mut ((*((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).mnoc_ib_bw);
 };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 87
unsafe extern "C" fn cam_vfe_top_set_hw_clk_rate(mut top_common: *mut cam_vfe_top_priv_common, mut final_clk_rate: u64, mut start_stop: bool, mut request_id: u64, mut is_drv_config_en: bool) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut rc: i32 = 0 as i32;
    let mut clk_lvl: i32 = 0 as i32;
    let mut cesta_clk_rate_high: u64 = 0 as u64;
    let mut cesta_clk_rate_low: u64 = 0 as u64;
    let mut cesta_client_idx: i32 = 0 as i32;
    let mut lowest_clk_lvl: u32 = 0 as u32;
    '__lbl_end: {
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
        rc = (0 as i32);
        clk_lvl = ((1 as i32)).wrapping_neg();
        cesta_clk_rate_high = (0 as u64);
        cesta_clk_rate_low = (0 as u64);
        cesta_client_idx = ((1 as i32)).wrapping_neg();
        soc_info = (*(top_common)).soc_info;
        soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
        lowest_clk_lvl = (*(soc_info)).lowest_clk_level;
        cesta_clk_rate_high = final_clk_rate;
        cesta_clk_rate_low = final_clk_rate;
        if (*(soc_info)).is_clk_drv_en {
            cesta_client_idx = (((*(top_common)).hw_idx) as i32);
            if is_drv_config_en {
                cesta_clk_rate_low = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((lowest_clk_lvl) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize))) as u64);
            } else {
                cesta_clk_rate_low = final_clk_rate;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_set_hw_clk_rate\0".as_ptr()) as *const u8), (118 as i32), ((b"Applying VFE:%d Clock name=%s idx=%d cesta_client_idx:%d req clk[high low]=[%lu %lu] req_id=%ld\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), (*(soc_info)).src_clk_idx, cesta_client_idx, cesta_clk_rate_high, cesta_clk_rate_low, (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
        rc = cam_soc_util_set_src_clk_rate(soc_info, cesta_client_idx, cesta_clk_rate_high, cesta_clk_rate_low);
        if (!((rc) != 0)) {
            (*(top_common)).applied_clk_rate = cesta_clk_rate_high;
            rc = cam_soc_util_get_clk_level(soc_info, ((cesta_clk_rate_low) as i64), (*(soc_info)).src_clk_idx, (((&raw mut (clk_lvl))) as *mut i32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_top_set_hw_clk_rate\0".as_ptr()) as *const u8), (130 as i32), ((b"Failed to get clk level for %s with clk_rate %lu src_idx %d rc %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, cesta_clk_rate_high, (*(soc_info)).src_clk_idx, rc);
 };
                rc = (0 as i32);
                break '__lbl_end;
            }
            (ahb_vote).r#type = (0 as u32);
            ((ahb_vote).vote).level = ((clk_lvl) as u32);
            cam_cpas_update_ahb_vote((*(soc_private)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote));
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_set_hw_clk_rate\0".as_ptr()) as *const u8), (142 as i32), ((b"VFE:%d cesta_client_idx:%d Failed to set the req clk rate[high low]: [%llu %llu] rc:%d\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, cesta_client_idx, cesta_clk_rate_high, cesta_clk_rate_low, rc);
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 149
#[inline(always)]
unsafe extern "C" fn cam_vfe_top_delay_clk_reduction(mut top_common: *mut cam_vfe_top_priv_common, mut max_clk: *mut u64) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(top_common)).last_clk_vote)) as *mut u64)).wrapping_offset((i) as isize))) > ((*(max_clk)))) {
                (*(max_clk)) = (*((((&raw mut (*(top_common)).last_clk_vote)) as *mut u64)).wrapping_offset((i) as isize));
            }
        }
    }
}

// source line 161
unsafe extern "C" fn cam_vfe_top_calc_hw_clk_rate(mut top_common: *mut cam_vfe_top_priv_common, mut start_stop: bool, mut final_clk_rate: *mut u64, mut request_id: u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut max_req_clk_rate: u64 = (0 as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(top_common)).num_mux))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(top_common)).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize))) > (max_req_clk_rate)) {
                max_req_clk_rate = (*((((&raw mut (*(top_common)).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize));
            }
        }
    }
    if (((((start_stop) as i32)) != 0) && ((!((*(top_common)).skip_data_rst_on_stop)))) {
        (*(final_clk_rate)) = max_req_clk_rate;
        memset((((((&raw mut (*(top_common)).last_clk_vote)) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (48 as u64));
        (*(top_common)).last_clk_counter = (0 as u32);
        (*((((&raw mut (*(top_common)).last_clk_vote)) as *mut u64)).wrapping_offset(((*(top_common)).last_clk_counter) as isize)) = max_req_clk_rate;
        (*(top_common)).last_clk_counter = { let __a: u32 = (((*(top_common)).last_clk_counter).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    } else {
        (*((((&raw mut (*(top_common)).last_clk_vote)) as *mut u64)).wrapping_offset(((*(top_common)).last_clk_counter) as isize)) = max_req_clk_rate;
        (*(top_common)).last_clk_counter = { let __a: u32 = (((*(top_common)).last_clk_counter).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        cam_vfe_top_delay_clk_reduction(top_common, final_clk_rate);
        if (!(((*(final_clk_rate))) != 0)) {
            { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_calc_hw_clk_rate\0".as_ptr()) as *const u8), (192 as i32), ((b"Final clock rate is zero\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((*(final_clk_rate))) == ((*(top_common)).applied_clk_rate)) {
        (*(top_common)).clk_state = (((1 as i32)) as u32);
    } else {
        if (((*(final_clk_rate))) > ((*(top_common)).applied_clk_rate)) {
            (*(top_common)).clk_state = (((2 as i32)) as u32);
        } else {
            (*(top_common)).clk_state = (((3 as i32)) as u32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_calc_hw_clk_rate\0".as_ptr()) as *const u8), (206 as i32), ((b"VFE:%d Clock state:%s applied_clk_rate:%llu req_id:%ld\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state), (*(top_common)).applied_clk_rate, (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
    return rc;
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_clock_update(mut top_common: *mut cam_vfe_top_priv_common, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut clk_update: *mut cam_vfe_clock_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_clock_update_args);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut i: i32 = 0 as i32;
    clk_update = ((cmd_args) as *mut cam_vfe_clock_update_args);
    res = (*(clk_update)).node_res;
    if (((!(!(res).is_null()))) || ((!(!((*((*(res)).hw_intf)).hw_priv).is_null())))) {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_clock_update\0".as_ptr()) as *const u8), (223 as i32), ((b"Invalid input res %pK\0".as_ptr()) as *const u8), res);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(res)).res_type) != ((((4 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((10 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_clock_update\0".as_ptr()) as *const u8), (231 as i32), ((b"VFE:%d Invalid res_type:%d res id%d\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(top_common)).num_mux))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(top_common)).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(res)).res_id)) {
                (*((((&raw mut (*(top_common)).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize)) = (*(clk_update)).clk_rate;
                break '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 245
unsafe extern "C" fn cam_vfe_top_delay_bw_reduction(mut top_common: *mut cam_vfe_top_priv_common, mut to_be_applied_bw: *mut u64) -> *mut cam_axi_vote {
    let mut i: u32 = 0 as u32;
    let mut vote_idx: i32 = ((1 as i32)).wrapping_neg();
    let mut max_bw: u64 = (0 as u64);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(top_common)).last_total_bw_vote)) as *mut u64)).wrapping_offset((i) as isize))) >= (max_bw)) {
                vote_idx = ((i) as i32);
                max_bw = (*((((&raw mut (*(top_common)).last_total_bw_vote)) as *mut u64)).wrapping_offset((i) as isize));
            }
        }
    }
    (*(to_be_applied_bw)) = max_bw;
    return (((((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((vote_idx) as isize))) as *mut cam_axi_vote);
}

// source line 265
unsafe extern "C" fn cam_vfe_top_calc_axi_bw_vote(mut top_common: *mut cam_vfe_top_priv_common, mut start_stop: bool, mut to_be_applied_axi_vote: *mut *mut cam_axi_vote, mut total_bw_new_vote: *mut u64, mut request_id: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut num_paths: u32 = 0 as u32;
    let mut bw_unchanged: bool = false;
    let mut final_bw_vote: *mut cam_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
    '__lbl_end: {
        rc = (0 as i32);
        num_paths = (0 as u32);
        bw_unchanged = ((1 as i32)) != 0;
        final_bw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
        if (((*(top_common)).num_mux) > ((((7 as i32)) as u32))) {
            { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (279 as i32), ((b"Number of Mux exceeds max, # Mux: %d > Limit: %d\0".as_ptr()) as *const u8), (*(top_common)).num_mux, (7 as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        memset((((((&raw mut (*(top_common)).agg_incoming_vote)) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (0 as i32), (608u64));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(top_common)).num_mux))) { break '__kf_loop_1; }
                if (((*((((&raw mut (*(top_common)).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize))) == ((((1 as i32)) as u32))) {
                    if ((((num_paths).wrapping_add(((*((((&raw mut (*(top_common)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths))) > ((((15 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (294 as i32), ((b"Required paths(%d) more than max(%d)\0".as_ptr()) as *const u8), ((num_paths).wrapping_add(((*((((&raw mut (*(top_common)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths)), (15 as i32));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    memcpy((((((((((&raw mut ((*(top_common)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((num_paths) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((((&raw mut (*(top_common)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *const core::ffi::c_void), ((((((*((((&raw mut (*(top_common)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths) as u64)).wrapping_mul((40u64))));
                    { let __old = num_paths; let __nv = __old.wrapping_add(((*((((&raw mut (*(top_common)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths); num_paths = __nv; __nv };
                }
            }
        }
        ((*(top_common)).agg_incoming_vote).num_paths = num_paths;
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((*(top_common)).agg_incoming_vote).num_paths))) { break '__kf_loop_2; }
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (323 as i32), ((b"ife[%d] : New BW Vote : counter[%d] [%s][%s][%s] [%llu %llu %llu]\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, (*(top_common)).last_bw_counter, cam_cpas_axi_util_path_type_to_string(((*((((&raw mut ((*(top_common)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut ((*(top_common)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type), cam_cpas_axi_util_drv_vote_lvl_to_string(((*((((&raw mut ((*(top_common)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).vote_level), ((*((((&raw mut ((*(top_common)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut ((*(top_common)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut ((*(top_common)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
}
 };
                { let __lp = (total_bw_new_vote) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(top_common)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw); *__lp = __nv; __nv };
            }
        }
        memcpy((((((((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset(((*(top_common)).last_bw_counter) as isize))) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (((((&raw mut (*(top_common)).agg_incoming_vote)) as *mut cam_axi_vote)) as *const core::ffi::c_void), (608u64));
        (*((((&raw mut (*(top_common)).last_total_bw_vote)) as *mut u64)).wrapping_offset(((*(top_common)).last_bw_counter) as isize)) = (*(total_bw_new_vote));
        (*(top_common)).last_bw_counter = { let __a: u32 = (((*(top_common)).last_bw_counter).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        if (((*(total_bw_new_vote))) != ((*(top_common)).total_bw_applied)) {
            bw_unchanged = ((0 as i32)) != 0;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (340 as i32), ((b"ife[%d] : applied_total=%lld, new_total=%lld unchanged=%d, start_stop=%d req_id=%ld\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, (*(top_common)).total_bw_applied, (*(total_bw_new_vote)), ((bw_unchanged) as i32), ((start_stop) as i32), (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
        if bw_unchanged {
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (343 as i32), ((b"BW config unchanged\0".as_ptr()) as *const u8));
 };
}
 };
            (*(to_be_applied_axi_vote)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
            (*(top_common)).bw_state = (((1 as i32)) as u32);
            break '__lbl_end;
        }
        if start_stop {
            final_bw_vote = (((&raw mut (*(top_common)).agg_incoming_vote)) as *mut cam_axi_vote);
            memset((((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (0 as i32), (3648 as u64));
            memset((((((&raw mut (*(top_common)).last_total_bw_vote)) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (48 as u64));
            (*(top_common)).last_bw_counter = (0 as u32);
            (*((((&raw mut (*(top_common)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset(((*(top_common)).last_bw_counter) as isize)) = (*(top_common)).agg_incoming_vote;
            (*((((&raw mut (*(top_common)).last_total_bw_vote)) as *mut u64)).wrapping_offset(((*(top_common)).last_bw_counter) as isize)) = (*(total_bw_new_vote));
            (*(top_common)).last_bw_counter = { let __a: u32 = (((*(top_common)).last_bw_counter).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        } else {
            final_bw_vote = cam_vfe_top_delay_bw_reduction(top_common, total_bw_new_vote);
            if (((*(total_bw_new_vote))) == ((0 as u64))) {
                { cam_print_log((3 as i32), (25 as i32), (2 as i32), ((b"cam_vfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (370 as i32), ((b"to_be_applied_axi_vote is 0, req_id:%llu\0".as_ptr()) as *const u8), request_id);
 };
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(final_bw_vote)).num_paths))) { break '__kf_loop_3; }
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (385 as i32), ((b"ife[%d] : Apply BW Vote : [%s][%s][%s] [%llu %llu %llu]\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, cam_cpas_axi_util_path_type_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type), cam_cpas_axi_util_drv_vote_lvl_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).vote_level), ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
}
 };
            }
        }
        if (((*(total_bw_new_vote))) == ((*(top_common)).total_bw_applied)) {
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (389 as i32), ((b"VFE:%d Final BW Unchanged after delay\0".as_ptr()) as *const u8), (*(top_common)).hw_idx);
 };
}
 };
            (*(top_common)).bw_state = (((1 as i32)) as u32);
            (*(to_be_applied_axi_vote)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
            break '__lbl_end;
        } else {
            if (((*(total_bw_new_vote))) > ((*(top_common)).total_bw_applied)) {
                (*(top_common)).bw_state = (((2 as i32)) as u32);
            } else {
                (*(top_common)).bw_state = (((3 as i32)) as u32);
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (404 as i32), ((b"ife[%d] : Delayed update: applied_total=%lld new_total=%lld start_stop=%d bw_state=%s req_id=%ld\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, (*(top_common)).total_bw_applied, (*(total_bw_new_vote)), ((start_stop) as i32), cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
        (*(to_be_applied_axi_vote)) = final_bw_vote;
    } // label: end
    return rc;
    0 as i32
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_bw_update_v2(mut soc_private: *mut cam_vfe_soc_private, mut top_common: *mut cam_vfe_top_priv_common, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bw_update: *mut cam_vfe_bw_update_args_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bw_update_args_v2);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    bw_update = ((cmd_args) as *mut cam_vfe_bw_update_args_v2);
    res = (*(bw_update)).node_res;
    if (((((!(!(res).is_null()))) || ((!(!((*(res)).hw_intf).is_null()))))) || ((!(!((*((*(res)).hw_intf)).hw_priv).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(res)).res_type) != ((((4 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((10 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_bw_update_v2\0".as_ptr()) as *const u8), (431 as i32), ((b"VFE:%d Invalid res_type:%d res id%d\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(top_common)).num_mux))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(top_common)).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(res)).res_id)) {
                memcpy((((((((((&raw mut (*(top_common)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (((((&raw mut (*(bw_update)).isp_vote)) as *mut cam_axi_vote)) as *const core::ffi::c_void), (608u64));
                (*((((&raw mut (*(top_common)).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize)) = (((1 as i32)) as u32);
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_bw_update(mut soc_private: *mut cam_vfe_soc_private, mut top_common: *mut cam_vfe_top_priv_common, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bw_update: *mut cam_vfe_bw_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bw_update_args);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut mux_axi_vote: *mut cam_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
    bw_update = ((cmd_args) as *mut cam_vfe_bw_update_args);
    res = (*(bw_update)).node_res;
    if (((((!(!(res).is_null()))) || ((!(!((*(res)).hw_intf).is_null()))))) || ((!(!((*((*(res)).hw_intf)).hw_priv).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_bw_update\0".as_ptr()) as *const u8), (468 as i32), ((b"res_id=%d, BW=[%lld %lld]\0".as_ptr()) as *const u8), (*(res)).res_id, (*(bw_update)).camnoc_bw_bytes, (*(bw_update)).external_bw_bytes);
 };
}
 };
    if (((((*(res)).res_type) != ((((4 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((10 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_bw_update\0".as_ptr()) as *const u8), (474 as i32), ((b"VFE:%d Invalid res_type:%d res id%d\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(top_common)).num_mux))) { break '__kf_loop_1; }
            mux_axi_vote = (((((((&raw mut (*(top_common)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))) as *mut cam_axi_vote);
            if ((((*((((&raw mut (*(top_common)).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(res)).res_id)) {
                (*(mux_axi_vote)).num_paths = (((1 as i32)) as u32);
                if (((((*(res)).res_id) >= ((((3 as i32)) as u32)))) && ((((*(res)).res_id) <= ((((6 as i32)) as u32))))) {
                    ((*((((&raw mut (*(mux_axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((((4 as i32)) as u32)).wrapping_add((((*(res)).res_id).wrapping_sub((((3 as i32)) as u32)))));
                } else {
                    ((*((((&raw mut (*(mux_axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((1 as i32)) as u32);
                }
                ((*((((&raw mut (*(mux_axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
                ((*((((&raw mut (*(mux_axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (*(bw_update)).camnoc_bw_bytes;
                ((*((((&raw mut (*(mux_axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (*(bw_update)).external_bw_bytes;
                ((*((((&raw mut (*(mux_axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (*(bw_update)).external_bw_bytes;
                (*((((&raw mut (*(top_common)).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize)) = (((1 as i32)) as u32);
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_bw_control(mut soc_private: *mut cam_vfe_soc_private, mut top_common: *mut cam_vfe_top_priv_common, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bw_ctrl: *mut cam_isp_bw_control_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_bw_control_args);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    bw_ctrl = ((cmd_args) as *mut cam_isp_bw_control_args);
    res = (*(bw_ctrl)).node_res;
    if (((!(!(res).is_null()))) || ((!(!((*((*(res)).hw_intf)).hw_priv).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
    if (((((*(res)).res_type) != ((((4 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((10 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_bw_control\0".as_ptr()) as *const u8), (537 as i32), ((b"VFE:%d Invalid res_type:%d res id%d\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(top_common)).num_mux))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(top_common)).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(res)).res_id)) {
                (*((((&raw mut (*(top_common)).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize)) = (*(bw_ctrl)).action;
                break '__kf_loop_1;
            }
        }
    }
    if (((*(hw_info)).hw_state) != ((((1 as i32)) as u32))) {
        return rc;
    }
    return cam_vfe_top_apply_bw_start_stop(top_common);
}

// source line 554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_apply_clk_bw_update(mut top_common: *mut cam_vfe_top_priv_common, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut to_be_applied_axi_vote: *mut cam_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
    let mut clk_bw_args: *mut cam_isp_apply_clk_bw_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_apply_clk_bw_args);
    let mut final_clk_rate: u64 = 0 as u64;
    let mut total_bw_new_vote: u64 = 0 as u64;
    let mut request_id: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut drv_config_changed: bool = false;
    '__lbl_end: {
        hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
        hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        to_be_applied_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
        clk_bw_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_apply_clk_bw_args);
        final_clk_rate = (0 as u64);
        total_bw_new_vote = (0 as u64);
        rc = (0 as i32);
        drv_config_changed = ((0 as i32)) != 0;
        if ((((arg_size) as u64)) != ((24u64))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (568 as i32), ((b"Invalid arg size: %u\0".as_ptr()) as *const u8), arg_size);
 };
            return ((22 as i32)).wrapping_neg();
        }
        clk_bw_args = ((cmd_args) as *mut cam_isp_apply_clk_bw_args);
        request_id = (*(clk_bw_args)).request_id;
        hw_intf = (*(clk_bw_args)).hw_intf;
        if (!(!(hw_intf).is_null())) {
            { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (576 as i32), ((b"Invalid hw_intf\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = (((*(hw_intf)).hw_priv) as *mut cam_hw_info);
        if (((*(hw_info)).hw_state) != ((((1 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (584 as i32), ((b"VFE:%d Not ready to set clocks yet :%d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, (*(hw_info)).hw_state);
 };
}
 };
            break '__lbl_end;
        }
        if (*(clk_bw_args)).skip_clk_data_rst {
            (*(top_common)).skip_data_rst_on_stop = ((1 as i32)) != 0;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (590 as i32), ((b"VFE:%u requested to avoid clk data rst\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
}
 };
            return (0 as i32);
        }
        rc = cam_vfe_top_calc_hw_clk_rate(top_common, ((0 as i32)) != 0, (((&raw mut (final_clk_rate))) as *mut u64), request_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (598 as i32), ((b"VFE:%d Failed in calculating clock rate rc=%d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, rc);
 };
            break '__lbl_end;
        }
        rc = cam_vfe_top_calc_axi_bw_vote(top_common, ((0 as i32)) != 0, (((&raw mut (to_be_applied_axi_vote))) as *mut *mut cam_axi_vote), (((&raw mut (total_bw_new_vote))) as *mut u64), request_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (606 as i32), ((b"VFE:%d Failed in calculating bw vote rc=%d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, rc);
 };
            break '__lbl_end;
        }
        if (((!(!(to_be_applied_axi_vote).is_null()))) && ((((*(top_common)).bw_state) != ((((1 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (612 as i32), ((b"VFE:%d Invalid BW vote for state:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((*(top_common)).prev_drv_config_en) as i32)) != ((((*(clk_bw_args)).is_drv_config_en) as i32))) {
            drv_config_changed = ((1 as i32)) != 0;
            (*(top_common)).prev_drv_config_en = (*(clk_bw_args)).is_drv_config_en;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (627 as i32), ((b"VFE:%d APPLY CLK/BW req_id:%ld clk:%s bw:%s drv_conf_en:%s drv_conf_changed:%d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, request_id, cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state), cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), ((drv_config_changed) as i32));
 };
}
 };
        if (((((*(top_common)).clk_state) == ((((1 as i32)) as u32)))) && ((((*(top_common)).bw_state) == ((((1 as i32)) as u32))))) {
            if (!(drv_config_changed)) {
                break '__lbl_end;
            }
            rc = cam_vfe_top_set_hw_clk_rate(top_common, final_clk_rate, ((0 as i32)) != 0, request_id, (*(clk_bw_args)).is_drv_config_en);
        } else {
            if (((*(top_common)).clk_state) == ((((1 as i32)) as u32))) {
                rc = cam_vfe_top_set_axi_bw_vote(top_common, to_be_applied_axi_vote, total_bw_new_vote, ((0 as i32)) != 0, request_id);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (646 as i32), ((b"VFE:%d Failed in voting final bw:%llu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, total_bw_new_vote, cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state), cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                    break '__lbl_end;
                }
            } else {
                if (((*(top_common)).bw_state) == ((((1 as i32)) as u32))) {
                    rc = cam_vfe_top_set_hw_clk_rate(top_common, final_clk_rate, ((0 as i32)) != 0, request_id, (*(clk_bw_args)).is_drv_config_en);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (658 as i32), ((b"VFE:%d Failed in voting final clk:%lu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, final_clk_rate, cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state), cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                        break '__lbl_end;
                    }
                } else {
                    if (((*(top_common)).clk_state) == ((((2 as i32)) as u32))) {
                        rc = cam_vfe_top_set_axi_bw_vote(top_common, to_be_applied_axi_vote, total_bw_new_vote, ((0 as i32)) != 0, request_id);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (671 as i32), ((b"VFE:%d Failed in voting final bw:%llu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, total_bw_new_vote, cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state), cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                            break '__lbl_end;
                        }
                        rc = cam_vfe_top_set_hw_clk_rate(top_common, final_clk_rate, ((0 as i32)) != 0, (0 as u64), (*(clk_bw_args)).is_drv_config_en);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (683 as i32), ((b"VFE:%d Failed in voting final clk:%lu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, final_clk_rate, cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state), cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                            break '__lbl_end;
                        }
                    } else {
                        if (((*(top_common)).clk_state) == ((((3 as i32)) as u32))) {
                            rc = cam_vfe_top_set_hw_clk_rate(top_common, final_clk_rate, ((0 as i32)) != 0, request_id, (*(clk_bw_args)).is_drv_config_en);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (696 as i32), ((b"VFE:%d Failed in voting final clk:%lu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, final_clk_rate, cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state), cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                                break '__lbl_end;
                            }
                            rc = cam_vfe_top_set_axi_bw_vote(top_common, to_be_applied_axi_vote, total_bw_new_vote, ((0 as i32)) != 0, request_id);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (708 as i32), ((b"VFE:%d Failed in voting final bw:%llu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, total_bw_new_vote, cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state), cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                                break '__lbl_end;
                            }
                        } else {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (716 as i32), ((b"Invalid state to apply CLK/BW clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state), cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                    }
                }
            }
        }
        if (((((*(top_common)).clk_state) != ((((1 as i32)) as u32)))) || ((((drv_config_changed) as i32)) != 0)) {
            (*(clk_bw_args)).clock_updated = ((1 as i32)) != 0;
        }
    } // label: end
    (*(top_common)).clk_state = (0 as u32);
    (*(top_common)).bw_state = (0 as u32);
    return rc;
    0 as i32
}

// source line 730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_apply_clock_start_stop(mut top_common: *mut cam_vfe_top_priv_common) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut final_clk_rate: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        final_clk_rate = (0 as u64);
        rc = cam_vfe_top_calc_hw_clk_rate(top_common, ((1 as i32)) != 0, (((&raw mut (final_clk_rate))) as *mut u64), (0 as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clock_start_stop\0".as_ptr()) as *const u8), (739 as i32), ((b"VFE:%d Failed in calculating clock rate rc=%d\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, rc);
 };
            break '__lbl_end;
        }
        if (((*(top_common)).clk_state) == ((((1 as i32)) as u32))) {
            break '__lbl_end;
        }
        rc = cam_vfe_top_set_hw_clk_rate(top_common, final_clk_rate, ((1 as i32)) != 0, (0 as u64), ((0 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_clock_start_stop\0".as_ptr()) as *const u8), (750 as i32), ((b"VFE:%d Failed in voting final clk:%lu clk_state:%s\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, final_clk_rate, cam_vfe_top_clk_bw_state_to_string((*(top_common)).clk_state));
 };
            break '__lbl_end;
        }
    } // label: end
    (*(top_common)).clk_state = (0 as u32);
    (*(top_common)).skip_data_rst_on_stop = ((0 as i32)) != 0;
    (*(top_common)).prev_drv_config_en = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_apply_bw_start_stop(mut top_common: *mut cam_vfe_top_priv_common) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut total_bw_new_vote: u64 = 0 as u64;
    let mut to_be_applied_axi_vote: *mut cam_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
    '__lbl_end: {
        rc = (0 as i32);
        total_bw_new_vote = (0 as u64);
        to_be_applied_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
        rc = cam_vfe_top_calc_axi_bw_vote(top_common, ((1 as i32)) != 0, (((&raw mut (to_be_applied_axi_vote))) as *mut *mut cam_axi_vote), (((&raw mut (total_bw_new_vote))) as *mut u64), (0 as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_bw_start_stop\0".as_ptr()) as *const u8), (771 as i32), ((b"VFE:%d Failed in calculating bw vote rc=%d\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, rc);
 };
            break '__lbl_end;
        }
        if (((*(top_common)).bw_state) == ((((1 as i32)) as u32))) {
            break '__lbl_end;
        }
        rc = cam_vfe_top_set_axi_bw_vote(top_common, to_be_applied_axi_vote, total_bw_new_vote, ((1 as i32)) != 0, (0 as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_bw_start_stop\0".as_ptr()) as *const u8), (783 as i32), ((b"VFE:%d Failed in voting final bw:%llu bw_state:%s\0".as_ptr()) as *const u8), (*(top_common)).hw_idx, total_bw_new_vote, cam_vfe_top_clk_bw_state_to_string((*(top_common)).bw_state));
 };
            break '__lbl_end;
        }
    } // label: end
    (*(top_common)).bw_state = (0 as u32);
    return rc;
    0 as i32
}

