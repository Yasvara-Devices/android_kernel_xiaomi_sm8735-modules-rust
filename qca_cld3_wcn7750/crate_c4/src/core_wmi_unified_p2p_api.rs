// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_p2p_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_p2p_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_p2pgo_oppps_req(mut wmi_handle: *mut wmi_unified, mut oppps: *mut p2p_ps_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_p2pgo_oppps_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_p2pgo_oppps_req_cmd).unwrap_unchecked())(wmi_handle, oppps);
    }
    return (((16 as i32)) as u32);
}

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_p2pgo_noa_req_cmd(mut wmi_handle: *mut wmi_unified, mut noa: *mut p2p_ps_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_p2pgo_noa_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_p2pgo_noa_req_cmd).unwrap_unchecked())(wmi_handle, noa);
    }
    return (((16 as i32)) as u32);
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_p2p_noa_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut p2p_noa_info) -> u32 {
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"wmi_extract_p2p_noa_ev_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*((*(wmi_handle)).ops)).extract_p2p_noa_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_p2p_noa_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mac_addr_rx_filter_evt_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut p2p_set_mac_filter_evt) -> u32 {
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"wmi_extract_mac_addr_rx_filter_evt_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*((*(wmi_handle)).ops)).extract_mac_addr_rx_filter_evt_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mac_addr_rx_filter_evt_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_p2p_lo_start_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut p2p_lo_start) -> u32 {
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"wmi_unified_p2p_lo_start_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*((*(wmi_handle)).ops)).send_p2p_lo_start_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_p2p_lo_start_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_p2p_lo_stop_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"wmi_unified_p2p_lo_stop_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*((*(wmi_handle)).ops)).send_p2p_lo_stop_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_p2p_lo_stop_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_p2p_lo_stop_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut p2p_lo_event) -> u32 {
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"wmi_extract_p2p_lo_stop_ev_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*((*(wmi_handle)).ops)).extract_p2p_lo_stop_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_p2p_lo_stop_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_p2p_send_ap_assist_dfs_group_params(mut wmi_handle: *mut wmi_unified, mut params: *mut p2p_ap_assist_dfs_group_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_p2p_ap_assist_dfs_group_params).is_some() {
        return (((*((*(wmi_handle)).ops)).send_p2p_ap_assist_dfs_group_params).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_p2p_ap_assist_dfs_group_bmiss(mut wmi_handle: *mut wmi_unified, mut ev_buf: *mut core::ffi::c_void, mut data: *mut u8) -> u32 {
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"wmi_extract_p2p_ap_assist_dfs_group_bmiss\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*((*(wmi_handle)).ops)).extract_p2p_ap_assist_dfs_group_bmiss).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_p2p_ap_assist_dfs_group_bmiss).unwrap_unchecked())(wmi_handle, ev_buf, data);
    }
    return (((16 as i32)) as u32);
}

