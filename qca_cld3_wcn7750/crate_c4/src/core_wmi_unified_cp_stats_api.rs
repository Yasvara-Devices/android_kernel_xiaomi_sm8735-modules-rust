// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_cp_stats_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_cp_stats_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_infra_cp_stats_request_send(mut wmi_handle: *mut wmi_unified, mut param: *mut infra_cp_stats_cmd_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_infra_cp_stats_request_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_infra_cp_stats_request_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_infra_cp_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut evt_buf_len: u32, mut params: *mut infra_cp_stats_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_infra_cp_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_infra_cp_stats).unwrap_unchecked())(wmi_handle, evt_buf, evt_buf_len, params);
    }
    return (((16 as i32)) as u32);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_stats_request_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut stats_request_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_stats_request_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_stats_request_cmd).unwrap_unchecked())(wmi_handle, macaddr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_big_data_stats_request_send(mut wmi_handle: *mut wmi_unified, mut param: *mut stats_request_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_big_data_stats_request_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_big_data_stats_request_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_stats_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut stats_param: *mut wmi_host_stats_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_all_stats_count).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_all_stats_count).unwrap_unchecked())(wmi_handle, evt_buf, stats_param);
    }
    return (((16 as i32)) as u32);
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_pdev_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut pdev_stats: *mut wmi_host_pdev_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_pdev_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_pdev_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, pdev_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut vdev_stats: *mut wmi_host_vdev_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, vdev_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_stats: *mut wmi_host_peer_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, peer_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_extd_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_extd_stats: *mut wmi_host_peer_extd_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_extd_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_extd_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, peer_extd_stats);
    }
    return (((16 as i32)) as u32);
}

