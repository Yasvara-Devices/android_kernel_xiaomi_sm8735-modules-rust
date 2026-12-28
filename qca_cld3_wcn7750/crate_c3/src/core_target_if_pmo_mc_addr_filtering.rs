// ===========================================================================
// LAYER 1: Module Core Logic — target_if_pmo_mc_addr_filtering
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/src/target_if_pmo_mc_addr_filtering.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_set_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut multicast_addr: qdf_mac_addr) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_add_clear_mcbc_filter_cmd(wmi_handle, vdev_id, multicast_addr, ((0 as i32)) != 0);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send add/clear mcbc filter cmd\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_mc_filter_req\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_clear_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut multicast_addr: qdf_mac_addr) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_add_clear_mcbc_filter_cmd(wmi_handle, vdev_id, multicast_addr, ((1 as i32)) != 0);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send add/clear mcbc filter cmd\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_mc_filter_req\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_get_multiple_mc_filter_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_get_multiple_mc_filter_support\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((122 as i32)) as u32));
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_set_multiple_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut mc_list: *mut pmo_mc_addr_list) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut filter_params: *mut pmo_mcast_filter_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_mcast_filter_params);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    filter_params = ((__qdf_mem_malloc((1448u64), ((b"target_if_pmo_set_multiple_mc_filter_req\0".as_ptr()) as *const u8), (((137 as i32)) as u32))) as *mut pmo_mcast_filter_params);
    if (!(!(filter_params).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory alloc failed for filter_params\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    (*(filter_params)).multicast_addr_cnt = (((*(mc_list)).mc_cnt) as u32);
    qdf_mem_copy((((((&raw mut (*(filter_params)).multicast_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(mc_list)).mc_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((((((*(mc_list)).mc_cnt) as i32)).wrapping_mul((6 as i32)))) as u32));
    (*(filter_params)).action = (((1 as i32)) as u8);
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        __qdf_mem_free(((filter_params) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_multiple_add_clear_mcbc_filter_cmd(wmi_handle, vdev_id, filter_params);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send add/clear mcbc filter cmd\0".as_ptr()) as *const u8), ((b"target_if_pmo_set_multiple_mc_filter_req\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((filter_params) as *mut core::ffi::c_void));
    return status;
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_clear_multiple_mc_filter_req(mut vdev: *mut wlan_objmgr_vdev, mut mc_list: *mut pmo_mc_addr_list) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut filter_params: *mut pmo_mcast_filter_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_mcast_filter_params);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    filter_params = ((__qdf_mem_malloc((1448u64), ((b"target_if_pmo_clear_multiple_mc_filter_req\0".as_ptr()) as *const u8), (((190 as i32)) as u32))) as *mut pmo_mcast_filter_params);
    if (!(!(filter_params).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory alloc failed for filter_params\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    (*(filter_params)).multicast_addr_cnt = (((*(mc_list)).mc_cnt) as u32);
    qdf_mem_copy((((((&raw mut (*(filter_params)).multicast_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(mc_list)).mc_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((((((*(mc_list)).mc_cnt) as i32)).wrapping_mul((6 as i32)))) as u32));
    (*(filter_params)).action = (0 as u8);
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_multiple_mc_filter_req\0".as_ptr()) as *const u8));
        __qdf_mem_free(((filter_params) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_multiple_add_clear_mcbc_filter_cmd(wmi_handle, vdev_id, filter_params);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send add/clear mcbc filter cmd\0".as_ptr()) as *const u8), ((b"target_if_pmo_clear_multiple_mc_filter_req\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((filter_params) as *mut core::ffi::c_void));
    return status;
}

