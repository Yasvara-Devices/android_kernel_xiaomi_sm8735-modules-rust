// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_mc_cp_stats_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/wmi/src/wmi_unified_mc_cp_stats_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_per_chain_rssi_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut rssi_stats: *mut wmi_host_per_chain_rssi_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_per_chain_rssi_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_per_chain_rssi_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, rssi_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_adv_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut peer_adv_stats: *mut wmi_host_peer_adv_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_adv_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_adv_stats).unwrap_unchecked())(wmi_handle, evt_buf, peer_adv_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mib_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut mib_stats: *mut mib_stats_metrics) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_mib_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_mib_stats).unwrap_unchecked())(wmi_handle, evt_buf, mib_stats);
    }
    return (((16 as i32)) as u32);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_stats_request_send(mut wmi_handle: *mut wmi_unified, mut param: *mut peer_stats_request_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_request_peer_stats_info_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_request_peer_stats_info_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_stats_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut stats_param: *mut wmi_host_stats_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_stats_count).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_stats_count).unwrap_unchecked())(wmi_handle, evt_buf, stats_param);
    }
    return (((16 as i32)) as u32);
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_tx_pkt_per_mcs(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_stats_info: *mut wmi_host_peer_stats_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_tx_pkt_per_mcs).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_tx_pkt_per_mcs).unwrap_unchecked())(wmi_handle, evt_buf, index, peer_stats_info);
    }
    return (((16 as i32)) as u32);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_rx_pkt_per_mcs(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_stats_info: *mut wmi_host_peer_stats_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_rx_pkt_per_mcs).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_rx_pkt_per_mcs).unwrap_unchecked())(wmi_handle, evt_buf, index, peer_stats_info);
    }
    return (((16 as i32)) as u32);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_peer_stats_info(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_stats_info: *mut wmi_host_peer_stats_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_peer_stats_info).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_peer_stats_info).unwrap_unchecked())(wmi_handle, evt_buf, index, peer_stats_info);
    }
    return (((16 as i32)) as u32);
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_big_data_stats_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut stats_param: *mut big_data_stats_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_big_data_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_big_data_stats).unwrap_unchecked())(wmi_handle, evt_buf, stats_param);
    }
    return (((16 as i32)) as u32);
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_recv_bcn_stats(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut recv_bcn_stats: *mut wmi_host_recv_bcn_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_recv_bcn_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_recv_bcn_stats).unwrap_unchecked())(wmi_handle, evt_buf, index, recv_bcn_stats);
    }
    return (((16 as i32)) as u32);
}

