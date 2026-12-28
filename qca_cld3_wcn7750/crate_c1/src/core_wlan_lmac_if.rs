// ===========================================================================
// LAYER 1: Module Core Logic — wlan_lmac_if
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/src/wlan_lmac_if.c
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
    #[unsafe(no_mangle)]
    pub static mut wlan_lmac_if_umac_tx_ops_register: Option<unsafe extern "C" fn(*mut wlan_lmac_if_tx_ops) -> u32> = None;
    #[unsafe(no_mangle)]
    pub static mut wlan_lmac_if_umac_crypto_rxpn_ops_register: Option<unsafe extern "C" fn(*mut wlan_lmac_if_rx_ops) -> u32> = None;
}
pub use __globals::wlan_lmac_if_umac_tx_ops_register;
pub use __globals::wlan_lmac_if_umac_crypto_rxpn_ops_register;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_lmac_if_umac_tx_ops_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_lmac_if_umac_tx_ops_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_lmac_if_umac_crypto_rxpn_ops_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_lmac_if_umac_crypto_rxpn_ops_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_lmac_if_set_umac_txops_registration_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_lmac_if_set_umac_txops_registration_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_lmac_if_set_umac_crypto_rxpn_ops_registration_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_lmac_if_set_umac_crypto_rxpn_ops_registration_cb ; .previous");

// source line 118
unsafe extern "C" fn tgt_vdev_mgr_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    tgt_vdev_mgr_register_rx_ops(rx_ops);
}

// source line 132
unsafe extern "C" fn wlan_target_if_cp_stats_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).cp_stats_rx_ops).twt_get_session_param_resp = Some(tgt_cp_stats_twt_get_session_evt_handler);
}

// source line 153
unsafe extern "C" fn wlan_lmac_if_cp_stats_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    wlan_target_if_cp_stats_rx_ops_register(rx_ops);
    tgt_cp_stats_register_rx_ops(rx_ops);
}

// source line 175
unsafe extern "C" fn wlan_target_if_dcs_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).dcs_rx_ops).process_dcs_event = Some(tgt_dcs_process_event);
}

// source line 246
unsafe extern "C" fn wlan_lmac_if_atf_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
}

// source line 268
unsafe extern "C" fn wlan_lmac_if_fd_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
}

// source line 308
unsafe extern "C" fn wlan_lmac_if_sa_api_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
}

// source line 331
unsafe extern "C" fn wlan_lmac_if_wifi_radar_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
}

// source line 342
unsafe extern "C" fn wlan_lmac_if_cfr_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    let mut cfr_rx_ops: *mut wlan_lmac_if_cfr_rx_ops = (((&raw mut (*(rx_ops)).cfr_rx_ops)) as *mut wlan_lmac_if_cfr_rx_ops);
    (*(cfr_rx_ops)).cfr_support_set = Some(tgt_cfr_support_set);
    (*(cfr_rx_ops)).cfr_info_send = Some(tgt_cfr_info_send);
    (*(cfr_rx_ops)).cfr_capture_count_support_set = Some(tgt_cfr_capture_count_support_set);
    (*(cfr_rx_ops)).cfr_mo_marking_support_set = Some(tgt_cfr_mo_marking_support_set);
    (*(cfr_rx_ops)).cfr_aoa_for_rcc_support_set = Some(tgt_cfr_aoa_for_rcc_support_set);
}

// source line 363
unsafe extern "C" fn wlan_lmac_if_crypto_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    wlan_crypto_register_crypto_rx_ops((((&raw mut (*(rx_ops)).crypto_rx_ops)) as *mut wlan_lmac_if_crypto_rx_ops));
    if (wlan_lmac_if_umac_crypto_rxpn_ops_register).is_some() {
        ((wlan_lmac_if_umac_crypto_rxpn_ops_register).unwrap_unchecked())(rx_ops);
    }
}

