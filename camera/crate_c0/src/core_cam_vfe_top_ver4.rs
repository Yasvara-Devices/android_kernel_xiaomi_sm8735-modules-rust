// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_top_ver4
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_top_ver4.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t65_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

// source line 122
#[inline(always)]
unsafe extern "C" fn cam_vfe_top_ver4_get_hw_ctxt_from_irq_status(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut irq_status: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((irq_status) & ((*((((&raw mut (*((*(vfe_priv)).reg_data)).frm_irq_hw_ctxt_mask)) as *mut u32)).wrapping_offset((i) as isize))))) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) < ((3 as i32))) {
        return i;
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 138
unsafe extern "C" fn cam_vfe_top_ver4_get_path_port_map(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut arg: *mut cam_isp_hw_path_port_map = ((cmd_args) as *mut cam_isp_hw_path_port_map);
    let mut hw_info: *mut cam_vfe_top_ver4_hw_info = ((*(top_priv)).common_data).hw_info;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_info)).num_path_port_map))) { break '__kf_loop_1; }
            (*((((((((&raw mut (*(arg)).entry)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((((((&raw mut (*(hw_info)).path_port_map)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*((((((((&raw mut (*(arg)).entry)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((((((&raw mut (*(hw_info)).path_port_map)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        }
    }
    (*(arg)).num_entries = (*(hw_info)).num_path_port_map;
    return (0 as i32);
}

// source line 154
unsafe extern "C" fn cam_vfe_top_ver4_pdaf_lcr_config(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut hw_info: *mut cam_vfe_top_ver4_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_hw_info);
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut i: u32 = 0 as u32;
    let mut reg_val_idx: u32 = (0 as u32);
    let mut num_reg_vals: u32 = 0 as u32;
    let mut reg_val_pair: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut cfg_args: *mut cam_isp_lcr_rdi_cfg_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_lcr_rdi_cfg_args);
    let mut size: u64 = 0 as u64;
    if (((!(!(cmd_args).is_null()))) || ((!(!(top_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_pdaf_lcr_config\0".as_ptr()) as *const u8), (168 as i32), ((b"Error, Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_args = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    if (!(!((*(cdm_args)).res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_pdaf_lcr_config\0".as_ptr()) as *const u8), (174 as i32), ((b"VFE:%u Error, Invalid res\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = ((*(top_priv)).common_data).hw_info;
    if (((!(((*(hw_info)).num_pdaf_lcr_res) != 0))) || ((!(!((*(hw_info)).pdaf_lcr_res_mask).is_null())))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_pdaf_lcr_config\0".as_ptr()) as *const u8), (180 as i32), ((b"VFE:%u PDAF LCR is not supported\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx);
 };
}
 };
        return (0 as i32);
    }
    cfg_args = (((*(cdm_args)).data) as *mut cam_isp_lcr_rdi_cfg_args);
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_pdaf_lcr_config\0".as_ptr()) as *const u8), (188 as i32), ((b"VFE:%u Invalid CDM ops\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(hw_info)).num_pdaf_lcr_res))) { break '__kf_loop_1; }
            if (((*(cfg_args)).ife_src_res_id) == (((*((*(hw_info)).pdaf_lcr_res_mask).wrapping_offset((i) as isize))).res_id)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((*(hw_info)).num_pdaf_lcr_res)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_pdaf_lcr_config\0".as_ptr()) as *const u8), (199 as i32), ((b"VFE:%u Res :%d src_res :%u is not supported for mux\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx, (*((*(cfg_args)).rdi_lcr_cfg)).res_id, (*(cfg_args)).ife_src_res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(cfg_args)).is_init {
        num_reg_vals = (((2 as i32)) as u32);
    } else {
        num_reg_vals = (((1 as i32)) as u32);
    }
    size = (((((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_reg_vals)) as u64);
    if ((((size).wrapping_mul((((4 as i32)) as u64)))) > (((((*(cdm_args)).cmd).size) as u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_pdaf_lcr_config\0".as_ptr()) as *const u8), (212 as i32), ((b"VFE:%u buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx, ((*(cdm_args)).cmd).size, ((size).wrapping_mul((((4 as i32)) as u64))));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(cfg_args)).is_init {
        (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(({ let __old = reg_val_idx; let __nv = (__old).wrapping_add(1); reg_val_idx = __nv; __old }) as isize)) = (*((*(hw_info)).common_reg)).pdaf_input_cfg_1;
        (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(({ let __old = reg_val_idx; let __nv = (__old).wrapping_add(1); reg_val_idx = __nv; __old }) as isize)) = (0 as u32);
    }
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(({ let __old = reg_val_idx; let __nv = (__old).wrapping_add(1); reg_val_idx = __nv; __old }) as isize)) = (*((*(hw_info)).common_reg)).pdaf_input_cfg_0;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset((reg_val_idx) as isize)) = ((*((*(hw_info)).pdaf_lcr_res_mask).wrapping_offset((i) as isize))).val;
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, num_reg_vals, (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((((size).wrapping_mul((((4 as i32)) as u64)))) as u32);
    return (0 as i32);
}

// source line 230
unsafe extern "C" fn cam_vfe_top_ver4_mux_get_base(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut mem_base: u32 = (0 as u32);
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_mux_get_base\0".as_ptr()) as *const u8), (240 as i32), ((b"Error, Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null()))))) || ((!(!(top_priv).is_null()))))) || ((!(!(((*(top_priv)).top_common).soc_info).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_mux_get_base\0".as_ptr()) as *const u8), (246 as i32), ((b"Error, Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = (((*(((*(top_priv)).top_common).soc_info)).soc_private) as *mut cam_vfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_mux_get_base\0".as_ptr()) as *const u8), (252 as i32), ((b"VFE:%u soc_private is null\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_mux_get_base\0".as_ptr()) as *const u8), (260 as i32), ((b"VFE:%u Invalid CDM ops\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_changebase).unwrap_unchecked())();
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_mux_get_base\0".as_ptr()) as *const u8), (268 as i32), ((b"VFE:%u buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx, ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = (if (((!(!(((*(top_priv)).top_common).soc_info).is_null()))) || ((((0 as u32)) >= ((*(((*(top_priv)).top_common).soc_info)).num_reg_map)))) { ((((1 as i32)).wrapping_neg()) as u32) } else { ((*((((&raw mut (*(((*(top_priv)).top_common).soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_cam_base });
    if ((mem_base) == (((((1 as i32)).wrapping_neg()) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_mux_get_base\0".as_ptr()) as *const u8), (276 as i32), ((b"failed to get mem_base, index: %d num_reg_map: %u\0".as_ptr()) as *const u8), (0 as i32), (*(((*(top_priv)).top_common).soc_info)).num_reg_map);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cdm_args)).cdm_id) == ((((10 as i32)) as u32))) {
        if (!(((*(soc_private)).rt_wrapper_base) != 0)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_mux_get_base\0".as_ptr()) as *const u8), (283 as i32), ((b"VFE:%u rt_wrapper_base_addr is null\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        { let __old = mem_base; let __nv = __old.wrapping_sub((*(soc_private)).rt_wrapper_base); mem_base = __nv; __nv };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_mux_get_base\0".as_ptr()) as *const u8), (292 as i32), ((b"core %u mem_base 0x%x, cdm_id: %u\0".as_ptr()) as *const u8), (*(((*(top_priv)).top_common).soc_info)).index, mem_base, (*(cdm_args)).cdm_id);
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_changebase).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, mem_base);
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 300
unsafe extern "C" fn cam_vfe_top_fs_update(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cmd_update: *mut cam_vfe_fe_update_args = ((cmd_args) as *mut cam_vfe_fe_update_args);
    if ((*((*(cmd_update)).node_res)).process_cmd).is_some() {
        return (((*((*(cmd_update)).node_res)).process_cmd).unwrap_unchecked())((*(cmd_update)).node_res, (((22 as i32)) as u32), cmd_args, arg_size);
    }
    return (0 as i32);
}

// source line 313
unsafe extern "C" fn cam_vfe_top_ver4_set_primary_sof_timer_reg_addr(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut sof_ts_addr_update_args: *mut cam_ife_csid_ts_reg_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ts_reg_addr);
    if (!(!(cmd_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_set_primary_sof_timer_reg_addr\0".as_ptr()) as *const u8), (319 as i32), ((b"Error, Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    sof_ts_addr_update_args = ((cmd_args) as *mut cam_ife_csid_ts_reg_addr);
    if (((!(!((*(sof_ts_addr_update_args)).curr0_ts_addr).is_null()))) || ((!(!((*(sof_ts_addr_update_args)).curr1_ts_addr).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_set_primary_sof_timer_reg_addr\0".as_ptr()) as *const u8), (329 as i32), ((b"Invalid SOF Qtimer address: curr0: 0x%pK, curr1: 0x%pK\0".as_ptr()) as *const u8), (*(sof_ts_addr_update_args)).curr0_ts_addr, (*(sof_ts_addr_update_args)).curr1_ts_addr);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(top_priv)).sof_ts_reg_addr).curr0_ts_addr = (*(sof_ts_addr_update_args)).curr0_ts_addr;
    ((*(top_priv)).sof_ts_reg_addr).curr1_ts_addr = (*(sof_ts_addr_update_args)).curr1_ts_addr;
    return (0 as i32);
}

// source line 341
unsafe extern "C" fn cam_vfe_top_ver4_get_time_stamp(mut mem_base: *mut core::ffi::c_void, mut timestamp_hi_addr: u32, mut timestamp_lo_addr: u32) -> u64 {
    let mut timestamp_val: u64 = 0 as u64;
    let mut time_hi: u64 = 0 as u64;
    let mut time_lo: u64 = 0 as u64;
    time_hi = ((cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((timestamp_hi_addr) as isize) as *mut core::ffi::c_void))) as u64);
    time_lo = ((cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((timestamp_lo_addr) as isize) as *mut core::ffi::c_void))) as u64);
    timestamp_val = ((((time_hi) << (((32 as i32)) as u32))) | (time_lo));
    return mul_u64_u32_div(timestamp_val, (((10000 as i32)) as u32), (((10000 as i32)) as u32));
}

// source line 356
unsafe extern "C" fn cam_vfe_top_ver4_read_debug_err_vectors(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut reg_type: u32, mut irq_status: u32) {
    let mut module_desc: *mut cam_vfe_top_ver4_module_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_module_desc);
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (*(vfe_priv)).top_priv;
    let mut common_data: *mut cam_vfe_top_ver4_common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_vfe_top_ver4_common_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut hm_type: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut temp: u32 = 0 as u32;
    let mut debug_cfg: u32 = 0 as u32;
    let mut debug_err_vec_ts_lb: u32 = 0 as u32;
    let mut debug_err_vec_ts_mb: u32 = 0 as u32;
    let mut debug_err_vec_irq: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut debug_vec_error_reg: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut timestamp: u64 = 0 as u64;
    let mut len: u64 = (0 as u64);
    let mut log_buf: [u8; 1024] = core::mem::zeroed::<[u8; 1024]>();
    match ((reg_type) as i128) {
        0 => '__kf_sw_1: {
            module_desc = (*((*(common_data)).hw_info)).ipp_module_desc;
            hm_type = ((b"MAIN_PP\0".as_ptr()) as *mut u8);
            debug_err_vec_ts_lb = (*((*(common_data)).common_reg)).top_debug_err_vec_ts_lb;
            debug_err_vec_ts_mb = (*((*(common_data)).common_reg)).top_debug_err_vec_ts_mb;
            debug_err_vec_irq = (((&raw mut (*((*(common_data)).common_reg)).top_debug_err_vec_irq)) as *mut u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            module_desc = (*((*(common_data)).hw_info)).bayer_module_desc;
            hm_type = ((b"BAYER\0".as_ptr()) as *mut u8);
            debug_err_vec_ts_lb = (*((*(common_data)).common_reg)).bayer_debug_err_vec_ts_lb;
            debug_err_vec_ts_mb = (*((*(common_data)).common_reg)).bayer_debug_err_vec_ts_mb;
            debug_err_vec_irq = (((&raw mut (*((*(common_data)).common_reg)).bayer_debug_err_vec_irq)) as *mut u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    soc_info = ((*(top_priv)).top_common).soc_info;
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    debug_cfg = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).top_debug_cfg) as isize) as *mut core::ffi::c_void));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            cam_io_w_mb(((debug_cfg) | (((((i) << (((4 as i32)) as u32))) as u32))), (((base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).top_debug_cfg) as isize) as *mut core::ffi::c_void));
            timestamp = cam_vfe_top_ver4_get_time_stamp(base, debug_err_vec_ts_mb, debug_err_vec_ts_lb);
            if (!((timestamp) != 0)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_read_debug_err_vectors\0".as_ptr()) as *const u8), (409 as i32), ((b"Debug IRQ vectors already read, skip\0".as_ptr()) as *const u8));
 };
}
 };
                return;
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_3; }
                    if (((*(debug_err_vec_irq).wrapping_offset((j) as isize))) == ((0 as u32))) {
                        break '__kf_loop_3;
                    }
                    temp = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(debug_err_vec_irq).wrapping_offset((j) as isize))) as isize) as *mut core::ffi::c_void));
                    { let __old = temp; let __nv = (__old ^ ((*((((&raw mut (debug_vec_error_reg))) as *mut u32)).wrapping_offset((j) as isize)))); temp = __nv; __nv };
                    { let __lp = ((((((&raw mut (debug_vec_error_reg))) as *mut u32)).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (temp)); *__lp = __nv; __nv };
                    k = (0 as i32);
                    '__kf_loop_4: while (temp) != 0 {
                        if (((temp) & ((((1 as i32)) as u32)))) != 0 {
                            cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((3 as i32)) as u64), ((b"%s \0".as_ptr()) as *const u8), ((*(module_desc).wrapping_offset((((k).wrapping_add(((j).wrapping_mul((32 as i32)))))) as isize))).desc);
                        }
                        { let __old = temp; let __nv = (__old >> (((1 as i32)) as u32)); temp = __nv; __nv };
                        { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old };
                    }
                }
            }
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver4_read_debug_err_vectors\0".as_ptr()) as *const u8), (433 as i32), ((b"%s HM CLC(s) error that occurred in time order %d at timestamp %lld: %s\0".as_ptr()) as *const u8), hm_type, i, timestamp, (((&raw mut (log_buf))) as *mut u8));
 };
            memset((((((&raw mut (log_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (1024 as u64));
        }
    }
    cam_io_w_mb(((debug_cfg) | ((((64 as i32)) as u32))), (((base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).top_debug_cfg) as isize) as *mut core::ffi::c_void));
}

// source line 441
unsafe extern "C" fn cam_vfe_top_ver4_print_error_irq_timestamps(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut irq_status: u32) {
    let mut i: i32 = 0 as i32;
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (*(vfe_priv)).top_priv;
    if (!(((((((*(((*(top_priv)).common_data).common_reg)).capabilities) as u64)) & ((4 as u64)))) != 0)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            cam_vfe_top_ver4_read_debug_err_vectors(vfe_priv, ((i) as u32), irq_status);
        }
    }
}

// source line 456
unsafe extern "C" fn cam_vfe_top_ver4_check_module_idle(mut debug_reg: *mut cam_vfe_top_ver4_debug_reg_info, mut top_priv: *mut cam_vfe_top_ver4_priv, mut idle_status: *mut u32, mut is_mc: *mut bool) {
    let mut common_reg: *mut cam_vfe_top_ver4_reg_offset_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_reg_offset_common);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    let mut shift: u32 = 0 as u32;
    if core::hint::unlikely((((((((!(!(debug_reg).is_null()))) || ((!(!(top_priv).is_null()))))) || ((!(!(idle_status).is_null()))))) || ((!(!(is_mc).is_null()))))) {
        return;
    }
    if (((!(((*(debug_reg)).debug_idle_reg_addr) != 0))) || ((!(((*(debug_reg)).debug_idle_bitmask) != 0)))) {
        return;
    }
    soc_info = ((*(top_priv)).top_common).soc_info;
    common_reg = ((*(top_priv)).common_data).common_reg;
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(debug_reg)).debug_idle_reg_addr) as isize) as *mut core::ffi::c_void));
    shift = (((({ let __v = ((((*(debug_reg)).debug_idle_bitmask) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)))) as u32);
    (*(is_mc)) = (!(((((*(debug_reg)).debug_idle_bitmask) != 0) && ((!(((((*(debug_reg)).debug_idle_bitmask) & ((((*(debug_reg)).debug_idle_bitmask).wrapping_sub((((1 as i32)) as u32)))))) != 0))))));
    (*(idle_status)) = ((((val) & ((*(debug_reg)).debug_idle_bitmask))) >> ((shift) as u32));
}

// source line 486
unsafe extern "C" fn cam_vfe_top_ver4_check_module_status(mut num_reg: u32, mut reg_val: *mut u64, mut top_priv: *mut cam_vfe_top_ver4_priv, mut status_list: *mut [[cam_vfe_top_ver4_debug_reg_info; 8]; 0]) {
    let mut found: bool = ((0 as i32)) != 0;
    let mut is_mc: bool = false;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut idle_status: u32 = 0 as u32;
    let mut val: u64 = (0 as u64);
    let mut len: u64 = (0 as u64);
    let mut line_buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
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
            if (((((*(reg_val).wrapping_offset((i) as isize))) == ((0 as u64)))) || ((((*(reg_val).wrapping_offset((i) as isize))) == ((((1431655765 as i32)) as u64))))) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((8 as i32)) as u32)))) { break '__kf_loop_2; }
                    val = (((*(reg_val).wrapping_offset((i) as isize))) >> ((((*(((((((status_list) as *mut [cam_vfe_top_ver4_debug_reg_info; 8])).wrapping_offset((i) as isize))) as *mut cam_vfe_top_ver4_debug_reg_info)).wrapping_offset((j) as isize))).shift) as u32));
                    { let __old = val; let __nv = (__old & ((((15 as i32)) as u64))); val = __nv; __nv };
                    if ((((val) == ((0 as u64)))) || (((val) == ((((5 as i32)) as u64))))) {
                        continue '__kf_loop_2;
                    }
                    cam_vfe_top_ver4_check_module_idle(((((((((((status_list) as *mut [cam_vfe_top_ver4_debug_reg_info; 8])).wrapping_offset((i) as isize))) as *mut cam_vfe_top_ver4_debug_reg_info)).wrapping_offset((j) as isize))) as *mut cam_vfe_top_ver4_debug_reg_info), top_priv, (((&raw mut (idle_status))) as *mut u32), (((&raw mut (is_mc))) as *mut bool));
                    snprintf((((&raw mut (line_buf))) as *mut u8), (((256 as i32)) as u64), ((b"\n\t%s [I:%llu V:%llu R:%llu] idle: 0x%x, is_mc: %s\0".as_ptr()) as *const u8), ((*(((((((status_list) as *mut [cam_vfe_top_ver4_debug_reg_info; 8])).wrapping_offset((i) as isize))) as *mut cam_vfe_top_ver4_debug_reg_info)).wrapping_offset((j) as isize))).clc_name, ((((val) >> (((2 as i32)) as u32))) & ((((1 as i32)) as u64))), ((((val) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u64))), ((val) & ((((1 as i32)) as u64))), idle_status, (if (((is_mc) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
                    strlcat((((&raw mut (log_buf))) as *mut u8), (((((&raw mut (line_buf))) as *mut u8)) as *const u8), (((1024 as i32)) as u64));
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
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_top_ver4_check_module_status\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver4_check_module_status\0".as_ptr()) as *const u8), (523 as i32), ((b"Check config for Debug%u - %s\0".as_ptr()) as *const u8), i, (((&raw mut (log_buf))) as *mut u8));
 };
 };
            }
            len = (0 as u64);
            found = ((0 as i32)) != 0;
            memset((((((&raw mut (log_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (1024 as u64));
        }
    }
}

// source line 530
unsafe extern "C" fn cam_vfe_top_dump_perf_counters(mut event: *const u8, mut res_name: *const u8, mut top_priv: *mut cam_vfe_top_ver4_priv) {
    let mut i: i32 = 0 as i32;
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut common_reg: *mut cam_vfe_top_ver4_reg_offset_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_reg_offset_common);
    soc_info = ((*(top_priv)).top_common).soc_info;
    common_reg = ((*(top_priv)).common_data).common_reg;
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(((*(top_priv)).common_data).common_reg)).num_perf_counters))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_vfe_top_ver4_perf_counter_cfg)).wrapping_offset((i) as isize))).dump_counter {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_top_dump_perf_counters\0".as_ptr()) as *const u8), (558 as i32), ((b"VFE [%u] on %s %s counter: %d pixel_cnt: %d line_cnt: %d stall_cnt: %d always_cnt: %d status: 0x%x\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, res_name, event, ((i).wrapping_add((1 as i32))), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_vfe_top_ver4_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_pix_count) as isize) as *mut core::ffi::c_void)), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_vfe_top_ver4_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_line_count) as isize) as *mut core::ffi::c_void)), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_vfe_top_ver4_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_stall_count) as isize) as *mut core::ffi::c_void)), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_vfe_top_ver4_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_always_count) as isize) as *mut core::ffi::c_void)), cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(common_reg)).perf_count_reg)) as *mut cam_vfe_top_ver4_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_count_status) as isize) as *mut core::ffi::c_void)));
 };
            }
        }
    }
}

