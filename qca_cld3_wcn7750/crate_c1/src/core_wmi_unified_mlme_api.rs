// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_mlme_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/wmi/src/wmi_unified_mlme_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_csa_event_status_ind(mut wmi_hdl: *mut wmi_unified, mut params: csa_event_status_ind) -> u32 {
    if ((*((*(wmi_hdl)).ops)).send_csa_event_status_ind).is_some() {
        return (((*((*(wmi_hdl)).ops)).send_csa_event_status_ind).unwrap_unchecked())(wmi_hdl, params);
    }
    return (((16 as i32)) as u32);
}