// source line 372
unsafe extern "C" fn wlan_lmac_if_wifi_pos_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    let mut wifi_pos_rx_ops: *mut wlan_lmac_if_wifi_pos_rx_ops = (((&raw mut (*(rx_ops)).wifi_pos_rx_ops)) as *mut wlan_lmac_if_wifi_pos_rx_ops);
    (*(wifi_pos_rx_ops)).wifi_pos_ranging_peer_create_cb = Some(wifi_pos_handle_ranging_peer_create);
    (*(wifi_pos_rx_ops)).wifi_pos_ranging_peer_create_rsp_cb = Some(wifi_pos_handle_ranging_peer_create_rsp);
    (*(wifi_pos_rx_ops)).wifi_pos_ranging_peer_delete_cb = Some(wifi_pos_handle_ranging_peer_delete);
    (*(wifi_pos_rx_ops)).wifi_pos_vdev_delete_all_ranging_peers_rsp_cb = Some(wifi_pos_vdev_delete_all_ranging_peers_rsp);
}

// source line 394
unsafe extern "C" fn wlan_lmac_if_umac_rx_ops_register_wifi_pos(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    wifi_pos_register_rx_ops(rx_ops);
    wlan_lmac_if_wifi_pos_rx_ops(rx_ops);
}

// source line 407
unsafe extern "C" fn wlan_lmac_if_register_master_list_ext_handler(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).reg_rx_ops).master_list_ext_handler = Some(tgt_reg_process_master_chan_list_ext);
}

// source line 414
unsafe extern "C" fn wlan_lmac_if_register_super_chan_display(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).reg_rx_ops).reg_display_super_chan_list = Some(wlan_reg_display_super_chan_list);
}

// source line 421
unsafe extern "C" fn wlan_lmac_if_register_both_psd_eirp_preferred(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).reg_rx_ops).reg_set_both_psd_eirp_support = Some(tgt_reg_set_both_psd_eirp_preferred_support);
    ((*(rx_ops)).reg_rx_ops).reg_get_both_psd_eirp_support = Some(tgt_reg_get_both_psd_eirp_preferred_support);
}

// source line 443
#[inline(always)]
unsafe extern "C" fn wlan_lmac_if_register_afc_handlers(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
}

// source line 472
unsafe extern "C" fn wlan_lmac_if_register_6g_edge_chan_supp(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).reg_rx_ops).reg_set_lower_6g_edge_ch_supp = Some(tgt_reg_set_lower_6g_edge_ch_supp);
    ((*(rx_ops)).reg_rx_ops).reg_set_disable_upper_6g_edge_ch_supp = Some(tgt_reg_set_disable_upper_6g_edge_ch_supp);
}

// source line 496
unsafe extern "C" fn wlan_lmac_if_umac_reg_rx_ops_register_po(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).reg_rx_ops).reg_program_default_cc = Some(ucfg_reg_program_default_cc);
    ((*(rx_ops)).reg_rx_ops).reg_get_current_regdomain = Some(wlan_reg_get_curr_regdomain);
}

