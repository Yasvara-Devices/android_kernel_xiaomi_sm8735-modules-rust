// ===========================================================================
// LAYER 1: Module Core Logic — tpg_hw_v_1_4
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_tpg/tpg_hw/tpg_hw_v_1_4/tpg_hw_v_1_4.c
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
    pub static tpg_1_4_xcfa_test: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(tpg_1_4_xcfa_test_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
    pub static tpg_1_4_shdr_overlap_test: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(tpg_1_4_shdr_overlap_test_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
    pub static tpg_1_4_shdr_offset_num_batch: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(tpg_1_4_shdr_offset_num_batch_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
    pub static tpg_1_4_shdr_line_offset0: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(tpg_1_4_shdr_line_offset0_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
    pub static tpg_1_4_shdr_line_offset1: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(tpg_1_4_shdr_line_offset1_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
}
use __globals::tpg_1_4_xcfa_test;
use __globals::tpg_1_4_shdr_overlap_test;
use __globals::tpg_1_4_shdr_offset_num_batch;
use __globals::tpg_1_4_shdr_line_offset0;
use __globals::tpg_1_4_shdr_line_offset1;

// source line 29
unsafe extern "C" fn get_tpg_vc_dt_pattern_id(mut vc_dt_pattern: u32) -> i32 {
    match ((vc_dt_pattern) as i128) {
        0 | 6 | 1 => '__kf_sw_1: {
            return (0 as i32);
        },
        2 => '__kf_sw_1: {
            return (1 as i32);
        },
        3 => '__kf_sw_1: {
            return (2 as i32);
        },
        4 => '__kf_sw_1: {
            return (3 as i32);
        },
        5 => '__kf_sw_1: {
            return (4 as i32);
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 49
unsafe extern "C" fn get_tpg_encode_format(mut sw_encode_format: i32) -> i32 {
    match ((sw_encode_format) as i128) {
        8 => '__kf_sw_1: {
            return (1 as i32);
        },
        10 => '__kf_sw_1: {
            return (2 as i32);
        },
        12 => '__kf_sw_1: {
            return (3 as i32);
        },
        14 => '__kf_sw_1: {
            return (4 as i32);
        },
        16 => '__kf_sw_1: {
            return (5 as i32);
        },
        _ => {}
    }
    return (1 as i32);
}

// source line 72
unsafe extern "C" fn get_tpg_payload_mode(mut pattern: u32) -> i32 {
    match ((pattern) as i128) {
        0 | 1 | 4 => '__kf_sw_1: {
            return (8 as i32);
        },
        2 | 3 => '__kf_sw_1: {
            return (4 as i32);
        },
        5 => '__kf_sw_1: {
            return (1 as i32);
        },
        6 => '__kf_sw_1: {
            return (5 as i32);
        },
        _ => '__kf_sw_1: {
            return (8 as i32);
        },
    }
    return (8 as i32);
}

