// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_dbr_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_dbr_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_dbr_ring_cfg(mut wmi_handle: *mut wmi_unified, mut cfg: *mut direct_buf_rx_cfg_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_dbr_cfg_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_dbr_cfg_cmd).unwrap_unchecked())(wmi_handle, cfg);
    }
    return (((16 as i32)) as u32);
}

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbr_buf_release_fixed(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut param: *mut direct_buf_rx_rsp) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbr_buf_release_fixed).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbr_buf_release_fixed).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbr_buf_release_entry(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_entry) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbr_buf_release_entry).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbr_buf_release_entry).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbr_buf_metadata(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_metadata) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbr_buf_metadata).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbr_buf_metadata).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbr_buf_cv_metadata(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_cv_metadata) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbr_buf_cv_metadata).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbr_buf_cv_metadata).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbr_buf_cqi_metadata(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_cqi_metadata) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbr_buf_cqi_metadata).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbr_buf_cqi_metadata).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dbr_buf_wifi_radar_metadata(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut idx: u8, mut param: *mut direct_buf_rx_wifi_radar_metadata) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_dbr_buf_wifi_radar_metadata).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dbr_buf_wifi_radar_metadata).unwrap_unchecked())(wmi_handle, evt_buf, idx, param);
    }
    return (((16 as i32)) as u32);
}

