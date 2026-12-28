// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cp_stats_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/src/wlan_cp_stats_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_infra_cp_stats_register_resp_cb(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut infra_cp_stats_cmd_info) -> u32 {
    return wlan_cp_stats_infra_cp_register_resp_cb(psoc, req);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_infra_cp_stats_deregister_resp_cb(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_cp_stats_infra_cp_deregister_resp_cb(psoc);
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_send_infra_cp_stats_request(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut infra_cp_stats_cmd_info) -> u32 {
    return wlan_cp_stats_send_infra_cp_req(wlan_vdev_get_psoc(vdev), req);
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cp_stats_twt_get_peer_session_params(mut psoc_obj: *mut wlan_objmgr_psoc, mut params: *mut twt_session_stats_info) -> i32 {
    return wlan_cp_stats_twt_get_peer_session_params(psoc_obj, params);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cp_stats_get_chipset_stats_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_cp_stats_get_chipset_stats_enable(psoc);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cp_stats_cstats_register_tx_rx_ops(mut ops: *mut cstats_tx_rx_ops) {
    wlan_cp_stats_cstats_register_tx_rx_ops(ops);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cp_stats_cstats_send_buffer_to_user(mut r#type: u32) -> i32 {
    return wlan_cp_stats_cstats_send_buffer_to_user(r#type);
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cp_stats_is_bcn_rssi_history_report_cfg_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_cp_stats_is_bcn_rssi_history_report_cfg_enable(psoc);
}