// source line 563
unsafe extern "C" fn cam_vfe_top_ver4_print_debug_reg_status(mut top_priv: *mut cam_vfe_top_ver4_priv, mut reg_type: u32) {
    let mut common_reg: *mut cam_vfe_top_ver4_reg_offset_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_reg_offset_common);
    let mut debug_reg_info: *mut [[cam_vfe_top_ver4_debug_reg_info; 8]; 0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[cam_vfe_top_ver4_debug_reg_info; 8]; 0]);
    let mut val: u32 = (0 as u32);
    let mut num_reg: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut j: u32 = 0 as u32;
    let mut debug_reg: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut len: u64 = (0 as u64);
    let mut log_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reg_val: [u64; 19] = { let mut __init: [u64; 19] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut reg_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    soc_info = ((*(top_priv)).top_common).soc_info;
    common_reg = ((*(top_priv)).common_data).common_reg;
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    log_buf = (((&raw mut (*(top_priv)).log_buf)) as *mut u8);
    match ((reg_type) as i128) {
        0 => '__kf_sw_1: {
            debug_reg = (*(common_reg)).top_debug;
            debug_reg_info = (*(((*(top_priv)).common_data).hw_info)).top_debug_reg_info;
            num_reg = (*(common_reg)).num_top_debug_reg;
            reg_name = ((b"TOP\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            debug_reg = (*(common_reg)).bayer_debug;
            debug_reg_info = (*(((*(top_priv)).common_data).hw_info)).bayer_debug_reg_info;
            num_reg = (*(common_reg)).num_bayer_debug_reg;
            reg_name = ((b"BAYER\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    if (((!(!(debug_reg).is_null()))) || ((!(!(debug_reg_info).is_null())))) {
        return;
    }
    '__kf_loop_2: while ((i) < (num_reg)) {
        {
            j = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
                if !(((((j) < ((((4 as i32)) as u32)))) && (((i) < (num_reg))))) { break '__kf_loop_3; }
                val = cam_io_r((((base) as *mut u8).wrapping_offset(((*(debug_reg).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
                (*((((&raw mut (reg_val))) as *mut u64)).wrapping_offset((i) as isize)) = ((val) as u64);
                cam_print_to_buffer(log_buf, (((256 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((3 as i32)) as u64), ((b"VFE[%u] status %2d : 0x%08x\0".as_ptr()) as *const u8), (*(soc_info)).index, i, val);
            }
        }
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver4_print_debug_reg_status\0".as_ptr()) as *const u8), (613 as i32), ((b"VFE[%u]: %s Debug Status: %s\0".as_ptr()) as *const u8), (*(soc_info)).index, reg_name, log_buf);
 };
        len = (0 as u64);
    }
    cam_vfe_top_ver4_check_module_status(num_reg, (((&raw mut (reg_val))) as *mut u64), top_priv, debug_reg_info);
}

// source line 622
#[inline(always)]
unsafe extern "C" fn cam_vfe_top_ver4_print_debug_regs(mut top_priv: *mut cam_vfe_top_ver4_priv) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            cam_vfe_top_ver4_print_debug_reg_status(top_priv, ((i) as u32));
        }
    }
    cam_vfe_top_dump_perf_counters(((b"ERROR\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *const u8), top_priv);
}

// source line 633
unsafe extern "C" fn cam_vfe_top_ver4_print_pdaf_violation_info(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut payload: *mut cam_vfe_top_irq_evt_payload, mut desc_idx: u32) {
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut common_data: *mut cam_vfe_top_ver4_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_common_data);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    top_priv = (*(vfe_priv)).top_priv;
    common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_vfe_top_ver4_common_data);
    soc_info = ((*(top_priv)).top_common).soc_info;
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    { { let __v: u32 = cam_io_r((((base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).pdaf_violation_status) as isize) as *mut core::ffi::c_void)); val = __v; __v }; { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_print_pdaf_violation_info\0".as_ptr()) as *const u8), (651 as i32), ((b"VFE[%u] PDAF HW Violation status 0x%x\0".as_ptr()) as *const u8), (*(soc_info)).index, val);
 };
}
 } };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(common_data)).hw_info)).num_pdaf_violation_errors))) { break '__kf_loop_1; }
            if (((((*((*((*(common_data)).hw_info)).pdaf_violation_desc).wrapping_offset((i) as isize))).bitmask) & (val))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_pdaf_violation_info\0".as_ptr()) as *const u8), (659 as i32), ((b"VFE[%u] %s occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((desc_idx) as isize))).err_name, (((*(payload)).ts).mono_time).tv_sec, (((*(payload)).ts).mono_time).tv_nsec);
 };
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_pdaf_violation_info\0".as_ptr()) as *const u8), (660 as i32), ((b"%s\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((desc_idx) as isize))).desc);
 };
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_pdaf_violation_info\0".as_ptr()) as *const u8), (662 as i32), ((b"PDAF violation description: %s\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).pdaf_violation_desc).wrapping_offset((i) as isize))).desc);
 };
            }
        }
    }
}

// source line 667
unsafe extern "C" fn cam_vfe_top_ver4_print_ipp_violation_info(mut top_priv: *mut cam_vfe_top_ver4_priv, mut payload: *mut cam_vfe_top_irq_evt_payload, mut desc_idx: u32) {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut common_data: *mut cam_vfe_top_ver4_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_common_data);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = (0 as u32);
    common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_vfe_top_ver4_common_data);
    soc_info = ((*(top_priv)).top_common).soc_info;
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    val = cam_io_r((((base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).ipp_violation_status) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_ipp_violation_info\0".as_ptr()) as *const u8), (686 as i32), ((b"VFE[%u] %s occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((desc_idx) as isize))).err_name, (((*(payload)).ts).mono_time).tv_sec, (((*(payload)).ts).mono_time).tv_nsec);
 };
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_ipp_violation_info\0".as_ptr()) as *const u8), (687 as i32), ((b"%s\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((desc_idx) as isize))).desc);
 };
    if !((*((*(common_data)).hw_info)).ipp_module_desc).is_null() {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_ipp_violation_info\0".as_ptr()) as *const u8), (692 as i32), ((b"IPP Violation Module id: [%u %s]\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).ipp_module_desc).wrapping_offset((val) as isize))).id, ((*((*((*(common_data)).hw_info)).ipp_module_desc).wrapping_offset((val) as isize))).desc);
 };
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_ipp_violation_info\0".as_ptr()) as *const u8), (694 as i32), ((b"IPP Violation status 0x%x\0".as_ptr()) as *const u8), val);
 };
    }
}

// source line 697
unsafe extern "C" fn cam_vfe_top_ver4_print_bayer_violation_info(mut top_priv: *mut cam_vfe_top_ver4_priv, mut payload: *mut cam_vfe_top_irq_evt_payload, mut desc_idx: u32) {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut common_data: *mut cam_vfe_top_ver4_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_common_data);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = (0 as u32);
    common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_vfe_top_ver4_common_data);
    soc_info = ((*(top_priv)).top_common).soc_info;
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    val = cam_io_r((((base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).bayer_violation_status) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_bayer_violation_info\0".as_ptr()) as *const u8), (716 as i32), ((b"VFE[%u] %s occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((desc_idx) as isize))).err_name, (((*(payload)).ts).mono_time).tv_sec, (((*(payload)).ts).mono_time).tv_nsec);
 };
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_bayer_violation_info\0".as_ptr()) as *const u8), (717 as i32), ((b"%s\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((desc_idx) as isize))).desc);
 };
    if !((*((*(common_data)).hw_info)).bayer_module_desc).is_null() {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_bayer_violation_info\0".as_ptr()) as *const u8), (722 as i32), ((b"Bayer Violation Module id: [%u %s]\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).bayer_module_desc).wrapping_offset((val) as isize))).id, ((*((*((*(common_data)).hw_info)).bayer_module_desc).wrapping_offset((val) as isize))).desc);
 };
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_bayer_violation_info\0".as_ptr()) as *const u8), (724 as i32), ((b"Bayer Violation status 0x%x\0".as_ptr()) as *const u8), val);
 };
    }
}

// source line 727
#[inline(always)]
unsafe extern "C" fn cam_vfe_is_diag_sensor_select(mut diag_cfg: u32, mut vfe_priv: *mut cam_vfe_mux_ver4_data) -> bool {
    let mut val: u32 = ((diag_cfg) & ((*((*(vfe_priv)).reg_data)).diag_sensor_sel_mask));
    return ((if ((((*((*(vfe_priv)).reg_data)).is_mc_path) as i32)) != 0 { ((((val) <= ((((3 as i32)) as u32)))) as i32) } else { ((((val) != ((0 as u32)))) as i32) })) != 0;
}

