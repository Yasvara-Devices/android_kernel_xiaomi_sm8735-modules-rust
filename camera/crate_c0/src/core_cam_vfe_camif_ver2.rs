// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_camif_ver2
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_camif_ver2.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 63
unsafe extern "C" fn cam_vfe_camif_get_evt_payload(mut camif_priv: *mut cam_vfe_mux_camif_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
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
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_get_evt_payload\0".as_ptr()) as *const u8), (71 as i32), ((b"No free payload\0".as_ptr()) as *const u8));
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

// source line 84
unsafe extern "C" fn cam_vfe_camif_put_evt_payload(mut camif_priv: *mut cam_vfe_mux_camif_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(camif_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_put_evt_payload\0".as_ptr()) as *const u8), (91 as i32), ((b"Invalid param core_info NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_put_evt_payload\0".as_ptr()) as *const u8), (95 as i32), ((b"No payload to put\0".as_ptr()) as *const u8));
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
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_put_evt_payload\0".as_ptr()) as *const u8), (105 as i32), ((b"Done\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 109
unsafe extern "C" fn cam_vfe_camif_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut camif_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut error_flag: bool = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_err_irq_top_half\0".as_ptr()) as *const u8), (121 as i32), ((b"IRQ status_0 = %x, IRQ status_1 = %x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    camif_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    camif_priv = (((*(camif_node)).res_priv) as *mut cam_vfe_mux_camif_data);
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize))) != 0) || (((((*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize))) & ((*((*(camif_priv)).reg_data)).error_irq_mask0))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_err_irq_top_half\0".as_ptr()) as *const u8), (135 as i32), ((b"Camif Error: vfe:%d: IRQ STATUS_0=0x%x STATUS_1=0x%x\0".as_ptr()) as *const u8), (*((*(camif_node)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_err_irq_top_half\0".as_ptr()) as *const u8), (137 as i32), ((b"Stopping further IRQ processing from vfe=%d\0".as_ptr()) as *const u8), (*((*(camif_node)).hw_intf)).hw_idx);
 };
        cam_irq_controller_disable_all((*(camif_priv)).vfe_irq_controller);
        error_flag = ((1 as i32)) != 0;
    }
    rc = cam_vfe_camif_get_evt_payload(camif_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_err_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_err_irq_top_half\0".as_ptr()) as *const u8), (146 as i32), ((b"No tasklet_cmd is free in queue\0".as_ptr()) as *const u8));
 };
 };
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_err_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_err_irq_top_half\0".as_ptr()) as *const u8), (149 as i32), ((b"IRQ STATUS_0=0x%x STATUS_1=0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
 };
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
    if error_flag {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_err_irq_top_half\0".as_ptr()) as *const u8), (169 as i32), ((b"Violation status = 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
    }
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 176
unsafe extern "C" fn cam_vfe_camif_validate_pix_pattern(mut pattern: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    match ((pattern) as i128) {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_validate_pix_pattern\0".as_ptr()) as *const u8), (192 as i32), ((b"Error! Invalid pix pattern:%d\0".as_ptr()) as *const u8), pattern);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 199
unsafe extern "C" fn cam_vfe_camif_get_reg_update(mut camif_res: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut rsrc_data: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_get_reg_update\0".as_ptr()) as *const u8), (210 as i32), ((b"Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_get_reg_update\0".as_ptr()) as *const u8), (215 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_get_reg_update\0".as_ptr()) as *const u8), (222 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_get_reg_update\0".as_ptr()) as *const u8), (230 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_data);
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).camif_reg)).reg_update_cmd;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).reg_update_cmd_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_get_reg_update\0".as_ptr()) as *const u8), (238 as i32), ((b"CAMIF reg_update_cmd %x offset %x\0".as_ptr()) as *const u8), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_ver2_acquire_resource(mut camif_res: *mut cam_isp_resource_node, mut acquire_param: *mut core::ffi::c_void) -> i32 {
    let mut camif_data: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut acquire_data: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut rc: i32 = (0 as i32);
    camif_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_data);
    acquire_data = ((acquire_param) as *mut cam_vfe_acquire_args);
    rc = cam_vfe_camif_validate_pix_pattern((*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).test_pattern);
    if (rc) != 0 {
        return rc;
    }
    (*(camif_data)).sync_mode = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).sync_mode)) as *const u32);
    (*(camif_data)).pix_pattern = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).test_pattern;
    (*(camif_data)).dsp_mode = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).dsp_mode;
    (*(camif_data)).first_pixel = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).left_start;
    (*(camif_data)).last_pixel = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).left_stop;
    (*(camif_data)).first_line = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).line_start;
    (*(camif_data)).last_line = (*(core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).in_port)) as *const *mut cam_isp_in_port_generic_info))).line_stop;
    (*(camif_data)).event_cb = (*(acquire_data)).event_cb;
    (*(camif_data)).r#priv = (*(acquire_data)).r#priv;
    (*(camif_data)).is_dual = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).is_dual)) as *const u32);
    (*(camif_data)).hbi_value = (0 as u32);
    (*(camif_data)).vbi_value = (0 as u32);
    if (core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).is_dual)) as *const u32)) != 0 {
        (*(camif_data)).dual_hw_idx = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).dual_hw_idx)) as *const u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver2_acquire_resource\0".as_ptr()) as *const u8), (284 as i32), ((b"hw id:%d pix_pattern:%d dsp_mode=%d\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx, (*(camif_data)).pix_pattern, (*(camif_data)).dsp_mode);
 };
}
 };
    return rc;
}