// source line 104
unsafe extern "C" fn configure_xcfa_array(mut hw: *mut tpg_hw, mut config: i32) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_4_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_ver_1_4_reg_offset);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_xcfa_array\0".as_ptr()) as *const u8), (110 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_reg = (((*((*(hw)).hw_info)).hw_data) as *mut cam_tpg_ver_1_4_reg_offset);
    soc_info = (*(hw)).soc_info;
    match ((config) as i128) {
        1 => '__kf_sw_1: {
            cam_io_w_mb((((7798929 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color0) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((7798809 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color1) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cam_io_w_mb((((84236890 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color0) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            cam_io_w_mb((((88081728 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color0) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((177538368 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color1) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((177539733 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color2) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            cam_io_w_mb((((1426085120 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color0) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((1426085120 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color1) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((2857740885 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color2) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((2857740885 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color3) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 152
unsafe extern "C" fn configure_global_configs(mut hw: *mut tpg_hw, mut num_vcs: i32, mut configs: *mut tpg_global_config_t) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut phy_type: u32 = (0 as u32);
    let mut timeout_multiplier: u32 = ((((1 as i32)).wrapping_neg()) as u32);
    let mut rc: i32 = (0 as i32);
    let mut wait_jiffies: u64 = (0 as u64);
    let mut rem_jiffies: u64 = (0 as u64);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_4_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_ver_1_4_reg_offset);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (166 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_reg = (((*((*(hw)).hw_info)).hw_data) as *mut cam_tpg_ver_1_4_reg_offset);
    soc_info = (*(hw)).soc_info;
    if ((core::ptr::read_unaligned(((&raw mut (*(configs)).phy_type)) as *const u32)) == ((((2 as i32)) as u32))) {
        phy_type = (((1 as i32)) as u32);
    }
    if ((num_vcs) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (177 as i32), ((b"invalid vc count\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    val = (((((((1 as i32)) << (((*(tpg_reg)).rup_done_mask_vec_shift) as u32))) | ((((1 as i32)) << (((*(tpg_reg)).tpg_done_mask_vec_shift) as u32))))) as u32);
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_irq_mask) as isize) as *mut core::ffi::c_void));
    val = ((((((((((((((num_vcs).wrapping_sub((1 as i32)))) << (((*(tpg_reg)).num_active_vc_shift) as u32))) | (((((((core::ptr::read_unaligned(((&raw mut (*(configs)).lane_count)) as *const u8)) as i32)).wrapping_sub((1 as i32)))) << (((*(tpg_reg)).num_active_lanes_shift) as u32))))) | (((get_tpg_vc_dt_pattern_id(core::ptr::read_unaligned(((&raw mut (*(configs)).interleaving_format)) as *const u32))) << (((*(tpg_reg)).vc_dt_pattern_id_shift) as u32))))) as u32)) | (((phy_type) << (((*(tpg_reg)).phy_sel_shift) as u32))))) | ((((((*(tpg_reg)).async_mode_min_hbi) << (((*(tpg_reg)).async_mode_min_hbi_shift) as u32))) as u32)));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (196 as i32), ((b"tpg[%d] tpg_ctrl=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
}
 };
    val = (((((1 as i32)) << (((*(tpg_reg)).test_en_cmd_shift) as u32))) as u32);
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl_cmd) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (201 as i32), ((b"tpg[%d] tpg_ctrl_cmd=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
}
 };
    if ((*(hw)).settings_update) != 0 {
        cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl_cmd) as isize) as *mut core::ffi::c_void));
        if cam_presil_mode_enabled() {
            timeout_multiplier = (((5 as i32)) as u32);
        } else {
            timeout_multiplier = (((1 as i32)) as u32);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (209 as i32), ((b"wait for TPG done and RUP done Interrupt\0".as_ptr()) as *const u8));
 };
}
 };
        wait_jiffies = ((msecs_to_jiffies((((100 as i32)) as u32))).wrapping_mul(((timeout_multiplier) as u64)));
        reinit_completion((((&raw mut (*(hw)).complete_rup)) as *mut completion));
        rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(hw)).complete_rup)) as *mut completion), wait_jiffies);
        if (rem_jiffies) != 0 {
            val = (((((1 as i32)) << (((*(tpg_reg)).test_en_cmd_shift) as u32))) as u32);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl_cmd) as isize) as *mut core::ffi::c_void));
            (*(hw)).settings_update = (0 as u32);
        } else {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_global_configs\0".as_ptr()) as *const u8), (220 as i32), ((b"TPG[%d] hw timeout %llu\0".as_ptr()) as *const u8), (*(hw)).hw_idx, rem_jiffies);
 };
            rc = ((16 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 228
unsafe extern "C" fn get_pixel_coordinate(mut cfa_pattern_start_index: i32, mut cfa_pattern_end_index: i32, mut val: *mut u32, mut configs: *mut tpg_stream_config_v3_t) -> i32 {
    let mut shift: u32 = (0 as u32);
    let mut idx: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    (*(val)) = (0 as u32);
    {
        i = cfa_pattern_start_index;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cfa_pattern_end_index))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(configs)).cfa_info)) as *mut tpg_cfa_information_t)).pattern_width)) as *const u32)))) { break '__kf_loop_2; }
                    shift = ((((((((i).wrapping_mul((8 as i32)))).wrapping_add(j))).wrapping_mul((2 as i32)))) as u32);
                    idx = ((((((((i) as u32)).wrapping_mul(core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(configs)).cfa_info)) as *mut tpg_cfa_information_t)).pattern_height)) as *const u32)))).wrapping_add(((j) as u32)))) as i32);
                    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(((&raw mut (*(configs)).cfa_info)) as *mut tpg_cfa_information_t)).pixel_coordinate)) as *mut tpg_pixel_coordinate_t)).wrapping_offset((idx) as isize))).pixel_type)) as *const u32)) << ((shift) as u32)))); *__lp = __nv; __nv };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 250