// source line 738
unsafe extern "C" fn cam_vfe_top_ver4_print_diag_sensor_frame_count_info(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut payload: *mut cam_vfe_top_irq_evt_payload, mut desc_idx: u32, mut res_id: u32, mut is_error: bool) {
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut common_data: *mut cam_vfe_top_ver4_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_common_data);
    let mut field: *mut cam_vfe_top_ver4_diag_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_diag_reg_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    let mut shift: u32 = 0 as u32;
    let mut diag_cfg0: u32 = 0 as u32;
    let mut diag_cfg1: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut log_buf: [u8; 1024] = core::mem::zeroed::<[u8; 1024]>();
    let mut len: u64 = 0 as u64;
    '__lbl_print_frame_stats: {
        diag_cfg1 = (0 as u32);
        len = (0 as u64);
        top_priv = (*(vfe_priv)).top_priv;
        common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_vfe_top_ver4_common_data);
        soc_info = ((*(top_priv)).top_common).soc_info;
        base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        if is_error {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_diag_sensor_frame_count_info\0".as_ptr()) as *const u8), (763 as i32), ((b"VFE[%u] %s occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((desc_idx) as isize))).err_name, (((*(payload)).ts).mono_time).tv_sec, (((*(payload)).ts).mono_time).tv_nsec);
 };
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_diag_sensor_frame_count_info\0".as_ptr()) as *const u8), (764 as i32), ((b"%s\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((desc_idx) as isize))).desc);
 };
        }
        if (!(((((*(top_priv)).diag_config_debug_val_0) & ((1 as u64)))) != 0)) {
            return;
        }
        diag_cfg0 = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
        if ((*((*(common_data)).common_reg)).diag_config_1) != 0 {
            diag_cfg1 = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).diag_config_1) as isize) as *mut core::ffi::c_void));
        }
        if (!(cam_vfe_is_diag_sensor_select(diag_cfg0, vfe_priv))) {
            break '__lbl_print_frame_stats;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (*((*(common_data)).common_reg)).diag_sensor_status)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                    break '__kf_loop_1;
                }
                val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(common_data)).common_reg)).diag_sensor_status)) as *mut u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((*((*(common_data)).hw_info)).diag_sensor_info).wrapping_offset((i) as isize))).num_fields))) { break '__kf_loop_2; }
                        field = ((((((*((*((*(common_data)).hw_info)).diag_sensor_info).wrapping_offset((i) as isize))).field).wrapping_offset((j) as isize))) as *mut cam_vfe_top_ver4_diag_reg_info);
                        shift = (((({ let __v = ((((*(field)).bitmask) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)))) as u32);
                        cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((3 as i32)) as u64), ((b"%s: 0x%x, \0".as_ptr()) as *const u8), (*(field)).name, ((((val) & ((*(field)).bitmask))) >> ((shift) as u32)));
                    }
                }
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver4_print_diag_sensor_frame_count_info\0".as_ptr()) as *const u8), (792 as i32), ((b"VFE[%u] res_id: %d diag_sensor_status_%d: %s\0".as_ptr()) as *const u8), (*(soc_info)).index, res_id, i, (((&raw mut (log_buf))) as *mut u8));
 };
                len = (0 as u64);
            }
        }
    } // label: print_frame_stats
    if (((!((((diag_cfg0) != 0) && (((*((*(vfe_priv)).reg_data)).diag_frm_count_mask_0) != 0))))) && ((((!((diag_cfg1) != 0))) || ((!((((diag_cfg1) & ((*((*(vfe_priv)).reg_data)).diag_frm_count_mask_1))) != 0)))))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_3; }
            if (!(((*((((&raw mut (*((*(common_data)).common_reg)).diag_frm_cnt_status)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                break '__kf_loop_3;
            }
            val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(common_data)).common_reg)).diag_frm_cnt_status)) as *mut u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*((*((*(common_data)).hw_info)).diag_frame_info).wrapping_offset((i) as isize))).num_fields))) { break '__kf_loop_4; }
                    field = ((((((*((*((*(common_data)).hw_info)).diag_frame_info).wrapping_offset((i) as isize))).field).wrapping_offset((j) as isize))) as *mut cam_vfe_top_ver4_diag_reg_info);
                    shift = (((({ let __v = ((((*(field)).bitmask) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)))) as u32);
                    cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((3 as i32)) as u64), ((b"%s: 0x%x, \0".as_ptr()) as *const u8), (*(field)).name, ((((val) & ((*(field)).bitmask))) >> ((shift) as u32)));
                }
            }
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver4_print_diag_sensor_frame_count_info\0".as_ptr()) as *const u8), (817 as i32), ((b"VFE[%u] res_id: %d diag_frame_count_status_%d: %s\0".as_ptr()) as *const u8), (*(soc_info)).index, res_id, i, (((&raw mut (log_buf))) as *mut u8));
 };
            len = (0 as u64);
        }
    }
}

// source line 824
unsafe extern "C" fn cam_vfe_top_ver4_print_top_irq_error(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut payload: *mut cam_vfe_top_irq_evt_payload, mut irq_status: u32, mut res_id: u32) {
    let mut i: u32 = (0 as u32);
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut common_data: *mut cam_vfe_top_ver4_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_common_data);
    top_priv = (*(vfe_priv)).top_priv;
    common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_vfe_top_ver4_common_data);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(common_data)).hw_info)).num_top_errors))) { break '__kf_loop_1; }
            if (((((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).bitmask) & (irq_status))) != 0 {
                if (((((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).bitmask) & ((*((*(vfe_priv)).reg_data)).ipp_violation_mask))) != 0 {
                    cam_vfe_top_ver4_print_ipp_violation_info(top_priv, payload, i);
                    continue '__kf_loop_1;
                }
                if (((((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).bitmask) & ((*((*(vfe_priv)).reg_data)).pdaf_violation_mask))) != 0 {
                    cam_vfe_top_ver4_print_pdaf_violation_info(vfe_priv, payload, i);
                    continue '__kf_loop_1;
                }
                if (((((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).bitmask) & ((*((*(vfe_priv)).reg_data)).bayer_violation_mask))) != 0 {
                    cam_vfe_top_ver4_print_bayer_violation_info(top_priv, payload, i);
                    continue '__kf_loop_1;
                }
                if (((((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).bitmask) & ((*((*(vfe_priv)).reg_data)).diag_violation_mask))) != 0 {
                    cam_vfe_top_ver4_print_diag_sensor_frame_count_info(vfe_priv, payload, i, res_id, ((1 as i32)) != 0);
                    continue '__kf_loop_1;
                }
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_top_irq_error\0".as_ptr()) as *const u8), (867 as i32), ((b"%s occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).err_name, (((*(payload)).ts).mono_time).tv_sec, (((*(payload)).ts).mono_time).tv_nsec);
 };
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_top_irq_error\0".as_ptr()) as *const u8), (868 as i32), ((b"%s\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).desc);
 };
                if !(((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).debug).is_null() {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_top_irq_error\0".as_ptr()) as *const u8), (871 as i32), ((b"Debug: %s\0".as_ptr()) as *const u8), ((*((*((*(common_data)).hw_info)).top_err_desc).wrapping_offset((i) as isize))).debug);
 };
                }
            }
        }
    }
}

// source line 876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_dump_timestamps(mut top_priv: *mut cam_vfe_top_ver4_priv, mut res_id: i32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(top_priv)).top_common).num_mux))) { break '__kf_loop_1; }
            res = (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            if (((!(!(res).is_null()))) || ((!(!((*(res)).res_priv).is_null())))) {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_top_ver4_dump_timestamps\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_dump_timestamps\0".as_ptr()) as *const u8), (890 as i32), ((b"VFE[%u] Invalid Resource\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx);
 };
 };
                return ((22 as i32)).wrapping_neg();
            }
            vfe_priv = (((*(res)).res_priv) as *mut cam_vfe_mux_ver4_data);
            if (!(((*(vfe_priv)).frame_irq_handle) != 0)) {
                continue '__kf_loop_1;
            }
            if (*(vfe_priv)).is_pixel_path {
                camif_res = res;
                if (((*(res)).res_id) == (((res_id) as u32))) {
                    break '__kf_loop_1;
                }
            } else {
                if ((((((*(res)).is_rdi_primary_res) as i32)) != 0) && ((((*(res)).res_id) == (((res_id) as u32))))) {
                    break '__kf_loop_1;
                } else {
                    if (((!((*(res)).is_rdi_primary_res))) && (!(camif_res).is_null())) {
                        vfe_priv = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver4_dump_timestamps\0".as_ptr()) as *const u8), (916 as i32), ((b"VFE[%u] res: %u current_ts: %lld:%lld\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, res_id, (ts).tv_sec, (ts).tv_nsec);
 };
    if ((((i) == (((*(top_priv)).top_common).num_mux))) || ((!(!(vfe_priv).is_null())))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_dump_timestamps\0".as_ptr()) as *const u8), (920 as i32), ((b"VFE[%u] invalid res_id %d i:%d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, res_id, i);
 };
}
 };
        return (0 as i32);
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver4_dump_timestamps\0".as_ptr()) as *const u8), (931 as i32), ((b"VFE[%u] CAMIF Error timestamp:[%lld.%09lld] SOF timestamp:[%lld.%09lld] EPOCH timestamp:[%lld.%09lld] EOF timestamp:[%lld.%09lld] epoch_factor: %u%%\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx, ((*(vfe_priv)).error_ts).tv_sec, ((*(vfe_priv)).error_ts).tv_nsec, ((*(vfe_priv)).sof_ts).tv_sec, ((*(vfe_priv)).sof_ts).tv_nsec, ((*(vfe_priv)).epoch_ts).tv_sec, ((*(vfe_priv)).epoch_ts).tv_nsec, ((*(vfe_priv)).eof_ts).tv_sec, ((*(vfe_priv)).eof_ts).tv_nsec, (*(vfe_priv)).epoch_factor);
 };
    return (0 as i32);
}

// source line 936
unsafe extern "C" fn cam_vfe_top_ver4_print_overflow_debug_info(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut common_data: *mut cam_vfe_top_ver4_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_common_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut violation_status: u32 = (0 as u32);
    let mut bus_overflow_status: u32 = (0 as u32);
    let mut tmp: u32 = 0 as u32;
    let mut i: u32 = (0 as u32);
    let mut res_id: i32 = 0 as i32;
    let mut overflow_info: *mut cam_isp_hw_overflow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_overflow_info);
    overflow_info = ((cmd_args) as *mut cam_isp_hw_overflow_info);
    res_id = (*(overflow_info)).res_id;
    common_data = (((&raw mut (*(top_priv)).common_data)) as *mut cam_vfe_top_ver4_common_data);
    soc_info = ((*(top_priv)).top_common).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    bus_overflow_status = cam_io_r((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).bus_overflow_status) as isize) as *mut core::ffi::c_void));
    violation_status = cam_io_r((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).bus_violation_status) as isize) as *mut core::ffi::c_void));
    if (*(soc_private)).is_ife_lite {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_overflow_debug_info\0".as_ptr()) as *const u8), (965 as i32), ((b"VFE[%u] sof_cnt:%d src_clk:%lu overflow:%s violation:%s\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(top_priv)).sof_cnt, ((*(soc_info)).applied_src_clk_rates).sw_client, (if (bus_overflow_status) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (violation_status) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_overflow_debug_info\0".as_ptr()) as *const u8), (974 as i32), ((b"VFE[%u] sof_cnt:%d src_clk sw_client:%lu hw_client:[%lu %lu] overflow:%s violation:%s\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(top_priv)).sof_cnt, ((*(soc_info)).applied_src_clk_rates).sw_client, ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((*(soc_info)).index) as isize))).high, ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((*(soc_info)).index) as isize))).low, (if (bus_overflow_status) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (violation_status) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
    }
    if (bus_overflow_status) != 0 {
        (*(overflow_info)).is_bus_overflow = ((1 as i32)) != 0;
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver4_print_overflow_debug_info\0".as_ptr()) as *const u8), (979 as i32), ((b"VFE[%u] Bus overflow status: 0x%x\0".as_ptr()) as *const u8), (*(soc_info)).index, bus_overflow_status);
 };
    }
    tmp = bus_overflow_status;
    '__kf_loop_1: while (tmp) != 0 {
        if (((tmp) & ((((1 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_overflow_debug_info\0".as_ptr()) as *const u8), (986 as i32), ((b"VFE[%u] Bus Overflow %s\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((*((*(common_data)).hw_info)).wr_client_desc).wrapping_offset((i) as isize))).desc);
 };
        }
        tmp = ((tmp) >> (((1 as i32)) as u32));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    cam_vfe_top_ver4_dump_timestamps(top_priv, res_id);
    cam_cpas_dump_camnoc_buff_fill_info((*(soc_private)).cpas_handle);
    if (bus_overflow_status) != 0 {
        cam_cpas_log_votes(((0 as i32)) != 0);
    }
    if (violation_status) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver4_print_overflow_debug_info\0".as_ptr()) as *const u8), (998 as i32), ((b"VFE[%u] Bus violation status: 0x%x\0".as_ptr()) as *const u8), (*(soc_info)).index, violation_status);
 };
    }
    i = (0 as u32);
    tmp = violation_status;
    '__kf_loop_2: while (tmp) != 0 {
        if (((tmp) & ((((1 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_print_overflow_debug_info\0".as_ptr()) as *const u8), (1005 as i32), ((b"VFE[%u] Bus Violation %s\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((*((*(common_data)).hw_info)).wr_client_desc).wrapping_offset((i) as isize))).desc);
 };
        }
        tmp = ((tmp) >> (((1 as i32)) as u32));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    cam_vfe_top_ver4_print_debug_regs(top_priv);
    return (0 as i32);
}

// source line 1015
unsafe extern "C" fn cam_vfe_core_config_control(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut vfe_core_cfg: *mut cam_vfe_core_config_args = ((cmd_args) as *mut cam_vfe_core_config_args);
    let mut rsrc_node: *mut cam_isp_resource_node = (*(vfe_core_cfg)).node_res;
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_ver4_data);
    ((*(vfe_priv)).cam_common_cfg).vid_ds16_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).vid_ds16_r2pd)) as *const u32);
    ((*(vfe_priv)).cam_common_cfg).vid_ds4_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).vid_ds4_r2pd)) as *const u32);
    ((*(vfe_priv)).cam_common_cfg).disp_ds16_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).disp_ds16_r2pd)) as *const u32);
    ((*(vfe_priv)).cam_common_cfg).disp_ds4_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).disp_ds4_r2pd)) as *const u32);
    ((*(vfe_priv)).cam_common_cfg).dsp_streaming_tap_point = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).dsp_streaming_tap_point)) as *const u32);
    ((*(vfe_priv)).cam_common_cfg).ihist_src_sel = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).ihist_src_sel)) as *const u32);
    ((*(vfe_priv)).cam_common_cfg).input_pp_fmt = ((((((core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).core_cfg_flag)) as *const u32)) as u64)) & ((65536 as u64)))) as u32);
    ((*(vfe_priv)).cam_common_cfg).hdr_mux_sel_pp = ((((((core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).core_cfg_flag)) as *const u32)) as u64)) & ((1 as u64)))) as u32);
    return (0 as i32);
}

// source line 1045
unsafe extern "C" fn cam_vfe_init_config_update(mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut init_cfg: *mut cam_isp_hw_init_config_update = ((cmd_args) as *mut cam_isp_hw_init_config_update);
    let mut rsrc_node: *mut cam_isp_resource_node = (*(init_cfg)).node_res;
    let mut mux_data: *mut cam_vfe_mux_ver4_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_ver4_data);
    if ((((arg_size) as u64)) != ((16u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_init_config_update\0".as_ptr()) as *const u8), (1055 as i32), ((b"VFE:%u Invalid args size expected: %zu actual: %zu\0".as_ptr()) as *const u8), (*((*(rsrc_node)).hw_intf)).hw_idx, (16u64), arg_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(mux_data)).epoch_factor = ((*((*(init_cfg)).init_config)).epoch_cfg).epoch_factor;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_init_config_update\0".as_ptr()) as *const u8), (1064 as i32), ((b"VFE:%u Init Update for res_name: %s epoch_factor: %u%%\0".as_ptr()) as *const u8), (*((*(rsrc_node)).hw_intf)).hw_idx, (((&raw mut (*(rsrc_node)).res_name)) as *mut u8), (*(mux_data)).epoch_factor);
 };
}
 };
    return (0 as i32);
}