// source line 512
unsafe extern "C" fn wlan_lmac_if_umac_reg_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).reg_rx_ops).master_list_handler = Some(tgt_reg_process_master_chan_list);
    wlan_lmac_if_register_master_list_ext_handler(rx_ops);
    ((*(rx_ops)).reg_rx_ops).reg_11d_new_cc_handler = Some(tgt_reg_process_11d_new_country);
    ((*(rx_ops)).reg_rx_ops).reg_set_regdb_offloaded = Some(tgt_reg_set_regdb_offloaded);
    ((*(rx_ops)).reg_rx_ops).reg_set_11d_offloaded = Some(tgt_reg_set_11d_offloaded);
    ((*(rx_ops)).reg_rx_ops).reg_set_6ghz_supported = Some(tgt_reg_set_6ghz_supported);
    ((*(rx_ops)).reg_rx_ops).reg_set_5dot9_ghz_supported = Some(tgt_reg_set_5dot9_ghz_supported);
    ((*(rx_ops)).reg_rx_ops).get_dfs_region = Some(wlan_reg_get_dfs_region);
    ((*(rx_ops)).reg_rx_ops).reg_ch_avoid_event_handler = Some(tgt_reg_process_ch_avoid_event);
    ((*(rx_ops)).reg_rx_ops).reg_freq_to_chan = Some(wlan_reg_freq_to_chan);
    ((*(rx_ops)).reg_rx_ops).reg_set_chan_144 = Some(ucfg_reg_modify_chan_144);
    ((*(rx_ops)).reg_rx_ops).reg_get_chan_144 = Some(ucfg_reg_get_en_chan_144);
    wlan_lmac_if_umac_reg_rx_ops_register_po(rx_ops);
    ((*(rx_ops)).reg_rx_ops).reg_enable_dfs_channels = Some(ucfg_reg_enable_dfs_channels);
    ((*(rx_ops)).reg_rx_ops).reg_modify_pdev_chan_range = Some(wlan_reg_modify_pdev_chan_range);
    ((*(rx_ops)).reg_rx_ops).reg_update_pdev_wireless_modes = Some(wlan_reg_update_pdev_wireless_modes);
    ((*(rx_ops)).reg_rx_ops).reg_is_range_only6g = Some(wlan_reg_is_range_only6g);
    ((*(rx_ops)).reg_rx_ops).reg_is_range_overlap_6g = Some(wlan_reg_is_range_overlap_6g);
    ((*(rx_ops)).reg_rx_ops).reg_ignore_fw_reg_offload_ind = Some(tgt_reg_ignore_fw_reg_offload_ind);
    ((*(rx_ops)).reg_rx_ops).reg_disable_chan_coex = Some(wlan_reg_disable_chan_coex);
    ((*(rx_ops)).reg_rx_ops).reg_get_unii_5g_bitmap = Some(ucfg_reg_get_unii_5g_bitmap);
    ((*(rx_ops)).reg_rx_ops).reg_set_ext_tpc_supported = Some(tgt_reg_set_ext_tpc_supported);
    wlan_lmac_if_register_6g_edge_chan_supp(rx_ops);
    wlan_lmac_if_register_afc_handlers(rx_ops);
    wlan_lmac_if_register_super_chan_display(rx_ops);
    wlan_lmac_if_register_both_psd_eirp_preferred(rx_ops);
    ((*(rx_ops)).reg_rx_ops).reg_r2p_table_update_response_handler = Some(tgt_reg_process_r2p_table_update_response);
    ((*(rx_ops)).reg_rx_ops).reg_is_5dot9_ghz_supported = Some(wlan_reg_is_5dot9_ghz_supported);
}

// source line 597
#[inline(always)]
unsafe extern "C" fn wlan_lmac_if_umac_rx_ops_register_p2p_mcc_quota(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).p2p).mcc_quota_ev_handler = Some(tgt_p2p_mcc_quota_event_cb);
}

// source line 610
#[inline(always)]
unsafe extern "C" fn wlan_lmac_if_umac_rx_ops_register_p2p_listen_offload(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).p2p).lo_ev_handler = Some(tgt_p2p_lo_event_cb);
}

// source line 621
unsafe extern "C" fn wlan_lmac_if_umac_rx_ops_register_p2p(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    wlan_lmac_if_umac_rx_ops_register_p2p_listen_offload(rx_ops);
    ((*(rx_ops)).p2p).noa_ev_handler = Some(tgt_p2p_noa_event_cb);
    ((*(rx_ops)).p2p).add_mac_addr_filter_evt_handler = Some(tgt_p2p_add_mac_addr_status_event_cb);
    ((*(rx_ops)).p2p).ap_assist_dfs_group_bmiss_ev_handler = Some(tgt_p2p_ap_assist_dfs_group_bmiss_ev_handler);
    wlan_lmac_if_umac_rx_ops_register_p2p_mcc_quota(rx_ops);
}

// source line 656
#[inline(always)]
unsafe extern "C" fn register_precac_auto_chan_rx_ops_freq(mut rx_ops: *mut wlan_lmac_if_dfs_rx_ops) {
}

// source line 676
#[inline(always)]
unsafe extern "C" fn register_precac_auto_chan_rx_ops(mut rx_ops: *mut wlan_lmac_if_dfs_rx_ops) {
}

