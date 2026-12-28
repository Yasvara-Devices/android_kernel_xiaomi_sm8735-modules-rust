// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_cfr_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_cfr_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_peer_cfr_capture_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut peer_cfr_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_cfr_capture_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_cfr_capture_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_cfr_peer_tx_event_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut peer_tx_event: *mut wmi_cfr_peer_tx_event_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_cfr_peer_tx_event_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_cfr_peer_tx_event_param).unwrap_unchecked())(wmi_handle, evt_buf, peer_tx_event);
    }
    return (((16 as i32)) as u32);
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_cfr_rcc_cmd(mut wmi_handle: *mut wmi_unified, mut cfg: *mut cfr_rcc_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_cfr_rcc_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_cfr_rcc_cmd).unwrap_unchecked())(wmi_handle, cfg);
    }
    return (((16 as i32)) as u32);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_cfr_pdev_phase_delta_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wmi_cfr_phase_delta_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_cfr_phase_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_cfr_phase_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

