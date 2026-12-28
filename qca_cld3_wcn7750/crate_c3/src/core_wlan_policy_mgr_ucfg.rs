// ===========================================================================
// LAYER 1: Module Core Logic — wlan_policy_mgr_ucfg
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_ucfg.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 47
unsafe extern "C" fn policy_mgr_init_same_mac_conc_sr_status(mut psoc: *mut wlan_objmgr_psoc) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_init_same_mac_conc_sr_status\0".as_ptr()) as *const u8));
        return;
    }
    ((*(pm_ctx)).cfg).sr_in_same_mac_conc = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SR_IN_SAME_MAC_CONC_internal;
}

// source line 66
unsafe extern "C" fn policy_mgr_init_cfg(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut cfg: *mut policy_mgr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_cfg);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_init_cfg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cfg = (((&raw mut (*(pm_ctx)).cfg)) as *mut policy_mgr_cfg);
    (*(cfg)).mcc_to_scc_switch = (((*(cfg_psoc_get_values(psoc))).__CFG_MCC_TO_SCC_SWITCH_internal) as u8);
    if (((((((*(cfg)).mcc_to_scc_switch) as i32)) != ((0 as i32)))) && ((((((*(cfg)).mcc_to_scc_switch) as i32)) < ((3 as i32))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: User configured mcc_to_scc_switch: %d, overwrite it to: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_init_cfg\0".as_ptr()) as *const u8), (((*(cfg)).mcc_to_scc_switch) as i32), (3 as i32));
        (*(cfg)).mcc_to_scc_switch = (((3 as i32)) as u8);
    }
    (*(cfg)).sys_pref = (((*(cfg_psoc_get_values(psoc))).__CFG_CONC_SYS_PREF_internal) as u8);
    if wlan_is_mlo_sta_nan_ndi_allowed(psoc) {
        (*(cfg)).max_conc_cxns = (((((*(cfg_psoc_get_values(psoc))).__CFG_MAX_CONC_CXNS_internal).wrapping_add((((1 as i32)) as u32)))) as u8);
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max_conc_cxns %d nan\0".as_ptr()) as *const u8), ((b"policy_mgr_init_cfg\0".as_ptr()) as *const u8), (((*(cfg)).max_conc_cxns) as i32));
    } else {
        (*(cfg)).max_conc_cxns = (((*(cfg_psoc_get_values(psoc))).__CFG_MAX_CONC_CXNS_internal) as u8);
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max_conc_cxns %d non-nan\0".as_ptr()) as *const u8), ((b"policy_mgr_init_cfg\0".as_ptr()) as *const u8), (((*(cfg)).max_conc_cxns) as i32));
    }
    (*(cfg)).max_conc_cxns = (((if (((((*(cfg)).max_conc_cxns) as i32)) < ((4 as i32))) { (((*(cfg)).max_conc_cxns) as i32) } else { (4 as i32) })) as u8);
    (*(cfg)).conc_rule1 = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_CONC_RULE1_internal) as u8);
    (*(cfg)).conc_rule2 = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_CONC_RULE2_internal) as u8);
    (*(cfg)).pcl_band_priority = (*(cfg_psoc_get_values(psoc))).__CFG_PCL_BAND_PRIORITY_internal;
    (*(cfg)).dbs_selection_plcy = (*(cfg_psoc_get_values(psoc))).__CFG_DBS_SELECTION_PLCY_internal;
    (*(cfg)).vdev_priority_list = (*(cfg_psoc_get_values(psoc))).__CFG_VDEV_CUSTOM_PRIORITY_LIST_internal;
    (*(cfg)).chnl_select_plcy = (*(cfg_psoc_get_values(psoc))).__CFG_CHNL_SELECT_LOGIC_CONC_internal;
    (*(cfg)).enable_mcc_adaptive_sch = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_MCC_ADAPTIVE_SCH_ENABLED_NAME_internal;
    (*(cfg)).enable_sta_cxn_5g_band = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_STA_CONNECTION_IN_5GHZ_internal) as u8);
    (*(cfg)).allow_mcc_go_diff_bi = (((*(cfg_psoc_get_values(psoc))).__CFG_ALLOW_MCC_GO_DIFF_BI_internal) as u8);
    (*(cfg)).dual_mac_feature = (((*(cfg_psoc_get_values(psoc))).__CFG_DUAL_MAC_FEATURE_DISABLE_internal) as u8);
    (*(cfg)).sbs_enable = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SBS_internal;
    (*(cfg)).is_force_1x1_enable = (*(cfg_psoc_get_values(psoc))).__CFG_FORCE_1X1_FEATURE_internal;
    (*(cfg)).sta_sap_scc_on_dfs_chnl = (((*(cfg_psoc_get_values(psoc))).__CFG_STA_SAP_SCC_ON_DFS_CHAN_internal) as u8);
    (*(cfg)).sta_sap_scc_on_indoor_channel = (*(cfg_psoc_get_values(psoc))).__CFG_STA_SAP_SCC_ON_INDOOR_CHAN_internal;
    if (*(cfg_psoc_get_values(psoc))).__CFG_INDOOR_CHANNEL_SUPPORT_internal {
        (*(cfg)).sta_sap_scc_on_indoor_channel = ((1 as i32)) != 0;
    }
    if (!((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DFS_MASTER_CAPABILITY_internal)) {
        (*(cfg)).sta_sap_scc_on_dfs_chnl = (0 as u8);
    }
    (*(cfg)).nan_sap_scc_on_lte_coex_chnl = (((*(cfg_psoc_get_values(psoc))).__CFG_NAN_SAP_SCC_ON_LTE_COEX_CHAN_internal) as u8);
    (*(cfg)).sta_sap_scc_on_lte_coex_chnl = (((*(cfg_psoc_get_values(psoc))).__CFG_STA_SAP_SCC_ON_LTE_COEX_CHAN_internal) as u8);
    (*(cfg)).sap_mandatory_chnl_enable = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SAP_MANDATORY_CHAN_LIST_internal) as u8);
    (*(cfg)).force_sap_20mhz_cc_id = (*(cfg_psoc_get_values(psoc))).__CFG_FORCE_SAP_20MHZ_CC_ID_ENABLE_internal;
    (*(cfg)).mark_indoor_chnl_disable = (((*(cfg_psoc_get_values(psoc))).__CFG_MARK_INDOOR_AS_DISABLE_FEATURE_internal) as u8);
    (*(cfg)).go_force_scc = (((*(cfg_psoc_get_values(psoc))).__CFG_P2P_GO_ENABLE_FORCE_SCC_internal) as u8);
    (*(cfg)).multi_sap_allowed_on_same_band = (*(cfg_psoc_get_values(psoc))).__CFG_MULTI_SAP_ALLOWED_ON_SAME_BAND_internal;
    policy_mgr_init_same_mac_conc_sr_status(psoc);
    (*(cfg)).use_sap_original_bw = (*(cfg_psoc_get_values(psoc))).__CFG_SAP_DEFAULT_BW_FOR_RESTART_internal;
    (*(cfg)).move_sap_go_1st_on_dfs_sta_csa = (*(cfg_psoc_get_values(psoc))).__CFG_MOVE_SAP_GO_1ST_ON_DFS_STA_CSA_internal;
    return (0 as u32);
}