unsafe extern "C" fn configure_xcfa_array_v3(mut hw: *mut tpg_hw, mut configs: *mut tpg_stream_config_v3_t) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_4_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_ver_1_4_reg_offset);
    let mut val: u32 = (0 as u32);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_xcfa_array_v3\0".as_ptr()) as *const u8), (259 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_reg = (((*((*(hw)).hw_info)).hw_data) as *mut cam_tpg_ver_1_4_reg_offset);
    soc_info = (*(hw)).soc_info;
    match ((core::ptr::read_unaligned(((&raw mut (*(configs)).xcfa_type)) as *const u32)) as i128) {
        4 => '__kf_sw_1: {
            get_pixel_coordinate((0 as i32), (2 as i32), (((&raw mut (val))) as *mut u32), configs);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color0) as isize) as *mut core::ffi::c_void));
            get_pixel_coordinate((2 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(configs)).cfa_info)) as *mut tpg_cfa_information_t)).pattern_height)) as *const u32)) as i32), (((&raw mut (val))) as *mut u32), configs);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color1) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            get_pixel_coordinate((0 as i32), (2 as i32), (((&raw mut (val))) as *mut u32), configs);
            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_xcfa_array_v3\0".as_ptr()) as *const u8), (277 as i32), ((b"val = 0x%x\0".as_ptr()) as *const u8), val);
 };
}
 };
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color0) as isize) as *mut core::ffi::c_void));
            get_pixel_coordinate((2 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(configs)).cfa_info)) as *mut tpg_cfa_information_t)).pattern_height)) as *const u32)) as i32), (((&raw mut (val))) as *mut u32), configs);
            { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_xcfa_array_v3\0".as_ptr()) as *const u8), (281 as i32), ((b"val = 0x%x\0".as_ptr()) as *const u8), val);
 };
}
 };
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color1) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            get_pixel_coordinate((0 as i32), (2 as i32), (((&raw mut (val))) as *mut u32), configs);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color0) as isize) as *mut core::ffi::c_void));
            get_pixel_coordinate((2 as i32), (4 as i32), (((&raw mut (val))) as *mut u32), configs);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color1) as isize) as *mut core::ffi::c_void));
            get_pixel_coordinate((4 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(configs)).cfa_info)) as *mut tpg_cfa_information_t)).pattern_height)) as *const u32)) as i32), (((&raw mut (val))) as *mut u32), configs);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color2) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            get_pixel_coordinate((0 as i32), (2 as i32), (((&raw mut (val))) as *mut u32), configs);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color0) as isize) as *mut core::ffi::c_void));
            get_pixel_coordinate((2 as i32), (4 as i32), (((&raw mut (val))) as *mut u32), configs);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color1) as isize) as *mut core::ffi::c_void));
            get_pixel_coordinate((4 as i32), (6 as i32), (((&raw mut (val))) as *mut u32), configs);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color2) as isize) as *mut core::ffi::c_void));
            get_pixel_coordinate((6 as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(configs)).cfa_info)) as *mut tpg_cfa_information_t)).pattern_height)) as *const u32)) as i32), (((&raw mut (val))) as *mut u32), configs);
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bar_cfa_color3) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 316
unsafe extern "C" fn configure_dt_v3(mut hw: *mut tpg_hw, mut vc_slot: u32, mut dt_slot: u32, mut stream: *mut tpg_stream_config_v3_t) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_4_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_ver_1_4_reg_offset);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_dt_v3\0".as_ptr()) as *const u8), (327 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_reg = (((*((*(hw)).hw_info)).hw_data) as *mut cam_tpg_ver_1_4_reg_offset);
    soc_info = (*(hw)).soc_info;
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt_v3\0".as_ptr()) as *const u8), (339 as i32), ((b"TPG[%d] slot(%d,%d) <= dt:%d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, ((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as i32));
 };
}
 };
    val = ((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).width)) as *const u32)) & ((((65535 as i32)) as u32)))) << (((*(tpg_reg)).frame_width_shift) as u32))) | (((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).height)) as *const u32)) & ((((((65535 as i32)) << (((*(tpg_reg)).frame_height_shift) as u32))) as u32)))));
    cam_io_w_mb(val, (((((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_dt_0_cfg_0) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((dt_slot).wrapping_mul((((12 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt_v3\0".as_ptr()) as *const u8), (348 as i32), ((b"TPG[%d] vc%d_dt%d_cfg_0=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, val);
 };
}
 };
    cam_io_w_mb(((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as u32), (((((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_dt_0_cfg_1) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((dt_slot).wrapping_mul((((12 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt_v3\0".as_ptr()) as *const u8), (356 as i32), ((b"TPG[%d] vc%d_dt%d_cfg_1=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, ((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as i32));
 };
}
 };
    val = ((((((((get_tpg_encode_format(((core::ptr::read_unaligned(((&raw mut (*(stream)).pixel_depth)) as *const u32)) as i32))) & ((15 as i32)))) << (((*(tpg_reg)).encode_format_shift) as u32))) | (((get_tpg_payload_mode(core::ptr::read_unaligned(((&raw mut (*(stream)).pattern_type)) as *const u32))) << (((*(tpg_reg)).pattern_shift) as u32))))) as u32);
    cam_io_w_mb(val, (((((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_dt_0_cfg_2) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((dt_slot).wrapping_mul((((12 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt_v3\0".as_ptr()) as *const u8), (366 as i32), ((b"TPG[%d] vc%d_dt%d_cfg_2=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, val);
 };
}
 };
    return (0 as i32);
}

// source line 371
unsafe extern "C" fn configure_dt(mut hw: *mut tpg_hw, mut vc_slot: u32, mut dt_slot: u32, mut stream: *mut tpg_stream_config_t) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_4_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_ver_1_4_reg_offset);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (383 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_reg = (((*((*(hw)).hw_info)).hw_data) as *mut cam_tpg_ver_1_4_reg_offset);
    soc_info = (*(hw)).soc_info;
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (395 as i32), ((b"TPG[%d] slot(%d,%d) <= dt:%d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, ((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as i32));
 };
}
 };
    val = ((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).width)) as *const u32)) & ((((65535 as i32)) as u32)))) << (((*(tpg_reg)).frame_width_shift) as u32))) | (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).stream_dimension)) as *mut stream_dimension)).height)) as *const u32)) & ((((65535 as i32)) as u32)))) << (((*(tpg_reg)).frame_height_shift) as u32))));
    cam_io_w_mb(val, (((((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_dt_0_cfg_0) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((dt_slot).wrapping_mul((((12 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (404 as i32), ((b"TPG[%d] vc%d_dt%d_cfg_0=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, val);
 };
}
 };
    cam_io_w_mb(((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as u32), (((((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_dt_0_cfg_1) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((dt_slot).wrapping_mul((((12 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (412 as i32), ((b"TPG[%d] vc%d_dt%d_cfg_1=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, ((core::ptr::read_unaligned(((&raw mut (*(stream)).dt)) as *const u16)) as i32));
 };
}
 };
    val = ((((((((get_tpg_encode_format(((core::ptr::read_unaligned(((&raw mut (*(stream)).pixel_depth)) as *const u8)) as i32))) & ((15 as i32)))) << (((*(tpg_reg)).encode_format_shift) as u32))) | (((get_tpg_payload_mode(core::ptr::read_unaligned(((&raw mut (*(stream)).pattern_type)) as *const u32))) << (((*(tpg_reg)).pattern_shift) as u32))))) as u32);
    cam_io_w_mb(val, (((((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_dt_0_cfg_2) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((dt_slot).wrapping_mul((((12 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_dt\0".as_ptr()) as *const u8), (422 as i32), ((b"TPG[%d] vc%d_dt%d_cfg_2=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, dt_slot, val);
 };
}
 };
    return (0 as i32);
}

// source line 427
unsafe extern "C" fn configure_vc_v3(mut hw: *mut tpg_hw, mut vc_slot: u32, mut num_dts: i32, mut stream: *mut tpg_stream_config_v3_t) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_4_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_ver_1_4_reg_offset);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_vc_v3\0".as_ptr()) as *const u8), (438 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_reg = (((*((*(hw)).hw_info)).hw_data) as *mut cam_tpg_ver_1_4_reg_offset);
    soc_info = (*(hw)).soc_info;
    if ((core::ptr::read_unaligned(((&raw mut (*(stream)).output_format)) as *const u32)) == ((((2 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(tpg_reg)).qcfa_en_shift) as u32))) as u32))); val = __nv; __nv };
    }
    if ((core::ptr::read_unaligned(((&raw mut (*(stream)).cb_mode)) as *const u32)) == ((((2 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(tpg_reg)).split_en_shift) as u32))) as u32))); val = __nv; __nv };
    }
    if ((core::ptr::read_unaligned(((&raw mut (*(stream)).cfa_info_exist)) as *const u32)) != ((0 as u32))) {
        { let __old = val; let __nv = (__old | (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).cfa_info)) as *mut tpg_cfa_information_t)).pattern_height)) as *const u32)).wrapping_sub((((1 as i32)) as u32)))) << (((*(tpg_reg)).size_y_shift) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(stream)).cfa_info)) as *mut tpg_cfa_information_t)).pattern_width)) as *const u32)).wrapping_sub((((1 as i32)) as u32)))) << (((*(tpg_reg)).size_x_shift) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(tpg_reg)).xcfa_en_shift) as u32))) as u32))); val = __nv; __nv };
        configure_xcfa_array_v3(hw, stream);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc_v3\0".as_ptr()) as *const u8), (458 as i32), ((b"TPG[%d] period: %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).rotate_period)) as *const u32));
 };
}
 };
    { let __old = val; let __nv = (__old | (((((core::ptr::read_unaligned(((&raw mut (*(stream)).rotate_period)) as *const u32)) & ((((63 as i32)) as u32)))) << (((*(tpg_reg)).rotate_period_shift) as u32)))); val = __nv; __nv };
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bars_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc_v3\0".as_ptr()) as *const u8), (465 as i32), ((b"TPG[%d] vc%d_color_bar_cfg=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    val = core::ptr::read_unaligned(((&raw mut (*(stream)).hbi)) as *const u32);
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_hbi_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc_v3\0".as_ptr()) as *const u8), (472 as i32), ((b"TPG[%d] vc%d_hbi_cfg=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    val = core::ptr::read_unaligned(((&raw mut (*(stream)).vbi)) as *const u32);
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_vbi_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc_v3\0".as_ptr()) as *const u8), (479 as i32), ((b"TPG[%d] vc%d_vbi_cgf=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    val = core::ptr::read_unaligned(((&raw mut (*(stream)).skip_pattern)) as *const u32);
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_throttle) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc_v3\0".as_ptr()) as *const u8), (486 as i32), ((b"TPG[%d] vc%d_vbi_cgf=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    cam_io_w_mb((((305419896 as i32)) as u32), ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_lfsr_seed) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    val = ((((((core::ptr::read_unaligned(((&raw mut (*(stream)).frame_count)) as *const u32)) << (((*(tpg_reg)).num_frames_shift) as u32))) | (((((((num_dts).wrapping_sub((1 as i32)))) << (((*(tpg_reg)).num_active_dt_shift) as u32))) as u32)))) | (((core::ptr::read_unaligned(((&raw mut (*(stream)).vc)) as *const u16)) as u32)));
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_cfg0) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc_v3\0".as_ptr()) as *const u8), (499 as i32), ((b"TPG[%d] vc%d_cfg0=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    if (((*((*(hw)).hw_info)).shdr_overlap) == ((1 as i32))) {
        cam_io_w_mb((((((*((*(hw)).hw_info)).shdr_overlap) << (((*(tpg_reg)).overlap_shdr_en_shift) as u32))) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl) as isize) as *mut core::ffi::c_void));
    }
    if (((((*((*(hw)).hw_info)).shdr_offset_num_batch) >= ((0 as i32)))) && (((vc_slot) > ((0 as u32))))) {
        val = (((((256 as i32)) << (((*(tpg_reg)).gain_shift) as u32))) as u32);
        { let __old = val; let __nv = (__old | ((((((*((*(hw)).hw_info)).shdr_offset_num_batch) << (((*(tpg_reg)).shdr_offset_num_batch_shift) as u32))) as u32))); val = __nv; __nv };
        cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc1_gain_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(((vc_slot).wrapping_sub((((1 as i32)) as u32)))))) as isize) as *mut core::ffi::c_void));
        val = ((((core::ptr::read_unaligned(((&raw mut (*(stream)).shdr_line_offset0)) as *const u32)).wrapping_mul(vc_slot))) << (((*(tpg_reg)).shdr_line_offset0_shift) as u32));
        { let __old = val; let __nv = (__old | (((((core::ptr::read_unaligned(((&raw mut (*(stream)).shdr_line_offset1)) as *const u32)).wrapping_mul(vc_slot))) << (((*(tpg_reg)).shdr_line_offset1_shift) as u32)))); val = __nv; __nv };
        cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc1_shdr_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(((vc_slot).wrapping_sub((((1 as i32)) as u32)))))) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc_v3\0".as_ptr()) as *const u8), (518 as i32), ((b"TPG[%d] vc%d_cfg0=0x%x shdr\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    }
    return (0 as i32);
}

