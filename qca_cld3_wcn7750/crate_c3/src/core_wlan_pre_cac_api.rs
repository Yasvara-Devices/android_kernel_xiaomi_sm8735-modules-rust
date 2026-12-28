// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pre_cac_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/src/wlan_pre_cac_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pre_cac_get_status(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return pre_cac_is_active(psoc);
}

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pre_cac_set_status(mut vdev: *mut wlan_objmgr_vdev, mut status: bool) -> u32 {
    return pre_cac_set_status(vdev, status);
}

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pre_cac_set_freq_before_pre_cac(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) {
    pre_cac_set_freq_before_pre_cac(vdev, freq);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pre_cac_get_freq_before_pre_cac(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pre_cac_get_freq_before_pre_cac(vdev);
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pre_cac_complete_set(mut vdev: *mut wlan_objmgr_vdev, mut status: bool) {
    pre_cac_complete_set(vdev, status);
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pre_cac_complete_get(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return pre_cac_complete_get(vdev);
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pre_cac_handle_radar_ind(mut vdev: *mut wlan_objmgr_vdev) {
    pre_cac_handle_radar_ind(vdev);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pre_cac_handle_cac_end(mut vdev: *mut wlan_objmgr_vdev) {
    pre_cac_handle_cac_end(vdev);
}

