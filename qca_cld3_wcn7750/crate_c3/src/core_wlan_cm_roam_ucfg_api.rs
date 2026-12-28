// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_roam_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/src/wlan_cm_roam_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_rso_enabled(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    return wlan_is_rso_enabled(pdev, vdev_id);
}

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_user_space_enable_disable_rso(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut is_fast_roam_enabled: bool) -> u32 {
    let mut supplicant_disabled_roaming: bool = false;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut status: u32 = 0 as u32;
    let mut lfr_enabled: bool = false;
    let mut state: u32 = 0 as u32;
    let mut set_val: u32 = (0 as u32);
    let mut cur_state: u32 = 0 as u32;
    ucfg_mlme_is_lfr_enabled(psoc, (((&raw mut (lfr_enabled))) as *mut bool));
    if (!(lfr_enabled)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM_CONFIG: Fast roam ini is disabled. is_fast_roam_enabled %d\0".as_ptr()) as *const u8), ((is_fast_roam_enabled) as i32));
        if (!(is_fast_roam_enabled)) {
            return (0 as u32);
        }
        return (((16 as i32)) as u32);
    }
    cur_state = mlme_get_roam_state(psoc, vdev_id);
    if ((cur_state) == ((((1 as i32)) as u32))) {
        if (!(is_fast_roam_enabled)) {
            set_val = (((1 as i32)) as u32);
        }
        status = cm_roam_send_disable_config(psoc, vdev_id, ((set_val) as u8));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: update fast roaming failed, status: %d\0".as_ptr()) as *const u8), ((b"ucfg_user_space_enable_disable_rso\0".as_ptr()) as *const u8), status);
        }
    }
    wlan_mlme_set_usr_disabled_roaming(psoc, (!(is_fast_roam_enabled)));
    if is_fast_roam_enabled {
        status = cm_roam_send_disable_config(psoc, vdev_id, (((!(is_fast_roam_enabled))) as u8));
    }
    supplicant_disabled_roaming = mlme_get_supplicant_disabled_roaming(psoc, vdev_id);
    if (((!(is_fast_roam_enabled))) && ((((supplicant_disabled_roaming) as i32)) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM_CONFIG: RSO already disabled by supplicant\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    mlme_set_supplicant_disabled_roaming(psoc, vdev_id, (!(is_fast_roam_enabled)));
    if mlo_is_ml_connection_in_progress(psoc, vdev_id) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"mlo connection in progress\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    state = (((if (((is_fast_roam_enabled) as i32)) != 0 { (2 as i32) } else { (3 as i32) })) as u32);
    status = cm_roam_state_change(pdev, vdev_id, state, (((39 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
    return status;
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_set_roam_policy(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_policy: u32) {
    mlme_set_roam_policy(psoc, vdev_id, roam_policy);
    return;
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_roam_policy(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return mlme_get_roam_policy(psoc, vdev_id);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_clear_user_disabled_roaming(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    wlan_mlme_set_usr_disabled_roaming(psoc, ((0 as i32)) != 0);
    mlme_set_supplicant_disabled_roaming(psoc, vdev_id, ((0 as i32)) != 0);
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_abort_roam_scan(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut roam_scan_offload_enabled: bool = false;
    ucfg_mlme_is_roam_scan_offload_enabled(psoc, (((&raw mut (roam_scan_offload_enabled))) as *mut bool));
    if (!(roam_scan_offload_enabled)) {
        return (0 as u32);
    }
    status = cm_roam_send_rso_cmd(psoc, vdev_id, (((5 as i32)) as u8), (((24 as i32)) as u8));
    return status;
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_roam_band(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_band: *mut u32) -> u32 {
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((27 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    (*(roam_band)) = (temp).uint_value;
    return (0 as u32);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_set_ese_roam_scan_channel_list(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut chan_freq_list: *mut u32, mut num_chan: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut band: u32 = 0 as u32;
    let mut band_bitmap: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    '__lbl_release_ref: {
        '__lbl_error: {
            status = (0 as u32);
            band = ((((1 as i32)).wrapping_neg()) as u32);
            psoc = wlan_pdev_get_psoc(pdev);
            if (!(!(psoc).is_null())) {
                return (((4 as i32)) as u32);
            }
            mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_set_ese_roam_scan_channel_list\0".as_ptr()) as *const u8), (((185 as i32)) as u32));
            if (!(!(mlme_obj).is_null())) {
                return (((4 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_cm_set_ese_roam_scan_channel_list\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            status = cm_roam_acquire_lock(vdev);
            if (((0 as u32)) != (status)) {
                break '__lbl_release_ref;
            }
            rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"ucfg_cm_set_ese_roam_scan_channel_list\0".as_ptr()) as *const u8), (((199 as i32)) as u32));
            if (!(!(rso_cfg).is_null())) {
                status = (((16 as i32)) as u32);
                break '__lbl_error;
            }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Chan list Before\0".as_ptr()) as *const u8));
            cm_dump_freq_list((((&raw mut (*(rso_cfg)).roam_scan_freq_lst)) as *mut rso_chan_info));
            ucfg_reg_get_band(pdev, (((&raw mut (band_bitmap))) as *mut u32));
            band = wlan_reg_band_bitmap_to_band_info(band_bitmap);
            status = cm_create_roam_scan_channel_list(pdev, rso_cfg, num_chan, chan_freq_list, num_chan, band);
            if (((0 as u32)) == (status)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Chan list After\0".as_ptr()) as *const u8));
                cm_dump_freq_list((((&raw mut (*(rso_cfg)).roam_scan_freq_lst)) as *mut rso_chan_info));
            }
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                wlan_roam_update_cfg(psoc, vdev_id, (((2 as i32)) as u8));
            }
        } // label: error
        cm_roam_release_lock(vdev);
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return status;
    0 as u32
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_set_cckm_ie(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut cck_ie: *const u8, mut cck_ie_len: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev not found for id %d\0".as_ptr()) as *const u8), ((b"ucfg_cm_set_cckm_ie\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((*(mlme_priv)).connect_info).cckm_ie)) as *mut u8)) as *mut core::ffi::c_void), ((cck_ie) as *const core::ffi::c_void), ((cck_ie_len) as u32));
    ((*(mlme_priv)).connect_info).cckm_ie_len = cck_ie_len;
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return (0 as u32);
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_update_fils_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut fils_info: *mut wlan_fils_con_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_cm_update_fils_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wlan_cm_update_mlme_fils_info(vdev, fils_info);
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_cm_roam_invoke(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut bssid: *mut qdf_mac_addr, mut ch_freq: u32, mut source: u32) -> u32 {
    return wlan_cm_roam_invoke(pdev, vdev_id, bssid, ch_freq, source);
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_roam_get_roam_score_algo(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return wlan_cm_roam_get_roam_score_algo(pdev);
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_is_bssid_present_on_any_assoc_link(mut vdev: *mut wlan_objmgr_vdev, mut target_bssid: *mut qdf_mac_addr) -> bool {
    return wlan_cm_is_bssid_present_on_any_assoc_link(vdev, target_bssid);
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_roam_reject_reassoc_event(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut connected_bssid: *mut qdf_mac_addr) {
    wlan_cm_roam_reject_reassoc_event(pdev, vdev, connected_bssid);
}

// source line 484
unsafe extern "C" fn ucfg_cm_reset_esecckm_info(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"ucfg_cm_reset_esecckm_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"ucfg_cm_reset_esecckm_info\0".as_ptr()) as *const u8), (((495 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return;
    }
    qdf_mem_zero((((((&raw mut (*(rso_cfg)).krk)) as *mut u8)) as *mut core::ffi::c_void), (((16 as i32)) as u32));
    qdf_mem_zero((((((&raw mut (*(rso_cfg)).btk)) as *mut u8)) as *mut core::ffi::c_void), (((32 as i32)) as u32));
    (*(rso_cfg)).is_ese_assoc = ((0 as i32)) != 0;
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_reset_key(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    wlan_cm_set_psk_pmk(pdev, vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u8));
    ucfg_cm_reset_esecckm_info(pdev, vdev_id);
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_roam_send_rt_stats_config(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut param_value: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    return cm_roam_send_rt_stats_config(psoc, vdev_id, param_value);
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_roam_send_ho_delay_config(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut param_value: u16) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    return cm_roam_send_ho_delay_config(psoc, vdev_id, param_value);
}

// source line 539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_exclude_rm_partial_scan_freq(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut param_value: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    return cm_exclude_rm_partial_scan_freq(psoc, vdev_id, param_value);
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_roam_full_scan_6ghz_on_disc(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut param_value: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    return cm_roam_full_scan_6ghz_on_disc(psoc, vdev_id, param_value);
}

// source line 557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_roam_send_vendor_handoff_param_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut param_id: u32, mut vendor_handoff_context: *mut core::ffi::c_void) -> u32 {
    return cm_roam_send_vendor_handoff_param_req(psoc, vdev_id, param_id, vendor_handoff_context);
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_roam_reset_vendor_handoff_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    cm_roam_reset_vendor_handoff_req(psoc, vdev_id);
    return;
}

// source line 573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_roam_is_vendor_handoff_control_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return cm_roam_is_vendor_handoff_control_enable(psoc);
}

// source line 582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_roam_intra_band(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_get_roam_intra_band\0".as_ptr()) as *const u8), (((586 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((((*(mlme_obj)).cfg).lfr).roam_intra_band) as u16);
    return (0 as u32);
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_roam_rescan_rssi_diff(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_get_roam_rescan_rssi_diff\0".as_ptr()) as *const u8), (((600 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((((*(mlme_obj)).cfg).lfr).roam_rescan_rssi_diff) as u8);
    return (0 as u32);
}

// source line 610
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_neighbor_lookup_rssi_threshold(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut next_rssi_threshold: *mut u8) -> u32 {
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((14 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    (*(next_rssi_threshold)) = (((temp).uint_value) as u8);
    return (0 as u32);
}

// source line 623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_empty_scan_refresh_period(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut refresh_threshold: *mut u16) -> u32 {
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((3 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    (*(refresh_threshold)) = (((temp).uint_value) as u16);
    return (0 as u32);
}

// source line 637
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_neighbor_scan_min_chan_time(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u16 {
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((6 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    return (((temp).uint_value) as u16);
}

// source line 649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_roam_rssi_diff(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut rssi_diff: *mut u8) -> u32 {
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((12 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    (*(rssi_diff)) = (((temp).uint_value) as u8);
    return (0 as u32);
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_is_ese_feature_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_get_is_ese_feature_enabled\0".as_ptr()) as *const u8), (((666 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).lfr).ese_enabled;
}

// source line 675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_neighbor_scan_max_chan_time(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u16 {
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((7 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    return (((temp).uint_value) as u16);
}

// source line 687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_neighbor_scan_period(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u16 {
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((8 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    return (((temp).uint_value) as u16);
}

// source line 697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_wes_mode(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_get_wes_mode\0".as_ptr()) as *const u8), (((701 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).lfr).wes_mode_enabled;
}

// source line 708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_is_lfr_feature_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_get_is_lfr_feature_enabled\0".as_ptr()) as *const u8), (((712 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).lfr).lfr_enabled;
}

// source line 719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_is_ft_feature_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_get_is_ft_feature_enabled\0".as_ptr()) as *const u8), (((723 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((*(mlme_obj)).cfg).lfr).fast_transition_enabled;
}

// source line 731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_roam_scan_home_away_time(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_scan_home_away_time: *mut u16) -> u32 {
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((16 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    (*(roam_scan_home_away_time)) = (((temp).uint_value) as u16);
    return (0 as u32);
}

// source line 745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_roam_opportunistic_scan_threshold_diff(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut i8) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_get_roam_opportunistic_scan_threshold_diff\0".as_ptr()) as *const u8), (((751 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((((*(mlme_obj)).cfg).lfr).opportunistic_scan_threshold_diff) as i8);
    return (0 as u32);
}

// source line 761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_neighbor_scan_refresh_period(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_get_neighbor_scan_refresh_period\0".as_ptr()) as *const u8), (((766 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(value)) = (((((*(mlme_obj)).cfg).lfr).neighbor_scan_results_refresh_period) as u16);
    return (0 as u32);
}

// source line 776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_get_empty_scan_refresh_period_global(mut psoc: *mut wlan_objmgr_psoc, mut roam_scan_period_global: *mut u16) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"ucfg_cm_get_empty_scan_refresh_period_global\0".as_ptr()) as *const u8), (((781 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(roam_scan_period_global)) = (((((*(mlme_obj)).cfg).lfr).empty_scan_refresh_period) as u16);
    return (0 as u32);
}

// source line 792
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cm_delete_crypto_keys_for_all_links(mut vdev: *mut wlan_objmgr_vdev) {
    cm_delete_crypto_keys_for_all_links(vdev);
}

