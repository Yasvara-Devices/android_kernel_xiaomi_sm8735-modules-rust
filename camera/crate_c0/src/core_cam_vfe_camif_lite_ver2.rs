// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_camif_lite_ver2
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_camif_lite_ver2.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
unsafe extern "C" fn cam_vfe_camif_lite_get_evt_payload(mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        rc = (0 as i32);
        spin_lock((((&raw mut (*(camif_lite_priv)).spin_lock)) as *mut spinlock));
        if (list_empty((((((&raw mut (*(camif_lite_priv)).free_payload_list)) as *mut list_head)) as *const list_head))) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_lite_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_evt_payload\0".as_ptr()) as *const u8), (52 as i32), ((b"No free payload\0".as_ptr()) as *const u8));
 };
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(evt_payload)) = { {
}
((((((((*((((&raw mut (*(camif_lite_priv)).free_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_vfe_top_irq_evt_payload) };
        list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
        rc = (0 as i32);
    } // label: done
    spin_unlock((((&raw mut (*(camif_lite_priv)).spin_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 66
unsafe extern "C" fn cam_vfe_camif_lite_put_evt_payload(mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(camif_lite_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_put_evt_payload\0".as_ptr()) as *const u8), (73 as i32), ((b"Invalid param core_info NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_put_evt_payload\0".as_ptr()) as *const u8), (77 as i32), ((b"No payload to put\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (88u64)) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(camif_lite_priv)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), (((&raw mut (*(camif_lite_priv)).free_payload_list)) as *mut list_head));
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    spin_unlock_irqrestore((((&raw mut (*(camif_lite_priv)).spin_lock)) as *mut spinlock), flags);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_put_evt_payload\0".as_ptr()) as *const u8), (87 as i32), ((b"Done\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 91
unsafe extern "C" fn cam_vfe_camif_lite_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut camif_lite_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut error_flag: bool = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8), (103 as i32), ((b"IRQ status_0 = %x, IRQ status_1 = %x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    camif_lite_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    camif_lite_priv = (((*(camif_lite_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data);
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize))) != 0) || (((((*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize))) & ((*((*(camif_lite_priv)).reg_data)).lite_err_irq_mask0))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8), (117 as i32), ((b"CAMIF LITE ERR VFE:%d IRQ STATUS_0=0x%x STATUS_1=0x%x\0".as_ptr()) as *const u8), (*((*(camif_lite_node)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8), (119 as i32), ((b"Stopping further IRQ processing from VFE:%d\0".as_ptr()) as *const u8), (*((*(camif_lite_node)).hw_intf)).hw_idx);
 };
        cam_irq_controller_disable_all((*(camif_lite_priv)).vfe_irq_controller);
        error_flag = ((1 as i32)) != 0;
    }
    rc = cam_vfe_camif_lite_get_evt_payload(camif_lite_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8), (128 as i32), ((b"No tasklet_cmd is free in queue\0".as_ptr()) as *const u8));
 };
 };
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8), (131 as i32), ((b"IRQ STATUS_0=0x%x STATUS_1=0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
 };
        return rc;
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    if error_flag {
        ((*(camif_lite_priv)).error_ts).tv_sec = (((*(evt_payload)).ts).mono_time).tv_sec;
        ((*(camif_lite_priv)).error_ts).tv_nsec = (((*(evt_payload)).ts).mono_time).tv_nsec;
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
    (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).violation_status) as isize) as *mut core::ffi::c_void));
    if error_flag {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8), (151 as i32), ((b"Violation status = 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)));
 };
    }
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 159
unsafe extern "C" fn cam_vfe_camif_lite_get_reg_update(mut camif_lite_res: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut rsrc_data: *mut cam_vfe_mux_camif_lite_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (171 as i32), ((b"Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (176 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (183 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (191 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(camif_lite_res)).res_priv) as *mut cam_vfe_mux_camif_lite_data);
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).camif_lite_reg)).reg_update_cmd;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).dual_pd_reg_update_cmd_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (199 as i32), ((b"CAMIF Lite reg_update_cmd %x offset %x\0".as_ptr()) as *const u8), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_lite_ver2_acquire_resource(mut camif_lite_res: *mut cam_isp_resource_node, mut acquire_param: *mut core::ffi::c_void) -> i32 {
    let mut camif_lite_data: *mut cam_vfe_mux_camif_lite_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data);
    let mut acquire_data: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut rc: i32 = (0 as i32);
    if (!(!(camif_lite_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_ver2_acquire_resource\0".as_ptr()) as *const u8), (218 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    camif_lite_data = (((*(camif_lite_res)).res_priv) as *mut cam_vfe_mux_camif_lite_data);
    acquire_data = ((acquire_param) as *mut cam_vfe_acquire_args);
    (*(camif_lite_data)).sync_mode = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).sync_mode)) as *const u32);
    (*(camif_lite_data)).event_cb = (*(acquire_data)).event_cb;
    (*(camif_lite_data)).r#priv = (*(acquire_data)).r#priv;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_ver2_acquire_resource\0".as_ptr()) as *const u8), (232 as i32), ((b"hw id:%d sync_mode=%d\0".as_ptr()) as *const u8), (*((*(camif_lite_res)).hw_intf)).hw_idx, (*(camif_lite_data)).sync_mode);
 };
}
 };
    return rc;
}