// source line 524
unsafe extern "C" fn configure_vc(mut hw: *mut tpg_hw, mut vc_slot: u32, mut num_dts: i32, mut stream: *mut tpg_stream_config_t) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut tpg_reg: *mut cam_tpg_ver_1_4_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_ver_1_4_reg_offset);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (535 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_reg = (((*((*(hw)).hw_info)).hw_data) as *mut cam_tpg_ver_1_4_reg_offset);
    soc_info = (*(hw)).soc_info;
    if ((core::ptr::read_unaligned(((&raw mut (*(stream)).output_format)) as *const u32)) == ((((2 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(tpg_reg)).qcfa_en_shift) as u32))) as u32))); val = __nv; __nv };
    }
    if ((core::ptr::read_unaligned(((&raw mut (*(stream)).cb_mode)) as *const u32)) == ((((2 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(tpg_reg)).split_en_shift) as u32))) as u32))); val = __nv; __nv };
    }
    if ((core::ptr::read_unaligned(((&raw mut (*(stream)).xcfa_debug)) as *const u32)) > ((0 as u32))) {
        if ((core::ptr::read_unaligned(((&raw mut (*(stream)).xcfa_debug)) as *const u32)) == ((((1 as i32)) as u32))) {
            { let __old = val; let __nv = (__old | ((((((3 as i32)) << (((*(tpg_reg)).size_y_shift) as u32))) as u32))); val = __nv; __nv };
            { let __old = val; let __nv = (__old | ((((((3 as i32)) << (((*(tpg_reg)).size_x_shift) as u32))) as u32))); val = __nv; __nv };
        } else {
            { let __old = val; let __nv = (__old | (((((((core::ptr::read_unaligned(((&raw mut (*(stream)).xcfa_debug)) as *const u32)).wrapping_mul((((2 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) << (((*(tpg_reg)).size_y_shift) as u32)))); val = __nv; __nv };
            { let __old = val; let __nv = (__old | (((((((core::ptr::read_unaligned(((&raw mut (*(stream)).xcfa_debug)) as *const u32)).wrapping_mul((((2 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) << (((*(tpg_reg)).size_x_shift) as u32)))); val = __nv; __nv };
        }
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(tpg_reg)).xcfa_en_shift) as u32))) as u32))); val = __nv; __nv };
        configure_xcfa_array(hw, ((core::ptr::read_unaligned(((&raw mut (*(stream)).xcfa_debug)) as *const u32)) as i32));
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (559 as i32), ((b"xcfa_debug = %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(stream)).xcfa_debug)) as *const u32));
 };
}
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (562 as i32), ((b"TPG[%d] period: %d\0".as_ptr()) as *const u8), (*(hw)).hw_idx, core::ptr::read_unaligned(((&raw mut (*(stream)).rotate_period)) as *const u32));
 };
}
 };
    { let __old = val; let __nv = (__old | (((((core::ptr::read_unaligned(((&raw mut (*(stream)).rotate_period)) as *const u32)) & ((((63 as i32)) as u32)))) << (((*(tpg_reg)).rotate_period_shift) as u32)))); val = __nv; __nv };
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_color_bars_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (569 as i32), ((b"TPG[%d] vc%d_color_bar_cfg=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    val = core::ptr::read_unaligned(((&raw mut (*(stream)).hbi)) as *const u32);
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_hbi_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (576 as i32), ((b"TPG[%d] vc%d_hbi_cfg=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    val = core::ptr::read_unaligned(((&raw mut (*(stream)).vbi)) as *const u32);
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_vbi_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (583 as i32), ((b"TPG[%d] vc%d_vbi_cgf=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    val = core::ptr::read_unaligned(((&raw mut (*(stream)).skip_pattern)) as *const u32);
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_throttle) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (590 as i32), ((b"TPG[%d] vc%d_vbi_cgf=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    cam_io_w_mb((((305419896 as i32)) as u32), ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_lfsr_seed) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    val = ((((((core::ptr::read_unaligned(((&raw mut (*(stream)).frame_count)) as *const u32)) << (((*(tpg_reg)).num_frames_shift) as u32))) | (((((((num_dts).wrapping_sub((1 as i32)))) << (((*(tpg_reg)).num_active_dt_shift) as u32))) as u32)))) | (((core::ptr::read_unaligned(((&raw mut (*(stream)).vc)) as *const u16)) as u32)));
    cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc0_cfg0) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(vc_slot))) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (603 as i32), ((b"TPG[%d] vc%d_cfg0=0x%x\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    if (((*((*(hw)).hw_info)).shdr_overlap) == ((1 as i32))) {
        cam_io_w_mb((((((*((*(hw)).hw_info)).shdr_overlap) << (((*(tpg_reg)).overlap_shdr_en_shift) as u32))) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl) as isize) as *mut core::ffi::c_void));
    }
    if (((((*((*(hw)).hw_info)).shdr_offset_num_batch) >= ((0 as i32)))) && (((vc_slot) > ((0 as u32))))) {
        val = (((((256 as i32)) << (((*(tpg_reg)).gain_shift) as u32))) as u32);
        { let __old = val; let __nv = (__old | ((((((*((*(hw)).hw_info)).shdr_offset_num_batch) << (((*(tpg_reg)).shdr_offset_num_batch_shift) as u32))) as u32))); val = __nv; __nv };
        cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc1_gain_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(((vc_slot).wrapping_sub((((1 as i32)) as u32)))))) as isize) as *mut core::ffi::c_void));
        val = ((((core::ptr::read_unaligned(((&raw mut (*(stream)).shdr_line_offset0)) as *const u32)).wrapping_mul(vc_slot))) << (((*(tpg_reg)).shdr_line_offset0_shift) as u32));
        { let __old = val; let __nv = (__old | (((((core::ptr::read_unaligned(((&raw mut (*(stream)).shdr_line_offset1)) as *const u32)).wrapping_mul(vc_slot))) << (((*(tpg_reg)).shdr_line_offset1_shift) as u32)))); val = __nv; __nv };
        cam_io_w_mb(val, ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_vc1_shdr_cfg) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((96 as i32)) as u32)).wrapping_mul(((vc_slot).wrapping_sub((((1 as i32)) as u32)))))) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"configure_vc\0".as_ptr()) as *const u8), (622 as i32), ((b"TPG[%d] vc%d_cfg0=0x%x shdr\0".as_ptr()) as *const u8), (*(hw)).hw_idx, vc_slot, val);
 };
}
 };
    }
    return (0 as i32);
}