// source line 687
unsafe extern "C" fn register_dfs_rx_ops_for_freq(mut rx_ops: *mut wlan_lmac_if_dfs_rx_ops) {
    if (!(!(rx_ops).is_null())) {
        return;
    }
    (*(rx_ops)).dfs_set_current_channel_for_freq = Some(tgt_dfs_set_current_channel_for_freq);
}

// source line 714
#[inline(always)]
unsafe extern "C" fn register_rcac_dfs_rx_ops(mut rx_ops: *mut wlan_lmac_if_dfs_rx_ops) {
}

// source line 732
#[inline(always)]
unsafe extern "C" fn register_agile_dfs_rx_ops(mut rx_ops: *mut wlan_lmac_if_dfs_rx_ops) {
}

// source line 757
#[inline(always)]
unsafe extern "C" fn register_dfs_chan_postnol_rx_ops(mut rx_ops: *mut wlan_lmac_if_dfs_rx_ops) {
}

// source line 777
#[inline(always)]
unsafe extern "C" fn register_dfs_bw_expand_rx_ops(mut rx_ops: *mut wlan_lmac_if_dfs_rx_ops) {
}

// source line 797
#[inline(always)]
unsafe extern "C" fn register_dfs_puncture_rx_ops(mut rx_ops: *mut wlan_lmac_if_dfs_rx_ops) {
}

// source line 820
unsafe extern "C" fn wlan_lmac_if_mgmt_rx_reo_rx_ops_register(mut mgmt_txrx_rx_ops: *mut wlan_lmac_if_mgmt_txrx_rx_ops) -> u32 {
    return (0 as u32);
}

// source line 828
unsafe extern "C" fn wlan_lmac_if_mgmt_txrx_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) -> u32 {
    let mut mgmt_txrx_rx_ops: *mut wlan_lmac_if_mgmt_txrx_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mgmt_txrx_rx_ops);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac if rx ops pointer is NULL\0".as_ptr()) as *const u8), ((b"wlan_lmac_if_mgmt_txrx_rx_ops_register\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mgmt_txrx_rx_ops = (((&raw mut (*(rx_ops)).mgmt_txrx_rx_ops)) as *mut wlan_lmac_if_mgmt_txrx_rx_ops);
    (*(mgmt_txrx_rx_ops)).mgmt_tx_completion_handler = Some(tgt_mgmt_txrx_tx_completion_handler);
    (*(mgmt_txrx_rx_ops)).mgmt_rx_frame_handler = Some(tgt_mgmt_txrx_rx_frame_handler);
    (*(mgmt_txrx_rx_ops)).mgmt_txrx_get_nbuf_from_desc_id = Some(tgt_mgmt_txrx_get_nbuf_from_desc_id);
    (*(mgmt_txrx_rx_ops)).mgmt_txrx_get_peer_from_desc_id = Some(tgt_mgmt_txrx_get_peer_from_desc_id);
    (*(mgmt_txrx_rx_ops)).mgmt_txrx_get_vdev_id_from_desc_id = Some(tgt_mgmt_txrx_get_vdev_id_from_desc_id);
    (*(mgmt_txrx_rx_ops)).mgmt_txrx_get_free_desc_pool_count = Some(tgt_mgmt_txrx_get_free_desc_pool_count);
    (*(mgmt_txrx_rx_ops)).mgmt_rx_frame_entry = Some(tgt_mgmt_txrx_rx_frame_entry);
    return wlan_lmac_if_mgmt_rx_reo_rx_ops_register(mgmt_txrx_rx_ops);
}

// source line 865
#[inline(always)]
unsafe extern "C" fn dfs_action_on_status_assign(mut dfs_rx_ops: *mut wlan_lmac_if_dfs_rx_ops) {
}

