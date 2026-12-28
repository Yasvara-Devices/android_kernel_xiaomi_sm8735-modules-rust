// ===========================================================================
// LAYER 1: Module Core Logic — wlan_fw_offload_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/fw_offload/core/src/wlan_fw_offload_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_get_psoc_obj(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_fwol_psoc_obj {
    return ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((29 as i32)) as u32))) as *mut wlan_fwol_psoc_obj);
}

// source line 51
unsafe extern "C" fn fwol_mpta_helper_config_get(mut psoc: *mut wlan_objmgr_psoc, mut coex_config: *mut wlan_fwol_coex_config) {
}

// source line 76
unsafe extern "C" fn fwol_three_way_coex_config_legacy_config_get(mut psoc: *mut wlan_objmgr_psoc, mut coex_config: *mut wlan_fwol_coex_config) {
}

// source line 84
unsafe extern "C" fn fwol_init_coex_config_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut coex_config: *mut wlan_fwol_coex_config) {
    (*(coex_config)).btc_mode = (((*(cfg_psoc_get_values(psoc))).__CFG_BTC_MODE_internal) as u8);
    (*(coex_config)).antenna_isolation = (((*(cfg_psoc_get_values(psoc))).__CFG_ANTENNA_ISOLATION_internal) as u8);
    (*(coex_config)).max_tx_power_for_btc = (((*(cfg_psoc_get_values(psoc))).__CFG_MAX_TX_POWER_FOR_BTC_internal) as u8);
    (*(coex_config)).wlan_low_rssi_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_WLAN_LOW_RSSI_THRESHOLD_internal) as i16);
    (*(coex_config)).bt_low_rssi_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_BT_LOW_RSSI_THRESHOLD_internal) as i16);
    (*(coex_config)).bt_interference_low_ll = (((*(cfg_psoc_get_values(psoc))).__CFG_BT_INTERFERENCE_LOW_LL_internal) as i16);
    (*(coex_config)).bt_interference_low_ul = (((*(cfg_psoc_get_values(psoc))).__CFG_BT_INTERFERENCE_LOW_UL_internal) as i16);
    (*(coex_config)).bt_interference_medium_ll = (((*(cfg_psoc_get_values(psoc))).__CFG_BT_INTERFERENCE_MEDIUM_LL_internal) as i16);
    (*(coex_config)).bt_interference_medium_ul = (((*(cfg_psoc_get_values(psoc))).__CFG_BT_INTERFERENCE_MEDIUM_UL_internal) as i16);
    (*(coex_config)).bt_interference_high_ll = (((*(cfg_psoc_get_values(psoc))).__CFG_BT_INTERFERENCE_HIGH_LL_internal) as i16);
    (*(coex_config)).bt_interference_high_ul = (((*(cfg_psoc_get_values(psoc))).__CFG_BT_INTERFERENCE_HIGH_UL_internal) as i16);
    fwol_mpta_helper_config_get(psoc, coex_config);
    (*(coex_config)).bt_sco_allow_wlan_2g_scan = (*(cfg_psoc_get_values(psoc))).__CFG_BT_SCO_ALLOW_WLAN_2G_SCAN_internal;
    fwol_three_way_coex_config_legacy_config_get(psoc, coex_config);
    (*(coex_config)).ble_scan_coex_policy = (*(cfg_psoc_get_values(psoc))).__CFG_BLE_SCAN_COEX_POLICY_internal;
}

// source line 121
unsafe extern "C" fn fwol_init_thermal_stats_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut thermal_temp: *mut wlan_fwol_thermal_temp) {
    (*(thermal_temp)).therm_stats_offset = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_STATS_TEMP_OFFSET_internal) as u8);
}

