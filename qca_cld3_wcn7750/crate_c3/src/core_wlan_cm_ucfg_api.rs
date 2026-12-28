// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/src/wlan_cm_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_start_connect(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    return cm_connect_start_req(vdev, req);
}

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_start_disconnect(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_disconnect_req) -> u32 {
    return cm_disconnect_start_req(vdev, req);
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_disconnect_sync(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut reason_code: u32) -> u32 {
    return wlan_cm_disconnect_sync(vdev, source, reason_code);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_vdev_connecting(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_connecting(vdev);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_vdev_connected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_connected(vdev);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_vdev_active(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_active(vdev);
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_vdev_disconnecting(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_disconnecting(vdev);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_vdev_disconnected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_disconnected(vdev);
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_vdev_roaming(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_roaming(vdev);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_free_wep_key_params(mut req: *mut wlan_cm_connect_req) {
    cm_free_wep_key_params(req);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_free_connect_req(mut req: *mut wlan_cm_connect_req) {
    cm_free_connect_req(req);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_vdev_roam_started(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_roam_started(vdev);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_vdev_roam_sync_inprogress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return cm_is_vdev_roam_sync_inprogress(vdev);
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_connected_band(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut sta_freq: u32 = (0 as u32);
    if cm_is_vdev_connected(vdev) {
        bss_chan = wlan_vdev_mlme_get_bss_chan(vdev);
        sta_freq = (((*(bss_chan)).ch_freq) as u32);
    }
    if wlan_reg_is_24ghz_ch_freq(sta_freq) {
        return (((1 as i32)) as u32);
    } else {
        if (((((wlan_reg_is_5ghz_ch_freq(sta_freq)) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq(((sta_freq) as u16))) as i32)) != 0)) {
            return (((2 as i32)) as u32);
        } else {
            return (0 as u32);
        }
    }
    0 as u32
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_link_switch_disconnect_resp(mut resp: *mut wlan_cm_discon_rsp) -> bool {
    return cm_is_link_switch_disconnect_resp(resp);
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_link_switch_connect_resp(mut resp: *mut wlan_cm_connect_resp) -> bool {
    return cm_is_link_switch_connect_resp(resp);
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_handle_legacy_conn_fail(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return ucfg_policy_mgr_post_sta_p2p_start_failed(psoc, vdev_id);
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_handle_legacy_conn_pre_start(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return ucfg_policy_mgr_pre_sta_p2p_start(psoc, vdev_id);
}

