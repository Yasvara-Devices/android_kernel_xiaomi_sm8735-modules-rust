// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dcs_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/src/wlan_dcs_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_start_dcs(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut vdev_id: u8, mut dcs_type: u32) {
    wlan_dcs_trigger_dcs(psoc, pdev_id, vdev_id, dcs_type);
}