// source line 136
unsafe extern "C" fn fwol_init_thermal_temp_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut thermal_temp: *mut wlan_fwol_thermal_temp) {
    (*((((&raw mut (*(thermal_temp)).thermal_temp_min_level)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MIN_LEVEL0_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_max_level)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MAX_LEVEL0_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_min_level)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MIN_LEVEL1_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_max_level)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MAX_LEVEL1_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_min_level)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MIN_LEVEL2_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_max_level)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MAX_LEVEL2_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_min_level)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MIN_LEVEL3_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_max_level)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MAX_LEVEL3_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_min_level)) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MIN_LEVEL4_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_max_level)) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MAX_LEVEL4_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_min_level)) as *mut u16)).wrapping_offset(((5 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MIN_LEVEL5_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).thermal_temp_max_level)) as *mut u16)).wrapping_offset(((5 as i32)) as isize)) = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_TEMP_MAX_LEVEL5_internal) as u16);
    (*(thermal_temp)).thermal_mitigation_enable = (*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_MITIGATION_ENABLE_internal;
    (*(thermal_temp)).throttle_period = (*(cfg_psoc_get_values(psoc))).__CFG_THROTTLE_PERIOD_internal;
    (*(thermal_temp)).thermal_sampling_time = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_SAMPLING_TIME_internal) as u16);
    (*((((&raw mut (*(thermal_temp)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_THROTTLE_DUTY_CYCLE_LEVEL0_internal;
    (*((((&raw mut (*(thermal_temp)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_THROTTLE_DUTY_CYCLE_LEVEL1_internal;
    (*((((&raw mut (*(thermal_temp)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_THROTTLE_DUTY_CYCLE_LEVEL2_internal;
    (*((((&raw mut (*(thermal_temp)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_THROTTLE_DUTY_CYCLE_LEVEL3_internal;
    (*((((&raw mut (*(thermal_temp)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_THROTTLE_DUTY_CYCLE_LEVEL4_internal;
    (*((((&raw mut (*(thermal_temp)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_THROTTLE_DUTY_CYCLE_LEVEL5_internal;
    (*(thermal_temp)).priority_apps = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_APPS_PRIORITY_internal) as u8);
    (*(thermal_temp)).priority_wpps = (((*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_WPPS_PRIOITY_internal) as u8);
    (*(thermal_temp)).thermal_action = (*(cfg_psoc_get_values(psoc))).__CFG_THERMAL_MGMT_ACTION_internal;
    fwol_init_thermal_stats_in_cfg(psoc, thermal_temp);
}

// source line 199
unsafe extern "C" fn fwol_set_neighbor_report_offload_params(mut psoc: *mut wlan_objmgr_psoc, mut fwol_neighbor_report_cfg: *mut wlan_fwol_neighbor_report_cfg) {
    let mut neighbor_report_offload: *mut cm_roam_neighbor_report_offload_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_neighbor_report_offload_params);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"fwol_set_neighbor_report_offload_params\0".as_ptr()) as *const u8), (((206 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"fwol_set_neighbor_report_offload_params\0".as_ptr()) as *const u8));
        return;
    }
    neighbor_report_offload = (((&raw mut ((((*(mlme_obj)).cfg).lfr).rso_user_config).neighbor_report_offload)) as *mut cm_roam_neighbor_report_offload_params);
    (*(neighbor_report_offload)).offload_11k_enable_bitmask = (*(fwol_neighbor_report_cfg)).enable_bitmask;
    (*(neighbor_report_offload)).params_bitmask = (((*(fwol_neighbor_report_cfg)).params_bitmask) as u8);
    (*(neighbor_report_offload)).time_offset = (*(fwol_neighbor_report_cfg)).time_offset;
    (*(neighbor_report_offload)).low_rssi_offset = (*(fwol_neighbor_report_cfg)).low_rssi_offset;
    (*(neighbor_report_offload)).bmiss_count_trigger = (*(fwol_neighbor_report_cfg)).bmiss_count_trigger;
    (*(neighbor_report_offload)).per_threshold_offset = (*(fwol_neighbor_report_cfg)).per_threshold_offset;
    (*(neighbor_report_offload)).neighbor_report_cache_timeout = (*(fwol_neighbor_report_cfg)).cache_timeout;
    (*(neighbor_report_offload)).max_neighbor_report_req_cap = (*(fwol_neighbor_report_cfg)).max_req_cap;
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_init_neighbor_report_cfg(mut psoc: *mut wlan_objmgr_psoc, mut fwol_neighbor_report_cfg: *mut wlan_fwol_neighbor_report_cfg) -> u32 {
    if (!(!(fwol_neighbor_report_cfg).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Neighbor report config pointer null\0".as_ptr()) as *const u8), ((b"fwol_init_neighbor_report_cfg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(fwol_neighbor_report_cfg)).enable_bitmask = (((*(cfg_psoc_get_values(psoc))).__CFG_OFFLOAD_11K_ENABLE_BITMASK_internal) as u32);
    (*(fwol_neighbor_report_cfg)).params_bitmask = (*(cfg_psoc_get_values(psoc))).__CFG_OFFLOAD_NEIGHBOR_REPORT_PARAMS_BITMASK_internal;
    (*(fwol_neighbor_report_cfg)).time_offset = (*(cfg_psoc_get_values(psoc))).__CFG_OFFLOAD_NEIGHBOR_REPORT_TIME_OFFSET_internal;
    (*(fwol_neighbor_report_cfg)).low_rssi_offset = (*(cfg_psoc_get_values(psoc))).__CFG_OFFLOAD_NEIGHBOR_REPORT_LOW_RSSI_OFFSET_internal;
    (*(fwol_neighbor_report_cfg)).bmiss_count_trigger = (*(cfg_psoc_get_values(psoc))).__CFG_OFFLOAD_NEIGHBOR_REPORT_BMISS_COUNT_TRIGGER_internal;
    (*(fwol_neighbor_report_cfg)).per_threshold_offset = (*(cfg_psoc_get_values(psoc))).__CFG_OFFLOAD_NEIGHBOR_REPORT_PER_THRESHOLD_OFFSET_internal;
    (*(fwol_neighbor_report_cfg)).cache_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_OFFLOAD_NEIGHBOR_REPORT_CACHE_TIMEOUT_internal;
    (*(fwol_neighbor_report_cfg)).max_req_cap = (*(cfg_psoc_get_values(psoc))).__CFG_OFFLOAD_NEIGHBOR_REPORT_MAX_REQ_CAP_internal;
    fwol_set_neighbor_report_offload_params(psoc, fwol_neighbor_report_cfg);
    return (0 as u32);
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_init_adapt_dwelltime_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut dwelltime_params: *mut adaptive_dwelltime_params) -> u32 {
    if (!(!(dwelltime_params).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dwelltime params config pointer null\0".as_ptr()) as *const u8), ((b"fwol_init_adapt_dwelltime_in_cfg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dwelltime_params)).is_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ADAPTIVE_DWELL_MODE_ENABLED_internal;
    (*(dwelltime_params)).dwelltime_mode = (((*(cfg_psoc_get_values(psoc))).__CFG_GLOBAL_ADAPTIVE_DWELL_MODE_internal) as u8);
    (*(dwelltime_params)).lpf_weight = (((*(cfg_psoc_get_values(psoc))).__CFG_ADAPT_DWELL_LPF_WEIGHT_internal) as u8);
    (*(dwelltime_params)).passive_mon_intval = (((*(cfg_psoc_get_values(psoc))).__CFG_ADAPT_DWELL_PASMON_INTVAL_internal) as u8);
    (*(dwelltime_params)).wifi_act_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_ADAPT_DWELL_WIFI_THRESH_internal) as u8);
    return (0 as u32);
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_set_adaptive_dwelltime_config(mut dwelltime_params: *mut adaptive_dwelltime_params) -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"fwol_set_adaptive_dwelltime_config\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = wma_send_adapt_dwelltime_params(((wma_handle) as *mut core::ffi::c_void), dwelltime_params);
    return status;
}

// source line 316
unsafe extern "C" fn fwol_parse_probe_req_ouis(mut psoc: *mut wlan_objmgr_psoc, mut allowlist: *mut wlan_fwol_ie_allowlist) {
    let mut probe_req_ouis: [u8; 160] = core::mem::zeroed::<[u8; 160]>();
    let mut voui: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut oui_indx: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut hex_value: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                probe_req_ouis = { let mut __init: [u8; 160] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                voui = (((&raw mut (*(allowlist)).probe_req_voui)) as *mut u32);
                oui_indx = (0 as u32);
                qdf_str_lcopy((((&raw mut (probe_req_ouis))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_OUI_internal)) as *const u8), (((160 as i32)) as u32));
                str = (((&raw mut (probe_req_ouis))) as *mut u8);
                (*(allowlist)).no_of_probe_req_ouis = (0 as u32);
                if (!((qdf_str_len(((str) as *const u8))) != 0)) {
                    __qdf_trace_noop((((102 as i32)) as u32), ((b"NO OUIs to parse\0".as_ptr()) as *const u8));
                    return;
                }
                token = strsep((((&raw mut (str))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(token).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((qdf_str_len(((token) as *const u8))) != ((((8 as i32)) as u64))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ret = kstrtouint(((token) as *const u8), (((16 as i32)) as u32), (((&raw mut (hex_value))) as *mut u32));
                if (ret) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (*(voui).wrapping_offset(({ let __old = oui_indx; let __nv = (__old).wrapping_add(1); oui_indx = __nv; __old }) as isize)) = __fswab32(hex_value);
                if ((oui_indx) >= ((((16 as i32)) as u32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_token
            2 => {
                token = strsep((((&raw mut (str))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                if (!((oui_indx) != 0)) {
                    (*(allowlist)).ie_allowlist = ((0 as i32)) != 0;
                    return;
                }
                (*(allowlist)).no_of_probe_req_ouis = oui_indx;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 368
unsafe extern "C" fn fwol_validate_ie_bitmaps(mut psoc: *mut wlan_objmgr_psoc, mut allowlist: *mut wlan_fwol_ie_allowlist) -> bool {
    if (!(((((((((((((((((*(allowlist)).ie_bitmap_0) != 0) || (((*(allowlist)).ie_bitmap_1) != 0))) || (((*(allowlist)).ie_bitmap_2) != 0))) || (((*(allowlist)).ie_bitmap_3) != 0))) || (((*(allowlist)).ie_bitmap_4) != 0))) || (((*(allowlist)).ie_bitmap_5) != 0))) || (((*(allowlist)).ie_bitmap_6) != 0))) || (((*(allowlist)).ie_bitmap_7) != 0)))) {
        return ((0 as i32)) != 0;
    }
    if ((((((*(allowlist)).ie_bitmap_6) & ((((536870912 as i32)) as u32)))) != 0) && (((qdf_str_len((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_OUI_internal)) as *const u8))) < ((((8 as i32)) as u64))))) {
        return ((0 as i32)) != 0;
    }
    if (((!(((((*(allowlist)).ie_bitmap_6) & ((((536870912 as i32)) as u32)))) != 0))) && (((qdf_str_len((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_OUI_internal)) as *const u8))) > ((0 as u64))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 396
unsafe extern "C" fn fwol_init_ie_whiltelist_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut allowlist: *mut wlan_fwol_ie_allowlist) {
    (*(allowlist)).ie_allowlist = (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_IE_ALLOWLIST_internal;
    (*(allowlist)).ie_bitmap_0 = (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_IE_BIT_MAP0_internal;
    (*(allowlist)).ie_bitmap_1 = (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_IE_BIT_MAP1_internal;
    (*(allowlist)).ie_bitmap_2 = (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_IE_BIT_MAP2_internal;
    (*(allowlist)).ie_bitmap_3 = (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_IE_BIT_MAP3_internal;
    (*(allowlist)).ie_bitmap_4 = (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_IE_BIT_MAP4_internal;
    (*(allowlist)).ie_bitmap_5 = (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_IE_BIT_MAP5_internal;
    (*(allowlist)).ie_bitmap_6 = (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_IE_BIT_MAP6_internal;
    (*(allowlist)).ie_bitmap_7 = (*(cfg_psoc_get_values(psoc))).__CFG_PROBE_REQ_IE_BIT_MAP7_internal;
    if (!(fwol_validate_ie_bitmaps(psoc, allowlist))) {
        (*(allowlist)).ie_allowlist = ((0 as i32)) != 0;
    }
    fwol_parse_probe_req_ouis(psoc, allowlist);
}

// source line 431
unsafe extern "C" fn ucfg_fwol_fetch_dhcp_server_settings(mut psoc: *mut wlan_objmgr_psoc, mut fwol_cfg: *mut wlan_fwol_cfg) {
}

// source line 445
unsafe extern "C" fn ucfg_fwol_fetch_tsf_gpio_pin(mut psoc: *mut wlan_objmgr_psoc, mut fwol_cfg: *mut wlan_fwol_cfg) {
    (*(fwol_cfg)).tsf_gpio_pin = (((*(cfg_psoc_get_values(psoc))).__CFG_SET_TSF_GPIO_PIN_internal) as u32);
}

// source line 490
unsafe extern "C" fn fwol_init_tsf_accuracy_configs(mut psoc: *mut wlan_objmgr_psoc, mut fwol_cfg: *mut wlan_fwol_cfg) {
}

// source line 503
unsafe extern "C" fn ucfg_fwol_init_tsf_ptp_options(mut psoc: *mut wlan_objmgr_psoc, mut fwol_cfg: *mut wlan_fwol_cfg) {
    (*(fwol_cfg)).tsf_ptp_options = (*(cfg_psoc_get_values(psoc))).__CFG_SET_TSF_PTP_OPT_internal;
    (*(fwol_cfg)).tsf_sync_enable = (*(cfg_psoc_get_values(psoc))).__CFG_TSF_SYNC_ENABLE_internal;
    fwol_init_tsf_accuracy_configs(psoc, fwol_cfg);
}

// source line 538
unsafe extern "C" fn ucfg_fwol_fetch_tsf_irq_host_gpio_pin(mut psoc: *mut wlan_objmgr_psoc, mut fwol_cfg: *mut wlan_fwol_cfg) {
}

// source line 565
unsafe extern "C" fn ucfg_fwol_fetch_tsf_sync_host_gpio_pin(mut psoc: *mut wlan_objmgr_psoc, mut fwol_cfg: *mut wlan_fwol_cfg) {
}

// source line 578
unsafe extern "C" fn ucfg_fwol_init_sae_cfg(mut psoc: *mut wlan_objmgr_psoc, mut fwol_cfg: *mut wlan_fwol_cfg) {
    (*(fwol_cfg)).sae_enable = (*(cfg_psoc_get_values(psoc))).__CFG_IS_SAE_ENABLED_internal;
}

// source line 598
unsafe extern "C" fn ucfg_fwol_fetch_ra_filter(mut psoc: *mut wlan_objmgr_psoc, mut fwol_cfg: *mut wlan_fwol_cfg) {
    (*(fwol_cfg)).is_rate_limit_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_RA_FILTER_ENABLE_internal;
}

// source line 611
unsafe extern "C" fn fwol_thermal_init(mut fwol_obj: *mut wlan_fwol_psoc_obj) {
    ((*(fwol_obj)).thermal_throttle).level = (0 as u32);
    ((*(fwol_obj)).thermal_throttle).pdev_id = (4294967295 as u32);
}

// source line 623
#[inline(always)]
unsafe extern "C" fn fwol_ofdm_scrambler_init(mut fwol_cfg: *mut wlan_fwol_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    (*(fwol_cfg)).enable_ofdm_scrambler_seed = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_OFDM_SCRAMBLER_SEED_internal;
}

// source line 645
unsafe extern "C" fn fwol_init_bw_mitigation_param_in_cfg(mut psoc: *mut wlan_objmgr_psoc, mut fwol_cfg: *mut wlan_fwol_cfg) {
    let mut bwm_param: *mut wlan_fwol_bwm_params = (((&raw mut (*(fwol_cfg)).bwm_params_cfg)) as *mut wlan_fwol_bwm_params);
    (*(bwm_param)).bw_mitigation_enable = (*(cfg_psoc_get_values(psoc))).__CFG_DDR_BW_MITIGATION_ENABLE_internal;
    (*(bwm_param)).bw_sampling_time = (((*(cfg_psoc_get_values(psoc))).__CFG_DDR_BWM_SAMPLING_TIME_internal) as u16);
    (*((((&raw mut (*(bwm_param)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL0_internal;
    (*((((&raw mut (*(bwm_param)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL1_internal;
    (*((((&raw mut (*(bwm_param)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL2_internal;
    (*((((&raw mut (*(bwm_param)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL3_internal;
    (*((((&raw mut (*(bwm_param)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL4_internal;
    (*((((&raw mut (*(bwm_param)).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = (*(cfg_psoc_get_values(psoc))).__CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL5_internal;
    (*(bwm_param)).priority_bwm = (((*(cfg_psoc_get_values(psoc))).__CFG_DDR_BWM_PRIORITY_internal) as u8);
}

// source line 676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_cfg_on_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut fwol_cfg: *mut wlan_fwol_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_cfg);
    let mut enable_fw_module_log_level_num: u64 = 0 as u64;
    let mut enable_fw_wow_mod_log_level_num: u64 = 0 as u64;
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"fwol_cfg_on_psoc_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    fwol_cfg = (((&raw mut (*(fwol_obj)).cfg)) as *mut wlan_fwol_cfg);
    fwol_init_coex_config_in_cfg(psoc, (((&raw mut (*(fwol_cfg)).coex_config)) as *mut wlan_fwol_coex_config));
    fwol_init_thermal_temp_in_cfg(psoc, (((&raw mut (*(fwol_cfg)).thermal_temp_cfg)) as *mut wlan_fwol_thermal_temp));
    fwol_init_bw_mitigation_param_in_cfg(psoc, fwol_cfg);
    fwol_init_ie_whiltelist_in_cfg(psoc, (((&raw mut (*(fwol_cfg)).ie_allowlist_cfg)) as *mut wlan_fwol_ie_allowlist));
    fwol_init_neighbor_report_cfg(psoc, (((&raw mut (*(fwol_cfg)).neighbor_report_cfg)) as *mut wlan_fwol_neighbor_report_cfg));
    (*(fwol_cfg)).ani_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_ANI_internal;
    (*(fwol_cfg)).pcie_config = (((*(cfg_psoc_get_values(psoc))).__CFG_PCIE_CONFIG_internal) as u8);
    (*(fwol_cfg)).enable_rts_sifsbursting = (*(cfg_psoc_get_values(psoc))).__CFG_SET_RTS_FOR_SIFS_BURSTING_internal;
    (*(fwol_cfg)).enable_sifs_burst = (((*(cfg_psoc_get_values(psoc))).__CFG_SET_SIFS_BURST_internal) as u8);
    (*(fwol_cfg)).max_mpdus_inampdu = (((*(cfg_psoc_get_values(psoc))).__CFG_MAX_MPDUS_IN_AMPDU_internal) as u8);
    (*(fwol_cfg)).enable_phy_reg_retention = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_PHY_REG_internal) as u8);
    (*(fwol_cfg)).upper_brssi_thresh = (((*(cfg_psoc_get_values(psoc))).__CFG_UPPER_BRSSI_THRESH_internal) as u16);
    (*(fwol_cfg)).lower_brssi_thresh = (((*(cfg_psoc_get_values(psoc))).__CFG_LOWER_BRSSI_THRESH_internal) as u16);
    (*(fwol_cfg)).enable_dtim_1chrx = (*(cfg_psoc_get_values(psoc))).__CFG_DTIM_1CHRX_ENABLE_internal;
    (*(fwol_cfg)).dynamic_bw_switch = (*(cfg_psoc_get_values(psoc))).__CFG_DYNAMIC_BW_SWITCH_internal;
    (*(fwol_cfg)).alternative_chainmask_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_COEX_ALT_CHAINMASK_internal;
    (*(fwol_cfg)).smart_chainmask_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SMART_CHAINMASK_internal;
    (*(fwol_cfg)).get_rts_profile = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_FW_RTS_PROFILE_internal) as u16);
    (*(fwol_cfg)).enable_fw_log_level = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_FW_DEBUG_LOG_LEVEL_internal) as u16);
    (*(fwol_cfg)).enable_fw_log_type = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_FW_LOG_TYPE_internal) as u16);
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_FW_MODULE_LOG_LEVEL_internal)) as *const u8), (((&raw mut (*(fwol_cfg)).enable_fw_module_log_level)) as *mut u8), (((512 as i32)) as u64), (((&raw mut (enable_fw_module_log_level_num))) as *mut u64));
    (*(fwol_cfg)).enable_fw_module_log_level_num = ((enable_fw_module_log_level_num) as u8);
    qdf_uint8_array_parse((((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_FW_WOW_MODULE_LOG_LEVEL_internal)) as *const u8), (((&raw mut (*(fwol_cfg)).enable_fw_mod_wow_log_level)) as *mut u8), (((512 as i32)) as u64), (((&raw mut (enable_fw_wow_mod_log_level_num))) as *mut u64));
    (*(fwol_cfg)).enable_fw_mod_wow_log_level_num = ((enable_fw_wow_mod_log_level_num) as u8);
    ucfg_fwol_init_tsf_ptp_options(psoc, fwol_cfg);
    ucfg_fwol_init_sae_cfg(psoc, fwol_cfg);
    (*(fwol_cfg)).gcmp_enable = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_GCMP_internal;
    (*(fwol_cfg)).enable_tx_sch_delay = (((*(cfg_psoc_get_values(psoc))).__CFG_TX_SCH_DELAY_internal) as u8);
    (*(fwol_cfg)).enable_secondary_rate = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SECONDARY_RATE_internal;
    fwol_init_adapt_dwelltime_in_cfg(psoc, (((&raw mut (*(fwol_cfg)).dwelltime_params)) as *mut adaptive_dwelltime_params));
    ucfg_fwol_fetch_ra_filter(psoc, fwol_cfg);
    ucfg_fwol_fetch_tsf_gpio_pin(psoc, fwol_cfg);
    ucfg_fwol_fetch_tsf_irq_host_gpio_pin(psoc, fwol_cfg);
    ucfg_fwol_fetch_tsf_sync_host_gpio_pin(psoc, fwol_cfg);
    ucfg_fwol_fetch_dhcp_server_settings(psoc, fwol_cfg);
    (*(fwol_cfg)).sap_xlna_bypass = (*(cfg_psoc_get_values(psoc))).__CFG_SET_SAP_XLNA_BYPASS_internal;
    (*(fwol_cfg)).enable_ilp = (*(cfg_psoc_get_values(psoc))).__CFG_SET_ENABLE_ILP_internal;
    (*(fwol_cfg)).sap_sho = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_SHO_CONFIG_internal;
    (*(fwol_cfg)).disable_hw_assist = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_HW_ASSIST_internal;
    fwol_thermal_init(fwol_obj);
    fwol_ofdm_scrambler_init(fwol_cfg, psoc);
    return status;
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_cfg_on_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 764
unsafe extern "C" fn fwol_process_get_elna_bypass_resp(mut event: *mut wlan_fwol_rx_event) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut cbs: *mut wlan_fwol_callbacks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_callbacks);
    let mut resp: *mut get_elna_bypass_response = (core::ptr::null_mut::<core::ffi::c_void>() as *mut get_elna_bypass_response);
    if (!(!(event).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Event buffer is NULL\0".as_ptr()) as *const u8), ((b"fwol_process_get_elna_bypass_resp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc = (*(event)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"fwol_process_get_elna_bypass_resp\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"fwol_process_get_elna_bypass_resp\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cbs = (((&raw mut (*(fwol_obj)).cbs)) as *mut wlan_fwol_callbacks);
    if ((*(cbs)).get_elna_bypass_callback).is_some() {
        resp = (((&raw mut (*(event)).get_elna_bypass_response)) as *mut get_elna_bypass_response);
        (((*(cbs)).get_elna_bypass_callback).unwrap_unchecked())((*(cbs)).get_elna_bypass_context, resp);
    } else {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer for callback\0".as_ptr()) as *const u8), ((b"fwol_process_get_elna_bypass_resp\0".as_ptr()) as *const u8));
        status = (((23 as i32)) as u32);
    }
    return status;
}

// source line 817
unsafe extern "C" fn fwol_process_get_thermal_stats_resp(mut event: *mut wlan_fwol_rx_event) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut cbs: *mut wlan_fwol_callbacks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_callbacks);
    let mut resp: *mut thermal_throttle_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut thermal_throttle_info);
    if (!(!(event).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Event buffer is NULL\0".as_ptr()) as *const u8), ((b"fwol_process_get_thermal_stats_resp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc = (*(event)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"fwol_process_get_thermal_stats_resp\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"fwol_process_get_thermal_stats_resp\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cbs = (((&raw mut (*(fwol_obj)).cbs)) as *mut wlan_fwol_callbacks);
    if ((!(cbs).is_null()) && (((*(cbs)).get_thermal_stats_callback).is_some())) {
        resp = ((wlan_fwol_rx_event::__fld_ptr_get_thermal_stats_response(((event) as *mut wlan_fwol_rx_event))) as *mut thermal_throttle_info);
        (((*(cbs)).get_thermal_stats_callback).unwrap_unchecked())((*(cbs)).get_thermal_stats_context, resp);
    } else {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer for callback\0".as_ptr()) as *const u8), ((b"fwol_process_get_thermal_stats_resp\0".as_ptr()) as *const u8));
        status = (((23 as i32)) as u32);
    }
    return status;
}

// source line 862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_process_event(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut event: *mut wlan_fwol_rx_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_rx_event);
    __qdf_trace_noop((((102 as i32)) as u32), ((b"msg type %d\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
    if (!(!((*(msg)).bodyptr).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid message body\0".as_ptr()) as *const u8), ((b"fwol_process_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    event = (((*(msg)).bodyptr) as *mut wlan_fwol_rx_event);
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    match (((((*(msg)).r#type) as i32)) as i128) {
        1 => '__kf_sw_1: {
            status = fwol_process_get_elna_bypass_resp(event);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = fwol_process_get_thermal_stats_resp(event);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    fwol_release_rx_event(event);
    return status;
}

// source line 894
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_release_rx_event(mut event: *mut wlan_fwol_rx_event) {
    if (!(!(event).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: event is NULL\0".as_ptr()) as *const u8), ((b"fwol_release_rx_event\0".as_ptr()) as *const u8));
        return;
    }
    if !((*(event)).psoc).is_null() {
        wlan_objmgr_psoc_release_ref((*(event)).psoc, (((71 as i32)) as u32));
    }
    __qdf_mem_free(((event) as *mut core::ffi::c_void));
}

// source line 906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_set_ilp_config(mut pdev: *mut wlan_objmgr_pdev, mut enable_ilp: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev_param: pdev_params = core::mem::zeroed::<pdev_params>();
    (pdev_param).param_id = (((202 as i32)) as u32);
    (pdev_param).param_value = enable_ilp;
    status = tgt_fwol_pdev_param_send(pdev, pdev_param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_pdev_param_pcie_hw_ilp failed %d\0".as_ptr()) as *const u8), ((b"fwol_set_ilp_config\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_set_sap_sho(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut sap_sho: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_param: vdev_set_params = core::mem::zeroed::<vdev_set_params>();
    (vdev_param).vdev_id = ((vdev_id) as u32);
    (vdev_param).param_id = (((164 as i32)) as u32);
    (vdev_param).param_value = sap_sho;
    status = tgt_fwol_vdev_param_send(psoc, vdev_param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_vdev_param_sho_config failed %d\0".as_ptr()) as *const u8), ((b"fwol_set_sap_sho\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fwol_configure_hw_assist(mut pdev: *mut wlan_objmgr_pdev, mut disable_hw_assist: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev_param: pdev_params = core::mem::zeroed::<pdev_params>();
    (pdev_param).param_id = (((207 as i32)) as u32);
    (pdev_param).param_value = ((disable_hw_assist) as u32);
    status = tgt_fwol_pdev_param_send(pdev, pdev_param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_pdev_param_disable_hw_assist failed %d\0".as_ptr()) as *const u8), ((b"fwol_configure_hw_assist\0".as_ptr()) as *const u8), status);
    }
    return status;
}

