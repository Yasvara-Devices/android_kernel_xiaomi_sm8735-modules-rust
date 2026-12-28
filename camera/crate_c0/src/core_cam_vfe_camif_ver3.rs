// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_camif_ver3
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_camif_ver3.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t69_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

// source line 70
unsafe extern "C" fn cam_vfe_camif_ver3_get_evt_payload(mut camif_priv: *mut cam_vfe_mux_camif_ver3_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        rc = (0 as i32);
        spin_lock((((&raw mut (*(camif_priv)).spin_lock)) as *mut spinlock));
        if (list_empty((((((&raw mut (*(camif_priv)).free_payload_list)) as *mut list_head)) as *const list_head))) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_ver3_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_get_evt_payload\0".as_ptr()) as *const u8), (78 as i32), ((b"No free CAMIF event payload\0".as_ptr()) as *const u8));
 };
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(evt_payload)) = { {
}
((((((((*((((&raw mut (*(camif_priv)).free_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_vfe_top_irq_evt_payload) };
        list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
    } // label: done
    spin_unlock((((&raw mut (*(camif_priv)).spin_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 91
unsafe extern "C" fn cam_vfe_camif_ver3_put_evt_payload(mut camif_priv: *mut cam_vfe_mux_camif_ver3_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(camif_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_put_evt_payload\0".as_ptr()) as *const u8), (98 as i32), ((b"Invalid param core_info NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_put_evt_payload\0".as_ptr()) as *const u8), (102 as i32), ((b"No payload to put\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (88u64)) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(camif_priv)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), (((&raw mut (*(camif_priv)).free_payload_list)) as *mut list_head));
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    spin_unlock_irqrestore((((&raw mut (*(camif_priv)).spin_lock)) as *mut spinlock), flags);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_put_evt_payload\0".as_ptr()) as *const u8), (112 as i32), ((b"Done\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 116
unsafe extern "C" fn cam_vfe_camif_ver3_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut camif_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut error_flag: bool = ((0 as i32)) != 0;
    camif_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    camif_priv = (((*(camif_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize))) != 0) || (((((*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).error_irq_mask0))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_err_irq_top_half\0".as_ptr()) as *const u8), (139 as i32), ((b"VFE:%d CAMIF Err IRQ status_0: 0x%X status_2: 0x%X\0".as_ptr()) as *const u8), (*((*(camif_node)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize)));
 };
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_err_irq_top_half\0".as_ptr()) as *const u8), (141 as i32), ((b"Stopping further IRQ processing from VFE:%d\0".as_ptr()) as *const u8), (*((*(camif_node)).hw_intf)).hw_idx);
 };
        cam_irq_controller_disable_all((*(camif_priv)).vfe_irq_controller);
        error_flag = ((1 as i32)) != 0;
    }
    rc = cam_vfe_camif_ver3_get_evt_payload(camif_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        return rc;
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    if error_flag {
        ((*(camif_priv)).error_ts).tv_sec = (((*(evt_payload)).ts).mono_time).tv_sec;
        ((*(camif_priv)).error_ts).tv_nsec = (((*(evt_payload)).ts).mono_time).tv_nsec;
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
    (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).violation_status) as isize) as *mut core::ffi::c_void));
    (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }) as isize)) = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).bus_overflow_status) as isize) as *mut core::ffi::c_void));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 173
unsafe extern "C" fn cam_vfe_camif_ver3_validate_pix_pattern(mut pattern: u32, mut camif_data: *mut cam_vfe_mux_camif_ver3_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    match ((pattern) as i128) {
        0 | 1 | 2 | 3 => '__kf_sw_1: {
            ((*(camif_data)).cam_common_cfg).input_pp_fmt = (*((*(camif_data)).reg_data)).input_bayer_fmt;
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        4 | 5 | 6 | 7 => '__kf_sw_1: {
            rc = (0 as i32);
            ((*(camif_data)).cam_common_cfg).input_pp_fmt = (*((*(camif_data)).reg_data)).input_yuv_fmt;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_validate_pix_pattern\0".as_ptr()) as *const u8), (196 as i32), ((b"Error, Invalid pix pattern:%d\0".as_ptr()) as *const u8), pattern);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 203
unsafe extern "C" fn cam_vfe_camif_ver3_get_reg_update(mut camif_res: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut rsrc_data: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_get_reg_update\0".as_ptr()) as *const u8), (215 as i32), ((b"Invalid arg size: %d expected:%ld\0".as_ptr()) as *const u8), arg_size, (56u64));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_get_reg_update\0".as_ptr()) as *const u8), (220 as i32), ((b"Invalid args: %pK\0".as_ptr()) as *const u8), cdm_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_get_reg_update\0".as_ptr()) as *const u8), (227 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_get_reg_update\0".as_ptr()) as *const u8), (235 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, ((size).wrapping_mul((((4 as i32)) as u32))));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).camif_reg)).reg_update_cmd;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).reg_update_cmd_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_get_reg_update\0".as_ptr()) as *const u8), (244 as i32), ((b"VFE:%d CAMIF reg_update_cmd 0x%X offset 0x%X\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx, (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_ver3_acquire_resource(mut camif_res: *mut cam_isp_resource_node, mut acquire_param: *mut core::ffi::c_void) -> i32 {
    let mut camif_data: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut acquire_data: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut rc: i32 = (0 as i32);
    camif_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    acquire_data = ((acquire_param) as *mut cam_vfe_acquire_args);
    rc = cam_vfe_camif_ver3_validate_pix_pattern((*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).test_pattern, camif_data);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_acquire_resource\0".as_ptr()) as *const u8), (270 as i32), ((b"Validate pix pattern failed, rc = %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(camif_data)).sync_mode = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).sync_mode)) as *const u32);
    (*(camif_data)).pix_pattern = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).test_pattern;
    (*(camif_data)).dsp_mode = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).dsp_mode;
    (*(camif_data)).first_pixel = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).left_start;
    (*(camif_data)).last_pixel = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).left_stop;
    (*(camif_data)).first_line = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).line_start;
    (*(camif_data)).last_line = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).line_stop;
    (*(camif_data)).is_fe_enabled = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).is_fe_enabled)) as *const bool);
    (*(camif_data)).is_offline = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).is_offline)) as *const bool);
    (*(camif_data)).is_dual = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).is_dual)) as *const u32);
    (*(camif_data)).event_cb = (*(acquire_data)).event_cb;
    (*(camif_data)).r#priv = (*(acquire_data)).r#priv;
    (*(camif_data)).qcfa_bin = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).qcfa_bin;
    (*(camif_data)).horizontal_bin = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).horizontal_bin;
    (*(camif_data)).hbi_value = (0 as u32);
    (*(camif_data)).vbi_value = (0 as u32);
    if ((*(camif_data)).is_dual) != 0 {
        (*(camif_data)).dual_hw_idx = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).dual_hw_idx)) as *const u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_acquire_resource\0".as_ptr()) as *const u8), (299 as i32), ((b"VFE:%d CAMIF pix_pattern:%d dsp_mode=%d is_dual:%d dual_hw_idx:%d\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx, (*(camif_data)).pix_pattern, (*(camif_data)).dsp_mode, (*(camif_data)).is_dual, (*(camif_data)).dual_hw_idx);
 };
}
 };
    return rc;
}