// source line 629
unsafe extern "C" fn tpg_hw_v_1_4_reset(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut val: u32 = 0 as u32;
    let mut tpg_reg: *mut cam_tpg_ver_1_4_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_ver_1_4_reg_offset);
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_reset\0".as_ptr()) as *const u8), (637 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tpg_reg = (((*((*(hw)).hw_info)).hw_data) as *mut cam_tpg_ver_1_4_reg_offset);
    soc_info = (*(hw)).soc_info;
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_irq_mask) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_irq_clear) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).irq_cmd) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).tpg_ctrl_cmd) as isize) as *mut core::ffi::c_void));
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).hw_version) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_hw_v_1_4_reset\0".as_ptr()) as *const u8), (662 as i32), ((b"TPG[%d] TPG HW version: 0x%x started\0".as_ptr()) as *const u8), (*(hw)).hw_idx, val);
 };
    return (0 as i32);
}

// source line 667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_4_process_cmd(mut hw: *mut tpg_hw, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((hw) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut tpg_hw))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_process_cmd\0".as_ptr()) as *const u8), (675 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd) as i128) {
        16385 => '__kf_sw_1: {
            {
                if (((*(hw)).stream_version) == ((((1 as i32)) as u32))) {
                    let mut vc_config: *mut vc_config_args = ((arg) as *mut vc_config_args);
                    if ((vc_config) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut vc_config_args))) {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_process_cmd\0".as_ptr()) as *const u8), (686 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    rc = configure_vc(hw, (*(vc_config)).vc_slot, (((*(vc_config)).num_dts) as i32), (*(vc_config)).stream);
                } else {
                    if (((*(hw)).stream_version) == ((((3 as i32)) as u32))) {
                        let mut vc_config_v3: *mut vc_config_args_v3 = ((arg) as *mut vc_config_args_v3);
                        if ((vc_config_v3) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut vc_config_args_v3))) {
                            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_process_cmd\0".as_ptr()) as *const u8), (698 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        rc = configure_vc_v3(hw, (*(vc_config_v3)).vc_slot, (((*(vc_config_v3)).num_dts) as i32), (*(vc_config_v3)).stream);
                    }
                }
            }
            break '__kf_sw_1;
        },
        16386 => '__kf_sw_1: {
            {
                if (((*(hw)).stream_version) == ((((1 as i32)) as u32))) {
                    let mut dt_config: *mut dt_config_args = ((arg) as *mut dt_config_args);
                    if ((dt_config) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dt_config_args))) {
                        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_process_cmd\0".as_ptr()) as *const u8), (715 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    rc = configure_dt(hw, (*(dt_config)).vc_slot, (*(dt_config)).dt_slot, (*(dt_config)).stream);
                } else {
                    if (((*(hw)).stream_version) == ((((3 as i32)) as u32))) {
                        let mut dt_config_v3: *mut dt_config_args_v3 = ((arg) as *mut dt_config_args_v3);
                        if ((dt_config_v3) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dt_config_args_v3))) {
                            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_process_cmd\0".as_ptr()) as *const u8), (727 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        rc = configure_dt_v3(hw, (*(dt_config_v3)).vc_slot, (*(dt_config_v3)).dt_slot, (*(dt_config_v3)).stream);
                    }
                }
            }
            break '__kf_sw_1;
        },
        16384 => '__kf_sw_1: {
            {
                let mut global_args: *mut global_config_args = ((arg) as *mut global_config_args);
                rc = configure_global_configs(hw, (((*(global_args)).num_vcs) as i32), (*(global_args)).globalconfig);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_process_cmd\0".as_ptr()) as *const u8), (747 as i32), ((b"invalid argument\0".as_ptr()) as *const u8));
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_4_start(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_4_start\0".as_ptr()) as *const u8), (755 as i32), ((b"TPG V1.4 HWL start\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_4_stop(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_4_stop\0".as_ptr()) as *const u8), (761 as i32), ((b"TPG V1.4 HWL stop\0".as_ptr()) as *const u8));
 };
}
 };
    tpg_hw_v_1_4_reset(hw, data);
    return (0 as i32);
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_4_handle_irq(mut hw: *mut tpg_hw) -> u32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut val: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut tpg_reg: *mut cam_tpg_ver_1_4_reg_offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_tpg_ver_1_4_reg_offset);
    let mut rup_done: bool = ((0 as i32)) != 0;
    if (((((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null()))))) || ((!(!((*(hw)).soc_info).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_handle_irq\0".as_ptr()) as *const u8), (775 as i32), ((b"Invalid Params\0".as_ptr()) as *const u8));
 };
        return (0 as u32);
    }
    tpg_reg = (((*((*(hw)).hw_info)).hw_data) as *mut cam_tpg_ver_1_4_reg_offset);
    soc_info = (*(hw)).soc_info;
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_irq_status) as isize) as *mut core::ffi::c_void));
    if (((val) & ((((((((1 as i32)) << (((*(tpg_reg)).rup_done_status_shift) as u32))) | ((((1 as i32)) << (((*(tpg_reg)).tpg_done_status_shift) as u32))))) as u32)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_4_handle_irq\0".as_ptr()) as *const u8), (787 as i32), ((b"Got TPG Interrupt val = 0x%x\0".as_ptr()) as *const u8), val);
 };
}
 };
        if (((val) & ((((((1 as i32)) << (((*(tpg_reg)).rup_done_status_shift) as u32))) as u32)))) != 0 {
            rup_done = ((1 as i32)) != 0;
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            (*(hw)).state = (((2 as i32)) as u32);
            spin_unlock_irqrestore((((&raw mut (*(hw)).hw_state_lock)) as *mut spinlock), flags);
        }
        cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).top_irq_clear) as isize) as *mut core::ffi::c_void));
        val = (((((1 as i32)) << (((*(tpg_reg)).clear_shift) as u32))) as u32);
        cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).irq_cmd) as isize) as *mut core::ffi::c_void));
        if rup_done {
            complete((((&raw mut (*(hw)).complete_rup)) as *mut completion));
        }
    } else {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_handle_irq\0".as_ptr()) as *const u8), (803 as i32), ((b"Not a valid event 0x%x\0".as_ptr()) as *const u8), val);
 };
    }
    return (((1 as i32)) as u32);
}

