// ===========================================================================
// LAYER 1: Module Core Logic — target_if_ext_twt_cmd
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/twt/src/target_if_ext_twt_cmd.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_setup_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_add_dialog_param) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_setup_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_twt_add_dialog_cmd(wmi_handle, req);
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_teardown_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_del_dialog_param) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_teardown_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_twt_del_dialog_cmd(wmi_handle, req);
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_pause_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_pause_dialog_cmd_param) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_pause_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_twt_pause_dialog_cmd(wmi_handle, req);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_resume_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_resume_dialog_cmd_param) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_resume_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_twt_resume_dialog_cmd(wmi_handle, req);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_nudge_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_nudge_dialog_cmd_param) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_nudge_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_twt_nudge_dialog_cmd(wmi_handle, req);
}

// source line 109
#[inline(always)]
unsafe extern "C" fn target_if_twt_convert_ac_value(mut ac_value: u32) -> u32 {
    match ((ac_value) as i128) {
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => {}
    }
    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid enum: %u\0".as_ptr()) as *const u8), ((b"target_if_twt_convert_ac_value\0".as_ptr()) as *const u8), ac_value);
    return (((4 as i32)) as u32);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_ac_param_send(mut psoc: *mut wlan_objmgr_psoc, mut twt_ac: u32, mut mac_id: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut params: pdev_params = { let mut __init: pdev_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_ac_param_send\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (params).param_id = (((212 as i32)) as u32);
    (params).param_value = target_if_twt_convert_ac_value(twt_ac);
    return wmi_unified_pdev_param_send(wmi_handle, (((&raw mut (params))) as *mut pdev_params), mac_id);
}

// source line 148
unsafe extern "C" fn target_if_twt_send_unavailability_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut unavailability_mode: bool) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev_param: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_send_unavailability_mode\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (vdev_param).param_id = (((198 as i32)) as u32);
    (vdev_param).vdev_id = ((vdev_id) as u32);
    if unavailability_mode {
        (vdev_param).param_value = (((1 as i32)) as u32);
    }
    return wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (vdev_param))) as *mut vdev_set_params));
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_register_ext_tx_ops(mut twt_tx_ops: *mut wlan_lmac_if_twt_tx_ops) -> u32 {
    (*(twt_tx_ops)).setup_req = Some(target_if_twt_setup_req);
    (*(twt_tx_ops)).teardown_req = Some(target_if_twt_teardown_req);
    (*(twt_tx_ops)).pause_req = Some(target_if_twt_pause_req);
    (*(twt_tx_ops)).resume_req = Some(target_if_twt_resume_req);
    (*(twt_tx_ops)).nudge_req = Some(target_if_twt_nudge_req);
    (*(twt_tx_ops)).set_ac_param = Some(target_if_twt_ac_param_send);
    (*(twt_tx_ops)).unavailability_mode = Some(target_if_twt_send_unavailability_mode);
    return (0 as u32);
}

