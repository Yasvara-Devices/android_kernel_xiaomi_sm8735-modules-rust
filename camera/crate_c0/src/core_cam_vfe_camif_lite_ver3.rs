// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_camif_lite_ver3
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_camif_lite_ver3.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 51
unsafe extern "C" fn cam_vfe_camif_lite_get_evt_payload(mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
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
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_lite_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_evt_payload\0".as_ptr()) as *const u8), (59 as i32), ((b"No free CAMIF LITE event payload\0".as_ptr()) as *const u8));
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

// source line 73
unsafe extern "C" fn cam_vfe_camif_lite_put_evt_payload(mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3, mut evt_payload: *mut *mut cam_vfe_top_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(camif_lite_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_put_evt_payload\0".as_ptr()) as *const u8), (80 as i32), ((b"Invalid param core_info NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_put_evt_payload\0".as_ptr()) as *const u8), (84 as i32), ((b"No payload to put\0".as_ptr()) as *const u8));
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
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_put_evt_payload\0".as_ptr()) as *const u8), (94 as i32), ((b"Done\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 98
unsafe extern "C" fn cam_vfe_camif_lite_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut camif_lite_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut error_flag: bool = ((0 as i32)) != 0;
    camif_lite_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    camif_lite_priv = (((*(camif_lite_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    soc_private = (((*((*(camif_lite_priv)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8), (115 as i32), ((b"Invalid soc_private\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if ((((*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize))) != 0) || (((((*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize))) & ((*((*(camif_lite_priv)).reg_data)).error_irq_mask0))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8), (130 as i32), ((b"VFE:%d CAMIF LITE:%d Err IRQ status_1: 0x%X status_2: 0x%X\0".as_ptr()) as *const u8), (*((*(camif_lite_node)).hw_intf)).hw_idx, (*(camif_lite_node)).res_id, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize)));
 };
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_err_irq_top_half\0".as_ptr()) as *const u8), (132 as i32), ((b"Stopping further IRQ processing from VFE:%d\0".as_ptr()) as *const u8), (*((*(camif_lite_node)).hw_intf)).hw_idx);
 };
        cam_irq_controller_disable_all((*(camif_lite_priv)).vfe_irq_controller);
        error_flag = ((1 as i32)) != 0;
    }
    rc = cam_vfe_camif_lite_get_evt_payload(camif_lite_priv, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    if (rc) != 0 {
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
    (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }) as isize)) = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).bus_overflow_status) as isize) as *mut core::ffi::c_void));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 165
unsafe extern "C" fn cam_vfe_camif_lite_get_reg_update(mut camif_lite_res: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut rsrc_data: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (177 as i32), ((b"Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (183 as i32), ((b"Invalid args: cdm args %pK\0".as_ptr()) as *const u8), cdm_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (188 as i32), ((b"CAMIF LITE:%d %s get RUP\0".as_ptr()) as *const u8), (*(camif_lite_res)).res_id, (((&raw mut (*(camif_lite_res)).res_name)) as *mut u8));
 };
}
 };
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (193 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (201 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(camif_lite_res)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).camif_lite_reg)).reg_update_cmd;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).reg_update_cmd_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_get_reg_update\0".as_ptr()) as *const u8), (210 as i32), ((b"CAMIF LITE:%d %s reg_update_cmd 0x%X offset 0x%X\0".as_ptr()) as *const u8), (*(camif_lite_res)).res_id, (((&raw mut (*(camif_lite_res)).res_name)) as *mut u8), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_lite_ver3_acquire_resource(mut camif_lite_res: *mut cam_isp_resource_node, mut acquire_param: *mut core::ffi::c_void) -> i32 {
    let mut camif_lite_data: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut acquire_data: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    if (!(!(camif_lite_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_ver3_acquire_resource\0".as_ptr()) as *const u8), (228 as i32), ((b"Error Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    camif_lite_data = (((*(camif_lite_res)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    acquire_data = ((acquire_param) as *mut cam_vfe_acquire_args);
    (*(camif_lite_data)).sync_mode = core::ptr::read_unaligned(((&raw mut (*((cam_vfe_acquire_args::__fld_ptr_vfe_in(((acquire_data) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args)).sync_mode)) as *const u32);
    (*(camif_lite_data)).event_cb = (*(acquire_data)).event_cb;
    (*(camif_lite_data)).r#priv = (*(acquire_data)).r#priv;
    (*(camif_lite_res)).is_rdi_primary_res = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_ver3_acquire_resource\0".as_ptr()) as *const u8), (244 as i32), ((b"Acquired VFE:%d CAMIF LITE:%d %s sync_mode=%d\0".as_ptr()) as *const u8), (*((*(camif_lite_res)).hw_intf)).hw_idx, (*(camif_lite_res)).res_id, (((&raw mut (*(camif_lite_res)).res_name)) as *mut u8), (*(camif_lite_data)).sync_mode);
 };
}
 };
    return (0 as i32);
}

// source line 248
unsafe extern "C" fn cam_vfe_camif_lite_resource_start(mut camif_lite_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut val: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut err_irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut irq_mask: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    '__lbl_subscribe_err: {
        '__lbl_skip_core_cfg: {
            soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
            val = (0 as u32);
            rc = (0 as i32);
            if (!(!(camif_lite_res).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (259 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(camif_lite_res)).res_state) != ((((2 as i32)) as u32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (265 as i32), ((b"Invalid camif lite res res_state:%d\0".as_ptr()) as *const u8), (*(camif_lite_res)).res_state);
 };
                return ((22 as i32)).wrapping_neg();
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (270 as i32), ((b"CAMIF LITE:%d %s Start\0".as_ptr()) as *const u8), (*(camif_lite_res)).res_id, (((&raw mut (*(camif_lite_res)).res_name)) as *mut u8));
 };
}
 };
            rsrc_data = (((*(camif_lite_res)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
            soc_private = (((*((*(rsrc_data)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
            if (!(!(soc_private).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (277 as i32), ((b"Invalid soc_private\0".as_ptr()) as *const u8));
 };
                return ((19 as i32)).wrapping_neg();
            }
            if (*(soc_private)).is_ife_lite {
                break '__lbl_skip_core_cfg;
            }
            val = cam_io_r_mb(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg_0) as isize) as *mut core::ffi::c_void));
            if (((((*(camif_lite_res)).res_id) == ((((9 as i32)) as u32)))) && ((((*(rsrc_data)).sync_mode) == ((((2 as i32)) as u32))))) {
                { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).extern_reg_update_shift) as u32))) as u32))); val = __nv; __nv };
            }
            if (((*(camif_lite_res)).res_id) == ((((8 as i32)) as u32))) {
                { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).reg_data)).operating_mode_shift) as u32))) as u32))); val = __nv; __nv };
                { let __old = val; let __nv = (__old | (((((((*(rsrc_data)).cam_common_cfg).input_mux_sel_pdaf) & ((((1 as i32)) as u32)))) << (((31 as i32)) as u32)))); val = __nv; __nv };
            }
            cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).core_cfg_0) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (302 as i32), ((b"VFE:%d core_cfg val:%d\0".as_ptr()) as *const u8), (*((*(camif_lite_res)).hw_intf)).hw_idx, val);
 };
}
 };
            cam_io_w_mb((*((*(rsrc_data)).reg_data)).epoch_line_cfg, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_lite_reg)).lite_epoch_irq) as isize) as *mut core::ffi::c_void));
            ((*(rsrc_data)).error_ts).tv_sec = (0 as i64);
            ((*(rsrc_data)).error_ts).tv_nsec = (0 as i64);
            ((*(rsrc_data)).sof_ts).tv_sec = (0 as i64);
            ((*(rsrc_data)).sof_ts).tv_nsec = (0 as i64);
            ((*(rsrc_data)).epoch_ts).tv_sec = (0 as i64);
            ((*(rsrc_data)).epoch_ts).tv_nsec = (0 as i64);
            ((*(rsrc_data)).eof_ts).tv_sec = (0 as i64);
            ((*(rsrc_data)).eof_ts).tv_nsec = (0 as i64);
        } // label: skip_core_cfg
        (*(camif_lite_res)).res_state = (((4 as i32)) as u32);
        cam_io_w_mb((*((*(rsrc_data)).reg_data)).reg_update_cmd_data, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_lite_reg)).reg_update_cmd) as isize) as *mut core::ffi::c_void));
        memset((((((&raw mut (err_irq_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
        memset((((((&raw mut (irq_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
        val = cam_io_r(((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).top_debug_cfg) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old | ((*((*(rsrc_data)).reg_data)).top_debug_cfg_en)); val = __nv; __nv };
        cam_io_w_mb(val, ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).common_reg)).top_debug_cfg) as isize) as *mut core::ffi::c_void));
        if (!((*(camif_lite_res)).is_rdi_primary_res)) {
            break '__lbl_subscribe_err;
        }
        (*((((&raw mut (irq_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((*((*(rsrc_data)).reg_data)).epoch0_irq_mask) | ((*((*(rsrc_data)).reg_data)).eof_irq_mask));
        if (!(((*(rsrc_data)).irq_handle) != 0)) {
            (*(rsrc_data)).irq_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (((3 as i32)) as u32), (((&raw mut (irq_mask))) as *mut u32), ((camif_lite_res) as *mut core::ffi::c_void), (*(camif_lite_res)).top_half_handler, (*(camif_lite_res)).bottom_half_handler, (*(camif_lite_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (353 as i32), ((b"IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                (*(rsrc_data)).irq_handle = (0 as i32);
            }
        }
        (*((((&raw mut (irq_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).sof_irq_mask;
        if (!(((*(rsrc_data)).sof_irq_handle) != 0)) {
            (*(rsrc_data)).sof_irq_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (((1 as i32)) as u32), (((&raw mut (irq_mask))) as *mut u32), ((camif_lite_res) as *mut core::ffi::c_void), (*(camif_lite_res)).top_half_handler, (*(camif_lite_res)).bottom_half_handler, (*(camif_lite_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).sof_irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (374 as i32), ((b"IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                (*(rsrc_data)).sof_irq_handle = (0 as i32);
            }
        }
    } // label: subscribe_err
    (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).error_irq_mask0;
    (*((((&raw mut (err_irq_mask))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((*(rsrc_data)).reg_data)).error_irq_mask2;
    if (!(((*(rsrc_data)).irq_err_handle) != 0)) {
        (*(rsrc_data)).irq_err_handle = cam_irq_controller_subscribe_irq((*(rsrc_data)).vfe_irq_controller, (0 as u32), (((&raw mut (err_irq_mask))) as *mut u32), ((camif_lite_res) as *mut core::ffi::c_void), Some(cam_vfe_camif_lite_err_irq_top_half), (*(camif_lite_res)).bottom_half_handler, (*(camif_lite_res)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(rsrc_data)).irq_err_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (400 as i32), ((b"Error IRQ handle subscribe failure\0".as_ptr()) as *const u8));
 };
            rc = ((12 as i32)).wrapping_neg();
            (*(rsrc_data)).irq_err_handle = (0 as i32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_resource_start\0".as_ptr()) as *const u8), (408 as i32), ((b"VFE:%d CAMIF LITE:%d %s Start Done\0".as_ptr()) as *const u8), (*((*(camif_lite_res)).hw_intf)).hw_idx, (*(camif_lite_res)).res_id, (((&raw mut (*(camif_lite_res)).res_name)) as *mut u8));
 };
}
 };
    return rc;
    0 as i32
}

// source line 412
unsafe extern "C" fn cam_vfe_camif_lite_reg_dump(mut camif_lite_res: *mut cam_isp_resource_node) -> i32 {
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut wm_idx: u32 = 0 as u32;
    '__lbl_end_dump: {
        '__lbl_wr_dump: {
            '__lbl_dump_lcr: {
                '__lbl_dump_pdlib: {
                    '__lbl_dump_rdi_3: {
                        '__lbl_dump_rdi_2: {
                            '__lbl_dump_rdi_1: {
                                soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
                                if (!(!(camif_lite_res).is_null())) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (420 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
                                    return ((22 as i32)).wrapping_neg();
                                }
                                if (((((*(camif_lite_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(camif_lite_res)).res_state) == ((((1 as i32)) as u32))))) {
                                    return (0 as i32);
                                }
                                camif_lite_priv = (((*(camif_lite_res)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
                                soc_private = (((*((*(camif_lite_priv)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
                                if (!(!(soc_private).is_null())) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (433 as i32), ((b"Invalid soc_private\0".as_ptr()) as *const u8));
 };
                                    return ((19 as i32)).wrapping_neg();
                                }
                                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (437 as i32), ((b"IFE:%d TOP\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
                                if (!((*(soc_private)).is_ife_lite)) {
                                    {
                                        offset = (0 as u32);
                                        let mut __kf_first_1: bool = true;
                                        '__kf_loop_1: loop {
                                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                                            if !(((offset) <= ((((508 as i32)) as u32)))) { break '__kf_loop_1; }
                                            if ((((((((offset) == ((((28 as i32)) as u32)))) || (((offset) == ((((52 as i32)) as u32)))))) || (((offset) == ((((56 as i32)) as u32)))))) || (((offset) == ((((144 as i32)) as u32))))) {
                                                continue '__kf_loop_1;
                                            }
                                            val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                                            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (446 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                                        }
                                    }
                                } else {
                                    {
                                        offset = (0 as u32);
                                        let mut __kf_first_2: bool = true;
                                        '__kf_loop_2: loop {
                                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                                            if !(((offset) <= ((((116 as i32)) as u32)))) { break '__kf_loop_2; }
                                            if ((((((offset) == ((((12 as i32)) as u32)))) || (((offset) == ((((32 as i32)) as u32)))))) || (((offset) == ((((36 as i32)) as u32))))) {
                                                continue '__kf_loop_2;
                                            }
                                            val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                                            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (455 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                                        }
                                    }
                                }
                                if (((*(camif_lite_res)).res_id) != ((((3 as i32)) as u32))) {
                                    break '__lbl_dump_rdi_1;
                                }
                                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (463 as i32), ((b"IFE:%d RDI0 CAMIF\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
                                if (!((*(soc_private)).is_ife_lite)) {
                                    {
                                        offset = (((39424 as i32)) as u32);
                                        let mut __kf_first_3: bool = true;
                                        '__kf_loop_3: loop {
                                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                                            if !(((offset) <= ((((39932 as i32)) as u32)))) { break '__kf_loop_3; }
                                            if ((offset) == ((((39432 as i32)) as u32))) {
                                                offset = (((39520 as i32)) as u32);
                                            }
                                            val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                                            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (471 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                                            if ((offset) == ((((39520 as i32)) as u32))) {
                                                offset = (((39524 as i32)) as u32);
                                            } else {
                                                if ((offset) == ((((39536 as i32)) as u32))) {
                                                    offset = (((39660 as i32)) as u32);
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    {
                                        offset = (((4608 as i32)) as u32);
                                        let mut __kf_first_4: bool = true;
                                        '__kf_loop_4: loop {
                                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                                            if !(((offset) <= ((((5116 as i32)) as u32)))) { break '__kf_loop_4; }
                                            if ((offset) == ((((4616 as i32)) as u32))) {
                                                offset = (((4704 as i32)) as u32);
                                            }
                                            val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                                            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (484 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                                            if ((offset) == ((((4704 as i32)) as u32))) {
                                                offset = (((4708 as i32)) as u32);
                                            } else {
                                                if ((offset) == ((((4720 as i32)) as u32))) {
                                                    offset = (((4844 as i32)) as u32);
                                                }
                                            }
                                        }
                                    }
                                }
                                break '__lbl_wr_dump;
                            } // label: dump_rdi_1
                            if (((*(camif_lite_res)).res_id) != ((((4 as i32)) as u32))) {
                                break '__lbl_dump_rdi_2;
                            }
                            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (499 as i32), ((b"IFE:%d RDI1 CAMIF\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
                            if (!((*(soc_private)).is_ife_lite)) {
                                {
                                    offset = (((39936 as i32)) as u32);
                                    let mut __kf_first_5: bool = true;
                                    '__kf_loop_5: loop {
                                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                                        if !(((offset) <= ((((40444 as i32)) as u32)))) { break '__kf_loop_5; }
                                        if ((offset) == ((((39944 as i32)) as u32))) {
                                            offset = (((40032 as i32)) as u32);
                                        }
                                        val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (507 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                                        if ((offset) == ((((40032 as i32)) as u32))) {
                                            offset = (((40036 as i32)) as u32);
                                        } else {
                                            if ((offset) == ((((40048 as i32)) as u32))) {
                                                offset = (((40428 as i32)) as u32);
                                            }
                                        }
                                    }
                                }
                            } else {
                                {
                                    offset = (((5120 as i32)) as u32);
                                    let mut __kf_first_6: bool = true;
                                    '__kf_loop_6: loop {
                                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                                        if !(((offset) <= ((((5628 as i32)) as u32)))) { break '__kf_loop_6; }
                                        if ((offset) == ((((5128 as i32)) as u32))) {
                                            offset = (((5216 as i32)) as u32);
                                        }
                                        val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (520 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                                        if ((offset) == ((((5216 as i32)) as u32))) {
                                            offset = (((5220 as i32)) as u32);
                                        } else {
                                            if ((offset) == ((((5232 as i32)) as u32))) {
                                                offset = (((5612 as i32)) as u32);
                                            }
                                        }
                                    }
                                }
                            }
                            break '__lbl_wr_dump;
                        } // label: dump_rdi_2
                        if (((*(camif_lite_res)).res_id) != ((((5 as i32)) as u32))) {
                            break '__lbl_dump_rdi_3;
                        }
                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (535 as i32), ((b"IFE:%d RDI2 CAMIF\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
                        if (!((*(soc_private)).is_ife_lite)) {
                            {
                                offset = (((40448 as i32)) as u32);
                                let mut __kf_first_7: bool = true;
                                '__kf_loop_7: loop {
                                    if __kf_first_7 { __kf_first_7 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                                    if !(((offset) <= ((((40956 as i32)) as u32)))) { break '__kf_loop_7; }
                                    if ((offset) == ((((40456 as i32)) as u32))) {
                                        offset = (((40544 as i32)) as u32);
                                    }
                                    val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (543 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                                    if ((offset) == ((((40544 as i32)) as u32))) {
                                        offset = (((40548 as i32)) as u32);
                                    } else {
                                        if ((offset) == ((((40560 as i32)) as u32))) {
                                            offset = (((40940 as i32)) as u32);
                                        }
                                    }
                                }
                            }
                        } else {
                            {
                                offset = (((5632 as i32)) as u32);
                                let mut __kf_first_8: bool = true;
                                '__kf_loop_8: loop {
                                    if __kf_first_8 { __kf_first_8 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                                    if !(((offset) <= ((((6140 as i32)) as u32)))) { break '__kf_loop_8; }
                                    if ((offset) == ((((5640 as i32)) as u32))) {
                                        offset = (((5728 as i32)) as u32);
                                    }
                                    val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (556 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                                    if ((offset) == ((((5728 as i32)) as u32))) {
                                        offset = (((5732 as i32)) as u32);
                                    } else {
                                        if ((offset) == ((((5744 as i32)) as u32))) {
                                            offset = (((6124 as i32)) as u32);
                                        }
                                    }
                                }
                            }
                        }
                        break '__lbl_wr_dump;
                    } // label: dump_rdi_3
                    if (((*(camif_lite_res)).res_id) != ((((6 as i32)) as u32))) {
                        break '__lbl_dump_pdlib;
                    }
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (571 as i32), ((b"IFE:%d RDI3 CAMIF\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
                    if (*(soc_private)).is_ife_lite {
                        {
                            offset = (((6144 as i32)) as u32);
                            let mut __kf_first_9: bool = true;
                            '__kf_loop_9: loop {
                                if __kf_first_9 { __kf_first_9 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                                if !(((offset) <= ((((6652 as i32)) as u32)))) { break '__kf_loop_9; }
                                if ((offset) == ((((6152 as i32)) as u32))) {
                                    offset = (((6240 as i32)) as u32);
                                }
                                val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (579 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                                if ((offset) == ((((6240 as i32)) as u32))) {
                                    offset = (((6244 as i32)) as u32);
                                } else {
                                    if ((offset) == ((((6256 as i32)) as u32))) {
                                        offset = (((6636 as i32)) as u32);
                                    }
                                }
                            }
                        }
                    }
                    break '__lbl_wr_dump;
                } // label: dump_pdlib
                if (((*(camif_lite_res)).res_id) != ((((8 as i32)) as u32))) {
                    break '__lbl_dump_lcr;
                }
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (594 as i32), ((b"IFE:%d PDLIB CAMIF\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
                {
                    offset = (((41984 as i32)) as u32);
                    let mut __kf_first_10: bool = true;
                    '__kf_loop_10: loop {
                        if __kf_first_10 { __kf_first_10 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                        if !(((offset) <= ((((42492 as i32)) as u32)))) { break '__kf_loop_10; }
                        if ((offset) == ((((41992 as i32)) as u32))) {
                            offset = (((42080 as i32)) as u32);
                        }
                        val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (600 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                        if ((offset) == ((((42080 as i32)) as u32))) {
                            offset = (((42084 as i32)) as u32);
                        } else {
                            if ((offset) == ((((42096 as i32)) as u32))) {
                                offset = (((42476 as i32)) as u32);
                            }
                        }
                    }
                }
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (608 as i32), ((b"IFE:%d CLC PDLIB\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
                {
                    offset = (((42496 as i32)) as u32);
                    let mut __kf_first_11: bool = true;
                    '__kf_loop_11: loop {
                        if __kf_first_11 { __kf_first_11 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                        if !(((offset) <= ((((42776 as i32)) as u32)))) { break '__kf_loop_11; }
                        val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (611 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                    }
                }
                break '__lbl_wr_dump;
            } // label: dump_lcr
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (617 as i32), ((b"IFE:%d LCR CAMIF\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
            {
                offset = (((40960 as i32)) as u32);
                let mut __kf_first_12: bool = true;
                '__kf_loop_12: loop {
                    if __kf_first_12 { __kf_first_12 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                    if !(((offset) <= ((((41468 as i32)) as u32)))) { break '__kf_loop_12; }
                    if ((offset) == ((((40968 as i32)) as u32))) {
                        offset = (((41056 as i32)) as u32);
                    }
                    val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (623 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                    if ((offset) == ((((41056 as i32)) as u32))) {
                        offset = (((41060 as i32)) as u32);
                    } else {
                        if ((offset) == ((((41072 as i32)) as u32))) {
                            offset = (((41452 as i32)) as u32);
                        }
                    }
                }
            }
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (630 as i32), ((b"IFE:%d CLC LCR\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
            {
                offset = (((41472 as i32)) as u32);
                let mut __kf_first_13: bool = true;
                '__kf_loop_13: loop {
                    if __kf_first_13 { __kf_first_13 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                    if !(((offset) <= ((((41980 as i32)) as u32)))) { break '__kf_loop_13; }
                    if ((offset) == ((((41480 as i32)) as u32))) {
                        offset = (((41568 as i32)) as u32);
                    } else {
                        if ((offset) == ((((41608 as i32)) as u32))) {
                            offset = (((41976 as i32)) as u32);
                        }
                    }
                    val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (638 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                    if ((offset) == ((((41568 as i32)) as u32))) {
                        offset = (((41572 as i32)) as u32);
                    } else {
                        if ((offset) == ((((41600 as i32)) as u32))) {
                            offset = (((41452 as i32)) as u32);
                        }
                    }
                }
            }
        } // label: wr_dump
        if (!((*(soc_private)).is_ife_lite)) {
            break '__lbl_end_dump;
        }
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (650 as i32), ((b"IFE:%d LITE BUS WR\0".as_ptr()) as *const u8), (*((*(camif_lite_priv)).hw_intf)).hw_idx);
 };
        {
            offset = (((6656 as i32)) as u32);
            let mut __kf_first_14: bool = true;
            '__kf_loop_14: loop {
                if __kf_first_14 { __kf_first_14 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                if !(((offset) <= ((((6880 as i32)) as u32)))) { break '__kf_loop_14; }
                val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (653 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
}
 };
            }
        }
        {
            wm_idx = (0 as u32);
            let mut __kf_first_15: bool = true;
            '__kf_loop_15: loop {
                if __kf_first_15 { __kf_first_15 = false; } else { { let __old = wm_idx; let __nv = (__old).wrapping_add(1); wm_idx = __nv; __old }; }
                if !(((wm_idx) <= ((((3 as i32)) as u32)))) { break '__kf_loop_15; }
                {
                    offset = (((((7168 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(wm_idx))));
                    let mut __kf_first_16: bool = true;
                    '__kf_loop_16: loop {
                        if __kf_first_16 { __kf_first_16 = false; } else { { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv }; }
                        if !(((offset) < ((((((((7168 as i32)) as u32)).wrapping_add((((((256 as i32)) as u32)).wrapping_mul(wm_idx))))).wrapping_add((((132 as i32)) as u32)))))) { break '__kf_loop_16; }
                        val = cam_soc_util_r((*(camif_lite_priv)).soc_info, (0 as u32), offset);
                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_reg_dump\0".as_ptr()) as *const u8), (662 as i32), ((b"offset 0x%X value 0x%X\0".as_ptr()) as *const u8), offset, val);
 };
                    }
                }
            }
        }
    } // label: end_dump
    return (0 as i32);
    0 as i32
}

// source line 670
unsafe extern "C" fn cam_vfe_camif_lite_resource_stop(mut camif_lite_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut rc: i32 = (0 as i32);
    if (!(!(camif_lite_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_resource_stop\0".as_ptr()) as *const u8), (677 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_resource_stop\0".as_ptr()) as *const u8), (684 as i32), ((b"VFE:%d CAMIF LITE:%d %s Stop\0".as_ptr()) as *const u8), (*((*(camif_lite_res)).hw_intf)).hw_idx, (*(camif_lite_res)).res_id, (((&raw mut (*(camif_lite_res)).res_name)) as *mut u8));
 };
}
 };
    if (((((*(camif_lite_res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(camif_lite_res)).res_state) == ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    rsrc_data = (((*(camif_lite_res)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    cam_io_w_mb((0 as u32), ((((*(rsrc_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).camif_lite_reg)).lite_module_config) as isize) as *mut core::ffi::c_void));
    if (((*(camif_lite_res)).res_state) == ((((4 as i32)) as u32))) {
        (*(camif_lite_res)).res_state = (((2 as i32)) as u32);
    }
    if (((*(rsrc_data)).irq_handle) > ((0 as i32))) {
        cam_irq_controller_unsubscribe_irq((*(rsrc_data)).vfe_irq_controller, (((*(rsrc_data)).irq_handle) as u32));
        (*(rsrc_data)).irq_handle = (0 as i32);
    }
    if (((*(rsrc_data)).sof_irq_handle) > ((0 as i32))) {
        cam_irq_controller_unsubscribe_irq((*(rsrc_data)).vfe_irq_controller, (((*(rsrc_data)).sof_irq_handle) as u32));
        (*(rsrc_data)).sof_irq_handle = (0 as i32);
    }
    if (((*(rsrc_data)).irq_err_handle) > ((0 as i32))) {
        cam_irq_controller_unsubscribe_irq((*(rsrc_data)).vfe_irq_controller, (((*(rsrc_data)).irq_err_handle) as u32));
        (*(rsrc_data)).irq_err_handle = (0 as i32);
    }
    return rc;
}

// source line 724
unsafe extern "C" fn cam_vfe_camif_lite_ver3_core_config(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut vfe_core_cfg: *mut cam_vfe_core_config_args = ((cmd_args) as *mut cam_vfe_core_config_args);
    camif_lite_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    ((*(camif_lite_priv)).cam_common_cfg).vid_ds16_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).vid_ds16_r2pd)) as *const u32);
    ((*(camif_lite_priv)).cam_common_cfg).vid_ds4_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).vid_ds4_r2pd)) as *const u32);
    ((*(camif_lite_priv)).cam_common_cfg).disp_ds16_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).disp_ds16_r2pd)) as *const u32);
    ((*(camif_lite_priv)).cam_common_cfg).disp_ds4_r2pd = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).disp_ds4_r2pd)) as *const u32);
    ((*(camif_lite_priv)).cam_common_cfg).dsp_streaming_tap_point = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).dsp_streaming_tap_point)) as *const u32);
    ((*(camif_lite_priv)).cam_common_cfg).ihist_src_sel = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).ihist_src_sel)) as *const u32);
    ((*(camif_lite_priv)).cam_common_cfg).hdr_be_src_sel = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).hdr_be_src_sel)) as *const u32);
    ((*(camif_lite_priv)).cam_common_cfg).hdr_bhist_src_sel = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).hdr_bhist_src_sel)) as *const u32);
    ((*(camif_lite_priv)).cam_common_cfg).input_mux_sel_pdaf = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).input_mux_sel_pdaf)) as *const u32);
    ((*(camif_lite_priv)).cam_common_cfg).input_mux_sel_pp = core::ptr::read_unaligned(((&raw mut ((*(vfe_core_cfg)).core_config).input_mux_sel_pp)) as *const u32);
    return (0 as i32);
}

// source line 757
unsafe extern "C" fn cam_vfe_camif_lite_process_cmd(mut rsrc_node: *mut cam_isp_resource_node, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    if (((!(!(rsrc_node).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_process_cmd\0".as_ptr()) as *const u8), (765 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        3 => '__kf_sw_1: {
            rc = cam_vfe_camif_lite_get_reg_update(rsrc_node, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            rc = cam_vfe_camif_lite_ver3_core_config(rsrc_node, cmd_args);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            camif_lite_priv = (((*(rsrc_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
            (*(camif_lite_priv)).camif_debug = (*(((cmd_args) as *mut u32)));
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_process_cmd\0".as_ptr()) as *const u8), (787 as i32), ((b"unsupported process command:%d\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 794
unsafe extern "C" fn cam_vfe_camif_lite_overflow_debug_info(mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3) {
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut val0: u32 = 0 as u32;
    let mut val1: u32 = 0 as u32;
    let mut val2: u32 = 0 as u32;
    let mut val3: u32 = 0 as u32;
    soc_private = (((*((*(camif_lite_priv)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
    val0 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_0) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_1) as isize) as *mut core::ffi::c_void));
    val2 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_2) as isize) as *mut core::ffi::c_void));
    val3 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_3) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_overflow_debug_info\0".as_ptr()) as *const u8), (812 as i32), ((b"status_0: 0x%X status_1: 0x%X status_2: 0x%X status_3: 0x%X\0".as_ptr()) as *const u8), val0, val1, val2, val3);
 };
    if (*(soc_private)).is_ife_lite {
        return;
    }
    val0 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_4) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_5) as isize) as *mut core::ffi::c_void));
    val2 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_6) as isize) as *mut core::ffi::c_void));
    val3 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_7) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_overflow_debug_info\0".as_ptr()) as *const u8), (827 as i32), ((b"status_4: 0x%X status_5: 0x%X status_6: 0x%X status_7: 0x%X\0".as_ptr()) as *const u8), val0, val1, val2, val3);
 };
    val0 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_8) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_9) as isize) as *mut core::ffi::c_void));
    val2 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_10) as isize) as *mut core::ffi::c_void));
    val3 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_11) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_overflow_debug_info\0".as_ptr()) as *const u8), (838 as i32), ((b"status_8: 0x%X status_9: 0x%X status_10: 0x%X status_11: 0x%X\0".as_ptr()) as *const u8), val0, val1, val2, val3);
 };
    val0 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_12) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r(((((*(camif_lite_priv)).mem_base) as *mut u8).wrapping_offset(((*((*(camif_lite_priv)).common_reg)).top_debug_13) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_overflow_debug_info\0".as_ptr()) as *const u8), (844 as i32), ((b"status_12: 0x%X status_13: 0x%X\0".as_ptr()) as *const u8), val0, val1);
 };
}

// source line 847
unsafe extern "C" fn cam_vfe_camif_lite_print_status(mut status: *mut u32, mut err_type: i32, mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3) {
    let mut violation_mask: u32 = 0 as u32;
    let mut violation_status: u32 = 0 as u32;
    let mut bus_overflow_status: u32 = 0 as u32;
    let mut status_0: u32 = 0 as u32;
    let mut status_2: u32 = 0 as u32;
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    '__lbl_print_state: {
        '__lbl_ife_lite: {
            violation_mask = (((16128 as i32)) as u32);
            violation_status = (0 as u32);
            bus_overflow_status = (0 as u32);
            status_0 = (0 as u32);
            status_2 = (0 as u32);
            soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
            if (!(!(status).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (855 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
                return;
            }
            bus_overflow_status = (*(status).wrapping_offset(((4 as i32)) as isize));
            violation_status = (*(status).wrapping_offset(((3 as i32)) as isize));
            status_0 = (*(status).wrapping_offset(((0 as i32)) as isize));
            status_2 = (*(status).wrapping_offset(((2 as i32)) as isize));
            soc_private = (((*((*(camif_lite_priv)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
            if (*(soc_private)).is_ife_lite {
                break '__lbl_ife_lite;
            }
            if ((err_type) == ((1 as i32))) {
                if (((status_0) & ((((2097152 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (870 as i32), ((b"RDI2 FRAME DROP\0".as_ptr()) as *const u8));
 };
                }
                if (((status_0) & ((((4194304 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (873 as i32), ((b"RDI1 FRAME DROP\0".as_ptr()) as *const u8));
 };
                }
                if (((status_0) & ((((8388608 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (876 as i32), ((b"RDI0 FRAME DROP\0".as_ptr()) as *const u8));
 };
                }
                if (((status_0) & ((((16777216 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (879 as i32), ((b"PD PIPE FRAME DROP\0".as_ptr()) as *const u8));
 };
                }
                if (((status_0) & ((((134217728 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (882 as i32), ((b"RDI2 OVERFLOW\0".as_ptr()) as *const u8));
 };
                }
                if (((status_0) & ((((268435456 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (885 as i32), ((b"RDI1 OVERFLOW\0".as_ptr()) as *const u8));
 };
                }
                if (((status_0) & ((((536870912 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (888 as i32), ((b"RDI0 OVERFLOW\0".as_ptr()) as *const u8));
 };
                }
                if (((status_0) & ((((1073741824 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (891 as i32), ((b"PD PIPE OVERFLOW\0".as_ptr()) as *const u8));
 };
                    cam_cpas_log_votes(((0 as i32)) != 0);
                }
            }
            if ((((err_type) == ((1 as i32)))) && ((bus_overflow_status) != 0)) {
                if (((bus_overflow_status) & ((((2048 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (898 as i32), ((b"CAMIF PD BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
                }
                if (((bus_overflow_status) & ((((4194304 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (901 as i32), ((b"LCR BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
                }
                if (((bus_overflow_status) & ((((8388608 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (904 as i32), ((b"RDI0 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
                }
                if (((bus_overflow_status) & ((((16777216 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (907 as i32), ((b"RDI1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
                }
                if (((bus_overflow_status) & ((((33554432 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (910 as i32), ((b"RDI2 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
                }
            }
            if ((((err_type) == ((1 as i32)))) && ((!((bus_overflow_status) != 0)))) {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (914 as i32), ((b"PDLIB / LCR Module hang\0".as_ptr()) as *const u8));
 };
                cam_vfe_camif_lite_overflow_debug_info(camif_lite_priv);
            }
            if ((err_type) == ((3 as i32))) {
                if (((status_2) & ((((8192 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (921 as i32), ((b"PD CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
                }
                if (((status_2) & ((((16384 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (924 as i32), ((b"PD VIOLATION\0".as_ptr()) as *const u8));
 };
                }
                if (((status_2) & ((((32768 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (927 as i32), ((b"LCR CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
                }
                if (((status_2) & ((((65536 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (930 as i32), ((b"LCR VIOLATION\0".as_ptr()) as *const u8));
 };
                }
                if (((status_2) & ((((131072 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (933 as i32), ((b"RDI0 CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
                }
                if (((status_2) & ((((262144 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (936 as i32), ((b"RDI1 CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
                }
                if (((status_2) & ((((524288 as i32)) as u32)))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (939 as i32), ((b"RDI2 CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
                }
            }
            if ((((err_type) == ((3 as i32)))) && ((violation_status) != 0)) {
                if (((violation_mask) & (violation_status))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (945 as i32), ((b"LCR VIOLATION Module ID:%d\0".as_ptr()) as *const u8), ((violation_mask) & (violation_status)));
 };
                }
                violation_mask = (((983040 as i32)) as u32);
                if (((violation_mask) & (violation_status))) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (950 as i32), ((b"PD VIOLATION Module ID:%d\0".as_ptr()) as *const u8), ((violation_mask) & (violation_status)));
 };
                }
            }
            break '__lbl_print_state;
        } // label: ife_lite
        if ((err_type) == ((1 as i32))) {
            if (((status_0) & ((((256 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (959 as i32), ((b"RDI3 FRAME DROP\0".as_ptr()) as *const u8));
 };
            }
            if (((status_0) & ((((128 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (962 as i32), ((b"RDI2 FRAME DROP\0".as_ptr()) as *const u8));
 };
            }
            if (((status_0) & ((((64 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (965 as i32), ((b"RDI1 FRAME DROP\0".as_ptr()) as *const u8));
 };
            }
            if (((status_0) & ((((32 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (968 as i32), ((b"RDI0 FRAME DROP\0".as_ptr()) as *const u8));
 };
            }
            if (((status_0) & ((((8 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (971 as i32), ((b"RDI3 OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((status_0) & ((((4 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (974 as i32), ((b"RDI2 OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((status_0) & ((((2 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (977 as i32), ((b"RDI1 OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((status_0) & ((((1 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (980 as i32), ((b"RDI0 OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
        }
        if ((((err_type) == ((1 as i32)))) && ((bus_overflow_status) != 0)) {
            if (((bus_overflow_status) & ((((1 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (985 as i32), ((b"RDI0 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((2 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (988 as i32), ((b"RDI1 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((4 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (991 as i32), ((b"RDI2 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
            if (((bus_overflow_status) & ((((8 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (994 as i32), ((b"RDI3 BUS OVERFLOW\0".as_ptr()) as *const u8));
 };
            }
        }
        if ((((err_type) == ((1 as i32)))) && ((!((bus_overflow_status) != 0)))) {
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (998 as i32), ((b"RDI hang\0".as_ptr()) as *const u8));
 };
            cam_vfe_camif_lite_overflow_debug_info(camif_lite_priv);
        }
        if ((err_type) == ((3 as i32))) {
            if (((status_2) & ((((256 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (1005 as i32), ((b"RDI0 CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((512 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (1008 as i32), ((b"RDI1 CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((1024 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (1011 as i32), ((b"RDI2 CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
            }
            if (((status_2) & ((((2048 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (1014 as i32), ((b"RDI3 CAMIF VIOLATION\0".as_ptr()) as *const u8));
 };
            }
        }
    } // label: print_state
    cam_cpas_dump_camnoc_buff_fill_info((*(soc_private)).cpas_handle);
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_print_status\0".as_ptr()) as *const u8), (1020 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
    if ((((err_type) == ((1 as i32)))) && ((bus_overflow_status) != 0)) {
        cam_cpas_log_votes(((0 as i32)) != 0);
    }
}

// source line 1028
unsafe extern "C" fn cam_vfe_camif_lite_handle_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut camif_lite_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut evt_payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    camif_lite_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    camif_lite_priv = (((*(camif_lite_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8), (1047 as i32), ((b"VFE:%d CAMIF LITE:%d %s IRQ status_0: 0x%X status_1: 0x%X status_2: 0x%X\0".as_ptr()) as *const u8), (*((*(camif_lite_node)).hw_intf)).hw_idx, (*(camif_lite_node)).res_id, (((&raw mut (*(camif_lite_node)).res_name)) as *mut u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize)));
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
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8), (1057 as i32), ((b"VFE:%d CAMIF LITE:%d IRQ status_0: 0x%X status_1: 0x%X status_2: 0x%X\0".as_ptr()) as *const u8), (*((*(camif_lite_node)).hw_intf)).hw_idx, (*(camif_lite_node)).res_id, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize)));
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
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_top_half\0".as_ptr()) as *const u8), (1068 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 1072
unsafe extern "C" fn cam_vfe_camif_lite_handle_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (4 as i32);
    let mut camif_lite_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut payload: *mut cam_vfe_top_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_irq_evt_payload);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut irq_status: [u32; 5] = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: i32 = (0 as i32);
    let mut status_0: u32 = (0 as u32);
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1089 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    camif_lite_node = ((handler_priv) as *mut cam_isp_resource_node);
    camif_lite_priv = (((*(camif_lite_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    payload = ((evt_payload_priv) as *mut cam_vfe_top_irq_evt_payload);
    soc_private = (((*((*(camif_lite_priv)).soc_info)).soc_private) as *mut cam_vfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1099 as i32), ((b"Invalid soc_private\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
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
    (evt_info).hw_type = (((2 as i32)) as u32);
    (evt_info).hw_idx = (*((*(camif_lite_node)).hw_intf)).hw_idx;
    (evt_info).res_id = (*(camif_lite_node)).res_id;
    (evt_info).res_type = (*(camif_lite_node)).res_type;
    (evt_info).hw_type = (((2 as i32)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1117 as i32), ((b"VFE:%d CAMIF LITE:%d %s IRQ status_0: 0x%X status_1: 0x%X status_2: 0x%X\0".as_ptr()) as *const u8), (evt_info).hw_idx, (evt_info).res_id, (((&raw mut (*(camif_lite_node)).res_name)) as *mut u8), (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
}
 };
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_lite_priv)).reg_data)).sof_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1123 as i32), ((b"VFE:%d CAMIF LITE:%d %s Received SOF\0".as_ptr()) as *const u8), (evt_info).hw_idx, (evt_info).res_id, (((&raw mut (*(camif_lite_node)).res_name)) as *mut u8));
 };
}
 };
        ret = (0 as i32);
        ((*(camif_lite_priv)).sof_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
        ((*(camif_lite_priv)).sof_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
        if ((*(camif_lite_priv)).event_cb).is_some() {
            (((*(camif_lite_priv)).event_cb).unwrap_unchecked())((*(camif_lite_priv)).r#priv, (((1 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_lite_priv)).reg_data)).epoch0_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1139 as i32), ((b"VFE:%d CAMIF LITE:%d %s Received EPOCH\0".as_ptr()) as *const u8), (evt_info).hw_idx, (evt_info).res_id, (((&raw mut (*(camif_lite_node)).res_name)) as *mut u8));
 };
}
 };
        ret = (0 as i32);
        ((*(camif_lite_priv)).epoch_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
        ((*(camif_lite_priv)).epoch_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
        if ((*(camif_lite_priv)).event_cb).is_some() {
            (((*(camif_lite_priv)).event_cb).unwrap_unchecked())((*(camif_lite_priv)).r#priv, (((3 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
    }
    if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*((*(camif_lite_priv)).reg_data)).eof_irq_mask))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1155 as i32), ((b"VFE:%d CAMIF LITE:%d %s Received EOF\0".as_ptr()) as *const u8), (evt_info).hw_idx, (evt_info).res_id, (((&raw mut (*(camif_lite_node)).res_name)) as *mut u8));
 };
}
 };
        ret = (0 as i32);
        ((*(camif_lite_priv)).eof_ts).tv_sec = (((*(payload)).ts).mono_time).tv_sec;
        ((*(camif_lite_priv)).eof_ts).tv_nsec = (((*(payload)).ts).mono_time).tv_nsec;
        if ((*(camif_lite_priv)).event_cb).is_some() {
            (((*(camif_lite_priv)).event_cb).unwrap_unchecked())((*(camif_lite_priv)).r#priv, (((4 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
    }
    status_0 = (((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((*((*(camif_lite_priv)).reg_data)).error_irq_mask0));
    if (status_0) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1171 as i32), ((b"VFE:%d Overflow\0".as_ptr()) as *const u8), (*((*(camif_lite_node)).hw_intf)).hw_idx);
 };
        (err_evt_info).err_type = (((1 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1178 as i32), ((b"current monotonic timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), (ts).tv_sec, (ts).tv_nsec);
 };
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1182 as i32), ((b"ERROR timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), ((*(camif_lite_priv)).error_ts).tv_sec, ((*(camif_lite_priv)).error_ts).tv_nsec);
 };
        if (*(camif_lite_node)).is_rdi_primary_res {
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1192 as i32), ((b"SOF timestamp:[%lld.%09lld] EPOCH timestamp:[%lld.%09lld] EOF timestamp:[%lld.%09lld]\0".as_ptr()) as *const u8), ((*(camif_lite_priv)).sof_ts).tv_sec, ((*(camif_lite_priv)).sof_ts).tv_nsec, ((*(camif_lite_priv)).epoch_ts).tv_sec, ((*(camif_lite_priv)).epoch_ts).tv_nsec, ((*(camif_lite_priv)).eof_ts).tv_sec, ((*(camif_lite_priv)).eof_ts).tv_nsec);
 };
        }
        if (((status_0) & ((((134217728 as i32)) as u32)))) != 0 {
            (evt_info).res_id = (((12296 as i32)) as u32);
        }
        if (((status_0) & ((((268435456 as i32)) as u32)))) != 0 {
            (evt_info).res_id = (((12295 as i32)) as u32);
        }
        if (((status_0) & ((((536870912 as i32)) as u32)))) != 0 {
            (evt_info).res_id = (((12294 as i32)) as u32);
        }
        if ((*(camif_lite_priv)).event_cb).is_some() {
            (((*(camif_lite_priv)).event_cb).unwrap_unchecked())((*(camif_lite_priv)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        ret = (1 as i32);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1210 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
        cam_vfe_camif_lite_print_status((((&raw mut (irq_status))) as *mut u32), ret, camif_lite_priv);
        if ((((((*(camif_lite_priv)).camif_debug) as u64)) & ((2 as u64)))) != 0 {
            cam_vfe_camif_lite_reg_dump(camif_lite_node);
        }
    }
    if ((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1221 as i32), ((b"VFE:%d Violation\0".as_ptr()) as *const u8), (*((*(camif_lite_node)).hw_intf)).hw_idx);
 };
        (err_evt_info).err_type = (((3 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
        if ((*(camif_lite_priv)).event_cb).is_some() {
            (((*(camif_lite_priv)).event_cb).unwrap_unchecked())((*(camif_lite_priv)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        ret = (3 as i32);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1233 as i32), ((b"ife_clk_src:%lld\0".as_ptr()) as *const u8), (*(soc_private)).ife_clk_src);
 };
        cam_vfe_camif_lite_print_status((((&raw mut (irq_status))) as *mut u32), ret, camif_lite_priv);
        if ((((((*(camif_lite_priv)).camif_debug) as u64)) & ((2 as u64)))) != 0 {
            cam_vfe_camif_lite_reg_dump(camif_lite_node);
        }
    }
    cam_vfe_camif_lite_put_evt_payload(camif_lite_priv, (((&raw mut (payload))) as *mut *mut cam_vfe_top_irq_evt_payload));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_handle_irq_bottom_half\0".as_ptr()) as *const u8), (1244 as i32), ((b"returning status = %d\0".as_ptr()) as *const u8), ret);
 };
}
 };
    return ret;
}

// source line 1248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_lite_ver3_init(mut hw_intf: *mut cam_hw_intf, mut soc_info: *mut cam_hw_soc_info, mut camif_lite_hw_info: *mut core::ffi::c_void, mut camif_lite_node: *mut cam_isp_resource_node, mut vfe_irq_controller: *mut core::ffi::c_void) -> i32 {
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut camif_lite_info: *mut cam_vfe_camif_lite_ver3_hw_info = ((camif_lite_hw_info) as *mut cam_vfe_camif_lite_ver3_hw_info);
    let mut i: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_ver3_init\0".as_ptr()) as *const u8), (1262 as i32), ((b"VFE:%d CAMIF LITE:%d %s Init\0".as_ptr()) as *const u8), (*(camif_lite_node)).res_id, (*(camif_lite_node)).res_id, (((&raw mut (*(camif_lite_node)).res_name)) as *mut u8));
 };
}
 };
    camif_lite_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((22752u64), (3264 as u32), ((b"cam_vfe_camif_lite_ver3_init\0".as_ptr()) as *const u8), (1265 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((22752u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((22752u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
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

// source line 1301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_camif_lite_ver3_deinit(mut camif_lite_node: *mut cam_isp_resource_node) -> i32 {
    let mut camif_lite_priv: *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3 = (((*(camif_lite_node)).res_priv) as *mut cam_vfe_mux_camif_lite_data__tu_cam_vfe_camif_lite_ver3);
    let mut i: i32 = (0 as i32);
    if (!(!(camif_lite_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_camif_lite_ver3_deinit\0".as_ptr()) as *const u8), (1309 as i32), ((b"Error! camif_priv is NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_camif_lite_ver3_deinit\0".as_ptr()) as *const u8), (1315 as i32), ((b"VFE:%d CAMIF LITE:%d %s Deinit\0".as_ptr()) as *const u8), (*((*(camif_lite_node)).hw_intf)).hw_idx, (*(camif_lite_node)).res_id, (((&raw mut (*(camif_lite_node)).res_name)) as *mut u8));
 };
}
 };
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

