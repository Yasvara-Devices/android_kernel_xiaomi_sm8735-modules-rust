// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/src/wlan_twt_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_tgt_caps_get_responder(psoc, val);
}

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_twt_nudge_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_tgt_caps_get_nudge_enabled(psoc, val);
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_all_twt_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_tgt_caps_get_all_twt_enabled(psoc, val);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_check_all_twt_support(mut psoc: *mut wlan_objmgr_psoc, mut dialog_id: u32) -> u32 {
    return wlan_twt_check_all_twt_support(psoc, dialog_id);
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_twt_stats_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_tgt_caps_get_stats_enabled(psoc, val);
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_twt_ack_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_tgt_caps_get_ack_supported(psoc, val);
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_requestor_disable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_disable_param, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_twt_requestor_disable(psoc, req, context);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_responder_disable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_disable_param, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_twt_responder_disable(psoc, req, context);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_requestor_enable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_enable_param, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_twt_requestor_enable(psoc, req, context);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_responder_enable(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_enable_param, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_twt_responder_enable(psoc, req, context);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_set_peer_capabilities(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut peer_cap: u8) -> u32 {
    return wlan_twt_set_peer_capabilities(psoc, peer_mac, peer_cap);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_peer_capabilities(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut peer_cap: *mut u8) -> u32 {
    return wlan_twt_get_peer_capabilities(psoc, peer_mac, peer_cap);
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_restricted_twt_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_tgt_caps_get_restricted_support(psoc, val);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_tgt_caps_get_p2p_go_concurrency_support(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_tgt_caps_get_p2p_go_concurrency_support(psoc, val);
}