// source line 236
unsafe extern "C" fn cam_vfe_camif_lite_resource_start(mut camif_lite_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_camif_lite_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data);
    let mut val: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    let mut err_irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    if (!(!(camif_lite_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (245 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(camif_lite_res)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (251 as i32), ((b"Error! Invalid camif lite res res_state:%d\0".as_ptr()) as *const u8), (*(camif_lite_res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(camif_lite_res)).res_priv) as *mut cam_vfe_mux_camif_lite_data);
    (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).lite_err_irq_mask0;
    (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).lite_err_irq_mask1;
    val = cam_io_r_mb(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg) as isize) as *mut core::ffi::c_void));
    if (((*(rsrc_data)).sync_mode) == ((((2 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).extern_reg_update_shift) as u32))) as u32))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).dual_pd_path_sel_shift) as u32))) as u32))); val = __nv; __nv };
    cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (276 as i32), ((b"hw id:%d core_cfg val:%d\0".as_ptr()) as *const u8), (*((*(camif_lite_res)).hw_intf)).hw_idx, val);
 };
}
 };
    cam_io_w_mb((*((*(rsrc_data)).reg_data)).lite_epoch_line_cfg, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_lite_reg)).lite_epoch_irq) as isize) as *mut core::ffi::c_void));
    (*(camif_lite_res)).res_state = (((4 as i32)) as u32);
    cam_io_w_mb((*((*(rsrc_data)).reg_data)).dual_pd_reg_update_cmd_data, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_lite_reg)).reg_update_cmd) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (291 as i32), ((b"hw id:%d RUP val:%d\0".as_ptr()) as *const u8), (*((*(camif_lite_res)).hw_intf)).hw_idx, (*((*(rsrc_data)).reg_data)).dual_pd_reg_update_cmd_data);
 };
}
 };
    if (!(((*(rsrc_data)).irq_err_handle) != 0)) {
        (*(rsrc_data)).irq_err_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (0 as u32), (((&raw mut (err_irq_mask))) as *mut u32), ((camif_lite_res) as *mut core::ffi::c_void), Some(cam_vfe_camif_lite_err_irq_top_half), (*(camif_lite_res)).bottom_half_handler, (*(camif_lite_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(rsrc_data)).irq_err_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (305 as i32), ((b"Error IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
            rc = ((12 as i32)).wrapping_neg();
            (*(rsrc_data)).irq_err_handle = (0 as i32);
        }
    }
    ((*(rsrc_data)).error_ts).tv_sec = (0 as i64);
    ((*(rsrc_data)).error_ts).tv_nsec = (0 as i64);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (315 as i32), ((b"Start Camif Lite IFE %d Done\0".as_ptr()) as *const u8), (*((*(camif_lite_res)).hw_intf)).hw_idx);
 };
}
 };
    return rc;
}

