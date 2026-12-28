// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_rdi
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_rdi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
unsafe extern "C" fn cam_vfe_rdi_get_evt_payload(mut rdi_priv: *mut cam_vfe_mux_rdi_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        rc = (0 as i32);
        spin_lock((((&raw mut (*(rdi_priv)).spin_lock)) as *mut spinlock));
        if (list_empty((((((&raw mut (*(rdi_priv)).free_payload_list)) as *mut list_head)) as *const list_head))) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_rdi_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_get_evt_payload\0".as_ptr()) as *const u8), (52 as i32), ((b"No free payload\0".as_ptr()) as *const u8));
 };
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(evt_payload)) = { {
}
((((((((*((((&raw mut (*(rdi_priv)).free_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_vfe_top_irq_evt_payload) };
        list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
        rc = (0 as i32);
    } // label: done
    spin_unlock((((&raw mut (*(rdi_priv)).spin_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 66
unsafe extern "C" fn cam_vfe_rdi_put_evt_payload(mut rdi_priv: *mut cam_vfe_mux_rdi_data, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(rdi_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_put_evt_payload\0".as_ptr()) as *const u8), (73 as i32), ((b"Invalid param core_info NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_put_evt_payload\0".as_ptr()) as *const u8), (77 as i32), ((b"No payload to put\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (88u64)) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rdi_priv)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), (((&raw mut (*(rdi_priv)).free_payload_list)) as *mut list_head));
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    spin_unlock_irqrestore((((&raw mut (*(rdi_priv)).spin_lock)) as *mut spinlock), flags);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_put_evt_payload\0".as_ptr()) as *const u8), (87 as i32), ((b"Done\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 91
unsafe extern "C" fn cam_vfe_rdi_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rdi_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rdi_priv: *mut cam_vfe_mux_rdi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_rdi_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut error_flag: bool = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_err_irq_top_half\0".as_ptr()) as *const u8), (102 as i32), ((b"IRQ status_1 = %x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    rdi_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    rdi_priv = (((*(rdi_node)).res_priv) as *mut cam_vfe_mux_rdi_data);
    if ((*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_err_irq_top_half\0".as_ptr()) as *const u8), (114 as i32), ((b"RDI Error: vfe:%d: STATUS_1=0x%x\0".as_ptr()) as *const u8), (*((*(rdi_node)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_err_irq_top_half\0".as_ptr()) as *const u8), (116 as i32), ((b"Stopping further IRQ processing from vfe=%d\0".as_ptr()) as *const u8), (*((*(rdi_node)).hw_intf)).hw_idx);
 };
        cam_irq_controller_disable_all((*(rdi_priv)).vfe_irq_controller);
        error_flag = ((1 as i32)) != 0;
    }
    rc = cam_vfe_rdi_get_evt_payload(rdi_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_rdi_err_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_err_irq_top_half\0".as_ptr()) as *const u8), (125 as i32), ((b"No tasklet_cmd is free in queue\0".as_ptr()) as *const u8));
 };
 };
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_rdi_err_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_err_irq_top_half\0".as_ptr()) as *const u8), (127 as i32), ((b"STATUS_1=0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
 };
        return rc;
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    if error_flag {
        ((*(rdi_priv)).error_ts).tv_sec = (((*(evt_payload)).ts).mono_time).tv_sec;
        ((*(rdi_priv)).error_ts).tv_nsec = (((*(evt_payload)).ts).mono_time).tv_nsec;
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
    (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = cam_io_r(((((*(rdi_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(rdi_priv)).common_reg)).violation_status) as isize) as *mut core::ffi::c_void));
    if error_flag {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_rdi_err_irq_top_half\0".as_ptr()) as *const u8), (147 as i32), ((b"Violation status = 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)));
 };
    }
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 154
unsafe extern "C" fn cam_vfe_rdi_get_reg_update(mut rdi_res: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut rsrc_data: *mut cam_vfe_mux_rdi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_rdi_data);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_get_reg_update\0".as_ptr()) as *const u8), (165 as i32), ((b"Error - Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_get_reg_update\0".as_ptr()) as *const u8), (170 as i32), ((b"Error - Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_get_reg_update\0".as_ptr()) as *const u8), (176 as i32), ((b"Error - Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_get_reg_update\0".as_ptr()) as *const u8), (185 as i32), ((b"Error - buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, ((size).wrapping_mul((((4 as i32)) as u32))));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(rdi_res)).res_priv) as *mut cam_vfe_mux_rdi_data);
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).rdi_reg)).reg_update_cmd;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).reg_update_cmd_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_get_reg_update\0".as_ptr()) as *const u8), (193 as i32), ((b"RDI%d reg_update_cmd %x\0".as_ptr()) as *const u8), (((*(rdi_res)).res_id).wrapping_sub((((3 as i32)) as u32))), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_rdi_ver2_acquire_resource(mut rdi_res: *mut cam_isp_resource_node, mut acquire_param: *mut core::ffi::c_void) -> i32 {
    let mut rdi_data: *mut cam_vfe_mux_rdi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_rdi_data);
    let mut acquire_data: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    rdi_data = (((*(rdi_res)).res_priv) as *mut cam_vfe_mux_rdi_data);
    acquire_data = ((acquire_param) as *mut cam_vfe_acquire_args);
    (*(rdi_data)).event_cb = (*(acquire_data)).event_cb;
    (*(rdi_data)).r#priv = (*(acquire_data)).r#priv;
    (*(rdi_data)).sync_mode = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).sync_mode)) as *const u32);
    (*(rdi_res)).is_rdi_primary_res = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 220
