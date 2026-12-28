// ===========================================================================
// LAYER 1: Module Core Logic — target_if_pmo_wow
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/src/target_if_pmo_wow.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_enable_wow_wakeup_event(mut vdev: *mut wlan_objmgr_vdev, mut bitmap: *mut u32) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_enable_wow_wakeup_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_enable_wow_wakeup_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_enable_wow_wakeup_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_add_wow_wakeup_event_cmd(wmi_handle, ((vdev_id) as u32), bitmap, ((1 as i32)) != 0);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to config wow wakeup event\0".as_ptr()) as *const u8), ((b"target_if_pmo_enable_wow_wakeup_event\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_disable_wow_wakeup_event(mut vdev: *mut wlan_objmgr_vdev, mut bitmap: *mut u32) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_disable_wow_wakeup_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_disable_wow_wakeup_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_disable_wow_wakeup_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_add_wow_wakeup_event_cmd(wmi_handle, ((vdev_id) as u32), bitmap, ((0 as i32)) != 0);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to config wow wakeup event\0".as_ptr()) as *const u8), ((b"target_if_pmo_disable_wow_wakeup_event\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_wow_patterns_to_fw(mut vdev: *mut wlan_objmgr_vdev, mut ptrn_id: u8, mut ptrn: *const u8, mut ptrn_len: u8, mut ptrn_offset: u8, mut mask: *const u8, mut mask_len: u8, mut user: bool) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_wow_patterns_to_fw\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_wow_patterns_to_fw\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_wow_patterns_to_fw\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_wow_patterns_to_fw_cmd(wmi_handle, vdev_id, ptrn_id, ptrn, ptrn_len, ptrn_offset, mask, mask_len, user, (0 as u8));
    return status;
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_del_wow_patterns_to_fw(mut vdev: *mut wlan_objmgr_vdev, mut ptrn_id: u8) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_del_wow_patterns_to_fw\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_del_wow_patterns_to_fw\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_del_wow_patterns_to_fw\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_wow_delete_pattern_cmd(wmi_handle, ptrn_id, vdev_id);
    return status;
}