// source line 1069
unsafe extern "C" fn cam_vfe_top_ver4_mux_get_reg_update(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_mux_get_reg_update\0".as_ptr()) as *const u8), (1074 as i32), ((b"VFE:%u Invalid request, Add RUP in CSID\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx);
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 1078
unsafe extern "C" fn cam_vfe_top_ver4_get_data(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut res: *mut cam_isp_resource_node = ((cmd_args) as *mut cam_isp_resource_node);
    if ((*(res)).process_cmd).is_some() {
        return (((*(res)).process_cmd).unwrap_unchecked())(res, (((20 as i32)) as u32), cmd_args, arg_size);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 1091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_get_hw_caps(mut device_priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut vfe_cap_info: *mut cam_vfe_hw_get_hw_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_get_hw_cap);
    let mut vfe_top_prv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut soc_priv: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    if (((!(!(device_priv).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_get_hw_caps\0".as_ptr()) as *const u8), (1098 as i32), ((b"Invalid arguments device_priv:%p, args:%p\0".as_ptr()) as *const u8), device_priv, args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_cap_info = ((args) as *mut cam_vfe_hw_get_hw_cap);
    vfe_top_prv = ((device_priv) as *mut cam_vfe_top_ver4_priv);
    if (!(!(((*(vfe_top_prv)).top_common).soc_info).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_get_hw_caps\0".as_ptr()) as *const u8), (1106 as i32), ((b"soc info is null\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    soc_priv = (((*(((*(vfe_top_prv)).top_common).soc_info)).soc_private) as *mut cam_vfe_soc_private);
    (*(vfe_cap_info)).is_lite = (*(soc_priv)).is_ife_lite;
    (*(vfe_cap_info)).incr = ((((*(vfe_top_prv)).top_common).hw_version) & ((((65535 as i32)) as u32)));
    (*(vfe_cap_info)).minor = ((((((*(vfe_top_prv)).top_common).hw_version) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32)));
    (*(vfe_cap_info)).major = ((((*(vfe_top_prv)).top_common).hw_version) >> (((28 as i32)) as u32));
    return (0 as i32);
}

// source line 1120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_init_hw(mut device_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_vfe_top_ver4_priv = ((device_priv) as *mut cam_vfe_top_ver4_priv);
    let mut common_data: cam_vfe_top_ver4_common_data = (*(top_priv)).common_data;
    ((*(top_priv)).top_common).applied_clk_rate = (0 as u64);
    ((*(top_priv)).top_common).hw_version = cam_io_r_mb((((((*((((&raw mut (*(((*(top_priv)).top_common).soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((common_data).common_reg)).hw_version) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_init_hw\0".as_ptr()) as *const u8), (1133 as i32), ((b"VFE:%u hw-version:0x%x\0".as_ptr()) as *const u8), ((*(top_priv)).top_common).hw_idx, ((*(top_priv)).top_common).hw_version);
 };
}
 };
    return (0 as i32);
}

// source line 1138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_reset(mut device_priv: *mut core::ffi::c_void, mut reset_core_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_reset\0".as_ptr()) as *const u8), (1141 as i32), ((b"Reset not supported\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 1145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_acquire_resource(mut vfe_full_res: *mut cam_isp_resource_node, mut acquire_param: *mut core::ffi::c_void) -> i32 {
    let mut res_data: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut acquire_data: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut rc: i32 = 0 as i32;
    '__lbl_config_done: {
        rc = (0 as i32);
        res_data = (((*(vfe_full_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
        acquire_data = ((acquire_param) as *mut cam_vfe_acquire_args);
        (*(res_data)).sync_mode = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).sync_mode)) as *const u32);
        (*(res_data)).event_cb = (*(acquire_data)).event_cb;
        (*(res_data)).r#priv = (*(acquire_data)).r#priv;
        if (!((*(res_data)).is_pixel_path)) {
            break '__lbl_config_done;
        }
        (*(res_data)).pix_pattern = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).test_pattern;
        (*(res_data)).dsp_mode = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).dsp_mode;
        (*(res_data)).first_pixel = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).left_start;
        (*(res_data)).last_pixel = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).left_stop;
        (*(res_data)).first_line = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).line_start;
        (*(res_data)).last_line = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).line_stop;
        (*(res_data)).is_fe_enabled = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).is_fe_enabled)) as *const bool);
        (*(res_data)).is_offline = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).is_offline)) as *const bool);
        (*(res_data)).is_dual = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).is_dual)) as *const u32);
        (*(res_data)).qcfa_bin = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).qcfa_bin;
        (*(res_data)).horizontal_bin = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).horizontal_bin;
        (*(res_data)).vbi_value = (0 as u32);
        (*(res_data)).hbi_value = (0 as u32);
        (*(res_data)).sfe_binned_epoch_cfg = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).sfe_binned_epoch_cfg;
        (*(res_data)).handle_camif_irq = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).handle_camif_irq)) as *const bool);
        if ((*(res_data)).is_dual) != 0 {
            (*(res_data)).dual_hw_idx = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).dual_hw_idx)) as *const u32);
        }
    } // label: config_done
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_acquire_resource\0".as_ptr()) as *const u8), (1192 as i32), ((b"VFE:%u Res:[id:%d name:%s] dsp_mode:%d is_dual:%d dual_hw_idx:%d\0".as_ptr()) as *const u8), (*((*(vfe_full_res)).hw_intf)).hw_idx, (*(vfe_full_res)).res_id, (((&raw mut (*(vfe_full_res)).res_name)) as *mut u8), (*(res_data)).dsp_mode, (*(res_data)).is_dual, (*(res_data)).dual_hw_idx);
 };
}
 };
    return rc;
    0 as i32
}

// source line 1203
unsafe extern "C" fn cam_vfe_top_ver4_reserve(mut device_priv: *mut core::ffi::c_void, mut reserve_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut args: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut acquire_args: *mut cam_vfe_hw_vfe_in_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_vfe_in_acquire_args);
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut path_hw_info: *mut cam_vfe_ver4_path_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_ver4_path_hw_info);
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(device_priv).is_null()))) || ((!(!(reserve_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_reserve\0".as_ptr()) as *const u8), (1215 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((device_priv) as *mut cam_vfe_top_ver4_priv);
    args = ((reserve_args) as *mut cam_vfe_acquire_args);
    acquire_args = ((cam_vfe_acquire_args::__fld_ptr_vfe_in(((args) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_reserve\0".as_ptr()) as *const u8), (1224 as i32), ((b"VFE:%u res id %d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(acquire_args)).res_id);
 };
}
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(top_priv)).top_common).num_mux))) { break '__kf_loop_1; }
            if ((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(acquire_args)).res_id)) {
                if (!(((((((*(top_priv)).capable_res_mask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_reserve\0".as_ptr()) as *const u8), (1233 as i32), ((b"VFE:%u res %s (slot %u) not supported on this core\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), i);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                vfe_priv = ((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_mux_ver4_data);
                if ((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state) != ((((1 as i32)) as u32))) {
                    if (((*(acquire_args)).res_id) != ((0 as u32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_reserve\0".as_ptr()) as *const u8), (1245 as i32), ((b"VFE:%d Duplicate acquire for camif\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                    if (!(((((*(vfe_priv)).hw_ctxt_mask) & ((*(acquire_args)).hw_ctxt_mask))) != 0)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_reserve\0".as_ptr()) as *const u8), (1255 as i32), ((b"VFE:%d Update hw ctxt mask: 0x%x for camif curr_mask_val: 0x%x\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(acquire_args)).hw_ctxt_mask, (*(vfe_priv)).hw_ctxt_mask);
 };
}
 };
                        { let __lp = ((&raw mut (*(vfe_priv)).hw_ctxt_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(acquire_args)).hw_ctxt_mask)); *__lp = __nv; __nv };
                        (*(acquire_args)).rsrc_node = (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
                        rc = (0 as i32);
                    } else {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_reserve\0".as_ptr()) as *const u8), (1264 as i32), ((b"VFE:%d Duplicate hw ctxt mask: 0x%x for camif curr_mask_val: 0x%x\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(acquire_args)).hw_ctxt_mask, (*(vfe_priv)).hw_ctxt_mask);
 };
                        rc = ((22 as i32)).wrapping_neg();
                    }
                    break '__kf_loop_1;
                }
                if (((*(acquire_args)).res_id) == ((0 as u32))) {
                    path_hw_info = (((&raw mut (*(((*(top_priv)).common_data).hw_info)).vfe_full_hw_info)) as *mut cam_vfe_ver4_path_hw_info);
                } else {
                    if (((*(acquire_args)).res_id) == ((((8 as i32)) as u32))) {
                        path_hw_info = (((&raw mut (*(((*(top_priv)).common_data).hw_info)).pdlib_hw_info)) as *mut cam_vfe_ver4_path_hw_info);
                    } else {
                        path_hw_info = (((((*(((*(top_priv)).common_data).hw_info)).rdi_hw_info).wrapping_offset(((((*(acquire_args)).res_id).wrapping_sub((((3 as i32)) as u32)))) as isize))) as *mut cam_vfe_ver4_path_hw_info);
                    }
                }
                rc = cam_vfe_res_mux_init(top_priv, ((*(top_priv)).common_data).hw_intf, ((*(top_priv)).top_common).soc_info, ((path_hw_info) as *mut core::ffi::c_void), (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_reserve\0".as_ptr()) as *const u8), (1288 as i32), ((b"VFE:%u res %s mux init failed rc=%d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), rc);
 };
                    break '__kf_loop_1;
                }
                { let __lp = ((&raw mut (*(top_priv)).acquired_res_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
                vfe_priv = ((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_mux_ver4_data);
                if (((((((*(acquire_args)).res_id) == ((0 as u32)))) || ((((*(acquire_args)).res_id) >= ((((3 as i32)) as u32)))))) && ((((*(acquire_args)).res_id) < ((((10 as i32)) as u32))))) {
                    rc = cam_vfe_top_acquire_resource((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), ((args) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        cam_vfe_res_mux_deinit((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                        { let __lp = ((&raw mut (*(top_priv)).acquired_res_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((i) as u32))))) as u32))); *__lp = __nv; __nv };
                        break '__kf_loop_1;
                    }
                }
                rc = cam_vmrm_soc_acquire_resources((((((13824 as i32)) as u32)).wrapping_add((*(((*(top_priv)).common_data).hw_intf)).hw_idx)));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_reserve\0".as_ptr()) as *const u8), (1315 as i32), ((b"VFE[%u] acquire ownership failed\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx);
 };
                    cam_vfe_res_mux_deinit((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                    { let __lp = ((&raw mut (*(top_priv)).acquired_res_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((i) as u32))))) as u32))); *__lp = __nv; __nv };
                    break '__kf_loop_1;
                }
                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).cdm_ops = (*(acquire_args)).cdm_ops;
                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).tasklet_info = (*(args)).tasklet;
                (*(vfe_priv)).hw_ctxt_mask = (*(acquire_args)).hw_ctxt_mask;
                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (((2 as i32)) as u32);
                (*(acquire_args)).rsrc_node = (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
                rc = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 1339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_release(mut device_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut mux_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    if (((!(!(device_priv).is_null()))) || ((!(!(release_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_release\0".as_ptr()) as *const u8), (1349 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mux_res = ((release_args) as *mut cam_isp_resource_node);
    top_priv = ((device_priv) as *mut cam_vfe_top_ver4_priv);
    vfe_priv = (((*(mux_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_release\0".as_ptr()) as *const u8), (1358 as i32), ((b"VFE:%u Resource in state %d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(mux_res)).res_state);
 };
}
 };
    if (((*(mux_res)).res_state) < ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_release\0".as_ptr()) as *const u8), (1361 as i32), ((b"VFE:%u Error, Resource in Invalid res_state :%d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(mux_res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*((*(vfe_priv)).top_priv)).sof_ts_reg_addr)) as *mut cam_vfe_top_ver4_prim_sof_ts_reg_addr)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (*(mux_res)).res_state = (((1 as i32)) as u32);
    rc = cam_vmrm_soc_release_resources((((((13824 as i32)) as u32)).wrapping_add((*(((*(top_priv)).common_data).hw_intf)).hw_idx)));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_release\0".as_ptr()) as *const u8), (1373 as i32), ((b"VFE[%u] vmrm soc release resources failed\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx);
 };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(top_priv)).top_common).num_mux))) { break '__kf_loop_1; }
            if (((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node)) == (mux_res)) {
                cam_vfe_res_mux_deinit(mux_res);
                { let __lp = ((&raw mut (*(top_priv)).acquired_res_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((i) as u32))))) as u32))); *__lp = __nv; __nv };
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 1388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_start(mut device_priv: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut mux_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (((!(!(device_priv).is_null()))) || ((!(!(start_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_start\0".as_ptr()) as *const u8), (1399 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((device_priv) as *mut cam_vfe_top_ver4_priv);
    soc_info = ((*(top_priv)).top_common).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_start\0".as_ptr()) as *const u8), (1408 as i32), ((b"VFE:%u Error soc_private NULL\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mux_res = ((start_args) as *mut cam_isp_resource_node);
    hw_info = (((*((*(mux_res)).hw_intf)).hw_priv) as *mut cam_hw_info);
    if (((*(hw_info)).hw_state) == ((((1 as i32)) as u32))) {
        rc = cam_vfe_top_apply_clock_start_stop((((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_start\0".as_ptr()) as *const u8), (1420 as i32), ((b"VFE:%u Failed in applying start clock rc:%d\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, rc);
 };
            return rc;
        }
        rc = cam_vfe_top_apply_bw_start_stop((((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_start\0".as_ptr()) as *const u8), (1428 as i32), ((b"VFE:%u Failed in applying start bw rc:%d\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, rc);
 };
            return rc;
        }
        if ((*(mux_res)).start).is_some() {
            rc = (((*(mux_res)).start).unwrap_unchecked())(mux_res);
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_start\0".as_ptr()) as *const u8), (1437 as i32), ((b"VFE:%u Invalid res id:%d\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, (*(mux_res)).res_id);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(((*(top_priv)).common_data).common_reg)).num_perf_counters))) { break '__kf_loop_1; }
                if (!((((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_vfe_top_ver4_perf_counter_cfg)).wrapping_offset((i) as isize))).perf_counter_val) != 0)) {
                    continue '__kf_loop_1;
                }
                ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_vfe_top_ver4_perf_counter_cfg)).wrapping_offset((i) as isize))).dump_counter = ((1 as i32)) != 0;
                cam_io_w_mb(((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_vfe_top_ver4_perf_counter_cfg)).wrapping_offset((i) as isize))).perf_counter_val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*(((*(top_priv)).common_data).common_reg)).perf_count_reg)) as *mut cam_vfe_top_ver4_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_count_cfg) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_start\0".as_ptr()) as *const u8), (1452 as i32), ((b"VFE [%u] perf_count_%d: 0x%x\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, ((i).wrapping_add((1 as i32))), ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_vfe_top_ver4_perf_counter_cfg)).wrapping_offset((i) as isize))).perf_counter_val);
 };
}
 };
            }
        }
        if ((((*(top_priv)).diag_config_debug_val_0) & ((1 as u64)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_start\0".as_ptr()) as *const u8), (1457 as i32), ((b"Setting diag_cfg register on VFE%u to: 0x%llx\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, (*(top_priv)).diag_config_debug_val_0);
 };
}
 };
            cam_io_w_mb((((*(top_priv)).diag_config_debug_val_0) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(((*(top_priv)).common_data).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
            if ((((*(((*(top_priv)).common_data).common_reg)).diag_config_1) != 0) && (((((*(top_priv)).diag_config_debug_val_0) >> (((32 as i32)) as u32))) != 0)) {
                cam_io_w_mb((((((*(top_priv)).diag_config_debug_val_0) >> (((32 as i32)) as u32))) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(((*(top_priv)).common_data).common_reg)).diag_config_1) as isize) as *mut core::ffi::c_void));
            }
        }
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_start\0".as_ptr()) as *const u8), (1470 as i32), ((b"VFE:%u HW not powered up\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index);
 };
        rc = ((1 as i32)).wrapping_neg();
    }
    atomic_set((((&raw mut (*(top_priv)).overflow_pending)) as *mut atomic_t), (0 as i32));
    return rc;
}

