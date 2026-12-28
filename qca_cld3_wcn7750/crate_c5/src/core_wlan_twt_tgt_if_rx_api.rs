// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_tgt_if_rx_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/src/wlan_twt_tgt_if_rx_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
unsafe extern "C" fn tgt_twt_enable_complete_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_enable_complete_event_param) -> u32 {
    return wlan_twt_enable_event_handler(psoc, event);
}

// source line 38
unsafe extern "C" fn tgt_twt_disable_complete_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_disable_complete_event_param) -> u32 {
    return wlan_twt_disable_event_handler(psoc, event);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_register_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (((&raw mut (*(rx_ops)).twt_rx_ops)) as *mut wlan_lmac_if_twt_rx_ops);
    (*(twt_rx_ops)).twt_enable_comp_cb = Some(tgt_twt_enable_complete_resp_handler);
    (*(twt_rx_ops)).twt_disable_comp_cb = Some(tgt_twt_disable_complete_resp_handler);
    tgt_twt_register_ext_rx_ops(rx_ops);
}

