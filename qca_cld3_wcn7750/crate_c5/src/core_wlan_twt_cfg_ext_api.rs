// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_cfg_ext_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/src/wlan_twt_cfg_ext_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_req_flag(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_requestor_flag(psoc, val);
}

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_res_flag(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_responder_flag(psoc, val);
}

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_support_in_11n(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_support_in_11n_mode(psoc, val);
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_requestor_cfg(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_requestor(psoc, val);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_responder_cfg(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_responder(psoc, val);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_support_requestor(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_requestor(psoc, val);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_rtwt_support(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_get_restricted_support(psoc, val);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_bcast_requestor_cfg(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_bcast_requestor(psoc, val);
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_bcast_responder_cfg(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_bcast_responder(psoc, val);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_feature_info(mut psoc: *mut wlan_objmgr_psoc, mut twt_feature_set: *mut wlan_twt_features) {
    (*(twt_feature_set)).enable_twt = wlan_twt_cfg_is_twt_enabled(psoc);
    if (*(twt_feature_set)).enable_twt {
        wlan_twt_cfg_get_bcast_requestor(psoc, (((&raw mut (*(twt_feature_set)).enable_twt_broadcast)) as *mut bool));
        wlan_twt_cfg_get_requestor(psoc, (((&raw mut (*(twt_feature_set)).enable_twt_requester)) as *mut bool));
        (*(twt_feature_set)).enable_twt_flexible = ((1 as i32)) != 0;
    }
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_wake_dur_and_interval(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: *mut u32, mut wake_dur: *mut u32, mut wake_interval: *mut u32) -> u32 {
    return wlan_twt_cfg_get_wake_dur_and_interval(psoc, vdev_id, peer_mac, dialog_id, wake_dur, wake_interval);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_twt_session_present(mut psoc: *mut wlan_objmgr_psoc, mut peer_macaddr: *mut u8) -> bool {
    return wlan_is_twt_session_present_for_given_peer(psoc, peer_macaddr);
}