// source line 872
unsafe extern "C" fn wlan_lmac_if_umac_dfs_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) -> u32 {
    let mut dfs_rx_ops: *mut wlan_lmac_if_dfs_rx_ops = (((&raw mut (*(rx_ops)).dfs_rx_ops)) as *mut wlan_lmac_if_dfs_rx_ops);
    (*(dfs_rx_ops)).dfs_get_radars = Some(tgt_dfs_get_radars);
    (*(dfs_rx_ops)).dfs_process_phyerr = Some(tgt_dfs_process_phyerr);
    (*(dfs_rx_ops)).dfs_destroy_object = Some(tgt_dfs_destroy_object);
    (*(dfs_rx_ops)).dfs_radar_enable = Some(tgt_dfs_radar_enable);
    (*(dfs_rx_ops)).dfs_is_radar_enabled = Some(tgt_dfs_is_radar_enabled);
    (*(dfs_rx_ops)).dfs_control = Some(tgt_dfs_control);
    (*(dfs_rx_ops)).dfs_is_precac_timer_running = Some(tgt_dfs_is_precac_timer_running);
    (*(dfs_rx_ops)).dfs_agile_precac_start = Some(tgt_dfs_agile_precac_start);
    (*(dfs_rx_ops)).dfs_set_agile_precac_state = Some(tgt_dfs_set_agile_precac_state);
    (*(dfs_rx_ops)).dfs_start_precac_timer = Some(utils_dfs_start_precac_timer);
    (*(dfs_rx_ops)).dfs_cancel_precac_timer = Some(utils_dfs_cancel_precac_timer);
    (*(dfs_rx_ops)).dfs_reset_adfs_config = Some(ucfg_dfs_reset_agile_config);
    (*(dfs_rx_ops)).dfs_override_precac_timeout = Some(ucfg_dfs_override_precac_timeout);
    (*(dfs_rx_ops)).dfs_set_precac_enable = Some(ucfg_dfs_set_precac_enable);
    (*(dfs_rx_ops)).dfs_get_agile_precac_enable = Some(ucfg_dfs_get_agile_precac_enable);
    (*(dfs_rx_ops)).dfs_get_override_precac_timeout = Some(ucfg_dfs_get_override_precac_timeout);
    (*(dfs_rx_ops)).dfs_process_radar_ind = Some(tgt_dfs_process_radar_ind);
    (*(dfs_rx_ops)).dfs_dfs_cac_complete_ind = Some(tgt_dfs_cac_complete);
    (*(dfs_rx_ops)).dfs_dfs_ocac_complete_ind = Some(tgt_dfs_ocac_complete);
    (*(dfs_rx_ops)).dfs_stop = Some(tgt_dfs_stop);
    (*(dfs_rx_ops)).dfs_reinit_timers = Some(ucfg_dfs_reinit_timers);
    (*(dfs_rx_ops)).dfs_enable_stadfs = Some(tgt_dfs_enable_stadfs);
    (*(dfs_rx_ops)).dfs_is_stadfs_enabled = Some(tgt_dfs_is_stadfs_enabled);
    (*(dfs_rx_ops)).dfs_process_phyerr_filter_offload = Some(tgt_dfs_process_phyerr_filter_offload);
    (*(dfs_rx_ops)).dfs_is_phyerr_filter_offload = Some(tgt_dfs_is_phyerr_filter_offload);
    dfs_action_on_status_assign(dfs_rx_ops);
    (*(dfs_rx_ops)).dfs_override_status_timeout = Some(ucfg_dfs_set_override_status_timeout);
    (*(dfs_rx_ops)).dfs_get_override_status_timeout = Some(ucfg_dfs_get_override_status_timeout);
    (*(dfs_rx_ops)).dfs_reset_spoof_test = Some(tgt_dfs_reset_spoof_test);
    (*(dfs_rx_ops)).dfs_is_disable_radar_marking_set = Some(utils_dfs_get_disable_radar_marking);
    (*(dfs_rx_ops)).dfs_set_nol_subchannel_marking = Some(ucfg_dfs_set_nol_subchannel_marking);
    (*(dfs_rx_ops)).dfs_get_nol_subchannel_marking = Some(ucfg_dfs_get_nol_subchannel_marking);
    (*(dfs_rx_ops)).dfs_set_bw_reduction = Some(utils_dfs_bw_reduce);
    (*(dfs_rx_ops)).dfs_is_bw_reduction_needed = Some(utils_dfs_is_bw_reduce);
    (*(dfs_rx_ops)).dfs_allow_hw_pulses = Some(ucfg_dfs_allow_hw_pulses);
    (*(dfs_rx_ops)).dfs_is_hw_pulses_allowed = Some(ucfg_dfs_is_hw_pulses_allowed);
    (*(dfs_rx_ops)).dfs_set_fw_adfs_support = Some(tgt_dfs_set_fw_adfs_support);
    (*(dfs_rx_ops)).dfs_reset_dfs_prevchan = Some(utils_dfs_reset_dfs_prevchan);
    (*(dfs_rx_ops)).dfs_init_tmp_psoc_nol = Some(tgt_dfs_init_tmp_psoc_nol);
    (*(dfs_rx_ops)).dfs_deinit_tmp_psoc_nol = Some(tgt_dfs_deinit_tmp_psoc_nol);
    (*(dfs_rx_ops)).dfs_save_dfs_nol_in_psoc = Some(tgt_dfs_save_dfs_nol_in_psoc);
    (*(dfs_rx_ops)).dfs_reinit_nol_from_psoc_copy = Some(tgt_dfs_reinit_nol_from_psoc_copy);
    (*(dfs_rx_ops)).dfs_reinit_precac_lists = Some(tgt_dfs_reinit_precac_lists);
    (*(dfs_rx_ops)).dfs_complete_deferred_tasks = Some(tgt_dfs_complete_deferred_tasks);
    register_precac_auto_chan_rx_ops(dfs_rx_ops);
    register_precac_auto_chan_rx_ops_freq(dfs_rx_ops);
    register_dfs_rx_ops_for_freq(dfs_rx_ops);
    register_rcac_dfs_rx_ops(dfs_rx_ops);
    register_agile_dfs_rx_ops(dfs_rx_ops);
    register_dfs_chan_postnol_rx_ops(dfs_rx_ops);
    register_dfs_bw_expand_rx_ops(dfs_rx_ops);
    register_dfs_puncture_rx_ops(dfs_rx_ops);
    return (0 as u32);
}

