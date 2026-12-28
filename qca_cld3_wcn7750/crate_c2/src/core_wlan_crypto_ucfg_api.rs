// ===========================================================================
// LAYER 1: Module Core Logic — wlan_crypto_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_crypto_set_key_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_crypto_key, mut key_type: u32) -> u32 {
    return wlan_crypto_set_key_req(vdev, req, key_type);
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_crypto_flush_entries(mut psoc: *mut wlan_objmgr_psoc) {
    crypto_flush_entries(psoc);
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_crypto_free_key_by_link_id(mut psoc: *mut wlan_objmgr_psoc, mut link_addr: *mut qdf_mac_addr, mut link_id: u8) {
    wlan_crypto_free_key_by_link_id(psoc, link_addr, link_id);
}