// source line 808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_4_dump_status(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    if (((((!(!(hw).is_null()))) || ((!(!((*(hw)).hw_info).is_null()))))) || ((!(!((*((*(hw)).hw_info)).hw_data).is_null())))) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_hw_v_1_4_dump_status\0".as_ptr()) as *const u8), (812 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_4_dump_status\0".as_ptr()) as *const u8), (816 as i32), ((b"TPG V1.4 HWL status dump\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_hw_v_1_4_init(mut hw: *mut tpg_hw, mut data: *mut core::ffi::c_void) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_hw_v_1_4_init\0".as_ptr()) as *const u8), (823 as i32), ((b"TPG V1.4 HWL init\0".as_ptr()) as *const u8));
 };
}
 };
    tpg_hw_v_1_4_reset(hw, data);
    return (0 as i32);
}

// source line 830
unsafe extern "C" fn tpg_1_4_get_xcfa_test(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_get_xcfa_test\0".as_ptr()) as *const u8), (834 as i32), ((b"get xcfa test %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).xcfa_debug);
 };
    (*(val)) = (((*((*(hw)).hw_info)).xcfa_debug) as u64);
    return (0 as i32);
}

// source line 838
unsafe extern "C" fn tpg_1_4_get_shdr_overlap_test(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_get_shdr_overlap_test\0".as_ptr()) as *const u8), (842 as i32), ((b"get shdr test : %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).shdr_overlap);
 };
    (*(val)) = (((*((*(hw)).hw_info)).shdr_overlap) as u64);
    return (0 as i32);
}