// source line 1478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_stop(mut device_priv: *mut core::ffi::c_void, mut stop_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut mux_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (((!(!(device_priv).is_null()))) || ((!(!(stop_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_stop\0".as_ptr()) as *const u8), (1488 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((device_priv) as *mut cam_vfe_top_ver4_priv);
    soc_info = ((*(top_priv)).top_common).soc_info;
    mux_res = ((stop_args) as *mut cam_isp_resource_node);
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if (((*(mux_res)).res_id) < ((((10 as i32)) as u32))) {
        rc = (((*(mux_res)).stop).unwrap_unchecked())(mux_res);
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_stop\0".as_ptr()) as *const u8), (1501 as i32), ((b"VFE:%u Invalid res id:%d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(mux_res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((rc) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(top_priv)).top_common).num_mux))) { break '__kf_loop_1; }
                if ((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(mux_res)).res_id)) {
                    if (!(((*(top_priv)).top_common).skip_data_rst_on_stop)) {
                        (*((((&raw mut ((*(top_priv)).top_common).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
                    }
                    memset((((((((((&raw mut ((*(top_priv)).top_common).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (0 as i32), (608u64));
                    (*((((&raw mut ((*(top_priv)).top_common).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                    break '__kf_loop_1;
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(((*(top_priv)).common_data).common_reg)).num_perf_counters))) { break '__kf_loop_2; }
            if ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_vfe_top_ver4_perf_counter_cfg)).wrapping_offset((i) as isize))).dump_counter {
                cam_io_w_mb((0 as u32), (((base) as *mut u8).wrapping_offset((((*((((&raw mut (*(((*(top_priv)).common_data).common_reg)).perf_count_reg)) as *mut cam_vfe_top_ver4_perf_count_reg_offset)).wrapping_offset((i) as isize))).perf_count_cfg) as isize) as *mut core::ffi::c_void));
            }
            ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_vfe_top_ver4_perf_counter_cfg)).wrapping_offset((i) as isize))).dump_counter = ((0 as i32)) != 0;
        }
    }
    (*(top_priv)).diag_config_debug_val_0 = (0 as u64);
    if ((*(((*(top_priv)).common_data).hw_info)).num_pdaf_lcr_res) != 0 {
        cam_io_w((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(((*(top_priv)).common_data).common_reg)).pdaf_input_cfg_1) as isize) as *mut core::ffi::c_void));
    }
    atomic_set((((&raw mut (*(top_priv)).overflow_pending)) as *mut atomic_t), (0 as i32));
    return rc;
}

// source line 1539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_read(mut device_priv: *mut core::ffi::c_void, mut read_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 1545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_write(mut device_priv: *mut core::ffi::c_void, mut write_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 1551
unsafe extern "C" fn cam_vfe_top_apply_fcg_update(mut top_priv: *mut cam_vfe_top_ver4_priv, mut fcg_update: *mut cam_isp_hw_fcg_update, mut cdm_util_ops: *mut cam_cdm_utils_ops) -> i32 {
    let mut fcg_config: *mut cam_isp_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_config_internal);
    let mut fcg_ch_ctx: *mut cam_isp_ch_ctx_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    let mut fcg_pr: *mut cam_isp_predict_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_predict_fcg_config_internal);
    let mut hw_info: *mut cam_vfe_top_ver4_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_hw_info);
    let mut fcg_module_info: *mut cam_vfe_ver4_fcg_module_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_ver4_fcg_module_info);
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
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1567 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = ((*(top_priv)).common_data).hw_info;
        fcg_config = (((*(fcg_update)).data) as *mut cam_isp_fcg_config_internal);
        if (((!(!(hw_info).is_null()))) || ((!(!(fcg_config).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1574 as i32), ((b"Invalid config params\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        fcg_module_info = (*(hw_info)).fcg_module_info;
        if (!(!(fcg_module_info).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1580 as i32), ((b"Invalid FCG common data\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(fcg_config)).num_ch_ctx) > ((((3 as i32)) as u32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1586 as i32), ((b"out of bounds %d\0".as_ptr()) as *const u8), (*(fcg_config)).num_ch_ctx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        reg_val_pair = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(fcg_module_info)).max_reg_val_pair_size) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1592 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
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
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1594 as i32), ((b"Failed allocating memory for reg val pair\0".as_ptr()) as *const u8));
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
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1603 as i32), ((b"reg_val_pair %d exceeds the array limit %u\0".as_ptr()) as *const u8), j, (*(fcg_module_info)).max_reg_val_pair_size);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_mem;
                }
                fcg_ch_ctx = (((((*(fcg_config)).ch_ctx_fcg_configs).wrapping_offset((i) as isize))) as *mut cam_isp_ch_ctx_fcg_config_internal);
                if (!(!(fcg_ch_ctx).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1610 as i32), ((b"Failed in FCG channel/context dereference\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_mem;
                }
                fcg_pr = (((((*(fcg_ch_ctx)).predicted_fcg_configs).wrapping_offset(((((*(fcg_update)).prediction_idx).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut cam_isp_predict_fcg_config_internal);
                if ((((((*(fcg_ch_ctx)).fcg_enable_mask) as u64)) & ((1 as u64)))) != 0 {
                    match (((*(fcg_ch_ctx)).fcg_ch_ctx_id) as i128) {
                        1 => '__kf_sw_2: {
                            if (*(hw_info)).fcg_mc_supported {
                                {
                                    if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1629 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                    } else {
                                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_reg_ctxt_sel;
                                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*(fcg_module_info)).fcg_reg_ctxt_mask) & ((((*(fcg_ch_ctx)).fcg_ch_ctx_id) << (((*(fcg_module_info)).fcg_reg_ctxt_shift) as u32))));
                                    }
                                }
                                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1635 as i32), ((b"Program FCG registers for MC_TFE, ch_ctx_id: 0x%x, sel_wr: 0x%x\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id, (((*(fcg_module_info)).fcg_reg_ctxt_mask) & ((((*(fcg_ch_ctx)).fcg_ch_ctx_id) << (((*(fcg_module_info)).fcg_reg_ctxt_shift) as u32)))));
 };
}
 };
                            }
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1641 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_phase_index_cfg_0;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32))));
                                }
                            }
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1645 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_phase_index_cfg_1;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_pr)).phase_index_b;
                                }
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1651 as i32), ((b"Program FCG registers for IFE/MC_TFE, ch_ctx_id: 0x%x, phase_index_cfg_0: %u, phase_index_cfg_1: %u\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id, (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32)))), (*(fcg_pr)).phase_index_b);
 };
}
 };
                            break '__kf_sw_2;
                        },
                        2 | 4 => '__kf_sw_2: {
                            if (!((*(hw_info)).fcg_mc_supported)) {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1658 as i32), ((b"No support for multi context for FCG on ch_ctx_id: 0x%x\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_free_mem;
                            }
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1668 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_reg_ctxt_sel;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*(fcg_module_info)).fcg_reg_ctxt_mask) & ((((*(fcg_ch_ctx)).fcg_ch_ctx_id) << (((*(fcg_module_info)).fcg_reg_ctxt_shift) as u32))));
                                }
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1674 as i32), ((b"Program FCG registers for MC_TFE, ch_ctx_id: 0x%x, sel_wr: 0x%x\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id, (((*(fcg_module_info)).fcg_reg_ctxt_mask) & ((((*(fcg_ch_ctx)).fcg_ch_ctx_id) << (((*(fcg_module_info)).fcg_reg_ctxt_shift) as u32)))));
 };
}
 };
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1680 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_phase_index_cfg_0;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32))));
                                }
                            }
                            {
                                if core::hint::unlikely(((((j) as u32)) >= ((((*(fcg_module_info)).max_reg_val_pair_size).wrapping_sub((((1 as i32)) as u32)))))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1684 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (*(fcg_module_info)).max_reg_val_pair_size, j, ((j).wrapping_add((1 as i32))));
 };
                                } else {
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_module_info)).fcg_phase_index_cfg_1;
                                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(fcg_pr)).phase_index_b;
                                }
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1690 as i32), ((b"Program FCG registers for MC_TFE, ch_ctx_id: 0x%x, phase_index_cfg_0: %u, phase_index_cfg_1: %u\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id, (((*(fcg_pr)).phase_index_r) | ((((*(fcg_pr)).phase_index_g) << ((fcg_index_shift) as u32)))), (*(fcg_pr)).phase_index_b);
 };
}
 };
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1694 as i32), ((b"Unsupported ch_ctx_id: 0x%x\0".as_ptr()) as *const u8), (*(fcg_ch_ctx)).fcg_ch_ctx_id);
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
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1710 as i32), ((b"Failed! Buf size:%d is wrong, expected size: %d\0".as_ptr()) as *const u8), (*(fcg_update)).cmd_size, ((size).wrapping_mul((((4 as i32)) as u32))));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_free_mem;
            }
            (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())((((*(fcg_update)).cmd_buf_addr) as *mut u32), num_regval_pairs, reg_val_pair);
        } else {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_top_apply_fcg_update\0".as_ptr()) as *const u8), (1719 as i32), ((b"No reg val pairs\0".as_ptr()) as *const u8));
 };
        }
    } // label: free_mem
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((reg_val_pair) as *const core::ffi::c_void)); } } else { { kvfree(((reg_val_pair) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 1727
unsafe extern "C" fn cam_vfe_top_get_fcg_buf_size(mut top_priv: *mut cam_vfe_top_ver4_priv, mut fcg_get_size: *mut cam_isp_hw_fcg_get_size, mut cdm_util_ops: *mut cam_cdm_utils_ops) -> i32 {
    let mut hw_info: *mut cam_vfe_top_ver4_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_hw_info);
    let mut fcg_module_info: *mut cam_vfe_ver4_fcg_module_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_ver4_fcg_module_info);
    let mut num_types: u32 = 0 as u32;
    let mut num_reg_val: u32 = 0 as u32;
    if (!(!(top_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_get_fcg_buf_size\0".as_ptr()) as *const u8), (1737 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = ((*(top_priv)).common_data).hw_info;
    if (!(!(hw_info).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_get_fcg_buf_size\0".as_ptr()) as *const u8), (1743 as i32), ((b"Invalid config params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((*(hw_info)).fcg_supported))) && ((!((*(hw_info)).fcg_mc_supported)))) {
        (*(fcg_get_size)).fcg_supported = ((0 as i32)) != 0;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_get_fcg_buf_size\0".as_ptr()) as *const u8), (1750 as i32), ((b"FCG is not supported by hardware\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    fcg_module_info = (*(hw_info)).fcg_module_info;
    (*(fcg_get_size)).fcg_supported = ((1 as i32)) != 0;
    num_types = (*(fcg_get_size)).num_types;
    if ((num_types) == ((0 as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_get_fcg_buf_size\0".as_ptr()) as *const u8), (1758 as i32), ((b"Number of types(STATS/PHASE) requested is empty\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    num_reg_val = ((num_types).wrapping_mul((*(fcg_module_info)).fcg_type_size));
    if (*(hw_info)).fcg_mc_supported {
        { let __old = num_reg_val; let __nv = __old.wrapping_add((*(fcg_get_size)).num_ctxs); num_reg_val = __nv; __nv };
    }
    (*(fcg_get_size)).kmd_size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_reg_val);
    return (0 as i32);
}

// source line 1773
unsafe extern "C" fn cam_vfe_top_fcg_config(mut top_priv: *mut cam_vfe_top_ver4_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut fcg_cmd: *mut cam_isp_hw_fcg_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_fcg_cmd);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut rc: i32 = 0 as i32;
    if ((((arg_size) as u64)) != ((40u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_fcg_config\0".as_ptr()) as *const u8), (1784 as i32), ((b"Invalid cmd size, arg_size: %u, expected size: %u\0".as_ptr()) as *const u8), arg_size, (40u64));
 };
        return ((22 as i32)).wrapping_neg();
    }
    fcg_cmd = ((cmd_args) as *mut cam_isp_hw_fcg_cmd);
    if (((!(!(fcg_cmd).is_null()))) || ((!(!((*(fcg_cmd)).res).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_fcg_config\0".as_ptr()) as *const u8), (1790 as i32), ((b"Invalid cmd args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(fcg_cmd)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_fcg_config\0".as_ptr()) as *const u8), (1797 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(fcg_cmd)).get_size_flag {
        let mut fcg_get_size: *mut cam_isp_hw_fcg_get_size = (((&raw mut ((*(fcg_cmd)).u).fcg_get_size)) as *mut cam_isp_hw_fcg_get_size);
        rc = cam_vfe_top_get_fcg_buf_size(top_priv, fcg_get_size, cdm_util_ops);
    } else {
        let mut fcg_update: *mut cam_isp_hw_fcg_update = (((&raw mut ((*(fcg_cmd)).u).fcg_update)) as *mut cam_isp_hw_fcg_update);
        rc = cam_vfe_top_apply_fcg_update(top_priv, fcg_update, cdm_util_ops);
    }
    return rc;
}

// source line 1816
unsafe extern "C" fn cam_vfe_top_ver4_update_sof_debug(mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut sof_irq_args: *mut cam_vfe_enable_sof_irq_args = ((cmd_args) as *mut cam_vfe_enable_sof_irq_args);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut mux_data: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut enable_sof_irq: bool = false;
    let mut sof_irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    if ((((arg_size) as u64)) != ((16u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_update_sof_debug\0".as_ptr()) as *const u8), (1828 as i32), ((b"Invalid arg size expected: %zu actual: %zu\0".as_ptr()) as *const u8), (16u64), arg_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (sof_irq_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    res = (*(sof_irq_args)).res;
    enable_sof_irq = (*(sof_irq_args)).enable_sof_irq_debug;
    mux_data = (((*(res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    if ((*(mux_data)).frame_irq_handle) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_update_sof_debug\0".as_ptr()) as *const u8), (1840 as i32), ((b"Frame IRQ (including SOF) is enabled, no SOF IRQ registration is needed\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    (*((((&raw mut (sof_irq_mask))) as *mut u32)).wrapping_offset(((*((*(mux_data)).common_reg)).frame_timing_irq_reg_idx) as isize)) = (*((*(mux_data)).reg_data)).sof_irq_mask;
    (*(mux_data)).enable_sof_irq_debug = enable_sof_irq;
    if ((*(mux_data)).sof_irq_handle) != 0 {
        cam_irq_controller_update_irq((*((*(mux_data)).top_priv)).vfe_irq_controller, (((*(mux_data)).sof_irq_handle) as u32), enable_sof_irq, (((&raw mut (sof_irq_mask))) as *mut u32));
    }
    return (0 as i32);
}

// source line 1856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_process_cmd(mut device_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    if (((!(!(device_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_process_cmd\0".as_ptr()) as *const u8), (1865 as i32), ((b"Error, Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((device_priv) as *mut cam_vfe_top_ver4_priv);
    soc_info = ((*(top_priv)).top_common).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_process_cmd\0".as_ptr()) as *const u8), (1874 as i32), ((b"VFE:%u Error soc_private NULL\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_vfe_top_ver4_mux_get_base(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = cam_vfe_top_ver4_mux_get_reg_update(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            rc = cam_vfe_top_ver4_get_data(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            rc = cam_vfe_top_clock_update((((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        57 => '__kf_sw_1: {
            atomic_set((((&raw mut (*(top_priv)).overflow_pending)) as *mut atomic_t), (1 as i32));
            rc = cam_vfe_top_ver4_print_overflow_debug_info(top_priv, cmd_args);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            rc = cam_vfe_top_fs_update(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            rc = cam_vfe_top_bw_update(soc_private, (((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            rc = cam_vfe_top_bw_update_v2(soc_private, (((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            rc = cam_vfe_top_bw_control(soc_private, (((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            rc = cam_vfe_core_config_control(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        59 => '__kf_sw_1: {
            rc = cam_vfe_top_ver4_get_path_port_map(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        65 => '__kf_sw_1: {
            rc = cam_vfe_top_apply_clk_bw_update((((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        66 => '__kf_sw_1: {
            rc = cam_vfe_init_config_update(cmd_args, arg_size);
            break '__kf_sw_1;
        },
        71 => '__kf_sw_1: {
            rc = cam_vfe_top_ver4_pdaf_lcr_config(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            {
                let mut ife_cap: *mut cam_isp_hw_cap = ((cmd_args) as *mut cam_isp_hw_cap);
                (*(ife_cap)).num_perf_counters = (*(((*(top_priv)).common_data).common_reg)).num_perf_counters;
                if ((((((*(((*(top_priv)).common_data).hw_info)).fcg_supported) as i32)) != 0) || (((((*(((*(top_priv)).common_data).hw_info)).fcg_mc_supported) as i32)) != 0)) {
                    (*(ife_cap)).fcg_supported = ((1 as i32)) != 0;
                    (*(ife_cap)).max_fcg_ch_ctx = (*((*(((*(top_priv)).common_data).hw_info)).fcg_module_info)).max_fcg_ch_ctx;
                    (*(ife_cap)).max_fcg_predictions = (*((*(((*(top_priv)).common_data).hw_info)).fcg_module_info)).max_fcg_predictions;
                }
            }
            break '__kf_sw_1;
        },
        60 => '__kf_sw_1: {
            {
                let mut i: i32 = 0 as i32;
                let mut max_counters: u32 = (*(((*(top_priv)).common_data).common_reg)).num_perf_counters;
                let mut debug_cfg: *mut cam_vfe_generic_debug_config = ((cmd_args) as *mut cam_vfe_generic_debug_config);
                if (((*(debug_cfg)).num_counters) <= (max_counters)) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < (max_counters))) { break '__kf_loop_2; }
                            ((*((((&raw mut (*(top_priv)).perf_counters)) as *mut cam_vfe_top_ver4_perf_counter_cfg)).wrapping_offset((i) as isize))).perf_counter_val = (*((((&raw mut (*(debug_cfg)).vfe_perf_counter_val)) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                }
                (*(top_priv)).enable_ife_frame_irqs = (*(debug_cfg)).enable_ife_frame_irqs;
                (*(top_priv)).diag_config_debug_val_0 = (*(debug_cfg)).diag_config;
            }
            break '__kf_sw_1;
        },
        78 => '__kf_sw_1: {
            {
                let mut sof_addr_args: *mut cam_ife_csid_ts_reg_addr = ((cmd_args) as *mut cam_ife_csid_ts_reg_addr);
                if (*(sof_addr_args)).get_addr {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_process_cmd\0".as_ptr()) as *const u8), (1969 as i32), ((b"VFE does not support get of primary SOF ts addr\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                } else {
                    rc = cam_vfe_top_ver4_set_primary_sof_timer_reg_addr(top_priv, ((sof_addr_args) as *mut core::ffi::c_void));
                }
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            rc = cam_vfe_top_fcg_config(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            rc = cam_vfe_top_ver4_update_sof_debug(cmd_args, arg_size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_process_cmd\0".as_ptr()) as *const u8), (1985 as i32), ((b"VFE:%u Error, Invalid cmd:%d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1992
unsafe extern "C" fn cam_vfe_get_evt_payload(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        rc = (0 as i32);
        spin_lock((((&raw mut (*(vfe_priv)).spin_lock)) as *mut spinlock));
        if (list_empty((((((&raw mut (*(vfe_priv)).free_payload_list)) as *mut list_head)) as *const list_head))) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_get_evt_payload\0".as_ptr()) as *const u8), (2000 as i32), ((b"No free VFE event payload\0".as_ptr()) as *const u8));
 };
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(evt_payload)) = { {
}
((((((((*((((&raw mut (*(vfe_priv)).free_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_vfe_top_irq_evt_payload) };
        list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
    } // label: done
    spin_unlock((((&raw mut (*(vfe_priv)).spin_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 2013
unsafe extern "C" fn cam_vfe_top_put_evt_payload(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(vfe_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_put_evt_payload\0".as_ptr()) as *const u8), (2020 as i32), ((b"Invalid param core_info NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_put_evt_payload\0".as_ptr()) as *const u8), (2024 as i32), ((b"VFE:%u No payload to put\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (88u64)) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(vfe_priv)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), (((&raw mut (*(vfe_priv)).free_payload_list)) as *mut list_head));
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    spin_unlock_irqrestore((((&raw mut (*(vfe_priv)).spin_lock)) as *mut spinlock), flags);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_put_evt_payload\0".as_ptr()) as *const u8), (2034 as i32), ((b"VFE:%u Done\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx);
 };
}
 };
    return (0 as i32);
}

// source line 2038
unsafe extern "C" fn cam_vfe_handle_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vfe_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    vfe_res = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    vfe_priv = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_handle_irq_top_half\0".as_ptr()) as *const u8), (2054 as i32), ((b"VFE:%u IRQ status_%u: 0x%X\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, i, (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)));
 };
}
 };
        }
    }
    rc = cam_vfe_get_evt_payload(vfe_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_2; }
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_handle_irq_top_half\0".as_ptr()) as *const u8), (2062 as i32), ((b"VFE:%u IRQ status_%u: 0x%X\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, i, (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)));
 };
 };
            }
        }
        return rc;
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(evt_payload)).reg_val = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_3; }
            (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
        }
    }
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) & ((*((*(vfe_priv)).reg_data)).sof_irq_mask))) != 0 {
        if ((!(((*((*(vfe_priv)).top_priv)).sof_ts_reg_addr).curr0_ts_addr).is_null()) && (!(((*((*(vfe_priv)).top_priv)).sof_ts_reg_addr).curr1_ts_addr).is_null())) {
            ((*(evt_payload)).ts).sof_ts = ((cam_io_r_mb(((*((*(vfe_priv)).top_priv)).sof_ts_reg_addr).curr1_ts_addr)) as u64);
            ((*(evt_payload)).ts).sof_ts = ((((((*(evt_payload)).ts).sof_ts) << (((32 as i32)) as u32))) | (((cam_io_r_mb(((*((*(vfe_priv)).top_priv)).sof_ts_reg_addr).curr0_ts_addr)) as u64)));
        }
        trace_cam_log_event(((b"SOF\0".as_ptr()) as *const u8), ((b"TOP_HALF\0".as_ptr()) as *const u8), (((*((*(th_payload)).evt_status_arr).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) as u64), (((*((*(vfe_res)).hw_intf)).hw_idx) as u64));
    }
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) & ((*((*(vfe_priv)).reg_data)).epoch0_irq_mask))) != 0 {
        trace_cam_log_event(((b"EPOCH0\0".as_ptr()) as *const u8), ((b"TOP_HALF\0".as_ptr()) as *const u8), (((*((*(th_payload)).evt_status_arr).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) as u64), (((*((*(vfe_res)).hw_intf)).hw_idx) as u64));
    }
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) & ((*((*(vfe_priv)).reg_data)).eof_irq_mask))) != 0 {
        trace_cam_log_event(((b"EOF\0".as_ptr()) as *const u8), ((b"TOP_HALF\0".as_ptr()) as *const u8), (((*((*(th_payload)).evt_status_arr).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) as u64), (((*((*(vfe_res)).hw_intf)).hw_idx) as u64));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_handle_irq_top_half\0".as_ptr()) as *const u8), (2104 as i32), ((b"VFE:%u Exit\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx);
 };
}
 };
    return rc;
}

// source line 2108
unsafe extern "C" fn cam_vfe_irq_status_to_event(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut irq_status: u32, mut sof: *mut bool, mut epoch: *mut bool, mut eof: *mut bool) {
    (*(sof)) = (((irq_status) & ((*((*(vfe_priv)).reg_data)).sof_irq_mask))) != 0;
    (*(epoch)) = (((irq_status) & ((*((*(vfe_priv)).reg_data)).epoch0_irq_mask))) != 0;
    (*(eof)) = (((irq_status) & ((*((*(vfe_priv)).reg_data)).eof_irq_mask))) != 0;
}

// source line 2116
unsafe extern "C" fn cam_vfe_top_ver4_fsm_next_state(mut res: *mut cam_isp_resource_node, mut state: u32) -> u32 {
    match ((state) as i128) {
        0 => '__kf_sw_1: {
            return (((if ((((*(res)).is_rdi_primary_res) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (0 as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 2133
unsafe extern "C" fn cam_vfe_top_ver4_fsm_state_to_string(mut state: u32) -> *const u8 {
    match ((state) as i128) {
        0 => '__kf_sw_1: {
            return ((b"SOF\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"EPOCH\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"EOF\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 2149
unsafe extern "C" fn cam_vfe_handle_sof(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut payload: *mut cam_vfe_top_irq_evt_payload, mut evt_info: *mut cam_isp_hw_event_info) -> i32 {
    if ((((((*(vfe_priv)).enable_sof_irq_debug) as i32)) != 0) && ((((*(vfe_priv)).irq_debug_cnt) <= ((((2 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_handle_sof\0".as_ptr()) as *const u8), (2158 as i32), ((b"VFE:%u Received SOF at [%lld: %09lld]\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx, (((*(payload)).ts).mono_time).tv_sec, (((*(payload)).ts).mono_time).tv_nsec);
 };
        { let __lp = ((&raw mut (*(vfe_priv)).irq_debug_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((*(vfe_priv)).irq_debug_cnt) == ((((2 as i32)) as u32))) {
            let mut sof_irq_args: cam_vfe_enable_sof_irq_args = core::mem::zeroed::<cam_vfe_enable_sof_irq_args>();
            (*(vfe_priv)).irq_debug_cnt = (0 as u32);
            if (((*(evt_info)).res_id) >= ((((7 as i32)) as u32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_handle_sof\0".as_ptr()) as *const u8), (2169 as i32), ((b"VFE:%u inval res_id for mux_rsrc:%d\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx, (*(evt_info)).res_id);
 };
                return ((22 as i32)).wrapping_neg();
            }
            (sof_irq_args).res = (((((((&raw mut ((*((*(vfe_priv)).top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset(((*(evt_info)).res_id) as isize))) as *mut cam_isp_resource_node);
            (sof_irq_args).enable_sof_irq_debug = ((0 as i32)) != 0;
            cam_vfe_top_ver4_update_sof_debug((((((&raw mut (sof_irq_args))) as *mut cam_vfe_enable_sof_irq_args)) as *mut core::ffi::c_void), (((16u64)) as u32));
        }
    } else {
        let mut frm_irq_status: u32 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize));
        let mut hw_ctxt_id: i32 = ((1 as i32)).wrapping_neg();
        if (*((*(vfe_priv)).reg_data)).is_mc_path {
            hw_ctxt_id = cam_vfe_top_ver4_get_hw_ctxt_from_irq_status(vfe_priv, frm_irq_status);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_handle_sof\0".as_ptr()) as *const u8), (2190 as i32), ((b"VFE:%u is_mc:%s hw_ctxt:%d Received SOF\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx, (if ((((*((*(vfe_priv)).reg_data)).is_mc_path) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), hw_ctxt_id);
 };
}
 };
        ((*(vfe_priv)).sof_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
        ((*(vfe_priv)).sof_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
    }
    { let __lp = ((&raw mut (*((*(vfe_priv)).top_priv)).sof_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 2199
unsafe extern "C" fn cam_vfe_handle_epoch(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut payload: *mut cam_vfe_top_irq_evt_payload, mut evt_info: *mut cam_isp_hw_event_info) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_handle_epoch\0".as_ptr()) as *const u8), (2203 as i32), ((b"VFE:%u Received EPOCH\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx);
 };
}
 };
    (*(evt_info)).reg_val = (*(payload)).reg_val;
    ((*(vfe_priv)).epoch_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
    ((*(vfe_priv)).epoch_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
    return (0 as i32);
}

// source line 2211
unsafe extern "C" fn cam_vfe_handle_eof(mut vfe_priv: *mut cam_vfe_mux_ver4_data, mut payload: *mut cam_vfe_top_irq_evt_payload, mut evt_info: *mut cam_isp_hw_event_info) -> i32 {
    let mut frm_irq_status: u32 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize));
    let mut hw_ctxt_id: i32 = ((1 as i32)).wrapping_neg();
    if (*((*(vfe_priv)).reg_data)).is_mc_path {
        hw_ctxt_id = cam_vfe_top_ver4_get_hw_ctxt_from_irq_status(vfe_priv, frm_irq_status);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_handle_eof\0".as_ptr()) as *const u8), (2224 as i32), ((b"VFE:%u is_mc:%s hw_ctxt:%d Received EOF\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx, (if ((((*((*(vfe_priv)).reg_data)).is_mc_path) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), hw_ctxt_id);
 };
}
 };
    ((*(vfe_priv)).eof_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
    ((*(vfe_priv)).eof_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
    return (0 as i32);
}

// source line 2232
unsafe extern "C" fn __cam_vfe_handle_frame_timing_irqs(mut vfe_res: *mut cam_isp_resource_node, mut event: bool, mut event_type: u32, mut handle_irq_fn: Option<unsafe extern "C" fn(*mut cam_vfe_mux_ver4_data, *mut cam_vfe_top_irq_evt_payload, *mut cam_isp_hw_event_info) -> i32>, mut payload: *mut cam_vfe_top_irq_evt_payload, mut evt_info: *mut cam_isp_hw_event_info) -> i32 {
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    if (!(event)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_vfe_handle_frame_timing_irqs\0".as_ptr()) as *const u8), (2240 as i32), ((b"VFE:%u missed %s\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx, cam_isp_hw_evt_type_to_string(event_type));
 };
    } else {
        ((handle_irq_fn).unwrap_unchecked())(vfe_priv, payload, evt_info);
        if (((!((*((*(vfe_priv)).top_priv)).enable_ife_frame_irqs))) && (((*(vfe_priv)).event_cb).is_some())) {
            (((*(vfe_priv)).event_cb).unwrap_unchecked())((*(vfe_priv)).r#priv, event_type, ((evt_info) as *mut core::ffi::c_void));
        }
    }
    (*(vfe_priv)).fsm_state = cam_vfe_top_ver4_fsm_next_state(vfe_res, (*(vfe_priv)).fsm_state);
    return (0 as i32);
}

// source line 2252
unsafe extern "C" fn cam_vfe_handle_frame_timing_irqs(mut vfe_res: *mut cam_isp_resource_node, mut irq_status: u32, mut payload: *mut cam_vfe_top_irq_evt_payload, mut evt_info: *mut cam_isp_hw_event_info) -> i32 {
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    let mut sof: bool = false;
    let mut epoch: bool = false;
    let mut eof: bool = false;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    cam_vfe_irq_status_to_event(vfe_priv, irq_status, (((&raw mut (sof))) as *mut bool), (((&raw mut (epoch))) as *mut bool), (((&raw mut (eof))) as *mut bool));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_handle_frame_timing_irqs\0".as_ptr()) as *const u8), (2262 as i32), ((b"VFE:%u SOF:%s EPOCH:%s EOF:%s\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx, (if (((sof) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (((epoch) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (((eof) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    i = (((((if (((sof) as i32)) != 0 { (1 as i32) } else { (0 as i32) })).wrapping_add((if (((epoch) as i32)) != 0 { (1 as i32) } else { (0 as i32) })))).wrapping_add((if (((eof) as i32)) != 0 { (1 as i32) } else { (0 as i32) })));
    j = i;
    if ((((i) as u32)) == ((*(vfe_priv)).n_frame_irqs)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_handle_frame_timing_irqs\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"cam_vfe_handle_frame_timing_irqs\0".as_ptr()) as *const u8), (2268 as i32), ((b"VFE:%u top-half delay\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx);
 };
 };
    }
    '__kf_loop_1: while ((i) > ((0 as i32))) {
        let mut event: bool = false;
        let mut event_type: u32 = 0 as u32;
        let mut handle_irq_fn: Option<unsafe extern "C" fn(*mut cam_vfe_mux_ver4_data, *mut cam_vfe_top_irq_evt_payload, *mut cam_isp_hw_event_info) -> i32> = (Option::<unsafe extern "C" fn(*mut cam_vfe_mux_ver4_data, *mut cam_vfe_top_irq_evt_payload, *mut cam_isp_hw_event_info) -> i32>::None);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((((2 as i32)) as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_handle_frame_timing_irqs\0".as_ptr()) as *const u8), (2276 as i32), ((b"VFE:%u enter state:%s (%d/%d)\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx, cam_vfe_top_ver4_fsm_state_to_string((*(vfe_priv)).fsm_state), i, j);
 };
}
 };
        match (((*(vfe_priv)).fsm_state) as i128) {
            0 => '__kf_sw_2: {
                event = sof;
                event_type = (((1 as i32)) as u32);
                handle_irq_fn = Some(cam_vfe_handle_sof);
                break '__kf_sw_2;
            },
            1 => '__kf_sw_2: {
                event = epoch;
                event_type = (((3 as i32)) as u32);
                handle_irq_fn = Some(cam_vfe_handle_epoch);
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                event = eof;
                event_type = (((4 as i32)) as u32);
                handle_irq_fn = Some(cam_vfe_handle_eof);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_handle_frame_timing_irqs\0".as_ptr()) as *const u8), (2296 as i32), ((b"VFE:%u frame state machine in invalid state\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx);
 };
                return ((22 as i32)).wrapping_neg();
            },
        }
        if event {
            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        }
        __cam_vfe_handle_frame_timing_irqs(vfe_res, event, event_type, handle_irq_fn, payload, evt_info);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((((2 as i32)) as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_handle_frame_timing_irqs\0".as_ptr()) as *const u8), (2308 as i32), ((b"VFE:%u exit state:%s (%d/%d)\0".as_ptr()) as *const u8), (*((*(vfe_priv)).hw_intf)).hw_idx, cam_vfe_top_ver4_fsm_state_to_string((*(vfe_priv)).fsm_state), i, j);
 };
}
 };
    }
    return (0 as i32);
}

// source line 2314
unsafe extern "C" fn cam_vfe_handle_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = ((-1i128) as i32);
    let mut vfe_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut sof_and_boot_time: cam_isp_sof_ts_data = core::mem::zeroed::<cam_isp_sof_ts_data>();
    let mut irq_status: [u32; 5] = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut frame_timing_mask: u32 = 0 as u32;
    let mut i: i32 = (0 as i32);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (2330 as i32), ((b"Invalid params handle_priv:%pK, evt_payload_priv:%pK\0".as_ptr()) as *const u8), handler_priv, evt_payload_priv);
 };
        return ret;
    }
    vfe_res = ((handler_priv) as *mut cam_isp_resource_node);
    vfe_priv = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    payload = ((evt_payload_priv) as *mut cam_vfe_top_irq_evt_payload);
    if (atomic_read((((((&raw mut (*((*(vfe_priv)).top_priv)).overflow_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (2341 as i32), ((b"VFE:%u Handling overflow, Ignore bottom half\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx);
 };
        cam_vfe_top_put_evt_payload(vfe_priv, (((&raw mut (payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
        return (1 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    (sof_and_boot_time).boot_time = ((*(payload)).ts).mono_time;
    (sof_and_boot_time).sof_ts = ((*(payload)).ts).sof_ts;
    (evt_info).hw_idx = (*((*(vfe_res)).hw_intf)).hw_idx;
    (evt_info).hw_type = (((2 as i32)) as u32);
    (evt_info).res_id = (*(vfe_res)).res_id;
    (evt_info).res_type = (*(vfe_res)).res_type;
    (evt_info).reg_val = (0 as u32);
    (evt_info).event_data = (((((&raw mut (sof_and_boot_time))) as *mut cam_isp_sof_ts_data)) as *mut core::ffi::c_void);
    frame_timing_mask = (((((*((*(vfe_priv)).reg_data)).sof_irq_mask) | ((*((*(vfe_priv)).reg_data)).epoch0_irq_mask))) | ((*((*(vfe_priv)).reg_data)).eof_irq_mask));
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) & (frame_timing_mask))) != 0 {
        ret = cam_vfe_handle_frame_timing_irqs(vfe_res, (((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) & (frame_timing_mask)), payload, (((&raw mut (evt_info))) as *mut cam_isp_hw_event_info));
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((*((*(vfe_priv)).reg_data)).error_irq_mask))) != 0 {
        (err_evt_info).err_type = (((3 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        if ((*(vfe_priv)).event_cb).is_some() {
            (((*(vfe_priv)).event_cb).unwrap_unchecked())((*(vfe_priv)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        cam_vfe_top_ver4_print_top_irq_error(vfe_priv, payload, (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*(vfe_res)).res_id);
        cam_vfe_top_ver4_print_error_irq_timestamps(vfe_priv, (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
        cam_vfe_top_ver4_print_debug_regs((*(vfe_priv)).top_priv);
        ret = ((-1i128) as i32);
    }
    if ((((((*((*(vfe_priv)).top_priv)).diag_config_debug_val_0) & ((1 as u64)))) != 0) && (((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((*((*(vfe_priv)).reg_data)).sof_irq_mask))) != 0)) {
        cam_vfe_top_ver4_print_diag_sensor_frame_count_info(vfe_priv, payload, (0 as u32), (*(vfe_res)).res_id, ((0 as i32)) != 0);
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) & ((*((*(vfe_priv)).reg_data)).eof_irq_mask))) != 0 {
        cam_vfe_top_dump_perf_counters(((b"EOF\0".as_ptr()) as *const u8), (((((&raw mut (*(vfe_res)).res_name)) as *mut u8)) as *const u8), (*(vfe_priv)).top_priv);
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((*((*(vfe_priv)).common_reg)).frame_timing_irq_reg_idx) as isize))) & ((*((*(vfe_priv)).reg_data)).sof_irq_mask))) != 0 {
        cam_vfe_top_dump_perf_counters(((b"SOF\0".as_ptr()) as *const u8), (((((&raw mut (*(vfe_res)).res_name)) as *mut u8)) as *const u8), (*(vfe_priv)).top_priv);
    }
    cam_vfe_top_put_evt_payload(vfe_priv, (((&raw mut (payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (2410 as i32), ((b"VFE:%u returning status = %d\0".as_ptr()) as *const u8), (evt_info).hw_idx, ret);
 };
}
 };
    return ret;
}

// source line 2414
unsafe extern "C" fn cam_vfe_ver4_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut vfe_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut error_flag: bool = ((0 as i32)) != 0;
    vfe_res = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    vfe_priv = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize))) & ((*((*(vfe_priv)).reg_data)).error_irq_mask))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_ver4_err_irq_top_half\0".as_ptr()) as *const u8), (2436 as i32), ((b"VFE:%u Err IRQ status_0: 0x%X\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_ver4_err_irq_top_half\0".as_ptr()) as *const u8), (2438 as i32), ((b"Stopping further IRQ processing from VFE:%u\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx);
 };
        cam_irq_controller_disable_all((*((*(vfe_priv)).top_priv)).vfe_irq_controller);
        error_flag = ((1 as i32)) != 0;
    }
    rc = cam_vfe_get_evt_payload(vfe_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        return rc;
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    if error_flag {
        ((*(vfe_priv)).error_ts).tv_sec = (((*(evt_payload)).ts).mono_time).tv_sec;
        ((*(vfe_priv)).error_ts).tv_nsec = (((*(evt_payload)).ts).mono_time).tv_nsec;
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
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 2464
unsafe extern "C" fn cam_vfe_resource_start(mut vfe_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut val: u32 = 0 as u32;
    let mut epoch_factor: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut err_irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut sof_irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    '__lbl_skip_frame_irq_subscribe: {
        '__lbl_skip_core_cfg: {
            val = (0 as u32);
            epoch_factor = (((50 as i32)) as u32);
            rc = (0 as i32);
            if (!(!(vfe_res).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_start\0".as_ptr()) as *const u8), (2475 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(vfe_res)).res_state) != ((((2 as i32)) as u32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_start\0".as_ptr()) as *const u8), (2481 as i32), ((b"VFE:%u Error, Invalid camif res res_state:%d\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, (*(vfe_res)).res_state);
 };
                return ((22 as i32)).wrapping_neg();
            }
            memset((((((&raw mut (err_irq_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
            memset((((((&raw mut (irq_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
            memset((((((&raw mut (sof_irq_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
            rsrc_data = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
            cam_io_w_mb((*((*(rsrc_data)).reg_data)).top_debug_cfg_en, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).top_debug_cfg) as isize) as *mut core::ffi::c_void));
            if ((((((((*(rsrc_data)).is_lite) as i32)) != 0) || ((!((*(rsrc_data)).is_pixel_path))))) || (((((((*((*(rsrc_data)).common_reg)).capabilities) as u64)) & ((1 as u64)))) != 0)) {
                break '__lbl_skip_core_cfg;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_resource_start\0".as_ptr()) as *const u8), (2505 as i32), ((b"VFE:%u TOP core_cfg0: 0x%x core_cfg1: 0x%x\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, cam_io_r_mb(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg_0) as isize) as *mut core::ffi::c_void)), cam_io_r_mb(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg_1) as isize) as *mut core::ffi::c_void)));
 };
}
 };
            if ((((*(rsrc_data)).epoch_factor) != 0) && ((((*(rsrc_data)).epoch_factor) <= ((((100 as i32)) as u32))))) {
                epoch_factor = (*(rsrc_data)).epoch_factor;
            }
            val = { let __a: u32 = (((((((*(rsrc_data)).last_line).wrapping_add((*(rsrc_data)).vbi_value))).wrapping_sub((*(rsrc_data)).first_line))).wrapping_mul(epoch_factor)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if ((val) > ((*(rsrc_data)).last_line)) {
                val = (*(rsrc_data)).last_line;
            }
            if ((((((*(rsrc_data)).horizontal_bin) != 0) || (((*(rsrc_data)).qcfa_bin) != 0))) || (((((*(rsrc_data)).sfe_binned_epoch_cfg) as i32)) != 0)) {
                { let __old = val; let __nv = (__old >> (((1 as i32)) as u32)); val = __nv; __nv };
            }
            cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).epoch_height_cfg) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_resource_start\0".as_ptr()) as *const u8), (2526 as i32), ((b"VFE:%u height [0x%x : 0x%x] vbi_val: 0x%x epoch_factor: %u%% epoch_line_cfg: 0x%x\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, (*(rsrc_data)).first_line, (*(rsrc_data)).last_line, (*(rsrc_data)).vbi_value, epoch_factor, val);
 };
}
 };
        } // label: skip_core_cfg
        if ((((((*((*(rsrc_data)).common_reg)).capabilities) as u64)) & ((2 as u64)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_resource_start\0".as_ptr()) as *const u8), (2533 as i32), ((b"VFE:%u TOP core_mux_cfg: 0x%x\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, cam_io_r_mb(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_mux_cfg) as isize) as *mut core::ffi::c_void)));
 };
}
 };
        }
        (*(vfe_res)).res_state = (((4 as i32)) as u32);
        (*((*(rsrc_data)).top_priv)).sof_cnt = (0 as u32);
        (*(rsrc_data)).enable_sof_irq_debug = ((0 as i32)) != 0;
        (*(rsrc_data)).irq_debug_cnt = (0 as u32);
        if (((!((*((*(rsrc_data)).top_priv)).enable_ife_frame_irqs))) && ((((((((((*(rsrc_data)).sync_mode) == ((((2 as i32)) as u32)))) && (((*(rsrc_data)).is_dual) != 0))) || ((((!((*(rsrc_data)).is_pixel_path))) && ((!((*(vfe_res)).is_rdi_primary_res))))))) || ((!((*(rsrc_data)).handle_camif_irq)))))) {
            break '__lbl_skip_frame_irq_subscribe;
        }
        (*((((&raw mut (irq_mask))) as *mut u32)).wrapping_offset(((*((*(rsrc_data)).common_reg)).frame_timing_irq_reg_idx) as isize)) = (((((*((*(rsrc_data)).reg_data)).sof_irq_mask) | ((*((*(rsrc_data)).reg_data)).epoch0_irq_mask))) | ((*((*(rsrc_data)).reg_data)).eof_irq_mask));
        (*(rsrc_data)).n_frame_irqs = __arch_hweight32((*((((&raw mut (irq_mask))) as *mut u32)).wrapping_offset(((*((*(rsrc_data)).common_reg)).frame_timing_irq_reg_idx) as isize)));
        if (!(((*(rsrc_data)).frame_irq_handle) != 0)) {
            (*(rsrc_data)).frame_irq_handle = cam_irq_controller_subscribe_irq((*((*(rsrc_data)).top_priv)).vfe_irq_controller, (((1 as i32)) as u32), (((&raw mut (irq_mask))) as *mut u32), ((vfe_res) as *mut core::ffi::c_void), (*(vfe_res)).top_half_handler, (*(vfe_res)).bottom_half_handler, (*(vfe_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).frame_irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_start\0".as_ptr()) as *const u8), (2578 as i32), ((b"VFE:%u Frame IRQs handle subscribe failure\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx);
 };
                rc = ((12 as i32)).wrapping_neg();
                (*(rsrc_data)).frame_irq_handle = (0 as i32);
            }
        }
    } // label: skip_frame_irq_subscribe
    if (!(((*(rsrc_data)).frame_irq_handle) != 0)) {
        (*(rsrc_data)).sof_irq_handle = cam_irq_controller_subscribe_irq((*((*(rsrc_data)).top_priv)).vfe_irq_controller, (((1 as i32)) as u32), (((&raw mut (sof_irq_mask))) as *mut u32), ((vfe_res) as *mut core::ffi::c_void), (*(vfe_res)).top_half_handler, (*(vfe_res)).bottom_half_handler, (*(vfe_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(rsrc_data)).sof_irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_start\0".as_ptr()) as *const u8), (2599 as i32), ((b"VFE:%u SOF IRQ handle subscribe failed\0".as_ptr()) as *const u8));
 };
            (*(rsrc_data)).sof_irq_handle = (0 as i32);
            return ((12 as i32)).wrapping_neg();
        }
    }
    (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).error_irq_mask;
    if (!(((*(rsrc_data)).irq_err_handle) != 0)) {
        (*(rsrc_data)).irq_err_handle = cam_irq_controller_subscribe_irq((*((*(rsrc_data)).top_priv)).vfe_irq_controller, (0 as u32), (((&raw mut (err_irq_mask))) as *mut u32), ((vfe_res) as *mut core::ffi::c_void), Some(cam_vfe_ver4_err_irq_top_half), (*(vfe_res)).bottom_half_handler, (*(vfe_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(rsrc_data)).irq_err_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_start\0".as_ptr()) as *const u8), (2621 as i32), ((b"VFE:%u Error IRQ handle subscribe failure\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx);
 };
            rc = ((12 as i32)).wrapping_neg();
            (*(rsrc_data)).irq_err_handle = (0 as i32);
        }
    }
    (*(rsrc_data)).fsm_state = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_resource_start\0".as_ptr()) as *const u8), (2631 as i32), ((b"VFE:%u Res: %s Start Done\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, (((&raw mut (*(vfe_res)).res_name)) as *mut u8));
 };
}
 };
    return rc;
    0 as i32
}

// source line 2636
unsafe extern "C" fn cam_vfe_resource_stop(mut vfe_res: *mut cam_isp_resource_node) -> i32 {
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut rc: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    '__lbl_skip_core_decfg: {
        rc = (0 as i32);
        val = (0 as u32);
        if (!(!(vfe_res).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_stop\0".as_ptr()) as *const u8), (2645 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(vfe_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(vfe_res)).res_state) == ((((1 as i32)) as u32))))) {
            return (0 as i32);
        }
        vfe_priv = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
        top_priv = (*(vfe_priv)).top_priv;
        if ((((((((*(vfe_priv)).is_lite) as i32)) != 0) || ((!((*(vfe_priv)).is_pixel_path))))) || (((((((*((*(vfe_priv)).common_reg)).capabilities) as u64)) & ((1 as u64)))) != 0)) {
            break '__lbl_skip_core_decfg;
        }
        if (((((*(vfe_priv)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(vfe_priv)).dsp_mode) <= ((((2 as i32)) as u32))))) {
            val = cam_io_r_mb(((((*(vfe_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(vfe_priv)).common_reg)).core_cfg_0) as isize) as *mut core::ffi::c_void));
            { let __old = val; let __nv = (__old & ((((!((256 as i32)))) as u32))); val = __nv; __nv };
            cam_io_w_mb(val, ((((*(vfe_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(vfe_priv)).common_reg)).core_cfg_0) as isize) as *mut core::ffi::c_void));
        }
    } // label: skip_core_decfg
    if (((*(vfe_res)).res_state) == ((((4 as i32)) as u32))) {
        (*(vfe_res)).res_state = (((2 as i32)) as u32);
    }
    if ((*(vfe_priv)).frame_irq_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*((*(vfe_priv)).top_priv)).vfe_irq_controller, (((*(vfe_priv)).frame_irq_handle) as u32));
        (*(vfe_priv)).frame_irq_handle = (0 as i32);
    }
    (*(vfe_priv)).n_frame_irqs = (0 as u32);
    if ((*(vfe_priv)).sof_irq_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*((*(vfe_priv)).top_priv)).vfe_irq_controller, (((*(vfe_priv)).sof_irq_handle) as u32));
        (*(vfe_priv)).sof_irq_handle = (0 as i32);
    }
    if ((*(vfe_priv)).irq_err_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*((*(vfe_priv)).top_priv)).vfe_irq_controller, (((*(vfe_priv)).irq_err_handle) as u32));
        (*(vfe_priv)).irq_err_handle = (0 as i32);
    }
    if (!(((*(top_priv)).top_common).skip_data_rst_on_stop)) {
        (*(vfe_priv)).epoch_factor = (0 as u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_resource_stop\0".as_ptr()) as *const u8), (2701 as i32), ((b"VFE:%u Res: %s Stopped\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, (((&raw mut (*(vfe_res)).res_name)) as *mut u8));
 };
}
 };
    return rc;
    0 as i32
}

// source line 2706
unsafe extern "C" fn cam_vfe_resource_init(mut vfe_res: *mut cam_isp_resource_node, mut init_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(vfe_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_init\0".as_ptr()) as *const u8), (2715 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    soc_info = (*(rsrc_data)).soc_info;
    if (((((*(rsrc_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(rsrc_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        rc = cam_vfe_soc_enable_clk(soc_info, ((b"ife_dsp_clk\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_init\0".as_ptr()) as *const u8), (2728 as i32), ((b"VFE:%u failed to enable dsp clk, rc = %d\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, rc);
 };
        }
    }
    ((*(rsrc_data)).sof_ts).tv_sec = (0 as i64);
    ((*(rsrc_data)).sof_ts).tv_nsec = (0 as i64);
    ((*(rsrc_data)).epoch_ts).tv_sec = (0 as i64);
    ((*(rsrc_data)).epoch_ts).tv_nsec = (0 as i64);
    ((*(rsrc_data)).eof_ts).tv_sec = (0 as i64);
    ((*(rsrc_data)).eof_ts).tv_nsec = (0 as i64);
    ((*(rsrc_data)).error_ts).tv_sec = (0 as i64);
    ((*(rsrc_data)).error_ts).tv_nsec = (0 as i64);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_resource_init\0".as_ptr()) as *const u8), (2742 as i32), ((b"VFE:%u Res: %s Init Done\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, (((&raw mut (*(vfe_res)).res_name)) as *mut u8));
 };
}
 };
    return rc;
}

// source line 2747
unsafe extern "C" fn cam_vfe_resource_deinit(mut vfe_res: *mut cam_isp_resource_node, mut deinit_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(vfe_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_deinit\0".as_ptr()) as *const u8), (2756 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    soc_info = (*(rsrc_data)).soc_info;
    if (((((*(rsrc_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(rsrc_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        rc = cam_vfe_soc_disable_clk(soc_info, ((b"ife_dsp_clk\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_resource_deinit\0".as_ptr()) as *const u8), (2768 as i32), ((b"VFE:%u failed to disable dsp clk\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx);
 };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_resource_deinit\0".as_ptr()) as *const u8), (2773 as i32), ((b"VFE:%u Res: %s DeInit Done\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, (((&raw mut (*(vfe_res)).res_name)) as *mut u8));
 };
}
 };
    return rc;
}

// source line 2777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_res_mux_init(mut top_priv: *mut cam_vfe_top_ver4_priv, mut hw_intf: *mut cam_hw_intf, mut soc_info: *mut cam_hw_soc_info, mut vfe_hw_info: *mut core::ffi::c_void, mut vfe_res: *mut cam_isp_resource_node) -> i32 {
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut hw_info: *mut cam_vfe_ver4_path_hw_info = ((vfe_hw_info) as *mut cam_vfe_ver4_path_hw_info);
    let mut soc_priv: *mut cam_vfe_soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    let mut i: i32 = 0 as i32;
    if (!(!(hw_info).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_res_mux_init\0".as_ptr()) as *const u8), (2791 as i32), ((b"VFE:%u res %s invalid hw_info\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, (((&raw mut (*(vfe_res)).res_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((22816u64), (3264 as u32), ((b"cam_vfe_res_mux_init\0".as_ptr()) as *const u8), (2796 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((22816u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((22816u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_mux_ver4_data);
    if (!(!(vfe_priv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(vfe_res)).res_priv = ((vfe_priv) as *mut core::ffi::c_void);
    (*(vfe_priv)).mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    (*(vfe_priv)).common_reg = (*(hw_info)).common_reg;
    (*(vfe_priv)).reg_data = (*(hw_info)).reg_data;
    (*(vfe_priv)).hw_intf = hw_intf;
    (*(vfe_priv)).is_lite = (*(soc_priv)).is_ife_lite;
    (*(vfe_priv)).soc_info = soc_info;
    (*(vfe_priv)).is_pixel_path = (((*(vfe_res)).res_id) == ((0 as u32)));
    (*(vfe_priv)).top_priv = top_priv;
    (*(vfe_res)).init = Some(cam_vfe_resource_init);
    (*(vfe_res)).deinit = Some(cam_vfe_resource_deinit);
    (*(vfe_res)).start = Some(cam_vfe_resource_start);
    (*(vfe_res)).stop = Some(cam_vfe_resource_stop);
    (*(vfe_res)).top_half_handler = Some(cam_vfe_handle_irq_top_half);
    (*(vfe_res)).bottom_half_handler = Some(cam_vfe_handle_irq_bottom_half);
    {
        spinlock_check((((&raw mut (*(vfe_priv)).spin_lock)) as *mut spinlock));
        (*((((&raw mut (*(vfe_priv)).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (*(vfe_priv)).free_payload_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(vfe_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add_tail((((&raw mut ((*((((&raw mut (*(vfe_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(vfe_priv)).free_payload_list)) as *mut list_head));
        }
    }
    return (0 as i32);
}

// source line 2827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_res_mux_deinit(mut vfe_res: *mut cam_isp_resource_node) -> i32 {
    let mut vfe_priv: *mut cam_vfe_mux_ver4_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_ver4_data);
    let mut i: i32 = (0 as i32);
    if (!(!(vfe_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_res_mux_deinit\0".as_ptr()) as *const u8), (2834 as i32), ((b"Error, VFE Node Resource is NULL %pK\0".as_ptr()) as *const u8), vfe_res);
 };
        return ((19 as i32)).wrapping_neg();
    }
    vfe_priv = (((*(vfe_res)).res_priv) as *mut cam_vfe_mux_ver4_data);
    (*(vfe_res)).init = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(vfe_res)).deinit = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(vfe_res)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(vfe_res)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(vfe_res)).process_cmd = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, u32, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(vfe_res)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(vfe_res)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(vfe_res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(vfe_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_res_mux_deinit\0".as_ptr()) as *const u8), (2850 as i32), ((b"VFE:%u vfe_priv is NULL %pK\0".as_ptr()) as *const u8), (*((*(vfe_res)).hw_intf)).hw_idx, vfe_priv);
 };
        return ((19 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(vfe_priv)).free_payload_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(vfe_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_priv) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_priv) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 2862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_init(mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut top_hw_info: *mut core::ffi::c_void, mut vfe_irq_controller: *mut core::ffi::c_void, mut vfe_top_ptr: *mut *mut cam_vfe_top) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut hw_info: *mut cam_vfe_top_ver4_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_hw_info);
    let mut vfe_top: *mut cam_vfe_top = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_free_vfe_top: {
            '__lbl_free_top_priv: {
                j = (0 as i32);
                rc = (0 as i32);
                top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
                hw_info = ((top_hw_info) as *mut cam_vfe_top_ver4_hw_info);
                vfe_top = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_vfe_top_ver4_init\0".as_ptr()) as *const u8), (2874 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_top);
                if (!(!(vfe_top).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_init\0".as_ptr()) as *const u8), (2876 as i32), ((b"VFE:%u Error, Failed to alloc for vfe_top\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
}
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                top_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((10832u64), (3264 as u32), ((b"cam_vfe_top_ver4_init\0".as_ptr()) as *const u8), (2882 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((10832u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((10832u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_vfe_top_ver4_priv);
                if (!(!(top_priv).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver4_init\0".as_ptr()) as *const u8), (2884 as i32), ((b"VFE:%u Error, Failed to alloc for vfe_top_priv\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
}
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_vfe_top;
                }
                (*(vfe_top)).top_priv = ((top_priv) as *mut core::ffi::c_void);
                ((*(top_priv)).top_common).applied_clk_rate = (0 as u64);
                if (((*(hw_info)).num_mux) > ((((7 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_init\0".as_ptr()) as *const u8), (2894 as i32), ((b"VFE:%u Invalid number of input rsrc: %d, max: %d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, (*(hw_info)).num_mux, (7 as i32));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_top_priv;
                }
                ((*(top_priv)).top_common).num_mux = (*(hw_info)).num_mux;
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (((*(top_priv)).top_common).num_mux))) { break '__kf_loop_1; }
                        ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_type = (((4 as i32)) as u32);
                        ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).hw_intf = hw_intf;
                        ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (((1 as i32)) as u32);
                        (*((((&raw mut ((*(top_priv)).top_common).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
                        if (((*((((&raw mut (*(hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((64 as i32)) as u32))) {
                            ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (0 as u32);
                            { let __lp = ((&raw mut (*(top_priv)).capable_res_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
                            scnprintf((((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"CAMIF\0".as_ptr()) as *const u8));
                        } else {
                            if (((*((((&raw mut (*(hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((65536 as i32)) as u32))) {
                                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (((8 as i32)) as u32);
                                { let __lp = ((&raw mut (*(top_priv)).capable_res_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
                                scnprintf((((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"PDLIB\0".as_ptr()) as *const u8));
                            } else {
                                if (((((*((((&raw mut (*(hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((4096 as i32)) as u32)))) && (((((j) as u32)) < ((*(hw_info)).num_rdi)))) {
                                    ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (((((3 as i32)).wrapping_add({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }))) as u32);
                                    { let __lp = ((&raw mut (*(top_priv)).capable_res_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
                                    scnprintf((((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"RDI_%d\0".as_ptr()) as *const u8), ((j).wrapping_sub((1 as i32))));
                                } else {
                                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_top_ver4_init\0".as_ptr()) as *const u8), (2930 as i32), ((b"VFE:%u Invalid mux type: %u\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, (*((((&raw mut (*(hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize)));
 };
                                }
                            }
                        }
                    }
                }
                ((*(vfe_top)).hw_ops).get_hw_caps = Some(cam_vfe_top_ver4_get_hw_caps);
                ((*(vfe_top)).hw_ops).init = Some(cam_vfe_top_ver4_init_hw);
                ((*(vfe_top)).hw_ops).reset = Some(cam_vfe_top_ver4_reset);
                ((*(vfe_top)).hw_ops).reserve = Some(cam_vfe_top_ver4_reserve);
                ((*(vfe_top)).hw_ops).release = Some(cam_vfe_top_ver4_release);
                ((*(vfe_top)).hw_ops).start = Some(cam_vfe_top_ver4_start);
                ((*(vfe_top)).hw_ops).stop = Some(cam_vfe_top_ver4_stop);
                ((*(vfe_top)).hw_ops).read = Some(cam_vfe_top_ver4_read);
                ((*(vfe_top)).hw_ops).write = Some(cam_vfe_top_ver4_write);
                ((*(vfe_top)).hw_ops).process_cmd = Some(cam_vfe_top_ver4_process_cmd);
                (*(vfe_top_ptr)) = vfe_top;
                ((*(top_priv)).common_data).hw_info = hw_info;
                ((*(top_priv)).top_common).soc_info = soc_info;
                ((*(top_priv)).common_data).hw_intf = hw_intf;
                ((*(top_priv)).top_common).hw_idx = (*(hw_intf)).hw_idx;
                ((*(top_priv)).common_data).common_reg = (*(hw_info)).common_reg;
                (*(top_priv)).vfe_irq_controller = vfe_irq_controller;
                if (((*(((*(top_priv)).common_data).common_reg)).num_perf_counters) > ((((8 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_init\0".as_ptr()) as *const u8), (2957 as i32), ((b"Invalid number of perf counters: %d max: %d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).common_reg)).num_perf_counters, (8 as i32));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_top_priv;
                }
                return rc;
            } // label: free_top_priv
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_top)).top_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_top)).top_priv) as *const core::ffi::c_void)); } });
        } // label: free_vfe_top
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_top) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_top) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 2972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver4_deinit(mut vfe_top_ptr: *mut *mut cam_vfe_top) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut top_priv: *mut cam_vfe_top_ver4_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
    let mut vfe_top: *mut cam_vfe_top = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top);
    '__lbl_free_vfe_top: {
        rc = (0 as i32);
        top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver4_priv);
        if (!(!(vfe_top_ptr).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_deinit\0".as_ptr()) as *const u8), (2979 as i32), ((b"Error, Invalid input\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        vfe_top = (*(vfe_top_ptr));
        if (!(!(vfe_top).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_deinit\0".as_ptr()) as *const u8), (2985 as i32), ((b"Error, vfe_top NULL\0".as_ptr()) as *const u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        top_priv = (((*(vfe_top)).top_priv) as *mut cam_vfe_top_ver4_priv);
        if (!(!(top_priv).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_deinit\0".as_ptr()) as *const u8), (2991 as i32), ((b"Error, vfe_top_priv NULL\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_free_vfe_top;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(top_priv)).top_common).num_mux))) { break '__kf_loop_1; }
                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (0 as u32);
                if (!(((((((*(top_priv)).acquired_res_mask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                    continue '__kf_loop_1;
                }
                rc = cam_vfe_res_mux_deinit((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver4_deinit\0".as_ptr()) as *const u8), (3005 as i32), ((b"VFE:%u Mux[%d] deinit failed rc=%d\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, i, rc);
 };
                }
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_top)).top_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_top)).top_priv) as *const core::ffi::c_void)); } });
    } // label: free_vfe_top
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_top) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_top) as *const core::ffi::c_void)); } });
    (*(vfe_top_ptr)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top);
    return rc;
    0 as i32
}