// source line 288
unsafe extern "C" fn cam_vfe_camif_resource_init(mut camif_res: *mut cam_isp_resource_node, mut init_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut camif_data: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(camif_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_init\0".as_ptr()) as *const u8), (297 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    camif_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_data);
    soc_info = (*(camif_data)).soc_info;
    if (((((*(camif_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(camif_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        rc = cam_vfe_soc_enable_clk(soc_info, ((b"ife_dsp_clk\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_init\0".as_ptr()) as *const u8), (309 as i32), ((b"failed to enable dsp clk\0".as_ptr()) as *const u8));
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

// source line 323
unsafe extern "C" fn cam_vfe_camif_resource_deinit(mut camif_res: *mut cam_isp_resource_node, mut init_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut camif_data: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(camif_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_deinit\0".as_ptr()) as *const u8), (332 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    camif_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_data);
    soc_info = (*(camif_data)).soc_info;
    if (((((*(camif_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(camif_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        rc = cam_vfe_soc_disable_clk(soc_info, ((b"ife_dsp_clk\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_deinit\0".as_ptr()) as *const u8), (344 as i32), ((b"failed to disable dsp clk\0".as_ptr()) as *const u8));
 };
        }
    }
    return rc;
}

// source line 350
unsafe extern "C" fn cam_vfe_camif_resource_start(mut camif_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut val: u32 = 0 as u32;
    let mut epoch0_irq_mask: u32 = 0 as u32;
    let mut epoch1_irq_mask: u32 = 0 as u32;
    let mut computed_epoch_line_cfg: u32 = 0 as u32;
    let mut err_irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut dual_vfe_sync_val: u32 = 0 as u32;
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    '__lbl_subscribe_err: {
        val = (0 as u32);
        if (!(!(camif_res).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_start\0".as_ptr()) as *const u8), (364 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(camif_res)).res_state) != ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_start\0".as_ptr()) as *const u8), (370 as i32), ((b"Error! Invalid camif res res_state:%d\0".as_ptr()) as *const u8), (*(camif_res)).res_state);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rsrc_data = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_data);
        (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).error_irq_mask0;
        (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).error_irq_mask1;
        (*((((&raw mut (irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).subscribe_irq_mask0;
        (*((((&raw mut (irq_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).subscribe_irq_mask1;
        soc_private = (((*((*(rsrc_data)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
        if (!(!(soc_private).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_start\0".as_ptr()) as *const u8), (387 as i32), ((b"Error! soc_private NULL\0".as_ptr()) as *const u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        val = (((*(rsrc_data)).pix_pattern) << (((*((*(rsrc_data)).reg_data)).pixel_pattern_shift) as u32));
        if (((*(rsrc_data)).sync_mode) == ((((2 as i32)) as u32))) {
            { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).extern_reg_update_shift) as u32))) as u32))); val = __nv; __nv };
        }
        if (((((*(rsrc_data)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(rsrc_data)).dsp_mode) <= ((((2 as i32)) as u32))))) {
            { let __old = val; let __nv = (__old | ((((((((*(rsrc_data)).dsp_mode).wrapping_sub((((1 as i32)) as u32)))) & ((*((*(rsrc_data)).reg_data)).dsp_mode_mask))) << (((*((*(rsrc_data)).reg_data)).dsp_mode_shift) as u32)))); val = __nv; __nv };
            { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).dsp_en_shift) as u32))) as u32))); val = __nv; __nv };
        }
        cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_resource_start\0".as_ptr()) as *const u8), (409 as i32), ((b"hw id:%d core_cfg val:%d\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx, val);
 };
}
 };
        cam_io_w_mb((4294967295 as u32), ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*((*(rsrc_data)).common_reg)).module_ctrl)) as *mut *mut cam_vfe_top_ver2_reg_offset_module_ctrl)).wrapping_offset(((1 as i32)) as isize)))).cgc_ovd) as isize) as *mut core::ffi::c_void));
        match (((*(soc_private)).cpas_version) as i128) {
            1507584 | 1507600 | 1507616 | 1507840 => '__kf_sw_1: {
                cam_io_w_mb((*((*(rsrc_data)).reg_data)).epoch_line_cfg, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_reg)).epoch_irq) as isize) as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                epoch0_irq_mask = { let __a: u32 = (((((*(rsrc_data)).last_line).wrapping_add((*(rsrc_data)).vbi_value))).wrapping_sub((*(rsrc_data)).first_line)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if ((epoch0_irq_mask) > ((((*(rsrc_data)).last_line).wrapping_sub((*(rsrc_data)).first_line)))) {
                    epoch0_irq_mask = (((*(rsrc_data)).last_line).wrapping_sub((*(rsrc_data)).first_line));
                }
                epoch1_irq_mask = (((*((*(rsrc_data)).reg_data)).epoch_line_cfg) & ((((65535 as i32)) as u32)));
                computed_epoch_line_cfg = ((((epoch0_irq_mask) << (((16 as i32)) as u32))) | (epoch1_irq_mask));
                cam_io_w_mb(computed_epoch_line_cfg, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_reg)).epoch_irq) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_resource_start\0".as_ptr()) as *const u8), (448 as i32), ((b"first_line: %u\nlast_line: %u vbi: %u\nepoch_line_cfg: 0x%x\0".as_ptr()) as *const u8), (*(rsrc_data)).first_line, (*(rsrc_data)).last_line, (*(rsrc_data)).vbi_value, computed_epoch_line_cfg);
 };
}
 };
                break '__kf_sw_1;
            },
        }
        if ((((*(rsrc_data)).is_dual) != 0) && (((*((*(rsrc_data)).reg_data)).dual_vfe_sync_mask) != 0)) {
            dual_vfe_sync_val = (((((*(rsrc_data)).dual_hw_idx) & ((*((*(rsrc_data)).reg_data)).dual_vfe_sync_mask))).wrapping_add((((1 as i32)) as u32)));
            cam_io_w_mb(dual_vfe_sync_val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_reg)).dual_vfe_sync) as isize) as *mut core::ffi::c_void));
        }
        (*(camif_res)).res_state = (((4 as i32)) as u32);
        cam_io_w_mb((*((*(rsrc_data)).reg_data)).reg_update_cmd_data, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_reg)).reg_update_cmd) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_resource_start\0".as_ptr()) as *const u8), (464 as i32), ((b"hw id:%d RUP val:%d\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx, (*((*(rsrc_data)).reg_data)).reg_update_cmd_data);
 };
}
 };
        (*(rsrc_data)).enable_sof_irq_debug = ((0 as i32)) != 0;
        (*(rsrc_data)).irq_debug_cnt = (0 as u32);
        if ((((((*(rsrc_data)).camif_debug) as u64)) & ((1 as u64)))) != 0 {
            val = cam_io_r_mb(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_reg)).vfe_diag_config) as isize) as *mut core::ffi::c_void));
            { let __old = val; let __nv = (__old | ((*((*(rsrc_data)).reg_data)).enable_diagnostic_hw)); val = __nv; __nv };
            cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_reg)).vfe_diag_config) as isize) as *mut core::ffi::c_void));
        }
        if (((((*(rsrc_data)).sync_mode) == ((((2 as i32)) as u32)))) && (((*(rsrc_data)).is_dual) != 0)) {
            break '__lbl_subscribe_err;
        }
        if (!(((*(rsrc_data)).irq_handle) != 0)) {
            (*(rsrc_data)).irq_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (((1 as i32)) as u32), (((&raw mut (irq_mask))) as *mut u32), ((camif_res) as *mut core::ffi::c_void), (*(camif_res)).top_half_handler, (*(camif_res)).bottom_half_handler, (*(camif_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_start\0".as_ptr()) as *const u8), (495 as i32), ((b"IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
                (*(rsrc_data)).irq_handle = (0 as i32);
            }
        }
    } // label: subscribe_err
    if (!(((*(rsrc_data)).irq_err_handle) != 0)) {
        (*(rsrc_data)).irq_err_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (0 as u32), (((&raw mut (err_irq_mask))) as *mut u32), ((camif_res) as *mut core::ffi::c_void), Some(cam_vfe_camif_err_irq_top_half), (*(camif_res)).bottom_half_handler, (*(camif_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(rsrc_data)).irq_err_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_start\0".as_ptr()) as *const u8), (513 as i32), ((b"Error IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
            (*(rsrc_data)).irq_err_handle = (0 as i32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_resource_start\0".as_ptr()) as *const u8), (518 as i32), ((b"Start Camif IFE %d Done\0".as_ptr()) as *const u8), (*((*(camif_res)).hw_intf)).hw_idx);
 };
}
 };
    return (0 as i32);
    0 as i32
}

