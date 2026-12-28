// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_tgt_if_ext_rx_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/src/wlan_twt_tgt_if_ext_rx_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
unsafe extern "C" fn tgt_twt_setup_complete_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_add_dialog_complete_event) -> u32 {
    return wlan_twt_setup_complete_event_handler(psoc, event);
}

// source line 37
unsafe extern "C" fn tgt_twt_teardown_complete_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_del_dialog_complete_event_param) -> u32 {
    return wlan_twt_teardown_complete_event_handler(psoc, event);
}

// source line 44
unsafe extern "C" fn tgt_twt_pause_complete_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_pause_dialog_complete_event_param) -> u32 {
    return wlan_twt_pause_complete_event_handler(psoc, event);
}

// source line 51
unsafe extern "C" fn tgt_twt_resume_complete_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_resume_dialog_complete_event_param) -> u32 {
    return wlan_twt_resume_complete_event_handler(psoc, event);
}

// source line 58
unsafe extern "C" fn tgt_twt_nudge_complete_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_nudge_dialog_complete_event_param) -> u32 {
    return wlan_twt_nudge_complete_event_handler(psoc, event);
}

// source line 65
unsafe extern "C" fn tgt_twt_notify_complete_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_notify_event_param) -> u32 {
    return wlan_twt_notify_event_handler(psoc, event);
}

// source line 72
unsafe extern "C" fn tgt_twt_ack_complete_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_ack_complete_event_param) -> u32 {
    return wlan_twt_ack_event_handler(psoc, event);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_register_ext_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (((&raw mut (*(rx_ops)).twt_rx_ops)) as *mut wlan_lmac_if_twt_rx_ops);
    (*(twt_rx_ops)).twt_setup_comp_cb = Some(tgt_twt_setup_complete_resp_handler);
    (*(twt_rx_ops)).twt_teardown_comp_cb = Some(tgt_twt_teardown_complete_resp_handler);
    (*(twt_rx_ops)).twt_pause_comp_cb = Some(tgt_twt_pause_complete_resp_handler);
    (*(twt_rx_ops)).twt_resume_comp_cb = Some(tgt_twt_resume_complete_resp_handler);
    (*(twt_rx_ops)).twt_nudge_comp_cb = Some(tgt_twt_nudge_complete_resp_handler);
    (*(twt_rx_ops)).twt_notify_comp_cb = Some(tgt_twt_notify_complete_resp_handler);
    (*(twt_rx_ops)).twt_ack_comp_cb = Some(tgt_twt_ack_complete_resp_handler);
}

