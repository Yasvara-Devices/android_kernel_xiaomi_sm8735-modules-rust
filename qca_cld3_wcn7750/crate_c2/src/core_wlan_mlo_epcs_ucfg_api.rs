// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_epcs_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/dispatcher/src/wlan_mlo_epcs_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_epcs_deliver_cmd(mut vdev: *mut wlan_objmgr_vdev, mut event: u32) -> u32 {
    return wlan_epcs_deliver_cmd(vdev, event);
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_epcs_set_config(mut vdev: *mut wlan_objmgr_vdev, mut flag: u8) -> u32 {
    return wlan_epcs_set_config(vdev, flag);
}

