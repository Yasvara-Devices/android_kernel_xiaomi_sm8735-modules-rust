// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_interop_issues_ap_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_interop_issues_ap_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_interop_issues_ap_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wlan_interop_issues_ap_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_interop_issues_ap_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_interop_issues_ap_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_rap_ps_cmd(mut wmi_handle: *mut wmi_unified, mut rap: *mut wlan_interop_issues_ap_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_rap_ps_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_rap_ps_cmd).unwrap_unchecked())(wmi_handle, rap);
    }
    return (((16 as i32)) as u32);
}

