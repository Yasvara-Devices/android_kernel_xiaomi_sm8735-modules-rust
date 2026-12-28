// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_fe_ver1
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_fe_ver1.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 49
unsafe extern "C" fn cam_vfe_fe_validate_pix_pattern(mut pattern: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    match ((pattern) as i128) {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_validate_pix_pattern\0".as_ptr()) as *const u8), (65 as i32), ((b"Error! Invalid pix pattern:%d\0".as_ptr()) as *const u8), pattern);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 72
unsafe extern "C" fn cam_vfe_fe_update(mut fe_res: *mut cam_isp_resource_node, mut cmd_data: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut args: *mut cam_vfe_fe_update_args = ((cmd_data) as *mut cam_vfe_fe_update_args);
    let mut fe_cfg_data: u32 = 0 as u32;
    if ((((arg_size) as u64)) != ((72u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_update\0".as_ptr()) as *const u8), (81 as i32), ((b"Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_update\0".as_ptr()) as *const u8), (86 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_update\0".as_ptr()) as *const u8), (90 as i32), ((b"fe_update->min_vbi = 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*(args)).fe_config).min_vbi)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_update\0".as_ptr()) as *const u8), (92 as i32), ((b"fe_update->hbi_count = 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*(args)).fe_config).hbi_count)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_update\0".as_ptr()) as *const u8), (93 as i32), ((b"fe_update->fs_mode = 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*(args)).fe_config).fs_mode)) as *const u32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_update\0".as_ptr()) as *const u8), (95 as i32), ((b"fe_update->fs_line_sync_en = 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*(args)).fe_config).fs_line_sync_en)) as *const u32));
 };
}
 };
    fe_cfg_data = ((((core::ptr::read_unaligned(((&raw mut ((*(args)).fe_config).min_vbi)) as *const u32)) | (((core::ptr::read_unaligned(((&raw mut ((*(args)).fe_config).fs_mode)) as *const u32)) << (((8 as i32)) as u32))))) | (core::ptr::read_unaligned(((&raw mut ((*(args)).fe_config).fs_line_sync_en)) as *const u32)));
    rsrc_data = (((*(fe_res)).res_priv) as *mut cam_vfe_mux_fe_data);
    (*(rsrc_data)).fe_cfg_data = fe_cfg_data;
    (*(rsrc_data)).hbi_count = core::ptr::read_unaligned(((&raw mut ((*(args)).fe_config).hbi_count)) as *const u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_update\0".as_ptr()) as *const u8), (105 as i32), ((b"fe_cfg_data = 0x%x\0".as_ptr()) as *const u8), fe_cfg_data);
 };
}
 };
    return (0 as i32);
}

// source line 109
unsafe extern "C" fn cam_vfe_fe_get_reg_update(mut fe_res: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut rsrc_data: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_get_reg_update\0".as_ptr()) as *const u8), (120 as i32), ((b"Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_get_reg_update\0".as_ptr()) as *const u8), (125 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_get_reg_update\0".as_ptr()) as *const u8), (132 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_get_reg_update\0".as_ptr()) as *const u8), (140 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(fe_res)).res_priv) as *mut cam_vfe_mux_fe_data);
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).fe_reg)).reg_update_cmd;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).reg_update_cmd_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_get_reg_update\0".as_ptr()) as *const u8), (148 as i32), ((b"CAMIF reg_update_cmd 0x%x offset 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_fe_ver1_acquire_resource(mut fe_res: *mut cam_isp_resource_node, mut acquire_param: *mut core::ffi::c_void) -> i32 {
    let mut fe_data: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut acquire_data: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut rc: i32 = (0 as i32);
    fe_data = (((*(fe_res)).res_priv) as *mut cam_vfe_mux_fe_data);
    acquire_data = ((acquire_param) as *mut cam_vfe_acquire_args);
    rc = cam_vfe_fe_validate_pix_pattern((*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).test_pattern);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_ver1_acquire_resource\0".as_ptr()) as *const u8), (175 as i32), ((b"pix validation failed: id:%d pix_pattern %d\0".as_ptr()) as *const u8), (*((*(fe_res)).hw_intf)).hw_idx, (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).test_pattern);
 };
        return rc;
    }
    (*(fe_data)).sync_mode = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).sync_mode)) as *const u32);
    (*(fe_data)).pix_pattern = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).test_pattern;
    (*(fe_data)).dsp_mode = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).dsp_mode;
    (*(fe_data)).first_pixel = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).left_start;
    (*(fe_data)).last_pixel = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).left_stop;
    (*(fe_data)).first_line = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).line_start;
    (*(fe_data)).last_line = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).line_stop;
    (*(fe_data)).hbi_value = (0 as u32);
    (*(fe_data)).vbi_value = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_ver1_acquire_resource\0".as_ptr()) as *const u8), (191 as i32), ((b"hw id:%d pix_pattern:%d dsp_mode=%d\0".as_ptr()) as *const u8), (*((*(fe_res)).hw_intf)).hw_idx, (*(fe_data)).pix_pattern, (*(fe_data)).dsp_mode);
 };
}
 };
    return rc;
}

