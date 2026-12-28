// ===========================================================================
// LAYER 1: Module Core Logic — target_if_pmo_pkt_filter
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/src/target_if_pmo_pkt_filter.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_pkt_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut rcv_filter_param: *mut pmo_rcv_pkt_fltr_cfg) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_pkt_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_pkt_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_pkt_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_config_packet_filter_cmd(wmi_handle, vdev_id, rcv_filter_param, (*(rcv_filter_param)).filter_id, ((1 as i32)) != 0);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send pkt_filter cmd\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_pkt_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_enable_disable_packet_filter_cmd(wmi_handle, vdev_id, ((1 as i32)) != 0);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send packet filter wmi cmd to fw\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_pkt_filter_req\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_clear_pkt_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut rcv_clear_param: *mut pmo_rcv_pkt_fltr_clear_param) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_pkt_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_pkt_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_pkt_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_config_packet_filter_cmd(wmi_handle, vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_rcv_pkt_fltr_cfg), (*(rcv_clear_param)).filter_id, ((0 as i32)) != 0);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to clear filter cmd\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_pkt_filter_req\0".as_ptr()) as *const u8));
    }
    return status;
}