// source line 846
unsafe extern "C" fn tpg_1_4_get_shdr_offset_num_batch(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_get_shdr_offset_num_batch\0".as_ptr()) as *const u8), (850 as i32), ((b"get shdr_num_batch : %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).shdr_offset_num_batch);
 };
    (*(val)) = (((*((*(hw)).hw_info)).shdr_offset_num_batch) as u64);
    return (0 as i32);
}

// source line 854
unsafe extern "C" fn tpg_1_4_get_shdr_line_offset0(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_get_shdr_line_offset0\0".as_ptr()) as *const u8), (858 as i32), ((b"get shdr_offset0 : %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).shdr_line_offset0);
 };
    (*(val)) = (((*((*(hw)).hw_info)).shdr_line_offset0) as u64);
    return (0 as i32);
}

// source line 862
unsafe extern "C" fn tpg_1_4_get_shdr_line_offset1(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_get_shdr_line_offset1\0".as_ptr()) as *const u8), (866 as i32), ((b"get shdr_offset1 : %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).shdr_line_offset1);
 };
    (*(val)) = (((*((*(hw)).hw_info)).shdr_line_offset1) as u64);
    return (0 as i32);
}

// source line 872
unsafe extern "C" fn tpg_1_4_set_xcfa_test(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_set_xcfa_test\0".as_ptr()) as *const u8), (876 as i32), ((b"set xcfa test prev : %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).xcfa_debug);
 };
    (*((*(hw)).hw_info)).xcfa_debug = ((val) as i32);
    return (0 as i32);
}

