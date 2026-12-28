// ===========================================================================
// LAYER 1: Module Core Logic — wlan_disa_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/disa/dispatcher/src/wlan_disa_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_disa_encrypt_decrypt_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut disa_encrypt_decrypt_req_params, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut disa_encrypt_decrypt_resp_params)>, mut cookie: *mut core::ffi::c_void) -> u32 {
    return disa_core_encrypt_decrypt_req(psoc, req, cb, cookie);
}

