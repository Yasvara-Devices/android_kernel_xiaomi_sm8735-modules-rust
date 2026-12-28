// ===========================================================================
// LAYER 1: Module Core Logic — wlan_psoc_mlme_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/src/wlan_psoc_mlme_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_psoc_mlme_get_11be_capab(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return wlan_psoc_mlme_get_11be_capab(psoc, val);
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_psoc_mlme_set_11be_capab(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    return wlan_psoc_mlme_set_11be_capab(psoc, val);
}

