// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pre_cac_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/src/wlan_pre_cac_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_complete_set(mut vdev: *mut wlan_objmgr_vdev, mut status: bool) {
    pre_cac_complete_set(vdev, status);
}

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_clean_up(mut psoc: *mut wlan_objmgr_psoc) {
    pre_cac_clean_up(psoc);
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_stop(mut psoc: *mut wlan_objmgr_psoc) {
    pre_cac_stop(psoc);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_set_freq(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) {
    pre_cac_set_freq(vdev, freq);
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_get_freq(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pre_cac_get_freq(vdev);
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_set_freq_before_pre_cac(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) {
    pre_cac_set_freq_before_pre_cac(vdev, freq);
    return;
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_adapter_set(mut vdev: *mut wlan_objmgr_vdev, mut status: bool) {
    pre_cac_adapter_set(vdev, status);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_adapter_is_active(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return pre_cac_adapter_is_active(vdev);
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_get_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: *mut u8) {
    pre_cac_get_vdev_id(psoc, vdev_id);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_validate_and_get_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: u32, mut pre_cac_chan_freq: *mut u32, mut cac_ch_width: u32) -> i32 {
    return pre_cac_validate_and_get_freq(pdev, chan_freq, pre_cac_chan_freq, cac_ch_width);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_set_status(mut vdev: *mut wlan_objmgr_vdev, mut status: bool) -> u32 {
    return pre_cac_set_status(vdev, status);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_is_active(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return pre_cac_is_active(psoc);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_set_osif_cb(mut osif_pre_cac_ops: *mut pre_cac_ops) {
    pre_cac_set_osif_cb(osif_pre_cac_ops);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_clear_work(mut psoc: *mut wlan_objmgr_psoc) {
    pre_cac_clear_work(psoc);
    return;
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_init() -> u32 {
    return pre_cac_init();
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pre_cac_deinit() {
    pre_cac_deinit();
}