// source line 971
unsafe extern "C" fn wlan_lmac_if_umac_tdls_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) -> u32 {
    ((*(rx_ops)).tdls_rx_ops).tdls_ev_handler = Some(tgt_tdls_event_handler);
    return (0 as u32);
}

// source line 987
unsafe extern "C" fn wlan_lmac_if_umac_green_ap_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) -> u32 {
    ((*(rx_ops)).green_ap_rx_ops).is_ps_enabled = Some(wlan_green_ap_is_ps_enabled);
    ((*(rx_ops)).green_ap_rx_ops).is_dbg_print_enabled = Some(ucfg_green_ap_get_debug_prints);
    ((*(rx_ops)).green_ap_rx_ops).ps_set = Some(ucfg_green_ap_set_ps_config);
    ((*(rx_ops)).green_ap_rx_ops).ps_get = Some(ucfg_green_ap_get_ps_config);
    ((*(rx_ops)).green_ap_rx_ops).suspend_handle = Some(wlan_green_ap_suspend_handle);
    return (0 as u32);
}

// source line 1008
unsafe extern "C" fn wlan_lmac_if_umac_ftm_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) -> u32 {
    let mut ftm_rx_ops: *mut wlan_lmac_if_ftm_rx_ops = (((&raw mut (*(rx_ops)).ftm_rx_ops)) as *mut wlan_lmac_if_ftm_rx_ops);
    (*(ftm_rx_ops)).ftm_ev_handler = Some(wlan_ftm_process_utf_event);
    return (0 as u32);
}

// source line 1029
#[inline(always)]
unsafe extern "C" fn wlan_lmac_if_mlo_rx_link_switch_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).mlo_rx_ops).mlo_link_switch_request_handler = Some(mlo_mgr_link_switch_request_params);
    ((*(rx_ops)).mlo_rx_ops).mlo_link_state_switch_event_handler = Some(mlo_mgr_link_state_switch_info_handler);
}