// source line 522
unsafe extern "C" fn cam_vfe_camif_reg_dump(mut camif_res: *mut cam_isp_resource_node) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut wm_idx: u32 = 0 as u32;
    if (!(!(camif_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_reg_dump\0".as_ptr()) as *const u8), (530 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(camif_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(camif_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    camif_priv = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_data);
    {
        offset = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
            if !(((offset) < ((((4448 as i32)) as u32)))) { break '__kf_loop_1; }
            val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_reg_dump\0".as_ptr()) as *const u8), (541 as i32), ((b"offset 0x%x value 0x%x\0".as_ptr()) as *const u8), offset, val);
 };
        }
    }
    {
        offset = (((8192 as i32)) as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
            if !(((offset) <= ((((8376 as i32)) as u32)))) { break '__kf_loop_2; }
            val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_reg_dump\0".as_ptr()) as *const u8), (546 as i32), ((b"offset 0x%x value 0x%x\0".as_ptr()) as *const u8), offset, val);
 };
        }
    }
    {
        wm_idx = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = wm_idx; let __nv = (__old).wrapping_add(1); wm_idx = __nv; __old }; }
            if !(((wm_idx) <= ((((23 as i32)) as u32)))) { break '__kf_loop_3; }
            {
                offset = (((((8704 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(wm_idx))));
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                    if !(((offset) < ((((((8824 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(wm_idx))))))) { break '__kf_loop_4; }
                    val = cam_soc_util_r((*(camif_priv)).soc_info, (0 as u32), offset);
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_reg_dump\0".as_ptr()) as *const u8), (554 as i32), ((b"offset 0x%x value 0x%x\0".as_ptr()) as *const u8), offset, val);
 };
                }
            }
        }
    }
    soc_private = (((*((*(camif_priv)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
    cam_cpas_dump_camnoc_buff_fill_info((*(soc_private)).cpas_handle);
    return (0 as i32);
}

// source line 564
unsafe extern "C" fn cam_vfe_camif_resource_stop(mut camif_res: *mut cam_isp_resource_node) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    if (!(!(camif_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_resource_stop\0".as_ptr()) as *const u8), (572 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(camif_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(camif_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    camif_priv = (((*(camif_res)).res_priv) as *mut cam_vfe_mux_camif_data);
    if (((((*(camif_priv)).dsp_mode) >= ((((1 as i32)) as u32)))) && ((((*(camif_priv)).dsp_mode) <= ((((2 as i32)) as u32))))) {
        val = cam_io_r_mb(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).core_cfg) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old & ((((!((((1 as i32)) << (((*((*(camif_priv)).reg_data)).dsp_en_shift) as u32))))) as u32))); val = __nv; __nv };
        cam_io_w_mb(val, ((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).common_reg)).core_cfg) as isize) as *mut core::ffi::c_void));
    }
    if (((*(camif_res)).res_state) == ((((4 as i32)) as u32))) {
        (*(camif_res)).res_state = (((2 as i32)) as u32);
    }
    val = cam_io_r_mb(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).camif_reg)).vfe_diag_config) as isize) as *mut core::ffi::c_void));
    if (((val) & ((*((*(camif_priv)).reg_data)).enable_diagnostic_hw))) != 0 {
        { let __old = val; let __nv = (__old & ((!((*((*(camif_priv)).reg_data)).enable_diagnostic_hw)))); val = __nv; __nv };
        cam_io_w_mb(val, ((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).camif_reg)).vfe_diag_config) as isize) as *mut core::ffi::c_void));
    }
    if ((*(camif_priv)).irq_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(camif_priv)).vfe_irq_controller, (((*(camif_priv)).irq_handle) as u32));
        (*(camif_priv)).irq_handle = (0 as i32);
    }
    if ((*(camif_priv)).irq_err_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(camif_priv)).vfe_irq_controller, (((*(camif_priv)).irq_err_handle) as u32));
        (*(camif_priv)).irq_err_handle = (0 as i32);
    }
    return rc;
}

