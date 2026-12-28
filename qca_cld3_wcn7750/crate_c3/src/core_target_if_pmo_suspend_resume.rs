// ===========================================================================
// LAYER 1: Module Core Logic — target_if_pmo_suspend_resume
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/src/target_if_pmo_suspend_resume.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_vdev_update_param_req(mut vdev: *mut wlan_objmgr_vdev, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut param: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_vdev_update_param_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_vdev_update_param_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((param_id) as i128) {
        0 => '__kf_sw_1: {
            param_id = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            param_id = (((71 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            param_id = (((168 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            param_id = (((122 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev param id %d\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_vdev_update_param_req\0".as_ptr()) as *const u8), param_id);
            return (((4 as i32)) as u32);
        },
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_vdev_update_param_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (param).vdev_id = ((vdev_id) as u32);
    (param).param_id = param_id;
    (param).param_value = param_value;
    __qdf_trace_noop((((73 as i32)) as u32), ((b"set vdev param vdev_id: %d value: %d for param_id: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), param_value, param_id);
    return wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (param))) as *mut vdev_set_params));
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_igmp_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut pmo_igmp_req: *mut pmo_igmp_offload_req) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_igmp_offload_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_igmp_offload_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_igmp_offload_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_send_igmp_offload_cmd(wmi_handle, pmo_igmp_req);
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_vdev_ps_param_req(mut vdev: *mut wlan_objmgr_vdev, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut sta_ps_param: sta_ps_params = { let mut __init: sta_ps_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_vdev_ps_param_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_vdev_ps_param_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((param_id) as i128) {
        6 => '__kf_sw_1: {
            param_id = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            param_id = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            param_id = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            param_id = (((13 as i32)) as u32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            param_id = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev param id %d\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_vdev_ps_param_req\0".as_ptr()) as *const u8), param_id);
            return (((4 as i32)) as u32);
        },
    }
    (sta_ps_param).vdev_id = ((vdev_id) as u32);
    (sta_ps_param).param_id = param_id;
    (sta_ps_param).value = param_value;
    __qdf_trace_noop((((73 as i32)) as u32), ((b"set vdev param vdev_id: %d value: %d for param_id: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), param_value, param_id);
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_vdev_ps_param_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_sta_ps_cmd_send(wmi_handle, (((&raw mut (sta_ps_param))) as *mut sta_ps_params));
    if (((0 as u32)) != (status)) {
        return status;
    }
    return status;
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_update_bus_suspend(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_psoc_update_bus_suspend\0".as_ptr()) as *const u8));
        return;
    }
    wmi_set_is_wow_bus_suspended(wmi_handle, (value) != 0);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_get_host_credits(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_psoc_get_host_credits\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    return wmi_get_host_credits(wmi_handle);
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_get_pending_cmnds(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_psoc_get_pending_cmnds\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    return wmi_get_pending_cmds(wmi_handle);
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_update_target_suspend_flag(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_update_target_suspend_flag\0".as_ptr()) as *const u8));
        return;
    }
    wmi_set_target_suspend(wmi_handle, (value) != 0);
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_update_target_suspend_acked_flag(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_update_target_suspend_acked_flag\0".as_ptr()) as *const u8));
        return;
    }
    wmi_set_target_suspend_acked(wmi_handle, (value) != 0);
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_is_target_suspended(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_is_target_suspended\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_is_target_suspended(wmi_handle);
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_send_wow_enable_req(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut pmo_wow_cmd_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_psoc_send_wow_enable_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wma_check_and_set_wake_timer((((70000 as i32)) as u32));
    return wmi_unified_wow_enable_send(wmi_handle, ((param) as *mut wow_cmd_params), (0 as u8));
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_send_suspend_req(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut pmo_suspend_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_psoc_send_suspend_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_suspend_send(wmi_handle, ((param) as *mut suspend_params), (0 as u8));
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_set_runtime_pm_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_runtime_pm_in_progress\0".as_ptr()) as *const u8));
        return;
    }
    wmi_set_runtime_pm_inprogress(wmi_handle, value);
    return;
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_get_runtime_pm_in_progress(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_get_runtime_pm_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_get_runtime_pm_inprogress(wmi_handle);
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_send_host_wakeup_ind(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut ret: i32 = 0 as i32;
    qdf_dev = wlan_psoc_get_qdf_dev(psoc);
    if (!(!(qdf_dev).is_null())) {
        return (((4 as i32)) as u32);
    }
    ret = pld_exit_power_save((*(qdf_dev)).dev);
    if (ret) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to exit power save, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_pmo_psoc_send_host_wakeup_ind\0".as_ptr()) as *const u8), ret);
        return qdf_status_from_os_return(ret);
    }
    return (0 as u32);
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_send_target_resume_req(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_psoc_send_target_resume_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_resume_send(wmi_handle, (0 as u8));
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_send_idle_monitor_cmd(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_psoc_send_idle_monitor_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_send_idle_trigger_monitor(wmi_handle, val);
}

// source line 438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_send_d0wow_enable_req(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (((4 as i32)) as u32);
}

// source line 444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_psoc_send_d0wow_disable_req(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (((4 as i32)) as u32);
}

// source line 451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_set_wow_enable_ack_failed(mut psoc: *mut wlan_objmgr_psoc) {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_wow_enable_ack_failed\0".as_ptr()) as *const u8));
        return;
    }
    wmi_set_wow_enable_ack_failed(wmi_handle);
    return;
}