// source line 1052
unsafe extern "C" fn wlan_lmac_if_mlo_mgr_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).mlo_rx_ops).process_link_set_active_resp = Some(mlo_process_link_set_active_resp);
    ((*(rx_ops)).mlo_rx_ops).process_mlo_vdev_tid_to_link_map_event = Some(wlan_mlo_vdev_tid_to_link_map_event);
    ((*(rx_ops)).mlo_rx_ops).process_mlo_link_state_info_event = Some(wlan_handle_ml_link_state_info_event);
    ((*(rx_ops)).mlo_rx_ops).mlo_link_disable_request_handler = Some(wlan_mlo_link_disable_request_handler);
    wlan_lmac_if_mlo_rx_link_switch_ops_register(rx_ops);
}

// source line 1075
unsafe extern "C" fn wlan_lmac_if_twt_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    tgt_twt_register_rx_ops(rx_ops);
}

// source line 1088
unsafe extern "C" fn wlan_lmac_if_dbam_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).dbam_rx_ops).dbam_resp_event = Some(target_if_dbam_process_event);
}

// source line 1101
#[inline(always)]
unsafe extern "C" fn wlan_lmac_if_cached_scan_report_rx_ops_reg(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).scan).cached_scan_report_ev_handler = Some(tgt_scan_cached_scan_report_ev_handler);
}

// source line 1122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_lmac_if_umac_rx_ops_register(mut rx_ops: *mut wlan_lmac_if_rx_ops) -> u32 {
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac if rx ops pointer is NULL\0".as_ptr()) as *const u8), ((b"wlan_lmac_if_umac_rx_ops_register\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_lmac_if_mgmt_txrx_rx_ops_register(rx_ops);
    ((*(rx_ops)).scan).scan_ev_handler = Some(tgt_scan_event_handler);
    ((*(rx_ops)).scan).scan_set_max_active_scans = Some(tgt_scan_set_max_active_scans);
    wlan_lmac_if_cached_scan_report_rx_ops_reg(rx_ops);
    wlan_lmac_if_atf_rx_ops_register(rx_ops);
    wlan_lmac_if_cp_stats_rx_ops_register(rx_ops);
    wlan_target_if_dcs_rx_ops_register(rx_ops);
    wlan_lmac_if_sa_api_rx_ops_register(rx_ops);
    wlan_lmac_if_cfr_rx_ops_register(rx_ops);
    wlan_lmac_if_wifi_radar_rx_ops_register(rx_ops);
    wlan_lmac_if_crypto_rx_ops_register(rx_ops);
    wlan_lmac_if_umac_rx_ops_register_wifi_pos(rx_ops);
    wlan_lmac_if_umac_tdls_rx_ops_register(rx_ops);
    wlan_lmac_if_umac_reg_rx_ops_register(rx_ops);
    wlan_lmac_if_umac_rx_ops_register_p2p(rx_ops);
    wlan_lmac_if_umac_dfs_rx_ops_register(rx_ops);
    wlan_lmac_if_umac_green_ap_rx_ops_register(rx_ops);
    wlan_lmac_if_umac_ftm_rx_ops_register(rx_ops);
    wlan_lmac_if_fd_rx_ops_register(rx_ops);
    tgt_vdev_mgr_rx_ops_register(rx_ops);
    wlan_lmac_if_mlo_mgr_rx_ops_register(rx_ops);
    wlan_lmac_if_twt_rx_ops_register(rx_ops);
    wlan_lmac_if_dbam_rx_ops_register(rx_ops);
    return (0 as u32);
}

// source line 1188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_lmac_if_set_umac_txops_registration_cb(mut handler: Option<unsafe extern "C" fn(*mut wlan_lmac_if_tx_ops) -> u32>) -> u32 {
    wlan_lmac_if_umac_tx_ops_register = handler;
    return (0 as u32);
}

// source line 1196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_lmac_if_set_umac_crypto_rxpn_ops_registration_cb(mut handler: Option<unsafe extern "C" fn(*mut wlan_lmac_if_rx_ops) -> u32>) -> u32 {
    wlan_lmac_if_umac_crypto_rxpn_ops_register = handler;
    return (0 as u32);
}