// source line 618
unsafe extern "C" fn cam_vfe_camif_sof_irq_debug(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut enable_sof_irq: *mut u32 = ((cmd_args) as *mut u32);
    camif_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_data);
    if (((*(enable_sof_irq))) == ((((1 as i32)) as u32))) {
        (*(camif_priv)).enable_sof_irq_debug = ((1 as i32)) != 0;
    } else {
        (*(camif_priv)).enable_sof_irq_debug = ((0 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_dump_timestamps(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_data);
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_dump_timestamps\0".as_ptr()) as *const u8), (650 as i32), ((b"CAMIF ERROR timestamp:[%lld.%09lld] SOF timestamp:[%lld.%09lld] EPOCH timestamp:[%lld.%09lld] EOF timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), ((*(camif_priv)).error_ts).tv_sec, ((*(camif_priv)).error_ts).tv_nsec, ((*(camif_priv)).sof_ts).tv_sec, ((*(camif_priv)).sof_ts).tv_nsec, ((*(camif_priv)).epoch_ts).tv_sec, ((*(camif_priv)).epoch_ts).tv_nsec, ((*(camif_priv)).eof_ts).tv_sec, ((*(camif_priv)).eof_ts).tv_nsec);
 };
    return (0 as i32);
}

// source line 655
unsafe extern "C" fn cam_vfe_camif_blanking_update(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_data);
    let mut blanking_config: *mut cam_isp_blanking_config = ((cmd_args) as *mut cam_isp_blanking_config);
    (*(camif_priv)).hbi_value = (*(blanking_config)).hbi;
    (*(camif_priv)).vbi_value = (*(blanking_config)).vbi;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_blanking_update\0".as_ptr()) as *const u8), (668 as i32), ((b"hbi:%d vbi:%d\0".as_ptr()) as *const u8), (*(camif_priv)).hbi_value, (*(camif_priv)).vbi_value);
 };
}
 };
    return (0 as i32);
}

