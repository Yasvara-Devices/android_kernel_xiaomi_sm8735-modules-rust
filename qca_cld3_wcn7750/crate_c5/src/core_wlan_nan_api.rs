// ===========================================================================
// LAYER 1: Module Core Logic — wlan_nan_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/src/wlan_nan_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_get_ndi_state(mut vdev: *mut wlan_objmgr_vdev) -> i32 {
    let mut val: i32 = 0 as i32;
    let mut priv_obj: *mut nan_vdev_priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"wlan_nan_get_ndi_state\0".as_ptr()) as *const u8));
        return ((-1i128) as i32);
    }
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"wlan_nan_get_ndi_state\0".as_ptr()) as *const u8));
    val = (*(priv_obj)).state;
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    return val;
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_get_vdev_id_from_bssid(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut u8, mut dbg_id: u32) -> u8 {
    return nan_get_vdev_id_from_bssid(pdev, bssid, dbg_id);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_is_disc_active(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return nan_is_disc_active(psoc);
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_is_eht_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return cfg_nan_is_eht_cap_enable(psoc);
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_vdev_delete_all_pasn_peers(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: peer_delete_all_params = core::mem::zeroed::<peer_delete_all_params>();
    (param).vdev_id = wlan_vdev_get_id(vdev);
    (param).peer_type_bitmap = (((16384 as u64)) as u32);
    status = tgt_vdev_mgr_peer_delete_all_send(vdev, (((&raw mut (param))) as *mut peer_delete_all_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send vdev delete all peers failed\0".as_ptr()) as *const u8), ((b"wlan_nan_vdev_delete_all_pasn_peers\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_handle_pasn_peer_create_rsp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: *mut qdf_mac_addr, mut peer_create_status: u8) {
    nan_handle_pasn_peer_create_rsp(psoc, vdev_id, peer_mac, peer_create_status);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_pasn_peer_handle_del_rsp(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut u8, mut vdev_id: u8) {
    nan_pasn_peer_handle_del_rsp(psoc, peer_mac, vdev_id);
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_handle_delete_all_pasn_peers(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return nan_handle_delete_all_pasn_peers(psoc, vdev_id);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ndi_add_pasn_peer_to_nan(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr) -> u32 {
    return ndi_add_pasn_peer_to_nan(psoc, peer_mac);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_is_sta_p2p_ndp_supp_by_fw(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"wlan_nan_is_sta_p2p_ndp_supp_by_fw\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_tgt_caps::__bf_get_sta_p2p_ndp_conc((((&raw mut (*(psoc_nan_obj)).nan_caps)) as *const nan_tgt_caps))) != 0;
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_is_sta_p2p_ndp_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (((((wlan_nan_is_sta_p2p_ndp_supp_by_fw(psoc)) as i32)) != 0) && ((((cfg_nan_get_support_sta_p2p_ndp(psoc)) as i32)) != 0));
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_get_24ghz_social_ch_freq(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut freq: u32 = (0 as u32);
    freq = wlan_nan_get_disc_24g_ch_freq(wlan_pdev_get_psoc(pdev));
    if (((!((freq) != 0))) && ((((wlan_reg_is_freq_enabled(pdev, (((2437 as i32)) as u32), (0 as i32))) as i32)) != 0)) {
        freq = (((2437 as i32)) as u32);
    }
    return freq;
}