unsafe extern "C" fn cam_vfe_rdi_resource_start(mut rdi_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_rdi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_rdi_data);
    let mut rc: i32 = 0 as i32;
    let mut err_irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut rdi_irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    '__lbl_end: {
        rc = (0 as i32);
        rdi_irq_mask = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        if (!(!(rdi_res).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_resource_start\0".as_ptr()) as *const u8), (229 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(rdi_res)).res_state) != ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_resource_start\0".as_ptr()) as *const u8), (235 as i32), ((b"Error! Invalid rdi res res_state:%d\0".as_ptr()) as *const u8), (*(rdi_res)).res_state);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rsrc_data = (((*(rdi_res)).res_priv) as *mut cam_vfe_mux_rdi_data);
        (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).rdi_common_reg_data)).error_irq_mask0;
        (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).rdi_common_reg_data)).error_irq_mask1;
        (*(rdi_res)).res_state = (((4 as i32)) as u32);
        cam_io_w_mb((*((*(rsrc_data)).reg_data)).reg_update_cmd_data, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).rdi_reg)).reg_update_cmd) as isize) as *mut core::ffi::c_void));
        if (!(((*(rsrc_data)).irq_err_handle) != 0)) {
            (*(rsrc_data)).irq_err_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (0 as u32), (((&raw mut (err_irq_mask))) as *mut u32), ((rdi_res) as *mut core::ffi::c_void), Some(cam_vfe_rdi_err_irq_top_half), (*(rdi_res)).bottom_half_handler, (*(rdi_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).irq_err_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_resource_start\0".as_ptr()) as *const u8), (263 as i32), ((b"Error IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                (*(rsrc_data)).irq_err_handle = (0 as i32);
            }
        }
        if (!((*(rdi_res)).is_rdi_primary_res)) {
            break '__lbl_end;
        }
        (*((((&raw mut (rdi_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*((*(rsrc_data)).reg_data)).reg_update_irq_mask) | ((*((*(rsrc_data)).reg_data)).sof_irq_mask));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_resource_start\0".as_ptr()) as *const u8), (278 as i32), ((b"RDI%d irq_mask 0x%x\0".as_ptr()) as *const u8), (((*(rdi_res)).res_id).wrapping_sub((((3 as i32)) as u32))), (*((((&raw mut (rdi_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
        if (!(((*(rsrc_data)).irq_handle) != 0)) {
            (*(rsrc_data)).irq_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (((1 as i32)) as u32), (((&raw mut (rdi_irq_mask))) as *mut u32), ((rdi_res) as *mut core::ffi::c_void), (*(rdi_res)).top_half_handler, (*(rdi_res)).bottom_half_handler, (*(rdi_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_resource_start\0".as_ptr()) as *const u8), (292 as i32), ((b"IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                (*(rsrc_data)).irq_handle = (0 as i32);
            }
        }
        ((*(rsrc_data)).sof_ts).tv_sec = (0 as i64);
        ((*(rsrc_data)).sof_ts).tv_nsec = (0 as i64);
        ((*(rsrc_data)).error_ts).tv_sec = (0 as i64);
        ((*(rsrc_data)).error_ts).tv_nsec = (0 as i64);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_resource_start\0".as_ptr()) as *const u8), (304 as i32), ((b"Start RDI %d\0".as_ptr()) as *const u8), (((*(rdi_res)).res_id).wrapping_sub((((3 as i32)) as u32))));
 };
}
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 310
unsafe extern "C" fn cam_vfe_rdi_resource_stop(mut rdi_res: *mut cam_isp_resource_node) -> i32 {
    let mut rdi_priv: *mut cam_vfe_mux_rdi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_rdi_data);
    let mut rc: i32 = (0 as i32);
    if (!(!(rdi_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_resource_stop\0".as_ptr()) as *const u8), (317 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(rdi_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(rdi_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    rdi_priv = (((*(rdi_res)).res_priv) as *mut cam_vfe_mux_rdi_data);
    if (((*(rdi_res)).res_state) == ((((4 as i32)) as u32))) {
        (*(rdi_res)).res_state = (((2 as i32)) as u32);
    }
    if ((*(rdi_priv)).irq_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(rdi_priv)).vfe_irq_controller, (((*(rdi_priv)).irq_handle) as u32));
        (*(rdi_priv)).irq_handle = (0 as i32);
    }
    if ((*(rdi_priv)).irq_err_handle) != 0 {
        cam_irq_controller_unsubscribe_irq((*(rdi_priv)).vfe_irq_controller, (((*(rdi_priv)).irq_err_handle) as u32));
        (*(rdi_priv)).irq_err_handle = (0 as i32);
    }
    return rc;
}

// source line 345
unsafe extern "C" fn cam_vfe_rdi_process_cmd(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(rsrc_node).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_process_cmd\0".as_ptr()) as *const u8), (351 as i32), ((b"Error! Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        3 => '__kf_sw_1: {
            rc = cam_vfe_rdi_get_reg_update(rsrc_node, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_process_cmd\0".as_ptr()) as *const u8), (362 as i32), ((b"unsupported RDI process command:%d\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 369
unsafe extern "C" fn cam_vfe_rdi_handle_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rdi_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rdi_priv: *mut cam_vfe_mux_rdi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_rdi_data);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    rdi_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    rdi_priv = (((*(rdi_node)).res_priv) as *mut cam_vfe_mux_rdi_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_handle_irq_top_half\0".as_ptr()) as *const u8), (381 as i32), ((b"IRQ status_0 = %x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_handle_irq_top_half\0".as_ptr()) as *const u8), (382 as i32), ((b"IRQ status_1 = %x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    rc = cam_vfe_rdi_get_evt_payload(rdi_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_rdi_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_handle_irq_top_half\0".as_ptr()) as *const u8), (386 as i32), ((b"No tasklet_cmd is free in queue\0".as_ptr()) as *const u8));
 };
 };
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_rdi_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_handle_irq_top_half\0".as_ptr()) as *const u8), (389 as i32), ((b"IRQ status0=0x%x status1=0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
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
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_handle_irq_top_half\0".as_ptr()) as *const u8), (400 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 404
unsafe extern "C" fn cam_vfe_rdi_handle_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rdi_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rdi_priv: *mut cam_vfe_mux_rdi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_rdi_data);
    let mut payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut irq_status0: u32 = 0 as u32;
    let mut irq_status1: u32 = 0 as u32;
    let mut irq_rdi_status: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    '__lbl_end: {
        ret = ((-1i128) as i32);
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
        if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_handle_irq_bottom_half\0".as_ptr()) as *const u8), (421 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
            return ret;
        }
        rdi_node = ((handler_priv) as *mut cam_isp_resource_node);
        rdi_priv = (((*(rdi_node)).res_priv) as *mut cam_vfe_mux_rdi_data);
        payload = ((evt_payload_priv) as *mut cam_vfe_top_irq_evt_payload);
        soc_info = (*(rdi_priv)).soc_info;
        soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
        irq_status0 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        irq_status1 = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (evt_info).hw_type = (((2 as i32)) as u32);
        (evt_info).hw_idx = (*((*(rdi_node)).hw_intf)).hw_idx;
        (evt_info).res_id = (*(rdi_node)).res_id;
        (evt_info).res_type = (*(rdi_node)).res_type;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_handle_irq_bottom_half\0".as_ptr()) as *const u8), (440 as i32), ((b"irq_status_0 = %x\0".as_ptr()) as *const u8), irq_status0);
 };
}
 };
        if (((irq_status0) & ((*((*(rdi_priv)).reg_data)).sof_irq_mask))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_handle_irq_bottom_half\0".as_ptr()) as *const u8), (443 as i32), ((b"Received SOF\0".as_ptr()) as *const u8));
 };
}
 };
            ((*(rdi_priv)).sof_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
            ((*(rdi_priv)).sof_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
            if ((*(rdi_priv)).event_cb).is_some() {
                (((*(rdi_priv)).event_cb).unwrap_unchecked())((*(rdi_priv)).r#priv, (((1 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            }
            ret = (0 as i32);
        }
        if (((irq_status0) & ((*((*(rdi_priv)).reg_data)).reg_update_irq_mask))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_handle_irq_bottom_half\0".as_ptr()) as *const u8), (456 as i32), ((b"Received REG UPDATE\0".as_ptr()) as *const u8));
 };
}
 };
            if ((*(rdi_priv)).event_cb).is_some() {
                (((*(rdi_priv)).event_cb).unwrap_unchecked())((*(rdi_priv)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            }
            ret = (0 as i32);
        }
        if (!(!((*(rdi_priv)).rdi_irq_status).is_null())) {
            break '__lbl_end;
        }
        irq_rdi_status = ((irq_status1) & ((*((*(rdi_priv)).rdi_irq_status)).rdi_overflow_mask));
        if (irq_rdi_status) != 0 {
            ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_rdi_handle_irq_bottom_half\0".as_ptr()) as *const u8), (475 as i32), ((b"current monotonic timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), (ts).tv_sec, (ts).tv_nsec);
 };
            cam_cpas_dump_camnoc_buff_fill_info((*(soc_private)).cpas_handle);
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_rdi_handle_irq_bottom_half\0".as_ptr()) as *const u8), (480 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_rdi_handle_irq_bottom_half\0".as_ptr()) as *const u8), (486 as i32), ((b"ERROR timestamp:[%lld.%09lld] SOF timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), ((*(rdi_priv)).error_ts).tv_sec, ((*(rdi_priv)).error_ts).tv_nsec, ((*(rdi_priv)).sof_ts).tv_sec, ((*(rdi_priv)).sof_ts).tv_nsec);
 };
            if (((irq_rdi_status) & ((*((*(rdi_priv)).rdi_irq_status)).rdi0_overflow_mask))) != 0 {
                (evt_info).res_id = (((12294 as i32)) as u32);
            } else {
                if (((irq_rdi_status) & ((*((*(rdi_priv)).rdi_irq_status)).rdi1_overflow_mask))) != 0 {
                    (evt_info).res_id = (((12295 as i32)) as u32);
                } else {
                    if (((irq_rdi_status) & ((*((*(rdi_priv)).rdi_irq_status)).rdi2_overflow_mask))) != 0 {
                        (evt_info).res_id = (((12296 as i32)) as u32);
                    } else {
                        if (((irq_rdi_status) & ((*((*(rdi_priv)).rdi_irq_status)).rdi3_overflow_mask))) != 0 {
                            (evt_info).res_id = (((12297 as i32)) as u32);
                        }
                    }
                }
            }
            (err_evt_info).err_type = (((1 as i32)) as u32);
            (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
            if ((*(rdi_priv)).event_cb).is_some() {
                (((*(rdi_priv)).event_cb).unwrap_unchecked())((*(rdi_priv)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            }
            cam_cpas_log_votes(((0 as i32)) != 0);
        }
    } // label: end
    cam_vfe_rdi_put_evt_payload(rdi_priv, (((&raw mut (payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_handle_irq_bottom_half\0".as_ptr()) as *const u8), (515 as i32), ((b"returing status = %d\0".as_ptr()) as *const u8), ret);
 };
}
 };
    return ret;
    0 as i32
}

// source line 519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_rdi_ver2_init(mut hw_intf: *mut cam_hw_intf, mut soc_info: *mut cam_hw_soc_info, mut rdi_hw_info: *mut core::ffi::c_void, mut rdi_node: *mut cam_isp_resource_node, mut vfe_irq_controller: *mut core::ffi::c_void) -> i32 {
    let mut rdi_priv: *mut cam_vfe_mux_rdi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_rdi_data);
    let mut rdi_info: *mut cam_vfe_rdi_ver2_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_rdi_ver2_hw_info);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_init: {
        rdi_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_rdi_data);
        rdi_info = ((rdi_hw_info) as *mut cam_vfe_rdi_ver2_hw_info);
        i = (0 as i32);
        rdi_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((22680u64), (3264 as u32), ((b"cam_vfe_rdi_ver2_init\0".as_ptr()) as *const u8), (531 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((22680u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((22680u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_mux_rdi_data);
        if (!(!(rdi_priv).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_ver2_init\0".as_ptr()) as *const u8), (533 as i32), ((b"Error! Failed to alloc for rdi_priv\0".as_ptr()) as *const u8));
 };
}
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(rdi_node)).res_priv = ((rdi_priv) as *mut core::ffi::c_void);
        (*(rdi_priv)).mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        (*(rdi_priv)).hw_intf = hw_intf;
        (*(rdi_priv)).common_reg = (*(rdi_info)).common_reg;
        (*(rdi_priv)).rdi_reg = (*(rdi_info)).rdi_reg;
        (*(rdi_priv)).vfe_irq_controller = vfe_irq_controller;
        (*(rdi_priv)).rdi_common_reg_data = (*(rdi_info)).common_reg_data;
        (*(rdi_priv)).soc_info = soc_info;
        (*(rdi_priv)).rdi_irq_status = (*(rdi_info)).rdi_irq_status;
        match (((*(rdi_node)).res_id) as i128) {
            3 => '__kf_sw_1: {
                (*(rdi_priv)).reg_data = (*((((&raw mut (*(rdi_info)).reg_data)) as *mut *mut cam_vfe_rdi_reg_data)).wrapping_offset(((0 as i32)) as isize));
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                (*(rdi_priv)).reg_data = (*((((&raw mut (*(rdi_info)).reg_data)) as *mut *mut cam_vfe_rdi_reg_data)).wrapping_offset(((1 as i32)) as isize));
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                (*(rdi_priv)).reg_data = (*((((&raw mut (*(rdi_info)).reg_data)) as *mut *mut cam_vfe_rdi_reg_data)).wrapping_offset(((2 as i32)) as isize));
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if !((*((((&raw mut (*(rdi_info)).reg_data)) as *mut *mut cam_vfe_rdi_reg_data)).wrapping_offset(((3 as i32)) as isize))).is_null() {
                    (*(rdi_priv)).reg_data = (*((((&raw mut (*(rdi_info)).reg_data)) as *mut *mut cam_vfe_rdi_reg_data)).wrapping_offset(((3 as i32)) as isize));
                } else {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_ver2_init\0".as_ptr()) as *const u8), (562 as i32), ((b"Error! RDI3 is not supported\0".as_ptr()) as *const u8));
 };
                    break '__lbl_err_init;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_rdi_ver2_init\0".as_ptr()) as *const u8), (567 as i32), ((b"invalid Resource id:%d\0".as_ptr()) as *const u8), (*(rdi_node)).res_id);
 };
}
 };
                break '__lbl_err_init;
            },
        }
        (*(rdi_node)).start = Some(cam_vfe_rdi_resource_start);
        (*(rdi_node)).stop = Some(cam_vfe_rdi_resource_stop);
        (*(rdi_node)).process_cmd = Some(cam_vfe_rdi_process_cmd);
        (*(rdi_node)).top_half_handler = Some(cam_vfe_rdi_handle_irq_top_half);
        (*(rdi_node)).bottom_half_handler = Some(cam_vfe_rdi_handle_irq_bottom_half);
        {
            spinlock_check((((&raw mut (*(rdi_priv)).spin_lock)) as *mut spinlock));
            (*((((&raw mut (*(rdi_priv)).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        INIT_LIST_HEAD((((&raw mut (*(rdi_priv)).free_payload_list)) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((256 as i32)))) { break '__kf_loop_2; }
                INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(rdi_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                list_add_tail((((&raw mut ((*((((&raw mut (*(rdi_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(rdi_priv)).free_payload_list)) as *mut list_head));
            }
        }
        return (0 as i32);
    } // label: err_init
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rdi_priv) as *const core::ffi::c_void)); } } else { { kvfree(((rdi_priv) as *const core::ffi::c_void)); } });
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_rdi_ver2_deinit(mut rdi_node: *mut cam_isp_resource_node) -> i32 {
    let mut rdi_priv: *mut cam_vfe_mux_rdi_data = (((*(rdi_node)).res_priv) as *mut cam_vfe_mux_rdi_data);
    let mut i: i32 = (0 as i32);
    if (!(!(rdi_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_rdi_ver2_deinit\0".as_ptr()) as *const u8), (598 as i32), ((b"Error! rdi_priv NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(rdi_priv)).free_payload_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(rdi_priv)).evt_payload)) as *mut cam_vfe_top_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
        }
    }
    (*(rdi_node)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(rdi_node)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(rdi_node)).process_cmd = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node, u32, *mut core::ffi::c_void, u32) -> i32>::None);
    (*(rdi_node)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(rdi_node)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(rdi_node)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rdi_priv) as *const core::ffi::c_void)); } } else { { kvfree(((rdi_priv) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