// source line 672
unsafe extern "C" fn cam_vfe_camif_process_cmd(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    if (((!(!(rsrc_node).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_process_cmd\0".as_ptr()) as *const u8), (679 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        3 => '__kf_sw_1: {
            rc = cam_vfe_camif_get_reg_update(rsrc_node, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            rc = cam_vfe_camif_sof_irq_debug(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            camif_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_data);
            (*(camif_priv)).camif_debug = (*(((cmd_args) as *mut u32)));
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            rc = cam_vfe_camif_dump_timestamps(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            rc = cam_vfe_camif_blanking_update(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            camif_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_data);
            (*(((cmd_args) as *mut *mut cam_hw_soc_info))) = (*(camif_priv)).soc_info;
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_process_cmd\0".as_ptr()) as *const u8), (710 as i32), ((b"unsupported process command:%d\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 717
unsafe extern "C" fn cam_vfe_camif_handle_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut camif_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    camif_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    camif_priv = (((*(camif_node)).res_priv) as *mut cam_vfe_mux_camif_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_top_half\0".as_ptr()) as *const u8), (729 as i32), ((b"IRQ status_0 = %x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_top_half\0".as_ptr()) as *const u8), (730 as i32), ((b"IRQ status_1 = %x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    rc = cam_vfe_camif_get_evt_payload(camif_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_handle_irq_top_half\0".as_ptr()) as *const u8), (734 as i32), ((b"No tasklet_cmd is free in queue\0".as_ptr()) as *const u8));
 };
 };
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_handle_irq_top_half\0".as_ptr()) as *const u8), (737 as i32), ((b"IRQ status0=0x%x status1=0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
 };
        return rc;
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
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
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_top_half\0".as_ptr()) as *const u8), (748 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 752
unsafe extern "C" fn cam_vfe_camif_handle_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (4 as i32);
    let mut camif_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut irq_status0: u32 = 0 as u32;
    let mut irq_status1: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (769 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    camif_node = ((handler_priv) as *mut cam_isp_resource_node);
    camif_priv = (((*(camif_node)).res_priv) as *mut cam_vfe_mux_camif_data);
    payload = ((evt_payload_priv) as *mut cam_vfe_top_irq_evt_payload);
    irq_status0 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    irq_status1 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    soc_info = (*(camif_priv)).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    (evt_info).hw_type = (((2 as i32)) as u32);
    (evt_info).hw_idx = (*((*(camif_node)).hw_intf)).hw_idx;
    (evt_info).res_id = (*(camif_node)).res_id;
    (evt_info).res_type = (*(camif_node)).res_type;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (788 as i32), ((b"irq_status_0 = 0x%x irq_status_1 = 0x%x\0".as_ptr()) as *const u8), irq_status0, irq_status1);
 };
}
 };
    if (((irq_status0) & ((*((*(camif_priv)).reg_data)).eof_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (791 as i32), ((b"Received EOF\0".as_ptr()) as *const u8));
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
    if (((irq_status0) & ((*((*(camif_priv)).reg_data)).sof_irq_mask))) != 0 {
        if ((((((*(camif_priv)).enable_sof_irq_debug) as i32)) != 0) && ((((*(camif_priv)).irq_debug_cnt) <= ((((2 as i32)) as u32))))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (808 as i32), ((b"Received SOF\0".as_ptr()) as *const u8));
 };
 };
            { let __lp = ((&raw mut (*(camif_priv)).irq_debug_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(camif_priv)).irq_debug_cnt) == ((((2 as i32)) as u32))) {
                (*(camif_priv)).enable_sof_irq_debug = ((0 as i32)) != 0;
                (*(camif_priv)).irq_debug_cnt = (0 as u32);
            }
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (818 as i32), ((b"Received SOF\0".as_ptr()) as *const u8));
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
    if (((irq_status0) & ((*((*(camif_priv)).reg_data)).reg_update_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (833 as i32), ((b"Received REG_UPDATE_ACK\0".as_ptr()) as *const u8));
 };
}
 };
        if ((*(camif_priv)).event_cb).is_some() {
            (((*(camif_priv)).event_cb).unwrap_unchecked())((*(camif_priv)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        ret = (0 as i32);
    }
    if (((irq_status0) & ((*((*(camif_priv)).reg_data)).epoch0_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (843 as i32), ((b"Received EPOCH\0".as_ptr()) as *const u8));
 };
}
 };
        ((*(camif_priv)).epoch_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
        ((*(camif_priv)).epoch_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
        if ((*(camif_priv)).event_cb).is_some() {
            (((*(camif_priv)).event_cb).unwrap_unchecked())((*(camif_priv)).r#priv, (((3 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        ret = (0 as i32);
    }
    if (((irq_status0) & ((*((*(camif_priv)).reg_data)).error_irq_mask0))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (857 as i32), ((b"Received ERROR\0".as_ptr()) as *const u8));
 };
}
 };
        (err_evt_info).err_type = (((1 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (864 as i32), ((b"current monotonic timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), (ts).tv_sec, (ts).tv_nsec);
 };
        if ((*(camif_priv)).event_cb).is_some() {
            (((*(camif_priv)).event_cb).unwrap_unchecked())((*(camif_priv)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (871 as i32), ((b"Violation status = %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
        ret = (1 as i32);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (876 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
        cam_cpas_log_votes(((0 as i32)) != 0);
        if ((((((*(camif_priv)).camif_debug) as u64)) & ((2 as u64)))) != 0 {
            cam_vfe_camif_reg_dump((((*(camif_node)).res_priv) as *mut cam_isp_resource_node));
        }
    }
    if (((irq_status1) & ((*((*(camif_priv)).reg_data)).error_irq_mask1))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (885 as i32), ((b"Received ERROR\0".as_ptr()) as *const u8));
 };
}
 };
        (err_evt_info).err_type = (((1 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (892 as i32), ((b"current monotonic timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), (ts).tv_sec, (ts).tv_nsec);
 };
        if ((*(camif_priv)).event_cb).is_some() {
            (((*(camif_priv)).event_cb).unwrap_unchecked())((*(camif_priv)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (899 as i32), ((b"Violation status = %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
        ret = (1 as i32);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (904 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
        cam_cpas_log_votes(((0 as i32)) != 0);
        if ((((((*(camif_priv)).camif_debug) as u64)) & ((2 as u64)))) != 0 {
            cam_vfe_camif_reg_dump((((*(camif_node)).res_priv) as *mut cam_isp_resource_node));
        }
    }
    if ((((((*(camif_priv)).camif_debug) as u64)) & ((1 as u64)))) != 0 {
        val = cam_io_r(((((*(camif_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_priv)).camif_reg)).vfe_diag_sensor_status) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (916 as i32), ((b"VFE_DIAG_SENSOR_STATUS: 0x%x\0".as_ptr()) as *const u8), (*(camif_priv)).mem_base, val);
 };
}
 };
    }
    cam_vfe_camif_put_evt_payload(camif_priv, (((&raw mut (payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_handle_irq_bottom_half\0".as_ptr()) as *const u8), (921 as i32), ((b"returning status = %d\0".as_ptr()) as *const u8), ret);
 };
}
 };
    return ret;
}

// source line 925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_ver2_init(mut hw_intf: *mut cam_hw_intf, mut soc_info: *mut cam_hw_soc_info, mut camif_hw_info: *mut core::ffi::c_void, mut camif_node: *mut cam_isp_resource_node, mut vfe_irq_controller: *mut core::ffi::c_void) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_data);
    let mut camif_info: *mut cam_vfe_camif_ver2_hw_info = ((camif_hw_info) as *mut cam_vfe_camif_ver2_hw_info);
    let mut i: i32 = (0 as i32);
    camif_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((22752u64), (3264 as u32), ((b"cam_vfe_camif_ver2_init\0".as_ptr()) as *const u8), (937 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((22752u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((22752u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_mux_camif_data);
    if (!(!(camif_priv).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_ver2_init\0".as_ptr()) as *const u8), (939 as i32), ((b"Error! Failed to alloc for camif_priv\0".as_ptr()) as *const u8));
 };
}
 };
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
    (*(camif_node)).init = Some(cam_vfe_camif_resource_init);
    (*(camif_node)).deinit = Some(cam_vfe_camif_resource_deinit);
    (*(camif_node)).start = Some(cam_vfe_camif_resource_start);
    (*(camif_node)).stop = Some(cam_vfe_camif_resource_stop);
    (*(camif_node)).process_cmd = Some(cam_vfe_camif_process_cmd);
    (*(camif_node)).top_half_handler = Some(cam_vfe_camif_handle_irq_top_half);
    (*(camif_node)).bottom_half_handler = Some(cam_vfe_camif_handle_irq_bottom_half);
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

// source line 972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_ver2_deinit(mut camif_node: *mut cam_isp_resource_node) -> i32 {
    let mut camif_priv: *mut cam_vfe_mux_camif_data = (((*(camif_node)).res_priv) as *mut cam_vfe_mux_camif_data);
    let mut i: i32 = (0 as i32);
    if (!(!(camif_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_ver2_deinit\0".as_ptr()) as *const u8), (979 as i32), ((b"Error! camif_priv is NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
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
    (*(camif_node)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(camif_node)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(camif_node)).process_cmd = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, u32, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(camif_node)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(camif_node)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(camif_node)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((camif_priv) as *const core::ffi::c_void)); } } else { { kvfree(((camif_priv) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

