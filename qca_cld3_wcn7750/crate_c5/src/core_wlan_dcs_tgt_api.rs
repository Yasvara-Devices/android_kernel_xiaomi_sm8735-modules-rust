// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dcs_tgt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/src/wlan_dcs_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dcs_process_event(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut wlan_host_dcs_event) -> u32 {
    return wlan_dcs_process(psoc, event);
}