// source line 157
unsafe extern "C" fn policy_mgr_deinit_cfg(mut psoc: *mut wlan_objmgr_psoc) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_deinit_cfg\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (*(pm_ctx)).cfg)) as *mut policy_mgr_cfg)) as *mut core::ffi::c_void), (((48u64)) as u32));
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = policy_mgr_init_cfg(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"ucfg_policy_mgr_psoc_open\0".as_ptr()) as *const u8));
        return status;
    }
    status = policy_mgr_psoc_open(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc open fail\0".as_ptr()) as *const u8), ((b"ucfg_policy_mgr_psoc_open\0".as_ptr()) as *const u8));
        policy_mgr_psoc_close(psoc);
        return status;
    }
    return (0 as u32);
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_psoc_close(mut psoc: *mut wlan_objmgr_psoc) {
    policy_mgr_psoc_close(psoc);
    policy_mgr_deinit_cfg(psoc);
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_mcc_scc_switch(mut psoc: *mut wlan_objmgr_psoc, mut mcc_scc_switch: *mut u8) -> u32 {
    return policy_mgr_get_mcc_scc_switch(psoc, mcc_scc_switch);
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_sys_pref(mut psoc: *mut wlan_objmgr_psoc, mut sys_pref: *mut u8) -> u32 {
    return policy_mgr_get_sys_pref(psoc, sys_pref);
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_set_sys_pref(mut psoc: *mut wlan_objmgr_psoc, mut sys_pref: u8) -> u32 {
    return policy_mgr_set_sys_pref(psoc, sys_pref);
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_conc_rule1(mut psoc: *mut wlan_objmgr_psoc, mut conc_rule1: *mut u8) -> u32 {
    return policy_mgr_get_conc_rule1(psoc, conc_rule1);
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_conc_rule2(mut psoc: *mut wlan_objmgr_psoc, mut conc_rule2: *mut u8) -> u32 {
    return policy_mgr_get_conc_rule2(psoc, conc_rule2);
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_chnl_select_plcy(mut psoc: *mut wlan_objmgr_psoc, mut chnl_select_plcy: *mut u32) -> u32 {
    return policy_mgr_get_chnl_select_plcy(psoc, chnl_select_plcy);
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_set_dynamic_mcc_adaptive_sch(mut psoc: *mut wlan_objmgr_psoc, mut dynamic_mcc_adaptive_sch: bool) -> u32 {
    return policy_mgr_set_dynamic_mcc_adaptive_sch(psoc, dynamic_mcc_adaptive_sch);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_dynamic_mcc_adaptive_sch(mut psoc: *mut wlan_objmgr_psoc, mut dynamic_mcc_adaptive_sch: *mut bool) -> u32 {
    return policy_mgr_get_dynamic_mcc_adaptive_sch(psoc, dynamic_mcc_adaptive_sch);
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_mcc_adaptive_sch(mut psoc: *mut wlan_objmgr_psoc, mut mcc_adaptive_sch: *mut bool) -> u32 {
    return policy_mgr_get_mcc_adaptive_sch(psoc, mcc_adaptive_sch);
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_sta_cxn_5g_band(mut psoc: *mut wlan_objmgr_psoc, mut enable_sta_cxn_5g_band: *mut u8) -> u32 {
    return policy_mgr_get_sta_cxn_5g_band(psoc, enable_sta_cxn_5g_band);
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_allow_mcc_go_diff_bi(mut psoc: *mut wlan_objmgr_psoc, mut allow_mcc_go_diff_bi: *mut u8) -> u32 {
    return policy_mgr_get_allow_mcc_go_diff_bi(psoc, allow_mcc_go_diff_bi);
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_dual_mac_feature(mut psoc: *mut wlan_objmgr_psoc, mut dual_mac_feature: *mut u8) -> u32 {
    return policy_mgr_get_dual_mac_feature(psoc, dual_mac_feature);
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_dual_sta_feature(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return policy_mgr_allow_multiple_sta_connections(psoc);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_force_1x1(mut psoc: *mut wlan_objmgr_psoc, mut force_1x1: *mut u8) -> u32 {
    return policy_mgr_get_force_1x1(psoc, force_1x1);
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_max_conc_cxns(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return policy_mgr_get_max_conc_cxns(psoc);
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_set_max_conc_cxns(mut psoc: *mut wlan_objmgr_psoc, mut max_conc_cxns: u32) -> u32 {
    return policy_mgr_set_max_conc_cxns(psoc, max_conc_cxns);
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_radio_combinations(mut psoc: *mut wlan_objmgr_psoc, mut comb: *mut radio_combination, mut comb_max: u32, mut comb_num: *mut u32) -> u32 {
    return policy_mgr_get_radio_combinations(psoc, comb, comb_max, comb_num);
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_sta_sap_scc_on_dfs_chnl(mut psoc: *mut wlan_objmgr_psoc, mut sta_sap_scc_on_dfs_chnl: *mut u8) -> u32 {
    return policy_mgr_get_sta_sap_scc_on_dfs_chnl(psoc, sta_sap_scc_on_dfs_chnl);
}

// source line 315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_dfs_master_dynamic_enabled(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    return policy_mgr_get_dfs_master_dynamic_enabled(psoc, vdev_id);
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_sta_sap_scc_lte_coex_chnl(mut psoc: *mut wlan_objmgr_psoc, mut sta_sap_scc_lte_coex: *mut u8) -> u32 {
    return policy_mgr_get_sta_sap_scc_lte_coex_chnl(psoc, sta_sap_scc_lte_coex);
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_init_chan_avoidance(mut psoc: *mut wlan_objmgr_psoc, mut chan_freq_list: *mut u32, mut chan_cnt: u16) -> u32 {
    return policy_mgr_init_chan_avoidance(psoc, chan_freq_list, chan_cnt);
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_sap_mandt_chnl(mut psoc: *mut wlan_objmgr_psoc, mut sap_mandt_chnl: *mut u8) -> u32 {
    return policy_mgr_get_sap_mandt_chnl(psoc, sap_mandt_chnl);
}

// source line 343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_sap_force_20mhz_for_country_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) -> bool {
    return policy_mgr_get_sap_force_20mhz_for_country_id(psoc, vdev, freq);
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_indoor_chnl_marking(mut psoc: *mut wlan_objmgr_psoc, mut indoor_chnl_marking: *mut u8) -> u32 {
    return policy_mgr_get_indoor_chnl_marking(psoc, indoor_chnl_marking);
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_sta_sap_scc_on_indoor_chnl(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ((if (((policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc)) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_is_fw_supports_dbs(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return policy_mgr_find_if_fw_supports_dbs(psoc);
}

// source line 370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_connection_count(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return policy_mgr_get_connection_count(psoc);
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_is_hw_sbs_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return policy_mgr_is_hw_dbs_capable(psoc);
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_vdev_same_freq_new_conn(mut psoc: *mut wlan_objmgr_psoc, mut self_vdev_id: u8, mut new_freq: u32, mut vdev_id: *mut u8) -> bool {
    return policy_mgr_get_vdev_same_freq_new_conn(psoc, self_vdev_id, new_freq, vdev_id);
}

// source line 389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_vdev_diff_freq_new_conn(mut psoc: *mut wlan_objmgr_psoc, mut new_freq: u32, mut vdev_id: *mut u8) -> bool {
    return policy_mgr_get_vdev_diff_freq_new_conn(psoc, new_freq, vdev_id);
}

// source line 396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_get_dbs_hw_modes(mut psoc: *mut wlan_objmgr_psoc, mut one_by_one_dbs: *mut bool, mut two_by_two_dbs: *mut bool) -> u32 {
    return policy_mgr_get_dbs_hw_modes(psoc, one_by_one_dbs, two_by_two_dbs);
}

// source line 405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_wait_chan_switch_complete_evt(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return policy_mgr_wait_chan_switch_complete_evt(psoc);
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_pre_ap_start(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    if wlan_mlme_is_aux_emlsr_support(psoc) {
        return ml_nlink_conn_change_notify(psoc, vdev_id, (((10 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    return (0 as u32);
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_post_ap_start_failed(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    if wlan_mlme_is_aux_emlsr_support(psoc) {
        return ml_nlink_conn_change_notify(psoc, vdev_id, (((11 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    return (0 as u32);
}

// source line 437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_acs_start(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    if wlan_mlme_is_aux_emlsr_support(psoc) {
        return ml_nlink_conn_change_notify(psoc, vdev_id, (((24 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    return (0 as u32);
}

// source line 448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_acs_completed(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    if wlan_mlme_is_aux_emlsr_support(psoc) {
        return ml_nlink_conn_change_notify(psoc, vdev_id, (((25 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    return (0 as u32);
}

// source line 459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_pre_sta_p2p_start(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    if wlan_mlme_is_aux_emlsr_support(psoc) {
        return ml_nlink_conn_change_notify(psoc, vdev_id, (((4 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    return (0 as u32);
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_post_sta_p2p_start_failed(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    if wlan_mlme_is_aux_emlsr_support(psoc) {
        return ml_nlink_conn_change_notify(psoc, vdev_id, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    return (0 as u32);
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_clear_ml_links_settings_in_fw(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    if ml_is_nlink_service_supported(psoc) {
        status = policy_mgr_clear_ml_links_settings_in_fw_nlink(psoc, vdev_id);
    } else {
        status = policy_mgr_clear_ml_links_settings_in_fw(psoc, vdev_id);
    }
    return status;
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_update_active_mlo_num_links(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut force_active_cnt: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    if ml_is_nlink_service_supported(psoc) {
        status = policy_mgr_update_active_mlo_num_nlink(psoc, vdev_id, force_active_cnt);
    } else {
        status = policy_mgr_update_active_mlo_num_links(psoc, vdev_id, force_active_cnt);
    }
    return status;
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_update_mlo_links_based_on_linkid(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut num_links: u8, mut link_id_list: *mut u8, mut config_state_list: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    if ml_is_nlink_service_supported(psoc) {
        status = policy_mgr_update_mlo_links_based_on_linkid_nlink(psoc, vdev_id, num_links, link_id_list, config_state_list);
    } else {
        status = policy_mgr_update_mlo_links_based_on_linkid(psoc, vdev_id, num_links, link_id_list, config_state_list);
    }
    return status;
}

// source line 549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_policy_mgr_find_current_hw_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return policy_mgr_find_current_hw_mode(psoc);
}