// source line 195
unsafe extern "C" fn cam_vfe_fe_resource_init(mut fe_res: *mut cam_isp_resource_node, mut init_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut fe_data: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(fe_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_resource_init\0".as_ptr()) as *const u8), (204 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    fe_data = (((*(fe_res)).res_priv) as *mut cam_vfe_mux_fe_data);
    soc_info = (*(fe_data)).soc_info;
    if (((((*(fe_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(fe_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        rc = cam_vfe_soc_enable_clk(soc_info, ((b"ife_dsp_clk\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_resource_init\0".as_ptr()) as *const u8), (216 as i32), ((b"failed to enable dsp clk\0".as_ptr()) as *const u8));
 };
        }
    }
    return rc;
}

// source line 222
unsafe extern "C" fn cam_vfe_fe_resource_deinit(mut fe_res: *mut cam_isp_resource_node, mut init_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut fe_data: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(fe_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_resource_deinit\0".as_ptr()) as *const u8), (231 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    fe_data = (((*(fe_res)).res_priv) as *mut cam_vfe_mux_fe_data);
    soc_info = (*(fe_data)).soc_info;
    if (((((*(fe_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(fe_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        rc = cam_vfe_soc_disable_clk(soc_info, ((b"ife_dsp_clk\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_resource_deinit\0".as_ptr()) as *const u8), (243 as i32), ((b"failed to disable dsp clk\0".as_ptr()) as *const u8));
 };
        }
    }
    return rc;
}

// source line 250
unsafe extern "C" fn cam_vfe_fe_resource_start(mut fe_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut val: u32 = (0 as u32);
    let mut epoch0_irq_mask: u32 = 0 as u32;
    let mut epoch1_irq_mask: u32 = 0 as u32;
    let mut computed_epoch_line_cfg: u32 = 0 as u32;
    if (!(!(fe_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_resource_start\0".as_ptr()) as *const u8), (260 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(fe_res)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_resource_start\0".as_ptr()) as *const u8), (266 as i32), ((b"Error! Invalid fe res res_state:%d\0".as_ptr()) as *const u8), (*(fe_res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(fe_res)).res_priv) as *mut cam_vfe_mux_fe_data);
    val = (((*(rsrc_data)).pix_pattern) << (((*((*(rsrc_data)).reg_data)).pixel_pattern_shift) as u32));
    if (((*(rsrc_data)).sync_mode) == ((((2 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).extern_reg_update_shift) as u32))) as u32))); val = __nv; __nv };
    }
    if (((((*(rsrc_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(rsrc_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        { let __old = val; let __nv = (__old | ((((((((*(rsrc_data)).dsp_mode).wrapping_sub((((1 as i32)) as u32)))) & ((*((*(rsrc_data)).reg_data)).dsp_mode_mask))) << (((*((*(rsrc_data)).reg_data)).dsp_mode_shift) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).dsp_en_shift) as u32))) as u32))); val = __nv; __nv };
    }
    if ((*(rsrc_data)).fe_cfg_data) != 0 {
        { let __old = val; let __nv = (__old | ((((*((*(rsrc_data)).reg_data)).fe_mux_data) << (((*((*(rsrc_data)).reg_data)).input_mux_sel_shift) as u32)))); val = __nv; __nv };
    }
    if ((*(rsrc_data)).hbi_count) != 0 {
        { let __old = val; let __nv = (__old | ((((*(rsrc_data)).hbi_count) << (((*((*(rsrc_data)).reg_data)).hbi_cnt_shift) as u32)))); val = __nv; __nv };
    }
    cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_resource_start\0".as_ptr()) as *const u8), (303 as i32), ((b"hw id:%d core_cfg (off:0x%x, val:0x%x)\0".as_ptr()) as *const u8), (*((*(fe_res)).hw_intf)).hw_idx, (*((*(rsrc_data)).common_reg)).core_cfg, val);
 };
}
 };
    cam_io_w_mb((4294967295 as u32), ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*((*(rsrc_data)).common_reg)).module_ctrl)) as *mut *mut cam_vfe_top_ver2_reg_offset_module_ctrl)).wrapping_offset(((1 as i32)) as isize)))).cgc_ovd) as isize) as *mut core::ffi::c_void));
    epoch0_irq_mask = { let __a: u32 = (((((*(rsrc_data)).last_line).wrapping_add((*(rsrc_data)).vbi_value))).wrapping_sub((*(rsrc_data)).first_line)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((epoch0_irq_mask) > ((((*(rsrc_data)).last_line).wrapping_sub((*(rsrc_data)).first_line)))) {
        epoch0_irq_mask = (((*(rsrc_data)).last_line).wrapping_sub((*(rsrc_data)).first_line));
    }
    epoch1_irq_mask = (((*((*(rsrc_data)).reg_data)).epoch_line_cfg) & ((((65535 as i32)) as u32)));
    computed_epoch_line_cfg = ((((epoch0_irq_mask) << (((16 as i32)) as u32))) | (epoch1_irq_mask));
    cam_io_w_mb(computed_epoch_line_cfg, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).fe_reg)).epoch_irq) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_resource_start\0".as_ptr()) as *const u8), (323 as i32), ((b"first_line:0x%x last_line:0x%x vbi:0x%x epoch_line_cfg: 0x%x\0".as_ptr()) as *const u8), (*(rsrc_data)).first_line, (*(rsrc_data)).last_line, (*(rsrc_data)).vbi_value, computed_epoch_line_cfg);
 };
}
 };
    (*(fe_res)).res_state = (((4 as i32)) as u32);
    cam_io_w_mb((*(rsrc_data)).fe_cfg_data, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).fe_reg)).fe_cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_resource_start\0".as_ptr()) as *const u8), (333 as i32), ((b"hw id:%d fe_cfg_data(off:0x%x val:0x%x)\0".as_ptr()) as *const u8), (*((*(fe_res)).hw_intf)).hw_idx, (*((*(rsrc_data)).fe_reg)).fe_cfg, (*(rsrc_data)).fe_cfg_data);
 };
}
 };
    cam_io_w_mb((*((*(rsrc_data)).reg_data)).reg_update_cmd_data, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).fe_reg)).reg_update_cmd) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_resource_start\0".as_ptr()) as *const u8), (341 as i32), ((b"hw id:%d RUP (off:0x%x, val:0x%x)\0".as_ptr()) as *const u8), (*((*(fe_res)).hw_intf)).hw_idx, (*((*(rsrc_data)).fe_reg)).reg_update_cmd, (*((*(rsrc_data)).reg_data)).reg_update_cmd_data);
 };
}
 };
    (*(rsrc_data)).enable_sof_irq_debug = ((0 as i32)) != 0;
    (*(rsrc_data)).irq_debug_cnt = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_resource_start\0".as_ptr()) as *const u8), (347 as i32), ((b"Start Camif IFE %d Done\0".as_ptr()) as *const u8), (*((*(fe_res)).hw_intf)).hw_idx);
 };
}
 };
    return (0 as i32);
}

