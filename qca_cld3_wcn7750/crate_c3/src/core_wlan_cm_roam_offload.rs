// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_roam_offload
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_roam_offload.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 87
unsafe extern "C" fn cm_roam_scan_bmiss_cnt(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_beacon_miss_cnt) {
    let mut beacon_miss_count: u8 = 0 as u8;
    (*(params)).vdev_id = ((vdev_id) as u32);
    wlan_mlme_get_roam_bmiss_first_bcnt(psoc, (((&raw mut (beacon_miss_count))) as *mut u8));
    (*(params)).roam_bmiss_first_bcnt = beacon_miss_count;
    wlan_mlme_get_roam_bmiss_final_bcnt(psoc, (((&raw mut (beacon_miss_count))) as *mut u8));
    (*(params)).roam_bmiss_final_bcnt = beacon_miss_count;
}

// source line 112
unsafe extern "C" fn cm_roam_scan_bmiss_timeout(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_bmiss_timeout) {
    let mut bmiss_timeout: u8 = 0 as u8;
    (*(params)).vdev_id = ((vdev_id) as u32);
    wlan_mlme_get_bmiss_timeout_on_wakeup(psoc, (((&raw mut (bmiss_timeout))) as *mut u8));
    (*(params)).bmiss_timeout_onwakeup = bmiss_timeout;
    wlan_mlme_get_bmiss_timeout_on_sleep(psoc, (((&raw mut (bmiss_timeout))) as *mut u8));
    (*(params)).bmiss_timeout_onsleep = bmiss_timeout;
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_fill_rssi_change_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_rssi_change_params) -> u32 {
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut reason: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_roam_fill_rssi_change_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_fill_rssi_change_params\0".as_ptr()) as *const u8), (((142 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rso_cfg is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_fill_rssi_change_params\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    (*(params)).vdev_id = ((vdev_id) as u32);
    if ((((((*(rso_cfg)).is_aggressive_roaming_mode) as i32)) != 0) && ((!((*(rso_cfg)).roam_control_enable)))) {
        reason = (((35 as i32)) as u32);
    } else {
        reason = (0 as u32);
    }
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, reason, (((&raw mut (temp))) as *mut cm_roam_values_copy));
    (*(params)).rssi_change_thresh = (temp).int_value;
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((1 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    (*(params)).bcn_rssi_weight = (temp).uint_value;
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((2 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    (*(params)).hirssi_delay_btw_scans = (temp).uint_value;
    return (0 as u32);
}

// source line 182
unsafe extern "C" fn cm_roam_is_per_roam_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut connected_bssid: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_phymode: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is null for vdev_id:%d\0".as_ptr()) as *const u8), ((b"cm_roam_is_per_roam_allowed\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    status = wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (connected_bssid))) as *mut qdf_mac_addr));
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    mlme_get_peer_phymode(psoc, (((&raw mut (connected_bssid).bytes)) as *mut u8), (((&raw mut (peer_phymode))) as *mut u32));
    if ((peer_phymode) < ((((5 as i32)) as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev:%d PER roam trigger disabled for phymode:%d\0".as_ptr()) as *const u8), peer_phymode, ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 224
unsafe extern "C" fn cm_roam_reason_vsie(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_reason_vsie_enable) {
    let mut enable_roam_reason_vsie: u8 = 0 as u8;
    (*(params)).vdev_id = ((vdev_id) as u32);
    wlan_mlme_get_roam_reason_vsie_status(psoc, (((&raw mut (enable_roam_reason_vsie))) as *mut u8));
    (*(params)).enable_roam_reason_vsie = enable_roam_reason_vsie;
}

// source line 244
unsafe extern "C" fn cm_is_only_2g_band_supported(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut only_2g_band_supported: bool = false;
    let mut band_bitmap: u32 = 0 as u32;
    '__lbl_release: {
        only_2g_band_supported = ((0 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is null for vdev_id:%d\0".as_ptr()) as *const u8), ((b"cm_is_only_2g_band_supported\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return ((0 as i32)) != 0;
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null for vdev_id:%d\0".as_ptr()) as *const u8), ((b"cm_is_only_2g_band_supported\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_release;
        }
        if (((0 as u32)) != (ucfg_reg_get_band(pdev, (((&raw mut (band_bitmap))) as *mut u32)))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Failed to get band\0".as_ptr()) as *const u8));
            break '__lbl_release;
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Current band bitmap:%d\0".as_ptr()) as *const u8), band_bitmap);
        if (((((((((band_bitmap) as u64)) & ((1 as u64)))) != 0) && ((!((((((band_bitmap) as u64)) & ((2 as u64)))) != 0))))) && ((!((((((band_bitmap) as u64)) & ((4 as u64)))) != 0)))) {
            only_2g_band_supported = ((1 as i32)) != 0;
        }
    } // label: release
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return only_2g_band_supported;
    false
}

// source line 293
unsafe extern "C" fn cm_roam_triggers(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_triggers) {
    let mut is_per_roam_enabled: bool = false;
    (*(params)).vdev_id = ((vdev_id) as u32);
    (*(params)).trigger_bitmap = mlme_get_roam_trigger_bitmap(psoc, vdev_id);
    is_per_roam_enabled = cm_roam_is_per_roam_allowed(psoc, vdev_id);
    if (!(is_per_roam_enabled)) {
        { let __lp = ((&raw mut (*(params)).trigger_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
    }
    if cm_is_only_2g_band_supported(psoc, vdev_id) {
        { let __lp = ((&raw mut (*(params)).trigger_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((16384 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(params)).trigger_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((524288 as u64)))) as u32))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"[ROAM_TRIGGER] trigger_bitmap:%d\0".as_ptr()) as *const u8), (*(params)).trigger_bitmap);
    (*(params)).roam_scan_scheme_bitmap = wlan_cm_get_roam_scan_scheme_bitmap(psoc, vdev_id);
    wlan_cm_roam_get_vendor_btm_params(psoc, (((&raw mut (*(params)).vendor_btm_param)) as *mut wlan_cm_roam_vendor_btm_params));
    wlan_cm_roam_get_score_delta_params(psoc, params);
    wlan_cm_roam_get_min_rssi_params(psoc, params);
}

// source line 340
unsafe extern "C" fn cm_roam_bss_load_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_bss_load_config) {
    (*(params)).vdev_id = ((vdev_id) as u32);
    wlan_mlme_get_bss_load_threshold(psoc, (((&raw mut (*(params)).bss_load_threshold)) as *mut u32));
    wlan_mlme_get_bss_load_sample_time(psoc, (((&raw mut (*(params)).bss_load_sample_time)) as *mut u32));
    wlan_mlme_get_bss_load_alpha(psoc, (((&raw mut (*(params)).bss_load_alpha)) as *mut u32));
    wlan_mlme_get_bss_load_rssi_threshold_6ghz(psoc, (((&raw mut (*(params)).rssi_threshold_6ghz)) as *mut i32));
    wlan_mlme_get_bss_load_rssi_threshold_5ghz(psoc, (((&raw mut (*(params)).rssi_threshold_5ghz)) as *mut i32));
    wlan_mlme_get_bss_load_rssi_threshold_24ghz(psoc, (((&raw mut (*(params)).rssi_threshold_24ghz)) as *mut i32));
}

// source line 366
unsafe extern "C" fn cm_roam_disconnect_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_disconnect_params) {
    (*(params)).vdev_id = ((vdev_id) as u32);
    wlan_mlme_get_enable_disconnect_roam_offload(psoc, (((&raw mut (*(params)).enable)) as *mut bool));
}

// source line 384
unsafe extern "C" fn cm_roam_idle_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_idle_params) {
    (*(params)).vdev_id = ((vdev_id) as u32);
    wlan_mlme_get_enable_idle_roam(psoc, (((&raw mut (*(params)).enable)) as *mut bool));
    wlan_mlme_get_idle_roam_rssi_delta(psoc, (((&raw mut (*(params)).conn_ap_rssi_delta)) as *mut u32));
    wlan_mlme_get_idle_roam_inactive_time(psoc, (((&raw mut (*(params)).inactive_time)) as *mut u32));
    wlan_mlme_get_idle_data_packet_count(psoc, (((&raw mut (*(params)).data_pkt_count)) as *mut u32));
    wlan_mlme_get_idle_roam_min_rssi(psoc, (((((&raw mut (*(params)).conn_ap_min_rssi)) as *mut i32)) as *mut u32));
    wlan_mlme_get_idle_roam_band(psoc, (((&raw mut (*(params)).band)) as *mut u32));
}

// source line 400
#[inline(always)]
unsafe extern "C" fn cm_update_rso_adaptive_11r(mut dst: *mut wlan_rso_11r_params, mut rso_cfg: *mut rso_config) {
    (*(dst)).is_adaptive_11r = (*(rso_cfg)).is_adaptive_11r_connection;
}

// source line 414
unsafe extern "C" fn cm_update_rso_ese_info(mut rso_cfg: *mut rso_config, mut rso_config: *mut wlan_roam_scan_offload_params) {
    ((*(rso_config)).rso_ese_info).is_ese_assoc = (*(rso_cfg)).is_ese_assoc;
    ((*(rso_config)).rso_11r_info).is_11r_assoc = (*(rso_cfg)).is_11r_assoc;
    if (*(rso_cfg)).is_ese_assoc {
        qdf_mem_copy((((((&raw mut ((*(rso_config)).rso_ese_info).krk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rso_cfg)).krk)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        qdf_mem_copy((((((&raw mut ((*(rso_config)).rso_ese_info).btk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rso_cfg)).btk)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u32));
        ((*(rso_config)).rso_11i_info).fw_okc = ((0 as i32)) != 0;
        ((*(rso_config)).rso_11i_info).fw_pmksa_cache = ((0 as i32)) != 0;
        ((*(rso_config)).rso_11i_info).pmk_len = (0 as u8);
        qdf_mem_zero((((((((((&raw mut ((*(rso_config)).rso_11i_info).psk_pmk)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((64u64)) as u32));
    }
}

// source line 440
unsafe extern "C" fn cm_fill_rso_sae_single_pmk_info(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut rso_cfg: *mut wlan_roam_scan_offload_params) -> bool {
    let mut single_pmk: wlan_mlme_sae_single_pmk = { let mut __init: wlan_mlme_sae_single_pmk = core::mem::zeroed();
__init.sae_single_pmk_ap = ((0 as i32)) != 0;
__init };
    let mut rso_11i_info: *mut wlan_rso_11i_params = (((&raw mut (*(rso_cfg)).rso_11i_info)) as *mut wlan_rso_11i_params);
    let mut time_expired: u64 = 0 as u64;
    wlan_mlme_get_sae_single_pmk_info(vdev, (((&raw mut (single_pmk))) as *mut wlan_mlme_sae_single_pmk));
    if (((((((((single_pmk).pmk_info).pmk_len) as i32)) != 0) && (((((single_pmk).sae_single_pmk_ap) as i32)) != 0))) && (((((((*(mlme_obj)).cfg).lfr).sae_single_pmk_feature_enabled) as i32)) != 0)) {
        (*(rso_11i_info)).pmk_len = ((single_pmk).pmk_info).pmk_len;
        qdf_mem_copy((((((&raw mut (*(rso_11i_info)).psk_pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((single_pmk).pmk_info).pmk)) as *mut u8)) as *const core::ffi::c_void), (((*(rso_11i_info)).pmk_len) as u32));
        (*(rso_11i_info)).is_sae_same_pmk = (single_pmk).sae_single_pmk_ap;
        time_expired = { let __a: u64 = ((qdf_get_system_timestamp()).wrapping_sub(((single_pmk).pmk_info).spmk_timestamp)); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        ((*(rso_cfg)).sae_offload_params).spmk_timeout = (0 as u32);
        if ((time_expired) < (((((single_pmk).pmk_info).spmk_timeout_period) as u64))) {
            ((*(rso_cfg)).sae_offload_params).spmk_timeout = ((((((((single_pmk).pmk_info).spmk_timeout_period) as u64)).wrapping_sub(time_expired))) as u32);
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Update spmk with len:%d is_spmk_ap:%d time_exp:%lld time left:%d\0".as_ptr()) as *const u8), ((((single_pmk).pmk_info).pmk_len) as i32), (((single_pmk).sae_single_pmk_ap) as i32), time_expired, ((*(rso_cfg)).sae_offload_params).spmk_timeout);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 490
unsafe extern "C" fn cm_roam_scan_offload_fill_lfr3_config(mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config, mut rso_config: *mut wlan_roam_scan_offload_params, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut command: u8, mut mode: *mut u32) -> u32 {
    let mut self_caps: sSirMacCapabilityInfo = core::mem::zeroed::<sSirMacCapabilityInfo>();
    let mut sta_qos_info: sSirMacQosInfoStation = core::mem::zeroed::<sSirMacQosInfoStation>();
    let mut final_caps_val: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut qos_cfg_val: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut temp_val: u8 = 0 as u8;
    let mut pmkid_modes: u32 = (((*(mlme_obj)).cfg).sta).pmkid_modes;
    let mut val: u32 = (0 as u32);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut val_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut rsn_caps: u16 = (0 as u16);
    let mut uccipher: i32 = 0 as i32;
    let mut authmode: i32 = 0 as i32;
    let mut akm: i32 = 0 as i32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_config: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut uapsd_mask: u8 = 0 as u8;
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return (((16 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(rso_config)).roam_offload_enabled = (((*(mlme_obj)).cfg).lfr).lfr3_roaming_offload;
    if (!((*(rso_config)).roam_offload_enabled)) {
        return (0 as u32);
    }
    ((*(rso_config)).rso_lfr3_params).roam_rssi_cat_gap = ((((*(mlme_obj)).cfg).lfr).rso_user_config).cat_rssi_offset;
    ((*(rso_config)).rso_lfr3_params).prefer_5ghz = (((((*(mlme_obj)).cfg).lfr).roam_prefer_5ghz) as u8);
    ((*(rso_config)).rso_lfr3_params).select_5ghz_margin = (((*(mlme_obj)).cfg).gen).select_5ghz_margin;
    ((*(rso_config)).rso_lfr3_params).reassoc_failure_timeout = (((*(mlme_obj)).cfg).timeouts).reassoc_failure_timeout;
    ((*(rso_config)).rso_lfr3_params).ho_delay_for_rx = (((((*(mlme_obj)).cfg).lfr).ho_delay_for_rx) as u32);
    ((*(rso_config)).rso_lfr3_params).roam_retry_count = (((*(mlme_obj)).cfg).lfr).roam_preauth_retry_count;
    ((*(rso_config)).rso_lfr3_params).roam_preauth_no_ack_timeout = (((*(mlme_obj)).cfg).lfr).roam_preauth_no_ack_timeout;
    ((*(rso_config)).rso_lfr3_params).rct_validity_timer = (((*(mlme_obj)).cfg).btm).rct_validity_timer;
    ((*(rso_config)).rso_lfr3_params).disable_self_roam = (!((((*(mlme_obj)).cfg).lfr).enable_self_bss_roam));
    if (((!((*(rso_cfg)).roam_control_enable))) && (((((((*(mlme_obj)).cfg).lfr).roam_force_rssi_trigger) as i32)) != 0)) {
        { let __lp = (mode) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    rsn_caps = (*(rso_cfg)).rso_rsn_caps;
    sSirMacCapabilityInfo::__bf_set_ess((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    sSirMacCapabilityInfo::__bf_set_ibss((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (0 as u16));
    val = (((((*(mlme_obj)).cfg).wep_params).is_privacy_enabled) as u32);
    if (val) != 0 {
        sSirMacCapabilityInfo::__bf_set_privacy((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    if (((*(mlme_obj)).cfg).ht_caps).short_preamble {
        sSirMacCapabilityInfo::__bf_set_shortPreamble((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    sSirMacCapabilityInfo::__bf_set_criticalUpdateFlag((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (0 as u16));
    sSirMacCapabilityInfo::__bf_set_channelAgility((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (0 as u16));
    if (((*(mlme_obj)).cfg).feature_flags).enable_short_slot_time_11g {
        sSirMacCapabilityInfo::__bf_set_shortSlotTime((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    if (((*(mlme_obj)).cfg).gen).enabled_11h {
        sSirMacCapabilityInfo::__bf_set_spectrumMgt((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    if (((*(mlme_obj)).cfg).wmm_params).qos_enabled {
        sSirMacCapabilityInfo::__bf_set_qos((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    if (((*(mlme_obj)).cfg).roam_scoring).apsd_enabled {
        sSirMacCapabilityInfo::__bf_set_apsd((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    sSirMacCapabilityInfo::__bf_set_rrm((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), (((((*(mlme_obj)).cfg).rrm_config).rrm_enabled) as u16));
    val = (((*(mlme_obj)).cfg).feature_flags).enable_block_ack;
    sSirMacCapabilityInfo::__bf_set_delayedBA((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), ((((val) & ((((1 as i32)) as u32)))) as u16));
    sSirMacCapabilityInfo::__bf_set_immediateBA((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo), ((((((val) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) as u16));
    final_caps_val = (((((&raw mut (self_caps))) as *mut sSirMacCapabilityInfo)) as *mut u16);
    ((*(rso_config)).rso_lfr3_caps).capability = ((((((((rsn_caps) as i32)) << (((16 as i32)) as u32))) | ((((((*(final_caps_val))) as i32)) & ((65535 as i32)))))) as u32);
    ((*(rso_config)).rso_lfr3_caps).ht_caps_info = (((*((((((&raw mut (((*(mlme_obj)).cfg).ht_caps).ht_cap_info)) as *mut mlme_ht_capabilities_info)) as *mut u16)))) as u32);
    ((*(rso_config)).rso_lfr3_caps).ampdu_param = (((*((((((&raw mut (((*(mlme_obj)).cfg).ht_caps).ampdu_params)) as *mut mlme_ht_param_info)) as *mut u8)))) as u32);
    ((*(rso_config)).rso_lfr3_caps).ht_ext_cap = (((*((((((&raw mut (((*(mlme_obj)).cfg).ht_caps).ext_cap_info)) as *mut mlme_ht_ext_cap_info)) as *mut u16)))) as u32);
    temp_val = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).tx_bf_cap;
    ((*(rso_config)).rso_lfr3_caps).ht_txbf = ((((((temp_val) as i32)) & ((255 as i32)))) as u32);
    temp_val = ((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).as_cap;
    ((*(rso_config)).rso_lfr3_caps).asel_cap = ((((((temp_val) as i32)) & ((255 as i32)))) as u32);
    qdf_mem_zero((((((&raw mut (sta_qos_info))) as *mut sSirMacQosInfoStation)) as *mut core::ffi::c_void), (((1u64)) as u32));
    sSirMacQosInfoStation::__bf_set_maxSpLen((((&raw mut (sta_qos_info))) as *mut sSirMacQosInfoStation), (((*(mlme_obj)).cfg).wmm_params).max_sp_length);
    sSirMacQosInfoStation::__bf_set_moreDataAck((((&raw mut (sta_qos_info))) as *mut sSirMacQosInfoStation), (0 as u8));
    sSirMacQosInfoStation::__bf_set_qack((((&raw mut (sta_qos_info))) as *mut sSirMacQosInfoStation), (0 as u8));
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((19 as i32)) as u32), (((&raw mut (roam_config))) as *mut cm_roam_values_copy));
    uapsd_mask = (((roam_config).uint_value) as u8);
    sSirMacQosInfoStation::__bf_set_acbe_uapsd((((&raw mut (sta_qos_info))) as *mut sSirMacQosInfoStation), ((((((((uapsd_mask) as i32)) & ((8 as i32)))) >> (((3 as i32)) as u32))) as u8));
    sSirMacQosInfoStation::__bf_set_acbk_uapsd((((&raw mut (sta_qos_info))) as *mut sSirMacQosInfoStation), ((((((((uapsd_mask) as i32)) & ((4 as i32)))) >> (((2 as i32)) as u32))) as u8));
    sSirMacQosInfoStation::__bf_set_acvi_uapsd((((&raw mut (sta_qos_info))) as *mut sSirMacQosInfoStation), ((((((((uapsd_mask) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) as u8));
    sSirMacQosInfoStation::__bf_set_acvo_uapsd((((&raw mut (sta_qos_info))) as *mut sSirMacQosInfoStation), ((((((uapsd_mask) as i32)) & ((1 as i32)))) as u8));
    qos_cfg_val = (((((&raw mut (sta_qos_info))) as *mut sSirMacQosInfoStation)) as *mut u8);
    ((*(rso_config)).rso_lfr3_caps).qos_caps = (((((((*(qos_cfg_val))) as i32)) & ((255 as i32)))) as u32);
    if (((*(rso_config)).rso_lfr3_caps).qos_caps) != 0 {
        ((*(rso_config)).rso_lfr3_caps).qos_enabled = (((1 as i32)) as u32);
    }
    ((*(rso_config)).rso_lfr3_caps).wmm_caps = (((4 as i32)) as u32);
    val_len = (((16 as i32)) as u64);
    status = wlan_mlme_get_cfg_str((((((&raw mut ((*(rso_config)).rso_lfr3_caps).mcsset)) as *mut u32)) as *mut u8), (((&raw mut (((*(mlme_obj)).cfg).rates).supported_mcs_set)) as *mut mlme_cfg_str), (((&raw mut (val_len))) as *mut u64));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get CFG_SUPPORTED_MCS_SET\0".as_ptr()) as *const u8), ((b"cm_roam_scan_offload_fill_lfr3_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(rso_config)).rso_11i_info).roam_key_mgmt_offload_enabled = (((*(mlme_obj)).cfg).lfr).lfr3_roaming_offload;
    ((*(rso_config)).rso_11i_info).fw_okc = ((if (((pmkid_modes) & ((((1 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    ((*(rso_config)).rso_11i_info).fw_pmksa_cache = ((if (((pmkid_modes) & ((((2 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if (!(cm_fill_rso_sae_single_pmk_info(vdev, mlme_obj, rso_config))) {
        ((*(rso_config)).rso_11i_info).is_sae_same_pmk = ((0 as i32)) != 0;
        wlan_cm_get_psk_pmk(pdev, vdev_id, (((&raw mut ((*(rso_config)).rso_11i_info).psk_pmk)) as *mut u8), (((&raw mut ((*(rso_config)).rso_11i_info).pmk_len)) as *mut u8));
    }
    ((*(rso_config)).rso_11r_info).enable_ft_im_roaming = (((*(mlme_obj)).cfg).lfr).enable_ft_im_roaming;
    (((*(rso_config)).rso_11r_info).mdid).mdie_present = ((*(rso_cfg)).mdid).mdie_present;
    (((*(rso_config)).rso_11r_info).mdid).mobility_domain = ((*(rso_cfg)).mdid).mobility_domain;
    ((*(rso_config)).rso_11r_info).r0kh_id_length = (((*(mlme_priv)).connect_info).ft_info).r0kh_id_len;
    qdf_mem_copy((((((&raw mut ((*(rso_config)).rso_11r_info).r0kh_id)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(mlme_priv)).connect_info).ft_info).r0kh_id)) as *mut u8)) as *const core::ffi::c_void), (((*(mlme_priv)).connect_info).ft_info).r0kh_id_len);
    wlan_cm_get_psk_pmk(pdev, vdev_id, (((&raw mut ((*(rso_config)).rso_11r_info).psk_pmk)) as *mut u8), (((&raw mut ((*(rso_config)).rso_11r_info).pmk_len)) as *mut u8));
    ((*(rso_config)).rso_11r_info).enable_ft_over_ds = (((*(mlme_obj)).cfg).lfr).enable_ft_over_ds;
    cm_update_rso_adaptive_11r((((&raw mut (*(rso_config)).rso_11r_info)) as *mut wlan_rso_11r_params), rso_cfg);
    cm_update_rso_ese_info(rso_cfg, rso_config);
    uccipher = wlan_crypto_get_param(vdev, (((1 as i32)) as u32));
    authmode = wlan_crypto_get_param(vdev, (0 as u32));
    akm = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    (*(rso_config)).akm = ((cm_crypto_authmode_to_wmi_authmode(authmode, akm, uccipher)) as i32);
    return (0 as u32);
}

// source line 687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_is_change_in_band_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_band_mask: u32) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_concurrency_is_with_different_mac: bool = false;
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if policy_mgr_is_hw_sbs_capable(psoc) {
        return ((1 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_is_change_in_band_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    chan = wlan_vdev_get_active_channel(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    if (!(!(chan).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no active channel\0".as_ptr()) as *const u8), ((b"cm_roam_is_change_in_band_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    sta_concurrency_is_with_different_mac = policy_mgr_concurrent_sta_on_different_mac(psoc);
    if (!(sta_concurrency_is_with_different_mac)) {
        return ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"sta concurrency on different mac, ch freq %d, roam band:%d\0".as_ptr()) as *const u8), (((*(chan)).ch_freq) as i32), roam_band_mask);
    if ((((wlan_reg_freq_to_band((((*(chan)).ch_freq) as u32))) == ((0 as u32)))) && ((!((((((roam_band_mask) as u64)) & ((1 as u64)))) != 0)))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Change in band (2G to 5G/6G) not allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((wlan_reg_freq_to_band((((*(chan)).ch_freq) as u32))) == ((((1 as i32)) as u32)))) || (((wlan_reg_freq_to_band((((*(chan)).ch_freq) as u32))) == ((((2 as i32)) as u32)))))) && ((((!((((((roam_band_mask) as u64)) & ((2 as u64)))) != 0))) && ((!((((((roam_band_mask) as u64)) & ((4 as u64)))) != 0)))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Change in band (5G/6G to 2G) not allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_send_rt_stats_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut param_value: u8) -> u32 {
    let mut req: *mut roam_disable_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_disable_cfg);
    let mut status: u32 = 0 as u32;
    req = ((__qdf_mem_malloc((2u64), ((b"cm_roam_send_rt_stats_config\0".as_ptr()) as *const u8), (((753 as i32)) as u32))) as *mut roam_disable_cfg);
    if (!(!(req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(req)).vdev_id = vdev_id;
    (*(req)).cfg = param_value;
    status = wlan_cm_tgt_send_roam_rt_stats_config(psoc, req);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send roam rt stats config\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_is_vendor_handoff_control_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut ini_flag: bool = false;
    let mut handoff_control_support: bool = false;
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_is_vendor_handoff_control_enable\0".as_ptr()) as *const u8), (((776 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    ini_flag = ((*(mlme_obj)).cfg).connection_roaming_ini_flag;
    handoff_control_support = wlan_mlme_get_vendor_handoff_control_caps(psoc);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"ini flag:%d, fw caps:%d\0".as_ptr()) as *const u8), ((ini_flag) as i32), ((handoff_control_support) as i32));
    if (((((ini_flag) as i32)) != 0) && ((((handoff_control_support) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_reset_vendor_handoff_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_error: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get vdev failed\0".as_ptr()) as *const u8), ((b"cm_roam_reset_vendor_handoff_req\0".as_ptr()) as *const u8));
            return;
        }
        mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
        if (!(!(mlme_priv).is_null())) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"unable to set mlme_priv is NULL\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev: %d Reset vendor handoff req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        (((*(mlme_priv)).cm_roam).vendor_handoff_param).req_in_progress = ((0 as i32)) != 0;
        (((*(mlme_priv)).cm_roam).vendor_handoff_param).vendor_handoff_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: error
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_send_vendor_handoff_param_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut param_id: u32, mut vendor_handoff_context: *mut core::ffi::c_void) -> u32 {
    let mut req: *mut vendor_handoff_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vendor_handoff_cfg);
    let mut status: u32 = 0 as u32;
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_error: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get vdev failed\0".as_ptr()) as *const u8), ((b"cm_roam_send_vendor_handoff_param_req\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
        if (!(!(mlme_priv).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        if (((*(mlme_priv)).cm_roam).vendor_handoff_param).req_in_progress {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vendor handoff request is already in progress\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        } else {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Set vendor handoff req in progress context\0".as_ptr()) as *const u8));
            (((*(mlme_priv)).cm_roam).vendor_handoff_param).req_in_progress = ((1 as i32)) != 0;
            (((*(mlme_priv)).cm_roam).vendor_handoff_param).vendor_handoff_context = vendor_handoff_context;
        }
        req = ((__qdf_mem_malloc((8u64), ((b"cm_roam_send_vendor_handoff_param_req\0".as_ptr()) as *const u8), (((856 as i32)) as u32))) as *mut vendor_handoff_cfg);
        if (!(!(req).is_null())) {
            status = (((2 as i32)) as u32);
            cm_roam_reset_vendor_handoff_req(psoc, vdev_id);
            break '__lbl_error;
        }
        (*(req)).vdev_id = ((vdev_id) as u32);
        (*(req)).param_id = param_id;
        status = wlan_cm_tgt_send_roam_vendor_handoff_config(psoc, req);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send roam rt stats config\0".as_ptr()) as *const u8));
        }
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
    } // label: error
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return status;
    0 as u32
}

// source line 877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_update_vendor_handoff_config(mut psoc: *mut wlan_objmgr_psoc, mut list: *mut roam_vendor_handoff_params) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut cfg_params: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut param_value: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut param_id: u32 = 0 as u32;
    let mut __x: i32 = 0 as i32;
    '__lbl_error: {
        status = (0 as u32);
        vdev_id = (((*(list)).vdev_id) as u8);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_update_vendor_handoff_config\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_update_vendor_handoff_config\0".as_ptr()) as *const u8), (((897 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        cfg_params = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
        __qdf_trace_noop((((104 as i32)) as u32), ((b"received vendor handoff event from FW with num_entries %d\0".as_ptr()) as *const u8), (*(list)).num_entries);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(list)).num_entries))) { break '__kf_loop_1; }
                param_id = ((*((((&raw mut (*(list)).param_info)) as *mut roam_param_info)).wrapping_offset((i) as isize))).param_id;
                param_value = ((*((((&raw mut (*(list)).param_info)) as *mut roam_param_info)).wrapping_offset((i) as isize))).param_value;
                __qdf_trace_noop((((104 as i32)) as u32), ((b"param id:%d, param value:%d\0".as_ptr()) as *const u8), param_id, param_value);
                match ((param_id) as i128) {
                    1 => '__kf_sw_2: {
                        (*(cfg_params)).neighbor_lookup_threshold = (({ let mut __x: i32 = ((param_value) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u8);
                        (*(cfg_params)).next_rssi_threshold = (*(cfg_params)).neighbor_lookup_threshold;
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        (*(cfg_params)).roam_rssi_diff = ((param_value) as u8);
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        (*(cfg_params)).full_roam_scan_period = param_value;
                        break '__kf_sw_2;
                    },
                    4 => '__kf_sw_2: {
                        (*(cfg_params)).empty_scan_refresh_period = ((((param_value).wrapping_mul((((1000 as i32)) as u32)))) as u16);
                        break '__kf_sw_2;
                    },
                    5 => '__kf_sw_2: {
                        (*(cfg_params)).max_chan_scan_time = param_value;
                        break '__kf_sw_2;
                    },
                    6 => '__kf_sw_2: {
                        (*(cfg_params)).passive_max_chan_time = param_value;
                        break '__kf_sw_2;
                    },
                    7 => '__kf_sw_2: {
                        (*(cfg_params)).neighbor_scan_period = param_value;
                        break '__kf_sw_2;
                    },
                    8 => '__kf_sw_2: {
                        (*(cfg_params)).roam_scan_home_away_time = ((param_value) as u16);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid param id\0".as_ptr()) as *const u8));
                        status = (((16 as i32)) as u32);
                        break '__lbl_error;
                    },
                }
            }
        }
    } // label: error
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1000
unsafe extern "C" fn cm_roam_scan_offload_add_fils_params(mut psoc: *mut wlan_objmgr_psoc, mut rso_cfg: *mut wlan_roam_scan_offload_params, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut usr_name_len: u32 = 0 as u32;
    let mut fils_info: *mut wlan_fils_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
    let mut fils_roam_config: *mut wlan_roam_fils_params = (((&raw mut (*(rso_cfg)).fils_roam_config)) as *mut wlan_roam_fils_params);
    fils_info = wlan_cm_get_fils_connection_info(psoc, vdev_id);
    if (!(!(fils_info).is_null())) {
        return (0 as u32);
    }
    if (((((*(fils_info)).key_nai_length) > ((((253 as i32)) as u32)))) || ((((*(fils_info)).r_rk_length) > ((((64 as i32)) as u32))))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fils info len error: keyname nai len(%d) rrk len(%d)\0".as_ptr()) as *const u8), ((b"cm_roam_scan_offload_add_fils_params\0".as_ptr()) as *const u8), (*(fils_info)).key_nai_length, (*(fils_info)).r_rk_length);
        return (((16 as i32)) as u32);
    }
    (*(fils_roam_config)).next_erp_seq_num = (*(fils_info)).erp_sequence_number;
    usr_name_len = qdf_str_copy_all_before_char((((&raw mut (*(fils_info)).keyname_nai)) as *mut u8), (((253u64)) as u32), (((&raw mut (*(fils_roam_config)).username)) as *mut u8), (((16u64)) as u32), (((64 as i32)) as u8));
    if (((*(fils_info)).key_nai_length) <= (usr_name_len)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fils info len error: key nai len %d, user name len %d\0".as_ptr()) as *const u8), ((b"cm_roam_scan_offload_add_fils_params\0".as_ptr()) as *const u8), (*(fils_info)).key_nai_length, usr_name_len);
        return (((4 as i32)) as u32);
    }
    (*(fils_roam_config)).username_length = usr_name_len;
    qdf_mem_copy((((((&raw mut (*(fils_roam_config)).rrk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).r_rk)) as *mut u8)) as *const core::ffi::c_void), (*(fils_info)).r_rk_length);
    (*(fils_roam_config)).rrk_length = (*(fils_info)).r_rk_length;
    (*(fils_roam_config)).realm_len = (((((*(fils_info)).key_nai_length).wrapping_sub((*(fils_roam_config)).username_length))).wrapping_sub((((1 as i32)) as u32)));
    qdf_mem_copy((((((&raw mut (*(fils_roam_config)).realm)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(fils_info)).keyname_nai)) as *mut u8)).wrapping_offset(((*(fils_roam_config)).username_length) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), (*(fils_roam_config)).realm_len);
    (*(rso_cfg)).add_fils_tlv = ((1 as i32)) != 0;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Fils: next_erp_seq_num %d rrk_len %d realm_len:%d\0".as_ptr()) as *const u8), (*(fils_info)).erp_sequence_number, (*(fils_info)).r_rk_length, (*(fils_info)).realm_len);
    if (!((*(fils_info)).is_fils_connection)) {
        return (0 as u32);
    }
    status = wlan_crypto_create_fils_rik((((&raw mut (*(fils_info)).r_rk)) as *mut u8), (((*(fils_info)).r_rk_length) as u8), (((&raw mut (*(fils_info)).rik)) as *mut u8), (((&raw mut (*(fils_info)).rik_length)) as *mut u32));
    qdf_mem_copy((((((&raw mut (*(fils_roam_config)).rik)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).rik)) as *mut u8)) as *const core::ffi::c_void), (*(fils_info)).rik_length);
    (*(fils_roam_config)).rik_length = (*(fils_info)).rik_length;
    (*(fils_roam_config)).fils_ft_len = (*(fils_info)).fils_ft_len;
    qdf_mem_copy((((((&raw mut (*(fils_roam_config)).fils_ft)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_ft)) as *mut u8)) as *const core::ffi::c_void), (((*(fils_info)).fils_ft_len) as u32));
    return status;
}

// source line 1094
unsafe extern "C" fn cm_roam_mawc_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_mawc_params) {
    let mut mawc_enabled: bool = false;
    let mut mawc_roam_enabled: bool = false;
    (*(params)).vdev_id = vdev_id;
    wlan_mlme_get_mawc_enabled(psoc, (((&raw mut (mawc_enabled))) as *mut bool));
    wlan_mlme_get_mawc_roam_enabled(psoc, (((&raw mut (mawc_roam_enabled))) as *mut bool));
    (*(params)).enable = (((((mawc_enabled) as i32)) != 0) && ((((mawc_roam_enabled) as i32)) != 0));
    wlan_mlme_get_mawc_roam_traffic_threshold(psoc, (((&raw mut (*(params)).traffic_load_threshold)) as *mut u32));
    wlan_mlme_get_mawc_roam_ap_rssi_threshold(psoc, (((&raw mut (*(params)).best_ap_rssi_threshold)) as *mut u32));
    wlan_mlme_get_mawc_roam_rssi_high_adjust(psoc, (((&raw mut (*(params)).rssi_stationary_high_adjust)) as *mut u8));
    wlan_mlme_get_mawc_roam_rssi_low_adjust(psoc, (((&raw mut (*(params)).rssi_stationary_low_adjust)) as *mut u8));
}

// source line 1115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_send_disable_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut cfg: u8) -> u32 {
    let mut req: *mut roam_disable_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_disable_cfg);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        req = ((__qdf_mem_malloc((2u64), ((b"cm_roam_send_disable_config\0".as_ptr()) as *const u8), (((1121 as i32)) as u32))) as *mut roam_disable_cfg);
        if (!(!(req).is_null())) {
            return (((2 as i32)) as u32);
        }
        (*(req)).vdev_id = vdev_id;
        (*(req)).cfg = cfg;
        if wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: skip RSO cmd for link vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        status = wlan_cm_tgt_send_roam_disable_config(psoc, vdev_id, req);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send roam disable config\0".as_ptr()) as *const u8));
        }
    } // label: end
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1153
unsafe extern "C" fn cm_roam_init_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut enable: bool) -> u32 {
    if wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: skip RSO cmd for link vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (0 as u32);
    }
    return wlan_cm_tgt_send_roam_offload_init(psoc, vdev_id, enable);
}

// source line 1163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_rso_set_roam_trigger(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut trigger: *mut wlan_roam_triggers) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut reason: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut idle_params: wlan_roam_idle_params = core::mem::zeroed::<wlan_roam_idle_params>();
    let mut send_idle_config: bool = false;
    '__lbl_send_trigger: {
        reason = (((47 as i32)) as u8);
        psoc = wlan_pdev_get_psoc(pdev);
        send_idle_config = ((0 as i32)) != 0;
        if (!(!(psoc).is_null())) {
            return (((4 as i32)) as u32);
        }
        if wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: skip RSO cmd for link vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (0 as u32);
        }
        mlme_set_roam_trigger_bitmap(psoc, (((*(trigger)).vdev_id) as u8), (*(trigger)).trigger_bitmap);
        if ((*(trigger)).trigger_bitmap) != 0 {
            reason = (((46 as i32)) as u8);
        }
        if (((((wlan_is_rso_enabled(pdev, vdev_id)) as i32)) != 0) && (((*(trigger)).trigger_bitmap) != 0)) {
            send_idle_config = ((1 as i32)) != 0;
            cm_roam_triggers(psoc, vdev_id, trigger);
            cm_roam_idle_params(psoc, vdev_id, (((&raw mut (idle_params))) as *mut wlan_roam_idle_params));
            if (!(((((((*(trigger)).trigger_bitmap) as u64)) & ((16384 as u64)))) != 0)) {
                (idle_params).enable = ((0 as i32)) != 0;
            }
            break '__lbl_send_trigger;
        }
        status = cm_roam_state_change(pdev, vdev_id, (((if ((*(trigger)).trigger_bitmap) != 0 { (2 as i32) } else { (0 as i32) })) as u32), reason, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            return status;
        }
    } // label: send_trigger
    status = wlan_cm_tgt_send_roam_triggers(psoc, vdev_id, trigger);
    if (!(send_idle_config)) {
        return status;
    }
    return wlan_cm_tgt_send_idle_params(psoc, vdev_id, (((&raw mut (idle_params))) as *mut wlan_roam_idle_params));
    0 as u32
}

// source line 1215
unsafe extern "C" fn cm_roam_set_roam_reason_better_ap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut set: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    mlme_set_roam_reason_better_ap(vdev, set);
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
}

// source line 1241
unsafe extern "C" fn cm_roam_scan_offload_rssi_thresh(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_offload_scan_rssi_params, mut rso_cfg: *mut rso_config) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut lfr_cfg: *mut wlan_mlme_lfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_lfr_cfg);
    let mut rso_config: *mut rso_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config_params);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_scan_offload_rssi_thresh\0".as_ptr()) as *const u8), (((1250 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    rso_config = (((&raw mut (((*(mlme_obj)).cfg).lfr).rso_user_config)) as *mut rso_config_params);
    lfr_cfg = (((&raw mut ((*(mlme_obj)).cfg).lfr)) as *mut wlan_mlme_lfr_cfg);
    if ((((((*(rso_cfg)).is_aggressive_roaming_mode) as i32)) != 0) && ((!((*(rso_cfg)).roam_control_enable)))) {
        (*(params)).rssi_thresh = (((((((((*(lfr_cfg)).roam_aggre_threshold) as i8)) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()))) as i8);
    } else {
        if ((*(rso_config)).alert_rssi_threshold) != 0 {
            (*(params)).rssi_thresh = (((*(rso_config)).alert_rssi_threshold) as i8);
        } else {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"lookup_threshold:%d\0".as_ptr()) as *const u8), ((((*(rso_cfg)).cfg_param).neighbor_lookup_threshold) as i32));
            (*(params)).rssi_thresh = ((((((((((*(rso_cfg)).cfg_param).neighbor_lookup_threshold) as i8)) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()))) as i8);
        }
    }
    (*(params)).vdev_id = vdev_id;
    (*(params)).rssi_thresh_diff = ((((((((*(rso_cfg)).cfg_param).opportunistic_threshold_diff) as i32)) & ((255 as i32)))) as u8);
    (*(params)).hi_rssi_scan_max_count = ((*(rso_cfg)).cfg_param).hi_rssi_scan_max_count;
    if (*(rso_cfg)).disable_hi_rssi {
        (*(params)).hi_rssi_scan_rssi_delta = (0 as u32);
    } else {
        (*(params)).hi_rssi_scan_rssi_delta = ((*(rso_cfg)).cfg_param).hi_rssi_scan_rssi_delta;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot set high RSSI offset as vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_roam_scan_offload_rssi_thresh\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    } else {
        let mut roam_high_rssi_delta: u8 = wlan_cm_get_roam_scan_high_rssi_offset(psoc);
        if (roam_high_rssi_delta) != 0 {
            let mut op_freq: u32 = 0 as u32;
            (*(params)).hi_rssi_scan_rssi_delta = ((roam_high_rssi_delta) as u32);
            op_freq = wlan_get_operation_chan_freq(vdev);
            if wlan_reg_is_5ghz_ch_freq(op_freq) {
                { let __lp = ((&raw mut (*(params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            }
        }
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    }
    (*(params)).hi_rssi_scan_rssi_ub = ((*(rso_cfg)).cfg_param).hi_rssi_scan_rssi_ub;
    (*(params)).raise_rssi_thresh_5g = (((*(lfr_cfg)).rssi_boost_threshold_5g) as i32);
    (*(params)).dense_rssi_thresh_offset = (((*(lfr_cfg)).roam_dense_rssi_thre_offset) as i32);
    (*(params)).dense_min_aps_cnt = (((*(lfr_cfg)).roam_dense_min_aps) as i32);
    (*(params)).traffic_threshold = (((*(lfr_cfg)).roam_dense_traffic_threshold) as i32);
    if (((((*(rso_cfg)).roam_candidate_count) as i32)) > ((*(params)).dense_min_aps_cnt)) {
        (*(params)).initial_dense_status = (1 as i32);
    }
    (*(params)).bg_scan_bad_rssi_thresh = (((*(lfr_cfg)).roam_bg_scan_bad_rssi_threshold) as i8);
    (*(params)).bg_scan_client_bitmap = (*(lfr_cfg)).roam_bg_scan_client_bitmap;
    (*(params)).roam_bad_rssi_thresh_offset_2g = (((*(lfr_cfg)).roam_bg_scan_bad_rssi_offset_2g) as u8);
    (*(params)).roam_data_rssi_threshold_triggers = (*(lfr_cfg)).roam_data_rssi_threshold_triggers;
    (*(params)).roam_data_rssi_threshold = (*(lfr_cfg)).roam_data_rssi_threshold;
    (*(params)).rx_data_inactivity_time = (*(lfr_cfg)).rx_data_inactivity_time;
    (*(params)).drop_rssi_thresh_5g = (((*(lfr_cfg)).rssi_penalize_threshold_5g) as i32);
    (*(params)).raise_factor_5g = (((*(lfr_cfg)).rssi_boost_factor_5g) as u8);
    (*(params)).drop_factor_5g = (((*(lfr_cfg)).rssi_penalize_factor_5g) as u8);
    (*(params)).max_raise_rssi_5g = (((*(lfr_cfg)).max_rssi_boost_5g) as i32);
    (*(params)).max_drop_rssi_5g = (((*(lfr_cfg)).max_rssi_penalize_5g) as i32);
    if ((*(rso_config)).good_rssi_roam) != 0 {
        (*(params)).good_rssi_threshold = ((((96 as i32)).wrapping_neg()) as u32);
    } else {
        (*(params)).good_rssi_threshold = (0 as u32);
    }
    (*(params)).early_stop_scan_enable = (*(lfr_cfg)).early_stop_scan_enable;
    if (*(params)).early_stop_scan_enable {
        (*(params)).roam_earlystop_thres_min = (((*(lfr_cfg)).early_stop_scan_min_threshold) as i32);
        (*(params)).roam_earlystop_thres_max = (((*(lfr_cfg)).early_stop_scan_max_threshold) as i32);
    }
    (*(params)).rssi_thresh_offset_5g = ((((*(rso_cfg)).cfg_param).rssi_thresh_offset_5g) as i32);
}

// source line 1375
unsafe extern "C" fn cm_roam_scan_offload_scan_period(mut vdev_id: u8, mut params: *mut wlan_roam_scan_period_params, mut rso_cfg: *mut rso_config) {
    let mut cfg_params: *mut rso_cfg_params = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
    (*(params)).vdev_id = ((vdev_id) as u32);
    (*(params)).empty_scan_refresh_period = (((*(cfg_params)).empty_scan_refresh_period) as u32);
    (*(params)).scan_period = (*(params)).empty_scan_refresh_period;
    (*(params)).scan_age = (((((3 as i32)) as u32)).wrapping_mul((*(params)).empty_scan_refresh_period));
    (*(params)).roam_scan_inactivity_time = (*(cfg_params)).roam_scan_inactivity_time;
    (*(params)).roam_inactive_data_packet_count = (*(cfg_params)).roam_inactive_data_packet_count;
    (*(params)).full_scan_period = (*(cfg_params)).full_roam_scan_period;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"full_scan_period:%d, empty_scan_refresh_period:%d\0".as_ptr()) as *const u8), (*(params)).full_scan_period, (*(params)).empty_scan_refresh_period);
}

// source line 1399
unsafe extern "C" fn cm_roam_fill_11w_params(mut vdev: *mut wlan_objmgr_vdev, mut profile: *mut ap_profile) {
    let mut group_mgmt_cipher: u32 = 0 as u32;
    let mut peer_rmf_capable: bool = ((0 as i32)) != 0;
    let mut keymgmt: u32 = 0 as u32;
    let mut rsn_caps: u16 = ((wlan_crypto_get_param(vdev, (((5 as i32)) as u32))) as u16);
    if (((((wlan_crypto_vdev_has_mgmtcipher(vdev, (((6208 as i32)) as u32))) as i32)) != 0) && ((((((rsn_caps) as i32)) & ((128 as i32)))) != 0)) {
        peer_rmf_capable = ((1 as i32)) != 0;
    }
    keymgmt = ((wlan_crypto_get_param(vdev, (((3 as i32)) as u32))) as u32);
    if (((keymgmt) & ((((64 as i32)) as u32)))) != 0 {
        group_mgmt_cipher = (((7 as i32)) as u32);
    } else {
        if (((keymgmt) & ((((2048 as i32)) as u32)))) != 0 {
            group_mgmt_cipher = (((10 as i32)) as u32);
        } else {
            if (((keymgmt) & ((((4096 as i32)) as u32)))) != 0 {
                group_mgmt_cipher = (((15 as i32)) as u32);
            } else {
                group_mgmt_cipher = (0 as u32);
            }
        }
    }
    if peer_rmf_capable {
        (*(profile)).rsn_mcastmgmtcipherset = group_mgmt_cipher;
        { let __lp = ((&raw mut (*(profile)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        (*(profile)).rsn_mcastmgmtcipherset = (0 as u32);
    }
}

// source line 1442
unsafe extern "C" fn cm_update_mlo_score_params(mut req_score_params: *mut scoring_param, mut weight_config: *mut weight_cfg) {
    let mut weight: u32 = 0 as u32;
    (*(req_score_params)).eht_caps_weightage = (*(weight_config)).eht_caps_weightage;
    (*(req_score_params)).mlo_weightage = (0 as u32);
    weight = (((((*(weight_config)).mlo_weightage) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)));
    { let __lp = ((&raw mut (*(req_score_params)).mlo_weightage)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(weight); *__lp = __nv; __nv };
    weight = (((((*(weight_config)).mlo_weightage) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)));
    { let __lp = ((&raw mut (*(req_score_params)).mlo_weightage)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((weight) << (((16 as i32)) as u32))); *__lp = __nv; __nv };
    weight = (((((*(weight_config)).mlo_weightage) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)));
    { let __lp = ((&raw mut (*(req_score_params)).mlo_weightage)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((weight) << (((8 as i32)) as u32))); *__lp = __nv; __nv };
    __qdf_trace_noop((((104 as i32)) as u32), ((b"mlo weightage 0x%x\0".as_ptr()) as *const u8), (*(req_score_params)).mlo_weightage);
}

// source line 1466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_owe_info(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut vdev_id: u8) {
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut owe_info: *mut owe_transition_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut owe_transition_mode_info);
    let mut ie_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie_len: u32 = 0 as u32;
    let mut akm: u32 = 0 as u32;
    let mut owe_transition_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut length: u8 = 0 as u8;
    '__lbl_reset: {
        owe_transition_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_update_owe_info\0".as_ptr()) as *const u8), (((1476 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            return;
        }
        owe_info = (((&raw mut (*(rso_cfg)).owe_info)) as *mut owe_transition_mode_info);
        akm = ((wlan_crypto_get_param(vdev, (((7 as i32)) as u32))) as u32);
        if (!((((akm) & ((((4194304 as i32)) as u32)))) != 0)) {
            break '__lbl_reset;
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"[OWE_TRANSITION]:Update the owe open bss's ssid\0".as_ptr()) as *const u8));
        if (((((!(!((((*(rsp)).connect_ies).bcn_probe_rsp).ptr).is_null()))) || ((!(((((*(rsp)).connect_ies).bcn_probe_rsp).len) != 0))))) || ((((((((*(rsp)).connect_ies).bcn_probe_rsp).len) as u64)) <= ((36 as u64))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"invalid beacon probe rsp len %d\0".as_ptr()) as *const u8), (((*(rsp)).connect_ies).bcn_probe_rsp).len);
            break '__lbl_reset;
        }
        ie_len = (((((((((((*(rsp)).connect_ies).bcn_probe_rsp).len) as u64)).wrapping_sub((24u64)))).wrapping_sub((12 as u64)))) as u32);
        ie_ptr = (((((*(rsp)).connect_ies).bcn_probe_rsp).ptr).wrapping_offset(((24u64)) as isize)).wrapping_offset(((12 as u64)) as isize);
        owe_transition_ie = wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd\x1c\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ((ie_ptr) as *const u8), ((ie_len) as u16));
        if (((!(!(owe_transition_ie).is_null()))) || ((((((*(owe_transition_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) <= ((13 as i32))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"[OWE_TRANSITION]: Invalid owe transition ie\0".as_ptr()) as *const u8));
            break '__lbl_reset;
        }
        (*(owe_info)).is_owe_transition_conn = ((1 as i32)) != 0;
        length = (*((owe_transition_ie).wrapping_offset(((12 as i32)) as isize)));
        if ((((length) as i32)) > ((32 as i32))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"[OWE_TRANSITION] Invalid ssid len %d\0".as_ptr()) as *const u8), ((length) as i32));
            break '__lbl_reset;
        }
        ((*(owe_info)).ssid).length = length;
        qdf_mem_copy((((((&raw mut ((*(owe_info)).ssid).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((owe_transition_ie).wrapping_offset(((13 as i32)) as isize)) as *const core::ffi::c_void), ((((*(owe_info)).ssid).length) as u32));
        __qdf_trace_noop((((104 as i32)) as u32), ((b"[OWE_TRANSITION] open bss ssid: \"%.*s\"\0".as_ptr()) as *const u8), ((((*(owe_info)).ssid).length) as i32), (((&raw mut ((*(owe_info)).ssid).ssid)) as *mut u8));
        return;
    } // label: reset
    if (*(owe_info)).is_owe_transition_conn {
        (*(owe_info)).is_owe_transition_conn = ((0 as i32)) != 0;
    }
    return;
}

// source line 1544
unsafe extern "C" fn cm_update_owe_ap_profile(mut params: *mut ap_profile_params, mut rso_cfg: *mut rso_config) {
    let mut owe_ap_profile: *mut owe_transition_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut owe_transition_mode_info);
    let mut is_owe_transition_conn: bool = false;
    owe_ap_profile = (((&raw mut (*(params)).owe_ap_profile)) as *mut owe_transition_mode_info);
    is_owe_transition_conn = ((*(rso_cfg)).owe_info).is_owe_transition_conn;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"set owe ap profile:%d\0".as_ptr()) as *const u8), ((is_owe_transition_conn) as i32));
    (*(owe_ap_profile)).is_owe_transition_conn = is_owe_transition_conn;
    ((*(owe_ap_profile)).ssid).length = (((*(rso_cfg)).owe_info).ssid).length;
    qdf_mem_copy((((((&raw mut ((*(owe_ap_profile)).ssid).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(rso_cfg)).owe_info).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), (((((*(rso_cfg)).owe_info).ssid).length) as u32));
}

// source line 1559
unsafe extern "C" fn cm_update_score_params(mut psoc: *mut wlan_objmgr_psoc, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut req_score_params: *mut scoring_param, mut rso_cfg: *mut rso_config) {
    let mut roam_score_params: *mut wlan_mlme_roam_scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_roam_scoring_cfg);
    let mut weight_config: *mut weight_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weight_cfg);
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut score_config: *mut scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scoring_cfg);
    let mut dual_sta_policy: *mut dual_sta_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dual_sta_policy);
    let mut mcc_to_scc_switch: u32 = 0 as u32;
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    dual_sta_policy = (((&raw mut (((*(mlme_obj)).cfg).gen).dual_sta_policy)) as *mut dual_sta_policy);
    score_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg);
    roam_score_params = (((&raw mut ((*(mlme_obj)).cfg).roam_scoring)) as *mut wlan_mlme_roam_scoring_cfg);
    weight_config = (((&raw mut (*(score_config)).weight_config)) as *mut weight_cfg);
    if (!(((*(rso_cfg)).cfg_param).enable_scoring_for_roam)) {
        (*(req_score_params)).disable_bitmap = (4294967295 as u32);
    }
    (*(req_score_params)).rssi_weightage = (((*(weight_config)).rssi_weightage) as i32);
    (*(req_score_params)).ht_weightage = (((*(weight_config)).ht_caps_weightage) as i32);
    (*(req_score_params)).vht_weightage = (((*(weight_config)).vht_caps_weightage) as i32);
    (*(req_score_params)).he_weightage = (((*(weight_config)).he_caps_weightage) as i32);
    (*(req_score_params)).bw_weightage = (((*(weight_config)).chan_width_weightage) as i32);
    (*(req_score_params)).band_weightage = (((*(weight_config)).chan_band_weightage) as i32);
    (*(req_score_params)).nss_weightage = (((*(weight_config)).nss_weightage) as i32);
    (*(req_score_params)).security_weightage = (((*(weight_config)).security_weightage) as i32);
    (*(req_score_params)).esp_qbss_weightage = (((*(weight_config)).channel_congestion_weightage) as i32);
    (*(req_score_params)).beamforming_weightage = (((*(weight_config)).beamforming_cap_weightage) as i32);
    if (((((policy_mgr_is_pcl_weightage_required(psoc)) as i32)) != 0) && ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0)) {
        (*(req_score_params)).pcl_weightage = (((*(weight_config)).pcl_weightage) as i32);
    } else {
        (*(req_score_params)).pcl_weightage = (0 as i32);
    }
    (*(req_score_params)).oce_wan_weightage = (((*(weight_config)).oce_wan_weightage) as i32);
    (*(req_score_params)).oce_ap_tx_pwr_weightage = (((*(weight_config)).oce_ap_tx_pwr_weightage) as u32);
    (*(req_score_params)).oce_subnet_id_weightage = (((*(weight_config)).oce_subnet_id_weightage) as u32);
    (*(req_score_params)).sae_pk_ap_weightage = (((*(weight_config)).sae_pk_ap_weightage) as u32);
    mcc_to_scc_switch = policy_mgr_get_mcc_to_scc_switch_mode(psoc);
    if (((((!(policy_mgr_is_hw_dbs_capable(psoc)))) && ((!((scoring_cfg::__bf_get_vendor_roam_score_algorithm(((score_config) as *const scoring_cfg))) != 0))))) && (((mcc_to_scc_switch) == ((((6 as i32)) as u32))))) {
        (*(req_score_params)).sta_sap_mcc_weightage = (((*(weight_config)).sta_sap_mcc_weightage) as u32);
    } else {
        (*(req_score_params)).sta_sap_mcc_weightage = (0 as u32);
    }
    cm_update_mlo_score_params(req_score_params, weight_config);
    (*(req_score_params)).bw_index_score = (*((((&raw mut (*(score_config)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(req_score_params)).band_index_score = (*(score_config)).band_weight_per_index;
    (*(req_score_params)).nss_index_score = (*((((&raw mut (*(score_config)).nss_weight_per_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(req_score_params)).security_index_score = (*(score_config)).security_weight_per_index;
    (*(req_score_params)).vendor_roam_score_algorithm = ((scoring_cfg::__bf_get_vendor_roam_score_algorithm(((score_config) as *const scoring_cfg))) as u32);
    (*(req_score_params)).roam_trigger_bitmap = (*(roam_score_params)).roam_trigger_bitmap;
    qdf_mem_copy((((((&raw mut (*(req_score_params)).rssi_scoring)) as *mut rssi_config_score)) as *mut core::ffi::c_void), (((((&raw mut (*(score_config)).rssi_score)) as *mut rssi_config_score)) as *const core::ffi::c_void), (((9u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(req_score_params)).esp_qbss_scoring)) as *mut per_slot_score)) as *mut core::ffi::c_void), (((((&raw mut (*(score_config)).esp_qbss_scoring)) as *mut per_slot_score)) as *const core::ffi::c_void), (((20u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(req_score_params)).oce_wan_scoring)) as *mut per_slot_score)) as *mut core::ffi::c_void), (((((&raw mut (*(score_config)).oce_wan_scoring)) as *mut per_slot_score)) as *const core::ffi::c_void), (((20u64)) as u32));
    if ((((((*(rso_cfg)).is_aggressive_roaming_mode) as i32)) != 0) && ((!((*(rso_cfg)).roam_control_enable)))) {
        (*(req_score_params)).roam_score_delta = (*(roam_score_params)).roam_aggre_score_delta;
        (*(req_score_params)).cand_min_roam_score_delta = (*(roam_score_params)).aggre_min_roam_score_delta;
    } else {
        (*(req_score_params)).roam_score_delta = (*(roam_score_params)).roam_score_delta;
        (*(req_score_params)).cand_min_roam_score_delta = (*(roam_score_params)).min_roam_score_delta;
    }
}

// source line 1675
unsafe extern "C" fn cm_crpto_cipher_wmi_cipher(mut cipherset: i32) -> u32 {
    if (((!((cipherset) != 0))) || (((cipherset) < ((0 as i32))))) {
        return (0 as u32);
    }
    if (((((cipherset) & ((512 as i32)))) != 0) || ((((cipherset) & ((1024 as i32)))) != 0)) {
        return (((9 as i32)) as u32);
    }
    if (((((((cipherset) & ((8 as i32)))) != 0) || ((((cipherset) & ((4 as i32)))) != 0))) || ((((cipherset) & ((128 as i32)))) != 0)) {
        return (((4 as i32)) as u32);
    }
    if (((cipherset) & ((2 as i32)))) != 0 {
        return (((2 as i32)) as u32);
    }
    if (((((cipherset) & ((64 as i32)))) != 0) || ((((cipherset) & ((256 as i32)))) != 0)) {
        return (((7 as i32)) as u32);
    }
    if (((((cipherset) & ((8192 as i32)))) != 0) || ((((cipherset) & ((16 as i32)))) != 0)) {
        return (((5 as i32)) as u32);
    }
    if (((((cipherset) & ((2048 as i32)))) != 0) || ((((cipherset) & ((4096 as i32)))) != 0)) {
        return (((10 as i32)) as u32);
    }
    if (((((((cipherset) & ((1 as i32)))) != 0) || ((((cipherset) & ((32768 as i32)))) != 0))) || ((((cipherset) & ((65536 as i32)))) != 0)) {
        return (((1 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1707
unsafe extern "C" fn cm_get_rsn_wmi_auth_type(mut akm: i32) -> u32 {
    if (((akm) & ((2097152 as i32)))) != 0 {
        return (((26 as i32)) as u32);
    } else {
        if (((akm) & ((1048576 as i32)))) != 0 {
            return (((25 as i32)) as u32);
        } else {
            if (((akm) & ((524288 as i32)))) != 0 {
                return (((20 as i32)) as u32);
            } else {
                if (((akm) & ((262144 as i32)))) != 0 {
                    return (((19 as i32)) as u32);
                } else {
                    if (((akm) & ((268435456 as i32)))) != 0 {
                        return (((32 as i32)) as u32);
                    } else {
                        if (((akm) & ((134217728 as i32)))) != 0 {
                            return (((31 as i32)) as u32);
                        } else {
                            if (((akm) & ((2048 as i32)))) != 0 {
                                return (((23 as i32)) as u32);
                            } else {
                                if (((akm) & ((1024 as i32)))) != 0 {
                                    return (((27 as i32)) as u32);
                                } else {
                                    if (((akm) & ((4194304 as i32)))) != 0 {
                                        return (((28 as i32)) as u32);
                                    } else {
                                        if (((akm) & ((32 as i32)))) != 0 {
                                            return (((13 as i32)) as u32);
                                        } else {
                                            if (((akm) & ((64 as i32)))) != 0 {
                                                return (((14 as i32)) as u32);
                                            } else {
                                                if (((akm) & ((1 as i32)))) != 0 {
                                                    return (((6 as i32)) as u32);
                                                } else {
                                                    if (((akm) & ((2 as i32)))) != 0 {
                                                        return (((11 as i32)) as u32);
                                                    } else {
                                                        if (((akm) & ((16384 as i32)))) != 0 {
                                                            return (((18 as i32)) as u32);
                                                        } else {
                                                            if (((akm) & ((256 as i32)))) != 0 {
                                                                return (((15 as i32)) as u32);
                                                            } else {
                                                                if (((akm) & ((128 as i32)))) != 0 {
                                                                    return (((16 as i32)) as u32);
                                                                } else {
                                                                    if (((akm) & ((65536 as i32)))) != 0 {
                                                                        return (((21 as i32)) as u32);
                                                                    } else {
                                                                        if (((akm) & ((131072 as i32)))) != 0 {
                                                                            return (((22 as i32)) as u32);
                                                                        } else {
                                                                            if (((akm) & ((16777216 as i32)))) != 0 {
                                                                                return (((24 as i32)) as u32);
                                                                            } else {
                                                                                return (0 as u32);
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    0 as u32
}

// source line 1752
unsafe extern "C" fn cm_get_wpa_wmi_auth_type(mut akm: i32) -> u32 {
    if (((akm) & ((1 as i32)))) != 0 {
        return (((5 as i32)) as u32);
    } else {
        if (((akm) & ((2 as i32)))) != 0 {
            return (((10 as i32)) as u32);
        } else {
            if (((akm) & ((16384 as i32)))) != 0 {
                return (((17 as i32)) as u32);
            } else {
                return (0 as u32);
            }
        }
    }
    0 as u32
}

// source line 1765
unsafe extern "C" fn cm_get_wapi_wmi_auth_type(mut akm: i32) -> u32 {
    if (((akm) & ((8192 as i32)))) != 0 {
        return (((8 as i32)) as u32);
    } else {
        if (((akm) & ((4096 as i32)))) != 0 {
            return (((12 as i32)) as u32);
        } else {
            return (0 as u32);
        }
    }
    0 as u32
}

// source line 1776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_crypto_authmode_to_wmi_authmode(mut authmodeset: i32, mut akm: i32, mut ucastcipherset: i32) -> u32 {
    if (((!((authmodeset) != 0))) || (((authmodeset) < ((0 as i32))))) {
        return (((1 as i32)) as u32);
    }
    if (((authmodeset) & ((2 as i32)))) != 0 {
        return (((1 as i32)) as u32);
    }
    if (((((authmodeset) & ((16 as i32)))) != 0) || ((((authmodeset) & ((1 as i32)))) != 0)) {
        if (((((((((((((((((((ucastcipherset) & ((1 as i32)))) != 0) || ((((ucastcipherset) & ((32768 as i32)))) != 0))) || ((((ucastcipherset) & ((65536 as i32)))) != 0))) || ((((ucastcipherset) & ((2 as i32)))) != 0))) || ((((ucastcipherset) & ((512 as i32)))) != 0))) || ((((ucastcipherset) & ((1024 as i32)))) != 0))) || ((((ucastcipherset) & ((8 as i32)))) != 0))) || ((((ucastcipherset) & ((4 as i32)))) != 0))) || ((((ucastcipherset) & ((128 as i32)))) != 0)) {
            return (((1 as i32)) as u32);
        } else {
            return (0 as u32);
        }
    }
    if (((authmodeset) & ((4 as i32)))) != 0 {
        return (((2 as i32)) as u32);
    }
    if (((((((((((authmodeset) & ((8 as i32)))) != 0) || ((((authmodeset) & ((64 as i32)))) != 0))) || ((((authmodeset) & ((128 as i32)))) != 0))) || ((((authmodeset) & ((512 as i32)))) != 0))) || ((((authmodeset) & ((1024 as i32)))) != 0)) {
        return cm_get_rsn_wmi_auth_type(akm);
    }
    if (((authmodeset) & ((32 as i32)))) != 0 {
        return cm_get_wpa_wmi_auth_type(akm);
    }
    if (((authmodeset) & ((256 as i32)))) != 0 {
        return cm_get_wapi_wmi_auth_type(akm);
    }
    return (((1 as i32)) as u32);
}

// source line 1827
unsafe extern "C" fn cm_update_crypto_params(mut vdev: *mut wlan_objmgr_vdev, mut profile: *mut ap_profile) {
    let mut keymgmt: i32 = 0 as i32;
    let mut connected_akm: i32 = 0 as i32;
    let mut authmode: i32 = 0 as i32;
    let mut uccipher: i32 = 0 as i32;
    let mut mccipher: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut num_allowed_authmode: i32 = (0 as i32);
    let mut rso_cfg: *mut rso_config = wlan_cm_get_rso_config_fl(vdev, ((b"cm_update_crypto_params\0".as_ptr()) as *const u8), (((1835 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return;
    }
    uccipher = wlan_crypto_get_param(vdev, (((1 as i32)) as u32));
    (*(profile)).rsn_ucastcipherset = cm_crpto_cipher_wmi_cipher(uccipher);
    mccipher = wlan_crypto_get_param(vdev, (((2 as i32)) as u32));
    (*(profile)).rsn_mcastcipherset = cm_crpto_cipher_wmi_cipher(mccipher);
    cm_roam_fill_11w_params(vdev, profile);
    authmode = wlan_crypto_get_param(vdev, (0 as u32));
    connected_akm = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    (*(profile)).rsn_authmode = cm_crypto_authmode_to_wmi_authmode(authmode, connected_akm, uccipher);
    keymgmt = ((((*(rso_cfg)).orig_sec_info).key_mgmt) as i32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((29 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((keymgmt) & ((((1 as i32)) << ((i) as u32))))) != 0) && (((num_allowed_authmode) < ((11 as i32))))) {
                (*((((&raw mut (*(profile)).allowed_authmode)) as *mut u32)).wrapping_offset(({ let __old = num_allowed_authmode; let __nv = (__old).wrapping_add(1); num_allowed_authmode = __nv; __old }) as isize)) = cm_crypto_authmode_to_wmi_authmode(authmode, ((keymgmt) & ((((1 as i32)) << ((i) as u32)))), uccipher);
            }
        }
    }
    (*(profile)).num_allowed_authmode = ((num_allowed_authmode) as u32);
}

// source line 1890
unsafe extern "C" fn cm_roam_scan_offload_ap_profile(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config, mut params: *mut ap_profile_params) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut profile: *mut ap_profile = (((&raw mut (*(params)).profile)) as *mut ap_profile);
    let mut i: u8 = 0 as u8;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_scan_offload_ap_profile\0".as_ptr()) as *const u8), (((1900 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (*(params)).vdev_id = vdev_id;
    wlan_vdev_mlme_get_ssid(vdev, (((&raw mut ((*(profile)).ssid).ssid)) as *mut u8), (((&raw mut ((*(profile)).ssid).length)) as *mut u8));
    cm_update_crypto_params(vdev, profile);
    (*(profile)).rssi_threshold = ((((*(rso_cfg)).cfg_param).roam_rssi_diff) as u32);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"profile->rssi_threshold:%d\0".as_ptr()) as *const u8), (*(profile)).rssi_threshold);
    (*(profile)).bg_rssi_threshold = ((*(rso_cfg)).cfg_param).bg_rssi_threshold;
    if (((((*(mlme_obj)).cfg).lfr).rso_user_config).rssi_diff) != 0 {
        (*(profile)).rssi_threshold = ((((((*(mlme_obj)).cfg).lfr).rso_user_config).rssi_diff) as u32);
    }
    (*(profile)).rssi_abs_thresh = (((*(mlme_obj)).cfg).lfr).roam_rssi_abs_threshold;
    if ((*(rso_cfg)).owe_info).is_owe_transition_conn {
        cm_update_owe_ap_profile(params, rso_cfg);
    }
    cm_update_score_params(psoc, mlme_obj, (((&raw mut (*(params)).param)) as *mut scoring_param), rso_cfg);
    (*((((&raw mut (*(params)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(mlme_obj)).cfg).trig_min_rssi)) as *mut roam_trigger_min_rssi)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (*(params)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(mlme_obj)).cfg).trig_min_rssi)) as *mut roam_trigger_min_rssi)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (*(params)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(mlme_obj)).cfg).trig_min_rssi)) as *mut roam_trigger_min_rssi)).wrapping_offset(((2 as i32)) as isize));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((20 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(params)).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(mlme_obj)).cfg).trig_score_delta)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize));
        }
    }
}

// source line 1942
unsafe extern "C" fn cm_check_band_freq_match(mut band: u32, mut freq: u32) -> bool {
    if ((band) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    }
    if ((((band) == ((((1 as i32)) as u32)))) && ((((wlan_reg_is_24ghz_ch_freq(freq)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    if ((((band) == ((((2 as i32)) as u32)))) && ((((wlan_reg_is_5ghz_ch_freq(freq)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    if wlan_reg_is_6ghz_chan_freq(((freq) as u16)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1974
unsafe extern "C" fn cm_is_dfs_unsafe_extra_band_chan(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut freq: u32, mut band: u32) -> bool {
    let mut unsafe_chan: [u16; 102] = core::mem::zeroed::<[u16; 102]>();
    let mut unsafe_chan_cnt: u16 = (0 as u16);
    let mut cnt: u16 = (0 as u16);
    let mut is_unsafe_chan: bool = false;
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"cm_is_dfs_unsafe_extra_band_chan\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    let mut roam_policy: *mut rso_roam_policy_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_roam_policy_params);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(qdf_ctx).is_null())) {
        return ((1 as i32)) != 0;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return ((1 as i32)) != 0;
    }
    roam_policy = (((&raw mut ((((*(mlme_obj)).cfg).lfr).rso_user_config).policy_params)) as *mut rso_roam_policy_params);
    if (((((((((*(mlme_obj)).cfg).lfr).roaming_dfs_channel) == ((0 as u32)))) || ((((*(roam_policy)).dfs_mode) == ((((2 as i32)) as u32)))))) && ((((wlan_reg_is_dfs_for_freq(pdev, freq)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    pld_get_wlan_unsafe_channel((*(qdf_ctx)).dev, (((&raw mut (unsafe_chan))) as *mut u16), (((&raw mut (unsafe_chan_cnt))) as *mut u16), (((204u64)) as u16));
    if ((((((*(roam_policy)).skip_unsafe_channels) as i32)) != 0) && ((((unsafe_chan_cnt) as i32)) != 0)) {
        is_unsafe_chan = ((0 as i32)) != 0;
        {
            cnt = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                if !(((((cnt) as i32)) < (((unsafe_chan_cnt) as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (unsafe_chan))) as *mut u16)).wrapping_offset((cnt) as isize))) as u32)) == (freq)) {
                    is_unsafe_chan = ((1 as i32)) != 0;
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"ignoring unsafe channel freq %d\0".as_ptr()) as *const u8), freq);
                    return ((1 as i32)) != 0;
                }
            }
        }
    }
    if (!(cm_check_band_freq_match(band, freq))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"ignoring non-intra band freq %d\0".as_ptr()) as *const u8), freq);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2034
unsafe extern "C" fn cm_populate_roam_chan_list(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut dst: *mut wlan_roam_scan_channel_list, mut src: *mut rso_chan_info) -> u32 {
    let mut band: u32 = 0 as u32;
    let mut band_cap: u32 = 0 as u32;
    let mut i: u8 = (0 as u8);
    let mut num_channels: u8 = (0 as u8);
    let mut freq_lst: *mut u32 = (*(src)).freq_list;
    band_cap = (((*(mlme_obj)).cfg).gen).band_capability;
    if (!((band_cap) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid band_cap(%d), roam scan offload req aborted\0".as_ptr()) as *const u8), ((b"cm_populate_roam_chan_list\0".as_ptr()) as *const u8), band_cap);
        return (((16 as i32)) as u32);
    }
    band = wlan_reg_band_bitmap_to_band_info(band_cap);
    num_channels = (*(dst)).chan_count;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(src)).num_chan) as i32)))) { break '__kf_loop_1; }
            if wlan_is_channel_present_in_list((((&raw mut (*(dst)).chan_freq_list)) as *mut u32), ((num_channels) as u32), (*(freq_lst))) {
                { let __old = freq_lst; let __nv = (__old).wrapping_offset(1); freq_lst = __nv; __old };
                continue '__kf_loop_1;
            }
            if cm_is_dfs_unsafe_extra_band_chan(vdev, mlme_obj, (*(freq_lst)), band) {
                { let __old = freq_lst; let __nv = (__old).wrapping_offset(1); freq_lst = __nv; __old };
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(dst)).chan_freq_list)) as *mut u32)).wrapping_offset(({ let __old = num_channels; let __nv = (__old).wrapping_add(1); num_channels = __nv; __old }) as isize)) = (*(freq_lst));
            { let __old = freq_lst; let __nv = (__old).wrapping_offset(1); freq_lst = __nv; __old };
        }
    }
    (*(dst)).chan_count = num_channels;
    return (0 as u32);
}

// source line 2078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_tried_candidate_freq_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut connect_rsp: *mut wlan_cm_connect_resp) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut tried_freq_list: *mut wlan_chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_chan_list);
    let mut band: u32 = 0 as u32;
    let mut band_cap: u32 = 0 as u32;
    if (((!(((*(connect_rsp)).freq) != 0))) || ((((((((*(connect_rsp)).reason) != ((((6 as i32)) as u32)))) && ((((*(connect_rsp)).reason) != ((((8 as i32)) as u32)))))) && ((((*(connect_rsp)).reason) != ((((10 as i32)) as u32))))))) {
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_update_tried_candidate_freq_list\0".as_ptr()) as *const u8), (((2093 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    band_cap = (((*(mlme_obj)).cfg).gen).band_capability;
    if (!((band_cap) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d Invalid band_cap(%d)\0".as_ptr()) as *const u8), ((b"cm_update_tried_candidate_freq_list\0".as_ptr()) as *const u8), (((*(connect_rsp)).vdev_id) as i32), band_cap);
        return;
    }
    band = wlan_reg_band_bitmap_to_band_info(band_cap);
    if cm_is_dfs_unsafe_extra_band_chan(vdev, mlme_obj, (*(connect_rsp)).freq, band) {
        return;
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_update_tried_candidate_freq_list\0".as_ptr()) as *const u8), (((2109 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return;
    }
    tried_freq_list = (((&raw mut (*(rso_cfg)).tried_candidate_freq_list)) as *mut wlan_chan_list);
    if (((((*(tried_freq_list)).num_chan) as i32)) >= ((100 as i32))) {
        return;
    }
    if wlan_is_channel_present_in_list((((&raw mut (*(tried_freq_list)).freq_list)) as *mut u32), (((*(tried_freq_list)).num_chan) as u32), (*(connect_rsp)).freq) {
        return;
    }
    (*((((&raw mut (*(tried_freq_list)).freq_list)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(tried_freq_list)).num_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(connect_rsp)).freq;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev: %d added freq:%d, total num freq %d\0".as_ptr()) as *const u8), (((*(connect_rsp)).vdev_id) as i32), (*(connect_rsp)).freq, (((*(tried_freq_list)).num_chan) as i32));
}

// source line 2132
unsafe extern "C" fn cm_fetch_ch_lst_from_ini(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut chan_info: *mut wlan_roam_scan_channel_list, mut specific_chan_info: *mut rso_chan_info) -> u32 {
    let mut status: u32 = cm_populate_roam_chan_list(vdev, mlme_obj, chan_info, specific_chan_info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy channels to roam list\0".as_ptr()) as *const u8), ((b"cm_fetch_ch_lst_from_ini\0".as_ptr()) as *const u8));
        return status;
    }
    (*(chan_info)).chan_cache_type = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 2151
unsafe extern "C" fn cm_fetch_ch_lst_from_occupied_lst(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut rso_cfg: *mut rso_config, mut chan_info: *mut wlan_roam_scan_channel_list, mut reason: u8) {
    let mut i: u8 = (0 as u8);
    let mut num_channels: u8 = (0 as u8);
    let mut op_freq: u32 = 0 as u32;
    let mut band: u32 = (0 as u32);
    let mut occupied_channels: *mut wlan_chan_list = (((&raw mut (*(rso_cfg)).occupied_chan_lst)) as *mut wlan_chan_list);
    op_freq = wlan_get_operation_chan_freq(vdev);
    if (((*(mlme_obj)).cfg).lfr).roam_intra_band {
        if wlan_reg_is_5ghz_ch_freq(op_freq) {
            band = (((2 as i32)) as u32);
        } else {
            if wlan_reg_is_24ghz_ch_freq(op_freq) {
                band = (((1 as i32)) as u32);
            } else {
                band = (((3 as i32)) as u32);
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < ((((*(occupied_channels)).num_chan) as i32)))) && ((((((*(occupied_channels)).num_chan) as i32)) < ((100 as i32)))))) { break '__kf_loop_1; }
            if cm_is_dfs_unsafe_extra_band_chan(vdev, mlme_obj, (*((((&raw mut (*(occupied_channels)).freq_list)) as *mut u32)).wrapping_offset((i) as isize)), band) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(chan_info)).chan_freq_list)) as *mut u32)).wrapping_offset(({ let __old = num_channels; let __nv = (__old).wrapping_add(1); num_channels = __nv; __old }) as isize)) = (*((((&raw mut (*(occupied_channels)).freq_list)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    (*(chan_info)).chan_count = num_channels;
    (*(chan_info)).chan_cache_type = (((2 as i32)) as u8);
}

// source line 2198
unsafe extern "C" fn cm_add_ch_lst_from_roam_scan_list(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut chan_info: *mut wlan_roam_scan_channel_list, mut rso_cfg: *mut rso_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pref_chan_info: *mut rso_chan_info = (((&raw mut ((*(rso_cfg)).cfg_param).pref_chan_info)) as *mut rso_chan_info);
    if (!(((*(pref_chan_info)).num_chan) != 0)) {
        return (0 as u32);
    }
    status = cm_populate_roam_chan_list(vdev, mlme_obj, chan_info, pref_chan_info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy channels to roam list\0".as_ptr()) as *const u8), ((b"cm_add_ch_lst_from_roam_scan_list\0".as_ptr()) as *const u8));
        return status;
    }
    cm_dump_freq_list(pref_chan_info);
    (*(chan_info)).chan_cache_type = (((2 as i32)) as u8);
    return (0 as u32);
}

// source line 2224
unsafe extern "C" fn cm_fetch_ch_lst_from_received_list(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut rso_cfg: *mut rso_config, mut chan_info: *mut wlan_roam_scan_channel_list) {
    let mut i: u8 = (0 as u8);
    let mut num_channels: u8 = (0 as u8);
    let mut freq_lst: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut band: u32 = (0 as u32);
    let mut curr_ch_lst_info: *mut rso_chan_info = (((&raw mut (*(rso_cfg)).roam_scan_freq_lst)) as *mut rso_chan_info);
    if (((((*(curr_ch_lst_info)).num_chan) as i32)) == ((0 as i32))) {
        return;
    }
    freq_lst = (*(curr_ch_lst_info)).freq_list;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(curr_ch_lst_info)).num_chan) as i32)))) { break '__kf_loop_1; }
            if cm_is_dfs_unsafe_extra_band_chan(vdev, mlme_obj, (*(freq_lst).wrapping_offset((i) as isize)), band) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(chan_info)).chan_freq_list)) as *mut u32)).wrapping_offset(({ let __old = num_channels; let __nv = (__old).wrapping_add(1); num_channels = __nv; __old }) as isize)) = (*(freq_lst).wrapping_offset((i) as isize));
        }
    }
    (*(chan_info)).chan_count = num_channels;
    (*(chan_info)).chan_cache_type = (((2 as i32)) as u8);
}

// source line 2250
#[inline(always)]
unsafe extern "C" fn cm_is_ese_assoc(mut rso_cfg: *mut rso_config) -> bool {
    return (*(rso_cfg)).is_ese_assoc;
}

// source line 2254
unsafe extern "C" fn cm_esr_populate_version_ie(mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut rso_mode_cfg: *mut wlan_roam_scan_offload_params) {
    static ese_ie: [u8; 5] = unsafe { { let mut __init: [u8; 5] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((64 as i32)) as u8);
__init[2] = (((150 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init } };
    if (((*(mlme_obj)).cfg).lfr).ese_enabled {
        wlan_cm_append_assoc_ies(rso_mode_cfg, (((221 as i32)) as u8), (((5u64)) as u8), (((&raw const (ese_ie))) as *const u8));
    }
}

// source line 2294
unsafe extern "C" fn cm_fetch_valid_ch_lst(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut chan_info: *mut wlan_roam_scan_channel_list) -> u32 {
    let mut ch_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u8 = (0 as u8);
    let mut num_channels: u8 = (0 as u8);
    let mut band: u32 = (0 as u32);
    let mut op_freq: u32 = wlan_get_operation_chan_freq(vdev);
    if (((*(mlme_obj)).cfg).lfr).roam_intra_band {
        if wlan_reg_is_5ghz_ch_freq(op_freq) {
            band = (((2 as i32)) as u32);
        } else {
            if wlan_reg_is_24ghz_ch_freq(op_freq) {
                band = (((1 as i32)) as u32);
            } else {
                band = (((3 as i32)) as u32);
            }
        }
    }
    ch_freq_list = (((&raw mut (((*(mlme_obj)).cfg).reg).valid_channel_freq_list)) as *mut u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((((*(mlme_obj)).cfg).reg).valid_channel_list_num))) { break '__kf_loop_1; }
            if wlan_reg_is_dsrc_freq((*(ch_freq_list).wrapping_offset((i) as isize))) {
                continue '__kf_loop_1;
            }
            if cm_is_dfs_unsafe_extra_band_chan(vdev, mlme_obj, (*(ch_freq_list).wrapping_offset((i) as isize)), band) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(chan_info)).chan_freq_list)) as *mut u32)).wrapping_offset(({ let __old = num_channels; let __nv = (__old).wrapping_add(1); num_channels = __nv; __old }) as isize)) = (*(ch_freq_list).wrapping_offset((i) as isize));
        }
    }
    (*(chan_info)).chan_count = num_channels;
    (*(chan_info)).chan_cache_type = (((2 as i32)) as u8);
    return (0 as u32);
}

// source line 2330
unsafe extern "C" fn cm_update_rso_freq_list(mut rso_cfg: *mut rso_config, mut chan_info: *mut wlan_roam_scan_channel_list) {
    let mut tried_freq_list: *mut wlan_chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_chan_list);
    let mut i: u8 = 0 as u8;
    tried_freq_list = (((&raw mut (*(rso_cfg)).tried_candidate_freq_list)) as *mut wlan_chan_list);
    if (!(((*(tried_freq_list)).num_chan) != 0)) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < ((((*(tried_freq_list)).num_chan) as i32)))) && ((((((*(chan_info)).chan_count) as i32)) < ((100 as i32)))))) { break '__kf_loop_1; }
            if wlan_is_channel_present_in_list((((&raw mut (*(chan_info)).chan_freq_list)) as *mut u32), (((*(chan_info)).chan_count) as u32), (*((((&raw mut (*(tried_freq_list)).freq_list)) as *mut u32)).wrapping_offset((i) as isize))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(chan_info)).chan_freq_list)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(chan_info)).chan_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (*(tried_freq_list)).freq_list)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
}

// source line 2353
unsafe extern "C" fn cm_update_rso_freq_list_from_partner_link(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut chan_info: *mut wlan_roam_scan_channel_list) {
    let mut mlo_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = (0 as u8);
    let mut chan_freq: u32 = 0 as u32;
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return;
    }
    mlo_link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; { let __old = mlo_link_info; let __nv = (__old).wrapping_offset(1); mlo_link_info = __nv; __old } }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((((qdf_is_macaddr_zero((((((&raw mut (*(mlo_link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((((((*(mlo_link_info)).link_id) as i32)) == ((255 as i32))))) {
                continue '__kf_loop_1;
            }
            chan_freq = (((*((*(mlo_link_info)).link_chan_info)).ch_freq) as u32);
            if wlan_is_channel_present_in_list((((&raw mut (*(chan_info)).chan_freq_list)) as *mut u32), (((*(chan_info)).chan_count) as u32), chan_freq) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(chan_info)).chan_freq_list)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(chan_info)).chan_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = chan_freq;
            __qdf_trace_noop((((104 as i32)) as u32), ((b"link_id: %d added freq:%d \0".as_ptr()) as *const u8), (((*(mlo_link_info)).link_id) as i32), (((*((*(mlo_link_info)).link_chan_info)).ch_freq) as i32));
        }
    }
}

// source line 2393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fill_rso_channel_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config, mut chan_info: *mut wlan_roam_scan_channel_list, mut reason: u8) {
    let mut status: u32 = 0 as u32;
    let mut ch_cache_str: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut specific_chan_info: *mut rso_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_chan_info);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_fill_rso_channel_list\0".as_ptr()) as *const u8), (((2406 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    specific_chan_info = (((&raw mut ((*(rso_cfg)).cfg_param).specific_chan_info)) as *mut rso_chan_info);
    (*(chan_info)).vdev_id = ((vdev_id) as u32);
    if (((((cm_is_ese_assoc(rso_cfg)) as i32)) != 0) || (((((((*(rso_cfg)).roam_scan_freq_lst).num_chan) as i32)) == ((0 as i32))))) {
        if ((*(specific_chan_info)).num_chan) != 0 {
            status = cm_fetch_ch_lst_from_ini(vdev, mlme_obj, chan_info, specific_chan_info);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fetch channel list from ini failed\0".as_ptr()) as *const u8), ((b"cm_fill_rso_channel_list\0".as_ptr()) as *const u8));
                return;
            }
        } else {
            if ((((reason) as i32)) == ((9 as i32))) {
                (*(chan_info)).chan_cache_type = (((1 as i32)) as u8);
                (*(chan_info)).chan_count = (0 as u8);
            } else {
                cm_fetch_ch_lst_from_occupied_lst(vdev, mlme_obj, rso_cfg, chan_info, reason);
                cm_add_ch_lst_from_roam_scan_list(vdev, mlme_obj, chan_info, rso_cfg);
                cm_update_rso_freq_list_from_partner_link(vdev, mlme_obj, chan_info);
                cm_update_rso_freq_list(rso_cfg, chan_info);
            }
        }
    } else {
        cm_fetch_ch_lst_from_received_list(vdev, mlme_obj, rso_cfg, chan_info);
    }
    if (((!(((*(chan_info)).chan_count) != 0))) && (((((reason) as i32)) != ((9 as i32))))) {
        status = cm_fetch_valid_ch_lst(vdev, mlme_obj, chan_info);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fetch channel list fail\0".as_ptr()) as *const u8), ((b"cm_fill_rso_channel_list\0".as_ptr()) as *const u8));
            return;
        }
    }
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(chan_info)).chan_count) as i32)))) { break '__kf_loop_1; }
            if ((((j) as u64)) < ((128u64))) {
                { let __old = j; let __nv = __old.wrapping_add(((snprintf(((((&raw mut (ch_cache_str))) as *mut u8)).wrapping_offset((((j) as i32)) as isize), (((128u64)).wrapping_sub(((j) as u64))), ((b" %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(chan_info)).chan_freq_list)) as *mut u32)).wrapping_offset((i) as isize)))) as u8)); j = __nv; __nv };
            } else {
                break '__kf_loop_1;
            }
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"chan_cache_type:%d, No of chan:%d, chan: %s\0".as_ptr()) as *const u8), (((*(chan_info)).chan_cache_type) as i32), (((*(chan_info)).chan_count) as i32), (((&raw mut (ch_cache_str))) as *mut u8));
}

// source line 2492
unsafe extern "C" fn cm_add_denylist_ap_list(mut pdev: *mut wlan_objmgr_pdev, mut params: *mut roam_scan_filter_params) {
    let mut i: i32 = (0 as i32);
    let mut reject_list: *mut reject_ap_config_params = ((__qdf_mem_malloc((960 as u64), ((b"cm_add_denylist_ap_list\0".as_ptr()) as *const u8), (((2499 as i32)) as u32))) as *mut reject_ap_config_params);
    if (!(!(reject_list).is_null())) {
        return;
    }
    (*(params)).num_bssid_deny_list = ((wlan_dlm_get_bssid_reject_list(pdev, reject_list, (((10 as i32)) as u8), (((1 as i32)) as u32))) as u32);
    if (!(((*(params)).num_bssid_deny_list) != 0)) {
        __qdf_mem_free(((reject_list) as *mut core::ffi::c_void));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(params)).num_bssid_deny_list))) { break '__kf_loop_1; }
            qdf_copy_macaddr((((((((&raw mut (*(params)).bssid_avoid_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr), (((((&raw mut ((*(reject_list).wrapping_offset((i) as isize))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Denylist bssid[%d]:%pM\0".as_ptr()) as *const u8), i, (((&raw mut ((*((((&raw mut (*(params)).bssid_avoid_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8));
        }
    }
    __qdf_mem_free(((reject_list) as *mut core::ffi::c_void));
}

// source line 2538
unsafe extern "C" fn cm_roam_scan_filter(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut command: u8, mut reason: u8, mut scan_filter_params: *mut wlan_roam_scan_filter_params) {
    let mut i: i32 = 0 as i32;
    let mut num_ssid_allow_list: u32 = 0 as u32;
    let mut num_bssid_preferred_list: u32 = 0 as u32;
    let mut op_bitmap: u32 = 0 as u32;
    let mut params: *mut roam_scan_filter_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_scan_filter_params);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut rso_usr_cfg: *mut rso_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config_params);
    let mut rso_usr_config: *mut rso_user_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_user_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        num_ssid_allow_list = (0 as u32);
        num_bssid_preferred_list = (0 as u32);
        op_bitmap = (0 as u32);
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_scan_filter\0".as_ptr()) as *const u8), (((2552 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            return;
        }
        (*(scan_filter_params)).reason = reason;
        params = (((&raw mut (*(scan_filter_params)).filter_params)) as *mut roam_scan_filter_params);
        rso_usr_cfg = (((&raw mut (((*(mlme_obj)).cfg).lfr).rso_user_config)) as *mut rso_config_params);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return;
        }
        rso_usr_config = wlan_cm_get_rso_user_config_fl(vdev, ((b"cm_roam_scan_filter\0".as_ptr()) as *const u8), (((2565 as i32)) as u32));
        if (!(!(rso_usr_config).is_null())) {
            break '__lbl_end;
        }
        if ((((command) as i32)) != ((2 as i32))) {
            match ((((reason) as i32)) as i128) {
                29 => '__kf_sw_1: {
                    { let __old = op_bitmap; let __nv = (__old | ((((1 as i32)) as u32))); op_bitmap = __nv; __nv };
                    cm_add_denylist_ap_list(pdev, params);
                    break '__kf_sw_1;
                },
                26 => '__kf_sw_1: {
                    { let __old = op_bitmap; let __nv = (__old | ((((2 as i32)) as u32))); op_bitmap = __nv; __nv };
                    num_ssid_allow_list = (((*(rso_usr_config)).num_ssid_allowed_list) as u32);
                    break '__kf_sw_1;
                },
                27 => '__kf_sw_1: {
                    { let __old = op_bitmap; let __nv = (__old | ((((4 as i32)) as u32))); op_bitmap = __nv; __nv };
                    num_bssid_preferred_list = (((*(rso_usr_cfg)).num_bssid_favored) as u32);
                    break '__kf_sw_1;
                },
                40 => '__kf_sw_1: {
                    if ((((command) as i32)) == ((1 as i32))) {
                        num_ssid_allow_list = (((*(rso_usr_config)).num_ssid_allowed_list) as u32);
                        if (num_ssid_allow_list) != 0 {
                            { let __old = op_bitmap; let __nv = (__old | ((((2 as i32)) as u32))); op_bitmap = __nv; __nv };
                        }
                        cm_add_denylist_ap_list(pdev, params);
                        if ((*(params)).num_bssid_deny_list) != 0 {
                            { let __old = op_bitmap; let __nv = (__old | ((((1 as i32)) as u32))); op_bitmap = __nv; __nv };
                        }
                        (*(params)).lca_disallow_config_present = (((1 as i32)) as u8);
                        (*(params)).num_rssi_rejection_ap = ((wlan_dlm_get_bssid_reject_list(pdev, (((&raw mut (*(params)).rssi_rejection_ap)) as *mut reject_ap_config_params), (((10 as i32)) as u8), (((4 as i32)) as u32))) as u32);
                    } else {
                        __qdf_trace_noop((((104 as i32)) as u32), ((b"Roam Filter need not be sent, no need to fill parameters\0".as_ptr()) as *const u8));
                        break '__lbl_end;
                    }
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    if ((((command) as i32)) == ((1 as i32))) {
                        num_ssid_allow_list = (((*(rso_usr_config)).num_ssid_allowed_list) as u32);
                        if (num_ssid_allow_list) != 0 {
                            { let __old = op_bitmap; let __nv = (__old | ((((2 as i32)) as u32))); op_bitmap = __nv; __nv };
                        }
                        cm_add_denylist_ap_list(pdev, params);
                        if ((*(params)).num_bssid_deny_list) != 0 {
                            { let __old = op_bitmap; let __nv = (__old | ((((1 as i32)) as u32))); op_bitmap = __nv; __nv };
                        }
                    }
                    if (!((op_bitmap) != 0)) {
                        __qdf_trace_noop((((104 as i32)) as u32), ((b"Roam Filter need not be sent, no need to fill parameters\0".as_ptr()) as *const u8));
                        break '__lbl_end;
                    }
                    break '__kf_sw_1;
                },
            }
        } else {
            op_bitmap = (((6 as i32)) as u32);
            if ((((reason) as i32)) == ((26 as i32))) {
                num_ssid_allow_list = (((*(rso_usr_config)).num_ssid_allowed_list) as u32);
            }
            num_bssid_preferred_list = (((*(rso_usr_cfg)).num_bssid_favored) as u32);
        }
        (*(params)).vdev_id = vdev_id;
        (*(params)).op_bitmap = op_bitmap;
        (*(params)).num_ssid_allow_list = num_ssid_allow_list;
        (*(params)).num_bssid_preferred_list = num_bssid_preferred_list;
        (*(params)).delta_rssi = ((wlan_dlm_get_rssi_denylist_threshold(pdev)) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_ssid_allow_list))) { break '__kf_loop_2; }
                qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(params)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(rso_usr_config)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).ssid)) as *mut u8)) as *const core::ffi::c_void), ((((*((((&raw mut (*(rso_usr_config)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).length) as u32));
                ((*((((&raw mut (*(params)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).length = ((*((((&raw mut (*(rso_usr_config)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).length;
                __qdf_trace_noop((((104 as i32)) as u32), ((b"SSID %d: %.*s\0".as_ptr()) as *const u8), i, ((((*((((&raw mut (*(params)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).length) as i32), (((&raw mut ((*((((&raw mut (*(params)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).ssid)) as *mut u8));
            }
        }
        if ((*(params)).num_bssid_preferred_list) != 0 {
            qdf_mem_copy((((((&raw mut (*(params)).bssid_favored)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(rso_usr_cfg)).bssid_favored)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((96 as u64)) as u32));
            qdf_mem_copy((((((&raw mut (*(params)).bssid_favored_factor)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rso_usr_cfg)).bssid_favored_factor)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(params)).num_rssi_rejection_ap))) { break '__kf_loop_3; }
                __qdf_trace_noop((((104 as i32)) as u32), ((b"RSSI reject BSSID %pM expected rssi %d remaining duration %d\0".as_ptr()) as *const u8), (((&raw mut (((*((((&raw mut (*(params)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8), ((*((((&raw mut (*(params)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).expected_rssi, ((*((((&raw mut (*(params)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).reject_duration);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(params)).num_bssid_preferred_list))) { break '__kf_loop_4; }
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Preferred Bssid[%d]:%pM score: %d\0".as_ptr()) as *const u8), i, (((&raw mut ((*((((&raw mut (*(params)).bssid_favored)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8), (((*((((&raw mut (*(params)).bssid_favored_factor)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
            }
        }
        if ((*(params)).lca_disallow_config_present) != 0 {
            (*(params)).disallow_duration = (((*(mlme_obj)).cfg).lfr).lfr3_disallow_duration;
            (*(params)).rssi_channel_penalization = (((*(mlme_obj)).cfg).lfr).lfr3_rssi_channel_penalization;
            (*(params)).num_disallowed_aps = (((*(mlme_obj)).cfg).lfr).lfr3_num_disallowed_aps;
            __qdf_trace_noop((((104 as i32)) as u32), ((b"disallow_dur %d rssi_chan_pen %d num_disallowed_aps %d\0".as_ptr()) as *const u8), (*(params)).disallow_duration, (*(params)).rssi_channel_penalization, (*(params)).num_disallowed_aps);
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return;
}

// source line 2702
unsafe extern "C" fn cm_fill_6ghz_dwell_times(mut psoc: *mut wlan_objmgr_psoc, mut scan_params: *mut wlan_roam_scan_params) {
    wlan_scan_cfg_get_active_6g_dwelltime(psoc, (((&raw mut (*(scan_params)).dwell_time_active_6ghz)) as *mut u32));
    wlan_scan_cfg_get_passive_6g_dwelltime(psoc, (((&raw mut (*(scan_params)).dwell_time_passive_6ghz)) as *mut u32));
}

// source line 2721
unsafe extern "C" fn cm_roam_scan_offload_fill_scan_params(mut psoc: *mut wlan_objmgr_psoc, mut rso_cfg: *mut rso_config, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut rso_mode_cfg: *mut wlan_roam_scan_offload_params, mut rso_chan_info: *mut wlan_roam_scan_channel_list, mut command: u8) {
    let mut scan_params: *mut wlan_roam_scan_params = (((&raw mut (*(rso_mode_cfg)).rso_scan_params)) as *mut wlan_roam_scan_params);
    let mut channels_per_burst: u8 = (0 as u8);
    let mut roam_scan_home_away_time: u16 = 0 as u16;
    let mut allow_dfs_ch_roam: u32 = 0 as u32;
    let mut cfg_params: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    qdf_mem_zero(((scan_params) as *mut core::ffi::c_void), (((92u64)) as u32));
    if ((((command) as i32)) == ((2 as i32))) {
        return;
    }
    cfg_params = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
    (*(scan_params)).dwell_time_passive = (*(cfg_params)).passive_max_chan_time;
    wlan_scan_cfg_get_min_dwelltime_6g(psoc, (((&raw mut (*(scan_params)).min_dwell_time_6ghz)) as *mut u32));
    (*(scan_params)).dwell_time_active = (*(cfg_params)).max_chan_scan_time;
    roam_scan_home_away_time = (*(cfg_params)).roam_scan_home_away_time;
    if ((((roam_scan_home_away_time) as u32)) < ((((*(scan_params)).dwell_time_active).wrapping_add((((8 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Disable Home away time(%d) as it is less than (2*RF switching time + channel max time)(%d)\0".as_ptr()) as *const u8), ((roam_scan_home_away_time) as i32), (((*(scan_params)).dwell_time_active).wrapping_add((((8 as i32)) as u32))));
        roam_scan_home_away_time = (0 as u16);
    }
    if ((((roam_scan_home_away_time) as i32)) < ((8 as i32))) {
        (*(scan_params)).burst_duration = (0 as u32);
    } else {
        channels_per_burst = (({ let __a: u32 = ((((((roam_scan_home_away_time) as i32)).wrapping_sub((4 as i32)))) as u32); let __b: u32 = (((*(scan_params)).dwell_time_active).wrapping_add((((4 as i32)) as u32))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
        if ((((channels_per_burst) as i32)) < ((1 as i32))) {
            (*(scan_params)).dwell_time_active = ((((((roam_scan_home_away_time) as i32)).wrapping_sub((8 as i32)))) as u32);
            (*(scan_params)).burst_duration = (*(scan_params)).dwell_time_active;
        } else {
            (*(scan_params)).burst_duration = ((((channels_per_burst) as u32)).wrapping_mul((*(scan_params)).dwell_time_active));
        }
    }
    allow_dfs_ch_roam = (((*(mlme_obj)).cfg).lfr).roaming_dfs_channel;
    if ((((((allow_dfs_ch_roam) == ((((1 as i32)) as u32)))) && (((((roam_scan_home_away_time) as i32)) > ((0 as i32)))))) && ((((((*(rso_chan_info)).chan_cache_type) as i32)) != ((1 as i32))))) {
        (*(scan_params)).burst_duration = (if (((*(scan_params)).burst_duration) > ((*(scan_params)).dwell_time_passive)) { (*(scan_params)).burst_duration } else { (*(scan_params)).dwell_time_passive });
    }
    (*(scan_params)).min_rest_time = (*(cfg_params)).neighbor_scan_min_period;
    (*(scan_params)).max_rest_time = (*(cfg_params)).neighbor_scan_period;
    (*(scan_params)).repeat_probe_time = (if (((((*(cfg_params)).roam_scan_n_probes) as i32)) > ((0 as i32))) { (if (({ let __a: u32 = (*(scan_params)).dwell_time_active; let __b: u32 = (((*(cfg_params)).roam_scan_n_probes) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) > ((((1 as i32)) as u32))) { { let __a: u32 = (*(scan_params)).dwell_time_active; let __b: u32 = (((*(cfg_params)).roam_scan_n_probes) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (((1 as i32)) as u32) }) } else { (0 as u32) });
    (*(scan_params)).probe_spacing_time = (0 as u32);
    (*(scan_params)).probe_delay = (0 as u32);
    (*(scan_params)).max_scan_time = (((30000 as i32)) as u32);
    (*(scan_params)).idle_time = (*(scan_params)).min_rest_time;
    (*(scan_params)).n_probes = (((*(cfg_params)).roam_scan_n_probes) as u32);
    if ((allow_dfs_ch_roam) == ((0 as u32))) {
        { let __lp = ((&raw mut (*(scan_params)).scan_ctrl_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        if ((((((allow_dfs_ch_roam) == ((((2 as i32)) as u32)))) && ((((((*(rso_chan_info)).chan_cache_type) as i32)) == ((1 as i32)))))) && (((((*(rso_chan_info)).chan_count) as i32)) != 0)) {
            { let __lp = ((&raw mut (*(scan_params)).scan_ctrl_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
        }
    }
    (*(scan_params)).rso_adaptive_dwell_mode = (((*(mlme_obj)).cfg).lfr).adaptive_roamscan_dwell_mode;
    cm_fill_6ghz_dwell_times(psoc, scan_params);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"dwell time passive:%d, active:%d, home_away_time:%d, burst_duration:%d, max_rest_time:%d\0".as_ptr()) as *const u8), (*(scan_params)).dwell_time_passive, (*(scan_params)).dwell_time_active, ((roam_scan_home_away_time) as i32), (*(scan_params)).burst_duration, (*(scan_params)).max_rest_time);
}

// source line 2849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_append_assoc_ies(mut rso_mode_cfg: *mut wlan_roam_scan_offload_params, mut ie_id: u8, mut ie_len: u8, mut ie_data: *const u8) {
    let mut curr_length: u32 = (*(rso_mode_cfg)).assoc_ie_length;
    if (((((((2048 as i32)) as u32)).wrapping_sub(curr_length))) < (((ie_len) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Appending IE id: %d failed\0".as_ptr()) as *const u8), ((b"wlan_cm_append_assoc_ies\0".as_ptr()) as *const u8), ((ie_id) as i32));
        return;
    }
    (*((((&raw mut (*(rso_mode_cfg)).assoc_ie)) as *mut u8)).wrapping_offset((curr_length) as isize)) = ie_id;
    (*((((&raw mut (*(rso_mode_cfg)).assoc_ie)) as *mut u8)).wrapping_offset((((curr_length).wrapping_add((((1 as i32)) as u32)))) as isize)) = ie_len;
    qdf_mem_copy((((((((((&raw mut (*(rso_mode_cfg)).assoc_ie)) as *mut u8)).wrapping_offset((((curr_length).wrapping_add((((2 as i32)) as u32)))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((ie_data) as *const core::ffi::c_void), ((ie_len) as u32));
    { let __lp = ((&raw mut (*(rso_mode_cfg)).assoc_ie_length)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((ie_len) as i32)).wrapping_add((2 as i32)))) as u32)); *__lp = __nv; __nv };
}

// source line 2866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_add_supported_5ghz_channels(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut u8, mut num_chnl: *mut u8, mut supp_chan_ie: bool) {
    let mut i: u16 = 0 as u16;
    let mut j: u16 = (0 as u16);
    let mut size: u32 = (0 as u32);
    let mut freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_add_supported_5ghz_channels\0".as_ptr()) as *const u8), (((2877 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    if (!(!(chan_list).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan_list buffer NULL\0".as_ptr()) as *const u8), ((b"wlan_add_supported_5ghz_channels\0".as_ptr()) as *const u8));
        (*(num_chnl)) = (0 as u8);
        return;
    }
    size = (((*(mlme_obj)).cfg).reg).valid_channel_list_num;
    freq_list = (((&raw mut (((*(mlme_obj)).cfg).reg).valid_channel_freq_list)) as *mut u32);
    {
        { { let __v: u16 = (0 as u16); i = __v; __v }; { let __v: u16 = (0 as u16); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            if wlan_reg_is_dsrc_freq((*(freq_list).wrapping_offset((i) as isize))) {
                continue '__kf_loop_1;
            }
            if wlan_reg_is_5ghz_ch_freq((*(freq_list).wrapping_offset((i) as isize))) {
                (*(chan_list).wrapping_offset((j) as isize)) = wlan_reg_freq_to_chan(pdev, (*(freq_list).wrapping_offset((i) as isize)));
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                if supp_chan_ie {
                    (*(chan_list).wrapping_offset((j) as isize)) = (((1 as i32)) as u8);
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                }
            }
        }
    }
    (*(num_chnl)) = ((j) as u8);
}

// source line 2907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_add_supported_6ghz_channels(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut u8, mut num_chnl: *mut u8, mut supp_chan_ie: bool) {
    let mut i: u16 = 0 as u16;
    let mut j: u16 = (0 as u16);
    let mut size: u32 = (0 as u32);
    let mut freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_add_supported_6ghz_channels\0".as_ptr()) as *const u8), (((2918 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    if (!(!(chan_list).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan_list buffer NULL\0".as_ptr()) as *const u8), ((b"wlan_add_supported_6ghz_channels\0".as_ptr()) as *const u8));
        (*(num_chnl)) = (0 as u8);
        return;
    }
    size = (((*(mlme_obj)).cfg).reg).valid_channel_list_num;
    freq_list = (((&raw mut (((*(mlme_obj)).cfg).reg).valid_channel_freq_list)) as *mut u32);
    {
        { { let __v: u16 = (0 as u16); i = __v; __v }; { let __v: u16 = (0 as u16); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            if wlan_reg_is_6ghz_chan_freq((((*(freq_list).wrapping_offset((i) as isize))) as u16)) {
                (*(chan_list).wrapping_offset((j) as isize)) = wlan_reg_freq_to_chan(pdev, (*(freq_list).wrapping_offset((i) as isize)));
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                if supp_chan_ie {
                    (*(chan_list).wrapping_offset((j) as isize)) = (((1 as i32)) as u8);
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                }
            }
        }
    }
    (*(num_chnl)) = ((j) as u8);
}

// source line 2945
unsafe extern "C" fn cm_update_driver_assoc_ies(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut rso_mode_cfg: *mut wlan_roam_scan_offload_params) {
    let mut power_caps_populated: bool = ((0 as i32)) != 0;
    let mut rrm_cap_ie_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut power_cap_ie_data: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (((8 as i32)) as u8);
__init[1] = (((24 as i32)) as u8);
__init };
    let mut max_tx_pwr_cap: u8 = (0 as u8);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut supp_chan_ie: [u8; 96] = core::mem::zeroed::<[u8; 96]>();
    let mut supp_chan_ie_len: u8 = 0 as u8;
    static qcn_ie: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((140 as i32)) as u8);
__init[1] = (((253 as i32)) as u8);
__init[2] = (((240 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init[4] = (((1 as i32)) as u8);
__init[5] = (((2 as i32)) as u8);
__init[6] = (((1 as i32)) as u8);
__init[7] = (0 as u8);
__init } };
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return;
    }
    wlan_strip_ie(((*(rso_cfg)).assoc_ie).ptr, (((((&raw mut ((*(rso_cfg)).assoc_ie).len)) as *mut u32)) as *mut u16), (((221 as i32)) as u8), (((1 as i32)) as u32), ((b"Po\xef\xbf\xbd,\0".as_ptr()) as *mut u8), (((4 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u32));
    rrm_cap_ie_data = wlan_cm_get_rrm_cap_ie_data();
    if !(((*(rso_cfg)).assoc_ie).ptr).is_null() {
        (*(rso_mode_cfg)).assoc_ie_length = ((*(rso_cfg)).assoc_ie).len;
        qdf_mem_copy((((((&raw mut (*(rso_mode_cfg)).assoc_ie)) as *mut u8)) as *mut core::ffi::c_void), ((((*(rso_cfg)).assoc_ie).ptr) as *const core::ffi::c_void), (*(rso_mode_cfg)).assoc_ie_length);
    } else {
        (*(rso_mode_cfg)).assoc_ie_length = (0 as u32);
    }
    max_tx_pwr_cap = ((wlan_get_cfg_max_tx_power(psoc, pdev, wlan_get_operation_chan_freq(vdev))) as u8);
    if (((((max_tx_pwr_cap) as i32)) != 0) && (((((max_tx_pwr_cap) as i32)) < ((24 as i32))))) {
        (*((((&raw mut (power_cap_ie_data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = max_tx_pwr_cap;
    } else {
        (*((((&raw mut (power_cap_ie_data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((24 as i32)) as u8);
    }
    if (((*(mlme_obj)).cfg).gen).enabled_11h {
        wlan_cm_append_assoc_ies(rso_mode_cfg, (((33 as i32)) as u8), (((2 as i32)) as u8), (((((&raw mut (power_cap_ie_data))) as *mut u8)) as *const u8));
        power_caps_populated = ((1 as i32)) != 0;
        wlan_add_supported_5ghz_channels(psoc, pdev, (((&raw mut (supp_chan_ie))) as *mut u8), (((&raw mut (supp_chan_ie_len))) as *mut u8), ((1 as i32)) != 0);
        wlan_cm_append_assoc_ies(rso_mode_cfg, (((36 as i32)) as u8), supp_chan_ie_len, (((((&raw mut (supp_chan_ie))) as *mut u8)) as *const u8));
    }
    cm_esr_populate_version_ie(mlme_obj, rso_mode_cfg);
    if (((*(mlme_obj)).cfg).rrm_config).rrm_enabled {
        if !(rrm_cap_ie_data).is_null() {
            wlan_cm_append_assoc_ies(rso_mode_cfg, (((70 as i32)) as u8), (((5 as i32)) as u8), ((rrm_cap_ie_data) as *const u8));
        }
        if (!(power_caps_populated)) {
            wlan_cm_append_assoc_ies(rso_mode_cfg, (((33 as i32)) as u8), (((2 as i32)) as u8), (((((&raw mut (power_cap_ie_data))) as *mut u8)) as *const u8));
        }
    }
    wlan_cm_ese_populate_additional_ies(pdev, mlme_obj, vdev_id, rso_mode_cfg);
    if (((*(mlme_obj)).cfg).sta).qcn_ie_support {
        wlan_cm_append_assoc_ies(rso_mode_cfg, (((221 as i32)) as u8), (((8u64)) as u8), (((&raw const (qcn_ie))) as *const u8));
    }
}

// source line 3036
unsafe extern "C" fn cm_roam_scan_offload_fill_rso_configs(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config, mut rso_mode_cfg: *mut wlan_roam_scan_offload_params, mut rso_chan_info: *mut wlan_roam_scan_channel_list, mut command: u8, mut reason: u16) {
    let mut mode: u32 = (0 as u32);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_scan_offload_fill_rso_configs\0".as_ptr()) as *const u8), (((3047 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    qdf_mem_zero(((rso_mode_cfg) as *mut core::ffi::c_void), (((1956u64)) as u32));
    (*(rso_mode_cfg)).vdev_id = ((vdev_id) as u32);
    (*(rso_mode_cfg)).is_rso_stop = ((((((command) as i32)) == ((2 as i32)))) as u8);
    (*(rso_mode_cfg)).roaming_scan_policy = (((*(mlme_obj)).cfg).lfr).roaming_scan_policy;
    if (((*(rso_cfg)).cfg_param).empty_scan_refresh_period) != 0 {
        { let __old = mode; let __nv = (__old | ((((1 as i32)) as u32))); mode = __nv; __nv };
    }
    ((*(rso_mode_cfg)).rso_mode_info).min_delay_btw_scans = (((((*(mlme_obj)).cfg).lfr).min_delay_btw_roam_scans) as u32);
    ((*(rso_mode_cfg)).rso_mode_info).min_delay_roam_trigger_bitmask = (((*(mlme_obj)).cfg).lfr).roam_trigger_reason_bitmask;
    if ((((command) as i32)) == ((2 as i32))) {
        if ((((((((((reason) as i32)) == ((38 as i32)))) || (((((reason) as i32)) == ((4 as i32)))))) || (((((reason) as i32)) == ((36 as i32)))))) || (((((reason) as i32)) == ((54 as i32))))) {
            mode = (0 as u32);
        } else {
            if (((*(mlme_obj)).cfg).lfr).lfr3_roaming_offload {
                mode = (((4 as i32)) as u32);
            } else {
                mode = (0 as u32);
            }
        }
    }
    ((*(rso_mode_cfg)).rso_mode_info).roam_scan_mode = mode;
    if ((((command) as i32)) == ((2 as i32))) {
        return;
    }
    cm_roam_scan_offload_fill_lfr3_config(vdev, rso_cfg, rso_mode_cfg, mlme_obj, command, (((&raw mut (mode))) as *mut u32));
    ((*(rso_mode_cfg)).rso_mode_info).roam_scan_mode = mode;
    cm_roam_scan_offload_fill_scan_params(psoc, rso_cfg, mlme_obj, rso_mode_cfg, rso_chan_info, command);
    cm_update_driver_assoc_ies(psoc, vdev, rso_cfg, mlme_obj, rso_mode_cfg);
    cm_roam_scan_offload_add_fils_params(psoc, rso_mode_cfg, vdev_id);
}

// source line 3095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_mbo_ap_without_pmf(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut is_pmf_enabled: bool = false;
    let mut mbo_oce_enabled_ap: bool = false;
    let mut is_open_connection: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_is_mbo_ap_without_pmf\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    is_open_connection = cm_is_open_mode(vdev);
    wlan_vdev_mgr_get_param_bssid(vdev, (((&raw mut (bssid))) as *mut u8));
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (bssid))) as *mut u8), (((77 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Peer of peer_mac %pM not found\0".as_ptr()) as *const u8), (((&raw mut (bssid))) as *mut u8));
        return ((0 as i32)) != 0;
    }
    is_pmf_enabled = mlme_get_peer_pmf_status(peer);
    wlan_objmgr_peer_release_ref(peer, (((77 as i32)) as u32));
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((24 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    mbo_oce_enabled_ap = (!((!(((temp).uint_value) != 0))));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d, is_pmf_enabled %d mbo_oce_enabled_ap:%d is_open_connection: %d for %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((is_pmf_enabled) as i32), ((mbo_oce_enabled_ap) as i32), ((is_open_connection) as i32), (((&raw mut (bssid))) as *mut u8));
    return (((((!(is_pmf_enabled))) && ((((mbo_oce_enabled_ap) as i32)) != 0))) && ((!(is_open_connection))));
}

// source line 3143
unsafe extern "C" fn cm_update_btm_offload_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut command: u8, mut btm_offload_config: *mut u32) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut btm_cfg: *mut wlan_mlme_btm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_btm);
    let mut is_hs_20_ap: bool = false;
    let mut is_hs_20_btm_offload_disabled: bool = false;
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut abridge_flag: bool = false;
    let mut is_disable_btm: bool = false;
    let mut assoc_btm_cap: bool = false;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_update_btm_offload_config\0".as_ptr()) as *const u8), (((3155 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    btm_cfg = (((&raw mut ((*(mlme_obj)).cfg).btm)) as *mut wlan_mlme_btm);
    (*(btm_offload_config)) = (*(btm_cfg)).btm_offload_config;
    if (!(((*(btm_offload_config))) != 0)) {
        return;
    }
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((31 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    is_disable_btm = (temp).bool_value;
    assoc_btm_cap = wlan_cm_get_assoc_btm_cap(psoc, vdev_id);
    if (((!(assoc_btm_cap))) || ((((is_disable_btm) as i32)) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"disable btm offload vdev:%d btm_cap: %d is_btm: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((assoc_btm_cap) as i32), ((is_disable_btm) as i32));
        (*(btm_offload_config)) = (0 as u32);
        return;
    }
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((23 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
    is_hs_20_ap = (temp).bool_value;
    wlan_mlme_is_hs_20_btm_offload_disabled(psoc, (((&raw mut (is_hs_20_btm_offload_disabled))) as *mut bool));
    if ((((((command) as i32)) == ((2 as i32)))) || ((((((is_hs_20_ap) as i32)) != 0) && ((((is_hs_20_btm_offload_disabled) as i32)) != 0)))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"RSO cmd: %d is_hs_20_ap:%d\0".as_ptr()) as *const u8), ((command) as i32), ((is_hs_20_ap) as i32));
        (*(btm_offload_config)) = (0 as u32);
        return;
    }
    abridge_flag = wlan_mlme_get_btm_abridge_flag(psoc);
    if (!(abridge_flag)) {
        { let __lp = (btm_offload_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    if cm_is_mbo_ap_without_pmf(psoc, vdev_id) {
        (*(btm_offload_config)) = (0 as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Abridge flag: %d, btm offload: %u\0".as_ptr()) as *const u8), ((abridge_flag) as i32), (*(btm_offload_config)));
}

// source line 3219
unsafe extern "C" fn cm_roam_scan_btm_offload(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut params: *mut wlan_roam_btm_config, mut rso_cfg: *mut rso_config) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut btm_cfg: *mut wlan_mlme_btm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_btm);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_scan_btm_offload\0".as_ptr()) as *const u8), (((3227 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    btm_cfg = (((&raw mut ((*(mlme_obj)).cfg).btm)) as *mut wlan_mlme_btm);
    (*(params)).vdev_id = wlan_vdev_get_id(vdev);
    cm_update_btm_offload_config(psoc, vdev, (((1 as i32)) as u8), (((&raw mut (*(params)).btm_offload_config)) as *mut u32));
    (*(params)).btm_solicited_timeout = (*(btm_cfg)).btm_solicited_timeout;
    (*(params)).btm_max_attempt_cnt = (*(btm_cfg)).btm_max_attempt_cnt;
    (*(params)).btm_sticky_time = (*(btm_cfg)).btm_sticky_time;
    (*(params)).disassoc_timer_threshold = (*(btm_cfg)).disassoc_timer_threshold;
    (*(params)).btm_query_bitmask = (*(btm_cfg)).btm_query_bitmask;
    (*(params)).btm_candidate_min_score = (*(btm_cfg)).btm_trig_min_candidate_score;
}

// source line 3255
unsafe extern "C" fn cm_roam_mlo_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut start_req: *mut wlan_roam_start_config) {
    let mut roam_mlo_params: *mut wlan_roam_mlo_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_mlo_config);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    roam_mlo_params = (((&raw mut (*(start_req)).roam_mlo_params)) as *mut wlan_roam_mlo_config);
    (*(roam_mlo_params)).vdev_id = wlan_vdev_get_id(vdev);
    (*(roam_mlo_params)).support_link_num = ((wlan_mlme_get_sta_mlo_conn_max_num(psoc)) as u32);
    (*(roam_mlo_params)).support_link_band = ((wlan_mlme_get_sta_mlo_conn_band_bmp(psoc)) as u32);
    (*(roam_mlo_params)).mlo_5gl_5gh_mlsr = ((wlan_mlme_is_5gl_5gh_mlsr_supported(psoc)) as u32);
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_mlo_config\0".as_ptr()) as *const u8), (((3276 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return;
    }
    { let __lp = ((&raw mut (*(roam_mlo_params)).support_link_band)) as *mut u32; let __old = *__lp; let __nv = (__old & ((*(rso_cfg)).roam_band_bitmask)); *__lp = __nv; __nv };
}

// source line 3304
unsafe extern "C" fn cm_roam_offload_11k_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut params: *mut wlan_roam_11k_offload_params, mut enabled: bool) {
    let mut neighbor_report_offload: *mut cm_roam_neighbor_report_offload_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_neighbor_report_offload_params);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_offload_11k_params\0".as_ptr()) as *const u8), (((3312 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    neighbor_report_offload = (((&raw mut ((((*(mlme_obj)).cfg).lfr).rso_user_config).neighbor_report_offload)) as *mut cm_roam_neighbor_report_offload_params);
    (*(params)).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    if enabled {
        (*(params)).offload_11k_bitmask = (*(neighbor_report_offload)).offload_11k_enable_bitmask;
    } else {
        (*(params)).offload_11k_bitmask = (0 as u32);
        return;
    }
    if (((((((*(neighbor_report_offload)).params_bitmask) as i32)) & ((63 as i32)))) == ((0 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid neighbor report offload params %x\0".as_ptr()) as *const u8), ((b"cm_roam_offload_11k_params\0".as_ptr()) as *const u8), (((*(neighbor_report_offload)).params_bitmask) as i32));
        (*(params)).offload_11k_bitmask = (0 as u32);
        return;
    }
    ((*(params)).neighbor_report_params).time_offset = (4294967295 as u32);
    ((*(params)).neighbor_report_params).low_rssi_offset = (4294967295 as u32);
    ((*(params)).neighbor_report_params).bmiss_count_trigger = (4294967295 as u32);
    ((*(params)).neighbor_report_params).per_threshold_offset = (4294967295 as u32);
    ((*(params)).neighbor_report_params).neighbor_report_cache_timeout = (4294967295 as u32);
    ((*(params)).neighbor_report_params).max_neighbor_report_req_cap = (4294967295 as u32);
    if ((((((*(neighbor_report_offload)).params_bitmask) as i32)) & ((1 as i32)))) != 0 {
        ((*(params)).neighbor_report_params).time_offset = (*(neighbor_report_offload)).time_offset;
    }
    if ((((((*(neighbor_report_offload)).params_bitmask) as i32)) & ((2 as i32)))) != 0 {
        ((*(params)).neighbor_report_params).low_rssi_offset = (*(neighbor_report_offload)).low_rssi_offset;
    }
    if ((((((*(neighbor_report_offload)).params_bitmask) as i32)) & ((4 as i32)))) != 0 {
        ((*(params)).neighbor_report_params).bmiss_count_trigger = (*(neighbor_report_offload)).bmiss_count_trigger;
    }
    if ((((((*(neighbor_report_offload)).params_bitmask) as i32)) & ((8 as i32)))) != 0 {
        ((*(params)).neighbor_report_params).per_threshold_offset = (*(neighbor_report_offload)).per_threshold_offset;
    }
    if ((((((*(neighbor_report_offload)).params_bitmask) as i32)) & ((16 as i32)))) != 0 {
        ((*(params)).neighbor_report_params).neighbor_report_cache_timeout = (*(neighbor_report_offload)).neighbor_report_cache_timeout;
    }
    if ((((((*(neighbor_report_offload)).params_bitmask) as i32)) & ((32 as i32)))) != 0 {
        ((*(params)).neighbor_report_params).max_neighbor_report_req_cap = (*(neighbor_report_offload)).max_neighbor_report_req_cap;
    }
    wlan_vdev_mlme_get_ssid(vdev, (((&raw mut (((*(params)).neighbor_report_params).ssid).ssid)) as *mut u8), (((&raw mut (((*(params)).neighbor_report_params).ssid).length)) as *mut u8));
}

// source line 3402
unsafe extern "C" fn cm_roam_start_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut start_req: *mut wlan_roam_start_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_start_config);
    let mut status: u32 = 0 as u32;
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    '__lbl_free_mem: {
        '__lbl_rel_vdev_ref: {
            status = (((4 as i32)) as u32);
            start_req = ((__qdf_mem_malloc((4976u64), ((b"cm_roam_start_req\0".as_ptr()) as *const u8), (((3412 as i32)) as u32))) as *mut wlan_roam_start_config);
            if (!(!(start_req).is_null())) {
                return (((2 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_roam_start_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_free_mem;
            }
            rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_start_req\0".as_ptr()) as *const u8), (((3422 as i32)) as u32));
            if (!(!(rso_cfg).is_null())) {
                break '__lbl_rel_vdev_ref;
            }
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                break '__lbl_rel_vdev_ref;
            }
            cm_roam_set_roam_reason_better_ap(psoc, vdev_id, ((0 as i32)) != 0);
            cm_roam_scan_bmiss_cnt(psoc, vdev_id, (((&raw mut (*(start_req)).beacon_miss_cnt)) as *mut wlan_roam_beacon_miss_cnt));
            cm_roam_scan_bmiss_timeout(psoc, vdev_id, (((&raw mut (*(start_req)).bmiss_timeout)) as *mut wlan_roam_bmiss_timeout));
            cm_roam_reason_vsie(psoc, vdev_id, (((&raw mut (*(start_req)).reason_vsie_enable)) as *mut wlan_roam_reason_vsie_enable));
            cm_roam_triggers(psoc, vdev_id, (((&raw mut (*(start_req)).roam_triggers)) as *mut wlan_roam_triggers));
            cm_roam_fill_rssi_change_params(psoc, vdev_id, (((&raw mut (*(start_req)).rssi_change_params)) as *mut wlan_roam_rssi_change_params));
            cm_roam_mawc_params(psoc, vdev_id, (((&raw mut (*(start_req)).mawc_params)) as *mut wlan_roam_mawc_params));
            cm_roam_bss_load_config(psoc, vdev_id, (((&raw mut (*(start_req)).bss_load_config)) as *mut wlan_roam_bss_load_config));
            cm_roam_disconnect_params(psoc, vdev_id, (((&raw mut (*(start_req)).disconnect_params)) as *mut wlan_roam_disconnect_params));
            cm_roam_idle_params(psoc, vdev_id, (((&raw mut (*(start_req)).idle_params)) as *mut wlan_roam_idle_params));
            if (!(((((16384 as u64)) & (((((*(start_req)).roam_triggers).trigger_bitmap) as u64)))) != 0)) {
                ((*(start_req)).idle_params).enable = ((0 as i32)) != 0;
            }
            cm_roam_scan_offload_rssi_thresh(psoc, vdev_id, (((&raw mut (*(start_req)).rssi_params)) as *mut wlan_roam_offload_scan_rssi_params), rso_cfg);
            cm_roam_scan_offload_scan_period(vdev_id, (((&raw mut (*(start_req)).scan_period_params)) as *mut wlan_roam_scan_period_params), rso_cfg);
            cm_roam_scan_offload_ap_profile(psoc, vdev, rso_cfg, (((&raw mut (*(start_req)).profile_params)) as *mut ap_profile_params));
            cm_fill_rso_channel_list(psoc, vdev, rso_cfg, (((&raw mut (*(start_req)).rso_chan_info)) as *mut wlan_roam_scan_channel_list), reason);
            cm_roam_scan_filter(psoc, pdev, vdev_id, (((1 as i32)) as u8), reason, (((&raw mut (*(start_req)).scan_filter_params)) as *mut wlan_roam_scan_filter_params));
            cm_roam_scan_offload_fill_rso_configs(psoc, vdev, rso_cfg, (((&raw mut (*(start_req)).rso_config)) as *mut wlan_roam_scan_offload_params), (((&raw mut (*(start_req)).rso_chan_info)) as *mut wlan_roam_scan_channel_list), (((1 as i32)) as u8), ((reason) as u16));
            cm_roam_scan_btm_offload(psoc, vdev, (((&raw mut (*(start_req)).btm_config)) as *mut wlan_roam_btm_config), rso_cfg);
            cm_roam_offload_11k_params(psoc, vdev, (((&raw mut (*(start_req)).roam_11k_params)) as *mut wlan_roam_11k_offload_params), ((1 as i32)) != 0);
            (*(start_req)).wlan_roam_rt_stats_config = wlan_cm_get_roam_rt_stats(psoc, (0 as u32));
            cm_roam_mlo_config(psoc, vdev, start_req);
            (*(start_req)).wlan_roam_ho_delay_config = wlan_cm_roam_get_ho_delay_config(psoc);
            (*(start_req)).wlan_exclude_rm_partial_scan_freq = wlan_cm_get_exclude_rm_partial_scan_freq(psoc);
            (*(start_req)).wlan_roam_full_scan_6ghz_on_disc = wlan_cm_roam_get_full_scan_6ghz_on_disc(psoc);
            wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((29 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
            (*(start_req)).wlan_roam_rssi_diff_6ghz = (((temp).uint_value) as u8);
            wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((30 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
            (*(start_req)).wlan_roam_rssi_delta_6ghz_to_non_6ghz = (((temp).uint_value) as u8);
            status = wlan_cm_tgt_send_roam_start_req(psoc, vdev_id, start_req);
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send roam start\0".as_ptr()) as *const u8));
            }
        } // label: rel_vdev_ref
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    } // label: free_mem
    __qdf_mem_free(((start_req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 3506
unsafe extern "C" fn cm_roam_update_config_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut update_req: *mut wlan_roam_update_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_update_config);
    let mut status: u32 = 0 as u32;
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    '__lbl_free_mem: {
        '__lbl_rel_vdev_ref: {
            status = (((4 as i32)) as u32);
            cm_roam_set_roam_reason_better_ap(psoc, vdev_id, ((0 as i32)) != 0);
            update_req = ((__qdf_mem_malloc((4792u64), ((b"cm_roam_update_config_req\0".as_ptr()) as *const u8), (((3518 as i32)) as u32))) as *mut wlan_roam_update_config);
            if (!(!(update_req).is_null())) {
                return (((2 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_roam_update_config_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_free_mem;
            }
            rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_update_config_req\0".as_ptr()) as *const u8), (((3528 as i32)) as u32));
            if (!(!(rso_cfg).is_null())) {
                break '__lbl_rel_vdev_ref;
            }
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                break '__lbl_rel_vdev_ref;
            }
            cm_roam_scan_bmiss_cnt(psoc, vdev_id, (((&raw mut (*(update_req)).beacon_miss_cnt)) as *mut wlan_roam_beacon_miss_cnt));
            cm_roam_scan_bmiss_timeout(psoc, vdev_id, (((&raw mut (*(update_req)).bmiss_timeout)) as *mut wlan_roam_bmiss_timeout));
            cm_roam_fill_rssi_change_params(psoc, vdev_id, (((&raw mut (*(update_req)).rssi_change_params)) as *mut wlan_roam_rssi_change_params));
            if ((mlme_get_roam_state(psoc, vdev_id)) == ((((2 as i32)) as u32))) {
                cm_roam_disconnect_params(psoc, vdev_id, (((&raw mut (*(update_req)).disconnect_params)) as *mut wlan_roam_disconnect_params));
                cm_roam_triggers(psoc, vdev_id, (((&raw mut (*(update_req)).roam_triggers)) as *mut wlan_roam_triggers));
                cm_roam_idle_params(psoc, vdev_id, (((&raw mut (*(update_req)).idle_params)) as *mut wlan_roam_idle_params));
                if (!(((((16384 as u64)) & (((((*(update_req)).roam_triggers).trigger_bitmap) as u64)))) != 0)) {
                    ((*(update_req)).idle_params).enable = ((0 as i32)) != 0;
                }
            }
            cm_roam_scan_offload_rssi_thresh(psoc, vdev_id, (((&raw mut (*(update_req)).rssi_params)) as *mut wlan_roam_offload_scan_rssi_params), rso_cfg);
            cm_roam_scan_offload_scan_period(vdev_id, (((&raw mut (*(update_req)).scan_period_params)) as *mut wlan_roam_scan_period_params), rso_cfg);
            cm_roam_scan_offload_ap_profile(psoc, vdev, rso_cfg, (((&raw mut (*(update_req)).profile_params)) as *mut ap_profile_params));
            cm_fill_rso_channel_list(psoc, vdev, rso_cfg, (((&raw mut (*(update_req)).rso_chan_info)) as *mut wlan_roam_scan_channel_list), reason);
            cm_roam_scan_filter(psoc, pdev, vdev_id, (((4 as i32)) as u8), reason, (((&raw mut (*(update_req)).scan_filter_params)) as *mut wlan_roam_scan_filter_params));
            cm_roam_scan_offload_fill_rso_configs(psoc, vdev, rso_cfg, (((&raw mut (*(update_req)).rso_config)) as *mut wlan_roam_scan_offload_params), (((&raw mut (*(update_req)).rso_chan_info)) as *mut wlan_roam_scan_channel_list), (((4 as i32)) as u8), ((reason) as u16));
            (*(update_req)).wlan_roam_rt_stats_config = wlan_cm_get_roam_rt_stats(psoc, (0 as u32));
            (*(update_req)).wlan_roam_ho_delay_config = wlan_cm_roam_get_ho_delay_config(psoc);
            (*(update_req)).wlan_exclude_rm_partial_scan_freq = wlan_cm_get_exclude_rm_partial_scan_freq(psoc);
            (*(update_req)).wlan_roam_full_scan_6ghz_on_disc = wlan_cm_roam_get_full_scan_6ghz_on_disc(psoc);
            wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((29 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
            (*(update_req)).wlan_roam_rssi_diff_6ghz = (((temp).uint_value) as u8);
            wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((30 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
            (*(update_req)).wlan_roam_rssi_delta_6ghz_to_non_6ghz = (((temp).uint_value) as u8);
            status = wlan_cm_tgt_send_roam_update_req(psoc, vdev_id, update_req);
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send update config\0".as_ptr()) as *const u8));
            }
        } // label: rel_vdev_ref
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    } // label: free_mem
    __qdf_mem_free(((update_req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 3608
unsafe extern "C" fn cm_roam_restart_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    if ((((((((reason) as i32)) == ((11 as i32)))) || (((((reason) as i32)) == ((12 as i32)))))) && ((((mlme_get_roam_reason_better_ap(vdev)) as i32)) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending heartbeat failure, reason %d\0".as_ptr()) as *const u8), ((b"cm_roam_restart_req\0".as_ptr()) as *const u8), ((reason) as i32));
        wlan_cm_send_beacon_miss(vdev_id, ((mlme_get_hb_ap_rssi(vdev)) as i32));
        mlme_set_roam_reason_better_ap(vdev, ((0 as i32)) != 0);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 3646
unsafe extern "C" fn cm_roam_abort_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut status: u32 = wlan_cm_tgt_send_roam_abort_req(psoc, vdev_id);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send abort start\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 3658
unsafe extern "C" fn cm_fill_stop_reason(mut stop_req: *mut wlan_roam_stop_config, mut reason: u8) {
    if ((((reason) as i32)) == ((36 as i32))) {
        (*(stop_req)).reason = (((36 as i32)) as u8);
    } else {
        if ((((((reason) as i32)) == ((48 as i32)))) || (((((reason) as i32)) == ((56 as i32))))) {
            (*(stop_req)).reason = (((38 as i32)) as u8);
        } else {
            if ((((reason) as i32)) == ((39 as i32))) {
                (*(stop_req)).reason = (((39 as i32)) as u8);
            } else {
                if ((((reason) as i32)) == ((4 as i32))) {
                    (*(stop_req)).reason = (((4 as i32)) as u8);
                } else {
                    if ((((reason) as i32)) == ((15 as i32))) {
                        (*(stop_req)).reason = (((15 as i32)) as u8);
                    } else {
                        if ((((reason) as i32)) == ((54 as i32))) {
                            (*(stop_req)).reason = (((54 as i32)) as u8);
                        } else {
                            (*(stop_req)).reason = (((42 as i32)) as u8);
                        }
                    }
                }
            }
        }
    }
}

// source line 3680
unsafe extern "C" fn cm_roam_enable_btm_offload(mut psoc: *mut wlan_objmgr_psoc, mut stop_req: *mut wlan_roam_stop_config, mut reason: u8) {
    if (!(!(stop_req).is_null())) {
        return;
    }
    if ((((reason) as i32)) == ((39 as i32))) {
        { let __lp = ((&raw mut ((*(stop_req)).btm_config).btm_offload_config)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 3700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_stop_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u8, mut send_resp: *mut bool, mut start_timer: bool) -> u32 {
    let mut stop_req: *mut wlan_roam_stop_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_stop_config);
    let mut status: u32 = 0 as u32;
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    '__lbl_free_mem: {
        '__lbl_rel_vdev_ref: {
            mlme_clear_rso_pending_disable_req_bitmap(psoc, vdev_id);
            cm_roam_set_roam_reason_better_ap(psoc, vdev_id, ((0 as i32)) != 0);
            stop_req = ((__qdf_mem_malloc((3928u64), ((b"cm_roam_stop_req\0".as_ptr()) as *const u8), (((3711 as i32)) as u32))) as *mut wlan_roam_stop_config);
            if (!(!(stop_req).is_null())) {
                return (((2 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_roam_stop_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_free_mem;
            }
            if wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: skip RSO cmd for link vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_rel_vdev_ref;
            }
            rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_stop_req\0".as_ptr()) as *const u8), (((3727 as i32)) as u32));
            if (!(!(rso_cfg).is_null())) {
                break '__lbl_rel_vdev_ref;
            }
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                break '__lbl_rel_vdev_ref;
            }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev:%d process rso stop for reason: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((reason) as i32));
            ((*(stop_req)).btm_config).vdev_id = vdev_id;
            cm_roam_enable_btm_offload(psoc, stop_req, reason);
            ((*(stop_req)).disconnect_params).vdev_id = ((vdev_id) as u32);
            ((*(stop_req)).idle_params).vdev_id = ((vdev_id) as u32);
            ((*(stop_req)).roam_triggers).vdev_id = ((vdev_id) as u32);
            ((*(stop_req)).rssi_params).vdev_id = vdev_id;
            ((*(stop_req)).roam_11k_params).vdev_id = ((vdev_id) as u32);
            cm_fill_stop_reason(stop_req, reason);
            if wlan_cm_host_roam_in_progress(psoc, vdev_id) {
                (*(stop_req)).middle_of_roaming = (((1 as i32)) as u8);
            }
            if !(send_resp).is_null() {
                (*(stop_req)).send_rso_stop_resp = (*(send_resp));
            }
            (*(stop_req)).start_rso_stop_timer = start_timer;
            if ((((mlme_get_roam_state(psoc, vdev_id)) == ((((5 as i32)) as u32)))) && ((((((*(stop_req)).reason) as i32)) == ((38 as i32))))) {
                qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev_id:%d : Drop RSO stop during roam sync\0".as_ptr()) as *const u8), ((b"cm_roam_stop_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
                __qdf_mem_free(((stop_req) as *mut core::ffi::c_void));
                return (((16 as i32)) as u32);
            }
            wlan_mlme_defer_pmk_set_in_roaming(psoc, vdev_id, ((0 as i32)) != 0);
            cm_roam_scan_filter(psoc, pdev, vdev_id, (((2 as i32)) as u8), reason, (((&raw mut (*(stop_req)).scan_filter_params)) as *mut wlan_roam_scan_filter_params));
            cm_roam_scan_offload_fill_rso_configs(psoc, vdev, rso_cfg, (((&raw mut (*(stop_req)).rso_config)) as *mut wlan_roam_scan_offload_params), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_scan_channel_list), (((2 as i32)) as u8), (((*(stop_req)).reason) as u16));
            status = wlan_cm_tgt_send_roam_stop_req(psoc, vdev_id, stop_req);
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send roam stop\0".as_ptr()) as *const u8));
            }
            if !(send_resp).is_null() {
                (*(send_resp)) = (*(stop_req)).send_rso_stop_resp;
            }
        } // label: rel_vdev_ref
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    } // label: free_mem
    __qdf_mem_free(((stop_req) as *mut core::ffi::c_void));
    return (0 as u32);
    0 as u32
}

// source line 3812
unsafe extern "C" fn cm_roam_fill_per_roam_request(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wlan_per_roam_config_req) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_fill_per_roam_request\0".as_ptr()) as *const u8), (((3817 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((*(req)).per_config).enable = (((*(mlme_obj)).cfg).lfr).per_roam_enable;
    ((*(req)).per_config).tx_high_rate_thresh = (((*(mlme_obj)).cfg).lfr).per_roam_config_high_rate_th;
    ((*(req)).per_config).rx_high_rate_thresh = (((*(mlme_obj)).cfg).lfr).per_roam_config_high_rate_th;
    ((*(req)).per_config).tx_low_rate_thresh = (((*(mlme_obj)).cfg).lfr).per_roam_config_low_rate_th;
    ((*(req)).per_config).rx_low_rate_thresh = (((*(mlme_obj)).cfg).lfr).per_roam_config_low_rate_th;
    ((*(req)).per_config).per_rest_time = (((*(mlme_obj)).cfg).lfr).per_roam_rest_time;
    ((*(req)).per_config).tx_per_mon_time = (((*(mlme_obj)).cfg).lfr).per_roam_monitor_time;
    ((*(req)).per_config).rx_per_mon_time = (((*(mlme_obj)).cfg).lfr).per_roam_monitor_time;
    ((*(req)).per_config).tx_rate_thresh_percnt = (((*(mlme_obj)).cfg).lfr).per_roam_config_rate_th_percent;
    ((*(req)).per_config).rx_rate_thresh_percnt = (((*(mlme_obj)).cfg).lfr).per_roam_config_rate_th_percent;
    ((*(req)).per_config).min_candidate_rssi = (((*(mlme_obj)).cfg).lfr).per_roam_min_candidate_rssi;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"PER based roaming configuration enable: %d vdev: %d high_rate_thresh: %d low_rate_thresh: %d rate_thresh_percnt: %d per_rest_time: %d monitor_time: %d min cand rssi: %d\0".as_ptr()) as *const u8), ((*(req)).per_config).enable, (((*(req)).vdev_id) as i32), ((*(req)).per_config).tx_high_rate_thresh, ((*(req)).per_config).tx_low_rate_thresh, ((*(req)).per_config).tx_rate_thresh_percnt, ((*(req)).per_config).per_rest_time, ((*(req)).per_config).tx_per_mon_time, ((*(req)).per_config).min_candidate_rssi);
    return (0 as u32);
}

// source line 3863
unsafe extern "C" fn cm_roam_offload_per_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut req: *mut wlan_per_roam_config_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_per_roam_config_req);
    let mut is_per_roam_enabled: bool = false;
    let mut status: u32 = 0 as u32;
    is_per_roam_enabled = cm_roam_is_per_roam_allowed(psoc, vdev_id);
    if (!(is_per_roam_enabled)) {
        return (0 as u32);
    }
    req = ((__qdf_mem_malloc((48u64), ((b"cm_roam_offload_per_config\0".as_ptr()) as *const u8), (((3878 as i32)) as u32))) as *mut wlan_per_roam_config_req);
    if (!(!(req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(req)).vdev_id = vdev_id;
    status = cm_roam_fill_per_roam_request(psoc, req);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to fill per config\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_cm_tgt_send_roam_per_config(psoc, vdev_id, req);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send roam stop\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
}

// source line 3901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_akm_roam_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut akm: i32 = 0 as i32;
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut fw_akm_bitmap: u32 = 0 as u32;
    akm = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"akm %x\0".as_ptr()) as *const u8), akm);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_akm_roam_allowed\0".as_ptr()) as *const u8), (((3912 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((((((akm) & ((524288 as i32)))) != 0) || ((((akm) & ((262144 as i32)))) != 0))) && ((!(((((*(mlme_obj)).cfg).lfr).rso_user_config).is_fils_roaming_supported)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: FILS Roaming not suppprted by fw\0".as_ptr()) as *const u8), ((b"cm_akm_roam_allowed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    fw_akm_bitmap = (((*(mlme_obj)).cfg).lfr).fw_akm_bitmap;
    if (((((akm) & ((4194304 as i32)))) != 0) && ((!((((fw_akm_bitmap) & ((((16 as i32)) as u32)))) != 0)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: OWE Roaming not suppprted by fw\0".as_ptr()) as *const u8), ((b"cm_akm_roam_allowed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (((((akm) & ((1024 as i32)))) != 0) && ((!(((if (((fw_akm_bitmap) & ((((8 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Roaming not suppprted for SAE connection\0".as_ptr()) as *const u8), ((b"cm_akm_roam_allowed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (((((((akm) & ((134217728 as i32)))) != 0) || ((((akm) & ((268435456 as i32)))) != 0))) && ((!(((if (((fw_akm_bitmap) & ((((64 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Roaming not supported for SAE EXT akm\0".as_ptr()) as *const u8), ((b"cm_akm_roam_allowed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (((((((akm) & ((65536 as i32)))) != 0) || ((((akm) & ((131072 as i32)))) != 0))) && ((!((((fw_akm_bitmap) & ((((32 as i32)) as u32)))) != 0)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Roaming not supported for SUITEB connection\0".as_ptr()) as *const u8), ((b"cm_akm_roam_allowed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (((((akm) & ((2048 as i32)))) != 0) && ((!(((if (((fw_akm_bitmap) & ((((1 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Roaming not suppprted for FT SAE akm\0".as_ptr()) as *const u8), ((b"cm_akm_roam_allowed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (((((akm) & ((16777216 as i32)))) != 0) && ((!((((fw_akm_bitmap) & ((((2 as i32)) as u32)))) != 0)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Roaming not suppprted for FT Suite-B akm\0".as_ptr()) as *const u8), ((b"cm_akm_roam_allowed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (((((((akm) & ((2097152 as i32)))) != 0) || ((((akm) & ((1048576 as i32)))) != 0))) && ((!((((fw_akm_bitmap) & ((((4 as i32)) as u32)))) != 0)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Roaming not suppprted for FT FILS akm\0".as_ptr()) as *const u8), ((b"cm_akm_roam_allowed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 3977
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_set_roam_scan_high_rssi_offset(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut param_value: u8) -> u32 {
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut roam_rssi_params: *mut wlan_roam_offload_scan_rssi_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_offload_scan_rssi_params);
    let mut status: u32 = 0 as u32;
    '__lbl_rel_vdev_ref: {
        status = (((4 as i32)) as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_set_roam_scan_high_rssi_offset\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_set_roam_scan_high_rssi_offset\0".as_ptr()) as *const u8), (((3993 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            break '__lbl_rel_vdev_ref;
        }
        roam_rssi_params = ((__qdf_mem_malloc((108u64), ((b"cm_set_roam_scan_high_rssi_offset\0".as_ptr()) as *const u8), (((3997 as i32)) as u32))) as *mut wlan_roam_offload_scan_rssi_params);
        if (!(!(roam_rssi_params).is_null())) {
            break '__lbl_rel_vdev_ref;
        }
        wlan_cm_set_roam_scan_high_rssi_offset(psoc, param_value);
        qdf_mem_zero(((roam_rssi_params) as *mut core::ffi::c_void), (((108u64)) as u32));
        cm_roam_scan_offload_rssi_thresh(psoc, vdev_id, roam_rssi_params, rso_cfg);
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev:%d Configured high RSSI delta=%d, 5 GHZ roam flag=%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(roam_rssi_params)).hi_rssi_scan_rssi_delta, (((*(roam_rssi_params)).flags) & ((((1 as i32)) as u32))));
        status = wlan_cm_tgt_send_roam_scan_offload_rssi_params(vdev, roam_rssi_params);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to set roam scan high RSSI offset\0".as_ptr()) as *const u8), ((b"cm_set_roam_scan_high_rssi_offset\0".as_ptr()) as *const u8));
        }
        __qdf_mem_free(((roam_rssi_params) as *mut core::ffi::c_void));
    } // label: rel_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return status;
    0 as u32
}

// source line 4025
unsafe extern "C" fn cm_is_adaptive_11r_roam_supported(mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut rso_cfg: *mut rso_config) -> bool {
    if (*(rso_cfg)).is_adaptive_11r_connection {
        return (((*(mlme_obj)).cfg).lfr).tgt_adaptive_11r_cap;
    }
    return ((1 as i32)) != 0;
}

// source line 4044
unsafe extern "C" fn cm_roam_cmd_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut command: u8, mut reason: u8) -> u32 {
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut p2p_disable_sta_roaming: bool = ((0 as i32)) != 0;
    let mut nan_disable_sta_roaming: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_cmd_allowed\0".as_ptr()) as *const u8), (((4054 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_cmd_allowed\0".as_ptr()) as *const u8), (((4058 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"RSO Command %d, vdev %d, Reason %d\0".as_ptr()) as *const u8), ((command) as i32), ((vdev_id) as i32), ((reason) as i32));
    if (((!(cm_is_vdev_connected(vdev)))) && (((((((((command) as i32)) == ((4 as i32)))) || (((((command) as i32)) == ((1 as i32)))))) || (((((command) as i32)) == ((3 as i32))))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev not in connected state and command %d \0".as_ptr()) as *const u8), ((command) as i32));
        return (((16 as i32)) as u32);
    }
    if (!(cm_is_adaptive_11r_roam_supported(mlme_obj, rso_cfg))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Adaptive 11r Roaming not suppprted by fw\0".as_ptr()) as *const u8), ((b"cm_roam_cmd_allowed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    status = cm_akm_roam_allowed(psoc, vdev);
    if (((0 as u32)) != (status)) {
        return status;
    }
    p2p_disable_sta_roaming = (((((cfg_p2p_is_roam_config_disabled(psoc)) as i32)) != 0) && ((((policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) || ((policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0))));
    nan_disable_sta_roaming = (((((cfg_nan_is_roam_config_disabled(psoc)) as i32)) != 0) && ((policy_mgr_mode_specific_connection_count(psoc, (((4 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0));
    if ((((((((command) as i32)) == ((1 as i32)))) || (((((command) as i32)) == ((4 as i32)))))) && ((((((p2p_disable_sta_roaming) as i32)) != 0) || ((((nan_disable_sta_roaming) as i32)) != 0)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: roaming not supported for active %s connection\0".as_ptr()) as *const u8), ((b"cm_roam_cmd_allowed\0".as_ptr()) as *const u8), (if (((p2p_disable_sta_roaming) as i32)) != 0 { ((b"p2p\0".as_ptr()) as *mut u8) } else { ((b"ndi\0".as_ptr()) as *mut u8) }));
        return (((16 as i32)) as u32);
    }
    if (((((((((cm_is_vdev_disconnecting(vdev)) as i32)) != 0) || ((((cm_is_vdev_disconnected(vdev)) as i32)) != 0))) && (((((command) as i32)) != ((2 as i32)))))) && (((((reason) as i32)) != ((29 as i32))))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Scan Command not sent to FW and cmd=%d\0".as_ptr()) as *const u8), ((b"cm_roam_cmd_allowed\0".as_ptr()) as *const u8), ((command) as i32));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4123
unsafe extern "C" fn cm_is_rso_allowed(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut command: u8, mut reason: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d: vdev not found\0".as_ptr()) as *const u8), ((b"cm_is_rso_allowed\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    status = cm_roam_cmd_allowed(psoc, vdev, command, reason);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return status;
}

// source line 4142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_sta_sta_roaming_enablement(mut psoc: *mut wlan_objmgr_psoc, mut curr_vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut sta_count: u32 = 0 as u32;
    let mut conn_idx: u32 = 0 as u32;
    let mut dual_sta_policy: *mut dual_sta_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dual_sta_policy);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut temp_vdev_id: u8 = 0 as u8;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    '__lbl_rel_ref: {
        conn_idx = (0 as u32);
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_handle_sta_sta_roaming_enablement\0".as_ptr()) as *const u8), (((4153 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, curr_vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev object is NULL\0".as_ptr()) as *const u8));
            return;
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            break '__lbl_rel_ref;
        }
        dual_sta_policy = (((&raw mut (((*(mlme_obj)).cfg).gen).dual_sta_policy)) as *mut dual_sta_policy);
        sta_count = policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32));
        if (!((((((wlan_mlme_get_dual_sta_roaming_enabled(psoc)) as i32)) != 0) && (((sta_count) >= ((((2 as i32)) as u32))))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Dual sta roaming is not enabled or count:%d\0".as_ptr()) as *const u8), sta_count);
            break '__lbl_rel_ref;
        }
        if policy_mgr_concurrent_sta_on_different_mac(psoc) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"After roam on vdev_id:%d, sta concurrency on different mac:%d\0".as_ptr()) as *const u8), ((curr_vdev_id) as i32), sta_count);
            {
                conn_idx = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_idx; let __nv = (__old).wrapping_add(1); conn_idx = __nv; __old }; }
                    if !(((conn_idx) < (sta_count))) { break '__kf_loop_1; }
                    temp_vdev_id = (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((conn_idx) as isize));
                    wlan_cm_roam_activate_pcl_per_vdev(psoc, temp_vdev_id, ((1 as i32)) != 0);
                    policy_mgr_set_pcl_for_existing_combo(psoc, (0 as u32), temp_vdev_id);
                    if ((((temp_vdev_id) as i32)) != (((curr_vdev_id) as i32))) {
                        if_mgr_enable_roaming(pdev, vdev, (((32 as i32)) as u32));
                    }
                }
            }
        } else {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"After roam STA + STA concurrency is in MCC/SCC\0".as_ptr()) as *const u8));
        }
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 4203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_send_rso_cmd(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut rso_command: u8, mut reason: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    status = cm_is_rso_allowed(psoc, vdev_id, rso_command, reason);
    if ((status) == ((((11 as i32)) as u32))) {
        return (0 as u32);
    }
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: not allowed\0".as_ptr()) as *const u8));
        return status;
    }
    if wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: skip RSO cmd for link vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (0 as u32);
    }
    if ((((rso_command) as i32)) != ((2 as i32))) {
        cm_roam_offload_per_config(psoc, vdev_id);
    }
    if ((((rso_command) as i32)) == ((1 as i32))) {
        status = cm_roam_start_req(psoc, vdev_id, reason);
    } else {
        if ((((rso_command) as i32)) == ((4 as i32))) {
            status = cm_roam_update_config_req(psoc, vdev_id, reason);
        } else {
            if ((((rso_command) as i32)) == ((3 as i32))) {
                status = cm_roam_restart_req(psoc, vdev_id, reason);
            } else {
                if ((((rso_command) as i32)) == ((5 as i32))) {
                    status = cm_roam_abort_req(psoc, vdev_id, reason);
                } else {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: invalid RSO command %d\0".as_ptr()) as *const u8), ((rso_command) as i32));
                }
            }
        }
    }
    return status;
}

// source line 4257
unsafe extern "C" fn cm_roam_switch_to_rso_stop(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut reason: u8, mut send_resp: *mut bool, mut start_timer: bool) -> u32 {
    let mut cur_state: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cur_state = mlme_get_roam_state(psoc, vdev_id);
    match ((cur_state) as i128) {
        2 | 4 | 5 => '__kf_sw_1: {
            status = cm_roam_stop_req(psoc, vdev_id, reason, send_resp, start_timer);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: Unable to switch to RSO STOP State\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_rso_stop\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    mlme_set_roam_state(psoc, vdev_id, (((3 as i32)) as u32));
    return (0 as u32);
}

// source line 4304
unsafe extern "C" fn cm_roam_switch_to_deinit(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut cur_state: u32 = mlme_get_roam_state(psoc, vdev_id);
    let mut sup_disabled_roam: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    match ((cur_state) as i128) {
        2 | 4 | 5 => '__kf_sw_1: {
            cm_roam_switch_to_rso_stop(pdev, vdev_id, reason, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            sup_disabled_roam = mlme_get_supplicant_disabled_roaming(psoc, vdev_id);
            if sup_disabled_roam {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev[%d]: supplicant disabled roam. clear roam scan mode\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_deinit\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                status = cm_roam_stop_req(psoc, vdev_id, (((4 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: Unable to clear roam scan mode\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_deinit\0".as_ptr()) as *const u8));
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            mlme_set_roam_state(psoc, vdev_id, (0 as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    status = cm_roam_init_req(psoc, vdev_id, ((0 as i32)) != 0);
    if (((0 as u32)) != (status)) {
        return status;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if !(vdev).is_null() {
        wlan_cm_clear_roam_offload_bssid(vdev);
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    }
    mlme_set_roam_state(psoc, vdev_id, (0 as u32));
    mlme_clear_rso_disabled_bitmap(psoc, vdev_id);
    wlan_cm_roam_activate_pcl_per_vdev(psoc, vdev_id, ((0 as i32)) != 0);
    if ((((((reason) as i32)) != ((46 as i32)))) && (((((reason) as i32)) != ((54 as i32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev_id:%d enable roaming on other connected sta - reason:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((reason) as i32));
        wlan_cm_enable_roaming_on_connected_sta(pdev, vdev_id);
    }
    return (0 as u32);
}

// source line 4407
unsafe extern "C" fn cm_roam_switch_to_init(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut cur_state: u32 = 0 as u32;
    let mut temp_vdev_id: u8 = 0 as u8;
    let mut roam_enabled_vdev_id: u8 = 0 as u8;
    let mut roaming_bitmap: u32 = 0 as u32;
    let mut dual_sta_roam_active: bool = false;
    let mut usr_disabled_roaming: bool = false;
    let mut sta_concurrency_is_with_different_mac: bool = false;
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut dual_sta_policy: *mut dual_sta_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dual_sta_policy);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_switch_to_init\0".as_ptr()) as *const u8), (((4425 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    dual_sta_policy = (((&raw mut (((*(mlme_obj)).cfg).gen).dual_sta_policy)) as *mut dual_sta_policy);
    dual_sta_roam_active = wlan_mlme_get_dual_sta_roaming_enabled(psoc);
    sta_concurrency_is_with_different_mac = policy_mgr_concurrent_sta_on_different_mac(psoc);
    cur_state = mlme_get_roam_state(psoc, vdev_id);
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: dual_sta_roam_active:%d, sta concurrency on different mac:%d, state:%d\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_init\0".as_ptr()) as *const u8), ((dual_sta_roam_active) as i32), ((sta_concurrency_is_with_different_mac) as i32), cur_state);
    match ((cur_state) as i128) {
        0 => '__kf_sw_1: {
            roaming_bitmap = mlme_get_roam_trigger_bitmap(psoc, vdev_id);
            if (!((roaming_bitmap) != 0)) {
                qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: CM_RSO: Cannot change to INIT state for vdev[%d]\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_init\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                return (((16 as i32)) as u32);
            }
            if (((((dual_sta_roam_active) as i32)) != 0) && ((((sta_concurrency_is_with_different_mac) as i32)) != 0)) {
                qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: sta concurrency on different mac\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_init\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            }
            temp_vdev_id = policy_mgr_get_roam_enabled_sta_session_id(psoc, vdev_id);
            if (((!(dual_sta_roam_active))) && (((((temp_vdev_id) as i32)) != ((255 as i32))))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Do not enable RSO on %d, RSO is enabled on %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((temp_vdev_id) as i32));
                return (((16 as i32)) as u32);
            }
            if (((((wlan_mlme_is_primary_interface_configured(psoc)) as i32)) != 0) && (((((reason) as i32)) != ((46 as i32))))) {
                qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: STA + STA concurrency with a primary iface, have roaming enabled on both interfaces\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_init\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            }
            if ((((temp_vdev_id) as i32)) != ((255 as i32))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Interface vdev_id: %d, roaming enabled on vdev_id: %d, reason:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((temp_vdev_id) as i32), ((reason) as i32));
                if ((((reason) as i32)) == ((46 as i32))) {
                    cm_roam_state_change(pdev, temp_vdev_id, (0 as u32), reason, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
                } else {
                    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: CM_RSO: Roam module already initialized on vdev:[%d]\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_init\0".as_ptr()) as *const u8), ((temp_vdev_id) as i32));
                    return (((16 as i32)) as u32);
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            mlme_set_roam_state(psoc, vdev_id, (((1 as i32)) as u32));
            return (0 as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev:%d is null\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_init\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if (!(cm_is_vdev_connected(vdev))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"CM_RSO: vdev:%d RSO Init received in non-connected state\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    status = cm_roam_init_req(psoc, vdev_id, ((1 as i32)) != 0);
    if (((0 as u32)) != (status)) {
        return status;
    }
    mlme_set_roam_state(psoc, vdev_id, (((1 as i32)) as u32));
    roam_enabled_vdev_id = policy_mgr_get_roam_enabled_sta_session_id(psoc, vdev_id);
    if ((((((((roam_enabled_vdev_id) as i32)) != ((255 as i32)))) && ((((dual_sta_roam_active) as i32)) != 0))) && ((((sta_concurrency_is_with_different_mac) as i32)) != 0)) {
        wlan_cm_roam_activate_pcl_per_vdev(psoc, vdev_id, ((1 as i32)) != 0);
    }
    policy_mgr_set_pcl_for_existing_combo(psoc, (0 as u32), vdev_id);
    wlan_mlme_get_usr_disabled_roaming(psoc, (((&raw mut (usr_disabled_roaming))) as *mut bool));
    if usr_disabled_roaming {
        status = cm_roam_send_disable_config(psoc, vdev_id, (((1 as i32)) as u8));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: fast roaming disable failed. status %d\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_init\0".as_ptr()) as *const u8), status);
        }
    }
    return (0 as u32);
}

// source line 4597
unsafe extern "C" fn cm_roam_switch_to_rso_enable(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut cur_state: u32 = 0 as u32;
    let mut new_roam_state: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut control_bitmap: u8 = 0 as u8;
    let mut sup_disabled_roaming: bool = false;
    let mut rso_allowed: bool = false;
    let mut rso_command: u8 = (((1 as i32)) as u8);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    wlan_mlme_get_roam_scan_offload_enabled(psoc, (((&raw mut (rso_allowed))) as *mut bool));
    sup_disabled_roaming = mlme_get_supplicant_disabled_roaming(psoc, vdev_id);
    control_bitmap = mlme_get_rso_disabled_bitmap(psoc, vdev_id);
    cur_state = mlme_get_roam_state(psoc, vdev_id);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"CM_RSO: vdev%d: cur_state : %d reason:%d control_bmap:0x%x sup_disabled_roam:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), cur_state, ((reason) as i32), ((control_bitmap) as i32), ((sup_disabled_roaming) as i32));
    match ((cur_state) as i128) {
        1 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            status = cm_roam_switch_to_init(pdev, vdev_id, reason);
            if (((0 as u32)) != (status)) {
                return status;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rso_command = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (((((sup_disabled_roaming) as i32)) != 0) || ((((control_bitmap) as i32)) != 0)) {
                new_roam_state = (((3 as i32)) as u32);
            } else {
                new_roam_state = (((2 as i32)) as u32);
            }
            mlme_set_roam_state(psoc, vdev_id, new_roam_state);
            return (0 as u32);
        },
        5 => '__kf_sw_1: {
            if ((((reason) as i32)) == ((53 as i32))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Roam synch in progress, drop Roam abort\0".as_ptr()) as *const u8));
                return (0 as u32);
            }
            if (((((sup_disabled_roaming) as i32)) != 0) || ((((control_bitmap) as i32)) != 0)) {
                new_roam_state = (((3 as i32)) as u32);
                mlme_set_roam_state(psoc, vdev_id, new_roam_state);
                return (0 as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    if (!(rso_allowed)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: RSO disabled via INI\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (control_bitmap) != 0 {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: RSO Disabled internally: vdev[%d] bitmap[0x%x]\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((control_bitmap) as i32));
        return (((16 as i32)) as u32);
    }
    status = cm_roam_send_rso_cmd(psoc, vdev_id, rso_command, reason);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: vdev:%d RSO start failed\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_rso_enable\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return status;
    }
    mlme_set_roam_state(psoc, vdev_id, (((2 as i32)) as u32));
    if wlan_mlme_is_pmk_set_deferred(psoc, vdev_id) {
        cm_roam_send_rso_cmd(psoc, vdev_id, (((4 as i32)) as u8), (((37 as i32)) as u8));
        wlan_mlme_defer_pmk_set_in_roaming(psoc, vdev_id, ((0 as i32)) != 0);
    }
    if (!(sup_disabled_roaming)) {
        return (0 as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: RSO disabled by Supplicant on vdev[%d]\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    return cm_roam_state_change(pdev, vdev_id, (((3 as i32)) as u32), (((39 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
}

// source line 4736
unsafe extern "C" fn cm_roam_switch_to_roam_start(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut cur_state: u32 = mlme_get_roam_state(psoc, vdev_id);
    let __kf_sw_s_1: usize = match ((cur_state) as i128) {
        4 => 0,
        2 => 1,
        3 => 2,
        1 => 3,
        0 => 4,
        5 => 5,
        _ => 6,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Roam started already on vdev[%d]\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            mlme_set_roam_state(psoc, vdev_id, (((4 as i32)) as u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            if (((((mlme_get_supplicant_disabled_roaming(psoc, vdev_id)) as i32)) != 0) && ((((wlan_cm_roaming_in_progress(pdev, vdev_id)) as i32)) != 0)) {
                mlme_set_roam_state(psoc, vdev_id, (((4 as i32)) as u32));
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 6 {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: Roaming start received in invalid state: %d\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_roam_start\0".as_ptr()) as *const u8), cur_state);
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 4788
unsafe extern "C" fn cm_roam_switch_to_roam_sync(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut cur_state: u32 = mlme_get_roam_state(psoc, vdev_id);
    let mut status: u32 = 0 as u32;
    match ((cur_state) as i128) {
        2 | 4 => '__kf_sw_1: {
            if (!(cm_is_vdevid_active(pdev, vdev_id))) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: STA not in connected state\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_roam_sync\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            mlme_set_roam_state(psoc, vdev_id, (((5 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (((((mlme_get_supplicant_disabled_roaming(psoc, vdev_id)) as i32)) != 0) && ((((wlan_cm_roaming_in_progress(pdev, vdev_id)) as i32)) != 0)) {
                mlme_set_roam_state(psoc, vdev_id, (((5 as i32)) as u32));
                break '__kf_sw_1;
            }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: ROAM_SYNCH received in state: %d\0".as_ptr()) as *const u8), cur_state);
            status = cm_roam_stop_req(psoc, vdev_id, (((36 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: Unable to process RSO STOP req\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_roam_sync\0".as_ptr()) as *const u8));
            }
            return (((16 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: Roam synch not allowed in [%d] state\0".as_ptr()) as *const u8), ((b"cm_roam_switch_to_roam_sync\0".as_ptr()) as *const u8), cur_state);
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 4881
unsafe extern "C" fn get_rso_arg1(mut request_st: u32, mut cur_st: u32, mut new_st: u32, mut status: u32) -> u32 {
    let mut rso_arg1: rso_rec_arg1 = core::mem::zeroed::<rso_rec_arg1>();
    (rso_arg1).value = (0 as u32);
    rso_rec_arg1::__bf_set_request_st((((&raw mut (rso_arg1))) as *mut rso_rec_arg1), request_st);
    rso_rec_arg1::__bf_set_cur_st((((&raw mut (rso_arg1))) as *mut rso_rec_arg1), cur_st);
    rso_rec_arg1::__bf_set_new_st((((&raw mut (rso_arg1))) as *mut rso_rec_arg1), new_st);
    rso_rec_arg1::__bf_set_status((((&raw mut (rso_arg1))) as *mut rso_rec_arg1), status);
    return (rso_arg1).value;
}

// source line 4927
unsafe extern "C" fn get_rso_arg2(mut is_up: bool, mut supp_dis_roam: bool, mut roam_progress: bool, mut ctrl_bitmap: u8, mut reason: u8) -> u32 {
    let mut rso_arg2: rso_rec_arg2 = core::mem::zeroed::<rso_rec_arg2>();
    (rso_arg2).value = (0 as u32);
    if is_up {
        rso_rec_arg2::__bf_set_is_up((((&raw mut (rso_arg2))) as *mut rso_rec_arg2), (((1 as i32)) as u32));
    }
    if supp_dis_roam {
        rso_rec_arg2::__bf_set_supp_dis_roam((((&raw mut (rso_arg2))) as *mut rso_rec_arg2), (((1 as i32)) as u32));
    }
    if roam_progress {
        rso_rec_arg2::__bf_set_roam_progress((((&raw mut (rso_arg2))) as *mut rso_rec_arg2), (((1 as i32)) as u32));
    }
    rso_rec_arg2::__bf_set_ctrl_bitmap((((&raw mut (rso_arg2))) as *mut rso_rec_arg2), ((ctrl_bitmap) as u32));
    rso_rec_arg2::__bf_set_reason((((&raw mut (rso_arg2))) as *mut rso_rec_arg2), ((reason) as u32));
    return (rso_arg2).value;
}

// source line 4963
unsafe extern "C" fn cm_record_state_change(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut cur_st: u32, mut requested_state: u32, mut reason: u8, mut is_up: bool, mut status: u32) {
    let mut new_state: u32 = 0 as u32;
    let mut supp_dis_roam: bool = false;
    let mut roam_progress: bool = false;
    let mut control_bitmap: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    new_state = mlme_get_roam_state(psoc, vdev_id);
    control_bitmap = mlme_get_rso_disabled_bitmap(psoc, vdev_id);
    supp_dis_roam = mlme_get_supplicant_disabled_roaming(psoc, vdev_id);
    roam_progress = wlan_cm_roaming_in_progress(pdev, vdev_id);
    wlan_rec_debug_log((((1 as i32)) as u32), vdev_id, (((25 as i32)) as u8), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), get_rso_arg1(requested_state, cur_st, new_state, status), get_rso_arg2(is_up, supp_dis_roam, roam_progress, control_bitmap, reason));
}

// source line 5018
unsafe extern "C" fn cm_mlo_roam_switch_for_link(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut cur_state: u32 = mlme_get_roam_state(psoc, vdev_id);
    if ((((((((reason) as i32)) != ((52 as i32)))) && (((((reason) as i32)) != ((53 as i32)))))) && (((((reason) as i32)) != ((55 as i32))))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"CM_RSO: link vdev:%d state switch received with invalid reason:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((reason) as i32));
        return (((16 as i32)) as u32);
    }
    if ((((reason) as i32)) == ((55 as i32))) {
        mlme_set_roam_state(psoc, vdev_id, (0 as u32));
        return (0 as u32);
    }
    match ((cur_state) as i128) {
        0 => '__kf_sw_1: {
            mlme_set_roam_state(psoc, vdev_id, (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            mlme_set_roam_state(psoc, vdev_id, (0 as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ROAM: vdev:%d MLO Roam synch not allowed in [%d] state reason:%d\0".as_ptr()) as *const u8), ((b"cm_mlo_roam_switch_for_link\0".as_ptr()) as *const u8), ((vdev_id) as i32), cur_state, ((reason) as i32));
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 5059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_mlo_rso_state_change(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: *mut u8, mut requested_state: u32, mut reason: u8, mut is_rso_skip: *mut bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_end: {
        status = (0 as u32);
        assoc_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        psoc = wlan_pdev_get_psoc(pdev);
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, (*(vdev_id)), (((2 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return (((16 as i32)) as u32);
        }
        if (((((wlan_vdev_mlme_get_is_mlo_vdev(psoc, (*(vdev_id)))) as i32)) != 0) && ((((mlo_mgr_is_link_switch_in_progress(vdev)) as i32)) != 0)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: Link switch in prog! skip RSO cmd:%d on vdev %d\0".as_ptr()) as *const u8), requested_state, (((*(vdev_id))) as i32));
            (*(is_rso_skip)) = ((1 as i32)) != 0;
            break '__lbl_end;
        }
        if (((((((wlan_vdev_mlme_get_is_mlo_vdev(psoc, (*(vdev_id)))) as i32)) != 0) && ((((cm_is_vdev_disconnecting(vdev)) as i32)) != 0))) && (((((((reason) as i32)) == ((4 as i32)))) || (((((reason) as i32)) == ((48 as i32))))))) {
            if (((!(wlan_vdev_mlme_get_is_mlo_link(psoc, (*(vdev_id)))))) && ((((wlan_is_roaming_enabled(pdev, (*(vdev_id)))) as i32)) != 0)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: Process RSO cmd:%d on assoc vdev : %d\0".as_ptr()) as *const u8), requested_state, (((*(vdev_id))) as i32));
                (*(is_rso_skip)) = ((0 as i32)) != 0;
            } else {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: skip RSO cmd:%d on assoc vdev %d\0".as_ptr()) as *const u8), requested_state, (((*(vdev_id))) as i32));
                (*(is_rso_skip)) = ((1 as i32)) != 0;
            }
        }
        if (((((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((mlo_check_if_all_vdev_up(vdev)) as i32)) != 0))) && (((((reason) as i32)) == ((56 as i32))))) {
            assoc_vdev = wlan_mlo_get_assoc_link_vdev(vdev);
            if (!(!(assoc_vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc vdev is NULL\0".as_ptr()) as *const u8), ((b"cm_handle_mlo_rso_state_change\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_end;
            }
            (*(is_rso_skip)) = ((0 as i32)) != 0;
            (*(vdev_id)) = wlan_vdev_get_id(assoc_vdev);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO_CSA: Send RSO on assoc vdev %d\0".as_ptr()) as *const u8), (((*(vdev_id))) as i32));
            break '__lbl_end;
        }
        if (!(wlan_vdev_mlme_get_is_mlo_link(wlan_pdev_get_psoc(pdev), (*(vdev_id))))) {
            break '__lbl_end;
        }
        if ((((((reason) as i32)) == ((52 as i32)))) || (((((reason) as i32)) == ((53 as i32))))) {
            status = cm_mlo_roam_switch_for_link(pdev, (*(vdev_id)), reason);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: update rso state on link vdev %d\0".as_ptr()) as *const u8), (((*(vdev_id))) as i32));
            (*(is_rso_skip)) = ((1 as i32)) != 0;
        } else {
            if ((((((((reason) as i32)) == ((4 as i32)))) || (((((reason) as i32)) == ((48 as i32)))))) && ((((cm_is_vdev_disconnecting(vdev)) as i32)) != 0)) {
                assoc_vdev = wlan_mlo_get_assoc_link_vdev(vdev);
                if (!(!(assoc_vdev).is_null())) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc vdev is NULL\0".as_ptr()) as *const u8), ((b"cm_handle_mlo_rso_state_change\0".as_ptr()) as *const u8));
                    status = (((16 as i32)) as u32);
                    break '__lbl_end;
                }
                (*(vdev_id)) = wlan_vdev_get_id(assoc_vdev);
                (*(is_rso_skip)) = ((0 as i32)) != 0;
                __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: process RSO stop on assoc vdev %d\0".as_ptr()) as *const u8), (((*(vdev_id))) as i32));
                break '__lbl_end;
            } else {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: skip RSO cmd on link vdev %d\0".as_ptr()) as *const u8), (((*(vdev_id))) as i32));
                (*(is_rso_skip)) = ((1 as i32)) != 0;
            }
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
    0 as u32
}

// source line 5162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_state_change(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut requested_state: u32, mut reason: u8, mut send_resp: *mut bool, mut start_timer: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_up: bool = false;
    let mut is_rso_skip: bool = false;
    let mut cur_state: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_end: {
        '__lbl_release_ref: {
            status = (0 as u32);
            is_rso_skip = ((0 as i32)) != 0;
            psoc = wlan_pdev_get_psoc(pdev);
            if (!(!(psoc).is_null())) {
                return (((4 as i32)) as u32);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((2 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                return status;
            }
            if wlan_vdev_mlme_is_mlo_vdev(vdev) {
                is_up = mlo_check_if_all_vdev_up(vdev);
            } else {
                is_up = (((0 as u32)) == (wlan_vdev_is_up(vdev)));
            }
            wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
            if ((((((requested_state) != ((0 as u32)))) && (((requested_state) != ((((3 as i32)) as u32)))))) && ((!(is_up)))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: roam state(%d) change requested in non-connected state\0".as_ptr()) as *const u8), requested_state);
                break '__lbl_end;
            }
            status = cm_handle_mlo_rso_state_change(pdev, (((&raw mut (vdev_id))) as *mut u8), requested_state, reason, (((&raw mut (is_rso_skip))) as *mut bool));
            if is_rso_skip {
                return status;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev:%d\0".as_ptr()) as *const u8), ((b"cm_roam_state_change\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_end;
            }
            status = cm_roam_acquire_lock(vdev);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to acquire lock, status: %d\0".as_ptr()) as *const u8), ((b"cm_roam_state_change\0".as_ptr()) as *const u8), status);
                break '__lbl_release_ref;
            }
            match ((requested_state) as i128) {
                0 => '__kf_sw_1: {
                    status = cm_roam_switch_to_deinit(pdev, vdev_id, reason);
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    status = cm_roam_switch_to_init(pdev, vdev_id, reason);
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    status = cm_roam_switch_to_rso_enable(pdev, vdev_id, reason);
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    status = cm_roam_switch_to_rso_stop(pdev, vdev_id, reason, send_resp, start_timer);
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    status = cm_roam_switch_to_roam_start(pdev, vdev_id, reason);
                    break '__kf_sw_1;
                },
                5 => '__kf_sw_1: {
                    status = cm_roam_switch_to_roam_sync(pdev, vdev_id, reason);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: Invalid roam state %d\0".as_ptr()) as *const u8), requested_state);
                    break '__kf_sw_1;
                },
            }
            cm_roam_release_lock(vdev);
        } // label: release_ref
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    } // label: end
    cur_state = mlme_get_roam_state(psoc, vdev_id);
    cm_record_state_change(pdev, vdev_id, cur_state, requested_state, reason, is_up, status);
    return status;
    0 as u32
}

// source line 5252
unsafe extern "C" fn cm_roam_channels_filter_by_current_band(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut in_chan_freq_list: *mut u32, mut in_num_chan: u8, mut out_chan_freq_list: *mut u32, mut merged_num_chan: *mut u8) -> u32 {
    let mut i: u8 = (0 as u8);
    let mut num_chan: u8 = (0 as u8);
    let mut curr_ap_op_chan_freq: u32 = wlan_get_operation_chan_freq_vdev_id(pdev, vdev_id);
    if (!(!(in_chan_freq_list).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!(!(out_chan_freq_list).is_null())) {
        return (((4 as i32)) as u32);
    }
    if ((((in_num_chan) as i32)) > ((100 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong Number of Input Channels %d\0".as_ptr()) as *const u8), ((b"cm_roam_channels_filter_by_current_band\0".as_ptr()) as *const u8), ((in_num_chan) as i32));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((in_num_chan) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_same_band_freqs(curr_ap_op_chan_freq, (*(in_chan_freq_list).wrapping_offset((i) as isize))) {
                (*(out_chan_freq_list).wrapping_offset((num_chan) as isize)) = (*(in_chan_freq_list).wrapping_offset((i) as isize));
                { let __old = num_chan; let __nv = (__old).wrapping_add(1); num_chan = __nv; __old };
            }
        }
    }
    (*(merged_num_chan)) = num_chan;
    return (0 as u32);
}

// source line 5290
unsafe extern "C" fn cm_roam_merge_channel_lists(mut in_chan_freq_list: *mut u32, mut in_num_chan: u8, mut out_chan_freq_list: *mut u32, mut out_num_chan: u8, mut merged_num_chan: *mut u8) -> u32 {
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    let mut num_chan: u8 = out_num_chan;
    if (!(!(in_chan_freq_list).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!(!(out_chan_freq_list).is_null())) {
        return (((4 as i32)) as u32);
    }
    if ((((in_num_chan) as i32)) > ((100 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong Number of Input Channels %d\0".as_ptr()) as *const u8), ((b"cm_roam_merge_channel_lists\0".as_ptr()) as *const u8), ((in_num_chan) as i32));
        return (((4 as i32)) as u32);
    }
    if ((((out_num_chan) as i32)) >= ((100 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong Number of Output Channels %d\0".as_ptr()) as *const u8), ((b"cm_roam_merge_channel_lists\0".as_ptr()) as *const u8), ((out_num_chan) as i32));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((in_num_chan) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((out_num_chan) as i32)))) { break '__kf_loop_2; }
                    if (((*(in_chan_freq_list).wrapping_offset((i) as isize))) == ((*(out_chan_freq_list).wrapping_offset((j) as isize)))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((j) as i32)) == (((out_num_chan) as i32))) {
                if ((*(in_chan_freq_list).wrapping_offset((i) as isize))) != 0 {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"Adding extra %d to roam channel list\0".as_ptr()) as *const u8), (*(in_chan_freq_list).wrapping_offset((i) as isize)));
                    (*(out_chan_freq_list).wrapping_offset((num_chan) as isize)) = (*(in_chan_freq_list).wrapping_offset((i) as isize));
                    { let __old = num_chan; let __nv = (__old).wrapping_add(1); num_chan = __nv; __old };
                }
            }
            if ((((num_chan) as i32)) >= ((100 as i32))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Merge Neighbor channel list reached Max limit %d\0".as_ptr()) as *const u8), ((in_num_chan) as i32));
                break '__kf_loop_1;
            }
        }
    }
    (*(merged_num_chan)) = num_chan;
    return (0 as u32);
}

// source line 5346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_create_roam_scan_channel_list(mut pdev: *mut wlan_objmgr_pdev, mut rso_cfg: *mut rso_config, mut vdev_id: u8, mut chan_freq_list: *mut u32, mut num_chan: u8, mut band: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut out_num_chan: u8 = 0 as u8;
    let mut in_chan_num: u8 = 0 as u8;
    let mut in_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u8 = 0 as u8;
    let mut freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tmp_chan_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut merged_out_chan_num: u8 = 0 as u8;
    let mut chan_lst: *mut rso_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_chan_info);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut reg: *mut wlan_mlme_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_reg);
    '__lbl_error: {
        status = (0 as u32);
        out_num_chan = (0 as u8);
        in_chan_num = num_chan;
        in_ptr = chan_freq_list;
        i = (0 as u8);
        merged_out_chan_num = (0 as u8);
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            return (((4 as i32)) as u32);
        }
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_create_roam_scan_channel_list\0".as_ptr()) as *const u8), (((5370 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            return (((4 as i32)) as u32);
        }
        reg = (((&raw mut ((*(mlme_obj)).cfg).reg)) as *mut wlan_mlme_reg);
        chan_lst = (((&raw mut (*(rso_cfg)).roam_scan_freq_lst)) as *mut rso_chan_info);
        if (((*(rso_cfg)).occupied_chan_lst).num_chan) != 0 {
            cm_roam_merge_channel_lists((((&raw mut ((*(rso_cfg)).occupied_chan_lst).freq_list)) as *mut u32), ((*(rso_cfg)).occupied_chan_lst).num_chan, in_ptr, in_chan_num, (((&raw mut (merged_out_chan_num))) as *mut u8));
            in_chan_num = merged_out_chan_num;
        }
        freq_list = ((__qdf_mem_malloc((400 as u64), ((b"cm_create_roam_scan_channel_list\0".as_ptr()) as *const u8), (((5391 as i32)) as u32))) as *mut u32);
        if (!(!(freq_list).is_null())) {
            return (((2 as i32)) as u32);
        }
        if ((band) == ((((1 as i32)) as u32))) {
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((in_chan_num) as i32)))) { break '__kf_loop_1; }
                    if (((((wlan_reg_is_24ghz_ch_freq((*(in_ptr).wrapping_offset((i) as isize)))) as i32)) != 0) && ((((wlan_roam_is_channel_valid(reg, (*(in_ptr).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                        (*(freq_list).wrapping_offset(({ let __old = out_num_chan; let __nv = (__old).wrapping_add(1); out_num_chan = __nv; __old }) as isize)) = (*(in_ptr).wrapping_offset((i) as isize));
                    }
                }
            }
        } else {
            if ((band) == ((((2 as i32)) as u32))) {
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((in_chan_num) as i32)))) { break '__kf_loop_2; }
                        if (((((((wlan_reg_is_5ghz_ch_freq((*(in_ptr).wrapping_offset((i) as isize)))) as i32)) != 0) && ((((wlan_roam_is_channel_valid(reg, (*(in_ptr).wrapping_offset((i) as isize)))) as i32)) != 0))) && ((!(wlan_reg_is_dfs_for_freq(pdev, (*(in_ptr).wrapping_offset((i) as isize))))))) {
                            (*(freq_list).wrapping_offset(({ let __old = out_num_chan; let __nv = (__old).wrapping_add(1); out_num_chan = __nv; __old }) as isize)) = (*(in_ptr).wrapping_offset((i) as isize));
                        }
                    }
                }
            } else {
                if ((band) == ((0 as u32))) {
                    {
                        i = (0 as u8);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < (((in_chan_num) as i32)))) { break '__kf_loop_3; }
                            if (((((wlan_roam_is_channel_valid(reg, (*(in_ptr).wrapping_offset((i) as isize)))) as i32)) != 0) && ((!(wlan_reg_is_dfs_for_freq(pdev, (*(in_ptr).wrapping_offset((i) as isize))))))) {
                                (*(freq_list).wrapping_offset(({ let __old = out_num_chan; let __nv = (__old).wrapping_add(1); out_num_chan = __nv; __old }) as isize)) = (*(in_ptr).wrapping_offset((i) as isize));
                            }
                        }
                    }
                } else {
                    qdf_trace_msg((((104 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid band, No operation carried out (Band %d)\0".as_ptr()) as *const u8), ((b"cm_create_roam_scan_channel_list\0".as_ptr()) as *const u8), band);
                    __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
                    return (((4 as i32)) as u32);
                }
            }
        }
        tmp_chan_freq_list = ((__qdf_mem_malloc((400 as u64), ((b"cm_create_roam_scan_channel_list\0".as_ptr()) as *const u8), (((5426 as i32)) as u32))) as *mut u32);
        if (!(!(tmp_chan_freq_list).is_null())) {
            __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        if ((((band) == ((0 as u32)))) && (((((((*(mlme_obj)).cfg).lfr).roam_intra_band) as i32)) != 0)) {
            cm_roam_channels_filter_by_current_band(pdev, vdev_id, freq_list, out_num_chan, tmp_chan_freq_list, (((&raw mut (out_num_chan))) as *mut u8));
        }
        if (out_num_chan) != 0 {
            cm_flush_roam_channel_list(chan_lst);
            (*(chan_lst)).freq_list = ((__qdf_mem_malloc(((((out_num_chan) as u64)).wrapping_mul((4u64))), ((b"cm_create_roam_scan_channel_list\0".as_ptr()) as *const u8), (((5450 as i32)) as u32))) as *mut u32);
            if (!(!((*(chan_lst)).freq_list).is_null())) {
                (*(chan_lst)).num_chan = (0 as u8);
                status = (((2 as i32)) as u32);
                break '__lbl_error;
            }
            {
                i = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((out_num_chan) as i32)))) { break '__kf_loop_4; }
                    (*((*(chan_lst)).freq_list).wrapping_offset((i) as isize)) = (*(tmp_chan_freq_list).wrapping_offset((i) as isize));
                }
            }
            (*(chan_lst)).num_chan = out_num_chan;
        }
    } // label: error
    __qdf_mem_free(((tmp_chan_freq_list) as *mut core::ffi::c_void));
    __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 5470
unsafe extern "C" fn cm_get_config_item_string(mut reason: u8) -> *const u8 {
    match ((((reason) as i32)) as i128) {
        3 => '__kf_sw_1: {
            return ((b"REASON_LOOKUP_THRESH_CHANGED\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"REASON_OPPORTUNISTIC_THRESH_DIFF_CHANGED\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"REASON_ROAM_RESCAN_RSSI_DIFF_CHANGED\0".as_ptr()) as *const u8);
        },
        20 => '__kf_sw_1: {
            return ((b"REASON_ROAM_BMISS_FIRST_BCNT_CHANGED\0".as_ptr()) as *const u8);
        },
        21 => '__kf_sw_1: {
            return ((b"REASON_ROAM_BMISS_FINAL_BCNT_CHANGED\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 5483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_neighbor_roam_update_config(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut value: u8, mut reason: u8) -> u32 {
    let mut old_value: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut cfg_params: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_neighbor_roam_update_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_neighbor_roam_update_config\0".as_ptr()) as *const u8), (((5503 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    cfg_params = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
    match ((((reason) as i32)) as i128) {
        3 => '__kf_sw_1: {
            old_value = (*(cfg_params)).neighbor_lookup_threshold;
            (*(cfg_params)).neighbor_lookup_threshold = value;
            (*(cfg_params)).next_rssi_threshold = value;
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            old_value = (*(cfg_params)).opportunistic_threshold_diff;
            (*(cfg_params)).opportunistic_threshold_diff = value;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            old_value = (*(cfg_params)).roam_rescan_rssi_diff;
            (*(cfg_params)).roam_rescan_rssi_diff = value;
            (*(rso_cfg)).rescan_rssi_delta = value;
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            old_value = (*(cfg_params)).roam_bmiss_first_bcn_cnt;
            (*(cfg_params)).roam_bmiss_first_bcn_cnt = value;
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            old_value = (*(cfg_params)).roam_bmiss_final_cnt;
            (*(cfg_params)).roam_bmiss_final_cnt = value;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Unknown update cfg reason\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
            return (((16 as i32)) as u32);
        },
    }
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"CONNECTED, send update cfg cmd\0".as_ptr()) as *const u8));
    wlan_roam_update_cfg(psoc, vdev_id, reason);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"LFR config for %s changed from %d to %d\0".as_ptr()) as *const u8), cm_get_config_item_string(reason), ((old_value) as i32), ((value) as i32));
    return (0 as u32);
}

// source line 5547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_flush_roam_channel_list(mut channel_info: *mut rso_chan_info) {
    if !((*(channel_info)).freq_list).is_null() {
        __qdf_mem_free((((*(channel_info)).freq_list) as *mut core::ffi::c_void));
        (*(channel_info)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        (*(channel_info)).num_chan = (0 as u8);
    }
}

// source line 5558
unsafe extern "C" fn cm_restore_default_roaming_params(mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut vdev: *mut wlan_objmgr_vdev) {
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut cfg_params: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    let mut current_band: u32 = (((7 as u64)) as u32);
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_restore_default_roaming_params\0".as_ptr()) as *const u8), (((5565 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return;
    }
    cfg_params = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
    (*(cfg_params)).enable_scoring_for_roam = (((*(mlme_obj)).cfg).roam_scoring).enable_scoring_for_roam;
    (*(cfg_params)).empty_scan_refresh_period = (((((*(mlme_obj)).cfg).lfr).empty_scan_refresh_period) as u16);
    (*(cfg_params)).full_roam_scan_period = (((*(mlme_obj)).cfg).lfr).roam_full_scan_period;
    (*(cfg_params)).neighbor_scan_period = (((*(mlme_obj)).cfg).lfr).neighbor_scan_timer_period;
    (*(cfg_params)).neighbor_lookup_threshold = (((((*(mlme_obj)).cfg).lfr).neighbor_lookup_rssi_threshold) as u8);
    (*(cfg_params)).next_rssi_threshold = (((((*(mlme_obj)).cfg).lfr).neighbor_lookup_rssi_threshold) as u8);
    (*(cfg_params)).roam_rssi_diff = (((*(mlme_obj)).cfg).lfr).roam_rssi_diff;
    (*(cfg_params)).roam_rssi_diff_6ghz = (((*(mlme_obj)).cfg).lfr).roam_rssi_diff_6ghz;
    (*(cfg_params)).roam_rssi_delta_6ghz_to_non_6ghz = (((*(mlme_obj)).cfg).lfr).roam_rssi_delta_6ghz_to_non_6ghz;
    (*(cfg_params)).bg_rssi_threshold = (((*(mlme_obj)).cfg).lfr).bg_rssi_threshold;
    (*(cfg_params)).max_chan_scan_time = (((((*(mlme_obj)).cfg).lfr).neighbor_scan_max_chan_time) as u32);
    (*(cfg_params)).passive_max_chan_time = (((*(mlme_obj)).cfg).lfr).passive_max_channel_time;
    (*(cfg_params)).roam_scan_home_away_time = (((*(mlme_obj)).cfg).lfr).roam_scan_home_away_time;
    (*(cfg_params)).roam_scan_n_probes = (((((*(mlme_obj)).cfg).lfr).roam_scan_n_probes) as u8);
    (*(cfg_params)).roam_scan_inactivity_time = (((*(mlme_obj)).cfg).lfr).roam_scan_inactivity_time;
    (*(cfg_params)).roam_inactive_data_packet_count = (((*(mlme_obj)).cfg).lfr).roam_inactive_data_packet_count;
    ucfg_reg_get_band(wlan_vdev_get_pdev(vdev), (((&raw mut (current_band))) as *mut u32));
    (*(rso_cfg)).roam_band_bitmask = current_band;
}

// source line 5606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_control_restore_default_config(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut chan_info: *mut rso_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_chan_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut cfg_params: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    '__lbl_out: {
        status = (((4 as i32)) as u32);
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            break '__lbl_out;
        }
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_control_restore_default_config\0".as_ptr()) as *const u8), (((5621 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            break '__lbl_out;
        }
        if (!((((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_scan_offload_enabled is not supported\0".as_ptr()) as *const u8), ((b"cm_roam_control_restore_default_config\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_roam_control_restore_default_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_out;
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_control_restore_default_config\0".as_ptr()) as *const u8), (((5636 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
            break '__lbl_out;
        }
        cfg_params = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
        chan_info = (((&raw mut (*(cfg_params)).pref_chan_info)) as *mut rso_chan_info);
        cm_flush_roam_channel_list(chan_info);
        chan_info = (((&raw mut (*(cfg_params)).specific_chan_info)) as *mut rso_chan_info);
        cm_flush_roam_channel_list(chan_info);
        mlme_reinit_control_config_lfr_params(psoc, (((&raw mut ((*(mlme_obj)).cfg).lfr)) as *mut wlan_mlme_lfr_cfg));
        cm_restore_default_roaming_params(mlme_obj, vdev);
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        if ((mlme_get_roam_state(psoc, vdev_id)) == ((((2 as i32)) as u32))) {
            cm_roam_send_rso_cmd(psoc, vdev_id, (((4 as i32)) as u8), (((9 as i32)) as u8));
            cm_roam_send_rso_cmd(psoc, vdev_id, (((4 as i32)) as u8), (((45 as i32)) as u8));
        }
        status = (0 as u32);
    } // label: out
    return status;
    0 as u32
}

// source line 5668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_pmk_cache_ft(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut pmk_cache: *mut wlan_crypto_pmksa) {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pmksa: wlan_crypto_pmksa = core::mem::zeroed::<wlan_crypto_pmksa>();
    let mut vdev_mode: u32 = 0 as u32;
    let mut src_cfg: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"cm_update_pmk_cache_ft\0".as_ptr()) as *const u8));
        return;
    }
    vdev_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((vdev_mode) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev mode is not STA\0".as_ptr()) as *const u8), ((b"cm_update_pmk_cache_ft\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return;
    }
    wlan_vdev_get_bss_peer_mac_for_pmksa(vdev, (((&raw mut (pmksa).bssid)) as *mut qdf_mac_addr));
    wlan_vdev_mlme_get_ssid(vdev, (((&raw mut (pmksa).ssid)) as *mut u8), (((&raw mut (pmksa).ssid_len)) as *mut u8));
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((20 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    if !(pmk_cache).is_null() {
        qdf_mem_copy((((((&raw mut (pmksa).cache_id)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pmk_cache)).cache_id)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u32));
    }
    if (src_cfg).bool_value {
        ((pmksa).mdid).mdie_present = (((1 as i32)) as u8);
        ((pmksa).mdid).mobility_domain = (((src_cfg).uint_value) as u16);
        __qdf_trace_noop((((104 as i32)) as u32), ((b"MDID:0x%x copied to PMKSA\0".as_ptr()) as *const u8), (src_cfg).uint_value);
        status = wlan_crypto_update_pmk_cache_ft(vdev, (((&raw mut (pmksa))) as *mut wlan_crypto_pmksa));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Failed to update the crypto table\0".as_ptr()) as *const u8));
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 5721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_lookup_pmkid_using_bssid(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut pmk_cache: *mut wlan_crypto_pmksa) -> bool {
    let mut pmksa: *mut wlan_crypto_pmksa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"cm_lookup_pmkid_using_bssid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    pmksa = wlan_crypto_get_pmksa(vdev, (((&raw mut (*(pmk_cache)).bssid)) as *mut qdf_mac_addr));
    if (!(!(pmksa).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    qdf_mem_copy((((((&raw mut (*(pmk_cache)).pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pmksa)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(pmk_cache)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pmksa)).pmk)) as *mut u8)) as *const core::ffi::c_void), (((*(pmksa)).pmk_len) as u32));
    (*(pmk_cache)).pmk_len = (*(pmksa)).pmk_len;
    (*(pmk_cache)).pmk_lifetime = (*(pmksa)).pmk_lifetime;
    (*(pmk_cache)).pmk_lifetime_threshold = (*(pmksa)).pmk_lifetime_threshold;
    (*(pmk_cache)).pmk_entry_ts = (*(pmksa)).pmk_entry_ts;
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return ((1 as i32)) != 0;
}

// source line 5759
unsafe extern "C" fn cm_roam_clear_is_disable_btm_flag(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    '__lbl_release_ref: {
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_roam_clear_is_disable_btm_flag\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_clear_is_disable_btm_flag\0".as_ptr()) as *const u8), (((5774 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev: %d rso_cfg is NULL\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_release_ref;
        }
        if (*(rso_cfg)).is_disable_btm {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev: %d clear is_disable_btm flag\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            (*(rso_cfg)).is_disable_btm = ((0 as i32)) != 0;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if !(psoc).is_null() {
            mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_clear_is_disable_btm_flag\0".as_ptr()) as *const u8), (((5791 as i32)) as u32));
            if !(mlme_obj).is_null() {
                (((*(mlme_obj)).cfg).lfr).disable_btm_cfg = ((0 as i32)) != 0;
            }
        }
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 5800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_restore_default_config(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    let mut src_config: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut roam_trigger_bitmap: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_restore_default_config\0".as_ptr()) as *const u8), (((5812 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    cm_roam_clear_is_disable_btm_flag(pdev, vdev_id);
    if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
        wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((9 as i32)) as u32), (((&raw mut (src_config))) as *mut cm_roam_values_copy));
        if (src_config).bool_value {
            roam_trigger_bitmap = wlan_mlme_get_roaming_triggers(psoc);
            mlme_set_roam_trigger_bitmap(psoc, vdev_id, roam_trigger_bitmap);
        }
        (src_config).bool_value = ((0 as i32)) != 0;
        wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((9 as i32)) as u32), (((&raw mut (src_config))) as *mut cm_roam_values_copy));
    }
    cm_roam_control_restore_default_config(pdev, vdev_id);
    mlme_set_roam_policy(psoc, vdev_id, (((1 as i32)) as u32));
    (src_config).bool_value = ((0 as i32)) != 0;
    wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((32 as i32)) as u32), (((&raw mut (src_config))) as *mut cm_roam_values_copy));
}

// source line 5850
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_store_sae_single_pmk_to_global_cache(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev) {
    let mut pmk_info: *mut mlme_pmk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_pmk_info);
    let mut pmksa: *mut wlan_crypto_pmksa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    let mut src_cfg: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut akm: i32 = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((25 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    if (((!((src_cfg).bool_value))) || ((!((((((akm) & ((1024 as i32)))) != 0) || ((((akm) & ((134217728 as i32)))) != 0)))))) {
        return;
    }
    wlan_vdev_get_bss_peer_mac_for_pmksa(vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
    wlan_crypto_set_sae_single_pmk_bss_cap(vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr), ((1 as i32)) != 0);
    pmk_info = ((__qdf_mem_malloc((80u64), ((b"cm_store_sae_single_pmk_to_global_cache\0".as_ptr()) as *const u8), (((5874 as i32)) as u32))) as *mut mlme_pmk_info);
    if (!(!(pmk_info).is_null())) {
        return;
    }
    wlan_cm_get_psk_pmk(pdev, vdev_id, (((&raw mut (*(pmk_info)).pmk)) as *mut u8), (((&raw mut (*(pmk_info)).pmk_len)) as *mut u8));
    pmksa = wlan_crypto_get_pmksa(vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
    if !(pmksa).is_null() {
        (*(pmk_info)).spmk_timeout_period = (({ let __a: u32 = (((*(pmksa)).pmk_lifetime).wrapping_mul((((*(pmksa)).pmk_lifetime_threshold) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        (*(pmk_info)).spmk_timestamp = (*(pmksa)).pmk_entry_ts;
        __qdf_trace_noop((((104 as i32)) as u32), ((b"spmk_ts:%ld spmk_timeout_prd:%d secs\0".as_ptr()) as *const u8), (*(pmk_info)).spmk_timestamp, (((*(pmk_info)).spmk_timeout_period) as i32));
    } else {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"PMK entry not found for bss:%pM\0".as_ptr()) as *const u8), (((&raw mut (bssid).bytes)) as *mut u8));
    }
    wlan_mlme_update_sae_single_pmk(vdev, pmk_info);
    qdf_mem_zero(((pmk_info) as *mut core::ffi::c_void), (((80u64)) as u32));
    __qdf_mem_free(((pmk_info) as *mut core::ffi::c_void));
}

// source line 5900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_check_and_set_sae_single_pmk_cap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut psk_pmk: *mut u8, mut pmk_len: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pmk_info: *mut mlme_pmk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_pmk_info);
    let mut pmkid_cache: *mut wlan_crypto_pmksa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    let mut roam_sync_pmksa: *mut wlan_crypto_pmksa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    let mut keymgmt: i32 = 0 as i32;
    let mut lookup_success: bool = false;
    let mut status: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut src_cfg: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    '__lbl_end: {
        bssid = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (0 as u8);
__init.bytes[1] = (0 as u8);
__init.bytes[2] = (0 as u8);
__init.bytes[3] = (0 as u8);
__init.bytes[4] = (0 as u8);
__init.bytes[5] = (0 as u8);
__init };
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get vdev failed\0".as_ptr()) as *const u8), ((b"cm_check_and_set_sae_single_pmk_cap\0".as_ptr()) as *const u8));
            return;
        }
        status = wlan_vdev_get_bss_peer_mac_for_pmksa(vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find connected bssid\0".as_ptr()) as *const u8), ((b"cm_check_and_set_sae_single_pmk_cap\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
            return;
        }
        keymgmt = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
        if ((keymgmt) < ((0 as i32))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mgmt cipher\0".as_ptr()) as *const u8), ((b"cm_check_and_set_sae_single_pmk_cap\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
            return;
        }
        if (((((keymgmt) & ((1024 as i32)))) != 0) || ((((keymgmt) & ((134217728 as i32)))) != 0)) {
            wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((25 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
            wlan_mlme_set_sae_single_pmk_bss_cap(psoc, vdev_id, (src_cfg).bool_value);
            if (!((src_cfg).bool_value)) {
                break '__lbl_end;
            }
            roam_sync_pmksa = ((__qdf_mem_malloc((152u64), ((b"cm_check_and_set_sae_single_pmk_cap\0".as_ptr()) as *const u8), (((5942 as i32)) as u32))) as *mut wlan_crypto_pmksa);
            if !(roam_sync_pmksa).is_null() {
                qdf_copy_macaddr((((&raw mut (*(roam_sync_pmksa)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                (*(roam_sync_pmksa)).single_pmk_supported = ((1 as i32)) != 0;
                (*(roam_sync_pmksa)).pmk_len = pmk_len;
                qdf_mem_copy((((((&raw mut (*(roam_sync_pmksa)).pmk)) as *mut u8)) as *mut core::ffi::c_void), ((psk_pmk) as *const core::ffi::c_void), (((*(roam_sync_pmksa)).pmk_len) as u32));
                __qdf_trace_noop((((104 as i32)) as u32), ((b"SPMK received for %pMpmk_len:%d\0".as_ptr()) as *const u8), (((&raw mut ((*(roam_sync_pmksa)).bssid).bytes)) as *mut u8), (((*(roam_sync_pmksa)).pmk_len) as i32));
                wlan_crypto_set_sae_single_pmk_info(vdev, roam_sync_pmksa);
                qdf_mem_zero(((roam_sync_pmksa) as *mut core::ffi::c_void), (((152u64)) as u32));
                __qdf_mem_free(((roam_sync_pmksa) as *mut core::ffi::c_void));
            } else {
                break '__lbl_end;
            }
            pmkid_cache = ((__qdf_mem_malloc((152u64), ((b"cm_check_and_set_sae_single_pmk_cap\0".as_ptr()) as *const u8), (((5962 as i32)) as u32))) as *mut wlan_crypto_pmksa);
            if (!(!(pmkid_cache).is_null())) {
                break '__lbl_end;
            }
            qdf_copy_macaddr((((&raw mut (*(pmkid_cache)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            lookup_success = cm_lookup_pmkid_using_bssid(psoc, vdev_id, pmkid_cache);
            if lookup_success {
                wlan_crypto_selective_clear_sae_single_pmk_entries(vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
                pmk_info = ((__qdf_mem_malloc((80u64), ((b"cm_check_and_set_sae_single_pmk_cap\0".as_ptr()) as *const u8), (((5980 as i32)) as u32))) as *mut mlme_pmk_info);
                if (!(!(pmk_info).is_null())) {
                    qdf_mem_zero(((pmkid_cache) as *mut core::ffi::c_void), (((152u64)) as u32));
                    __qdf_mem_free(((pmkid_cache) as *mut core::ffi::c_void));
                    break '__lbl_end;
                }
                qdf_mem_copy((((((&raw mut (*(pmk_info)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pmkid_cache)).pmk)) as *mut u8)) as *const core::ffi::c_void), (((*(pmkid_cache)).pmk_len) as u32));
                (*(pmk_info)).pmk_len = (*(pmkid_cache)).pmk_len;
                (*(pmk_info)).spmk_timestamp = (*(pmkid_cache)).pmk_entry_ts;
                (*(pmk_info)).spmk_timeout_period = (({ let __a: u32 = (((*(pmkid_cache)).pmk_lifetime).wrapping_mul((((*(pmkid_cache)).pmk_lifetime_threshold) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
                wlan_mlme_update_sae_single_pmk(vdev, pmk_info);
                qdf_mem_zero(((pmk_info) as *mut core::ffi::c_void), (((80u64)) as u32));
                __qdf_mem_free(((pmk_info) as *mut core::ffi::c_void));
            }
            qdf_mem_zero(((pmkid_cache) as *mut core::ffi::c_void), (((152u64)) as u32));
            __qdf_mem_free(((pmkid_cache) as *mut core::ffi::c_void));
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 6010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_auth_type_11r(mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut vdev: *mut wlan_objmgr_vdev, mut mdie_present: bool) -> bool {
    let mut akm: i32 = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if cm_is_open_mode(vdev) {
        if (((((mdie_present) as i32)) != 0) && (((((((*(mlme_obj)).cfg).lfr).enable_ftopen) as i32)) != 0)) {
            return ((1 as i32)) != 0;
        }
    } else {
        if (((((((((((((((akm) & ((2097152 as i32)))) != 0) || ((((akm) & ((1048576 as i32)))) != 0))) || ((((akm) & ((2048 as i32)))) != 0))) || ((((akm) & ((32 as i32)))) != 0))) || ((((akm) & ((64 as i32)))) != 0))) || ((((akm) & ((16777216 as i32)))) != 0))) || ((((akm) & ((268435456 as i32)))) != 0)) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 6038
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_ese_open_present(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut ese_version_present: bool) -> bool {
    if (((((((cm_is_open_mode(vdev)) as i32)) != 0) && ((((ese_version_present) as i32)) != 0))) && (((((((*(mlme_obj)).cfg).lfr).ese_enabled) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 6050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_ese_connection(mut vdev: *mut wlan_objmgr_vdev, mut ese_version_present: bool) -> bool {
    let mut akm: i32 = 0 as i32;
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc not found\0".as_ptr()) as *const u8), ((b"cm_is_ese_connection\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_is_ese_connection\0".as_ptr()) as *const u8), (((6061 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!((((*(mlme_obj)).cfg).lfr).ese_enabled)) {
        return ((0 as i32)) != 0;
    }
    akm = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if (((akm) & ((16384 as i32)))) != 0 {
        return ((1 as i32)) != 0;
    }
    return cm_ese_open_present(vdev, mlme_obj, ese_version_present);
}

// source line 6085
unsafe extern "C" fn cm_roam_start_init(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev) {
    let mut src_cfg: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut mdie_present: bool = false;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut opmode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((opmode) != ((0 as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Wrong opmode %d\0".as_ptr()) as *const u8), opmode);
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_roam_start_init\0".as_ptr()) as *const u8), (((6100 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    wlan_cm_init_occupied_ch_freq_list(pdev, psoc, vdev_id);
    (src_cfg).uint_value = (((*(mlme_obj)).cfg).lfr).roam_rescan_rssi_diff;
    wlan_cm_roam_cfg_set_value(psoc, vdev_id, (0 as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    (src_cfg).int_value = (((((*(mlme_obj)).cfg).lfr).roam_aggre_scan_step_rssi) as i32);
    wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((35 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    (src_cfg).uint_value = (((*(mlme_obj)).cfg).lfr).roam_scan_hi_rssi_delay;
    wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((2 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    wlan_cm_update_roam_scan_scheme_bitmap(psoc, vdev_id, (0 as u32));
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((20 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    mdie_present = (src_cfg).bool_value;
    if cm_is_auth_type_11r(mlme_obj, vdev, mdie_present) {
        (src_cfg).bool_value = ((1 as i32)) != 0;
    } else {
        (src_cfg).bool_value = ((0 as i32)) != 0;
    }
    wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((21 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    (src_cfg).uint_value = (((((*(mlme_obj)).cfg).lfr).roam_rssi_diff_6ghz) as u32);
    wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((29 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    (src_cfg).uint_value = (((((*(mlme_obj)).cfg).lfr).roam_rssi_delta_6ghz_to_non_6ghz) as u32);
    wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((30 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    if (!((((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled)) {
        return;
    }
    cm_store_sae_single_pmk_to_global_cache(psoc, pdev, vdev);
    if (!(((mlme_get_roam_state(psoc, vdev_id)) == ((((5 as i32)) as u32))))) {
        wlan_clear_sae_auth_logs_cache(psoc, vdev_id);
        wlan_cm_roam_state_change(pdev, vdev_id, (((2 as i32)) as u32), (((40 as i32)) as u8));
    }
}

// source line 6161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_start_init_on_connect(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d: vdev not found\0".as_ptr()) as *const u8), ((b"cm_roam_start_init_on_connect\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    cm_roam_start_init(psoc, pdev, vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 6181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_session_assoc_ie(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut assoc_ie: *mut element_info) {
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_rel_vdev_ref: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_update_session_assoc_ie\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_update_session_assoc_ie\0".as_ptr()) as *const u8), (((6194 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            break '__lbl_rel_vdev_ref;
        }
        if !(((*(rso_cfg)).assoc_ie).ptr).is_null() {
            __qdf_mem_free(((((*(rso_cfg)).assoc_ie).ptr) as *mut core::ffi::c_void));
            ((*(rso_cfg)).assoc_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            ((*(rso_cfg)).assoc_ie).len = (0 as u32);
        }
        if (!(((*(assoc_ie)).len) != 0)) {
            __qdf_trace_noop((((52 as i32)) as u32), ((b"Assoc IE len 0\0".as_ptr()) as *const u8));
            break '__lbl_rel_vdev_ref;
        }
        ((*(rso_cfg)).assoc_ie).ptr = ((__qdf_mem_malloc((((*(assoc_ie)).len) as u64), ((b"cm_update_session_assoc_ie\0".as_ptr()) as *const u8), (((6207 as i32)) as u32))) as *mut u8);
        if (!(!(((*(rso_cfg)).assoc_ie).ptr).is_null())) {
            break '__lbl_rel_vdev_ref;
        }
        cm_update_ext_cap_ie_at_source(psoc, assoc_ie);
        ((*(rso_cfg)).assoc_ie).len = (*(assoc_ie)).len;
        qdf_mem_copy(((((*(rso_cfg)).assoc_ie).ptr) as *mut core::ffi::c_void), (((*(assoc_ie)).ptr) as *const core::ffi::c_void), (*(assoc_ie)).len);
    } // label: rel_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 6228
unsafe extern "C" fn cm_dlm_is_bssid_in_reject_list(mut psoc: *mut wlan_objmgr_psoc, mut bssid: *mut qdf_mac_addr, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut is_bssid_in_reject_list: bool = false;
    '__lbl_rel_vdev_ref: {
        is_bssid_in_reject_list = ((0 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_dlm_is_bssid_in_reject_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return is_bssid_in_reject_list;
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            break '__lbl_rel_vdev_ref;
        }
        is_bssid_in_reject_list = wlan_dlm_is_bssid_in_reject_list(pdev, bssid);
    } // label: rel_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return is_bssid_in_reject_list;
    false
}

// source line 6256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_start_roam_invoke(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr, mut chan_freq: u32, mut source: u32) -> u32 {
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: u32 = 0 as u32;
    let mut roam_control_bitmap: u8 = 0 as u8;
    let mut connected_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut vdev_id: u8 = 0 as u8;
    let mut roam_offload_enabled: bool = false;
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    '__lbl_send_evt: {
        vdev_id = ((*(vdev)).vdev_objmgr).vdev_id;
        roam_offload_enabled = cm_roam_offload_enabled(psoc);
        roam_control_bitmap = mlme_get_rso_disabled_bitmap(psoc, vdev_id);
        if (((((roam_offload_enabled) as i32)) != 0) && ((((((roam_control_bitmap) as i32)) != 0) || ((!(((mlme_get_roam_state(psoc, vdev_id)) >= ((((1 as i32)) as u32))))))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: RSO Disabled internally: vdev[%d] bitmap[0x%x]\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((roam_control_bitmap) as i32));
            return (((16 as i32)) as u32);
        }
        cm_req = ((__qdf_mem_malloc((2536u64), ((b"cm_start_roam_invoke\0".as_ptr()) as *const u8), (((6278 as i32)) as u32))) as *mut cm_req);
        if (!(!(cm_req).is_null())) {
            return (((2 as i32)) as u32);
        }
        if wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO ROAM: Invalid Roam req on link vdev %d\0".as_ptr()) as *const u8), ((b"cm_start_roam_invoke\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_start_roam_invoke\0".as_ptr()) as *const u8), (((6288 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            return (((29 as i32)) as u32);
        }
        if ((source) == ((((3 as i32)) as u32))) {
            break '__lbl_send_evt;
        }
        if ((source) == ((((4 as i32)) as u32))) {
            wlan_cm_roam_req::__bf_set_forced_roaming((((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req), (((1 as i32)) as u8));
            break '__lbl_send_evt;
        }
        if cm_dlm_is_bssid_in_reject_list(psoc, bssid, vdev_id) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"BSSID is in reject list, aborting roam invoke\0".as_ptr()) as *const u8));
            __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        if qdf_is_macaddr_zero(((bssid) as *const qdf_mac_addr)) {
            if (!(wlan_mlme_is_data_stall_recovery_fw_supported(psoc))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"FW does not support data stall recovery, aborting roam invoke\0".as_ptr()) as *const u8));
                __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
                return (((11 as i32)) as u32);
            }
            wlan_cm_roam_req::__bf_set_forced_roaming((((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req), (((1 as i32)) as u8));
            if ((((source) == ((((1 as i32)) as u32)))) || (((source) == ((((18 as i32)) as u32))))) {
                (*(rso_cfg)).is_forced_roaming = ((1 as i32)) != 0;
            }
            source = (((2 as i32)) as u32);
            break '__lbl_send_evt;
        }
        if qdf_is_macaddr_broadcast(((bssid) as *const qdf_mac_addr)) {
            qdf_copy_macaddr((((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).bssid)) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
            qdf_copy_macaddr((((&raw mut (*(rso_cfg)).roam_invoke_bssid)) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Roam only if better candidate found else stick to current AP\0".as_ptr()) as *const u8));
            break '__lbl_send_evt;
        }
        wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (connected_bssid))) as *mut qdf_mac_addr));
        if qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), (((((&raw mut (connected_bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Reassoc BSSID is same as currently associated AP\0".as_ptr()) as *const u8));
            chan_freq = wlan_get_operation_chan_freq(vdev);
        }
        if (((!((chan_freq) != 0))) || ((((qdf_is_macaddr_zero(((bssid) as *const qdf_mac_addr))) as i32)) != 0)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"bssid %pM chan_freq %d\0".as_ptr()) as *const u8), (((&raw mut (*(bssid)).bytes)) as *mut u8), chan_freq);
            __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        qdf_copy_macaddr((((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).bssid)) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).chan_freq)) as *mut u32, chan_freq);
    } // label: send_evt
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).source)) as *mut u32, source);
    if ((((((((((source) == ((((1 as i32)) as u32)))) || (((source) == ((((2 as i32)) as u32)))))) || (((source) == ((((4 as i32)) as u32)))))) || (((source) == ((((18 as i32)) as u32)))))) || (((source) == ((((19 as i32)) as u32))))) {
        (*(rso_cfg)).roam_invoke_source = source;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).vdev_id)) as *mut u8, vdev_id);
    status = cm_sm_deliver_event(vdev, (((29 as i32)) as u32), (((2536u64)) as u16), ((cm_req) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
    }
    return status;
    0 as u32
}

// source line 6376
unsafe extern "C" fn wlan_is_valid_frequency(mut freq: u32, mut band_capability: u32, mut band_mask: u32) -> bool {
    let mut is_2g_band: bool = false;
    let mut is_5g_band: bool = false;
    let mut is_6g_band: bool = false;
    if ((((((band_capability) as u64)) == ((7 as u64)))) && (((((band_mask) as u64)) == ((7 as u64))))) {
        return ((1 as i32)) != 0;
    }
    is_2g_band = (((((((band_capability) as u64)) & ((1 as u64)))) != 0) && ((((((band_mask) as u64)) & ((1 as u64)))) != 0));
    is_5g_band = (((((((band_capability) as u64)) & ((2 as u64)))) != 0) && ((((((band_mask) as u64)) & ((2 as u64)))) != 0));
    is_6g_band = (((((((band_capability) as u64)) & ((4 as u64)))) != 0) && ((((((band_mask) as u64)) & ((4 as u64)))) != 0));
    if (((!(is_6g_band))) && ((((wlan_reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (((!(is_5g_band))) && ((((wlan_reg_is_5ghz_ch_freq(freq)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (((!(is_2g_band))) && ((((wlan_reg_is_24ghz_ch_freq(freq)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 6405
unsafe extern "C" fn cm_roam_send_beacon_loss_event(mut psoc: *mut wlan_objmgr_psoc, mut bssid: qdf_mac_addr, mut vdev_id: u8, mut trig_reason: u8, mut is_roam_success: u8, mut is_full_scan: bool, mut roam_fail_reason: u8) {
    let mut bmiss_skip_full_scan: bool = ((0 as i32)) != 0;
    wlan_mlme_get_bmiss_skip_full_scan_value(psoc, (((&raw mut (bmiss_skip_full_scan))) as *mut bool));
    if ((((((((((trig_reason) as i32)) == ((2 as i32)))) && ((!((is_roam_success) != 0))))) && ((((((!(bmiss_skip_full_scan))) && ((((is_full_scan) as i32)) != 0))) || ((((((bmiss_skip_full_scan) as i32)) != 0) && ((!(is_full_scan))))))))) && (((((((roam_fail_reason) as i32)) == ((33 as i32)))) || (((((roam_fail_reason) as i32)) == ((34 as i32))))))) {
        cm_roam_beacon_loss_disconnect_event(psoc, bssid, vdev_id);
    }
}

// source line 6455
unsafe extern "C" fn cm_get_diag_roam_reason(mut roam_reason: u32) -> u32 {
    match ((roam_reason) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        17 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        19 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 6494
unsafe extern "C" fn cm_get_diag_roam_sub_reason(mut sub_reason: u32) -> u32 {
    match ((sub_reason) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 6535
unsafe extern "C" fn populate_diag_cmn(mut cmn: *mut wlan_connectivity_log_diag_cmn, mut vdev_id: u8, mut fw_timestamp: u64, mut bssid: *mut qdf_mac_addr) {
    core::ptr::write_unaligned(((&raw mut (*(cmn)).vdev_id)) as *mut u16, ((vdev_id) as u16));
    core::ptr::write_unaligned(((&raw mut (*(cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (*(cmn)).fw_timestamp)) as *mut u64, ((fw_timestamp).wrapping_mul((((1000 as i32)) as u64))));
    if (!(!(bssid).is_null())) {
        return;
    }
    qdf_mem_copy((((((&raw mut (*(cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 6550
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_scan_info_event(mut psoc: *mut wlan_objmgr_psoc, mut scan: *mut wmi_roam_scan_data, mut vdev_id: u8) {
    let mut i: i32 = 0 as i32;
    let mut ap: *mut wmi_roam_candidate_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_candidate_info);
    let mut chan_freq: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut count: u8 = 0 as u8;
    let mut status: u8 = 0 as u8;
    let mut num_chan: u8 = 0 as u8;
    let mut band_capability: u32 = 0 as u32;
    let mut band_mask: u32 = 0 as u32;
    let mut scan_band_mask: u32 = 0 as u32;
    let mut wlan_diag_event: *mut wlan_diag_roam_scan_done = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_diag_roam_scan_done);
    '__lbl_out: {
        ap = (((&raw mut (*(scan)).ap)) as *mut wmi_roam_candidate_info);
        chan_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        count = (0 as u8);
        band_capability = (0 as u32);
        band_mask = (0 as u32);
        scan_band_mask = (0 as u32);
        wlan_diag_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_diag_roam_scan_done);
        wlan_diag_event = ((__qdf_mem_malloc((518u64), ((b"cm_roam_scan_info_event\0".as_ptr()) as *const u8), (((6560 as i32)) as u32))) as *mut wlan_diag_roam_scan_done);
        if (!(!(wlan_diag_event).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mem malloc failed for wlan_diag_event\0".as_ptr()) as *const u8), ((b"cm_roam_scan_info_event\0".as_ptr()) as *const u8));
            return;
        }
        chan_freq = ((__qdf_mem_malloc((408 as u64), ((b"cm_roam_scan_info_event\0".as_ptr()) as *const u8), (((6566 as i32)) as u32))) as *mut u32);
        if (!(!(chan_freq).is_null())) {
            __qdf_mem_free(((wlan_diag_event) as *mut core::ffi::c_void));
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mem malloc failed for chan_freq\0".as_ptr()) as *const u8), ((b"cm_roam_scan_info_event\0".as_ptr()) as *const u8));
            return;
        }
        populate_diag_cmn((((&raw mut (*(wlan_diag_event)).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(scan)).scan_complete_timestamp) as u64), (((&raw mut (*(ap)).bssid)) as *mut qdf_mac_addr));
        core::ptr::write_unaligned(((&raw mut (*(wlan_diag_event)).version)) as *mut u8, (((1 as i32)) as u8));
        if ((*(scan)).num_ap) != 0 {
            core::ptr::write_unaligned(((&raw mut (*(wlan_diag_event)).cand_ap_count)) as *mut u16, (((((((*(scan)).num_ap) as i32)).wrapping_sub((1 as i32)))) as u16));
        }
        if ((((((*(scan)).present) as i32)) != 0) && ((((((((((*(scan)).r#type) as i32)) == ((1 as i32)))) || ((((((*(scan)).r#type) as i32)) == ((3 as i32)))))) || ((((((*(scan)).r#type) as i32)) == ((4 as i32))))))) {
            status = ((mlme_get_fw_scan_channels(psoc, chan_freq, (((&raw mut (num_chan))) as *mut u8))) as u8);
            if (((0 as i32)) != (((status) as i32))) {
                break '__lbl_out;
            }
            if ((((num_chan) as i32)) > ((102 as i32))) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected num chan %d\0".as_ptr()) as *const u8), ((b"cm_roam_scan_info_event\0".as_ptr()) as *const u8), ((num_chan) as i32));
                break '__lbl_out;
            }
            status = ((wlan_mlme_get_band_capability(psoc, (((&raw mut (band_capability))) as *mut u32))) as u8);
            if (((0 as i32)) != (((status) as i32))) {
                break '__lbl_out;
            }
            num_chan = (((102 as i32)) as u8);
            band_mask = policy_mgr_get_connected_roaming_vdev_band_mask(psoc, vdev_id);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"mask:%d, capability:%d, scan_type:%d, num_chan:%d\0".as_ptr()) as *const u8), band_mask, band_capability, (((*(scan)).r#type) as i32), ((num_chan) as i32));
            if (((((*(scan)).r#type) as i32)) == ((4 as i32))) {
                scan_band_mask = (((4 as u64)) as u32);
            } else {
                if (((((*(scan)).r#type) as i32)) == ((3 as i32))) {
                    scan_band_mask = (((6 as u64)) as u32);
                }
            }
            if (scan_band_mask) != 0 {
                { let __old = band_mask; let __nv = (__old & (scan_band_mask)); band_mask = __nv; __nv };
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((num_chan) as i32)))) { break '__kf_loop_1; }
                    if (!(wlan_is_valid_frequency((*(chan_freq).wrapping_offset((i) as isize)), band_capability, band_mask))) {
                        continue '__kf_loop_1;
                    }
                    (*((((&raw mut (*(wlan_diag_event)).scan_freq)) as *mut u32)).wrapping_offset((count) as isize)) = (*(chan_freq).wrapping_offset((i) as isize));
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
            core::ptr::write_unaligned(((&raw mut (*(wlan_diag_event)).num_scanned_freq)) as *mut u16, ((count) as u16));
        } else {
            if (((((*(scan)).num_chan) as i32)) > ((38 as i32))) {
                (*(scan)).num_chan = (((38 as i32)) as u16);
            }
            core::ptr::write_unaligned(((&raw mut (*(wlan_diag_event)).num_scanned_freq)) as *mut u16, (*(scan)).num_chan);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(scan)).num_chan) as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(wlan_diag_event)).scan_freq)) as *mut u32)).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(scan)).chan_freq)) as *mut u16)).wrapping_offset((i) as isize))) as u32);
                }
            }
        }
        wlan_diag_roam_scan_done::__bf_set_btcoex_active(((wlan_diag_event) as *mut wlan_diag_roam_scan_done), (((*(scan)).is_btcoex_active) as u8));
    } // label: out
    {
        host_diag_event_report_payload((((3357 as i32)) as u16), (((518u64)) as u16), ((wlan_diag_event) as *mut core::ffi::c_void));
    }
    __qdf_mem_free(((chan_freq) as *mut core::ffi::c_void));
    __qdf_mem_free(((wlan_diag_event) as *mut core::ffi::c_void));
}

// source line 6647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_trigger_info_event(mut data: *mut wmi_roam_trigger_info, mut scan_data: *mut wmi_roam_scan_data, mut vdev_id: u8, mut is_full_scan: bool) {
    let mut i: u8 = 0 as u8;
    let mut wlan_diag_event: wlan_diag_roam_scan_start = core::mem::zeroed::<wlan_diag_roam_scan_start>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_scan_start)) as *mut core::ffi::c_void), (((52u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(data)).timestamp) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).trigger_reason)) as *mut u32, cm_get_diag_roam_reason((*(data)).trigger_reason));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).trigger_sub_reason)) as *mut u32, cm_get_diag_roam_sub_reason((*(data)).trigger_sub_reason));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    if (*(scan_data)).present {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(scan_data)).num_ap) as i32)))) { break '__kf_loop_1; }
                if ((((i) as i32)) >= ((9 as i32))) {
                    break '__kf_loop_1;
                }
                if ((((((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).r#type) as i32)) == ((1 as i32))) {
                    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi)) as *mut i32, ((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul(((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).rssi))) as i32));
                    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).cu)) as *mut u16, ((((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).cu_load) as u16));
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        if ((*(data)).current_rssi) != 0 {
            core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi)) as *mut i32, ((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul((*(data)).current_rssi))) as i32));
            core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi_thresh)) as *mut i32, ((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul(core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_rssi_trigger_data)).threshold)) as *const u32)))) as i32));
            core::ptr::write_unaligned(((&raw mut (wlan_diag_event).cu)) as *mut u16, ((((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset(((0 as i32)) as isize))).cu_load) as u16));
        }
    }
    if (((((*(data)).trigger_reason) == ((((5 as i32)) as u32)))) || ((((*(data)).trigger_reason) == ((((3 as i32)) as u32))))) {
        if (*(data)).common_roam {
            core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi_thresh)) as *mut i32, ((((1 as i32)).wrapping_neg()).wrapping_mul(((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_low_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_low_rssi_data)).roam_rssi_threshold)) as *const u8)) as i32))));
        } else {
            core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi_thresh)) as *mut i32, ((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul(core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_rssi_trigger_data)).threshold)) as *const u32)))) as i32));
        }
    }
    wlan_diag_roam_scan_start::__bf_set_is_full_scan((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_scan_start), ((is_full_scan) as u8));
    wlan_diag_roam_scan_start::__bf_set_band((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_scan_start), (*(scan_data)).band);
    {
        host_diag_event_report_payload((((3356 as i32)) as u16), (((52u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_scan_start)) as *mut core::ffi::c_void));
    }
}

// source line 6714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_candidate_info_event(mut ap: *mut wmi_roam_candidate_info, mut cand_ap_idx: u8) {
    let mut etp: u32 = 0 as u32;
    let mut wlan_diag_event: wlan_diag_roam_candidate_info = core::mem::zeroed::<wlan_diag_roam_candidate_info>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_candidate_info)) as *mut core::ffi::c_void), (((56u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), (0 as u8), (((*(ap)).timestamp) as u64), (((&raw mut (*(ap)).bssid)) as *mut qdf_mac_addr));
    wlan_diag_roam_candidate_info::__bf_set_is_current_ap((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_candidate_info), (((((((*(ap)).r#type) as i32)) == ((1 as i32)))) as u8));
    if (wlan_diag_roam_candidate_info::__bf_get_is_current_ap((((&raw mut (wlan_diag_event))) as *const wlan_diag_roam_candidate_info))) != 0 {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u16, (((15 as i32)) as u16));
    } else {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u16, (((16 as i32)) as u16));
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((3 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi)) as *mut i32, ((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul((*(ap)).rssi))) as i32));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).cu_load)) as *mut u16, (((*(ap)).cu_load) as u16));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).total_score)) as *mut u32, (*(ap)).total_score);
    etp = (((*(ap)).etp).wrapping_mul((((1000 as i32)) as u32)));
    if ((etp) > ((((10000000 as i32)) as u32))) {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).etp)) as *mut u32, (((10000000 as i32)) as u32));
    } else {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).etp)) as *mut u32, etp);
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).idx)) as *mut u16, ((cand_ap_idx) as u16));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).freq)) as *mut u32, (((*(ap)).freq) as u32));
    wlan_diag_roam_candidate_info::__bf_set_is_mlo((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_candidate_info), (((*(ap)).is_mlo) as u8));
    {
        host_diag_event_report_payload((((3358 as i32)) as u16), (((56u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_candidate_info)) as *mut core::ffi::c_void));
    }
}

// source line 6757
unsafe extern "C" fn cm_populate_roam_success_mlo_param(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut wlan_diag_roam_result, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut bss_peer: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        assoc_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d not found\0".as_ptr()) as *const u8), ((b"cm_populate_roam_success_mlo_param\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            break '__lbl_out;
        }
        wlan_diag_roam_result::__bf_set_is_mlo(((event) as *mut wlan_diag_roam_result), (((1 as i32)) as u8));
        assoc_vdev = wlan_mlo_get_assoc_link_vdev(vdev);
        if (!(!(assoc_vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: assoc vdev not found\0".as_ptr()) as *const u8), ((b"cm_populate_roam_success_mlo_param\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = wlan_vdev_get_bss_peer_mac(assoc_vdev, (((&raw mut (bss_peer))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d bss peer not found\0".as_ptr()) as *const u8), ((b"cm_populate_roam_success_mlo_param\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(assoc_vdev)) as i32));
            break '__lbl_out;
        }
        qdf_mem_copy((((((&raw mut (*(((&raw mut (*(event)).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (bss_peer).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    } // label: out
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 6816
unsafe extern "C" fn cm_roam_cancel_event(mut vdev_id: u8, mut reason: u32, mut fw_timestamp: u64) -> u32 {
    let mut wlan_diag_event: wlan_diag_roam_result = core::mem::zeroed::<wlan_diag_roam_result>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_result)) as *mut core::ffi::c_void), (((36u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, fw_timestamp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).roam_fail_reason)) as *mut u16, ((reason) as u16));
    {
        host_diag_event_report_payload((((3360 as i32)) as u16), (((36u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_result)) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 6840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_result_info_event(mut psoc: *mut wlan_objmgr_psoc, mut trigger: *mut wmi_roam_trigger_info, mut res: *mut wmi_roam_result, mut scan_data: *mut wmi_roam_scan_data, mut vdev_id: u8) {
    let mut i: u8 = 0 as u8;
    let mut bssid: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
    let mut roam_cancel_reason: u32 = 0 as u32;
    let mut roam_abort: bool = (((((((((((*(res)).fail_reason) == ((((28 as i32)) as u32)))) || ((((*(res)).fail_reason) == ((((27 as i32)) as u32)))))) || ((((*(res)).fail_reason) == ((((4 as i32)) as u32)))))) || ((((*(res)).fail_reason) == ((((13 as i32)) as u32)))))) || ((((*(res)).fail_reason) == ((((32 as i32)) as u32)))));
    let mut is_full_scan: bool = ((((((*(scan_data)).present) as i32)) != 0) && ((((((*(scan_data)).r#type) as i32)) == ((1 as i32)))));
    let mut is_roam_cancel: bool = (((*(res)).fail_reason) == ((((36 as i32)) as u32)));
    let mut wlan_diag_event: wlan_diag_roam_result = core::mem::zeroed::<wlan_diag_roam_result>();
    if is_roam_cancel {
        if (((*(res)).roam_abort_reason) == ((((5 as i32)) as u32))) {
            roam_cancel_reason = (((37 as i32)) as u32);
        } else {
            if (((*(res)).roam_abort_reason) == ((((6 as i32)) as u32))) {
                roam_cancel_reason = (((38 as i32)) as u32);
            } else {
                if (((*(res)).roam_abort_reason) == ((0 as u32))) {
                    roam_cancel_reason = (0 as u32);
                } else {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev:%d Unsupported abort reason:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(res)).roam_abort_reason);
                    return;
                }
            }
        }
        cm_roam_cancel_event(vdev_id, roam_cancel_reason, (((*(res)).timestamp) as u64));
        return;
    }
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_result)) as *mut core::ffi::c_void), (((36u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(res)).timestamp) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).roam_fail_reason)) as *mut u16, (((*(res)).fail_reason) as u16));
    wlan_diag_roam_result::__bf_set_is_roam_successful((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_result), (((1 as i32)) as u8));
    if (((((((((((((((*(res)).status) == ((((2 as i32)) as u32)))) || ((((*(res)).fail_reason) == ((((2 as i32)) as u32)))))) || ((((*(res)).fail_reason) == ((((3 as i32)) as u32)))))) || ((((*(res)).fail_reason) == ((((35 as i32)) as u32)))))) || ((((*(res)).fail_reason) == ((((34 as i32)) as u32)))))) || ((((*(res)).fail_reason) == ((((33 as i32)) as u32)))))) || ((((*(res)).fail_reason) == ((((40 as i32)) as u32))))) {
        wlan_diag_roam_result::__bf_set_is_roam_successful((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_result), (0 as u8));
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(scan_data)).num_ap) as i32)))) { break '__kf_loop_1; }
            if ((((i) as i32)) >= ((9 as i32))) {
                break '__kf_loop_1;
            }
            if ((((((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).r#type) as i32)) == ((1 as i32))) {
                qdf_mem_copy((((((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                bssid = ((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).bssid;
                break '__kf_loop_1;
            }
        }
    }
    if (!(qdf_is_macaddr_zero((((((&raw mut (*(res)).fail_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        qdf_mem_copy((((((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(res)).fail_bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    if (!((wlan_diag_roam_result::__bf_get_is_roam_successful((((&raw mut (wlan_diag_event))) as *const wlan_diag_roam_result))) != 0)) {
        cm_populate_roam_success_mlo_param(psoc, (((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_result), vdev_id);
    }
    {
        host_diag_event_report_payload((((3359 as i32)) as u16), (((36u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_result)) as *mut core::ffi::c_void));
    }
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_result)) as *mut core::ffi::c_void), (((36u64)) as u32));
    if roam_abort {
        populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(res)).timestamp) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).roam_fail_reason)) as *mut u16, (((*(res)).fail_reason) as u16));
        {
            host_diag_event_report_payload((((3360 as i32)) as u16), (((36u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_roam_result)) as *mut core::ffi::c_void));
        }
    }
    cm_roam_send_beacon_loss_event(psoc, bssid, vdev_id, (((*(trigger)).trigger_reason) as u8), wlan_diag_roam_result::__bf_get_is_roam_successful((((&raw mut (wlan_diag_event))) as *const wlan_diag_roam_result)), is_full_scan, (((*(res)).fail_reason) as u8));
}

// source line 6967
unsafe extern "C" fn cm_find_roam_candidate(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut roam_req: *mut cm_roam_req, mut roam_invoke_req: *mut roam_invoke_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut candidate_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut num_bss: u32 = 0 as u32;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut candidate: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    '__lbl_purge_list: {
        num_bss = (0 as u32);
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        candidate = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        if (!(!(roam_invoke_req).is_null())) {
            return (((16 as i32)) as u32);
        }
        if (((((qdf_is_macaddr_zero((((((&raw mut (*(roam_invoke_req)).target_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((!(((*(roam_invoke_req)).ch_freq) != 0)))) {
            return (((16 as i32)) as u32);
        }
        filter = ((__qdf_mem_malloc((728u64), ((b"cm_find_roam_candidate\0".as_ptr()) as *const u8), (((6986 as i32)) as u32))) as *mut scan_filter);
        if (!(!(filter).is_null())) {
            return (((2 as i32)) as u32);
        }
        (*(filter)).num_of_bssid = (((1 as i32)) as u8);
        qdf_copy_macaddr((((((((&raw mut (*(filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr), (((((&raw mut (*(roam_invoke_req)).target_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        (*(filter)).num_of_channels = (((1 as i32)) as u16);
        (*((((&raw mut (*(filter)).chan_freq_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(roam_invoke_req)).ch_freq;
        candidate_list = wlan_scan_get_result(pdev, filter);
        if !(candidate_list).is_null() {
            num_bss = qdf_list_size(candidate_list);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: num_entries found %d\0".as_ptr()) as *const u8), ((((*(roam_req)).req).vdev_id) as i32), (*(roam_req)).cm_id, num_bss);
        }
        __qdf_mem_free(((filter) as *mut core::ffi::c_void));
        if (((!(!(candidate_list).is_null()))) || ((!((qdf_list_size(candidate_list)) != 0)))) {
            if !(candidate_list).is_null() {
                wlan_scan_purge_results(candidate_list);
            }
            qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: no valid candidate found, num_bss %d\0".as_ptr()) as *const u8), ((b"cm_find_roam_candidate\0".as_ptr()) as *const u8), ((((*(roam_req)).req).vdev_id) as i32), (*(roam_req)).cm_id, num_bss);
            return (((13 as i32)) as u32);
        }
        status = qdf_list_peek_front(candidate_list, (((&raw mut (cur_node))) as *mut *mut list_head));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Failed to get node from list\0".as_ptr()) as *const u8), ((((*(roam_req)).req).vdev_id) as i32), (*(roam_req)).cm_id);
            break '__lbl_purge_list;
        }
        candidate = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        if util_is_scan_entry_non_tx_bssid((*(candidate)).entry) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Drop scan entry for non-Tx BSSID\0".as_ptr()) as *const u8), ((((*(roam_req)).req).vdev_id) as i32), (*(roam_req)).cm_id);
            status = (((13 as i32)) as u32);
            break '__lbl_purge_list;
        }
        (*(roam_invoke_req)).frame_len = ((*((*(candidate)).entry)).raw_frame).len;
        if (!(((*(roam_invoke_req)).frame_len) != 0)) {
            status = (((4 as i32)) as u32);
            break '__lbl_purge_list;
        }
        (*(roam_invoke_req)).frame_buf = ((__qdf_mem_malloc((((*(roam_invoke_req)).frame_len) as u64), ((b"cm_find_roam_candidate\0".as_ptr()) as *const u8), (((7042 as i32)) as u32))) as *mut u8);
        if (!(!((*(roam_invoke_req)).frame_buf).is_null())) {
            (*(roam_invoke_req)).frame_len = (0 as u32);
            status = (((2 as i32)) as u32);
            break '__lbl_purge_list;
        }
        qdf_mem_copy((((*(roam_invoke_req)).frame_buf) as *mut core::ffi::c_void), ((((*((*(candidate)).entry)).raw_frame).ptr) as *const core::ffi::c_void), (*(roam_invoke_req)).frame_len);
    } // label: purge_list
    wlan_scan_purge_results(candidate_list);
    return status;
    0 as u32
}

// source line 7061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_reject_reassoc_event(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr) {
    let mut vdev_id: u8 = 0 as u8;
    let mut trigger_data: *mut wmi_roam_trigger_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_trigger_info);
    let mut scan_data: *mut wmi_roam_scan_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_data);
    let mut rssi_threshold: cm_roam_values_copy = { let mut __init: cm_roam_values_copy = core::mem::zeroed();
__init.uint_value = (0 as u32);
__init };
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut rssi: i8 = (0 as i8);
    vdev_id = wlan_vdev_get_id(vdev);
    trigger_data = ((__qdf_mem_malloc((208u64), ((b"cm_roam_reject_reassoc_event\0".as_ptr()) as *const u8), (((7080 as i32)) as u32))) as *mut wmi_roam_trigger_info);
    if (!(!(trigger_data).is_null())) {
        return;
    }
    scan_data = ((__qdf_mem_malloc((680u64), ((b"cm_roam_reject_reassoc_event\0".as_ptr()) as *const u8), (((7084 as i32)) as u32))) as *mut wmi_roam_scan_data);
    if (!(!(scan_data).is_null())) {
        __qdf_mem_free(((trigger_data) as *mut core::ffi::c_void));
        return;
    }
    (*(trigger_data)).present = ((1 as i32)) != 0;
    (*(trigger_data)).trigger_reason = (((9 as i32)) as u32);
    cm_get_rssi_snr_by_bssid(wlan_vdev_get_pdev(vdev), bssid, (((&raw mut (rssi))) as *mut i8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8));
    (*(trigger_data)).current_rssi = (({ let mut __x: i8 = rssi;
(if ((((__x) as i32)) < ((0 as i32))) { (((__x) as i32)).wrapping_neg() } else { ((__x) as i32) }) }) as u32);
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((13 as i32)) as u32), (((&raw mut (rssi_threshold))) as *mut cm_roam_values_copy));
    core::ptr::write_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_rssi_trig_data(((trigger_data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_rssi_trigger_data)).threshold)) as *mut u32, (rssi_threshold).uint_value);
    entry = wlan_scan_get_entry_by_bssid(wlan_vdev_get_pdev(vdev), bssid);
    if !(entry).is_null() {
        ((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset(((0 as i32)) as isize))).cu_load = (((*(entry)).qbss_chan_load) as u32);
    } else {
        ((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset(((0 as i32)) as isize))).cu_load = (0 as u32);
    }
    util_scan_free_cache_entry(entry);
    bss_chan = wlan_vdev_mlme_get_bss_chan(vdev);
    if !(bss_chan).is_null() {
        (*(scan_data)).band = ((wlan_convert_freq_to_diag_band((*(bss_chan)).ch_freq)) as u8);
    } else {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev:%d bss_chan is null\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    cm_roam_trigger_info_event(trigger_data, scan_data, vdev_id, ((0 as i32)) != 0);
    __qdf_mem_free(((trigger_data) as *mut core::ffi::c_void));
    __qdf_mem_free(((scan_data) as *mut core::ffi::c_void));
    cm_roam_cancel_event(vdev_id, (((39 as i32)) as u32), (0 as u64));
}

// source line 7142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_bssid_present_on_any_assoc_link(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut links_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut connected_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    if (((((!(wlan_vdev_mlme_is_mlo_vdev(vdev)))) || ((!(!(mlo_dev_ctx).is_null()))))) || ((!(!((*(mlo_dev_ctx)).link_ctx).is_null())))) {
        status = wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (connected_bssid))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            return ((0 as i32)) != 0;
        }
        return qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), (((((&raw mut (connected_bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
    links_info = (((&raw mut (*((*(mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((((((*(links_info).wrapping_offset((i) as isize))).link_id) as i32)) == ((255 as i32))) {
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), (((((&raw mut ((*(links_info).wrapping_offset((i) as isize))).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 7187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_roam_invoke_req(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut connected_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut roam_req: *mut cm_roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_invoke_req: *mut roam_invoke_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_invoke_req);
    let mut cm_id: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut enable_self_bss_roam: u8 = 0 as u8;
    '__lbl_roam_err: {
        '__lbl_send_cmd: {
            roam_invoke_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_invoke_req);
            enable_self_bss_roam = (0 as u8);
            if (!(!(req).is_null())) {
                return (((16 as i32)) as u32);
            }
            roam_req = ((cm_req::__fld_ptr_roam_req(((req) as *mut cm_req))) as *mut cm_roam_req);
            cm_id = (*(req)).cm_id;
            vdev_id = ((*(roam_req)).req).vdev_id;
            pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_send_roam_invoke_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
                status = (((16 as i32)) as u32);
                break '__lbl_roam_err;
            }
            psoc = wlan_pdev_get_psoc(pdev);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_send_roam_invoke_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
                status = (((16 as i32)) as u32);
                break '__lbl_roam_err;
            }
            if wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO ROAM: skip RSO cmd for link vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                status = (((16 as i32)) as u32);
                break '__lbl_roam_err;
            }
            wlan_vdev_get_bss_peer_mac((*(cm_ctx)).vdev, (((&raw mut (connected_bssid))) as *mut qdf_mac_addr));
            wlan_mlme_get_self_bss_roam(psoc, (((&raw mut (enable_self_bss_roam))) as *mut u8));
            if (((!((enable_self_bss_roam) != 0))) && ((((cm_is_bssid_present_on_any_assoc_link((*(cm_ctx)).vdev, (((&raw mut ((*(roam_req)).req).bssid)) as *mut qdf_mac_addr))) as i32)) != 0)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: self bss roam disabled. invoke_src:%d\0".as_ptr()) as *const u8), ((b"cm_send_roam_invoke_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).source)) as *const u32));
                if ((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).source)) as *const u32)) == ((((18 as i32)) as u32)))) || (((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).source)) as *const u32)) == ((((1 as i32)) as u32))))) {
                    cm_roam_reject_reassoc_event(psoc, (*(cm_ctx)).vdev, (((&raw mut (connected_bssid))) as *mut qdf_mac_addr));
                }
                status = (((16 as i32)) as u32);
                break '__lbl_roam_err;
            }
            roam_invoke_req = ((__qdf_mem_malloc((32u64), ((b"cm_send_roam_invoke_req\0".as_ptr()) as *const u8), (((7249 as i32)) as u32))) as *mut roam_invoke_req);
            if (!(!(roam_invoke_req).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_roam_err;
            }
            (*(roam_invoke_req)).vdev_id = vdev_id;
            if (wlan_cm_roam_req::__bf_get_forced_roaming((((&raw mut (*(roam_req)).req)) as *const wlan_cm_roam_req))) != 0 {
                (*(roam_invoke_req)).forced_roaming = ((1 as i32)) != 0;
                break '__lbl_send_cmd;
            }
            if qdf_is_macaddr_broadcast((((((&raw mut ((*(roam_req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                qdf_copy_macaddr((((&raw mut (*(roam_invoke_req)).target_bssid)) as *mut qdf_mac_addr), (((((&raw mut ((*(roam_req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                break '__lbl_send_cmd;
            }
            if qdf_is_macaddr_equal((((((&raw mut ((*(roam_req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (connected_bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                (*(roam_invoke_req)).is_same_bssid = (((1 as i32)) as u8);
            }
            qdf_copy_macaddr((((&raw mut (*(roam_invoke_req)).target_bssid)) as *mut qdf_mac_addr), (((((&raw mut ((*(roam_req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            (*(roam_invoke_req)).ch_freq = ((*(roam_req)).req).chan_freq;
            status = cm_find_roam_candidate(pdev, cm_ctx, roam_req, roam_invoke_req);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: No Candidate found, send roam invoke req, fw will perform scan\0".as_ptr()) as *const u8), ((b"cm_send_roam_invoke_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
            }
            if wlan_cm_get_ese_assoc(pdev, vdev_id) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Beacon is not required for ESE\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
                if ((*(roam_invoke_req)).frame_len) != 0 {
                    __qdf_mem_free((((*(roam_invoke_req)).frame_buf) as *mut core::ffi::c_void));
                    (*(roam_invoke_req)).frame_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    (*(roam_invoke_req)).frame_len = (0 as u32);
                }
            }
        } // label: send_cmd
        status = wlan_cm_tgt_send_roam_invoke_req(psoc, roam_invoke_req);
    } // label: roam_err
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: fail to send roam invoke req\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
        status = cm_sm_deliver_event_sync(cm_ctx, (((19 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (cm_id))) as *mut u32)) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            cm_remove_cmd(cm_ctx, (((&raw mut (cm_id))) as *mut u32));
        }
    }
    if !(roam_invoke_req).is_null() {
        if ((*(roam_invoke_req)).frame_len) != 0 {
            __qdf_mem_free((((*(roam_invoke_req)).frame_buf) as *mut core::ffi::c_void));
        }
        __qdf_mem_free(((roam_invoke_req) as *mut core::ffi::c_void));
    }
    return status;
    0 as u32
}

// source line 7314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_offload_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut val: bool = false;
    wlan_mlme_get_roaming_offload(psoc, (((&raw mut (val))) as *mut bool));
    return val;
}

// source line 7326
unsafe extern "C" fn cm_roam_get_tag(mut subtype: u32, mut is_tx: bool) -> u32 {
    match ((subtype) as i128) {
        0 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        32 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        48 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        160 => '__kf_sw_1: {
            if is_tx {
                return (((11 as i32)) as u32);
            } else {
                return (((10 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        176 => '__kf_sw_1: {
            if is_tx {
                return (((2 as i32)) as u32);
            } else {
                return (((3 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        192 => '__kf_sw_1: {
            if is_tx {
                return (((9 as i32)) as u32);
            } else {
                return (((8 as i32)) as u32);
            }
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (((40 as i32)) as u32);
}

// source line 7362
unsafe extern "C" fn cm_roam_get_eapol_tag(mut subtype: u32) -> u32 {
    match ((subtype) as i128) {
        1 => '__kf_sw_1: {
            return (((29 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((30 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((31 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((32 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((33 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((34 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (((40 as i32)) as u32);
}

// source line 7387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_btm_query_event(mut btm_data: *mut wmi_neighbor_report_data, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wlan_diag_event: wlan_diag_btm_info = core::mem::zeroed::<wlan_diag_btm_info>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(btm_data)).req_time) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u8, (((20 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).token)) as *mut u8, (((*(btm_data)).btm_query_token) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).reason)) as *mut u8, (*(btm_data)).btm_query_reason);
    wlan_diag_btm_info::__bf_set_band((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info), (*(btm_data)).band);
    {
        host_diag_event_report_payload((((3361 as i32)) as u16), (((52u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 7411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_neigh_rpt_req_event(mut neigh_rpt: *mut wmi_neighbor_report_data, mut vdev: *mut wlan_objmgr_vdev) {
    let mut wlan_diag_event: wlan_diag_nbr_rpt = core::mem::zeroed::<wlan_diag_nbr_rpt>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_nbr_rpt)) as *mut core::ffi::c_void), (((560u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), wlan_vdev_get_id(vdev), (((*(neigh_rpt)).timestamp) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u8, (((41 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).token)) as *mut u8, (*(neigh_rpt)).req_token);
    wlan_diag_nbr_rpt::__bf_set_band((((&raw mut (wlan_diag_event))) as *mut wlan_diag_nbr_rpt), (((*(neigh_rpt)).band) as u32));
    wlan_vdev_mlme_get_ssid(vdev, (((&raw mut (wlan_diag_event).ssid)) as *mut u8), (((((&raw mut (wlan_diag_event).ssid_len)) as *mut u16)) as *mut u8));
    {
        host_diag_event_report_payload((((3383 as i32)) as u16), (((560u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_nbr_rpt)) as *mut core::ffi::c_void));
    }
}

// source line 7433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_neigh_rpt_resp_event(mut neigh_rpt: *mut wmi_neighbor_report_data, mut vdev_id: u8) {
    let mut i: u8 = 0 as u8;
    let mut wlan_diag_event: wlan_diag_nbr_rpt = core::mem::zeroed::<wlan_diag_nbr_rpt>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_nbr_rpt)) as *mut core::ffi::c_void), (((560u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(neigh_rpt)).timestamp) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u8, (((42 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).token)) as *mut u8, (*(neigh_rpt)).resp_token);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).num_freq)) as *mut u16, (((*(neigh_rpt)).num_freq) as u16));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(neigh_rpt)).num_freq) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (wlan_diag_event).freq)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(neigh_rpt)).freq)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).num_rpt)) as *mut u8, (*(neigh_rpt)).num_rpt);
    wlan_diag_nbr_rpt::__bf_set_band((((&raw mut (wlan_diag_event))) as *mut wlan_diag_nbr_rpt), (((*(neigh_rpt)).band) as u32));
    {
        host_diag_event_report_payload((((3383 as i32)) as u16), (((560u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_nbr_rpt)) as *mut core::ffi::c_void));
    }
}

// source line 7461
unsafe extern "C" fn cm_roam_wtc_btm_event(mut trigger_info: *mut wmi_roam_trigger_info, mut btm_data: *mut roam_btm_response_data, mut vdev_id: u8, mut is_wtc: bool) {
    let mut wtc_data: *mut wmi_roam_wtc_btm_trigger_data = ((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((trigger_info) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data);
    let mut wlan_diag_event: wlan_diag_btm_info = core::mem::zeroed::<wlan_diag_btm_info>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(trigger_info)).timestamp) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u8, (((23 as i32)) as u8));
    if is_wtc {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).reason)) as *mut u8, (((*(wtc_data)).vsie_trigger_reason) as u8));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).sub_reason)) as *mut u8, (((*(wtc_data)).sub_code) as u8));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).wtc_duration)) as *mut u16, (((*(wtc_data)).duration) as u16));
    } else {
        if (!(!(btm_data).is_null())) {
            return;
        }
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).reason)) as *mut u8, (((*(btm_data)).vsie_reason) as u8));
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).sub_reason)) as *mut u8, (((255 as i32)) as u8));
    }
    {
        host_diag_event_report_payload((((3361 as i32)) as u16), (((52u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void));
    }
}

// source line 7494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_btm_resp_event(mut trigger_info: *mut wmi_roam_trigger_info, mut btm_data: *mut roam_btm_response_data, mut vdev_id: u8, mut is_wtc: bool) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wlan_diag_event: wlan_diag_btm_info = core::mem::zeroed::<wlan_diag_btm_info>();
    if is_wtc {
        cm_roam_wtc_btm_event(trigger_info, btm_data, vdev_id, is_wtc);
        return status;
    }
    if (!(!(btm_data).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id:%d btm data is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_btm_resp_event\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    if ((*(btm_data)).vsie_reason) != 0 {
        cm_roam_wtc_btm_event(trigger_info, btm_data, vdev_id, is_wtc);
    }
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(btm_data)).timestamp) as u64), (((&raw mut (*(btm_data)).target_bssid)) as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u8, (((21 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).token)) as *mut u8, (((*(btm_data)).btm_resp_dialog_token) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).status)) as *mut u8, (((*(btm_data)).btm_status) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).delay)) as *mut u8, (*(btm_data)).btm_delay);
    wlan_diag_btm_info::__bf_set_band((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info), (*(btm_data)).band);
    {
        host_diag_event_report_payload((((3361 as i32)) as u16), (((52u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 7542
unsafe extern "C" fn cm_roam_btm_candidate_event(mut btm_data: *mut wmi_btm_req_candidate_info, mut vdev_id: u8, mut idx: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wlan_diag_event: wlan_diag_btm_cand_info = core::mem::zeroed::<wlan_diag_btm_cand_info>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_cand_info)) as *mut core::ffi::c_void), (((40u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(btm_data)).timestamp) as u64), (((&raw mut (*(btm_data)).candidate_bssid)) as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).preference)) as *mut u32, (((*(btm_data)).preference) as u32));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).idx)) as *mut u16, ((idx) as u16));
    {
        host_diag_event_report_payload((((3362 as i32)) as u16), (((40u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_cand_info)) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 7566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_btm_req_event(mut neigh_rpt: *mut wmi_neighbor_report_data, mut btm_data: *mut wmi_roam_btm_trigger_data, mut trigger_info: *mut wmi_roam_trigger_info, mut vdev_id: u8, mut is_wtc: bool) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    let mut wlan_diag_event: wlan_diag_btm_info = core::mem::zeroed::<wlan_diag_btm_info>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    if ((((((((((*(trigger_info)).present) as i32)) != 0) && ((((*(trigger_info)).scan_type) == ((((1 as i32)) as u32)))))) && (((*(btm_data)).disassoc_timer) != 0))) || ((((*(trigger_info)).trigger_sub_reason) == ((((10 as i32)) as u32))))) {
        return status;
    }
    if ((*(neigh_rpt)).resp_time) != 0 {
        populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(neigh_rpt)).resp_time) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    } else {
        populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (((*(trigger_info)).timestamp) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u8, (((19 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).token)) as *mut u8, (((*(btm_data)).token) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).mode)) as *mut u8, (((*(btm_data)).btm_request_mode) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).disassoc_tim)) as *mut u32, { let __a: u32 = (*(btm_data)).disassoc_timer; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).validity_timer)) as *mut u32, { let __a: u32 = (*(btm_data)).validity_interval; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).cand_lst_cnt)) as *mut u8, (((*(btm_data)).candidate_list_count) as u8));
    wlan_diag_btm_info::__bf_set_band((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info), (*(btm_data)).band);
    {
        host_diag_event_report_payload((((3361 as i32)) as u16), (((52u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void));
    }
    if is_wtc {
        cm_roam_wtc_btm_event(trigger_info, (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_btm_response_data), vdev_id, ((1 as i32)) != 0);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(btm_data)).candidate_list_count))) { break '__kf_loop_1; }
            cm_roam_btm_candidate_event((((((((&raw mut (*(btm_data)).btm_cand)) as *mut wmi_btm_req_candidate_info)).wrapping_offset((i) as isize))) as *mut wmi_btm_req_candidate_info), vdev_id, i);
        }
    }
    return status;
}

// source line 7625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_btm_block_event(mut vdev_id: u8, mut token: u8, mut reason: u32) -> u32 {
    let mut wlan_diag_event: wlan_diag_btm_info = core::mem::zeroed::<wlan_diag_btm_info>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u8, (((47 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).token)) as *mut u8, token);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).sub_reason)) as *mut u8, ((reason) as u8));
    {
        host_diag_event_report_payload((((3361 as i32)) as u16), (((52u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_btm_info)) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 7645
unsafe extern "C" fn wlan_convert_bitmap_to_band(mut bitmap: u8) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut band: u32 = (0 as u32);
    let mut band_bitmap: u64 = ((bitmap) as u64);
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) <= ((3 as i32)))) { break '__kf_loop_1; }
            if __qdf_test_bit(((((((i) as i32)).wrapping_sub((1 as i32)))) as u32), (((&raw mut (band_bitmap))) as *mut u64)) {
                band = ((i) as u32);
                break '__kf_loop_1;
            }
        }
    }
    return band;
}

// source line 7665
unsafe extern "C" fn wlan_convert_reg_to_diag_band(mut band: u32) -> u32 {
    match ((band) as i128) {
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 7680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_mlo_setup_event(mut vdev: *mut wlan_objmgr_vdev, mut frame_data: *mut roam_frame_info, mut link_info: *mut roam_mlo_link_info) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut wlan_diag_event: wlan_diag_mlo_setup = core::mem::zeroed::<wlan_diag_mlo_setup>();
    if (!(mlo_is_mld_sta(vdev))) {
        return (((16 as i32)) as u32);
    }
    if (!((*(link_info)).present)) {
        return (((16 as i32)) as u32);
    }
    if (!((*(link_info)).present)) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_setup)) as *mut core::ffi::c_void), (((124u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((3 as i32)) as u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(link_info)).num_links) as i32)))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((i) as isize))).link_id)) as *mut u8, ((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).link_id);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((i) as isize))).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((i) as isize))).band)) as *mut u8, ((wlan_convert_reg_to_diag_band(((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).link_band)) as u8));
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((i) as isize))).link_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info)) as *mut wlan_diag_mlo_cmn_info)).wrapping_offset((i) as isize))).status)) as *mut u8, (((if (((((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).link_accepted) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((i) as isize))).link_id)) as *mut u8, ((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).link_id);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((i) as isize))).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((i) as isize))).link_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((i) as isize))).band)) as *mut u8, ((wlan_convert_reg_to_diag_band(((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).link_band)) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((i) as isize))).status)) as *mut u8, (((if (((((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).link_accepted) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (wlan_diag_event).mlo_cmn_info_ext)) as *mut wlan_diag_mlo_cmn_info_ext)).wrapping_offset((i) as isize))).freq)) as *mut u32, ((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).freq);
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).fw_timestamp)) as *mut u64, ((((*((((&raw mut (*(link_info)).ml_info)) as *mut roam_ml_info)).wrapping_offset((i) as isize))).timestamp).wrapping_mul((((1000 as i32)) as u64))));
        }
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).num_links)) as *mut u8, (*(link_info)).num_links);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).num_link_ext)) as *mut u8, (*(link_info)).num_links);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).ext_link_info_size)) as *mut u32, (((16u64)) as u32));
    {
        host_diag_event_report_payload((((3415 as i32)) as u16), (((124u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_mlo_setup)) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 7761
#[inline(always)]
unsafe extern "C" fn cm_roam_check_mlo_info_present_in_frame_data(mut frame_data: *mut roam_frame_info) -> bool {
    return ((*(frame_data)).link_info).present;
}

// source line 7775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_mgmt_frame_event(mut vdev: *mut wlan_objmgr_vdev, mut frame_data: *mut roam_frame_info, mut scan_data: *mut wmi_roam_scan_data, mut result: *mut wmi_roam_result) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    let mut diag_event: u16 = 0 as u16;
    let mut is_mlo: bool = ((0 as i32)) != 0;
    let mut wlan_diag_event: wlan_diag_packet_info = core::mem::zeroed::<wlan_diag_packet_info>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info)) as *mut core::ffi::c_void), (((319u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), wlan_vdev_get_id(vdev), (((*(frame_data)).timestamp) as u64), (((&raw mut (*(frame_data)).bssid)) as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).sn)) as *mut u32, (((*(frame_data)).seq_num) as u32));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).auth_algo)) as *mut u8, (*(frame_data)).auth_algo);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi)) as *mut i32, (*(frame_data)).rssi);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).tx_fail_reason)) as *mut u8, ((wlan_get_qdf_to_diag_txrx_status((*(frame_data)).tx_status)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).tx_status)) as *mut u8, ((wlan_get_diag_tx_status((*(frame_data)).tx_status)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).status)) as *mut u8, (((*(frame_data)).status_code) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).assoc_id)) as *mut u16, (*(frame_data)).assoc_id);
    if (*(scan_data)).present {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(scan_data)).num_ap) as i32)))) { break '__kf_loop_1; }
                if ((((i) as i32)) >= ((9 as i32))) {
                    break '__kf_loop_1;
                }
                if (!((qdf_mem_cmp((((((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi)) as *mut i32, ((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul(((*((((&raw mut (*(scan_data)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).rssi))) as i32));
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (((((*(frame_data)).r#type) as i32)) == ((3 as i32))) {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u16, ((((cm_roam_get_eapol_tag((((*(frame_data)).subtype) as u32))) as u8)) as u16));
        diag_event = (((3363 as i32)) as u16);
        wlan_diag_packet_info::__bf_set_supported_links((((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info), ((wlan_convert_bitmap_to_band((*(frame_data)).band)) as u8));
    } else {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u16, ((((cm_roam_get_tag((((*(frame_data)).subtype) as u32), (!(((*(frame_data)).is_rsp) != 0)))) as u8)) as u16));
        diag_event = (((3355 as i32)) as u16);
        wlan_diag_packet_info::__bf_set_supported_links((((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info), (*(frame_data)).band);
        if ((*(frame_data)).band) != 0 {
            is_mlo = ((1 as i32)) != 0;
            status = wlan_populate_roam_mld_log_param(vdev, (((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info), ((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).subtype)) as *const u16)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d Unable to populate MLO parameter\0".as_ptr()) as *const u8), ((b"cm_roam_mgmt_frame_event\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                return status;
            }
        }
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).subtype)) as *const u16)) as i32)) > ((7 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).subtype)) as *const u16)) as i32)) < ((12 as i32))))) {
        core::ptr::write_unaligned(((&raw mut (wlan_diag_event).reason)) as *mut u8, (((*(frame_data)).status_code) as u8));
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).subtype)) as *const u16)) as i32)) == ((8 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).subtype)) as *const u16)) as i32)) == ((10 as i32))))) {
        wlan_populate_vsie(vdev, (((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info), ((0 as i32)) != 0);
    }
    {
        host_diag_event_report_payload(diag_event, (((319u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info)) as *mut core::ffi::c_void));
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).subtype)) as *const u16)) as i32)) == ((7 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (wlan_diag_event).subtype)) as *const u16)) as i32)) == ((5 as i32))))) {
        if cm_roam_check_mlo_info_present_in_frame_data(frame_data) {
            cm_roam_mlo_setup_info(vdev, frame_data);
        } else {
            wlan_connectivity_mlo_setup_event(vdev, is_mlo);
        }
        if ((((((*(result)).present) as i32)) != 0) && ((!(((*(result)).status) != 0)))) {
            wlan_connectivity_sta_info_event(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev), ((1 as i32)) != 0);
        }
    }
    return status;
}

// source line 7886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_beacon_loss_disconnect_event(mut psoc: *mut wlan_objmgr_psoc, mut bssid: qdf_mac_addr, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = (0 as u32);
    let mut wlan_diag_event: wlan_diag_packet_info = core::mem::zeroed::<wlan_diag_packet_info>();
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev[%d] is null\0".as_ptr()) as *const u8), ((b"cm_roam_beacon_loss_disconnect_event\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return status;
    }
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info)) as *mut core::ffi::c_void), (((319u64)) as u32));
    populate_diag_cmn((((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn), vdev_id, (0 as u64), (((&raw mut (bssid))) as *mut qdf_mac_addr));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u16, (((12 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).rssi)) as *mut i32, ((mlme_get_hb_ap_rssi(vdev)) as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    {
        host_diag_event_report_payload((((3355 as i32)) as u16), (((319u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_packet_info)) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 7923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_rso_stop(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut send_resp: bool = ((1 as i32)) != 0;
    let mut start_timer: bool = false;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"cm_send_rso_stop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    start_timer = cm_roam_offload_enabled(wlan_vdev_get_psoc(vdev));
    cm_roam_state_change(wlan_vdev_get_pdev(vdev), wlan_vdev_get_id(vdev), (((3 as i32)) as u32), (((4 as i32)) as u8), (((&raw mut (send_resp))) as *mut bool), start_timer);
    if send_resp {
        return (((11 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 7947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_send_ho_delay_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut param_value: u16) -> u32 {
    let mut status: u32 = 0 as u32;
    wlan_cm_roam_set_ho_delay_config(psoc, param_value);
    status = wlan_cm_tgt_send_roam_ho_delay_config(psoc, vdev_id, param_value);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send roam HO delay config\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 7962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_exclude_rm_partial_scan_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut param_value: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    wlan_cm_set_exclude_rm_partial_scan_freq(psoc, param_value);
    status = wlan_cm_tgt_exclude_rm_partial_scan_freq(psoc, vdev_id, param_value);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to exclude roam partial scan channels\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 7976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_full_scan_6ghz_on_disc(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut param_value: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    wlan_cm_roam_set_full_scan_6ghz_on_disc(psoc, param_value);
    status = wlan_cm_tgt_send_roam_full_scan_6ghz_on_disc(psoc, vdev_id, param_value);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"fail to send 6 GHz channels inclusion in full scan\0".as_ptr()) as *const u8));
    }
    return status;
}

