// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ll_sap_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/src/wlan_ll_sap_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_sap_init() -> u32 {
    return ll_sap_init();
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_sap_deinit() -> u32 {
    return ll_sap_deinit();
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_ll_lt_sap_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ll_lt_sap_is_supported(psoc);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_lt_sap_high_ap_availability(mut vdev: *mut wlan_objmgr_vdev, mut operation: u32, mut duration: u32, mut cookie: u16) -> u32 {
    return ll_lt_sap_high_ap_availability(vdev, operation, duration, cookie);
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_lt_sap_request_for_audio_transport_switch(mut vdev: *mut wlan_objmgr_vdev, mut req_type: u32) -> u32 {
    return ll_lt_sap_request_for_audio_transport_switch(vdev, req_type);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_lt_sap_deliver_audio_transport_switch_resp(mut vdev: *mut wlan_objmgr_vdev, mut req_type: u32, mut status: u32) {
    ll_lt_sap_deliver_audio_transport_switch_resp(vdev, req_type, status);
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_sap_register_cb(mut ll_sap_global_ops: *mut ll_sap_ops) {
    ll_sap_register_os_if_cb(ll_sap_global_ops);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_sap_unregister_cb() {
    ll_sap_unregister_os_if_cb();
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_sap_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return ll_sap_psoc_enable(psoc);
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_sap_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return ll_sap_psoc_disable(psoc);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_lt_sap_switch_bearer_for_p2p_go_start(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut oper_freq: u32, mut device_mode: u32) {
    ll_lt_sap_switch_bearer_for_p2p_go_start(psoc, vdev_id, oper_freq, device_mode);
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_lt_sap_switch_bearer_on_p2p_go_complete(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut device_mode: u32) {
    ll_lt_sap_switch_bearer_on_p2p_go_complete(psoc, vdev_id, device_mode);
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_lt_sap_get_target_tsf(mut vdev: *mut wlan_objmgr_vdev, mut target_tsf: *mut u64) {
    (*(target_tsf)) = wlan_ll_sap_get_target_tsf(vdev, (((2 as i32)) as u32));
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ll_sap_get_valid_freq_for_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut curr_freq: u32, mut csa_src: u32) -> u32 {
    return wlan_ll_sap_get_valid_freq_for_csa(psoc, vdev_id, curr_freq, csa_src);
}

