// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_ll_sap_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/wmi/src/wmi_unified_ll_sap_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 22
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_oob_connect_request_send(mut wmi_hdl: *mut wmi_unified, mut request: wmi_oob_connect_request) -> u32 {
    if ((*((*(wmi_hdl)).ops)).send_oob_connect_request).is_some() {
        return (((*((*(wmi_hdl)).ops)).send_oob_connect_request).unwrap_unchecked())(wmi_hdl, request);
    }
    return (((16 as i32)) as u32);
}

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_oob_connect_response_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut response: *mut wmi_oob_connect_response_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_oob_connect_response_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_oob_connect_response_event).unwrap_unchecked())(wmi_handle, event, len, response);
    }
    return (((16 as i32)) as u32);
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_audio_transport_switch_resp_send(mut wmi_hdl: *mut wmi_unified, mut req_type: u32, mut status: u32) -> u32 {
    if ((*((*(wmi_hdl)).ops)).send_audio_transport_switch_resp).is_some() {
        return (((*((*(wmi_hdl)).ops)).send_audio_transport_switch_resp).unwrap_unchecked())(wmi_hdl, req_type, status);
    }
    return (((16 as i32)) as u32);
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_audio_transport_switch_req_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut req_type: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_audio_transport_switch_req_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_audio_transport_switch_req_event).unwrap_unchecked())(wmi_handle, event, len, req_type);
    }
    return (((16 as i32)) as u32);
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_tsf_stats_for_csa(mut wmi_hdl: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_hdl)).ops)).get_tsf_stats_for_csa).is_some() {
        return (((*((*(wmi_hdl)).ops)).get_tsf_stats_for_csa).unwrap_unchecked())(wmi_hdl, vdev_id);
    }
    return (((16 as i32)) as u32);
}

