// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_ucfg_ext_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/src/wlan_twt_ucfg_ext_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_twt_cfg_init(psoc);
}

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_twt_cfg_deinit(psoc);
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_update_psoc_config(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_twt_cfg_update(psoc);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_get_requestor(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_requestor(psoc, val);
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_get_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_responder(psoc, val);
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_set_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    return wlan_twt_cfg_set_responder(psoc, val);
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_reset_responder(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_twt_cfg_reset_responder(psoc);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_setup_req(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut twt_add_dialog_param, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_twt_setup_req(psoc, params, context);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_teardown_req(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut twt_del_dialog_param, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_twt_teardown_req(psoc, params, context);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_pause_req(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut twt_pause_dialog_cmd_param, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_twt_pause_req(psoc, params, context);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_resume_req(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut twt_resume_dialog_cmd_param, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_twt_resume_req(psoc, params, context);
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_nudge_req(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut twt_nudge_dialog_cmd_param, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_twt_nudge_req(psoc, params, context);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_ac_pdev_param_send(mut psoc: *mut wlan_objmgr_psoc, mut twt_ac: u32) -> u32 {
    return wlan_twt_ac_pdev_param_send(psoc, twt_ac);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_send_unavailability_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut unavailability_mode: bool) -> u32 {
    return wlan_twt_send_unavailability_mode(psoc, vdev, unavailability_mode);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_is_max_sessions_reached(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> bool {
    return wlan_twt_is_max_sessions_reached(psoc, peer_mac, dialog_id);
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_is_setup_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> bool {
    return wlan_twt_is_setup_in_progress(psoc, peer_mac, dialog_id);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_is_twt_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_twt_cfg_is_twt_enabled(psoc);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_get_congestion_timeout(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    return wlan_twt_cfg_get_congestion_timeout(psoc, val);
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_set_congestion_timeout(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) -> u32 {
    return wlan_twt_cfg_set_congestion_timeout(psoc, val);
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_get_24ghz_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_24ghz_enabled(psoc, val);
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_get_bcast_requestor(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_bcast_requestor(psoc, val);
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_get_bcast_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_bcast_responder(psoc, val);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_get_rtwt_requestor(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_rtwt_requestor(psoc, val);
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_cfg_get_flex_sched(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_twt_cfg_get_flex_sched(psoc, val);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_init_context(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> u32 {
    return wlan_twt_init_context(psoc, peer_mac, dialog_id);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_set_osif_cb(mut osif_twt_ops: Option<unsafe extern "C" fn() -> *mut mlme_twt_ops>) -> u32 {
    mlme_set_osif_twt_cb(osif_twt_ops);
    return (0 as u32);
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_set_command_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32) -> u32 {
    return wlan_twt_set_command_in_progress(psoc, peer_mac, dialog_id, cmd);
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_reset_active_command(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> u32 {
    return wlan_twt_set_command_in_progress(psoc, peer_mac, dialog_id, (0 as u32));
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_update_beacon_template() -> u32 {
    return wlan_twt_update_beacon_template();
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_is_setup_done(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> bool {
    return wlan_twt_is_setup_done(psoc, peer_mac, dialog_id);
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_session_state(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8) -> u32 {
    return wlan_twt_get_session_state(psoc, peer_mac, dialog_id);
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_is_command_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut cmd: u32, mut pactive_cmd: *mut u32) -> bool {
    return wlan_twt_is_command_in_progress(psoc, peer_mac, dialog_id, cmd, pactive_cmd);
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_set_work_params(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr, mut dialog_id: u8, mut is_ps_disabled: bool, mut twt_next_action: u32) {
    wlan_twt_set_work_params(vdev, peer_mac, dialog_id, is_ps_disabled, twt_next_action);
    return;
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_work_params(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut twt_work_params, mut next_action: *mut u32) {
    wlan_twt_get_work_params(vdev, params, next_action);
    return;
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_pmo_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_twt_get_pmo_allowed(psoc);
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_set_requestor_enable_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_twt_set_requestor_enable_cmd_in_progress(psoc);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_reset_requestor_enable_cmd_in_progress(mut psoc: *mut wlan_objmgr_psoc) {
    wlan_twt_reset_requestor_enable_cmd_in_progress(psoc);
    return;
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_tgt_caps_get_wake_dur_and_wake_intvl(mut psoc: *mut wlan_objmgr_psoc, mut min_wake_dur: *mut u32, mut max_wake_dur: *mut u32, mut min_wake_intvl: *mut u32, mut max_wake_intvl: *mut u32) -> u32 {
    return wlan_twt_tgt_caps_get_wake_dur_and_wake_intvl(psoc, min_wake_dur, max_wake_dur, min_wake_intvl, max_wake_intvl);
}