// source line 880
unsafe extern "C" fn tpg_1_4_set_shdr_overlap_test(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_set_shdr_overlap_test\0".as_ptr()) as *const u8), (884 as i32), ((b"set shdr test prev : %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).shdr_overlap);
 };
    (*((*(hw)).hw_info)).shdr_overlap = ((val) as i32);
    return (0 as i32);
}

// source line 888
unsafe extern "C" fn tpg_1_4_set_shdr_offset_num_batch(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_set_shdr_offset_num_batch\0".as_ptr()) as *const u8), (892 as i32), ((b"set shdr_num_batch : %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).shdr_offset_num_batch);
 };
    (*((*(hw)).hw_info)).shdr_offset_num_batch = ((val) as i32);
    return (0 as i32);
}

// source line 896
unsafe extern "C" fn tpg_1_4_set_shdr_line_offset0(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_set_shdr_line_offset0\0".as_ptr()) as *const u8), (900 as i32), ((b"set shdr_offset0 : %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).shdr_line_offset0);
 };
    (*((*(hw)).hw_info)).shdr_line_offset0 = ((val) as i32);
    return (0 as i32);
}

// source line 904
unsafe extern "C" fn tpg_1_4_set_shdr_line_offset1(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw: *mut tpg_hw = ((data) as *mut tpg_hw);
    { cam_print_log((3 as i32), (33 as i32), (3 as i32), ((b"tpg_1_4_set_shdr_line_offset1\0".as_ptr()) as *const u8), (908 as i32), ((b"set shdr_offset1 : %d\0".as_ptr()) as *const u8), (*((*(hw)).hw_info)).shdr_line_offset1);
 };
    (*((*(hw)).hw_info)).shdr_line_offset1 = ((val) as i32);
    return (0 as i32);
}

// source line 204
unsafe extern "C" fn tpg_1_4_xcfa_test_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%16lld\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(tpg_1_4_get_xcfa_test), Some(tpg_1_4_set_xcfa_test), ((b"%16lld\0".as_ptr()) as *const u8));
}

// source line 206
unsafe extern "C" fn tpg_1_4_shdr_overlap_test_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%16lld\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(tpg_1_4_get_shdr_overlap_test), Some(tpg_1_4_set_shdr_overlap_test), ((b"%16lld\0".as_ptr()) as *const u8));
}

// source line 208
unsafe extern "C" fn tpg_1_4_shdr_offset_num_batch_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%16lld\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(tpg_1_4_get_shdr_offset_num_batch), Some(tpg_1_4_set_shdr_offset_num_batch), ((b"%16lld\0".as_ptr()) as *const u8));
}

// source line 210
unsafe extern "C" fn tpg_1_4_shdr_line_offset0_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%16lld\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(tpg_1_4_get_shdr_line_offset0), Some(tpg_1_4_set_shdr_line_offset0), ((b"%16lld\0".as_ptr()) as *const u8));
}

// source line 212
unsafe extern "C" fn tpg_1_4_shdr_line_offset1_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%16lld\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(tpg_1_4_get_shdr_line_offset1), Some(tpg_1_4_set_shdr_line_offset1), ((b"%16lld\0".as_ptr()) as *const u8));
}

// source line 936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpg_1_4_layer_init(mut hw: *mut tpg_hw) -> i32 {
    let mut dbgfileptr_parent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut dir_name: [u8; 160] = core::mem::zeroed::<[u8; 160]>();
    snprintf((((&raw mut (dir_name))) as *mut u8), (160u64), ((b"tpg%d\0".as_ptr()) as *const u8), (*(hw)).hw_idx);
    dbgfileptr_parent = debugfs_create_dir((((((&raw mut (dir_name))) as *mut u8)) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(!(dbgfileptr_parent).is_null())) {
        { cam_print_log((3 as i32), (33 as i32), (1 as i32), ((b"tpg_1_4_layer_init\0".as_ptr()) as *const u8), (946 as i32), ((b"Debug fs could not create directory\0".as_ptr()) as *const u8));
 };
        return ((2 as i32)).wrapping_neg();
    }
    debugfs_create_file_full(((b"tpg_xcfa_test\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr_parent, ((hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (tpg_1_4_xcfa_test))) as *const file_operations));
    debugfs_create_file_full(((b"tpg_shdr_overlap_test\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr_parent, ((hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (tpg_1_4_shdr_overlap_test))) as *const file_operations));
    debugfs_create_file_full(((b"tpg_shdr_offset_num_batch\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr_parent, ((hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (tpg_1_4_shdr_offset_num_batch))) as *const file_operations));
    debugfs_create_file_full(((b"tpg_shdr_line_offset0\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr_parent, ((hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (tpg_1_4_shdr_line_offset0))) as *const file_operations));
    debugfs_create_file_full(((b"tpg_shdr_line_offset1\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr_parent, ((hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (tpg_1_4_shdr_line_offset1))) as *const file_operations));
    { if core::hint::unlikely((((((debug_mdl) & ((8589934592 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (33 as i32), (4 as i32), ((b"tpg_1_4_layer_init\0".as_ptr()) as *const u8), (961 as i32), ((b"Layer init called\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

