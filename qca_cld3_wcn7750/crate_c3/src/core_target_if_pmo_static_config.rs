// ===========================================================================
// LAYER 1: Module Core Logic — target_if_pmo_static_config
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/src/target_if_pmo_static_config.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_ra_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut default_pattern: u8, mut rate_limit_interval: u16) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_ra_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_ra_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_ra_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_wow_sta_ra_filter_cmd(wmi_handle, vdev_id, default_pattern, rate_limit_interval);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send RA rate limit to fw\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_ra_filter_req\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_action_frame_patterns(mut vdev: *mut wlan_objmgr_vdev, mut ip_cmd: *mut pmo_action_wakeup_set_params) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_action_frame_patterns\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_action_frame_patterns\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_action_frame_patterns\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_action_frame_patterns_cmd(wmi_handle, ip_cmd);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to config wow action frame map, ret %d\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_action_frame_patterns\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_enhance_mc_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut enable: bool) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_enhance_mc_offload_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_enhance_mc_offload_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_enhance_mc_offload_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_enable_enhance_multicast_offload_cmd(wmi_handle, vdev_id, enable);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to config wow wakeup event\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_enhance_mc_offload_req\0".as_ptr()) as *const u8));
    }
    return status;
}