// source line 319
unsafe extern "C" fn cam_vfe_camif_lite_resource_stop(mut camif_lite_res: *mut cam_isp_resource_node) -> i32 {
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data);
    let mut rc: i32 = (0 as i32);
    if (!(!(camif_lite_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_stop\0".as_ptr()) as *const u8), (326 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(camif_lite_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(camif_lite_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    camif_lite_priv = ((camif_lite_res) as *mut cam_vfe_mux_camif_lite_data);
    if (((*(camif_lite_res)).res_state) == ((((4 as i32)) as u32))) {
        (*(camif_lite_res)).res_state = (((2 as i32)) as u32);
    }
    if ((*(camif_lite_priv)).irq_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(camif_lite_priv)).vfe_irq_controller, (((*(camif_lite_priv)).irq_handle) as u32));
        (*(camif_lite_priv)).irq_handle = (0 as i32);
    }
    if ((*(camif_lite_priv)).irq_err_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(camif_lite_priv)).vfe_irq_controller, (((*(camif_lite_priv)).irq_err_handle) as u32));
        (*(camif_lite_priv)).irq_err_handle = (0 as i32);
    }
    return rc;
}

// source line 356
unsafe extern "C" fn cam_vfe_camif_lite_process_cmd(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(rsrc_node).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_process_cmd\0".as_ptr()) as *const u8), (363 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        3 => '__kf_sw_1: {
            rc = cam_vfe_camif_lite_get_reg_update(rsrc_node, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_process_cmd\0".as_ptr()) as *const u8), (379 as i32), ((b"unsupported process command:%d\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 386
unsafe extern "C" fn cam_vfe_camif_lite_handle_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut camif_lite_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    camif_lite_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    camif_lite_priv = (((*(camif_lite_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8), (398 as i32), ((b"IRQ status_0 = %x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8), (399 as i32), ((b"IRQ status_1 = %x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    rc = cam_vfe_camif_lite_get_evt_payload(camif_lite_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8), (403 as i32), ((b"No tasklet_cmd is free in queue\0".as_ptr()) as *const u8));
 };
 };
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8), (406 as i32), ((b"IRQ status0=0x%x status1=0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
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
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8), (417 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 421
unsafe extern "C" fn cam_vfe_camif_lite_handle_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (4 as i32);
    let mut camif_lite_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data);
    let mut payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut irq_status0: u32 = 0 as u32;
    let mut irq_status1: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (438 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    camif_lite_node = ((handler_priv) as *mut cam_isp_resource_node);
    camif_lite_priv = (((*(camif_lite_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data);
    payload = ((evt_payload_priv) as *mut cam_vfe_top_irq_evt_payload);
    irq_status0 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    irq_status1 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    soc_info = (*(camif_lite_priv)).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    (evt_info).hw_type = (((2 as i32)) as u32);
    (evt_info).hw_idx = (*((*(camif_lite_node)).hw_intf)).hw_idx;
    (evt_info).res_id = (*(camif_lite_node)).res_id;
    (evt_info).res_type = (*(camif_lite_node)).res_type;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (457 as i32), ((b"irq_status_0 = 0x%x irq_status_1 = 0x%x\0".as_ptr()) as *const u8), irq_status0, irq_status1);
 };
}
 };
    if (((irq_status0) & ((*((*(camif_lite_priv)).reg_data)).lite_sof_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (461 as i32), ((b"VFE:%d CAMIF Lite Received SOF\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
        ret = (0 as i32);
    }
    if (((irq_status0) & ((*((*(camif_lite_priv)).reg_data)).lite_epoch0_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (467 as i32), ((b"VFE:%d CAMIF Lite Received EPOCH\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
        ret = (0 as i32);
    }
    if (((irq_status0) & ((*((*(camif_lite_priv)).reg_data)).dual_pd_reg_upd_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (473 as i32), ((b"VFE:%d CAMIF Lite Received REG_UPDATE_ACK\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
        ret = (0 as i32);
    }
    if (((irq_status0) & ((*((*(camif_lite_priv)).reg_data)).lite_eof_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (479 as i32), ((b"VFE:%d CAMIF Lite Received EOF\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
        ret = (0 as i32);
    }
    if (((((irq_status0) & ((*((*(camif_lite_priv)).reg_data)).lite_err_irq_mask0))) != 0) || ((((irq_status1) & ((*((*(camif_lite_priv)).reg_data)).lite_err_irq_mask1))) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (486 as i32), ((b"VFE:%d CAMIF LITE Received ERROR\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
        (err_evt_info).err_type = (((1 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        cam_cpas_dump_camnoc_buff_fill_info((*(soc_private)).cpas_handle);
        ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (496 as i32), ((b"current monotonic timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), (ts).tv_sec, (ts).tv_nsec);
 };
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (500 as i32), ((b"ERROR timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), ((*(camif_lite_priv)).error_ts).tv_sec, ((*(camif_lite_priv)).error_ts).tv_nsec);
 };
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (502 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
        if ((*(camif_lite_priv)).event_cb).is_some() {
            (((*(camif_lite_priv)).event_cb).unwrap_unchecked())((*(camif_lite_priv)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        ret = (1 as i32);
        cam_cpas_log_votes(((0 as i32)) != 0);
    }
    cam_vfe_camif_lite_put_evt_payload(camif_lite_priv, (((&raw mut (payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (516 as i32), ((b"returning status = %d\0".as_ptr()) as *const u8), ret);
 };
}
 };
    return ret;
}

// source line 520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_lite_ver2_init(mut hw_intf: *mut cam_hw_intf, mut soc_info: *mut cam_hw_soc_info, mut camif_lite_hw_info: *mut core::ffi::c_void, mut camif_lite_node: *mut cam_isp_resource_node, mut vfe_irq_controller: *mut core::ffi::c_void) -> i32 {
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data);
    let mut camif_lite_info: *mut cam_vfe_camif_lite_ver2_hw_info = ((camif_lite_hw_info) as *mut cam_vfe_camif_lite_ver2_hw_info);
    let mut i: i32 = (0 as i32);
    camif_lite_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((22656u64), (3264 as u32), ((b"cam_vfe_camif_lite_ver2_init\0".as_ptr()) as *const u8), (533 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((22656u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((22656u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_mux_camif_lite_data);
    if (!(!(camif_lite_priv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(camif_lite_node)).res_priv = ((camif_lite_priv) as *mut core::ffi::c_void);
    (*(camif_lite_priv)).mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    (*(camif_lite_priv)).camif_lite_reg = (*(camif_lite_info)).camif_lite_reg;
    (*(camif_lite_priv)).common_reg = (*(camif_lite_info)).common_reg;
    (*(camif_lite_priv)).reg_data = (*(camif_lite_info)).reg_data;
    (*(camif_lite_priv)).hw_intf = hw_intf;
    (*(camif_lite_priv)).soc_info = soc_info;
    (*(camif_lite_priv)).vfe_irq_controller = vfe_irq_controller;
    (*(camif_lite_node)).init = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(camif_lite_node)).deinit = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(camif_lite_node)).start = Some(cam_vfe_camif_lite_resource_start);
    (*(camif_lite_node)).stop = Some(cam_vfe_camif_lite_resource_stop);
    (*(camif_lite_node)).process_cmd = Some(cam_vfe_camif_lite_process_cmd);
    (*(camif_lite_node)).top_half_handler = Some(cam_vfe_camif_lite_handle_irq_top_half);
    (*(camif_lite_node)).bottom_half_handler = Some(cam_vfe_camif_lite_handle_irq_bottom_half);
    {
        spinlock_check((((&raw mut (*(camif_lite_priv)).spin_lock)) as *mut spinlock));
        (*((((&raw mut (*(camif_lite_priv)).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (*(camif_lite_priv)).free_payload_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(camif_lite_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add_tail((((&raw mut ((*((((&raw mut (*(camif_lite_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(camif_lite_priv)).free_payload_list)) as *mut list_head));
        }
    }
    return (0 as i32);
}

// source line 569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_lite_ver2_deinit(mut camif_lite_node: *mut cam_isp_resource_node) -> i32 {
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data = (((*(camif_lite_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data);
    let mut i: i32 = (0 as i32);
    if (!(!(camif_lite_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_camif_lite_ver2_deinit\0".as_ptr()) as *const u8), (577 as i32), ((b"Error! camif_priv is NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(camif_lite_priv)).free_payload_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(camif_lite_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
        }
    }
    (*(camif_lite_node)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(camif_lite_node)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(camif_lite_node)).process_cmd = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, u32, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(camif_lite_node)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(camif_lite_node)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(camif_lite_node)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((camif_lite_priv) as *const core::ffi::c_void)); } } else { { kvfree(((camif_lite_priv) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