// source line 304
unsafe extern "C" fn cam_vfe_camif_ver3_resource_init(mut camif_res: *mut cam_isp_resource_node, mut init_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut camif_data: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(camif_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_init\0".as_ptr()) as *const u8), (313 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    camif_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    soc_info = (*(camif_data)).soc_info;
    if (((((*(camif_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(camif_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        rc = cam_vfe_soc_enable_clk(soc_info, ((b"ife_dsp_clk\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_init\0".as_ptr()) as *const u8), (327 as i32), ((b"failed to enable dsp clk, rc = %d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    ((*(camif_data)).sof_ts).tv_sec = (0 as i64);
    ((*(camif_data)).sof_ts).tv_nsec = (0 as i64);
    ((*(camif_data)).epoch_ts).tv_sec = (0 as i64);
    ((*(camif_data)).epoch_ts).tv_nsec = (0 as i64);
    ((*(camif_data)).eof_ts).tv_sec = (0 as i64);
    ((*(camif_data)).eof_ts).tv_nsec = (0 as i64);
    ((*(camif_data)).error_ts).tv_sec = (0 as i64);
    ((*(camif_data)).error_ts).tv_nsec = (0 as i64);
    return rc;
}

// source line 341
unsafe extern "C" fn cam_vfe_camif_ver3_resource_deinit(mut camif_res: *mut cam_isp_resource_node, mut init_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut camif_data: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(camif_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_deinit\0".as_ptr()) as *const u8), (350 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    camif_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    soc_info = (*(camif_data)).soc_info;
    if (((((*(camif_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(camif_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        rc = cam_vfe_soc_disable_clk(soc_info, ((b"ife_dsp_clk\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_deinit\0".as_ptr()) as *const u8), (363 as i32), ((b"failed to disable dsp clk\0".as_ptr()) as *const u8));
 };
        }
    }
    return rc;
}

// source line 369
unsafe extern "C" fn cam_vfe_camif_ver3_resource_start(mut camif_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut val: u32 = 0 as u32;
    let mut epoch0_line_cfg: u32 = 0 as u32;
    let mut epoch1_line_cfg: u32 = 0 as u32;
    let mut computed_epoch_line_cfg: u32 = 0 as u32;
    let mut err_irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    '__lbl_subscribe_err: {
        val = (0 as u32);
        if (!(!(camif_res).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (382 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(camif_res)).res_state) != ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (388 as i32), ((b"Error, Invalid camif res res_state:%d\0".as_ptr()) as *const u8), (*(camif_res)).res_state);
 };
            return ((22 as i32)).wrapping_neg();
        }
        memset((((((&raw mut (err_irq_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
        memset((((((&raw mut (irq_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
        rsrc_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
        soc_private = (((*((*(rsrc_data)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
        if (!(!(soc_private).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (400 as i32), ((b"Error, soc_private NULL\0".as_ptr()) as *const u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        val = cam_io_r(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).top_debug_cfg) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old | ((*((*(rsrc_data)).reg_data)).top_debug_cfg_en)); val = __nv; __nv };
        cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).top_debug_cfg) as isize) as *mut core::ffi::c_void));
        val = cam_io_r_mb(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg_0) as isize) as *mut core::ffi::c_void));
        if (((((*(rsrc_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(rsrc_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
            if (((*((*(camif_res)).hw_intf)).hw_idx) != ((((2 as i32)) as u32))) {
                { let __old = val; let __nv = (__old | ((((((((*(rsrc_data)).dsp_mode).wrapping_sub((((1 as i32)) as u32)))) & ((*((*(rsrc_data)).reg_data)).dsp_mode_mask))) << (((*((*(rsrc_data)).reg_data)).dsp_mode_shift) as u32)))); val = __nv; __nv };
                { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).dsp_en_shift) as u32))) as u32))); val = __nv; __nv };
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (426 as i32), ((b"Error, HVX not available for IFE_%d\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx);
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
        if (((*(rsrc_data)).sync_mode) == ((((2 as i32)) as u32))) {
            { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).pp_extern_reg_update_shift) as u32))) as u32))); val = __nv; __nv };
        }
        if (((((*(rsrc_data)).sync_mode) == ((((2 as i32)) as u32)))) || ((((*(rsrc_data)).sync_mode) == ((((1 as i32)) as u32))))) {
            { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).dual_ife_pix_en_shift) as u32))) as u32))); val = __nv; __nv };
        }
        { let __old = val; let __nv = (__old | ((((((!(((*(rsrc_data)).cam_common_cfg).vid_ds16_r2pd))) & ((((1 as i32)) as u32)))) << (((30 as i32)) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | ((((((!(((*(rsrc_data)).cam_common_cfg).vid_ds4_r2pd))) & ((((1 as i32)) as u32)))) << (((29 as i32)) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | ((((((!(((*(rsrc_data)).cam_common_cfg).disp_ds16_r2pd))) & ((((1 as i32)) as u32)))) << (((28 as i32)) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | ((((((!(((*(rsrc_data)).cam_common_cfg).disp_ds4_r2pd))) & ((((1 as i32)) as u32)))) << (((27 as i32)) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | (((((((*(rsrc_data)).cam_common_cfg).dsp_streaming_tap_point) & ((((3 as i32)) as u32)))) << (((25 as i32)) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | (((((((*(rsrc_data)).cam_common_cfg).ihist_src_sel) & ((((1 as i32)) as u32)))) << (((10 as i32)) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | (((((((*(rsrc_data)).cam_common_cfg).hdr_be_src_sel) & ((((1 as i32)) as u32)))) << (((9 as i32)) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | (((((((*(rsrc_data)).cam_common_cfg).hdr_bhist_src_sel) & ((((1 as i32)) as u32)))) << (((8 as i32)) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | (((((((*(rsrc_data)).cam_common_cfg).input_mux_sel_pp) & ((((3 as i32)) as u32)))) << (((5 as i32)) as u32)))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | (((((((*(rsrc_data)).cam_common_cfg).input_pp_fmt) & ((((3 as i32)) as u32)))) << (((14 as i32)) as u32)))); val = __nv; __nv };
        if ((((((*(rsrc_data)).is_fe_enabled) as i32)) != 0) && ((!((*(rsrc_data)).is_offline)))) {
            { let __old = val; let __nv = (__old | ((((((2 as i32)) << (((*((*(rsrc_data)).reg_data)).operating_mode_shift) as u32))) as u32))); val = __nv; __nv };
        } else {
            { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).operating_mode_shift) as u32))) as u32))); val = __nv; __nv };
        }
        if ((((*(rsrc_data)).is_dual) != 0) && (((*((*(rsrc_data)).reg_data)).dual_vfe_sync_mask) != 0)) {
            { let __old = val; let __nv = (__old | ((((((((*(rsrc_data)).dual_hw_idx) & ((*((*(rsrc_data)).reg_data)).dual_vfe_sync_mask))).wrapping_add((((1 as i32)) as u32)))) << (((*((*(rsrc_data)).reg_data)).dual_ife_sync_sel_shift) as u32)))); val = __nv; __nv };
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (471 as i32), ((b"VFE:%d TOP core_cfg: 0x%X\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx, val);
 };
}
 };
        cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg_0) as isize) as *mut core::ffi::c_void));
        match (((*(soc_private)).cpas_version) as i128) {
            4718848 | 5767424 | 5701888 | 5702144 => '__kf_sw_1: {
                epoch0_line_cfg = { let __a: u32 = (((((*(rsrc_data)).last_line).wrapping_add((*(rsrc_data)).vbi_value))).wrapping_sub((*(rsrc_data)).first_line)); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if ((((epoch0_line_cfg).wrapping_mul((((2 as i32)) as u32)))) > ((((*(rsrc_data)).last_line).wrapping_sub((*(rsrc_data)).first_line)))) {
                    epoch0_line_cfg = { let __a: u32 = (((*(rsrc_data)).last_line).wrapping_sub((*(rsrc_data)).first_line)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
                if ((((*(rsrc_data)).horizontal_bin) != 0) || (((*(rsrc_data)).qcfa_bin) != 0)) {
                    { let __old = epoch0_line_cfg; let __nv = (__old >> (((1 as i32)) as u32)); epoch0_line_cfg = __nv; __nv };
                }
                epoch1_line_cfg = (((*((*(rsrc_data)).reg_data)).epoch_line_cfg) & ((((65535 as i32)) as u32)));
                computed_epoch_line_cfg = ((((epoch1_line_cfg) << (((16 as i32)) as u32))) | (epoch0_line_cfg));
                cam_io_w_mb(computed_epoch_line_cfg, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_reg)).epoch_irq_cfg) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (504 as i32), ((b"epoch_line_cfg: 0x%X\0".as_ptr()) as *const u8), computed_epoch_line_cfg);
 };
}
 };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (508 as i32), ((b"Hardware version not proper: 0x%X\0".as_ptr()) as *const u8), (*(soc_private)).cpas_version);
 };
                return ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
        (*(camif_res)).res_state = (((4 as i32)) as u32);
        if (!((*(rsrc_data)).is_offline)) {
            cam_io_w_mb((*((*(rsrc_data)).reg_data)).reg_update_cmd_data, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_reg)).reg_update_cmd) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (522 as i32), ((b"VFE:%d CAMIF RUP val:0x%X\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx, (*((*(rsrc_data)).reg_data)).reg_update_cmd_data);
 };
}
 };
        }
        (*(rsrc_data)).enable_sof_irq_debug = ((0 as i32)) != 0;
        (*(rsrc_data)).irq_debug_cnt = (0 as u32);
        if ((((((*(rsrc_data)).camif_debug) as u64)) & ((1 as u64)))) != 0 {
            val = cam_io_r_mb(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
            { let __old = val; let __nv = (__old | ((*((*(rsrc_data)).reg_data)).enable_diagnostic_hw)); val = __nv; __nv };
            cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
        }
        (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).error_irq_mask0;
        (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).error_irq_mask2;
        if (((((*(rsrc_data)).sync_mode) == ((((2 as i32)) as u32)))) && (((*(rsrc_data)).is_dual) != 0)) {
            break '__lbl_subscribe_err;
        }
        (*((((&raw mut (irq_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((*((*(rsrc_data)).reg_data)).epoch0_irq_mask) | ((*((*(rsrc_data)).reg_data)).eof_irq_mask));
        if (!(((*(rsrc_data)).irq_handle) != 0)) {
            (*(rsrc_data)).irq_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (((3 as i32)) as u32), (((&raw mut (irq_mask))) as *mut u32), ((camif_res) as *mut core::ffi::c_void), (*(camif_res)).top_half_handler, (*(camif_res)).bottom_half_handler, (*(camif_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (564 as i32), ((b"IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
                (*(rsrc_data)).irq_handle = (0 as i32);
            }
        }
        (*((((&raw mut (irq_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).sof_irq_mask;
        if (((((*(rsrc_data)).cam_common_cfg).input_mux_sel_pp) & ((((3 as i32)) as u32)))) != 0 {
            (*((((&raw mut (irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).frame_id_irq_mask;
        }
        if (!(((*(rsrc_data)).sof_irq_handle) != 0)) {
            (*(rsrc_data)).sof_irq_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (((1 as i32)) as u32), (((&raw mut (irq_mask))) as *mut u32), ((camif_res) as *mut core::ffi::c_void), (*(camif_res)).top_half_handler, (*(camif_res)).bottom_half_handler, (*(camif_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).sof_irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (588 as i32), ((b"SOF IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
                (*(rsrc_data)).sof_irq_handle = (0 as i32);
            }
        }
    } // label: subscribe_err
    if (!(((*(rsrc_data)).irq_err_handle) != 0)) {
        (*(rsrc_data)).irq_err_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (0 as u32), (((&raw mut (err_irq_mask))) as *mut u32), ((camif_res) as *mut core::ffi::c_void), Some(cam_vfe_camif_ver3_err_irq_top_half), (*(camif_res)).bottom_half_handler, (*(camif_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(rsrc_data)).irq_err_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (607 as i32), ((b"Error IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
            (*(rsrc_data)).irq_err_handle = (0 as i32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_resource_start\0".as_ptr()) as *const u8), (612 as i32), ((b"VFE:%d CAMIF Start Done\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx);
 };
}
 };
    return (0 as i32);
    0 as i32
}

// source line 616
unsafe extern "C" fn cam_vfe_camif_ver3_reg_dump(mut camif_res: *mut cam_isp_resource_node) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut wm_idx: u32 = 0 as u32;
    if (!(!(camif_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (623 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(camif_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(camif_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    camif_priv = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (633 as i32), ((b"IFE:%d TOP\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx);
 };
    {
        offset = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
            if !(((offset) <= ((((508 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((((offset) == ((((28 as i32)) as u32)))) || (((offset) == ((((52 as i32)) as u32)))))) || (((offset) == ((((56 as i32)) as u32)))))) || (((offset) == ((((144 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (639 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
        }
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (643 as i32), ((b"IFE:%d PP CLC PREPROCESS\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx);
 };
    {
        offset = (((8704 as i32)) as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
            if !(((offset) <= ((((9212 as i32)) as u32)))) { break '__kf_loop_2; }
            if ((offset) == ((((8712 as i32)) as u32))) {
                offset = (((8800 as i32)) as u32);
            }
            val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (648 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
            if ((offset) == ((((8800 as i32)) as u32))) {
                offset = (((9204 as i32)) as u32);
            }
        }
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (653 as i32), ((b"IFE:%d PP CLC CAMIF\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx);
 };
    {
        offset = (((9728 as i32)) as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
            if !(((offset) <= ((((10236 as i32)) as u32)))) { break '__kf_loop_3; }
            if ((offset) == ((((9736 as i32)) as u32))) {
                offset = (((9824 as i32)) as u32);
            }
            val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (658 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
            if ((offset) == ((((9824 as i32)) as u32))) {
                offset = (((9828 as i32)) as u32);
            } else {
                if ((offset) == ((((9856 as i32)) as u32))) {
                    offset = (((10220 as i32)) as u32);
                }
            }
        }
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (665 as i32), ((b"IFE:%d PP CLC Modules\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx);
 };
    {
        offset = (((10240 as i32)) as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
            if !(((offset) <= ((((36860 as i32)) as u32)))) { break '__kf_loop_4; }
            val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (668 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
        }
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (671 as i32), ((b"IFE:%d BUS RD\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx);
 };
    {
        offset = (((43008 as i32)) as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
            if !(((offset) <= ((((43164 as i32)) as u32)))) { break '__kf_loop_5; }
            val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (674 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
            if ((offset) == ((((43064 as i32)) as u32))) {
                offset = (((43076 as i32)) as u32);
            }
            if ((offset) == ((((43108 as i32)) as u32))) {
                offset = (((43124 as i32)) as u32);
            }
            if ((offset) == ((((43128 as i32)) as u32))) {
                offset = (((43132 as i32)) as u32);
            }
        }
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (683 as i32), ((b"IFE:%d BUS WR\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx);
 };
    {
        offset = (((43520 as i32)) as u32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
            if !(((offset) <= ((((43740 as i32)) as u32)))) { break '__kf_loop_6; }
            val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (686 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
}
 };
        }
    }
    {
        wm_idx = (0 as u32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = wm_idx; let __nv = (__old).wrapping_add(1); wm_idx = __nv; __old }; }
            if !(((wm_idx) <= ((((25 as i32)) as u32)))) { break '__kf_loop_7; }
            {
                offset = (((((44032 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(wm_idx))));
                let mut __kf_first_8: bool = true;
                '__kf_loop_8: loop {
                    if __kf_first_8 { __kf_first_8 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                    if !(((offset) < ((((((44164 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(wm_idx))))))) { break '__kf_loop_8; }
                    val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_reg_dump\0".as_ptr()) as *const u8), (694 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 701
unsafe extern "C" fn cam_vfe_camif_ver3_resource_stop(mut camif_res: *mut cam_isp_resource_node) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    if (!(!(camif_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_resource_stop\0".as_ptr()) as *const u8), (709 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(camif_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(camif_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    camif_priv = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    if (((((*(camif_priv)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(camif_priv)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        val = cam_io_r_mb(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).core_cfg_0) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old & ((((!((((1 as i32)) << (((*((*(camif_priv)).reg_data)).dsp_en_shift) as u32))))) as u32))); val = __nv; __nv };
        cam_io_w_mb(val, ((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).core_cfg_0) as isize) as *mut core::ffi::c_void));
    }
    if (((*(camif_res)).res_state) == ((((4 as i32)) as u32))) {
        (*(camif_res)).res_state = (((2 as i32)) as u32);
    }
    val = cam_io_r_mb(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
    if (((val) & ((*((*(camif_priv)).reg_data)).enable_diagnostic_hw))) != 0 {
        { let __old = val; let __nv = (__old & ((!((*((*(camif_priv)).reg_data)).enable_diagnostic_hw)))); val = __nv; __nv };
        cam_io_w_mb(val, ((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).diag_config) as isize) as *mut core::ffi::c_void));
    }
    if ((*(camif_priv)).irq_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(camif_priv)).vfe_irq_controller, (((*(camif_priv)).irq_handle) as u32));
        (*(camif_priv)).irq_handle = (0 as i32);
    }
    if ((*(camif_priv)).sof_irq_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(camif_priv)).vfe_irq_controller, (((*(camif_priv)).sof_irq_handle) as u32));
        (*(camif_priv)).sof_irq_handle = (0 as i32);
    }
    if ((*(camif_priv)).irq_err_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(camif_priv)).vfe_irq_controller, (((*(camif_priv)).irq_err_handle) as u32));
        (*(camif_priv)).irq_err_handle = (0 as i32);
    }
    return rc;
}

// source line 762
unsafe extern "C" fn cam_vfe_camif_ver3_core_config(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut vfe_core_cfg: *mut cam_vfe_core_config_args = ((cmd_args) as *mut cam_vfe_core_config_args);
    camif_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    ((*(camif_priv)).cam_common_cfg).vid_ds16_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).vid_ds16_r2pd)) as *const u32);
    ((*(camif_priv)).cam_common_cfg).vid_ds4_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).vid_ds4_r2pd)) as *const u32);
    ((*(camif_priv)).cam_common_cfg).disp_ds16_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).disp_ds16_r2pd)) as *const u32);
    ((*(camif_priv)).cam_common_cfg).disp_ds4_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).disp_ds4_r2pd)) as *const u32);
    ((*(camif_priv)).cam_common_cfg).dsp_streaming_tap_point = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).dsp_streaming_tap_point)) as *const u32);
    ((*(camif_priv)).cam_common_cfg).ihist_src_sel = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).ihist_src_sel)) as *const u32);
    ((*(camif_priv)).cam_common_cfg).hdr_be_src_sel = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).hdr_be_src_sel)) as *const u32);
    ((*(camif_priv)).cam_common_cfg).hdr_bhist_src_sel = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).hdr_bhist_src_sel)) as *const u32);
    ((*(camif_priv)).cam_common_cfg).input_mux_sel_pdaf = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).input_mux_sel_pdaf)) as *const u32);
    ((*(camif_priv)).cam_common_cfg).input_mux_sel_pp = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).input_mux_sel_pp)) as *const u32);
    return (0 as i32);
}

// source line 795
unsafe extern "C" fn cam_vfe_camif_ver3_sof_irq_debug(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut enable_sof_irq: *mut u32 = ((cmd_args) as *mut u32);
    camif_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    if (((*(enable_sof_irq))) == ((((1 as i32)) as u32))) {
        (*(camif_priv)).enable_sof_irq_debug = ((1 as i32)) != 0;
    } else {
        (*(camif_priv)).enable_sof_irq_debug = ((0 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_ver3_dump_timestamps(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_dump_timestamps\0".as_ptr()) as *const u8), (827 as i32), ((b"CAMIF ERROR timestamp:[%lld.%09lld] SOF timestamp:[%lld.%09lld] EPOCH timestamp:[%lld.%09lld] EOF timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), ((*(camif_priv)).error_ts).tv_sec, ((*(camif_priv)).error_ts).tv_nsec, ((*(camif_priv)).sof_ts).tv_sec, ((*(camif_priv)).sof_ts).tv_nsec, ((*(camif_priv)).epoch_ts).tv_sec, ((*(camif_priv)).epoch_ts).tv_nsec, ((*(camif_priv)).eof_ts).tv_sec, ((*(camif_priv)).eof_ts).tv_nsec);
 };
    return (0 as i32);
}

// source line 832
unsafe extern "C" fn cam_vfe_camif_ver3_blanking_update(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    let mut blanking_config: *mut cam_isp_blanking_config = ((cmd_args) as *mut cam_isp_blanking_config);
    (*(camif_priv)).hbi_value = (*(blanking_config)).hbi;
    (*(camif_priv)).vbi_value = (*(blanking_config)).vbi;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_blanking_update\0".as_ptr()) as *const u8), (845 as i32), ((b"hbi:%d vbi:%d\0".as_ptr()) as *const u8), (*(camif_priv)).hbi_value, (*(camif_priv)).vbi_value);
 };
}
 };
    return (0 as i32);
}

// source line 849
unsafe extern "C" fn cam_vfe_camif_ver3_process_cmd(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    if (((!(!(rsrc_node).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_process_cmd\0".as_ptr()) as *const u8), (859 as i32), ((b"Invalid input arguments rsesource node:%pK cmd_args:%pK\0".as_ptr()) as *const u8), rsrc_node, cmd_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        3 => '__kf_sw_1: {
            rc = cam_vfe_camif_ver3_get_reg_update(rsrc_node, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            rc = cam_vfe_camif_ver3_sof_irq_debug(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            rc = cam_vfe_camif_ver3_core_config(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            camif_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
            (*(camif_priv)).camif_debug = (*(((cmd_args) as *mut u32)));
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            camif_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
            (*(((cmd_args) as *mut *mut cam_hw_soc_info))) = (*(camif_priv)).soc_info;
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            rc = cam_vfe_camif_ver3_dump_timestamps(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            rc = cam_vfe_camif_ver3_blanking_update(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_process_cmd\0".as_ptr()) as *const u8), (893 as i32), ((b"unsupported process command:%d\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 901
unsafe extern "C" fn cam_vfe_camif_ver3_overflow_debug_info(mut camif_priv: *mut cam_vfe_mux_camif_ver3_data) {
    let mut val0: u32 = 0 as u32;
    let mut val1: u32 = 0 as u32;
    let mut val2: u32 = 0 as u32;
    let mut val3: u32 = 0 as u32;
    val0 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_0) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_1) as isize) as *mut core::ffi::c_void));
    val2 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_2) as isize) as *mut core::ffi::c_void));
    val3 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_3) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_overflow_debug_info\0".as_ptr()) as *const u8), (916 as i32), ((b"status_0: 0x%X status_1: 0x%X status_2: 0x%X status_3: 0x%X\0".as_ptr()) as *const u8), val0, val1, val2, val3);
 };
    val0 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_4) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_5) as isize) as *mut core::ffi::c_void));
    val2 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_6) as isize) as *mut core::ffi::c_void));
    val3 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_7) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_overflow_debug_info\0".as_ptr()) as *const u8), (928 as i32), ((b"status_4: 0x%X status_5: 0x%X status_6: 0x%X status_7: 0x%X\0".as_ptr()) as *const u8), val0, val1, val2, val3);
 };
    val0 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_8) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_9) as isize) as *mut core::ffi::c_void));
    val2 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_10) as isize) as *mut core::ffi::c_void));
    val3 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_11) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_overflow_debug_info\0".as_ptr()) as *const u8), (940 as i32), ((b"status_8: 0x%X status_9: 0x%X status_10: 0x%X status_11: 0x%X\0".as_ptr()) as *const u8), val0, val1, val2, val3);
 };
    val0 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_12) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).top_debug_13) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_overflow_debug_info\0".as_ptr()) as *const u8), (947 as i32), ((b"status_12: 0x%X status_13: 0x%X\0".as_ptr()) as *const u8), val0, val1);
 };
}

// source line 950
unsafe extern "C" fn cam_vfe_camif_ver3_print_status(mut status: *mut u32, mut err_type: i32, mut camif_priv: *mut cam_vfe_mux_camif_ver3_data) {
    let mut violation_mask: u32 = 0 as u32;
    let mut module_id: u32 = 0 as u32;
    let mut bus_overflow_status: u32 = 0 as u32;
    let mut status_0: u32 = 0 as u32;
    let mut status_2: u32 = 0 as u32;
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    '__lbl_print_state: {
        violation_mask = (((63 as i32)) as u32);
        module_id = (0 as u32);
        bus_overflow_status = (0 as u32);
        status_0 = (0 as u32);
        status_2 = (0 as u32);
        if (!(!(status).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (958 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
            return;
        }
        bus_overflow_status = (*(status).wrapping_offset(((4 as i32)) as isize));
        status_0 = (*(status).wrapping_offset(((0 as i32)) as isize));
        status_2 = (*(status).wrapping_offset(((2 as i32)) as isize));
        if ((err_type) == ((1 as i32))) {
            if (((status_0) & ((((512 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (968 as i32), ((b"DSP OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((status_0) & ((((33554432 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (971 as i32), ((b"PIXEL PIPE FRAME DROP\0".as_ptr()) as *const u8));
 };
            }
            if (((status_0) & ((2147483648 as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (974 as i32), ((b"PIXEL PIPE OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
        }
        if ((((err_type) == ((1 as i32)))) && ((bus_overflow_status) != 0)) {
            if (((bus_overflow_status) & ((((1 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (979 as i32), ((b"VID Y 1:1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((2 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (982 as i32), ((b"VID C 1:1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((4 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (985 as i32), ((b"VID YC 4:1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((8 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (988 as i32), ((b"VID YC 16:1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((16 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (991 as i32), ((b"DISP Y 1:1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((32 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (994 as i32), ((b"DISP C 1:1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((64 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (997 as i32), ((b"DISP YC 4:1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((128 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1000 as i32), ((b"DISP YC 16:1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((256 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1003 as i32), ((b"FD Y BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((512 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1006 as i32), ((b"FD C BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((1024 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1009 as i32), ((b"PIXEL RAW DUMP BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((4096 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1012 as i32), ((b"STATS HDR BE BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((8192 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1015 as i32), ((b"STATS HDR BHIST BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((16384 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1018 as i32), ((b"STATS TINTLESS BG BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((32768 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1021 as i32), ((b"STATS AWB BG BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((65536 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1024 as i32), ((b"STATS BHIST BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((131072 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1027 as i32), ((b"STATS RS BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((262144 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1030 as i32), ((b"STATS CS BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((524288 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1033 as i32), ((b"STATS IHIST BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((1048576 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1036 as i32), ((b"STATS BAF BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((2097152 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1039 as i32), ((b"PDAF BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            break '__lbl_print_state;
        }
        if ((((err_type) == ((1 as i32)))) && ((!((bus_overflow_status) != 0)))) {
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1044 as i32), ((b"PIXEL PIPE Module hang\0".as_ptr()) as *const u8));
 };
            cam_vfe_camif_ver3_overflow_debug_info(camif_priv);
            break '__lbl_print_state;
        }
        if ((err_type) == ((3 as i32))) {
            if (((status_2) & ((((128 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1052 as i32), ((b"DSP IFE PROTOCOL VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((256 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1055 as i32), ((b"IFE DSP TX PROTOCOL VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((512 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1058 as i32), ((b"DSP IFE RX PROTOCOL VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((1024 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1061 as i32), ((b"PP PREPROCESS VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((2048 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1064 as i32), ((b"PP CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((4096 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1067 as i32), ((b"PP VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((1048576 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1071 as i32), ((b"DSP_TX_VIOLATION:overflow on DSP interface TX path FIFO\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((2097152 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1075 as i32), ((b"DSP_RX_VIOLATION:overflow on DSP interface RX path FIFO\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((268435456 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1078 as i32), ((b"DSP ERROR VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((536870912 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1082 as i32), ((b"DIAG VIOLATION: HBI is less than the minimum required HBI\0".as_ptr()) as *const u8));
 };
            }
        }
        if ((((err_type) == ((3 as i32)))) && (((*(status).wrapping_offset(((3 as i32)) as isize))) != 0)) {
            module_id = ((violation_mask) & ((*(status).wrapping_offset(((3 as i32)) as isize))));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1090 as i32), ((b"PIXEL PIPE VIOLATION Module ID:%d\0".as_ptr()) as *const u8), module_id);
 };
            match ((module_id) as i128) {
                0 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1094 as i32), ((b"DEMUX\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1097 as i32), ((b"CHROMA_UP\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1100 as i32), ((b"PEDESTAL\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1103 as i32), ((b"LINEARIZATION\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1106 as i32), ((b"BPC_PDPC\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                5 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1109 as i32), ((b"HDR_BINCORRECT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                6 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1112 as i32), ((b"ABF\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                7 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1115 as i32), ((b"LSC\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                8 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1118 as i32), ((b"DEMOSAIC\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                9 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1121 as i32), ((b"COLOR_CORRECT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                10 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1124 as i32), ((b"GTM\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                11 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1127 as i32), ((b"GLUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                12 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1130 as i32), ((b"COLOR_XFORM\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                13 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1133 as i32), ((b"CROP_RND_CLAMP_PIXEL_RAW_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                14 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1136 as i32), ((b"DOWNSCALE_MN_Y_FD_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                15 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1139 as i32), ((b"DOWNSCALE_MN_C_FD_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                16 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1143 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_MN_Y_FD_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                17 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1147 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_MN_C_FD_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                18 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1150 as i32), ((b"DOWNSCALE_MN_Y_DISP_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                19 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1153 as i32), ((b"DOWNSCALE_MN_C_DISP_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                20 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1157 as i32), ((b"module: CROP_RND_CLAMP_POST_DOWNSCALE_MN_Y_DISP_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                21 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1161 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_MN_C_DISP_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                22 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1164 as i32), ((b"DOWNSCALE_4TO1_Y_DISP_DS4_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                23 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1167 as i32), ((b"DOWNSCALE_4TO1_C_DISP_DS4_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                24 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1171 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_4TO1_Y_DISP_DS4_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                25 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1175 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_4TO1_C_DISP_DS4_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                26 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1178 as i32), ((b"DOWNSCALE_4TO1_Y_DISP_DS16_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                27 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1181 as i32), ((b"DOWNSCALE_4TO1_C_DISP_DS16_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                28 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1185 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_4TO1_Y_DISP_DS16_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                29 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1189 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_4TO1_C_DISP_DS16_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                30 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1192 as i32), ((b"DOWNSCALE_MN_Y_VID_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                31 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1195 as i32), ((b"DOWNSCALE_MN_C_VID_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                32 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1199 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_MN_Y_VID_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                33 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1203 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_MN_C_VID_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                34 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1206 as i32), ((b"DSX_Y_VID_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                35 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1209 as i32), ((b"DSX_C_VID_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                36 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1213 as i32), ((b"CROP_RND_CLAMP_POST_DSX_Y_VID_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                37 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1217 as i32), ((b"CROP_RND_CLAMP_POST_DSX_C_VID_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                38 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1221 as i32), ((b"DOWNSCALE_4TO1_Y_VID_DS16_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                39 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1225 as i32), ((b"DOWNSCALE_4TO1_C_VID_DS16_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                40 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1229 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_4TO1_Y_VID_DS16_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                41 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1233 as i32), ((b"CROP_RND_CLAMP_POST_DOWNSCALE_4TO1_C_VID_DS16_OUT\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                42 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1236 as i32), ((b"BLS\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                43 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1239 as i32), ((b"STATS_TINTLESS_BG\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                44 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1242 as i32), ((b"STATS_HDR_BHIST\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                45 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1245 as i32), ((b"STATS_HDR_BE\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                46 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1248 as i32), ((b"STATS_AWB_BG\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                47 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1251 as i32), ((b"STATS_BHIST\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                48 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1254 as i32), ((b"STATS_BAF\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                49 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1257 as i32), ((b"STATS_RS\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                50 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1260 as i32), ((b"STATS_CS\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                51 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1263 as i32), ((b"STATS_IHIST\0".as_ptr()) as *const u8));
 };
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1267 as i32), ((b"Invalid Module ID:%d\0".as_ptr()) as *const u8), module_id);
 };
                    break '__kf_sw_1;
                },
            }
        }
    } // label: print_state
    soc_private = (((*((*(camif_priv)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
    cam_cpas_dump_camnoc_buff_fill_info((*(soc_private)).cpas_handle);
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_print_status\0".as_ptr()) as *const u8), (1277 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
    if ((((err_type) == ((1 as i32)))) && ((((((((*(camif_priv)).cam_common_cfg).input_mux_sel_pp) & ((((3 as i32)) as u32)))) != 0) || ((bus_overflow_status) != 0)))) {
        cam_cpas_log_votes(((0 as i32)) != 0);
    }
}

// source line 1285
unsafe extern "C" fn cam_vfe_camif_ver3_handle_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut camif_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    camif_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    camif_priv = (((*(camif_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_handle_irq_top_half\0".as_ptr()) as *const u8), (1300 as i32), ((b"VFE:%d CAMIF IRQ status_0: 0x%X status_1: 0x%X status_2: 0x%X\0".as_ptr()) as *const u8), (*((*(camif_node)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize)));
 };
}
 };
    rc = cam_vfe_camif_ver3_get_evt_payload(camif_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_ver3_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_handle_irq_top_half\0".as_ptr()) as *const u8), (1307 as i32), ((b"VFE:%d CAMIF IRQ status_0: 0x%X status_1: 0x%X status_2: 0x%X\0".as_ptr()) as *const u8), (*((*(camif_node)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize)));
 };
 };
        return rc;
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(evt_payload)).reg_val = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
            (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
        }
    }
    if ((((*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).epoch0_irq_mask))) != 0 {
        if ((((*((*(camif_priv)).common_reg)).custom_frame_idx) != 0) && ((((((*(camif_priv)).cam_common_cfg).input_mux_sel_pp) & ((((3 as i32)) as u32)))) != 0)) {
            (*(evt_payload)).reg_val = cam_io_r_mb(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).custom_frame_idx) as isize) as *mut core::ffi::c_void));
        }
    }
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).sof_irq_mask))) != 0 {
        trace_cam_log_event(((b"SOF\0".as_ptr()) as *const u8), ((b"TOP_HALF\0".as_ptr()) as *const u8), (((*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize))) as u64), (((*((*(camif_node)).hw_intf)).hw_idx) as u64));
    }
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).epoch0_irq_mask))) != 0 {
        trace_cam_log_event(((b"EPOCH0\0".as_ptr()) as *const u8), ((b"TOP_HALF\0".as_ptr()) as *const u8), (((*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize))) as u64), (((*((*(camif_node)).hw_intf)).hw_idx) as u64));
    }
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).eof_irq_mask))) != 0 {
        trace_cam_log_event(((b"EOF\0".as_ptr()) as *const u8), ((b"TOP_HALF\0".as_ptr()) as *const u8), (((*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize))) as u64), (((*((*(camif_node)).hw_intf)).hw_idx) as u64));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_handle_irq_top_half\0".as_ptr()) as *const u8), (1350 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 1354
unsafe extern "C" fn cam_vfe_camif_ver3_handle_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = ((-1i128) as i32);
    let mut camif_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut irq_status: [u32; 5] = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut val: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1373 as i32), ((b"Invalid params handle_priv:%pK, evt_payload_priv:%pK\0".as_ptr()) as *const u8), handler_priv, evt_payload_priv);
 };
        return ret;
    }
    camif_node = ((handler_priv) as *mut cam_isp_resource_node);
    camif_priv = (((*(camif_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    payload = ((evt_payload_priv) as *mut cam_vfe_top_irq_evt_payload);
    soc_info = (*(camif_priv)).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    (evt_info).hw_type = (((2 as i32)) as u32);
    (evt_info).hw_idx = (*((*(camif_node)).hw_intf)).hw_idx;
    (evt_info).res_id = (*(camif_node)).res_id;
    (evt_info).res_type = (*(camif_node)).res_type;
    (evt_info).reg_val = (0 as u32);
    (evt_info).hw_type = (((2 as i32)) as u32);
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).sof_irq_mask))) != 0 {
        if ((((((*(camif_priv)).enable_sof_irq_debug) as i32)) != 0) && ((((*(camif_priv)).irq_debug_cnt) <= ((((2 as i32)) as u32))))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1401 as i32), ((b"VFE:%d Received SOF\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
 };
            { let __lp = ((&raw mut (*(camif_priv)).irq_debug_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(camif_priv)).irq_debug_cnt) == ((((2 as i32)) as u32))) {
                (*(camif_priv)).enable_sof_irq_debug = ((0 as i32)) != 0;
                (*(camif_priv)).irq_debug_cnt = (0 as u32);
            }
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1412 as i32), ((b"VFE:%d Received SOF\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            ((*(camif_priv)).sof_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
            ((*(camif_priv)).sof_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
        }
        if ((*(camif_priv)).event_cb).is_some() {
            (((*(camif_priv)).event_cb).unwrap_unchecked())((*(camif_priv)).r#priv, (((1 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        ret = (0 as i32);
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).epoch0_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1428 as i32), ((b"VFE:%d Received EPOCH\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
        (evt_info).reg_val = (*(payload)).reg_val;
        ((*(camif_priv)).epoch_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
        ((*(camif_priv)).epoch_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
        if ((*(camif_priv)).event_cb).is_some() {
            (((*(camif_priv)).event_cb).unwrap_unchecked())((*(camif_priv)).r#priv, (((3 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        ret = (0 as i32);
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).eof_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1444 as i32), ((b"VFE:%d Received EOF\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
        ((*(camif_priv)).eof_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
        ((*(camif_priv)).eof_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
        if ((*(camif_priv)).event_cb).is_some() {
            (((*(camif_priv)).event_cb).unwrap_unchecked())((*(camif_priv)).r#priv, (((4 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        ret = (0 as i32);
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).error_irq_mask0))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1459 as i32), ((b"VFE:%d Overflow\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
        ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1464 as i32), ((b"current monotonic timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), (ts).tv_sec, (ts).tv_nsec);
 };
        ret = (1 as i32);
        (err_evt_info).err_type = (((1 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1471 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
        cam_vfe_camif_ver3_print_status((((&raw mut (irq_status))) as *mut u32), ret, camif_priv);
        if ((((((*(camif_priv)).camif_debug) as u64)) & ((2 as u64)))) != 0 {
            cam_vfe_camif_ver3_reg_dump(camif_node);
        }
        if ((*(camif_priv)).event_cb).is_some() {
            (((*(camif_priv)).event_cb).unwrap_unchecked())((*(camif_priv)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).frame_id_irq_mask))) != 0 {
        val = cam_io_r_mb(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).custom_frame_idx) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1489 as i32), ((b"VFE:%d Frame id change to: %u\0".as_ptr()) as *const u8), (evt_info).hw_idx, val);
 };
}
 };
    }
    if ((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1493 as i32), ((b"VFE:%d Violation\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
        ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1498 as i32), ((b"current monotonic timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), (ts).tv_sec, (ts).tv_nsec);
 };
        ret = (3 as i32);
        (err_evt_info).err_type = (((3 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1505 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
        cam_vfe_camif_ver3_print_status((((&raw mut (irq_status))) as *mut u32), ret, camif_priv);
        if ((((((*(camif_priv)).camif_debug) as u64)) & ((2 as u64)))) != 0 {
            cam_vfe_camif_ver3_reg_dump(camif_node);
        }
        if ((*(camif_priv)).event_cb).is_some() {
            (((*(camif_priv)).event_cb).unwrap_unchecked())((*(camif_priv)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
    }
    if ((((((*(camif_priv)).camif_debug) as u64)) & ((1 as u64)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1521 as i32), ((b"VFE:%d VFE_DIAG_SENSOR_STATUS: 0x%X\0".as_ptr()) as *const u8), (evt_info).hw_idx, (*(camif_priv)).mem_base, cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).diag_sensor_status_0) as isize) as *mut core::ffi::c_void)));
 };
}
 };
    }
    cam_vfe_camif_ver3_put_evt_payload(camif_priv, (((&raw mut (payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver3_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1526 as i32), ((b"returning status = %d\0".as_ptr()) as *const u8), ret);
 };
}
 };
    return ret;
}

// source line 1530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_ver3_init(mut hw_intf: *mut cam_hw_intf, mut soc_info: *mut cam_hw_soc_info, mut camif_hw_info: *mut core::ffi::c_void, mut camif_node: *mut cam_isp_resource_node, mut vfe_irq_controller: *mut core::ffi::c_void) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut camif_info: *mut cam_vfe_camif_ver3_hw_info = ((camif_hw_info) as *mut cam_vfe_camif_ver3_hw_info);
    let mut i: i32 = (0 as i32);
    camif_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((22816u64), (3264 as u32), ((b"cam_vfe_camif_ver3_init\0".as_ptr()) as *const u8), (1542 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((22816u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((22816u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_mux_camif_ver3_data);
    if (!(!(camif_priv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(camif_node)).res_priv = ((camif_priv) as *mut core::ffi::c_void);
    (*(camif_priv)).mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    (*(camif_priv)).camif_reg = (*(camif_info)).camif_reg;
    (*(camif_priv)).common_reg = (*(camif_info)).common_reg;
    (*(camif_priv)).reg_data = (*(camif_info)).reg_data;
    (*(camif_priv)).hw_intf = hw_intf;
    (*(camif_priv)).soc_info = soc_info;
    (*(camif_priv)).vfe_irq_controller = vfe_irq_controller;
    (*(camif_node)).init = Some(cam_vfe_camif_ver3_resource_init);
    (*(camif_node)).deinit = Some(cam_vfe_camif_ver3_resource_deinit);
    (*(camif_node)).start = Some(cam_vfe_camif_ver3_resource_start);
    (*(camif_node)).stop = Some(cam_vfe_camif_ver3_resource_stop);
    (*(camif_node)).process_cmd = Some(cam_vfe_camif_ver3_process_cmd);
    (*(camif_node)).top_half_handler = Some(cam_vfe_camif_ver3_handle_irq_top_half);
    (*(camif_node)).bottom_half_handler = Some(cam_vfe_camif_ver3_handle_irq_bottom_half);
    {
        spinlock_check((((&raw mut (*(camif_priv)).spin_lock)) as *mut spinlock));
        (*((((&raw mut (*(camif_priv)).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (*(camif_priv)).free_payload_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(camif_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add_tail((((&raw mut ((*((((&raw mut (*(camif_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(camif_priv)).free_payload_list)) as *mut list_head));
        }
    }
    return (0 as i32);
}

// source line 1575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_ver3_deinit(mut camif_node: *mut cam_isp_resource_node) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_ver3_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_ver3_data);
    let mut i: i32 = (0 as i32);
    if (!(!(camif_node).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_deinit\0".as_ptr()) as *const u8), (1582 as i32), ((b"Error, camif_node is NULL %pK\0".as_ptr()) as *const u8), camif_node);
 };
        return ((19 as i32)).wrapping_neg();
    }
    camif_priv = (((*(camif_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    INIT_LIST_HEAD((((&raw mut (*(camif_priv)).free_payload_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(camif_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
        }
    }
    camif_priv = (((*(camif_node)).res_priv) as *mut cam_vfe_mux_camif_ver3_data);
    (*(camif_node)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(camif_node)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(camif_node)).process_cmd = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, u32, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(camif_node)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(camif_node)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(camif_node)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(camif_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver3_deinit\0".as_ptr()) as *const u8), (1602 as i32), ((b"Error, camif_priv is NULL %pK\0".as_ptr()) as *const u8), camif_priv);
 };
        return ((19 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((camif_priv) as *const core::ffi::c_void)); } } else { { kvfree(((camif_priv) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

