// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_fwol_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_fwol_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_set_elna_bypass_cmd(mut wmi_handle: *mut wmi_unified, mut req: *mut set_elna_bypass_request) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_elna_bypass_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_elna_bypass_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_get_elna_bypass_cmd(mut wmi_handle: *mut wmi_unified, mut req: *mut get_elna_bypass_request) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_elna_bypass_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_elna_bypass_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_get_elna_bypass_resp(mut wmi_handle: *mut wmi_unified, mut resp_buf: *mut core::ffi::c_void, mut resp: *mut get_elna_bypass_response) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_get_elna_bypass_resp).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_get_elna_bypass_resp).unwrap_unchecked())(wmi_handle, resp_buf, resp);
    }
    return (((16 as i32)) as u32);
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_set_mdns_config_cmd(mut wmi_handle: *mut wmi_unified, mut mdns_info: *mut mdns_config_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_mdns_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_mdns_config_cmd).unwrap_unchecked())(wmi_handle, mdns_info);
    }
    return (((16 as i32)) as u32);
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_get_thermal_stats_cmd(mut wmi_handle: *mut wmi_unified, mut req_type: u32, mut temp_offset: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_thermal_stats_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_thermal_stats_cmd).unwrap_unchecked())(wmi_handle, req_type, temp_offset);
    }
    return (((16 as i32)) as u32);
}