// source line 351
unsafe extern "C" fn cam_vfe_fe_reg_dump(mut fe_res: *mut cam_isp_resource_node) -> i32 {
    let mut fe_priv: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut val: u32 = (0 as u32);
    if (!(!(fe_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_reg_dump\0".as_ptr()) as *const u8), (360 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(fe_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(fe_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    fe_priv = (((*(fe_res)).res_priv) as *mut cam_vfe_mux_fe_data);
    soc_private = (((*((*(fe_priv)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
    {
        i = (2620 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
            if !(((i) <= ((2704 as i32)))) { break '__kf_loop_1; }
            val = cam_io_r_mb(((((*(fe_priv)).mem_base) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_fe_reg_dump\0".as_ptr()) as *const u8), (372 as i32), ((b"offset 0x%x val 0x%x\0".as_ptr()) as *const u8), i, val);
 };
        }
    }
    {
        i = (3596 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
            if !(((i) <= ((3644 as i32)))) { break '__kf_loop_2; }
            val = cam_io_r_mb(((((*(fe_priv)).mem_base) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_fe_reg_dump\0".as_ptr()) as *const u8), (377 as i32), ((b"offset 0x%x val 0x%x\0".as_ptr()) as *const u8), i, val);
 };
        }
    }
    {
        i = (8192 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
            if !(((i) <= ((8376 as i32)))) { break '__kf_loop_3; }
            val = cam_io_r_mb(((((*(fe_priv)).mem_base) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_fe_reg_dump\0".as_ptr()) as *const u8), (382 as i32), ((b"offset 0x%x val 0x%x\0".as_ptr()) as *const u8), i, val);
 };
        }
    }
    {
        i = (9472 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
            if !(((i) <= ((9564 as i32)))) { break '__kf_loop_4; }
            val = cam_io_r_mb(((((*(fe_priv)).mem_base) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_fe_reg_dump\0".as_ptr()) as *const u8), (387 as i32), ((b"offset 0x%x val 0x%x\0".as_ptr()) as *const u8), i, val);
 };
        }
    }
    {
        i = (9728 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
            if !(((i) <= ((9820 as i32)))) { break '__kf_loop_5; }
            val = cam_io_r_mb(((((*(fe_priv)).mem_base) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_fe_reg_dump\0".as_ptr()) as *const u8), (392 as i32), ((b"offset 0x%x val 0x%x\0".as_ptr()) as *const u8), i, val);
 };
        }
    }
    cam_cpas_dump_camnoc_buff_fill_info((*(soc_private)).cpas_handle);
    return rc;
}

// source line 400
unsafe extern "C" fn cam_vfe_fe_resource_stop(mut fe_res: *mut cam_isp_resource_node) -> i32 {
    let mut fe_priv: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    if (!(!(fe_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_resource_stop\0".as_ptr()) as *const u8), (408 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(fe_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(fe_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    fe_priv = (((*(fe_res)).res_priv) as *mut cam_vfe_mux_fe_data);
    if (((((*(fe_priv)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(fe_priv)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        val = cam_io_r_mb(((((*(fe_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(fe_priv)).common_reg)).core_cfg) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old & ((((!((((1 as i32)) << (((*((*(fe_priv)).reg_data)).dsp_en_shift) as u32))))) as u32))); val = __nv; __nv };
        cam_io_w_mb(val, ((((*(fe_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(fe_priv)).common_reg)).core_cfg) as isize) as *mut core::ffi::c_void));
    }
    if (((*(fe_res)).res_state) == ((((4 as i32)) as u32))) {
        (*(fe_res)).res_state = (((2 as i32)) as u32);
    }
    return rc;
}

// source line 433
unsafe extern "C" fn cam_vfe_fe_sof_irq_debug(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut fe_priv: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut enable_sof_irq: *mut u32 = ((cmd_args) as *mut u32);
    fe_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_fe_data);
    if (((*(enable_sof_irq))) == ((((1 as i32)) as u32))) {
        (*(fe_priv)).enable_sof_irq_debug = ((1 as i32)) != 0;
    } else {
        (*(fe_priv)).enable_sof_irq_debug = ((0 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 450
unsafe extern "C" fn cam_vfe_fe_blanking_update(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut fe_priv: *mut cam_vfe_mux_fe_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_fe_data);
    let mut blanking_config: *mut cam_isp_blanking_config = ((cmd_args) as *mut cam_isp_blanking_config);
    (*(fe_priv)).hbi_value = (*(blanking_config)).hbi;
    (*(fe_priv)).vbi_value = (*(blanking_config)).vbi;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_blanking_update\0".as_ptr()) as *const u8), (462 as i32), ((b"hbi:%d vbi:%d\0".as_ptr()) as *const u8), (*(fe_priv)).hbi_value, (*(fe_priv)).vbi_value);
 };
}
 };
    return (0 as i32);
}

// source line 467
unsafe extern "C" fn cam_vfe_fe_process_cmd(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(rsrc_node).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_process_cmd\0".as_ptr()) as *const u8), (473 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        3 => '__kf_sw_1: {
            rc = cam_vfe_fe_get_reg_update(rsrc_node, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            rc = cam_vfe_fe_sof_irq_debug(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            rc = cam_vfe_fe_update(rsrc_node, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            rc = cam_vfe_fe_blanking_update(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_process_cmd\0".as_ptr()) as *const u8), (493 as i32), ((b"unsupported process command:%d\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 500
unsafe extern "C" fn cam_vfe_fe_handle_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 506
unsafe extern "C" fn cam_vfe_fe_handle_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut fe_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut fe_priv: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut irq_status0: u32 = 0 as u32;
    let mut irq_status1: u32 = 0 as u32;
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (517 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        ret = ((-1i128) as i32);
        return ret;
    }
    fe_node = ((handler_priv) as *mut cam_isp_resource_node);
    fe_priv = (((*(fe_node)).res_priv) as *mut cam_vfe_mux_fe_data);
    payload = ((evt_payload_priv) as *mut cam_vfe_top_irq_evt_payload);
    irq_status0 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    irq_status1 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (528 as i32), ((b"event ID, irq_status_0 = 0x%x\0".as_ptr()) as *const u8), irq_status0);
 };
}
 };
    if (((irq_status0) & ((*((*(fe_priv)).reg_data)).sof_irq_mask))) != 0 {
        if ((((((*(fe_priv)).enable_sof_irq_debug) as i32)) != 0) && ((((*(fe_priv)).irq_debug_cnt) <= ((((2 as i32)) as u32))))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (534 as i32), ((b"Received SOF\0".as_ptr()) as *const u8));
 };
 };
            { let __lp = ((&raw mut (*(fe_priv)).irq_debug_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(fe_priv)).irq_debug_cnt) == ((((2 as i32)) as u32))) {
                (*(fe_priv)).enable_sof_irq_debug = ((0 as i32)) != 0;
                (*(fe_priv)).irq_debug_cnt = (0 as u32);
            }
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (544 as i32), ((b"Received SOF\0".as_ptr()) as *const u8));
 };
}
 };
        }
    }
    if (((irq_status0) & ((*((*(fe_priv)).reg_data)).epoch0_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (549 as i32), ((b"Received EPOCH\0".as_ptr()) as *const u8));
 };
}
 };
    }
    if (((irq_status0) & ((*((*(fe_priv)).reg_data)).reg_update_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (552 as i32), ((b"Received REG_UPDATE_ACK\0".as_ptr()) as *const u8));
 };
}
 };
    }
    if (((irq_status0) & ((*((*(fe_priv)).reg_data)).eof_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (555 as i32), ((b"Received EOF\0".as_ptr()) as *const u8));
 };
}
 };
    }
    if (((irq_status1) & ((*((*(fe_priv)).reg_data)).error_irq_mask1))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (558 as i32), ((b"Received ERROR\0".as_ptr()) as *const u8));
 };
}
 };
        ret = ((-1i128) as i32);
        cam_vfe_fe_reg_dump(fe_node);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_fe_handle_irq_bottom_half\0".as_ptr()) as *const u8), (564 as i32), ((b"returing status = %d\0".as_ptr()) as *const u8), ret);
 };
}
 };
    return ret;
}

// source line 568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_fe_ver1_init(mut hw_intf: *mut cam_hw_intf, mut soc_info: *mut cam_hw_soc_info, mut fe_hw_info: *mut core::ffi::c_void, mut fe_node: *mut cam_isp_resource_node) -> i32 {
    let mut fe_priv: *mut cam_vfe_mux_fe_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_fe_data);
    let mut fe_info: *mut cam_vfe_fe_ver1_hw_info = ((fe_hw_info) as *mut cam_vfe_fe_ver1_hw_info);
    fe_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((104u64), (3264 as u32), ((b"cam_vfe_fe_ver1_init\0".as_ptr()) as *const u8), (578 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((104u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((104u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_mux_fe_data);
    if (!(!(fe_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_ver1_init\0".as_ptr()) as *const u8), (580 as i32), ((b"Error! Failed to alloc for fe_priv\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(fe_node)).res_priv = ((fe_priv) as *mut core::ffi::c_void);
    (*(fe_priv)).mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    (*(fe_priv)).fe_reg = (*(fe_info)).fe_reg;
    (*(fe_priv)).common_reg = (*(fe_info)).common_reg;
    (*(fe_priv)).reg_data = (*(fe_info)).reg_data;
    (*(fe_priv)).hw_intf = hw_intf;
    (*(fe_priv)).soc_info = soc_info;
    (*(fe_node)).init = Some(cam_vfe_fe_resource_init);
    (*(fe_node)).deinit = Some(cam_vfe_fe_resource_deinit);
    (*(fe_node)).start = Some(cam_vfe_fe_resource_start);
    (*(fe_node)).stop = Some(cam_vfe_fe_resource_stop);
    (*(fe_node)).process_cmd = Some(cam_vfe_fe_process_cmd);
    (*(fe_node)).top_half_handler = Some(cam_vfe_fe_handle_irq_top_half);
    (*(fe_node)).bottom_half_handler = Some(cam_vfe_fe_handle_irq_bottom_half);
    return (0 as i32);
}

// source line 604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_fe_ver1_deinit(mut fe_node: *mut cam_isp_resource_node) -> i32 {
    let mut fe_priv: *mut cam_vfe_mux_fe_data = (((*(fe_node)).res_priv) as *mut cam_vfe_mux_fe_data);
    (*(fe_node)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(fe_node)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(fe_node)).process_cmd = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, u32, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(fe_node)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(fe_node)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(fe_node)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(fe_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_fe_ver1_deinit\0".as_ptr()) as *const u8), (618 as i32), ((b"Error! fe_priv is NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fe_priv) as *const core::ffi::c_void)); } } else { { kvfree(((fe_priv) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

