// ===========================================================================
// LAYER 1: Module Core Logic — cam_sfe_top
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/sfe_hw/sfe_top/cam_sfe_top.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 96
unsafe extern "C" fn cam_sfe_top_clk_bw_state_to_string(mut state: u32) -> *const u8 {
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

// source line 110
unsafe extern "C" fn cam_sfe_top_set_axi_bw_vote(mut top_priv: *mut cam_sfe_top_priv, mut final_bw_vote: *mut cam_axi_vote, mut total_bw_new_vote: u64, mut start_stop: bool, mut request_id: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_sfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    soc_info = ((*(top_priv)).common_data).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_sfe_soc_private);
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_set_axi_bw_vote\0".as_ptr()) as *const u8), (126 as i32), ((b"SFE:%d Sending final BW to cpas bw_state:%s bw_vote:%llu req_id:%ld\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), total_bw_new_vote, (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
    rc = cam_cpas_update_axi_vote((*(soc_private)).cpas_handle, final_bw_vote);
    if (!((rc) != 0)) {
        memcpy((((((&raw mut (*(top_priv)).applied_axi_vote)) as *mut cam_axi_vote)) as *mut core::ffi::c_void), ((final_bw_vote) as *const core::ffi::c_void), (608u64));
        (*(top_priv)).total_bw_applied = total_bw_new_vote;
    } else {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_sfe_top_set_axi_bw_vote\0".as_ptr()) as *const u8), (135 as i32), ((b"BW request failed, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(final_bw_vote)).num_paths))) { break '__kf_loop_1; }
                { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_sfe_top_set_axi_bw_vote\0".as_ptr()) as *const u8), (148 as i32), ((b"sfe[%d] : Applied BW Vote : [%s][%s][%s] [%llu %llu %llu]\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, cam_cpas_axi_util_path_type_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type), cam_cpas_axi_util_drv_vote_lvl_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).vote_level), ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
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
                        if !(((((j) as u32)) < (((*((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths))) { break '__kf_loop_3; }
                        { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_sfe_top_set_axi_bw_vote\0".as_ptr()) as *const u8), (164 as i32), ((b"sfe[%d] : History[%d] BW Vote : [%s][%s] [%s] [%llu %llu %llu]\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, i, cam_cpas_axi_util_path_type_to_string(((*((((&raw mut ((*((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut ((*((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).transac_type), cam_cpas_axi_util_drv_vote_lvl_to_string(((*((((&raw mut ((*((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).vote_level), ((*((((&raw mut ((*((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).camnoc_bw, ((*((((&raw mut ((*((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).mnoc_ab_bw, ((*((((&raw mut ((*((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).mnoc_ib_bw);
 };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 174
unsafe extern "C" fn cam_sfe_top_set_hw_clk_rate(mut top_priv: *mut cam_sfe_top_priv, mut final_clk_rate: u64, mut start_stop: bool, mut request_id: u64, mut is_drv_config_en: bool) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_sfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut rc: i32 = 0 as i32;
    let mut clk_lvl: i32 = 0 as i32;
    let mut cesta_clk_rate_high: u64 = 0 as u64;
    let mut cesta_clk_rate_low: u64 = 0 as u64;
    let mut cesta_client_idx: i32 = 0 as i32;
    let mut lowest_clk_lvl: u32 = 0 as u32;
    '__lbl_end: {
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
        rc = (0 as i32);
        clk_lvl = ((1 as i32)).wrapping_neg();
        cesta_client_idx = ((1 as i32)).wrapping_neg();
        soc_info = ((*(top_priv)).common_data).soc_info;
        soc_private = (((*(soc_info)).soc_private) as *mut cam_sfe_soc_private);
        lowest_clk_lvl = (*(soc_info)).lowest_clk_level;
        cesta_clk_rate_high = final_clk_rate;
        cesta_clk_rate_low = final_clk_rate;
        if (*(soc_info)).is_clk_drv_en {
            cesta_client_idx = (((*(((*(top_priv)).common_data).hw_intf)).hw_idx) as i32);
            if is_drv_config_en {
                cesta_clk_rate_low = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((lowest_clk_lvl) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize))) as u64);
            } else {
                cesta_clk_rate_low = final_clk_rate;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_set_hw_clk_rate\0".as_ptr()) as *const u8), (205 as i32), ((b"Applying SFE:%d Clock name=%s idx=%d cesta_client_idx:%d req clk[high low]=[%lu %lu] req_id=%ld\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), (*(soc_info)).src_clk_idx, cesta_client_idx, cesta_clk_rate_high, cesta_clk_rate_low, (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
        rc = cam_soc_util_set_src_clk_rate(soc_info, cesta_client_idx, cesta_clk_rate_high, cesta_clk_rate_low);
        if (!((rc) != 0)) {
            (*(top_priv)).applied_clk_rate = cesta_clk_rate_high;
            rc = cam_soc_util_get_clk_level(soc_info, ((cesta_clk_rate_low) as i64), (*(soc_info)).src_clk_idx, (((&raw mut (clk_lvl))) as *mut i32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_sfe_top_set_hw_clk_rate\0".as_ptr()) as *const u8), (217 as i32), ((b"Failed to get clk level for %s with clk_rate %lu src_idx %d rc %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, cesta_clk_rate_high, (*(soc_info)).src_clk_idx, rc);
 };
                rc = (0 as i32);
                break '__lbl_end;
            }
            (ahb_vote).r#type = (0 as u32);
            ((ahb_vote).vote).level = ((clk_lvl) as u32);
            cam_cpas_update_ahb_vote((*(soc_private)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote));
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_set_hw_clk_rate\0".as_ptr()) as *const u8), (229 as i32), ((b"SFE:%d cesta_client_idx:%d Failed to set the req clk rate[high low]: [%llu %llu] rc:%d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, cesta_client_idx, cesta_clk_rate_high, cesta_clk_rate_low, rc);
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 236
unsafe extern "C" fn cam_sfe_top_check_module_status(mut num_reg: u32, mut reg_val: *mut u32, mut status_list: *mut [[cam_sfe_top_debug_info; 8]; 20]) {
    let mut found: bool = ((0 as i32)) != 0;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut val: u32 = (0 as u32);
    let mut len: u64 = (0 as u64);
    let mut log_buf: [u8; 1024] = core::mem::zeroed::<[u8; 1024]>();
    if (!(!(status_list).is_null())) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_reg))) { break '__kf_loop_1; }
            if (((((*(reg_val).wrapping_offset((i) as isize))) == ((0 as u32)))) || ((((*(reg_val).wrapping_offset((i) as isize))) == ((((1431655765 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((8 as i32)) as u32)))) { break '__kf_loop_2; }
                    val = (((*(reg_val).wrapping_offset((i) as isize))) >> ((((*(((((((status_list) as *mut [cam_sfe_top_debug_info; 8])).wrapping_offset((i) as isize))) as *mut cam_sfe_top_debug_info)).wrapping_offset((j) as isize))).shift) as u32));
                    { let __old = val; let __nv = (__old & ((((15 as i32)) as u32))); val = __nv; __nv };
                    if ((((val) == ((0 as u32)))) || (((val) == ((((5 as i32)) as u32))))) {
                        continue '__kf_loop_2;
                    }
                    cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((30 as i32)) as u64), ((b"%s [I:%u V:%u R:%u]\0".as_ptr()) as *const u8), ((*(((((((status_list) as *mut [cam_sfe_top_debug_info; 8])).wrapping_offset((i) as isize))) as *mut cam_sfe_top_debug_info)).wrapping_offset((j) as isize))).clc_name, ((((val) >> (((2 as i32)) as u32))) & ((((1 as i32)) as u32))), ((((val) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32))), ((val) & ((((1 as i32)) as u32))));
                    found = ((1 as i32)) != 0;
                }
            }
            if found {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_top_check_module_status\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (3 as i32), ((b"cam_sfe_top_check_module_status\0".as_ptr()) as *const u8), (266 as i32), ((b"Check config for Debug%u - %s\0".as_ptr()) as *const u8), i, (((&raw mut (log_buf))) as *mut u8));
 };
 };
            }
            len = (0 as u64);
            found = ((0 as i32)) != 0;
        }
    }
}

// source line 272
unsafe extern "C" fn cam_sfe_top_print_cc_test_bus(mut top_priv: *mut cam_sfe_top_priv) {
    let mut common_data: *mut cam_sfe_top_common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_sfe_top_common_data);
    let mut soc_info: *mut cam_hw_soc_info = (*(common_data)).soc_info;
    let mut mem_base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut testbus_info: *mut cam_sfe_top_cc_testbus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_cc_testbus_info);
    let mut dbg_testbus_reg: u32 = (*((*(common_data)).common_reg)).top_debug_testbus_reg;
    let mut size: u32 = (0 as u32);
    let mut reg_val: u32 = (0 as u32);
    let mut val: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut len: u64 = (0 as u64);
    let mut log_buf: [u8; 1024] = { let mut __init: [u8; 1024] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    reg_val = cam_io_r((((mem_base) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(common_data)).common_reg)).top_debug)) as *mut u32)).wrapping_offset((dbg_testbus_reg) as isize))) as isize) as *mut core::ffi::c_void));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(top_priv)).hw_info)).num_of_testbus))) { break '__kf_loop_1; }
            if (((*(top_priv)).cc_testbus_sel_cfg) == (((*((((&raw mut (*((*(top_priv)).hw_info)).test_bus_info)) as *mut cam_sfe_testbus_info)).wrapping_offset((i) as isize))).value)) {
                size = ((*((((&raw mut (*((*(top_priv)).hw_info)).test_bus_info)) as *mut cam_sfe_testbus_info)).wrapping_offset((i) as isize))).size;
                testbus_info = ((*((((&raw mut (*((*(top_priv)).hw_info)).test_bus_info)) as *mut cam_sfe_testbus_info)).wrapping_offset((i) as isize))).testbus;
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((*((*(top_priv)).hw_info)).num_of_testbus)) {
        { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_top_print_cc_test_bus\0".as_ptr()) as *const u8), (301 as i32), ((b"Unexpected value[%d] is programed in test_bus_ctrl reg\0".as_ptr()) as *const u8), (*(top_priv)).cc_testbus_sel_cfg);
 };
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_2; }
            val = ((reg_val) >> ((((*(testbus_info).wrapping_offset((i) as isize))).shift) as u32));
            { let __old = val; let __nv = (__old & (((*(testbus_info).wrapping_offset((i) as isize))).mask)); val = __nv; __nv };
            if (val) != 0 {
                cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((30 as i32)) as u64), ((b"%s [val:%u]\0".as_ptr()) as *const u8), ((*(testbus_info).wrapping_offset((i) as isize))).clc_name, val);
            }
        }
    }
    { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_print_cc_test_bus\0".as_ptr()) as *const u8), (315 as i32), ((b"SFE_TOP_DEBUG_%d val %d  config %s\0".as_ptr()) as *const u8), (*((*(common_data)).common_reg)).top_debug_testbus_reg, reg_val, (((&raw mut (log_buf))) as *mut u8));
 };
}

// source line 318
unsafe extern "C" fn cam_sfe_top_dump_perf_counters(mut event: *const u8, mut res_name: *const u8, mut top_priv: *mut cam_sfe_top_priv) {
    let mut i: i32 = 0 as i32;
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut common_data: *mut cam_sfe_top_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_common_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut common_reg: *mut cam_sfe_top_common_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_common_reg_offset);
    common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_sfe_top_common_data);
    common_reg = (*(common_data)).common_reg;
    soc_info = (*(common_data)).soc_info;
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(((*(top_priv)).common_data).common_reg)).num_perf_counters))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_sfe_top_perf_counter_cfg)).wrapping_offset((i) as isize))).dump_counter {
                { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_dump_perf_counters\0".as_ptr()) as *const u8), (348 as i32), ((b"SFE [%u] on %s %s counter: %d pixel_cnt: %d line_cnt: %d stall_cnt: %d always_cnt: %d status: 0x%x\0".as_ptr()) as *const u8), (*((*(common_data)).hw_intf)).hw_idx, res_name, event, ((i).wrapping_add((1 as i32))), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_sfe_top_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_pix_count) as isize) as *mut core::ffi::c_void)), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_sfe_top_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_line_count) as isize) as *mut core::ffi::c_void)), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_sfe_top_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_stall_count) as isize) as *mut core::ffi::c_void)), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_sfe_top_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_always_count) as isize) as *mut core::ffi::c_void)), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_sfe_top_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_count_status) as isize) as *mut core::ffi::c_void)));
 };
            }
        }
    }
}

// source line 353
unsafe extern "C" fn cam_sfe_top_print_debug_reg_info(mut top_priv: *mut cam_sfe_top_priv) {
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut common_data: *mut cam_sfe_top_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_common_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut reg_val: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_reg: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = 0 as i32;
    common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_sfe_top_common_data);
    soc_info = (*(common_data)).soc_info;
    num_reg = (*((*(common_data)).common_reg)).num_debug_registers;
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    reg_val = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num_reg) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_sfe_top_print_debug_reg_info\0".as_ptr()) as *const u8), (367 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num_reg) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num_reg) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((num_reg) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((num_reg) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut u32);
    if (!(!(reg_val).is_null())) {
        return;
    }
    '__kf_loop_1: while ((((i) as u32)) < (num_reg)) {
        {
            j = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
                if !(((((j) < ((4 as i32)))) && (((((i) as u32)) < (num_reg))))) { break '__kf_loop_2; }
                (*(reg_val).wrapping_offset((i) as isize)) = cam_io_r((((mem_base) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(common_data)).common_reg)).top_debug)) as *mut u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
            }
        }
        { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_print_debug_reg_info\0".as_ptr()) as *const u8), (378 as i32), ((b"Debug%u: 0x%x Debug%u: 0x%x Debug%u: 0x%x Debug%u: 0x%x\0".as_ptr()) as *const u8), ((i).wrapping_sub((4 as i32))), (*(reg_val).wrapping_offset((((i).wrapping_sub((4 as i32)))) as isize)), ((i).wrapping_sub((3 as i32))), (*(reg_val).wrapping_offset((((i).wrapping_sub((3 as i32)))) as isize)), ((i).wrapping_sub((2 as i32))), (*(reg_val).wrapping_offset((((i).wrapping_sub((2 as i32)))) as isize)), ((i).wrapping_sub((1 as i32))), (*(reg_val).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize)));
 };
    }
    cam_sfe_top_check_module_status((*(top_priv)).num_clc_module, reg_val, (*(top_priv)).clc_dbg_mod_info);
    if ((((*((*(common_data)).common_reg)).top_cc_test_bus_supported) != 0) && (((*(top_priv)).cc_testbus_sel_cfg) != 0)) {
        cam_sfe_top_print_cc_test_bus(top_priv);
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((reg_val) as *const core::ffi::c_void)); } } else { { kvfree(((reg_val) as *const core::ffi::c_void)); } });
    cam_sfe_top_dump_perf_counters(((b"ERROR\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *const u8), top_priv);
}

// source line 393
unsafe extern "C" fn cam_sfe_top_delay_bw_reduction(mut top_priv: *mut cam_sfe_top_priv, mut to_be_applied_bw: *mut u64) -> *mut cam_axi_vote {
    let mut i: u32 = 0 as u32;
    let mut vote_idx: i32 = ((1 as i32)).wrapping_neg();
    let mut max_bw: u64 = (0 as u64);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(top_priv)).last_total_bw_vote)) as *mut u64)).wrapping_offset((i) as isize))) >= (max_bw)) {
                vote_idx = ((i) as i32);
                max_bw = (*((((&raw mut (*(top_priv)).last_total_bw_vote)) as *mut u64)).wrapping_offset((i) as isize));
            }
        }
    }
    (*(to_be_applied_bw)) = max_bw;
    return (((((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset((vote_idx) as isize))) as *mut cam_axi_vote);
}

// source line 413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_calc_axi_bw_vote(mut top_priv: *mut cam_sfe_top_priv, mut start_stop: bool, mut to_be_applied_axi_vote: *mut *mut cam_axi_vote, mut total_bw_new_vote: *mut u64, mut request_id: u64) -> i32 {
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
        if (((*(top_priv)).num_in_ports) > ((((6 as i32)) as u32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (425 as i32), ((b"Invalid number of ports %d, max %d\0".as_ptr()) as *const u8), (*(top_priv)).num_in_ports, (6 as i32));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        memset((((((&raw mut (*(top_priv)).agg_incoming_vote)) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (0 as i32), (608u64));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(top_priv)).num_in_ports))) { break '__kf_loop_1; }
                if (((*((((&raw mut (*(top_priv)).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize))) == ((((1 as i32)) as u32))) {
                    if ((((num_paths).wrapping_add(((*((((&raw mut (*(top_priv)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths))) > ((((15 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_sfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (441 as i32), ((b"Required paths(%d) more than max(%d)\0".as_ptr()) as *const u8), ((num_paths).wrapping_add(((*((((&raw mut (*(top_priv)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths)), (15 as i32));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    memcpy((((((((((&raw mut ((*(top_priv)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((num_paths) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((((&raw mut (*(top_priv)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *const core::ffi::c_void), ((((((*((((&raw mut (*(top_priv)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths) as u64)).wrapping_mul((40u64))));
                    { let __old = num_paths; let __nv = __old.wrapping_add(((*((((&raw mut (*(top_priv)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))).num_paths); num_paths = __nv; __nv };
                }
            }
        }
        ((*(top_priv)).agg_incoming_vote).num_paths = num_paths;
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((*(top_priv)).agg_incoming_vote).num_paths))) { break '__kf_loop_2; }
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (470 as i32), ((b"sfe[%d] : New BW Vote : counter[%d] [%s][%s][%s] [%llu %llu %llu]\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(top_priv)).last_bw_counter, cam_cpas_axi_util_path_type_to_string(((*((((&raw mut ((*(top_priv)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut ((*(top_priv)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type), cam_cpas_axi_util_drv_vote_lvl_to_string(((*((((&raw mut ((*(top_priv)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).vote_level), ((*((((&raw mut ((*(top_priv)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut ((*(top_priv)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut ((*(top_priv)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
}
 };
                { let __lp = (total_bw_new_vote) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(top_priv)).agg_incoming_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw); *__lp = __nv; __nv };
            }
        }
        memcpy((((((((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset(((*(top_priv)).last_bw_counter) as isize))) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (((((&raw mut (*(top_priv)).agg_incoming_vote)) as *mut cam_axi_vote)) as *const core::ffi::c_void), (608u64));
        (*((((&raw mut (*(top_priv)).last_total_bw_vote)) as *mut u64)).wrapping_offset(((*(top_priv)).last_bw_counter) as isize)) = (*(total_bw_new_vote));
        (*(top_priv)).last_bw_counter = { let __a: u32 = (((*(top_priv)).last_bw_counter).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        if (((*(total_bw_new_vote))) != ((*(top_priv)).total_bw_applied)) {
            bw_unchanged = ((0 as i32)) != 0;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (487 as i32), ((b"applied_total=%lld, new_total=%lld unchanged=%d, start_stop=%d req_id=%ld\0".as_ptr()) as *const u8), (*(top_priv)).total_bw_applied, (*(total_bw_new_vote)), ((bw_unchanged) as i32), ((start_stop) as i32), (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
        if bw_unchanged {
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (490 as i32), ((b"BW config unchanged\0".as_ptr()) as *const u8));
 };
}
 };
            (*(to_be_applied_axi_vote)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
            (*(top_priv)).bw_state = (((1 as i32)) as u32);
            break '__lbl_end;
        }
        if start_stop {
            final_bw_vote = (((&raw mut (*(top_priv)).agg_incoming_vote)) as *mut cam_axi_vote);
            memset((((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (0 as i32), (3648 as u64));
            memset((((((&raw mut (*(top_priv)).last_total_bw_vote)) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (48 as u64));
            (*(top_priv)).last_bw_counter = (0 as u32);
            (*((((&raw mut (*(top_priv)).last_bw_vote)) as *mut cam_axi_vote)).wrapping_offset(((*(top_priv)).last_bw_counter) as isize)) = (*(top_priv)).agg_incoming_vote;
            (*((((&raw mut (*(top_priv)).last_total_bw_vote)) as *mut u64)).wrapping_offset(((*(top_priv)).last_bw_counter) as isize)) = (*(total_bw_new_vote));
            (*(top_priv)).last_bw_counter = { let __a: u32 = (((*(top_priv)).last_bw_counter).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        } else {
            final_bw_vote = cam_sfe_top_delay_bw_reduction(top_priv, total_bw_new_vote);
            if (((*(total_bw_new_vote))) == ((0 as u64))) {
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (516 as i32), ((b"to_be_applied_axi_vote is 0, req_id:%llu\0".as_ptr()) as *const u8), request_id);
 };
}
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
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (531 as i32), ((b"sfe[%d] : Apply BW Vote : [%s][%s][%s] [%llu %llu %llu]\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, cam_cpas_axi_util_path_type_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type), cam_cpas_axi_util_drv_vote_lvl_to_string(((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).vote_level), ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut (*(final_bw_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
}
 };
            }
        }
        if (((*(total_bw_new_vote))) == ((*(top_priv)).total_bw_applied)) {
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (536 as i32), ((b"SFE:%d Final BW Unchanged after delay\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx);
 };
}
 };
            (*(top_priv)).bw_state = (((1 as i32)) as u32);
            (*(to_be_applied_axi_vote)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
            break '__lbl_end;
        } else {
            if (((*(total_bw_new_vote))) > ((*(top_priv)).total_bw_applied)) {
                (*(top_priv)).bw_state = (((2 as i32)) as u32);
            } else {
                (*(top_priv)).bw_state = (((3 as i32)) as u32);
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_calc_axi_bw_vote\0".as_ptr()) as *const u8), (551 as i32), ((b"sfe[%d] : Delayed update: applied_total=%lld new_total=%lld, start_stop=%d bw_state=%s req_id=%ld\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(top_priv)).total_bw_applied, (*(total_bw_new_vote)), ((start_stop) as i32), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
        (*(to_be_applied_axi_vote)) = final_bw_vote;
    } // label: end
    return rc;
    0 as i32
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_bw_update(mut soc_private: *mut cam_sfe_soc_private, mut top_priv: *mut cam_sfe_top_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bw_update: *mut cam_sfe_bw_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bw_update_args);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    bw_update = ((cmd_args) as *mut cam_sfe_bw_update_args);
    res = (*(bw_update)).node_res;
    if (((((!(!(res).is_null()))) || ((!(!((*(res)).hw_intf).is_null()))))) || ((!(!((*((*(res)).hw_intf)).hw_priv).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(res)).res_type) != ((((10 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((6 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_bw_update\0".as_ptr()) as *const u8), (579 as i32), ((b"SFE:%d Invalid res_type:%d res id%d\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(top_priv)).num_in_ports) > ((((6 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_bw_update\0".as_ptr()) as *const u8), (585 as i32), ((b"Invalid number of ports %d, max %d\0".as_ptr()) as *const u8), (*(top_priv)).num_in_ports, (6 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(top_priv)).num_in_ports))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(res)).res_id)) {
                memcpy((((((((((&raw mut (*(top_priv)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (((((&raw mut (*(bw_update)).sfe_vote)) as *mut cam_axi_vote)) as *const core::ffi::c_void), (608u64));
                (*((((&raw mut (*(top_priv)).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize)) = (((1 as i32)) as u32);
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_bw_control(mut soc_private: *mut cam_sfe_soc_private, mut top_priv: *mut cam_sfe_top_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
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
    if (((((*(res)).res_type) != ((((10 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((6 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_bw_control\0".as_ptr()) as *const u8), (625 as i32), ((b"SFE:%d Invalid res_type:%d res id%d\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(top_priv)).num_in_ports) > ((((6 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_bw_control\0".as_ptr()) as *const u8), (631 as i32), ((b"Invalid number of ports %d, max %d\0".as_ptr()) as *const u8), (*(top_priv)).num_in_ports, (6 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(top_priv)).num_in_ports))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(res)).res_id)) {
                (*((((&raw mut (*(top_priv)).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize)) = (*(bw_ctrl)).action;
                break '__kf_loop_1;
            }
        }
    }
    if (((*(hw_info)).hw_state) != ((((1 as i32)) as u32))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_top_bw_control\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_top_bw_control\0".as_ptr()) as *const u8), (646 as i32), ((b"SFE:%d Not ready to set BW yet :%d\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (*(hw_info)).hw_state);
 };
 };
    } else {
        rc = cam_sfe_top_apply_bw_start_stop(top_priv);
    }
    return rc;
}

// source line 654
unsafe extern "C" fn cam_sfe_top_core_cfg(mut top_priv: *mut cam_sfe_top_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut sfe_core_cfg: *mut cam_sfe_core_config_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_core_config_args);
    if (((!(!(cmd_args).is_null()))) || (((((arg_size) as u64)) != ((48u64))))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_core_cfg\0".as_ptr()) as *const u8), (662 as i32), ((b"Invalid inputs\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    sfe_core_cfg = ((cmd_args) as *mut cam_sfe_core_config_args);
    ((*(top_priv)).core_cfg).mode_sel = core::ptr::read_unaligned(((&raw mut ((*(sfe_core_cfg)).core_config).mode_sel)) as *const u32);
    ((*(top_priv)).core_cfg).fs_mode_cfg = core::ptr::read_unaligned(((&raw mut ((*(sfe_core_cfg)).core_config).fs_mode_cfg)) as *const u32);
    ((*(top_priv)).core_cfg).ops_mode_cfg = core::ptr::read_unaligned(((&raw mut ((*(sfe_core_cfg)).core_config).ops_mode_cfg)) as *const u32);
    return (0 as i32);
}

// source line 677
#[inline(always)]
unsafe extern "C" fn cam_sfe_top_delay_clk_reduction(mut top_priv: *mut cam_sfe_top_priv, mut max_clk: *mut u64) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(top_priv)).last_clk_vote)) as *mut u64)).wrapping_offset((i) as isize))) > ((*(max_clk)))) {
                (*(max_clk)) = (*((((&raw mut (*(top_priv)).last_clk_vote)) as *mut u64)).wrapping_offset((i) as isize));
            }
        }
    }
}

// source line 689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_calc_hw_clk_rate(mut top_priv: *mut cam_sfe_top_priv, mut start_stop: bool, mut final_clk_rate: *mut u64, mut request_id: u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut max_req_clk_rate: u64 = (0 as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(top_priv)).num_in_ports))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(top_priv)).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize))) > (max_req_clk_rate)) {
                max_req_clk_rate = (*((((&raw mut (*(top_priv)).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize));
            }
        }
    }
    if (((((start_stop) as i32)) != 0) && ((!((*(top_priv)).skip_clk_data_rst)))) {
        (*(final_clk_rate)) = max_req_clk_rate;
        memset((((((&raw mut (*(top_priv)).last_clk_vote)) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (48 as u64));
        (*(top_priv)).last_clk_counter = (0 as u32);
        (*((((&raw mut (*(top_priv)).last_clk_vote)) as *mut u64)).wrapping_offset(((*(top_priv)).last_clk_counter) as isize)) = max_req_clk_rate;
        (*(top_priv)).last_clk_counter = { let __a: u32 = (((*(top_priv)).last_clk_counter).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    } else {
        (*((((&raw mut (*(top_priv)).last_clk_vote)) as *mut u64)).wrapping_offset(((*(top_priv)).last_clk_counter) as isize)) = max_req_clk_rate;
        (*(top_priv)).last_clk_counter = { let __a: u32 = (((*(top_priv)).last_clk_counter).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((6 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        cam_sfe_top_delay_clk_reduction(top_priv, final_clk_rate);
        if (!(((*(final_clk_rate))) != 0)) {
            { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_sfe_top_calc_hw_clk_rate\0".as_ptr()) as *const u8), (719 as i32), ((b"Final clock rate is zero\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((*(final_clk_rate))) == ((*(top_priv)).applied_clk_rate)) {
        (*(top_priv)).clk_state = (((1 as i32)) as u32);
    } else {
        if (((*(final_clk_rate))) > ((*(top_priv)).applied_clk_rate)) {
            (*(top_priv)).clk_state = (((2 as i32)) as u32);
        } else {
            (*(top_priv)).clk_state = (((3 as i32)) as u32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_calc_hw_clk_rate\0".as_ptr()) as *const u8), (734 as i32), ((b"SFE:%d Clock state:%s hw_clk_rate:%llu req_id:%ld\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state), (*(top_priv)).applied_clk_rate, (if (((start_stop) as i32)) != 0 { ((((1 as i32)).wrapping_neg()) as u64) } else { request_id }));
 };
}
 };
    return rc;
}

// source line 740
unsafe extern "C" fn cam_sfe_top_get_base(mut top_priv: *mut cam_sfe_top_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut mem_base: u32 = (0 as u32);
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut soc_private: *mut cam_sfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_get_base\0".as_ptr()) as *const u8), (751 as i32), ((b"Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null()))))) || ((!(!(top_priv).is_null()))))) || ((!(!(((*(top_priv)).common_data).soc_info).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_get_base\0".as_ptr()) as *const u8), (757 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = (((*(((*(top_priv)).common_data).soc_info)).soc_private) as *mut cam_sfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_get_base\0".as_ptr()) as *const u8), (763 as i32), ((b"soc_private is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_get_base\0".as_ptr()) as *const u8), (771 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_changebase).unwrap_unchecked())();
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_get_base\0".as_ptr()) as *const u8), (778 as i32), ((b"buf size: %d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = (if (((!(!(((*(top_priv)).common_data).soc_info).is_null()))) || ((((0 as u32)) >= ((*(((*(top_priv)).common_data).soc_info)).num_reg_map)))) { ((((1 as i32)).wrapping_neg()) as u32) } else { ((*((((&raw mut (*(((*(top_priv)).common_data).soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_cam_base });
    if ((mem_base) == (((((1 as i32)).wrapping_neg()) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_get_base\0".as_ptr()) as *const u8), (787 as i32), ((b"failed to get mem_base, index: %d num_reg_map: %u\0".as_ptr()) as *const u8), (0 as i32), (*(((*(top_priv)).common_data).soc_info)).num_reg_map);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cdm_args)).cdm_id) == ((((10 as i32)) as u32))) {
        if (!(((*(soc_private)).rt_wrapper_base) != 0)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_get_base\0".as_ptr()) as *const u8), (793 as i32), ((b"rt_wrapper_base_addr is null\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        { let __old = mem_base; let __nv = __old.wrapping_sub((*(soc_private)).rt_wrapper_base); mem_base = __nv; __nv };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_get_base\0".as_ptr()) as *const u8), (801 as i32), ((b"core %d mem_base 0x%x, CDM Id: %d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).soc_info)).index, mem_base, (*(cdm_args)).cdm_id);
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_changebase).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, mem_base);
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 809
unsafe extern "C" fn cam_sfe_top_clock_update(mut top_priv: *mut cam_sfe_top_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut clk_update: *mut cam_sfe_clock_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_clock_update_args);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut i: i32 = 0 as i32;
    if ((((arg_size) as u64)) != ((24u64))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_clock_update\0".as_ptr()) as *const u8), (818 as i32), ((b"Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    clk_update = ((cmd_args) as *mut cam_sfe_clock_update_args);
    if (((((((!(!(clk_update).is_null()))) || ((!(!((*(clk_update)).node_res).is_null()))))) || ((!(!(top_priv).is_null()))))) || ((!(!(((*(top_priv)).common_data).soc_info).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_clock_update\0".as_ptr()) as *const u8), (826 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    res = (*(clk_update)).node_res;
    if (((!(!(res).is_null()))) || ((!(!((*((*(res)).hw_intf)).hw_priv).is_null())))) {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_sfe_top_clock_update\0".as_ptr()) as *const u8), (833 as i32), ((b"Invalid inputs\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(res)).res_type) != ((((10 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((6 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_sfe_top_clock_update\0".as_ptr()) as *const u8), (843 as i32), ((b"SFE: %d Invalid res_type: %d res_id: %d\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(top_priv)).num_in_ports))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(res)).res_id)) {
                (*((((&raw mut (*(top_priv)).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize)) = (*(clk_update)).clk_rate;
                break '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 857
unsafe extern "C" fn cam_sfe_set_top_debug(mut top_priv: *mut cam_sfe_top_priv, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut max_counters: u32 = (*(((*(top_priv)).common_data).common_reg)).num_perf_counters;
    let mut debug_cfg: *mut cam_sfe_debug_cfg_params = ((cmd_args) as *mut cam_sfe_debug_cfg_params);
    if (!((*(debug_cfg)).cache_config)) {
        (*(top_priv)).sfe_debug_cfg = (((*(debug_cfg)).u).dbg_cfg).sfe_debug_cfg;
        (*(top_priv)).sensor_sel_diag_cfg = (((*(debug_cfg)).u).dbg_cfg).sfe_sensor_sel;
        if (((((*(debug_cfg)).u).dbg_cfg).num_counters) <= (max_counters)) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (max_counters))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_sfe_top_perf_counter_cfg)).wrapping_offset((i) as isize))).perf_counter_val = (*((((&raw mut (((*(debug_cfg)).u).dbg_cfg).sfe_perf_counter_val)) as *mut u32)).wrapping_offset((i) as isize));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 879
unsafe extern "C" fn cam_sfe_top_handle_overflow(mut top_priv: *mut cam_sfe_top_priv, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut common_data: *mut cam_sfe_top_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_common_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut bus_overflow_status: u32 = 0 as u32;
    let mut violation_status: u32 = 0 as u32;
    let mut tmp: u32 = 0 as u32;
    let mut i: u32 = (0 as u32);
    let mut overflow_info: *mut cam_isp_hw_overflow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_overflow_info);
    overflow_info = ((cmd_args) as *mut cam_isp_hw_overflow_info);
    common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_sfe_top_common_data);
    soc_info = (*(common_data)).soc_info;
    bus_overflow_status = cam_io_r((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(((*(top_priv)).common_data).common_reg)).bus_overflow_status) as isize) as *mut core::ffi::c_void));
    violation_status = cam_io_r((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(((*(top_priv)).common_data).common_reg)).ipp_violation_status) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_handle_overflow\0".as_ptr()) as *const u8), (902 as i32), ((b"SFE%d src_clk_rate sw_client:%lu hw_client:[%lu %lu] bus_overflow_status:%s violation: %s\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*(soc_info)).applied_src_clk_rates).sw_client, ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((*(soc_info)).index) as isize))).high, ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((*(soc_info)).index) as isize))).low, (if (bus_overflow_status) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (violation_status) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
    tmp = bus_overflow_status;
    '__kf_loop_1: while (tmp) != 0 {
        if (((tmp) & ((((1 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_handle_overflow\0".as_ptr()) as *const u8), (908 as i32), ((b"SFE Bus Overflow %s \0".as_ptr()) as *const u8), ((*((*(top_priv)).wr_client_desc).wrapping_offset((i) as isize))).desc);
 };
        }
        tmp = ((tmp) >> (((1 as i32)) as u32));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    if (violation_status) != 0 {
        cam_sfe_top_print_ipp_violation_info(top_priv, violation_status);
    }
    cam_sfe_top_print_debug_reg_info(top_priv);
    if (bus_overflow_status) != 0 {
        cam_cpas_log_votes(((0 as i32)) != 0);
        (*(overflow_info)).is_bus_overflow = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 925
unsafe extern "C" fn cam_sfe_top_apply_clk_bw_update(mut top_priv: *mut cam_sfe_top_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut to_be_applied_axi_vote: *mut cam_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
    let mut clk_bw_args: *mut cam_isp_apply_clk_bw_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_apply_clk_bw_args);
    let mut final_clk_rate: u64 = 0 as u64;
    let mut total_bw_new_vote: u64 = 0 as u64;
    let mut request_id: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
        hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        to_be_applied_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
        clk_bw_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_apply_clk_bw_args);
        final_clk_rate = (0 as u64);
        total_bw_new_vote = (0 as u64);
        rc = (0 as i32);
        if ((((arg_size) as u64)) != ((24u64))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (938 as i32), ((b"Invalid arg size: %u\0".as_ptr()) as *const u8), arg_size);
 };
            return ((22 as i32)).wrapping_neg();
        }
        clk_bw_args = ((cmd_args) as *mut cam_isp_apply_clk_bw_args);
        request_id = (*(clk_bw_args)).request_id;
        hw_intf = (*(clk_bw_args)).hw_intf;
        if (!(!(hw_intf).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (946 as i32), ((b"Invalid hw_intf\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = (((*(hw_intf)).hw_priv) as *mut cam_hw_info);
        if (((*(hw_info)).hw_state) != ((((1 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (954 as i32), ((b"SFE:%d Not ready to set clocks yet :%d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, (*(hw_info)).hw_state);
 };
}
 };
            break '__lbl_end;
        }
        if (*(clk_bw_args)).skip_clk_data_rst {
            (*(top_priv)).skip_clk_data_rst = ((1 as i32)) != 0;
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (961 as i32), ((b"SFE:%u requested to avoid clk data rst\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
}
 };
            return (0 as i32);
        }
        rc = cam_sfe_top_calc_hw_clk_rate(top_priv, ((0 as i32)) != 0, (((&raw mut (final_clk_rate))) as *mut u64), request_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (969 as i32), ((b"SFE:%d Failed in calculating clock rate rc=%d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, rc);
 };
            break '__lbl_end;
        }
        rc = cam_sfe_top_calc_axi_bw_vote(top_priv, ((0 as i32)) != 0, (((&raw mut (to_be_applied_axi_vote))) as *mut *mut cam_axi_vote), (((&raw mut (total_bw_new_vote))) as *mut u64), request_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (977 as i32), ((b"SFE:%d Failed in calculating bw vote rc=%d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, rc);
 };
            break '__lbl_end;
        }
        if (((!(!(to_be_applied_axi_vote).is_null()))) && ((((*(top_priv)).bw_state) != ((((1 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (983 as i32), ((b"SFE:%d Invalid BW vote for state:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (993 as i32), ((b"SFE:%d APPLY CLK/BW req_id:%ld clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, request_id, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
        if (((((*(top_priv)).clk_state) == ((((1 as i32)) as u32)))) && ((((*(top_priv)).bw_state) == ((((1 as i32)) as u32))))) {
            break '__lbl_end;
        } else {
            if (((*(top_priv)).clk_state) == ((((1 as i32)) as u32))) {
                rc = cam_sfe_top_set_axi_bw_vote(top_priv, to_be_applied_axi_vote, total_bw_new_vote, ((0 as i32)) != 0, request_id);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (1008 as i32), ((b"SFE:%d Failed in voting final bw:%llu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, total_bw_new_vote, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                    break '__lbl_end;
                }
            } else {
                if (((*(top_priv)).bw_state) == ((((1 as i32)) as u32))) {
                    rc = cam_sfe_top_set_hw_clk_rate(top_priv, final_clk_rate, ((0 as i32)) != 0, request_id, (*(clk_bw_args)).is_drv_config_en);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (1020 as i32), ((b"SFE:%d Failed in voting final clk:%lu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, final_clk_rate, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                        break '__lbl_end;
                    }
                } else {
                    if (((*(top_priv)).clk_state) == ((((2 as i32)) as u32))) {
                        rc = cam_sfe_top_set_axi_bw_vote(top_priv, to_be_applied_axi_vote, total_bw_new_vote, ((0 as i32)) != 0, request_id);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (1033 as i32), ((b"SFE:%d Failed in voting final bw:%llu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, total_bw_new_vote, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                            break '__lbl_end;
                        }
                        rc = cam_sfe_top_set_hw_clk_rate(top_priv, final_clk_rate, ((0 as i32)) != 0, request_id, (*(clk_bw_args)).is_drv_config_en);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (1045 as i32), ((b"SFE:%d Failed in voting final clk:%lu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, final_clk_rate, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                            break '__lbl_end;
                        }
                    } else {
                        if (((*(top_priv)).clk_state) == ((((3 as i32)) as u32))) {
                            rc = cam_sfe_top_set_hw_clk_rate(top_priv, final_clk_rate, ((0 as i32)) != 0, request_id, (*(clk_bw_args)).is_drv_config_en);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (1058 as i32), ((b"SFE:%d Failed in voting final clk:%lu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, final_clk_rate, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                                break '__lbl_end;
                            }
                            rc = cam_sfe_top_set_axi_bw_vote(top_priv, to_be_applied_axi_vote, total_bw_new_vote, ((0 as i32)) != 0, request_id);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (1070 as i32), ((b"SFE:%d Failed in voting final bw:%llu clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, total_bw_new_vote, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                                break '__lbl_end;
                            }
                        } else {
                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clk_bw_update\0".as_ptr()) as *const u8), (1078 as i32), ((b"Invalid state to apply CLK/BW clk_state:%s bw_state:%s is_drv_config_en:%s\0".as_ptr()) as *const u8), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state), cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state), (if ((((*(clk_bw_args)).is_drv_config_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                    }
                }
            }
        }
        if (((*(top_priv)).clk_state) != ((((1 as i32)) as u32))) {
            (*(clk_bw_args)).clock_updated = ((1 as i32)) != 0;
        }
    } // label: end
    (*(top_priv)).clk_state = (0 as u32);
    (*(top_priv)).bw_state = (0 as u32);
    return rc;
    0 as i32
}

// source line 1092
unsafe extern "C" fn cam_sfe_top_apply_clock_start_stop(mut top_priv: *mut cam_sfe_top_priv) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut final_clk_rate: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        final_clk_rate = (0 as u64);
        rc = cam_sfe_top_calc_hw_clk_rate(top_priv, ((1 as i32)) != 0, (((&raw mut (final_clk_rate))) as *mut u64), (0 as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clock_start_stop\0".as_ptr()) as *const u8), (1101 as i32), ((b"SFE:%d Failed in calculating clock rate rc=%d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, rc);
 };
            break '__lbl_end;
        }
        if (((*(top_priv)).clk_state) == ((((1 as i32)) as u32))) {
            break '__lbl_end;
        }
        rc = cam_sfe_top_set_hw_clk_rate(top_priv, final_clk_rate, ((1 as i32)) != 0, (0 as u64), ((0 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_clock_start_stop\0".as_ptr()) as *const u8), (1112 as i32), ((b"SFE:%d Failed in voting final clk:%lu clk_state:%s\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, final_clk_rate, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).clk_state));
 };
            break '__lbl_end;
        }
    } // label: end
    (*(top_priv)).clk_state = (0 as u32);
    (*(top_priv)).skip_clk_data_rst = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 1122
unsafe extern "C" fn cam_sfe_top_apply_bw_start_stop(mut top_priv: *mut cam_sfe_top_priv) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut total_bw_new_vote: u64 = 0 as u64;
    let mut to_be_applied_axi_vote: *mut cam_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
    '__lbl_end: {
        rc = (0 as i32);
        total_bw_new_vote = (0 as u64);
        to_be_applied_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
        rc = cam_sfe_top_calc_axi_bw_vote(top_priv, ((1 as i32)) != 0, (((&raw mut (to_be_applied_axi_vote))) as *mut *mut cam_axi_vote), (((&raw mut (total_bw_new_vote))) as *mut u64), (0 as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_bw_start_stop\0".as_ptr()) as *const u8), (1132 as i32), ((b"SFE:%d Failed in calculating bw vote rc=%d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, rc);
 };
            break '__lbl_end;
        }
        if (((*(top_priv)).bw_state) == ((((1 as i32)) as u32))) {
            break '__lbl_end;
        }
        rc = cam_sfe_top_set_axi_bw_vote(top_priv, to_be_applied_axi_vote, total_bw_new_vote, ((1 as i32)) != 0, (0 as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_bw_start_stop\0".as_ptr()) as *const u8), (1144 as i32), ((b"SFE:%d Failed in voting final bw:%llu bw_state:%s\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, total_bw_new_vote, cam_sfe_top_clk_bw_state_to_string((*(top_priv)).bw_state));
 };
            break '__lbl_end;
        }
    } // label: end
    (*(top_priv)).bw_state = (0 as u32);
    return rc;
    0 as i32
}

// source line 1153
unsafe extern "C" fn cam_sfe_top_apply_fcg_update(mut top_priv: *mut cam_sfe_top_priv, mut fcg_update: *mut cam_isp_hw_fcg_update, mut cdm_util_ops: *mut cam_cdm_utils_ops) -> i32 {
    let mut fcg_config: *mut cam_isp_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_config_internal);
    let mut fcg_ch_ctx: *mut cam_isp_ch_ctx_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    let mut fcg_pr: *mut cam_isp_predict_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_predict_fcg_config_internal);
    let mut hw_info: *mut cam_sfe_top_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_hw_info);
    let mut fcg_module_info: *mut cam_sfe_fcg_module_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_fcg_module_info);
    let mut size: u32 = 0 as u32;
    let mut fcg_index_shift: u32 = 0 as u32;
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_mem: {
        num_regval_pairs = (0 as u32);
        rc = (0 as i32);
        j = (0 as i32);
        if (((((!(!(top_priv).is_null()))) || ((!(!(fcg_update).is_null()))))) || ((((*(fcg_update)).prediction_idx) == ((0 as u32))))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1169 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = (*(top_priv)).hw_info;
        fcg_config = (((*(fcg_update)).data) as *mut cam_isp_fcg_config_internal);
        if (((!(!(fcg_config).is_null()))) || ((!(!(hw_info).is_null())))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1176 as i32), ((b"Invalid config params\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        fcg_module_info = (*((*(hw_info)).modules_hw_info)).fcg_module_info;
        if (!(!(fcg_module_info).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1182 as i32), ((b"Invalid FCG common data\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(fcg_config)).num_ch_ctx) > ((((3 as i32)) as u32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1188 as i32), ((b"out of bound %d\0".as_ptr()) as *const u8), (*(fcg_config)).num_ch_ctx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        reg_val_pair = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(fcg_module_info)).max_reg_val_pair_size) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1194 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((((*(fcg_module_info)).max_reg_val_pair_size) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((((*(fcg_module_info)).max_reg_val_pair_size) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((*(fcg_module_info)).max_reg_val_pair_size) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((*(fcg_module_info)).max_reg_val_pair_size) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut u32);
        if (!(!(reg_val_pair).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1196 as i32), ((b"Failed allocating memory for reg val pair\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        fcg_index_shift = (*(fcg_module_info)).fcg_index_shift;
        {
            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(fcg_config)).num_ch_ctx))) { break '__kf_loop_1; }
                if ((((j) as u32)) >= ((*(fcg_module_info)).max_reg_val_pair_size)) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1205 as i32), ((b"reg_val_pair %d exceeds the array limit %u\0".as_ptr()) as *const u8), j, (*(fcg_module_info)).max_reg_val_pair_size);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_mem;
                }
                fcg_ch_ctx = (((((*(fcg_config)).ch_ctx_fcg_configs).wrapping_offset((i) as isize))) as *mut cam_isp_ch_ctx_fcg_config_internal);
                if (!(!(fcg_ch_ctx).is_null())) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1212 as i32), ((b"Failed in FCG channel/context dereference\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_mem;
                }
                fcg_pr = (((((*(fcg_ch_ctx)).predicted_fcg_configs).wrapping_offset(((((*(fcg_update)).prediction_idx).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut cam_isp_predict_fcg_config_internal);
                if ((((((*(fcg_ch_ctx)).fcg_enable_mask) as u64)) & ((1 as u64)))) != 0 {
                    match (((*(fcg_ch_ctx)).fcg_ch_ctx_id) as i128) {
                        2 => '__kf_sw_2: {
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1226 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_ch1_phase_index_cfg_0;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32))));
                                }
                            }
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1230 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_ch1_phase_index_cfg_1;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_pr)).phase_index_b;
                                }
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1236 as i32), ((b"Program FCG registers for SFE channel 0x%x, phase_index_cfg_0: %u, phase_index_cfg_1: %u\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id, (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32)))), (*(fcg_pr)).phase_index_b);
 };
}
 };
                            break '__kf_sw_2;
                        },
                        4 => '__kf_sw_2: {
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1243 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_ch2_phase_index_cfg_0;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32))));
                                }
                            }
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1247 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_ch2_phase_index_cfg_1;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_pr)).phase_index_b;
                                }
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1253 as i32), ((b"Program FCG registers for SFE channel 0x%x, phase_index_cfg_0: %u, phase_index_cfg_1: %u\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id, (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32)))), (*(fcg_pr)).phase_index_b);
 };
}
 };
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1257 as i32), ((b"Unsupported channel id: 0x%x\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_free_mem;
                        },
                    }
                }
                if ((((((*(fcg_ch_ctx)).fcg_enable_mask) as u64)) & ((2 as u64)))) != 0 {
                    match (((*(fcg_ch_ctx)).fcg_ch_ctx_id) as i128) {
                        2 => '__kf_sw_3: {
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1270 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_ch1_stats_phase_index_cfg_0;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*(fcg_pr)).stats_index_r) | ((((*(fcg_pr)).stats_index_g) << ((fcg_index_shift) as u32))));
                                }
                            }
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1274 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_ch1_stats_phase_index_cfg_1;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_pr)).stats_index_b;
                                }
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1280 as i32), ((b"Program FCG registers for SFE channel 0x%x, stats_index_cfg_0: %u, stats_index_cfg_1: %u\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id, (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32)))), (*(fcg_pr)).phase_index_b);
 };
}
 };
                            break '__kf_sw_3;
                        },
                        4 => '__kf_sw_3: {
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1287 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_ch2_stats_phase_index_cfg_0;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*(fcg_pr)).stats_index_r) | ((((*(fcg_pr)).stats_index_g) << ((fcg_index_shift) as u32))));
                                }
                            }
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1291 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_ch2_stats_phase_index_cfg_1;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_pr)).stats_index_b;
                                }
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1297 as i32), ((b"Program FCG registers for SFE channel 0x%x, stats_index_cfg_0: %u, stats_index_cfg_1: %u\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id, (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32)))), (*(fcg_pr)).phase_index_b);
 };
}
 };
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1301 as i32), ((b"Unsupported channel id: 0x%x\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_free_mem;
                        },
                    }
                }
            }
        }
        num_regval_pairs = (({ let __a: i32 = j; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        if (num_regval_pairs) != 0 {
            size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
            if ((((size).wrapping_mul((((4 as i32)) as u32)))) != ((*(fcg_update)).cmd_size)) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1317 as i32), ((b"Failed! Buf size:%d is wrong, expected size: %d\0".as_ptr()) as *const u8), (*(fcg_update)).cmd_size, ((size).wrapping_mul((((4 as i32)) as u32))));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_free_mem;
            }
            (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())((((*(fcg_update)).cmd_buf_addr) as *mut u32), num_regval_pairs, reg_val_pair);
        } else {
            { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1326 as i32), ((b"No reg val pairs\0".as_ptr()) as *const u8));
 };
        }
    } // label: free_mem
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((reg_val_pair) as *const core::ffi::c_void)); } } else { { kvfree(((reg_val_pair) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 1334
unsafe extern "C" fn cam_sfe_top_get_fcg_buf_size(mut top_priv: *mut cam_sfe_top_priv, mut fcg_get_size: *mut cam_isp_hw_fcg_get_size, mut cdm_util_ops: *mut cam_cdm_utils_ops) -> i32 {
    let mut hw_info: *mut cam_sfe_top_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_hw_info);
    let mut modules_hw_info: *mut cam_sfe_modules_common_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_modules_common_reg_offset);
    let mut num_types: u32 = 0 as u32;
    if (!(!(top_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_get_fcg_buf_size\0".as_ptr()) as *const u8), (1344 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = (*(top_priv)).hw_info;
    if (!(!(hw_info).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_get_fcg_buf_size\0".as_ptr()) as *const u8), (1350 as i32), ((b"Invalid config params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    modules_hw_info = (*(hw_info)).modules_hw_info;
    if (!(!(modules_hw_info).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_get_fcg_buf_size\0".as_ptr()) as *const u8), (1356 as i32), ((b"Invalid modules hw info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(modules_hw_info)).fcg_supported)) {
        (*(fcg_get_size)).fcg_supported = ((0 as i32)) != 0;
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_get_fcg_buf_size\0".as_ptr()) as *const u8), (1362 as i32), ((b"FCG is not supported by hardware\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    (*(fcg_get_size)).fcg_supported = ((1 as i32)) != 0;
    num_types = (*(fcg_get_size)).num_types;
    if ((num_types) == ((0 as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_get_fcg_buf_size\0".as_ptr()) as *const u8), (1369 as i32), ((b"Number of types(STATS/PHASE) requested is empty\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(fcg_get_size)).kmd_size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(((num_types).wrapping_mul((*((*(modules_hw_info)).fcg_module_info)).fcg_type_size)));
    return (0 as i32);
}

// source line 1379
unsafe extern "C" fn cam_sfe_top_fcg_config(mut top_priv: *mut cam_sfe_top_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut fcg_cmd: *mut cam_isp_hw_fcg_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_fcg_cmd);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut rc: i32 = 0 as i32;
    if ((((arg_size) as u64)) != ((40u64))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_fcg_config\0".as_ptr()) as *const u8), (1390 as i32), ((b"Invalid cmd size, arg_size: %u, expected size: %u\0".as_ptr()) as *const u8), arg_size, (40u64));
 };
        return ((22 as i32)).wrapping_neg();
    }
    fcg_cmd = ((cmd_args) as *mut cam_isp_hw_fcg_cmd);
    if (((!(!(fcg_cmd).is_null()))) || ((!(!((*(fcg_cmd)).res).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_fcg_config\0".as_ptr()) as *const u8), (1396 as i32), ((b"Invalid cmd args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(fcg_cmd)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_fcg_config\0".as_ptr()) as *const u8), (1403 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(fcg_cmd)).get_size_flag {
        let mut fcg_get_size: *mut cam_isp_hw_fcg_get_size = (((&raw mut ((*(fcg_cmd)).u).fcg_get_size)) as *mut cam_isp_hw_fcg_get_size);
        rc = cam_sfe_top_get_fcg_buf_size(top_priv, fcg_get_size, cdm_util_ops);
    } else {
        let mut fcg_update: *mut cam_isp_hw_fcg_update = (((&raw mut ((*(fcg_cmd)).u).fcg_update)) as *mut cam_isp_hw_fcg_update);
        rc = cam_sfe_top_apply_fcg_update(top_priv, fcg_update, cdm_util_ops);
    }
    return rc;
}

// source line 1422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_process_cmd(mut r#priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut top_priv: *mut cam_sfe_top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_sfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_soc_private);
    if (!(!(r#priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_process_cmd\0".as_ptr()) as *const u8), (1431 as i32), ((b"Invalid top_priv\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((r#priv) as *mut cam_sfe_top_priv);
    soc_info = ((*(top_priv)).common_data).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_sfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_process_cmd\0".as_ptr()) as *const u8), (1440 as i32), ((b"soc private is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_sfe_top_get_base(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            rc = cam_sfe_top_clock_update(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            rc = cam_sfe_top_bw_update(soc_private, top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            rc = cam_sfe_top_bw_control(soc_private, top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            rc = cam_sfe_top_core_cfg(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        43 => '__kf_sw_1: {
            rc = cam_sfe_set_top_debug(top_priv, cmd_args);
            break '__kf_sw_1;
        },
        57 => '__kf_sw_1: {
            rc = cam_sfe_top_handle_overflow(top_priv, cmd_args);
            break '__kf_sw_1;
        },
        65 => '__kf_sw_1: {
            rc = cam_sfe_top_apply_clk_bw_update(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            rc = cam_sfe_top_fcg_config(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            {
                let mut sfe_cap: *mut cam_isp_hw_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_cap);
                let mut fcg_module_info: *mut cam_sfe_fcg_module_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_fcg_module_info);
                sfe_cap = ((cmd_args) as *mut cam_isp_hw_cap);
                (*(sfe_cap)).num_perf_counters = (*(((*(top_priv)).common_data).common_reg)).num_perf_counters;
                if (*((*((*(top_priv)).hw_info)).modules_hw_info)).fcg_supported {
                    fcg_module_info = (*((*((*(top_priv)).hw_info)).modules_hw_info)).fcg_module_info;
                    (*(sfe_cap)).fcg_supported = ((1 as i32)) != 0;
                    (*(sfe_cap)).max_fcg_ch_ctx = (*(fcg_module_info)).max_fcg_ch_ctx;
                    (*(sfe_cap)).max_fcg_predictions = (*(fcg_module_info)).max_fcg_predictions;
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_process_cmd\0".as_ptr()) as *const u8), (1495 as i32), ((b"Invalid cmd type: %d\0".as_ptr()) as *const u8), cmd_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_reserve(mut device_priv: *mut core::ffi::c_void, mut reserve_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_sfe_top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
    let mut args: *mut cam_sfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_acquire_args);
    let mut acquire_args: *mut cam_sfe_hw_sfe_in_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_sfe_in_acquire_args);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    if (((!(!(device_priv).is_null()))) || ((!(!(reserve_args).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_reserve\0".as_ptr()) as *const u8), (1513 as i32), ((b"Error invalid input arguments\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    top_priv = ((device_priv) as *mut cam_sfe_top_priv);
    args = ((reserve_args) as *mut cam_sfe_acquire_args);
    acquire_args = (((&raw mut (*(args)).sfe_in)) as *mut cam_sfe_hw_sfe_in_acquire_args);
    if ((*(top_priv)).reserve_cnt) != 0 {
        if (((*(top_priv)).priv_per_stream) != ((*(args)).r#priv)) {
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_reserve\0".as_ptr()) as *const u8), (1525 as i32), ((b"Acquiring same SFE[%u] HW res: %u for different streams\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(acquire_args)).res_id);
 };
}
 };
            rc = ((22 as i32)).wrapping_neg();
            return rc;
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_reserve\0".as_ptr()) as *const u8), (1533 as i32), ((b"i: %d res_id: %d state: %d\0".as_ptr()) as *const u8), i, (*(acquire_args)).res_id, ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state);
 };
}
 };
            if ((((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(acquire_args)).res_id))) && (((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state) == ((((1 as i32)) as u32))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_reserve\0".as_ptr()) as *const u8), (1541 as i32), ((b"SFE [%u] for rsrc: %u acquired\0".as_ptr()) as *const u8), (*(((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).hw_intf)).hw_idx, (*(acquire_args)).res_id);
 };
}
 };
                if (((((*(top_priv)).reserve_cnt) as i32)) == ((0 as i32))) {
                    rc = cam_vmrm_soc_acquire_resources((((((13312 as i32)) as u32)).wrapping_add((*(((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).hw_intf)).hw_idx)));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_reserve\0".as_ptr()) as *const u8), (1549 as i32), ((b"SFE[%u] acquire ownership failed\0".as_ptr()) as *const u8), (*(((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).hw_intf)).hw_idx);
 };
                        return rc;
                    }
                }
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).cdm_ops = (((*(acquire_args)).cdm_ops) as *mut core::ffi::c_void);
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).tasklet_info = (*(args)).tasklet;
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (((2 as i32)) as u32);
                (*(acquire_args)).rsrc_node = (((((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
                rc = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    if (!((rc) != 0)) {
        { let __lp = ((&raw mut (*(top_priv)).reserve_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(top_priv)).priv_per_stream = (*(args)).r#priv;
        (*(top_priv)).event_cb = (*(args)).event_cb;
    }
    return rc;
}

// source line 1574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_release(mut device_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_sfe_top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
    let mut in_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rc: i32 = (0 as i32);
    if (((!(!(device_priv).is_null()))) || ((!(!(release_args).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_release\0".as_ptr()) as *const u8), (1582 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((device_priv) as *mut cam_sfe_top_priv);
    in_res = ((release_args) as *mut cam_isp_resource_node);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_release\0".as_ptr()) as *const u8), (1592 as i32), ((b"Release for SFE [%u] resource id: %u in state: %d\0".as_ptr()) as *const u8), (*((*(in_res)).hw_intf)).hw_idx, (*(in_res)).res_id, (*(in_res)).res_state);
 };
}
 };
    if (((*(in_res)).res_state) < ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_release\0".as_ptr()) as *const u8), (1595 as i32), ((b"SFE [%u] invalid res_state: %d\0".as_ptr()) as *const u8), (*((*(in_res)).hw_intf)).hw_idx, (*(in_res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(in_res)).res_state = (((1 as i32)) as u32);
    (*(in_res)).cdm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(in_res)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((*(top_priv)).reserve_cnt) != 0 {
        { let __lp = ((&raw mut (*(top_priv)).reserve_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    if (!(((*(top_priv)).reserve_cnt) != 0)) {
        (*(top_priv)).priv_per_stream = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(top_priv)).event_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
        rc = cam_vmrm_soc_release_resources((((((13312 as i32)) as u32)).wrapping_add((*((*(in_res)).hw_intf)).hw_idx)));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_release\0".as_ptr()) as *const u8), (1611 as i32), ((b"SFE[%u] vmrm soc release resources failed\0".as_ptr()) as *const u8), (*((*(in_res)).hw_intf)).hw_idx);
 };
        }
    }
    return rc;
}

// source line 1618
unsafe extern "C" fn cam_sfe_top_get_evt_payload(mut top_priv: *mut cam_sfe_top_priv, mut evt_payload: *mut *mut cam_sfe_top_irq_evt_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        rc = (0 as i32);
        spin_lock((((&raw mut (*(top_priv)).spin_lock)) as *mut spinlock));
        if (list_empty((((((&raw mut ((*(top_priv)).common_data).free_payload_list)) as *mut list_head)) as *const list_head))) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_top_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_sfe_top_get_evt_payload\0".as_ptr()) as *const u8), (1626 as i32), ((b"No free CAMIF LITE event payload\0".as_ptr()) as *const u8));
 };
 };
            (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_irq_evt_payload);
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(evt_payload)) = { {
}
((((((((*((((&raw mut ((*(top_priv)).common_data).free_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sfe_top_irq_evt_payload) };
        list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
    } // label: done
    spin_unlock((((&raw mut (*(top_priv)).spin_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 1642
unsafe extern "C" fn cam_sfe_top_put_evt_payload(mut top_priv: *mut cam_sfe_top_priv, mut evt_payload: *mut *mut cam_sfe_top_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(top_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_put_evt_payload\0".as_ptr()) as *const u8), (1649 as i32), ((b"Invalid param core_info NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_irq_evt_payload))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_put_evt_payload\0".as_ptr()) as *const u8), (1653 as i32), ((b"No payload to put\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (88u64)) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(top_priv)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), (((&raw mut ((*(top_priv)).common_data).free_payload_list)) as *mut list_head));
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_irq_evt_payload);
    spin_unlock_irqrestore((((&raw mut (*(top_priv)).spin_lock)) as *mut spinlock), flags);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_put_evt_payload\0".as_ptr()) as *const u8), (1663 as i32), ((b"Done\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 1667
unsafe extern "C" fn cam_sfe_top_handle_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut irq_status: u32 = (0 as u32);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut top_priv: *mut cam_sfe_top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
    let mut evt_payload: *mut cam_sfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_irq_evt_payload);
    top_priv = (((*(th_payload)).handler_priv) as *mut cam_sfe_top_priv);
    irq_status = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_handle_err_irq_top_half\0".as_ptr()) as *const u8), (1680 as i32), ((b"Top error IRQ Received: 0x%x\0".as_ptr()) as *const u8), irq_status);
 };
}
 };
    base = ((*((((&raw mut (*(((*(top_priv)).common_data).soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if (((irq_status) & ((*(((*(top_priv)).common_data).common_reg_data)).error_irq_mask))) != 0 {
        cam_irq_controller_disable_all(((((*(top_priv)).common_data).sfe_irq_controller) as *mut core::ffi::c_void));
    }
    rc = cam_sfe_top_get_evt_payload(top_priv, (((&raw mut (evt_payload))) as *mut *mut cam_sfe_top_irq_evt_payload));
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
            (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
        }
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(evt_payload)).violation_status = cam_io_r((((base) as *mut u8).wrapping_offset(((*(((*(top_priv)).common_data).common_reg)).ipp_violation_status) as isize) as *mut core::ffi::c_void));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 1706
unsafe extern "C" fn cam_sfe_top_handle_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut irq_status: u32 = (0 as u32);
    let mut top_priv: *mut cam_sfe_top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_data: *mut cam_sfe_path_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_path_data);
    let mut evt_payload: *mut cam_sfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_irq_evt_payload);
    res = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    path_data = (((*(res)).res_priv) as *mut cam_sfe_path_data);
    top_priv = (*(path_data)).top_priv;
    rc = cam_sfe_top_get_evt_payload(top_priv, (((&raw mut (evt_payload))) as *mut *mut cam_sfe_top_irq_evt_payload));
    if (rc) != 0 {
        return rc;
    }
    irq_status = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_handle_irq_top_half\0".as_ptr()) as *const u8), (1726 as i32), ((b"SFE top irq status: 0x%x\0".as_ptr()) as *const u8), irq_status);
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
            (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
        }
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 1736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_sel_frame_counter(mut res_id: u32, mut val: *mut u32, mut read_counter: bool, mut path_data: *mut cam_sfe_path_data) {
    let mut frame_cnt_shift: u32 = (((4 as i32)) as u32);
    let mut frame_cnt0: u32 = (0 as u32);
    let mut frame_cnt1: u32 = (0 as u32);
    let mut common_reg: *mut cam_sfe_top_common_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_common_reg_offset);
    if read_counter {
        common_reg = (*(path_data)).common_reg;
        frame_cnt0 = cam_io_r(((((*(path_data)).mem_base) as *mut u8).wrapping_offset(((*(common_reg)).diag_sensor_frame_cnt_status0) as isize) as *mut core::ffi::c_void));
        frame_cnt1 = cam_io_r(((((*(path_data)).mem_base) as *mut u8).wrapping_offset(((*(common_reg)).diag_sensor_frame_cnt_status1) as isize) as *mut core::ffi::c_void));
    }
    match ((res_id) as i128) {
        0 => '__kf_sw_1: {
            { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((frame_cnt_shift) as u32))) as u32))); *__lp = __nv; __nv };
            if read_counter {
                { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_sel_frame_counter\0".as_ptr()) as *const u8), (1758 as i32), ((b"IPP frame_cnt 0x%x\0".as_ptr()) as *const u8), ((frame_cnt0) & ((((255 as i32)) as u32))));
 };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((frame_cnt_shift).wrapping_add((((1 as i32)) as u32)))) as u32))) as u32))); *__lp = __nv; __nv };
            if read_counter {
                { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_sel_frame_counter\0".as_ptr()) as *const u8), (1764 as i32), ((b"RDI0 frame_cnt 0x%x\0".as_ptr()) as *const u8), ((((frame_cnt0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32))));
 };
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((frame_cnt_shift).wrapping_add((((2 as i32)) as u32)))) as u32))) as u32))); *__lp = __nv; __nv };
            if read_counter {
                { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_sel_frame_counter\0".as_ptr()) as *const u8), (1770 as i32), ((b"RDI1 frame_cnt 0x%x\0".as_ptr()) as *const u8), ((((frame_cnt0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32))));
 };
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((frame_cnt_shift).wrapping_add((((3 as i32)) as u32)))) as u32))) as u32))); *__lp = __nv; __nv };
            if read_counter {
                { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_sel_frame_counter\0".as_ptr()) as *const u8), (1776 as i32), ((b"RDI2 frame_cnt 0x%x\0".as_ptr()) as *const u8), ((frame_cnt1) & ((((255 as i32)) as u32))));
 };
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((frame_cnt_shift).wrapping_add((((4 as i32)) as u32)))) as u32))) as u32))); *__lp = __nv; __nv };
            if read_counter {
                { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_sel_frame_counter\0".as_ptr()) as *const u8), (1782 as i32), ((b"RDI3 frame_cnt 0x%x\0".as_ptr()) as *const u8), ((((frame_cnt1) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32))));
 };
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((frame_cnt_shift).wrapping_add((((5 as i32)) as u32)))) as u32))) as u32))); *__lp = __nv; __nv };
            if read_counter {
                { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_sel_frame_counter\0".as_ptr()) as *const u8), (1788 as i32), ((b"RDI4 frame_cnt 0x%x\0".as_ptr()) as *const u8), ((((frame_cnt1) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32))));
 };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1795
unsafe extern "C" fn cam_sfe_top_print_ipp_violation_info(mut top_priv: *mut cam_sfe_top_priv, mut violation_status: u32) {
    let mut common_data: *mut cam_sfe_top_common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_sfe_top_common_data);
    let mut soc_info: *mut cam_hw_soc_info = (*(common_data)).soc_info;
    let mut val: u32 = violation_status;
    if !((*((*(top_priv)).hw_info)).ipp_module_desc).is_null() {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_print_ipp_violation_info\0".as_ptr()) as *const u8), (1807 as i32), ((b"SFE[%u] IPP Violation Module id: [%u %s]\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((*((*(top_priv)).hw_info)).ipp_module_desc).wrapping_offset((val) as isize))).id, ((*((*((*(top_priv)).hw_info)).ipp_module_desc).wrapping_offset((val) as isize))).desc);
 };
    }
}

// source line 1811
unsafe extern "C" fn cam_sfe_top_print_top_irq_error(mut top_priv: *mut cam_sfe_top_priv, mut payload: *mut cam_sfe_top_irq_evt_payload, mut irq_status: u32, mut violation_status: u32) {
    let mut i: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(top_priv)).hw_info)).num_top_errors))) { break '__kf_loop_1; }
            if (((((*((*((*(top_priv)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).bitmask) & (irq_status))) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_print_top_irq_error\0".as_ptr()) as *const u8), (1825 as i32), ((b"SFE[%u] %s occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).soc_info)).index, ((*((*((*(top_priv)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).err_name, (((*(payload)).ts).mono_time).tv_sec, (((*(payload)).ts).mono_time).tv_nsec);
 };
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_print_top_irq_error\0".as_ptr()) as *const u8), (1826 as i32), ((b"%s\0".as_ptr()) as *const u8), ((*((*((*(top_priv)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).desc);
 };
                if !(((*((*((*(top_priv)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).debug).is_null() {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_print_top_irq_error\0".as_ptr()) as *const u8), (1829 as i32), ((b"Debug: %s\0".as_ptr()) as *const u8), ((*((*((*(top_priv)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).debug);
 };
                }
            }
        }
    }
    if (((irq_status) & ((*(((*(top_priv)).common_data).common_reg)).ipp_violation_mask))) != 0 {
        cam_sfe_top_print_ipp_violation_info(top_priv, violation_status);
    }
}

// source line 1838
unsafe extern "C" fn cam_sfe_top_handle_err_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut viol_sts: u32 = 0 as u32;
    let mut irq_status: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut ret: u32 = (((4 as i32)) as u32);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut top_priv: *mut cam_sfe_top_priv = ((handler_priv) as *mut cam_sfe_top_priv);
    let mut payload: *mut cam_sfe_top_irq_evt_payload = ((evt_payload_priv) as *mut cam_sfe_top_irq_evt_payload);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    (evt_info).hw_idx = (*(((*(top_priv)).common_data).soc_info)).index;
    (evt_info).hw_type = (((7 as i32)) as u32);
    (evt_info).res_type = (((10 as i32)) as u32);
    (evt_info).reg_val = (0 as u32);
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((*(((*(top_priv)).common_data).common_reg_data)).error_irq_mask))) != 0 {
        let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
        viol_sts = (*(payload)).violation_status;
        { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (1861 as i32), ((b"Violation status 0x%x\0".as_ptr()) as *const u8), viol_sts);
 };
        cam_sfe_top_print_top_irq_error(top_priv, payload, (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), viol_sts);
        (err_evt_info).err_type = (((3 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        cam_sfe_top_print_debug_reg_info(top_priv);
        if ((*(top_priv)).event_cb).is_some() {
            (((*(top_priv)).event_cb).unwrap_unchecked())((*(top_priv)).priv_per_stream, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        ret = (((3 as i32)) as u32);
    }
    cam_sfe_top_put_evt_payload(top_priv, (((&raw mut (payload))) as *mut *mut cam_sfe_top_irq_evt_payload));
    return ((ret) as i32);
}

// source line 1879
unsafe extern "C" fn cam_sfe_top_handle_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut val0: u32 = 0 as u32;
    let mut val1: u32 = 0 as u32;
    let mut frame_cnt: u32 = (0 as u32);
    let mut offset0: u32 = 0 as u32;
    let mut offset1: u32 = 0 as u32;
    let mut irq_status: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut ret: u32 = (((4 as i32)) as u32);
    let mut res: *mut cam_isp_resource_node = ((handler_priv) as *mut cam_isp_resource_node);
    let mut path_data: *mut cam_sfe_path_data = (((*(res)).res_priv) as *mut cam_sfe_path_data);
    let mut top_priv: *mut cam_sfe_top_priv = (*(path_data)).top_priv;
    let mut payload: *mut cam_sfe_top_irq_evt_payload = ((evt_payload_priv) as *mut cam_sfe_top_irq_evt_payload);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((*((*(path_data)).path_reg_data)).subscribe_irq_mask))) != 0 {
        if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((*((*(path_data)).path_reg_data)).sof_irq_mask))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1898 as i32), ((b"SFE:%d Received %s SOF\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
            offset0 = (*((*(path_data)).common_reg)).diag_sensor_status_0;
            offset1 = (*((*(path_data)).common_reg)).diag_sensor_status_1;
            if ((((((*(top_priv)).sfe_debug_cfg) as u64)) & ((2 as u64)))) != 0 {
                val0 = cam_io_r(((((*(path_data)).mem_base) as *mut u8).wrapping_offset((offset0) as isize) as *mut core::ffi::c_void));
                val1 = cam_io_r(((((*(path_data)).mem_base) as *mut u8).wrapping_offset((offset1) as isize) as *mut core::ffi::c_void));
                { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_top_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1912 as i32), ((b"SFE:%d HBI: 0x%x VBI: 0x%x NEQ_HBI: %s HBI_MIN_ERR: %s\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, ((val0) & ((((16383 as i32)) as u32))), val1, (if (((val0) & ((((16384 as i32)) as u32)))) != 0 { ((b"TRUE\0".as_ptr()) as *mut u8) } else { ((b"FALSE\0".as_ptr()) as *mut u8) }), (if (((val0) & ((((32768 as i32)) as u32)))) != 0 { ((b"TRUE\0".as_ptr()) as *mut u8) } else { ((b"FALSE\0".as_ptr()) as *mut u8) }));
 };
            }
            if ((((((*(top_priv)).sfe_debug_cfg) as u64)) & ((4 as u64)))) != 0 {
                cam_sfe_top_sel_frame_counter((*(res)).res_id, (((&raw mut (frame_cnt))) as *mut u32), ((1 as i32)) != 0, path_data);
            }
            cam_sfe_top_dump_perf_counters(((b"SOF\0".as_ptr()) as *const u8), (((((&raw mut (*(res)).res_name)) as *mut u8)) as *const u8), top_priv);
        }
        if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((*((*(path_data)).path_reg_data)).eof_irq_mask))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1928 as i32), ((b"SFE:%d Received %s EOF\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
            cam_sfe_top_dump_perf_counters(((b"EOF\0".as_ptr()) as *const u8), (((((&raw mut (*(res)).res_name)) as *mut u8)) as *const u8), top_priv);
        }
        ret = (0 as u32);
    }
    cam_sfe_top_put_evt_payload(top_priv, (((&raw mut (payload))) as *mut *mut cam_sfe_top_irq_evt_payload));
    return ((ret) as i32);
}

// source line 1940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_start(mut r#priv: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut val: u32 = (0 as u32);
    let mut diag_cfg: u32 = (0 as u32);
    let mut debug_cfg_enabled: bool = ((0 as i32)) != 0;
    let mut top_priv: *mut cam_sfe_top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
    let mut sfe_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut path_data: *mut cam_sfe_path_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_path_data);
    let mut error_mask: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut sof_eof_mask: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut core_cfg: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    if (((!(!(r#priv).is_null()))) || ((!(!(start_args).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (1955 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((r#priv) as *mut cam_sfe_top_priv);
    sfe_res = ((start_args) as *mut cam_isp_resource_node);
    hw_info = (((*((*(sfe_res)).hw_intf)).hw_priv) as *mut cam_hw_info);
    if (!(!(hw_info).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (1964 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    if (((*(hw_info)).hw_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (1970 as i32), ((b"SFE HW [%u] not powered up\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index);
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    path_data = (((*(sfe_res)).res_priv) as *mut cam_sfe_path_data);
    rc = cam_sfe_top_apply_clock_start_stop(top_priv);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (1979 as i32), ((b"SFE:%d Failed in applying start clock rc:%d\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, rc);
 };
        return rc;
    }
    rc = cam_sfe_top_apply_bw_start_stop(top_priv);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (1986 as i32), ((b"SFE:%d Failed in applying start bw rc:%d\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, rc);
 };
        return rc;
    }
    core_cfg = cam_io_r_mb(((((*(path_data)).mem_base) as *mut u8).wrapping_offset(((*((*(path_data)).common_reg)).core_cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (1995 as i32), ((b"SFE HW [%u] core_cfg: 0x%x\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, core_cfg);
 };
}
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(path_data)).common_reg)).num_sfe_mode))) { break '__kf_loop_1; }
            if ((((((*((*((*(path_data)).common_reg)).sfe_mode).wrapping_offset((i) as isize))).value) as u32)) == (core_cfg)) {
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (2002 as i32), ((b"SFE HW [%u] : [%s]\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, ((*((*((*(path_data)).common_reg)).sfe_mode).wrapping_offset((i) as isize))).desc);
 };
}
 };
                break '__kf_loop_1;
            }
        }
    }
    if (!(((*(top_priv)).start_stop_cnt) != 0)) {
        cam_io_w((*((*(path_data)).common_reg_data)).top_debug_cfg_en, ((((*(path_data)).mem_base) as *mut u8).wrapping_offset(((*((*(path_data)).common_reg)).top_debug_cfg) as isize) as *mut core::ffi::c_void));
        if ((*((*(path_data)).common_reg)).top_cc_test_bus_supported) != 0 {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*((*(top_priv)).hw_info)).num_of_testbus))) { break '__kf_loop_2; }
                    if ((((((*(top_priv)).sfe_debug_cfg) & (((*((((&raw mut (*((*(top_priv)).hw_info)).test_bus_info)) as *mut cam_sfe_testbus_info)).wrapping_offset((i) as isize))).debugfs_val))) != 0) || ((((((*((((&raw mut (*((*(top_priv)).hw_info)).test_bus_info)) as *mut cam_sfe_testbus_info)).wrapping_offset((i) as isize))).enable) as i32)) != 0)) {
                        (*(top_priv)).cc_testbus_sel_cfg = ((*((((&raw mut (*((*(top_priv)).hw_info)).test_bus_info)) as *mut cam_sfe_testbus_info)).wrapping_offset((i) as isize))).value;
                        break '__kf_loop_2;
                    }
                }
            }
            if ((*(top_priv)).cc_testbus_sel_cfg) != 0 {
                cam_io_w((*(top_priv)).cc_testbus_sel_cfg, ((((*(path_data)).mem_base) as *mut u8).wrapping_offset(((*((*(path_data)).common_reg)).top_cc_test_bus_ctrl) as isize) as *mut core::ffi::c_void));
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(((*(top_priv)).common_data).common_reg)).num_perf_counters))) { break '__kf_loop_3; }
                if (!((((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_sfe_top_perf_counter_cfg)).wrapping_offset((i) as isize))).perf_counter_val) != 0)) {
                    continue '__kf_loop_3;
                }
                ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_sfe_top_perf_counter_cfg)).wrapping_offset((i) as isize))).dump_counter = ((1 as i32)) != 0;
                cam_io_w_mb(((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_sfe_top_perf_counter_cfg)).wrapping_offset((i) as isize))).perf_counter_val, ((((*(path_data)).mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*((*(path_data)).common_reg)).perf_count_reg)) as *mut cam_sfe_top_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_count_cfg) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (2043 as i32), ((b"SFE [%u] perf_count_%d: 0x%x\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, ((i).wrapping_add((((1 as i32)) as u32))), ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_sfe_top_perf_counter_cfg)).wrapping_offset((i) as isize))).perf_counter_val);
 };
}
 };
            }
        }
    }
    if ((((((*(top_priv)).sfe_debug_cfg) as u64)) & ((2 as u64)))) != 0 {
        if ((((*(top_priv)).sensor_sel_diag_cfg) != 0) && ((((*(top_priv)).sensor_sel_diag_cfg) < ((((6 as i32)) as u32))))) {
            { let __old = val; let __nv = (__old | ((((*(top_priv)).sensor_sel_diag_cfg) << (((*((*(path_data)).common_reg_data)).sensor_sel_shift) as u32)))); val = __nv; __nv };
        }
        debug_cfg_enabled = ((1 as i32)) != 0;
    }
    if ((((((*(top_priv)).sfe_debug_cfg) as u64)) & ((4 as u64)))) != 0 {
        cam_sfe_top_sel_frame_counter((*(sfe_res)).res_id, (((&raw mut (val))) as *mut u32), ((0 as i32)) != 0, path_data);
        debug_cfg_enabled = ((1 as i32)) != 0;
    }
    if debug_cfg_enabled {
        diag_cfg = cam_io_r(((((*(path_data)).mem_base) as *mut u8).wrapping_offset(((*((*(path_data)).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
        { let __old = diag_cfg; let __nv = (__old | (val)); diag_cfg = __nv; __nv };
        { let __old = diag_cfg; let __nv = (__old | ((*((*(path_data)).common_reg_data)).enable_diagnostic_hw)); diag_cfg = __nv; __nv };
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (2069 as i32), ((b"Diag config 0x%x\0".as_ptr()) as *const u8), diag_cfg);
 };
}
 };
        cam_io_w(diag_cfg, ((((*(path_data)).mem_base) as *mut u8).wrapping_offset(((*((*(path_data)).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
    }
    (*((((&raw mut (error_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(path_data)).common_reg_data)).error_irq_mask;
    if (!(((*(top_priv)).error_irq_handle) != 0)) {
        (*(top_priv)).error_irq_handle = cam_irq_controller_subscribe_irq(((((*(top_priv)).common_data).sfe_irq_controller) as *mut core::ffi::c_void), (0 as u32), (((&raw mut (error_mask))) as *mut u32), ((top_priv) as *mut core::ffi::c_void), Some(cam_sfe_top_handle_err_irq_top_half), Some(cam_sfe_top_handle_err_irq_bottom_half), (*(sfe_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(top_priv)).error_irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (2090 as i32), ((b"Failed to subscribe Top IRQ\0".as_ptr()) as *const u8));
 };
            (*(top_priv)).error_irq_handle = (0 as i32);
            return ((14 as i32)).wrapping_neg();
        }
    }
    { let __lp = ((&raw mut (*(top_priv)).sfe_debug_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    if ((((((((*(top_priv)).sfe_debug_cfg) as u64)) & ((1 as u64)))) != 0) || ((((debug_cfg_enabled) as i32)) != 0)) {
        if (!(((*(path_data)).sof_eof_handle) != 0)) {
            (*((((&raw mut (sof_eof_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(path_data)).path_reg_data)).subscribe_irq_mask;
            (*(path_data)).sof_eof_handle = cam_irq_controller_subscribe_irq(((((*(top_priv)).common_data).sfe_irq_controller) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((&raw mut (sof_eof_mask))) as *mut u32), ((sfe_res) as *mut core::ffi::c_void), Some(cam_sfe_top_handle_irq_top_half), Some(cam_sfe_top_handle_irq_bottom_half), (*(sfe_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(path_data)).sof_eof_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_start\0".as_ptr()) as *const u8), (2118 as i32), ((b"Failed to subscribe SOF/EOF IRQ\0".as_ptr()) as *const u8));
 };
                (*(path_data)).sof_eof_handle = (0 as i32);
                return ((14 as i32)).wrapping_neg();
            }
        }
    }
    (*(sfe_res)).res_state = (((4 as i32)) as u32);
    { let __lp = ((&raw mut (*(top_priv)).start_stop_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 2130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_stop(mut r#priv: *mut core::ffi::c_void, mut stop_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut debug_cfg_disable: bool = ((0 as i32)) != 0;
    let mut val: u32 = (0 as u32);
    let mut diag_cfg: u32 = (0 as u32);
    let mut top_priv: *mut cam_sfe_top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
    let mut sfe_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_data: *mut cam_sfe_path_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_path_data);
    if (((!(!(r#priv).is_null()))) || ((!(!(stop_args).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_stop\0".as_ptr()) as *const u8), (2141 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((r#priv) as *mut cam_sfe_top_priv);
    sfe_res = ((stop_args) as *mut cam_isp_resource_node);
    path_data = (((*(sfe_res)).res_priv) as *mut cam_sfe_path_data);
    if (((((*(sfe_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(sfe_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    (*(sfe_res)).res_state = (((2 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(sfe_res)).res_id)) {
                if (!((*(top_priv)).skip_clk_data_rst)) {
                    (*((((&raw mut (*(top_priv)).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
                }
                memset((((((((((&raw mut (*(top_priv)).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (0 as i32), (608u64));
                (*((((&raw mut (*(top_priv)).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                break '__kf_loop_1;
            }
        }
    }
    if (((*(path_data)).sof_eof_handle) > ((0 as i32))) {
        cam_irq_controller_unsubscribe_irq(((((*(top_priv)).common_data).sfe_irq_controller) as *mut core::ffi::c_void), (((*(path_data)).sof_eof_handle) as u32));
        (*(path_data)).sof_eof_handle = (0 as i32);
    }
    if ((((((*(top_priv)).sfe_debug_cfg) as u64)) & ((4 as u64)))) != 0 {
        cam_sfe_top_sel_frame_counter((*(sfe_res)).res_id, (((&raw mut (val))) as *mut u32), ((0 as i32)) != 0, path_data);
        debug_cfg_disable = ((1 as i32)) != 0;
    }
    if ((*(top_priv)).start_stop_cnt) != 0 {
        { let __lp = ((&raw mut (*(top_priv)).start_stop_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    if (((!(((*(top_priv)).start_stop_cnt) != 0))) && (((((((((*(top_priv)).sfe_debug_cfg) as u64)) & ((4 as u64)))) != 0) || (((((((*(top_priv)).sfe_debug_cfg) as u64)) & ((2 as u64)))) != 0)))) {
        { let __old = val; let __nv = (__old | ((*((*(path_data)).common_reg_data)).enable_diagnostic_hw)); val = __nv; __nv };
        debug_cfg_disable = ((1 as i32)) != 0;
    }
    if debug_cfg_disable {
        diag_cfg = cam_io_r(((((*(path_data)).mem_base) as *mut u8).wrapping_offset(((*((*(path_data)).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
        { let __old = diag_cfg; let __nv = (__old & ((!(val)))); diag_cfg = __nv; __nv };
        cam_io_w(diag_cfg, ((((*(path_data)).mem_base) as *mut u8).wrapping_offset(((*((*(path_data)).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
    }
    if (!(((*(top_priv)).start_stop_cnt) != 0)) {
        if (!((*(top_priv)).skip_clk_data_rst)) {
            (*(top_priv)).applied_clk_rate = (0 as u64);
        }
        if (((*(top_priv)).error_irq_handle) > ((0 as i32))) {
            cam_irq_controller_unsubscribe_irq(((((*(top_priv)).common_data).sfe_irq_controller) as *mut core::ffi::c_void), (((*(top_priv)).error_irq_handle) as u32));
            (*(top_priv)).error_irq_handle = (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(((*(top_priv)).common_data).common_reg)).num_perf_counters))) { break '__kf_loop_2; }
                if ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_sfe_top_perf_counter_cfg)).wrapping_offset((i) as isize))).dump_counter {
                    cam_io_w_mb((0 as u32), ((((*(path_data)).mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*((*(path_data)).common_reg)).perf_count_reg)) as *mut cam_sfe_top_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_count_cfg) as isize) as *mut core::ffi::c_void));
                }
                ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_sfe_top_perf_counter_cfg)).wrapping_offset((i) as isize))).dump_counter = ((0 as i32)) != 0;
            }
        }
    }
    return (0 as i32);
}

// source line 2228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_init_hw(mut r#priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_sfe_top_priv = ((r#priv) as *mut cam_sfe_top_priv);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(r#priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_init_hw\0".as_ptr()) as *const u8), (2234 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(((*(top_priv)).common_data).soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_init_hw\0".as_ptr()) as *const u8), (2242 as i32), ((b"SFE:%d hw-version:0x%x\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((*((*(top_priv)).hw_info)).common_reg)).hw_version) as isize) as *mut core::ffi::c_void)));
 };
}
 };
    return (0 as i32);
}

// source line 2247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_init(mut hw_version: u32, mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut top_hw_info: *mut core::ffi::c_void, mut sfe_irq_controller: *mut core::ffi::c_void, mut sfe_top_ptr: *mut *mut cam_sfe_top) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut top_priv: *mut cam_sfe_top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
    let mut path_data: *mut cam_sfe_path_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_path_data);
    let mut sfe_top: *mut cam_sfe_top = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top);
    let mut sfe_top_hw_info: *mut cam_sfe_top_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_hw_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_free_sfe_top: {
            '__lbl_free_top_priv: {
                '__lbl_deinit_resources: {
                    rc = (0 as i32);
                    top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
                    path_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_path_data);
                    sfe_top_hw_info = ((top_hw_info) as *mut cam_sfe_top_hw_info);
                    sfe_top = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2262 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sfe_top);
                    if (!(!(sfe_top).is_null())) {
                        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2264 as i32), ((b"Error, Failed to alloc for sfe_top\0".as_ptr()) as *const u8));
 };
}
 };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    top_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32328u64), (3264 as u32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2270 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((32328u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((32328u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sfe_top_priv);
                    if (!(!(top_priv).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_sfe_top;
                    }
                    (*(sfe_top)).top_priv = ((top_priv) as *mut core::ffi::c_void);
                    ((*(top_priv)).common_data).sfe_irq_controller = ((sfe_irq_controller) as *mut cam_irq_controller);
                    if (((*(sfe_top_hw_info)).num_inputs) > ((((6 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2282 as i32), ((b"Invalid number of input resources: %d max: %d\0".as_ptr()) as *const u8), (*(sfe_top_hw_info)).num_inputs, (6 as i32));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_top_priv;
                    }
                    (*(top_priv)).num_in_ports = (*(sfe_top_hw_info)).num_inputs;
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2291 as i32), ((b"Initializing SFE [%u] top with hw_version: 0x%x\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, hw_version);
 };
}
 };
                    {
                        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((((i) as u32)) < ((*(top_priv)).num_in_ports))) && (((j) < ((5 as i32)))))) { break '__kf_loop_1; }
                            ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_type = (((10 as i32)) as u32);
                            ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).hw_intf = hw_intf;
                            ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (((1 as i32)) as u32);
                            (*((((&raw mut (*(top_priv)).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
                            if (((*((((&raw mut (*(sfe_top_hw_info)).input_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((16 as i32)) as u32))) {
                                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (0 as u32);
                                path_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((72u64), (3264 as u32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2307 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_sfe_path_data);
                                if (!(!(path_data).is_null())) {
                                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2311 as i32), ((b"Failed to alloc SFE [%u] pix data\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
}
 };
                                    break '__lbl_deinit_resources;
                                }
                                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv = ((path_data) as *mut core::ffi::c_void);
                                (*(path_data)).mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
                                (*(path_data)).path_reg_data = (*(sfe_top_hw_info)).pix_reg_data;
                                (*(path_data)).common_reg = (*(sfe_top_hw_info)).common_reg;
                                (*(path_data)).common_reg_data = (*(sfe_top_hw_info)).common_reg_data;
                                (*(path_data)).modules_reg = (*(sfe_top_hw_info)).modules_hw_info;
                                (*(path_data)).top_priv = top_priv;
                                (*(path_data)).hw_intf = hw_intf;
                                (*(path_data)).soc_info = soc_info;
                                scnprintf((((&raw mut ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"PIX\0".as_ptr()) as *const u8));
                            } else {
                                if (((*((((&raw mut (*(sfe_top_hw_info)).input_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((4096 as i32)) as u32))) {
                                    ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (((((1 as i32)).wrapping_add(j))) as u32);
                                    path_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((72u64), (3264 as u32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2335 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } })) as *mut cam_sfe_path_data);
                                    if (!(!(path_data).is_null())) {
                                        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2340 as i32), ((b"Failed to alloc SFE [%u] rdi data res_id: %u\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, (((1 as i32)).wrapping_add(j)));
 };
}
 };
                                        break '__lbl_deinit_resources;
                                    }
                                    scnprintf((((&raw mut ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"RDI%d\0".as_ptr()) as *const u8), j);
                                    ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv = ((path_data) as *mut core::ffi::c_void);
                                    (*(path_data)).mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
                                    (*(path_data)).hw_intf = hw_intf;
                                    (*(path_data)).common_reg = (*(sfe_top_hw_info)).common_reg;
                                    (*(path_data)).common_reg_data = (*(sfe_top_hw_info)).common_reg_data;
                                    (*(path_data)).modules_reg = (*(sfe_top_hw_info)).modules_hw_info;
                                    (*(path_data)).soc_info = soc_info;
                                    (*(path_data)).top_priv = top_priv;
                                    (*(path_data)).path_reg_data = (*((((&raw mut (*(sfe_top_hw_info)).rdi_reg_data)) as *mut *mut cam_sfe_path_common_reg_data)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize));
                                } else {
                                    { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_top_init\0".as_ptr()) as *const u8), (2363 as i32), ((b"Invalid SFE input type: %u\0".as_ptr()) as *const u8), (*((((&raw mut (*(sfe_top_hw_info)).input_type)) as *mut u32)).wrapping_offset((i) as isize)));
 };
                                }
                            }
                        }
                    }
                    ((*(top_priv)).common_data).soc_info = soc_info;
                    ((*(top_priv)).common_data).hw_intf = hw_intf;
                    ((*(top_priv)).common_data).common_reg = (*(sfe_top_hw_info)).common_reg;
                    ((*(top_priv)).common_data).common_reg_data = (*(sfe_top_hw_info)).common_reg_data;
                    (*(top_priv)).hw_info = sfe_top_hw_info;
                    (*(top_priv)).wr_client_desc = (*(sfe_top_hw_info)).wr_client_desc;
                    (*(top_priv)).num_clc_module = (*(sfe_top_hw_info)).num_clc_module;
                    (*(top_priv)).clc_dbg_mod_info = (*(sfe_top_hw_info)).clc_dbg_mod_info;
                    (*(top_priv)).sfe_debug_cfg = (0 as u32);
                    (*(top_priv)).cc_testbus_sel_cfg = (0 as u32);
                    ((*(sfe_top)).hw_ops).process_cmd = Some(cam_sfe_top_process_cmd);
                    ((*(sfe_top)).hw_ops).start = Some(cam_sfe_top_start);
                    ((*(sfe_top)).hw_ops).stop = Some(cam_sfe_top_stop);
                    ((*(sfe_top)).hw_ops).reserve = Some(cam_sfe_top_reserve);
                    ((*(sfe_top)).hw_ops).release = Some(cam_sfe_top_release);
                    ((*(sfe_top)).hw_ops).init = Some(cam_sfe_top_init_hw);
                    {
                        spinlock_check((((&raw mut (*(top_priv)).spin_lock)) as *mut spinlock));
                        (*((((&raw mut (*(top_priv)).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                    }
                    INIT_LIST_HEAD((((&raw mut ((*(top_priv)).common_data).free_payload_list)) as *mut list_head));
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((256 as i32)))) { break '__kf_loop_2; }
                            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(top_priv)).common_data).evt_payload)) as *mut cam_sfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                            list_add_tail((((&raw mut ((*((((&raw mut ((*(top_priv)).common_data).evt_payload)) as *mut cam_sfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut ((*(top_priv)).common_data).free_payload_list)) as *mut list_head));
                        }
                    }
                    (*(sfe_top_ptr)) = sfe_top;
                    return rc;
                } // label: deinit_resources
                {
                    { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
                        ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
                        ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
                        ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).process_cmd = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, u32, *mut core::ffi::c_void, u32) -> i32>::None);
                        ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
                        ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
                        if (!(!(((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv).is_null())) {
                            continue '__kf_loop_3;
                        }
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv) as *const core::ffi::c_void)); } } else { { kvfree(((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv) as *const core::ffi::c_void)); } });
                        ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                        ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (0 as u32);
                    }
                }
            } // label: free_top_priv
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(sfe_top)).top_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(sfe_top)).top_priv) as *const core::ffi::c_void)); } });
            (*(sfe_top)).top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } // label: free_sfe_top
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sfe_top) as *const core::ffi::c_void)); } } else { { kvfree(((sfe_top) as *const core::ffi::c_void)); } });
    } // label: end
    (*(sfe_top_ptr)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top);
    return rc;
    0 as i32
}

// source line 2424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_top_deinit(mut hw_version: u32, mut sfe_top_ptr: *mut *mut cam_sfe_top) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut sfe_top: *mut cam_sfe_top = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top);
    let mut top_priv: *mut cam_sfe_top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top_priv);
    '__lbl_free_sfe_top: {
        rc = (0 as i32);
        if (!(!(sfe_top_ptr).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_deinit\0".as_ptr()) as *const u8), (2434 as i32), ((b"Error Invalid input\0".as_ptr()) as *const u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        sfe_top = (*(sfe_top_ptr));
        if (!(!(sfe_top).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_deinit\0".as_ptr()) as *const u8), (2440 as i32), ((b"Error sfe top NULL\0".as_ptr()) as *const u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        top_priv = (((*(sfe_top)).top_priv) as *mut cam_sfe_top_priv);
        if (!(!(top_priv).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_deinit\0".as_ptr()) as *const u8), (2446 as i32), ((b"Error sfe top priv NULL\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_free_sfe_top;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_top_deinit\0".as_ptr()) as *const u8), (2454 as i32), ((b"Deinit SFE [%u] top with hw_version 0x%x\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, hw_version);
 };
}
 };
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(top_priv)).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        INIT_LIST_HEAD((((&raw mut ((*(top_priv)).common_data).free_payload_list)) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
                INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(top_priv)).common_data).evt_payload)) as *mut cam_sfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(top_priv)).spin_lock)) as *mut spinlock), flags);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (0 as u32);
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).process_cmd = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, u32, *mut core::ffi::c_void, u32) -> i32>::None);
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
                if (!(!(((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv).is_null())) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_top_deinit\0".as_ptr()) as *const u8), (2474 as i32), ((b"Error res_priv is NULL\0".as_ptr()) as *const u8));
 };
                    continue '__kf_loop_2;
                }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv) as *const core::ffi::c_void)); } } else { { kvfree(((((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv) as *const core::ffi::c_void)); } });
                ((*((((&raw mut (*(top_priv)).in_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(sfe_top)).top_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(sfe_top)).top_priv) as *const core::ffi::c_void)); } });
    } // label: free_sfe_top
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sfe_top) as *const core::ffi::c_void)); } } else { { kvfree(((sfe_top) as *const core::ffi::c_void)); } });
    (*(sfe_top_ptr)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_top);
    return rc;
    0 as i32
}

