// ===========================================================================
// LAYER 1: Module Core Logic — wma_main
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut g_fw_wlan_feat_caps: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut g_wmi_version_info: wma_version_info = unsafe { core::mem::zeroed() };
}
use __globals::g_fw_wlan_feat_caps;
pub use __globals::g_wmi_version_info;

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_fw_wlan_feat_caps(mut feature: u32) -> bool {
    return ((if (((g_fw_wlan_feat_caps) & ((((((1 as i32)) << ((feature) as u32))) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_fw_wlan_feat_caps(mut feature: u32) {
    { let __old = g_fw_wlan_feat_caps; let __nv = (__old | ((((((1 as i32)) << ((feature) as u32))) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
}

// source line 166
unsafe extern "C" fn wma_service_ready_ext_evt_timeout(mut data: *mut core::ffi::c_void) {
    qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Timeout waiting for WMI_SERVICE_READY_EXT_EVENT\0".as_ptr()) as *const u8), ((b"wma_service_ready_ext_evt_timeout\0".as_ptr()) as *const u8));
    {
        {
        }
    }
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_ini_handle(mut wma: *mut t_wma_handle) -> *mut wma_ini_config {
    if (__wma_validate_handle(wma, ((b"wma_get_ini_handle\0".as_ptr()) as *const u8))) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_ini_config);
    }
    return (((&raw mut (*(wma)).ini_config)) as *mut wma_ini_config);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wma_validate_handle(mut wma_handle: *mut t_wma_handle, mut func: *const u8) -> i32 {
    if (!(!(wma_handle).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMA handle (via %s)\0".as_ptr()) as *const u8), ((b"__wma_validate_handle\0".as_ptr()) as *const u8), func);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 215
unsafe extern "C" fn wma_get_number_of_peers_supported(mut wma: *mut t_wma_handle) -> u8 {
    let mut cfg: *mut wma_ini_config = wma_get_ini_handle(wma);
    let mut max_no_of_peers: u8 = (((if !(cfg).is_null() { (((*(cfg)).max_no_of_peers) as i32) } else { (1 as i32) })) as u8);
    return max_no_of_peers;
}

// source line 237
unsafe extern "C" fn wma_get_number_of_tids_supported(mut no_of_peers_supported: u8, mut num_vdevs: u8) -> u32 {
    return (((((2 as i32)).wrapping_mul(((((((no_of_peers_supported) as i32)).wrapping_add(((num_vdevs) as i32)))).wrapping_add((2 as i32)))))) as u32);
}

// source line 251
unsafe extern "C" fn wma_set_ipa_disable_config(mut tgt_cfg: *mut target_resource_config) {
    (*(tgt_cfg)).ipa_disable = ((if (((ucfg_ipa_is_enabled()) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 271
unsafe extern "C" fn wma_update_num_peers_tids(mut wma_handle: *mut t_wma_handle, mut tgt_cfg: *mut target_resource_config) {
    let mut no_of_peers_supported: u8 = wma_get_number_of_peers_supported(wma_handle);
    (*(tgt_cfg)).num_peers = ((((((no_of_peers_supported) as u32)).wrapping_add((*(tgt_cfg)).num_vdevs))).wrapping_add((((2 as i32)) as u32)));
    (*(tgt_cfg)).num_tids = wma_get_number_of_tids_supported(no_of_peers_supported, (((*(tgt_cfg)).num_vdevs) as u8));
}

// source line 306
unsafe extern "C" fn wma_set_peer_map_unmap_v2_config(mut psoc: *mut wlan_objmgr_psoc, mut tgt_cfg: *mut target_resource_config) {
    (*(tgt_cfg)).peer_map_unmap_v2 = ((0 as i32)) != 0;
}

// source line 321
unsafe extern "C" fn wma_get_concurrency_support(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut is_sbs_enabled: bool = ((0 as i32)) != 0;
    if policy_mgr_is_dual_mac_disabled_in_ini(psoc) {
        return (0 as u32);
    }
    policy_mgr_get_sbs_cfg(psoc, (((&raw mut (is_sbs_enabled))) as *mut bool));
    if is_sbs_enabled {
        return (((2 as i32)) as u32);
    } else {
        return (((1 as i32)) as u32);
    }
    0 as u32
}

// source line 353
unsafe extern "C" fn wma_update_set_feature_version(mut fs: *mut target_feature_set) {
    (*(fs)).feature_set_version = (((9 as i32)) as u16);
}

// source line 365
unsafe extern "C" fn wma_set_feature_set_info(mut wma_handle: *mut t_wma_handle, mut feature_set: *mut target_feature_set) {
    let mut cds_ctx: *mut cds_context = (((*(wma_handle)).cds_context) as *mut cds_context);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_feature_set: wlan_scan_features = { let mut __init: wlan_scan_features = core::mem::zeroed();
__init.pno_in_unassoc_state = ((0 as i32)) != 0;
__init };
    let mut twt_feature_set: wlan_twt_features = { let mut __init: wlan_twt_features = core::mem::zeroed();
__init.enable_twt = ((0 as i32)) != 0;
__init };
    let mut mlme_feature_set: wlan_mlme_features = { let mut __init: wlan_mlme_features = core::mem::zeroed();
__init.enable_wifi_optimizer = ((0 as i32)) != 0;
__init };
    let mut tdls_feature_set: wlan_tdls_features = { let mut __init: wlan_tdls_features = core::mem::zeroed();
__init.enable_tdls = ((0 as i32)) != 0;
__init };
    psoc = (*(wma_handle)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"wma_set_feature_set_info\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(cds_ctx).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cds context\0".as_ptr()) as *const u8), ((b"wma_set_feature_set_info\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!((*(cds_ctx)).cds_cfg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cds config\0".as_ptr()) as *const u8), ((b"wma_set_feature_set_info\0".as_ptr()) as *const u8));
        return;
    }
    (*(feature_set)).wifi_standard = ((*((*(cds_ctx)).cds_cfg)).cds_feature_set).wifi_standard;
    (*(feature_set)).sap_5g_supported = ((*((*(cds_ctx)).cds_cfg)).cds_feature_set).sap_5g_supported;
    (*(feature_set)).sap_6g_supported = ((*((*(cds_ctx)).cds_cfg)).cds_feature_set).sap_6g_supported;
    (*(feature_set)).band_capability = ((*((*(cds_ctx)).cds_cfg)).cds_feature_set).band_capability;
    (*(feature_set)).concurrency_support = wma_get_concurrency_support(psoc);
    wlan_scan_get_feature_info(psoc, (((&raw mut (scan_feature_set))) as *mut wlan_scan_features));
    (*(feature_set)).pno_in_unassoc_state = (scan_feature_set).pno_in_unassoc_state;
    if (*(feature_set)).pno_in_unassoc_state {
        (*(feature_set)).pno_in_assoc_state = (scan_feature_set).pno_in_assoc_state;
    }
    wlan_twt_get_feature_info(psoc, (((&raw mut (twt_feature_set))) as *mut wlan_twt_features));
    (*(feature_set)).enable_twt = (twt_feature_set).enable_twt;
    if (*(feature_set)).enable_twt {
        (*(feature_set)).enable_twt_requester = (twt_feature_set).enable_twt_requester;
        (*(feature_set)).enable_twt_broadcast = (twt_feature_set).enable_twt_broadcast;
        (*(feature_set)).enable_twt_flexible = (twt_feature_set).enable_twt_flexible;
    }
    (*(feature_set)).enable_rfc835 = ((1 as i32)) != 0;
    wlan_mlme_get_feature_info(psoc, (((&raw mut (mlme_feature_set))) as *mut wlan_mlme_features));
    (*(feature_set)).enable_wifi_optimizer = (mlme_feature_set).enable_wifi_optimizer;
    (*(feature_set)).sap_max_num_clients = (mlme_feature_set).sap_max_num_clients;
    (*(feature_set)).vendor_req_1_version = (mlme_feature_set).vendor_req_1_version;
    (*(feature_set)).roaming_high_cu_roam_trigger = (mlme_feature_set).roaming_high_cu_roam_trigger;
    (*(feature_set)).roaming_emergency_trigger = (mlme_feature_set).roaming_emergency_trigger;
    (*(feature_set)).roaming_btm_trihgger = (mlme_feature_set).roaming_btm_trihgger;
    (*(feature_set)).roaming_idle_trigger = (mlme_feature_set).roaming_idle_trigger;
    (*(feature_set)).roaming_wtc_trigger = (mlme_feature_set).roaming_wtc_trigger;
    (*(feature_set)).roaming_btcoex_trigger = (mlme_feature_set).roaming_btcoex_trigger;
    (*(feature_set)).roaming_btw_wpa_wpa2 = (mlme_feature_set).roaming_btw_wpa_wpa2;
    (*(feature_set)).roaming_manage_chan_list_api = (mlme_feature_set).roaming_manage_chan_list_api;
    (*(feature_set)).roaming_adaptive_11r = (mlme_feature_set).roaming_adaptive_11r;
    (*(feature_set)).roaming_ctrl_api_get_set = (mlme_feature_set).roaming_ctrl_api_get_set;
    (*(feature_set)).roaming_ctrl_api_reassoc = (mlme_feature_set).roaming_ctrl_api_reassoc;
    (*(feature_set)).roaming_ctrl_get_cu = (mlme_feature_set).roaming_ctrl_get_cu;
    (*(feature_set)).vendor_req_2_version = (mlme_feature_set).vendor_req_2_version;
    (*(feature_set)).iface_combinations = (mlme_feature_set).iface_combinations;
    if (mlme_feature_set).enable2x2 {
        (*(feature_set)).num_antennas = (((2 as i32)) as u32);
    } else {
        (*(feature_set)).num_antennas = (((1 as i32)) as u32);
    }
    (*(feature_set)).set_country_code_hal_supported = ((1 as i32)) != 0;
    (*(feature_set)).get_valid_channel_supported = ((1 as i32)) != 0;
    (*(feature_set)).supported_dot11mode = (((*(feature_set)).wifi_standard) as u8);
    (*(feature_set)).sap_wpa3_support = ((1 as i32)) != 0;
    (*(feature_set)).assurance_disconnect_reason_api = ((1 as i32)) != 0;
    (*(feature_set)).frame_pcap_log_mgmt = ucfg_dp_is_local_pkt_capture_enabled(psoc);
    (*(feature_set)).frame_pcap_log_ctrl = (*(feature_set)).frame_pcap_log_mgmt;
    (*(feature_set)).frame_pcap_log_data = (*(feature_set)).frame_pcap_log_mgmt;
    (*(feature_set)).security_wpa3_sae_h2e = ((1 as i32)) != 0;
    (*(feature_set)).security_wpa3_sae_ft = ((1 as i32)) != 0;
    (*(feature_set)).security_wpa3_enterp_suitb = ((1 as i32)) != 0;
    (*(feature_set)).security_wpa3_enterp_suitb_192bit = ((1 as i32)) != 0;
    (*(feature_set)).security_fills_sha_256 = ((1 as i32)) != 0;
    (*(feature_set)).security_fills_sha_384 = ((1 as i32)) != 0;
    (*(feature_set)).security_fills_sha_256_FT = ((1 as i32)) != 0;
    (*(feature_set)).security_fills_sha_384_FT = ((1 as i32)) != 0;
    (*(feature_set)).security_enhanced_open = ((1 as i32)) != 0;
    (*(feature_set)).enable_nan = cfg_nan_get_enable(psoc);
    wlan_tdls_get_features_info(psoc, (((&raw mut (tdls_feature_set))) as *mut wlan_tdls_features));
    (*(feature_set)).enable_tdls = (tdls_feature_set).enable_tdls;
    if (*(feature_set)).enable_tdls {
        (*(feature_set)).enable_tdls_offchannel = (tdls_feature_set).enable_tdls_offchannel;
        (*(feature_set)).max_tdls_peers = (tdls_feature_set).max_tdls_peers;
        (*(feature_set)).enable_tdls_capability_enhance = (tdls_feature_set).enable_tdls_capability_enhance;
    }
    if (*(feature_set)).sap_6g_supported {
        (*(feature_set)).enable_p2p_6e = policy_mgr_is_6ghz_conc_mode_supported(psoc, (((2 as i32)) as u32));
    }
    (*(feature_set)).peer_bigdata_getbssinfo_support = ((1 as i32)) != 0;
    (*(feature_set)).peer_bigdata_assocreject_info_support = ((1 as i32)) != 0;
    (*(feature_set)).peer_getstainfo_support = ((1 as i32)) != 0;
    (*(feature_set)).sta_dump_support = ((1 as i32)) != 0;
    (*(feature_set)).is_nan_eht_cap_enable = cfg_nan_is_eht_cap_enable(psoc);
    wma_update_set_feature_version(feature_set);
}

// source line 525
unsafe extern "C" fn wma_send_feature_set_cmd(mut wma_handle: *mut t_wma_handle) {
    let mut feature_set: target_feature_set = core::mem::zeroed::<target_feature_set>();
    if (!(!(wma_handle).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wma_handle\0".as_ptr()) as *const u8), ((b"wma_send_feature_set_cmd\0".as_ptr()) as *const u8));
        return;
    }
    wma_set_feature_set_info(wma_handle, (((&raw mut (feature_set))) as *mut target_feature_set));
    wmi_feature_set_cmd_send((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((&raw mut (feature_set))) as *mut target_feature_set));
}

// source line 546
unsafe extern "C" fn wma_is_feature_set_supported(mut wma_handle: *mut t_wma_handle) -> bool {
    let mut cds_ctx: *mut cds_context = (((*(wma_handle)).cds_context) as *mut cds_context);
    let mut is_feature_enabled_from_fw: bool = false;
    if (!(!(cds_ctx).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cds context\0".as_ptr()) as *const u8), ((b"wma_is_feature_set_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(!((*(cds_ctx)).cds_cfg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cds config\0".as_ptr()) as *const u8), ((b"wma_is_feature_set_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    is_feature_enabled_from_fw = wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((284 as i32)) as u32));
    if (!(is_feature_enabled_from_fw)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Get wifi feature is disabled from fw\0".as_ptr()) as *const u8));
    }
    return (((((is_feature_enabled_from_fw) as i32)) != 0) && (((((*((*(cds_ctx)).cds_cfg)).get_wifi_features) as i32)) != 0));
}

// source line 585
unsafe extern "C" fn wma_is_smem_mailbox_supported(mut wma_handle: *mut t_wma_handle) -> bool {
    let mut is_feature_enabled_from_cfg: bool = (*(cfg_psoc_get_values((*(wma_handle)).psoc))).__CFG_ENABLE_SMEM_MAILBOX_internal;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"SMEM mailbox feature cfg value: %d\0".as_ptr()) as *const u8), ((is_feature_enabled_from_cfg) as i32));
    return is_feature_enabled_from_cfg;
}

// source line 598
unsafe extern "C" fn wma_set_smem_mailbox_feature(mut wma_handle: *mut t_wma_handle, mut tgt_cfg: *mut target_resource_config) {
    if (*(cfg_psoc_get_values((*(wma_handle)).psoc))).__CFG_ENABLE_SMEM_MAILBOX_internal {
        (*(tgt_cfg)).is_smem_mailbox_supported = ((1 as i32)) != 0;
    }
}

// source line 653
unsafe extern "C" fn wma_set_epm_feature(mut wma_handle: *mut t_wma_handle, mut tgt_cfg: *mut target_resource_config) {
}

// source line 667
unsafe extern "C" fn wma_set_default_tgt_config(mut wma_handle: *mut t_wma_handle, mut tgt_cfg: *mut target_resource_config, mut cds_cfg: *mut cds_config_info) {
    let mut con_mode: u32 = 0 as u32;
    qdf_mem_zero(((tgt_cfg) as *mut core::ffi::c_void), (((384u64)) as u32));
    (*(tgt_cfg)).num_vdevs = (*(cds_cfg)).num_vdevs;
    wma_update_num_peers_tids(wma_handle, tgt_cfg);
    (*(tgt_cfg)).num_offload_peers = (((((((*(cds_cfg)).ap_maxoffload_peers) as i32)).wrapping_add((1 as i32)))) as u32);
    (*(tgt_cfg)).num_offload_reorder_buffs = (((((((*(cds_cfg)).ap_maxoffload_reorderbuffs) as i32)).wrapping_add((1 as i32)))) as u32);
    (*(tgt_cfg)).num_peer_keys = (((2 as i32)) as u32);
    (*(tgt_cfg)).ast_skid_limit = (((16 as i32)) as u32);
    (*(tgt_cfg)).tx_chain_mask = (((7 as i32)) as u32);
    (*(tgt_cfg)).rx_chain_mask = (((7 as i32)) as u32);
    (*((((&raw mut (*(tgt_cfg)).rx_timeout_pri)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((100 as i32)) as u32);
    (*((((&raw mut (*(tgt_cfg)).rx_timeout_pri)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((100 as i32)) as u32);
    (*((((&raw mut (*(tgt_cfg)).rx_timeout_pri)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((100 as i32)) as u32);
    (*((((&raw mut (*(tgt_cfg)).rx_timeout_pri)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((40 as i32)) as u32);
    (*(tgt_cfg)).rx_decap_mode = (((2 as i32)) as u32);
    (*(tgt_cfg)).scan_max_pending_req = (((8 as i32)) as u32);
    (*(tgt_cfg)).bmiss_offload_max_vdev = (((4 as i32)) as u32);
    (*(tgt_cfg)).roam_offload_max_vdev = (((3 as i32)) as u32);
    (*(tgt_cfg)).roam_offload_max_ap_profiles = (((8 as i32)) as u32);
    (*(tgt_cfg)).num_mcast_groups = (0 as u32);
    (*(tgt_cfg)).num_mcast_table_elems = (0 as u32);
    (*(tgt_cfg)).mcast2ucast_mode = (0 as u32);
    (*(tgt_cfg)).tx_dbg_log_size = (((1024 as i32)) as u32);
    (*(tgt_cfg)).num_wds_entries = (0 as u32);
    (*(tgt_cfg)).dma_burst_size = (0 as u32);
    (*(tgt_cfg)).mac_aggr_delim = (0 as u32);
    { { let __lp = ((&raw mut (*(tgt_cfg)).rx_skip_defrag_timeout_dup_detection_check)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v }; { let __lp = ((&raw mut (*(tgt_cfg)).vow_config)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v } };
    (*(tgt_cfg)).gtk_offload_max_vdev = (((3 as i32)) as u32);
    (*(tgt_cfg)).num_msdu_desc = (((1056 as i32)) as u32);
    (*(tgt_cfg)).max_frag_entries = (((10 as i32)) as u32);
    (*(tgt_cfg)).num_tdls_vdevs = (((1 as i32)) as u32);
    (*(tgt_cfg)).num_tdls_conn_table_entries = (((if (((8 as i32)) < (((cfg_tdls_get_max_peer_count((*(wma_handle)).psoc)) as i32))) { (8 as i32) } else { ((cfg_tdls_get_max_peer_count((*(wma_handle)).psoc)) as i32) })) as u32);
    (*(tgt_cfg)).beacon_tx_offload_max_vdev = (((3 as i32)) as u32);
    (*(tgt_cfg)).num_multicast_filter_entries = (((32 as i32)) as u32);
    (*(tgt_cfg)).num_wow_filters = (0 as u32);
    (*(tgt_cfg)).num_keep_alive_pattern = (((6 as i32)) as u32);
    (*(tgt_cfg)).num_max_sta_vdevs = (((4 as i32)) as u32);
    (*(tgt_cfg)).keep_alive_pattern_size = (0 as u32);
    (*(tgt_cfg)).max_tdls_concurrent_sleep_sta = (((1 as i32)) as u32);
    (*(tgt_cfg)).max_tdls_concurrent_buffer_sta = (((1 as i32)) as u32);
    (*(tgt_cfg)).wmi_send_separate = (0 as u32);
    (*(tgt_cfg)).num_ocb_vdevs = (((1 as i32)) as u32);
    (*(tgt_cfg)).num_ocb_channels = (((2 as i32)) as u32);
    (*(tgt_cfg)).num_ocb_schedules = (((2 as i32)) as u32);
    (*(tgt_cfg)).twt_ap_sta_count = (((32 as i32)) as u32);
    (*(tgt_cfg)).enable_pci_gen = (((*(cfg_psoc_get_values((*(wma_handle)).psoc))).__CFG_ENABLE_PCI_GEN_internal) as u32);
    target_resource_config::__bf_set_mgmt_comp_evt_bundle_support(((tgt_cfg) as *mut target_resource_config), (((1 as i32)) as u32));
    target_resource_config::__bf_set_tx_msdu_new_partition_id_support(((tgt_cfg) as *mut target_resource_config), (((1 as i32)) as u32));
    (*(tgt_cfg)).is_sap_connected_d3wow_enabled = ((ucfg_pmo_get_sap_mode_bus_suspend((*(wma_handle)).psoc)) as u32);
    (*(tgt_cfg)).is_go_connected_d3wow_enabled = ((ucfg_pmo_get_go_mode_bus_suspend((*(wma_handle)).psoc)) as u32);
    (*(tgt_cfg)).num_max_active_vdevs = policy_mgr_get_max_conc_cxns((*(wma_handle)).psoc);
    (*(tgt_cfg)).num_max_mlo_link_per_ml_bss = ((wlan_mlme_get_sta_mlo_conn_max_num((*(wma_handle)).psoc)) as u32);
    (*(tgt_cfg)).haps_feature_flags = ucfg_dp_get_haps_config((*(wma_handle)).psoc);
    cfg_nan_get_max_ndi((*(wma_handle)).psoc, (((&raw mut (*(tgt_cfg)).max_ndi)) as *mut u32));
    con_mode = cds_get_conparam();
    if ((con_mode) == ((((4 as i32)) as u32))) {
        (*(tgt_cfg)).rx_decap_mode = (0 as u32);
    }
    if ((con_mode) == ((((5 as i32)) as u32))) {
        (*(tgt_cfg)).num_offload_peers = (0 as u32);
        (*(tgt_cfg)).num_offload_reorder_buffs = (0 as u32);
        (*(tgt_cfg)).bmiss_offload_max_vdev = (0 as u32);
        (*(tgt_cfg)).roam_offload_max_vdev = (0 as u32);
        (*(tgt_cfg)).roam_offload_max_ap_profiles = (0 as u32);
        (*(tgt_cfg)).beacon_tx_offload_max_vdev = (((1 as i32)) as u32);
        (*(tgt_cfg)).num_multicast_filter_entries = (0 as u32);
        (*(tgt_cfg)).gtk_offload_max_vdev = (0 as u32);
    }
    cfg_nan_get_ndp_max_sessions((*(wma_handle)).psoc, (((&raw mut (*(tgt_cfg)).max_ndp_sessions)) as *mut u32));
    wma_set_ipa_disable_config(tgt_cfg);
    wma_set_peer_map_unmap_v2_config((*(wma_handle)).psoc, tgt_cfg);
    (*(tgt_cfg)).notify_frame_support = (((1 as i32)) as u8);
    (*(tgt_cfg)).enable_optimize_power = (*(cfg_psoc_get_values((*(wma_handle)).psoc))).__CFG_ENABLE_OPTIMIZE_POWER_internal;
    if wma_is_smem_mailbox_supported(wma_handle) {
        wma_set_smem_mailbox_feature(wma_handle, tgt_cfg);
    }
    if wma_is_epm_supported_cfg(((wma_handle) as *mut core::ffi::c_void)) {
        wma_set_epm_feature(wma_handle, tgt_cfg);
    }
    (*(tgt_cfg)).enable_bcn_rssi_history_report = (*(cds_cfg)).enable_bcn_rssi_history_report;
}

// source line 790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_cli_get_command(mut vdev_id: i32, mut param_id: i32, mut vpdev: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_cli_get_command\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    intr = (*(wma)).interfaces;
    if (((1 as i32)) == (vpdev)) {
        match ((param_id) as i128) {
            34 => '__kf_sw_1: {
                ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).nss) as i32);
                break '__kf_sw_1;
            },
            29 => '__kf_sw_1: {
                ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).ldpc) as i32);
                break '__kf_sw_1;
            },
            30 => '__kf_sw_1: {
                ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).tx_stbc) as i32);
                break '__kf_sw_1;
            },
            31 => '__kf_sw_1: {
                ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).rx_stbc) as i32);
                break '__kf_sw_1;
            },
            28 => '__kf_sw_1: {
                ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).shortgi) as i32);
                break '__kf_sw_1;
            },
            44 => '__kf_sw_1: {
                ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).rtscts_en) as i32);
                break '__kf_sw_1;
            },
            21 => '__kf_sw_1: {
                ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).chwidth) as i32);
                break '__kf_sw_1;
            },
            27 => '__kf_sw_1: {
                ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).tx_rate) as i32);
                break '__kf_sw_1;
            },
            106 | 107 => '__kf_sw_1: {
                ret = ((wma_get_he_vdev_param(((((intr).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node), ((param_id) as u32))) as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cli_get vdev command/Not yet implemented 0x%x\0".as_ptr()) as *const u8), ((b"wma_cli_get_command\0".as_ptr()) as *const u8), param_id);
                return ((22 as i32)).wrapping_neg();
            },
        }
    } else {
        if (((2 as i32)) == (vpdev)) {
            match ((param_id) as i128) {
                37 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).ani_enable) as i32);
                    break '__kf_sw_2;
                },
                38 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).ani_poll_len) as i32);
                    break '__kf_sw_2;
                },
                39 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).ani_listen_len) as i32);
                    break '__kf_sw_2;
                },
                40 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).ani_ofdm_level) as i32);
                    break '__kf_sw_2;
                },
                41 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).ani_cck_level) as i32);
                    break '__kf_sw_2;
                },
                10 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).cwmenable) as i32);
                    break '__kf_sw_2;
                },
                60 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).cts_cbw) as i32);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).txchainmask) as i32);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).rxchainmask) as i32);
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).txpow2g) as i32);
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    ret = ((((*(wma)).pdevconfig).txpow5g) as i32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cli_get pdev command/Not yet implemented 0x%x\0".as_ptr()) as *const u8), ((b"wma_cli_get_command\0".as_ptr()) as *const u8), param_id);
                    return ((22 as i32)).wrapping_neg();
                },
            }
        } else {
            if (((3 as i32)) == (vpdev)) {
                match ((param_id) as i128) {
                    1 => '__kf_sw_3: {
                        ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).ampdu) as i32);
                        break '__kf_sw_3;
                    },
                    2 => '__kf_sw_3: {
                        ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).amsdu) as i32);
                        break '__kf_sw_3;
                    },
                    6 => '__kf_sw_3: {
                        ret = ((*(intr).wrapping_offset((vdev_id) as isize))).roam_synch_delay;
                        break '__kf_sw_3;
                    },
                    7 => '__kf_sw_3: {
                        ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).tx_ampdu) as i32);
                        break '__kf_sw_3;
                    },
                    8 => '__kf_sw_3: {
                        ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).rx_ampdu) as i32);
                        break '__kf_sw_3;
                    },
                    9 => '__kf_sw_3: {
                        ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).tx_amsdu) as i32);
                        break '__kf_sw_3;
                    },
                    10 => '__kf_sw_3: {
                        ret = (((((*(intr).wrapping_offset((vdev_id) as isize))).config).rx_amsdu) as i32);
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid generic vdev command/Not yet implemented 0x%x\0".as_ptr()) as *const u8), ((b"wma_cli_get_command\0".as_ptr()) as *const u8), param_id);
                        return ((22 as i32)).wrapping_neg();
                    },
                }
            } else {
                if (((5 as i32)) == (vpdev)) {
                    match ((param_id) as i128) {
                        0 => '__kf_sw_4: {
                            ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).pps_params).paid_match_enable) as i32);
                            break '__kf_sw_4;
                        },
                        1 => '__kf_sw_4: {
                            ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).pps_params).gid_match_enable) as i32);
                            break '__kf_sw_4;
                        },
                        2 => '__kf_sw_4: {
                            ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).pps_params).tim_clear) as i32);
                            break '__kf_sw_4;
                        },
                        3 => '__kf_sw_4: {
                            ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).pps_params).dtim_clear) as i32);
                            break '__kf_sw_4;
                        },
                        4 => '__kf_sw_4: {
                            ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).pps_params).eof_delim) as i32);
                            break '__kf_sw_4;
                        },
                        5 => '__kf_sw_4: {
                            ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).pps_params).mac_match) as i32);
                            break '__kf_sw_4;
                        },
                        6 => '__kf_sw_4: {
                            ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).pps_params).delim_fail) as i32);
                            break '__kf_sw_4;
                        },
                        7 => '__kf_sw_4: {
                            ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).pps_params).nsts_zero) as i32);
                            break '__kf_sw_4;
                        },
                        8 => '__kf_sw_4: {
                            ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).pps_params).rssi_chk) as i32);
                            break '__kf_sw_4;
                        },
                        _ => '__kf_sw_4: {
                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pps vdev command/Not yet implemented 0x%x\0".as_ptr()) as *const u8), ((b"wma_cli_get_command\0".as_ptr()) as *const u8), param_id);
                            return ((22 as i32)).wrapping_neg();
                        },
                    }
                } else {
                    if (((6 as i32)) == (vpdev)) {
                        match ((param_id) as i128) {
                            5 => '__kf_sw_5: {
                                ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).qpower_params).max_ps_poll_cnt) as i32);
                                break '__kf_sw_5;
                            },
                            7 => '__kf_sw_5: {
                                ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).qpower_params).max_tx_before_wake) as i32);
                                break '__kf_sw_5;
                            },
                            8 => '__kf_sw_5: {
                                ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).qpower_params).spec_ps_poll_wake_interval) as i32);
                                break '__kf_sw_5;
                            },
                            9 => '__kf_sw_5: {
                                ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).qpower_params).max_spec_nodata_ps_poll) as i32);
                                break '__kf_sw_5;
                            },
                            _ => '__kf_sw_5: {
                                qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid generic vdev command/Not yet implemented 0x%x\0".as_ptr()) as *const u8), ((b"wma_cli_get_command\0".as_ptr()) as *const u8), param_id);
                                return ((22 as i32)).wrapping_neg();
                            },
                        }
                    } else {
                        if (((7 as i32)) == (vpdev)) {
                            match ((param_id) as i128) {
                                0 => '__kf_sw_6: {
                                    ret = (((*((((&raw mut ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxRTMask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
                                    break '__kf_sw_6;
                                },
                                1 => '__kf_sw_6: {
                                    ret = (((*((((&raw mut ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxRTMask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
                                    break '__kf_sw_6;
                                },
                                2 => '__kf_sw_6: {
                                    ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxUsrcfg) as i32);
                                    break '__kf_sw_6;
                                },
                                3 => '__kf_sw_6: {
                                    ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxPERThreshold) as i32);
                                    break '__kf_sw_6;
                                },
                                4 => '__kf_sw_6: {
                                    ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxPERMargin) as i32);
                                    break '__kf_sw_6;
                                },
                                5 => '__kf_sw_6: {
                                    ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxTPCstep) as i32);
                                    break '__kf_sw_6;
                                },
                                6 => '__kf_sw_6: {
                                    ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxTPCMin) as i32);
                                    break '__kf_sw_6;
                                },
                                7 => '__kf_sw_6: {
                                    ret = ((((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxBWMask) as i32);
                                    break '__kf_sw_6;
                                },
                                _ => '__kf_sw_6: {
                                    qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid generic vdev command/Not yet implemented 0x%x\0".as_ptr()) as *const u8), ((b"wma_cli_get_command\0".as_ptr()) as *const u8), param_id);
                                    return ((22 as i32)).wrapping_neg();
                                },
                            }
                        }
                    }
                }
            }
        }
    }
    return ret;
}

// source line 1035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_cli_set2_command(mut vdev_id: i32, mut param_id: i32, mut sval1: u32, mut sval2: u32, mut vpdev: i32) -> i32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut iwcmd: *mut wma_cli_set_cmd_t = ((__qdf_mem_malloc((20u64), ((b"wma_cli_set2_command\0".as_ptr()) as *const u8), (((1041 as i32)) as u32))) as *mut wma_cli_set_cmd_t);
    if (!(!(iwcmd).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    qdf_mem_zero(((iwcmd) as *mut core::ffi::c_void), (((20u64)) as u32));
    (*(iwcmd)).param_value = sval1;
    (*(iwcmd)).param_sec_value = sval2;
    (*(iwcmd)).param_vdev_id = ((vdev_id) as u32);
    (*(iwcmd)).param_id = ((param_id) as u32);
    (*(iwcmd)).param_vp_dev = ((vpdev) as u32);
    (msg).r#type = (((4291 as i32)) as u16);
    (msg).reserved = (0 as u16);
    (msg).bodyptr = ((iwcmd) as *mut core::ffi::c_void);
    if (((0 as u32)) != (scheduler_post_message_debug((((54 as i32)) as u32), (((54 as i32)) as u32), (((54 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1058 as i32), ((b"wma_cli_set2_command\0".as_ptr()) as *const u8)))) {
        __qdf_mem_free(((iwcmd) as *mut core::ffi::c_void));
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_cli_set_command(mut vdev_id: i32, mut param_id: i32, mut sval: u32, mut vpdev: i32) -> i32 {
    return wma_cli_set2_command(vdev_id, param_id, sval, (0 as u32), vpdev);
}

// source line 1082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_form_unit_test_cmd_and_send(mut vdev_id: u32, mut module_id: u32, mut arg_count: u32, mut arg: *mut u32) -> u32 {
    let mut unit_test_args: *mut wmi_unit_test_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unit_test_cmd);
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_form_unit_test_cmd_and_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((((5 as i32)) as u32)) != (cds_get_conparam())) {
        if (!(wma_is_vdev_valid(vdev_id))) {
            return (((16 as i32)) as u32);
        }
    }
    if ((arg_count) > ((((100 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: arg_count is crossed the boundary\0".as_ptr()) as *const u8), ((b"wma_form_unit_test_cmd_and_send\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (__wma_validate_handle(wma_handle, ((b"wma_form_unit_test_cmd_and_send\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_form_unit_test_cmd_and_send\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    unit_test_args = ((__qdf_mem_malloc((416u64), ((b"wma_form_unit_test_cmd_and_send\0".as_ptr()) as *const u8), (((1110 as i32)) as u32))) as *mut wmi_unit_test_cmd);
    if (!(!(unit_test_args).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(unit_test_args)).vdev_id = vdev_id;
    (*(unit_test_args)).module_id = module_id;
    (*(unit_test_args)).num_args = arg_count;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (arg_count))) { break '__kf_loop_1; }
            (*((((&raw mut (*(unit_test_args)).args)) as *mut u32)).wrapping_offset((i) as isize)) = (*(arg).wrapping_offset((i) as isize));
        }
    }
    status = wmi_unified_unit_test_cmd(wmi_handle, unit_test_args);
    __qdf_mem_free(((unit_test_args) as *mut core::ffi::c_void));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
}

// source line 1128
unsafe extern "C" fn wma_process_send_addba_req(mut wma_handle: *mut t_wma_handle, mut send_addba: *mut send_add_ba_req) {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_process_send_addba_req\0".as_ptr()) as *const u8))) != 0 {
        __qdf_mem_free(((send_addba) as *mut core::ffi::c_void));
        return;
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_process_send_addba_req\0".as_ptr()) as *const u8))) != 0 {
        __qdf_mem_free(((send_addba) as *mut core::ffi::c_void));
        return;
    }
    status = wmi_unified_addba_send_cmd_send(wmi_handle, (((&raw mut (*(send_addba)).mac_addr)) as *mut u8), (((&raw mut (*(send_addba)).param)) as *mut addba_send_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to process WMA_SEND_ADDBA_REQ\0".as_ptr()) as *const u8), ((b"wma_process_send_addba_req\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"sent ADDBA req to%pMtid %d buff_size %d\0".as_ptr()) as *const u8), (((&raw mut (*(send_addba)).mac_addr)) as *mut u8), ((((*(send_addba)).param).tidno) as i32), ((((*(send_addba)).param).buffersize) as i32));
    __qdf_mem_free(((send_addba) as *mut core::ffi::c_void));
}

// source line 1166
unsafe extern "C" fn wma_set_priv_cfg(mut wma_handle: *mut t_wma_handle, mut privcmd: *mut wma_cli_set_cmd_t) -> i32 {
    let mut ret: i32 = (0 as i32);
    match (((*(privcmd)).param_id) as i128) {
        122884 => '__kf_sw_1: {
            ret = wma_set_txrx_fw_stats_level(wma_handle, (((*(privcmd)).param_vdev_id) as u8), (*(privcmd)).param_value);
            break '__kf_sw_1;
        },
        122885 => '__kf_sw_1: {
            ret = wma_txrx_fw_stats_reset(wma_handle, (((*(privcmd)).param_vdev_id) as u8), (*(privcmd)).param_value);
            break '__kf_sw_1;
        },
        139265 => '__kf_sw_1: {
            ret = ((wma_set_mimops(wma_handle, (((*(privcmd)).param_vdev_id) as u8), (((*(privcmd)).param_value) as i32))) as i32);
            break '__kf_sw_1;
        },
        139266 => '__kf_sw_1: {
            wma_set_smps_params(wma_handle, (((*(privcmd)).param_vdev_id) as u8), (((*(privcmd)).param_value) as i32));
            break '__kf_sw_1;
        },
        122886 => '__kf_sw_1: {
            {
                let mut mcc_channel: u8 = (((((*(privcmd)).param_value) & ((((255 as i32)) as u32)))) as u8);
                let mut mcc_channel_latency: u8 = (((((((*(privcmd)).param_value) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                let mut ret: i32 = ((1 as i32)).wrapping_neg();
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Parsed input: Channel #1:%d, latency:%dms\0".as_ptr()) as *const u8), ((mcc_channel) as i32), ((mcc_channel_latency) as i32));
                ret = ((wma_set_mcc_channel_time_latency(wma_handle, ((mcc_channel) as u32), ((mcc_channel_latency) as u32))) as i32);
            }
            break '__kf_sw_1;
        },
        122887 => '__kf_sw_1: {
            {
                let mut adapter_2_chan_number: u8 = (((((*(privcmd)).param_value) & ((((255 as i32)) as u32)))) as u8);
                let mut adapter_1_chan_number: u8 = (((((((*(privcmd)).param_value) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                let mut adapter_1_quota: u8 = (((((((*(privcmd)).param_value) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                let mut band_chan_1: u8 = (((((((*(privcmd)).param_value) & ((((50331648 as i32)) as u32)))) >> (((24 as i32)) as u32))) as u8);
                let mut band_chan_2: u8 = (((((((*(privcmd)).param_value) & ((((201326592 as i32)) as u32)))) >> (((26 as i32)) as u32))) as u8);
                let mut ret: i32 = ((1 as i32)).wrapping_neg();
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Parsed input: Channel #1:%d, Channel #2:%d, quota 1:%dms band_1 0x%x band_2 0x%x\0".as_ptr()) as *const u8), ((adapter_1_chan_number) as i32), ((adapter_2_chan_number) as i32), ((adapter_1_quota) as i32), ((band_chan_1) as i32), ((band_chan_2) as i32));
                ret = ((wma_set_mcc_channel_time_quota(wma_handle, ((adapter_1_chan_number) as u32), ((adapter_1_quota) as u32), ((adapter_2_chan_number) as u32), band_chan_1, band_chan_2)) as i32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wma config command id:%d\0".as_ptr()) as *const u8), ((b"wma_set_priv_cfg\0".as_ptr()) as *const u8), (*(privcmd)).param_id);
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 1250
unsafe extern "C" fn wma_set_dtim_period(mut wma: *mut t_wma_handle, mut dtim_params: *mut set_dtim_params) {
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset(((*(dtim_params)).session_id) as isize))) as *mut wma_txrx_node);
    if (!(wma_is_vdev_valid((((*(dtim_params)).session_id) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid VDEV\0".as_ptr()) as *const u8), ((b"wma_set_dtim_period\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"set dtim_period %d\0".as_ptr()) as *const u8), (((*(dtim_params)).dtim_period) as i32));
    (*(iface)).dtimPeriod = (*(dtim_params)).dtim_period;
}

// source line 1264
#[inline(always)]
unsafe extern "C" fn wma_is_tx_chainmask_valid(mut value: i32, mut tgt_hdl: *mut target_psoc_info) -> bool {
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut total_mac_phy_cnt: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_is_tx_chainmask_valid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    total_mac_phy_cnt = target_psoc_get_total_mac_phy_cnt(tgt_hdl);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((total_mac_phy_cnt) as i32)))) { break '__kf_loop_1; }
            if (((((*(mac_phy_cap).wrapping_offset((i) as isize))).tx_chain_mask_5G) & (((value) as u32)))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1292
#[inline(always)]
unsafe extern "C" fn wma_convert_ac_value(mut ac_value: u32) -> u32 {
    match ((ac_value) as i128) {
        0 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (0 as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => {}
    }
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid enum: %u\0".as_ptr()) as *const u8), ((b"wma_convert_ac_value\0".as_ptr()) as *const u8), ac_value);
    return (((4 as i32)) as u32);
}

// source line 1321
unsafe extern "C" fn wma_set_per_link_amsdu_cap(mut wma: *mut t_wma_handle, mut privcmd: *mut wma_cli_set_cmd_t, mut aggr_type: u32) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut op_mode: u8 = 0 as u8;
    let mut ret: u32 = (((16 as i32)) as u32);
    {
        vdev_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_id) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            op_mode = ((wlan_get_opmode_from_vdev_id((*(wma)).pdev, vdev_id)) as u8);
            if ((((op_mode) as i32)) == ((0 as i32))) {
                ret = wma_set_tx_rx_aggr_size(vdev_id, (*(privcmd)).param_value, (*(privcmd)).param_value, aggr_type);
                if (((0 as u32)) != (ret)) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set_aggr_size failed for vdev: %d, ret %d\0".as_ptr()) as *const u8), ((b"wma_set_per_link_amsdu_cap\0".as_ptr()) as *const u8), ((vdev_id) as i32), ret);
                    return ret;
                }
            }
        }
    }
    return ret;
}

// source line 1361
unsafe extern "C" fn wma_process_cli_set_cmd(mut wma: *mut t_wma_handle, mut privcmd: *mut wma_cli_set_cmd_t) {
    let mut vid: i32 = (((*(privcmd)).param_vdev_id) as i32);
    let mut pps_val: i32 = (0 as i32);
    let mut ret: u32 = 0 as u32;
    let mut intr: *mut wma_txrx_node = (*(wma)).interfaces;
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut qparams: *mut qpower_params = (((&raw mut (((*(intr).wrapping_offset((vid) as isize))).config).qpower_params)) as *mut qpower_params);
    let mut pdev_param: pdev_params = { let mut __init: pdev_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut eht_mode: u32 = 0 as u32;
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mac\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
        return;
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(privcmd)).param_id) >= ((((122884 as i32)) as u32))) {
        if (wma_set_priv_cfg(wma, privcmd)) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set wma priv configuration\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
        }
        return;
    }
    match (((*(privcmd)).param_vp_dev) as i128) {
        1 => '__kf_sw_1: {
            if (!(wma_is_vdev_valid((*(privcmd)).param_vdev_id))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev id is not valid\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
                return;
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev id %d pid %d pval %d\0".as_ptr()) as *const u8), (*(privcmd)).param_vdev_id, (*(privcmd)).param_id, (*(privcmd)).param_value);
            ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (*(privcmd)).param_id, (*(privcmd)).param_value);
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_vdev_set_param failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                return;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"pdev pid %d pval %d\0".as_ptr()) as *const u8), (*(privcmd)).param_id, (*(privcmd)).param_value);
            if (((((*(privcmd)).param_id) == ((((2 as i32)) as u32)))) || ((((*(privcmd)).param_id) == ((((1 as i32)) as u32))))) {
                if (((0 as u32)) != (wma_check_txrx_chainmask(target_if_get_num_rf_chains(tgt_hdl), (((*(privcmd)).param_value) as i32)))) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"Chainmask value is invalid\0".as_ptr()) as *const u8));
                    return;
                }
            }
            if (((*(privcmd)).param_id) == ((((1 as i32)) as u32))) {
                if (!(wma_is_tx_chainmask_valid((((*(privcmd)).param_value) as i32), tgt_hdl))) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"Chainmask value is invalid\0".as_ptr()) as *const u8));
                    return;
                }
            }
            (pdev_param).param_id = (*(privcmd)).param_id;
            (pdev_param).param_value = (*(privcmd)).param_value;
            if (((*(privcmd)).param_id) == ((((212 as i32)) as u32))) {
                (pdev_param).param_value = wma_convert_ac_value((pdev_param).param_value);
            }
            ret = wmi_unified_pdev_param_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (pdev_param))) as *mut pdev_params), (((*(privcmd)).param_sec_value) as u8));
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_vdev_set_param failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                return;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                let mut intr: *mut wma_txrx_node = (*(wma)).interfaces;
                let mut aggr_type: u32 = (((1 as i32)) as u32);
                __qdf_trace_noop((((54 as i32)) as u32), ((b"gen pid %d pval %d\0".as_ptr()) as *const u8), (*(privcmd)).param_id, (*(privcmd)).param_value);
                match (((*(privcmd)).param_id) as i128) {
                    2 | 1 => '__kf_sw_2: {
                        if (!(!(soc).is_null())) {
                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SOC context is NULL\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
                            return;
                        }
                        if (((*(privcmd)).param_id) == ((((1 as i32)) as u32))) {
                            ret = ((cdp_aggr_cfg(((soc) as *mut cdp_soc_t), (((*(privcmd)).param_vdev_id) as u8), (((*(privcmd)).param_value) as i32), (0 as i32))) as u32);
                            if (ret) != 0 {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cdp_aggr_cfg set ampdu failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                            } else {
                                (((*(intr).wrapping_offset(((*(privcmd)).param_vdev_id) as isize))).config).ampdu = (*(privcmd)).param_value;
                            }
                            aggr_type = (0 as u32);
                        }
                        wlan_mlme_get_eht_mode((*(wma)).psoc, (((&raw mut (eht_mode))) as *mut u32));
                        if ((((eht_mode) == ((((2 as i32)) as u32)))) || (((eht_mode) == ((((3 as i32)) as u32))))) {
                            ret = wma_set_per_link_amsdu_cap(wma, privcmd, aggr_type);
                            if (((0 as u32)) != (ret)) {
                                return;
                            }
                        } else {
                            ret = wma_set_tx_rx_aggr_size(((vid) as u8), (*(privcmd)).param_value, (*(privcmd)).param_value, aggr_type);
                            if (((0 as u32)) != (ret)) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set_aggr_size failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                                return;
                            }
                        }
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        if (((((5 as i32)) as u32)) == (cds_get_conparam())) {
                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Crash inject not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
                        } else {
                            ret = wma_crash_inject(((wma) as *mut core::ffi::c_void), (*(privcmd)).param_value, (*(privcmd)).param_sec_value);
                        }
                        break '__kf_sw_2;
                    },
                    4 => '__kf_sw_2: {
                        ret = wma_capture_tsf(wma, (*(privcmd)).param_value);
                        break '__kf_sw_2;
                    },
                    5 => '__kf_sw_2: {
                        ret = wma_reset_tsf_gpio(wma, (*(privcmd)).param_value);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        ret = wma_set_tsf_auto_report(((wma) as *mut core::ffi::c_void), (*(privcmd)).param_vdev_id, (*(privcmd)).param_id, ((*(privcmd)).param_value) != 0);
                        if ((ret) == ((((16 as i32)) as u32))) {
                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param id 0x%x\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (*(privcmd)).param_id);
                        }
                        break '__kf_sw_2;
                    },
                }
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"dbg pid %d pval %d\0".as_ptr()) as *const u8), (*(privcmd)).param_id, (*(privcmd)).param_value);
            match (((*(privcmd)).param_id) as i128) {
                1 => '__kf_sw_3: {
                    ret = ((dbglog_set_log_lvl((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_value)) as u32);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_set_log_lvl failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                    }
                    break '__kf_sw_3;
                },
                2 => '__kf_sw_3: {
                    ret = ((dbglog_vap_log_enable((((*(wma)).wmi_handle) as *mut wmi_unified), (((*(privcmd)).param_value) as u16), ((1 as i32)) != 0)) as u32);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_vap_log_enable failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                    }
                    break '__kf_sw_3;
                },
                3 => '__kf_sw_3: {
                    ret = ((dbglog_vap_log_enable((((*(wma)).wmi_handle) as *mut wmi_unified), (((*(privcmd)).param_value) as u16), ((0 as i32)) != 0)) as u32);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_vap_log_enable failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                    }
                    break '__kf_sw_3;
                },
                4 => '__kf_sw_3: {
                    ret = ((dbglog_module_log_enable((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_value, ((1 as i32)) != 0)) as u32);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_module_log_enable failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                    }
                    break '__kf_sw_3;
                },
                5 => '__kf_sw_3: {
                    ret = ((dbglog_module_log_enable((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_value, ((0 as i32)) != 0)) as u32);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_module_log_enable failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                    }
                    break '__kf_sw_3;
                },
                6 => '__kf_sw_3: {
                    ret = ((dbglog_set_mod_log_lvl((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_value)) as u32);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_module_log_enable failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                    }
                    break '__kf_sw_3;
                },
                9 => '__kf_sw_3: {
                    ret = ((dbglog_set_mod_wow_log_lvl((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_value)) as u32);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_DBGLOG_MOD_WOW_LOG_LEVEL failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                    }
                    break '__kf_sw_3;
                },
                7 => '__kf_sw_3: {
                    ret = ((dbglog_parser_type_init((((*(wma)).wmi_handle) as *mut wmi_unified), (((*(privcmd)).param_value) as i32))) as u32);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_parser_type_init failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                    }
                    break '__kf_sw_3;
                },
                8 => '__kf_sw_3: {
                    ret = ((dbglog_report_enable((((*(wma)).wmi_handle) as *mut wmi_unified), ((*(privcmd)).param_value) != 0)) as u32);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_report_enable failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                    }
                    break '__kf_sw_3;
                },
                65537 => '__kf_sw_3: {
                    ret = wma_unified_fw_profiling_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((65537 as i32)) as u32), (*(privcmd)).param_value, (0 as u32));
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Profile cmd failed for %d ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (65537 as i32), ret);
                    }
                    break '__kf_sw_3;
                },
                65540 => '__kf_sw_3: {
                    ret = wma_unified_fw_profiling_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((65540 as i32)) as u32), (*(privcmd)).param_value, (*(privcmd)).param_sec_value);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Profile cmd failed for %d ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (65540 as i32), ret);
                    }
                    break '__kf_sw_3;
                },
                65538 => '__kf_sw_3: {
                    ret = wma_unified_fw_profiling_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((65538 as i32)) as u32), (*(privcmd)).param_value, (*(privcmd)).param_sec_value);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Profile cmd failed for %d ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (65538 as i32), ret);
                    }
                    break '__kf_sw_3;
                },
                65541 => '__kf_sw_3: {
                    ret = wma_unified_fw_profiling_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((65541 as i32)) as u32), (0 as u32), (0 as u32));
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Profile cmd failed for %d ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (65541 as i32), ret);
                    }
                    break '__kf_sw_3;
                },
                65539 => '__kf_sw_3: {
                    ret = wma_unified_fw_profiling_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((65539 as i32)) as u32), (0 as u32), (0 as u32));
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Profile cmd failed for %d ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (65539 as i32), ret);
                    }
                    break '__kf_sw_3;
                },
                16395 => '__kf_sw_3: {
                    ret = wmi_unified_green_ap_ps_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_value, (0 as u8));
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set GreenAP Failed val %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (*(privcmd)).param_value);
                    }
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param id 0x%x\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (*(privcmd)).param_id);
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"dbg pid %d pval %d\0".as_ptr()) as *const u8), (*(privcmd)).param_id, (*(privcmd)).param_value);
            match (((*(privcmd)).param_id) as i128) {
                0 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((1 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).paid_match_enable = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                1 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((2 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).gid_match_enable = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                2 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((4 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).tim_clear = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                3 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((8 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).dtim_clear = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                4 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((16 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).eof_delim = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                5 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((32 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).mac_match = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                6 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((64 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).delim_fail = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                7 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((128 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).nsts_zero = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                8 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((256 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).rssi_chk = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                10 => '__kf_sw_4: {
                    pps_val = (((((((((*(privcmd)).param_value) << (((31 as i32)) as u32))) & ((4294901760 as u32)))) | ((512 as u32)))) as i32);
                    ((((*(intr).wrapping_offset((vid) as isize))).config).pps_params).ebt_5g = ((*(privcmd)).param_value) != 0;
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param id 0x%x\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (*(privcmd)).param_id);
                    break '__kf_sw_4;
                },
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"QPOWER CLI CMD pid %d pval %d\0".as_ptr()) as *const u8), (*(privcmd)).param_id, (*(privcmd)).param_value);
            match (((*(privcmd)).param_id) as i128) {
                5 => '__kf_sw_5: {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"QPOWER CLI CMD:Ps Poll Cnt val %d\0".as_ptr()) as *const u8), (*(privcmd)).param_value);
                    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vid) as u32), (((5 as i32)) as u32), (*(privcmd)).param_value);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set Q-PsPollCnt Failed vdevId %d val %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), vid, (*(privcmd)).param_value);
                    } else {
                        (*(qparams)).max_ps_poll_cnt = (*(privcmd)).param_value;
                    }
                    break '__kf_sw_5;
                },
                7 => '__kf_sw_5: {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"QPOWER CLI CMD:Max Tx Before wake val %d\0".as_ptr()) as *const u8), (*(privcmd)).param_value);
                    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vid) as u32), (((7 as i32)) as u32), (*(privcmd)).param_value);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set Q-MaxTxBefWake Failed vId %d val %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), vid, (*(privcmd)).param_value);
                    } else {
                        (*(qparams)).max_tx_before_wake = (*(privcmd)).param_value;
                    }
                    break '__kf_sw_5;
                },
                8 => '__kf_sw_5: {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"QPOWER CLI CMD:Ps Poll Wake Inv val %d\0".as_ptr()) as *const u8), (*(privcmd)).param_value);
                    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vid) as u32), (((8 as i32)) as u32), (*(privcmd)).param_value);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set Q-PsPoll WakeIntv Failed vId %d val %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), vid, (*(privcmd)).param_value);
                    } else {
                        (*(qparams)).spec_ps_poll_wake_interval = (*(privcmd)).param_value;
                    }
                    break '__kf_sw_5;
                },
                9 => '__kf_sw_5: {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"QPOWER CLI CMD:Spec NoData Ps Poll val %d\0".as_ptr()) as *const u8), (*(privcmd)).param_value);
                    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vid) as u32), (((9 as i32)) as u32), (*(privcmd)).param_value);
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set Q-SpecNoDataPsPoll Failed vId %d val %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), vid, (*(privcmd)).param_value);
                    } else {
                        (*(qparams)).max_spec_nodata_ps_poll = (*(privcmd)).param_value;
                    }
                    break '__kf_sw_5;
                },
                _ => '__kf_sw_5: {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param id 0x%x\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), (*(privcmd)).param_id);
                    break '__kf_sw_5;
                },
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev id %d pid %d pval %d\0".as_ptr()) as *const u8), (*(privcmd)).param_vdev_id, (*(privcmd)).param_id, (*(privcmd)).param_value);
            match (((*(privcmd)).param_id) as i128) {
                0 => '__kf_sw_6: {
                    (*((((&raw mut ((((*(intr).wrapping_offset((vid) as isize))).config).gtx_info).gtxRTMask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(privcmd)).param_value;
                    ret = wmi_unified_vdev_set_gtx_cfg_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (((&raw mut (((*(intr).wrapping_offset((vid) as isize))).config).gtx_info)) as *mut gtx_config_t));
                    break '__kf_sw_6;
                },
                1 => '__kf_sw_6: {
                    (*((((&raw mut ((((*(intr).wrapping_offset((vid) as isize))).config).gtx_info).gtxRTMask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(privcmd)).param_value;
                    ret = wmi_unified_vdev_set_gtx_cfg_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (((&raw mut (((*(intr).wrapping_offset((vid) as isize))).config).gtx_info)) as *mut gtx_config_t));
                    break '__kf_sw_6;
                },
                2 => '__kf_sw_6: {
                    ((((*(intr).wrapping_offset((vid) as isize))).config).gtx_info).gtxUsrcfg = (*(privcmd)).param_value;
                    ret = wmi_unified_vdev_set_gtx_cfg_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (((&raw mut (((*(intr).wrapping_offset((vid) as isize))).config).gtx_info)) as *mut gtx_config_t));
                    break '__kf_sw_6;
                },
                3 => '__kf_sw_6: {
                    ((((*(intr).wrapping_offset((vid) as isize))).config).gtx_info).gtxPERThreshold = (*(privcmd)).param_value;
                    ret = wmi_unified_vdev_set_gtx_cfg_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (((&raw mut (((*(intr).wrapping_offset((vid) as isize))).config).gtx_info)) as *mut gtx_config_t));
                    break '__kf_sw_6;
                },
                4 => '__kf_sw_6: {
                    ((((*(intr).wrapping_offset((vid) as isize))).config).gtx_info).gtxPERMargin = (*(privcmd)).param_value;
                    ret = wmi_unified_vdev_set_gtx_cfg_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (((&raw mut (((*(intr).wrapping_offset((vid) as isize))).config).gtx_info)) as *mut gtx_config_t));
                    break '__kf_sw_6;
                },
                5 => '__kf_sw_6: {
                    ((((*(intr).wrapping_offset((vid) as isize))).config).gtx_info).gtxTPCstep = (*(privcmd)).param_value;
                    ret = wmi_unified_vdev_set_gtx_cfg_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (((&raw mut (((*(intr).wrapping_offset((vid) as isize))).config).gtx_info)) as *mut gtx_config_t));
                    break '__kf_sw_6;
                },
                6 => '__kf_sw_6: {
                    ((((*(intr).wrapping_offset((vid) as isize))).config).gtx_info).gtxTPCMin = (*(privcmd)).param_value;
                    ret = wmi_unified_vdev_set_gtx_cfg_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (((&raw mut (((*(intr).wrapping_offset((vid) as isize))).config).gtx_info)) as *mut gtx_config_t));
                    break '__kf_sw_6;
                },
                7 => '__kf_sw_6: {
                    ((((*(intr).wrapping_offset((vid) as isize))).config).gtx_info).gtxBWMask = (*(privcmd)).param_value;
                    ret = wmi_unified_vdev_set_gtx_cfg_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (((&raw mut (((*(intr).wrapping_offset((vid) as isize))).config).gtx_info)) as *mut gtx_config_t));
                    if (ret) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_vdev_set_param failed ret %d\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8), ret);
                        return;
                    }
                    break '__kf_sw_6;
                },
                _ => '__kf_sw_6: {
                    break '__kf_sw_6;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vpdev command id\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
        },
    }
    if (((((1 as i32)) as u32)) == ((*(privcmd)).param_vp_dev)) {
        match (((*(privcmd)).param_id) as i128) {
            34 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).nss = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            29 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).ldpc = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            30 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).tx_stbc = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            31 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).rx_stbc = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            28 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).shortgi = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            44 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).rtscts_en = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            21 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).chwidth = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            27 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).tx_rate = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            50 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).erx_adjust = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            51 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).erx_bmiss_num = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            52 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).erx_bmiss_cycle = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            53 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).erx_slop_step = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            54 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).erx_init_slop = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            55 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).erx_adj_pause = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            62 => '__kf_sw_7: {
                (((*(intr).wrapping_offset((vid) as isize))).config).erx_dri_sample = (*(privcmd)).param_value;
                break '__kf_sw_7;
            },
            106 | 107 => '__kf_sw_7: {
                wma_set_he_vdev_param(((((intr).wrapping_offset((vid) as isize))) as *mut wma_txrx_node), (*(privcmd)).param_id, (*(privcmd)).param_value);
                break '__kf_sw_7;
            },
            _ => '__kf_sw_7: {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev cmd is not part vdev_cli_config 0x%x\0".as_ptr()) as *const u8), (*(privcmd)).param_id);
                break '__kf_sw_7;
            },
        }
    } else {
        if (((((2 as i32)) as u32)) == ((*(privcmd)).param_vp_dev)) {
            match (((*(privcmd)).param_id) as i128) {
                37 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).ani_enable = (*(privcmd)).param_value;
                    break '__kf_sw_8;
                },
                38 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).ani_poll_len = (*(privcmd)).param_value;
                    break '__kf_sw_8;
                },
                39 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).ani_listen_len = (*(privcmd)).param_value;
                    break '__kf_sw_8;
                },
                40 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).ani_ofdm_level = (*(privcmd)).param_value;
                    break '__kf_sw_8;
                },
                41 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).ani_cck_level = (*(privcmd)).param_value;
                    break '__kf_sw_8;
                },
                10 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).cwmenable = (*(privcmd)).param_value;
                    break '__kf_sw_8;
                },
                60 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).cts_cbw = (*(privcmd)).param_value;
                    break '__kf_sw_8;
                },
                1 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).txchainmask = (*(privcmd)).param_value;
                    break '__kf_sw_8;
                },
                2 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).rxchainmask = (*(privcmd)).param_value;
                    break '__kf_sw_8;
                },
                3 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).txpow2g = (*(privcmd)).param_value;
                    if (((((((*((*(mac)).mlme_cfg)).gen).band_capability) as u64)) & ((1 as u64)))) != 0 {
                        ((*((*(mac)).mlme_cfg)).power).current_tx_power_level = (((*(privcmd)).param_value) as u8);
                    } else {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Current band is not 2G\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
                    }
                    break '__kf_sw_8;
                },
                4 => '__kf_sw_8: {
                    ((*(wma)).pdevconfig).txpow5g = (*(privcmd)).param_value;
                    if (((((((*((*(mac)).mlme_cfg)).gen).band_capability) as u64)) & ((2 as u64)))) != 0 {
                        ((*((*(mac)).mlme_cfg)).power).current_tx_power_level = (((*(privcmd)).param_value) as u8);
                    } else {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Current band is not 5G\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
                    }
                    break '__kf_sw_8;
                },
                _ => '__kf_sw_8: {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"Invalid wma_cli_set pdev command/Not yet implemented 0x%x\0".as_ptr()) as *const u8), (*(privcmd)).param_id);
                    break '__kf_sw_8;
                },
            }
        } else {
            if (((((5 as i32)) as u32)) == ((*(privcmd)).param_vp_dev)) {
                ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), (*(privcmd)).param_vdev_id, (((46 as i32)) as u32), ((pps_val) as u32));
                if (ret) != 0 {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wmi packet power save cmd\0".as_ptr()) as *const u8), ((b"wma_process_cli_set_cmd\0".as_ptr()) as *const u8));
                } else {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sent packet power save cmd %d value %x to target\0".as_ptr()) as *const u8), (*(privcmd)).param_id, pps_val);
                }
            }
        }
    }
}

// source line 1992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_critical_events_in_flight() -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_critical_events_in_flight\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (0 as u32);
    }
    if (__wmi_validate_handle((((*(wma)).wmi_handle) as *mut wmi_unified), ((b"wma_critical_events_in_flight\0".as_ptr()) as *const u8))) != 0 {
        return (0 as u32);
    }
    return wmi_critical_events_in_flight((((*(wma)).wmi_handle) as *mut wmi_unified));
}

// source line 2015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_hal_pwr_dbg_cmd(mut handle: *mut core::ffi::c_void, mut sir_pwr_dbg_params: *mut sir_mac_pwr_dbg_cmd) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut i: i32 = 0 as i32;
    let mut wmi_pwr_dbg_params: wmi_power_dbg_params = core::mem::zeroed::<wmi_power_dbg_params>();
    let mut status: u32 = 0 as u32;
    if (!(!(sir_pwr_dbg_params).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sir_pwr_dbg_params is null\0".as_ptr()) as *const u8), ((b"wma_process_hal_pwr_dbg_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (wmi_pwr_dbg_params).module_id = (*(sir_pwr_dbg_params)).module_id;
    (wmi_pwr_dbg_params).pdev_id = (*(sir_pwr_dbg_params)).pdev_id;
    (wmi_pwr_dbg_params).num_args = (*(sir_pwr_dbg_params)).num_args;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((wmi_pwr_dbg_params).num_args))) { break '__kf_loop_1; }
            (*((((&raw mut (wmi_pwr_dbg_params).args)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(sir_pwr_dbg_params)).args)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    status = wmi_unified_send_power_dbg_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((&raw mut (wmi_pwr_dbg_params))) as *mut wmi_power_dbg_params));
    return status;
}

// source line 2041
unsafe extern "C" fn wma_discard_fw_event(mut msg: *mut scheduler_msg) -> u32 {
    if (!(!((*(msg)).bodyptr).is_null())) {
        return (((4 as i32)) as u32);
    }
    __qdf_mem_free((*(msg)).bodyptr);
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(msg)).bodyval = (0 as u32);
    (*(msg)).r#type = (0 as u16);
    return (0 as u32);
}

// source line 2055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_nss_chain_params_send(mut vdev_id: u8, mut user_cfg: *mut wlan_mlme_nss_chains) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_nss_chain_params_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut vdev_user_cfg: vdev_nss_chains = core::mem::zeroed::<vdev_nss_chains>();
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (vdev_user_cfg).disable_rx_mrc)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).disable_rx_mrc)) as *mut bool)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).disable_tx_mrc)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).disable_tx_mrc)) as *mut bool)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).disable_rx_mrc)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).disable_rx_mrc)) as *mut bool)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).disable_tx_mrc)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).disable_tx_mrc)) as *mut bool)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).num_rx_chains)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).num_rx_chains)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).num_tx_chains)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).num_tx_chains)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).num_rx_chains)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).num_rx_chains)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).num_tx_chains)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).num_tx_chains)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).rx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).rx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).tx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).tx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).rx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).rx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (vdev_user_cfg).tx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(user_cfg)).tx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (vdev_user_cfg).num_tx_chains_11a = (*(user_cfg)).num_tx_chains_11a;
    (vdev_user_cfg).num_tx_chains_11b = (*(user_cfg)).num_tx_chains_11b;
    (vdev_user_cfg).num_tx_chains_11g = (*(user_cfg)).num_tx_chains_11g;
    (vdev_user_cfg).fast_chain_selection = (((*(user_cfg)).fast_chain_selection) as u32);
    (vdev_user_cfg).better_chain_rssi_threshold = (*(user_cfg)).better_chain_rssi_threshold;
    return wmi_unified_vdev_nss_chain_params_send((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, (((&raw mut (vdev_user_cfg))) as *mut vdev_nss_chains));
}

// source line 2110
unsafe extern "C" fn wma_antenna_isolation_event_handler(mut handle: *mut core::ffi::c_void, mut param: *mut u8, mut len: u32) -> i32 {
    let mut cds_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut event: *mut wmi_coex_report_isolation_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_coex_report_isolation_event_fixed_param);
    let mut param_buf: *mut WMI_COEX_REPORT_ANTENNA_ISOLATION_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_COEX_REPORT_ANTENNA_ISOLATION_EVENTID_param_tlvs);
    let mut pisolation: *mut sir_isolation_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_isolation_resp);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"handle %pK param %pK len %d\0".as_ptr()) as *const u8), handle, param, len);
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_antenna_isolation_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac context\0".as_ptr()) as *const u8), ((b"wma_antenna_isolation_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    pisolation = ((__qdf_mem_malloc((4u64), ((b"wma_antenna_isolation_event_handler\0".as_ptr()) as *const u8), (((2128 as i32)) as u32))) as *mut sir_isolation_resp);
    if (!(!(pisolation).is_null())) {
        return (0 as i32);
    }
    param_buf = ((param) as *mut WMI_COEX_REPORT_ANTENNA_ISOLATION_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid isolation event\0".as_ptr()) as *const u8), ((b"wma_antenna_isolation_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    sir_isolation_resp::__bf_set_isolation_chain0(((pisolation) as *mut sir_isolation_resp), wmi_coex_report_isolation_event_fixed_param::__bf_get_isolation_chain0(((event) as *const wmi_coex_report_isolation_event_fixed_param)));
    sir_isolation_resp::__bf_set_isolation_chain1(((pisolation) as *mut sir_isolation_resp), wmi_coex_report_isolation_event_fixed_param::__bf_get_isolation_chain1(((event) as *const wmi_coex_report_isolation_event_fixed_param)));
    sir_isolation_resp::__bf_set_isolation_chain2(((pisolation) as *mut sir_isolation_resp), wmi_coex_report_isolation_event_fixed_param::__bf_get_isolation_chain2(((event) as *const wmi_coex_report_isolation_event_fixed_param)));
    sir_isolation_resp::__bf_set_isolation_chain3(((pisolation) as *mut sir_isolation_resp), wmi_coex_report_isolation_event_fixed_param::__bf_get_isolation_chain3(((event) as *const wmi_coex_report_isolation_event_fixed_param)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"chain1 %d chain2 %d chain3 %d chain4 %d\0".as_ptr()) as *const u8), ((sir_isolation_resp::__bf_get_isolation_chain0(((pisolation) as *const sir_isolation_resp))) as i32), ((sir_isolation_resp::__bf_get_isolation_chain1(((pisolation) as *const sir_isolation_resp))) as i32), ((sir_isolation_resp::__bf_get_isolation_chain2(((pisolation) as *const sir_isolation_resp))) as i32), ((sir_isolation_resp::__bf_get_isolation_chain3(((pisolation) as *const sir_isolation_resp))) as i32));
    (cds_msg).r#type = (((5275 as i32)) as u16);
    (cds_msg).bodyptr = ((pisolation) as *mut core::ffi::c_void);
    (cds_msg).bodyval = (0 as u32);
    if (((0 as u32)) != (scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (cds_msg))) as *mut scheduler_msg), (2154 as i32), ((b"wma_antenna_isolation_event_handler\0".as_ptr()) as *const u8)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not post peer info rsp msg to SME\0".as_ptr()) as *const u8), ((b"wma_antenna_isolation_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pisolation) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 2170
unsafe extern "C" fn wma_init_max_no_of_peers(mut wma_handle: *mut t_wma_handle, mut max_peers: u16) -> u8 {
    let mut cfg: *mut wma_ini_config = wma_get_ini_handle(wma_handle);
    let mut scn: *mut hif_opaque_softc = ((__cds_get_context((((61 as i32)) as u32), ((b"wma_init_max_no_of_peers\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    let mut tgt_version: u32 = (*(hif_get_target_info_handle(scn))).target_version;
    let mut max_no_of_peers: u8 = 0 as u8;
    let mut max_supported_peers: u8 = 0 as u8;
    if (!(!(cfg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL WMA ini handle\0".as_ptr()) as *const u8), ((b"wma_init_max_no_of_peers\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    match ((tgt_version) as i128) {
        83886081 => '__kf_sw_1: {
            max_supported_peers = (((14 as i32)) as u8);
            break '__kf_sw_1;
        },
        83886083 => '__kf_sw_1: {
            max_supported_peers = (((32 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            max_supported_peers = (((32 as i32)) as u8);
            break '__kf_sw_1;
        },
    }
    max_no_of_peers = (((if ((((max_peers) as i32)) > (((max_supported_peers) as i32))) { ((max_supported_peers) as i32) } else { ((max_peers) as i32) })) as u8);
    (*(cfg)).max_no_of_peers = max_no_of_peers;
    return max_no_of_peers;
}

// source line 2208
unsafe extern "C" fn wma_cleanup_hold_req(mut wma: *mut t_wma_handle) {
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut node1: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    qdf_spin_lock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock), ((b"wma_cleanup_hold_req\0".as_ptr()) as *const u8));
    if (!((qdf_list_size((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s))) != 0)) {
        qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"request queue is empty\0".as_ptr()) as *const u8));
        return;
    }
    '__kf_loop_1: while (((0 as u32)) == (qdf_list_peek_front((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), (((&raw mut (node1))) as *mut *mut list_head)))) {
        req_msg = { {
}
(((((((node1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wma_target_req) };
        qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
        qdf_mc_timer_stop((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
        wma_hold_req_timer(((req_msg) as *mut core::ffi::c_void));
        qdf_spin_lock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock), ((b"wma_cleanup_hold_req\0".as_ptr()) as *const u8));
    }
    qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
}

// source line 2241
unsafe extern "C" fn wma_cleanup_vdev_resp_and_hold_req(mut msg: *mut scheduler_msg) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg or body pointer is NULL\0".as_ptr()) as *const u8), ((b"wma_cleanup_vdev_resp_and_hold_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wma = (((*(msg)).bodyptr) as *mut t_wma_handle);
    target_if_flush_psoc_vdev_timers((*(wma)).psoc);
    wma_cleanup_hold_req(wma);
    return (0 as u32);
}

// source line 2268
#[inline(always)]
unsafe extern "C" fn wma_cleanup_vdev_resp_and_hold_req_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    return (0 as u32);
}

// source line 2285
unsafe extern "C" fn wma_shutdown_notifier_cb(mut r#priv: *mut core::ffi::c_void) {
    let mut wma_handle: *mut t_wma_handle = ((r#priv) as *mut t_wma_handle);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    ucfg_pmo_psoc_wakeup_host_event_received((*(wma_handle)).psoc);
    wmi_stop((((*(wma_handle)).wmi_handle) as *mut wmi_unified));
    (msg).bodyptr = ((wma_handle) as *mut core::ffi::c_void);
    (msg).callback = Some(wma_cleanup_vdev_resp_and_hold_req);
    (msg).flush_callback = Some(wma_cleanup_vdev_resp_and_hold_req_flush_cb);
    status = scheduler_post_message_debug((((54 as i32)) as u32), (((54 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (2299 as i32), ((b"wma_shutdown_notifier_cb\0".as_ptr()) as *const u8));
}

// source line 2314
unsafe extern "C" fn wma_state_info_dump(mut buf_ptr: *mut *mut u8, mut size: *mut u16) {
    let mut vdev_id: u8 = 0 as u8;
    let mut len: u16 = (0 as u16);
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut buf: *mut u8 = (*(buf_ptr));
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut stats: wake_lock_stats = core::mem::zeroed::<wake_lock_stats>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rate_flag: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_state_info_dump\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"size of buffer: %d\0".as_ptr()) as *const u8), (((*(size))) as i32));
    {
        vdev_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_id) as i32)) < ((((*(wma)).max_bssid) as i32)))) { break '__kf_loop_1; }
            iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
            vdev = (*(iface)).vdev;
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            status = wma_get_vdev_rate_flag((*(iface)).vdev, (((&raw mut (rate_flag))) as *mut u32));
            if (((0 as u32)) != (status)) {
                continue '__kf_loop_1;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, vdev_id, (((8 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            ucfg_mc_cp_stats_get_vdev_wake_lock_stats(vdev, (((&raw mut (stats))) as *mut wake_lock_stats));
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), (((((((*(size))) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"\nvdev_id %d\nWoW Stats\n\tpno_match %u\n\tpno_complete %u\n\tgscan %u\n\tlow_rssi %u\n\trssi_breach %u\n\tucast %u\n\tbcast %u\n\ticmpv4 %u\n\ticmpv6 %u\n\tipv4_mcast %u\n\tipv6_mcast %u\n\tipv6_mcast_ra %u\n\tipv6_mcast_ns %u\n\tipv6_mcast_na %u\n\toem_response %u\n\tuc_drop %u\n\tfatal_event %u\ndtimPeriod %d\nchan_width %d\nvdev_active %d\nvdev_up %d\naid %d\nrate_flags %d\nnss %d\nnwType %d\ntx_streams %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (stats).pno_match_wake_up_count, (stats).pno_complete_wake_up_count, (stats).gscan_wake_up_count, (stats).low_rssi_wake_up_count, (stats).rssi_breach_wake_up_count, (stats).ucast_wake_up_count, (stats).bcast_wake_up_count, (stats).icmpv4_count, (stats).icmpv6_count, (stats).ipv4_mcast_wake_up_count, (stats).ipv6_mcast_wake_up_count, (stats).ipv6_mcast_ra_stats, (stats).ipv6_mcast_ns_stats, (stats).ipv6_mcast_na_stats, (stats).oem_response_wake_up_count, (stats).uc_drop_wake_up_count, (stats).fatal_event_wake_up_count, (((*(iface)).dtimPeriod) as i32), (*(iface)).chan_width, (((*(iface)).vdev_active) as i32), ((wma_is_vdev_up(vdev_id)) as i32), (((*(iface)).aid) as i32), rate_flag, (((*(iface)).nss) as i32), (*(iface)).nwType, (*(iface)).tx_streams)) as u16)); len = __nv; __nv };
            wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
        }
    }
    { let __lp = (size) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub(((((len) as i32)) as u16)); *__lp = __nv; __nv };
    { let __lp = (buf_ptr) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset((((len) as i32)) as isize); *__lp = __nv; __nv };
}

// source line 2415
unsafe extern "C" fn wma_register_debug_callback() {
    qdf_register_debug_callback((((54 as i32)) as u32), Some(wma_state_info_dump));
}

// source line 2431
unsafe extern "C" fn wma_register_tx_ops_handler(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pointer to lmac if tx ops is NULL\0".as_ptr()) as *const u8), ((b"wma_register_tx_ops_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(tx_ops)).mgmt_txrx_tx_ops).mgmt_tx_send = Some(wma_mgmt_unified_cmd_send);
    ((*(tx_ops)).mgmt_txrx_tx_ops).tx_drain_nbuf_op = Some(wma_mgmt_nbuf_unmap_cb);
    return (0 as u32);
}

// source line 2468
unsafe extern "C" fn wma_target_if_open(mut wma_handle: *mut t_wma_handle) {
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma_handle)).psoc;
    if (!(!(psoc).is_null())) {
        return;
    }
    wlan_global_lmac_if_set_txops_registration_cb((((1 as i32)) as u32), Some(target_if_register_tx_ops));
    wlan_lmac_if_set_umac_txops_registration_cb(Some(wma_register_tx_ops_handler));
    wlan_global_lmac_if_open(psoc);
}

// source line 2492
unsafe extern "C" fn wma_legacy_service_ready_event_handler(mut event_id: u32, mut handle: *mut core::ffi::c_void, mut event_data: *mut u8, mut length: u32) -> i32 {
    match ((event_id) as i128) {
        0 => '__kf_sw_1: {
            return wma_rx_service_ready_event(handle, event_data, length);
        },
        62 => '__kf_sw_1: {
            return wma_rx_service_ready_ext_event(handle, event_data, length);
        },
        1 => '__kf_sw_1: {
            return wma_rx_ready_event(handle, event_data, length);
        },
        220 => '__kf_sw_1: {
            return wma_rx_service_ready_ext2_event(handle, event_data, length);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Legacy callback invoked with invalid event_id:%d\0".as_ptr()) as *const u8), ((b"wma_legacy_service_ready_event_handler\0".as_ptr()) as *const u8), event_id);
            {
                {
                }
            }
        },
    }
    return (0 as i32);
}

// source line 2523
unsafe extern "C" fn wma_process_cal_fail_info(mut wmi_event: *mut u8) {
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_process_cal_fail_info\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cal_failure_event: *mut wmi_debug_mesg_fw_cal_failure_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_debug_mesg_fw_cal_failure_param);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac context\0".as_ptr()) as *const u8), ((b"wma_process_cal_fail_info\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(mac)).cal_failure_event_cb).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback not registered for cal failure event\0".as_ptr()) as *const u8), ((b"wma_process_cal_fail_info\0".as_ptr()) as *const u8));
        return;
    }
    buf_ptr = wmi_event;
    buf_ptr = ((((buf_ptr).wrapping_offset(((8u64)) as isize)).wrapping_offset(((4 as u64)) as isize)).wrapping_offset(((24u64)) as isize)).wrapping_offset(((4 as u64)) as isize);
    cal_failure_event = ((buf_ptr) as *mut wmi_debug_mesg_fw_cal_failure_param);
    if (((((((*(cal_failure_event)).tlv_header) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) == ((((1037 as i32)) as u32))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Calibration failure event:\0".as_ptr()) as *const u8));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"calType: %x calFailureReasonCode: %x\0".as_ptr()) as *const u8), (*(cal_failure_event)).cal_type, (*(cal_failure_event)).cal_failure_reason_code);
        (((*(mac)).cal_failure_event_cb).unwrap_unchecked())((((*(cal_failure_event)).cal_type) as u8), (((*(cal_failure_event)).cal_failure_reason_code) as u8));
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TLV header in cal failure event\0".as_ptr()) as *const u8), ((b"wma_process_cal_fail_info\0".as_ptr()) as *const u8));
    }
}

// source line 2575
unsafe extern "C" fn wma_flush_complete_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_DEBUG_MESG_FLUSH_COMPLETE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_DEBUG_MESG_FLUSH_COMPLETE_EVENTID_param_tlvs);
    let mut wmi_event: *mut wmi_debug_mesg_flush_complete_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_debug_mesg_flush_complete_fixed_param);
    let mut data_stall_event: *mut wmi_debug_mesg_fw_data_stall_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_debug_mesg_fw_data_stall_param);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_flush_complete_evt_handler\0".as_ptr()) as *const u8));
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reason_code: u32 = 0 as u32;
    param_buf = ((event) as *mut WMI_DEBUG_MESG_FLUSH_COMPLETE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid log flush complete event buffer\0".as_ptr()) as *const u8), ((b"wma_flush_complete_evt_handler\0".as_ptr()) as *const u8));
        return (16 as i32);
    }
    wmi_event = (*(param_buf)).fixed_param;
    reason_code = (*(wmi_event)).reserved0;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Received reason code %d from FW\0".as_ptr()) as *const u8), reason_code);
    if ((reason_code) == ((((4102 as i32)) as u32))) {
        buf_ptr = ((wmi_event) as *mut u8);
        buf_ptr = ((buf_ptr).wrapping_offset(((8u64)) as isize)).wrapping_offset(((4 as u64)) as isize);
        data_stall_event = ((buf_ptr) as *mut wmi_debug_mesg_fw_data_stall_param);
    }
    if ((((reason_code) == ((((4102 as i32)) as u32)))) && ((((((((*(data_stall_event)).tlv_header) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) == ((((681 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((8 as i32)) as u32), ((b"Data Stall event:\0".as_ptr()) as *const u8));
        qdf_trace_msg((((54 as i32)) as u32), (((8 as i32)) as u32), ((b"data_stall_type: %x vdev_id_bitmap: %x reason_code1: %x reason_code2: %x recovery_type: %x \0".as_ptr()) as *const u8), (*(data_stall_event)).data_stall_type, (*(data_stall_event)).vdev_id_bitmap, (*(data_stall_event)).reason_code1, (*(data_stall_event)).reason_code2, (*(data_stall_event)).recovery_type);
        cdp_post_data_stall_event(((soc) as *mut cdp_soc_t), (((2 as i32)) as u32), (*(data_stall_event)).data_stall_type, (0 as u32), (*(data_stall_event)).vdev_id_bitmap, (*(data_stall_event)).recovery_type);
    }
    if ((reason_code) == ((((4105 as i32)) as u32))) {
        wma_process_cal_fail_info(((wmi_event) as *mut u8));
        return (0 as i32);
    }
    if (((!((reason_code) != 0))) && (((((cds_is_log_report_in_progress()) as i32)) == ((0 as i32))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Received WMI flush event without sending CMD\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((!((reason_code) != 0))) && (((((cds_is_log_report_in_progress()) as i32)) == ((1 as i32))))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Received WMI flush event in response to flush CMD\0".as_ptr()) as *const u8));
            status = qdf_mc_timer_stop((((&raw mut (*(wma)).log_completion_timer)) as *mut qdf_mc_timer_s));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop the log completion timeout\0".as_ptr()) as *const u8), ((b"wma_flush_complete_evt_handler\0".as_ptr()) as *const u8));
            }
            cds_logging_set_fw_flush_complete();
            return (0 as i32);
        } else {
            if (((reason_code) != 0) && (((((cds_is_log_report_in_progress()) as i32)) == ((0 as i32))))) {
                status = cds_set_log_completion((((1 as i32)) as u32), (((3 as i32)) as u32), reason_code, ((0 as i32)) != 0);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set log trigger params\0".as_ptr()) as *const u8), ((b"wma_flush_complete_evt_handler\0".as_ptr()) as *const u8));
                    return (16 as i32);
                }
                cds_logging_set_fw_flush_complete();
                return ((status) as i32);
            } else {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Bug report already in progress - dropping! type:%d, indicator=%d reason_code=%d\0".as_ptr()) as *const u8), (1 as i32), (3 as i32), reason_code);
                return (16 as i32);
            }
        }
    }
    qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Bug report already in progress - dropping! type:%d, indicator=%d reason_code=%d\0".as_ptr()) as *const u8), ((b"wma_flush_complete_evt_handler\0".as_ptr()) as *const u8), (1 as i32), (3 as i32), reason_code);
    return (16 as i32);
}

// source line 2719
unsafe extern "C" fn wma_extract_single_phyerr_spectral(mut handle: *mut core::ffi::c_void, mut evt_buf: *mut core::ffi::c_void, mut datalen: u16, mut buf_offset: *mut u16, mut phyerr: *mut _wmi_host_phyerr) -> u32 {
    let mut ev: *mut wmi_single_phyerr_rx_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_single_phyerr_rx_event);
    let mut n: i32 = (((*(buf_offset))) as i32);
    ev = (((((evt_buf) as *mut u8)).wrapping_offset((n) as isize)) as *mut wmi_single_phyerr_rx_event);
    if ((n) < (((datalen) as i32))) {
        if ((((((((datalen) as i32)).wrapping_sub(n))) as u64)) < ((40u64))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: not enough space? (datalen=%d, n=%d, hdr=%zu bytes\0".as_ptr()) as *const u8), ((b"wma_extract_single_phyerr_spectral\0".as_ptr()) as *const u8), ((datalen) as i32), n, (40u64));
            return (((16 as i32)) as u32);
        }
        (*(phyerr)).bufp = (((&raw mut (*(ev)).bufp)) as *mut u8);
        (*(phyerr)).buf_len = ((*(ev)).hdr).buf_len;
        if ((((*(ev)).hdr).buf_len) > ((((2130706432 as i32)) as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buf_len is garbage? (0x%x)\0".as_ptr()) as *const u8), ((b"wma_extract_single_phyerr_spectral\0".as_ptr()) as *const u8), ((*(ev)).hdr).buf_len);
            return (((16 as i32)) as u32);
        }
        if ((((((n) as u32)).wrapping_add(((*(ev)).hdr).buf_len))) > (((datalen) as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buf_len exceeds available space n=%d, buf_len=%d, datalen=%d\0".as_ptr()) as *const u8), ((b"wma_extract_single_phyerr_spectral\0".as_ptr()) as *const u8), n, ((*(ev)).hdr).buf_len, ((datalen) as i32));
            return (((16 as i32)) as u32);
        }
        (*(phyerr)).phy_err_code = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).freq_info_2) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as i32);
        (*(phyerr)).tsf_timestamp = ((*(ev)).hdr).tsf_timestamp;
        if ((((*(ev)).hdr).buf_len) > ((0 as u32))) {
            (*((((&raw mut ((*(phyerr)).rf_info).noise_floor)) as *mut i16)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).nf_list_1) & ((((65535 as i32)) as u32)))) as i16);
            (*((((&raw mut ((*(phyerr)).rf_info).noise_floor)) as *mut i16)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).nf_list_1) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as i16);
            (*((((&raw mut ((*(phyerr)).rf_info).noise_floor)) as *mut i16)).wrapping_offset(((2 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).nf_list_2) & ((((65535 as i32)) as u32)))) as i16);
            (*((((&raw mut ((*(phyerr)).rf_info).noise_floor)) as *mut i16)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).nf_list_2) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as i16);
            ((*(phyerr)).rf_info).rssi_comb = (((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).freq_info_2) & ((((255 as i32)) as u32)))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((0 as i32)) as isize))).rssi_pri20 = (((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain0) & ((((255 as i32)) as u32)))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((0 as i32)) as isize))).rssi_sec20 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain0) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((0 as i32)) as isize))).rssi_sec40 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain0) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((0 as i32)) as isize))).rssi_sec80 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain0) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((1 as i32)) as isize))).rssi_pri20 = (((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain1) & ((((255 as i32)) as u32)))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((1 as i32)) as isize))).rssi_sec20 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain1) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((1 as i32)) as isize))).rssi_sec40 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain1) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((1 as i32)) as isize))).rssi_sec80 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain1) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((2 as i32)) as isize))).rssi_pri20 = (((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain2) & ((((255 as i32)) as u32)))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((2 as i32)) as isize))).rssi_sec20 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain2) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((2 as i32)) as isize))).rssi_sec40 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain2) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((2 as i32)) as isize))).rssi_sec80 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain2) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((3 as i32)) as isize))).rssi_pri20 = (((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain3) & ((((255 as i32)) as u32)))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((3 as i32)) as isize))).rssi_sec20 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain3) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((3 as i32)) as isize))).rssi_sec40 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain3) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as i8);
            ((*((((&raw mut ((*(phyerr)).rf_info).pc_rssi_info)) as *mut wmi_host_perchain_rssi_info)).wrapping_offset(((3 as i32)) as isize))).rssi_sec80 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).rssi_chain3) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as i8);
            ((*(phyerr)).chan_info).center_freq1 = (((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).freq_info_1) & ((((255 as i32)) as u32)))) | ((((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).freq_info_1) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) << (((8 as i32)) as u32))))) as u16);
            ((*(phyerr)).chan_info).center_freq2 = (((((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).freq_info_1) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) | ((((((((*((((&raw mut (*(ev)).hdr)) as *mut wmi_single_phyerr_rx_hdr))).freq_info_1) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) << (((8 as i32)) as u32))))) as u16);
        }
        { let __old = n; let __nv = __old.wrapping_add((((((44u64)).wrapping_add(((((*(ev)).hdr).buf_len) as u64)))) as i32)); n = __nv; __nv };
    }
    { let __lp = (buf_offset) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((n) as u16)); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 2916
unsafe extern "C" fn spectral_phyerr_event_handler(mut handle: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> u32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut status: u32 = (0 as u32);
    let mut buf_offset: u16 = 0 as u16;
    let mut event_buf_len: u16 = (0 as u16);
    let mut ev: *mut wmi_single_phyerr_rx_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_single_phyerr_rx_event);
    let mut phyerr: _wmi_host_phyerr = core::mem::zeroed::<_wmi_host_phyerr>();
    let mut rfqual_info: target_if_spectral_rfqual_info = core::mem::zeroed::<target_if_spectral_rfqual_info>();
    let mut chan_info: target_if_spectral_chan_info = core::mem::zeroed::<target_if_spectral_chan_info>();
    let mut acs_stats: target_if_spectral_acs_stats = core::mem::zeroed::<target_if_spectral_acs_stats>();
    if (__wma_validate_handle(wma, ((b"spectral_phyerr_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    memset((((((&raw mut (phyerr))) as *mut _wmi_host_phyerr)) as *mut core::ffi::c_void), (0 as i32), (72u64));
    status = wmi_extract_comb_phyerr((((*(wma)).wmi_handle) as *mut wmi_unified), ((data) as *mut core::ffi::c_void), ((datalen) as u16), (((&raw mut (buf_offset))) as *mut u16), (((&raw mut (phyerr))) as *mut _wmi_host_phyerr));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract comb phyerr failed\0".as_ptr()) as *const u8), ((b"spectral_phyerr_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ev = (((phyerr).bufp) as *mut wmi_single_phyerr_rx_event);
    event_buf_len = (((phyerr).buf_len) as u16);
    buf_offset = (0 as u16);
    '__kf_loop_1: while ((((buf_offset) as i32)) < (((event_buf_len) as i32))) {
        if (wma_extract_single_phyerr_spectral(handle, ((ev) as *mut core::ffi::c_void), event_buf_len, (((&raw mut (buf_offset))) as *mut u16), (((&raw mut (phyerr))) as *mut _wmi_host_phyerr))) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract single phy err failed\0".as_ptr()) as *const u8), ((b"spectral_phyerr_event_handler\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (((phyerr).buf_len) > ((0 as u32))) {
            qdf_mem_copy((((((&raw mut (rfqual_info))) as *mut target_if_spectral_rfqual_info)) as *mut core::ffi::c_void), (((((&raw mut (phyerr).rf_info)) as *mut _wmi_host_rf_info)) as *const core::ffi::c_void), (((26u64)) as u32));
            qdf_mem_copy((((((&raw mut (chan_info))) as *mut target_if_spectral_chan_info)) as *mut core::ffi::c_void), (((((&raw mut (phyerr).chan_info)) as *mut _wmi_host_chan_info)) as *const core::ffi::c_void), (((6u64)) as u32));
            target_if_spectral_process_phyerr((*(wma)).pdev, (phyerr).bufp, (phyerr).buf_len, (((&raw mut (rfqual_info))) as *mut target_if_spectral_rfqual_info), (((&raw mut (chan_info))) as *mut target_if_spectral_chan_info), (phyerr).tsf64, (((&raw mut (acs_stats))) as *mut target_if_spectral_acs_stats));
        }
    }
    return status;
}

// source line 3005
unsafe extern "C" fn dfs_phyerr_event_handler(mut handle: *mut t_wma_handle, mut data: *mut u8, mut datalen: u32, mut fulltsf: u64) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut dfs_rx_ops: *mut wlan_lmac_if_dfs_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_rx_ops);
    let mut phyerr: _wmi_host_phyerr = core::mem::zeroed::<_wmi_host_phyerr>();
    let mut rssi_comb: i8 = 0 as i8;
    let mut buf_offset: u16 = 0 as u16;
    if (!(!((*(handle)).psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"dfs_phyerr_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dfs_rx_ops = wlan_lmac_if_get_dfs_rx_ops((*(handle)).psoc);
    if (!(!(dfs_rx_ops).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dfs_rx_ops is null\0".as_ptr()) as *const u8), ((b"dfs_phyerr_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(((*(dfs_rx_ops)).dfs_process_phyerr).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dfs_process_phyerr handler is null\0".as_ptr()) as *const u8), ((b"dfs_phyerr_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!((*(handle)).pdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"dfs_phyerr_event_handler\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    buf_offset = (0 as u16);
    '__kf_loop_1: while ((((buf_offset) as u32)) < (datalen)) {
        status = wmi_extract_single_phyerr((((*(handle)).wmi_handle) as *mut wmi_unified), ((data) as *mut core::ffi::c_void), ((datalen) as u16), (((&raw mut (buf_offset))) as *mut u16), (((&raw mut (phyerr))) as *mut _wmi_host_phyerr));
        if (((0 as u32)) != (status)) {
            return status;
        }
        rssi_comb = ((((((((phyerr).rf_info).rssi_comb) as i32)) & ((255 as i32)))) as i8);
        if (((phyerr).buf_len) > ((0 as u32))) {
            (((*(dfs_rx_ops)).dfs_process_phyerr).unwrap_unchecked())((*(handle)).pdev, (((((((phyerr).bufp).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((phyerr).buf_len) as u16), ((rssi_comb) as u8), ((rssi_comb) as u8), (phyerr).tsf_timestamp, fulltsf);
        }
    }
    return (0 as u32);
}

// source line 3072
unsafe extern "C" fn wma_unified_phyerr_rx_event_handler(mut handle: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut status: u32 = (0 as u32);
    let mut phyerr: _wmi_host_phyerr = core::mem::zeroed::<_wmi_host_phyerr>();
    let mut buf_offset: u16 = (0 as u16);
    let mut ev: *mut wmi_single_phyerr_rx_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_single_phyerr_rx_event);
    let mut event_buf_len: u16 = (0 as u16);
    let mut phyerr2: _wmi_host_phyerr = core::mem::zeroed::<_wmi_host_phyerr>();
    let mut spectralscan: bool = ((0 as i32)) != 0;
    if (__wma_validate_handle(wma, ((b"wma_unified_phyerr_rx_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_comb_phyerr((((*(wma)).wmi_handle) as *mut wmi_unified), ((data) as *mut core::ffi::c_void), ((datalen) as u16), (((&raw mut (buf_offset))) as *mut u16), (((&raw mut (phyerr))) as *mut _wmi_host_phyerr));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract phyerr failed: %d\0".as_ptr()) as *const u8), ((b"wma_unified_phyerr_rx_event_handler\0".as_ptr()) as *const u8), status);
        return qdf_status_to_os_return(status);
    }
    ev = (((phyerr).bufp) as *mut wmi_single_phyerr_rx_event);
    event_buf_len = (((phyerr).buf_len) as u16);
    buf_offset = (0 as u16);
    '__kf_loop_1: while ((!(ev).is_null()) && (((((buf_offset) as i32)) < (((event_buf_len) as i32))))) {
        if (wma_extract_single_phyerr_spectral(handle, ((ev) as *mut core::ffi::c_void), event_buf_len, (((&raw mut (buf_offset))) as *mut u16), (((&raw mut (phyerr2))) as *mut _wmi_host_phyerr))) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract single phy err failed\0".as_ptr()) as *const u8), ((b"wma_unified_phyerr_rx_event_handler\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return((((16 as i32)) as u32));
        }
        if ((((((buf_offset) as i32)) != ((0 as i32)))) && ((((((phyerr2).phy_err_code) == ((38 as i32)))) || ((((phyerr2).phy_err_code) == ((36 as i32))))))) {
            spectralscan = ((1 as i32)) != 0;
        } else {
            break '__kf_loop_1;
        }
    }
    if spectralscan {
        status = spectral_phyerr_event_handler(((wma) as *mut core::ffi::c_void), data, datalen);
        return qdf_status_to_os_return(status);
    }
    if (((((phyerr).phy_err_mask0) & ((((83886084 as i32)) as u32)))) == ((0 as u32))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Unknown phy error event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((phyerr).phy_err_mask0) & ((((16777220 as i32)) as u32)))) != 0 {
        if (*(wma)).is_dfs_offloaded {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Unexpected phy error, dfs offloaded\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = dfs_phyerr_event_handler(wma, (phyerr).bufp, (phyerr).buf_len, (phyerr).tsf64);
    } else {
        if ((((phyerr).phy_err_mask0) & ((((83886080 as i32)) as u32)))) != 0 {
            status = spectral_phyerr_event_handler(((wma) as *mut core::ffi::c_void), data, datalen);
        }
    }
    return qdf_status_to_os_return(status);
}

// source line 3150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_init(mut vdev: *mut wma_txrx_node) {
    (*(vdev)).is_waiting_for_key = ((0 as i32)) != 0;
}

// source line 3155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_deinit(mut vdev: *mut wma_txrx_node) {
    let mut bcn: *mut beacon_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_info);
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_deinit\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return;
    }
    bcn = (*(vdev)).beacon;
    if !(bcn).is_null() {
        if ((*(bcn)).dma_mapped) != 0 {
            qdf_nbuf_unmap_single((*(wma_handle)).qdf_dev, (*(bcn)).buf, (((1 as i32)) as u32));
        }
        qdf_nbuf_free((*(bcn)).buf);
        __qdf_mem_free(((bcn) as *mut core::ffi::c_void));
        (*(vdev)).beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_info);
    }
    if (((((*(vdev)).vdev_active) as i32)) == ((1 as i32))) {
        (*(vdev)).vdev_active = ((0 as i32)) != 0;
    }
    if !((*(vdev)).addBssStaContext).is_null() {
        __qdf_mem_free((((*(vdev)).addBssStaContext) as *mut core::ffi::c_void));
        (*(vdev)).addBssStaContext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams);
    }
    if !((*(vdev)).psnr_req).is_null() {
        __qdf_mem_free((*(vdev)).psnr_req);
        (*(vdev)).psnr_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if !((*(vdev)).rcpi_req).is_null() {
        __qdf_mem_free((((*(vdev)).rcpi_req) as *mut core::ffi::c_void));
        (*(vdev)).rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
    }
    if !((*(vdev)).roam_scan_stats_req).is_null() {
        let mut req: *mut sir_roam_scan_stats = (*(vdev)).roam_scan_stats_req;
        (*(vdev)).roam_scan_stats_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
    }
    if !(((*(vdev)).roam_synch_frame_ind).bcn_probe_rsp).is_null() {
        __qdf_mem_free(((((*(vdev)).roam_synch_frame_ind).bcn_probe_rsp) as *mut core::ffi::c_void));
        ((*(vdev)).roam_synch_frame_ind).bcn_probe_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(((*(vdev)).roam_synch_frame_ind).reassoc_req).is_null() {
        __qdf_mem_free(((((*(vdev)).roam_synch_frame_ind).reassoc_req) as *mut core::ffi::c_void));
        ((*(vdev)).roam_synch_frame_ind).reassoc_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(((*(vdev)).roam_synch_frame_ind).reassoc_rsp).is_null() {
        __qdf_mem_free(((((*(vdev)).roam_synch_frame_ind).reassoc_rsp) as *mut core::ffi::c_void));
        ((*(vdev)).roam_synch_frame_ind).reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(vdev)).plink_status_req).is_null() {
        __qdf_mem_free((*(vdev)).plink_status_req);
        (*(vdev)).plink_status_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(vdev)).is_waiting_for_key = ((0 as i32)) != 0;
}

// source line 3227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_wmi_stop() {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_wmi_stop\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return;
    }
    if (__wmi_validate_handle((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((b"wma_wmi_stop\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wmi_stop((((*(wma_handle)).wmi_handle) as *mut wmi_unified));
}

// source line 3243
unsafe extern "C" fn wma_register_swba_events(mut wmi_handle: *mut wmi_unified) -> u32 {
    let mut status: u32 = wmi_unified_register_event_handler(wmi_handle, (((12 as i32)) as u32), Some(wma_beacon_swba_handler), (((2 as i32)) as u8));
    return status;
}

// source line 3262
unsafe extern "C" fn wma_register_apf_events(mut wma_handle: *mut t_wma_handle) {
    if (__wma_validate_handle(wma_handle, ((b"wma_register_apf_events\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((172 as i32)) as u32), Some(wma_get_apf_caps_event_handler), (((2 as i32)) as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((200 as i32)) as u32), Some(wma_apf_read_work_memory_event_handler), (((2 as i32)) as u8));
}

// source line 3310
unsafe extern "C" fn wma_register_md_events(mut wma_handle: *mut t_wma_handle) {
}

// source line 3324
unsafe extern "C" fn wma_register_wlm_stats_events(mut wma_handle: *mut t_wma_handle) {
}

// source line 3330
unsafe extern "C" fn wma_register_wlm_latency_level_event(mut wma_handle: *mut t_wma_handle) {
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((261 as i32)) as u32), Some(wma_latency_level_event_handler), (0 as u8));
}

// source line 3343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_psoc_from_scn_handle(mut scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_psoc {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    if (!(!(scn_handle).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid scn handle\0".as_ptr()) as *const u8), ((b"wma_get_psoc_from_scn_handle\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    }
    wma_handle = ((scn_handle) as *mut t_wma_handle);
    return (*(wma_handle)).psoc;
}

// source line 3356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_fw_phy_mode_for_freq_cb(mut freq: u32, mut chan_width: u32, mut phy_mode: *mut u32) {
    let mut dot11_mode: u32 = 0 as u32;
    let mut host_phy_mode: u32 = 0 as u32;
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_get_fw_phy_mode_for_freq_cb\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC context is NULL\0".as_ptr()) as *const u8), ((b"wma_get_fw_phy_mode_for_freq_cb\0".as_ptr()) as *const u8));
        (*(phy_mode)) = (0 as u32);
        return;
    }
    dot11_mode = ((*((*(mac)).mlme_cfg)).dot11_mode).dot11_mode;
    if (((((wlan_reg_is_24ghz_ch_freq(freq)) as i32)) != 0) && (((dot11_mode) == ((((2 as i32)) as u32))))) {
        dot11_mode = (((4 as i32)) as u32);
    }
    if (((((wlan_reg_is_5ghz_ch_freq(freq)) as i32)) != 0) && (((((((dot11_mode) == ((((3 as i32)) as u32)))) || (((dot11_mode) == ((((4 as i32)) as u32)))))) || (((dot11_mode) == ((((6 as i32)) as u32))))))) {
        dot11_mode = (((2 as i32)) as u32);
    }
    host_phy_mode = wma_chan_phy_mode(freq, chan_width, ((dot11_mode) as u8));
    (*(phy_mode)) = wmi_host_to_fw_phymode(host_phy_mode);
}

// source line 3386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_phy_mode_cb(mut freq: u32, mut chan_width: u32, mut phy_mode: *mut u32) {
    let mut dot11_mode: u32 = 0 as u32;
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_get_phy_mode_cb\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC context is NULL\0".as_ptr()) as *const u8), ((b"wma_get_phy_mode_cb\0".as_ptr()) as *const u8));
        (*(phy_mode)) = (0 as u32);
        return;
    }
    dot11_mode = ((*((*(mac)).mlme_cfg)).dot11_mode).dot11_mode;
    (*(phy_mode)) = wma_chan_phy_mode(freq, chan_width, ((dot11_mode) as u8));
}

// source line 3410
unsafe extern "C" fn wma_register_nan_callbacks(mut wma_handle: *mut t_wma_handle) {
    let mut cb_obj: nan_callbacks = { let mut __init: nan_callbacks = core::mem::zeroed();
__init.os_if_nan_event_handler = (Option::<unsafe extern "C" fn(*mut nan_event_params)>::None);
__init };
    (cb_obj).update_ndi_conn = Some(wma_ndi_update_connection_info);
    ((cb_obj).pasn_peer_ops).nan_pasn_peer_create_cb = Some(wma_pasn_peer_create);
    ((cb_obj).pasn_peer_ops).nan_pasn_peer_delete_cb = Some(wma_nan_pasn_peer_remove);
    ((cb_obj).pasn_peer_ops).nan_pasn_peer_delete_all_cb = Some(wma_delete_all_pasn_peers);
    ((cb_obj).pasn_peer_ops).nan_pasn_peer_delete_all_complete_cb = Some(wma_pasn_peer_delete_all_complete);
    ucfg_nan_register_wma_callbacks((*(wma_handle)).psoc, (((&raw mut (cb_obj))) as *mut nan_callbacks));
}

// source line 3442
#[inline(always)]
unsafe extern "C" fn wma_register_pkt_capture_callbacks(mut wma_handle: *mut t_wma_handle) {
}

// source line 3464
#[inline(always)]
unsafe extern "C" fn wma_trace_init() {
}

// source line 3470
unsafe extern "C" fn wma_get_service_cap_club_get_sta_in_ll_stats_req(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).is_get_station_clubbed_in_ll_stats_req = wmi_service_enabled(wmi_handle, (((219 as i32)) as u32));
}

// source line 3488
unsafe extern "C" fn wma_update_num_tdls_vdevs_if_11be_mlo(mut psoc: *mut wlan_objmgr_psoc, mut wlan_res_cfg: *mut target_resource_config) {
    if (!(wlan_tdls_is_fw_11be_mlo_capable(psoc))) {
        return;
    }
    (*(wlan_res_cfg)).num_tdls_vdevs = (((2 as i32)) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"update tdls num vdevs %d\0".as_ptr()) as *const u8), (*(wlan_res_cfg)).num_tdls_vdevs);
}

// source line 3499
unsafe extern "C" fn wma_get_service_cap_per_link_mlo_stats(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).is_mlo_per_link_stats_supported = wmi_service_enabled(wmi_handle, (((297 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"mlo_per_link stats is %s supported by FW\0".as_ptr()) as *const u8), (if ((((*(cfg)).is_mlo_per_link_stats_supported) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b"NOT\0".as_ptr()) as *mut u8) }));
}

// source line 3531
unsafe extern "C" fn wma_set_exclude_selftx_from_cca_busy_time(mut exclude_selftx_from_cca_busy: bool, mut wma_handle: *mut t_wma_handle) {
    let mut cfg: *mut wma_ini_config = wma_get_ini_handle(wma_handle);
    if (!(!(cfg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL WMA ini handle\0".as_ptr()) as *const u8), ((b"wma_set_exclude_selftx_from_cca_busy_time\0".as_ptr()) as *const u8));
        return;
    }
    (*(cfg)).exclude_selftx_from_cca_busy = exclude_selftx_from_cca_busy;
}

// source line 3544
unsafe extern "C" fn wma_deinit_pagefault_wakeup_history(mut wma: *mut t_wma_handle) {
    let mut pf_sym_entry: *mut wma_pf_sym = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_pf_sym);
    let mut idx: i8 = 0 as i8;
    let mut max_sym_count: i8 = (((50 as i32)) as i8);
    let mut is_ssr: bool = ((0 as i32)) != 0;
    if wlan_pmo_enable_ssr_on_page_fault((*(wma)).psoc) {
        is_ssr = ((1 as i32)) != 0;
        max_sym_count = (((1 as i32)) as i8);
    }
    {
        idx = (0 as i8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < (((max_sym_count) as i32)))) { break '__kf_loop_1; }
            pf_sym_entry = (((((((&raw mut ((*(wma)).wma_pf_hist).wma_pf_sym)) as *mut wma_pf_sym)).wrapping_offset((idx) as isize))) as *mut wma_pf_sym);
            ((*(pf_sym_entry)).pf_sym).symbol = (0 as u32);
            ((*(pf_sym_entry)).pf_sym).count = (0 as u8);
            __qdf_mem_free((((*(pf_sym_entry)).pf_ev_ts) as *mut core::ffi::c_void));
            (*(pf_sym_entry)).pf_ev_ts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
        }
    }
    if (!(is_ssr)) {
        __qdf_mem_free(((((*(wma)).wma_pf_hist).pf_notify_buf_ptr) as *mut core::ffi::c_void));
        ((*(wma)).wma_pf_hist).pf_notify_buf_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(wma)).wma_pf_hist).pf_notify_buf_len = (0 as u32);
    }
    qdf_spinlock_destroy((((&raw mut ((*(wma)).wma_pf_hist).lock)) as *mut qdf_spinlock));
}

// source line 3571
unsafe extern "C" fn wma_init_pagefault_wakeup_history(mut wma: *mut t_wma_handle) -> u32 {
    let mut pf_sym_entry: *mut wma_pf_sym = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_pf_sym);
    let mut idx: i8 = 0 as i8;
    let mut idx2: i8 = 0 as i8;
    let mut max_sym_count: i8 = 0 as i8;
    let mut max_pf_count: u8 = 0 as u8;
    let mut is_ssr: bool = false;
    '__lbl_mem_err: {
        max_sym_count = (((50 as i32)) as i8);
        is_ssr = ((0 as i32)) != 0;
        if wlan_pmo_enable_ssr_on_page_fault((*(wma)).psoc) {
            is_ssr = ((1 as i32)) != 0;
            max_sym_count = (((1 as i32)) as i8);
        }
        max_pf_count = wlan_pmo_get_min_pagefault_wakeups_for_action((*(wma)).psoc);
        {
            idx = (0 as i8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as i32)) < (((max_sym_count) as i32)))) { break '__kf_loop_1; }
                pf_sym_entry = (((((((&raw mut ((*(wma)).wma_pf_hist).wma_pf_sym)) as *mut wma_pf_sym)).wrapping_offset((idx) as isize))) as *mut wma_pf_sym);
                ((*(pf_sym_entry)).pf_sym).symbol = (0 as u32);
                ((*(pf_sym_entry)).pf_sym).count = (0 as u8);
                (*(pf_sym_entry)).pf_ev_ts = ((__qdf_mem_malloc(((((max_pf_count) as u64)).wrapping_mul((8u64))), ((b"wma_init_pagefault_wakeup_history\0".as_ptr()) as *const u8), (((3589 as i32)) as u32))) as *mut u64);
                if (!(!((*(pf_sym_entry)).pf_ev_ts).is_null())) {
                    break '__lbl_mem_err;
                }
            }
        }
        if (!(is_ssr)) {
            ((*(wma)).wma_pf_hist).pf_notify_buf_len = (0 as u32);
            ((*(wma)).wma_pf_hist).pf_notify_buf_ptr = ((__qdf_mem_malloc((((390 as i32)) as u64), ((b"wma_init_pagefault_wakeup_history\0".as_ptr()) as *const u8), (((3597 as i32)) as u32))) as *mut u8);
            if (!(!(((*(wma)).wma_pf_hist).pf_notify_buf_ptr).is_null())) {
                break '__lbl_mem_err;
            }
        }
        qdf_spinlock_create((((&raw mut ((*(wma)).wma_pf_hist).lock)) as *mut qdf_spinlock), ((b"wma_init_pagefault_wakeup_history\0".as_ptr()) as *const u8), (3602 as i32));
        return (0 as u32);
    } // label: mem_err
    {
        idx2 = { let __old = idx; let __nv = (__old).wrapping_sub(1); idx = __nv; __nv };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx2; let __nv = (__old).wrapping_sub(1); idx2 = __nv; __old }; }
            if !(((((idx2) as i32)) >= ((0 as i32)))) { break '__kf_loop_2; }
            pf_sym_entry = (((((((&raw mut ((*(wma)).wma_pf_hist).wma_pf_sym)) as *mut wma_pf_sym)).wrapping_offset((idx2) as isize))) as *mut wma_pf_sym);
            __qdf_mem_free((((*(pf_sym_entry)).pf_ev_ts) as *mut core::ffi::c_void));
            (*(pf_sym_entry)).pf_ev_ts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
        }
    }
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 3659
#[inline(always)]
unsafe extern "C" fn wma_register_passthru_events(mut wma_handle: *mut t_wma_handle) {
}

// source line 3673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_open(mut psoc: *mut wlan_objmgr_psoc, mut tgt_cfg_cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut wma_tgt_cfg) -> i32>, mut cds_cfg: *mut cds_config_info, mut target_type: u32) -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut htc_handle: *mut opaque_htc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_htc_handle);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut wmi_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut qdf_status: u32 = 0 as u32;
    let mut params: *mut wmi_unified_attach_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified_attach_params);
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut i: i32 = 0 as i32;
    let mut val: bool = false;
    let mut cds_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut wlan_res_cfg: *mut target_resource_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    let mut self_gen_frm_pwr: u32 = 0 as u32;
    let mut device_mode: u32 = 0 as u32;
    '__lbl_err_free_wma_handle: {
        '__lbl_err_get_psoc_ref: {
            '__lbl_err_wma_handle: {
                '__lbl_err_scn_context: {
                    '__lbl_err_event_init: {
                        '__lbl_err_dbglog_init: {
                            val = ((0 as i32)) != 0;
                            self_gen_frm_pwr = (0 as u32);
                            device_mode = cds_get_conparam();
                            __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
                            cds_context = cds_get_global_context();
                            if (!(!(cds_context).is_null())) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid CDS context\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                return (((4 as i32)) as u32);
                            }
                            (g_wmi_version_info).major = (((1 as i32)) as u32);
                            (g_wmi_version_info).minor = (0 as u32);
                            (g_wmi_version_info).revision = (((1828 as i32)) as u32);
                            qdf_dev = ((__cds_get_context((((64 as i32)) as u32), ((b"wma_open\0".as_ptr()) as *const u8))) as *mut __qdf_device);
                            htc_handle = ((__cds_get_context((((62 as i32)) as u32), ((b"wma_open\0".as_ptr()) as *const u8))) as *mut opaque_htc_handle);
                            if (!(!(htc_handle).is_null())) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid HTC handle\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                return (((4 as i32)) as u32);
                            }
                            qdf_status = cds_alloc_context((((54 as i32)) as u32), (((((&raw mut (wma_handle))) as *mut *mut t_wma_handle)) as *mut *mut core::ffi::c_void), (((5152u64)) as u32));
                            if ((qdf_status) != ((0 as u32))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Memory allocation failed for wma_handle\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                return qdf_status;
                            }
                            qdf_mem_zero(((wma_handle) as *mut core::ffi::c_void), (((5152u64)) as u32));
                            if (target_if_alloc_psoc_tgt_info(psoc)) != 0 {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info allocation failed\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                qdf_status = (((2 as i32)) as u32);
                                break '__lbl_err_free_wma_handle;
                            }
                            if ((device_mode) != ((((5 as i32)) as u32))) {
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).wow_wake_lock)) as *mut qdf_wake_lock), ((b"wlan_wow_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3736 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).wow_auth_req_wl)) as *mut qdf_wake_lock), ((b"wlan_auth_req_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3738 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).wow_assoc_req_wl)) as *mut qdf_wake_lock), ((b"wlan_assoc_req_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3740 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).wow_deauth_rec_wl)) as *mut qdf_wake_lock), ((b"wlan_deauth_rec_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3742 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).wow_disassoc_rec_wl)) as *mut qdf_wake_lock), ((b"wlan_disassoc_rec_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3744 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).wow_ap_assoc_lost_wl)) as *mut qdf_wake_lock), ((b"wlan_ap_assoc_lost_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3746 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).wow_auto_shutdown_wl)) as *mut qdf_wake_lock), ((b"wlan_auto_shutdown_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3748 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).roam_ho_wl)) as *mut qdf_wake_lock), ((b"wlan_roam_ho_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3750 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).roam_preauth_wl)) as *mut qdf_wake_lock), ((b"wlan_roam_preauth_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3752 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).probe_req_wps_wl)) as *mut qdf_wake_lock), ((b"wlan_probe_req_wps_wl\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3754 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).sap_d3_wow_wake_lock)) as *mut qdf_wake_lock), ((b"wlan_sap_d3_wow_wake_lock\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3756 as i32)) as u32));
                                __qdf_wake_lock_create((((&raw mut (*(wma_handle)).go_d3_wow_wake_lock)) as *mut qdf_wake_lock), ((b"wlan_go_d3_wow_wake_lock\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((3758 as i32)) as u32));
                            }
                            qdf_status = wlan_objmgr_psoc_try_get_ref(psoc, (((8 as i32)) as u32));
                            if (((0 as u32)) != (qdf_status)) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC get_ref fails\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                break '__lbl_err_get_psoc_ref;
                            }
                            (*(wma_handle)).psoc = psoc;
                            if (!(wlan_pmo_no_op_on_page_fault(psoc))) {
                                qdf_status = wma_init_pagefault_wakeup_history(wma_handle);
                                if (((0 as u32)) != (qdf_status)) {
                                    break '__lbl_err_wma_handle;
                                }
                            }
                            wma_target_if_open(wma_handle);
                            params = ((__qdf_mem_malloc((32u64), ((b"wma_open\0".as_ptr()) as *const u8), (((3780 as i32)) as u32))) as *mut wmi_unified_attach_params);
                            if (!(!(params).is_null())) {
                                qdf_status = (((2 as i32)) as u32);
                                break '__lbl_err_wma_handle;
                            }
                            (*(params)).osdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _NIC_DEV);
                            (*(params)).target_type = (0 as u32);
                            (*(params)).use_cookie = ((0 as i32)) != 0;
                            (*(params)).psoc = psoc;
                            (*(params)).max_commands = (((1024 as i32)) as u16);
                            wmi_tlv_init();
                            wmi_handle = wmi_unified_attach(((wma_handle) as *mut core::ffi::c_void), params);
                            __qdf_mem_free(((params) as *mut core::ffi::c_void));
                            if (!(!(wmi_handle).is_null())) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to attach WMI\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                qdf_status = (((2 as i32)) as u32);
                                break '__lbl_err_wma_handle;
                            }
                            target_if_register_legacy_service_ready_cb(Some(wma_legacy_service_ready_event_handler));
                            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WMA --> wmi_unified_attach - success\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                            tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
                            target_psoc_set_target_type(tgt_psoc_info, target_type);
                            target_psoc_set_device_mode(tgt_psoc_info, device_mode);
                            target_psoc_set_wmi_hdl(tgt_psoc_info, ((wmi_handle) as *mut wmi_unified));
                            (*(wma_handle)).wmi_handle = wmi_handle;
                            target_psoc_set_htc_hdl(tgt_psoc_info, htc_handle);
                            (*(wma_handle)).cds_context = cds_context;
                            (*(wma_handle)).qdf_dev = qdf_dev;
                            (*(wma_handle)).enable_tx_compl_tsf64 = (*(cds_cfg)).enable_tx_compl_tsf64;
                            init_deinit_register_tgt_psoc_ev_handlers(psoc);
                            target_if_roam_register_common_events(psoc);
                            target_if_roam_offload_register_events(psoc);
                            (*(cds_cfg)).max_station = ((wma_init_max_no_of_peers(wma_handle, (*(cds_cfg)).max_station)) as u16);
                            wlan_mlme_set_assoc_sta_limit(psoc, (((*(cds_cfg)).max_station) as i32));
                            wlan_mlme_register_common_events(psoc);
                            wlan_res_cfg = target_psoc_get_wlan_res_cfg(tgt_psoc_info);
                            if (!(!(wlan_res_cfg).is_null())) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_res_cfg is null\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                qdf_status = (((2 as i32)) as u32);
                                break '__lbl_err_wma_handle;
                            }
                            wma_set_default_tgt_config(wma_handle, wlan_res_cfg, cds_cfg);
                            wma_update_num_tdls_vdevs_if_11be_mlo(psoc, wlan_res_cfg);
                            qdf_status = wlan_mlme_get_tx_chainmask_cck(psoc, (((&raw mut (val))) as *mut bool));
                            if ((qdf_status) != ((0 as u32))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tx_chainmask_cck\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                qdf_status = (((16 as i32)) as u32);
                                break '__lbl_err_wma_handle;
                            }
                            (*(wma_handle)).tx_chain_mask_cck = val;
                            qdf_status = wlan_mlme_get_self_gen_frm_pwr(psoc, (((&raw mut (self_gen_frm_pwr))) as *mut u32));
                            if ((qdf_status) != ((0 as u32))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get self_gen_frm_pwr\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                            }
                            (*(wma_handle)).self_gen_frm_pwr = ((self_gen_frm_pwr) as u16);
                            (*(cds_cfg)).max_bssid = (((6 as i32)) as u16);
                            (*(wma_handle)).max_station = (*(cds_cfg)).max_station;
                            (*(wma_handle)).max_bssid = (*(cds_cfg)).max_bssid;
                            (*(wma_handle)).enable_mc_list = ucfg_pmo_is_mc_addr_list_enabled((*(wma_handle)).psoc);
                            (*(wma_handle)).active_uc_apf_mode = ucfg_pmo_get_active_uc_apf_mode((*(wma_handle)).psoc);
                            (*(wma_handle)).active_mc_bc_apf_mode = ucfg_pmo_get_active_mc_bc_apf_mode((*(wma_handle)).psoc);
                            (*(wma_handle)).link_stats_results = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
                            (*(wma_handle)).is_lpass_enabled = (*(cds_cfg)).is_lpass_enabled;
                            (*(wma_handle)).interfaces = ((__qdf_mem_malloc((((488u64)).wrapping_mul((((*(wma_handle)).max_bssid) as u64))), ((b"wma_open\0".as_ptr()) as *const u8), (((3879 as i32)) as u32))) as *mut wma_txrx_node);
                            if (!(!((*(wma_handle)).interfaces).is_null())) {
                                qdf_status = (((2 as i32)) as u32);
                                break '__lbl_err_scn_context;
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                                    if !(((i) < ((((*(wma_handle)).max_bssid) as i32)))) { break '__kf_loop_1; }
                                    wma_vdev_init((((((*(wma_handle)).interfaces).wrapping_offset((i) as isize))) as *mut wma_txrx_node));
                                }
                            }
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((19 as i32)) as u32), Some(wma_unified_debug_print_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((21 as i32)) as u32), Some(wma_profile_data_report_event_handler), (((2 as i32)) as u8));
                            (*(wma_handle)).tgt_cfg_update_cb = tgt_cfg_cb;
                            (*(wma_handle)).old_hw_mode_index = (((65535 as i32)) as u32);
                            (*(wma_handle)).new_hw_mode_index = (((65535 as i32)) as u32);
                            ((*(wma_handle)).saved_chan).num_channels = (0 as u8);
                            (*(wma_handle)).fw_timeout_crash = (*(cds_cfg)).fw_timeout_crash;
                            qdf_status = qdf_mc_timer_init((((&raw mut (*(wma_handle)).service_ready_ext_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(wma_service_ready_ext_evt_timeout), ((wma_handle) as *mut core::ffi::c_void));
                            if (!((((0 as u32)) == (qdf_status)))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize service ready ext timeout\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                break '__lbl_err_event_init;
                            }
                            qdf_status = qdf_event_create((((&raw mut (*(wma_handle)).target_suspend)) as *mut qdf_evt));
                            if ((qdf_status) != ((0 as u32))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target suspend event initialization failed\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                break '__lbl_err_event_init;
                            }
                            qdf_status = qdf_event_create((((&raw mut (*(wma_handle)).tx_frm_download_comp_event)) as *mut qdf_evt));
                            if (!((((0 as u32)) == (qdf_status)))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to init tx_frm_download_comp_event\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                break '__lbl_err_event_init;
                            }
                            qdf_status = qdf_event_create((((&raw mut (*(wma_handle)).tx_queue_empty_event)) as *mut qdf_evt));
                            if (!((((0 as u32)) == (qdf_status)))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to init tx_queue_empty_event\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                break '__lbl_err_event_init;
                            }
                            qdf_status = cds_shutdown_notifier_register(Some(wma_shutdown_notifier_cb), ((wma_handle) as *mut core::ffi::c_void));
                            if ((qdf_status) != ((0 as u32))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Shutdown notifier register failed: %d\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), qdf_status);
                                break '__lbl_err_event_init;
                            }
                            qdf_status = qdf_event_create((((&raw mut (*(wma_handle)).runtime_suspend)) as *mut qdf_evt));
                            if ((qdf_status) != ((0 as u32))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: runtime_suspend event initialization failed\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                break '__lbl_err_event_init;
                            }
                            qdf_status = qdf_event_create((((&raw mut (*(wma_handle)).recovery_event)) as *mut qdf_evt));
                            if ((qdf_status) != ((0 as u32))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: recovery event initialization failed\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                break '__lbl_err_event_init;
                            }
                            qdf_status = qdf_mutex_create((((&raw mut (*(wma_handle)).radio_stats_lock)) as *mut qdf_lock_s), ((b"wma_open\0".as_ptr()) as *const u8), (3953 as i32));
                            if (((0 as u32)) != (qdf_status)) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create radio stats mutex\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                break '__lbl_err_event_init;
                            }
                            qdf_list_create((((&raw mut (*(wma_handle)).wma_hold_req_queue)) as *mut qdf_list_s), (((2 as i32)) as u32));
                            qdf_spinlock_create((((&raw mut (*(wma_handle)).wma_hold_req_q_lock)) as *mut qdf_spinlock), ((b"wma_open\0".as_ptr()) as *const u8), (3961 as i32));
                            qdf_atomic_init((((&raw mut (*(wma_handle)).is_wow_bus_suspended)) as *mut atomic_t));
                            qdf_atomic_init((((&raw mut (*(wma_handle)).sap_num_clients_connected)) as *mut atomic_t));
                            qdf_atomic_init((((&raw mut (*(wma_handle)).go_num_clients_connected)) as *mut atomic_t));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((11 as i32)) as u32), Some(wma_peer_sta_kickout_event_handler), (((2 as i32)) as u8));
                            wma_register_fw_state_events((((*(wma_handle)).wmi_handle) as *mut wmi_unified));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((168 as i32)) as u32), Some(wma_unified_power_debug_stats_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((206 as i32)) as u32), Some(wma_unified_beacon_debug_stats_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((68 as i32)) as u32), Some(wma_link_speed_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((70 as i32)) as u32), Some(wma_unified_bcntx_status_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((103 as i32)) as u32), Some(wma_link_status_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((201 as i32)) as u32), Some(wma_roam_scan_stats_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((210 as i32)) as u32), Some(wma_cold_boot_cal_event_handler), (0 as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((227 as i32)) as u32), Some(wma_oem_event_handler), (0 as u8));
                            wma_register_ll_stats_event_handler(wma_handle);
                            wmi_set_tgt_assert((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (*(cds_cfg)).force_target_assert_enabled);
                            qdf_status = ((dbglog_init((((*(wma_handle)).wmi_handle) as *mut wmi_unified))) as u32);
                            if ((qdf_status) != ((0 as u32))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Firmware Dbglog initialization failed\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                                break '__lbl_err_dbglog_init;
                            }
                            (*(wma_handle)).staMaxLIModDtim = (*(cds_cfg)).sta_maxlimod_dtim;
                            (*(wma_handle)).sta_max_li_mod_dtim_ms = (*(cds_cfg)).sta_maxlimod_dtim_ms;
                            (*(wma_handle)).staModDtim = ucfg_pmo_get_sta_mod_dtim((*(wma_handle)).psoc);
                            (*(wma_handle)).staTelesDtim = ucfg_pmo_get_sta_teles_dtim((*(wma_handle)).psoc);
                            (*(wma_handle)).minTelesDtimlvl = ucfg_pmo_get_sta_min_teles_dtim((*(wma_handle)).psoc);
                            (*(wma_handle)).staDynamicDtim = ucfg_pmo_get_sta_dynamic_dtim((*(wma_handle)).psoc);
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((86 as i32)) as u32), Some(wma_stats_ext_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((108 as i32)) as u32), Some(wma_rssi_breached_event_handler), (((2 as i32)) as u8));
                            __qdf_wake_lock_create((((&raw mut (*(wma_handle)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), ((b"wlan_fw_rsp_wakelock\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8), (((4081 as i32)) as u32));
                            __qdf_runtime_lock_init((((&raw mut (*(wma_handle)).wmi_cmd_rsp_runtime_lock)) as *mut qdf_runtime_lock), ((b"&wma_handle->wmi_cmd_rsp_runtime_lock\0".as_ptr()) as *const u8));
                            __qdf_runtime_lock_init((((&raw mut (*(wma_handle)).sap_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock), ((b"&wma_handle->sap_prevent_runtime_pm_lock\0".as_ptr()) as *const u8));
                            __qdf_runtime_lock_init((((&raw mut (*(wma_handle)).ndp_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock), ((b"&wma_handle->ndp_prevent_runtime_pm_lock\0".as_ptr()) as *const u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((170 as i32)) as u32), Some(wma_peer_assoc_conf_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((237 as i32)) as u32), Some(wma_peer_create_confirm_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((143 as i32)) as u32), Some(wma_peer_delete_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((15 as i32)) as u32), Some(wma_chan_info_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((107 as i32)) as u32), Some(wma_flush_complete_evt_handler), (0 as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((174 as i32)) as u32), Some(wma_rx_aggr_failure_event_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((217 as i32)) as u32), Some(wma_antenna_isolation_event_handler), (((2 as i32)) as u8));
                            (*(wma_handle)).ito_repeat_count = (*(cds_cfg)).ito_repeat_count;
                            if ((ucfg_pmo_get_auto_power_fail_mode((*(wma_handle)).psoc)) == ((((1 as i32)) as u32))) {
                                wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((175 as i32)) as u32), Some(wma_chip_power_save_failure_detected_handler), (0 as u8));
                            }
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((189 as i32)) as u32), Some(wma_pdev_div_info_evt_handler), (0 as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((224 as i32)) as u32), Some(wma_get_ani_level_evt_handler), (0 as u8));
                            wma_register_debug_callback();
                            wifi_pos_register_get_phy_mode_cb((*(wma_handle)).psoc, Some(wma_get_phy_mode_cb));
                            wifi_pos_register_get_fw_phy_mode_for_freq_cb((*(wma_handle)).psoc, Some(wma_get_fw_phy_mode_for_freq_cb));
                            pmo_register_pause_bitmap_notifier((*(wma_handle)).psoc, Some(wma_vdev_update_pause_bitmap));
                            pmo_register_get_pause_bitmap((*(wma_handle)).psoc, Some(wma_vdev_get_pause_bitmap));
                            pmo_register_is_device_in_low_pwr_mode((*(wma_handle)).psoc, Some(wma_vdev_is_device_in_low_pwr_mode));
                            pmo_register_get_dtim_period_callback((*(wma_handle)).psoc, Some(wma_vdev_get_dtim_period));
                            pmo_register_get_beacon_interval_callback((*(wma_handle)).psoc, Some(wma_vdev_get_beacon_interval));
                            wma_register_nan_callbacks(wma_handle);
                            wma_register_pkt_capture_callbacks(wma_handle);
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((16 as i32)) as u32), Some(wma_unified_phyerr_rx_event_handler), (0 as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((185 as i32)) as u32), Some(wma_vdev_obss_detection_info_handler), (((2 as i32)) as u8));
                            wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((186 as i32)) as u32), Some(wma_vdev_bss_color_collision_info_handler), (0 as u8));
                            wma_register_twt_events(wma_handle);
                            wma_register_apf_events(wma_handle);
                            wma_register_md_events(wma_handle);
                            wma_register_wlm_stats_events(wma_handle);
                            wma_register_wlm_latency_level_event(wma_handle);
                            wma_register_mws_coex_events(wma_handle);
                            wma_register_passthru_events(wma_handle);
                            wma_trace_init();
                            wma_set_exclude_selftx_from_cca_busy_time((*(cds_cfg)).exclude_selftx_from_cca_busy, wma_handle);
                            return (0 as u32);
                        } // label: err_dbglog_init
                        qdf_status = qdf_mutex_destroy((((&raw mut (*(wma_handle)).radio_stats_lock)) as *mut qdf_lock_s));
                        if (((0 as u32)) != (qdf_status)) {
                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy radio stats mutex\0".as_ptr()) as *const u8), ((b"wma_open\0".as_ptr()) as *const u8));
                        }
                        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4193 as i32)) as u32));
                        qdf_runtime_lock_deinit((((&raw mut (*(wma_handle)).ndp_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock));
                        qdf_runtime_lock_deinit((((&raw mut (*(wma_handle)).sap_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock));
                        qdf_runtime_lock_deinit((((&raw mut (*(wma_handle)).wmi_cmd_rsp_runtime_lock)) as *mut qdf_runtime_lock));
                        qdf_spinlock_destroy((((&raw mut (*(wma_handle)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
                    } // label: err_event_init
                    wmi_unified_unregister_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((19 as i32)) as u32));
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                            if !(((i) < ((((*(wma_handle)).max_bssid) as i32)))) { break '__kf_loop_2; }
                            wma_vdev_deinit((((((*(wma_handle)).interfaces).wrapping_offset((i) as isize))) as *mut wma_txrx_node));
                        }
                    }
                    __qdf_mem_free((((*(wma_handle)).interfaces) as *mut core::ffi::c_void));
                } // label: err_scn_context
                __qdf_mem_free((((*(((cds_context) as *mut cds_context))).cfg_ctx) as *mut core::ffi::c_void));
                (*(((cds_context) as *mut cds_context))).cfg_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_cfg);
                __qdf_mem_free(wmi_handle);
            } // label: err_wma_handle
            wlan_objmgr_psoc_release_ref(psoc, (((8 as i32)) as u32));
        } // label: err_get_psoc_ref
        target_if_free_psoc_tgt_info(psoc);
        if ((cds_get_conparam()) != ((((5 as i32)) as u32))) {
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).go_d3_wow_wake_lock)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4217 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).sap_d3_wow_wake_lock)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4218 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_wake_lock)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4222 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_auth_req_wl)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4223 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_assoc_req_wl)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4224 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_deauth_rec_wl)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4225 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_disassoc_rec_wl)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4226 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_ap_assoc_lost_wl)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4227 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_auto_shutdown_wl)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4228 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).roam_ho_wl)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4229 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).roam_preauth_wl)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4230 as i32)) as u32));
            __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).probe_req_wps_wl)) as *mut qdf_wake_lock), ((b"wma_open\0".as_ptr()) as *const u8), (((4231 as i32)) as u32));
        }
    } // label: err_free_wma_handle
    cds_free_context((((54 as i32)) as u32), ((wma_handle) as *mut core::ffi::c_void));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return qdf_status;
    0 as u32
}

// source line 4246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pre_start() -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut htc_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        qdf_status = (0 as u32);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
        wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_pre_start\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma_handle).is_null())) {
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        htc_handle = ((lmac_get_htc_hdl((*(wma_handle)).psoc)) as *mut core::ffi::c_void);
        if (!(!(htc_handle).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid htc handle\0".as_ptr()) as *const u8), ((b"wma_pre_start\0".as_ptr()) as *const u8));
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_unified_connect_htc_service((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((htc_handle) as *mut opaque_htc_handle));
        if ((qdf_status) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_connect_htc_service\0".as_ptr()) as *const u8), ((b"wma_pre_start\0".as_ptr()) as *const u8));
            if (!(cds_is_fw_down())) {
                {
                }
            }
            qdf_status = (((5 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_diag_connect_pdev_htc_service((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((htc_handle) as *mut opaque_htc_handle));
        if ((qdf_status) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_diag_connect_pdev_htc_service\0".as_ptr()) as *const u8), ((b"wma_pre_start\0".as_ptr()) as *const u8));
            if (!(cds_is_fw_down())) {
                {
                }
            }
            qdf_status = (((5 as i32)) as u32);
            break '__lbl_end;
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA --> wmi_unified_connect_htc_service - success\0".as_ptr()) as *const u8));
    } // label: end
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return qdf_status;
    0 as u32
}

// source line 4300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_msg_by_priority(mut wma_handle: *mut t_wma_handle, mut msg_type: u16, mut body_ptr: *mut core::ffi::c_void, mut body_val: u32, mut is_high_priority: bool) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    (msg).r#type = msg_type;
    (msg).bodyval = body_val;
    (msg).bodyptr = body_ptr;
    (msg).flush_callback = Some(wma_discard_fw_event);
    status = scheduler_post_msg_by_priority((((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), is_high_priority);
    if (!((((0 as u32)) == (status)))) {
        if !(body_ptr).is_null() {
            __qdf_mem_free(body_ptr);
        }
    }
}

// source line 4320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_msg(mut wma_handle: *mut t_wma_handle, mut msg_type: u16, mut body_ptr: *mut core::ffi::c_void, mut body_val: u32) {
    wma_send_msg_by_priority(wma_handle, msg_type, body_ptr, body_val, ((0 as i32)) != 0);
}

// source line 4327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_msg_high_priority(mut wma_handle: *mut t_wma_handle, mut msg_type: u16, mut body_ptr: *mut core::ffi::c_void, mut body_val: u32) {
    wma_send_msg_by_priority(wma_handle, msg_type, body_ptr, body_val, ((1 as i32)) != 0);
}

// source line 4341
unsafe extern "C" fn wma_set_base_macaddr_indicate(mut wma_handle: *mut t_wma_handle, mut customAddr: *mut [u8; 6]) -> i32 {
    let mut err: i32 = ((wmi_unified_set_base_macaddr_indicate_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((customAddr) as *mut u8))) as i32);
    if (err) != 0 {
        return ((5 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Base MAC Addr: %pM\0".as_ptr()) as *const u8), ((customAddr) as *mut u8));
    return (0 as i32);
}

// source line 4368
unsafe extern "C" fn wma_log_supported_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    if (wmi_unified_log_supported_evt_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), event, len)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4393
unsafe extern "C" fn wma_pdev_set_hw_mode_resp_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_PDEV_SET_HW_MODE_RESP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_SET_HW_MODE_RESP_EVENTID_param_tlvs);
    let mut wmi_event: *mut wmi_pdev_set_hw_mode_response_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_hw_mode_response_event_fixed_param);
    let mut vdev_mac_entry: *mut wmi_pdev_set_hw_mode_response_vdev_mac_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_hw_mode_response_vdev_mac_entry);
    let mut i: u32 = 0 as u32;
    let mut hw_mode_resp: *mut sir_set_hw_mode_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_set_hw_mode_resp);
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut vdev_id: u32 = 0 as u32;
    let mut mac_id: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    '__lbl_fail: {
        wma = ((handle) as *mut t_wma_handle);
        if (__wma_validate_handle(wma, ((b"wma_pdev_set_hw_mode_resp_evt_handler\0".as_ptr()) as *const u8))) != 0 {
            return (29 as i32);
        }
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
        wma_remove_req(wma, (0 as u8), (((6 as i32)) as u8));
        hw_mode_resp = ((__qdf_mem_malloc((44u64), ((b"wma_pdev_set_hw_mode_resp_evt_handler\0".as_ptr()) as *const u8), (((4414 as i32)) as u32))) as *mut sir_set_hw_mode_resp);
        if (!(!(hw_mode_resp).is_null())) {
            return (29 as i32);
        }
        param_buf = ((event) as *mut WMI_PDEV_SET_HW_MODE_RESP_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI_PDEV_SET_HW_MODE_RESP_EVENTID event\0".as_ptr()) as *const u8), ((b"wma_pdev_set_hw_mode_resp_evt_handler\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (((*((*(param_buf)).fixed_param)).num_vdev_mac_entries) >= ((((4 as i32)) as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_vdev_mac_entries crossed max value\0".as_ptr()) as *const u8), ((b"wma_pdev_set_hw_mode_resp_evt_handler\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wmi_event = (*(param_buf)).fixed_param;
        if (((*(wmi_event)).num_vdev_mac_entries) > ((*(param_buf)).num_wmi_pdev_set_hw_mode_response_vdev_mac_mapping)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num_vdev_mac_entries: %d\0".as_ptr()) as *const u8), ((b"wma_pdev_set_hw_mode_resp_evt_handler\0".as_ptr()) as *const u8), (*(wmi_event)).num_vdev_mac_entries);
            break '__lbl_fail;
        }
        (*(hw_mode_resp)).status = (*(wmi_event)).status;
        (*(hw_mode_resp)).cfgd_hw_mode_index = (*(wmi_event)).cfgd_hw_mode_index;
        (*(hw_mode_resp)).num_vdev_mac_entries = (*(wmi_event)).num_vdev_mac_entries;
        (*(wma)).set_hw_mode_resp_status = (*(wmi_event)).status;
        __qdf_trace_noop((((54 as i32)) as u32), ((b"status:%d cfgd_hw_mode_index:%d num_vdev_mac_entries:%d\0".as_ptr()) as *const u8), (*(wmi_event)).status, (*(wmi_event)).cfgd_hw_mode_index, (*(wmi_event)).num_vdev_mac_entries);
        vdev_mac_entry = (*(param_buf)).wmi_pdev_set_hw_mode_response_vdev_mac_mapping;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(wmi_event)).num_vdev_mac_entries))) { break '__kf_loop_1; }
                vdev_id = ((*(vdev_mac_entry).wrapping_offset((i) as isize))).vdev_id;
                pdev_id = ((*(vdev_mac_entry).wrapping_offset((i) as isize))).pdev_id;
                if ((pdev_id) == ((0 as u32))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc level id received for mac id\0".as_ptr()) as *const u8), ((b"wma_pdev_set_hw_mode_resp_evt_handler\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                }
                if ((vdev_id) >= ((((*(wma)).max_bssid) as u32))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is invalid, max_bssid: %d\0".as_ptr()) as *const u8), ((b"wma_pdev_set_hw_mode_resp_evt_handler\0".as_ptr()) as *const u8), vdev_id, (((*(wma)).max_bssid) as i32));
                    break '__lbl_fail;
                }
                mac_id = ((((*(vdev_mac_entry).wrapping_offset((i) as isize))).pdev_id).wrapping_sub((((1 as i32)) as u32)));
                __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id:%d mac_id:%d\0".as_ptr()) as *const u8), vdev_id, mac_id);
                ((*((((&raw mut (*(hw_mode_resp)).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map)).wrapping_offset((i) as isize))).vdev_id = vdev_id;
                ((*((((&raw mut (*(hw_mode_resp)).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map)).wrapping_offset((i) as isize))).mac_id = mac_id;
                wma_update_intf_hw_mode_params(vdev_id, mac_id, (*(wmi_event)).cfgd_hw_mode_index);
            }
        }
        if (((*(hw_mode_resp)).status) == ((0 as u32))) {
            if (((((65535 as i32)) as u32)) == ((*(wma)).new_hw_mode_index)) {
                (*(wma)).new_hw_mode_index = (*(wmi_event)).cfgd_hw_mode_index;
            } else {
                (*(wma)).old_hw_mode_index = (*(wma)).new_hw_mode_index;
                (*(wma)).new_hw_mode_index = (*(wmi_event)).cfgd_hw_mode_index;
            }
            policy_mgr_update_hw_mode_index((*(wma)).psoc, (*(wmi_event)).cfgd_hw_mode_index);
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Updated: old_hw_mode_index:%d new_hw_mode_index:%d\0".as_ptr()) as *const u8), (*(wma)).old_hw_mode_index, (*(wma)).new_hw_mode_index);
        wma_send_msg(wma, (((4458 as i32)) as u16), ((hw_mode_resp) as *mut core::ffi::c_void), (0 as u32));
        return (0 as i32);
    } // label: fail
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending fail response to LIM\0".as_ptr()) as *const u8), ((b"wma_pdev_set_hw_mode_resp_evt_handler\0".as_ptr()) as *const u8));
    (*(hw_mode_resp)).status = (((2 as i32)) as u32);
    (*(hw_mode_resp)).cfgd_hw_mode_index = (0 as u32);
    (*(hw_mode_resp)).num_vdev_mac_entries = (0 as u32);
    wma_send_msg(wma, (((4458 as i32)) as u16), ((hw_mode_resp) as *mut core::ffi::c_void), (0 as u32));
    return (16 as i32);
    0 as i32
}

// source line 4524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_pdev_hw_mode_trans_ind(mut handle: *mut core::ffi::c_void, mut fixed_param: *mut wmi_pdev_hw_mode_transition_event_fixed_param, mut vdev_mac_entry: *mut wmi_pdev_set_hw_mode_response_vdev_mac_entry, mut hw_mode_trans_ind: *mut cm_hw_mode_trans_ind) {
    let mut i: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut vdev_id: u32 = 0 as u32;
    let mut mac_id: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    '__lbl_update_hw_mode: {
        wma = ((handle) as *mut t_wma_handle);
        if (((*(fixed_param)).num_vdev_mac_entries) > ((((4 as i32)) as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of Vdev mac entries %d exceeded max vdev supported %d\0".as_ptr()) as *const u8), ((b"wma_process_pdev_hw_mode_trans_ind\0".as_ptr()) as *const u8), (*(fixed_param)).num_vdev_mac_entries, (4 as i32));
            return;
        }
        (*(hw_mode_trans_ind)).old_hw_mode_index = (*(fixed_param)).old_hw_mode_index;
        (*(hw_mode_trans_ind)).new_hw_mode_index = (*(fixed_param)).new_hw_mode_index;
        (*(hw_mode_trans_ind)).num_vdev_mac_entries = (*(fixed_param)).num_vdev_mac_entries;
        if (!(!(vdev_mac_entry).is_null())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"null vdev_mac_entry\0".as_ptr()) as *const u8));
            break '__lbl_update_hw_mode;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(fixed_param)).num_vdev_mac_entries))) { break '__kf_loop_1; }
                vdev_id = ((*(vdev_mac_entry).wrapping_offset((i) as isize))).vdev_id;
                pdev_id = ((*(vdev_mac_entry).wrapping_offset((i) as isize))).pdev_id;
                if ((pdev_id) == ((0 as u32))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc level id received for mac id\0".as_ptr()) as *const u8), ((b"wma_process_pdev_hw_mode_trans_ind\0".as_ptr()) as *const u8));
                    return;
                }
                if ((vdev_id) >= ((((*(wma)).max_bssid) as u32))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is invalid, max_bssid: %d\0".as_ptr()) as *const u8), ((b"wma_process_pdev_hw_mode_trans_ind\0".as_ptr()) as *const u8), vdev_id, (((*(wma)).max_bssid) as i32));
                    return;
                }
                mac_id = ((((*(vdev_mac_entry).wrapping_offset((i) as isize))).pdev_id).wrapping_sub((((1 as i32)) as u32)));
                ((*((((&raw mut (*(hw_mode_trans_ind)).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map)).wrapping_offset((i) as isize))).vdev_id = vdev_id;
                ((*((((&raw mut (*(hw_mode_trans_ind)).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map)).wrapping_offset((i) as isize))).mac_id = mac_id;
                wma_update_intf_hw_mode_params(vdev_id, mac_id, (*(fixed_param)).new_hw_mode_index);
            }
        }
    } // label: update_hw_mode
    (*(wma)).old_hw_mode_index = (*(fixed_param)).old_hw_mode_index;
    (*(wma)).new_hw_mode_index = (*(fixed_param)).new_hw_mode_index;
    policy_mgr_update_new_hw_mode_index((*(wma)).psoc, (*(fixed_param)).new_hw_mode_index);
    policy_mgr_update_old_hw_mode_index((*(wma)).psoc, (*(fixed_param)).old_hw_mode_index);
}

// source line 4581
unsafe extern "C" fn wma_process_mac_freq_mapping(mut hw_mode_trans_ind: *mut cm_hw_mode_trans_ind, mut param_buf: *mut WMI_PDEV_HW_MODE_TRANSITION_EVENTID_param_tlvs) {
    let mut i: u32 = 0 as u32;
    let mut num_mac_freq: u32 = 0 as u32;
    let mut mac_freq: *mut wmi_pdev_band_to_mac = (*(param_buf)).mac_freq_mapping;
    num_mac_freq = (*(param_buf)).num_mac_freq_mapping;
    if (!(!(mac_freq).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"mac_freq Null\0".as_ptr()) as *const u8));
        return;
    }
    if (((!((num_mac_freq) != 0))) || (((num_mac_freq) > ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"num mac freq invalid %d\0".as_ptr()) as *const u8), num_mac_freq);
        return;
    }
    (*(hw_mode_trans_ind)).num_freq_map = num_mac_freq;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mac_freq))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map)).wrapping_offset((i) as isize))).mac_id = ((((*(mac_freq).wrapping_offset((i) as isize))).pdev_id).wrapping_sub((((1 as i32)) as u32)));
            ((*((((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map)).wrapping_offset((i) as isize))).start_freq = ((*(mac_freq).wrapping_offset((i) as isize))).start_freq;
            ((*((((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map)).wrapping_offset((i) as isize))).end_freq = ((*(mac_freq).wrapping_offset((i) as isize))).end_freq;
        }
    }
}

// source line 4624
unsafe extern "C" fn wma_pdev_hw_mode_transition_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_PDEV_HW_MODE_TRANSITION_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_HW_MODE_TRANSITION_EVENTID_param_tlvs);
    let mut wmi_event: *mut wmi_pdev_hw_mode_transition_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_hw_mode_transition_event_fixed_param);
    let mut vdev_mac_entry: *mut wmi_pdev_set_hw_mode_response_vdev_mac_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_hw_mode_response_vdev_mac_entry);
    let mut hw_mode_trans_ind: *mut cm_hw_mode_trans_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_hw_mode_trans_ind);
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    if (__wma_validate_handle(wma, ((b"wma_pdev_hw_mode_transition_evt_handler\0".as_ptr()) as *const u8))) != 0 {
        return (29 as i32);
    }
    param_buf = ((event) as *mut WMI_PDEV_HW_MODE_TRANSITION_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI_PDEV_HW_MODE_TRANSITION_EVENTID event\0".as_ptr()) as *const u8), ((b"wma_pdev_hw_mode_transition_evt_handler\0".as_ptr()) as *const u8));
        return (16 as i32);
    }
    if (((*((*(param_buf)).fixed_param)).num_vdev_mac_entries) > ((((4 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_vdev_mac_entries: %d crossed max value: %d\0".as_ptr()) as *const u8), ((b"wma_pdev_hw_mode_transition_evt_handler\0".as_ptr()) as *const u8), (*((*(param_buf)).fixed_param)).num_vdev_mac_entries, (4 as i32));
        return (16 as i32);
    }
    hw_mode_trans_ind = ((__qdf_mem_malloc((84u64), ((b"wma_pdev_hw_mode_transition_evt_handler\0".as_ptr()) as *const u8), (((4653 as i32)) as u32))) as *mut cm_hw_mode_trans_ind);
    if (!(!(hw_mode_trans_ind).is_null())) {
        return (2 as i32);
    }
    wmi_event = (*(param_buf)).fixed_param;
    vdev_mac_entry = (*(param_buf)).wmi_pdev_set_hw_mode_response_vdev_mac_mapping;
    if (((*(wmi_event)).num_vdev_mac_entries) > ((*(param_buf)).num_wmi_pdev_set_hw_mode_response_vdev_mac_mapping)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num_vdev_mac_entries: %d\0".as_ptr()) as *const u8), ((b"wma_pdev_hw_mode_transition_evt_handler\0".as_ptr()) as *const u8), (*(wmi_event)).num_vdev_mac_entries);
        __qdf_mem_free(((hw_mode_trans_ind) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    wma_process_pdev_hw_mode_trans_ind(((wma) as *mut core::ffi::c_void), wmi_event, vdev_mac_entry, hw_mode_trans_ind);
    wma_process_mac_freq_mapping(hw_mode_trans_ind, param_buf);
    if policy_mgr_is_hwmode_offload_enabled((*(wma)).psoc) {
        policy_mgr_hw_mode_transition_cb((*(hw_mode_trans_ind)).old_hw_mode_index, (*(hw_mode_trans_ind)).new_hw_mode_index, (*(hw_mode_trans_ind)).num_vdev_mac_entries, (((&raw mut (*(hw_mode_trans_ind)).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map), (*(hw_mode_trans_ind)).num_freq_map, (((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map), (*(wma)).psoc);
        __qdf_mem_free(((hw_mode_trans_ind) as *mut core::ffi::c_void));
    } else {
        let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        let mut status: u32 = 0 as u32;
        __qdf_trace_noop((((54 as i32)) as u32), ((b"post eWNI_SME_HW_MODE_TRANS_IND\0".as_ptr()) as *const u8));
        (sme_msg).r#type = (((5227 as i32)) as u16);
        (sme_msg).bodyptr = ((hw_mode_trans_ind) as *mut core::ffi::c_void);
        (sme_msg).flush_callback = Some(wma_discard_fw_event);
        status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (4693 as i32), ((b"wma_pdev_hw_mode_transition_evt_handler\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((hw_mode_trans_ind) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 4715
unsafe extern "C" fn wma_pdev_set_dual_mode_config_resp_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_PDEV_SET_MAC_CONFIG_RESP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_SET_MAC_CONFIG_RESP_EVENTID_param_tlvs);
    let mut wmi_event: *mut wmi_pdev_set_mac_config_response_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_mac_config_response_event_fixed_param);
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut dual_mac_cfg_resp: *mut sir_dual_mac_config_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_dual_mac_config_resp);
    '__lbl_fail: {
        wma = ((handle) as *mut t_wma_handle);
        if (__wma_validate_handle(wma, ((b"wma_pdev_set_dual_mode_config_resp_evt_handler\0".as_ptr()) as *const u8))) != 0 {
            return (29 as i32);
        }
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
        wma_remove_req(wma, (0 as u8), (((7 as i32)) as u8));
        dual_mac_cfg_resp = ((__qdf_mem_malloc((4u64), ((b"wma_pdev_set_dual_mode_config_resp_evt_handler\0".as_ptr()) as *const u8), (((4733 as i32)) as u32))) as *mut sir_dual_mac_config_resp);
        if (!(!(dual_mac_cfg_resp).is_null())) {
            return (29 as i32);
        }
        param_buf = ((event) as *mut WMI_PDEV_SET_MAC_CONFIG_RESP_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event\0".as_ptr()) as *const u8), ((b"wma_pdev_set_dual_mode_config_resp_evt_handler\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wmi_event = (*(param_buf)).fixed_param;
        __qdf_trace_noop((((54 as i32)) as u32), ((b"status: %d\0".as_ptr()) as *const u8), (*(wmi_event)).status);
        (*(dual_mac_cfg_resp)).status = (*(wmi_event)).status;
        if (((0 as u32)) == ((*(dual_mac_cfg_resp)).status)) {
            policy_mgr_update_dbs_scan_config((*(wma)).psoc);
            policy_mgr_update_dbs_fw_config((*(wma)).psoc);
        }
        wma_send_msg(wma, (((4283 as i32)) as u16), ((dual_mac_cfg_resp) as *mut core::ffi::c_void), (0 as u32));
        return (0 as i32);
    } // label: fail
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending fail response to LIM\0".as_ptr()) as *const u8), ((b"wma_pdev_set_dual_mode_config_resp_evt_handler\0".as_ptr()) as *const u8));
    (*(dual_mac_cfg_resp)).status = (((2 as i32)) as u32);
    wma_send_msg(wma, (((4283 as i32)) as u16), ((dual_mac_cfg_resp) as *mut core::ffi::c_void), (0 as u32));
    return (16 as i32);
    0 as i32
}

// source line 4773
unsafe extern "C" fn wma_register_spectral_cmds(mut wma_handle: *mut t_wma_handle) {
    let mut cmd_ops: spectral_wmi_ops = core::mem::zeroed::<spectral_wmi_ops>();
    (cmd_ops).wmi_spectral_configure_cmd_send = Some(wmi_unified_vdev_spectral_configure_cmd_send);
    (cmd_ops).wmi_spectral_enable_cmd_send = Some(wmi_unified_vdev_spectral_enable_cmd_send);
    wlan_register_spectral_wmi_ops((*(wma_handle)).psoc, (((&raw mut (cmd_ops))) as *mut spectral_wmi_ops));
}

// source line 4794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_start() -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    '__lbl_end: {
        qdf_status = (0 as u32);
        mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
        wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_start\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma_handle).is_null())) {
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc((*(wma_handle)).psoc);
        if (__wmi_validate_handle(wmi_handle, ((b"wma_start\0".as_ptr()) as *const u8))) != 0 {
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_start\0".as_ptr()) as *const u8))) as *mut mac_context);
        if (!(!(mac).is_null())) {
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((30 as i32)) as u32), Some(wma_wow_wakeup_host_event), (((1 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register wow wakeup host event handler\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        if wma_d0_wow_is_supported() {
            qdf_status = wmi_unified_register_event_handler(wmi_handle, (((84 as i32)) as u32), Some(wma_d0_wow_disable_ack_event), (((1 as i32)) as u8));
            if (((0 as u32)) != (qdf_status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register d0wow disable ack event handler\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
                qdf_status = (((16 as i32)) as u32);
                break '__lbl_end;
            }
        }
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((83 as i32)) as u32), Some(wma_pdev_resume_event_handler), (((1 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register PDEV resume event handler\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"MCC TX Pause Event Handler register\0".as_ptr()) as *const u8));
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((59 as i32)) as u32), Some(wma_mcc_vdev_tx_pause_evt_handler), (((1 as i32)) as u8));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Registering SAR2 response handler\0".as_ptr()) as *const u8));
        qdf_status = wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((203 as i32)) as u32), Some(wma_sar_rsp_evt_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register sar response event cb\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((99 as i32)) as u32), Some(wma_thermal_mgmt_evt_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register thermal mitigation event cb\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wma_ocb_register_callbacks(wma_handle);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register OCB callbacks\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = (0 as u32);
        if ((cds_get_conparam()) == ((((5 as i32)) as u32))) {
            break '__lbl_end;
        }
        qdf_status = wma_tx_attach(wma_handle);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register tx management\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        qdf_status = qdf_mc_timer_init((((&raw mut (*(wma_handle)).log_completion_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(wma_log_completion_timeout), ((wma_handle) as *mut core::ffi::c_void));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize log completion timeout\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        qdf_status = wma_fips_register_event_handlers(((wma_handle) as *mut core::ffi::c_void));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register FIPS event handler\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wma_sar_register_event_handlers(((wma_handle) as *mut core::ffi::c_void));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register SAR event handlers\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((53 as i32)) as u32), Some(wma_pdev_temperature_evt_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register get_temperature event cb\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((65 as i32)) as u32), Some(wma_vdev_tsf_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register tsf callback\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((177 as i32)) as u32), Some(wma_pdev_set_hw_mode_resp_evt_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register set hw mode resp event cb\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((178 as i32)) as u32), Some(wma_pdev_hw_mode_transition_evt_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register hw mode transition event cb\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((179 as i32)) as u32), Some(wma_pdev_set_dual_mode_config_resp_evt_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register hw mode transition event cb\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_status = wmi_unified_register_event_handler(wmi_handle, (((180 as i32)) as u32), Some(wma_wlan_bt_activity_evt_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register coex bt activity event handler\0".as_ptr()) as *const u8), ((b"wma_start\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        wma_register_spectral_cmds(wma_handle);
    } // label: end
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return qdf_status;
    0 as u32
}

// source line 5013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_stop() -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut qdf_status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        qdf_status = (0 as u32);
        mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
        wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_stop\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
        if (!(!(wma_handle).is_null())) {
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_stop\0".as_ptr()) as *const u8))) as *mut mac_context);
        if (!(!(mac).is_null())) {
            break '__lbl_end;
        }
        if ((cds_get_conparam()) == ((((5 as i32)) as u32))) {
            qdf_status = (0 as u32);
            break '__lbl_end;
        }
        if !((*(wma_handle)).ack_work_ctx).is_null() {
            cds_flush_work((((((&raw mut (*((*(wma_handle)).ack_work_ctx)).ack_cmp_work)) as *mut __qdf_work_t)) as *mut core::ffi::c_void));
            if !((*((*(wma_handle)).ack_work_ctx)).frame).is_null() {
                qdf_nbuf_free((*((*(wma_handle)).ack_work_ctx)).frame);
            }
            __qdf_mem_free((((*(wma_handle)).ack_work_ctx) as *mut core::ffi::c_void));
            (*(wma_handle)).ack_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_tx_ack_work_ctx);
        }
        qdf_status = qdf_mc_timer_destroy((((&raw mut (*(wma_handle)).log_completion_timer)) as *mut qdf_mc_timer_s));
        if ((qdf_status) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy the log completion timer\0".as_ptr()) as *const u8), ((b"wma_stop\0".as_ptr()) as *const u8));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(wma_handle)).max_bssid) as i32)))) { break '__kf_loop_1; }
                vdev = ((*((*(wma_handle)).interfaces).wrapping_offset((i) as isize))).vdev;
                if (!(!(vdev).is_null())) {
                    continue '__kf_loop_1;
                }
                if wma_is_vdev_up(((i) as u8)) {
                    cdp_fc_vdev_flush(((__cds_get_context((((71 as i32)) as u32), ((b"wma_stop\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), ((i) as u8));
                }
            }
        }
        qdf_status = wma_tx_detach(wma_handle);
        if ((qdf_status) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister tx management\0".as_ptr()) as *const u8), ((b"wma_stop\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
    } // label: end
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return qdf_status;
    0 as u32
}

// source line 5082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_wmi_service_close() -> u32 {
    let mut cds_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut i: u8 = 0 as u8;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    cds_ctx = cds_get_global_context();
    if (!(!(cds_ctx).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid CDS context\0".as_ptr()) as *const u8), ((b"wma_wmi_service_close\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_wmi_service_close\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_wmi_service_close\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"calling wmi_unified_detach\0".as_ptr()) as *const u8));
    wmi_unified_detach(wmi_handle);
    (*(wma_handle)).wmi_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(wma_handle)).max_bssid) as i32)))) { break '__kf_loop_1; }
            wma_vdev_deinit((((((*(wma_handle)).interfaces).wrapping_offset((i) as isize))) as *mut wma_txrx_node));
        }
    }
    __qdf_mem_free((((*(wma_handle)).interfaces) as *mut core::ffi::c_void));
    cds_free_context((((54 as i32)) as u32), ((wma_handle) as *mut core::ffi::c_void));
    if !((*(((cds_ctx) as *mut cds_context))).cfg_ctx).is_null() {
        __qdf_mem_free((((*(((cds_ctx) as *mut cds_context))).cfg_ctx) as *mut core::ffi::c_void));
    }
    (*(((cds_ctx) as *mut cds_context))).cfg_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_cfg);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 5134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_wmi_work_close() -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_wmi_work_close\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_wmi_work_close\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"calling wmi_unified_remove_work\0".as_ptr()) as *const u8));
    wmi_unified_remove_work(wmi_handle);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 5163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_close() -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut qdf_status: u32 = (0 as u32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_close\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_close\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    if (!(wlan_pmo_no_op_on_page_fault((*(wma_handle)).psoc))) {
        wma_deinit_pagefault_wakeup_history(wma_handle);
    }
    qdf_atomic_set((((&raw mut (*(wma_handle)).sap_num_clients_connected)) as *mut atomic_t), (0 as i32));
    qdf_atomic_set((((&raw mut (*(wma_handle)).go_num_clients_connected)) as *mut atomic_t), (0 as i32));
    if ((cds_get_conparam()) != ((((5 as i32)) as u32))) {
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).go_d3_wow_wake_lock)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5187 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).sap_d3_wow_wake_lock)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5188 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_wake_lock)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5192 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_auth_req_wl)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5193 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_assoc_req_wl)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5194 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_deauth_rec_wl)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5195 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_disassoc_rec_wl)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5196 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_ap_assoc_lost_wl)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5197 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wow_auto_shutdown_wl)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5198 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).roam_ho_wl)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5199 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).roam_preauth_wl)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5200 as i32)) as u32));
        __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).probe_req_wps_wl)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5201 as i32)) as u32));
    }
    qdf_status = ((dbglog_deinit(wmi_handle)) as u32);
    if ((qdf_status) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_deinit failed\0".as_ptr()) as *const u8), ((b"wma_close\0".as_ptr()) as *const u8));
    }
    qdf_status = qdf_mc_timer_destroy((((&raw mut (*(wma_handle)).service_ready_ext_timer)) as *mut qdf_mc_timer_s));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy service ready ext event timer\0".as_ptr()) as *const u8), ((b"wma_close\0".as_ptr()) as *const u8));
    }
    qdf_event_destroy((((&raw mut (*(wma_handle)).target_suspend)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(wma_handle)).runtime_suspend)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(wma_handle)).recovery_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(wma_handle)).tx_frm_download_comp_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(wma_handle)).tx_queue_empty_event)) as *mut qdf_evt));
    wma_cleanup_hold_req(wma_handle);
    __qdf_wake_lock_destroy((((&raw mut (*(wma_handle)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), ((b"wma_close\0".as_ptr()) as *const u8), (((5219 as i32)) as u32));
    qdf_runtime_lock_deinit((((&raw mut (*(wma_handle)).ndp_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock));
    qdf_runtime_lock_deinit((((&raw mut (*(wma_handle)).sap_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock));
    qdf_runtime_lock_deinit((((&raw mut (*(wma_handle)).wmi_cmd_rsp_runtime_lock)) as *mut qdf_runtime_lock));
    qdf_spinlock_destroy((((&raw mut (*(wma_handle)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
    if !((*(wma_handle)).pGetRssiReq).is_null() {
        __qdf_mem_free((*(wma_handle)).pGetRssiReq);
        (*(wma_handle)).pGetRssiReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    wma_unified_radio_tx_mem_free(((wma_handle) as *mut core::ffi::c_void));
    qdf_status = qdf_mutex_destroy((((&raw mut (*(wma_handle)).radio_stats_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy radio stats mutex\0".as_ptr()) as *const u8), ((b"wma_close\0".as_ptr()) as *const u8));
    }
    if !((*(wma_handle)).pdev).is_null() {
        wlan_objmgr_pdev_release_ref((*(wma_handle)).pdev, (((8 as i32)) as u32));
        (*(wma_handle)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    pmo_unregister_get_beacon_interval_callback((*(wma_handle)).psoc);
    pmo_unregister_get_dtim_period_callback((*(wma_handle)).psoc);
    pmo_unregister_is_device_in_low_pwr_mode((*(wma_handle)).psoc);
    pmo_unregister_get_pause_bitmap((*(wma_handle)).psoc);
    pmo_unregister_pause_bitmap_notifier((*(wma_handle)).psoc);
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    init_deinit_free_num_units((*(wma_handle)).psoc, tgt_psoc_info);
    target_if_free_psoc_tgt_info((*(wma_handle)).psoc);
    wlan_objmgr_psoc_release_ref((*(wma_handle)).psoc, (((8 as i32)) as u32));
    (*(wma_handle)).psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 5266
unsafe extern "C" fn wma_update_fw_config(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) {
    let mut cfg: *mut target_resource_config = (((&raw mut ((*(tgt_hdl)).info).wlan_res_cfg)) as *mut target_resource_config);
    (*(cfg)).max_frag_entries = (((if (((2 as i32)) < (target_if_get_max_frag_entry(tgt_hdl))) { (2 as i32) } else { target_if_get_max_frag_entry(tgt_hdl) })) as u32);
    target_if_set_max_frag_entry(tgt_hdl, (((*(cfg)).max_frag_entries) as i32));
    if ((cds_get_conparam()) == ((((5 as i32)) as u32))) {
        (*(cfg)).num_wow_filters = (0 as u32);
    } else {
        (*(cfg)).num_wow_filters = ((ucfg_pmo_get_num_wow_filters(psoc)) as u32);
    }
    (*(cfg)).apf_instruction_size = ucfg_pmo_get_apf_instruction_size(psoc);
    (*(cfg)).num_packet_filters = ucfg_pmo_get_num_packet_filters(psoc);
}

// source line 5301
unsafe extern "C" fn wma_set_tx_partition_base(mut value: u32) {
}

// source line 5315
#[inline(always)]
unsafe extern "C" fn wma_get_igmp_offload_enable(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).igmp_offload_enable = wmi_service_enabled(wmi_handle, (((240 as i32)) as u32));
}

// source line 5339
#[inline(always)]
unsafe extern "C" fn wma_get_tdls_wideband_support(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).en_tdls_wideband_support = wmi_service_enabled(wmi_handle, (((280 as i32)) as u32));
}

// source line 5357
#[inline(always)]
unsafe extern "C" fn wma_get_tdls_mlo_support(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).en_tdls_mlo_support = wmi_service_enabled(wmi_handle, (((243 as i32)) as u32));
}

// source line 5366
#[inline(always)]
unsafe extern "C" fn wma_get_n_link_mlo_support(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).en_n_link_mlo_support = wmi_service_enabled(wmi_handle, (((296 as i32)) as u32));
}

// source line 5397
#[inline(always)]
unsafe extern "C" fn wma_get_tdls_ax_support(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).en_tdls_11ax_support = wmi_service_enabled(wmi_handle, (((242 as i32)) as u32));
}

// source line 5406
#[inline(always)]
unsafe extern "C" fn wma_get_tdls_6g_support(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).en_tdls_6g_support = wmi_service_enabled(wmi_handle, (((279 as i32)) as u32));
}

// source line 5455
#[inline(always)]
unsafe extern "C" fn wma_get_dynamic_vdev_macaddr_support(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).dynamic_vdev_macaddr_support = wmi_service_enabled(wmi_handle, (((262 as i32)) as u32));
}

// source line 5480
#[inline(always)]
unsafe extern "C" fn wma_get_mlo_tid_to_link_mapping_support(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).en_mlo_tid_to_link_support = wmi_service_enabled(wmi_handle, (((299 as i32)) as u32));
}

// source line 5503
unsafe extern "C" fn wma_nan_set_pairing_feature() {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_nan_set_pairing_feature\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(wma_handle).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma handle is null\0".as_ptr()) as *const u8), ((b"wma_nan_set_pairing_feature\0".as_ptr()) as *const u8));
        return;
    }
    psoc = (*(wma_handle)).psoc;
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_hdl is null\0".as_ptr()) as *const u8), ((b"wma_nan_set_pairing_feature\0".as_ptr()) as *const u8));
        return;
    }
    if ((((*(tgt_hdl)).info).service_ext2_param).max_nan_pairing_sessions) != 0 {
        wma_set_fw_wlan_feat_caps((((15 as i32)) as u32));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Secure NAN is enabled\0".as_ptr()) as *const u8));
    }
}

// source line 5540
#[inline(always)]
unsafe extern "C" fn wma_get_passthru_support(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
}

// source line 5553
#[inline(always)]
unsafe extern "C" fn wma_update_target_services(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    (*(cfg)).sta_power_save = ((wmi_service_enabled(wmi_handle, (((4 as i32)) as u32))) as u32);
    (*(cfg)).uapsd = wmi_service_enabled(wmi_handle, (((6 as i32)) as u32));
    (*(cfg)).ap_dfs = ((wmi_service_enabled(wmi_handle, (((7 as i32)) as u32))) as u32);
    (*(cfg)).en_11ac = ((wmi_service_enabled(wmi_handle, (((8 as i32)) as u32))) as u32);
    if ((*(cfg)).en_11ac) != 0 {
        { let __old = g_fw_wlan_feat_caps; let __nv = (__old | ((((4 as i32)) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
    }
    { let __old = g_fw_wlan_feat_caps; let __nv = (__old | ((((268435456 as i32)) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
    { let __old = g_fw_wlan_feat_caps; let __nv = (__old | ((((4194304 as i32)) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
    (*(cfg)).arp_offload = ((wmi_service_enabled(wmi_handle, (((46 as i32)) as u32))) as u32);
    (*(cfg)).early_rx = ((wmi_service_enabled(wmi_handle, (((33 as i32)) as u32))) as u32);
    (*(cfg)).is_fw_therm_throt_supp = wmi_service_enabled(wmi_handle, (((35 as i32)) as u32));
    if wmi_service_enabled(wmi_handle, (((47 as i32)) as u32)) {
        (*(cfg)).pno_offload = ((1 as i32)) != 0;
        { let __old = g_fw_wlan_feat_caps; let __nv = (__old | ((((1024 as i32)) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
    }
    (*(cfg)).lte_coex_ant_share = ((wmi_service_enabled(wmi_handle, (((58 as i32)) as u32))) as u32);
    if wmi_service_enabled(wmi_handle, (((52 as i32)) as u32)) {
        (*(cfg)).en_tdls = ((1 as i32)) != 0;
        { let __old = g_fw_wlan_feat_caps; let __nv = (__old | ((((64 as i32)) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
    }
    if wmi_service_enabled(wmi_handle, (((71 as i32)) as u32)) {
        (*(cfg)).en_tdls_offchan = ((1 as i32)) != 0;
        { let __old = g_fw_wlan_feat_caps; let __nv = (__old | ((((1073741824 as i32)) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
    }
    (*(cfg)).en_tdls_uapsd_buf_sta = wmi_service_enabled(wmi_handle, (((72 as i32)) as u32));
    (*(cfg)).en_tdls_uapsd_sleep_sta = wmi_service_enabled(wmi_handle, (((73 as i32)) as u32));
    if wmi_service_enabled(wmi_handle, (0 as u32)) {
        (*(cfg)).beacon_offload = ((1 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((106 as i32)) as u32)) {
        (*(cfg)).pmf_offload = ((1 as i32)) != 0;
    }
    (*(cfg)).en_roam_offload = wmi_service_enabled(wmi_handle, (((79 as i32)) as u32));
    if wmi_service_enabled(wmi_handle, (((67 as i32)) as u32)) {
        { let __old = g_fw_wlan_feat_caps; let __nv = (__old | ((((2048 as i32)) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
    }
    wma_nan_set_pairing_feature();
    if wmi_service_enabled(wmi_handle, (((12 as i32)) as u32)) {
        { let __old = g_fw_wlan_feat_caps; let __nv = (__old | ((((4096 as i32)) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
    }
    if wmi_service_enabled(wmi_handle, (((126 as i32)) as u32)) {
        wma_set_tx_partition_base((((8192 as i32)) as u32));
    } else {
        wma_set_tx_partition_base((((3000 as i32)) as u32));
    }
    wma_he_update_tgt_services(wmi_handle, cfg);
    wma_eht_update_tgt_services(wmi_handle, cfg);
    (*(cfg)).get_peer_info_enabled = wmi_service_enabled(wmi_handle, (((130 as i32)) as u32));
    if wmi_service_enabled(wmi_handle, (((144 as i32)) as u32)) {
        (*(cfg)).is_fils_roaming_supported = ((1 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((145 as i32)) as u32)) {
        (*(cfg)).is_fw_mawc_capable = ((1 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((147 as i32)) as u32)) {
        (*(cfg)).is_11k_offload_supported = ((1 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((154 as i32)) as u32)) {
        (*(cfg)).twt_requestor = ((1 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((155 as i32)) as u32)) {
        (*(cfg)).twt_responder = ((1 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((70 as i32)) as u32)) {
        (*(cfg)).obss_scan_offload = ((1 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((163 as i32)) as u32)) {
        (*(cfg)).bcn_reception_stats = ((1 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((164 as i32)) as u32)) {
        { let __old = g_fw_wlan_feat_caps; let __nv = (__old | (((((-2147483648i128) as i32)) as u32))); g_fw_wlan_feat_caps = __nv; __nv };
    }
    if wmi_service_enabled(wmi_handle, (((199 as i32)) as u32)) {
        (*(cfg)).is_roam_scan_ch_to_host = ((1 as i32)) != 0;
    }
    (*(cfg)).ll_stats_per_chan_rx_tx_time = wmi_service_enabled(wmi_handle, (((215 as i32)) as u32));
    wma_get_service_cap_club_get_sta_in_ll_stats_req(wmi_handle, cfg);
    wma_get_igmp_offload_enable(wmi_handle, cfg);
    wma_get_tdls_ax_support(wmi_handle, cfg);
    wma_get_tdls_mlo_support(wmi_handle, cfg);
    wma_get_tdls_6g_support(wmi_handle, cfg);
    wma_get_tdls_wideband_support(wmi_handle, cfg);
    wma_get_dynamic_vdev_macaddr_support(wmi_handle, cfg);
    wma_get_service_cap_per_link_mlo_stats(wmi_handle, cfg);
    wma_get_n_link_mlo_support(wmi_handle, cfg);
    wma_get_mlo_tid_to_link_mapping_support(wmi_handle, cfg);
    wma_get_passthru_support(wmi_handle, cfg);
}

// source line 5708
#[inline(always)]
unsafe extern "C" fn wma_update_target_ht_cap(mut tgt_hdl: *mut target_psoc_info, mut cfg: *mut wma_tgt_ht_cap) {
    let mut ht_cap_info: i32 = target_if_get_ht_cap_info(tgt_hdl);
    (*(cfg)).ht_rx_stbc = (!((!((((ht_cap_info) & ((48 as i32)))) != 0))));
    (*(cfg)).ht_tx_stbc = (!((!((((ht_cap_info) & ((8 as i32)))) != 0))));
    (*(cfg)).mpdu_density = ((((ht_cap_info) & ((1792 as i32)))) as u32);
    (*(cfg)).ht_rx_ldpc = (!((!((((ht_cap_info) & ((64 as i32)))) != 0))));
    (*(cfg)).ht_sgi_20 = (!((!((((ht_cap_info) & ((2 as i32)))) != 0))));
    (*(cfg)).ht_sgi_40 = (!((!((((ht_cap_info) & ((2048 as i32)))) != 0))));
    (*(cfg)).dynamic_smps = (!((!((((ht_cap_info) & ((4 as i32)))) != 0))));
    (*(cfg)).num_rf_chains = ((target_if_get_num_rf_chains(tgt_hdl)) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"ht_cap_info - %x ht_rx_stbc - %d, ht_tx_stbc - %d\nmpdu_density - %d ht_rx_ldpc - %d ht_sgi_20 - %d\nht_sgi_40 - %d num_rf_chains - %d dynamic_smps - %d\0".as_ptr()) as *const u8), ht_cap_info, (((*(cfg)).ht_rx_stbc) as i32), (((*(cfg)).ht_tx_stbc) as i32), (*(cfg)).mpdu_density, (((*(cfg)).ht_rx_ldpc) as i32), (((*(cfg)).ht_sgi_20) as i32), (((*(cfg)).ht_sgi_40) as i32), (*(cfg)).num_rf_chains, (((*(cfg)).dynamic_smps) as i32));
}

// source line 5754
#[inline(always)]
unsafe extern "C" fn wma_update_target_vht_cap(mut tgt_hdl: *mut target_psoc_info, mut cfg: *mut wma_tgt_vht_cap) {
    let mut vht_cap_info: i32 = target_if_get_vht_cap_info(tgt_hdl);
    if (((vht_cap_info) & ((2 as i32)))) != 0 {
        (*(cfg)).vht_max_mpdu = (((2 as i32)) as u32);
    } else {
        if (((vht_cap_info) & ((1 as i32)))) != 0 {
            (*(cfg)).vht_max_mpdu = (((1 as i32)) as u32);
        } else {
            (*(cfg)).vht_max_mpdu = (0 as u32);
        }
    }
    if (((vht_cap_info) & ((8 as i32)))) != 0 {
        (*(cfg)).supp_chan_width = (((16 as i32)) as u32);
        { let __lp = ((&raw mut (*(cfg)).supp_chan_width)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        if (((vht_cap_info) & ((4 as i32)))) != 0 {
            (*(cfg)).supp_chan_width = (((8 as i32)) as u32);
        } else {
            (*(cfg)).supp_chan_width = (((4 as i32)) as u32);
        }
    }
    (*(cfg)).vht_rx_ldpc = ((((vht_cap_info) & ((16 as i32)))) as u32);
    (*(cfg)).vht_short_gi_80 = ((((vht_cap_info) & ((32 as i32)))) as u32);
    (*(cfg)).vht_short_gi_160 = ((((vht_cap_info) & ((64 as i32)))) as u32);
    (*(cfg)).vht_tx_stbc = ((((vht_cap_info) & ((128 as i32)))) as u32);
    (*(cfg)).vht_rx_stbc = ((((((((vht_cap_info) & ((256 as i32)))) | (((vht_cap_info) & ((512 as i32)))))) | (((vht_cap_info) & ((768 as i32)))))) as u32);
    (*(cfg)).vht_max_ampdu_len_exp = ((((((vht_cap_info) & ((58720256 as i32)))) >> (((23 as i32)) as u32))) as u32);
    (*(cfg)).vht_su_bformer = ((((vht_cap_info) & ((2048 as i32)))) as u32);
    (*(cfg)).vht_su_bformee = ((((vht_cap_info) & ((4096 as i32)))) as u32);
    (*(cfg)).vht_mu_bformer = ((((vht_cap_info) & ((524288 as i32)))) as u32);
    (*(cfg)).vht_mu_bformee = ((((vht_cap_info) & ((1048576 as i32)))) as u32);
    (*(cfg)).vht_txop_ps = ((((vht_cap_info) & ((2097152 as i32)))) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"max_mpdu %d supp_chan_width %x rx_ldpc %x\nshort_gi_80 %x tx_stbc %x rx_stbc %x txop_ps %x\nsu_bformee %x mu_bformee %x max_ampdu_len_exp %d\0".as_ptr()) as *const u8), (*(cfg)).vht_max_mpdu, (*(cfg)).supp_chan_width, (*(cfg)).vht_rx_ldpc, (*(cfg)).vht_short_gi_80, (*(cfg)).vht_tx_stbc, (*(cfg)).vht_rx_stbc, (*(cfg)).vht_txop_ps, (*(cfg)).vht_su_bformee, (*(cfg)).vht_mu_bformee, (*(cfg)).vht_max_ampdu_len_exp);
}

// source line 5822
unsafe extern "C" fn wma_update_supported_bands(mut supported_bands: u32, mut new_supported_bands: *mut u32) -> u32 {
    let mut status: u32 = (0 as u32);
    if (!(!(new_supported_bands).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL new supported band variable\0".as_ptr()) as *const u8), ((b"wma_update_supported_bands\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    match ((supported_bands) as i128) {
        1 => '__kf_sw_1: {
            { let __lp = (new_supported_bands) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = (new_supported_bands) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wrong supported band\0".as_ptr()) as *const u8), ((b"wma_update_supported_bands\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 5861
unsafe extern "C" fn wma_derive_ext_ht_cap(mut ht_cap: *mut wma_tgt_ht_cap, mut value: u32, mut tx_chain: u32, mut rx_chain: u32) {
    let mut tmp: wma_tgt_ht_cap = { let mut __init: wma_tgt_ht_cap = core::mem::zeroed();
__init.mpdu_density = (0 as u32);
__init };
    if (!(!(ht_cap).is_null())) {
        return;
    }
    if (!((qdf_mem_cmp(((ht_cap) as *const core::ffi::c_void), (((((&raw mut (tmp))) as *mut wma_tgt_ht_cap)) as *const core::ffi::c_void), (20u64))) != 0)) {
        (*(ht_cap)).ht_rx_stbc = (!((!((((value) & ((((48 as i32)) as u32)))) != 0))));
        (*(ht_cap)).ht_tx_stbc = (!((!((((value) & ((((8 as i32)) as u32)))) != 0))));
        (*(ht_cap)).mpdu_density = (((!((!((((value) & ((((1792 as i32)) as u32)))) != 0))))) as u32);
        (*(ht_cap)).ht_rx_ldpc = (!((!((((value) & ((((4096 as i32)) as u32)))) != 0))));
        (*(ht_cap)).ht_sgi_20 = (!((!((((value) & ((((2 as i32)) as u32)))) != 0))));
        (*(ht_cap)).ht_sgi_40 = (!((!((((value) & ((((2048 as i32)) as u32)))) != 0))));
        (*(ht_cap)).dynamic_smps = (!((!((((value) & ((((4 as i32)) as u32)))) != 0))));
        (*(ht_cap)).num_rf_chains = (if ((wma_get_num_of_setbits_from_bitmask(tx_chain)) > (wma_get_num_of_setbits_from_bitmask(rx_chain))) { wma_get_num_of_setbits_from_bitmask(tx_chain) } else { wma_get_num_of_setbits_from_bitmask(rx_chain) });
    } else {
        (*(ht_cap)).ht_rx_stbc = ((if (((((*(ht_cap)).ht_rx_stbc) as i32)) < ((((!((!((((value) & ((((48 as i32)) as u32)))) != 0))))) as i32))) { (((*(ht_cap)).ht_rx_stbc) as i32) } else { (((!((!((((value) & ((((48 as i32)) as u32)))) != 0))))) as i32) })) != 0;
        (*(ht_cap)).ht_tx_stbc = ((if (((((*(ht_cap)).ht_tx_stbc) as i32)) > ((((!((!((((value) & ((((8 as i32)) as u32)))) != 0))))) as i32))) { (((*(ht_cap)).ht_tx_stbc) as i32) } else { (((!((!((((value) & ((((8 as i32)) as u32)))) != 0))))) as i32) })) != 0;
        (*(ht_cap)).mpdu_density = (if (((*(ht_cap)).mpdu_density) < ((((!((!((((value) & ((((1792 as i32)) as u32)))) != 0))))) as u32))) { (*(ht_cap)).mpdu_density } else { (((!((!((((value) & ((((1792 as i32)) as u32)))) != 0))))) as u32) });
        (*(ht_cap)).ht_rx_ldpc = ((if (((((*(ht_cap)).ht_rx_ldpc) as i32)) < ((((!((!((((value) & ((((4096 as i32)) as u32)))) != 0))))) as i32))) { (((*(ht_cap)).ht_rx_ldpc) as i32) } else { (((!((!((((value) & ((((4096 as i32)) as u32)))) != 0))))) as i32) })) != 0;
        (*(ht_cap)).ht_sgi_20 = ((if (((((*(ht_cap)).ht_sgi_20) as i32)) < ((((!((!((((value) & ((((2 as i32)) as u32)))) != 0))))) as i32))) { (((*(ht_cap)).ht_sgi_20) as i32) } else { (((!((!((((value) & ((((2 as i32)) as u32)))) != 0))))) as i32) })) != 0;
        (*(ht_cap)).ht_sgi_40 = ((if (((((*(ht_cap)).ht_sgi_40) as i32)) < ((((!((!((((value) & ((((2048 as i32)) as u32)))) != 0))))) as i32))) { (((*(ht_cap)).ht_sgi_40) as i32) } else { (((!((!((((value) & ((((2048 as i32)) as u32)))) != 0))))) as i32) })) != 0;
        (*(ht_cap)).dynamic_smps = ((if (((((*(ht_cap)).dynamic_smps) as i32)) < ((((!((!((((value) & ((((4 as i32)) as u32)))) != 0))))) as i32))) { (((*(ht_cap)).dynamic_smps) as i32) } else { (((!((!((((value) & ((((4 as i32)) as u32)))) != 0))))) as i32) })) != 0;
        (*(ht_cap)).num_rf_chains = (if (((*(ht_cap)).num_rf_chains) > ((if ((wma_get_num_of_setbits_from_bitmask(tx_chain)) > (wma_get_num_of_setbits_from_bitmask(rx_chain))) { wma_get_num_of_setbits_from_bitmask(tx_chain) } else { wma_get_num_of_setbits_from_bitmask(rx_chain) }))) { (*(ht_cap)).num_rf_chains } else { (if ((wma_get_num_of_setbits_from_bitmask(tx_chain)) > (wma_get_num_of_setbits_from_bitmask(rx_chain))) { wma_get_num_of_setbits_from_bitmask(tx_chain) } else { wma_get_num_of_setbits_from_bitmask(rx_chain) }) });
    }
}

// source line 5918
unsafe extern "C" fn wma_update_target_ext_ht_cap(mut tgt_hdl: *mut target_psoc_info, mut ht_cap: *mut wma_tgt_ht_cap) {
    let mut i: i32 = 0 as i32;
    let mut total_mac_phy_cnt: i32 = 0 as i32;
    let mut ht_2g: u32 = 0 as u32;
    let mut ht_5g: u32 = 0 as u32;
    let mut tmp_ht_cap: wma_tgt_ht_cap = { let mut __init: wma_tgt_ht_cap = core::mem::zeroed();
__init.mpdu_density = (0 as u32);
__init };
    let mut tmp_cap: wma_tgt_ht_cap = { let mut __init: wma_tgt_ht_cap = core::mem::zeroed();
__init.mpdu_density = (0 as u32);
__init };
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut num_hw_modes: i32 = 0 as i32;
    total_mac_phy_cnt = ((target_psoc_get_total_mac_phy_cnt(tgt_hdl)) as i32);
    num_hw_modes = target_psoc_get_num_hw_modes(tgt_hdl);
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_update_target_ext_ht_cap\0".as_ptr()) as *const u8));
        return;
    }
    if (!((num_hw_modes) != 0)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"No extended HT cap for current SOC\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (total_mac_phy_cnt))) { break '__kf_loop_1; }
            ht_2g = ((*(mac_phy_cap).wrapping_offset((i) as isize))).ht_cap_info_2G;
            ht_5g = ((*(mac_phy_cap).wrapping_offset((i) as isize))).ht_cap_info_5G;
            if (ht_2g) != 0 {
                wma_derive_ext_ht_cap((((&raw mut (tmp_ht_cap))) as *mut wma_tgt_ht_cap), ht_2g, ((*(mac_phy_cap).wrapping_offset((i) as isize))).tx_chain_mask_2G, ((*(mac_phy_cap).wrapping_offset((i) as isize))).rx_chain_mask_2G);
            }
            if (ht_5g) != 0 {
                wma_derive_ext_ht_cap((((&raw mut (tmp_ht_cap))) as *mut wma_tgt_ht_cap), ht_5g, ((*(mac_phy_cap).wrapping_offset((i) as isize))).tx_chain_mask_5G, ((*(mac_phy_cap).wrapping_offset((i) as isize))).rx_chain_mask_5G);
            }
        }
    }
    if (qdf_mem_cmp((((((&raw mut (tmp_cap))) as *mut wma_tgt_ht_cap)) as *const core::ffi::c_void), (((((&raw mut (tmp_ht_cap))) as *mut wma_tgt_ht_cap)) as *const core::ffi::c_void), (20u64))) != 0 {
        qdf_mem_copy(((ht_cap) as *mut core::ffi::c_void), (((((&raw mut (tmp_ht_cap))) as *mut wma_tgt_ht_cap)) as *const core::ffi::c_void), (((20u64)) as u32));
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"[ext ht cap] ht_rx_stbc - %d, ht_tx_stbc - %d\nmpdu_density - %d ht_rx_ldpc - %d ht_sgi_20 - %d\nht_sgi_40 - %d num_rf_chains - %d dynamic_smps - %d\0".as_ptr()) as *const u8), (((*(ht_cap)).ht_rx_stbc) as i32), (((*(ht_cap)).ht_tx_stbc) as i32), (*(ht_cap)).mpdu_density, (((*(ht_cap)).ht_rx_ldpc) as i32), (((*(ht_cap)).ht_sgi_20) as i32), (((*(ht_cap)).ht_sgi_40) as i32), (*(ht_cap)).num_rf_chains, (((*(ht_cap)).dynamic_smps) as i32));
}

// source line 5987
unsafe extern "C" fn wma_derive_ext_vht_cap(mut vht_cap: *mut wma_tgt_vht_cap, mut value: u32) {
    let mut tmp_cap: wma_tgt_vht_cap = { let mut __init: wma_tgt_vht_cap = core::mem::zeroed();
__init.vht_max_mpdu = (0 as u32);
__init };
    let mut tmp: u32 = (0 as u32);
    if (!(!(vht_cap).is_null())) {
        return;
    }
    if (!((qdf_mem_cmp(((vht_cap) as *const core::ffi::c_void), (((((&raw mut (tmp_cap))) as *mut wma_tgt_vht_cap)) as *const core::ffi::c_void), (56u64))) != 0)) {
        if (((value) & ((((2 as i32)) as u32)))) != 0 {
            (*(vht_cap)).vht_max_mpdu = (((2 as i32)) as u32);
        } else {
            if (((value) & ((((1 as i32)) as u32)))) != 0 {
                (*(vht_cap)).vht_max_mpdu = (((1 as i32)) as u32);
            } else {
                (*(vht_cap)).vht_max_mpdu = (0 as u32);
            }
        }
        if (((value) & ((((8 as i32)) as u32)))) != 0 {
            (*(vht_cap)).supp_chan_width = (((16 as i32)) as u32);
            { let __lp = ((&raw mut (*(vht_cap)).supp_chan_width)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
        } else {
            if (((value) & ((((4 as i32)) as u32)))) != 0 {
                (*(vht_cap)).supp_chan_width = (((8 as i32)) as u32);
            } else {
                (*(vht_cap)).supp_chan_width = (((4 as i32)) as u32);
            }
        }
        (*(vht_cap)).vht_rx_ldpc = ((value) & ((((16 as i32)) as u32)));
        (*(vht_cap)).vht_short_gi_80 = ((value) & ((((32 as i32)) as u32)));
        (*(vht_cap)).vht_short_gi_160 = ((value) & ((((64 as i32)) as u32)));
        (*(vht_cap)).vht_tx_stbc = ((value) & ((((128 as i32)) as u32)));
        (*(vht_cap)).vht_rx_stbc = ((((((value) & ((((256 as i32)) as u32)))) | (((value) & ((((512 as i32)) as u32)))))) | (((value) & ((((768 as i32)) as u32)))));
        (*(vht_cap)).vht_max_ampdu_len_exp = ((((value) & ((((58720256 as i32)) as u32)))) >> (((23 as i32)) as u32));
        (*(vht_cap)).vht_su_bformer = ((value) & ((((2048 as i32)) as u32)));
        (*(vht_cap)).vht_su_bformee = ((value) & ((((4096 as i32)) as u32)));
        (*(vht_cap)).vht_mu_bformer = ((value) & ((((524288 as i32)) as u32)));
        (*(vht_cap)).vht_mu_bformee = ((value) & ((((1048576 as i32)) as u32)));
        (*(vht_cap)).vht_txop_ps = ((value) & ((((2097152 as i32)) as u32)));
    } else {
        if (((value) & ((((2 as i32)) as u32)))) != 0 {
            tmp = (((2 as i32)) as u32);
        } else {
            if (((value) & ((((1 as i32)) as u32)))) != 0 {
                tmp = (((1 as i32)) as u32);
            } else {
                tmp = (0 as u32);
            }
        }
        (*(vht_cap)).vht_max_mpdu = (if (((*(vht_cap)).vht_max_mpdu) < (tmp)) { (*(vht_cap)).vht_max_mpdu } else { tmp });
        if (((value) & ((((8 as i32)) as u32)))) != 0 {
            tmp = (((24 as i32)) as u32);
        } else {
            if (((value) & ((((4 as i32)) as u32)))) != 0 {
                tmp = (((8 as i32)) as u32);
            } else {
                tmp = (((4 as i32)) as u32);
            }
        }
        (*(vht_cap)).supp_chan_width = (if (((*(vht_cap)).supp_chan_width) > (tmp)) { (*(vht_cap)).supp_chan_width } else { tmp });
        (*(vht_cap)).vht_rx_ldpc = (if (((*(vht_cap)).vht_rx_ldpc) < (((value) & ((((16 as i32)) as u32))))) { (*(vht_cap)).vht_rx_ldpc } else { ((value) & ((((16 as i32)) as u32))) });
        (*(vht_cap)).vht_short_gi_80 = (if (((*(vht_cap)).vht_short_gi_80) > (((value) & ((((32 as i32)) as u32))))) { (*(vht_cap)).vht_short_gi_80 } else { ((value) & ((((32 as i32)) as u32))) });
        (*(vht_cap)).vht_short_gi_160 = (if (((*(vht_cap)).vht_short_gi_160) > (((value) & ((((64 as i32)) as u32))))) { (*(vht_cap)).vht_short_gi_160 } else { ((value) & ((((64 as i32)) as u32))) });
        (*(vht_cap)).vht_tx_stbc = (if (((*(vht_cap)).vht_tx_stbc) > (((value) & ((((128 as i32)) as u32))))) { (*(vht_cap)).vht_tx_stbc } else { ((value) & ((((128 as i32)) as u32))) });
        (*(vht_cap)).vht_rx_stbc = (if (((*(vht_cap)).vht_rx_stbc) < (((((((value) & ((((256 as i32)) as u32)))) | (((value) & ((((512 as i32)) as u32)))))) | (((value) & ((((768 as i32)) as u32))))))) { (*(vht_cap)).vht_rx_stbc } else { ((((((value) & ((((256 as i32)) as u32)))) | (((value) & ((((512 as i32)) as u32)))))) | (((value) & ((((768 as i32)) as u32))))) });
        (*(vht_cap)).vht_max_ampdu_len_exp = (if (((*(vht_cap)).vht_max_ampdu_len_exp) < (((((value) & ((((58720256 as i32)) as u32)))) >> (((23 as i32)) as u32)))) { (*(vht_cap)).vht_max_ampdu_len_exp } else { ((((value) & ((((58720256 as i32)) as u32)))) >> (((23 as i32)) as u32)) });
        (*(vht_cap)).vht_su_bformer = (if (((*(vht_cap)).vht_su_bformer) > (((value) & ((((2048 as i32)) as u32))))) { (*(vht_cap)).vht_su_bformer } else { ((value) & ((((2048 as i32)) as u32))) });
        (*(vht_cap)).vht_su_bformee = (if (((*(vht_cap)).vht_su_bformee) > (((value) & ((((4096 as i32)) as u32))))) { (*(vht_cap)).vht_su_bformee } else { ((value) & ((((4096 as i32)) as u32))) });
        (*(vht_cap)).vht_mu_bformer = (if (((*(vht_cap)).vht_mu_bformer) > (((value) & ((((524288 as i32)) as u32))))) { (*(vht_cap)).vht_mu_bformer } else { ((value) & ((((524288 as i32)) as u32))) });
        (*(vht_cap)).vht_mu_bformee = (if (((*(vht_cap)).vht_mu_bformee) > (((value) & ((((1048576 as i32)) as u32))))) { (*(vht_cap)).vht_mu_bformee } else { ((value) & ((((1048576 as i32)) as u32))) });
        (*(vht_cap)).vht_txop_ps = (if (((*(vht_cap)).vht_txop_ps) < (((value) & ((((2097152 as i32)) as u32))))) { (*(vht_cap)).vht_txop_ps } else { ((value) & ((((2097152 as i32)) as u32))) });
    }
}

// source line 6092
unsafe extern "C" fn wma_update_target_ext_vht_cap(mut tgt_hdl: *mut target_psoc_info, mut vht_cap: *mut wma_tgt_vht_cap) {
    let mut i: i32 = 0 as i32;
    let mut num_hw_modes: i32 = 0 as i32;
    let mut total_mac_phy_cnt: i32 = 0 as i32;
    let mut vht_cap_info_2g: u32 = 0 as u32;
    let mut vht_cap_info_5g: u32 = 0 as u32;
    let mut tmp_vht_cap: wma_tgt_vht_cap = { let mut __init: wma_tgt_vht_cap = core::mem::zeroed();
__init.vht_max_mpdu = (0 as u32);
__init };
    let mut tmp_cap: wma_tgt_vht_cap = { let mut __init: wma_tgt_vht_cap = core::mem::zeroed();
__init.vht_max_mpdu = (0 as u32);
__init };
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut vht_mcs_10_11_supp: u32 = (0 as u32);
    total_mac_phy_cnt = ((target_psoc_get_total_mac_phy_cnt(tgt_hdl)) as i32);
    num_hw_modes = target_psoc_get_num_hw_modes(tgt_hdl);
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_update_target_ext_vht_cap\0".as_ptr()) as *const u8));
        return;
    }
    if (!((num_hw_modes) != 0)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"No extended VHT cap for current SOC\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (total_mac_phy_cnt))) { break '__kf_loop_1; }
            vht_cap_info_2g = ((*(mac_phy_cap).wrapping_offset((i) as isize))).vht_cap_info_2G;
            vht_cap_info_5g = ((*(mac_phy_cap).wrapping_offset((i) as isize))).vht_cap_info_5G;
            if (vht_cap_info_2g) != 0 {
                wma_derive_ext_vht_cap((((&raw mut (tmp_vht_cap))) as *mut wma_tgt_vht_cap), vht_cap_info_2g);
            }
            if (vht_cap_info_5g) != 0 {
                wma_derive_ext_vht_cap((((&raw mut (tmp_vht_cap))) as *mut wma_tgt_vht_cap), vht_cap_info_5g);
            }
            if (((((((((*(mac_phy_cap).wrapping_offset((i) as isize))).vht_supp_mcs_5G) >> (((16 as i32)) as u32))) & ((3 as u32)))) != 0) && ((((((((*(mac_phy_cap).wrapping_offset((i) as isize))).vht_supp_mcs_5G) >> (((24 as i32)) as u32))) & ((1 as u32)))) != 0)) {
                vht_mcs_10_11_supp = (((1 as i32)) as u32);
            }
            if (((((((((*(mac_phy_cap).wrapping_offset((i) as isize))).vht_supp_mcs_2G) >> (((16 as i32)) as u32))) & ((3 as u32)))) != 0) && ((((((((*(mac_phy_cap).wrapping_offset((i) as isize))).vht_supp_mcs_2G) >> (((24 as i32)) as u32))) & ((1 as u32)))) != 0)) {
                vht_mcs_10_11_supp = (((1 as i32)) as u32);
            }
        }
    }
    if (qdf_mem_cmp((((((&raw mut (tmp_cap))) as *mut wma_tgt_vht_cap)) as *const core::ffi::c_void), (((((&raw mut (tmp_vht_cap))) as *mut wma_tgt_vht_cap)) as *const core::ffi::c_void), (56u64))) != 0 {
        qdf_mem_copy(((vht_cap) as *mut core::ffi::c_void), (((((&raw mut (tmp_vht_cap))) as *mut wma_tgt_vht_cap)) as *const core::ffi::c_void), (((56u64)) as u32));
    }
    (*(vht_cap)).vht_mcs_10_11_supp = vht_mcs_10_11_supp;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"[ext vhtcap] max_mpdu %d supp_chan_width %x rx_ldpc %x\nshort_gi_80 %x tx_stbc %x rx_stbc %x txop_ps %x\nsu_bformee %x mu_bformee %x max_ampdu_len_exp %d\nvht_mcs_10_11_supp %d\0".as_ptr()) as *const u8), (*(vht_cap)).vht_max_mpdu, (*(vht_cap)).supp_chan_width, (*(vht_cap)).vht_rx_ldpc, (*(vht_cap)).vht_short_gi_80, (*(vht_cap)).vht_tx_stbc, (*(vht_cap)).vht_rx_stbc, (*(vht_cap)).vht_txop_ps, (*(vht_cap)).vht_su_bformee, (*(vht_cap)).vht_mu_bformee, (*(vht_cap)).vht_max_ampdu_len_exp, (*(vht_cap)).vht_mcs_10_11_supp);
}

// source line 6157
unsafe extern "C" fn wma_update_sar_version(mut param: *mut wlan_psoc_host_service_ext_param, mut cfg: *mut wma_tgt_cfg) {
    (*(cfg)).sar_version = (if !(param).is_null() { (*(param)).sar_version } else { (0 as u32) });
}

// source line 6164
unsafe extern "C" fn wma_update_sar_flag(mut param: *mut wlan_psoc_host_service_ext2_param, mut cfg: *mut wma_tgt_cfg) {
    (*(cfg)).sar_flag = (if !(param).is_null() { (*(param)).sar_flag } else { (((1 as i32)) as u32) });
}

// source line 6180
unsafe extern "C" fn wma_update_hdd_band_cap(mut supported_band: u32, mut tgt_cfg: *mut wma_tgt_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    match ((supported_band) as i128) {
        2 | 5 => '__kf_sw_1: {
            (*(tgt_cfg)).band_cap = (((1 as u64)) as u32);
            break '__kf_sw_1;
        },
        1 | 4 | 7 => '__kf_sw_1: {
            (*(tgt_cfg)).band_cap = (((2 as u64)) as u32);
            break '__kf_sw_1;
        },
        3 | 6 | 8 => '__kf_sw_1: {
            (*(tgt_cfg)).band_cap = (((3 as u64)) as u32);
            if wlan_reg_is_6ghz_supported(psoc) {
                { let __lp = ((&raw mut (*(tgt_cfg)).band_cap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(tgt_cfg)).band_cap = (((7 as u64)) as u32);
        },
    }
}

// source line 6217
unsafe extern "C" fn wma_update_obss_detection_support(mut wh: *mut t_wma_handle, mut tgt_cfg: *mut wma_tgt_cfg) {
    if wmi_service_enabled((((*(wh)).wmi_handle) as *mut wmi_unified), (((148 as i32)) as u32)) {
        (*(tgt_cfg)).obss_detection_offloaded = ((1 as i32)) != 0;
    } else {
        (*(tgt_cfg)).obss_detection_offloaded = ((0 as i32)) != 0;
    }
}

// source line 6237
unsafe extern "C" fn wma_update_obss_color_collision_support(mut wh: *mut t_wma_handle, mut tgt_cfg: *mut wma_tgt_cfg) {
    if wmi_service_enabled((((*(wh)).wmi_handle) as *mut wmi_unified), (((149 as i32)) as u32)) {
        (*(tgt_cfg)).obss_color_collision_offloaded = ((1 as i32)) != 0;
    } else {
        (*(tgt_cfg)).obss_color_collision_offloaded = ((0 as i32)) != 0;
    }
}

// source line 6255
unsafe extern "C" fn wma_update_restricted_80p80_bw_support(mut wh: *mut t_wma_handle, mut tgt_cfg: *mut wma_tgt_cfg) {
    if wmi_service_enabled((((*(wh)).wmi_handle) as *mut wmi_unified), (((191 as i32)) as u32)) {
        (*(tgt_cfg)).restricted_80p80_bw_supp = ((1 as i32)) != 0;
    } else {
        (*(tgt_cfg)).restricted_80p80_bw_supp = ((0 as i32)) != 0;
    }
}

// source line 6274
unsafe extern "C" fn wma_update_aux_dev_caps(mut tgt_hdl: *mut target_psoc_info, mut tgt_cfg: *mut wma_tgt_cfg) {
    let mut cap_idx: u8 = 0 as u8;
    let mut num_aux_dev_caps: u32 = 0 as u32;
    let mut aux_dev_caps: *mut wlan_psoc_host_aux_dev_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_aux_dev_caps);
    let mut hw_mode_id: u32 = 0 as u32;
    num_aux_dev_caps = (((*(tgt_hdl)).info).service_ext2_param).num_aux_dev_caps;
    aux_dev_caps = ((*(tgt_hdl)).info).aux_dev_caps;
    {
        cap_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
            if !(((((cap_idx) as u32)) < (num_aux_dev_caps))) { break '__kf_loop_1; }
            if ((((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).aux_index) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            hw_mode_id = ((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).hw_mode_id;
            if ((hw_mode_id) >= ((((11 as i32)) as u32))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hw mode id %d.\0".as_ptr()) as *const u8), ((b"wma_update_aux_dev_caps\0".as_ptr()) as *const u8), hw_mode_id);
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (*(tgt_cfg)).wma_aux0_dev_caps)) as *mut wma_tgt_aux_dev_caps)).wrapping_offset((hw_mode_id) as isize))).supported_modes_bitmap = ((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).supported_modes_bitmap;
            ((*((((&raw mut (*(tgt_cfg)).wma_aux0_dev_caps)) as *mut wma_tgt_aux_dev_caps)).wrapping_offset((hw_mode_id) as isize))).listen_pdev_id_map = ((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).listen_pdev_id_map;
            ((*((((&raw mut (*(tgt_cfg)).wma_aux0_dev_caps)) as *mut wma_tgt_aux_dev_caps)).wrapping_offset((hw_mode_id) as isize))).emlsr_pdev_id_map = ((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).emlsr_pdev_id_map;
        }
    }
}

// source line 6305
unsafe extern "C" fn wma_green_ap_register_handlers(mut wma_handle: *mut t_wma_handle) {
    if (((((*((((&raw mut (*(wma_handle)).wmi_service_bitmap)) as *mut u32)).wrapping_offset(((20 as u64)) as isize))) & ((1 as u32)))) != ((0 as u32))) {
        target_if_green_ap_register_egap_event_handler((*(wma_handle)).pdev);
    }
    target_if_green_ap_register_ll_ps_event_handler((*(wma_handle)).pdev);
}

// source line 6323
unsafe extern "C" fn wma_update_mlo_sta_nan_ndi_target_caps(mut wma_handle: *mut t_wma_handle, mut tgt_cfg: *mut wma_tgt_cfg) {
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((265 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_mlo_sta_nan_ndi_allowed((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
}

// source line 6337
unsafe extern "C" fn wma_update_nan_target_caps(mut wma_handle: *mut t_wma_handle, mut tgt_cfg: *mut wma_tgt_cfg) {
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((169 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_nan_conc_control((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((165 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_nan_dbs_supported((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((166 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_ndi_dbs_supported((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((167 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_nan_sap_supported((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((168 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_ndi_sap_supported((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((194 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_nan_vdev_allowed((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((201 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_sta_nan_ndi_ndi_allowed((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((233 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_ndi_txbf_supported((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    wma_update_mlo_sta_nan_ndi_target_caps(wma_handle, tgt_cfg);
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((315 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_nan_pairing_peer_create_cap((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((316 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_sta_sap_ndp_support((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((317 as i32)) as u32)) {
        nan_tgt_caps::__bf_set_sta_p2p_ndp_conc((((&raw mut (*(tgt_cfg)).nan_caps)) as *mut nan_tgt_caps), (((1 as i32)) as u32));
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"NAN caps: 0x%x\0".as_ptr()) as *const u8), ((*(tgt_cfg)).nan_caps).caps);
}

// source line 6394
unsafe extern "C" fn wma_convert_chainmask_to_chain(mut chainmask: u8) -> u8 {
    let mut num_chains: u8 = (0 as u8);
    '__kf_loop_1: while (chainmask) != 0 {
        { let __old = chainmask; let __nv = (__old & (((((((chainmask) as i32)).wrapping_sub((1 as i32)))) as u8))); chainmask = __nv; __nv };
        { let __old = num_chains; let __nv = (__old).wrapping_add(1); num_chains = __nv; __old };
    }
    return num_chains;
}

// source line 6407
unsafe extern "C" fn wma_fill_chain_cfg(mut tgt_hdl: *mut target_psoc_info, mut phy: u8) {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut num_chain: u8 = 0 as u8;
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (((&raw mut ((*(tgt_hdl)).info).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps);
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_fill_chain_cfg\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fill chain cfg failed as mac_ctx is NULL\0".as_ptr()) as *const u8), ((b"wma_fill_chain_cfg\0".as_ptr()) as *const u8));
        return;
    }
    num_chain = wma_convert_chainmask_to_chain(((((*(mac_phy_cap).wrapping_offset((phy) as isize))).tx_chain_mask_2G) as u8));
    if ((((num_chain) as i32)) > (((((*(mac_ctx)).fw_chain_cfg).max_tx_chains_2g) as i32))) {
        ((*(mac_ctx)).fw_chain_cfg).max_tx_chains_2g = num_chain;
    }
    num_chain = wma_convert_chainmask_to_chain(((((*(mac_phy_cap).wrapping_offset((phy) as isize))).tx_chain_mask_5G) as u8));
    if ((((num_chain) as i32)) > (((((*(mac_ctx)).fw_chain_cfg).max_tx_chains_5g) as i32))) {
        ((*(mac_ctx)).fw_chain_cfg).max_tx_chains_5g = num_chain;
    }
    num_chain = wma_convert_chainmask_to_chain(((((*(mac_phy_cap).wrapping_offset((phy) as isize))).rx_chain_mask_2G) as u8));
    if ((((num_chain) as i32)) > (((((*(mac_ctx)).fw_chain_cfg).max_rx_chains_2g) as i32))) {
        ((*(mac_ctx)).fw_chain_cfg).max_rx_chains_2g = num_chain;
    }
    num_chain = wma_convert_chainmask_to_chain(((((*(mac_phy_cap).wrapping_offset((phy) as isize))).rx_chain_mask_5G) as u8));
    if ((((num_chain) as i32)) > (((((*(mac_ctx)).fw_chain_cfg).max_rx_chains_5g) as i32))) {
        ((*(mac_ctx)).fw_chain_cfg).max_rx_chains_5g = num_chain;
    }
}

// source line 6446
unsafe extern "C" fn wma_update_mlme_related_tgt_caps(mut psoc: *mut wlan_objmgr_psoc, mut wmi_handle: *mut wmi_unified) {
    let mut mlme_tgt_cfg: mlme_tgt_caps = core::mem::zeroed::<mlme_tgt_caps>();
    (mlme_tgt_cfg).data_stall_recovery_fw_support = wmi_service_enabled(wmi_handle, (((180 as i32)) as u32));
    (mlme_tgt_cfg).bigtk_support = wmi_service_enabled(wmi_handle, (((200 as i32)) as u32));
    (mlme_tgt_cfg).stop_all_host_scan_support = wmi_service_enabled(wmi_handle, (((202 as i32)) as u32));
    (mlme_tgt_cfg).dual_sta_roam_fw_support = wmi_service_enabled(wmi_handle, (((208 as i32)) as u32));
    (mlme_tgt_cfg).ocv_support = wmi_service_enabled(wmi_handle, (((214 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"beacon protection support %d, ocv support %d\0".as_ptr()) as *const u8), (((mlme_tgt_cfg).bigtk_support) as i32), (((mlme_tgt_cfg).ocv_support) as i32));
    wlan_mlme_update_cfg_with_tgt_caps(psoc, (((&raw mut (mlme_tgt_cfg))) as *mut mlme_tgt_caps));
}

// source line 6485
unsafe extern "C" fn wma_update_mlme_aux_dev_caps(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) {
    let mut cap_idx: u8 = 0 as u8;
    let mut num_aux_dev_caps: u32 = 0 as u32;
    let mut aux_dev_caps: *mut wlan_psoc_host_aux_dev_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_aux_dev_caps);
    let mut hw_mode_id: u32 = 0 as u32;
    let mut wlan_mlme_aux0_dev_caps: [wlan_mlme_aux_dev_caps; 11] = { let mut __init: [wlan_mlme_aux_dev_caps; 11] = core::mem::zeroed();
__init };
    num_aux_dev_caps = (((*(tgt_hdl)).info).service_ext2_param).num_aux_dev_caps;
    aux_dev_caps = ((*(tgt_hdl)).info).aux_dev_caps;
    {
        cap_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
            if !(((((cap_idx) as u32)) < (num_aux_dev_caps))) { break '__kf_loop_1; }
            if ((((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).aux_index) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            hw_mode_id = ((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).hw_mode_id;
            if ((hw_mode_id) >= ((((11 as i32)) as u32))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hw mode id %d.\0".as_ptr()) as *const u8), ((b"wma_update_mlme_aux_dev_caps\0".as_ptr()) as *const u8), hw_mode_id);
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (wlan_mlme_aux0_dev_caps))) as *mut wlan_mlme_aux_dev_caps)).wrapping_offset((hw_mode_id) as isize))).supported_modes_bitmap = ((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).supported_modes_bitmap;
            ((*((((&raw mut (wlan_mlme_aux0_dev_caps))) as *mut wlan_mlme_aux_dev_caps)).wrapping_offset((hw_mode_id) as isize))).listen_pdev_id_map = ((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).listen_pdev_id_map;
            ((*((((&raw mut (wlan_mlme_aux0_dev_caps))) as *mut wlan_mlme_aux_dev_caps)).wrapping_offset((hw_mode_id) as isize))).emlsr_pdev_id_map = ((*(aux_dev_caps).wrapping_offset((cap_idx) as isize))).emlsr_pdev_id_map;
        }
    }
    wlan_mlme_update_aux_dev_caps(psoc, (((&raw mut (wlan_mlme_aux0_dev_caps))) as *mut wlan_mlme_aux_dev_caps));
}

// source line 6524
unsafe extern "C" fn wma_is_dbs_mandatory(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) -> bool {
    let mut i: u8 = 0 as u8;
    let mut total_mac_phy_cnt: u8 = 0 as u8;
    let mut mac_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut supported_band: u8 = (0 as u8);
    if (((!(policy_mgr_find_if_fw_supports_dbs(psoc)))) || ((!(policy_mgr_find_if_hwlist_has_dbs(psoc))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"DBS is not mandatory\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    total_mac_phy_cnt = target_psoc_get_total_mac_phy_cnt(tgt_hdl);
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_is_dbs_mandatory\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((total_mac_phy_cnt) as i32)))) { break '__kf_loop_1; }
            mac_cap = ((((mac_phy_cap).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
            if ((!(mac_cap).is_null()) && ((((*(mac_cap)).phy_id) == ((0 as u32))))) {
                { let __old = supported_band; let __nv = (__old | ((((*(mac_cap)).supported_bands) as u8))); supported_band = __nv; __nv };
            }
        }
    }
    if (((((((supported_band) as i32)) & ((1 as i32)))) != 0) && ((((((supported_band) as i32)) & ((2 as i32)))) != 0)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Mac0 supports both bands DBS is optional\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MAC0 does not support both bands %d DBS is mandatory\0".as_ptr()) as *const u8), ((b"wma_is_dbs_mandatory\0".as_ptr()) as *const u8), ((supported_band) as i32));
    return ((1 as i32)) != 0;
}

// source line 6572
unsafe extern "C" fn wma_update_hdd_cfg(mut wma_handle: *mut t_wma_handle) -> i32 {
    let mut tgt_cfg: wma_tgt_cfg = core::mem::zeroed::<wma_tgt_cfg>();
    let mut hdd_ctx: *mut core::ffi::c_void = __cds_get_context((((51 as i32)) as u32), ((b"wma_update_hdd_cfg\0".as_ptr()) as *const u8));
    let mut wlan_res_cfg: *mut target_resource_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    let mut service_ext_param: *mut wlan_psoc_host_service_ext_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_service_ext_param);
    let mut service_ext2_param: *mut wlan_psoc_host_service_ext2_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_service_ext2_param);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut i: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wma_update_hdd_cfg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_res_cfg = target_psoc_get_wlan_res_cfg(tgt_hdl);
    if (!(!(wlan_res_cfg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_res_cfg is null\0".as_ptr()) as *const u8), ((b"wma_update_hdd_cfg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    service_ext_param = target_psoc_get_service_ext_param(tgt_hdl);
    service_ext2_param = target_psoc_get_service_ext2_param(tgt_hdl);
    wmi_handle = get_wmi_unified_hdl_from_psoc((*(wma_handle)).psoc);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_update_hdd_cfg\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    wma_update_mlme_related_tgt_caps((*(wma_handle)).psoc, wmi_handle);
    wma_update_mlme_aux_dev_caps((*(wma_handle)).psoc, tgt_hdl);
    if wmi_service_enabled(wmi_handle, (((209 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext_cap_set((*(wma_handle)).psoc, (((268435456 as i32)) as u32));
    }
    qdf_mem_zero((((((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg)) as *mut core::ffi::c_void), (((872u64)) as u32));
    (tgt_cfg).sub_20_support = (*(wma_handle)).sub_20_support;
    (tgt_cfg).reg_domain = ((*(wma_handle)).reg_cap).eeprom_rd;
    (tgt_cfg).eeprom_rd_ext = ((*(wma_handle)).reg_cap).eeprom_rd_ext;
    (tgt_cfg).max_intf_count = (((*(wlan_res_cfg)).num_vdevs) as u8);
    policy_mgr_set_max_conc_cxns((*(wma_handle)).psoc, (*(wlan_res_cfg)).num_max_active_vdevs);
    qdf_mem_copy((((((&raw mut ((tgt_cfg).hw_macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wma_handle)).hwaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wma_update_target_services(wmi_handle, (((&raw mut (tgt_cfg).services)) as *mut wma_tgt_services));
    wma_update_target_ht_cap(tgt_hdl, (((&raw mut (tgt_cfg).ht_cap)) as *mut wma_tgt_ht_cap));
    wma_update_target_vht_cap(tgt_hdl, (((&raw mut (tgt_cfg).vht_cap)) as *mut wma_tgt_vht_cap));
    wma_update_target_ext_ht_cap(tgt_hdl, (((&raw mut (tgt_cfg).ht_cap)) as *mut wma_tgt_ht_cap));
    wma_update_target_ext_vht_cap(tgt_hdl, (((&raw mut (tgt_cfg).vht_cap)) as *mut wma_tgt_vht_cap));
    wma_update_target_ext_he_cap(tgt_hdl, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    wma_update_target_ext_eht_cap(tgt_hdl, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    (tgt_cfg).target_fw_version = ((target_if_get_fw_version(tgt_hdl)) as u32);
    if !(service_ext_param).is_null() {
        (tgt_cfg).target_fw_vers_ext = (*(service_ext_param)).fw_build_vers_ext;
    }
    (tgt_cfg).hw_bd_id = (*(wma_handle)).hw_bd_id;
    ((tgt_cfg).hw_bd_info).bdf_version = (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ((tgt_cfg).hw_bd_info).ref_design_id = (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ((tgt_cfg).hw_bd_info).customer_id = (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    ((tgt_cfg).hw_bd_info).project_id = (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    ((tgt_cfg).hw_bd_info).board_data_rev = (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
    (tgt_cfg).lpss_support = (*(wma_handle)).lpss_support;
    (tgt_cfg).ap_arpns_support = (*(wma_handle)).ap_arpns_support;
    (tgt_cfg).dfs_cac_offload = (*(wma_handle)).is_dfs_offloaded;
    (tgt_cfg).rcpi_enabled = (*(wma_handle)).rcpi_enabled;
    wma_update_hdd_band_cap(((target_if_get_phy_capability(tgt_hdl)) as u32), (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg), (*(wma_handle)).psoc);
    wma_update_sar_version(service_ext_param, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    wma_update_sar_flag(service_ext2_param, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    (tgt_cfg).fine_time_measurement_cap = ((target_if_get_wmi_fw_sub_feat_caps(tgt_hdl)) as u32);
    if (((2048 as i32)) <= (((wmi_get_max_msg_len((((*(wma_handle)).wmi_handle) as *mut wmi_unified))) as i32))) {
        (tgt_cfg).wmi_max_len = (((1920 as i32)) as u16);
    } else {
        (tgt_cfg).wmi_max_len = ((((((wmi_get_max_msg_len((((*(wma_handle)).wmi_handle) as *mut wmi_unified))) as i32)).wrapping_sub((128 as i32)))) as u16);
    }
    (tgt_cfg).tx_bfee_8ss_enabled = (*(wma_handle)).tx_bfee_8ss_enabled;
    (tgt_cfg).dynamic_nss_chains_support = (*(wma_handle)).dynamic_nss_chains_support;
    wma_update_obss_detection_support(wma_handle, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    wma_update_obss_color_collision_support(wma_handle, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    wma_update_hdd_cfg_ndp(wma_handle, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    wma_update_nan_target_caps(wma_handle, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    wma_update_bcast_twt_support(wma_handle, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    wma_update_twt_tgt_cap(wma_handle, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    wma_update_restricted_80p80_bw_support(wma_handle, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    wma_update_aux_dev_caps(tgt_hdl, (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(tgt_hdl)).info).total_mac_phy_cnt) as i32)))) { break '__kf_loop_1; }
            wma_fill_chain_cfg(tgt_hdl, i);
        }
    }
    ret = (((*(wma_handle)).tgt_cfg_update_cb).unwrap_unchecked())(((hdd_ctx) as *mut opaque_hdd_handle), (((&raw mut (tgt_cfg))) as *mut wma_tgt_cfg));
    if (ret) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    wma_green_ap_register_handlers(wma_handle);
    return ret;
}

// source line 6712
unsafe extern "C" fn wma_init_scan_fw_mode_config(mut psoc: *mut wlan_objmgr_psoc, mut scan_config: u32, mut fw_config: u32) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obj psoc is NULL\0".as_ptr()) as *const u8), ((b"wma_init_scan_fw_mode_config\0".as_ptr()) as *const u8));
        return;
    }
    policy_mgr_init_dbs_config(psoc, scan_config, fw_config);
    policy_mgr_init_sbs_fw_config(psoc, fw_config);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
}

// source line 6729
unsafe extern "C" fn wma_set_pmo_caps(mut psoc: *mut wlan_objmgr_psoc) {
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut caps: pmo_device_caps = core::mem::zeroed::<pmo_device_caps>();
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_pmo_caps\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    (caps).arp_ns_offload = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((46 as i32)) as u32));
    (caps).apf = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((109 as i32)) as u32));
    (caps).packet_filter = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((89 as i32)) as u32));
    (caps).unified_wow = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((107 as i32)) as u32));
    (caps).li_offload = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((156 as i32)) as u32));
    status = ucfg_pmo_psoc_set_caps(psoc, (((&raw mut (caps))) as *mut pmo_device_caps));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set PMO capabilities; status:%d\0".as_ptr()) as *const u8), ((b"wma_set_pmo_caps\0".as_ptr()) as *const u8), status);
    }
}

// source line 6766
unsafe extern "C" fn wma_set_mlme_caps(mut psoc: *mut wlan_objmgr_psoc) {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut tgt_cap: bool = false;
    let mut akm_bitmap: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_mlme_caps\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    tgt_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((179 as i32)) as u32));
    status = ucfg_mlme_set_tgt_adaptive_11r_cap(psoc, tgt_cap);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set adaptive 11r cap\0".as_ptr()) as *const u8), ((b"wma_set_mlme_caps\0".as_ptr()) as *const u8));
    }
    tgt_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((176 as i32)) as u32));
    if tgt_cap {
        { let __old = akm_bitmap; let __nv = (__old | ((((1 as i32)) as u32))); akm_bitmap = __nv; __nv };
    }
    tgt_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((177 as i32)) as u32));
    if tgt_cap {
        { let __old = akm_bitmap; let __nv = (__old | ((((2 as i32)) as u32))); akm_bitmap = __nv; __nv };
    }
    tgt_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((178 as i32)) as u32));
    if tgt_cap {
        { let __old = akm_bitmap; let __nv = (__old | ((((4 as i32)) as u32))); akm_bitmap = __nv; __nv };
    }
    tgt_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((188 as i32)) as u32));
    if tgt_cap {
        { let __old = akm_bitmap; let __nv = (__old | ((((16 as i32)) as u32))); akm_bitmap = __nv; __nv };
    }
    tgt_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((187 as i32)) as u32));
    if tgt_cap {
        { let __old = akm_bitmap; let __nv = (__old | ((((8 as i32)) as u32))); akm_bitmap = __nv; __nv };
    }
    tgt_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((206 as i32)) as u32));
    if tgt_cap {
        { let __old = akm_bitmap; let __nv = (__old | ((((32 as i32)) as u32))); akm_bitmap = __nv; __nv };
    }
    tgt_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((287 as i32)) as u32));
    if tgt_cap {
        { let __old = akm_bitmap; let __nv = (__old | ((((64 as i32)) as u32))); akm_bitmap = __nv; __nv };
    }
    status = mlme_set_tgt_wpa3_roam_cap(psoc, akm_bitmap);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set sae roam support\0".as_ptr()) as *const u8), ((b"wma_set_mlme_caps\0".as_ptr()) as *const u8));
    }
    tgt_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((326 as i32)) as u32));
    ucfg_mlme_set_mrsno_support(psoc, tgt_cap);
}

// source line 6829
unsafe extern "C" fn wma_is_big_data_support_enable(mut wmi_handle: *mut wmi_unified) -> bool {
    return wmi_service_enabled(wmi_handle, (((244 as i32)) as u32));
}

// source line 6848
unsafe extern "C" fn wma_set_mc_cp_caps(mut psoc: *mut wlan_objmgr_psoc) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_mc_cp_caps\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    if wma_is_big_data_support_enable((((*(wma)).wmi_handle) as *mut wmi_unified)) {
        ucfg_mc_cp_set_big_data_fw_support(psoc, ((1 as i32)) != 0);
    } else {
        ucfg_mc_cp_set_big_data_fw_support(psoc, ((0 as i32)) != 0);
    }
}

// source line 6863
unsafe extern "C" fn wma_set_thermal_stats_fw_cap(mut wma: *mut t_wma_handle, mut cap: *mut wlan_fwol_capability_info) {
    (*(cap)).fw_thermal_stats_cap = wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((255 as i32)) as u32));
}

// source line 6884
unsafe extern "C" fn wma_set_fwol_caps(mut psoc: *mut wlan_objmgr_psoc) {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut cap_info: wlan_fwol_capability_info = core::mem::zeroed::<wlan_fwol_capability_info>();
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_fwol_caps\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma Null\0".as_ptr()) as *const u8), ((b"wma_set_fwol_caps\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if (!(!(psoc).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc Null\0".as_ptr()) as *const u8), ((b"wma_set_fwol_caps\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    wma_set_thermal_stats_fw_cap(wma, (((&raw mut (cap_info))) as *mut wlan_fwol_capability_info));
    ucfg_fwol_update_fw_cap_info(psoc, (((&raw mut (cap_info))) as *mut wlan_fwol_capability_info));
}

// source line 6905
unsafe extern "C" fn wma_set_ll_sap_caps(mut psoc: *mut wlan_objmgr_psoc) {
    wlan_ll_lt_sap_extract_ll_sap_cap(psoc);
}

// source line 6916
unsafe extern "C" fn wma_set_component_caps(mut psoc: *mut wlan_objmgr_psoc) {
    wma_set_pmo_caps(psoc);
    wma_set_mlme_caps(psoc);
    wma_set_mc_cp_caps(psoc);
    wma_set_fwol_caps(psoc);
    wma_set_ll_sap_caps(psoc);
}

// source line 6926
unsafe extern "C" fn wma_register_gtk_offload_event(mut wma_handle: *mut t_wma_handle) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    if (__wma_validate_handle(wma_handle, ((b"wma_register_gtk_offload_event\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((19 as i32)) as u32)) {
        status = wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((31 as i32)) as u32), Some(target_if_pmo_gtk_offload_status_event), (0 as u8));
    }
    return status;
}

// source line 6959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_rx_service_ready_event(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut length: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut param_buf: *mut WMI_SERVICE_READY_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_SERVICE_READY_EVENTID_param_tlvs);
    let mut ev: *mut wmi_service_ready_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_service_ready_event_fixed_param);
    let mut status: u32 = 0 as u32;
    let mut ev_wlan_dbs_hw_mode_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut tgt_cap_info: *mut wlan_psoc_target_capability_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_target_capability_info);
    let mut wlan_res_cfg: *mut target_resource_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut service_bitmap: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_failure: {
        wma_handle = ((handle) as *mut t_wma_handle);
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
        if (__wma_validate_handle(wma_handle, ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
        if (!(!(tgt_hdl).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wlan_res_cfg = target_psoc_get_wlan_res_cfg(tgt_hdl);
        tgt_cap_info = target_psoc_get_target_caps(tgt_hdl);
        service_bitmap = target_psoc_get_service_bitmap(tgt_hdl);
        param_buf = ((cmd_param_info) as *mut WMI_SERVICE_READY_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid arguments\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        ev = (*(param_buf)).fixed_param;
        if (!(!(ev).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid buffer\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc((*(wma_handle)).psoc);
        if (__wmi_validate_handle(wmi_handle, ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA <-- WMI_SERVICE_READY_EVENTID\0".as_ptr()) as *const u8));
        if (((*(ev)).num_dbs_hw_modes) > ((*(param_buf)).num_wlan_dbs_hw_mode_list)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW dbs_hw_mode entry %d more than value %d in TLV hdr\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8), (*(ev)).num_dbs_hw_modes, (*(param_buf)).num_wlan_dbs_hw_mode_list);
            return ((22 as i32)).wrapping_neg();
        }
        ev_wlan_dbs_hw_mode_list = (*(param_buf)).wlan_dbs_hw_mode_list;
        policy_mgr_init_dbs_hw_mode((*(wma_handle)).psoc, (*(ev)).num_dbs_hw_modes, ev_wlan_dbs_hw_mode_list);
        wma_init_scan_fw_mode_config((*(wma_handle)).psoc, (0 as u32), (0 as u32));
        qdf_mem_copy((((((&raw mut (*(wma_handle)).reg_cap)) as *mut HAL_REG_CAPABILITIES)) as *mut core::ffi::c_void), (((*(param_buf)).hal_reg_capabilities) as *const core::ffi::c_void), (((60u64)) as u32));
        (*(wma_handle)).vht_supp_mcs = (*(ev)).vht_supp_mcs;
        (*(wma_handle)).new_hw_mode_index = (*(tgt_cap_info)).default_dbs_hw_mode_index;
        policy_mgr_update_new_hw_mode_index((*(wma_handle)).psoc, (*(tgt_cap_info)).default_dbs_hw_mode_index);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Firmware default hw mode index : %d\0".as_ptr()) as *const u8), (*(tgt_cap_info)).default_dbs_hw_mode_index);
        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Firmware build version : %08x\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8), (*(ev)).fw_build_vers);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"FW fine time meas cap: 0x%x\0".as_ptr()) as *const u8), (*(tgt_cap_info)).wmi_fw_sub_feat_caps);
        (*(wma_handle)).hw_bd_id = (*(ev)).hw_bd_id;
        (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(ev)).hw_bd_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(ev)).hw_bd_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(ev)).hw_bd_info)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(ev)).hw_bd_info)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
        (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (*((((&raw mut (*(ev)).hw_bd_info)) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Board version: %x %x %x %x %x\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8), (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(wma_handle)).hw_bd_info)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
        qdf_mem_copy((((((&raw mut (*(wma_handle)).wmi_service_bitmap)) as *mut u32)) as *mut core::ffi::c_void), ((service_bitmap) as *const core::ffi::c_void), (((128u64)) as u32));
        cdp_cfg_tx_set_is_mgmt_over_wmi_enabled(((soc) as *mut cdp_soc_t), ((wmi_service_enabled(wmi_handle, (((91 as i32)) as u32))) as u8));
        cdp_set_desc_global_pool_size(((soc) as *mut cdp_soc_t), (*(ev)).num_msdu_desc);
        status = wma_register_swba_events((((*(wma_handle)).wmi_handle) as *mut wmi_unified));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register swba beacon event cb\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        (*(wma_handle)).lpss_support = ((wmi_service_enabled(wmi_handle, (((75 as i32)) as u32))) as u8);
        if wmi_service_enabled(wmi_handle, (((218 as i32)) as u32)) {
            wlan_dp_set_fst_in_cmem(((1 as i32)) != 0);
        }
        if wmi_service_enabled(wmi_handle, (((301 as i32)) as u32)) {
            wlan_dp_set_fisa_dynamic_aggr_size_support(((1 as i32)) != 0);
        }
        (*(wma_handle)).ap_arpns_support = ((wmi_service_enabled(wmi_handle, (((87 as i32)) as u32))) as u8);
        if wmi_service_enabled(wmi_handle, (((21 as i32)) as u32)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"FW support CSA offload capability\0".as_ptr()) as *const u8));
            status = wmi_unified_register_event_handler(wmi_handle, (((35 as i32)) as u32), Some(wma_csa_offload_handler), (((2 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register CSA offload event cb\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
                break '__lbl_failure;
            }
        }
        if wmi_service_enabled(wmi_handle, (((91 as i32)) as u32)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Firmware supports management TX over WMI,use WMI interface instead of HTT for management Tx\0".as_ptr()) as *const u8));
            status = wmi_unified_register_event_handler(wmi_handle, (((72 as i32)) as u32), Some(wma_mgmt_tx_completion_handler), (((2 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register MGMT over WMI completion handler\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
                break '__lbl_failure;
            }
            status = wmi_unified_register_event_handler(wmi_handle, (((181 as i32)) as u32), Some(wma_mgmt_tx_bundle_completion_handler), (((2 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register MGMT over WMI completion handler\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
                break '__lbl_failure;
            }
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW does not support WMI_SERVICE_MGMT_TX_WMI, Use HTT interface for Management Tx\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
        }
        status = wma_register_gtk_offload_event(wma_handle);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register GTK offload event cb\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        status = wmi_unified_register_event_handler(wmi_handle, (((13 as i32)) as u32), Some(wma_tbttoffset_update_event_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register WMI_TBTTOFFSET_UPDATE_EVENTID callback\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((128 as i32)) as u32)) {
            status = wmi_unified_register_event_handler(wmi_handle, (((155 as i32)) as u32), Some(wma_rcpi_event_handler), (((2 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register RCPI event handler\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
                break '__lbl_failure;
            }
            (*(wma_handle)).rcpi_enabled = ((1 as i32)) != 0;
        }
        if wmi_service_enabled(wmi_handle, (((115 as i32)) as u32)) {
            (*(wlan_res_cfg)).use_pdev_id = (((1 as i32)) as u32);
        } else {
            (*(wlan_res_cfg)).use_pdev_id = (0 as u32);
        }
        (*(wlan_res_cfg)).max_num_dbs_scan_duty_cycle = (((7 as i32)) as u32);
        status = wmi_unified_register_event_handler(wmi_handle, (((91 as i32)) as u32), Some(wma_log_supported_evt_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register log supported event cb\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        cdp_mark_first_wakeup_packet(((soc) as *mut cdp_soc_t), (0 as u8), ((wmi_service_enabled(wmi_handle, (((121 as i32)) as u32))) as u8));
        (*(wma_handle)).is_dfs_offloaded = wmi_service_enabled(wmi_handle, (((127 as i32)) as u32));
        (*(wma_handle)).nan_datapath_enabled = wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((112 as i32)) as u32));
        (*(wma_handle)).fw_therm_throt_support = wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((35 as i32)) as u32));
        wma_set_component_caps((*(wma_handle)).psoc);
        wma_update_fw_config((*(wma_handle)).psoc, tgt_hdl);
        status = wmi_unified_save_fw_version_cmd(wmi_handle, ((param_buf) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_INIT_CMDID command\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        if wmi_service_enabled(wmi_handle, (((92 as i32)) as u32)) {
            status = qdf_mc_timer_start((((&raw mut (*(wma_handle)).service_ready_ext_timer)) as *mut qdf_mc_timer_s), (((6000 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start the service ready ext timer\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_event\0".as_ptr()) as *const u8));
            }
        }
        (*(wma_handle)).tx_bfee_8ss_enabled = wmi_service_enabled(wmi_handle, (((143 as i32)) as u32));
        (*(wma_handle)).dynamic_nss_chains_support = wmi_service_enabled(wmi_handle, (((160 as i32)) as u32));
        target_psoc_set_num_radios(tgt_hdl, (((1 as i32)) as u8));
        return (0 as i32);
    } // label: failure
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 7256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_caps_for_phyidx_hwmode(mut caps_per_phy: *mut wma_caps_per_phy, mut hw_mode: u32, mut band: u32) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_caps_for_phyidx_hwmode\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut ht_cap_info: i32 = 0 as i32;
    let mut vht_cap_info: i32 = 0 as i32;
    let mut our_hw_mode: u8 = ((hw_mode) as u8);
    let mut num_hw_modes: u8 = 0 as u8;
    let mut hw_mode_config_type: u8 = 0 as u8;
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut tgt_cap_info: *mut wlan_psoc_target_capability_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_target_capability_info);
    let mut total_mac_phy_cnt: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wma_get_caps_for_phyidx_hwmode\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if (!(!(caps_per_phy).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid caps pointer\0".as_ptr()) as *const u8), ((b"wma_get_caps_for_phyidx_hwmode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ht_cap_info = target_if_get_ht_cap_info(tgt_hdl);
    vht_cap_info = target_if_get_vht_cap_info(tgt_hdl);
    num_hw_modes = ((target_psoc_get_num_hw_modes(tgt_hdl)) as u8);
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    tgt_cap_info = target_psoc_get_target_caps(tgt_hdl);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_get_caps_for_phyidx_hwmode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(tgt_cap_info).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid target capabilities handle\0".as_ptr()) as *const u8), ((b"wma_get_caps_for_phyidx_hwmode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((num_hw_modes) != 0)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Invalid number of hw modes, use legacy HT/VHT caps\0".as_ptr()) as *const u8));
        (*(caps_per_phy)).ht_2g = ((ht_cap_info) as u32);
        (*(caps_per_phy)).ht_5g = ((ht_cap_info) as u32);
        (*(caps_per_phy)).vht_2g = ((vht_cap_info) as u32);
        (*(caps_per_phy)).vht_5g = ((vht_cap_info) as u32);
        (*((((&raw mut (*(caps_per_phy)).he_2g)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
        (*((((&raw mut (*(caps_per_phy)).he_2g)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
        (*((((&raw mut (*(caps_per_phy)).he_5g)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
        (*((((&raw mut (*(caps_per_phy)).he_5g)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
        (*(caps_per_phy)).tx_chain_mask_2G = (((*(tgt_cap_info)).txrx_chainmask) & ((((255 as i32)) as u32)));
        (*(caps_per_phy)).rx_chain_mask_2G = (((((*(tgt_cap_info)).txrx_chainmask) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)));
        (*(caps_per_phy)).tx_chain_mask_5G = (((((*(tgt_cap_info)).txrx_chainmask) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)));
        (*(caps_per_phy)).rx_chain_mask_5G = (((((*(tgt_cap_info)).txrx_chainmask) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)));
        return (0 as u32);
    }
    if (!(policy_mgr_is_dbs_enable((*(wma_handle)).psoc))) {
        our_hw_mode = (0 as u8);
    }
    total_mac_phy_cnt = target_psoc_get_total_mac_phy_cnt(tgt_hdl);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((total_mac_phy_cnt) as i32)))) { break '__kf_loop_1; }
            hw_mode_config_type = ((((*(mac_phy_cap).wrapping_offset((i) as isize))).hw_mode_config_type) as u8);
            if ((((((our_hw_mode) as i32)) == ((1 as i32)))) && ((!(((((((hw_mode_config_type) as i32)) == ((1 as i32)))) || (((((hw_mode_config_type) as i32)) == ((5 as i32))))))))) {
                continue '__kf_loop_1;
            }
            if ((((((((band) == ((((1 as i32)) as u32)))) || (((band) == ((0 as u32)))))) && (((((((1 as i32)) as u32)) & (((*(mac_phy_cap).wrapping_offset((i) as isize))).supported_bands))) != 0))) && ((!(((*(caps_per_phy)).tx_chain_mask_2G) != 0)))) {
                (*(caps_per_phy)).ht_2g = ((*(mac_phy_cap).wrapping_offset((i) as isize))).ht_cap_info_2G;
                (*(caps_per_phy)).vht_2g = ((*(mac_phy_cap).wrapping_offset((i) as isize))).vht_cap_info_2G;
                qdf_mem_copy((((((&raw mut (*(caps_per_phy)).he_2g)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(mac_phy_cap).wrapping_offset((i) as isize))).he_cap_info_2G)) as *mut u32)) as *const core::ffi::c_void), (((8u64)) as u32));
                (*(caps_per_phy)).tx_chain_mask_2G = ((*(mac_phy_cap).wrapping_offset((i) as isize))).tx_chain_mask_2G;
                (*(caps_per_phy)).rx_chain_mask_2G = ((*(mac_phy_cap).wrapping_offset((i) as isize))).rx_chain_mask_2G;
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Select 2G capable phyid[%d] chain %d %d ht 0x%x vht 0x%x\0".as_ptr()) as *const u8), ((i) as i32), (*(caps_per_phy)).tx_chain_mask_2G, (*(caps_per_phy)).rx_chain_mask_2G, (*(caps_per_phy)).ht_2g, (*(caps_per_phy)).vht_2g);
            }
            if ((((((((band) == ((((2 as i32)) as u32)))) || (((band) == ((0 as u32)))))) && (((((((2 as i32)) as u32)) & (((*(mac_phy_cap).wrapping_offset((i) as isize))).supported_bands))) != 0))) && ((!(((*(caps_per_phy)).tx_chain_mask_5G) != 0)))) {
                (*(caps_per_phy)).ht_5g = ((*(mac_phy_cap).wrapping_offset((i) as isize))).ht_cap_info_5G;
                (*(caps_per_phy)).vht_5g = ((*(mac_phy_cap).wrapping_offset((i) as isize))).vht_cap_info_5G;
                qdf_mem_copy((((((&raw mut (*(caps_per_phy)).he_5g)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(mac_phy_cap).wrapping_offset((i) as isize))).he_cap_info_5G)) as *mut u32)) as *const core::ffi::c_void), (((8u64)) as u32));
                (*(caps_per_phy)).tx_chain_mask_5G = ((*(mac_phy_cap).wrapping_offset((i) as isize))).tx_chain_mask_5G;
                (*(caps_per_phy)).rx_chain_mask_5G = ((*(mac_phy_cap).wrapping_offset((i) as isize))).rx_chain_mask_5G;
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Select 5G capable phyid[%d] chain %d %d ht 0x%x vht 0x%x\0".as_ptr()) as *const u8), ((i) as i32), (*(caps_per_phy)).tx_chain_mask_5G, (*(caps_per_phy)).rx_chain_mask_5G, (*(caps_per_phy)).ht_5g, (*(caps_per_phy)).vht_5g);
            }
        }
    }
    return (0 as u32);
}

// source line 7385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_is_rx_ldpc_supported_for_channel(mut ch_freq: u32) -> bool {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_is_rx_ldpc_supported_for_channel\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut caps_per_phy: wma_caps_per_phy = { let mut __init: wma_caps_per_phy = core::mem::zeroed();
__init.ht_2g = (0 as u32);
__init };
    let mut band: u32 = 0 as u32;
    let mut status: bool = false;
    let mut num_hw_modes: u8 = 0 as u8;
    if (!(!(wma_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target handle is NULL\0".as_ptr()) as *const u8), ((b"wma_is_rx_ldpc_supported_for_channel\0".as_ptr()) as *const u8));
        return ((16 as i32)) != 0;
    }
    num_hw_modes = ((target_psoc_get_num_hw_modes(tgt_hdl)) as u8);
    if (!(wlan_reg_is_24ghz_ch_freq(ch_freq))) {
        band = (((2 as i32)) as u32);
    } else {
        band = (((1 as i32)) as u32);
    }
    if (((0 as u32)) != (wma_get_caps_for_phyidx_hwmode((((&raw mut (caps_per_phy))) as *mut wma_caps_per_phy), (((1 as i32)) as u32), band))) {
        return ((0 as i32)) != 0;
    }
    if (((0 as i32)) == (((num_hw_modes) as i32))) {
        status = (!((!(((((caps_per_phy).ht_2g) & ((((64 as i32)) as u32)))) != 0))));
    } else {
        if wlan_reg_is_24ghz_ch_freq(ch_freq) {
            status = (!((!(((((caps_per_phy).ht_2g) & ((((4096 as i32)) as u32)))) != 0))));
        } else {
            status = (!((!(((((caps_per_phy).ht_5g) & ((((4096 as i32)) as u32)))) != 0))));
        }
    }
    return status;
}

// source line 7440
unsafe extern "C" fn wma_print_mac_phy_capabilities(mut cap: *mut wlan_psoc_host_mac_phy_caps, mut index: i32) {
    let mut mac_2G: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut mac_5G: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut phy_2G: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut phy_5G: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ppet_2G: wlan_psoc_host_ppe_threshold = core::mem::zeroed::<wlan_psoc_host_ppe_threshold>();
    let mut ppet_5G: wlan_psoc_host_ppe_threshold = core::mem::zeroed::<wlan_psoc_host_ppe_threshold>();
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: index [%d]\0".as_ptr()) as *const u8), index);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: cap for hw_mode_id[%d]\0".as_ptr()) as *const u8), (*(cap)).hw_mode_id);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: pdev_id[%d]\0".as_ptr()) as *const u8), (*(cap)).pdev_id);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: phy_id[%d]\0".as_ptr()) as *const u8), (*(cap)).phy_id);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: hw_mode_config_type[%d]\0".as_ptr()) as *const u8), (*(cap)).hw_mode_config_type);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: supports_11b[%d]\0".as_ptr()) as *const u8), ((wlan_psoc_host_mac_phy_caps::__bf_get_supports_11b(((cap) as *const wlan_psoc_host_mac_phy_caps))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: supports_11g[%d]\0".as_ptr()) as *const u8), ((wlan_psoc_host_mac_phy_caps::__bf_get_supports_11g(((cap) as *const wlan_psoc_host_mac_phy_caps))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: supports_11a[%d]\0".as_ptr()) as *const u8), ((wlan_psoc_host_mac_phy_caps::__bf_get_supports_11a(((cap) as *const wlan_psoc_host_mac_phy_caps))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: supports_11n[%d]\0".as_ptr()) as *const u8), ((wlan_psoc_host_mac_phy_caps::__bf_get_supports_11n(((cap) as *const wlan_psoc_host_mac_phy_caps))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: supports_11ac[%d]\0".as_ptr()) as *const u8), ((wlan_psoc_host_mac_phy_caps::__bf_get_supports_11ac(((cap) as *const wlan_psoc_host_mac_phy_caps))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: supports_11ax[%d]\0".as_ptr()) as *const u8), ((wlan_psoc_host_mac_phy_caps::__bf_get_supports_11ax(((cap) as *const wlan_psoc_host_mac_phy_caps))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: supported_bands[%d]\0".as_ptr()) as *const u8), (*(cap)).supported_bands);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: ampdu_density[%d]\0".as_ptr()) as *const u8), (*(cap)).ampdu_density);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: max_bw_supported_2G[%d]\0".as_ptr()) as *const u8), (*(cap)).max_bw_supported_2G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: ht_cap_info_2G[%d]\0".as_ptr()) as *const u8), (*(cap)).ht_cap_info_2G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: vht_cap_info_2G[0x%0X]\0".as_ptr()) as *const u8), (*(cap)).vht_cap_info_2G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: vht_supp_mcs_2G[0x%0X]\0".as_ptr()) as *const u8), (*(cap)).vht_supp_mcs_2G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: tx_chain_mask_2G[%d]\0".as_ptr()) as *const u8), (*(cap)).tx_chain_mask_2G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: rx_chain_mask_2G[%d]\0".as_ptr()) as *const u8), (*(cap)).rx_chain_mask_2G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: max_bw_supported_5G[%d]\0".as_ptr()) as *const u8), (*(cap)).max_bw_supported_5G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: ht_cap_info_5G[%d]\0".as_ptr()) as *const u8), (*(cap)).ht_cap_info_5G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: vht_cap_info_5G[0x%0X]\0".as_ptr()) as *const u8), (*(cap)).vht_cap_info_5G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: vht_supp_mcs_5G[0x%0X]\0".as_ptr()) as *const u8), (*(cap)).vht_supp_mcs_5G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: tx_chain_mask_5G[%d]\0".as_ptr()) as *const u8), (*(cap)).tx_chain_mask_5G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: rx_chain_mask_5G[%d]\0".as_ptr()) as *const u8), (*(cap)).rx_chain_mask_5G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: he_cap_info_2G[0][%08x]\0".as_ptr()) as *const u8), (*((((&raw mut (*(cap)).he_cap_info_2G)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: he_cap_info_2G[1][%08x]\0".as_ptr()) as *const u8), (*((((&raw mut (*(cap)).he_cap_info_2G)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: he_supp_mcs_2G[%08x]\0".as_ptr()) as *const u8), (*(cap)).he_supp_mcs_2G);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: he_cap_info_5G[0][%08x]\0".as_ptr()) as *const u8), (*((((&raw mut (*(cap)).he_cap_info_5G)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: he_cap_info_5G[1][%08x]\0".as_ptr()) as *const u8), (*((((&raw mut (*(cap)).he_cap_info_5G)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"\t: he_supp_mcs_5G[%08x]\0".as_ptr()) as *const u8), (*(cap)).he_supp_mcs_5G);
    qdf_mem_copy((((((&raw mut (mac_2G))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(cap)).he_cap_info_2G)) as *mut u32)) as *const core::ffi::c_void), (((8u64)) as u32));
    qdf_mem_copy((((((&raw mut (mac_5G))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(cap)).he_cap_info_5G)) as *mut u32)) as *const core::ffi::c_void), (((8u64)) as u32));
    qdf_mem_copy((((((&raw mut (phy_2G))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(cap)).he_cap_phy_info_2G)) as *mut u32)) as *const core::ffi::c_void), (((12 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (phy_5G))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(cap)).he_cap_phy_info_5G)) as *mut u32)) as *const core::ffi::c_void), (((12 as i32)) as u32));
    ppet_2G = (*(cap)).he_ppet2G;
    ppet_5G = (*(cap)).he_ppet5G;
    wma_print_he_mac_cap_w1((*((((&raw mut (mac_2G))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    wma_print_he_mac_cap_w2((*((((&raw mut (mac_2G))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    wma_print_he_phy_cap((((&raw mut (phy_2G))) as *mut u32));
    wma_print_he_ppet((((((&raw mut (ppet_2G))) as *mut wlan_psoc_host_ppe_threshold)) as *mut core::ffi::c_void));
    wma_print_he_mac_cap_w1((*((((&raw mut (mac_5G))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    wma_print_he_mac_cap_w1((*((((&raw mut (mac_5G))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    wma_print_he_phy_cap((((&raw mut (phy_5G))) as *mut u32));
    wma_print_he_ppet((((((&raw mut (ppet_5G))) as *mut wlan_psoc_host_ppe_threshold)) as *mut core::ffi::c_void));
}

// source line 7507
unsafe extern "C" fn wma_print_populate_soc_caps(mut tgt_hdl: *mut target_psoc_info) {
    let mut i: i32 = 0 as i32;
    let mut num_hw_modes: i32 = 0 as i32;
    let mut total_mac_phy_cnt: i32 = 0 as i32;
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut tmp: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    num_hw_modes = target_psoc_get_num_hw_modes(tgt_hdl);
    total_mac_phy_cnt = ((target_psoc_get_total_mac_phy_cnt(tgt_hdl)) as i32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"num of hw modes [%d]\0".as_ptr()) as *const u8), num_hw_modes);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"num mac_phy_cnt [%d]\0".as_ptr()) as *const u8), total_mac_phy_cnt);
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_print_populate_soc_caps\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"<====== HW mode cap printing starts ======>\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (total_mac_phy_cnt))) { break '__kf_loop_1; }
            if !(((((mac_phy_cap).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_mac_phy_caps)).is_null() {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"====>: hw mode id[%d], phy id[%d]\0".as_ptr()) as *const u8), ((*(mac_phy_cap).wrapping_offset((i) as isize))).hw_mode_id, ((*(mac_phy_cap).wrapping_offset((i) as isize))).phy_id);
                tmp = ((((mac_phy_cap).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
                wma_print_mac_phy_capabilities(tmp, i);
            }
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"<====== HW mode cap printing ends ======>\n\0".as_ptr()) as *const u8));
}

// source line 7549
unsafe extern "C" fn wma_update_hw_mode_list(mut wma_handle: *mut t_wma_handle, mut tgt_hdl: *mut target_psoc_info) -> u32 {
    let mut tmp: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut i: u32 = 0 as u32;
    let mut hw_config_type: u32 = 0 as u32;
    let mut j: u32 = (0 as u32);
    let mut new_supported_band: u32 = (0 as u32);
    let mut supported_band_update_failure: bool = ((0 as i32)) != 0;
    let mut tgt_cap_info: *mut wlan_psoc_target_capability_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_target_capability_info);
    let mut num_hw_modes: i32 = 0 as i32;
    if (__wma_validate_handle(wma_handle, ((b"wma_update_hw_mode_list\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    num_hw_modes = target_psoc_get_num_hw_modes(tgt_hdl);
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    tgt_cap_info = target_psoc_get_target_caps(tgt_hdl);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_phy_cap Null\0".as_ptr()) as *const u8), ((b"wma_update_hw_mode_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Num modes:%d\0".as_ptr()) as *const u8), num_hw_modes);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_hw_modes) as u32)))) { break '__kf_loop_1; }
            tmp = ((((mac_phy_cap).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
            hw_config_type = (((*(tmp)).hw_mode_config_type) as u32);
            if ((wma_update_supported_bands((*(tmp)).supported_bands, (((&raw mut (new_supported_band))) as *mut u32))) != ((0 as u32))) {
                supported_band_update_failure = ((1 as i32)) != 0;
            }
            if ((((((((hw_config_type) == ((((1 as i32)) as u32)))) || (((hw_config_type) == ((((2 as i32)) as u32)))))) || (((hw_config_type) == ((((3 as i32)) as u32)))))) || (((hw_config_type) == ((((5 as i32)) as u32))))) {
                tmp = ((((mac_phy_cap).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
                if (((0 as u32)) != (wma_update_supported_bands((*(tmp)).supported_bands, (((&raw mut (new_supported_band))) as *mut u32)))) {
                    supported_band_update_failure = ((1 as i32)) != 0;
                }
            }
        }
    }
    if (!(supported_band_update_failure)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"updating supported band from old[%d] to new[%d]\0".as_ptr()) as *const u8), target_if_get_phy_capability(tgt_hdl), new_supported_band);
        target_if_set_phy_capability(tgt_hdl, ((new_supported_band) as i32));
    }
    if (((0 as u32)) != (policy_mgr_update_hw_mode_list((*(wma_handle)).psoc, tgt_hdl))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to update policy manager\0".as_ptr()) as *const u8), ((b"wma_update_hw_mode_list\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 7611
unsafe extern "C" fn wma_init_wifi_pos_dma_rings(mut wma_handle: *mut t_wma_handle, mut num_mac: u8, mut buf: *mut core::ffi::c_void) {
    let mut hif_ctx: *mut hif_opaque_softc = ((__cds_get_context((((61 as i32)) as u32), ((b"wma_init_wifi_pos_dma_rings\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    let mut hal_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(hif_ctx).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hif context\0".as_ptr()) as *const u8), ((b"wma_init_wifi_pos_dma_rings\0".as_ptr()) as *const u8));
        return;
    }
    hal_soc = hif_get_hal_handle(hif_ctx);
    wifi_pos_init_cir_cfr_rings((*(wma_handle)).psoc, hal_soc, num_mac, buf);
}

// source line 7640
unsafe extern "C" fn wma_populate_soc_caps(mut wma_handle: *mut t_wma_handle, mut tgt_hdl: *mut target_psoc_info, mut param_buf: *mut WMI_SERVICE_READY_EXT_EVENTID_param_tlvs) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    wma_init_wifi_pos_dma_rings(wma_handle, (((*(param_buf)).num_oem_dma_ring_caps) as u8), (((*(param_buf)).oem_dma_ring_caps) as *mut core::ffi::c_void));
    wma_print_populate_soc_caps(tgt_hdl);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
}

// source line 7664
unsafe extern "C" fn wma_init_dbr_params(mut wma_handle: *mut t_wma_handle) {
    let mut hif_ctx: *mut hif_opaque_softc = ((__cds_get_context((((61 as i32)) as u32), ((b"wma_init_dbr_params\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    let mut hal_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(hif_ctx).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hif context\0".as_ptr()) as *const u8), ((b"wma_init_dbr_params\0".as_ptr()) as *const u8));
        return;
    }
    hal_soc = hif_get_hal_handle(hif_ctx);
    direct_buf_rx_target_attach((*(wma_handle)).psoc, hal_soc, (*(wma_handle)).qdf_dev);
}

// source line 7706
unsafe extern "C" fn wma_set_coex_res_cfg(mut wma_handle: *mut t_wma_handle, mut wmi_handle: *mut wmi_unified, mut wlan_res_cfg: *mut target_resource_config) {
}

// source line 7713
unsafe extern "C" fn wma_update_hw_mode_config(mut wma_handle: *mut t_wma_handle, mut tgt_hdl: *mut target_psoc_info) {
    let mut conc_scan_config_bits: u32 = 0 as u32;
    let mut fw_config_bits: u32 = 0 as u32;
    fw_config_bits = ((target_if_get_fw_config_bits(tgt_hdl)) as u32);
    conc_scan_config_bits = ((target_if_get_conc_scan_config_bits(tgt_hdl)) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Defaults: scan config:%x FW mode config:%x\0".as_ptr()) as *const u8), conc_scan_config_bits, fw_config_bits);
    if (((((wma_is_dbs_mandatory((*(wma_handle)).psoc, tgt_hdl)) as i32)) != 0) && ((((policy_mgr_is_dual_mac_disabled_in_ini((*(wma_handle)).psoc)) as i32)) != 0)) {
        policy_mgr_set_dual_mac_feature((*(wma_handle)).psoc, (((6 as i32)) as u8));
        policy_mgr_set_ch_select_plcy((*(wma_handle)).psoc, (((3 as i32)) as u32));
    }
    wma_init_scan_fw_mode_config((*(wma_handle)).psoc, conc_scan_config_bits, fw_config_bits);
}

// source line 7737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_rx_service_ready_ext2_event(mut handle: *mut core::ffi::c_void, mut ev: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut wlan_res_cfg: *mut target_resource_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    if (__wma_validate_handle(wma_handle, ((b"wma_rx_service_ready_ext2_event\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_ext2_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_res_cfg = target_psoc_get_wlan_res_cfg(tgt_hdl);
    if wlan_mlme_is_multipass_sap((*(wma_handle)).psoc) {
        (*(wlan_res_cfg)).max_num_group_keys = (((16 as i32)) as u32);
    }
    status = policy_mgr_update_sbs_freq((*(wma_handle)).psoc, tgt_hdl);
    if (((0 as u32)) != (status)) {
        return ((22 as i32)).wrapping_neg();
    }
    wma_update_hw_mode_config(wma_handle, tgt_hdl);
    return (0 as i32);
}

// source line 7777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_rx_service_ready_ext_event(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut length: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_SERVICE_READY_EXT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_SERVICE_READY_EXT_EVENTID_param_tlvs);
    let mut ev: *mut wmi_service_ready_ext_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_service_ready_ext_event_fixed_param);
    let mut ret: u32 = 0 as u32;
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut tgt_cap_info: *mut wlan_psoc_target_capability_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_target_capability_info);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_rx_service_ready_ext_event\0".as_ptr()) as *const u8));
    let mut wlan_res_cfg: *mut target_resource_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    if (__wma_validate_handle(wma_handle, ((b"wma_rx_service_ready_ext_event\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc((*(wma_handle)).psoc);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_rx_service_ready_ext_event\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_ext_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_res_cfg = target_psoc_get_wlan_res_cfg(tgt_hdl);
    param_buf = ((event) as *mut WMI_SERVICE_READY_EXT_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_ext_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ev = (*(param_buf)).fixed_param;
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid buffer\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_ext_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA <-- WMI_SERVICE_READY_EXT_EVENTID\0".as_ptr()) as *const u8));
    tgt_cap_info = target_psoc_get_target_caps(tgt_hdl);
    ret = qdf_mc_timer_stop((((&raw mut (*(wma_handle)).service_ready_ext_timer)) as *mut qdf_mc_timer_s));
    if (!((((0 as u32)) == (ret)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop the service ready ext timer\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_ext_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wma_populate_soc_caps(wma_handle, tgt_hdl, param_buf);
    ret = wma_update_hw_mode_list(wma_handle, tgt_hdl);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update hw mode list\0".as_ptr()) as *const u8), ((b"wma_rx_service_ready_ext_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA --> WMI_INIT_CMDID\0".as_ptr()) as *const u8));
    wma_update_hw_mode_config(wma_handle, tgt_hdl);
    target_psoc_set_num_radios(tgt_hdl, (((1 as i32)) as u8));
    wlan_dp_update_peer_map_unmap_version(((target_resource_config::__fld_ptr_peer_map_unmap_version(((wlan_res_cfg) as *mut target_resource_config))) as *mut u8));
    if (((((4 as i32)) as u32)) == (cds_get_conparam())) {
        (*(wlan_res_cfg)).con_mode_monitor = ((1 as i32)) != 0;
    } else {
        (*(wlan_res_cfg)).con_mode_monitor = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((161 as i32)) as u32)) {
        cdp_cfg_set_new_htt_msg_format(((soc) as *mut cdp_soc_t), (((1 as i32)) as u8));
        target_resource_config::__bf_set_new_htt_msg_format(((wlan_res_cfg) as *mut target_resource_config), (((1 as i32)) as u32));
    } else {
        cdp_cfg_set_new_htt_msg_format(((soc) as *mut cdp_soc_t), (0 as u8));
        target_resource_config::__bf_set_new_htt_msg_format(((wlan_res_cfg) as *mut target_resource_config), (0 as u32));
    }
    if (((((((((5 as i32)) as u32)) != (cds_get_conparam()))) && ((ucfg_mlme_get_peer_unmap_conf((*(wma_handle)).psoc)) != 0))) && ((((wmi_service_enabled(wmi_handle, (((162 as i32)) as u32))) as i32)) != 0)) {
        target_resource_config::__bf_set_peer_unmap_conf_support(((wlan_res_cfg) as *mut target_resource_config), (((1 as i32)) as u32));
        cdp_cfg_set_peer_unmap_conf_support(((soc) as *mut cdp_soc_t), ((1 as i32)) != 0);
    } else {
        target_resource_config::__bf_set_peer_unmap_conf_support(((wlan_res_cfg) as *mut target_resource_config), (0 as u32));
        cdp_cfg_set_peer_unmap_conf_support(((soc) as *mut cdp_soc_t), ((0 as i32)) != 0);
    }
    if ((((((*(wma_handle)).enable_tx_compl_tsf64) as i32)) != 0) && ((((wmi_service_enabled(wmi_handle, (((181 as i32)) as u32))) as i32)) != 0)) {
        (*(wlan_res_cfg)).tstamp64_en = ((1 as i32)) != 0;
        cdp_cfg_set_tx_compl_tsf64(((soc) as *mut cdp_soc_t), (((1 as i32)) as u8));
    } else {
        (*(wlan_res_cfg)).tstamp64_en = ((0 as i32)) != 0;
        cdp_cfg_set_tx_compl_tsf64(((soc) as *mut cdp_soc_t), (0 as u8));
    }
    if (((((ucfg_is_ftm_time_sync_enable((*(wma_handle)).psoc)) as i32)) != 0) && ((((wmi_service_enabled(wmi_handle, (((197 as i32)) as u32))) as i32)) != 0)) {
        (*(wlan_res_cfg)).time_sync_ftm = ((1 as i32)) != 0;
        ucfg_ftm_time_sync_set_enable((*(wma_handle)).psoc, ((1 as i32)) != 0);
    } else {
        (*(wlan_res_cfg)).time_sync_ftm = ((0 as i32)) != 0;
        ucfg_ftm_time_sync_set_enable((*(wma_handle)).psoc, ((0 as i32)) != 0);
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((194 as i32)) as u32)) {
        ucfg_nan_set_vdev_creation_supp_by_fw((*(wma_handle)).psoc, ((1 as i32)) != 0);
    }
    if (!(wmi_service_enabled(wmi_handle, (((85 as i32)) as u32)))) {
        (*(wma_handle)).new_hw_mode_index = (*(tgt_cap_info)).default_dbs_hw_mode_index;
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((67 as i32)) as u32)) {
        if (((((((ucfg_nan_is_vdev_creation_allowed((*(wma_handle)).psoc)) as i32)) != 0) || ((((((5 as i32)) as u32)) == (cds_get_conparam()))))) || ((!(cfg_nan_get_enable((*(wma_handle)).psoc))))) {
            (*(wlan_res_cfg)).nan_separate_iface_support = ((1 as i32)) != 0;
        } else {
            { let __lp = ((&raw mut (*(wlan_res_cfg)).num_vdevs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            wma_update_num_peers_tids(wma_handle, wlan_res_cfg);
        }
    }
    if ((((ucfg_pkt_capture_get_mode((*(wma_handle)).psoc)) != ((0 as u32)))) && ((((wmi_service_enabled(wmi_handle, (((193 as i32)) as u32))) as i32)) != 0)) {
        target_resource_config::__bf_set_pktcapture_support(((wlan_res_cfg) as *mut target_resource_config), (((1 as i32)) as u32));
    } else {
        target_resource_config::__bf_set_pktcapture_support(((wlan_res_cfg) as *mut target_resource_config), (0 as u32));
    }
    (*(wlan_res_cfg)).max_peer_ext_stats = (0 as u32);
    if wmi_service_enabled(wmi_handle, (((245 as i32)) as u32)) {
        (*(wlan_res_cfg)).sae_eapol_offload = ((1 as i32)) != 0;
    } else {
        (*(wlan_res_cfg)).sae_eapol_offload = ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"num_vdevs: %u\0".as_ptr()) as *const u8), (*(wlan_res_cfg)).num_vdevs);
    wma_init_dbr_params(wma_handle);
    wma_set_coex_res_cfg(wma_handle, wmi_handle, wlan_res_cfg);
    target_if_mgmt_rx_srng_update_support((*(wma_handle)).psoc, wmi_handle);
    return (0 as i32);
}

// source line 7959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_rx_ready_event(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut length: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_READY_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_READY_EVENTID_param_tlvs);
    let mut ev: *mut wmi_ready_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ready_event_fixed_param);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    param_buf = ((cmd_param_info) as *mut WMI_READY_EVENTID_param_tlvs);
    if (!(((!(wma_handle).is_null()) && (!(param_buf).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid arguments\0".as_ptr()) as *const u8), ((b"wma_rx_ready_event\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA <-- WMI_READY_EVENTID\0".as_ptr()) as *const u8));
    if wma_is_feature_set_supported(wma_handle) {
        wma_send_feature_set_cmd(wma_handle);
    }
    ev = (*(param_buf)).fixed_param;
    (*(wma_handle)).sub_20_support = wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((118 as i32)) as u32));
    (*(wma_handle)).wmi_ready = ((1 as i32)) != 0;
    (*(wma_handle)).wlan_init_status = (*(ev)).status;
    if (*(wma_handle)).is_dfs_offloaded {
        wmi_unified_dfs_phyerr_offload_en_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (0 as u32));
    }
    {
        (*((((&raw mut (*(wma_handle)).myaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).myaddr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).myaddr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).myaddr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).myaddr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).myaddr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    {
        (*((((&raw mut (*(wma_handle)).hwaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).hwaddr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).hwaddr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).hwaddr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).hwaddr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (*(wma_handle)).hwaddr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    ret = wma_update_hdd_cfg(wma_handle);
    if (ret) != 0 {
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 8012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_wait_for_ready_event(mut handle: *mut core::ffi::c_void) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    let mut tgt_hdl: *mut target_psoc_info = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wma_wait_for_ready_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = qdf_wait_for_event_completion((((&raw mut ((*(tgt_hdl)).info).event)) as *mut qdf_evt), (((6000 as i32)) as u32));
    if (!(((*(tgt_hdl)).info).wmi_ready)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in pdev creation\0".as_ptr()) as *const u8), ((b"wma_wait_for_ready_event\0".as_ptr()) as *const u8));
        if (((!(cds_is_driver_recovering()))) || ((!(cds_is_fw_down())))) {
        }
        return (((4 as i32)) as u32);
    }
    if ((status) == ((((15 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Timeout waiting for FW ready event\0".as_ptr()) as *const u8), ((b"wma_wait_for_ready_event\0".as_ptr()) as *const u8));
    } else {
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to wait for FW ready event; status:%u\0".as_ptr()) as *const u8), ((b"wma_wait_for_ready_event\0".as_ptr()) as *const u8), status);
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: FW ready event received\0".as_ptr()) as *const u8), ((b"wma_wait_for_ready_event\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 8051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_ppsconfig(mut vdev_id: u8, mut pps_param: u16, mut val: i32) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut ret: i32 = 0 as i32;
    let mut pps_val: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_ppsconfig\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
                ret = ((5 as i32)).wrapping_neg();
                if (!(!(wma).is_null())) {
                    return (((4 as i32)) as u32);
                }
                match ((((pps_param) as i32)) as i128) {
                    1 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    2 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    3 => '__kf_sw_1: {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_0
            1 => {
                pps_val = ((((((((val) << (((31 as i32)) as u32))) as u32)) & ((4294901760 as u32)))) | ((1 as u32)));
                __kforge_lbl = 4; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            2 => {
                pps_val = ((((((((val) << (((31 as i32)) as u32))) as u32)) & ((4294901760 as u32)))) | ((2 as u32)));
                __kforge_lbl = 4; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            3 => {
                pps_val = ((((((((val) << (((31 as i32)) as u32))) as u32)) & ((4294901760 as u32)))) | ((64 as u32)));
                __kforge_lbl = 4; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: pkt_pwr_save_config
            4 => {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id:%d val:0x%x pps_val:0x%x\0".as_ptr()) as *const u8), ((vdev_id) as i32), val, pps_val);
                ret = ((wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((46 as i32)) as u32), pps_val)) as i32);
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_3
            5 => {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: INVALID PPS CONFIG\0".as_ptr()) as *const u8), ((b"wma_set_ppsconfig\0".as_ptr()) as *const u8));
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            6 => {
                return (((if (ret) != 0 { (16 as i32) } else { (0 as i32) })) as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 8127
unsafe extern "C" fn wma_process_set_mas(mut wma: *mut t_wma_handle, mut mas_val: *mut u32) -> u32 {
    let mut val: u32 = 0 as u32;
    if (((!(!(wma).is_null()))) || ((!(!(mas_val).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input to enable/disable MAS\0".as_ptr()) as *const u8), ((b"wma_process_set_mas\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    val = (*(mas_val));
    if (((0 as u32)) != (wma_set_enable_disable_mcc_adaptive_scheduler(val))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to enable/disable MAS\0".as_ptr()) as *const u8), ((b"wma_process_set_mas\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Value is %d\0".as_ptr()) as *const u8), val);
    return (0 as u32);
}

// source line 8158
unsafe extern "C" fn wma_process_set_miracast(mut wma: *mut t_wma_handle, mut miracast_val: *mut u32) -> u32 {
    if (((!(!(wma).is_null()))) || ((!(!(miracast_val).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input to store miracast value\0".as_ptr()) as *const u8), ((b"wma_process_set_miracast\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(wma)).miracast_value = (*(miracast_val));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Miracast value is %d\0".as_ptr()) as *const u8), (*(wma)).miracast_value);
    return (0 as u32);
}

// source line 8182
unsafe extern "C" fn wma_config_stats_factor(mut wma: *mut t_wma_handle, mut avg_factor: *mut sir_stats_avg_factor) -> u32 {
    let mut ret: u32 = 0 as u32;
    if (((!(!(wma).is_null()))) || ((!(!(avg_factor).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input of stats avg factor\0".as_ptr()) as *const u8), ((b"wma_config_stats_factor\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), (((*(avg_factor)).vdev_id) as u32), (((75 as i32)) as u32), (((*(avg_factor)).stats_avg_factor) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set avg_factor for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_config_stats_factor\0".as_ptr()) as *const u8), (((*(avg_factor)).vdev_id) as i32));
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set stats_avg_factor %d for vdev_id %d\0".as_ptr()) as *const u8), (((*(avg_factor)).stats_avg_factor) as i32), (((*(avg_factor)).vdev_id) as i32));
    return ret;
}

// source line 8217
unsafe extern "C" fn wma_config_guard_time(mut wma: *mut t_wma_handle, mut guard_time: *mut sir_guard_time_request) -> u32 {
    let mut ret: u32 = 0 as u32;
    if (((!(!(wma).is_null()))) || ((!(!(guard_time).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input of guard time\0".as_ptr()) as *const u8), ((b"wma_config_guard_time\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), (((*(guard_time)).vdev_id) as u32), (((74 as i32)) as u32), (*(guard_time)).guard_time);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set guard time for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_config_guard_time\0".as_ptr()) as *const u8), (((*(guard_time)).vdev_id) as i32));
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set guard time %d for vdev_id %d\0".as_ptr()) as *const u8), (*(guard_time)).guard_time, (((*(guard_time)).vdev_id) as i32));
    return ret;
}

// source line 8252
unsafe extern "C" fn wma_enable_specific_fw_logs(mut wma_handle: *mut t_wma_handle, mut start_log: *mut sir_wifi_start_log) {
    if (!(!(start_log).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: start_log pointer is NULL\0".as_ptr()) as *const u8), ((b"wma_enable_specific_fw_logs\0".as_ptr()) as *const u8));
        return;
    }
    if (__wma_validate_handle(wma_handle, ((b"wma_enable_specific_fw_logs\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    if (!((((((*(start_log)).ring_id) == ((((1 as i32)) as u32)))) || ((((*(start_log)).ring_id) == ((((4 as i32)) as u32))))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Not connectivity or fw debug ring: %d\0".as_ptr()) as *const u8), (*(start_log)).ring_id);
        return;
    }
    wmi_unified_enable_specific_fw_logs_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((start_log) as *mut wmi_wifi_start_log));
}

// source line 8287
unsafe extern "C" fn wma_set_wifi_start_packet_stats(mut wma_handle: *mut core::ffi::c_void, mut start_log: *mut sir_wifi_start_log) {
}

// source line 8367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_flush_logs_to_fw(mut wma_handle: *mut t_wma_handle) {
    let mut status: u32 = wmi_unified_flush_logs_to_fw_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified));
    if (((0 as u32)) != (status)) {
        return;
    }
    status = qdf_mc_timer_start((((&raw mut (*(wma_handle)).log_completion_timer)) as *mut qdf_mc_timer_s), (((500 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start the log completion timer\0".as_ptr()) as *const u8), ((b"wma_send_flush_logs_to_fw\0".as_ptr()) as *const u8));
    }
}

// source line 8391
unsafe extern "C" fn wma_update_tx_fail_cnt_th(mut wma: *mut t_wma_handle, mut tx_fail_cnt_th: *mut sme_tx_fail_cnt_threshold) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut tx_fail_disconn_th: u32 = 0 as u32;
    let mut ret: i32 = ((5 as i32)).wrapping_neg();
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma, ((b"wma_update_tx_fail_cnt_th\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_update_tx_fail_cnt_th\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    vdev_id = (*(tx_fail_cnt_th)).session_id;
    tx_fail_disconn_th = (*(tx_fail_cnt_th)).tx_fail_cnt_threshold;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set TX pkt fail count threshold  vdevId %d count %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), tx_fail_disconn_th);
    ret = ((wma_vdev_set_param(wmi_handle, ((vdev_id) as u32), (((76 as i32)) as u32), tx_fail_disconn_th)) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send TX pkt fail count threshold command\0".as_ptr()) as *const u8), ((b"wma_update_tx_fail_cnt_th\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 8444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_sta_inactivity_timeout(mut wma: *mut t_wma_handle, mut sta_inactivity_timer: *mut sme_sta_inactivity_timeout) {
    let mut vdev_id: u8 = 0 as u8;
    let mut max_unresponsive_time: u32 = 0 as u32;
    let mut min_inactive_time: u32 = 0 as u32;
    let mut max_inactive_time: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut setparam: [dev_set_param; 4] = core::mem::zeroed::<[dev_set_param; 4]>();
    let mut index: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        setparam = core::mem::zeroed::<[dev_set_param; 4]>();
        index = (0 as u8);
        status = (((16 as i32)) as u32);
        if (__wma_validate_handle(wma, ((b"wma_update_sta_inactivity_timeout\0".as_ptr()) as *const u8))) != 0 {
            return;
        }
        wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
        if (__wmi_validate_handle(wmi_handle, ((b"wma_update_sta_inactivity_timeout\0".as_ptr()) as *const u8))) != 0 {
            return;
        }
        vdev_id = (*(sta_inactivity_timer)).session_id;
        max_unresponsive_time = (*(sta_inactivity_timer)).sta_inactivity_timeout;
        max_inactive_time = ((max_unresponsive_time).wrapping_mul((0 as u32)));
        min_inactive_time = ((max_unresponsive_time).wrapping_sub(max_inactive_time));
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((40 as i32)) as u32), min_inactive_time, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((4 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set wmi_vdev_param_ap_keepalive_min_idle_inactive_time_secs\0".as_ptr()) as *const u8), ((b"wma_update_sta_inactivity_timeout\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((41 as i32)) as u32), min_inactive_time, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((4 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set wmi_vdev_param_ap_keepalive_max_idle_inactive_secs\0".as_ptr()) as *const u8), ((b"wma_update_sta_inactivity_timeout\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((40 as i32)) as u32), max_inactive_time, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((4 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set wmi_vdev_param_ap_keepalive_min_idle_inactive_time_secs\0".as_ptr()) as *const u8), ((b"wma_update_sta_inactivity_timeout\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((42 as i32)) as u32), max_unresponsive_time, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((4 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set wmi_vdev_param_ap_keepalive_max_unresponsive_time_secs\0".as_ptr()) as *const u8), ((b"wma_update_sta_inactivity_timeout\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = wma_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), vdev_id, (((&raw mut (setparam))) as *mut dev_set_param), index);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send idle_inactive,unresponsive time vdev set params\0".as_ptr()) as *const u8), ((b"wma_update_sta_inactivity_timeout\0".as_ptr()) as *const u8));
        }
    } // label: error
    return;
}

// source line 8571
#[inline(always)]
unsafe extern "C" fn wma_send_wow_pulse_cmd(mut wma_handle: *mut t_wma_handle, mut wow_pulse_cmd: *mut wow_pulse_mode) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 8587
unsafe extern "C" fn wma_process_power_debug_stats_req(mut wma_handle: *mut t_wma_handle) -> u32 {
    let mut cmd: *mut wmi_pdev_get_chip_power_stats_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_get_chip_power_stats_cmd_fixed_param);
    let mut len: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    if (__wma_validate_handle(wma_handle, ((b"wma_process_power_debug_stats_req\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    len = (((8u64)) as i32);
    buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_process_power_debug_stats_req\0".as_ptr()) as *const u8), (((8599 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_pdev_get_chip_power_stats_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (37093380 as u32);
    (*(cmd)).pdev_id = (0 as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"POWER_DEBUG_STATS - Get Request Params; Pdev id - %d\0".as_ptr()) as *const u8), (*(cmd)).pdev_id);
    ret = ((wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((16422 as i32)) as u32), ((b"wma_process_power_debug_stats_req\0".as_ptr()) as *const u8), (((8615 as i32)) as u32))) as i32);
    if (ret) != 0 {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 8629
unsafe extern "C" fn wma_process_beacon_debug_stats_req(mut wma_handle: *mut t_wma_handle, mut vdev_id: *mut u32) -> u32 {
    let mut cmd: *mut wmi_vdev_get_bcn_recv_stats_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_bcn_recv_stats_cmd_fixed_param);
    let mut len: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    if (__wma_validate_handle(wma_handle, ((b"wma_process_beacon_debug_stats_req\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    len = (((8u64)) as i32);
    buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_process_beacon_debug_stats_req\0".as_ptr()) as *const u8), (((8643 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_vdev_get_bcn_recv_stats_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (50593796 as u32);
    (*(cmd)).vdev_id = (*(vdev_id));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"BEACON_DEBUG_STATS - Get Request Params; vdev id - %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id);
    ret = ((wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((20514 as i32)) as u32), ((b"wma_process_beacon_debug_stats_req\0".as_ptr()) as *const u8), (((8659 as i32)) as u32))) as i32);
    if (ret) != 0 {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 8683
unsafe extern "C" fn wma_set_arp_req_stats(mut handle: *mut core::ffi::c_void, mut req_buf: *mut set_arp_stats_params) {
    let mut status: u32 = 0 as u32;
    let mut arp_stats: *mut set_arp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut set_arp_stats);
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    '__lbl_release_ref: {
        wma_handle = ((handle) as *mut t_wma_handle);
        if (__wma_validate_handle(wma_handle, ((b"wma_set_arp_req_stats\0".as_ptr()) as *const u8))) != 0 {
            return;
        }
        wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
        if (__wmi_validate_handle(wmi_handle, ((b"wma_set_arp_req_stats\0".as_ptr()) as *const u8))) != 0 {
            return;
        }
        if (!(wma_is_vdev_valid((*(req_buf)).vdev_id))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id:%d is not active\0".as_ptr()) as *const u8), ((b"wma_set_arp_req_stats\0".as_ptr()) as *const u8), (*(req_buf)).vdev_id);
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma_handle)).psoc, (((*(req_buf)).vdev_id) as u8), (((8 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't get vdev by vdev_id:%d\0".as_ptr()) as *const u8), ((b"wma_set_arp_req_stats\0".as_ptr()) as *const u8), (*(req_buf)).vdev_id);
            return;
        }
        if (!(wma_is_vdev_up((((*(req_buf)).vdev_id) as u8)))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev id:%d is not started\0".as_ptr()) as *const u8), (*(req_buf)).vdev_id);
            break '__lbl_release_ref;
        }
        arp_stats = ((req_buf) as *mut set_arp_stats);
        status = wmi_unified_set_arp_stats_req(wmi_handle, arp_stats);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set arp stats to FW\0".as_ptr()) as *const u8), ((b"wma_set_arp_req_stats\0".as_ptr()) as *const u8));
        }
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
}

// source line 8733
unsafe extern "C" fn wma_get_arp_req_stats(mut handle: *mut core::ffi::c_void, mut req_buf: *mut get_arp_stats_params) {
    let mut status: u32 = 0 as u32;
    let mut arp_stats: *mut get_arp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut get_arp_stats);
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_get_arp_req_stats\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_get_arp_req_stats\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    if (!(wma_is_vdev_valid((*(req_buf)).vdev_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id:%d is not active\0".as_ptr()) as *const u8), ((b"wma_get_arp_req_stats\0".as_ptr()) as *const u8), (*(req_buf)).vdev_id);
        return;
    }
    arp_stats = ((req_buf) as *mut get_arp_stats);
    status = wmi_unified_get_arp_stats_req(wmi_handle, arp_stats);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send get arp stats to FW\0".as_ptr()) as *const u8), ((b"wma_get_arp_req_stats\0".as_ptr()) as *const u8));
    }
}

// source line 8766
unsafe extern "C" fn wma_set_del_pmkid_cache(mut handle: *mut core::ffi::c_void, mut pmk_cache: *mut wmi_unified_pmk_cache) {
    let mut status: u32 = 0 as u32;
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_set_del_pmkid_cache\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_set_del_pmkid_cache\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    status = wmi_unified_set_del_pmkid_cache(wmi_handle, pmk_cache);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send set/del pmkid cmd to fw\0".as_ptr()) as *const u8), ((b"wma_set_del_pmkid_cache\0".as_ptr()) as *const u8));
    }
}

// source line 8795
unsafe extern "C" fn wma_send_invoke_neighbor_report(mut handle: *mut core::ffi::c_void, mut params: *mut wmi_invoke_neighbor_report_params) {
    let mut status: u32 = 0 as u32;
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (__wma_validate_handle(wma_handle, ((b"wma_send_invoke_neighbor_report\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
    if (__wmi_validate_handle(wmi_handle, ((b"wma_send_invoke_neighbor_report\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    status = wmi_unified_invoke_neighbor_report_cmd(wmi_handle, params);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send invoke neighbor report command\0".as_ptr()) as *const u8), ((b"wma_send_invoke_neighbor_report\0".as_ptr()) as *const u8));
    }
}

// source line 8815
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_rx_reorder_timeout_val(mut wma_handle: *mut t_wma_handle, mut reorder_timeout: *mut sir_set_rx_reorder_timeout_val) -> u32 {
    let mut cmd: *mut wmi_pdev_set_reorder_timeout_val_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_reorder_timeout_val_cmd_fixed_param);
    let mut len: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: i32 = 0 as i32;
    if (!(!(reorder_timeout).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pointer\0".as_ptr()) as *const u8), ((b"wma_set_rx_reorder_timeout_val\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (__wma_validate_handle(wma_handle, ((b"wma_set_rx_reorder_timeout_val\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    len = (((20u64)) as u32);
    buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), len, ((b"wma_set_rx_reorder_timeout_val\0".as_ptr()) as *const u8), (((8832 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_pdev_set_reorder_timeout_val_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (36372496 as u32);
    memcpy((((((&raw mut (*(cmd)).rx_timeout_pri)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(reorder_timeout)).rx_timeout_pri)) as *mut u32)) as *const core::ffi::c_void), (16u64));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"rx aggr record timeout: VO: %d, VI: %d, BE: %d, BK: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(cmd)).rx_timeout_pri)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(cmd)).rx_timeout_pri)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(cmd)).rx_timeout_pri)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(cmd)).rx_timeout_pri)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
    ret = ((wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, len, (((16419 as i32)) as u32), ((b"wma_set_rx_reorder_timeout_val\0".as_ptr()) as *const u8), (((8851 as i32)) as u32))) as i32);
    if (ret) != 0 {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 8860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_rx_blocksize(mut wma_handle: *mut t_wma_handle, mut peer_rx_blocksize: *mut sir_peer_set_rx_blocksize) -> u32 {
    let mut cmd: *mut wmi_peer_set_rx_blocksize_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_set_rx_blocksize_cmd_fixed_param);
    let mut len: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    if (!(!(peer_rx_blocksize).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pointer\0".as_ptr()) as *const u8), ((b"wma_set_rx_blocksize\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (__wma_validate_handle(wma_handle, ((b"wma_set_rx_blocksize\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    len = (((20u64)) as i32);
    buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((len) as u32), ((b"wma_set_rx_blocksize\0".as_ptr()) as *const u8), (((8878 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_peer_set_rx_blocksize_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (36438032 as u32);
    (*(cmd)).vdev_id = (*(peer_rx_blocksize)).vdev_id;
    (*(cmd)).rx_block_ack_win_limit = (*(peer_rx_blocksize)).rx_block_ack_win_limit;
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(peer_rx_blocksize)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(peer_rx_blocksize)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(peer_rx_blocksize)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(peer_rx_blocksize)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(peer_rx_blocksize)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(peer_rx_blocksize)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"rx aggr blocksize: %d\0".as_ptr()) as *const u8), (*(cmd)).rx_block_ack_win_limit);
    ret = ((wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, ((len) as u32), (((24597 as i32)) as u32), ((b"wma_set_rx_blocksize\0".as_ptr()) as *const u8), (((8898 as i32)) as u32))) as i32);
    if (ret) != 0 {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 8907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_chain_rssi(mut wma_handle: *mut t_wma_handle, mut req_params: *mut get_chain_rssi_req_params) -> u32 {
    let mut cmd: *mut wmi_pdev_div_get_rssi_antid_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_div_get_rssi_antid_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((80u64)) as u32);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (__wma_validate_handle(wma_handle, ((b"wma_get_chain_rssi\0".as_ptr()) as *const u8))) != 0 {
        return (((4 as i32)) as u32);
    }
    wmi_buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), len, ((b"wma_get_chain_rssi\0".as_ptr()) as *const u8), (((8918 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((buf_ptr) as *mut wmi_pdev_div_get_rssi_antid_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (42598476 as u32);
    (*(cmd)).pdev_id = (0 as u32);
    {
        (*((((&raw mut (*(cmd)).macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(req_params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(req_params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(req_params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(req_params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(req_params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(req_params)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    if (wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), wmi_buf, len, (((16428 as i32)) as u32), ((b"wma_get_chain_rssi\0".as_ptr()) as *const u8), (((8934 as i32)) as u32))) != 0 {
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 8950
unsafe extern "C" fn wma_roam_scan_send_hlp(mut wma_handle: *mut t_wma_handle, mut req: *mut hlp_params) -> u32 {
    let mut params: *mut hlp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlp_params);
    let mut status: u32 = 0 as u32;
    params = ((__qdf_mem_malloc((2056u64), ((b"wma_roam_scan_send_hlp\0".as_ptr()) as *const u8), (((8956 as i32)) as u32))) as *mut hlp_params);
    if (!(!(params).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(params)).vdev_id = (*(req)).vdev_id;
    (*(params)).hlp_ie_len = (*(req)).hlp_ie_len;
    qdf_mem_copy((((((&raw mut (*(params)).hlp_ie)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).hlp_ie)) as *mut u8)) as *const core::ffi::c_void), (*(req)).hlp_ie_len);
    status = wmi_unified_roam_send_hlp_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), params);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Send HLP status %d vdev id %d\0".as_ptr()) as *const u8), status, (((*(params)).vdev_id) as i32));
    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(params)).hlp_ie)) as *mut u8)) as *mut core::ffi::c_void), (10 as i32));
    __qdf_mem_free(((params) as *mut core::ffi::c_void));
    return status;
}

// source line 8987
unsafe extern "C" fn wma_process_limit_off_chan(mut wma_handle: *mut t_wma_handle, mut param: *mut sir_limit_off_chan) -> u32 {
    let mut err: i32 = 0 as i32;
    let mut limit_off_chan_param: wmi_limit_off_chan_param = core::mem::zeroed::<wmi_limit_off_chan_param>();
    if (((((*(param)).vdev_id) as i32)) >= ((((*(wma_handle)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_process_limit_off_chan\0".as_ptr()) as *const u8), (((*(param)).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if (!(wma_is_vdev_up((*(param)).vdev_id))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev %d is not up skipping limit_off_chan_param\0".as_ptr()) as *const u8), (((*(param)).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    (limit_off_chan_param).vdev_id = (((*(param)).vdev_id) as u32);
    (limit_off_chan_param).status = (*(param)).is_tos_active;
    (limit_off_chan_param).max_offchan_time = (*(param)).max_off_chan_time;
    (limit_off_chan_param).rest_time = (*(param)).rest_time;
    (limit_off_chan_param).skip_dfs_chans = (*(param)).skip_dfs_chans;
    err = ((wmi_unified_send_limit_off_chan_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((&raw mut (limit_off_chan_param))) as *mut wmi_limit_off_chan_param))) as i32);
    if (err) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set limit off chan cmd\0".as_ptr()) as *const u8), ((b"wma_process_limit_off_chan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 9019
unsafe extern "C" fn wma_process_obss_color_collision_req(mut wma_handle: *mut t_wma_handle, mut cfg: *mut wmi_obss_color_collision_cfg_param) -> u32 {
    let mut status: u32 = 0 as u32;
    if (((*(cfg)).vdev_id) >= ((((*(wma_handle)).max_bssid) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_process_obss_color_collision_req\0".as_ptr()) as *const u8), (*(cfg)).vdev_id);
        return (((4 as i32)) as u32);
    }
    if (!(wma_is_vdev_up((((*(cfg)).vdev_id) as u8)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is not up skipping obss color collision req\0".as_ptr()) as *const u8), ((b"wma_process_obss_color_collision_req\0".as_ptr()) as *const u8), (*(cfg)).vdev_id);
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_send_obss_color_collision_cfg_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), cfg);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send obss color collision cfg\0".as_ptr()) as *const u8), ((b"wma_process_obss_color_collision_req\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 9051
unsafe extern "C" fn wma_send_obss_detection_cfg(mut wma_handle: *mut t_wma_handle, mut cfg: *mut wmi_obss_detection_cfg_param) {
    let mut status: u32 = 0 as u32;
    if (((*(cfg)).vdev_id) >= ((((*(wma_handle)).max_bssid) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_send_obss_detection_cfg\0".as_ptr()) as *const u8), (*(cfg)).vdev_id);
        return;
    }
    if (!(wma_is_vdev_up((((*(cfg)).vdev_id) as u8)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is not up skipping obss detection req\0".as_ptr()) as *const u8), ((b"wma_send_obss_detection_cfg\0".as_ptr()) as *const u8), (*(cfg)).vdev_id);
        return;
    }
    status = wmi_unified_send_obss_detection_cfg_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), cfg);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send obss detection cfg\0".as_ptr()) as *const u8), ((b"wma_send_obss_detection_cfg\0".as_ptr()) as *const u8));
    }
    return;
}

// source line 9403
unsafe extern "C" fn wma_mc_process_msg(mut msg: *mut scheduler_msg) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    '__lbl_end: {
        qdf_status = (0 as u32);
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg is NULL\0".as_ptr()) as *const u8), ((b"wma_mc_process_msg\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Handle %s(0x%x)\0".as_ptr()) as *const u8), mac_trace_get_wma_msg_string((*(msg)).r#type), (((*(msg)).r#type) as i32));
        wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_mc_process_msg\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma_handle).is_null())) {
            {
                {
                }
            }
            __qdf_mem_free((*(msg)).bodyptr);
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        match (((((*(msg)).r#type) as i32)) as i128) {
            4260 => '__kf_sw_1: {
                wma_process_tsm_stats_req(wma_handle, (*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4295 => '__kf_sw_1: {
                wma_update_channel_list(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sSirUpdateChan));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4129 => '__kf_sw_1: {
                wma_add_sta(wma_handle, (((*(msg)).bodyptr) as *mut tAddStaParams));
                break '__kf_sw_1;
            },
            4539 => '__kf_sw_1: {
                wma_peer_unmap_conf_send(wma_handle, (((*(msg)).bodyptr) as *mut send_peer_unmap_conf_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4131 => '__kf_sw_1: {
                wma_delete_sta(wma_handle, (((*(msg)).bodyptr) as *mut tDeleteStaParams));
                break '__kf_sw_1;
            },
            4174 => '__kf_sw_1: {
                wma_delete_bss_ho_fail(wma_handle, (((*(msg)).bodyval) as u8));
                break '__kf_sw_1;
            },
            4135 => '__kf_sw_1: {
                wma_delete_bss(wma_handle, (((*(msg)).bodyval) as u8));
                break '__kf_sw_1;
            },
            4150 => '__kf_sw_1: {
                wma_process_update_edca_param_req(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut tEdcaParams));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4145 => '__kf_sw_1: {
                wma_send_beacon(wma_handle, (((*(msg)).bodyptr) as *mut tSendbeaconParams));
                break '__kf_sw_1;
            },
            4528 => '__kf_sw_1: {
                wma_set_ap_vdev_up(wma_handle, (((*(msg)).bodyval) as u8));
                break '__kf_sw_1;
            },
            4222 => '__kf_sw_1: {
                wma_send_probe_rsp_tmpl(wma_handle, (((*(msg)).bodyptr) as *mut sSendProbeRespParams));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4291 => '__kf_sw_1: {
                wma_process_cli_set_cmd(wma_handle, (((*(msg)).bodyptr) as *mut wma_cli_set_cmd_t));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4473 => '__kf_sw_1: {
                wma_process_set_pdev_ie_req(wma_handle, (((*(msg)).bodyptr) as *mut set_ie_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4365 => '__kf_sw_1: {
                wma_enable_uapsd_mode(wma_handle, (((*(msg)).bodyptr) as *mut sEnableUapsdParams));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4366 => '__kf_sw_1: {
                wma_disable_uapsd_mode(wma_handle, (((*(msg)).bodyptr) as *mut sDisableUapsdParams));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4491 => '__kf_sw_1: {
                wma_set_dtim_period(wma_handle, (((*(msg)).bodyptr) as *mut set_dtim_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4198 => '__kf_sw_1: {
                wma_set_tx_power(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sMaxTxPowerParams));
                break '__kf_sw_1;
            },
            4226 => '__kf_sw_1: {
                wma_set_max_tx_power(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sMaxTxPowerParams));
                break '__kf_sw_1;
            },
            4245 => '__kf_sw_1: {
                wma_set_keepalive_req(wma_handle, (((*(msg)).bodyptr) as *mut keep_alive_req));
                break '__kf_sw_1;
            },
            4315 => '__kf_sw_1: {
                wma_config_plm(wma_handle, (((*(msg)).bodyptr) as *mut plm_req_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4263 => '__kf_sw_1: {
                wma_process_update_opmode(wma_handle, (((*(msg)).bodyptr) as *mut tUpdateVHTOpMode));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4321 => '__kf_sw_1: {
                wma_process_update_rx_nss(wma_handle, (((*(msg)).bodyptr) as *mut tUpdateRxNss));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4300 => '__kf_sw_1: {
                wma_process_update_membership(wma_handle, (((*(msg)).bodyptr) as *mut tUpdateMembership));
                break '__kf_sw_1;
            },
            4301 => '__kf_sw_1: {
                wma_process_update_userpos(wma_handle, (((*(msg)).bodyptr) as *mut tUpdateUserPos));
                break '__kf_sw_1;
            },
            4151 => '__kf_sw_1: {
                wma_process_update_beacon_params(wma_handle, (((*(msg)).bodyptr) as *mut tUpdateBeaconParams));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4154 => '__kf_sw_1: {
                wma_add_ts_req(wma_handle, (((*(msg)).bodyptr) as *mut add_ts_param));
                break '__kf_sw_1;
            },
            4155 => '__kf_sw_1: {
                wma_del_ts_req(wma_handle, (((*(msg)).bodyptr) as *mut del_ts_params));
                break '__kf_sw_1;
            },
            4237 => '__kf_sw_1: {
                wma_aggr_qos_req(wma_handle, (((*(msg)).bodyptr) as *mut aggr_add_ts_param));
                break '__kf_sw_1;
            },
            4251 => '__kf_sw_1: {
                wma_process_mcbc_set_filter_req(wma_handle, (((*(msg)).bodyptr) as *mut sSirRcvFltMcAddrList));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4267 => '__kf_sw_1: {
                wma_send_roam_preauth_status(wma_handle, (((*(msg)).bodyptr) as *mut wmi_roam_auth_status_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4287 => '__kf_sw_1: {
                wma_process_rate_update_indicate(wma_handle, (((*(msg)).bodyptr) as *mut sSirRateUpdateInd));
                break '__kf_sw_1;
            },
            4303 => '__kf_sw_1: {
                wma_update_tdls_peer_state(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut tdls_peer_update_state));
                break '__kf_sw_1;
            },
            4280 => '__kf_sw_1: {
                wma_process_add_periodic_tx_ptrn_ind(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sSirAddPeriodicTxPtrn));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4281 => '__kf_sw_1: {
                wma_process_del_periodic_tx_ptrn_ind(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sSirDelPeriodicTxPtrn));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4316 => '__kf_sw_1: {
                wma_process_tx_power_limits(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut tx_power_limit));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4526 => '__kf_sw_1: {
                wma_process_send_addba_req(wma_handle, (((*(msg)).bodyptr) as *mut send_add_ba_req));
                break '__kf_sw_1;
            },
            4334 => '__kf_sw_1: {
                wma_process_ch_avoid_update_req(wma_handle, (((*(msg)).bodyptr) as *mut sSirChAvoidUpdateReq));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4276 => '__kf_sw_1: {
                wma_process_dhcp_ind(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sAniDHCPStopInd));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4277 => '__kf_sw_1: {
                wma_process_dhcp_ind(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sAniDHCPStopInd));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4313 => '__kf_sw_1: {
                wma_process_init_thermal_info(wma_handle, (((*(msg)).bodyptr) as *mut t_thermal_mgmt));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4314 => '__kf_sw_1: {
                wma_process_set_thermal_level(wma_handle, (((*(msg)).bodyval) as u8));
                break '__kf_sw_1;
            },
            4195 => '__kf_sw_1: {
                wma_process_set_mimops_req(wma_handle, (((*(msg)).bodyptr) as *mut sSet_MIMOPS));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4317 => '__kf_sw_1: {
                wma_set_vdev_intrabss_fwd(wma_handle, (((*(msg)).bodyptr) as *mut sDisableIntraBssFwd));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4540 => '__kf_sw_1: {
                wma_get_isolation(wma_handle);
                break '__kf_sw_1;
            },
            4318 => '__kf_sw_1: {
                wma_notify_modem_power_state(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut tSirModemPowerStateInd));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4322 => '__kf_sw_1: {
                wma_stats_ext_req(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sStatsExtRequest));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4349 => '__kf_sw_1: {
                wma_scan_probe_setoui(wma_handle, (((*(msg)).bodyptr) as *mut scan_mac_oui));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4335 => '__kf_sw_1: {
                wma_process_ll_stats_clear_req(wma_handle, (((*(msg)).bodyptr) as *mut tSirLLStatsClearReq));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4336 => '__kf_sw_1: {
                wma_process_ll_stats_set_req(wma_handle, (((*(msg)).bodyptr) as *mut tSirLLStatsSetReq));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4337 => '__kf_sw_1: {
                wma_process_ll_stats_get_req(wma_handle, (((*(msg)).bodyptr) as *mut tSirLLStatsGetReq));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4506 => '__kf_sw_1: {
                wma_config_stats_ext_threshold(wma_handle, (((*(msg)).bodyptr) as *mut sir_ll_ext_stats_threshold));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4342 => '__kf_sw_1: {
                wma_set_base_macaddr_indicate(wma_handle, (((*(msg)).bodyptr) as *mut [u8; 6]));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4344 => '__kf_sw_1: {
                wma_process_link_status_req(wma_handle, (((*(msg)).bodyptr) as *mut sAniGetLinkStatus));
                break '__kf_sw_1;
            },
            4348 => '__kf_sw_1: {
                wma_get_temperature(wma_handle);
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4466 => '__kf_sw_1: {
                wma_set_tsf_gpio_pin(((wma_handle) as *mut core::ffi::c_void), (*(msg)).bodyval);
                break '__kf_sw_1;
            },
            4357 => '__kf_sw_1: {
                wma_process_set_mas(wma_handle, (((*(msg)).bodyptr) as *mut u32));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4358 => '__kf_sw_1: {
                wma_process_set_miracast(wma_handle, (((*(msg)).bodyptr) as *mut u32));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4360 => '__kf_sw_1: {
                wma_config_stats_factor(wma_handle, (((*(msg)).bodyptr) as *mut sir_stats_avg_factor));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4361 => '__kf_sw_1: {
                wma_config_guard_time(wma_handle, (((*(msg)).bodyptr) as *mut sir_guard_time_request));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4456 => '__kf_sw_1: {
                wma_set_wifi_start_packet_stats(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sir_wifi_start_log));
                wma_enable_specific_fw_logs(wma_handle, (((*(msg)).bodyptr) as *mut sir_wifi_start_log));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4288 => '__kf_sw_1: {
                wma_send_flush_logs_to_fw(wma_handle);
                break '__kf_sw_1;
            },
            4461 => '__kf_sw_1: {
                wma_set_rssi_monitoring(wma_handle, (((*(msg)).bodyptr) as *mut rssi_monitor_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4289 => '__kf_sw_1: {
                wma_send_set_pcl_cmd(wma_handle, (((*(msg)).bodyptr) as *mut set_pcl_req));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4457 => '__kf_sw_1: {
                wma_send_pdev_set_hw_mode_cmd(wma_handle, (((*(msg)).bodyptr) as *mut policy_mgr_hw_mode));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4471 => '__kf_sw_1: {
                wma_set_wisa_params(wma_handle, (((*(msg)).bodyptr) as *mut sir_wisa_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4282 => '__kf_sw_1: {
                wma_send_pdev_set_dual_mac_config(wma_handle, (((*(msg)).bodyptr) as *mut policy_mgr_dual_mac_config));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4462 => '__kf_sw_1: {
                wma_process_set_ie_info(wma_handle, (((*(msg)).bodyptr) as *mut vdev_ie_info));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4530 => '__kf_sw_1: {
                wma_process_cfg_action_frm_tb_ppdu(wma_handle, (((*(msg)).bodyptr) as *mut cfg_action_frm_tb_ppdu));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4248 => '__kf_sw_1: {
                wma_send_pdev_set_antenna_mode(wma_handle, (((*(msg)).bodyptr) as *mut sir_antenna_mode_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4367 => '__kf_sw_1: {
                wma_set_gateway_params(wma_handle, (((*(msg)).bodyptr) as *mut gateway_update_req_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4472 => '__kf_sw_1: {
                wma_send_adapt_dwelltime_params(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut adaptive_dwelltime_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4465 => '__kf_sw_1: {
                wma_send_ht40_obss_scanind(wma_handle, (((*(msg)).bodyptr) as *mut obss_ht40_scanind));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4467 => '__kf_sw_1: {
                wma_add_beacon_filter(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut beacon_filter_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4468 => '__kf_sw_1: {
                wma_remove_beacon_filter(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut beacon_filter_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4469 => '__kf_sw_1: {
                wma_get_apf_capabilities(wma_handle);
                break '__kf_sw_1;
            },
            4490 => '__kf_sw_1: {
                wma_process_hal_pwr_dbg_cmd(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sir_mac_pwr_dbg_cmd));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4488 => '__kf_sw_1: {
                wma_enable_disable_caevent_ind(wma_handle, (((*(msg)).bodyval) as u8));
                break '__kf_sw_1;
            },
            4495 => '__kf_sw_1: {
                wma_update_tx_fail_cnt_th(wma_handle, (((*(msg)).bodyptr) as *mut sme_tx_fail_cnt_threshold));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4496 => '__kf_sw_1: {
                wma_process_power_debug_stats_req(wma_handle);
                break '__kf_sw_1;
            },
            4531 => '__kf_sw_1: {
                wma_process_beacon_debug_stats_req(wma_handle, (((*(msg)).bodyptr) as *mut u32));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4501 => '__kf_sw_1: {
                wma_get_rcpi_req(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sme_rcpi_req));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4497 => '__kf_sw_1: {
                wma_send_wow_pulse_cmd(wma_handle, (((*(msg)).bodyptr) as *mut wow_pulse_mode));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4507 => '__kf_sw_1: {
                wma_send_dbs_scan_selection_params(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut wmi_dbs_scan_sel_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4516 => '__kf_sw_1: {
                wma_set_arp_req_stats(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut set_arp_stats_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4517 => '__kf_sw_1: {
                wma_get_arp_req_stats(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut get_arp_stats_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4519 => '__kf_sw_1: {
                wma_set_del_pmkid_cache(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut wmi_unified_pmk_cache));
                if !((*(msg)).bodyptr).is_null() {
                    qdf_mem_zero((*(msg)).bodyptr, (((152u64)) as u32));
                    __qdf_mem_free((*(msg)).bodyptr);
                }
                break '__kf_sw_1;
            },
            4520 => '__kf_sw_1: {
                wma_roam_scan_send_hlp(wma_handle, (((*(msg)).bodyptr) as *mut hlp_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4518 => '__kf_sw_1: {
                wma_process_limit_off_chan(wma_handle, (((*(msg)).bodyptr) as *mut sir_limit_off_chan));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4521 => '__kf_sw_1: {
                wma_send_obss_detection_cfg(wma_handle, (((*(msg)).bodyptr) as *mut wmi_obss_detection_cfg_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4523 => '__kf_sw_1: {
                wma_send_invoke_neighbor_report(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut wmi_invoke_neighbor_report_params));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4524 => '__kf_sw_1: {
                wma_process_obss_color_collision_req(wma_handle, (((*(msg)).bodyptr) as *mut wmi_obss_color_collision_cfg_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4527 => '__kf_sw_1: {
                wma_get_roam_scan_stats(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sir_roam_scan_stats));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4537 => '__kf_sw_1: {
                if (!((((*(wma_handle)).thermal_mgmt_info).thermalMgmtEnabled) != 0)) {
                    wmi_unified_thermal_mitigation_param_cmd_send((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((*(msg)).bodyptr) as *mut thermal_mitigation_params));
                } else {
                    qdf_status = (((4 as i32)) as u32);
                }
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4538 => '__kf_sw_1: {
                if (!((((*(wma_handle)).thermal_mgmt_info).thermalMgmtEnabled) != 0)) {
                    wma_set_thermal_mgmt(wma_handle, (*((((*(msg)).bodyptr) as *mut t_thermal_cmd_params))));
                } else {
                    qdf_status = (((4 as i32)) as u32);
                }
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4290 => '__kf_sw_1: {
                wma_get_mws_coex_info_req(wma_handle, (((*(msg)).bodyptr) as *mut sir_get_mws_coex_info));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4542 => '__kf_sw_1: {
                wma_get_roam_scan_ch((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((*(msg)).bodyval) as u8));
                break '__kf_sw_1;
            },
            4545 => '__kf_sw_1: {
                wma_twt_process_add_dialog(wma_handle, (((*(msg)).bodyptr) as *mut wmi_twt_add_dialog_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4546 => '__kf_sw_1: {
                wma_twt_process_del_dialog(wma_handle, (((*(msg)).bodyptr) as *mut wmi_twt_del_dialog_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4547 => '__kf_sw_1: {
                wma_twt_process_pause_dialog(wma_handle, (((*(msg)).bodyptr) as *mut wmi_twt_pause_dialog_cmd_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4548 => '__kf_sw_1: {
                wma_twt_process_resume_dialog(wma_handle, (((*(msg)).bodyptr) as *mut wmi_twt_resume_dialog_cmd_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4550 => '__kf_sw_1: {
                wma_twt_process_nudge_dialog(wma_handle, (((*(msg)).bodyptr) as *mut wmi_twt_nudge_dialog_cmd_param));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4552 => '__kf_sw_1: {
                wma_update_edca_pifs_param(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut edca_pifs_vparam));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4553 => '__kf_sw_1: {
                wma_enable_active_apf_mode(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sAniDHCPStopInd));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            4554 => '__kf_sw_1: {
                wma_disable_active_apf_mode(((wma_handle) as *mut core::ffi::c_void), (((*(msg)).bodyptr) as *mut sAniDHCPStopInd));
                __qdf_mem_free((*(msg)).bodyptr);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Unhandled WMA message of type %d\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
                if !((*(msg)).bodyptr).is_null() {
                    __qdf_mem_free((*(msg)).bodyptr);
                }
            },
        }
    } // label: end
    return qdf_status;
    0 as u32
}

// source line 10046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mc_process_handler(mut msg: *mut scheduler_msg) -> u32 {
    return wma_mc_process_msg(msg);
}

// source line 10059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_log_completion_timeout(mut data: *mut core::ffi::c_void) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Timeout occurred for log completion command\0".as_ptr()) as *const u8));
    cds_logging_set_fw_flush_complete();
}

// source line 10077
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_map_pcl_weights(mut pcl_weight: u32) -> u32 {
    match ((pcl_weight) as i128) {
        255 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        235 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        215 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        195 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 10114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_set_pcl_cmd(mut wma_handle: *mut t_wma_handle, mut msg: *mut set_pcl_req) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut is_channel_allowed: bool = false;
    let mut band_bitmap: u32 = 0 as u32;
    if (__wma_validate_handle(wma_handle, ((b"wma_send_set_pcl_cmd\0".as_ptr()) as *const u8))) != 0 {
        return (((29 as i32)) as u32);
    }
    status = ucfg_reg_get_band((*(wma_handle)).pdev, (((&raw mut (band_bitmap))) as *mut u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get band\0".as_ptr()) as *const u8), ((b"wma_send_set_pcl_cmd\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"RSO_CFG: BandCapability:%d, band_mask:%d vdev_id:%d\0".as_ptr()) as *const u8), band_bitmap, (*(msg)).band_mask, (((*(msg)).vdev_id) as i32));
    if (((((*(msg)).vdev_id) as i32)) != ((255 as i32))) {
        return wlan_cm_roam_send_set_vdev_pcl((*(wma_handle)).psoc, msg);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*(wma_handle)).saved_chan).num_channels) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(msg)).chan_weights).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(wma_handle)).saved_chan).ch_freq_list)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    ((*(msg)).chan_weights).saved_num_chan = ((((*(wma_handle)).saved_chan).num_channels) as u32);
    status = policy_mgr_get_valid_chan_weights((*(wma_handle)).psoc, (((((&raw mut (*(msg)).chan_weights)) as *mut wmi_pcl_chan_weights)) as *mut policy_mgr_pcl_chan_weights), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in creating weighed pcl\0".as_ptr()) as *const u8), ((b"wma_send_set_pcl_cmd\0".as_ptr()) as *const u8));
        return status;
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(msg)).chan_weights).saved_num_chan))) { break '__kf_loop_2; }
            (*((((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = ((wma_map_pcl_weights((((*((((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize))) as u32))) as u8);
            is_channel_allowed = policy_mgr_is_sta_chan_valid_for_connect_and_roam((*(wma_handle)).pdev, (*((((&raw mut ((*(msg)).chan_weights).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize)));
            if (!(is_channel_allowed)) {
                (*((((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                continue '__kf_loop_2;
            }
            if (((((*(msg)).band_mask) as u64)) == ((7 as u64))) {
                continue '__kf_loop_2;
            }
            if ((((((((band_bitmap) as u64)) == ((1 as u64)))) || ((((((*(msg)).band_mask) as u64)) == ((1 as u64)))))) && ((!(wlan_reg_is_24ghz_ch_freq((*((((&raw mut ((*(msg)).chan_weights).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize))))))) {
                (*((((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                continue '__kf_loop_2;
            }
            if ((((((((band_bitmap) as u64)) == ((2 as u64)))) || ((((((*(msg)).band_mask) as u64)) == ((2 as u64)))))) && ((!(wlan_reg_is_5ghz_ch_freq((*((((&raw mut ((*(msg)).chan_weights).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize))))))) {
                (*((((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                continue '__kf_loop_2;
            }
            if ((((((((band_bitmap) as u64)) == ((4 as u64)))) || ((((((*(msg)).band_mask) as u64)) == ((4 as u64)))))) && ((!(wlan_reg_is_6ghz_chan_freq((((*((((&raw mut ((*(msg)).chan_weights).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize))) as u16)))))) {
                (*((((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                continue '__kf_loop_2;
            }
            if ((((((((band_bitmap) as u64)) == ((3 as u64)))) || ((((((*(msg)).band_mask) as u64)) == ((3 as u64)))))) && ((((wlan_reg_is_6ghz_chan_freq((((*((((&raw mut ((*(msg)).chan_weights).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize))) as u16))) as i32)) != 0)) {
                (*((((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                continue '__kf_loop_2;
            }
            if ((((((((band_bitmap) as u64)) == ((6 as u64)))) || ((((((*(msg)).band_mask) as u64)) == ((6 as u64)))))) && ((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut ((*(msg)).chan_weights).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                (*((((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                continue '__kf_loop_2;
            }
            if ((((((((band_bitmap) as u64)) == ((5 as u64)))) || ((((((*(msg)).band_mask) as u64)) == ((5 as u64)))))) && ((((wlan_reg_is_5ghz_ch_freq((*((((&raw mut ((*(msg)).chan_weights).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                (*((((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                continue '__kf_loop_2;
            }
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"RSO_CFG: Dump PDEV PCL weights for vdev[%d]\0".as_ptr()) as *const u8), (((*(msg)).vdev_id) as i32));
    policy_mgr_dump_channel_list(((*(msg)).chan_weights).saved_num_chan, (((&raw mut ((*(msg)).chan_weights).saved_chan_list)) as *mut u32), (((&raw mut ((*(msg)).chan_weights).weighed_valid_list)) as *mut u8));
    if (wmi_unified_pdev_set_pcl_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((&raw mut (*(msg)).chan_weights)) as *mut wmi_pcl_chan_weights))) != 0 {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 10282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_pdev_set_hw_mode_cmd(mut wma_handle: *mut t_wma_handle, mut msg: *mut policy_mgr_hw_mode) -> u32 {
    let mut param: *mut sir_set_hw_mode_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_set_hw_mode_resp);
    let mut timeout_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    '__lbl_fail: {
        if (__wma_validate_handle(wma_handle, ((b"wma_send_pdev_set_hw_mode_cmd\0".as_ptr()) as *const u8))) != 0 {
            return (((29 as i32)) as u32);
        }
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set HW mode param is NULL\0".as_ptr()) as *const u8), ((b"wma_send_pdev_set_hw_mode_cmd\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wma_acquire_wakelock((((&raw mut (*(wma_handle)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), (((8000 as i32)) as u32));
        if (wmi_unified_soc_set_hw_mode_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (*(msg)).hw_mode_index)) != 0 {
            wma_release_wakelock((((&raw mut (*(wma_handle)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
            break '__lbl_fail;
        }
        timeout_msg = wma_fill_hold_req(wma_handle, (0 as u8), (((4457 as i32)) as u32), (((6 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((7999 as i32)) as u32));
        if (!(!(timeout_msg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request for SIR_HAL_PDEV_SET_HW_MODE\0".as_ptr()) as *const u8), ((b"wma_send_pdev_set_hw_mode_cmd\0".as_ptr()) as *const u8));
            wma_remove_req(wma_handle, (0 as u8), (((6 as i32)) as u8));
        }
        return (0 as u32);
    } // label: fail
    param = ((__qdf_mem_malloc((44u64), ((b"wma_send_pdev_set_hw_mode_cmd\0".as_ptr()) as *const u8), (((10319 as i32)) as u32))) as *mut sir_set_hw_mode_resp);
    if (!(!(param).is_null())) {
        return (((29 as i32)) as u32);
    }
    (*(param)).status = (((2 as i32)) as u32);
    (*(param)).cfgd_hw_mode_index = (0 as u32);
    (*(param)).num_vdev_mac_entries = (0 as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending HW mode fail response to LIM\0".as_ptr()) as *const u8));
    wma_send_msg(wma_handle, (((4458 as i32)) as u16), ((param) as *mut core::ffi::c_void), (0 as u32));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 10341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_pdev_set_dual_mac_config(mut wma_handle: *mut t_wma_handle, mut msg: *mut policy_mgr_dual_mac_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut resp: *mut sir_dual_mac_config_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_dual_mac_config_resp);
    '__lbl_fail: {
        if (__wma_validate_handle(wma_handle, ((b"wma_send_pdev_set_dual_mac_config\0".as_ptr()) as *const u8))) != 0 {
            return (((29 as i32)) as u32);
        }
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set dual mode config is NULL\0".as_ptr()) as *const u8), ((b"wma_send_pdev_set_dual_mac_config\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        req_msg = wma_fill_hold_req(wma_handle, (0 as u8), (((4282 as i32)) as u32), (((7 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((8000 as i32)) as u32));
        if (!(!(req_msg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request for SIR_HAL_PDEV_DUAL_MAC_CFG_REQ\0".as_ptr()) as *const u8), ((b"wma_send_pdev_set_dual_mac_config\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        wma_acquire_wakelock((((&raw mut (*(wma_handle)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), (((8500 as i32)) as u32));
        status = wmi_unified_pdev_set_dual_mac_config_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), msg);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_PDEV_SET_DUAL_MAC_CONFIG_CMDID: %d\0".as_ptr()) as *const u8), ((b"wma_send_pdev_set_dual_mac_config\0".as_ptr()) as *const u8), status);
            wma_release_wakelock((((&raw mut (*(wma_handle)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
            wma_remove_req(wma_handle, (0 as u8), (((7 as i32)) as u8));
            break '__lbl_fail;
        }
        policy_mgr_update_dbs_req_config((*(wma_handle)).psoc, (*(msg)).scan_config, (*(msg)).fw_mode_config);
        return (0 as u32);
    } // label: fail
    resp = ((__qdf_mem_malloc((4u64), ((b"wma_send_pdev_set_dual_mac_config\0".as_ptr()) as *const u8), (((10387 as i32)) as u32))) as *mut sir_dual_mac_config_resp);
    if (!(!(resp).is_null())) {
        return (((29 as i32)) as u32);
    }
    (*(resp)).status = (((2 as i32)) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending failure response to LIM\0".as_ptr()) as *const u8));
    wma_send_msg(wma_handle, (((4283 as i32)) as u16), ((resp) as *mut core::ffi::c_void), (0 as u32));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 10408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_pdev_set_antenna_mode(mut wma_handle: *mut t_wma_handle, mut msg: *mut sir_antenna_mode_param) -> u32 {
    let mut cmd: *mut wmi_pdev_set_antenna_mode_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_antenna_mode_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut param: *mut sir_antenna_mode_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_antenna_mode_resp);
    '__lbl_resp: {
        status = (0 as u32);
        if (__wma_validate_handle(wma_handle, ((b"wma_send_pdev_set_antenna_mode\0".as_ptr()) as *const u8))) != 0 {
            return (((29 as i32)) as u32);
        }
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set antenna mode param is NULL\0".as_ptr()) as *const u8), ((b"wma_send_pdev_set_antenna_mode\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        len = (((12u64)) as u32);
        buf = wmi_buf_alloc_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), len, ((b"wma_send_pdev_set_antenna_mode\0".as_ptr()) as *const u8), (((10427 as i32)) as u32));
        if (!(!(buf).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_resp;
        }
        cmd = ((qdf_nbuf_data(buf)) as *mut wmi_pdev_set_antenna_mode_cmd_fixed_param);
        (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (33882120 as u32);
        (*(cmd)).pdev_id = (0 as u32);
        (*(cmd)).num_txrx_chains = (*(msg)).num_rx_chains;
        { let __lp = ((&raw mut (*(cmd)).num_txrx_chains)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(msg)).num_tx_chains) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Num of chains TX: %d RX: %d txrx_chains: 0x%x\0".as_ptr()) as *const u8), (*(msg)).num_tx_chains, (*(msg)).num_rx_chains, (*(cmd)).num_txrx_chains);
        if (wmi_unified_cmd_send_fl((((*(wma_handle)).wmi_handle) as *mut wmi_unified), buf, len, (((16416 as i32)) as u32), ((b"wma_send_pdev_set_antenna_mode\0".as_ptr()) as *const u8), (((10449 as i32)) as u32))) != 0 {
            wmi_buf_free(buf);
            status = (((16 as i32)) as u32);
            break '__lbl_resp;
        }
        status = (0 as u32);
    } // label: resp
    param = ((__qdf_mem_malloc((4u64), ((b"wma_send_pdev_set_antenna_mode\0".as_ptr()) as *const u8), (((10457 as i32)) as u32))) as *mut sir_antenna_mode_resp);
    if (!(!(param).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(param)).status = (((if (status) != 0 { (2 as i32) } else { (0 as i32) })) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Send antenna mode resp to LIM status: %d\0".as_ptr()) as *const u8), (*(param)).status);
    wma_send_msg(wma_handle, (((4249 as i32)) as u16), ((param) as *mut core::ffi::c_void), (0 as u32));
    return status;
    0 as u32
}

// source line 10482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_crash_inject(mut wma_handle: *mut core::ffi::c_void, mut r#type: u32, mut delay_time_ms: u32) -> u32 {
    let mut param: crash_inject = core::mem::zeroed::<crash_inject>();
    let mut wma: *mut t_wma_handle = ((wma_handle) as *mut t_wma_handle);
    (param).r#type = r#type;
    (param).delay_time_ms = delay_time_ms;
    return wmi_crash_inject((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (param))) as *mut crash_inject));
}

// source line 10493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_configure_smps_params(mut vdev_id: u32, mut param_id: u32, mut param_val: u32) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_configure_smps_params\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut smps_cmd_value: i32 = 0 as i32;
    let mut status: i32 = (4 as i32);
    if (!(!(wma).is_null())) {
        return ((status) as u32);
    }
    smps_cmd_value = ((((param_id) << (((29 as i32)) as u32))) as i32);
    smps_cmd_value = ((((((smps_cmd_value) as u32)) | (param_val))) as i32);
    status = ((wma_set_smps_params(wma, ((vdev_id) as u8), smps_cmd_value)) as i32);
    if (status) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set SMPS Param\0".as_ptr()) as *const u8), ((b"wma_configure_smps_params\0".as_ptr()) as *const u8));
    }
    return ((status) as u32);
}

// source line 10522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_config_bmiss_bcnt_params(mut vdev_id: u32, mut first_cnt: u32, mut final_cnt: u32) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_config_bmiss_bcnt_params\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut status: i32 = (4 as i32);
    if (!(!(wma_handle).is_null())) {
        return ((status) as u32);
    }
    status = ((wma_roam_scan_bmiss_cnt(wma_handle, ((first_cnt) as i32), final_cnt, vdev_id)) as i32);
    if (status) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set Bmiss Param\0".as_ptr()) as *const u8), ((b"wma_config_bmiss_bcnt_params\0".as_ptr()) as *const u8));
    }
    return ((status) as u32);
}

// source line 10540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_rx_chainmask(mut pdev_id: u8, mut chainmask_2g: *mut u32, mut chainmask_5g: *mut u32) -> u32 {
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut total_mac_phy_cnt: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut hw_mode_idx: u32 = (0 as u32);
    let mut num_hw_modes: u32 = (0 as u32);
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_rx_chainmask\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wma_get_rx_chainmask\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    total_mac_phy_cnt = target_psoc_get_total_mac_phy_cnt(tgt_hdl);
    num_hw_modes = ((target_psoc_get_num_hw_modes(tgt_hdl)) as u32);
    if ((((total_mac_phy_cnt) as i32)) <= (((pdev_id) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac phy cnt %d, pdev id %d\0".as_ptr()) as *const u8), ((b"wma_get_rx_chainmask\0".as_ptr()) as *const u8), ((total_mac_phy_cnt) as i32), ((pdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    if (((((*(wma_handle)).new_hw_mode_index) != ((((65535 as i32)) as u32)))) && ((((*(wma_handle)).new_hw_mode_index) <= (num_hw_modes)))) {
        hw_mode_idx = (*(wma_handle)).new_hw_mode_index;
    }
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_get_rx_chainmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < (((total_mac_phy_cnt) as i32)))) { break '__kf_loop_1; }
            if ((((*(mac_phy_cap).wrapping_offset((idx) as isize))).hw_mode_id) != (hw_mode_idx)) {
                continue '__kf_loop_1;
            }
            if (((((*(mac_phy_cap).wrapping_offset((idx) as isize))).supported_bands) & ((((1 as i32)) as u32)))) != 0 {
                (*(chainmask_2g)) = ((*(mac_phy_cap).wrapping_offset((idx) as isize))).rx_chain_mask_2G;
            }
            if (((((*(mac_phy_cap).wrapping_offset((idx) as isize))).supported_bands) & ((((2 as i32)) as u32)))) != 0 {
                (*(chainmask_5g)) = ((*(mac_phy_cap).wrapping_offset((idx) as isize))).rx_chain_mask_5G;
            }
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"pdev id: %d, hw_mode_idx: %d, rx chainmask 2g:%d, 5g:%d\0".as_ptr()) as *const u8), ((pdev_id) as i32), hw_mode_idx, (*(chainmask_2g)), (*(chainmask_5g)));
    return (0 as u32);
}

// source line 10589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_ani_level_request(mut wma_handle: *mut t_wma_handle, mut freqs: *mut u32, mut num_freqs: u8) -> u32 {
    return wmi_unified_ani_level_cmd_send((((*(wma_handle)).wmi_handle) as *mut wmi_unified), freqs, num_freqs);
}

