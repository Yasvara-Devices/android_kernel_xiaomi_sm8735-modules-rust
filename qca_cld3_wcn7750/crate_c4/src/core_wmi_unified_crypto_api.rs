// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_crypto_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_crypto_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_install_key_comp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut len: u32, mut param: *mut wmi_install_key_comp_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_install_key_comp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_install_key_comp_event).unwrap_unchecked())(wmi_handle, evt_buf, len, param);
    }
    return (((16 as i32)) as u32);
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_vdev_set_ltf_key_seed_cmd(mut wmi: *mut wmi_unified, mut data: *mut wlan_crypto_ltf_keyseed_data) -> u32 {
    if ((*((*(wmi)).ops)).send_vdev_set_ltf_key_seed_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_vdev_set_ltf_key_seed_cmd).unwrap_unchecked())(wmi, data);
    }
    return (((16 as i32)) as u32);
}

