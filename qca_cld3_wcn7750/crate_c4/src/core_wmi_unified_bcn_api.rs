// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_bcn_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_bcn_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_bcn_buf_ll_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut wmi_bcn_send_from_host) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_bcn_buf_ll_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_bcn_buf_ll_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

