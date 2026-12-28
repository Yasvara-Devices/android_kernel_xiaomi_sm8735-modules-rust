// ===========================================================================
// LAYER 1: Module Core Logic — dp_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_main.c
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
    pub static dp_stats_mapping_table: [[i32; 2]; 41] = unsafe { { let mut __init: [[i32; 2]; 41] = core::mem::zeroed();
__init[0][0] = (0 as i32);
__init[0][1] = ((-1i128) as i32);
__init[1][0] = (1 as i32);
__init[1][1] = ((-1i128) as i32);
__init[2][0] = (2 as i32);
__init[2][1] = ((-1i128) as i32);
__init[3][0] = (3 as i32);
__init[3][1] = ((-1i128) as i32);
__init[4][0] = (4 as i32);
__init[4][1] = ((-1i128) as i32);
__init[5][0] = (5 as i32);
__init[5][1] = ((-1i128) as i32);
__init[6][0] = (6 as i32);
__init[6][1] = ((-1i128) as i32);
__init[7][0] = (7 as i32);
__init[7][1] = ((-1i128) as i32);
__init[8][0] = (8 as i32);
__init[8][1] = ((-1i128) as i32);
__init[9][0] = (9 as i32);
__init[9][1] = ((-1i128) as i32);
__init[10][0] = (10 as i32);
__init[10][1] = ((-1i128) as i32);
__init[11][0] = ((-1i128) as i32);
__init[11][1] = ((-1i128) as i32);
__init[12][0] = (12 as i32);
__init[12][1] = ((-1i128) as i32);
__init[13][0] = (13 as i32);
__init[13][1] = ((-1i128) as i32);
__init[14][0] = (14 as i32);
__init[14][1] = ((-1i128) as i32);
__init[15][0] = (15 as i32);
__init[15][1] = ((-1i128) as i32);
__init[16][0] = (16 as i32);
__init[16][1] = ((-1i128) as i32);
__init[17][0] = (17 as i32);
__init[17][1] = ((-1i128) as i32);
__init[18][0] = (18 as i32);
__init[18][1] = ((-1i128) as i32);
__init[19][0] = (256 as i32);
__init[19][1] = ((-1i128) as i32);
__init[20][0] = ((-1i128) as i32);
__init[20][1] = (0 as i32);
__init[21][0] = ((-1i128) as i32);
__init[21][1] = (1 as i32);
__init[22][0] = ((-1i128) as i32);
__init[22][1] = (2 as i32);
__init[23][0] = ((-1i128) as i32);
__init[23][1] = (3 as i32);
__init[24][0] = ((-1i128) as i32);
__init[24][1] = (4 as i32);
__init[25][0] = ((-1i128) as i32);
__init[25][1] = (5 as i32);
__init[26][0] = ((-1i128) as i32);
__init[26][1] = (6 as i32);
__init[27][0] = ((-1i128) as i32);
__init[27][1] = (7 as i32);
__init[28][0] = ((-1i128) as i32);
__init[28][1] = (8 as i32);
__init[29][0] = ((-1i128) as i32);
__init[29][1] = (9 as i32);
__init[30][0] = ((-1i128) as i32);
__init[30][1] = (10 as i32);
__init[31][0] = ((-1i128) as i32);
__init[31][1] = (11 as i32);
__init[32][0] = ((-1i128) as i32);
__init[32][1] = (12 as i32);
__init[33][0] = ((-1i128) as i32);
__init[33][1] = (13 as i32);
__init[34][0] = ((-1i128) as i32);
__init[34][1] = (14 as i32);
__init[35][0] = ((-1i128) as i32);
__init[35][1] = (15 as i32);
__init[36][0] = ((-1i128) as i32);
__init[36][1] = (16 as i32);
__init[37][0] = ((-1i128) as i32);
__init[37][1] = (17 as i32);
__init[38][0] = (30 as i32);
__init[38][1] = ((-1i128) as i32);
__init[39][0] = (22 as i32);
__init[39][1] = ((-1i128) as i32);
__init[40][0] = ((-1i128) as i32);
__init[40][1] = (18 as i32);
__init } };
    pub static mut dp_ops_wds: cdp_wds_ops = unsafe { { let mut __init: cdp_wds_ops = core::mem::zeroed();
__init.vdev_set_wds = Some(dp_vdev_set_wds);
__init } };
    pub static mut dp_ops_cmn: cdp_cmn_ops = unsafe { { let mut __init: cdp_cmn_ops = core::mem::zeroed();
__init.txrx_soc_attach_target = Some(dp_soc_attach_target_wifi3);
__init.txrx_vdev_attach = Some(dp_vdev_attach_wifi3);
__init.txrx_vdev_detach = Some(dp_vdev_detach_wifi3);
__init.txrx_pdev_attach = Some(dp_pdev_attach_wifi3);
__init.txrx_pdev_post_attach = Some(dp_pdev_post_attach_wifi3);
__init.txrx_pdev_detach = Some(dp_pdev_detach_wifi3);
__init.txrx_pdev_deinit = Some(dp_pdev_deinit_wifi3);
__init.txrx_peer_create = Some(dp_peer_create_wifi3);
__init.txrx_peer_setup = Some(dp_peer_setup_wifi3_wrapper);
__init.txrx_peer_teardown = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut u8) -> u32>::None);
__init.txrx_peer_add_ast = Some(dp_peer_add_ast_wifi3);
__init.txrx_peer_update_ast = Some(dp_peer_update_ast_wifi3);
__init.txrx_peer_get_ast_info_by_soc = Some(dp_peer_get_ast_info_by_soc_wifi3);
__init.txrx_peer_get_ast_info_by_pdev = Some(dp_peer_get_ast_info_by_pdevid_wifi3);
__init.txrx_peer_ast_delete_by_soc = Some(dp_peer_ast_entry_del_by_soc);
__init.txrx_peer_ast_delete_by_pdev = Some(dp_peer_ast_entry_del_by_pdev);
__init.txrx_peer_HMWDS_ast_delete = Some(dp_peer_HMWDS_ast_entry_del);
__init.txrx_peer_delete = Some(dp_peer_delete_wifi3);
__init.txrx_vdev_register = Some(dp_vdev_register_wifi3);
__init.txrx_soc_detach = Some(dp_soc_detach_wifi3);
__init.txrx_soc_deinit = Some(dp_soc_deinit_wifi3);
__init.txrx_soc_init = Some(dp_soc_init_wifi3);
__init.txrx_tso_soc_attach = Some(dp_tso_soc_attach);
__init.txrx_tso_soc_detach = Some(dp_tso_soc_detach);
__init.tx_send = Some(dp_tx_send);
__init.tx_send_exc = Some(dp_tx_send_exception);
__init.set_tx_pause = Some(dp_set_tx_pause);
__init.txrx_pdev_init = Some(dp_pdev_init_wifi3);
__init.txrx_get_vdev_mac_addr = Some(dp_get_vdev_mac_addr_wifi3);
__init.txrx_get_ctrl_pdev_from_vdev = Some(dp_get_ctrl_pdev_from_vdev_wifi3);
__init.txrx_ath_getstats = Some(dp_get_device_stats);
__init.addba_requestprocess = Some(dp_addba_requestprocess_wifi3);
__init.addba_responsesetup = Some(dp_addba_responsesetup_wifi3);
__init.addba_resp_tx_completion = Some(dp_addba_resp_tx_completion_wifi3);
__init.delba_process = Some(dp_delba_process_wifi3);
__init.set_addba_response = Some(dp_set_addba_response);
__init.flush_cache_rx_queue = (Option::<unsafe extern "C" fn()>::None);
__init.tid_update_ba_win_size = Some(dp_rx_tid_update_ba_win_size);
__init.set_vdev_dscp_tid_map = Some(dp_set_vdev_dscp_tid_map_wifi3);
__init.set_pdev_dscp_tid_map = Some(dp_set_pdev_dscp_tid_map_wifi3);
__init.txrx_get_total_per = Some(dp_get_total_per);
__init.txrx_stats_request = Some(dp_txrx_stats_request);
__init.txrx_get_peer_mac_from_peer_id = Some(dp_get_peer_mac_from_peer_id);
__init.display_stats = Some(dp_txrx_dump_stats);
__init.notify_asserted_soc = Some(dp_soc_notify_asserted_soc);
__init.txrx_intr_attach = Some(dp_soc_interrupt_attach_wrapper);
__init.txrx_intr_detach = Some(dp_soc_interrupt_detach_wrapper);
__init.txrx_ppeds_stop = Some(dp_soc_ppeds_stop);
__init.set_key_sec_type = Some(dp_set_key_sec_type_wifi3);
__init.update_config_parameters = Some(dp_update_config_parameters);
__init.txrx_data_tx_cb_set = Some(dp_txrx_data_tx_cb_set);
__init.get_dp_txrx_handle = Some(dp_pdev_get_dp_txrx_handle);
__init.set_dp_txrx_handle = Some(dp_pdev_set_dp_txrx_handle);
__init.get_vdev_dp_ext_txrx_handle = Some(dp_vdev_get_dp_ext_handle);
__init.set_vdev_dp_ext_txrx_handle = Some(dp_vdev_set_dp_ext_handle);
__init.get_soc_dp_txrx_handle = Some(dp_soc_get_dp_txrx_handle);
__init.set_soc_dp_txrx_handle = Some(dp_soc_set_dp_txrx_handle);
__init.map_pdev_to_lmac = Some(dp_soc_map_pdev_to_lmac);
__init.handle_mode_change = Some(dp_soc_handle_pdev_mode_change);
__init.set_pdev_status_down = Some(dp_soc_set_pdev_status_down);
__init.txrx_peer_reset_ast = Some(dp_wds_reset_ast_wifi3);
__init.txrx_peer_reset_ast_table = Some(dp_wds_reset_ast_table_wifi3);
__init.txrx_peer_flush_ast_table = Some(dp_wds_flush_ast_table_wifi3);
__init.txrx_peer_map_attach = Some(dp_peer_map_attach_wifi3);
__init.set_soc_param = Some(dp_soc_set_param);
__init.txrx_get_os_rx_handles_from_vdev = Some(dp_get_os_rx_handles_from_vdev_wifi3);
__init.set_pn_check = Some(dp_set_pn_check_wifi3);
__init.txrx_set_ba_aging_timeout = Some(dp_set_ba_aging_timeout);
__init.txrx_get_ba_aging_timeout = Some(dp_get_ba_aging_timeout);
__init.delba_tx_completion = Some(dp_delba_tx_completion_wifi3);
__init.set_pdev_pcp_tid_map = Some(dp_set_pdev_pcp_tid_map_wifi3);
__init.set_vdev_pcp_tid_map = Some(dp_set_vdev_pcp_tid_map_wifi3);
__init.get_dp_capabilities = Some(dp_get_cfg_capabilities);
__init.txrx_get_cfg = Some(dp_get_cfg);
__init.set_rate_stats_ctx = Some(dp_soc_set_rate_stats_ctx);
__init.get_rate_stats_ctx = Some(dp_soc_get_rate_stats_ctx);
__init.txrx_peer_flush_rate_stats = Some(dp_peer_flush_rate_stats);
__init.txrx_flush_rate_stats_request = Some(dp_flush_rate_stats_req);
__init.txrx_peer_get_peerstats_ctx = Some(dp_peer_get_peerstats_ctx);
__init.txrx_cp_peer_del_response = Some(dp_cp_peer_del_resp_handler);
__init.set_vlan_groupkey = Some(dp_set_vlan_groupkey);
__init.get_peer_mac_list = Some(dp_get_peer_mac_list);
__init.get_peer_id = Some(dp_get_peer_id);
__init.txrx_drain = Some(dp_drain_txrx);
__init.set_rtpm_tput_policy = Some(dp_set_rtpm_tput_policy_requirement);
__init.txrx_sysfs_fill_stats = Some(dp_sysfs_fill_stats);
__init.txrx_sysfs_set_stat_type = Some(dp_sysfs_set_stat_type);
__init.txrx_umac_reset_deinit = Some(dp_soc_umac_reset_deinit);
__init.txrx_umac_reset_init = Some(dp_soc_umac_reset_init);
__init.txrx_get_tsf_time = Some(dp_get_tsf_time);
__init.txrx_get_tsf2_offset = Some(dp_get_tsf2_scratch_reg);
__init.txrx_get_tqm_offset = Some(dp_get_tqm_scratch_reg);
__init.get_fst_cmem_base = Some(dp_rx_fisa_get_cmem_base);
__init.calculate_per_ring_pkt_avg = Some(dp_rx_calculate_per_ring_pkt_avg);
__init.get_per_ring_pkt_avg = Some(dp_rx_get_per_ring_pkt_avg);
__init.get_ext_grp_id_from_reo_num = Some(dp_soc_get_ext_grp_id_from_reo_num);
__init } };
    pub static mut dp_ops_ctrl: cdp_ctrl_ops = unsafe { { let mut __init: cdp_ctrl_ops = core::mem::zeroed();
__init.txrx_peer_authorize = Some(dp_peer_authorize);
__init.txrx_peer_get_authorize = Some(dp_peer_get_authorize);
__init.txrx_set_vdev_param = Some(dp_set_vdev_param_wrapper);
__init.txrx_set_psoc_param = Some(dp_set_psoc_param);
__init.txrx_get_psoc_param = Some(dp_get_psoc_param);
__init.txrx_set_pdev_reo_dest = Some(dp_set_pdev_reo_dest);
__init.txrx_get_pdev_reo_dest = Some(dp_get_pdev_reo_dest);
__init.txrx_get_sec_type = Some(dp_get_sec_type);
__init.txrx_wdi_event_sub = Some(dp_wdi_event_sub);
__init.txrx_wdi_event_unsub = Some(dp_wdi_event_unsub);
__init.txrx_set_pdev_param = Some(dp_set_pdev_param);
__init.txrx_get_pdev_param = Some(dp_get_pdev_param);
__init.txrx_set_peer_param = Some(dp_set_peer_param_wrapper);
__init.txrx_get_peer_param = Some(dp_get_peer_param);
__init.set_key = Some(dp_set_michael_key);
__init.txrx_get_vdev_param = Some(dp_get_vdev_param);
__init.calculate_delay_stats = Some(dp_calculate_delay_stats);
__init.txrx_peer_set_vlan_id = Some(dp_peer_set_vlan_id);
__init.txrx_set_delta_tsf = Some(dp_set_delta_tsf);
__init.txrx_set_tsf_ul_delay_report = Some(dp_set_tsf_ul_delay_report);
__init.txrx_get_uplink_delay = Some(dp_get_uplink_delay);
__init.txrx_peer_flush_frags = Some(dp_peer_flush_frags);
__init.txrx_fisa_config = Some(dp_fisa_config);
__init.txrx_get_pdev_mlo_timestamp_offset = Some(dp_get_pdev_mlo_timestamp_offset);
__init.txrx_set_req_buff_descs = Some(dp_rx_set_req_buff_descs);
__init.txrx_get_num_buff_descs_info = Some(dp_rx_get_num_buff_descs_info);
__init.txrx_buffers_replenish_on_demand = Some(dp_rx_buffers_replenish_on_demand);
__init } };
    pub static mut dp_ops_me: cdp_me_ops = unsafe { unsafe { core::mem::zeroed() } };
    pub static mut dp_ops_host_stats: cdp_host_stats_ops = unsafe { { let mut __init: cdp_host_stats_ops = core::mem::zeroed();
__init.txrx_per_peer_stats = Some(dp_get_host_peer_stats);
__init.get_fw_peer_stats = Some(dp_get_fw_peer_stats);
__init.get_htt_stats = Some(dp_get_htt_stats);
__init.txrx_stats_publish = Some(dp_txrx_stats_publish);
__init.txrx_get_vdev_stats = Some(dp_txrx_get_vdev_stats);
__init.txrx_get_peer_stats = Some(dp_txrx_get_peer_stats);
__init.txrx_get_peer_stats_based_on_peer_type = Some(dp_txrx_get_peer_stats_based_on_peer_type);
__init.txrx_get_soc_stats = Some(dp_txrx_get_soc_stats);
__init.txrx_get_peer_stats_param = Some(dp_txrx_get_peer_stats_param);
__init.txrx_get_per_link_stats = Some(dp_txrx_get_per_link_peer_stats);
__init.txrx_reset_peer_stats = Some(dp_txrx_reset_peer_stats);
__init.txrx_get_pdev_stats = Some(dp_txrx_get_pdev_stats);
__init.txrx_get_ratekbps = Some(dp_txrx_get_ratekbps);
__init.txrx_update_vdev_stats = Some(dp_txrx_update_vdev_host_stats);
__init.txrx_get_peer_delay_stats = Some(dp_txrx_get_peer_delay_stats);
__init.txrx_get_peer_jitter_stats = Some(dp_txrx_get_peer_jitter_stats);
__init.txrx_get_pdev_tid_stats = Some(dp_pdev_get_tid_stats);
__init.txrx_get_peer_extd_rate_link_stats = Some(dp_get_peer_extd_rate_link_stats);
__init.get_pdev_obss_stats = Some(dp_get_obss_stats);
__init.clear_pdev_obss_pd_stats = Some(dp_clear_pdev_obss_pd_stats);
__init.txrx_get_interface_stats = Some(dp_txrx_get_interface_stats);
__init } };
    pub static mut dp_ops_raw: cdp_raw_ops = unsafe { unsafe { core::mem::zeroed() } };
    pub static mut dp_ops_cfr: cdp_cfr_ops = unsafe { { let mut __init: cdp_cfr_ops = core::mem::zeroed();
__init.txrx_get_cfr_rcc = Some(dp_get_cfr_rcc);
__init.txrx_set_cfr_rcc = Some(dp_set_cfr_rcc);
__init.txrx_get_cfr_dbg_stats = Some(dp_get_cfr_dbg_stats);
__init.txrx_clear_cfr_dbg_stats = Some(dp_clear_cfr_dbg_stats);
__init } };
    pub static mut dp_ops_misc: cdp_misc_ops = unsafe { { let mut __init: cdp_misc_ops = core::mem::zeroed();
__init.tx_non_std = Some(dp_tx_non_std);
__init.get_opmode = Some(dp_get_opmode);
__init.runtime_suspend = Some(dp_runtime_suspend);
__init.runtime_resume = Some(dp_runtime_resume);
__init.get_num_rx_contexts = Some(dp_get_num_rx_contexts);
__init.get_tx_ack_stats = Some(dp_tx_get_success_ack_stats);
__init.txrx_data_stall_cb_register = Some(dp_register_data_stall_detect_cb);
__init.txrx_data_stall_cb_deregister = Some(dp_deregister_data_stall_detect_cb);
__init.txrx_post_data_stall_event = Some(dp_txrx_post_data_stall_event);
__init.txrx_ext_stats_request = Some(dp_txrx_ext_stats_request);
__init.request_rx_hw_stats = Some(dp_request_rx_hw_stats);
__init.reset_rx_hw_ext_stats = Some(dp_reset_rx_hw_ext_stats);
__init.vdev_inform_ll_conn = Some(dp_vdev_inform_ll_conn);
__init.set_swlm_enable = Some(dp_soc_set_swlm_enable);
__init.is_swlm_enabled = Some(dp_soc_is_swlm_enabled);
__init.display_txrx_hw_info = Some(dp_display_srng_info);
__init.get_tx_rings_grp_bitmap = Some(dp_get_tx_rings_grp_bitmap);
__init.mark_first_wakeup_packet = Some(dp_mark_first_wakeup_packet);
__init.update_mac_id = Some(dp_vdev_update_lmacid);
__init.set_peer_txq_flush_config = Some(dp_set_peer_txq_flush_config);
__init.register_pktdump_cb = Some(dp_register_packetdump_callback);
__init.unregister_pktdump_cb = Some(dp_deregister_packetdump_callback);
__init.set_bus_vote_lvl_high = Some(dp_set_bus_vote_lvl_high);
__init.get_bus_vote_lvl_high = Some(dp_get_bus_vote_lvl_high);
__init } };
    pub static mut dp_ops_flowctl: cdp_flowctl_ops = unsafe { { let mut __init: cdp_flowctl_ops = core::mem::zeroed();
__init.flow_pool_map_handler = Some(dp_tx_flow_pool_map);
__init.flow_pool_unmap_handler = Some(dp_tx_flow_pool_unmap);
__init.register_pause_cb = Some(dp_txrx_register_pause_cb);
__init.dump_flow_pool_info = Some(dp_tx_dump_flow_pool_info);
__init.tx_desc_thresh_reached = Some(dp_tx_desc_thresh_reached);
__init } };
    pub static mut dp_ops_l_flowctl: cdp_lflowctl_ops = unsafe { unsafe { core::mem::zeroed() } };
    pub static mut dp_ops_bus: cdp_bus_ops = unsafe { { let mut __init: cdp_bus_ops = core::mem::zeroed();
__init.bus_suspend = Some(dp_bus_suspend);
__init.bus_resume = Some(dp_bus_resume);
__init.process_wow_ack_rsp = Some(dp_process_wow_ack_rsp);
__init.process_target_suspend_req = Some(dp_process_target_suspend_req);
__init } };
    pub static mut dp_ops_throttle: cdp_throttle_ops = unsafe { unsafe { core::mem::zeroed() } };
    pub static mut dp_ops_cfg: cdp_cfg_ops = unsafe { unsafe { core::mem::zeroed() } };
    pub static mut dp_ops_ocb: cdp_ocb_ops = unsafe { unsafe { core::mem::zeroed() } };
    pub static mut dp_ops_mob_stats: cdp_mob_stats_ops = unsafe { { let mut __init: cdp_mob_stats_ops = core::mem::zeroed();
__init.clear_stats = Some(dp_txrx_clear_dump_stats);
__init } };
    pub static mut dp_ops_peer: cdp_peer_ops = unsafe { { let mut __init: cdp_peer_ops = core::mem::zeroed();
__init.register_peer = Some(dp_register_peer);
__init.clear_peer = Some(dp_clear_peer);
__init.find_peer_exist = Some(dp_find_peer_exist);
__init.find_peer_exist_on_vdev = Some(dp_find_peer_exist_on_vdev);
__init.find_peer_exist_on_other_vdev = Some(dp_find_peer_exist_on_other_vdev);
__init.peer_state_update = Some(dp_peer_state_update);
__init.get_vdevid = Some(dp_get_vdevid);
__init.get_vdev_by_peer_addr = Some(dp_get_vdev_by_peer_addr);
__init.peer_get_peer_mac_addr = Some(dp_peer_get_peer_mac_addr);
__init.get_peer_state = Some(dp_get_peer_state);
__init.peer_flush_frags = Some(dp_peer_flush_frags);
__init.set_peer_as_tdls_peer = Some(dp_set_peer_as_tdls_peer);
__init.get_info_by_peer_addr = Some(dp_get_info_by_peer_mac);
__init } };
    pub static mut cdp_fw_to_hw_delay: [u16; 13] = unsafe { { let mut __init: [u16; 13] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((2 as i32)) as u16);
__init[2] = (((4 as i32)) as u16);
__init[3] = (((6 as i32)) as u16);
__init[4] = (((8 as i32)) as u16);
__init[5] = (((10 as i32)) as u16);
__init[6] = (((20 as i32)) as u16);
__init[7] = (((30 as i32)) as u16);
__init[8] = (((40 as i32)) as u16);
__init[9] = (((50 as i32)) as u16);
__init[10] = (((100 as i32)) as u16);
__init[11] = (((250 as i32)) as u16);
__init[12] = (((500 as i32)) as u16);
__init } };
    pub static mut cdp_sw_enq_delay: [u16; 13] = unsafe { { let mut __init: [u16; 13] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((1 as i32)) as u16);
__init[2] = (((2 as i32)) as u16);
__init[3] = (((3 as i32)) as u16);
__init[4] = (((4 as i32)) as u16);
__init[5] = (((5 as i32)) as u16);
__init[6] = (((6 as i32)) as u16);
__init[7] = (((7 as i32)) as u16);
__init[8] = (((8 as i32)) as u16);
__init[9] = (((9 as i32)) as u16);
__init[10] = (((10 as i32)) as u16);
__init[11] = (((11 as i32)) as u16);
__init[12] = (((12 as i32)) as u16);
__init } };
    pub static mut cdp_intfrm_delay: [u16; 13] = unsafe { { let mut __init: [u16; 13] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((5 as i32)) as u16);
__init[2] = (((10 as i32)) as u16);
__init[3] = (((15 as i32)) as u16);
__init[4] = (((20 as i32)) as u16);
__init[5] = (((25 as i32)) as u16);
__init[6] = (((30 as i32)) as u16);
__init[7] = (((35 as i32)) as u16);
__init[8] = (((40 as i32)) as u16);
__init[9] = (((45 as i32)) as u16);
__init[10] = (((50 as i32)) as u16);
__init[11] = (((55 as i32)) as u16);
__init[12] = (((60 as i32)) as u16);
__init } };
}
pub use __globals::dp_stats_mapping_table;
use __globals::dp_ops_wds;
use __globals::dp_ops_cmn;
use __globals::dp_ops_ctrl;
use __globals::dp_ops_me;
use __globals::dp_ops_host_stats;
use __globals::dp_ops_raw;
use __globals::dp_ops_cfr;
use __globals::dp_ops_misc;
use __globals::dp_ops_flowctl;
use __globals::dp_ops_l_flowctl;
use __globals::dp_ops_bus;
use __globals::dp_ops_throttle;
use __globals::dp_ops_cfg;
use __globals::dp_ops_ocb;
use __globals::dp_ops_mob_stats;
use __globals::dp_ops_peer;
use __globals::cdp_fw_to_hw_delay;
use __globals::cdp_sw_enq_delay;
use __globals::cdp_intfrm_delay;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_srng_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_srng_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_srng_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_srng_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_srng_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_srng_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_srng_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_srng_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_should_timer_irq_yield: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_should_timer_irq_yield ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_link_desc_ring_replenish: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_link_desc_ring_replenish ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_vdev_unref_delete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_vdev_unref_delete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_peer_unref_delete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_peer_unref_delete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_txrx_peer_unref_delete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_txrx_peer_unref_delete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_update_num_mac_rings_for_dbs: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_update_num_mac_rings_for_dbs ; .previous");

// source line 453
unsafe extern "C" fn dp_get_num_rx_contexts(mut soc_hdl: *mut cdp_soc_t) -> i32 {
    let mut num_rx_contexts: i32 = 0 as i32;
    let mut reo_config: u32 = 0 as u32;
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    reo_config = wlan_cfg_get_reo_rings_mapping((*(soc)).wlan_cfg_ctx);
    num_rx_contexts = ((qdf_get_hweight32(reo_config)) as i32);
    return num_rx_contexts;
}

// source line 565
unsafe extern "C" fn dp_print_mec_stats(mut soc: *mut dp_soc) {
}

// source line 570
unsafe extern "C" fn dp_peer_add_ast_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut mac_addr: *mut u8, mut r#type: u32, mut flags: u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut status: u32 = (0 as u32);
    let mut peer: *mut dp_peer = dp_peer_find_hash_find(((soc_hdl) as *mut dp_soc), peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((129 as i32)) as u32), ((b"Peer is NULL!\0".as_ptr()) as *const u8));
        return ret;
    }
    status = dp_peer_add_ast(((soc_hdl) as *mut dp_soc), peer, mac_addr, r#type, flags);
    if ((((((status) == ((0 as u32)))) || (((status) == ((((6 as i32)) as u32)))))) || (((status) == ((((3 as i32)) as u32))))) {
        ret = (0 as i32);
    }
    dp_hmwds_ast_add_notify(peer, mac_addr, r#type, status, ((0 as i32)) != 0);
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return ret;
}

// source line 606
unsafe extern "C" fn dp_peer_update_ast_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut wds_macaddr: *mut u8, mut flags: u32) -> i32 {
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    if (*(soc)).ast_offload_support {
        return status;
    }
    peer = dp_peer_find_hash_find(((soc_hdl) as *mut dp_soc), peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((129 as i32)) as u32), ((b"Peer is NULL!\0".as_ptr()) as *const u8));
        return status;
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_peer_update_ast_wifi3\0".as_ptr()) as *const u8));
    ast_entry = dp_peer_ast_hash_find_by_pdevid(soc, wds_macaddr, (*((*((*(peer)).vdev)).pdev)).pdev_id);
    if !(ast_entry).is_null() {
        status = dp_peer_update_ast(soc, peer, ast_entry, flags);
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return status;
}

// source line 654
unsafe extern "C" fn dp_peer_reset_ast_entries(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut arg: *mut core::ffi::c_void) {
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut tmp_ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    {
        ast_entry = (*((((&raw mut (*(peer)).ast_entry_list)) as *mut __anon_rec_9b1582fa70c3))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_ast_entry = tmp_ast_entry; ast_entry = __v; __v }; }
            if !(((!(ast_entry).is_null()) && (({ { let __v: *mut dp_ast_entry = ((*(ast_entry)).ase_list_elem).tqe_next; tmp_ast_entry = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            if (((((*(ast_entry)).r#type) == ((((4 as i32)) as u32)))) || ((((*(ast_entry)).r#type) == ((((7 as i32)) as u32))))) {
                dp_peer_del_ast(soc, ast_entry);
            }
        }
    }
}

// source line 675
unsafe extern "C" fn dp_wds_reset_ast_wifi3(mut soc_hdl: *mut cdp_soc_t, mut wds_macaddr: *mut u8, mut peer_mac_addr: *mut u8, mut vdev_id: u8) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    if (*(soc)).ast_offload_support {
        return (((16 as i32)) as u32);
    }
    vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    pdev = (*(vdev)).pdev;
    if !(peer_mac_addr).is_null() {
        peer = dp_peer_find_hash_find(soc, peer_mac_addr, (0 as i32), (*(vdev)).vdev_id, (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
            return (((16 as i32)) as u32);
        }
        qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_wds_reset_ast_wifi3\0".as_ptr()) as *const u8));
        dp_peer_reset_ast_entries(soc, peer, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    } else {
        if !(wds_macaddr).is_null() {
            qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_wds_reset_ast_wifi3\0".as_ptr()) as *const u8));
            ast_entry = dp_peer_ast_hash_find_by_pdevid(soc, wds_macaddr, (*(pdev)).pdev_id);
            if !(ast_entry).is_null() {
                if (((((*(ast_entry)).r#type) == ((((4 as i32)) as u32)))) || ((((*(ast_entry)).r#type) == ((((7 as i32)) as u32))))) {
                    dp_peer_del_ast(soc, ast_entry);
                }
            }
            qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        }
    }
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 734
unsafe extern "C" fn dp_wds_reset_ast_table_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    if (*(soc)).ast_offload_support {
        return (0 as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_wds_reset_ast_table_wifi3\0".as_ptr()) as *const u8));
    dp_soc_iterate_peer(soc, Some(dp_peer_reset_ast_entries), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((7 as i32)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 760
unsafe extern "C" fn dp_peer_flush_ast_entries(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut arg: *mut core::ffi::c_void) {
    let mut ase: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut temp_ase: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    {
        ase = (*((((&raw mut (*(peer)).ast_entry_list)) as *mut __anon_rec_9b1582fa70c3))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_ast_entry = temp_ase; ase = __v; __v }; }
            if !(((!(ase).is_null()) && (({ { let __v: *mut dp_ast_entry = ((*(ase)).ase_list_elem).tqe_next; temp_ase = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            if (((((((*(ase)).r#type) == ((((1 as i32)) as u32)))) || ((((*(ase)).r#type) == ((((2 as i32)) as u32)))))) || ((((*(ase)).r#type) == ((((5 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            dp_peer_del_ast(soc, ase);
        }
    }
}

// source line 783
unsafe extern "C" fn dp_wds_flush_ast_table_wifi3(mut soc_hdl: *mut cdp_soc_t) {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_wds_flush_ast_table_wifi3\0".as_ptr()) as *const u8));
    dp_soc_iterate_peer(soc, Some(dp_peer_flush_ast_entries), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((7 as i32)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    dp_peer_mec_flush_entries(soc);
}

// source line 856
#[inline(always)]
unsafe extern "C" fn dp_peer_check_ast_offload(mut soc: *mut dp_soc) -> bool {
    if (*(soc)).ast_offload_support {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 877
unsafe extern "C" fn dp_peer_get_ast_info_by_soc_wifi3(mut soc_hdl: *mut cdp_soc_t, mut ast_mac_addr: *mut u8, mut ast_entry_info: *mut cdp_ast_entry_info) -> bool {
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    if dp_peer_check_ast_offload(soc) {
        return ((0 as i32)) != 0;
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_peer_get_ast_info_by_soc_wifi3\0".as_ptr()) as *const u8));
    ast_entry = dp_peer_ast_hash_find_soc(soc, ast_mac_addr);
    if (((!(!(ast_entry).is_null()))) || (((((((*(ast_entry)).delete_in_progress) as i32)) != 0) && ((!(((*(ast_entry)).callback).is_some())))))) {
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        return ((0 as i32)) != 0;
    }
    peer = dp_peer_get_ref_by_id(soc, (*(ast_entry)).peer_id, (((15 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        return ((0 as i32)) != 0;
    }
    (*(ast_entry_info)).r#type = (*(ast_entry)).r#type;
    (*(ast_entry_info)).pdev_id = (*(ast_entry)).pdev_id;
    (*(ast_entry_info)).vdev_id = (*(ast_entry)).vdev_id;
    (*(ast_entry_info)).peer_id = (*(ast_entry)).peer_id;
    qdf_mem_copy((((((((((&raw mut (*(ast_entry_info)).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    dp_peer_unref_delete(peer, (((15 as i32)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    return ((1 as i32)) != 0;
}

// source line 929
unsafe extern "C" fn dp_peer_get_ast_info_by_pdevid_wifi3(mut soc_hdl: *mut cdp_soc_t, mut ast_mac_addr: *mut u8, mut pdev_id: u8, mut ast_entry_info: *mut cdp_ast_entry_info) -> bool {
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    if (*(soc)).ast_offload_support {
        return ((0 as i32)) != 0;
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_peer_get_ast_info_by_pdevid_wifi3\0".as_ptr()) as *const u8));
    ast_entry = dp_peer_ast_hash_find_by_pdevid(soc, ast_mac_addr, pdev_id);
    if (((!(!(ast_entry).is_null()))) || (((((((*(ast_entry)).delete_in_progress) as i32)) != 0) && ((!(((*(ast_entry)).callback).is_some())))))) {
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        return ((0 as i32)) != 0;
    }
    peer = dp_peer_get_ref_by_id(soc, (*(ast_entry)).peer_id, (((15 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        return ((0 as i32)) != 0;
    }
    (*(ast_entry_info)).r#type = (*(ast_entry)).r#type;
    (*(ast_entry_info)).pdev_id = (*(ast_entry)).pdev_id;
    (*(ast_entry_info)).vdev_id = (*(ast_entry)).vdev_id;
    (*(ast_entry_info)).peer_id = (*(ast_entry)).peer_id;
    qdf_mem_copy((((((((((&raw mut (*(ast_entry_info)).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    dp_peer_unref_delete(peer, (((15 as i32)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    return ((1 as i32)) != 0;
}

// source line 984
unsafe extern "C" fn dp_peer_ast_entry_del_by_soc(mut soc_handle: *mut cdp_soc_t, mut mac_addr: *mut u8, mut callback: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)>, mut cookie: *mut core::ffi::c_void) -> u32 {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut cb: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (*(soc)).ast_offload_support {
        return ((((4 as i32)).wrapping_neg()) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_peer_ast_entry_del_by_soc\0".as_ptr()) as *const u8));
    ast_entry = dp_peer_ast_hash_find_soc(soc, mac_addr);
    if (!(!(ast_entry).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        return ((((4 as i32)).wrapping_neg()) as u32);
    }
    if ((*(ast_entry)).callback).is_some() {
        cb = (*(ast_entry)).callback;
        arg = (*(ast_entry)).cookie;
    }
    (*(ast_entry)).callback = callback;
    (*(ast_entry)).cookie = cookie;
    if (!((*(ast_entry)).delete_in_progress)) {
        dp_peer_del_ast(soc, ast_entry);
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    if (cb).is_some() {
        ((cb).unwrap_unchecked())((*(soc)).ctrl_psoc, dp_soc_to_cdp_soc(soc), arg, (((1 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 1045
unsafe extern "C" fn dp_peer_ast_entry_del_by_pdev(mut soc_handle: *mut cdp_soc_t, mut mac_addr: *mut u8, mut pdev_id: u8, mut callback: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)>, mut cookie: *mut core::ffi::c_void) -> u32 {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut cb: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (*(soc)).ast_offload_support {
        return ((((4 as i32)).wrapping_neg()) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_peer_ast_entry_del_by_pdev\0".as_ptr()) as *const u8));
    ast_entry = dp_peer_ast_hash_find_by_pdevid(soc, mac_addr, pdev_id);
    if (!(!(ast_entry).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        return ((((4 as i32)).wrapping_neg()) as u32);
    }
    if ((*(ast_entry)).callback).is_some() {
        cb = (*(ast_entry)).callback;
        arg = (*(ast_entry)).cookie;
    }
    (*(ast_entry)).callback = callback;
    (*(ast_entry)).cookie = cookie;
    if (!((*(ast_entry)).delete_in_progress)) {
        dp_peer_del_ast(soc, ast_entry);
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    if (cb).is_some() {
        ((cb).unwrap_unchecked())((*(soc)).ctrl_psoc, dp_soc_to_cdp_soc(soc), arg, (((1 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 1109
unsafe extern "C" fn dp_peer_HMWDS_ast_entry_del(mut soc_handle: *mut cdp_soc_t, mut vdev_id: u8, mut wds_macaddr: *mut u8, mut r#type: u8, mut delete_in_fw: u8) -> u32 {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    if (*(soc)).ast_offload_support {
        dp_del_wds_entry_wrapper(soc, vdev_id, wds_macaddr, r#type, delete_in_fw);
        return (0 as u32);
    }
    return ((((4 as i32)).wrapping_neg()) as u32);
}

// source line 1198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_ast_stats(mut soc: *mut dp_soc) {
    DP_PRINT_STATS(((b"AST Stats not available.Enable FEATURE_AST\0".as_ptr()) as *const u8));
    return;
}

// source line 1214
unsafe extern "C" fn dp_print_peer_info(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut arg: *mut core::ffi::c_void) {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    txrx_peer = dp_get_txrx_peer(peer);
    if (!(!(txrx_peer).is_null())) {
        return;
    }
    DP_PRINT_STATS(((b" peer id = %d peer_mac_addr = %pM nawds_enabled = %d bss_peer = %d wds_enabled = %d tx_cap_enabled = %d rx_cap_enabled = %d\0".as_ptr()) as *const u8), (((*(peer)).peer_id) as i32), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), ((dp_txrx_peer::__bf_get_nawds_enabled(((txrx_peer) as *const dp_txrx_peer))) as i32), ((dp_txrx_peer::__bf_get_bss_peer(((txrx_peer) as *const dp_txrx_peer))) as i32), ((dp_txrx_peer::__bf_get_wds_enabled(((txrx_peer) as *const dp_txrx_peer))) as i32), ((dp_monitor_is_tx_cap_enabled(peer)) as i32), ((dp_monitor_is_rx_cap_enabled(peer)) as i32));
}

// source line 1244
unsafe extern "C" fn dp_print_peer_table(mut vdev: *mut dp_vdev) {
    DP_PRINT_STATS(((b"Dumping Peer Table  Stats:\0".as_ptr()) as *const u8));
    dp_vdev_iterate_peer(vdev, Some(dp_print_peer_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((8 as i32)) as u32));
}

// source line 1253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_context_alloc_mem(mut soc: *mut dp_soc, mut ctxt_type: u32, mut ctxt_size: u64) -> *mut core::ffi::c_void {
    let mut ctxt_mem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_dynamic_alloc: {
            if (!(((*(((*(soc)).cdp_soc).ol_ops)).dp_prealloc_get_context).is_some())) {
                qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: dp_prealloc_get_context null!\0".as_ptr()) as *const u8), ((b"dp_context_alloc_mem\0".as_ptr()) as *const u8));
                break '__lbl_dynamic_alloc;
            }
            ctxt_mem = (((*(((*(soc)).cdp_soc).ol_ops)).dp_prealloc_get_context).unwrap_unchecked())(ctxt_type, ctxt_size);
            if !(ctxt_mem).is_null() {
                break '__lbl_end;
            }
        } // label: dynamic_alloc
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: switch to dynamic-alloc for type %d, size %zu\0".as_ptr()) as *const u8), ((b"dp_context_alloc_mem\0".as_ptr()) as *const u8), ctxt_type, ctxt_size);
        ctxt_mem = __qdf_mem_malloc(ctxt_size, ((b"dp_context_alloc_mem\0".as_ptr()) as *const u8), (((1272 as i32)) as u32));
    } // label: end
    return ctxt_mem;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_context_free_mem(mut soc: *mut dp_soc, mut ctxt_type: u32, mut vaddr: *mut core::ffi::c_void) {
    let mut status: u32 = 0 as u32;
    if ((*(((*(soc)).cdp_soc).ol_ops)).dp_prealloc_put_context).is_some() {
        status = (((*(((*(soc)).cdp_soc).ol_ops)).dp_prealloc_put_context).unwrap_unchecked())(ctxt_type, vaddr);
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: dp_prealloc_put_context null!\0".as_ptr()) as *const u8), ((b"dp_context_free_mem\0".as_ptr()) as *const u8));
        status = (((11 as i32)) as u32);
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Context type %d not pre-allocated\0".as_ptr()) as *const u8), ((b"dp_context_free_mem\0".as_ptr()) as *const u8), ctxt_type);
        __qdf_mem_free(vaddr);
    }
}

// source line 1298
#[inline(always)]
unsafe extern "C" fn dp_srng_aligned_mem_alloc_consistent(mut soc: *mut dp_soc, mut srng: *mut dp_srng, mut ring_type: u32) -> *mut core::ffi::c_void {
    let mut mem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_qdf: {
            if (!(((*(((*(soc)).cdp_soc).ol_ops)).dp_prealloc_get_consistent).is_some())) {
                qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: dp_prealloc_get_consistent is null!\0".as_ptr()) as *const u8), ((b"dp_srng_aligned_mem_alloc_consistent\0".as_ptr()) as *const u8));
                break '__lbl_qdf;
            }
            mem = (((*(((*(soc)).cdp_soc).ol_ops)).dp_prealloc_get_consistent).unwrap_unchecked())((((&raw mut (*(srng)).alloc_size)) as *mut u32), (((&raw mut (*(srng)).base_vaddr_unaligned)) as *mut *mut core::ffi::c_void), (((&raw mut (*(srng)).base_paddr_unaligned)) as *mut u64), (((&raw mut (*(srng)).base_paddr_aligned)) as *mut u64), (((32 as i32)) as u32), ring_type);
            if !(mem).is_null() {
                (*(srng)).is_mem_prealloc = (((1 as i32)) as u8);
                break '__lbl_end;
            }
        } // label: qdf
        mem = qdf_aligned_mem_alloc_consistent_fl((*(soc)).osdev, (((&raw mut (*(srng)).alloc_size)) as *mut u32), (((&raw mut (*(srng)).base_vaddr_unaligned)) as *mut *mut core::ffi::c_void), (((&raw mut (*(srng)).base_paddr_unaligned)) as *mut u64), (((&raw mut (*(srng)).base_paddr_aligned)) as *mut u64), (((32 as i32)) as u32), ((b"dp_srng_aligned_mem_alloc_consistent\0".as_ptr()) as *const u8), (((1328 as i32)) as u32));
    } // label: end
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %s memory %pK dp_srng %pK ring_type %d alloc_size %d num_entries %d\0".as_ptr()) as *const u8), ((b"dp_srng_aligned_mem_alloc_consistent\0".as_ptr()) as *const u8), (if ((((*(srng)).is_mem_prealloc) as i32)) != 0 { ((b"pre-alloc\0".as_ptr()) as *mut u8) } else { ((b"dynamic-alloc\0".as_ptr()) as *mut u8) }), mem, srng, ring_type, (*(srng)).alloc_size, (*(srng)).num_entries);
    return mem;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1336
#[inline(always)]
unsafe extern "C" fn dp_srng_mem_free_consistent(mut soc: *mut dp_soc, mut srng: *mut dp_srng) {
    if ((*(srng)).is_mem_prealloc) != 0 {
        if (!(((*(((*(soc)).cdp_soc).ol_ops)).dp_prealloc_put_consistent).is_some())) {
            qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: dp_prealloc_put_consistent is null!\0".as_ptr()) as *const u8), ((b"dp_srng_mem_free_consistent\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return;
        }
        (((*(((*(soc)).cdp_soc).ol_ops)).dp_prealloc_put_consistent).unwrap_unchecked())((((*(srng)).alloc_size) as u64), (*(srng)).base_vaddr_unaligned, (*(srng)).base_paddr_unaligned);
    } else {
        __qdf_mem_free_consistent((*(soc)).osdev, (((*((*(soc)).osdev)).dev) as *mut core::ffi::c_void), (((*(srng)).alloc_size) as u64), (*(srng)).base_vaddr_unaligned, (*(srng)).base_paddr_unaligned, (0 as u64));
    }
}

// source line 1358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_desc_multi_pages_mem_alloc(mut soc: *mut dp_soc, mut desc_type: u32, mut pages: *mut qdf_mem_multi_page_t, mut element_size: u64, mut element_num: u32, mut memctxt: u64, mut cacheable: bool) {
    '__lbl_end: {
        '__lbl_qdf: {
            if (!(((*(((*(soc)).cdp_soc).ol_ops)).dp_get_multi_pages).is_some())) {
                qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: dp_get_multi_pages is null!\0".as_ptr()) as *const u8), ((b"dp_desc_multi_pages_mem_alloc\0".as_ptr()) as *const u8));
                break '__lbl_qdf;
            }
            (*(pages)).num_pages = (0 as u16);
            (*(pages)).is_mem_prealloc = (0 as u8);
            (((*(((*(soc)).cdp_soc).ol_ops)).dp_get_multi_pages).unwrap_unchecked())(desc_type, element_size, ((element_num) as u16), pages, cacheable);
            if ((*(pages)).num_pages) != 0 {
                break '__lbl_end;
            }
        } // label: qdf
        qdf_mem_multi_pages_alloc((*(soc)).osdev, pages, element_size, element_num, memctxt, cacheable);
    } // label: end
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %s desc_type %d element_size %d element_num %d cacheable %d\0".as_ptr()) as *const u8), ((b"dp_desc_multi_pages_mem_alloc\0".as_ptr()) as *const u8), (if ((((*(pages)).is_mem_prealloc) as i32)) != 0 { ((b"pre-alloc\0".as_ptr()) as *mut u8) } else { ((b"dynamic-alloc\0".as_ptr()) as *mut u8) }), desc_type, ((element_size) as i32), element_num, ((cacheable) as i32));
}

// source line 1390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_desc_multi_pages_mem_free(mut soc: *mut dp_soc, mut desc_type: u32, mut pages: *mut qdf_mem_multi_page_t, mut memctxt: u64, mut cacheable: bool) {
    if ((*(pages)).is_mem_prealloc) != 0 {
        if (!(((*(((*(soc)).cdp_soc).ol_ops)).dp_put_multi_pages).is_some())) {
            qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: dp_put_multi_pages is null!\0".as_ptr()) as *const u8), ((b"dp_desc_multi_pages_mem_free\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return;
        }
        (((*(((*(soc)).cdp_soc).ol_ops)).dp_put_multi_pages).unwrap_unchecked())(desc_type, pages);
        qdf_mem_zero(((pages) as *mut core::ffi::c_void), (((40u64)) as u32));
    } else {
        qdf_mem_multi_pages_free((*(soc)).osdev, pages, memctxt, cacheable);
    }
}

// source line 1449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vdev_is_wds_ext_enabled(mut vdev: *mut dp_vdev) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_update_fast_rx_flag(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut rx_fast_flag: u8 = 0 as u8;
    '__lbl_update_flag: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        rx_fast_flag = (((1 as i32)) as u8);
        if (*(pdev)).is_rx_protocol_tagging_enabled {
            rx_fast_flag = (0 as u8);
            break '__lbl_update_flag;
        }
        qdf_spin_lock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_pdev_update_fast_rx_flag\0".as_ptr()) as *const u8));
        {
            vdev = (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_first;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_vdev = ((*(vdev)).vdev_list_elem).tqe_next; vdev = __v; __v }; }
                if !(!(vdev).is_null()) { break '__kf_loop_1; }
                if (*(vdev)).nawds_enabled {
                    rx_fast_flag = (0 as u8);
                    break '__kf_loop_1;
                }
                if (*(vdev)).multipass_en {
                    rx_fast_flag = (0 as u8);
                    break '__kf_loop_1;
                }
                if ((*(vdev)).mesh_vdev) != 0 {
                    rx_fast_flag = (0 as u8);
                    break '__kf_loop_1;
                }
            }
        }
        qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
    } // label: update_flag
    qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Updated Rx fast flag to %u\0".as_ptr()) as *const u8), ((b"dp_pdev_update_fast_rx_flag\0".as_ptr()) as *const u8), ((rx_fast_flag) as i32));
    (*(pdev)).rx_fast_flag = (rx_fast_flag) != 0;
}

// source line 1493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_set_interrupt_mode(mut soc: *mut dp_soc) {
    let mut msi_base_data: u32 = 0 as u32;
    let mut msi_vector_start: u32 = 0 as u32;
    let mut msi_vector_count: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    (*(soc)).intr_mode = (0 as u8);
    if (((!((*((*(soc)).wlan_cfg_ctx)).napi_enabled))) || ((((((((dp_is_monitor_mode_using_poll(soc)) as i32)) != 0) && (((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()))) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((((4 as i32)) as u32))))))) {
        (*(soc)).intr_mode = (((2 as i32)) as u8);
    } else {
        ret = pld_get_user_msi_assignment((*((*(soc)).osdev)).dev, ((b"DP\0".as_ptr()) as *mut u8), (((&raw mut (msi_vector_count))) as *mut i32), (((&raw mut (msi_base_data))) as *mut u32), (((&raw mut (msi_vector_start))) as *mut u32));
        if (ret) != 0 {
            return;
        }
        (*(soc)).intr_mode = (((1 as i32)) as u8);
    }
}

// source line 1517
unsafe extern "C" fn dp_srng_calculate_msi_group(mut soc: *mut dp_soc, mut ring_type: u32, mut ring_num: i32, mut reg_msi_grp_num: *mut i32, mut nf_irq_support: bool, mut nf_msi_grp_num: *mut i32) -> i32 {
    let mut cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (*(soc)).wlan_cfg_ctx;
    let mut grp_mask: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nf_irq_mask: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nf_irq_enabled: bool = ((0 as i32)) != 0;
    let mut wbm2_sw_rx_rel_ring_id: u8 = 0 as u8;
    match ((ring_type) as i128) {
        13 => '__kf_sw_1: {
            wbm2_sw_rx_rel_ring_id = wlan_cfg_get_rx_rel_ring_id(cfg_ctx);
            if ((ring_num) == (((wbm2_sw_rx_rel_ring_id) as i32))) {
                grp_mask = (((((((&raw mut (*(cfg_ctx)).int_rx_wbm_rel_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                ring_num = (0 as i32);
            } else {
                if ((ring_num) == ((6 as i32))) {
                    grp_mask = (((((((&raw mut (*(cfg_ctx)).int_ppeds_wbm_release_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                    ring_num = (0 as i32);
                } else {
                    grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_tx_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                    nf_irq_mask = dp_srng_get_near_full_irq_mask(soc, ring_type, ring_num);
                    if !(nf_irq_mask).is_null() {
                        nf_irq_enabled = ((1 as i32)) != 0;
                    }
                    if ((ring_num) == ((4 as i32))) {
                        ring_num = (4 as i32);
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rx_err_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rx_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            nf_irq_mask = dp_srng_get_near_full_irq_mask(soc, ring_type, ring_num);
            if !(nf_irq_mask).is_null() {
                nf_irq_enabled = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_reo_status_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        17 | 18 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rx_mon_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_tx_mon_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_host2rxdma_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_host2rxdma_mon_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_host2txmon_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_reo2ppe_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            grp_mask = (((((((&raw mut (*((*(soc)).wlan_cfg_ctx)).int_ppe2tcl_ring_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            break '__kf_sw_1;
        },
        5 | 6 | 3 | 12 | 11 => '__kf_sw_1: {
            return ((17 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        7 | 2 => '__kf_sw_1: {
            return ((17 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((17 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    (*(reg_msi_grp_num)) = dp_srng_find_ring_in_mask(ring_num, grp_mask);
    if (((((nf_irq_support) as i32)) != 0) && ((((nf_irq_enabled) as i32)) != 0)) {
        (*(nf_msi_grp_num)) = dp_srng_find_ring_in_mask(ring_num, nf_irq_mask);
    }
    return (0 as i32);
}

// source line 1647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_srng_msi_setup(mut soc: *mut dp_soc, mut srng: *mut dp_srng, mut ring_params: *mut hal_srng_params, mut ring_type: i32, mut ring_num: i32) {
    let mut reg_msi_grp_num: i32 = 0 as i32;
    let mut nf_msi_grp_num: i32 = 0 as i32;
    let mut msi_data_count: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut msi_data_start: u32 = 0 as u32;
    let mut msi_irq_start: u32 = 0 as u32;
    let mut addr_low: u32 = 0 as u32;
    let mut addr_high: u32 = 0 as u32;
    let mut nf_irq_support: bool = false;
    let mut vector: i32 = 0 as i32;
    '__lbl_configure_msi2: {
        nf_msi_grp_num = ((1 as i32)).wrapping_neg();
        ret = pld_get_user_msi_assignment((*((*(soc)).osdev)).dev, ((b"DP\0".as_ptr()) as *mut u8), (((&raw mut (msi_data_count))) as *mut i32), (((&raw mut (msi_data_start))) as *mut u32), (((&raw mut (msi_irq_start))) as *mut u32));
        if (ret) != 0 {
            return;
        }
        nf_irq_support = hal_srng_is_near_full_irq_supported((*(soc)).hal_soc, ring_type, ring_num);
        ret = dp_srng_calculate_msi_group(soc, ((ring_type) as u32), ring_num, (((&raw mut (reg_msi_grp_num))) as *mut i32), nf_irq_support, (((&raw mut (nf_msi_grp_num))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: ring not part of an ext_group; ring_type: %d,ring_num %d\0".as_ptr()) as *const u8), ((b"dp_srng_msi_setup\0".as_ptr()) as *const u8), soc, ring_type, ring_num);
            (*(ring_params)).msi_addr = (0 as u64);
            (*(ring_params)).msi_data = (0 as u32);
            dp_srng_set_msi2_ring_params(soc, ring_params, (0 as u64), (0 as u32));
            return;
        }
        if ((reg_msi_grp_num) < ((0 as i32))) {
            qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: ring not part of an ext_group; ring_type: %d,ring_num %d\0".as_ptr()) as *const u8), ((b"dp_srng_msi_setup\0".as_ptr()) as *const u8), soc, ring_type, ring_num);
            (*(ring_params)).msi_addr = (0 as u64);
            (*(ring_params)).msi_data = (0 as u32);
            break '__lbl_configure_msi2;
        }
        if dp_is_msi_group_number_invalid(soc, reg_msi_grp_num, msi_data_count) {
            qdf_trace_msg((((124 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: %pK: 2 msi_groups will share an msi; msi_group_num %d\0".as_ptr()) as *const u8), ((b"dp_srng_msi_setup\0".as_ptr()) as *const u8), soc, reg_msi_grp_num);
            {
                {
                }
            }
        }
        pld_get_msi_address((*((*(soc)).osdev)).dev, (((&raw mut (addr_low))) as *mut u32), (((&raw mut (addr_high))) as *mut u32));
        (*(ring_params)).msi_addr = ((addr_low) as u64);
        { let __lp = ((&raw mut (*(ring_params)).msi_addr)) as *mut u64; let __old = *__lp; let __nv = (__old | (((((addr_high) as u64)) << (((32 as i32)) as u32)))); *__lp = __nv; __nv };
        (*(ring_params)).msi_data = (((({ let __a: i32 = reg_msi_grp_num; let __b: i32 = msi_data_count; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32)).wrapping_add(msi_data_start));
        { let __lp = ((&raw mut (*(ring_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
        __qdf_trace_noop((((69 as i32)) as u32), ((b"ring type %u ring_num %u msi->data %u msi_addr %llx\0".as_ptr()) as *const u8), ring_type, ring_num, (*(ring_params)).msi_data, (*(ring_params)).msi_addr);
        vector = ((((msi_irq_start).wrapping_add((({ let __a: i32 = reg_msi_grp_num; let __b: i32 = msi_data_count; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32)))) as i32);
        if dp_check_umac_reset_in_progress(soc) {
            break '__lbl_configure_msi2;
        }
        if (((*(soc)).arch_ops).dp_register_ppeds_interrupts).is_some() {
            if (((((*(soc)).arch_ops).dp_register_ppeds_interrupts).unwrap_unchecked())(soc, srng, vector, ring_type, ring_num)) != 0 {
                return;
            }
        }
    } // label: configure_msi2
    if (!(nf_irq_support)) {
        dp_srng_set_msi2_ring_params(soc, ring_params, (0 as u64), (0 as u32));
        return;
    }
    dp_srng_msi2_setup(soc, ring_params, ring_type, ring_num, nf_msi_grp_num);
}

// source line 1743
unsafe extern "C" fn dp_srng_reo_intr_timer_thres_set(mut soc: *mut dp_soc, mut ring_params: *mut hal_srng_params, mut ring_num: i32) {
    if ((ring_num) == ((7 as i32))) {
        (*(ring_params)).intr_timer_thres_us = (0 as u32);
        (*(ring_params)).intr_batch_cntr_thres_entries = (((1 as i32)) as u32);
    } else {
        (*(ring_params)).intr_timer_thres_us = ((wlan_cfg_get_int_timer_threshold_rx((*(soc)).wlan_cfg_ctx)) as u32);
        (*(ring_params)).intr_batch_cntr_thres_entries = ((wlan_cfg_get_int_batch_threshold_rx((*(soc)).wlan_cfg_ctx)) as u32);
    }
}

// source line 1787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_srng_configure_interrupt_thresholds(mut soc: *mut dp_soc, mut ring_params: *mut hal_srng_params, mut ring_type: i32, mut ring_num: i32, mut num_entries: i32) {
    let mut wbm2_sw_rx_rel_ring_id: u8 = wlan_cfg_get_rx_rel_ring_id((*(soc)).wlan_cfg_ctx);
    if ((ring_type) == ((0 as i32))) {
        dp_srng_reo_intr_timer_thres_set(soc, ring_params, ring_num);
    } else {
        if ((((ring_type) == ((13 as i32)))) && (((ring_num) == (((wbm2_sw_rx_rel_ring_id) as i32))))) {
            (*(ring_params)).intr_timer_thres_us = ((wlan_cfg_get_int_timer_threshold_other((*(soc)).wlan_cfg_ctx)) as u32);
            (*(ring_params)).intr_batch_cntr_thres_entries = ((wlan_cfg_get_int_batch_threshold_other((*(soc)).wlan_cfg_ctx)) as u32);
        } else {
            (*(ring_params)).intr_timer_thres_us = ((*((*(soc)).wlan_srng_cfg).wrapping_offset((ring_type) as isize))).timer_threshold;
            (*(ring_params)).intr_batch_cntr_thres_entries = ((*((*(soc)).wlan_srng_cfg).wrapping_offset((ring_type) as isize))).batch_count_threshold;
        }
    }
    (*(ring_params)).low_threshold = ((*((*(soc)).wlan_srng_cfg).wrapping_offset((ring_type) as isize))).low_threshold;
    if ((*(ring_params)).low_threshold) != 0 {
        { let __lp = ((&raw mut (*(ring_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
    }
    dp_srng_configure_nf_interrupt_thresholds(soc, ring_params, ring_type);
}

// source line 1930
unsafe extern "C" fn dp_process_rxdma_dst_ring(mut soc: *mut dp_soc, mut int_ctx: *mut dp_intr, mut mac_for_pdev: i32, mut total_budget: i32) -> i32 {
    let mut target_type: u32 = hal_get_target_type((*(soc)).hal_soc);
    if ((target_type) == ((((36 as i32)) as u32))) {
        return ((dp_monitor_process(soc, int_ctx, ((mac_for_pdev) as u32), ((total_budget) as u32))) as i32);
    } else {
        return ((dp_rxdma_err_process(int_ctx, soc, ((mac_for_pdev) as u32), ((total_budget) as u32))) as i32);
    }
    0 as i32
}

// source line 1953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_process_lmac_rings(mut int_ctx: *mut dp_intr, mut total_budget: i32) -> i32 {
    let mut intr_stats: *mut dp_intr_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_intr_stats);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut remaining_quota: u32 = 0 as u32;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut work_done: u32 = 0 as u32;
    let mut budget: i32 = 0 as i32;
    let mut ring: i32 = 0 as i32;
    let mut rx_refill_lt_disable: bool = false;
    let mut scan_radio_rx_refill_lt_disable: bool = false;
    let mut mac_for_pdev: i32 = 0 as i32;
    let mut rx_refill_buf_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    '__lbl_budget_done: {
        intr_stats = (((&raw mut (*(int_ctx)).intr_stats)) as *mut dp_intr_stats);
        soc = (*(int_ctx)).soc;
        remaining_quota = ((total_budget) as u32);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
        work_done = (0 as u32);
        budget = total_budget;
        ring = (0 as i32);
        rx_refill_lt_disable = wlan_cfg_get_dp_soc_rxdma_refill_lt_disable((*(soc)).wlan_cfg_ctx);
        scan_radio_rx_refill_lt_disable = wlan_cfg_get_dp_soc_rxdma_scan_radio_refill_lt_disable((*(soc)).wlan_cfg_ctx);
        {
            ring = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ring; let __nv = (__old).wrapping_add(1); ring = __nv; __old }; }
                if !(((ring) < ((2 as i32)))) { break '__kf_loop_1; }
                mac_for_pdev = ring;
                pdev = dp_get_pdev_for_lmac_id(soc, ((mac_for_pdev) as u32));
                if (!(!(pdev).is_null())) {
                    continue '__kf_loop_1;
                }
                if ((((((*(int_ctx)).rx_mon_ring_mask) as i32)) & ((((1 as i32)) << ((mac_for_pdev) as u32))))) != 0 {
                    work_done = dp_monitor_process(soc, int_ctx, ((mac_for_pdev) as u32), remaining_quota);
                    if (work_done) != 0 {
                        { let __lp = ((&raw mut (*(intr_stats)).num_rx_mon_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                    if ((budget) <= ((0 as i32))) {
                        break '__lbl_budget_done;
                    }
                    remaining_quota = ((budget) as u32);
                }
                if ((((((*(int_ctx)).tx_mon_ring_mask) as i32)) & ((((1 as i32)) << ((mac_for_pdev) as u32))))) != 0 {
                    work_done = dp_tx_mon_process(soc, int_ctx, ((mac_for_pdev) as u32), remaining_quota);
                    if (work_done) != 0 {
                        { let __lp = ((&raw mut (*(intr_stats)).num_tx_mon_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                    if ((budget) <= ((0 as i32))) {
                        break '__lbl_budget_done;
                    }
                    remaining_quota = ((budget) as u32);
                }
                if ((((((*(int_ctx)).rxdma2host_ring_mask) as i32)) & ((((1 as i32)) << ((mac_for_pdev) as u32))))) != 0 {
                    work_done = ((dp_process_rxdma_dst_ring(soc, int_ctx, mac_for_pdev, ((remaining_quota) as i32))) as u32);
                    if (work_done) != 0 {
                        { let __lp = ((&raw mut (*(intr_stats)).num_rxdma2host_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                    if ((budget) <= ((0 as i32))) {
                        break '__lbl_budget_done;
                    }
                    remaining_quota = ((budget) as u32);
                }
                if ((((((*(int_ctx)).host2rxdma_ring_mask) as i32)) & ((((1 as i32)) << ((mac_for_pdev) as u32))))) != 0 {
                    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_buf)) as *mut rx_desc_pool)).wrapping_offset((mac_for_pdev) as isize))) as *mut rx_desc_pool);
                    if (wlan_cfg_per_pdev_lmac_ring((*(soc)).wlan_cfg_ctx)) != 0 {
                        rx_refill_buf_ring = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_for_pdev) as isize))) as *mut dp_srng);
                    } else {
                        rx_refill_buf_ring = (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset(((*(pdev)).lmac_id) as isize))) as *mut dp_srng);
                    }
                    { let __lp = ((&raw mut (*(intr_stats)).num_host2rxdma_ring_masks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    if ((((((((*(soc)).scan_radio_support) as i32)) != 0) && ((!(scan_radio_rx_refill_lt_disable))))) || ((((!((*(soc)).scan_radio_support))) && ((!(rx_refill_lt_disable)))))) {
                        dp_rx_buffers_lt_replenish_simple(soc, ((mac_for_pdev) as u32), rx_refill_buf_ring, rx_desc_pool, ((0 as i32)) != 0);
                    }
                }
            }
        }
        if ((*(int_ctx)).host2rxdma_mon_ring_mask) != 0 {
            dp_rx_mon_buf_refill(int_ctx);
        }
        if ((*(int_ctx)).host2txmon_ring_mask) != 0 {
            dp_tx_mon_buf_refill(int_ctx);
        }
    } // label: budget_done
    return ((total_budget).wrapping_sub(budget));
    0 as i32
}

// source line 2050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_service_srngs_wrapper(mut dp_ctx: *mut core::ffi::c_void, mut dp_budget: u32, mut cpu: i32) -> u32 {
    let mut int_ctx: *mut dp_intr = ((dp_ctx) as *mut dp_intr);
    let mut soc: *mut dp_soc = (*(int_ctx)).soc;
    return ((((*(soc)).arch_ops).dp_service_srngs).unwrap_unchecked())(dp_ctx, dp_budget, cpu);
}

// source line 2126
unsafe extern "C" fn dp_soc_interrupt_map_calculate_wifi3_pci_legacy(mut soc: *mut dp_soc, mut intr_ctx_num: i32, mut irq_id_map: *mut i32, mut num_irq_r: *mut i32) {
}

// source line 2135
unsafe extern "C" fn dp_soc_interrupt_map_calculate_integrated(mut soc: *mut dp_soc, mut intr_ctx_num: i32, mut irq_id_map: *mut i32, mut num_irq_r: *mut i32) {
    let mut j: i32 = 0 as i32;
    let mut num_irq: i32 = (0 as i32);
    let mut tx_mask: i32 = wlan_cfg_get_tx_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_mask: i32 = wlan_cfg_get_rx_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_mon_mask: i32 = wlan_cfg_get_rx_mon_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_err_ring_mask: i32 = wlan_cfg_get_rx_err_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_wbm_rel_ring_mask: i32 = wlan_cfg_get_rx_wbm_rel_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut reo_status_ring_mask: i32 = wlan_cfg_get_reo_status_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rxdma2host_ring_mask: i32 = wlan_cfg_get_rxdma2host_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut host2rxdma_ring_mask: i32 = wlan_cfg_get_host2rxdma_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut host2rxdma_mon_ring_mask: i32 = wlan_cfg_get_host2rxdma_mon_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut host2txmon_ring_mask: i32 = wlan_cfg_get_host2txmon_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut txmon2host_mon_ring_mask: i32 = wlan_cfg_get_tx_mon_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    (*(soc)).intr_mode = (0 as u8);
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((25 as i32)))) { break '__kf_loop_1; }
            if (((tx_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (((51 as i32)).wrapping_sub(j));
            }
            if (((rx_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (((28 as i32)).wrapping_sub(j));
            }
            if (((rxdma2host_ring_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (((43 as i32)).wrapping_sub(j));
            }
            if (((host2rxdma_ring_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (((40 as i32)).wrapping_sub(j));
            }
            if (((host2rxdma_mon_ring_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (((21 as i32)).wrapping_sub(j));
            }
            if (((rx_mon_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (((34 as i32)).wrapping_sub(j));
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (((37 as i32)).wrapping_sub(j));
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (((31 as i32)).wrapping_sub(j));
            }
            if (((rx_wbm_rel_ring_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (23 as i32);
            }
            if (((rx_err_ring_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (22 as i32);
            }
            if (((reo_status_ring_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (24 as i32);
            }
            if (((host2txmon_ring_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (56 as i32);
            }
            if (((txmon2host_mon_ring_mask) & ((((1 as i32)) << ((j) as u32))))) != 0 {
                (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = (((55 as i32)).wrapping_sub(j));
            }
        }
    }
    (*(num_irq_r)) = num_irq;
}

// source line 2222
unsafe extern "C" fn dp_soc_interrupt_map_calculate_msi(mut soc: *mut dp_soc, mut intr_ctx_num: i32, mut irq_id_map: *mut i32, mut num_irq_r: *mut i32, mut msi_vector_count: i32, mut msi_vector_start: i32) {
    let mut tx_mask: i32 = wlan_cfg_get_tx_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_mask: i32 = wlan_cfg_get_rx_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_mon_mask: i32 = wlan_cfg_get_rx_mon_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut tx_mon_mask: i32 = wlan_cfg_get_tx_mon_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_err_ring_mask: i32 = wlan_cfg_get_rx_err_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_wbm_rel_ring_mask: i32 = wlan_cfg_get_rx_wbm_rel_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut reo_status_ring_mask: i32 = wlan_cfg_get_reo_status_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rxdma2host_ring_mask: i32 = wlan_cfg_get_rxdma2host_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut host2rxdma_ring_mask: i32 = wlan_cfg_get_host2rxdma_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut host2rxdma_mon_ring_mask: i32 = wlan_cfg_get_host2rxdma_mon_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_near_full_grp_1_mask: i32 = wlan_cfg_get_rx_near_full_grp_1_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut rx_near_full_grp_2_mask: i32 = wlan_cfg_get_rx_near_full_grp_2_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut tx_ring_near_full_mask: i32 = wlan_cfg_get_tx_ring_near_full_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut host2txmon_ring_mask: i32 = wlan_cfg_get_host2txmon_ring_mask((*(soc)).wlan_cfg_ctx, intr_ctx_num);
    let mut vector: u32 = (((({ let __a: i32 = intr_ctx_num; let __b: i32 = msi_vector_count; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add(msi_vector_start))) as u32);
    let mut num_irq: i32 = (0 as i32);
    (*(soc)).intr_mode = (((1 as i32)) as u8);
    if (((((((((((((((((((((((((((tx_mask) | (rx_mask))) | (rx_mon_mask))) | (tx_mon_mask))) | (rx_err_ring_mask))) | (rx_wbm_rel_ring_mask))) | (reo_status_ring_mask))) | (rxdma2host_ring_mask))) | (host2rxdma_ring_mask))) | (host2rxdma_mon_ring_mask))) | (rx_near_full_grp_1_mask))) | (rx_near_full_grp_2_mask))) | (tx_ring_near_full_mask))) | (host2txmon_ring_mask))) != 0 {
        (*(irq_id_map).wrapping_offset(({ let __old = num_irq; let __nv = (__old).wrapping_add(1); num_irq = __nv; __old }) as isize)) = pld_get_msi_irq((*((*(soc)).osdev)).dev, vector);
    }
    (*(num_irq_r)) = num_irq;
}

// source line 2276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_interrupt_map_calculate(mut soc: *mut dp_soc, mut intr_ctx_num: i32, mut irq_id_map: *mut i32, mut num_irq: *mut i32) {
    let mut msi_vector_count: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut msi_base_data: u32 = 0 as u32;
    let mut msi_vector_start: u32 = 0 as u32;
    if pld_get_enable_intx((*((*(soc)).osdev)).dev) {
        dp_soc_interrupt_map_calculate_wifi3_pci_legacy(soc, intr_ctx_num, irq_id_map, num_irq);
        return;
    }
    ret = pld_get_user_msi_assignment((*((*(soc)).osdev)).dev, ((b"DP\0".as_ptr()) as *mut u8), (((&raw mut (msi_vector_count))) as *mut i32), (((&raw mut (msi_base_data))) as *mut u32), (((&raw mut (msi_vector_start))) as *mut u32));
    if (ret) != 0 {
        dp_soc_interrupt_map_calculate_integrated(soc, intr_ctx_num, irq_id_map, num_irq);
        return;
    } else {
        dp_soc_interrupt_map_calculate_msi(soc, intr_ctx_num, irq_id_map, num_irq, msi_vector_count, ((msi_vector_start) as i32));
    }
}

// source line 2301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_srng_free(mut soc: *mut dp_soc, mut srng: *mut dp_srng) {
    if ((((*(srng)).alloc_size) != 0) && (!((*(srng)).base_vaddr_unaligned).is_null())) {
        if (!(((*(srng)).cached) != 0)) {
            dp_srng_mem_free_consistent(soc, srng);
        } else {
            __qdf_mem_free((*(srng)).base_vaddr_unaligned);
        }
        (*(srng)).alloc_size = (0 as u32);
        (*(srng)).base_vaddr_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(srng)).hal_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
}

// source line 2317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_srng_init(mut soc: *mut dp_soc, mut srng: *mut dp_srng, mut ring_type: i32, mut ring_num: i32, mut mac_id: i32) -> u32 {
    return ((((*(soc)).arch_ops).txrx_srng_init).unwrap_unchecked())(soc, srng, ring_type, ring_num, mac_id);
}

// source line 2326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_srng_alloc(mut soc: *mut dp_soc, mut srng: *mut dp_srng, mut ring_type: i32, mut num_entries: u32, mut cached: bool) -> u32 {
    let mut hal_soc: *mut hal_soc_handle = (*(soc)).hal_soc;
    let mut entry_size: u32 = hal_srng_get_entrysize(((hal_soc) as *mut core::ffi::c_void), ring_type);
    let mut max_entries: u32 = hal_srng_max_entries(((hal_soc) as *mut core::ffi::c_void), ring_type);
    if !((*(srng)).base_vaddr_unaligned).is_null() {
        qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Ring type: %d, is already allocated\0".as_ptr()) as *const u8), ((b"dp_srng_alloc\0".as_ptr()) as *const u8), soc, ring_type);
        return (0 as u32);
    }
    num_entries = (if ((num_entries) > (max_entries)) { max_entries } else { num_entries });
    (*(srng)).hal_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    (*(srng)).alloc_size = ((num_entries).wrapping_mul(entry_size));
    (*(srng)).num_entries = num_entries;
    (*(srng)).cached = ((cached) as u8);
    if (!(cached)) {
        (*(srng)).base_vaddr_aligned = dp_srng_aligned_mem_alloc_consistent(soc, srng, ((ring_type) as u32));
    } else {
        (*(srng)).base_vaddr_aligned = qdf_aligned_malloc_fl((((&raw mut (*(srng)).alloc_size)) as *mut u32), (((&raw mut (*(srng)).base_vaddr_unaligned)) as *mut *mut core::ffi::c_void), (((&raw mut (*(srng)).base_paddr_unaligned)) as *mut u64), (((&raw mut (*(srng)).base_paddr_aligned)) as *mut u64), (((32 as i32)) as u32), ((b"dp_srng_alloc\0".as_ptr()) as *const u8), (((2357 as i32)) as u32));
    }
    if (!(!((*(srng)).base_vaddr_aligned).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero((*(srng)).base_vaddr_unaligned, (*(srng)).alloc_size);
    return (0 as u32);
}

// source line 2371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_srng_deinit(mut soc: *mut dp_soc, mut srng: *mut dp_srng, mut ring_type: i32, mut ring_num: i32) {
    '__lbl_srng_cleanup: {
        if (!(!((*(srng)).hal_srng).is_null())) {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Ring type: %d, num:%d not setup\0".as_ptr()) as *const u8), ((b"dp_srng_deinit\0".as_ptr()) as *const u8), soc, ring_type, ring_num);
            return;
        }
        if dp_check_umac_reset_in_progress(soc) {
            break '__lbl_srng_cleanup;
        }
        if (((*(soc)).arch_ops).dp_free_ppeds_interrupts).is_some() {
            ((((*(soc)).arch_ops).dp_free_ppeds_interrupts).unwrap_unchecked())(soc, srng, ring_type, ring_num);
        }
    } // label: srng_cleanup
    hal_srng_cleanup((((*(soc)).hal_soc) as *mut core::ffi::c_void), (*(srng)).hal_srng, dp_check_umac_reset_in_progress(soc));
    (*(srng)).hal_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
}

// source line 2452
#[inline(always)]
unsafe extern "C" fn dp_srng_record_timer_entry(mut dp_soc: *mut dp_soc, mut hist_group_id: u8) {
}

// source line 2457
#[inline(always)]
unsafe extern "C" fn dp_srng_record_timer_exit(mut dp_soc: *mut dp_soc, mut hist_group_id: u8) {
}

// source line 2465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_should_timer_irq_yield(mut soc: *mut dp_soc, mut work_done: u32, mut start_time: u64) -> u32 {
    let mut cur_time: u64 = qdf_get_log_timestamp();
    if (!((work_done) != 0)) {
        return (((1 as i32)) as u32);
    }
    if ((((cur_time).wrapping_sub(start_time))) > ((((384000 as i32)) as u64))) {
        return (((3 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_interrupt_timer(mut arg: *mut core::ffi::c_void) {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut r#yield: u32 = 0 as u32;
    let mut work_done: u32 = 0 as u32;
    let mut total_work_done: u32 = 0 as u32;
    let mut budget: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut remaining_quota: u32 = 0 as u32;
    let mut start_time: u64 = 0 as u64;
    let mut lmac_id: u32 = 0 as u32;
    let mut dp_intr_id: u8 = 0 as u8;
    let mut lmac_iter: u32 = 0 as u32;
    let mut max_mac_rings: i32 = 0 as i32;
    let mut mon_band: u32 = 0 as u32;
    let mut cpu: i32 = 0 as i32;
    let mut mac_id: u8 = 0 as u8;
    '__lbl_budget_done: {
        soc = ((arg) as *mut dp_soc);
        pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset(((0 as i32)) as isize));
        r#yield = (0 as u32);
        work_done = (0 as u32);
        total_work_done = (0 as u32);
        budget = (65535 as i32);
        remaining_quota = ((budget) as u32);
        lmac_id = ((((1 as i32)).wrapping_neg()) as u32);
        dp_intr_id = ((wlan_cfg_get_num_contexts((*(soc)).wlan_cfg_ctx)) as u8);
        max_mac_rings = wlan_cfg_get_num_mac_rings((*(pdev)).wlan_cfg_ctx);
        cpu = dp_srng_get_cpu();
        mac_id = (0 as u8);
        if (((((wlan_cfg_is_poll_mode_enabled((*(soc)).wlan_cfg_ctx)) as i32)) != 0) && ((!((wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0)))) {
            if (qdf_atomic_read((((&raw mut (*(soc)).cmn_init_done)) as *mut atomic_t))) != 0 {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (wlan_cfg_get_num_contexts((*(soc)).wlan_cfg_ctx)))) { break '__kf_loop_1; }
                        ((((*(soc)).arch_ops).dp_service_srngs).unwrap_unchecked())((((((((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((i) as isize))) as *mut dp_intr)) as *mut core::ffi::c_void), (((65535 as i32)) as u32), cpu);
                    }
                }
                qdf_timer_mod((((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t), (5 as i32));
            }
            return;
        }
        if (!((qdf_atomic_read((((&raw mut (*(soc)).cmn_init_done)) as *mut atomic_t))) != 0)) {
            return;
        }
        if dp_monitor_is_chan_band_known(pdev, mac_id) {
            mon_band = dp_monitor_get_chan_band(pdev, mac_id);
            lmac_id = (((*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset((mon_band) as isize))) as u32);
            if core::hint::likely(((lmac_id) != (((((1 as i32)).wrapping_neg()) as u32)))) {
                dp_intr_id = (((*((((&raw mut (*(soc)).mon_intr_id_lmac_map)) as *mut i32)).wrapping_offset((lmac_id) as isize))) as u8);
                dp_srng_record_timer_entry(soc, dp_intr_id);
            }
        }
        start_time = qdf_get_log_timestamp();
        dp_update_num_mac_rings_for_dbs(soc, (((&raw mut (max_mac_rings))) as *mut i32));
        '__kf_loop_2: while ((r#yield) == ((0 as u32))) {
            {
                lmac_iter = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = lmac_iter; let __nv = (__old).wrapping_add(1); lmac_iter = __nv; __old }; }
                    if !(((lmac_iter) < (((max_mac_rings) as u32)))) { break '__kf_loop_3; }
                    if ((lmac_iter) == (lmac_id)) {
                        work_done = dp_monitor_process(soc, (((((((&raw mut (*(soc)).intr_ctx)) as *mut dp_intr)).wrapping_offset((dp_intr_id) as isize))) as *mut dp_intr), lmac_iter, remaining_quota);
                    } else {
                        work_done = dp_monitor_drop_packets_for_mac(pdev, lmac_iter, remaining_quota);
                    }
                    if (work_done) != 0 {
                        { let __old = budget; let __nv = __old.wrapping_sub(((work_done) as i32)); budget = __nv; __nv };
                        if ((budget) <= ((0 as i32))) {
                            r#yield = (((2 as i32)) as u32);
                            break '__lbl_budget_done;
                        }
                        remaining_quota = ((budget) as u32);
                        { let __old = total_work_done; let __nv = __old.wrapping_add(work_done); total_work_done = __nv; __nv };
                    }
                }
            }
            r#yield = dp_should_timer_irq_yield(soc, total_work_done, start_time);
            total_work_done = (0 as u32);
        }
    } // label: budget_done
    if ((((r#yield) == ((((2 as i32)) as u32)))) || (((r#yield) == ((((3 as i32)) as u32))))) {
        qdf_timer_mod((((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t), (1 as i32));
    } else {
        qdf_timer_mod((((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t), (5 as i32));
    }
    if ((lmac_id) != (((((1 as i32)).wrapping_neg()) as u32))) {
        dp_srng_record_timer_exit(soc, dp_intr_id);
    }
}

// source line 2574
unsafe extern "C" fn dp_soc_interrupt_detach_wrapper(mut txrx_soc: *mut cdp_soc_t) {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    ((((*(soc)).arch_ops).dp_soc_interrupt_detach).unwrap_unchecked())(txrx_soc);
    return;
}

// source line 2591
unsafe extern "C" fn dp_soc_interrupt_attach_wrapper(mut txrx_soc: *mut cdp_soc_t) -> u32 {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    if (((!((*((*(soc)).wlan_cfg_ctx)).napi_enabled))) || ((((((((dp_is_monitor_mode_using_poll(soc)) as i32)) != 0) && (((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()))) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((((4 as i32)) as u32))))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Poll mode\0".as_ptr()) as *const u8), ((b"dp_soc_interrupt_attach_wrapper\0".as_ptr()) as *const u8));
        return ((((*(soc)).arch_ops).dp_soc_attach_poll).unwrap_unchecked())(txrx_soc);
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Interrupt  mode\0".as_ptr()) as *const u8), ((b"dp_soc_interrupt_attach_wrapper\0".as_ptr()) as *const u8));
        return ((((*(soc)).arch_ops).dp_soc_interrupt_attach).unwrap_unchecked())(txrx_soc);
    }
    0 as u32
}

// source line 2628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_link_desc_ring_replenish(mut soc: *mut dp_soc, mut mac_id: u32, mut pool_clean: bool) {
    let mut cookie: u32 = (0 as u32);
    let mut page_idx: u32 = (0 as u32);
    let mut pages: *mut qdf_mem_multi_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_multi_page_t);
    let mut dma_pages: *mut qdf_mem_dma_page_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mem_dma_page_t);
    let mut offset: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut desc_id: u32 = (0 as u32);
    let mut desc_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut link_desc_size: i32 = ((hal_get_link_desc_size((*(soc)).hal_soc)) as i32);
    let mut total_link_descs_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut total_link_descs: u32 = 0 as u32;
    let mut scatter_buf_num: u32 = 0 as u32;
    let mut num_entries_per_buf: u32 = (0 as u32);
    let mut rem_entries: u32 = 0 as u32;
    let mut num_descs_per_page: u32 = 0 as u32;
    let mut num_scatter_bufs: u32 = (0 as u32);
    let mut scatter_buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut link_desc_paddr: u64 = 0 as u64;
    let mut link_desc_align_mask: u32 = 0 as u32;
    if dp_skip_ftm_mode_wbm_ring_init(soc) {
        return;
    }
    link_desc_align_mask = ((hal_get_link_desc_align((*(soc)).hal_soc)).wrapping_sub((((1 as i32)) as u32)));
    num_scatter_bufs = (*(soc)).num_scatter_bufs;
    if ((mac_id) == ((4294967295 as u32))) {
        pages = (((&raw mut (*(soc)).link_desc_pages)) as *mut qdf_mem_multi_page_t);
        total_link_descs = (*(soc)).total_link_descs;
        desc_srng = ((((*(soc)).wbm_idle_link_ring).hal_srng) as *mut core::ffi::c_void);
    } else {
        pages = dp_monitor_get_link_desc_pages(soc, mac_id);
        if (!(!(pages).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can not get link desc pages\0".as_ptr()) as *const u8), ((b"dp_link_desc_ring_replenish\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return;
        }
        total_link_descs_addr = dp_monitor_get_total_link_descs(soc, mac_id);
        total_link_descs = (*(total_link_descs_addr));
        desc_srng = ((dp_monitor_get_link_desc_ring(soc, mac_id)) as *mut core::ffi::c_void);
    }
    dma_pages = (*(pages)).dma_pages;
    if pool_clean {
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                qdf_mem_zero(((((*(dma_pages).wrapping_offset((page_idx) as isize))).page_v_addr_start) as *mut core::ffi::c_void), (((*(pages)).page_size) as u32));
                { let __old = page_idx; let __nv = (__old).wrapping_add(1); page_idx = __nv; __old };
            }
            if !(((page_idx) < ((((*(pages)).num_pages) as u32)))) { break '__kf_loop_1; }
        }
    }
    if !(desc_srng).is_null() {
        hal_srng_access_start_unlocked((*(soc)).hal_soc, ((desc_srng) as *mut hal_ring_handle));
        page_idx = (0 as u32);
        count = (0 as u32);
        offset = (0 as u32);
        '__kf_loop_2: while ((!({ let __v: *mut core::ffi::c_void = hal_srng_src_get_next((((*(soc)).hal_soc) as *mut core::ffi::c_void), ((desc_srng) as *mut hal_ring_handle)); desc = __v; __v }).is_null()) && (((count) < (total_link_descs)))) {
            page_idx = { let __a: u32 = count; let __b: u32 = (((*(pages)).num_element_per_page) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if ((desc_id) == ((((*(pages)).num_element_per_page) as u32))) {
                desc_id = (0 as u32);
            }
            offset = { let __a: u32 = count; let __b: u32 = (((*(pages)).num_element_per_page) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            cookie = ((((((page_idx).wrapping_add((*(soc)).link_desc_id_start))) << (((5 as i32)) as u32))) | (desc_id));
            link_desc_paddr = ((((*(dma_pages).wrapping_offset((page_idx) as isize))).page_p_addr).wrapping_add(((((offset).wrapping_mul(((link_desc_size) as u32)))) as u64)));
            {
                if core::hint::unlikely((!((!((((link_desc_paddr) & (((link_desc_align_mask) as u64)))) != 0))))) {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"!(link_desc_paddr & link_desc_align_mask)\0".as_ptr()) as *mut u8), ((b"dp_link_desc_ring_replenish\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_main.c\0".as_ptr()) as *mut u8), (2709 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            hal_set_link_desc_addr((*(soc)).hal_soc, desc, cookie, link_desc_paddr, (*(soc)).idle_link_bm_id);
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            { let __old = desc_id; let __nv = (__old).wrapping_add(1); desc_id = __nv; __old };
        }
        hal_srng_access_end_unlocked((((*(soc)).hal_soc) as *mut core::ffi::c_void), ((desc_srng) as *mut hal_ring_handle));
    } else {
        scatter_buf_num = (0 as u32);
        num_entries_per_buf = hal_idle_scatter_buf_num_entries((*(soc)).hal_soc, (*(soc)).wbm_idle_scatter_buf_size);
        scatter_buf_ptr = (((*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_vaddr)) as *mut *mut core::ffi::c_void)).wrapping_offset((scatter_buf_num) as isize))) as *mut u8);
        rem_entries = num_entries_per_buf;
        page_idx = (0 as u32);
        count = (0 as u32);
        offset = (0 as u32);
        num_descs_per_page = (((*(pages)).num_element_per_page) as u32);
        '__kf_loop_3: while ((count) < (total_link_descs)) {
            page_idx = { let __a: u32 = count; let __b: u32 = num_descs_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            offset = { let __a: u32 = count; let __b: u32 = num_descs_per_page; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            if ((desc_id) == ((((*(pages)).num_element_per_page) as u32))) {
                desc_id = (0 as u32);
            }
            cookie = ((((((page_idx).wrapping_add((*(soc)).link_desc_id_start))) << (((5 as i32)) as u32))) | (desc_id));
            hal_set_link_desc_addr((*(soc)).hal_soc, ((scatter_buf_ptr) as *mut core::ffi::c_void), cookie, ((((*(dma_pages).wrapping_offset((page_idx) as isize))).page_p_addr).wrapping_add(((((offset).wrapping_mul(((link_desc_size) as u32)))) as u64))), (*(soc)).idle_link_bm_id);
            { let __old = rem_entries; let __nv = (__old).wrapping_sub(1); rem_entries = __nv; __old };
            if (rem_entries) != 0 {
                { let __old = scatter_buf_ptr; let __nv = __old.wrapping_offset((link_desc_size) as isize); scatter_buf_ptr = __nv; __nv };
            } else {
                rem_entries = num_entries_per_buf;
                { let __old = scatter_buf_num; let __nv = (__old).wrapping_add(1); scatter_buf_num = __nv; __old };
                if ((scatter_buf_num) >= (num_scatter_bufs)) {
                    { let __old = scatter_buf_num; let __nv = (__old).wrapping_sub(1); scatter_buf_num = __nv; __old };
                    break '__kf_loop_3;
                }
                scatter_buf_ptr = (((*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_vaddr)) as *mut *mut core::ffi::c_void)).wrapping_offset((scatter_buf_num) as isize))) as *mut u8);
            }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            { let __old = desc_id; let __nv = (__old).wrapping_add(1); desc_id = __nv; __old };
        }
        hal_setup_link_idle_list((*(soc)).hal_soc, (((&raw mut (*(soc)).wbm_idle_scatter_buf_base_paddr)) as *mut u64), (((&raw mut (*(soc)).wbm_idle_scatter_buf_base_vaddr)) as *mut *mut core::ffi::c_void), num_scatter_bufs, (*(soc)).wbm_idle_scatter_buf_size, ((((((((scatter_buf_ptr) as usize as isize).wrapping_sub(((((*((((&raw mut (*(soc)).wbm_idle_scatter_buf_base_vaddr)) as *mut *mut core::ffi::c_void)).wrapping_offset((scatter_buf_num) as isize))) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32), total_link_descs);
    }
}

// source line 2786
unsafe extern "C" fn dp_soc_ppeds_stop(mut soc_handle: *mut cdp_soc_t) {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    if (((*(soc)).arch_ops).txrx_soc_ppeds_stop).is_some() {
        ((((*(soc)).arch_ops).txrx_soc_ppeds_stop).unwrap_unchecked())(soc);
    }
}

// source line 2810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_enable_verbose_debug(mut soc: *mut dp_soc) {
}

// source line 2815
unsafe extern "C" fn dp_lro_hash_setup(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) -> u32 {
    let mut lro_hash: cdp_lro_hash_config = core::mem::zeroed::<cdp_lro_hash_config>();
    let mut status: u32 = 0 as u32;
    if (((((!(wlan_cfg_is_lro_enabled((*(soc)).wlan_cfg_ctx)))) && ((!(wlan_cfg_is_gro_enabled((*(soc)).wlan_cfg_ctx)))))) && ((!(wlan_cfg_is_rx_hash_enabled((*(soc)).wlan_cfg_ctx))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LRO, GRO and RX hash disabled\0".as_ptr()) as *const u8), ((b"dp_lro_hash_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (lro_hash))) as *mut cdp_lro_hash_config)) as *mut core::ffi::c_void), (((72u64)) as u32));
    if (((((wlan_cfg_is_lro_enabled((*(soc)).wlan_cfg_ctx)) as i32)) != 0) || ((((wlan_cfg_is_gro_enabled((*(soc)).wlan_cfg_ctx)) as i32)) != 0)) {
        (lro_hash).lro_enable = (((1 as i32)) as u32);
        cdp_lro_hash_config::__bf_set_tcp_flag((((&raw mut (lro_hash))) as *mut cdp_lro_hash_config), (((16 as u64)) as u32));
        cdp_lro_hash_config::__bf_set_tcp_flag_mask((((&raw mut (lro_hash))) as *mut cdp_lro_hash_config), (((247 as u64)) as u32));
    }
    ((((*(soc)).arch_ops).get_rx_hash_key).unwrap_unchecked())(soc, (((&raw mut (lro_hash))) as *mut cdp_lro_hash_config));
    if (!(((*(((*(soc)).cdp_soc).ol_ops)).lro_hash_config).is_some())) {
        {
            {
            }
        }
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lro_hash_config not configured\0".as_ptr()) as *const u8), ((b"dp_lro_hash_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = (((*(((*(soc)).cdp_soc).ol_ops)).lro_hash_config).unwrap_unchecked())((*(soc)).ctrl_psoc, (*(pdev)).pdev_id, (((&raw mut (lro_hash))) as *mut cdp_lro_hash_config));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send lro_hash_config to FW %u\0".as_ptr()) as *const u8), ((b"dp_lro_hash_setup\0".as_ptr()) as *const u8), status);
        return status;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: LRO CMD config: lro_enable: 0x%x tcp_flag 0x%x tcp_flag_mask 0x%x\0".as_ptr()) as *const u8), ((b"dp_lro_hash_setup\0".as_ptr()) as *const u8), (lro_hash).lro_enable, ((cdp_lro_hash_config::__bf_get_tcp_flag((((&raw mut (lro_hash))) as *const cdp_lro_hash_config))) as i32), ((cdp_lro_hash_config::__bf_get_tcp_flag_mask((((&raw mut (lro_hash))) as *const cdp_lro_hash_config))) as i32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: toeplitz_hash_ipv4:\0".as_ptr()) as *const u8), ((b"dp_lro_hash_setup\0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((69 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (lro_hash).toeplitz_hash_ipv4)) as *mut u32)) as *mut core::ffi::c_void), (((20 as u64)) as i32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: toeplitz_hash_ipv6:\0".as_ptr()) as *const u8), ((b"dp_lro_hash_setup\0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((69 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (lro_hash).toeplitz_hash_ipv6)) as *mut u32)) as *mut core::ffi::c_void), (((44 as u64)) as i32));
    return status;
}

// source line 2882
unsafe extern "C" fn dp_reap_timer_init(mut soc: *mut dp_soc) {
    dp_monitor_reap_timer_init(soc);
    dp_monitor_vdev_timer_init(soc);
}

// source line 2898
unsafe extern "C" fn dp_reap_timer_deinit(mut soc: *mut dp_soc) {
    dp_monitor_reap_timer_deinit(soc);
}

// source line 3041
unsafe extern "C" fn dp_rxdma_ring_alloc(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) -> i32 {
    let mut pdev_cfg_ctx: *mut wlan_cfg_dp_pdev_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_pdev_ctxt);
    let mut max_mac_rings: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ring_size: i32 = 0 as i32;
    pdev_cfg_ctx = (*(pdev)).wlan_cfg_ctx;
    max_mac_rings = wlan_cfg_get_num_mac_rings(pdev_cfg_ctx);
    ring_size = wlan_cfg_get_rx_dma_buf_ring_size(pdev_cfg_ctx);
    if (((((*(pdev)).pdev_id) as i32)) == ((0 as i32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (max_mac_rings))) { break '__kf_loop_1; }
                if (dp_srng_alloc(soc, (((((((&raw mut (*(pdev)).rx_mac_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (14 as i32), ((ring_size) as u32), ((0 as i32)) != 0)) != 0 {
                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: failed rx mac ring setup\0".as_ptr()) as *const u8), ((b"dp_rxdma_ring_alloc\0".as_ptr()) as *const u8), soc);
                    return (16 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 3072
unsafe extern "C" fn dp_rxdma_ring_setup(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) -> i32 {
    let mut pdev_cfg_ctx: *mut wlan_cfg_dp_pdev_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_pdev_ctxt);
    let mut max_mac_rings: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    pdev_cfg_ctx = (*(pdev)).wlan_cfg_ctx;
    max_mac_rings = wlan_cfg_get_num_mac_rings(pdev_cfg_ctx);
    if (((((*(pdev)).pdev_id) as i32)) == ((0 as i32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (max_mac_rings))) { break '__kf_loop_1; }
                if (dp_srng_init(soc, (((((((&raw mut (*(pdev)).rx_mac_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (14 as i32), (1 as i32), i)) != 0 {
                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: failed rx mac ring setup\0".as_ptr()) as *const u8), ((b"dp_rxdma_ring_setup\0".as_ptr()) as *const u8), soc);
                    return (16 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 3101
unsafe extern "C" fn dp_rxdma_ring_cleanup(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) {
    let mut i: i32 = 0 as i32;
    if (((((*(pdev)).pdev_id) as i32)) == ((0 as i32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                dp_srng_deinit(soc, (((((((&raw mut (*(pdev)).rx_mac_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (14 as i32), (1 as i32));
            }
        }
    }
    dp_reap_timer_deinit(soc);
}

// source line 3119
unsafe extern "C" fn dp_rxdma_ring_free(mut pdev: *mut dp_pdev) {
    let mut i: i32 = 0 as i32;
    if (((((*(pdev)).pdev_id) as i32)) == ((0 as i32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                dp_srng_free((*(pdev)).soc, (((((((&raw mut (*(pdev)).rx_mac_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng));
            }
        }
    }
}

// source line 3301
unsafe extern "C" fn dp_setup_ipa_rx_refill_buf_ring(mut soc: *mut dp_soc) -> i32 {
    return (0 as i32);
}

// source line 3306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_init_ipa_rx_refill_buf_ring(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 3311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_deinit_ipa_rx_refill_buf_ring(mut soc: *mut dp_soc) {
}

// source line 3315
unsafe extern "C" fn dp_free_ipa_rx_refill_buf_ring(mut soc: *mut dp_soc) {
}

// source line 3319
unsafe extern "C" fn dp_setup_ipa_rx_alt_refill_buf_ring(mut soc: *mut dp_soc) -> i32 {
    return (0 as i32);
}

// source line 3324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_deinit_ipa_rx_alt_refill_buf_ring(mut soc: *mut dp_soc) {
}

// source line 3328
unsafe extern "C" fn dp_free_ipa_rx_alt_refill_buf_ring(mut soc: *mut dp_soc) {
}

// source line 3365
unsafe extern "C" fn dp_soc_cfg_history_attach(mut soc: *mut dp_soc) {
}

// source line 3369
unsafe extern "C" fn dp_soc_cfg_history_detach(mut soc: *mut dp_soc) {
}

// source line 3400
#[inline(always)]
unsafe extern "C" fn dp_soc_tx_hw_desc_history_attach(mut soc: *mut dp_soc) {
}

// source line 3405
#[inline(always)]
unsafe extern "C" fn dp_soc_tx_hw_desc_history_detach(mut soc: *mut dp_soc) {
}

// source line 3504
#[inline(always)]
unsafe extern "C" fn dp_soc_rx_history_attach(mut soc: *mut dp_soc) {
}

// source line 3508
#[inline(always)]
unsafe extern "C" fn dp_soc_rx_history_detach(mut soc: *mut dp_soc) {
}

// source line 3548
unsafe extern "C" fn dp_soc_mon_status_ring_history_attach(mut soc: *mut dp_soc) {
}

// source line 3552
unsafe extern "C" fn dp_soc_mon_status_ring_history_detach(mut soc: *mut dp_soc) {
}

// source line 3604
#[inline(always)]
unsafe extern "C" fn dp_soc_tx_history_attach(mut soc: *mut dp_soc) {
}

// source line 3608
#[inline(always)]
unsafe extern "C" fn dp_soc_tx_history_detach(mut soc: *mut dp_soc) {
}

// source line 3628
#[inline(always)]
unsafe extern "C" fn dp_soc_msdu_done_fail_history_attach(mut soc: *mut dp_soc) {
}

// source line 3632
#[inline(always)]
unsafe extern "C" fn dp_soc_msdu_done_fail_history_detach(mut soc: *mut dp_soc) {
}

// source line 3645
unsafe extern "C" fn dp_soc_msdu_done_fail_desc_list_attach(mut soc: *mut dp_soc) {
}

// source line 3711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fst_attach_wrapper(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) -> u32 {
    return (0 as u32);
}

// source line 3717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fst_detach_wrapper(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) {
}

// source line 3734
#[inline(always)]
unsafe extern "C" fn dp_soc_tx_page_pool_attach(mut soc: *mut dp_soc) {
}

// source line 3738
#[inline(always)]
unsafe extern "C" fn dp_soc_tx_page_pool_detach(mut soc: *mut dp_soc) {
}

// source line 3743
unsafe extern "C" fn dp_soc_page_pool_mem_attach(mut soc: *mut dp_soc) {
    if (!(((*(((*(soc)).cdp_soc).ol_ops)).dp_page_pool_init).is_some())) {
        return;
    }
    (((*(((*(soc)).cdp_soc).ol_ops)).dp_page_pool_init).unwrap_unchecked())((*(soc)).ctrl_psoc);
    return;
}

// source line 3755
#[inline(always)]
unsafe extern "C" fn dp_soc_page_pool_mem_detach(mut soc: *mut dp_soc) {
}

// source line 3764
unsafe extern "C" fn dp_soc_page_pool_attach(mut soc: *mut dp_soc) {
    dp_soc_page_pool_mem_attach(soc);
    dp_soc_tx_page_pool_attach(soc);
}

// source line 3770
unsafe extern "C" fn dp_soc_page_pool_detach(mut soc: *mut dp_soc) {
    dp_soc_tx_page_pool_detach(soc);
    dp_soc_page_pool_mem_detach(soc);
}

// source line 3793
#[inline(always)]
unsafe extern "C" fn dp_pdev_attach_wifi3(mut txrx_soc: *mut cdp_soc_t, mut params: *mut cdp_pdev_attach_params) -> u32 {
    let mut pdev_context_size: u64 = 0 as u64;
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut pdev_id: u8 = 0 as u8;
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut nss_cfg: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    '__lbl_fail0: {
        '__lbl_fail1: {
            '__lbl_fail2: {
                '__lbl_fail3: {
                    '__lbl_fail4: {
                        '__lbl_fail5: {
                            '__lbl_fail6: {
                                soc = ((txrx_soc) as *mut dp_soc);
                                pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
                                pdev_id = (*(params)).pdev_id;
                                pdev_context_size = ((((*(soc)).arch_ops).txrx_get_context_size).unwrap_unchecked())((((1 as i32)) as u32));
                                if (pdev_context_size) != 0 {
                                    pdev = ((dp_context_alloc_mem(soc, (0 as u32), pdev_context_size)) as *mut dp_pdev);
                                }
                                if (!(!(pdev).is_null())) {
                                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: DP PDEV memory allocation failed\0".as_ptr()) as *const u8), ((b"dp_pdev_attach_wifi3\0".as_ptr()) as *const u8), soc);
                                    break '__lbl_fail0;
                                }
                                wlan_minidump_log(((pdev) as *mut core::ffi::c_void), (83648u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((21 as i32)) as u32), ((b"dp_pdev\0".as_ptr()) as *const u8));
                                soc_cfg_ctx = (*(soc)).wlan_cfg_ctx;
                                (*(pdev)).wlan_cfg_ctx = wlan_cfg_pdev_attach((*(soc)).ctrl_psoc);
                                if (!(!((*(pdev)).wlan_cfg_ctx).is_null())) {
                                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: pdev cfg_attach failed\0".as_ptr()) as *const u8), ((b"dp_pdev_attach_wifi3\0".as_ptr()) as *const u8), soc);
                                    break '__lbl_fail1;
                                }
                                (*(pdev)).soc = soc;
                                (*(pdev)).pdev_id = pdev_id;
                                (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((pdev_id) as isize)) = pdev;
                                (*(pdev)).lmac_id = ((wlan_cfg_get_hw_mac_idx((*(soc)).wlan_cfg_ctx, ((pdev_id) as i32))) as u8);
                                { let __lp = ((&raw mut (*(soc)).pdev_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                dp_ssr_dump_pdev_register(pdev, pdev_id);
                                wlan_dp_pdev_cfg_sync_profile(((soc) as *mut cdp_soc_t), pdev_id);
                                nss_cfg = wlan_cfg_get_dp_soc_nss_cfg(soc_cfg_ctx);
                                wlan_cfg_set_dp_pdev_nss_enabled((*(pdev)).wlan_cfg_ctx, ((nss_cfg) & ((((1 as i32)) << ((((pdev_id) as i32)) as u32)))));
                                if (dp_pdev_srng_alloc(pdev)) != 0 {
                                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_pdev_srng_alloc failed\0".as_ptr()) as *const u8), ((b"dp_pdev_attach_wifi3\0".as_ptr()) as *const u8), soc);
                                    break '__lbl_fail2;
                                }
                                if (dp_rxdma_ring_alloc(soc, pdev)) != 0 {
                                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_rxdma_ring_alloc failed\0".as_ptr()) as *const u8), ((b"dp_pdev_attach_wifi3\0".as_ptr()) as *const u8), soc);
                                    break '__lbl_fail3;
                                }
                                if (dp_rx_pdev_desc_pool_alloc(pdev)) != 0 {
                                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_rx_pdev_attach failed\0".as_ptr()) as *const u8), ((b"dp_pdev_attach_wifi3\0".as_ptr()) as *const u8), soc);
                                    break '__lbl_fail4;
                                }
                                if (dp_monitor_pdev_attach(pdev)) != 0 {
                                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_monitor_pdev_attach failed\0".as_ptr()) as *const u8), ((b"dp_pdev_attach_wifi3\0".as_ptr()) as *const u8), soc);
                                    break '__lbl_fail5;
                                }
                                ((((*(soc)).arch_ops).txrx_pdev_attach).unwrap_unchecked())(pdev, params);
                                ret = dp_rx_fst_attach_wrapper(soc, pdev);
                                if ((((ret) != ((0 as u32)))) && (((ret) != ((((11 as i32)) as u32))))) {
                                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: RX FST attach failed: pdev %d err %d\0".as_ptr()) as *const u8), ((b"dp_pdev_attach_wifi3\0".as_ptr()) as *const u8), soc, ((pdev_id) as i32), ret);
                                    break '__lbl_fail6;
                                }
                                return (0 as u32);
                            } // label: fail6
                            dp_monitor_pdev_detach(pdev);
                        } // label: fail5
                        dp_rx_pdev_desc_pool_free(pdev);
                    } // label: fail4
                    dp_rxdma_ring_free(pdev);
                } // label: fail3
                dp_pdev_srng_free(pdev);
            } // label: fail2
            wlan_minidump_remove((((*(pdev)).wlan_cfg_ctx) as *mut core::ffi::c_void), (40u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((24 as i32)) as u32), ((b"wlan_cfg_dp_pdev_ctxt\0".as_ptr()) as *const u8));
            wlan_cfg_pdev_detach((*(pdev)).wlan_cfg_ctx);
        } // label: fail1
        (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((pdev_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
        __qdf_mem_free(((pdev) as *mut core::ffi::c_void));
    } // label: fail0
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 3909
unsafe extern "C" fn dp_pdev_flush_pending_vdevs(mut pdev: *mut dp_pdev) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut vdev_arr: [*mut dp_vdev; 6] = { let mut __init: [*mut dp_vdev; 6] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
__init };
    let mut i: u32 = (0 as u32);
    let mut num_vdevs: u32 = (0 as u32);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    if (((*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev))) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).inactive_vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_pdev_flush_pending_vdevs\0".as_ptr()) as *const u8));
    {
        vdev = (*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_vdev = ((*(vdev)).inactive_list_elem).tqe_next; vdev = __v; __v }; }
            if !(!(vdev).is_null()) { break '__kf_loop_1; }
            if (((*(vdev)).pdev) != (pdev)) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (vdev_arr))) as *mut *mut dp_vdev)).wrapping_offset((num_vdevs) as isize)) = vdev;
            { let __old = num_vdevs; let __nv = (__old).wrapping_add(1); num_vdevs = __nv; __old };
            dp_vdev_get_ref(soc, vdev, (((7 as i32)) as u32));
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).inactive_vdev_list_lock)) as *mut qdf_spinlock));
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_vdevs))) { break '__kf_loop_2; }
            dp_vdev_flush_peers((((*((((&raw mut (vdev_arr))) as *mut *mut dp_vdev)).wrapping_offset((i) as isize))) as *mut cdp_vdev), ((0 as i32)) != 0, ((0 as i32)) != 0);
            dp_vdev_unref_delete(soc, (*((((&raw mut (vdev_arr))) as *mut *mut dp_vdev)).wrapping_offset((i) as isize)), (((7 as i32)) as u32));
        }
    }
}

// source line 3988
unsafe extern "C" fn dp_vdev_stats_hw_offload_target_config(mut soc: *mut dp_soc, mut pdev_id: u8, mut enable: bool) {
}

// source line 3994
unsafe extern "C" fn dp_vdev_stats_hw_offload_target_clear(mut soc: *mut dp_soc, mut pdev_id: u8, mut vdev_id_bitmask: u64) {
}

// source line 4023
unsafe extern "C" fn dp_ipa_rx_desc_list_deinit(mut pdev: *mut dp_pdev) {
}

// source line 4035
unsafe extern "C" fn dp_pdev_deinit(mut txrx_pdev: *mut cdp_pdev, mut force: i32) {
    let mut pdev: *mut dp_pdev = ((txrx_pdev) as *mut dp_pdev);
    let mut curr_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (*(pdev)).pdev_deinit {
        return;
    }
    dp_tx_me_exit(pdev);
    dp_rx_pdev_buffers_free(pdev);
    dp_rx_pdev_desc_pool_deinit(pdev);
    dp_pdev_bkp_stats_detach(pdev);
    qdf_event_destroy((((&raw mut (*(pdev)).vdev_tx_nss_stats_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(pdev)).fw_peer_stats_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(pdev)).fw_stats_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(pdev)).fw_obss_stats_event)) as *mut qdf_evt));
    if !((*(pdev)).sojourn_buf).is_null() {
        qdf_nbuf_free((*(pdev)).sojourn_buf);
    }
    dp_pdev_flush_pending_vdevs(pdev);
    dp_tx_desc_flush(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev), ((1 as i32)) != 0);
    qdf_spinlock_destroy((((&raw mut (*(pdev)).tx_mutex)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
    dp_monitor_pdev_deinit(pdev);
    dp_pdev_srng_deinit(pdev);
    dp_rxdma_ring_cleanup((*(pdev)).soc, pdev);
    dp_ipa_rx_desc_list_deinit(pdev);
    curr_nbuf = (*(pdev)).invalid_peer_head_msdu;
    '__kf_loop_1: while !(curr_nbuf).is_null() {
        next_nbuf = qdf_nbuf_next(curr_nbuf);
        dp_rx_nbuf_free(curr_nbuf);
        curr_nbuf = next_nbuf;
    }
    (*(pdev)).invalid_peer_head_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (*(pdev)).invalid_peer_tail_msdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    dp_wdi_event_detach(pdev);
    (*(pdev)).pdev_deinit = ((1 as i32)) != 0;
}

// source line 4088
unsafe extern "C" fn dp_pdev_deinit_wifi3(mut psoc: *mut cdp_soc_t, mut pdev_id: u8, mut force: i32) -> u32 {
    let mut txrx_pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((psoc) as *mut dp_soc), pdev_id);
    if (!(!(txrx_pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    dp_pdev_deinit(((txrx_pdev) as *mut cdp_pdev), force);
    return (0 as u32);
}

// source line 4110
unsafe extern "C" fn dp_pdev_post_attach(mut txrx_pdev: *mut cdp_pdev) {
    let mut pdev: *mut dp_pdev = ((txrx_pdev) as *mut dp_pdev);
    dp_monitor_tx_capture_debugfs_init(pdev);
    if (dp_pdev_htt_stats_dbgfs_init(pdev)) != 0 {
        qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Failed to initialize pdev HTT stats debugfs\0".as_ptr()) as *const u8), ((b"dp_pdev_post_attach\0".as_ptr()) as *const u8), (*(pdev)).soc);
    }
}

// source line 4128
unsafe extern "C" fn dp_pdev_post_attach_wifi3(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> i32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: DP PDEV is Null for pdev id %d\0".as_ptr()) as *const u8), ((b"dp_pdev_post_attach_wifi3\0".as_ptr()) as *const u8), ((soc) as *mut dp_soc), ((pdev_id) as i32));
        return (16 as i32);
    }
    dp_pdev_post_attach(((pdev) as *mut cdp_pdev));
    return (0 as i32);
}

// source line 4153
unsafe extern "C" fn dp_pdev_detach(mut txrx_pdev: *mut cdp_pdev, mut force: i32) {
    let mut pdev: *mut dp_pdev = ((txrx_pdev) as *mut dp_pdev);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    dp_rx_fst_detach_wrapper(soc, pdev);
    dp_pdev_htt_stats_dbgfs_deinit(pdev);
    dp_rx_pdev_desc_pool_free(pdev);
    dp_monitor_pdev_detach(pdev);
    dp_rxdma_ring_free(pdev);
    dp_pdev_srng_free(pdev);
    { let __lp = ((&raw mut (*(soc)).pdev_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset(((*(pdev)).pdev_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    wlan_minidump_remove((((*(pdev)).wlan_cfg_ctx) as *mut core::ffi::c_void), (40u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((24 as i32)) as u32), ((b"wlan_cfg_dp_pdev_ctxt\0".as_ptr()) as *const u8));
    wlan_cfg_pdev_detach((*(pdev)).wlan_cfg_ctx);
    wlan_minidump_remove(((pdev) as *mut core::ffi::c_void), (83648u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((21 as i32)) as u32), ((b"dp_pdev\0".as_ptr()) as *const u8));
    dp_context_free_mem(soc, (0 as u32), ((pdev) as *mut core::ffi::c_void));
}

// source line 4185
unsafe extern "C" fn dp_pdev_detach_wifi3(mut psoc: *mut cdp_soc_t, mut pdev_id: u8, mut force: i32) -> u32 {
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut soc: *mut dp_soc = ((psoc) as *mut dp_soc);
    pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((psoc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: DP PDEV is Null for pdev id %d\0".as_ptr()) as *const u8), ((b"dp_pdev_detach_wifi3\0".as_ptr()) as *const u8), ((psoc) as *mut dp_soc), ((pdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    dp_ssr_dump_pdev_unregister(pdev_id);
    ((((*(soc)).arch_ops).txrx_pdev_detach).unwrap_unchecked())(pdev);
    dp_pdev_detach(((pdev) as *mut cdp_pdev), force);
    return (0 as u32);
}

// source line 4208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_print_inactive_objects(mut soc: *mut dp_soc) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut tmp_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut tmp_vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut i: i32 = (0 as i32);
    let mut count: u32 = 0 as u32;
    if (((((*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer)))) && ((((*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev))))) {
        return;
    }
    {
        peer = (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = tmp_peer; peer = __v; __v }; }
            if !(((!(peer).is_null()) && (({ { let __v: *mut dp_peer = ((*(peer)).inactive_list_elem).tqe_next; tmp_peer = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((31 as i32)))) { break '__kf_loop_2; }
                    count = ((qdf_atomic_read((((((((&raw mut (*(peer)).mod_refs)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t))) as u32);
                    if (count) != 0 {
                        DP_PRINT_STATS(((b"peer %pK Module id %u ==> %u\0".as_ptr()) as *const u8), peer, i, count);
                    }
                }
            }
        }
    }
    {
        vdev = (*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_first;
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut dp_vdev = tmp_vdev; vdev = __v; __v }; }
            if !(((!(vdev).is_null()) && (({ { let __v: *mut dp_vdev = ((*(vdev)).inactive_list_elem).tqe_next; tmp_vdev = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_3; }
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((31 as i32)))) { break '__kf_loop_4; }
                    count = ((qdf_atomic_read((((((((&raw mut (*(vdev)).mod_refs)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t))) as u32);
                    if (count) != 0 {
                        DP_PRINT_STATS(((b"vdev %pK Module id %u ==> %u\0".as_ptr()) as *const u8), vdev, i, count);
                    }
                }
            }
        }
    }
    {
        {
        }
    }
}

// source line 4249
unsafe extern "C" fn dp_soc_deinit_wifi3(mut txrx_soc: *mut cdp_soc_t) {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    ((((*(soc)).arch_ops).txrx_soc_deinit).unwrap_unchecked())(soc);
}

// source line 4262
unsafe extern "C" fn dp_soc_detach(mut txrx_soc: *mut cdp_soc_t) {
    let mut soc: *mut dp_soc = ((txrx_soc) as *mut dp_soc);
    ((((*(soc)).arch_ops).txrx_soc_detach).unwrap_unchecked())(soc);
    qdf_ssr_driver_dump_unregister_region(((b"wlan_cfg_ctx\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"dp_soc\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"tcl_wbm_map_array\0".as_ptr()) as *mut u8));
    qdf_nbuf_ssr_unregister_region();
    wlan_minidump_remove((((*(soc)).wlan_cfg_ctx) as *mut core::ffi::c_void), (824u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((25 as i32)) as u32), ((b"wlan_cfg_dp_soc_ctxt\0".as_ptr()) as *const u8));
    dp_runtime_deinit();
    dp_free_ipa_rx_alt_refill_buf_ring(soc);
    dp_free_ipa_rx_refill_buf_ring(soc);
    dp_soc_unset_qref_debug_list(soc);
    dp_sysfs_deinitialize_stats(soc);
    wlan_dp_lapb_flow_detach(soc);
    dp_soc_swlm_detach(soc);
    dp_soc_tx_desc_sw_pools_free(soc);
    dp_soc_srng_free(soc);
    dp_hw_link_desc_ring_free(soc);
    dp_hw_link_desc_pool_banks_free(soc, (4294967295 as u32));
    dp_soc_page_pool_detach(soc);
    wlan_cfg_soc_detach((*(soc)).wlan_cfg_ctx);
    dp_soc_tx_hw_desc_history_detach(soc);
    dp_soc_tx_history_detach(soc);
    dp_soc_mon_status_ring_history_detach(soc);
    dp_soc_rx_history_detach(soc);
    dp_soc_cfg_history_detach(soc);
    dp_soc_msdu_done_fail_history_detach(soc);
    if (!(dp_monitor_modularized_enable())) {
        dp_mon_soc_detach_wrapper(soc);
    }
    __qdf_mem_free(((((*(soc)).cdp_soc).ops) as *mut core::ffi::c_void));
    __qdf_mem_free(((soc) as *mut core::ffi::c_void));
}

// source line 4312
unsafe extern "C" fn dp_soc_detach_wifi3(mut txrx_soc: *mut cdp_soc_t) {
    dp_soc_detach(txrx_soc);
}

// source line 4330
#[inline(always)]
unsafe extern "C" fn dp_rxdma_setup_refill_ring3(mut soc: *mut dp_soc, mut idx: u8) {
}

// source line 4336
#[inline(always)]
unsafe extern "C" fn dp_lpc_tx_config(mut pdev: *mut dp_pdev) -> u32 {
    return dp_local_pkt_capture_tx_config(pdev);
}

// source line 4355
#[inline(always)]
unsafe extern "C" fn dp_monitor_soc_srng_setup(mut soc: *mut dp_soc) {
}

// source line 4371
unsafe extern "C" fn dp_rxdma_ring_config(mut soc: *mut dp_soc) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut status: u32 = (0 as u32);
    dp_monitor_soc_srng_setup(soc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            let mut pdev: *mut dp_pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((i) as isize));
            if !(pdev).is_null() {
                let mut mac_id: i32 = 0 as i32;
                let mut max_mac_rings: i32 = wlan_cfg_get_num_mac_rings((*(pdev)).wlan_cfg_ctx);
                let mut lmac_id: i32 = dp_get_lmac_id_for_pdev_id(soc, (0 as u32), ((i) as u32));
                if !(((*((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).hal_srng).is_null() {
                    htt_srng_setup((*(soc)).htt_handle, i, ((*((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).hal_srng, (14 as i32));
                }
                if !(((*(soc)).rx_refill_buf_ring2).hal_srng).is_null() {
                    htt_srng_setup((*(soc)).htt_handle, i, ((*(soc)).rx_refill_buf_ring2).hal_srng, (14 as i32));
                }
                dp_rxdma_setup_refill_ring3(soc, ((i) as u8));
                dp_update_num_mac_rings_for_dbs(soc, (((&raw mut (max_mac_rings))) as *mut i32));
                dp_lpc_tx_config(pdev);
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: pdev_id %d max_mac_rings %d\0".as_ptr()) as *const u8), ((b"dp_rxdma_ring_config\0".as_ptr()) as *const u8), (((*(pdev)).pdev_id) as i32), max_mac_rings);
                {
                    mac_id = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                        if !(((mac_id) < (max_mac_rings))) { break '__kf_loop_2; }
                        let mut mac_for_pdev: i32 = dp_get_mac_id_for_pdev(((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
                        lmac_id = dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: mac_id %d\0".as_ptr()) as *const u8), ((b"dp_rxdma_ring_config\0".as_ptr()) as *const u8), mac_for_pdev);
                        if !(((*((((&raw mut (*(pdev)).rx_mac_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng).is_null() {
                            htt_srng_setup((*(soc)).htt_handle, mac_for_pdev, ((*((((&raw mut (*(pdev)).rx_mac_buf_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng, (14 as i32));
                        }
                        if (!((dp_soc::__bf_get_rxdma2sw_rings_not_supported(((soc) as *const dp_soc))) != 0)) {
                            dp_htt_setup_rxdma_err_dst_ring(soc, mac_for_pdev, lmac_id);
                        }
                        status = dp_monitor_htt_srng_setup(soc, pdev, lmac_id, mac_for_pdev);
                        if ((status) != ((0 as u32))) {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt monitor messages to target\0".as_ptr()) as *const u8), ((b"dp_rxdma_ring_config\0".as_ptr()) as *const u8));
                            return status;
                        }
                    }
                }
            }
        }
    }
    dp_reap_timer_init(soc);
    return status;
}

// source line 4528
#[inline(always)]
unsafe extern "C" fn dp_rx_target_fst_config(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 4584
#[inline(always)]
unsafe extern "C" fn dp_soc_target_ppe_rxole_rxdma_cfg(mut soc: *mut dp_soc) -> u32 {
    return (0 as u32);
}

// source line 4627
unsafe extern "C" fn dp_register_umac_reset_handlers(mut soc: *mut dp_soc) {
}

// source line 4638
unsafe extern "C" fn dp_soc_attach_target_wifi3(mut cdp_soc: *mut cdp_soc_t) -> u32 {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut status: u32 = (0 as u32);
    let mut reo_params: hal_reo_params = core::mem::zeroed::<hal_reo_params>();
    htt_soc_attach_target((*(soc)).htt_handle);
    status = dp_soc_target_ppe_rxole_rxdma_cfg(soc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt RxOLE and RxDMA messages to target\0".as_ptr()) as *const u8), ((b"dp_soc_attach_target_wifi3\0".as_ptr()) as *const u8));
        return status;
    }
    status = dp_rxdma_ring_config(soc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt srng setup messages to target\0".as_ptr()) as *const u8), ((b"dp_soc_attach_target_wifi3\0".as_ptr()) as *const u8));
        return status;
    }
    status = ((((*(soc)).arch_ops).dp_rxdma_ring_sel_cfg).unwrap_unchecked())(soc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt ring config message to target\0".as_ptr()) as *const u8), ((b"dp_soc_attach_target_wifi3\0".as_ptr()) as *const u8));
        return status;
    }
    status = dp_soc_umac_reset_init(cdp_soc);
    if ((((status) != ((0 as u32)))) && (((status) != ((((11 as i32)) as u32))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize UMAC reset\0".as_ptr()) as *const u8), ((b"dp_soc_attach_target_wifi3\0".as_ptr()) as *const u8));
        return status;
    }
    dp_register_umac_reset_handlers(soc);
    status = dp_rx_target_fst_config(soc);
    if ((((status) != ((0 as u32)))) && (((status) != ((((11 as i32)) as u32))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send htt fst setup config message to target\0".as_ptr()) as *const u8), ((b"dp_soc_attach_target_wifi3\0".as_ptr()) as *const u8));
        return status;
    }
    qdf_mem_zero((((((&raw mut (*(soc)).stats)) as *mut dp_soc_stats)) as *mut core::ffi::c_void), (((3184u64)) as u32));
    dp_runtime_init(soc);
    dp_vdev_stats_hw_offload_target_config(soc, (((255 as i32)) as u8), ((1 as i32)) != 0);
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(soc)).htt_stats).work)) as *mut __qdf_work_t), Some(htt_t2h_stats_handler), ((soc) as *mut core::ffi::c_void));
    wlan_cfg_soc_update_tgt_params((*(soc)).wlan_cfg_ctx, (*(soc)).ctrl_psoc);
    qdf_mem_zero((((((&raw mut (reo_params))) as *mut hal_reo_params)) as *mut core::ffi::c_void), (((32u64)) as u32));
    if wlan_cfg_is_rx_hash_enabled((*(soc)).wlan_cfg_ctx) {
        if ((((*(soc)).arch_ops).reo_remap_config).unwrap_unchecked())(soc, (((&raw mut (reo_params).remap0)) as *mut u32), (((&raw mut (reo_params).remap1)) as *mut u32), (((&raw mut (reo_params).remap2)) as *mut u32)) {
            (reo_params).rx_hash_enabled = ((1 as i32)) != 0;
        } else {
            (reo_params).rx_hash_enabled = ((0 as i32)) != 0;
        }
    }
    dp_reo_frag_dst_set(soc, (((&raw mut (reo_params).frag_dst_ring)) as *mut u8));
    if (wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0 {
        (reo_params).alt_dst_ind_0 = (((5 as i32)) as u8);
    }
    (reo_params).reo_qref = (((&raw mut (*(soc)).reo_qref)) as *mut reo_queue_ref_table);
    hal_reo_setup((*(soc)).hal_soc, (((((&raw mut (reo_params))) as *mut hal_reo_params)) as *mut core::ffi::c_void), (1 as i32));
    hal_reo_set_err_dst_remap((*(soc)).hal_soc);
    dp_soc_features::__bf_set_pn_in_reo_dest((((&raw mut (*(soc)).features)) as *mut dp_soc_features), hal_reo_enable_pn_in_dest((*(soc)).hal_soc));
    return (0 as u32);
}

// source line 4735
unsafe extern "C" fn dp_vdev_id_map_tbl_add(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut vdev_id: u8) {
    {
        if (!(((((vdev_id) as i32)) <= ((6 as i32))))) {
        }
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).vdev_map_lock)) as *mut qdf_spinlock), ((b"dp_vdev_id_map_tbl_add\0".as_ptr()) as *const u8));
    if ((dp_vdev_get_ref(soc, vdev, (((12 as i32)) as u32))) != ((0 as u32))) {
        qdf_trace_msg((((136 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: unable to get vdev reference at MAP vdev %pK vdev_id %u\0".as_ptr()) as *const u8), ((b"dp_vdev_id_map_tbl_add\0".as_ptr()) as *const u8), soc, vdev, ((vdev_id) as i32));
        qdf_spin_unlock_bh((((&raw mut (*(soc)).vdev_map_lock)) as *mut qdf_spinlock));
        return;
    }
    if (!(!((*((((&raw mut (*(soc)).vdev_id_map)) as *mut *mut dp_vdev)).wrapping_offset((vdev_id) as isize))).is_null())) {
        (*((((&raw mut (*(soc)).vdev_id_map)) as *mut *mut dp_vdev)).wrapping_offset((vdev_id) as isize)) = vdev;
    } else {
        {
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).vdev_map_lock)) as *mut qdf_spinlock));
}

// source line 4766
unsafe extern "C" fn dp_vdev_id_map_tbl_remove(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) {
    qdf_spin_lock_bh((((&raw mut (*(soc)).vdev_map_lock)) as *mut qdf_spinlock), ((b"dp_vdev_id_map_tbl_remove\0".as_ptr()) as *const u8));
    {
        if (!((((*((((&raw mut (*(soc)).vdev_id_map)) as *mut *mut dp_vdev)).wrapping_offset(((*(vdev)).vdev_id) as isize))) == (vdev)))) {
        }
    }
    (*((((&raw mut (*(soc)).vdev_id_map)) as *mut *mut dp_vdev)).wrapping_offset(((*(vdev)).vdev_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    dp_vdev_unref_delete(soc, vdev, (((12 as i32)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(soc)).vdev_map_lock)) as *mut qdf_spinlock));
}

// source line 4785
unsafe extern "C" fn dp_vdev_pdev_list_add(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut vdev: *mut dp_vdev) {
    qdf_spin_lock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_vdev_pdev_list_add\0".as_ptr()) as *const u8));
    if ((dp_vdev_get_ref(soc, vdev, (((12 as i32)) as u32))) != ((0 as u32))) {
        qdf_trace_msg((((136 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: unable to get vdev reference at MAP vdev %pK\0".as_ptr()) as *const u8), ((b"dp_vdev_pdev_list_add\0".as_ptr()) as *const u8), soc, vdev);
        qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
        return;
    }
    {
        ((*(vdev)).vdev_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        ((*(vdev)).vdev_list_elem).tqe_prev = (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_last;
        (*((*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_last)) = vdev;
        (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_last = (((&raw mut ((*(vdev)).vdev_list_elem).tqe_next)) as *mut *mut dp_vdev);
    }
    qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
}

// source line 4810
unsafe extern "C" fn dp_vdev_pdev_list_remove(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut vdev: *mut dp_vdev) {
    let mut found: u8 = (0 as u8);
    let mut tmpvdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    qdf_spin_lock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_vdev_pdev_list_remove\0".as_ptr()) as *const u8));
    {
        tmpvdev = (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_vdev = ((*(tmpvdev)).vdev_list_elem).tqe_next; tmpvdev = __v; __v }; }
            if !(!(tmpvdev).is_null()) { break '__kf_loop_1; }
            if ((tmpvdev) == (vdev)) {
                found = (((1 as i32)) as u8);
                break '__kf_loop_1;
            }
        }
    }
    if (found) != 0 {
        {
            if ((((*(vdev)).vdev_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev))) {
                ((*(((*(vdev)).vdev_list_elem).tqe_next)).vdev_list_elem).tqe_prev = ((*(vdev)).vdev_list_elem).tqe_prev;
            } else {
                (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_last = ((*(vdev)).vdev_list_elem).tqe_prev;
            }
            (*(((*(vdev)).vdev_list_elem).tqe_prev)) = ((*(vdev)).vdev_list_elem).tqe_next;
            {
                ((*(vdev)).vdev_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
            }
            {
                ((*(vdev)).vdev_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_vdev);
            }
        }
        dp_vdev_unref_delete(soc, vdev, (((12 as i32)) as u32));
    } else {
        __qdf_trace_noop((((136 as i32)) as u32), ((b"%pK: vdev:%pK not found in pdev:%pK vdevlist:%pK\0".as_ptr()) as *const u8), soc, vdev, pdev, (((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3));
        {
            {
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
}

// source line 4861
#[inline(always)]
unsafe extern "C" fn dp_vdev_init_rx_eapol(mut vdev: *mut dp_vdev) {
}

// source line 4865
#[inline(always)]
unsafe extern "C" fn dp_vdev_register_rx_eapol(mut vdev: *mut dp_vdev, mut txrx_ops: *mut ol_txrx_ops) {
}

// source line 4872
#[inline(always)]
unsafe extern "C" fn dp_vdev_save_mld_addr(mut vdev: *mut dp_vdev, mut vdev_info: *mut cdp_vdev_info) {
    if !((*(vdev_info)).mld_mac_addr).is_null() {
        qdf_mem_copy((((((((((&raw mut ((*(vdev)).mld_mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(vdev_info)).mld_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
}

// source line 4894
#[inline(always)]
unsafe extern "C" fn dp_vdev_update_bridge_vdev_param(mut vdev: *mut dp_vdev, mut vdev_info: *mut cdp_vdev_info) {
}

// source line 4923
#[inline(always)]
unsafe extern "C" fn dp_tx_vdev_traffic_end_indication_attach(mut vdev: *mut dp_vdev) {
    qdf_nbuf_queue_init((((&raw mut (*(vdev)).end_ind_pkt_q)) as *mut __qdf_nbuf_qhead));
}

// source line 4936
#[inline(always)]
unsafe extern "C" fn dp_tx_vdev_traffic_end_indication_detach(mut vdev: *mut dp_vdev) {
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__kf_loop_1: while (({ let __v: *mut sk_buff = qdf_nbuf_queue_remove((((&raw mut (*(vdev)).end_ind_pkt_q)) as *mut __qdf_nbuf_qhead)); nbuf = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
        qdf_nbuf_free(nbuf);
    }
}

// source line 4954
#[inline(always)]
unsafe extern "C" fn dp_vdev_self_peer_required(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev) -> bool {
    return ((0 as i32)) != 0;
}

// source line 4984
#[inline(always)]
unsafe extern "C" fn dp_wds_ext_ap_bridge_init(mut vdev: *mut dp_vdev) {
}

// source line 4997
unsafe extern "C" fn dp_vdev_attach_wifi3(mut cdp_soc: *mut cdp_soc_t, mut pdev_id: u8, mut vdev_info: *mut cdp_vdev_info) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut vdev_context_size: u64 = 0 as u64;
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut vdev_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev_id: u8 = 0 as u8;
    let mut op_mode: u32 = 0 as u32;
    let mut subtype: u32 = 0 as u32;
    let mut qdf_opmode: u32 = 0 as u32;
    let mut vdev_stats_id: u8 = 0 as u8;
    '__lbl_fail0: {
        i = (0 as i32);
        soc = ((cdp_soc) as *mut dp_soc);
        pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
        vdev_mac_addr = (*(vdev_info)).vdev_mac_addr;
        vdev_id = (*(vdev_info)).vdev_id;
        op_mode = (*(vdev_info)).op_mode;
        subtype = (*(vdev_info)).subtype;
        qdf_opmode = (*(vdev_info)).qdf_opmode;
        vdev_stats_id = (*(vdev_info)).vdev_stats_id;
        vdev_context_size = ((((*(soc)).arch_ops).txrx_get_context_size).unwrap_unchecked())((((2 as i32)) as u32));
        vdev = ((__qdf_mem_malloc(vdev_context_size, ((b"dp_vdev_attach_wifi3\0".as_ptr()) as *const u8), (((5017 as i32)) as u32))) as *mut dp_vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: DP PDEV is Null for pdev id %d\0".as_ptr()) as *const u8), ((b"dp_vdev_attach_wifi3\0".as_ptr()) as *const u8), cdp_soc, ((pdev_id) as i32));
            __qdf_mem_free(((vdev) as *mut core::ffi::c_void));
            break '__lbl_fail0;
        }
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: DP VDEV memory allocation failed\0".as_ptr()) as *const u8), ((b"dp_vdev_attach_wifi3\0".as_ptr()) as *const u8), cdp_soc);
            break '__lbl_fail0;
        }
        wlan_minidump_log(((vdev) as *mut core::ffi::c_void), (5384u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((22 as i32)) as u32), ((b"dp_vdev\0".as_ptr()) as *const u8));
        (*(vdev)).pdev = pdev;
        (*(vdev)).vdev_id = vdev_id;
        (*(vdev)).vdev_stats_id = vdev_stats_id;
        (*(vdev)).opmode = op_mode;
        (*(vdev)).subtype = subtype;
        (*(vdev)).qdf_opmode = qdf_opmode;
        (*(vdev)).osdev = (*(soc)).osdev;
        (*(vdev)).osif_rx = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>::None);
        (*(vdev)).osif_rsim_rx_decap = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut *mut sk_buff, *mut *mut sk_buff) -> u32>::None);
        (*(vdev)).osif_get_key = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, u8) -> u32>::None);
        (*(vdev)).osif_tx_free_ext = (Option::<unsafe extern "C" fn(*mut sk_buff)>::None);
        (*(vdev)).osif_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_osif_vdev_t);
        ((*(vdev)).delete).pending = (0 as i32);
        (*(vdev)).safemode = (0 as u32);
        (*(vdev)).drop_unenc = (((1 as i32)) as u32);
        (*(vdev)).sec_type = (0 as u32);
        (*(vdev)).multipass_en = ((0 as i32)) != 0;
        dp_vdev::__bf_set_wrap_vdev(((vdev) as *mut dp_vdev), (0 as u8));
        dp_vdev_init_rx_eapol(vdev);
        qdf_atomic_init((((&raw mut (*(vdev)).ref_cnt)) as *mut atomic_t));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((31 as i32)))) { break '__kf_loop_1; }
                qdf_atomic_init((((((((&raw mut (*(vdev)).mod_refs)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t));
            }
        }
        qdf_atomic_inc((((&raw mut (*(vdev)).ref_cnt)) as *mut atomic_t));
        qdf_atomic_inc((((((((&raw mut (*(vdev)).mod_refs)) as *mut atomic_t)).wrapping_offset(((12 as i32)) as isize))) as *mut atomic_t));
        (*(vdev)).num_peers = (0 as u32);
        (*(vdev)).lmac_id = (*(pdev)).lmac_id;
        qdf_mem_copy((((((((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((vdev_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        dp_vdev_update_bridge_vdev_param(vdev, vdev_info);
        dp_vdev_save_mld_addr(vdev, vdev_info);
        qdf_spinlock_create((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_vdev_attach_wifi3\0".as_ptr()) as *const u8), (5078 as i32));
        {
            (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
            (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_last = (((&raw mut (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first)) as *mut *mut dp_peer);
        }
        dp_peer_multipass_list_init(vdev);
        if (((((((*(soc)).intr_mode) as i32)) == ((2 as i32)))) && (((wlan_cfg_get_num_contexts((*(soc)).wlan_cfg_ctx)) != ((0 as i32))))) {
            if (((((((*(pdev)).vdev_count) as i32)) == ((0 as i32)))) || ((((((4 as i32)) as u32)) == ((*(vdev)).opmode)))) {
                qdf_timer_mod((((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t), (5 as i32));
            }
        } else {
            if ((((((((dp_soc_get_con_mode(soc)) == ((0 as u32)))) && ((((((*(soc)).intr_mode) as i32)) == ((1 as i32)))))) && ((((((4 as i32)) as u32)) == ((*(vdev)).opmode))))) && ((!(dp_mon_mode_local_pkt_capture(soc))))) {
                dp_monitor_vdev_timer_start(soc);
            }
        }
        dp_vdev_id_map_tbl_add(soc, vdev, vdev_id);
        if (((((4 as i32)) as u32)) == ((*(vdev)).opmode)) {
            if ((dp_monitor_vdev_attach(vdev)) == ((0 as u32))) {
                dp_monitor_pdev_set_mon_vdev(vdev);
                return dp_monitor_vdev_set_monitor_mode_buf_rings(pdev);
            }
            return (((16 as i32)) as u32);
        }
        if (((*(vdev)).opmode) != ((((7 as i32)) as u32))) {
            (*(vdev)).tx_encap_type = ((wlan_cfg_pkt_type((*(soc)).wlan_cfg_ctx)) as u32);
            (*(vdev)).rx_decap_type = ((wlan_cfg_pkt_type((*(soc)).wlan_cfg_ctx)) as u32);
        } else {
            (*(vdev)).tx_encap_type = (0 as u32);
            (*(vdev)).rx_decap_type = (0 as u32);
        }
        (*(vdev)).dscp_tid_map_id = (0 as u8);
        (*(vdev)).mcast_enhancement_en = (0 as u8);
        (*(vdev)).igmp_mcast_enhanc_en = (0 as u8);
        (*(vdev)).raw_mode_war = wlan_cfg_get_raw_mode_war((*(soc)).wlan_cfg_ctx);
        (*(vdev)).prev_tx_enq_tstamp = (0 as u64);
        (*(vdev)).prev_rx_deliver_tstamp = (0 as u64);
        (*(vdev)).skip_sw_tid_classification = (((1 as i32)) as u8);
        (*(vdev)).eapol_over_control_port_disable = ((0 as i32)) != 0;
        (*(vdev)).dp_proto_stats = wlan_cfg_get_dp_proto_stats((*(soc)).wlan_cfg_ctx);
        if (((*(vdev)).tx_encap_type) == ((0 as u32))) {
            (*(vdev)).dp_proto_stats = ((0 as i32)) != 0;
        }
        (*(vdev)).dp_eapol_stats = wlan_cfg_get_dp_eapol_stats((*(soc)).wlan_cfg_ctx);
        dp_tx_vdev_traffic_end_indication_attach(vdev);
        dp_vdev_pdev_list_add(soc, pdev, vdev);
        { let __lp = ((&raw mut (*(pdev)).vdev_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((((((3 as i32)) as u32)) != ((*(vdev)).opmode))) && ((((((6 as i32)) as u32)) != ((*(vdev)).opmode)))) {
            (*(vdev)).ap_bridge_enabled = ((1 as i32)) != 0;
        } else {
            (*(vdev)).ap_bridge_enabled = ((0 as i32)) != 0;
        }
        qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: wlan_cfg_ap_bridge_enabled %d\0".as_ptr()) as *const u8), ((b"dp_vdev_attach_wifi3\0".as_ptr()) as *const u8), cdp_soc, (((*(vdev)).ap_bridge_enabled) as i32));
        dp_wds_ext_ap_bridge_init(vdev);
        dp_tx_vdev_attach(vdev);
        dp_monitor_vdev_attach(vdev);
        if (!(((*(pdev)).is_lro_hash_configured) != 0)) {
            if (((0 as u32)) == (dp_lro_hash_setup(soc, pdev))) {
                (*(pdev)).is_lro_hash_configured = (((1 as i32)) as u8);
            } else {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LRO hash setup failure!\0".as_ptr()) as *const u8), ((b"dp_vdev_attach_wifi3\0".as_ptr()) as *const u8));
            }
        }
        dp_cfg_event_record_vdev_evt(soc, (0 as u32), vdev);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Created vdev %pK (%pM) vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_vdev_attach_wifi3\0".as_ptr()) as *const u8), vdev, (((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8), (((*(vdev)).vdev_id) as i32));
        qdf_mem_zero((((((&raw mut (*(vdev)).stats)) as *mut dp_vdev_stats)) as *mut core::ffi::c_void), (((4616u64)) as u32));
        if (((0 as u32)) != (((((*(soc)).arch_ops).txrx_vdev_attach).unwrap_unchecked())(soc, vdev))) {
            break '__lbl_fail0;
        }
        if dp_vdev_self_peer_required(soc, vdev) {
            dp_peer_create_wifi3(((soc) as *mut cdp_soc_t), vdev_id, (((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8), (((1 as i32)) as u32));
        }
        dp_pdev_update_fast_rx_flag(soc, pdev);
        return (0 as u32);
    } // label: fail0
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 5176
#[inline(always)]
unsafe extern "C" fn dp_vdev_fetch_tx_handler(mut vdev: *mut dp_vdev, mut soc: *mut dp_soc, mut ctx: *mut ol_txrx_hardtart_ctxt) {
    if ((*(vdev)).mesh_vdev) != 0 {
        (*(ctx)).tx = Some(dp_tx_send_mesh);
    } else {
        if (((((wlan_cfg_is_tx_per_pkt_vdev_id_check_enabled((*(soc)).wlan_cfg_ctx)) as i32)) != 0) && ((((*(vdev)).opmode) == ((((1 as i32)) as u32))))) {
            (*(ctx)).tx = Some(dp_tx_send_vdev_id_check);
            (*(ctx)).tx_fast = Some(dp_tx_send_vdev_id_check);
        } else {
            if (((*(vdev)).opmode) == ((((7 as i32)) as u32))) {
                (*(ctx)).tx = Some(dp_tx_send_passthru);
                (*(ctx)).tx_fast = ((*(soc)).arch_ops).dp_tx_send_fast;
            } else {
                (*(ctx)).tx = Some(dp_tx_send);
                (*(ctx)).tx_fast = ((*(soc)).arch_ops).dp_tx_send_fast;
            }
        }
    }
    if (((((wlan_cfg_is_tx_per_pkt_vdev_id_check_enabled((*(soc)).wlan_cfg_ctx)) as i32)) != 0) && ((((*(vdev)).opmode) == ((((1 as i32)) as u32))))) {
        (*(ctx)).tx_exception = Some(dp_tx_send_exception_vdev_id_check);
    } else {
        (*(ctx)).tx_exception = Some(dp_tx_send_exception);
    }
}

// source line 5209
#[inline(always)]
unsafe extern "C" fn dp_vdev_register_tx_handler(mut vdev: *mut dp_vdev, mut soc: *mut dp_soc, mut txrx_ops: *mut ol_txrx_ops) {
    let mut ctx: ol_txrx_hardtart_ctxt = { let mut __init: ol_txrx_hardtart_ctxt = core::mem::zeroed();
__init.tx = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut sk_buff) -> *mut sk_buff>::None);
__init };
    dp_vdev_fetch_tx_handler(vdev, soc, (((&raw mut (ctx))) as *mut ol_txrx_hardtart_ctxt));
    ((*(txrx_ops)).tx).tx = (ctx).tx;
    ((*(txrx_ops)).tx).tx_fast = (ctx).tx_fast;
    ((*(txrx_ops)).tx).tx_exception = (ctx).tx_exception;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Configure tx_vdev_id_chk_handler Feature Flag: %d and mode:%d for vdev_id:%d\0".as_ptr()) as *const u8), ((b"dp_vdev_register_tx_handler\0".as_ptr()) as *const u8), ((wlan_cfg_is_tx_per_pkt_vdev_id_check_enabled((*(soc)).wlan_cfg_ctx)) as i32), (*(vdev)).opmode, (((*(vdev)).vdev_id) as i32));
}

// source line 5249
unsafe extern "C" fn dp_vdev_register_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut osif_vdev: *mut ol_osif_vdev_t, mut txrx_ops: *mut ol_txrx_ops) -> *mut cdp_vdev {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
    }
    (*(vdev)).osif_vdev = osif_vdev;
    (*(vdev)).osif_rx = ((*(txrx_ops)).rx).rx;
    (*(vdev)).osif_rx_stack = ((*(txrx_ops)).rx).rx_stack;
    (*(vdev)).osif_rx_flush = ((*(txrx_ops)).rx).rx_flush;
    (*(vdev)).osif_gro_flush = ((*(txrx_ops)).rx).rx_gro_flush;
    (*(vdev)).osif_rsim_rx_decap = ((*(txrx_ops)).rx).rsim_rx_decap;
    (*(vdev)).osif_fisa_rx = ((*(txrx_ops)).rx).osif_fisa_rx;
    (*(vdev)).osif_fisa_flush = ((*(txrx_ops)).rx).osif_fisa_flush;
    (*(vdev)).osif_get_key = (*(txrx_ops)).get_key;
    dp_monitor_vdev_register_osif(vdev, txrx_ops);
    (*(vdev)).osif_tx_free_ext = ((*(txrx_ops)).tx).tx_free_ext;
    (*(vdev)).tx_comp = ((*(txrx_ops)).tx).tx_comp;
    (*(vdev)).stats_cb = ((*(txrx_ops)).rx).stats_rx;
    (*(vdev)).tx_classify_critical_pkt_cb = ((*(txrx_ops)).tx).tx_classify_critical_pkt_cb;
    (*(vdev)).me_convert = (*(txrx_ops)).me_convert;
    (*(vdev)).get_tsf_time = (*(txrx_ops)).get_tsf_time;
    (*(vdev)).vdev_del_notify = (*(txrx_ops)).vdev_del_notify;
    dp_vdev_register_rx_eapol(vdev, txrx_ops);
    dp_vdev_register_tx_handler(vdev, soc, txrx_ops);
    qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: DP Vdev Register success\0".as_ptr()) as *const u8), ((b"dp_vdev_register_wifi3\0".as_ptr()) as *const u8), soc);
    dp_cfg_event_record_vdev_evt(soc, (((15 as i32)) as u32), vdev);
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return ((vdev) as *mut cdp_vdev);
}

// source line 5300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_delete(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut arg: *mut core::ffi::c_void) {
    if (!((dp_peer::__bf_get_valid(((peer) as *const dp_peer))) != 0)) {
        return;
    }
    dp_peer_delete_wifi3(((soc) as *mut cdp_soc_t), (*((*(peer)).vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (0 as u32), (*(peer)).peer_type);
}

// source line 5394
unsafe extern "C" fn dp_mlo_get_num_link_peer(mut soc: *mut dp_soc, mut peer: *mut dp_peer) -> u8 {
    return (0 as u8);
}

// source line 5399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mlo_peer_delete(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut arg: *mut core::ffi::c_void) {
}

// source line 5403
unsafe extern "C" fn dp_mlo_link_peer_flush(mut soc: *mut dp_soc, mut peer: *mut dp_peer) {
}

// source line 5415
unsafe extern "C" fn dp_vdev_flush_peers(mut vdev_handle: *mut cdp_vdev, mut unmap_only: bool, mut mlo_peers_only: bool) {
    let mut vdev: *mut dp_vdev = ((vdev_handle) as *mut dp_vdev);
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut i: u32 = (0 as u32);
    if (!(unmap_only)) {
        if (!(mlo_peers_only)) {
            dp_vdev_iterate_peer_lock_safe(vdev, Some(dp_peer_delete), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((7 as i32)) as u32));
        } else {
            dp_vdev_iterate_peer_lock_safe(vdev, Some(dp_mlo_peer_delete), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((7 as i32)) as u32));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(soc)).max_peer_id))) { break '__kf_loop_1; }
            peer = __dp_peer_get_ref_by_id(soc, ((i) as u16), (((7 as i32)) as u32));
            if (!(!(peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*(peer)).vdev) != (vdev)) {
                dp_peer_unref_delete(peer, (((7 as i32)) as u32));
                continue '__kf_loop_1;
            }
            if (!(mlo_peers_only)) {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer: %pM is getting unmap\0".as_ptr()) as *const u8), ((b"dp_vdev_flush_peers\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
                dp_mlo_link_peer_flush(soc, peer);
                dp_rx_peer_unmap_handler(soc, ((i) as u16), (*(vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (0 as u8), (!((0 as u32))));
                if (!((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
                    qdf_atomic_set((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t), (1 as i32));
                }
            } else {
                if (((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null()))) || ((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer: %pM is getting unmap\0".as_ptr()) as *const u8), ((b"dp_vdev_flush_peers\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
                    if ((((dp_mlo_get_num_link_peer(soc, peer)) as i32)) == ((1 as i32))) {
                        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
                        continue '__kf_loop_1;
                    }
                    dp_mlo_link_peer_flush(soc, peer);
                    dp_rx_peer_unmap_handler(soc, ((i) as u16), (*(vdev)).vdev_id, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (0 as u8), (!((0 as u32))));
                    if (!((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
                        qdf_atomic_set((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t), (1 as i32));
                    }
                }
            }
            dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        }
    }
}

// source line 5534
unsafe extern "C" fn dp_txrx_reset_vdev_stats_id(mut soc: *mut cdp_soc_t, mut vdev_stats_id: u8) {
}

// source line 5546
unsafe extern "C" fn dp_vdev_detach_wifi3(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut cb_context: *mut core::ffi::c_void) -> u32 {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut peer: *mut dp_neighbour_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_neighbour_peer);
    let mut vap_self_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    ((((*(soc)).arch_ops).txrx_vdev_detach).unwrap_unchecked())(soc, vdev);
    pdev = (*(vdev)).pdev;
    vap_self_peer = dp_sta_vdev_self_peer_ref_n_get(soc, vdev, (((12 as i32)) as u32));
    if !(vap_self_peer).is_null() {
        qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_vdev_detach_wifi3\0".as_ptr()) as *const u8));
        if !((*(vap_self_peer)).self_ast_entry).is_null() {
            dp_peer_del_ast(soc, (*(vap_self_peer)).self_ast_entry);
            (*(vap_self_peer)).self_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
        }
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        dp_peer_delete_wifi3(((soc) as *mut cdp_soc_t), (*(vdev)).vdev_id, (((&raw mut ((*(vap_self_peer)).mac_addr).raw)) as *mut u8), (0 as u32), (((1 as i32)) as u32));
        dp_peer_unref_delete(vap_self_peer, (((12 as i32)) as u32));
    }
    if (!(hif_is_target_ready((((*(soc)).hif_handle) as *mut hif_softc)))) {
        dp_vdev_flush_peers(((vdev) as *mut cdp_vdev), ((0 as i32)) != 0, ((0 as i32)) != 0);
    } else {
        if ((hif_get_target_status((*(soc)).hif_handle)) == ((((1 as i32)) as u32))) {
            dp_vdev_flush_peers(((vdev) as *mut cdp_vdev), ((1 as i32)) != 0, ((0 as i32)) != 0);
        }
    }
    ((*(vdev)).delete).pending = (1 as i32);
    dp_rx_vdev_detach(vdev);
    dp_vdev_id_map_tbl_remove(soc, vdev);
    dp_monitor_neighbour_peer_list_remove(pdev, vdev, peer);
    dp_txrx_reset_vdev_stats_id(cdp_soc, (*(vdev)).vdev_stats_id);
    dp_tx_vdev_multipass_deinit(vdev);
    dp_tx_vdev_traffic_end_indication_detach(vdev);
    if !((*(vdev)).vdev_dp_ext_handle).is_null() {
        __qdf_mem_free((((*(vdev)).vdev_dp_ext_handle) as *mut core::ffi::c_void));
        (*(vdev)).vdev_dp_ext_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_ext_vdev);
    }
    ((*(vdev)).delete).callback = callback;
    ((*(vdev)).delete).context = cb_context;
    if (((*(vdev)).opmode) != ((((4 as i32)) as u32))) {
        dp_vdev_pdev_list_remove(soc, pdev, vdev);
    }
    { let __lp = ((&raw mut (*(pdev)).vdev_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    qdf_spin_lock_bh((((&raw mut (*(soc)).inactive_vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_vdev_detach_wifi3\0".as_ptr()) as *const u8));
    {
        ((*(vdev)).inactive_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        ((*(vdev)).inactive_list_elem).tqe_prev = (*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_last;
        (*((*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_last)) = vdev;
        (*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_last = (((&raw mut ((*(vdev)).inactive_list_elem).tqe_next)) as *mut *mut dp_vdev);
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).inactive_vdev_list_lock)) as *mut qdf_spinlock));
    dp_cfg_event_record_vdev_evt(soc, (((1 as i32)) as u32), vdev);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: detach vdev %pK id %d pending refs %d\0".as_ptr()) as *const u8), ((b"dp_vdev_detach_wifi3\0".as_ptr()) as *const u8), vdev, (((*(vdev)).vdev_id) as i32), qdf_atomic_read((((&raw mut (*(vdev)).ref_cnt)) as *mut atomic_t)));
    dp_vdev_unref_delete(soc, vdev, (((12 as i32)) as u32));
    return (0 as u32);
}

// source line 5645
#[inline(always)]
unsafe extern "C" fn is_dp_no_unmap_peer_reuse_allow(mut peer: *mut dp_peer) -> bool {
    if (((((*(peer)).peer_id) as i32)) == ((65535 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 5671
#[inline(always)]
unsafe extern "C" fn is_dp_peer_can_reuse(mut vdev: *mut dp_vdev, mut peer: *mut dp_peer, mut peer_mac_addr: *mut u8, mut peer_type: u32) -> bool {
    if (((((((((((dp_peer::__bf_get_bss_peer(((peer) as *const dp_peer))) as i32)) != 0) && ((((*(peer)).vdev) == (vdev))))) && ((((*(peer)).peer_type) == (peer_type))))) && ((((is_dp_no_unmap_peer_reuse_allow(peer)) as i32)) != 0))) && (((qdf_mem_cmp(((peer_mac_addr) as *const core::ffi::c_void), (((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 5702
#[inline(always)]
unsafe extern "C" fn dp_peer_can_reuse(mut vdev: *mut dp_vdev, mut peer_mac_addr: *mut u8, mut peer_type: u32) -> *mut dp_peer {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut soc: *mut dp_soc = (*((*(vdev)).pdev)).soc;
    qdf_spin_lock_bh((((&raw mut (*(soc)).inactive_peer_list_lock)) as *mut qdf_spinlock), ((b"dp_peer_can_reuse\0".as_ptr()) as *const u8));
    {
        peer = (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(peer)).inactive_list_elem).tqe_next; peer = __v; __v }; }
            if !(!(peer).is_null()) { break '__kf_loop_1; }
            if is_dp_peer_can_reuse(vdev, peer, peer_mac_addr, peer_type) {
                if ((dp_peer_get_ref(soc, peer, (((12 as i32)) as u32))) == ((0 as u32))) {
                    {
                        if ((((*(peer)).inactive_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer))) {
                            ((*(((*(peer)).inactive_list_elem).tqe_next)).inactive_list_elem).tqe_prev = ((*(peer)).inactive_list_elem).tqe_prev;
                        } else {
                            (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_last = ((*(peer)).inactive_list_elem).tqe_prev;
                        }
                        (*(((*(peer)).inactive_list_elem).tqe_prev)) = ((*(peer)).inactive_list_elem).tqe_next;
                        {
                            ((*(peer)).inactive_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
                        }
                        {
                            ((*(peer)).inactive_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_peer);
                        }
                    }
                    qdf_spin_unlock_bh((((&raw mut (*(soc)).inactive_peer_list_lock)) as *mut qdf_spinlock));
                    return peer;
                }
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).inactive_peer_list_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
}

// source line 5759
#[inline(always)]
unsafe extern "C" fn dp_peer_ast_handle_roam_del(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut peer_mac_addr: *mut u8) {
}

// source line 5783
#[inline(always)]
unsafe extern "C" fn dp_peer_hw_txrx_stats_init(mut soc: *mut dp_soc, mut txrx_peer: *mut dp_txrx_peer) {
    dp_txrx_peer::__bf_set_hw_txrx_stats_en(((txrx_peer) as *mut dp_txrx_peer), (0 as u8));
}

// source line 5790
unsafe extern "C" fn dp_txrx_peer_detach(mut soc: *mut dp_soc, mut peer: *mut dp_peer) -> u32 {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut params: cdp_txrx_peer_params_update = { let mut __init: cdp_txrx_peer_params_update = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if !((*(peer)).txrx_peer).is_null() {
        txrx_peer = (*(peer)).txrx_peer;
        (*(peer)).txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
        pdev = (*((*(txrx_peer)).vdev)).pdev;
        if (((((*((*(peer)).vdev)).opmode) != ((((3 as i32)) as u32)))) && ((!((dp_peer::__bf_get_bss_peer(((peer) as *const dp_peer))) != 0)))) {
            (params).vdev_id = (*((*(peer)).vdev)).vdev_id;
            (params).peer_mac = (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8);
            dp_wdi_event_handler((((301 as i32)) as u32), soc, (((((&raw mut (params))) as *mut cdp_txrx_peer_params_update)) as *mut core::ffi::c_void), (*(peer)).peer_id, ((1 as i32)).wrapping_neg(), (*(pdev)).pdev_id);
        }
        dp_peer_defrag_rx_tids_deinit(txrx_peer);
        dp_peer_delay_stats_ctx_dealloc(soc, txrx_peer);
        dp_peer_rx_bufq_resources_deinit(txrx_peer);
        dp_peer_jitter_stats_ctx_dealloc(pdev, txrx_peer);
        dp_peer_sawf_stats_ctx_free(soc, txrx_peer);
        wlan_minidump_remove(((txrx_peer) as *mut core::ffi::c_void), (2288u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((17 as i32)) as u32), ((b"dp_txrx_peer\0".as_ptr()) as *const u8));
        __qdf_mem_free(((txrx_peer) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 5832
#[inline(always)]
unsafe extern "C" fn dp_txrx_peer_calculate_stats_size(mut soc: *mut dp_soc, mut peer: *mut dp_peer) -> u8 {
    if (((((wlan_cfg_is_peer_link_stats_enabled((*(soc)).wlan_cfg_ctx)) as i32)) != 0) && ((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
        return (((5 as i32)) as u8);
    }
    return (((1 as i32)) as u8);
}

// source line 5842
unsafe extern "C" fn dp_txrx_peer_attach(mut soc: *mut dp_soc, mut peer: *mut dp_peer) -> u32 {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut params: cdp_txrx_peer_params_update = { let mut __init: cdp_txrx_peer_params_update = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut stats_arr_size: u8 = (0 as u8);
    stats_arr_size = dp_txrx_peer_calculate_stats_size(soc, peer);
    txrx_peer = ((__qdf_mem_malloc((((2288u64)).wrapping_add(((((stats_arr_size) as u64)).wrapping_mul((3840u64))))), ((b"dp_txrx_peer_attach\0".as_ptr()) as *const u8), (((5853 as i32)) as u32))) as *mut dp_txrx_peer);
    if (!(!(txrx_peer).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(txrx_peer)).peer_id = (((65535 as i32)) as u16);
    (*(txrx_peer)).vdev = (*(peer)).vdev;
    pdev = (*((*(peer)).vdev)).pdev;
    (*(txrx_peer)).stats_arr_size = stats_arr_size;
    qdf_mem_zero((((((((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset(((0 as i32)) as isize))) as *mut dp_peer_stats)) as *mut core::ffi::c_void), (((((((*(txrx_peer)).stats_arr_size) as u64)).wrapping_mul((3840u64)))) as u32));
    if (!((((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && ((!(!((*(peer)).mld_peer).is_null())))))) {
        dp_txrx_peer::__bf_set_is_mld_peer(((txrx_peer) as *mut dp_txrx_peer), (((1 as i32)) as u8));
    }
    dp_wds_ext_peer_init(txrx_peer);
    dp_peer_rx_bufq_resources_init(txrx_peer);
    dp_peer_hw_txrx_stats_init(soc, txrx_peer);
    if ((dp_peer_delay_stats_ctx_alloc(soc, txrx_peer)) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: peer delay_stats ctx alloc failed\0".as_ptr()) as *const u8), ((b"dp_txrx_peer_attach\0".as_ptr()) as *const u8));
    }
    if ((dp_peer_jitter_stats_ctx_alloc(pdev, txrx_peer)) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: peer jitter_stats ctx alloc failed\0".as_ptr()) as *const u8), ((b"dp_txrx_peer_attach\0".as_ptr()) as *const u8));
    }
    dp_set_peer_isolation(txrx_peer, ((0 as i32)) != 0);
    dp_peer_defrag_rx_tids_init(txrx_peer);
    if ((dp_peer_sawf_stats_ctx_alloc(soc, txrx_peer)) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: peer sawf stats alloc failed\0".as_ptr()) as *const u8), ((b"dp_txrx_peer_attach\0".as_ptr()) as *const u8));
    }
    dp_txrx_peer_attach_add(soc, peer, txrx_peer);
    if (((((*((*(peer)).vdev)).opmode) == ((((3 as i32)) as u32)))) || ((((dp_peer::__bf_get_bss_peer(((peer) as *const dp_peer))) as i32)) != 0)) {
        return (0 as u32);
    }
    (params).peer_mac = (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8);
    (params).vdev_id = (*((*(peer)).vdev)).vdev_id;
    (params).chip_id = dp_get_chip_id(soc);
    (params).pdev_id = (*((*((*(peer)).vdev)).pdev)).pdev_id;
    dp_wdi_event_handler((((299 as i32)) as u32), soc, (((((&raw mut (params))) as *mut cdp_txrx_peer_params_update)) as *mut core::ffi::c_void), (*(peer)).peer_id, ((1 as i32)).wrapping_neg(), (params).pdev_id);
    wlan_minidump_log(((txrx_peer) as *mut core::ffi::c_void), (2288u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((17 as i32)) as u32), ((b"dp_txrx_peer\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 5920
#[inline(always)]
unsafe extern "C" fn dp_txrx_peer_stats_clr(mut txrx_peer: *mut dp_txrx_peer) {
    if (!(!(txrx_peer).is_null())) {
        return;
    }
    (*(txrx_peer)).tx_failed = (0 as u32);
    ((*(txrx_peer)).comp_pkt).num = (0 as u64);
    ((*(txrx_peer)).comp_pkt).bytes = (0 as u64);
    ((*(txrx_peer)).to_stack).num = (0 as u64);
    ((*(txrx_peer)).to_stack).bytes = (0 as u64);
    qdf_mem_zero((((((((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset(((0 as i32)) as isize))) as *mut dp_peer_stats)) as *mut core::ffi::c_void), (((((((*(txrx_peer)).stats_arr_size) as u64)).wrapping_mul((3840u64)))) as u32));
    dp_peer_delay_stats_ctx_clr(txrx_peer);
    dp_peer_jitter_stats_ctx_clr(txrx_peer);
}

// source line 5946
#[inline(always)]
unsafe extern "C" fn dp_txrx_peer_reset_local_link_id(mut txrx_peer: *mut dp_txrx_peer) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(txrx_peer)).ll_band)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
        }
    }
}

// source line 5970
#[inline(always)]
unsafe extern "C" fn dp_peer_create_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac_addr: *mut u8, mut peer_type: u32) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut i: i32 = 0 as i32;
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut ast_type: u32 = 0 as u32;
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut peer_context_size: u64 = 0 as u64;
    '__lbl_fail: {
        soc = ((soc_hdl) as *mut dp_soc);
        ast_type = (((1 as i32)) as u32);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        if (!(!(peer_mac_addr).is_null())) {
            return (((16 as i32)) as u32);
        }
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return (((16 as i32)) as u32);
        }
        pdev = (*(vdev)).pdev;
        soc = (*(pdev)).soc;
        peer = dp_peer_can_reuse(vdev, peer_mac_addr, peer_type);
        if !(peer).is_null() {
            qdf_atomic_init((((&raw mut (*(peer)).is_default_route_set)) as *mut atomic_t));
            dp_peer_cleanup(vdev, peer);
            dp_peer_vdev_list_add(soc, vdev, peer);
            dp_peer_find_hash_add(soc, peer);
            if ((dp_peer_rx_tids_create(peer)) != ((0 as u32))) {
                qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: RX tid alloc fail for peer %pK (%pM)\0".as_ptr()) as *const u8), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
                dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
                return (((16 as i32)) as u32);
            }
            if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
                dp_mld_peer_init_link_peers_info(peer);
            }
            qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8));
            dp_peer_delete_ast_entries(soc, peer);
            qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
            if (((((*(vdev)).opmode) == ((((3 as i32)) as u32)))) && ((!((qdf_mem_cmp(((peer_mac_addr) as *const core::ffi::c_void), (((((((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                ast_type = (((2 as i32)) as u32);
            }
            dp_peer_add_ast(soc, peer, peer_mac_addr, ast_type, (0 as u32));
            dp_peer_unmap_track_cookie_init(soc, peer);
            dp_peer::__bf_set_valid(((peer) as *mut dp_peer), (((1 as i32)) as u16));
            dp_peer::__bf_set_is_tdls_peer(((peer) as *mut dp_peer), (0 as u16));
            dp_local_peer_id_alloc(pdev, peer);
            qdf_spinlock_create((((&raw mut (*(peer)).peer_info_lock)) as *mut qdf_spinlock), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8), (6031 as i32));
            dp_peer_3_link_tx_flow_info_init(peer);
            qdf_mem_zero((((((&raw mut (*(peer)).stats)) as *mut cdp_calibr_stats)) as *mut core::ffi::c_void), (((48u64)) as u32));
            if (!((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
                dp_monitor_peer_tx_capture_filter_check(pdev, peer);
                dp_monitor_peer_reset_stats(soc, peer);
            }
            if !((*(peer)).txrx_peer).is_null() {
                dp_peer_rx_bufq_resources_init((*(peer)).txrx_peer);
                dp_txrx_peer_stats_clr((*(peer)).txrx_peer);
                dp_set_peer_isolation((*(peer)).txrx_peer, ((0 as i32)) != 0);
                dp_wds_ext_peer_init((*(peer)).txrx_peer);
                dp_peer_hw_txrx_stats_init(soc, (*(peer)).txrx_peer);
                dp_txrx_peer_reset_local_link_id((*(peer)).txrx_peer);
            }
            dp_cfg_event_record_peer_evt(soc, (((3 as i32)) as u32), peer, vdev, (((1 as i32)) as u8));
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev %pK Reused peer %pK (%pM) vdev_ref_cnt %d peer_ref_cnt: %d\0".as_ptr()) as *const u8), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8), vdev, peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), qdf_atomic_read((((&raw mut (*(vdev)).ref_cnt)) as *mut atomic_t)), qdf_atomic_read((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t)));
            dp_peer_update_state(soc, peer, (((1 as i32)) as u32));
            dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
            return (0 as u32);
        } else {
            dp_peer_ast_handle_roam_del(soc, pdev, peer_mac_addr);
        }
        peer_context_size = ((((*(soc)).arch_ops).txrx_get_context_size).unwrap_unchecked())((((3 as i32)) as u32));
        if (peer_context_size) != 0 {
            peer = ((__qdf_mem_malloc(peer_context_size, ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8), (((6085 as i32)) as u32))) as *mut dp_peer);
        }
        wlan_minidump_log(((peer) as *mut core::ffi::c_void), (504u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((23 as i32)) as u32), ((b"dp_peer\0".as_ptr()) as *const u8));
        if (!(!(peer).is_null())) {
            dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
            return (((16 as i32)) as u32);
        }
        qdf_mem_zero(((peer) as *mut core::ffi::c_void), (((504u64)) as u32));
        (*(peer)).vdev = vdev;
        (*(peer)).peer_id = (((65535 as i32)) as u16);
        (*(peer)).ast_idx = (((65535 as i32)) as u16);
        qdf_mem_copy((((((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (*(peer)).peer_type = peer_type;
        if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
            if ((dp_txrx_peer_attach(soc, peer)) != ((0 as u32))) {
                break '__lbl_fail;
            }
            dp_mld_peer_init_link_peers_info(peer);
        }
        if ((dp_monitor_peer_attach(soc, peer)) != ((0 as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: peer monitor ctx alloc failed\0".as_ptr()) as *const u8), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8));
        }
        {
            (*((((&raw mut (*(peer)).ast_entry_list)) as *mut __anon_rec_9b1582fa70c3))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
            (*((((&raw mut (*(peer)).ast_entry_list)) as *mut __anon_rec_9b1582fa70c3))).tqh_last = (((&raw mut (*((((&raw mut (*(peer)).ast_entry_list)) as *mut __anon_rec_9b1582fa70c3))).tqh_first)) as *mut *mut dp_ast_entry);
        }
        dp_vdev_get_ref(soc, vdev, (((17 as i32)) as u32));
        if (((((*(vdev)).opmode) == ((((3 as i32)) as u32)))) && ((!((qdf_mem_cmp(((peer_mac_addr) as *const core::ffi::c_void), (((((((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
            ast_type = (((2 as i32)) as u32);
        }
        qdf_spinlock_create((((&raw mut (*(peer)).peer_state_lock)) as *mut qdf_spinlock), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8), (6130 as i32));
        dp_peer_add_ast(soc, peer, peer_mac_addr, ast_type, (0 as u32));
        qdf_spinlock_create((((&raw mut (*(peer)).peer_info_lock)) as *mut qdf_spinlock), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8), (6132 as i32));
        dp_peer_3_link_tx_flow_info_init(peer);
        dp_peer_reset_flowq_map(peer);
        qdf_atomic_init((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((31 as i32)))) { break '__kf_loop_1; }
                qdf_atomic_init((((((((&raw mut (*(peer)).mod_refs)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t));
            }
        }
        qdf_atomic_inc((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t));
        qdf_atomic_inc((((((((&raw mut (*(peer)).mod_refs)) as *mut atomic_t)).wrapping_offset(((12 as i32)) as isize))) as *mut atomic_t));
        dp_peer_vdev_list_add(soc, vdev, peer);
        dp_peer_find_hash_add(soc, peer);
        (*(peer)).state = (((1 as i32)) as u32);
        dp_cfg_event_record_peer_evt(soc, (((3 as i32)) as u32), peer, vdev, (0 as u8));
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev %pK created peer %pK (%pM) vdev_ref_cnt %d peer_ref_cnt: %d\0".as_ptr()) as *const u8), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8), vdev, peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), qdf_atomic_read((((&raw mut (*(vdev)).ref_cnt)) as *mut atomic_t)), qdf_atomic_read((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t)));
        if ((((qdf_mem_cmp((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32)))) && ((((((3 as i32)) as u32)) != ((*(vdev)).opmode)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev bss_peer!!\0".as_ptr()) as *const u8), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8));
            dp_peer::__bf_set_bss_peer(((peer) as *mut dp_peer), (((1 as i32)) as u16));
            if !((*(peer)).txrx_peer).is_null() {
                dp_txrx_peer::__bf_set_bss_peer((((*(peer)).txrx_peer) as *mut dp_txrx_peer), (((1 as i32)) as u16));
            }
        }
        if (((((((3 as i32)) as u32)) == ((*(vdev)).opmode))) && (((qdf_mem_cmp((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))))) {
            dp_peer::__bf_set_sta_self_peer(((peer) as *mut dp_peer), (((1 as i32)) as u16));
        }
        if ((dp_peer_rx_tids_create(peer)) != ((0 as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: RX tid alloc fail for peer %pK (%pM)\0".as_ptr()) as *const u8), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
            break '__lbl_fail;
        }
        dp_peer_unmap_track_cookie_init(soc, peer);
        dp_peer::__bf_set_valid(((peer) as *mut dp_peer), (((1 as i32)) as u16));
        dp_local_peer_id_alloc(pdev, peer);
        qdf_mem_zero((((((&raw mut (*(peer)).stats)) as *mut cdp_calibr_stats)) as *mut core::ffi::c_void), (((48u64)) as u32));
        if ((dp_peer_sawf_ctx_alloc(soc, peer)) != ((0 as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: peer sawf context alloc failed\0".as_ptr()) as *const u8), ((b"dp_peer_create_wifi3\0".as_ptr()) as *const u8));
        }
        dp_peer_update_state(soc, peer, (((1 as i32)) as u32));
        dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
        return (0 as u32);
    } // label: fail
    __qdf_mem_free(((peer) as *mut core::ffi::c_void));
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 6206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_legacy_setup(mut soc: *mut dp_soc, mut peer: *mut dp_peer) -> u32 {
    if !((*(peer)).txrx_peer).is_null() {
        return (0 as u32);
    }
    if ((dp_txrx_peer_attach(soc, peer)) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer txrx ctx alloc failed\0".as_ptr()) as *const u8), ((b"dp_peer_legacy_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6222
unsafe extern "C" fn dp_mld_peer_change_vdev(mut soc: *mut dp_soc, mut mld_peer: *mut dp_peer, mut new_vdev_id: u8) -> u32 {
    let mut prev_vdev: *mut dp_vdev = (*(mld_peer)).vdev;
    dp_vdev_unref_delete(soc, (*(mld_peer)).vdev, (((17 as i32)) as u32));
    (*(mld_peer)).vdev = dp_vdev_get_ref_by_id(soc, new_vdev_id, (((17 as i32)) as u32));
    (*((*(mld_peer)).txrx_peer)).vdev = (*(mld_peer)).vdev;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Change vdev for ML peer %pM old vdev %pK id %d new vdev %pK id %d\0".as_ptr()) as *const u8), ((b"dp_mld_peer_change_vdev\0".as_ptr()) as *const u8), (((&raw mut ((*(mld_peer)).mac_addr).raw)) as *mut u8), prev_vdev, (((*(prev_vdev)).vdev_id) as i32), (*(mld_peer)).vdev, ((new_vdev_id) as i32));
    dp_cfg_event_record_mlo_setup_vdev_update_evt(soc, mld_peer, prev_vdev, (*(mld_peer)).vdev);
    return (0 as u32);
}

// source line 6252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_mlo_setup(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut vdev_id: u8, mut setup_info: *mut cdp_peer_setup_info) -> u32 {
    let mut mld_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut params: cdp_txrx_peer_params_update = { let mut __init: cdp_txrx_peer_params_update = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if (((!(!(setup_info).is_null()))) || ((!(!((*(setup_info)).mld_peer_mac).is_null())))) {
        if (((*((*(peer)).vdev)).opmode) == ((((3 as i32)) as u32))) {
            let mut params: cdp_txrx_peer_params_update = { let mut __init: cdp_txrx_peer_params_update = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
            (params).chip_id = dp_get_chip_id(soc);
            (params).pdev_id = (*((*((*(peer)).vdev)).pdev)).pdev_id;
            (params).vdev_id = (*((*(peer)).vdev)).vdev_id;
            dp_wdi_event_handler((((304 as i32)) as u32), soc, (((((&raw mut (params))) as *mut cdp_txrx_peer_params_update)) as *mut core::ffi::c_void), (*(peer)).peer_id, ((1 as i32)).wrapping_neg(), (params).pdev_id);
        }
        return (0 as u32);
    }
    dp_cfg_event_record_peer_setup_evt(soc, (((9 as i32)) as u32), peer, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev), vdev_id, setup_info);
    if (cdp_peer_setup_info::__bf_get_is_first_link(((setup_info) as *const cdp_peer_setup_info))) != 0 {
        dp_peer_create_wifi3(((soc) as *mut cdp_soc_t), vdev_id, (*(setup_info)).mld_peer_mac, (((2 as i32)) as u32));
    }
    if (((((*((*(peer)).vdev)).opmode) == ((((3 as i32)) as u32)))) && ((((cdp_peer_setup_info::__bf_get_is_primary_link(((setup_info) as *const cdp_peer_setup_info))) as i32)) != 0)) {
        let mut params: cdp_txrx_peer_params_update = { let mut __init: cdp_txrx_peer_params_update = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        (params).chip_id = dp_get_chip_id(soc);
        (params).pdev_id = (*((*((*(peer)).vdev)).pdev)).pdev_id;
        (params).vdev_id = (*((*(peer)).vdev)).vdev_id;
        dp_wdi_event_handler((((304 as i32)) as u32), soc, (((((&raw mut (params))) as *mut cdp_txrx_peer_params_update)) as *mut core::ffi::c_void), (*(peer)).peer_id, ((1 as i32)).wrapping_neg(), (params).pdev_id);
    }
    dp_peer::__bf_set_first_link(((peer) as *mut dp_peer), cdp_peer_setup_info::__bf_get_is_first_link(((setup_info) as *const cdp_peer_setup_info)));
    dp_peer::__bf_set_primary_link(((peer) as *mut dp_peer), cdp_peer_setup_info::__bf_get_is_primary_link(((setup_info) as *const cdp_peer_setup_info)));
    mld_peer = dp_mld_peer_find_hash_find(soc, (*(setup_info)).mld_peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer %pK MAC %pM mld peer %pK MAC %pM first_link %d, primary_link %d\0".as_ptr()) as *const u8), ((b"dp_peer_mlo_setup\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), mld_peer, (*(setup_info)).mld_peer_mac, ((dp_peer::__bf_get_first_link(((peer) as *const dp_peer))) as i32), ((dp_peer::__bf_get_primary_link(((peer) as *const dp_peer))) as i32));
    if !(mld_peer).is_null() {
        if (cdp_peer_setup_info::__bf_get_is_first_link(((setup_info) as *const cdp_peer_setup_info))) != 0 {
            (*(mld_peer)).rx_tid = (*(peer)).rx_tid;
            qdf_atomic_set((((&raw mut (*(mld_peer)).is_default_route_set)) as *mut atomic_t), (1 as i32));
        } else {
            dp_peer_rx_tids_destroy(peer);
            (*(peer)).rx_tid = (*(mld_peer)).rx_tid;
        }
        if (((((cdp_peer_setup_info::__bf_get_is_primary_link(((setup_info) as *const cdp_peer_setup_info))) as i32)) != 0) && ((!((cdp_peer_setup_info::__bf_get_is_first_link(((setup_info) as *const cdp_peer_setup_info))) != 0)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Primary link is not the first link. vdev: %pK vdev_id %d vdev_ref_cnt %d\0".as_ptr()) as *const u8), ((b"dp_peer_mlo_setup\0".as_ptr()) as *const u8), (*(mld_peer)).vdev, ((vdev_id) as i32), qdf_atomic_read((((&raw mut (*((*(mld_peer)).vdev)).ref_cnt)) as *mut atomic_t)));
            if (((*((*(peer)).vdev)).opmode) != ((((3 as i32)) as u32))) {
                (params).old_vdev_id = (*((*(mld_peer)).vdev)).vdev_id;
                (params).old_pdev_id = (*((*((*(mld_peer)).vdev)).pdev)).pdev_id;
                (params).old_chip_id = dp_get_chip_id((*((*((*(mld_peer)).vdev)).pdev)).soc);
                dp_mld_peer_change_vdev(soc, mld_peer, vdev_id);
                (params).vdev_id = (*((*(peer)).vdev)).vdev_id;
                (params).peer_mac = (((&raw mut ((*(mld_peer)).mac_addr).raw)) as *mut u8);
                (params).chip_id = dp_get_chip_id(soc);
                (params).pdev_id = (*((*((*(peer)).vdev)).pdev)).pdev_id;
                dp_wdi_event_handler((((302 as i32)) as u32), soc, (((((&raw mut (params))) as *mut cdp_txrx_peer_params_update)) as *mut core::ffi::c_void), (*(peer)).peer_id, ((1 as i32)).wrapping_neg(), (params).pdev_id);
            } else {
                dp_mld_peer_change_vdev(soc, mld_peer, vdev_id);
            }
        }
        dp_link_peer_add_mld_peer(peer, mld_peer);
        dp_mld_peer_add_link_peer(mld_peer, peer, (*(setup_info)).is_bridge_peer);
        dp_txrx_peer::__bf_set_is_mld_peer((((*(mld_peer)).txrx_peer) as *mut dp_txrx_peer), (((1 as i32)) as u8));
        dp_peer_unref_delete(mld_peer, (((7 as i32)) as u32));
    } else {
        (*(peer)).mld_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mld peer %pM not found!\0".as_ptr()) as *const u8), ((b"dp_peer_mlo_setup\0".as_ptr()) as *const u8), (*(setup_info)).mld_peer_mac);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6393
unsafe extern "C" fn dp_mlo_peer_authorize(mut soc: *mut dp_soc, mut peer: *mut dp_peer) {
    let mut i: i32 = 0 as i32;
    let mut link_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut mld_peer: *mut dp_peer = (*(peer)).mld_peer;
    let mut link_peers_info: dp_mld_link_peers = core::mem::zeroed::<dp_mld_link_peers>();
    if (!(!(mld_peer).is_null())) {
        return;
    }
    dp_get_link_peers_ref_from_mld_peer(soc, mld_peer, (((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((7 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((link_peers_info).num_links) as i32)))) { break '__kf_loop_1; }
            link_peer = (*((((&raw mut (link_peers_info).link_peers)) as *mut *mut dp_peer)).wrapping_offset((i) as isize));
            if (!((dp_peer::__bf_get_authorize(((link_peer) as *const dp_peer))) != 0)) {
                dp_release_link_peers_ref((((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((7 as i32)) as u32));
                dp_peer::__bf_set_authorize(((mld_peer) as *mut dp_peer), (0 as u16));
                return;
            }
        }
    }
    dp_peer::__bf_set_authorize(((mld_peer) as *mut dp_peer), (((1 as i32)) as u16));
    dp_release_link_peers_ref((((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((7 as i32)) as u32));
}

// source line 6440
unsafe extern "C" fn dp_peer_setup_wifi3_wrapper(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut setup_info: *mut cdp_peer_setup_info) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    return ((((*(soc)).arch_ops).txrx_peer_setup).unwrap_unchecked())(soc_hdl, vdev_id, peer_mac, setup_info);
}

// source line 6458
unsafe extern "C" fn dp_cp_peer_del_resp_handler(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut mac_addr: *mut u8) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut ast_entry: *mut dp_ast_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    let mut cb: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)> = (Option::<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)>::None);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (*(soc)).ast_offload_support {
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock), ((b"dp_cp_peer_del_resp_handler\0".as_ptr()) as *const u8));
    ast_entry = dp_peer_ast_hash_find_by_vdevid(soc, mac_addr, vdev_id);
    if (((((!(!(ast_entry).is_null()))) || ((!((*(ast_entry)).delete_in_progress))))) || ((((((*(ast_entry)).peer_id) as i32)) != ((65535 as i32))))) {
        qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
        return (((16 as i32)) as u32);
    }
    if (*(ast_entry)).is_mapped {
        (*((*(soc)).ast_table).wrapping_offset(((*(ast_entry)).ast_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry);
    }
    {
        if core::hint::likely(!(soc).is_null()) {
            { let __lp = ((&raw mut (((*(soc)).stats).ast).deleted)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    dp_peer_ast_hash_remove(soc, ast_entry);
    cb = (*(ast_entry)).callback;
    cookie = (*(ast_entry)).cookie;
    (*(ast_entry)).callback = (Option::<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, *mut cdp_soc, *mut core::ffi::c_void, u32)>::None);
    (*(ast_entry)).cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    { let __lp = ((&raw mut (*(soc)).num_ast_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(soc)).ast_lock)) as *mut qdf_spinlock));
    if (cb).is_some() {
        ((cb).unwrap_unchecked())((*(soc)).ctrl_psoc, dp_soc_to_cdp_soc(soc), cookie, (0 as u32));
    }
    __qdf_mem_free(((ast_entry) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 6602
unsafe extern "C" fn dp_get_sec_type(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut sec_idx: u8) -> i32 {
    let mut sec_type: i32 = (0 as i32);
    let mut peer: *mut dp_peer = dp_peer_get_tgt_peer_hash_find(((soc) as *mut dp_soc), peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Peer is NULL!\0".as_ptr()) as *const u8), ((b"dp_get_sec_type\0".as_ptr()) as *const u8), ((soc) as *mut dp_soc));
        return sec_type;
    }
    if (!(!((*(peer)).txrx_peer).is_null())) {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        __qdf_trace_noop((((129 as i32)) as u32), ((b"%pK: txrx peer is NULL!\0".as_ptr()) as *const u8), soc);
        return sec_type;
    }
    sec_type = ((((*((((&raw mut (*((*(peer)).txrx_peer)).security)) as *mut __anon_rec_d8e238ae8c7e)).wrapping_offset((sec_idx) as isize))).sec_type) as i32);
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return sec_type;
}

// source line 6638
unsafe extern "C" fn dp_peer_authorize(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut authorize: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut peer: *mut dp_peer = dp_peer_get_tgt_peer_hash_find(soc, peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((137 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), soc);
        status = (((16 as i32)) as u32);
    } else {
        dp_peer::__bf_set_authorize(((peer) as *mut dp_peer), (((if (authorize) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
        if !((*(peer)).txrx_peer).is_null() {
            dp_txrx_peer::__bf_set_authorize((((*(peer)).txrx_peer) as *mut dp_txrx_peer), ((dp_peer::__bf_get_authorize(((peer) as *const dp_peer))) as u8));
        }
        if (!((dp_peer::__bf_get_authorize(((peer) as *const dp_peer))) != 0)) {
            dp_peer_flush_frags(soc_hdl, vdev_id, peer_mac);
        }
        dp_mlo_peer_authorize(soc, peer);
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    }
    return status;
}

// source line 6674
unsafe extern "C" fn dp_peer_get_authorize(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8) -> bool {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut authorize: bool = ((0 as i32)) != 0;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut mld_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((3 as i32)) as u32);
}
 };
    peer = dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((137 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), soc);
        return authorize;
    }
    if (((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())) {
        mld_peer = (*(peer)).mld_peer;
        if !(mld_peer).is_null() {
            authorize = (dp_peer::__bf_get_authorize(((mld_peer) as *const dp_peer))) != 0;
        } else {
            authorize = (dp_peer::__bf_get_authorize(((peer) as *const dp_peer))) != 0;
        }
    } else {
        authorize = (dp_peer::__bf_get_authorize(((peer) as *const dp_peer))) != 0;
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return authorize;
}

// source line 6708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vdev_unref_delete(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut mod_id: u32) {
    let mut vdev_delete_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    let mut vdev_delete_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vdev_del_notify: Option<unsafe extern "C" fn(*mut ol_osif_vdev_t, *mut cdp_vdev)> = (Option::<unsafe extern "C" fn(*mut ol_osif_vdev_t, *mut cdp_vdev)>::None);
    let mut vdev_del_noitfy_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vdev_id: u8 = 0 as u8;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut tmp_vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut found: u8 = 0 as u8;
    '__lbl_free_vdev: {
        vdev_delete_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
        vdev_delete_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        vdev_del_notify = (Option::<unsafe extern "C" fn(*mut ol_osif_vdev_t, *mut cdp_vdev)>::None);
        vdev_del_noitfy_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        vdev_id = (*(vdev)).vdev_id;
        pdev = (*(vdev)).pdev;
        tmp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        found = (0 as u8);
        {
            if (!(((qdf_atomic_dec_return((((((((&raw mut (*(vdev)).mod_refs)) as *mut atomic_t)).wrapping_offset((mod_id) as isize))) as *mut atomic_t))) >= ((0 as i32))))) {
            }
        }
        if (!((qdf_atomic_dec_and_test((((&raw mut (*(vdev)).ref_cnt)) as *mut atomic_t))) != 0)) {
            return;
        }
        {
            if (!((((*(vdev)).delete).pending) != 0)) {
            }
        }
        vdev_delete_cb = ((*(vdev)).delete).callback;
        vdev_delete_context = ((*(vdev)).delete).context;
        vdev_del_notify = (*(vdev)).vdev_del_notify;
        vdev_del_noitfy_ctx = (((*(vdev)).osif_vdev) as *mut core::ffi::c_void);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: deleting vdev object %pK (%pM)%s\0".as_ptr()) as *const u8), ((b"dp_vdev_unref_delete\0".as_ptr()) as *const u8), vdev, (((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8), (if (vdev_del_notify).is_some() { ((b" with del_notify\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
        if (((((4 as i32)) as u32)) == ((*(vdev)).opmode)) {
            dp_monitor_vdev_delete(soc, vdev);
            break '__lbl_free_vdev;
        }
        dp_tx_flow_pool_unmap_handler(pdev, vdev_id, (0 as u8), vdev_id);
        dp_tx_vdev_detach(vdev);
        dp_monitor_vdev_detach(vdev);
    } // label: free_vdev
    qdf_spinlock_destroy((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
    qdf_spin_lock_bh((((&raw mut (*(soc)).inactive_vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_vdev_unref_delete\0".as_ptr()) as *const u8));
    {
        tmp_vdev = (*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_vdev = ((*(tmp_vdev)).inactive_list_elem).tqe_next; tmp_vdev = __v; __v }; }
            if !(!(tmp_vdev).is_null()) { break '__kf_loop_1; }
            if ((tmp_vdev) == (vdev)) {
                found = (((1 as i32)) as u8);
                break '__kf_loop_1;
            }
        }
    }
    if (found) != 0 {
        if ((((*(vdev)).inactive_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev))) {
            ((*(((*(vdev)).inactive_list_elem).tqe_next)).inactive_list_elem).tqe_prev = ((*(vdev)).inactive_list_elem).tqe_prev;
        } else {
            (*((((&raw mut (*(soc)).inactive_vdev_list)) as *mut __anon_rec_d3b58500abdc))).tqh_last = ((*(vdev)).inactive_list_elem).tqe_prev;
        }
        (*(((*(vdev)).inactive_list_elem).tqe_prev)) = ((*(vdev)).inactive_list_elem).tqe_next;
        {
            ((*(vdev)).inactive_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        }
        {
            ((*(vdev)).inactive_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_vdev);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).inactive_vdev_list_lock)) as *mut qdf_spinlock));
    dp_cfg_event_record_vdev_evt(soc, (((2 as i32)) as u32), vdev);
    wlan_minidump_remove(((vdev) as *mut core::ffi::c_void), (5384u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((22 as i32)) as u32), ((b"dp_vdev\0".as_ptr()) as *const u8));
    if (vdev_del_notify).is_some() {
        ((vdev_del_notify).unwrap_unchecked())(((vdev_del_noitfy_ctx) as *mut ol_osif_vdev_t), ((vdev) as *mut cdp_vdev));
    }
    __qdf_mem_free(((vdev) as *mut core::ffi::c_void));
    vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    if (vdev_delete_cb).is_some() {
        ((vdev_delete_cb).unwrap_unchecked())(vdev_delete_context);
    }
}

// source line 6787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_unref_delete(mut peer: *mut dp_peer, mut mod_id: u32) {
    let mut vdev: *mut dp_vdev = (*(peer)).vdev;
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut peer_id: u16 = 0 as u16;
    let mut tmp_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut found: bool = ((0 as i32)) != 0;
    if ((mod_id) > ((((2 as i32)) as u32))) {
        if (!(((qdf_atomic_dec_return((((((((&raw mut (*(peer)).mod_refs)) as *mut atomic_t)).wrapping_offset((mod_id) as isize))) as *mut atomic_t))) >= ((0 as i32))))) {
        }
    }
    if (qdf_atomic_dec_and_test((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t))) != 0 {
        peer_id = (*(peer)).peer_id;
        {
            if (!(((((peer_id) as i32)) == ((65535 as i32))))) {
            }
        }
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Deleting peer %pK (%pM)\0".as_ptr()) as *const u8), ((b"dp_peer_unref_delete\0".as_ptr()) as *const u8), peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
        dp_peer_sawf_ctx_free(soc, peer);
        wlan_minidump_remove(((peer) as *mut core::ffi::c_void), (504u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((23 as i32)) as u32), ((b"dp_peer\0".as_ptr()) as *const u8));
        qdf_spin_lock_bh((((&raw mut (*(soc)).inactive_peer_list_lock)) as *mut qdf_spinlock), ((b"dp_peer_unref_delete\0".as_ptr()) as *const u8));
        {
            tmp_peer = (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_first;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(tmp_peer)).inactive_list_elem).tqe_next; tmp_peer = __v; __v }; }
                if !(!(tmp_peer).is_null()) { break '__kf_loop_1; }
                if ((tmp_peer) == (peer)) {
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        if found {
            if ((((*(peer)).inactive_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer))) {
                ((*(((*(peer)).inactive_list_elem).tqe_next)).inactive_list_elem).tqe_prev = ((*(peer)).inactive_list_elem).tqe_prev;
            } else {
                (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_last = ((*(peer)).inactive_list_elem).tqe_prev;
            }
            (*(((*(peer)).inactive_list_elem).tqe_prev)) = ((*(peer)).inactive_list_elem).tqe_next;
            {
                ((*(peer)).inactive_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
            }
            {
                ((*(peer)).inactive_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_peer);
            }
        }
        qdf_spin_unlock_bh((((&raw mut (*(soc)).inactive_peer_list_lock)) as *mut qdf_spinlock));
        {
            if (!((((*((((&raw mut (*(peer)).ast_entry_list)) as *mut __anon_rec_9b1582fa70c3))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry))))) {
                dp_print_ast_stats(soc);
                {
                    if (!((((*((((&raw mut (*(peer)).ast_entry_list)) as *mut __anon_rec_9b1582fa70c3))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ast_entry))))) {
                    }
                }
            }
        }
        dp_peer_update_state(soc, peer, (((5 as i32)) as u32));
        dp_peer_cleanup(vdev, peer);
        dp_monitor_peer_detach(soc, peer);
        qdf_spinlock_destroy((((&raw mut (*(peer)).peer_state_lock)) as *mut qdf_spinlock));
        dp_txrx_peer_detach(soc, peer);
        dp_cfg_event_record_peer_evt(soc, (((5 as i32)) as u32), peer, vdev, (0 as u8));
        __qdf_mem_free(((peer) as *mut core::ffi::c_void));
        qdf_trace_msg((((129 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Deleted peer. Unref vdev %pK, vdev_ref_cnt %d\0".as_ptr()) as *const u8), ((b"dp_peer_unref_delete\0".as_ptr()) as *const u8), vdev, qdf_atomic_read((((&raw mut (*(vdev)).ref_cnt)) as *mut atomic_t)));
        dp_vdev_unref_delete(soc, vdev, (((17 as i32)) as u32));
    }
}

// source line 6865
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_peer_unref_delete(mut handle: *mut core::ffi::c_void, mut mod_id: u32) {
    dp_peer_unref_delete(((handle) as *mut dp_peer), mod_id);
}

// source line 7088
unsafe extern "C" fn dp_peer_delete_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut bitmap: u32, mut peer_type: u32) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = peer_type;
}
 };
    peer = dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Invalid peer\n\0".as_ptr()) as *const u8), ((b"dp_peer_delete_wifi3\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((dp_peer::__bf_get_valid(((peer) as *const dp_peer))) != 0)) {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer: %pM\0".as_ptr()) as *const u8), ((b"dp_peer_delete_wifi3\0".as_ptr()) as *const u8), peer_mac);
        return (((6 as i32)) as u32);
    }
    vdev = (*(peer)).vdev;
    if (!(!(vdev).is_null())) {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    dp_peer::__bf_set_valid(((peer) as *mut dp_peer), (0 as u16));
    dp_cfg_event_record_peer_evt(soc, (((4 as i32)) as u32), peer, vdev, (0 as u8));
    qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: peer %pK (%pM) pending-refs %d\0".as_ptr()) as *const u8), ((b"dp_peer_delete_wifi3\0".as_ptr()) as *const u8), soc, peer, (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), qdf_atomic_read((((&raw mut (*(peer)).ref_cnt)) as *mut atomic_t)));
    dp_peer_rx_reo_shared_qaddr_delete(soc, peer);
    dp_local_peer_id_free((*((*(peer)).vdev)).pdev, peer);
    dp_clear_peer_internal(soc, peer);
    qdf_spinlock_destroy((((&raw mut (*(peer)).peer_info_lock)) as *mut qdf_spinlock));
    dp_peer_3_link_tx_flow_info_deinit(peer);
    dp_peer_multipass_list_remove(peer);
    dp_peer_find_hash_remove(soc, peer);
    dp_peer_vdev_list_remove(soc, vdev, peer);
    dp_peer_mlo_delete(peer);
    dp_peer_unmap_track_update(soc, peer);
    qdf_spin_lock_bh((((&raw mut (*(soc)).inactive_peer_list_lock)) as *mut qdf_spinlock), ((b"dp_peer_delete_wifi3\0".as_ptr()) as *const u8));
    {
        ((*(peer)).inactive_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        ((*(peer)).inactive_list_elem).tqe_prev = (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_last;
        (*((*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_last)) = peer;
        (*((((&raw mut (*(soc)).inactive_peer_list)) as *mut __anon_rec_d3b5851154e6))).tqh_last = (((&raw mut ((*(peer)).inactive_list_elem).tqe_next)) as *mut *mut dp_peer);
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).inactive_peer_list_lock)) as *mut qdf_spinlock));
    dp_peer_unref_delete(peer, (((12 as i32)) as u32));
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 7199
unsafe extern "C" fn dp_get_vdev_mac_addr_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8) -> *mut u8 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    let mut mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    mac = (((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8);
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return mac;
}

// source line 7224
unsafe extern "C" fn dp_vdev_set_wds(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut val: u32) -> i32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (16 as i32);
    }
    (*(vdev)).wds_enabled = (val) != 0;
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as i32);
}

// source line 7241
unsafe extern "C" fn dp_get_opmode(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8) -> i32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    let mut opmode: i32 = 0 as i32;
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev for id %d is NULL\0".as_ptr()) as *const u8), ((b"dp_get_opmode\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    opmode = (((*(vdev)).opmode) as i32);
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return opmode;
}

// source line 7268
unsafe extern "C" fn dp_get_os_rx_handles_from_vdev_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut stack_fn_p: *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>, mut osif_vdev_p: *mut *mut ol_osif_vdev_t) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if core::hint::unlikely((!(!(vdev).is_null()))) {
        (*(stack_fn_p)) = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>::None);
        (*(osif_vdev_p)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_osif_vdev_t);
        return;
    }
    (*(stack_fn_p)) = (*(vdev)).osif_rx_stack;
    (*(osif_vdev_p)) = (*(vdev)).osif_vdev;
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
}

// source line 7294
unsafe extern "C" fn dp_get_ctrl_pdev_from_vdev_wifi3(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8) -> *mut cdp_cfg {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    if (!(!(vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_cfg);
    }
    pdev = (*(vdev)).pdev;
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (if !(pdev).is_null() { (((*(pdev)).wlan_cfg_ctx) as *mut cdp_cfg) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_cfg) });
}

// source line 7311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_tx_pending(mut pdev_handle: *mut cdp_pdev) -> i32 {
    let mut pdev: *mut dp_pdev = ((pdev_handle) as *mut dp_pdev);
    return qdf_atomic_read((((&raw mut (*(pdev)).num_tx_outstanding)) as *mut atomic_t));
}

// source line 7326
unsafe extern "C" fn dp_get_peer_mac_from_peer_id(mut soc: *mut cdp_soc_t, mut peer_id: u32, mut peer_mac: *mut u8) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    if ((!(soc).is_null()) && (!(peer_mac).is_null())) {
        peer = dp_peer_get_ref_by_id(((soc) as *mut dp_soc), ((peer_id) as u16), (((7 as i32)) as u32));
        if !(peer).is_null() {
            qdf_mem_copy(((peer_mac) as *mut core::ffi::c_void), (((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            dp_peer_unref_delete(peer, (((7 as i32)) as u32));
            return (0 as u32);
        }
    }
    return (((16 as i32)) as u32);
}

// source line 7388
unsafe extern "C" fn dp_vdev_set_hlos_tid_override(mut vdev: *mut dp_vdev, mut val: u32) {
    qdf_trace_msg((((137 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: val %d\0".as_ptr()) as *const u8), ((b"dp_vdev_set_hlos_tid_override\0".as_ptr()) as *const u8), (*((*(vdev)).pdev)).soc, val);
    if (val) != 0 {
        { let __lp = ((&raw mut (*(vdev)).skip_sw_tid_classification)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(vdev)).skip_sw_tid_classification)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u8))); *__lp = __nv; __nv };
    }
}

// source line 7406
unsafe extern "C" fn dp_vdev_get_hlos_tid_override(mut vdev_hdl: *mut cdp_vdev) -> u8 {
    let mut vdev: *mut dp_vdev = ((vdev_hdl) as *mut dp_vdev);
    return (((!((!(((((((*(vdev)).skip_sw_tid_classification) as i32)) & ((2 as i32)))) != 0))))) as u8);
}

// source line 7489
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_check_pdev_exists(mut soc: *mut dp_soc, mut data: *mut dp_pdev) -> bool {
    let mut pdev_count: u8 = 0 as u8;
    {
        pdev_count = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pdev_count; let __nv = (__old).wrapping_add(1); pdev_count = __nv; __old }; }
            if !(((((pdev_count) as i32)) < ((1 as i32)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((pdev_count) as isize))).is_null()) && ((((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((pdev_count) as isize))) == (data)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 7501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_aggregate_vdev_stats(mut vdev: *mut dp_vdev, mut vdev_stats: *mut cdp_vdev_stats, mut xmit_type: u32) {
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).pdev).is_null())))) {
        return;
    }
    dp_update_vdev_ingress_stats(vdev);
    dp_copy_vdev_stats_to_tgt_buf(vdev_stats, (((&raw mut (*(vdev)).stats)) as *mut dp_vdev_stats), xmit_type);
    dp_vdev_iterate_peer(vdev, Some(dp_update_vdev_stats), ((vdev_stats) as *mut core::ffi::c_void), (((8 as i32)) as u32));
    dp_update_vdev_rate_stats(vdev_stats, (((&raw mut (*(vdev)).stats)) as *mut dp_vdev_stats));
}

// source line 7524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_aggregate_pdev_stats(mut pdev: *mut dp_pdev) {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut vdev_stats: *mut cdp_vdev_stats = ((qdf_mem_malloc_atomic_fl((4616u64), ((b"dp_aggregate_pdev_stats\0".as_ptr()) as *const u8), (((7529 as i32)) as u32))) as *mut cdp_vdev_stats);
    if (!(!(vdev_stats).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: DP alloc failure - unable to get alloc vdev stats\0".as_ptr()) as *const u8), ((b"dp_aggregate_pdev_stats\0".as_ptr()) as *const u8), (*(pdev)).soc);
        return;
    }
    soc = (*(pdev)).soc;
    qdf_mem_zero((((((&raw mut ((*(pdev)).stats).tx)) as *mut cdp_tx_stats)) as *mut core::ffi::c_void), (((2232u64)) as u32));
    qdf_mem_zero((((((&raw mut ((*(pdev)).stats).rx)) as *mut cdp_rx_stats)) as *mut core::ffi::c_void), (((1792u64)) as u32));
    qdf_mem_zero((((((&raw mut ((*(pdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)) as *mut core::ffi::c_void), (((480u64)) as u32));
    qdf_mem_zero((((((&raw mut ((*(pdev)).stats).rx_i)) as *mut cdp_rx_ingress_stats)) as *mut core::ffi::c_void), (((48u64)) as u32));
    if dp_monitor_is_enable_mcopy_mode(pdev) {
        dp_monitor_invalid_peer_update_pdev_stats(soc, pdev);
    }
    qdf_spin_lock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_aggregate_pdev_stats\0".as_ptr()) as *const u8));
    {
        vdev = (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_vdev = ((*(vdev)).vdev_list_elem).tqe_next; vdev = __v; __v }; }
            if !(!(vdev).is_null()) { break '__kf_loop_1; }
            dp_aggregate_vdev_stats(vdev, vdev_stats, (((2 as i32)) as u32));
            dp_update_pdev_stats(pdev, vdev_stats);
            dp_update_pdev_ingress_stats(pdev, vdev);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((vdev_stats) as *mut core::ffi::c_void));
}

// source line 7570
unsafe extern "C" fn dp_vdev_getstats(mut vdev_handle: *mut cdp_vdev, mut stats: *mut cdp_dev_stats) -> u32 {
    let mut vdev: *mut dp_vdev = ((vdev_handle) as *mut dp_vdev);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut vdev_stats: *mut cdp_vdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev_stats);
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    pdev = (*(vdev)).pdev;
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    soc = (*(pdev)).soc;
    vdev_stats = ((qdf_mem_malloc_atomic_fl((4616u64), ((b"dp_vdev_getstats\0".as_ptr()) as *const u8), (((7587 as i32)) as u32))) as *mut cdp_vdev_stats);
    if (!(!(vdev_stats).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: DP alloc failure - unable to get alloc vdev stats\0".as_ptr()) as *const u8), ((b"dp_vdev_getstats\0".as_ptr()) as *const u8), soc);
        return (((16 as i32)) as u32);
    }
    dp_aggregate_vdev_stats(vdev, vdev_stats, (0 as u32));
    (*(stats)).tx_packets = (((((*(vdev_stats)).tx).comp_pkt).num) as u32);
    (*(stats)).tx_bytes = (((*(vdev_stats)).tx).comp_pkt).bytes;
    (*(stats)).tx_errors = ((*(vdev_stats)).tx).tx_failed;
    (*(stats)).tx_dropped = ((((((((((((((((*(vdev_stats)).tx_i).dropped).dropped_pkt).num).wrapping_add(((((*(vdev_stats)).tx_i).sg).dropped_host).num))).wrapping_add((((((*(vdev_stats)).tx_i).mcast_en).dropped_map_error) as u64)))).wrapping_add((((((*(vdev_stats)).tx_i).mcast_en).dropped_self_mac) as u64)))).wrapping_add((((((*(vdev_stats)).tx_i).mcast_en).dropped_send_fail) as u64)))).wrapping_add(((((*(vdev_stats)).tx).nawds_mcast_drop) as u64)))) as u32);
    if (!(wlan_cfg_get_vdev_stats_hw_offload_config((*(soc)).wlan_cfg_ctx))) {
        (*(stats)).rx_packets = (((((*(vdev_stats)).rx).to_stack).num) as u32);
        (*(stats)).rx_bytes = (((*(vdev_stats)).rx).to_stack).bytes;
    } else {
        (*(stats)).rx_packets = (((((((((*(vdev_stats)).rx_i).reo_rcvd_pkt).num).wrapping_add((((*(vdev_stats)).rx_i).null_q_desc_pkt).num))).wrapping_add((((*(vdev_stats)).rx_i).routed_eapol_pkt).num))) as u32);
        (*(stats)).rx_bytes = (((((((*(vdev_stats)).rx_i).reo_rcvd_pkt).bytes).wrapping_add((((*(vdev_stats)).rx_i).null_q_desc_pkt).bytes))).wrapping_add((((*(vdev_stats)).rx_i).routed_eapol_pkt).bytes));
    }
    (*(stats)).rx_errors = (((((((((((((((*(vdev_stats)).rx).err).mic_err).wrapping_add((((*(vdev_stats)).rx).err).decrypt_err))).wrapping_add((((*(vdev_stats)).rx).err).fcserr))).wrapping_add((((*(vdev_stats)).rx).err).pn_err))).wrapping_add((((*(vdev_stats)).rx).err).oor_err))).wrapping_add((((*(vdev_stats)).rx).err).jump_2k_err))).wrapping_add((((*(vdev_stats)).rx).err).rxdma_wifi_parse_err));
    (*(stats)).rx_dropped = (((((((((((((((((*(vdev_stats)).rx).mec_drop).num).wrapping_add(((((*(vdev_stats)).rx).multipass_rx_pkt_drop) as u64)))).wrapping_add(((((*(vdev_stats)).rx).peer_unauth_rx_pkt_drop) as u64)))).wrapping_add(((((*(vdev_stats)).rx).policy_check_drop) as u64)))).wrapping_add(((((*(vdev_stats)).rx).nawds_mcast_drop) as u64)))).wrapping_add(((((*(vdev_stats)).rx).mcast_3addr_drop) as u64)))).wrapping_add((((*(vdev_stats)).rx).ppeds_drop).num))) as u32);
    __qdf_mem_free(((vdev_stats) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 7648
unsafe extern "C" fn dp_pdev_getstats(mut pdev_handle: *mut cdp_pdev, mut stats: *mut cdp_dev_stats) {
    let mut pdev: *mut dp_pdev = ((pdev_handle) as *mut dp_pdev);
    dp_aggregate_pdev_stats(pdev);
    (*(stats)).tx_packets = ((((((*(pdev)).stats).tx).comp_pkt).num) as u32);
    (*(stats)).tx_bytes = ((((*(pdev)).stats).tx).comp_pkt).bytes;
    (*(stats)).tx_errors = (((*(pdev)).stats).tx).tx_failed;
    (*(stats)).tx_dropped = (((((((((((((((((((*(pdev)).stats).tx_i).dropped).dropped_pkt).num).wrapping_add((((((*(pdev)).stats).tx_i).sg).dropped_host).num))).wrapping_add(((((((*(pdev)).stats).tx_i).mcast_en).dropped_map_error) as u64)))).wrapping_add(((((((*(pdev)).stats).tx_i).mcast_en).dropped_self_mac) as u64)))).wrapping_add(((((((*(pdev)).stats).tx_i).mcast_en).dropped_send_fail) as u64)))).wrapping_add((((((*(pdev)).stats).tx).nawds_mcast_drop) as u64)))).wrapping_add(((((*(pdev)).stats).tso_stats).dropped_host).num))) as u32);
    if (!(wlan_cfg_get_vdev_stats_hw_offload_config((*((*(pdev)).soc)).wlan_cfg_ctx))) {
        (*(stats)).rx_packets = ((((((*(pdev)).stats).rx).to_stack).num) as u32);
        (*(stats)).rx_bytes = ((((*(pdev)).stats).rx).to_stack).bytes;
    } else {
        (*(stats)).rx_packets = ((((((((((*(pdev)).stats).rx_i).reo_rcvd_pkt).num).wrapping_add(((((*(pdev)).stats).rx_i).null_q_desc_pkt).num))).wrapping_add(((((*(pdev)).stats).rx_i).routed_eapol_pkt).num))) as u32);
        (*(stats)).rx_bytes = ((((((((*(pdev)).stats).rx_i).reo_rcvd_pkt).bytes).wrapping_add(((((*(pdev)).stats).rx_i).null_q_desc_pkt).bytes))).wrapping_add(((((*(pdev)).stats).rx_i).routed_eapol_pkt).bytes));
    }
    (*(stats)).rx_errors = (((((((((((((((((((*(pdev)).stats).err).ip_csum_err).wrapping_add((((*(pdev)).stats).err).tcp_udp_csum_err))).wrapping_add(((((*(pdev)).stats).rx).err).mic_err))).wrapping_add(((((*(pdev)).stats).rx).err).decrypt_err))).wrapping_add(((((*(pdev)).stats).rx).err).fcserr))).wrapping_add(((((*(pdev)).stats).rx).err).pn_err))).wrapping_add(((((*(pdev)).stats).rx).err).oor_err))).wrapping_add(((((*(pdev)).stats).rx).err).jump_2k_err))).wrapping_add(((((*(pdev)).stats).rx).err).rxdma_wifi_parse_err));
    (*(stats)).rx_dropped = (((((((((((((((((((((((((((((((*(pdev)).stats).dropped).msdu_not_done).wrapping_add((((*(pdev)).stats).dropped).mec))).wrapping_add((((*(pdev)).stats).dropped).mesh_filter))).wrapping_add((((*(pdev)).stats).dropped).wifi_parse))).wrapping_add((((*(pdev)).stats).dropped).mon_rx_drop))).wrapping_add((((*(pdev)).stats).dropped).mon_radiotap_update_err))) as u64)).wrapping_add(((((*(pdev)).stats).rx).mec_drop).num))).wrapping_add(((((*(pdev)).stats).rx).ppeds_drop).num))).wrapping_add((((((*(pdev)).stats).rx).multipass_rx_pkt_drop) as u64)))).wrapping_add((((((*(pdev)).stats).rx).peer_unauth_rx_pkt_drop) as u64)))).wrapping_add((((((*(pdev)).stats).rx).policy_check_drop) as u64)))).wrapping_add((((((*(pdev)).stats).rx).nawds_mcast_drop) as u64)))).wrapping_add((((((*(pdev)).stats).rx).mcast_3addr_drop) as u64)))) as u32);
}

// source line 7712
unsafe extern "C" fn dp_get_device_stats(mut soc_hdl: *mut cdp_soc_t, mut id: u8, mut stats: *mut cdp_dev_stats, mut r#type: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    match ((((r#type) as i32)) as i128) {
        1 => '__kf_sw_1: {
            vdev = dp_vdev_get_ref_by_id(soc, id, (((7 as i32)) as u32));
            if !(vdev).is_null() {
                status = dp_vdev_getstats(((vdev) as *mut cdp_vdev), stats);
                dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
            }
            return status;
        },
        2 => '__kf_sw_1: {
            {
                let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, id);
                if !(pdev).is_null() {
                    dp_pdev_getstats(((pdev) as *mut cdp_pdev), stats);
                    return (0 as u32);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"apstats cannot be updated for this input type %d\0".as_ptr()) as *const u8), ((r#type) as i32));
            break '__kf_sw_1;
        },
    }
    return (((16 as i32)) as u32);
}

// source line 7754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_srng_get_str_from_hal_ring_type(mut ring_type: u32) -> *const u8 {
    match ((ring_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"Reo_dst\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"Reo_exception\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"Reo_cmd\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"Reo_reinject\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"Reo_status\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"wbm2sw_release\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"tcl_data\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"tcl_cmd_credit\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"tcl_status\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"sw2wbm_release\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"Rxdma_buf\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"Rxdma_dst\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"Rxdma_monitor_buf\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"Rxdma_monitor_desc\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"Rxdma_monitor_status\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"Rxdma_monitor_destination\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"WBM_hw_idle_link\0".as_ptr()) as *const u8);
        },
        22 => '__kf_sw_1: {
            return ((b"PPE2TCL\0".as_ptr()) as *const u8);
        },
        21 => '__kf_sw_1: {
            return ((b"REO2PPE\0".as_ptr()) as *const u8);
        },
        25 => '__kf_sw_1: {
            return ((b"tx_monitor_destination\0".as_ptr()) as *const u8);
        },
        24 => '__kf_sw_1: {
            return ((b"tx_monitor_buf\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ring type: %u\0".as_ptr()) as *const u8), ((b"dp_srng_get_str_from_hal_ring_type\0".as_ptr()) as *const u8), ring_type);
            break '__kf_sw_1;
        },
    }
    return ((b"Invalid\0".as_ptr()) as *const u8);
}

// source line 7806
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_napi_stats(mut soc: *mut dp_soc) {
    hif_print_napi_stats((*(soc)).hif_handle);
}

// source line 7820
#[inline(always)]
unsafe extern "C" fn dp_txrx_host_peer_stats_clr(mut soc: *mut dp_soc, mut peer: *mut dp_peer, mut arg: *mut core::ffi::c_void) {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut tgt_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_stats_intf: cdp_interface_peer_stats = { let mut __init: cdp_interface_peer_stats = core::mem::zeroed();
__init };
    (peer_stats_intf).rx_avg_snr = (((255 as i32)) as u32);
    qdf_mem_zero((((((&raw mut (*(peer)).stats)) as *mut cdp_calibr_stats)) as *mut core::ffi::c_void), (((48u64)) as u32));
    dp_monitor_peer_reset_stats(soc, peer);
    if dp_peer_is_primary_link_peer(peer) {
        tgt_peer = dp_get_tgt_peer_from_peer(peer);
        if !(tgt_peer).is_null() {
            qdf_mem_zero((((((&raw mut (*(tgt_peer)).stats)) as *mut cdp_calibr_stats)) as *mut core::ffi::c_void), (((48u64)) as u32));
            txrx_peer = (*(tgt_peer)).txrx_peer;
            dp_txrx_peer_stats_clr(txrx_peer);
        }
    }
}

// source line 7871
#[inline(always)]
unsafe extern "C" fn dp_srng_clear_ring_usage_wm_stats(mut soc: *mut dp_soc) {
}

// source line 7889
unsafe extern "C" fn dp_clear_tx_ppeds_stats(mut soc: *mut dp_soc) {
}

// source line 7893
unsafe extern "C" fn dp_ppeds_clear_ring_util_stats(mut soc: *mut dp_soc) {
}

// source line 7906
#[inline(always)]
unsafe extern "C" fn dp_txrx_host_stats_clr(mut vdev: *mut dp_vdev, mut soc: *mut dp_soc) -> u32 {
    let mut var_vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).pdev).is_null())))) {
        return (((16 as i32)) as u32);
    }
    if (wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0 {
        if ((*(((*(soc)).cdp_soc).ol_ops)).nss_stats_clr).is_some() {
            (((*(((*(soc)).cdp_soc).ol_ops)).nss_stats_clr).unwrap_unchecked())((*(soc)).ctrl_psoc, (*(vdev)).vdev_id);
        }
    }
    dp_vdev_stats_hw_offload_target_clear(soc, (*((*(vdev)).pdev)).pdev_id, (((((1 as i32)) << (((((*(vdev)).vdev_id) as i32)) as u32))) as u64));
    qdf_mem_zero((((((&raw mut (*((*(vdev)).pdev)).stats)) as *mut cdp_pdev_stats)) as *mut core::ffi::c_void), (((81128u64)) as u32));
    qdf_mem_zero((((((&raw mut (*((*((*(vdev)).pdev)).soc)).stats)) as *mut dp_soc_stats)) as *mut core::ffi::c_void), (((3184u64)) as u32));
    dp_clear_tx_ppeds_stats(soc);
    dp_ppeds_clear_ring_util_stats(soc);
    hif_clear_napi_stats((*((*((*(vdev)).pdev)).soc)).hif_handle);
    {
        var_vdev = (*((((&raw mut (*((*(vdev)).pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_vdev = ((*(var_vdev)).vdev_list_elem).tqe_next; var_vdev = __v; __v }; }
            if !(!(var_vdev).is_null()) { break '__kf_loop_1; }
            qdf_mem_zero((((((&raw mut (*(var_vdev)).stats)) as *mut dp_vdev_stats)) as *mut core::ffi::c_void), (((4616u64)) as u32));
            dp_vdev_iterate_peer(var_vdev, Some(dp_txrx_host_peer_stats_clr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((8 as i32)) as u32));
        }
    }
    dp_srng_clear_ring_usage_wm_stats(soc);
    return (0 as u32);
}

// source line 7959
#[inline(always)]
unsafe extern "C" fn dp_get_peer_calibr_stats(mut peer: *mut dp_peer, mut peer_stats: *mut cdp_peer_stats) {
    let mut tgt_peer: *mut dp_peer = dp_get_tgt_peer_from_peer(peer);
    if (!(!(tgt_peer).is_null())) {
        return;
    }
    ((*(peer_stats)).tx).last_per = (((*(tgt_peer)).stats).tx).last_per;
    ((*(peer_stats)).tx).tx_bytes_success_last = (((*(tgt_peer)).stats).tx).tx_bytes_success_last;
    ((*(peer_stats)).tx).tx_data_success_last = (((*(tgt_peer)).stats).tx).tx_data_success_last;
    ((*(peer_stats)).tx).tx_byte_rate = (((*(tgt_peer)).stats).tx).tx_byte_rate;
    ((*(peer_stats)).tx).tx_data_rate = (((*(tgt_peer)).stats).tx).tx_data_rate;
    ((*(peer_stats)).tx).tx_data_ucast_last = (((*(tgt_peer)).stats).tx).tx_data_ucast_last;
    ((*(peer_stats)).tx).tx_data_ucast_rate = (((*(tgt_peer)).stats).tx).tx_data_ucast_rate;
    ((*(peer_stats)).tx).inactive_time = (((*(tgt_peer)).stats).tx).inactive_time;
    ((*(peer_stats)).rx).rx_bytes_success_last = (((*(tgt_peer)).stats).rx).rx_bytes_success_last;
    ((*(peer_stats)).rx).rx_data_success_last = (((*(tgt_peer)).stats).rx).rx_data_success_last;
    ((*(peer_stats)).rx).rx_byte_rate = (((*(tgt_peer)).stats).rx).rx_byte_rate;
    ((*(peer_stats)).rx).rx_data_rate = (((*(tgt_peer)).stats).rx).rx_data_rate;
}

// source line 8120
#[inline(always)]
unsafe extern "C" fn dp_get_peer_basic_stats(mut peer: *mut dp_peer, mut peer_stats: *mut cdp_peer_stats) {
    let mut txrx_peer: *mut dp_txrx_peer = dp_get_txrx_peer(peer);
    if (!(!(txrx_peer).is_null())) {
        return;
    }
    { let __lp = ((&raw mut (((*(peer_stats)).tx).comp_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).comp_pkt).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(peer_stats)).tx).comp_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).comp_pkt).bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(peer_stats)).tx).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(txrx_peer)).tx_failed); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(peer_stats)).rx).to_stack).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).to_stack).num); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(peer_stats)).rx).to_stack).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(txrx_peer)).to_stack).bytes); *__lp = __nv; __nv };
}

// source line 8138
#[inline(always)]
unsafe extern "C" fn dp_get_peer_per_pkt_stats(mut peer: *mut dp_peer, mut peer_stats: *mut cdp_peer_stats) {
    let mut i: u8 = 0 as u8;
    let mut index: u8 = 0 as u8;
    let mut link_peers_info: dp_mld_link_peers = core::mem::zeroed::<dp_mld_link_peers>();
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut per_pkt_stats: *mut dp_peer_per_pkt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_per_pkt_stats);
    let mut soc: *mut dp_soc = (*((*((*(peer)).vdev)).pdev)).soc;
    txrx_peer = dp_get_txrx_peer(peer);
    if (!(!(txrx_peer).is_null())) {
        return;
    }
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        dp_get_link_peers_ref_from_mld_peer(soc, peer, (((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((8 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((link_peers_info).num_links) as i32)))) { break '__kf_loop_1; }
                if ((((i) as i32)) > ((((*(txrx_peer)).stats_arr_size) as i32))) {
                    break '__kf_loop_1;
                }
                per_pkt_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((i) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
                {
                    {
                        let mut i: u8 = 0 as u8;
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).ucast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).ucast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).ucast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).ucast).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).mcast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).mcast).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).bcast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).bcast).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).nawds_mcast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).nawds_mcast).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).nawds_mcast_drop); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).ofdma)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).ofdma); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).non_amsdu_cnt); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).amsdu_cnt); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).mpdu_retries); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).total_mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).total_mpdu_retries); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).failed_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).failed_retry_count); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).inval_link_id_pkt_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).inval_link_id_pkt_cnt); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).retry_count); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).total_msdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).total_msdu_retries); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).multiple_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).multiple_retry_count); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_success_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success_twt).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_success_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success_twt).bytes); *__lp = __nv; __nv };
                        ((*(peer_stats)).tx).last_tx_ts = ((*(per_pkt_stats)).tx).last_tx_ts;
                        { let __lp = ((&raw mut ((*(peer_stats)).tx).release_src_not_tqm)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).release_src_not_tqm); *__lp = __nv; __nv };
                        {
                            i = (0 as u8);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((62 as i32)))) { break '__kf_loop_2; }
                                { let __lp = ((((((&raw mut ((*(peer_stats)).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                        {
                            i = (0 as u8);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_3; }
                                { let __lp = ((((((&raw mut ((*(peer_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                        {
                            i = (0 as u8);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_4; }
                                { let __lp = ((((((&raw mut ((*(peer_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).multicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).multicast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).multicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).multicast).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).rx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).rx_success).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).rx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).rx_success).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).bcast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).bcast).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).unicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).unicast).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).unicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).unicast).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).raw).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).raw).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).raw).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).raw).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).rx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).nawds_mcast_drop); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).rx).mcast_3addr_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).mcast_3addr_drop); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).mec_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).mec_drop).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).mec_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).mec_drop).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).ppeds_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).ppeds_drop).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).ppeds_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).ppeds_drop).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*(peer_stats)).rx).intra_bss).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).pkts).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*(peer_stats)).rx).intra_bss).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).pkts).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*(peer_stats)).rx).intra_bss).fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).fail).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*(peer_stats)).rx).intra_bss).fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).fail).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).intra_bss).mdns_no_fwd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).intra_bss).mdns_no_fwd); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).err).mic_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).mic_err); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).err).decrypt_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).decrypt_err); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).err).fcserr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).fcserr); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).err).pn_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).pn_err); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).err).oor_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).oor_err); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).err).jump_2k_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).jump_2k_err); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).err).rxdma_wifi_parse_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).rxdma_wifi_parse_err); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).rx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).non_amsdu_cnt); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).rx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).amsdu_cnt); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).rx).rx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).rx_retries); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).rx).multipass_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).multipass_rx_pkt_drop); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).rx).peer_unauth_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).peer_unauth_rx_pkt_drop); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*(peer_stats)).rx).policy_check_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).policy_check_drop); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).to_stack_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).to_stack_twt).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).to_stack_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).to_stack_twt).bytes); *__lp = __nv; __nv };
                        ((*(peer_stats)).rx).last_rx_ts = ((*(per_pkt_stats)).rx).last_rx_ts;
                        { let __lp = ((&raw mut ((*(peer_stats)).rx).inval_link_id_pkt_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).inval_link_id_pkt_cnt); *__lp = __nv; __nv };
                        {
                            i = (0 as u8);
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_5; }
                                { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (((*(peer_stats)).rx).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (((*(peer_stats)).rx).rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                            }
                        }
                        {
                            i = (0 as u8);
                            let mut __kf_first_6: bool = true;
                            '__kf_loop_6: loop {
                                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_6; }
                                { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                            }
                        }
                    }
                    {
                        { let __lp = ((&raw mut ((((*(peer_stats)).tx).dropped).fw_rem).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem) as u64)); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*(peer_stats)).tx).dropped).fw_rem).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_rem_notx)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_notx); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*(peer_stats)).tx).dropped).fw_rem_tx).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_tx) as u64)); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*(peer_stats)).tx).dropped).fw_rem_tx).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_tx_bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).age_out)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).age_out); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_reason1)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason1); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_reason2)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason2); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_reason3)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason3); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_rem_queue_disable)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_queue_disable); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_rem_no_match)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_no_match); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).drop_threshold)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).drop_threshold); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).drop_link_desc_na)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).drop_link_desc_na); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).invalid_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).invalid_drop); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).mcast_vdev_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).mcast_vdev_drop); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).invalid_rr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).invalid_rr); *__lp = __nv; __nv };
                    }
                }
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: MLO get stats from peer %d link_id %d\0".as_ptr()) as *const u8), ((b"dp_get_peer_per_pkt_stats\0".as_ptr()) as *const u8), (((*(txrx_peer)).peer_id) as i32), ((i) as i32));
            }
        }
        dp_release_link_peers_ref((((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((8 as i32)) as u32));
    } else {
        index = dp_get_peer_link_id(peer);
        per_pkt_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((index) as isize))).per_pkt_stats)) as *mut dp_peer_per_pkt_stats);
        {
            {
                let mut i: u8 = 0 as u8;
                { let __lp = ((&raw mut (((*(peer_stats)).tx).ucast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).ucast).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).ucast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).ucast).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).mcast).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).mcast).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).bcast).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).bcast).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).nawds_mcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).nawds_mcast).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).nawds_mcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).nawds_mcast).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).nawds_mcast_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).ofdma)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).ofdma); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).non_amsdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).amsdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).mpdu_retries); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).total_mpdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).total_mpdu_retries); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).failed_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).failed_retry_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).inval_link_id_pkt_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).inval_link_id_pkt_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).retry_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).total_msdu_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).total_msdu_retries); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).tx).multiple_retry_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).multiple_retry_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_success_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success_twt).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_success_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).tx).tx_success_twt).bytes); *__lp = __nv; __nv };
                ((*(peer_stats)).tx).last_tx_ts = ((*(per_pkt_stats)).tx).last_tx_ts;
                { let __lp = ((&raw mut ((*(peer_stats)).tx).release_src_not_tqm)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).tx).release_src_not_tqm); *__lp = __nv; __nv };
                {
                    i = (0 as u8);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((62 as i32)))) { break '__kf_loop_7; }
                        { let __lp = ((((((&raw mut ((*(peer_stats)).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).no_ack_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_8; }
                        { let __lp = ((((((&raw mut ((*(peer_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).eapol_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((7 as i32)))) { break '__kf_loop_9; }
                        { let __lp = ((((((&raw mut ((*(peer_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(per_pkt_stats)).tx).rekey_tx_comp_failures)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                { let __lp = ((&raw mut (((*(peer_stats)).rx).multicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).multicast).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).multicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).multicast).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).rx_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).rx_success).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).rx_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).rx_success).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).bcast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).bcast).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).bcast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).bcast).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).unicast).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).unicast).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).unicast).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).unicast).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).raw).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).raw).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).raw).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).raw).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).rx).nawds_mcast_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).nawds_mcast_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).rx).mcast_3addr_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).mcast_3addr_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).mec_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).mec_drop).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).mec_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).mec_drop).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).ppeds_drop).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).ppeds_drop).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).ppeds_drop).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).ppeds_drop).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(peer_stats)).rx).intra_bss).pkts).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).pkts).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(peer_stats)).rx).intra_bss).pkts).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).pkts).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(peer_stats)).rx).intra_bss).fail).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).fail).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(peer_stats)).rx).intra_bss).fail).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).rx).intra_bss).fail).bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).intra_bss).mdns_no_fwd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).intra_bss).mdns_no_fwd); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).err).mic_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).mic_err); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).err).decrypt_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).decrypt_err); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).err).fcserr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).fcserr); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).err).pn_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).pn_err); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).err).oor_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).oor_err); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).err).jump_2k_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).jump_2k_err); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).err).rxdma_wifi_parse_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).err).rxdma_wifi_parse_err); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).rx).non_amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).non_amsdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).rx).amsdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).amsdu_cnt); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).rx).rx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).rx_retries); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).rx).multipass_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).multipass_rx_pkt_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).rx).peer_unauth_rx_pkt_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).peer_unauth_rx_pkt_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(peer_stats)).rx).policy_check_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).policy_check_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).to_stack_twt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).to_stack_twt).num); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).rx).to_stack_twt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(per_pkt_stats)).rx).to_stack_twt).bytes); *__lp = __nv; __nv };
                ((*(peer_stats)).rx).last_rx_ts = ((*(per_pkt_stats)).rx).last_rx_ts;
                { let __lp = ((&raw mut ((*(peer_stats)).rx).inval_link_id_pkt_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(per_pkt_stats)).rx).inval_link_id_pkt_cnt); *__lp = __nv; __nv };
                {
                    i = (0 as u8);
                    let mut __kf_first_10: bool = true;
                    '__kf_loop_10: loop {
                        if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_10; }
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).rcvd).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (((*(peer_stats)).rx).rcvd).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rcvd_reo)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_11: bool = true;
                    '__kf_loop_11: loop {
                        if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_11; }
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).num); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(per_pkt_stats)).rx).rx_lmac)) as *mut cdp_pkt_info)).wrapping_offset((i) as isize))).bytes); *__lp = __nv; __nv };
                    }
                }
            }
            {
                { let __lp = ((&raw mut ((((*(peer_stats)).tx).dropped).fw_rem).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem) as u64)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(peer_stats)).tx).dropped).fw_rem).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_rem_notx)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_notx); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(peer_stats)).tx).dropped).fw_rem_tx).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_tx) as u64)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((((*(peer_stats)).tx).dropped).fw_rem_tx).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_tx_bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).age_out)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).age_out); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_reason1)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason1); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_reason2)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason2); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_reason3)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_reason3); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_rem_queue_disable)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_queue_disable); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).fw_rem_no_match)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).fw_rem_no_match); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).drop_threshold)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).drop_threshold); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).drop_link_desc_na)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).drop_link_desc_na); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).invalid_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).invalid_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).mcast_vdev_drop)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).mcast_vdev_drop); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (((*(peer_stats)).tx).dropped).invalid_rr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(per_pkt_stats)).tx).tqm_rr_counter).res).invalid_rr); *__lp = __nv; __nv };
            }
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: get stats from peer %d link_id %d\0".as_ptr()) as *const u8), ((b"dp_get_peer_per_pkt_stats\0".as_ptr()) as *const u8), (((*(txrx_peer)).peer_id) as i32), ((index) as i32));
        qdf_mem_copy((((((&raw mut (*(peer_stats)).mac_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
}

// source line 8178
#[inline(always)]
unsafe extern "C" fn dp_get_peer_extd_stats(mut peer: *mut dp_peer, mut peer_stats: *mut cdp_peer_stats) {
    let mut i: u8 = 0 as u8;
    let mut index: u8 = 0 as u8;
    let mut link_peers_info: dp_mld_link_peers = core::mem::zeroed::<dp_mld_link_peers>();
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut extd_stats: *mut dp_peer_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer_extd_stats);
    let mut soc: *mut dp_soc = (*((*((*(peer)).vdev)).pdev)).soc;
    txrx_peer = dp_get_txrx_peer(peer);
    if core::hint::unlikely((!(!(txrx_peer).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txrx_peer NULL for peer MAC: %pM\0".as_ptr()) as *const u8), ((b"dp_get_peer_extd_stats\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        dp_get_link_peers_ref_from_mld_peer(soc, peer, (((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((8 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((link_peers_info).num_links) as i32)))) { break '__kf_loop_1; }
                if ((((i) as i32)) > ((((*(txrx_peer)).stats_arr_size) as i32))) {
                    break '__kf_loop_1;
                }
                extd_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((i) as isize))).extd_stats)) as *mut dp_peer_extd_stats);
                {
                    let mut i: u8 = 0 as u8;
                    let mut pream_type: u8 = 0 as u8;
                    let mut mu_type: u8 = 0 as u8;
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).stbc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).stbc); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).ldpc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).ldpc); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).retries); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).ampdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).non_ampdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).num_ppdu_cookie_valid)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).num_ppdu_cookie_valid); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).tx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_ppdus); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).tx_mpdus_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_mpdus_success); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).tx_mpdus_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_mpdus_tried); *__lp = __nv; __nv };
                    ((*(peer_stats)).tx).tx_rate = ((*(extd_stats)).tx).tx_rate;
                    ((*(peer_stats)).tx).last_tx_rate = ((*(extd_stats)).tx).last_tx_rate;
                    ((*(peer_stats)).tx).last_tx_rate_mcs = ((*(extd_stats)).tx).last_tx_rate_mcs;
                    ((*(peer_stats)).tx).mcast_last_tx_rate = ((*(extd_stats)).tx).mcast_last_tx_rate;
                    ((*(peer_stats)).tx).mcast_last_tx_rate_mcs = ((*(extd_stats)).tx).mcast_last_tx_rate_mcs;
                    ((*(peer_stats)).tx).rnd_avg_tx_rate = ((*(extd_stats)).tx).rnd_avg_tx_rate;
                    ((*(peer_stats)).tx).avg_tx_rate = ((*(extd_stats)).tx).avg_tx_rate;
                    ((*(peer_stats)).tx).tx_ratecode = ((*(extd_stats)).tx).tx_ratecode;
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).pream_punct_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).pream_punct_cnt); *__lp = __nv; __nv };
                    ((*(peer_stats)).tx).ru_start = ((*(extd_stats)).tx).ru_start;
                    ((*(peer_stats)).tx).ru_tones = ((*(extd_stats)).tx).ru_tones;
                    ((*(peer_stats)).tx).last_ack_rssi = ((*(extd_stats)).tx).last_ack_rssi;
                    ((*(peer_stats)).tx).avg_ack_rssi = ((*(extd_stats)).tx).avg_ack_rssi;
                    cdp_tx_stats::__bf_set_nss_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_nss_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                    cdp_tx_stats::__bf_set_mcs_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_mcs_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                    cdp_tx_stats::__bf_set_bw_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_bw_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                    cdp_tx_stats::__bf_set_gi_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_gi_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                    cdp_tx_stats::__bf_set_preamble_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_preamble_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).retries_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).retries_mpdu); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).mpdu_success_with_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).mpdu_success_with_retries); *__lp = __nv; __nv };
                    ((*(peer_stats)).tx).rts_success = ((*(extd_stats)).tx).rts_success;
                    ((*(peer_stats)).tx).rts_failure = ((*(extd_stats)).tx).rts_failure;
                    ((*(peer_stats)).tx).bar_cnt = ((*(extd_stats)).tx).bar_cnt;
                    ((*(peer_stats)).tx).ndpa_cnt = ((*(extd_stats)).tx).ndpa_cnt;
                    {
                        pream_type = (0 as u8);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = pream_type; let __nv = (__old).wrapping_add(1); pream_type = __nv; __old }; }
                            if !(((((pream_type) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
                            {
                                i = (0 as u8);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_3; }
                                    { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_4; }
                            { let __lp = ((((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut ((*(peer_stats)).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_5; }
                            { let __lp = ((((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_6; }
                            { let __lp = ((((((&raw mut ((*(peer_stats)).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_7: bool = true;
                        '__kf_loop_7: loop {
                            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_7; }
                            { let __lp = ((((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_8: bool = true;
                        '__kf_loop_8: loop {
                            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_8; }
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_9: bool = true;
                        '__kf_loop_9: loop {
                            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((9 as i32)))) { break '__kf_loop_9; }
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_10: bool = true;
                        '__kf_loop_10: loop {
                            if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_10; }
                            (*((((&raw mut ((*(peer_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(extd_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                    { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_ucast_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_total).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_ucast_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_total).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_ucast_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_success).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_ucast_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_success).bytes); *__lp = __nv; __nv };
                    {
                        i = (0 as u8);
                        let mut __kf_first_11: bool = true;
                        '__kf_loop_11: loop {
                            if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_11; }
                            (*((((&raw mut ((*(peer_stats)).tx).rssi_chain)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(extd_stats)).tx).rssi_chain)) as *mut i32)).wrapping_offset((i) as isize));
                        }
                    }
                    { let __lp = ((&raw mut ((*(peer_stats)).tx).tx_ppdu_duration)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_ppdu_duration); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).rx).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).rx).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(peer_stats)).rx).rx_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).rx).rx_total).num); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (((*(peer_stats)).rx).rx_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).rx).rx_total).bytes); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).rx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).non_ampdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).rx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).ampdu_cnt); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).rx).rx_mpdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_mpdus); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*(peer_stats)).rx).rx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_ppdus); *__lp = __nv; __nv };
                    ((*(peer_stats)).rx).rx_rate = ((*(extd_stats)).rx).rx_rate;
                    ((*(peer_stats)).rx).last_rx_rate = ((*(extd_stats)).rx).last_rx_rate;
                    ((*(peer_stats)).rx).rnd_avg_rx_rate = ((*(extd_stats)).rx).rnd_avg_rx_rate;
                    ((*(peer_stats)).rx).avg_rx_rate = ((*(extd_stats)).rx).avg_rx_rate;
                    ((*(peer_stats)).rx).rx_ratecode = ((*(extd_stats)).rx).rx_ratecode;
                    ((*(peer_stats)).rx).avg_snr = ((*(extd_stats)).rx).avg_snr;
                    ((*(peer_stats)).rx).rx_snr_measured_time = ((*(extd_stats)).rx).rx_snr_measured_time;
                    { let __lp = ((&raw mut ((*(peer_stats)).rx).retried_msdu_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).retried_msdu_count); *__lp = __nv; __nv };
                    ((*(peer_stats)).rx).snr = ((*(extd_stats)).rx).snr;
                    ((*(peer_stats)).rx).last_snr = ((*(extd_stats)).rx).last_snr;
                    cdp_rx_stats::__bf_set_nss_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_nss_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                    cdp_rx_stats::__bf_set_mcs_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_mcs_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                    cdp_rx_stats::__bf_set_bw_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_bw_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                    cdp_rx_stats::__bf_set_gi_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_gi_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                    cdp_rx_stats::__bf_set_preamble_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_preamble_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
                    { let __lp = ((&raw mut ((*(peer_stats)).rx).mpdu_retry_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_retry_cnt); *__lp = __nv; __nv };
                    ((*(peer_stats)).rx).bar_cnt = ((*(extd_stats)).rx).bar_cnt;
                    ((*(peer_stats)).rx).ndpa_cnt = ((*(extd_stats)).rx).ndpa_cnt;
                    {
                        pream_type = (0 as u8);
                        let mut __kf_first_12: bool = true;
                        '__kf_loop_12: loop {
                            if __kf_first_12 { __kf_first_12 = false; } else { { let __old = pream_type; let __nv = (__old).wrapping_add(1); pream_type = __nv; __old }; }
                            if !(((((pream_type) as i32)) < ((6 as i32)))) { break '__kf_loop_12; }
                            {
                                i = (0 as u8);
                                let mut __kf_first_13: bool = true;
                                '__kf_loop_13: loop {
                                    if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_13; }
                                    { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_14: bool = true;
                        '__kf_loop_14: loop {
                            if __kf_first_14 { __kf_first_14 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_14; }
                            { let __lp = ((((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut ((*(peer_stats)).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_15: bool = true;
                        '__kf_loop_15: loop {
                            if __kf_first_15 { __kf_first_15 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_15; }
                            { let __lp = ((((((&raw mut (((*(peer_stats)).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut ((*(peer_stats)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        mu_type = (0 as u8);
                        let mut __kf_first_16: bool = true;
                        '__kf_loop_16: loop {
                            if __kf_first_16 { __kf_first_16 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
                            if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_16; }
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
                            {
                                i = (0 as u8);
                                let mut __kf_first_17: bool = true;
                                '__kf_loop_17: loop {
                                    if __kf_first_17 { __kf_first_17 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_17; }
                                    { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                }
                            }
                            {
                                i = (0 as u8);
                                let mut __kf_first_18: bool = true;
                                '__kf_loop_18: loop {
                                    if __kf_first_18 { __kf_first_18 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_18; }
                                    { let __lp = ((((((&raw mut (((*((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_19: bool = true;
                        '__kf_loop_19: loop {
                            if __kf_first_19 { __kf_first_19 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_19; }
                            { let __lp = ((((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_20: bool = true;
                        '__kf_loop_20: loop {
                            if __kf_first_20 { __kf_first_20 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_20; }
                            { let __lp = ((((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_21: bool = true;
                        '__kf_loop_21: loop {
                            if __kf_first_21 { __kf_first_21 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_21; }
                            { let __lp = ((((((&raw mut ((*(peer_stats)).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((((((&raw mut ((*(peer_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_22: bool = true;
                        '__kf_loop_22: loop {
                            if __kf_first_22 { __kf_first_22 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_22; }
                            { let __lp = ((((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    { let __lp = ((&raw mut ((*(peer_stats)).rx).rx_ppdu_duration)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_ppdu_duration); *__lp = __nv; __nv };
                    {
                        let mut i: u8 = 0 as u8;
                        let mut mu_type: u8 = 0 as u8;
                        {
                            i = (0 as u8);
                            let mut __kf_first_23: bool = true;
                            '__kf_loop_23: loop {
                                if __kf_first_23 { __kf_first_23 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_23; }
                                { let __lp = ((((((&raw mut (((*(peer_stats)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                { let __lp = ((((((&raw mut (((*(peer_stats)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                        {
                            mu_type = (0 as u8);
                            let mut __kf_first_24: bool = true;
                            '__kf_loop_24: loop {
                                if __kf_first_24 { __kf_first_24 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
                                if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_24; }
                                {
                                    i = (0 as u8);
                                    let mut __kf_first_25: bool = true;
                                    '__kf_loop_25: loop {
                                        if __kf_first_25 { __kf_first_25 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_25; }
                                        { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                        { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                    }
                                }
                            }
                        }
                        {
                            i = (0 as u8);
                            let mut __kf_first_26: bool = true;
                            '__kf_loop_26: loop {
                                if __kf_first_26 { __kf_first_26 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_26; }
                                { let __lp = ((((((&raw mut ((*(peer_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                { let __lp = ((((((&raw mut ((*(peer_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
            }
        }
        dp_release_link_peers_ref((((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((8 as i32)) as u32));
    } else {
        index = dp_get_peer_link_id(peer);
        extd_stats = (((&raw mut ((*((((&raw mut (*(txrx_peer)).stats)) as *mut dp_peer_stats)).wrapping_offset((index) as isize))).extd_stats)) as *mut dp_peer_extd_stats);
        {
            let mut i: u8 = 0 as u8;
            let mut pream_type: u8 = 0 as u8;
            let mut mu_type: u8 = 0 as u8;
            { let __lp = ((&raw mut ((*(peer_stats)).tx).stbc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).stbc); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).tx).ldpc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).ldpc); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).tx).retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).retries); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).tx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).ampdu_cnt); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).tx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).non_ampdu_cnt); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).tx).num_ppdu_cookie_valid)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).num_ppdu_cookie_valid); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).tx).tx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_ppdus); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).tx).tx_mpdus_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_mpdus_success); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).tx).tx_mpdus_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_mpdus_tried); *__lp = __nv; __nv };
            ((*(peer_stats)).tx).tx_rate = ((*(extd_stats)).tx).tx_rate;
            ((*(peer_stats)).tx).last_tx_rate = ((*(extd_stats)).tx).last_tx_rate;
            ((*(peer_stats)).tx).last_tx_rate_mcs = ((*(extd_stats)).tx).last_tx_rate_mcs;
            ((*(peer_stats)).tx).mcast_last_tx_rate = ((*(extd_stats)).tx).mcast_last_tx_rate;
            ((*(peer_stats)).tx).mcast_last_tx_rate_mcs = ((*(extd_stats)).tx).mcast_last_tx_rate_mcs;
            ((*(peer_stats)).tx).rnd_avg_tx_rate = ((*(extd_stats)).tx).rnd_avg_tx_rate;
            ((*(peer_stats)).tx).avg_tx_rate = ((*(extd_stats)).tx).avg_tx_rate;
            ((*(peer_stats)).tx).tx_ratecode = ((*(extd_stats)).tx).tx_ratecode;
            { let __lp = ((&raw mut ((*(peer_stats)).tx).pream_punct_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).pream_punct_cnt); *__lp = __nv; __nv };
            ((*(peer_stats)).tx).ru_start = ((*(extd_stats)).tx).ru_start;
            ((*(peer_stats)).tx).ru_tones = ((*(extd_stats)).tx).ru_tones;
            ((*(peer_stats)).tx).last_ack_rssi = ((*(extd_stats)).tx).last_ack_rssi;
            ((*(peer_stats)).tx).avg_ack_rssi = ((*(extd_stats)).tx).avg_ack_rssi;
            cdp_tx_stats::__bf_set_nss_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_nss_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
            cdp_tx_stats::__bf_set_mcs_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_mcs_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
            cdp_tx_stats::__bf_set_bw_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_bw_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
            cdp_tx_stats::__bf_set_gi_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_gi_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
            cdp_tx_stats::__bf_set_preamble_info((((&raw mut (*(peer_stats)).tx)) as *mut cdp_tx_stats), dp_peer_extd_tx_stats::__bf_get_preamble_info((((&raw mut (*(extd_stats)).tx)) as *const dp_peer_extd_tx_stats)));
            { let __lp = ((&raw mut ((*(peer_stats)).tx).retries_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).retries_mpdu); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).tx).mpdu_success_with_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).mpdu_success_with_retries); *__lp = __nv; __nv };
            ((*(peer_stats)).tx).rts_success = ((*(extd_stats)).tx).rts_success;
            ((*(peer_stats)).tx).rts_failure = ((*(extd_stats)).tx).rts_failure;
            ((*(peer_stats)).tx).bar_cnt = ((*(extd_stats)).tx).bar_cnt;
            ((*(peer_stats)).tx).ndpa_cnt = ((*(extd_stats)).tx).ndpa_cnt;
            {
                pream_type = (0 as u8);
                let mut __kf_first_27: bool = true;
                '__kf_loop_27: loop {
                    if __kf_first_27 { __kf_first_27 = false; } else { { let __old = pream_type; let __nv = (__old).wrapping_add(1); pream_type = __nv; __old }; }
                    if !(((((pream_type) as i32)) < ((6 as i32)))) { break '__kf_loop_27; }
                    {
                        i = (0 as u8);
                        let mut __kf_first_28: bool = true;
                        '__kf_loop_28: loop {
                            if __kf_first_28 { __kf_first_28 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_28; }
                            { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).tx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_29: bool = true;
                '__kf_loop_29: loop {
                    if __kf_first_29 { __kf_first_29 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_29; }
                    { let __lp = ((((((&raw mut ((*(peer_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    { let __lp = ((((((&raw mut ((*(peer_stats)).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    { let __lp = ((((((&raw mut ((*(peer_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).excess_retries_per_ac)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_30: bool = true;
                '__kf_loop_30: loop {
                    if __kf_first_30 { __kf_first_30 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_30; }
                    { let __lp = ((((((&raw mut ((*(peer_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_31: bool = true;
                '__kf_loop_31: loop {
                    if __kf_first_31 { __kf_first_31 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_31; }
                    { let __lp = ((((((&raw mut ((*(peer_stats)).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_32: bool = true;
                '__kf_loop_32: loop {
                    if __kf_first_32 { __kf_first_32 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_32; }
                    { let __lp = ((((((&raw mut ((*(peer_stats)).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_33: bool = true;
                '__kf_loop_33: loop {
                    if __kf_first_33 { __kf_first_33 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_33; }
                    { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).ru_loc)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_34: bool = true;
                '__kf_loop_34: loop {
                    if __kf_first_34 { __kf_first_34 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((9 as i32)))) { break '__kf_loop_34; }
                    { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_msdu); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).num_mpdu); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).tx).transmit_type)) as *mut cdp_tx_pkt_info)).wrapping_offset((i) as isize))).mpdu_tried); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_35: bool = true;
                '__kf_loop_35: loop {
                    if __kf_first_35 { __kf_first_35 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_35; }
                    (*((((&raw mut ((*(peer_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(extd_stats)).tx).mu_group_id)) as *mut u32)).wrapping_offset((i) as isize));
                }
            }
            { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_ucast_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_total).num); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_ucast_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_total).bytes); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_ucast_success).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_success).num); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(peer_stats)).tx).tx_ucast_success).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).tx).tx_ucast_success).bytes); *__lp = __nv; __nv };
            {
                i = (0 as u8);
                let mut __kf_first_36: bool = true;
                '__kf_loop_36: loop {
                    if __kf_first_36 { __kf_first_36 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_36; }
                    (*((((&raw mut ((*(peer_stats)).tx).rssi_chain)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(extd_stats)).tx).rssi_chain)) as *mut i32)).wrapping_offset((i) as isize));
                }
            }
            { let __lp = ((&raw mut ((*(peer_stats)).tx).tx_ppdu_duration)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).tx).tx_ppdu_duration); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).rx).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).rx).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(peer_stats)).rx).rx_total).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).rx).rx_total).num); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (((*(peer_stats)).rx).rx_total).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(extd_stats)).rx).rx_total).bytes); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).rx).non_ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).non_ampdu_cnt); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).rx).ampdu_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).ampdu_cnt); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).rx).rx_mpdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_mpdus); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(peer_stats)).rx).rx_ppdus)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_ppdus); *__lp = __nv; __nv };
            ((*(peer_stats)).rx).rx_rate = ((*(extd_stats)).rx).rx_rate;
            ((*(peer_stats)).rx).last_rx_rate = ((*(extd_stats)).rx).last_rx_rate;
            ((*(peer_stats)).rx).rnd_avg_rx_rate = ((*(extd_stats)).rx).rnd_avg_rx_rate;
            ((*(peer_stats)).rx).avg_rx_rate = ((*(extd_stats)).rx).avg_rx_rate;
            ((*(peer_stats)).rx).rx_ratecode = ((*(extd_stats)).rx).rx_ratecode;
            ((*(peer_stats)).rx).avg_snr = ((*(extd_stats)).rx).avg_snr;
            ((*(peer_stats)).rx).rx_snr_measured_time = ((*(extd_stats)).rx).rx_snr_measured_time;
            { let __lp = ((&raw mut ((*(peer_stats)).rx).retried_msdu_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).retried_msdu_count); *__lp = __nv; __nv };
            ((*(peer_stats)).rx).snr = ((*(extd_stats)).rx).snr;
            ((*(peer_stats)).rx).last_snr = ((*(extd_stats)).rx).last_snr;
            cdp_rx_stats::__bf_set_nss_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_nss_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
            cdp_rx_stats::__bf_set_mcs_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_mcs_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
            cdp_rx_stats::__bf_set_bw_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_bw_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
            cdp_rx_stats::__bf_set_gi_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_gi_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
            cdp_rx_stats::__bf_set_preamble_info((((&raw mut (*(peer_stats)).rx)) as *mut cdp_rx_stats), dp_peer_extd_rx_stats::__bf_get_preamble_info((((&raw mut (*(extd_stats)).rx)) as *const dp_peer_extd_rx_stats)));
            { let __lp = ((&raw mut ((*(peer_stats)).rx).mpdu_retry_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).mpdu_retry_cnt); *__lp = __nv; __nv };
            ((*(peer_stats)).rx).bar_cnt = ((*(extd_stats)).rx).bar_cnt;
            ((*(peer_stats)).rx).ndpa_cnt = ((*(extd_stats)).rx).ndpa_cnt;
            {
                pream_type = (0 as u8);
                let mut __kf_first_37: bool = true;
                '__kf_loop_37: loop {
                    if __kf_first_37 { __kf_first_37 = false; } else { { let __old = pream_type; let __nv = (__old).wrapping_add(1); pream_type = __nv; __old }; }
                    if !(((((pream_type) as i32)) < ((6 as i32)))) { break '__kf_loop_37; }
                    {
                        i = (0 as u8);
                        let mut __kf_first_38: bool = true;
                        '__kf_loop_38: loop {
                            if __kf_first_38 { __kf_first_38 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_38; }
                            { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).pkt_type)) as *mut cdp_pkt_type)).wrapping_offset((pream_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_39: bool = true;
                '__kf_loop_39: loop {
                    if __kf_first_39 { __kf_first_39 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_39; }
                    { let __lp = ((((((&raw mut ((*(peer_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).wme_ac_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    { let __lp = ((((((&raw mut ((*(peer_stats)).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).wme_ac_type_bytes)) as *mut u64)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_40: bool = true;
                '__kf_loop_40: loop {
                    if __kf_first_40 { __kf_first_40 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_40; }
                    { let __lp = ((((((&raw mut (((*(peer_stats)).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).rx).su_ax_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    { let __lp = ((((((&raw mut ((*(peer_stats)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                mu_type = (0 as u8);
                let mut __kf_first_41: bool = true;
                '__kf_loop_41: loop {
                    if __kf_first_41 { __kf_first_41 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
                    if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_41; }
                    { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_ok); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).mpdu_cnt_fcs_err); *__lp = __nv; __nv };
                    {
                        i = (0 as u8);
                        let mut __kf_first_42: bool = true;
                        '__kf_loop_42: loop {
                            if __kf_first_42 { __kf_first_42 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_42; }
                            { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                    {
                        i = (0 as u8);
                        let mut __kf_first_43: bool = true;
                        '__kf_loop_43: loop {
                            if __kf_first_43 { __kf_first_43 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_43; }
                            { let __lp = ((((((&raw mut (((*((((&raw mut ((*(peer_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*((((&raw mut ((*(extd_stats)).rx).rx_mu)) as *mut cdp_rx_mu)).wrapping_offset((mu_type) as isize))).ppdu).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_44: bool = true;
                '__kf_loop_44: loop {
                    if __kf_first_44 { __kf_first_44 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_44; }
                    { let __lp = ((((((&raw mut ((*(peer_stats)).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).reception_type)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    { let __lp = ((((((&raw mut ((*(peer_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).ppdu_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_45: bool = true;
                '__kf_loop_45: loop {
                    if __kf_first_45 { __kf_first_45 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_45; }
                    { let __lp = ((((((&raw mut ((*(peer_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).sgi_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_46: bool = true;
                '__kf_loop_46: loop {
                    if __kf_first_46 { __kf_first_46 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_46; }
                    { let __lp = ((((((&raw mut ((*(peer_stats)).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    { let __lp = ((((((&raw mut ((*(peer_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).ppdu_nss)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_47: bool = true;
                '__kf_loop_47: loop {
                    if __kf_first_47 { __kf_first_47 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_47; }
                    { let __lp = ((((((&raw mut ((*(peer_stats)).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                }
            }
            { let __lp = ((&raw mut ((*(peer_stats)).rx).rx_ppdu_duration)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(extd_stats)).rx).rx_ppdu_duration); *__lp = __nv; __nv };
            {
                let mut i: u8 = 0 as u8;
                let mut mu_type: u8 = 0 as u8;
                {
                    i = (0 as u8);
                    let mut __kf_first_48: bool = true;
                    '__kf_loop_48: loop {
                        if __kf_first_48 { __kf_first_48 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_48; }
                        { let __lp = ((((((&raw mut (((*(peer_stats)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).tx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut (((*(peer_stats)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (((*(extd_stats)).rx).su_be_ppdu_cnt).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
                {
                    mu_type = (0 as u8);
                    let mut __kf_first_49: bool = true;
                    '__kf_loop_49: loop {
                        if __kf_first_49 { __kf_first_49 = false; } else { { let __old = mu_type; let __nv = (__old).wrapping_add(1); mu_type = __nv; __old }; }
                        if !(((((mu_type) as i32)) < ((2 as i32)))) { break '__kf_loop_49; }
                        {
                            i = (0 as u8);
                            let mut __kf_first_50: bool = true;
                            '__kf_loop_50: loop {
                                if __kf_first_50 { __kf_first_50 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_50; }
                                { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).tx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                                { let __lp = ((((((&raw mut ((*((((&raw mut ((*(peer_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut ((*(extd_stats)).rx).mu_be_ppdu_cnt)) as *mut cdp_pkt_type)).wrapping_offset((mu_type) as isize))).mcs_count)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
                {
                    i = (0 as u8);
                    let mut __kf_first_51: bool = true;
                    '__kf_loop_51: loop {
                        if __kf_first_51 { __kf_first_51 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_51; }
                        { let __lp = ((((((&raw mut ((*(peer_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).tx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                        { let __lp = ((((((&raw mut ((*(peer_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*(extd_stats)).rx).punc_bw)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                    }
                }
            }
        }
        qdf_mem_copy((((((&raw mut (*(peer_stats)).mac_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
}

// source line 8258
#[inline(always)]
unsafe extern "C" fn dp_get_peer_tx_per(mut peer_stats: *mut cdp_peer_stats) {
    if (((((((*(peer_stats)).tx).tx_success).num).wrapping_add(((((*(peer_stats)).tx).retries) as u64)))) > ((0 as u64))) {
        ((*(peer_stats)).tx).per = ((qdf_do_div(((((((*(peer_stats)).tx).retries).wrapping_mul((((100 as i32)) as u32)))) as u64), (((((((*(peer_stats)).tx).tx_success).num).wrapping_add(((((*(peer_stats)).tx).retries) as u64)))) as u32))) as u32);
    } else {
        ((*(peer_stats)).tx).per = (0 as u32);
    }
}

// source line 8268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_peer_stats(mut peer: *mut dp_peer, mut peer_stats: *mut cdp_peer_stats) {
    dp_get_peer_calibr_stats(peer, peer_stats);
    dp_get_peer_per_pkt_stats(peer, peer_stats);
    dp_get_peer_extd_stats(peer, peer_stats);
    dp_get_peer_tx_per(peer_stats);
    dp_get_peer_basic_stats(peer, peer_stats);
}

// source line 8289
unsafe extern "C" fn dp_get_host_peer_stats(mut soc: *mut cdp_soc_t, mut mac_addr: *mut u8) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if (!(!(mac_addr).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL peer mac addr\n\0".as_ptr()) as *const u8), ((b"dp_get_host_peer_stats\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = (((255 as i32)) as u8);
    (*(_peer_info)).mac_addr = mac_addr;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((3 as i32)) as u32);
}
 };
    peer = dp_peer_hash_find_wrapper(((soc) as *mut dp_soc), (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer\n\0".as_ptr()) as *const u8), ((b"dp_get_host_peer_stats\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    peer_stats = ((__qdf_mem_malloc((4032u64), ((b"dp_get_host_peer_stats\0".as_ptr()) as *const u8), (((8312 as i32)) as u32))) as *mut cdp_peer_stats);
    if (!(!(peer_stats).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Memory allocation failed for cdp_peer_stats\n\0".as_ptr()) as *const u8), ((b"dp_get_host_peer_stats\0".as_ptr()) as *const u8));
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((peer_stats) as *mut core::ffi::c_void), (((4032u64)) as u32));
    dp_get_peer_stats(peer, peer_stats);
    dp_print_peer_stats(peer, peer_stats);
    dp_peer_rxtid_stats(dp_get_tgt_peer_from_peer(peer), Some(dp_rx_tid_stats_cb), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 8340
unsafe extern "C" fn dp_txrx_stats_help() {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Command: iwpriv wlan0 txrx_stats <stats_option> <mac_id>\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: stats_option:\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:   1 -- HTT Tx Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:   2 -- HTT Rx Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:   3 -- HTT Tx HW Queue Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:   4 -- HTT Tx HW Sched Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:   5 -- HTT Error Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:   6 -- HTT TQM Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:   7 -- HTT TQM CMDQ Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:   8 -- HTT TX_DE_CMN Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:   9 -- HTT Tx Rate Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  10 -- HTT Rx Rate Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  11 -- HTT Peer Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  12 -- HTT Tx SelfGen Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  13 -- HTT Tx MU HWQ Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  14 -- HTT RING_IF_INFO Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  15 -- HTT SRNG Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  16 -- HTT SFM Info Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  17 -- HTT PDEV_TX_MU_MIMO_SCHED INFO Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  18 -- HTT Peer List Details\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  20 -- Clear Host Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  21 -- Host Rx Rate Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  22 -- Host Tx Rate Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  23 -- Host Tx Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  24 -- Host Rx Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  25 -- Host AST Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  26 -- Host SRNG PTR Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  27 -- Host Mon Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  28 -- Host REO Queue Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  29 -- Host Soc cfg param Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  30 -- Host pdev cfg param Statistics\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  31 -- Host NAPI stats\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  32 -- Host Interrupt stats\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  33 -- Host FISA stats\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  34 -- Host Register Work stats\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  35 -- HW REO Queue stats\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  36 -- Host WBM IDLE link desc ring HP/TP\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  37 -- Host SRNG usage watermark stats\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_help\0".as_ptr()) as *const u8));
}

// source line 8408
unsafe extern "C" fn dp_umac_rst_skel_enable_update(mut soc: *mut dp_soc, mut en: bool) {
}

// source line 8412
unsafe extern "C" fn dp_umac_rst_skel_enable_get(mut soc: *mut dp_soc) -> bool {
    return ((0 as i32)) != 0;
}

// source line 8419
unsafe extern "C" fn dp_print_reg_write_stats(mut soc: *mut dp_soc) {
    hal_dump_reg_write_stats((*(soc)).hal_soc);
    hal_dump_reg_write_srng_stats((*(soc)).hal_soc);
}

// source line 8440
unsafe extern "C" fn dp_print_host_stats(mut vdev: *mut dp_vdev, mut req: *mut cdp_txrx_stats_req, mut soc: *mut dp_soc) -> i32 {
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    let mut r#type: i32 = (*((((((((&raw const (dp_stats_mapping_table))) as *mut [i32; 2])).wrapping_offset(((*(req)).stats) as isize))) as *const i32)).wrapping_offset(((1 as i32)) as isize));
    dp_aggregate_pdev_stats(pdev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            dp_txrx_host_stats_clr(vdev, soc);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dp_print_rx_rates(vdev);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dp_print_tx_rates(vdev);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dp_print_pdev_tx_stats(pdev);
            dp_print_soc_tx_stats((*(pdev)).soc);
            dp_print_global_desc_count();
            dp_print_vdev_mlo_mcast_tx_stats(vdev);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dp_print_pdev_rx_stats(pdev);
            dp_print_soc_rx_stats((*(pdev)).soc);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            dp_print_ast_stats((*(pdev)).soc);
            dp_print_mec_stats((*(pdev)).soc);
            dp_print_peer_table(vdev);
            if (((*(soc)).arch_ops).dp_mlo_print_ptnr_info).is_some() {
                ((((*(soc)).arch_ops).dp_mlo_print_ptnr_info).unwrap_unchecked())(vdev);
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            dp_print_ring_stats(pdev);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            dp_monitor_print_pdev_rx_mon_stats(pdev);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dp_get_host_peer_stats((((*(pdev)).soc) as *mut cdp_soc_t), (*(req)).peer_addr);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            dp_print_soc_cfg_params((*(pdev)).soc);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            dp_print_pdev_cfg_params(pdev);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            dp_print_napi_stats((*(pdev)).soc);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            dp_print_soc_interrupt_stats((*(pdev)).soc);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            if ((*(((*(soc)).cdp_soc).ol_ops)).dp_print_fisa_stats).is_some() {
                (((*(((*(soc)).cdp_soc).ol_ops)).dp_print_fisa_stats).unwrap_unchecked())((((1 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            dp_print_reg_write_stats((*(pdev)).soc);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            dp_get_rx_reo_queue_info((((*(pdev)).soc) as *mut cdp_soc_t), (*(vdev)).vdev_id);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            dp_dump_wbm_idle_hptp((*(pdev)).soc, pdev);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            dp_dump_srng_high_wm_stats(soc, (((4294967295 as u32)) as u64));
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            dp_print_per_link_stats((((*(pdev)).soc) as *mut cdp_soc_t), (*(vdev)).vdev_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Wrong Input For TxRx Host Stats\0".as_ptr()) as *const u8), ((b"dp_print_host_stats\0".as_ptr()) as *const u8));
            dp_txrx_stats_help();
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 8538
unsafe extern "C" fn dp_pdev_tid_stats_ingress_inc(mut pdev: *mut dp_pdev, mut val: u32) {
    { let __lp = ((&raw mut (((*(pdev)).stats).tid_stats).ingress_stack)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((val) as u64)); *__lp = __nv; __nv };
}

// source line 8551
unsafe extern "C" fn dp_pdev_tid_stats_osif_drop(mut pdev: *mut dp_pdev, mut val: u32) {
    { let __lp = ((&raw mut (((*(pdev)).stats).tid_stats).osif_drop)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((val) as u64)); *__lp = __nv; __nv };
}

// source line 8572
unsafe extern "C" fn dp_get_fw_peer_stats(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut mac_addr: *mut u8, mut cap: u32, mut is_wait: u32) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut config_param0: u32 = (0 as u32);
    let mut config_param1: u32 = (0 as u32);
    let mut config_param2: u32 = (0 as u32);
    let mut config_param3: u32 = (0 as u32);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        { let __old = config_param0; let __nv = (__old | ((((1 as i32)) as u32))); config_param0 = __nv; __nv };
    }
    { let __old = config_param0; let __nv = (__old | ((((((1 as i32)) << ((((cap).wrapping_add((((1 as i32)) as u32)))) as u32))) as u32))); config_param0 = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((31 as i32)))) { break '__kf_loop_1; }
            { let __old = config_param1; let __nv = (__old | ((((((1 as i32)) << ((i) as u32))) as u32))); config_param1 = __nv; __nv };
        }
    }
    { let __old = config_param2; let __nv = (__old | ((((((((*(mac_addr).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))) as u32))); config_param2 = __nv; __nv };
    { let __old = config_param2; let __nv = (__old | ((((((((((*(mac_addr).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32))); config_param2 = __nv; __nv };
    { let __old = config_param2; let __nv = (__old | ((((((((((*(mac_addr).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32))); config_param2 = __nv; __nv };
    { let __old = config_param2; let __nv = (__old | ((((((((((*(mac_addr).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32))))); config_param2 = __nv; __nv };
    { let __old = config_param3; let __nv = (__old | ((((((((*(mac_addr).wrapping_offset(((4 as i32)) as isize))) as i32)) & ((255 as i32)))) as u32))); config_param3 = __nv; __nv };
    { let __old = config_param3; let __nv = (__old | ((((((((((*(mac_addr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32))); config_param3 = __nv; __nv };
    if (is_wait) != 0 {
        qdf_event_reset((((&raw mut (*(pdev)).fw_peer_stats_event)) as *mut qdf_evt));
        dp_h2t_ext_stats_msg_send(pdev, (((11 as i32)) as u32), config_param0, config_param1, config_param2, config_param3, (0 as i32), (((8 as u64)) as i32), (0 as u8));
        qdf_wait_single_event((((&raw mut (*(pdev)).fw_peer_stats_event)) as *mut qdf_evt), (((5000 as i32)) as u32));
    } else {
        dp_h2t_ext_stats_msg_send(pdev, (((11 as i32)) as u32), config_param0, config_param1, config_param2, config_param3, (0 as i32), (0 as i32), (0 as u8));
    }
    return (0 as u32);
}

// source line 8643
unsafe extern "C" fn dp_get_htt_stats(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut data: *mut core::ffi::c_void, mut data_len: u32) -> u32 {
    let mut req: *mut httstats_cmd_req = ((data) as *mut httstats_cmd_req);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        if (!(((((data_len) as u64)) == ((24u64))))) {
        }
    }
    dp_h2t_ext_stats_msg_send(pdev, (((*(req)).stats_id) as u32), (*(req)).config_param0, (*(req)).config_param1, (*(req)).config_param2, (*(req)).config_param3, (*(req)).cookie, (0 as i32), (0 as u8));
    return (0 as u32);
}

// source line 8670
unsafe extern "C" fn dp_set_pdev_tidmap_prty_wifi3(mut pdev: *mut dp_pdev, mut prio: u8) -> u32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    (*(soc)).tidmap_prty = prio;
    hal_tx_set_tidmap_prty((*(soc)).hal_soc, prio);
    return (0 as u32);
}

// source line 8691
unsafe extern "C" fn dp_get_peer_param(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut param: u32, mut val: *mut cdp_config_param_t) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(cdp_soc);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = (((255 as i32)) as u8);
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((3 as i32)) as u32);
}
 };
    peer = dp_peer_hash_find_wrapper(soc, (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (((4 as i32)) as u32);
    }
    txrx_peer = dp_get_txrx_peer(peer);
    if (!(!(txrx_peer).is_null())) {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    match ((param) as i128) {
        7 => '__kf_sw_1: {
            ((*(val)).pkt_info).peer_id = (*(peer)).peer_id;
            qdf_mem_copy((((((&raw mut ((*(val)).pkt_info).pkts)) as *mut cdp_pkt_info)) as *mut core::ffi::c_void), (((((&raw mut (*(txrx_peer)).comp_pkt)) as *mut cdp_pkt_info)) as *const core::ffi::c_void), (((16u64)) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ((*(val)).pkt_info).peer_id = (*(peer)).peer_id;
            qdf_mem_copy((((((&raw mut ((*(val)).pkt_info).pkts)) as *mut cdp_pkt_info)) as *mut core::ffi::c_void), (((((&raw mut (*(txrx_peer)).to_stack)) as *mut cdp_pkt_info)) as *const core::ffi::c_void), (((16u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 8735
#[inline(always)]
unsafe extern "C" fn dp_check_map_link_id_band(mut peer: *mut dp_peer) {
    if (*(peer)).link_id_valid {
        dp_map_link_id_band(peer);
    }
}

// source line 8748
#[inline(always)]
unsafe extern "C" fn dp_map_local_link_id_band(mut peer: *mut dp_peer) {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut band: u32 = 0 as u32;
    txrx_peer = dp_get_txrx_peer(peer);
    if ((!(txrx_peer).is_null()) && (((((*(peer)).local_link_id) as i32)) != 0)) {
        band = dp_freq_to_band((*(peer)).freq);
        (*((((&raw mut (*(txrx_peer)).ll_band)) as *mut u8)).wrapping_offset(((*(peer)).local_link_id) as isize)) = ((band) as u8);
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: txrx_peer NULL or local link id not set: %u %pM\0".as_ptr()) as *const u8), ((b"dp_map_local_link_id_band\0".as_ptr()) as *const u8), (((*(peer)).local_link_id) as i32), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8));
    }
}

// source line 8786
#[inline(always)]
unsafe extern "C" fn dp_set_peer_freq(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut param: u32, mut val: cdp_config_param_t) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((1 as i32)) as u32);
}
 };
    peer = dp_peer_hash_find_wrapper(((cdp_soc) as *mut dp_soc), (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer NULL,MAC %pM, vdev_id %u\0".as_ptr()) as *const u8), ((b"dp_set_peer_freq\0".as_ptr()) as *const u8), peer_mac, ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    (*(peer)).freq = (val).cdp_peer_param_freq;
    dp_check_map_link_id_band(peer);
    dp_map_local_link_id_band(peer);
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer %pM vdev_id %u, frequency %u\0".as_ptr()) as *const u8), ((b"dp_set_peer_freq\0".as_ptr()) as *const u8), peer_mac, ((vdev_id) as i32), (*(peer)).freq);
    return (0 as u32);
}

// source line 8825
#[inline(always)]
unsafe extern "C" fn dp_peer_set_assoc_state(mut peer: *mut dp_peer, mut peer_param_assoc_done: bool) {
}

// source line 8840
unsafe extern "C" fn dp_set_peer_param(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut param: u32, mut val: cdp_config_param_t) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut peer: *mut dp_peer = dp_peer_get_tgt_peer_hash_find(((cdp_soc) as *mut dp_soc), peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    if (!(!(peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    txrx_peer = (*(peer)).txrx_peer;
    if (!(!(txrx_peer).is_null())) {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    match ((param) as i128) {
        0 => '__kf_sw_1: {
            dp_txrx_peer::__bf_set_nawds_enabled(((txrx_peer) as *mut dp_txrx_peer), (((val).cdp_peer_param_nawds) as u16));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Peer %pM vdev_id %d, isolation %d\0".as_ptr()) as *const u8), ((b"dp_set_peer_param\0".as_ptr()) as *const u8), peer_mac, ((vdev_id) as i32), (((val).cdp_peer_param_isolation) as i32));
            dp_set_peer_isolation(txrx_peer, (val).cdp_peer_param_isolation);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dp_txrx_peer::__bf_set_in_twt(((txrx_peer) as *mut dp_txrx_peer), (((!((!((val).cdp_peer_param_in_twt))))) as u8));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = dp_set_peer_freq(cdp_soc, vdev_id, peer_mac, param, val);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            dp_txrx_peer::__bf_set_is_dms(((txrx_peer) as *mut dp_txrx_peer), (((val).cdp_peer_param_dms) as u16));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            dp_peer_set_assoc_state(peer, ((val).cdp_peer_param_assoc_done) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return status;
}

// source line 8904
unsafe extern "C" fn dp_set_mld_peer_param(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut param: u32, mut val: cdp_config_param_t) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(cdp_soc);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    let mut status: u32 = (0 as u32);
    peer = dp_mld_peer_find_hash_find(soc, peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    txrx_peer = (*(peer)).txrx_peer;
    if (!(!(txrx_peer).is_null())) {
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    match ((param) as i128) {
        4 => '__kf_sw_1: {
            status = dp_mld_peer_change_vdev(soc, peer, (val).new_vdev_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return status;
}

// source line 8951
unsafe extern "C" fn dp_set_peer_param_wrapper(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut param: u32, mut val: cdp_config_param_t) -> u32 {
    let mut status: u32 = 0 as u32;
    match ((param) as i128) {
        4 => '__kf_sw_1: {
            status = dp_set_mld_peer_param(cdp_soc, vdev_id, peer_mac, param, val);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = dp_set_peer_param(cdp_soc, vdev_id, peer_mac, param, val);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 8979
unsafe extern "C" fn dp_get_pdev_mlo_timestamp_offset(mut cdp_soc: *mut cdp_soc_t, mut pdev_id: u8) -> u64 {
    let mut mlo_offset_hi_us: u32 = 0 as u32;
    let mut mlo_offset_lo_us: u32 = 0 as u32;
    let mut pdev: *mut cdp_pdev = ((dp_get_pdev_from_soc_pdev_id_wifi3(((cdp_soc) as *mut dp_soc), pdev_id)) as *mut cdp_pdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u64);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            mlo_offset_hi_us = ((*(((pdev) as *mut dp_pdev))).timestamp).mlo_offset_hi_us;
            mlo_offset_lo_us = ((*(((pdev) as *mut dp_pdev))).timestamp).mlo_offset_lo_us;
        }
        if !(((mlo_offset_hi_us) != (((*(((pdev) as *mut dp_pdev))).timestamp).mlo_offset_hi_us))) { break '__kf_loop_1; }
    }
    return ((((mlo_offset_lo_us) as u64)).wrapping_add(((((mlo_offset_hi_us) as u64)) << (((32 as i32)) as u32))));
}

// source line 9011
unsafe extern "C" fn dp_get_pdev_param(mut cdp_soc: *mut cdp_soc_t, mut pdev_id: u8, mut param: u32, mut val: *mut cdp_config_param_t) -> u32 {
    let mut pdev: *mut cdp_pdev = ((dp_get_pdev_from_soc_pdev_id_wifi3(((cdp_soc) as *mut dp_soc), pdev_id)) as *mut cdp_pdev);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    match ((param) as i128) {
        16 => '__kf_sw_1: {
            (*(val)).cdp_pdev_param_cfg_vow = (*(((pdev) as *mut dp_pdev))).vow_stats;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            (*(val)).cdp_pdev_param_tx_pending = ((dp_get_tx_pending(pdev)) as u32);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            (*(val)).cdp_pdev_param_fltr_mcast = dp_monitor_pdev_get_filter_mcast_data(pdev);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            (*(val)).cdp_pdev_param_fltr_none = dp_monitor_pdev_get_filter_non_data(pdev);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (*(val)).cdp_pdev_param_fltr_ucast = dp_monitor_pdev_get_filter_ucast_data(pdev);
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            (*(val)).cdp_rxdma_buf_ring_size = wlan_cfg_get_rx_dma_buf_ring_size((*(((pdev) as *mut dp_pdev))).wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            (*(val)).cdp_pdev_param_cfg_delay_stats = (*(((pdev) as *mut dp_pdev))).delay_stats_flag;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 9065
unsafe extern "C" fn dp_set_pdev_param(mut cdp_soc: *mut cdp_soc_t, mut pdev_id: u8, mut param: u32, mut val: cdp_config_param_t) -> u32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((cdp_soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    match ((param) as i128) {
        14 => '__kf_sw_1: {
            return dp_monitor_config_debug_sniffer(pdev, (((val).cdp_pdev_param_tx_capture) as i32));
        },
        0 => '__kf_sw_1: {
            return dp_monitor_config_debug_sniffer(pdev, (val).cdp_pdev_param_dbg_snf);
        },
        1 => '__kf_sw_1: {
            return dp_monitor_set_bpr_enable(pdev, (((val).cdp_pdev_param_bpr_enable) as u32));
        },
        2 => '__kf_sw_1: {
            (*(pdev)).is_primary = (val).cdp_pdev_param_primary_radio;
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(pdev)).latency_capture_enable = (val).cdp_pdev_param_cptr_latcy;
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dp_pdev_tid_stats_ingress_inc(pdev, (val).cdp_pdev_param_ingrs_stats);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            dp_pdev_tid_stats_osif_drop(pdev, (val).cdp_pdev_param_osif_drop);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            return dp_monitor_config_enh_rx_capture(pdev, (((val).cdp_pdev_param_en_rx_cap) as u32));
        },
        11 => '__kf_sw_1: {
            return dp_mon_enh_tx_capt_wrapper(pdev, val);
        },
        12 => '__kf_sw_1: {
            (*(pdev)).hmmc_tid_override_en = (val).cdp_pdev_param_hmmc_tid_ovrd;
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            (*(pdev)).hmmc_tid = (val).cdp_pdev_param_hmmc_tid;
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            (*(pdev)).chan_noise_floor = (((val).cdp_pdev_param_chn_noise_flr) as i16);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            dp_set_pdev_tidmap_prty_wifi3(pdev, (val).cdp_pdev_param_tidmap_prty);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            dp_monitor_set_filter_neigh_peers(pdev, (val).cdp_pdev_param_fltr_neigh_peers);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            dp_monitor_set_bsscolor(pdev, (val).cdp_pdev_param_bss_color);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            dp_monitor_set_atf_stats_enable(pdev, (val).cdp_pdev_param_atf_stats_enable);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            dp_monitor_pdev_config_scan_spcl_vap(pdev, (val).cdp_pdev_param_config_special_vap);
            dp_monitor_vdev_set_monitor_mode_buf_rings(pdev);
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            dp_monitor_pdev_reset_scan_spcl_vap_stats_enable(pdev, (val).cdp_pdev_param_reset_scan_spcl_vap_stats_enable);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            dp_pdev::__bf_set_enhanced_stats_en(((pdev) as *mut dp_pdev), (((val).cdp_pdev_param_enhanced_stats_enable) as u8));
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            (*(pdev)).isolation = (val).cdp_pdev_param_isolation;
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            return dp_monitor_config_undecoded_metadata_capture(pdev, (((val).cdp_pdev_param_undecoded_metadata_enable) as i32));
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            wlan_cfg_set_rx_dma_buf_ring_size((*(pdev)).wlan_cfg_ctx, (val).cdp_rxdma_buf_ring_size);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*(pdev)).vow_stats = (val).cdp_pdev_param_cfg_vow;
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            dp_mon_config_mon_fcs_cap((*(pdev)).soc, pdev, (val).cdp_pdev_param_mon_fcs_cap);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 9230
#[inline(always)]
unsafe extern "C" fn dp_rx_update_peer_delay_stats(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff) {
}

// source line 9245
unsafe extern "C" fn dp_calculate_delay_stats(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut nbuf: *mut sk_buff) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(cdp_soc);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (0 as u32);
    }
    if (*((*(vdev)).pdev)).delay_stats_flag {
        dp_rx_compute_delay(vdev, nbuf);
    } else {
        dp_rx_update_peer_delay_stats(soc, nbuf);
    }
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 9273
unsafe extern "C" fn dp_get_vdev_param(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut param: u32, mut val: *mut cdp_config_param_t) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(cdp_soc);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    match ((param) as i128) {
        2 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_wds = (*(vdev)).wds_enabled;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_mec = (*(vdev)).mec_enabled;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_da_war = (*((*((*(vdev)).pdev)).soc)).da_war_enabled;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_igmp_mcast_en = (*(vdev)).igmp_mcast_enhanc_en;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_mcast_en = (*(vdev)).mcast_enhancement_en;
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_hlos_tid_override = dp_vdev_get_hlos_tid_override(((vdev) as *mut cdp_vdev));
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_peer_authorize = (*(vdev)).peer_authorize;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_tx_encap = (*(vdev)).tx_encap_type;
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_cipher_en = (*(vdev)).sec_type;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            (*(val)).cdp_drop_3addr_mcast = (*(vdev)).drop_3addr_mcast;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            ((((*(soc)).arch_ops).txrx_get_vdev_mcast_param).unwrap_unchecked())(soc, vdev, val);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_nawds = (*(vdev)).nawds_enabled;
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_wrap = (dp_vdev::__bf_get_wrap_vdev(((vdev) as *const dp_vdev))) != 0;
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_traffic_end_ind = (*(vdev)).traffic_end_ind_en;
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_monitor_chan = dp_monitor_get_chan_num(vdev);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            (*(val)).cdp_vdev_param_mon_freq = dp_monitor_get_chan_freq(vdev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: param value %d is wrong\0".as_ptr()) as *const u8), ((b"dp_get_vdev_param\0".as_ptr()) as *const u8), soc, param);
            dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
            return (((16 as i32)) as u32);
        },
    }
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 9386
#[inline(always)]
unsafe extern "C" fn dp_set_passthru_vdev_freq(mut vdev: *mut dp_vdev, mut freq: u32) {
}

// source line 9401
unsafe extern "C" fn dp_set_vdev_param(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut param: u32, mut val: cdp_config_param_t) -> u32 {
    let mut dsoc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(dsoc, vdev_id, (((7 as i32)) as u32));
    let mut var: u32 = (0 as u32);
    let mut chan_band: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    match ((param) as i128) {
        2 => '__kf_sw_1: {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: wds_enable %d for vdev(%pK) id(%d)\0".as_ptr()) as *const u8), ((b"dp_set_vdev_param\0".as_ptr()) as *const u8), dsoc, (((val).cdp_vdev_param_wds) as i32), vdev, (((*(vdev)).vdev_id) as i32));
            (*(vdev)).wds_enabled = (val).cdp_vdev_param_wds;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: mec_enable %d for vdev(%pK) id(%d)\0".as_ptr()) as *const u8), ((b"dp_set_vdev_param\0".as_ptr()) as *const u8), dsoc, (((val).cdp_vdev_param_mec) as i32), vdev, (((*(vdev)).vdev_id) as i32));
            (*(vdev)).mec_enabled = (val).cdp_vdev_param_mec;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: da_war_enable %d for vdev(%pK) id(%d)\0".as_ptr()) as *const u8), ((b"dp_set_vdev_param\0".as_ptr()) as *const u8), dsoc, (((val).cdp_vdev_param_da_war) as i32), vdev, (((*(vdev)).vdev_id) as i32));
            (*((*((*(vdev)).pdev)).soc)).da_war_enabled = (val).cdp_vdev_param_da_war;
            dp_wds_flush_ast_table_wifi3((((*((*(vdev)).pdev)).soc) as *mut cdp_soc_t));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            (*(vdev)).nawds_enabled = (val).cdp_vdev_param_nawds;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(vdev)).mcast_enhancement_en = (val).cdp_vdev_param_mcast_en;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            (*(vdev)).igmp_mcast_enhanc_en = (val).cdp_vdev_param_igmp_mcast_en;
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            dp_vdev::__bf_set_proxysta_vdev(((vdev) as *mut dp_vdev), (((val).cdp_vdev_param_proxysta) as u8));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(vdev)).tdls_link_connected = (val).cdp_vdev_param_tdls_flags;
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            var = (val).cdp_vdev_param_aging_tmr;
            if (!((var) != 0)) {
                qdf_timer_stop((((&raw mut (*((*((*(vdev)).pdev)).soc)).ast_aging_timer)) as *mut __qdf_timer_t));
            } else {
                if ((var) != ((*(vdev)).wds_aging_timer_val)) {
                    qdf_timer_mod((((&raw mut (*((*((*(vdev)).pdev)).soc)).ast_aging_timer)) as *mut __qdf_timer_t), ((var) as i32));
                }
            }
            (*(vdev)).wds_aging_timer_val = var;
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (((((3 as i32)) as u32)) != ((*(vdev)).opmode)) {
                (*(vdev)).ap_bridge_enabled = (val).cdp_vdev_param_ap_brdg_en;
            } else {
                (*(vdev)).ap_bridge_enabled = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            (*(vdev)).sec_type = (val).cdp_vdev_param_cipher_en;
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            dp_vdev::__bf_set_isolation_vdev(((vdev) as *mut dp_vdev), (((val).cdp_vdev_param_qwrap_isolation) as u8));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            (*(vdev)).multipass_en = (val).cdp_vdev_param_update_multipass;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev %d Multipass enable %d\0".as_ptr()) as *const u8), ((b"dp_set_vdev_param\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(vdev)).multipass_en) as i32));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            (*(vdev)).tx_encap_type = (val).cdp_vdev_param_tx_encap;
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            (*(vdev)).rx_decap_type = (val).cdp_vdev_param_rx_decap;
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            (*(vdev)).tidmap_prty = (val).cdp_vdev_param_tidmap_prty;
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*(vdev)).tidmap_tbl_id = (val).cdp_vdev_param_tidmap_tbl_id;
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev_id %d enable hlod tid override %d\0".as_ptr()) as *const u8), ((b"dp_set_vdev_param\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((val).cdp_vdev_param_hlos_tid_override) as i32));
            dp_vdev_set_hlos_tid_override(vdev, (((val).cdp_vdev_param_hlos_tid_override) as u32));
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (*(vdev)).peer_authorize = (val).cdp_vdev_param_peer_authorize;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev_id %d drop 3 addr mcast :%d\0".as_ptr()) as *const u8), ((b"dp_set_vdev_param\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((val).cdp_drop_3addr_mcast) as i32));
            (*(vdev)).drop_3addr_mcast = (val).cdp_drop_3addr_mcast;
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            dp_vdev::__bf_set_wrap_vdev(((vdev) as *mut dp_vdev), (((val).cdp_vdev_param_wrap) as u8));
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            (*(vdev)).traffic_end_ind_en = (val).cdp_vdev_param_traffic_end_ind;
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev_id %d to_fw :%d\0".as_ptr()) as *const u8), ((b"dp_set_vdev_param\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((val).cdp_vdev_tx_to_fw) as i32));
            (*(vdev)).to_fw = (val).cdp_vdev_tx_to_fw;
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: set mac addr, old mac addr%pM new mac addr: %pM for vdev %d\0".as_ptr()) as *const u8), ((b"dp_set_vdev_param\0".as_ptr()) as *const u8), (((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8), (((&raw mut (val).mac_addr)) as *mut u8), (((*(vdev)).vdev_id) as i32));
            qdf_mem_copy((((((((((&raw mut ((*(vdev)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (val).mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            dp_monitor_set_chan_num(vdev, (val).cdp_vdev_param_monitor_chan);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            chan_band = wlan_reg_freq_to_band((val).cdp_vdev_param_mon_freq);
            dp_monitor_set_chan_freq(vdev, (val).cdp_vdev_param_mon_freq);
            dp_monitor_set_chan_band(vdev, chan_band);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: eapol_over_control_port_disable %d for vdev(%pK) id(%d)\0".as_ptr()) as *const u8), ((b"dp_set_vdev_param\0".as_ptr()) as *const u8), dsoc, (((val).cdp_eapol_over_control_port_disable) as i32), vdev, (((*(vdev)).vdev_id) as i32));
            (*(vdev)).eapol_over_control_port_disable = (val).cdp_eapol_over_control_port_disable;
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            if (((*(vdev)).opmode) == ((((7 as i32)) as u32))) {
                dp_set_passthru_vdev_freq(vdev, (val).cdp_passthru_vdev_freq);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    dp_tx_vdev_update_search_flags(vdev);
    ((((*(dsoc)).arch_ops).txrx_set_vdev_param).unwrap_unchecked())(dsoc, vdev, param, val);
    dp_pdev_update_fast_rx_flag(dsoc, (*(vdev)).pdev);
    dp_vdev_unref_delete(dsoc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 9620
unsafe extern "C" fn dp_update_mlo_vdev_for_tdls(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut param: u32, mut val: cdp_config_param_t) {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut tmp_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut mld_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut pri_vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut pri_vdev_id: u8 = 0 as u8;
    '__lbl_comp_ret: {
        soc = ((cdp_soc) as *mut dp_soc);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        pri_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
        pri_vdev_id = (((255 as i32)) as u8);
        if ((param) != ((((6 as i32)) as u32))) {
            return;
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: update TDLS flag for vdev_id %d, val %d\0".as_ptr()) as *const u8), ((b"dp_update_mlo_vdev_for_tdls\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((val).cdp_vdev_param_tdls_flags) as i32));
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((21 as i32)) as u32));
        if (((!(!(vdev).is_null()))) || ((((*(vdev)).opmode) != ((((3 as i32)) as u32))))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vdev is not as expected for TDLS\0".as_ptr()) as *const u8), ((b"dp_update_mlo_vdev_for_tdls\0".as_ptr()) as *const u8));
            break '__lbl_comp_ret;
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_update_mlo_vdev_for_tdls\0".as_ptr()) as *const u8));
        {
            peer = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = tmp_peer; peer = __v; __v }; }
                if !(((!(peer).is_null()) && (({ { let __v: *mut dp_peer = ((*(peer)).peer_list_elem).tqe_next; tmp_peer = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
                if ((dp_peer_get_ref(soc, peer, (((12 as i32)) as u32))) == ((0 as u32))) {
                    if (((((*(peer)).peer_type) == ((((1 as i32)) as u32)))) && (!((*(peer)).mld_peer).is_null())) {
                        mld_peer = (*(peer)).mld_peer;
                        pri_vdev_id = (*((*(mld_peer)).vdev)).vdev_id;
                        dp_peer_unref_delete(peer, (((12 as i32)) as u32));
                        break '__kf_loop_1;
                    }
                    dp_peer_unref_delete(peer, (((12 as i32)) as u32));
                }
            }
        }
        qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
        if ((((pri_vdev_id) as i32)) != ((255 as i32))) {
            pri_vdev = dp_vdev_get_ref_by_id(soc, pri_vdev_id, (((21 as i32)) as u32));
        }
        if ((!(pri_vdev).is_null()) && (((pri_vdev) != (vdev)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: primary vdev [%d] %pK different from vdev [%d] %pK\0".as_ptr()) as *const u8), ((b"dp_update_mlo_vdev_for_tdls\0".as_ptr()) as *const u8), (((*(pri_vdev)).vdev_id) as i32), pri_vdev, (((*(vdev)).vdev_id) as i32), vdev);
            dp_set_vdev_param(cdp_soc, (*(pri_vdev)).vdev_id, (((6 as i32)) as u32), val);
        }
    } // label: comp_ret
    if !(pri_vdev).is_null() {
        dp_vdev_unref_delete(soc, pri_vdev, (((21 as i32)) as u32));
    }
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, (((21 as i32)) as u32));
    }
}

// source line 9684
unsafe extern "C" fn dp_set_vdev_param_wrapper(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut param: u32, mut val: cdp_config_param_t) -> u32 {
    dp_update_mlo_vdev_for_tdls(cdp_soc, vdev_id, param, val);
    return dp_set_vdev_param(cdp_soc, vdev_id, param, val);
}

// source line 9711
unsafe extern "C" fn dp_rx_peer_metadata_ver_update(mut soc: *mut dp_soc, mut peer_md_ver: u8) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rx_peer_metadata version %d\0".as_ptr()) as *const u8), ((b"dp_rx_peer_metadata_ver_update\0".as_ptr()) as *const u8), ((peer_md_ver) as i32));
    match ((((peer_md_ver) as i32)) as i128) {
        0 => '__kf_sw_1: {
            (*(soc)).htt_peer_id_s = (0 as u8);
            (*(soc)).htt_peer_id_m = (((65535 as i32)) as u32);
            (*(soc)).htt_vdev_id_s = (((16 as i32)) as u8);
            (*(soc)).htt_vdev_id_m = (((16711680 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(soc)).htt_peer_id_s = (0 as u8);
            (*(soc)).htt_peer_id_m = (((8191 as i32)) as u32);
            (*(soc)).htt_vdev_id_s = (((16 as i32)) as u8);
            (*(soc)).htt_vdev_id_m = (((16711680 as i32)) as u32);
            (*(soc)).htt_mld_peer_valid_s = (((13 as i32)) as u8);
            (*(soc)).htt_mld_peer_valid_m = (((8192 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(soc)).htt_peer_id_s = (0 as u8);
            (*(soc)).htt_peer_id_m = (((8191 as i32)) as u32);
            (*(soc)).htt_vdev_id_s = (((14 as i32)) as u8);
            (*(soc)).htt_vdev_id_m = (((4177920 as i32)) as u32);
            (*(soc)).htt_mld_peer_valid_s = (((13 as i32)) as u8);
            (*(soc)).htt_mld_peer_valid_m = (((8192 as i32)) as u32);
            (*(soc)).htt_logical_link_id_s = (((22 as i32)) as u8);
            (*(soc)).htt_logical_link_id_m = (((62914560 as i32)) as u32);
            (*(soc)).htt_opt_dp_ctrl_refill_s = (((29 as i32)) as u8);
            (*(soc)).htt_opt_dp_ctrl_refill_m = (((536870912 as i32)) as u32);
            (*(soc)).htt_passthru_pkt_s = (((30 as i32)) as u8);
            (*(soc)).htt_passthru_pkt_m = (((1073741824 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(soc)).htt_peer_id_s = (0 as u8);
            (*(soc)).htt_peer_id_m = (((8191 as i32)) as u32);
            (*(soc)).htt_vdev_id_s = (((14 as i32)) as u8);
            (*(soc)).htt_vdev_id_m = (((4177920 as i32)) as u32);
            (*(soc)).htt_mld_peer_valid_s = (((13 as i32)) as u8);
            (*(soc)).htt_mld_peer_valid_m = (((8192 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invliad rx_peer_metadata version %d\0".as_ptr()) as *const u8), ((b"dp_rx_peer_metadata_ver_update\0".as_ptr()) as *const u8), ((peer_md_ver) as i32));
            break '__kf_sw_1;
        },
    }
    (*(soc)).rx_peer_metadata_ver = peer_md_ver;
}

// source line 9779
#[inline(always)]
unsafe extern "C" fn dp_set_passthru_ampdu_feature(mut soc: *mut dp_soc, mut passthru_ampdu_support: bool) {
}

// source line 9794
unsafe extern "C" fn dp_set_psoc_param(mut cdp_soc: *mut cdp_soc_t, mut param: u32, mut val: cdp_config_param_t) -> u32 {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (*(soc)).wlan_cfg_ctx;
    match ((param) as i128) {
        0 => '__kf_sw_1: {
            (*(soc)).peerstats_enabled = (val).cdp_psoc_param_en_rate_stats;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            wlan_cfg_set_dp_soc_nss_cfg(wlan_cfg_ctx, (val).cdp_psoc_param_en_nss_cfg);
            match (((val).cdp_psoc_param_en_nss_cfg) as i128) {
                0 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                1 | 3 | 7 => '__kf_sw_2: {
                    wlan_cfg_set_num_tx_desc_pool(wlan_cfg_ctx, (0 as i32));
                    wlan_cfg_set_num_tx_ext_desc_pool(wlan_cfg_ctx, (0 as i32));
                    wlan_cfg_set_num_tx_desc(wlan_cfg_ctx, (0 as i32));
                    wlan_cfg_set_num_tx_spl_desc((*(soc)).wlan_cfg_ctx, (0 as i32));
                    wlan_cfg_set_num_tx_ext_desc(wlan_cfg_ctx, (0 as i32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid offload config %d\0".as_ptr()) as *const u8), ((b"dp_set_psoc_param\0".as_ptr()) as *const u8), soc, (val).cdp_psoc_param_en_nss_cfg);
                },
            }
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: nss-wifi<0> nss config is enabled\0".as_ptr()) as *const u8), ((b"dp_set_psoc_param\0".as_ptr()) as *const u8), soc);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(soc)).preferred_hw_mode = (((val).cdp_psoc_param_preferred_hw_mode) as u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*((*(soc)).wlan_cfg_ctx)).ipa_enabled = (val).cdp_ipa_enabled;
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            wlan_cfg_set_vdev_stats_hw_offload_config(wlan_cfg_ctx, (val).cdp_psoc_param_vdev_stats_hw_offload);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            wlan_cfg_set_sawf_config(wlan_cfg_ctx, (val).cdp_sawf_enabled);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            dp_umac_rst_skel_enable_update(soc, (val).cdp_umac_rst_skel);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            dp_umac_reset_stats_print(soc);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wlan_cfg_set_sawf_stats_config(wlan_cfg_ctx, (val).cdp_sawf_stats);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            dp_rx_peer_metadata_ver_update(soc, (val).cdp_peer_metadata_ver);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            wlan_cfg_set_num_tx_desc(wlan_cfg_ctx, (val).cdp_tx_desc_num);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            wlan_cfg_set_num_tx_ext_desc(wlan_cfg_ctx, (val).cdp_tx_ext_desc_num);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            wlan_cfg_set_tx_ring_size(wlan_cfg_ctx, (val).cdp_tx_ring_size);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            wlan_cfg_set_tx_comp_ring_size(wlan_cfg_ctx, (val).cdp_tx_comp_ring_size);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            wlan_cfg_set_dp_soc_rx_sw_desc_num(wlan_cfg_ctx, (val).cdp_rx_sw_desc_num);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            wlan_cfg_set_reo_dst_ring_size(wlan_cfg_ctx, (val).cdp_reo_dst_ring_size);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            wlan_cfg_set_dp_soc_rxdma_refill_ring_size(wlan_cfg_ctx, (val).cdp_rxdma_refill_ring_size);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            wlan_cfg_set_rx_refill_buf_pool_size(wlan_cfg_ctx, (val).cdp_rx_refill_buf_pool_size);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            wlan_cfg_set_ast_indication_disable(wlan_cfg_ctx, (val).cdp_ast_indication_disable);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            (*(soc)).dp_debug_log_en = (val).cdp_psoc_param_dp_debug_log;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            ((*(soc)).features).fw_support_ml_monitor = (val).cdp_fw_support_ml_mon;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FW support ML mon: %d\0".as_ptr()) as *const u8), ((b"dp_set_psoc_param\0".as_ptr()) as *const u8), ((((*(soc)).features).fw_support_ml_monitor) as i32));
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            (*(soc)).mon_flags = (((val).cdp_monitor_flag) as u32);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: monior interface flags: 0x%x\0".as_ptr()) as *const u8), ((b"dp_set_psoc_param\0".as_ptr()) as *const u8), (*(soc)).mon_flags);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            (*(soc)).scan_radio_support = (val).cdp_scan_radio_support;
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            ((*(soc)).features).vdev_tx_nss_support = (val).cdp_tx_vdev_nss_support;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FW supports Tx Vdev NSS report: %d\0".as_ptr()) as *const u8), ((b"dp_set_psoc_param\0".as_ptr()) as *const u8), ((((*(soc)).features).vdev_tx_nss_support) as i32));
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            ((*(soc)).features).dyn_resource_mgr_support = (val).cdp_dyn_resource_mgr_support;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Dynamic resource manager support: %u\0".as_ptr()) as *const u8), ((b"dp_set_psoc_param\0".as_ptr()) as *const u8), ((((*(soc)).features).dyn_resource_mgr_support) as i32));
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            dp_set_passthru_ampdu_feature(soc, (val).cdp_passthru_ampdu_support);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 9962
unsafe extern "C" fn dp_get_mldev_mode(mut cdp_soc: *mut dp_soc) -> u8 {
    return (((255 as i32)) as u8);
}

// source line 9976
unsafe extern "C" fn dp_get_psoc_param(mut cdp_soc: *mut cdp_soc_t, mut param: u32, mut val: *mut cdp_config_param_t) -> u32 {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    let mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    if (!(!(soc).is_null())) {
        return (((16 as i32)) as u32);
    }
    wlan_cfg_ctx = (*(soc)).wlan_cfg_ctx;
    match ((param) as i128) {
        0 => '__kf_sw_1: {
            (*(val)).cdp_psoc_param_en_rate_stats = (*(soc)).peerstats_enabled;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(val)).cdp_psoc_param_pext_stats = wlan_cfg_is_peer_ext_stats_enabled(wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(val)).cdp_psoc_param_vdev_stats_hw_offload = wlan_cfg_get_vdev_stats_hw_offload_config(wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(val)).cdp_umac_rst_skel = dp_umac_rst_skel_enable_get(soc);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            (*(val)).hal_soc_hdl = (((*(soc)).hal_soc) as *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            (*(val)).cdp_tx_desc_num = wlan_cfg_get_num_tx_desc(wlan_cfg_ctx, (65535 as i32));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            (*(val)).cdp_tx_ext_desc_num = wlan_cfg_get_num_tx_ext_desc(wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            (*(val)).cdp_tx_ring_size = wlan_cfg_tx_ring_size(wlan_cfg_ctx, (65535 as i32));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            (*(val)).cdp_tx_comp_ring_size = wlan_cfg_tx_comp_ring_size(wlan_cfg_ctx, (65535 as i32));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*(val)).cdp_rx_sw_desc_num = wlan_cfg_get_dp_soc_rx_sw_desc_num(wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            (*(val)).cdp_reo_dst_ring_size = wlan_cfg_get_reo_dst_ring_size(wlan_cfg_ctx, (65535 as i32));
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            (*(val)).cdp_rxdma_refill_ring_size = wlan_cfg_get_dp_soc_rxdma_refill_ring_size(wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            (*(val)).cdp_rx_refill_buf_pool_size = wlan_cfg_get_rx_refill_buf_pool_size(wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            ((*(val)).fisa_params).fisa_fst_size = ((wlan_cfg_get_rx_flow_search_table_size((*(soc)).wlan_cfg_ctx)) as u32);
            ((*(val)).fisa_params).rx_flow_max_search = ((wlan_cfg_rx_fst_get_max_search((*(soc)).wlan_cfg_ctx)) as u16);
            ((*(val)).fisa_params).rx_toeplitz_hash_key = wlan_cfg_rx_fst_get_hash_key((*(soc)).wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (*(val)).rx_pkt_tlv_size = (*(soc)).rx_pkt_tlv_size;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            (*(val)).cdp_psoc_param_mlo_oper_mode = dp_get_mldev_mode(soc);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            (*(val)).cdp_psoc_param_jitter_stats = wlan_cfg_is_peer_jitter_stats_enabled((*(soc)).wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            (*(val)).cdp_psoc_param_dp_debug_log = (*(soc)).dp_debug_log_en;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            (*(val)).cdp_fw_support_ml_mon = ((*(soc)).features).fw_support_ml_monitor;
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            (*(val)).cdp_reo_rings_mapping = wlan_cfg_get_reo_rings_mapping((*(soc)).wlan_cfg_ctx);
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            (*(val)).cdp_monitor_flag = (((*(soc)).mon_flags) as u8);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            (*(val)).cdp_tx_vdev_nss_support = ((*(soc)).features).vdev_tx_nss_support;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid param: %u\0".as_ptr()) as *const u8), ((b"dp_get_psoc_param\0".as_ptr()) as *const u8), param);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 10094
unsafe extern "C" fn dp_set_vdev_dscp_tid_map_wifi3(mut cdp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut map_id: u8) -> u32 {
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(cdp_soc);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if !(vdev).is_null() {
        (*(vdev)).dscp_tid_map_id = map_id;
        (val).cdp_vdev_param_dscp_tid_map_id = map_id;
        ((((*(soc)).arch_ops).txrx_set_vdev_param).unwrap_unchecked())(soc, vdev, (((22 as i32)) as u32), val);
        if (((((*(vdev)).dscp_tid_map_id) as i32)) < ((((*(soc)).num_hw_dscp_tid_map) as i32))) {
            { let __lp = ((&raw mut (*(vdev)).skip_sw_tid_classification)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut (*(vdev)).skip_sw_tid_classification)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u8))); *__lp = __nv; __nv };
        }
        dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 10124
unsafe extern "C" fn dp_txrx_get_ratekbps(mut preamb: i32, mut mcs: i32, mut htflag: i32, mut gintval: i32) -> i32 {
    let mut rix: u32 = 0 as u32;
    let mut ratecode: u16 = 0 as u16;
    let mut punc_mode: u32 = (0 as u32);
    return ((dp_getrateindex(((gintval) as u32), ((mcs) as u16), (((1 as i32)) as u8), ((preamb) as u8), (((1 as i32)) as u8), ((punc_mode) as u8), (((&raw mut (rix))) as *mut u32), (((&raw mut (ratecode))) as *mut u16))) as i32);
}

// source line 10152
unsafe extern "C" fn dp_txrx_get_pdev_stats(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut pdev_stats: *mut cdp_pdev_stats) -> u32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    dp_aggregate_pdev_stats(pdev);
    qdf_mem_copy(((pdev_stats) as *mut core::ffi::c_void), (((((&raw mut (*(pdev)).stats)) as *mut cdp_pdev_stats)) as *const core::ffi::c_void), (((81128u64)) as u32));
    return (0 as u32);
}

// source line 10175
unsafe extern "C" fn dp_txrx_update_vdev_me_stats(mut vdev: *mut dp_vdev, mut buf: *mut core::ffi::c_void, mut xmit_type: u8) {
    let mut host_stats: *mut cdp_tx_ingress_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tx_ingress_stats);
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid host stats buf\0".as_ptr()) as *const u8), ((b"dp_txrx_update_vdev_me_stats\0".as_ptr()) as *const u8), (*((*(vdev)).pdev)).soc);
        return;
    }
    host_stats = ((buf) as *mut cdp_tx_ingress_stats);
    {
        {
            if core::hint::likely(!(vdev).is_null()) {
                { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).mcast_en).mcast_pkt).num)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(host_stats)).mcast_en).mcast_pkt).num); *__lp = __nv; __nv };
            }
        }
        {
            if core::hint::likely(!(vdev).is_null()) {
                { let __lp = ((&raw mut ((((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).mcast_en).mcast_pkt).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(host_stats)).mcast_en).mcast_pkt).bytes); *__lp = __nv; __nv };
            }
        }
    }
    {
        if core::hint::likely(!(vdev).is_null()) {
            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).mcast_en).dropped_map_error)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(host_stats)).mcast_en).dropped_map_error); *__lp = __nv; __nv };
        }
    }
    {
        if core::hint::likely(!(vdev).is_null()) {
            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).mcast_en).dropped_self_mac)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(host_stats)).mcast_en).dropped_self_mac); *__lp = __nv; __nv };
        }
    }
    {
        if core::hint::likely(!(vdev).is_null()) {
            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).mcast_en).dropped_send_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(host_stats)).mcast_en).dropped_send_fail); *__lp = __nv; __nv };
        }
    }
    {
        if core::hint::likely(!(vdev).is_null()) {
            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).mcast_en).ucast)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(host_stats)).mcast_en).ucast); *__lp = __nv; __nv };
        }
    }
    {
        if core::hint::likely(!(vdev).is_null()) {
            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).mcast_en).fail_seg_alloc)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(host_stats)).mcast_en).fail_seg_alloc); *__lp = __nv; __nv };
        }
    }
    {
        if core::hint::likely(!(vdev).is_null()) {
            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).mcast_en).clone_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(host_stats)).mcast_en).clone_fail); *__lp = __nv; __nv };
        }
    }
}

// source line 10211
unsafe extern "C" fn dp_txrx_update_vdev_igmp_me_stats(mut vdev: *mut dp_vdev, mut buf: *mut core::ffi::c_void, mut xmit_type: u8) {
    let mut host_stats: *mut cdp_tx_ingress_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_tx_ingress_stats);
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid host stats buf\0".as_ptr()) as *const u8), ((b"dp_txrx_update_vdev_igmp_me_stats\0".as_ptr()) as *const u8), (*((*(vdev)).pdev)).soc);
        return;
    }
    host_stats = ((buf) as *mut cdp_tx_ingress_stats);
    {
        if core::hint::likely(!(vdev).is_null()) {
            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).igmp_mcast_en).igmp_rcvd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(host_stats)).igmp_mcast_en).igmp_rcvd); *__lp = __nv; __nv };
        }
    }
    {
        if core::hint::likely(!(vdev).is_null()) {
            { let __lp = ((&raw mut (((*((((&raw mut ((*(vdev)).stats).tx_i)) as *mut cdp_tx_ingress_stats)).wrapping_offset((xmit_type) as isize))).igmp_mcast_en).igmp_ucast_converted)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(host_stats)).igmp_mcast_en).igmp_ucast_converted); *__lp = __nv; __nv };
        }
    }
}

// source line 10238
unsafe extern "C" fn dp_txrx_update_vdev_host_stats(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut buf: *mut core::ffi::c_void, mut stats_id: u16, mut xmit_type: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid vdev handle\0".as_ptr()) as *const u8), ((b"dp_txrx_update_vdev_host_stats\0".as_ptr()) as *const u8), soc);
        return (((16 as i32)) as u32);
    }
    match ((((stats_id) as i32)) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dp_txrx_update_vdev_me_stats(vdev, buf, xmit_type);
            dp_txrx_update_vdev_igmp_me_stats(vdev, buf, xmit_type);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Invalid stats_id %d\0".as_ptr()) as *const u8), ((b"dp_txrx_update_vdev_host_stats\0".as_ptr()) as *const u8), ((stats_id) as i32));
            break '__kf_sw_1;
        },
    }
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 10278
unsafe extern "C" fn dp_txrx_get_peer_stats_wrapper(mut soc: *mut cdp_soc_t, mut peer_stats: *mut cdp_peer_stats, mut peer_info: cdp_peer_info) -> u32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    peer = dp_peer_hash_find_wrapper(((soc) as *mut dp_soc), (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    qdf_mem_zero(((peer_stats) as *mut core::ffi::c_void), (((4032u64)) as u32));
    if (!(!(peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    dp_get_peer_stats(peer, peer_stats);
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 10309
unsafe extern "C" fn dp_txrx_get_peer_stats(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut peer_stats: *mut cdp_peer_stats) -> u32 {
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((3 as i32)) as u32);
}
 };
    return dp_txrx_get_peer_stats_wrapper(soc, peer_stats, peer_info);
}

// source line 10332
unsafe extern "C" fn dp_txrx_get_peer_stats_based_on_peer_type(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut peer_stats: *mut cdp_peer_stats, mut peer_type: u32) -> u32 {
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = peer_type;
}
 };
    return dp_txrx_get_peer_stats_wrapper(soc, peer_stats, peer_info);
}

// source line 10355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_per_link_peer_stats(mut peer: *mut dp_peer, mut peer_stats: *mut cdp_peer_stats, mut peer_type: u32, mut num_link: u8) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut min_num_links: u8 = 0 as u8;
    let mut link_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut link_peers_info: dp_mld_link_peers = core::mem::zeroed::<dp_mld_link_peers>();
    let mut soc: *mut dp_soc = (*((*((*(peer)).vdev)).pdev)).soc;
    dp_get_peer_calibr_stats(peer, peer_stats);
    dp_get_peer_basic_stats(peer, peer_stats);
    dp_get_peer_tx_per(peer_stats);
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        dp_get_link_peers_ref_from_mld_peer(soc, peer, (((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((8 as i32)) as u32));
        if (((((link_peers_info).num_links) as i32)) > (((num_link) as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Req stats of %d link. less than total link %d\0".as_ptr()) as *const u8), ((b"dp_get_per_link_peer_stats\0".as_ptr()) as *const u8), ((num_link) as i32), (((link_peers_info).num_links) as i32));
        }
        min_num_links = (((if ((((num_link) as i32)) < ((((link_peers_info).num_links) as i32))) { ((num_link) as i32) } else { (((link_peers_info).num_links) as i32) })) as u8);
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((min_num_links) as i32)))) { break '__kf_loop_1; }
                link_peer = (*((((&raw mut (link_peers_info).link_peers)) as *mut *mut dp_peer)).wrapping_offset((i) as isize));
                if core::hint::unlikely((!(!(link_peer).is_null()))) {
                    continue '__kf_loop_1;
                }
                dp_get_peer_per_pkt_stats(link_peer, ((((peer_stats).wrapping_offset((i) as isize))) as *mut cdp_peer_stats));
                dp_get_peer_extd_stats(link_peer, ((((peer_stats).wrapping_offset((i) as isize))) as *mut cdp_peer_stats));
            }
        }
        dp_release_link_peers_ref((((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((8 as i32)) as u32));
    } else {
        dp_get_peer_per_pkt_stats(peer, peer_stats);
        dp_get_peer_extd_stats(peer, peer_stats);
    }
    return (0 as u32);
}

// source line 10420
unsafe extern "C" fn dp_txrx_get_per_link_peer_stats(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut peer_stats: *mut cdp_peer_stats, mut peer_type: u32, mut num_link: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = peer_type;
}
 };
    peer = dp_peer_hash_find_wrapper(((soc) as *mut dp_soc), (((&raw mut (peer_info))) as *mut cdp_peer_info), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero(((peer_stats) as *mut core::ffi::c_void), (((4032u64)) as u32));
    status = dp_get_per_link_peer_stats(peer, peer_stats, peer_type, num_link);
    dp_peer_unref_delete(peer, (((8 as i32)) as u32));
    return status;
}

// source line 10458
unsafe extern "C" fn dp_txrx_get_peer_stats_param(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut r#type: u32, mut buf: *mut cdp_peer_stats_buf) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peer_info: cdp_peer_info = { let mut __init: cdp_peer_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    { let mut _peer_info: *mut cdp_peer_info = (((&raw mut (peer_info))) as *mut cdp_peer_info);
{
    (*(_peer_info)).vdev_id = vdev_id;
    (*(_peer_info)).mac_addr = peer_mac;
    (*(_peer_info)).mac_addr_is_aligned = ((0 as i32)) != 0;
    (*(_peer_info)).peer_type = (((3 as i32)) as u32);
}
 };
    peer = dp_peer_hash_find_wrapper(((soc) as *mut dp_soc), (((&raw mut (peer_info))) as *mut cdp_peer_info), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((129 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid Peer for Mac %pM\0".as_ptr()) as *const u8), ((b"dp_txrx_get_peer_stats_param\0".as_ptr()) as *const u8), soc, peer_mac);
        return (((16 as i32)) as u32);
    }
    if ((((r#type) >= ((0 as u32)))) && (((r#type) < ((((4 as i32)) as u32))))) {
        ret = dp_txrx_get_peer_per_pkt_stats_param(peer, r#type, buf);
    } else {
        if ((((r#type) >= ((((5 as i32)) as u32)))) && (((r#type) < ((((18 as i32)) as u32))))) {
            ret = dp_txrx_get_peer_extd_stats_param(peer, r#type, buf);
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid stat type requested\0".as_ptr()) as *const u8), ((b"dp_txrx_get_peer_stats_param\0".as_ptr()) as *const u8), soc);
            ret = (((16 as i32)) as u32);
        }
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return ret;
}

// source line 10504
unsafe extern "C" fn dp_txrx_reset_peer_stats(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut peer: *mut dp_peer = dp_peer_get_tgt_peer_hash_find(soc, peer_mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (*(peer)).stats)) as *mut cdp_calibr_stats)) as *mut core::ffi::c_void), (((48u64)) as u32));
    dp_txrx_peer_stats_clr((*(peer)).txrx_peer);
    if (((*(peer)).peer_type) == ((((2 as i32)) as u32))) {
        let mut i: u8 = 0 as u8;
        let mut link_peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
        let mut link_peer_soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
        let mut link_peers_info: dp_mld_link_peers = core::mem::zeroed::<dp_mld_link_peers>();
        dp_get_link_peers_ref_from_mld_peer(soc, peer, (((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((7 as i32)) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((link_peers_info).num_links) as i32)))) { break '__kf_loop_1; }
                link_peer = (*((((&raw mut (link_peers_info).link_peers)) as *mut *mut dp_peer)).wrapping_offset((i) as isize));
                link_peer_soc = (*((*((*(link_peer)).vdev)).pdev)).soc;
                qdf_mem_zero((((((&raw mut (*(link_peer)).stats)) as *mut cdp_calibr_stats)) as *mut core::ffi::c_void), (((48u64)) as u32));
                dp_monitor_peer_reset_stats(link_peer_soc, link_peer);
            }
        }
        dp_release_link_peers_ref((((&raw mut (link_peers_info))) as *mut dp_mld_link_peers), (((7 as i32)) as u32));
    } else {
        dp_monitor_peer_reset_stats(soc, peer);
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return status;
}

// source line 10578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_get_vdev_stats(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut buf: *mut core::ffi::c_void, mut is_aggregate: bool) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev_stats: *mut cdp_vdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev_stats);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((1 as i32)) as u32);
    }
    vdev_stats = ((buf) as *mut cdp_vdev_stats);
    if is_aggregate {
        dp_aggregate_vdev_stats(vdev, ((buf) as *mut cdp_vdev_stats), (0 as u32));
    } else {
        dp_copy_vdev_stats_to_tgt_buf(vdev_stats, (((&raw mut (*(vdev)).stats)) as *mut dp_vdev_stats), (0 as u32));
    }
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 10609
unsafe extern "C" fn dp_get_total_per(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> i32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return (0 as i32);
    }
    dp_aggregate_pdev_stats(pdev);
    if ((((((((*(pdev)).stats).tx).tx_success).num).wrapping_add((((((*(pdev)).stats).tx).retries) as u64)))) == ((0 as u64))) {
        return (0 as i32);
    }
    return ((qdf_do_div((((((((*(pdev)).stats).tx).retries).wrapping_mul((((100 as i32)) as u32)))) as u64), ((((((((*(pdev)).stats).tx).tx_success).num).wrapping_add((((((*(pdev)).stats).tx).retries) as u64)))) as u32))) as i32);
}

// source line 10634
unsafe extern "C" fn dp_txrx_stats_publish(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut buf: *mut cdp_stats_extd) -> i32 {
    let mut req: cdp_txrx_stats_req = { let mut __init: cdp_txrx_stats_req = core::mem::zeroed();
__init.stats = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return (0 as i32);
    }
    if (*(pdev)).pending_fw_stats_response {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: pdev%d: prev req pending\n\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_publish\0".as_ptr()) as *const u8), (((*(pdev)).pdev_id) as i32));
        return (0 as i32);
    }
    dp_aggregate_pdev_stats(pdev);
    (*(pdev)).pending_fw_stats_response = ((1 as i32)) != 0;
    (req).stats = (((1 as i32)) as u32);
    (req).cookie_val = (((8 as u64)) as u32);
    (*(pdev)).fw_stats_tlv_bitmap_rcvd = (0 as u64);
    qdf_event_reset((((&raw mut (*(pdev)).fw_stats_event)) as *mut qdf_evt));
    status = dp_h2t_ext_stats_msg_send(pdev, (req).stats, (req).param0, (req).param1, (req).param2, (req).param3, (0 as i32), (((req).cookie_val) as i32), (0 as u8));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: pdev%d: tx stats req failed\n\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_publish\0".as_ptr()) as *const u8), (((*(pdev)).pdev_id) as i32));
        (*(pdev)).pending_fw_stats_response = ((0 as i32)) != 0;
        return (0 as i32);
    }
    (req).stats = (((2 as i32)) as u32);
    (req).cookie_val = (((8 as u64)) as u32);
    status = dp_h2t_ext_stats_msg_send(pdev, (req).stats, (req).param0, (req).param1, (req).param2, (req).param3, (0 as i32), (((req).cookie_val) as i32), (0 as u8));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: pdev%d: rx stats req failed\n\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_publish\0".as_ptr()) as *const u8), (((*(pdev)).pdev_id) as i32));
        (*(pdev)).pending_fw_stats_response = ((0 as i32)) != 0;
        return (0 as i32);
    }
    if (!(((*(pdev)).fw_stats_event).done)) {
        status = qdf_wait_single_event((((&raw mut (*(pdev)).fw_stats_event)) as *mut qdf_evt), (((100 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            if ((status) == ((((15 as i32)) as u32))) {
                qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: pdev%d: fw stats timeout. TLVs rcvd 0x%llx\n\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_publish\0".as_ptr()) as *const u8), (((*(pdev)).pdev_id) as i32), (*(pdev)).fw_stats_tlv_bitmap_rcvd);
            }
            (*(pdev)).pending_fw_stats_response = ((0 as i32)) != 0;
            return (0 as i32);
        }
    }
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(pdev)).stats)) as *mut cdp_pdev_stats)) as *const core::ffi::c_void), (((81128u64)) as u32));
    (*(pdev)).pending_fw_stats_response = ((0 as i32)) != 0;
    return (1 as i32);
}

// source line 10711
unsafe extern "C" fn dp_get_obss_stats(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut buf: *mut cdp_pdev_obss_pd_stats_tlv, mut req: *mut cdp_txrx_stats_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (*(pdev)).pending_fw_obss_stats_response {
        return (((3 as i32)) as u32);
    }
    (*(pdev)).pending_fw_obss_stats_response = ((1 as i32)) != 0;
    (*(req)).stats = (((23 as i32)) as u32);
    (*(req)).cookie_val = (((64 as u64)) as u32);
    qdf_event_reset((((&raw mut (*(pdev)).fw_obss_stats_event)) as *mut qdf_evt));
    status = dp_h2t_ext_stats_msg_send(pdev, (*(req)).stats, (*(req)).param0, (*(req)).param1, (*(req)).param2, (*(req)).param3, (0 as i32), (((*(req)).cookie_val) as i32), (*(req)).mac_id);
    if (((0 as u32)) != (status)) {
        (*(pdev)).pending_fw_obss_stats_response = ((0 as i32)) != 0;
        return status;
    }
    status = qdf_wait_single_event((((&raw mut (*(pdev)).fw_obss_stats_event)) as *mut qdf_evt), (((100 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        if ((status) == ((((15 as i32)) as u32))) {
            __qdf_trace_noop((((56 as i32)) as u32), ((b"TIMEOUT_OCCURS\0".as_ptr()) as *const u8));
        }
        (*(pdev)).pending_fw_obss_stats_response = ((0 as i32)) != 0;
        return (((15 as i32)) as u32);
    }
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (((*(pdev)).stats).htt_tx_pdev_stats).obss_pd_stats_tlv)) as *mut cdp_pdev_obss_pd_stats_tlv)) as *const core::ffi::c_void), (((128u64)) as u32));
    (*(pdev)).pending_fw_obss_stats_response = ((0 as i32)) != 0;
    return status;
}

// source line 10764
unsafe extern "C" fn dp_clear_pdev_obss_pd_stats(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut req: *mut cdp_txrx_stats_req) -> u32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    let mut cookie_val: u32 = (0 as u32);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(req)).stats = (0 as u32);
    (*(req)).param0 = (((23 as i32)) as u32);
    (*(req)).param1 = (((1 as i32)) as u32);
    return dp_h2t_ext_stats_msg_send(pdev, (*(req)).stats, (*(req)).param0, (*(req)).param1, (*(req)).param2, (*(req)).param3, (0 as i32), ((cookie_val) as i32), (*(req)).mac_id);
}

// source line 10805
unsafe extern "C" fn dp_set_pdev_dscp_tid_map_wifi3(mut soc_handle: *mut cdp_soc_t, mut pdev_id: u8, mut map_id: u8, mut tos: u8, mut tid: u8) -> u32 {
    let mut dscp: u8 = 0 as u8;
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    dscp = ((((((((tos) as i32)) >> (((2 as i32)) as u32))) & ((63 as i32)))) as u8);
    (*((((((((&raw mut (*(pdev)).dscp_tid_map)) as *mut [u8; 70])).wrapping_offset((map_id) as isize))) as *mut u8)).wrapping_offset((dscp) as isize)) = tid;
    if ((((map_id) as i32)) < ((((*(soc)).num_hw_dscp_tid_map) as i32))) {
        hal_tx_update_dscp_tid((*(soc)).hal_soc, tid, map_id, dscp);
    } else {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 10839
unsafe extern "C" fn dp_sysfs_event_trigger(mut soc: *mut dp_soc, mut cookie_val: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    if ((((cookie_val) as u64)) == ((32 as u64))) {
        if (!(!(soc).is_null())) {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc is NULL\0".as_ptr()) as *const u8), ((b"dp_sysfs_event_trigger\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        status = qdf_wait_single_event((((&raw mut (*((*(soc)).sysfs_config)).sysfs_txrx_fw_request_done)) as *mut qdf_evt), (((3000 as i32)) as u32));
        if ((status) == ((0 as u32))) {
            qdf_trace_msg((((137 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: sysfs_txrx_fw_request_done event completed\0".as_ptr()) as *const u8), ((b"dp_sysfs_event_trigger\0".as_ptr()) as *const u8));
        } else {
            if ((status) == ((((15 as i32)) as u32))) {
                qdf_trace_msg((((137 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: sysfs_txrx_fw_request_done event expired\0".as_ptr()) as *const u8), ((b"dp_sysfs_event_trigger\0".as_ptr()) as *const u8));
            } else {
                qdf_trace_msg((((137 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: sysfs_txrx_fw_request_done event error code %d\0".as_ptr()) as *const u8), ((b"dp_sysfs_event_trigger\0".as_ptr()) as *const u8), status);
            }
        }
    }
    return status;
}

// source line 10877
unsafe extern "C" fn dp_fw_stats_process(mut vdev: *mut dp_vdev, mut req: *mut cdp_txrx_stats_req) -> u32 {
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut stats: u32 = (*(req)).stats;
    let mut mac_id: u8 = (*(req)).mac_id;
    let mut cookie_val: u32 = (0 as u32);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (0 as u32), ((b"VDEV not found\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev = (*(vdev)).pdev;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (0 as u32), ((b"PDEV not found\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    soc = (*(pdev)).soc;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (0 as u32), ((b"soc not found\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((*(req)).cookie_val) as u64)) == ((32 as u64))) {
        cookie_val = (((32 as u64)) as u32);
    }
    if ((stats) == ((0 as u32))) {
        (*(req)).param0 = (((1 as i32)) as u32);
        (*(req)).param1 = (4294967295 as u32);
        (*(req)).param2 = (4294967295 as u32);
        (*(req)).param3 = (4294967295 as u32);
    } else {
        if ((stats) == ((((((17 as i32)) as u8)) as u32))) {
            (*(req)).param0 = (((((((((*(vdev)).vdev_id) as i32)) << (((1 as i32)) as u32))) | ((1 as i32)))) as u32);
        }
    }
    dp_h2t_ext_stats_msg_send(pdev, stats, (*(req)).param0, (*(req)).param1, (*(req)).param2, (*(req)).param3, (0 as i32), ((cookie_val) as i32), mac_id);
    dp_sysfs_event_trigger(soc, cookie_val);
    return (0 as u32);
}

// source line 11077
unsafe extern "C" fn dp_txrx_stats_request(mut soc_handle: *mut cdp_soc_t, mut vdev_id: u8, mut req: *mut cdp_txrx_stats_req) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut host_stats: i32 = 0 as i32;
    let mut fw_stats: i32 = 0 as i32;
    let mut stats: u32 = 0 as u32;
    let mut num_stats: i32 = 0 as i32;
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_fail0: {
        soc = cdp_soc_t_to_dp_soc(soc_handle);
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
        status = (((4 as i32)) as u32);
        if (((!(!(vdev).is_null()))) || ((!(!(req).is_null())))) {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid vdev/req instance\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_request\0".as_ptr()) as *const u8), soc);
            status = (((4 as i32)) as u32);
            break '__lbl_fail0;
        }
        if (((((*(req)).mac_id) as i32)) >= ((1 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac_id: %u request\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_request\0".as_ptr()) as *const u8), (((*(req)).mac_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_fail0;
        }
        stats = (*(req)).stats;
        if ((stats) >= ((((265 as i32)) as u32))) {
            status = (((4 as i32)) as u32);
            break '__lbl_fail0;
        }
        if ((stats) > ((((256 as i32)) as u32))) {
            stats = ((((stats).wrapping_add((((19 as i32)) as u32)))).wrapping_sub((((256 as i32)) as u32)));
        }
        num_stats = (((41 as u64)) as i32);
        if ((stats) >= (((num_stats) as u32))) {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK : Invalid stats option: %d\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_request\0".as_ptr()) as *const u8), soc, stats);
            status = (((4 as i32)) as u32);
            break '__lbl_fail0;
        }
        (*(req)).stats = stats;
        fw_stats = (*((((((((&raw const (dp_stats_mapping_table))) as *mut [i32; 2])).wrapping_offset((stats) as isize))) as *const i32)).wrapping_offset(((0 as i32)) as isize));
        host_stats = (*((((((((&raw const (dp_stats_mapping_table))) as *mut [i32; 2])).wrapping_offset((stats) as isize))) as *const i32)).wrapping_offset(((1 as i32)) as isize));
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: stats: %u fw_stats_type: %d host_stats: %d\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_request\0".as_ptr()) as *const u8), stats, fw_stats, host_stats);
        if ((fw_stats) != (((-1i128) as i32))) {
            (*(req)).stats = ((fw_stats) as u32);
            status = dp_fw_stats_process(vdev, req);
        } else {
            if ((((host_stats) != (((-1i128) as i32)))) && (((host_stats) <= ((19 as i32))))) {
                status = ((dp_print_host_stats(vdev, req, soc)) as u32);
            } else {
                qdf_trace_msg((((137 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: Wrong Input for TxRx Stats\0".as_ptr()) as *const u8), ((b"dp_txrx_stats_request\0".as_ptr()) as *const u8), soc);
            }
        }
    } // label: fail0
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 11151
unsafe extern "C" fn dp_soc_notify_asserted_soc(mut psoc: *mut cdp_soc_t) -> u32 {
    let mut soc: *mut dp_soc = ((psoc) as *mut dp_soc);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: soc is NULL\0".as_ptr()) as *const u8), ((b"dp_soc_notify_asserted_soc\0".as_ptr()) as *const u8), soc);
        return (((4 as i32)) as u32);
    }
    if (((*(soc)).arch_ops).mlo_umac_reset_notify_asserted_soc).is_some() {
        return ((((*(soc)).arch_ops).mlo_umac_reset_notify_asserted_soc).unwrap_unchecked())(soc);
    }
    return (((4 as i32)) as u32);
}

// source line 11197
#[inline(always)]
unsafe extern "C" fn dp_print_tx_page_pool_stats(mut soc: *mut dp_soc) {
}

// source line 11203
unsafe extern "C" fn dp_print_rx_page_pool_stats(mut soc: *mut dp_soc) {
    let mut rx_pp: *mut dp_rx_page_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_page_pool);
    let mut print_once: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    if (!(wlan_cfg_get_dp_rx_buffer_recycle((*(soc)).wlan_cfg_ctx))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            rx_pp = (((((((&raw mut (*(soc)).rx_pp)) as *mut dp_rx_page_pool)).wrapping_offset((i) as isize))) as *mut dp_rx_page_pool);
            if (!((*(rx_pp)).page_pool_init)) {
                continue '__kf_loop_1;
            }
            if (!(print_once)) {
                print_once = ((1 as i32)) != 0;
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Rx page pool stats:\0".as_ptr()) as *const u8), ((b"dp_print_rx_page_pool_stats\0".as_ptr()) as *const u8));
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Pool id %d: success: %llu failure %llu\0".as_ptr()) as *const u8), ((b"dp_print_rx_page_pool_stats\0".as_ptr()) as *const u8), i, (*(rx_pp)).alloc_success, (*(rx_pp)).alloc_fail);
        }
    }
}

// source line 11233
unsafe extern "C" fn dp_print_page_pool_stats(mut soc: *mut dp_soc) {
    dp_print_tx_page_pool_stats(soc);
    dp_print_rx_page_pool_stats(soc);
}

// source line 11250
unsafe extern "C" fn dp_txrx_dump_stats(mut psoc: *mut cdp_soc_t, mut value: u16, mut level: u32) -> u32 {
    let mut soc: *mut dp_soc = ((psoc) as *mut dp_soc);
    let mut status: u32 = (0 as u32);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: soc is NULL\0".as_ptr()) as *const u8), ((b"dp_txrx_dump_stats\0".as_ptr()) as *const u8), soc);
        return (((4 as i32)) as u32);
    }
    match ((((value) as i32)) as i128) {
        1 => '__kf_sw_1: {
            dp_txrx_path_stats(soc);
            dp_print_soc_interrupt_stats(soc);
            dp_print_reg_write_stats(soc);
            dp_pdev_print_tx_delay_stats(soc);
            dp_dump_srng_high_wm_stats(soc, (8193 as u64));
            if ((*(((*(soc)).cdp_soc).ol_ops)).dp_print_fisa_stats).is_some() {
                (((*(((*(soc)).cdp_soc).ol_ops)).dp_print_fisa_stats).unwrap_unchecked())((0 as u32));
            }
            dp_print_page_pool_stats(soc);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            dp_print_per_ring_stats(soc);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dp_print_tso_stats(soc, level);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((level) == ((((1 as i32)) as u32))) {
                cdp_dump_flow_pool_info(((soc) as *mut cdp_soc_t));
            } else {
                dp_tx_dump_flow_pool_info_compact(soc);
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            dp_print_napi_stats(soc);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            if ((*(((*(soc)).cdp_soc).ol_ops)).dp_print_fisa_stats).is_some() {
                (((*(((*(soc)).cdp_soc).ol_ops)).dp_print_fisa_stats).unwrap_unchecked())((((2 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            dp_print_swlm_stats(soc);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            dp_pdev_print_tx_delay_stats(soc);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            wlan_dp_lapb_display_stats(soc);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 11330
unsafe extern "C" fn dp_sysfs_get_stat_type(mut soc: *mut dp_soc, mut mac_id: *mut u32, mut stat_type: *mut u32) {
    qdf_spinlock_acquire((((&raw mut (*((*(soc)).sysfs_config)).rw_stats_lock)) as *mut qdf_spinlock));
    (*(stat_type)) = (*((*(soc)).sysfs_config)).stat_type_requested;
    (*(mac_id)) = (*((*(soc)).sysfs_config)).mac_id;
    qdf_spinlock_release((((&raw mut (*((*(soc)).sysfs_config)).rw_stats_lock)) as *mut qdf_spinlock));
}

// source line 11341
unsafe extern "C" fn dp_sysfs_update_config_buf_params(mut soc: *mut dp_soc, mut curr_len: u32, mut max_buf_len: u32, mut buf: *mut u8) {
    qdf_spinlock_acquire((((&raw mut (*((*(soc)).sysfs_config)).sysfs_write_user_buffer)) as *mut qdf_spinlock));
    (*((*(soc)).sysfs_config)).buf = buf;
    (*((*(soc)).sysfs_config)).curr_buffer_length = ((curr_len) as u16);
    (*((*(soc)).sysfs_config)).max_buffer_length = ((max_buf_len) as u16);
    qdf_spinlock_release((((&raw mut (*((*(soc)).sysfs_config)).sysfs_write_user_buffer)) as *mut qdf_spinlock));
}

// source line 11355
unsafe extern "C" fn dp_sysfs_fill_stats(mut soc_hdl: *mut cdp_soc_t, mut buf: *mut u8, mut buf_size: u32) -> u32 {
    let mut mac_id: u32 = (0 as u32);
    let mut stat_type: u32 = (0 as u32);
    let mut fw_stats: u32 = (0 as u32);
    let mut host_stats: u32 = (0 as u32);
    let mut stats: u32 = 0 as u32;
    let mut req: cdp_txrx_stats_req = core::mem::zeroed::<cdp_txrx_stats_req>();
    let mut num_stats: u32 = 0 as u32;
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    if (!(!(soc_hdl).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: soc_hdl is NULL\0".as_ptr()) as *const u8), ((b"dp_sysfs_fill_stats\0".as_ptr()) as *const u8), soc_hdl);
        return (((4 as i32)) as u32);
    }
    soc = cdp_soc_t_to_dp_soc(soc_hdl);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: soc is NULL\0".as_ptr()) as *const u8), ((b"dp_sysfs_fill_stats\0".as_ptr()) as *const u8), soc);
        return (((4 as i32)) as u32);
    }
    dp_sysfs_get_stat_type(soc, (((&raw mut (mac_id))) as *mut u32), (((&raw mut (stat_type))) as *mut u32));
    stats = stat_type;
    if ((stats) >= ((((265 as i32)) as u32))) {
        qdf_trace_msg((((137 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: sysfs stat type requested is invalid\0".as_ptr()) as *const u8), ((b"dp_sysfs_fill_stats\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((stats) > ((((265 as i32)) as u32))) {
        stats = ((((stats).wrapping_add((((19 as i32)) as u32)))).wrapping_sub((((256 as i32)) as u32)));
    }
    num_stats = (((41 as u64)) as u32);
    if ((stats) >= (num_stats)) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK : Invalid stats option: %d, max num stats: %d\0".as_ptr()) as *const u8), ((b"dp_sysfs_fill_stats\0".as_ptr()) as *const u8), soc, stats, num_stats);
        return (((4 as i32)) as u32);
    }
    fw_stats = (((*((((((((&raw const (dp_stats_mapping_table))) as *mut [i32; 2])).wrapping_offset((stats) as isize))) as *const i32)).wrapping_offset(((0 as i32)) as isize))) as u32);
    host_stats = (((*((((((((&raw const (dp_stats_mapping_table))) as *mut [i32; 2])).wrapping_offset((stats) as isize))) as *const i32)).wrapping_offset(((1 as i32)) as isize))) as u32);
    (req).stats = stat_type;
    (req).mac_id = ((mac_id) as u8);
    qdf_mutex_acquire((((&raw mut (*((*(soc)).sysfs_config)).sysfs_read_lock)) as *mut qdf_lock_s));
    if ((fw_stats) != (((((-1i128) as i32)) as u32))) {
        (req).cookie_val = (((32 as u64)) as u32);
    } else {
        if ((((host_stats) != (((((-1i128) as i32)) as u32)))) && (((host_stats) <= ((((19 as i32)) as u32))))) {
            (req).cookie_val = (0 as u32);
            (*((*(soc)).sysfs_config)).process_id = qdf_get_current_pid();
            (*((*(soc)).sysfs_config)).printing_mode = (((1 as i32)) as u32);
        }
    }
    dp_sysfs_update_config_buf_params(soc, (0 as u32), buf_size, buf);
    dp_txrx_stats_request(soc_hdl, ((mac_id) as u8), (((&raw mut (req))) as *mut cdp_txrx_stats_req));
    (*((*(soc)).sysfs_config)).process_id = (0 as i32);
    (*((*(soc)).sysfs_config)).printing_mode = (0 as u32);
    dp_sysfs_update_config_buf_params(soc, (0 as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    qdf_mutex_release((((&raw mut (*((*(soc)).sysfs_config)).sysfs_read_lock)) as *mut qdf_lock_s));
    return (0 as u32);
}

// source line 11433
unsafe extern "C" fn dp_sysfs_set_stat_type(mut soc_hdl: *mut cdp_soc_t, mut stat_type: u32, mut mac_id: u32) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    if (!(!(soc_hdl).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: soc is NULL\0".as_ptr()) as *const u8), ((b"dp_sysfs_set_stat_type\0".as_ptr()) as *const u8), soc);
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_acquire((((&raw mut (*((*(soc)).sysfs_config)).rw_stats_lock)) as *mut qdf_spinlock));
    (*((*(soc)).sysfs_config)).stat_type_requested = stat_type;
    (*((*(soc)).sysfs_config)).mac_id = mac_id;
    qdf_spinlock_release((((&raw mut (*((*(soc)).sysfs_config)).rw_stats_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 11454
unsafe extern "C" fn dp_sysfs_initialize_stats(mut soc_hdl: *mut dp_soc) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut status: u32 = 0 as u32;
    if (!(!(soc_hdl).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: soc_hdl is NULL\0".as_ptr()) as *const u8), ((b"dp_sysfs_initialize_stats\0".as_ptr()) as *const u8), soc_hdl);
        return (((4 as i32)) as u32);
    }
    soc = soc_hdl;
    (*(soc)).sysfs_config = ((__qdf_mem_malloc((144u64), ((b"dp_sysfs_initialize_stats\0".as_ptr()) as *const u8), (((11466 as i32)) as u32))) as *mut sysfs_stats_config);
    if (!(!((*(soc)).sysfs_config).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate memory for sysfs_config no memory\0".as_ptr()) as *const u8), ((b"dp_sysfs_initialize_stats\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    status = qdf_event_create((((&raw mut (*((*(soc)).sysfs_config)).sysfs_txrx_fw_request_done)) as *mut qdf_evt));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create event sysfs_txrx_fw_request_done\0".as_ptr()) as *const u8), ((b"dp_sysfs_initialize_stats\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(soc)).sysfs_config) as *mut core::ffi::c_void));
        (*(soc)).sysfs_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sysfs_stats_config);
        return (((16 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*((*(soc)).sysfs_config)).rw_stats_lock)) as *mut qdf_spinlock), ((b"dp_sysfs_initialize_stats\0".as_ptr()) as *const u8), (11481 as i32));
    qdf_mutex_create((((&raw mut (*((*(soc)).sysfs_config)).sysfs_read_lock)) as *mut qdf_lock_s), ((b"dp_sysfs_initialize_stats\0".as_ptr()) as *const u8), (11482 as i32));
    qdf_spinlock_create((((&raw mut (*((*(soc)).sysfs_config)).sysfs_write_user_buffer)) as *mut qdf_spinlock), ((b"dp_sysfs_initialize_stats\0".as_ptr()) as *const u8), (11483 as i32));
    return (0 as u32);
}

// source line 11489
unsafe extern "C" fn dp_sysfs_deinitialize_stats(mut soc_hdl: *mut dp_soc) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut status: u32 = 0 as u32;
    if (!(!(soc_hdl).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: soc_hdl is NULL\0".as_ptr()) as *const u8), ((b"dp_sysfs_deinitialize_stats\0".as_ptr()) as *const u8), soc_hdl);
        return (((4 as i32)) as u32);
    }
    soc = soc_hdl;
    if (!(!((*(soc)).sysfs_config).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc->sysfs_config is NULL\0".as_ptr()) as *const u8), ((b"dp_sysfs_deinitialize_stats\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_event_destroy((((&raw mut (*((*(soc)).sysfs_config)).sysfs_txrx_fw_request_done)) as *mut qdf_evt));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy event sysfs_txrx_fw_request_done\0".as_ptr()) as *const u8), ((b"dp_sysfs_deinitialize_stats\0".as_ptr()) as *const u8));
    }
    qdf_mutex_destroy((((&raw mut (*((*(soc)).sysfs_config)).sysfs_read_lock)) as *mut qdf_lock_s));
    qdf_spinlock_destroy((((&raw mut (*((*(soc)).sysfs_config)).rw_stats_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*((*(soc)).sysfs_config)).sysfs_write_user_buffer)) as *mut qdf_spinlock));
    __qdf_mem_free((((*(soc)).sysfs_config) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 11542
unsafe extern "C" fn dp_txrx_clear_dump_stats(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut value: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut status: u32 = (0 as u32);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc is NULL\0".as_ptr()) as *const u8), ((b"dp_txrx_clear_dump_stats\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((((value) as i32)) as i128) {
        3 => '__kf_sw_1: {
            dp_txrx_clear_tso_stats(soc);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            dp_pdev_clear_tx_delay_stats(soc);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            wlan_dp_lapb_clear_stats(soc);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 11575
unsafe extern "C" fn dp_txrx_get_interface_stats(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut buf: *mut core::ffi::c_void, mut is_aggregate: bool) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    if ((!(soc).is_null()) && ((((*(soc)).arch_ops).dp_get_interface_stats).is_some())) {
        return ((((*(soc)).arch_ops).dp_get_interface_stats).unwrap_unchecked())(soc_hdl, vdev_id, buf, is_aggregate);
    }
    return (((16 as i32)) as u32);
}

// source line 11600
#[inline(always)]
unsafe extern "C" fn dp_update_flow_control_parameters(mut soc: *mut dp_soc, mut params: *mut cdp_config_params) {
    (*((*(soc)).wlan_cfg_ctx)).tx_flow_stop_queue_threshold = (((*(params)).tx_flow_stop_queue_threshold) as u32);
    (*((*(soc)).wlan_cfg_ctx)).tx_flow_start_queue_offset = (((*(params)).tx_flow_start_queue_offset) as u32);
}

// source line 11624
unsafe extern "C" fn dp_update_rx_soft_irq_limit_params(mut soc: *mut dp_soc, mut params: *mut cdp_config_params) {
    (*((*(soc)).wlan_cfg_ctx)).tx_comp_loop_pkt_limit = (*(params)).tx_comp_loop_pkt_limit;
    if (((*(params)).tx_comp_loop_pkt_limit) < ((((1024 as i32)) as u32))) {
        (*((*(soc)).wlan_cfg_ctx)).tx_comp_enable_eol_data_check = ((1 as i32)) != 0;
    } else {
        (*((*(soc)).wlan_cfg_ctx)).tx_comp_enable_eol_data_check = ((0 as i32)) != 0;
    }
    (*((*(soc)).wlan_cfg_ctx)).rx_reap_loop_pkt_limit = (*(params)).rx_reap_loop_pkt_limit;
    if (((*(params)).rx_reap_loop_pkt_limit) < ((((1024 as i32)) as u32))) {
        (*((*(soc)).wlan_cfg_ctx)).rx_enable_eol_data_check = ((1 as i32)) != 0;
    } else {
        (*((*(soc)).wlan_cfg_ctx)).rx_enable_eol_data_check = ((0 as i32)) != 0;
    }
    (*((*(soc)).wlan_cfg_ctx)).rx_hp_oos_update_limit = (*(params)).rx_hp_oos_update_limit;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: tx_comp_loop_pkt_limit %u tx_comp_enable_eol_data_check %u rx_reap_loop_pkt_limit %u rx_enable_eol_data_check %u rx_hp_oos_update_limit %u\0".as_ptr()) as *const u8), ((b"dp_update_rx_soft_irq_limit_params\0".as_ptr()) as *const u8), (*((*(soc)).wlan_cfg_ctx)).tx_comp_loop_pkt_limit, (((*((*(soc)).wlan_cfg_ctx)).tx_comp_enable_eol_data_check) as i32), (*((*(soc)).wlan_cfg_ctx)).rx_reap_loop_pkt_limit, (((*((*(soc)).wlan_cfg_ctx)).rx_enable_eol_data_check) as i32), (*((*(soc)).wlan_cfg_ctx)).rx_hp_oos_update_limit);
}

// source line 11671
unsafe extern "C" fn dp_update_config_parameters(mut psoc: *mut cdp_soc, mut params: *mut cdp_config_params) -> u32 {
    let mut soc: *mut dp_soc = ((psoc) as *mut dp_soc);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid handle\0".as_ptr()) as *const u8), ((b"dp_update_config_parameters\0".as_ptr()) as *const u8), soc);
        return (((4 as i32)) as u32);
    }
    (*((*(soc)).wlan_cfg_ctx)).tso_enabled = (cdp_config_params::__bf_get_tso_enable(((params) as *const cdp_config_params))) != 0;
    (*((*(soc)).wlan_cfg_ctx)).lro_enabled = (cdp_config_params::__bf_get_lro_enable(((params) as *const cdp_config_params))) != 0;
    (*((*(soc)).wlan_cfg_ctx)).rx_hash = (cdp_config_params::__bf_get_flow_steering_enable(((params) as *const cdp_config_params))) != 0;
    (*((*(soc)).wlan_cfg_ctx)).p2p_tcp_udp_checksumoffload = (cdp_config_params::__bf_get_p2p_tcp_udp_checksumoffload(((params) as *const cdp_config_params))) != 0;
    (*((*(soc)).wlan_cfg_ctx)).nan_tcp_udp_checksumoffload = (cdp_config_params::__bf_get_nan_tcp_udp_checksumoffload(((params) as *const cdp_config_params))) != 0;
    (*((*(soc)).wlan_cfg_ctx)).tcp_udp_checksumoffload = (cdp_config_params::__bf_get_tcp_udp_checksumoffload(((params) as *const cdp_config_params))) != 0;
    (*((*(soc)).wlan_cfg_ctx)).napi_enabled = (cdp_config_params::__bf_get_napi_enable(((params) as *const cdp_config_params))) != 0;
    (*((*(soc)).wlan_cfg_ctx)).ipa_enabled = (cdp_config_params::__bf_get_ipa_enable(((params) as *const cdp_config_params))) != 0;
    (*((*(soc)).wlan_cfg_ctx)).gro_enabled = (cdp_config_params::__bf_get_gro_enable(((params) as *const cdp_config_params))) != 0;
    dp_update_rx_soft_irq_limit_params(soc, params);
    dp_update_flow_control_parameters(soc, params);
    return (0 as u32);
}

// source line 11717
unsafe extern "C" fn dp_txrx_data_tx_cb_set(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, i32)>, mut ctxt: *mut core::ffi::c_void) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    ((*(vdev)).tx_non_std_data_callback).func = callback;
    ((*(vdev)).tx_non_std_data_callback).ctxt = ctxt;
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
}

// source line 11740
unsafe extern "C" fn dp_pdev_get_dp_txrx_handle(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> *mut core::ffi::c_void {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if core::hint::unlikely((!(!(pdev).is_null()))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (*(pdev)).dp_txrx_handle;
}

// source line 11760
unsafe extern "C" fn dp_pdev_set_dp_txrx_handle(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut dp_txrx_hdl: *mut core::ffi::c_void) {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return;
    }
    (*(pdev)).dp_txrx_handle = dp_txrx_hdl;
}

// source line 11780
unsafe extern "C" fn dp_vdev_get_dp_ext_handle(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8) -> *mut core::ffi::c_void {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    let mut dp_ext_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    dp_ext_handle = (((*(vdev)).vdev_dp_ext_handle) as *mut core::ffi::c_void);
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return dp_ext_handle;
}

// source line 11805
unsafe extern "C" fn dp_vdev_set_dp_ext_handle(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut size: u16) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    let mut dp_ext_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    dp_ext_handle = __qdf_mem_malloc(((size) as u64), ((b"dp_vdev_set_dp_ext_handle\0".as_ptr()) as *const u8), (((11816 as i32)) as u32));
    if (!(!(dp_ext_handle).is_null())) {
        dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    (*(vdev)).vdev_dp_ext_handle = ((dp_ext_handle) as *mut cdp_ext_vdev);
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 11839
unsafe extern "C" fn dp_vdev_inform_ll_conn(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut action: u32) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LL connection action for invalid vdev %d\0".as_ptr()) as *const u8), ((b"dp_vdev_inform_ll_conn\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    match ((action) as i128) {
        0 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(vdev)).num_latency_critical_conn)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(vdev)).num_latency_critical_conn)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LL connection action invalid %d\0".as_ptr()) as *const u8), ((b"dp_vdev_inform_ll_conn\0".as_ptr()) as *const u8), action);
            break '__kf_sw_1;
        },
    }
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 11877
unsafe extern "C" fn dp_soc_set_swlm_enable(mut soc_hdl: *mut cdp_soc_t, mut value: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    if (!((dp_swlm::__bf_get_is_init((((&raw mut (*(soc)).swlm)) as *const dp_swlm))) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SWLM is not initialized\0".as_ptr()) as *const u8), ((b"dp_soc_set_swlm_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dp_swlm::__bf_set_is_enabled((((&raw mut (*(soc)).swlm)) as *mut dp_swlm), (((!((!((value) != 0))))) as u8));
    return (0 as u32);
}

// source line 11898
unsafe extern "C" fn dp_soc_is_swlm_enabled(mut soc_hdl: *mut cdp_soc_t) -> u8 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    return dp_swlm::__bf_get_is_enabled((((&raw mut (*(soc)).swlm)) as *const dp_swlm));
}

// source line 11912
unsafe extern "C" fn dp_soc_get_dp_txrx_handle(mut soc_handle: *mut cdp_soc) -> *mut core::ffi::c_void {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    return (*(soc)).external_txrx_handle;
}

// source line 11927
unsafe extern "C" fn dp_soc_set_dp_txrx_handle(mut soc_handle: *mut cdp_soc, mut txrx_handle: *mut core::ffi::c_void) {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    (*(soc)).external_txrx_handle = txrx_handle;
}

// source line 11943
unsafe extern "C" fn dp_soc_map_pdev_to_lmac(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut lmac_id: u32) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    wlan_cfg_set_hw_mac_idx((*(soc)).wlan_cfg_ctx, ((pdev_id) as i32), ((lmac_id) as i32));
    wlan_cfg_set_pdev_idx((*(soc)).wlan_cfg_ctx, ((pdev_id) as i32), ((lmac_id) as i32));
    return (0 as u32);
}

// source line 11971
unsafe extern "C" fn dp_vdev_update_lmacid(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut lmac_id: u8) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev %d\0".as_ptr()) as *const u8), ((b"dp_vdev_update_lmacid\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: update mac id %d for vdev id %d\0".as_ptr()) as *const u8), ((b"dp_vdev_update_lmacid\0".as_ptr()) as *const u8), ((lmac_id) as i32), ((vdev_id) as i32));
    (*(vdev)).lmac_id = lmac_id;
    if (((((4 as i32)) as u32)) == ((*(vdev)).opmode)) {
        dp_monitor_update_mac_vdev_map(vdev);
    }
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
}

// source line 12003
unsafe extern "C" fn dp_soc_handle_pdev_mode_change(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut lmac_id: u32) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut hw_pdev_id: u8 = 0 as u8;
    let mut mac_id: u8 = 0 as u8;
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    let mut nss_config: i32 = wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx);
    if core::hint::unlikely((!(!(pdev).is_null()))) {
        return (((16 as i32)) as u32);
    }
    (*(pdev)).lmac_id = ((lmac_id) as u8);
    (*(pdev)).target_pdev_id = ((dp_calculate_target_pdev_id_from_host_pdev_id(soc, ((pdev_id) as u32))) as u8);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: mode change %d %d\0".as_ptr()) as *const u8), ((b"dp_soc_handle_pdev_mode_change\0".as_ptr()) as *const u8), (((*(pdev)).pdev_id) as i32), (((*(pdev)).lmac_id) as i32));
    wlan_cfg_set_pdev_idx((*(soc)).wlan_cfg_ctx, (((*(pdev)).pdev_id) as i32), ((lmac_id) as i32));
    hw_pdev_id = ((dp_get_target_pdev_id_for_host_pdev_id(soc, (((*(pdev)).pdev_id) as u32))) as u8);
    if (nss_config) != 0 {
        mac_id = (*(pdev)).lmac_id;
        if ((*(((*(soc)).cdp_soc).ol_ops)).pdev_update_lmac_n_target_pdev_id).is_some() {
            (((*(((*(soc)).cdp_soc).ol_ops)).pdev_update_lmac_n_target_pdev_id).unwrap_unchecked())((*(soc)).ctrl_psoc, (((&raw mut (pdev_id))) as *mut u8), (((&raw mut (mac_id))) as *mut u8), (((&raw mut (hw_pdev_id))) as *mut u8));
        }
    }
    qdf_spin_lock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_soc_handle_pdev_mode_change\0".as_ptr()) as *const u8));
    {
        vdev = (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_vdev = ((*(vdev)).vdev_list_elem).tqe_next; vdev = __v; __v }; }
            if !(!(vdev).is_null()) { break '__kf_loop_1; }
            {
                if (!((!((((((hw_pdev_id) as i32)) & ((!((3 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_main.c\0".as_ptr()) as *mut u8), (12047 as i32), ((b"!((hw_pdev_id) & ~((HTT_TX_TCL_METADATA_PDEV_ID_M) >> (HTT_TX_TCL_METADATA_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = ((&raw mut (*(vdev)).htt_tcl_metadata)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((hw_pdev_id) as i32)) << (((10 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            }
            (*(vdev)).lmac_id = (*(pdev)).lmac_id;
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 12064
unsafe extern "C" fn dp_soc_set_pdev_status_down(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut is_pdev_down: bool) -> u32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(pdev)).is_pdev_down = is_pdev_down;
    return (0 as u32);
}

// source line 12085
unsafe extern "C" fn dp_get_cfg_capabilities(mut soc_handle: *mut cdp_soc_t, mut dp_caps: u32) -> bool {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    return wlan_cfg_get_dp_caps((*(soc)).wlan_cfg_ctx, dp_caps);
}

// source line 12196
unsafe extern "C" fn dp_peer_map_attach_wifi3(mut soc_hdl: *mut cdp_soc_t, mut max_peers: u32, mut max_ast_index: u32, mut peer_map_unmap_versions: u8) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        soc = ((soc_hdl) as *mut dp_soc);
        (*(soc)).max_peers = max_peers;
        wlan_cfg_set_max_ast_idx((*(soc)).wlan_cfg_ctx, max_ast_index);
        status = ((((*(soc)).arch_ops).txrx_peer_map_attach).unwrap_unchecked())(soc);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failure in allocating peer tables\0".as_ptr()) as *const u8), ((b"dp_peer_map_attach_wifi3\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: max_peers %u, calculated max_peers %u max_ast_index: %u\0".as_ptr()) as *const u8), ((b"dp_peer_map_attach_wifi3\0".as_ptr()) as *const u8), max_peers, (*(soc)).max_peer_id, max_ast_index);
        status = dp_peer_find_attach(soc);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer find attach failure\0".as_ptr()) as *const u8), ((b"dp_peer_map_attach_wifi3\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        (*(soc)).peer_map_unmap_versions = peer_map_unmap_versions;
        (*(soc)).peer_map_attach_success = ((1 as i32)) != 0;
        return (0 as u32);
    } // label: fail
    ((((*(soc)).arch_ops).txrx_peer_map_detach).unwrap_unchecked())(soc);
    return status;
    0 as u32
}

// source line 12233
unsafe extern "C" fn dp_soc_set_param(mut soc_hdl: *mut cdp_soc_t, mut param: u32, mut value: u32) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    match ((param) as i128) {
        0 => '__kf_sw_1: {
            (*(soc)).num_msdu_exception_desc = value;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: num_msdu exception_desc %u\0".as_ptr()) as *const u8), ((b"dp_soc_set_param\0".as_ptr()) as *const u8), value);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if wlan_cfg_is_fst_in_cmem_enabled((*(soc)).wlan_cfg_ctx) {
                (*(soc)).fst_in_cmem = (!((!((value) != 0))));
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FW supports CMEM FSE %u\0".as_ptr()) as *const u8), ((b"dp_soc_set_param\0".as_ptr()) as *const u8), value);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(soc)).max_ast_ageout_count = value;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Max ast ageout count %u\0".as_ptr()) as *const u8), ((b"dp_soc_set_param\0".as_ptr()) as *const u8), (*(soc)).max_ast_ageout_count);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(soc)).eapol_over_control_port = ((value) as u8);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Eapol over control_port:%d\0".as_ptr()) as *const u8), ((b"dp_soc_set_param\0".as_ptr()) as *const u8), (((*(soc)).eapol_over_control_port) as i32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dp_soc::__bf_set_multi_peer_grp_cmd_supported(((soc) as *mut dp_soc), ((value) as u8));
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Multi Peer group command support:%d\0".as_ptr()) as *const u8), ((b"dp_soc_set_param\0".as_ptr()) as *const u8), ((dp_soc::__bf_get_multi_peer_grp_cmd_supported(((soc) as *const dp_soc))) as i32));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ((*(soc)).features).rssi_dbm_conv_support = (value) != 0;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Rssi dbm conversion support:%u\0".as_ptr()) as *const u8), ((b"dp_soc_set_param\0".as_ptr()) as *const u8), ((((*(soc)).features).rssi_dbm_conv_support) as i32));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ((*(soc)).features).umac_hw_reset_support = (value) != 0;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: UMAC HW reset support :%u\0".as_ptr()) as *const u8), ((b"dp_soc_set_param\0".as_ptr()) as *const u8), ((((*(soc)).features).umac_hw_reset_support) as i32));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ((*(soc)).features).multi_rx_reorder_q_setup_support = (value) != 0;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Multi rx reorder queue setup support: %u\0".as_ptr()) as *const u8), ((b"dp_soc_set_param\0".as_ptr()) as *const u8), ((((*(soc)).features).multi_rx_reorder_q_setup_support) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: not handled param %d \0".as_ptr()) as *const u8), ((b"dp_soc_set_param\0".as_ptr()) as *const u8), param);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 12287
unsafe extern "C" fn dp_soc_set_rate_stats_ctx(mut soc_handle: *mut cdp_soc_t, mut stats_ctx: *mut core::ffi::c_void) {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    (*(soc)).rate_stats_ctx = ((stats_ctx) as *mut cdp_soc_rate_stats_ctx);
}

// source line 12344
#[inline(always)]
unsafe extern "C" fn dp_flush_rate_stats_req(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    return (0 as u32);
}

// source line 12444
#[inline(always)]
unsafe extern "C" fn dp_get_peer_extd_rate_link_stats(mut soc_hdl: *mut cdp_soc_t, mut mac_addr: *mut u8) -> u32 {
    return (0 as u32);
}

// source line 12450
unsafe extern "C" fn dp_peer_get_peerstats_ctx(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut mac_addr: *mut u8) -> *mut core::ffi::c_void {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut peerstats_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !(mac_addr).is_null() {
        peer = dp_peer_find_hash_find(soc, mac_addr, (0 as i32), vdev_id, (((7 as i32)) as u32));
        if (!(!(peer).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        if (!((((*(peer)).peer_type) == ((((2 as i32)) as u32))))) {
            peerstats_ctx = ((dp_monitor_peer_get_peerstats_ctx(soc, peer)) as *mut core::ffi::c_void);
        }
        dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    }
    return peerstats_ctx;
}

// source line 12487
#[inline(always)]
unsafe extern "C" fn dp_peer_flush_rate_stats(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut buf: *mut core::ffi::c_void) -> u32 {
    return (0 as u32);
}

// source line 12495
unsafe extern "C" fn dp_soc_get_rate_stats_ctx(mut soc_handle: *mut cdp_soc_t) -> *mut core::ffi::c_void {
    let mut soc: *mut dp_soc = ((soc_handle) as *mut dp_soc);
    return (((*(soc)).rate_stats_ctx) as *mut core::ffi::c_void);
}

// source line 12509
unsafe extern "C" fn dp_get_cfg(mut soc: *mut cdp_soc_t, mut cfg: u32) -> u32 {
    let mut dpsoc: *mut dp_soc = ((soc) as *mut dp_soc);
    let mut value: u32 = (0 as u32);
    match ((cfg) as i128) {
        0 => '__kf_sw_1: {
            value = (*((*(dpsoc)).wlan_cfg_ctx)).enable_data_stall_detection;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).p2p_tcp_udp_checksumoffload) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).nan_tcp_udp_checksumoffload) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).tcp_udp_checksumoffload) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).legacy_mode_checksumoffload_disable) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).tso_enabled) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).lro_enabled) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).gro_enabled) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).tc_based_dynamic_gro) as u32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            value = (*((*(dpsoc)).wlan_cfg_ctx)).tc_ingress_prio;
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).sg_enabled) as u32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            value = (*((*(dpsoc)).wlan_cfg_ctx)).tx_flow_start_queue_offset;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            value = (*((*(dpsoc)).wlan_cfg_ctx)).tx_flow_stop_queue_threshold;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).disable_intra_bss_fwd) as u32);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).pktlog_buffer_size) as u32);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            value = (((*((*(dpsoc)).wlan_cfg_ctx)).wow_check_rx_pending_enable) as u32);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            value = ((wlan_cfg_get_local_pkt_capture((*(dpsoc)).wlan_cfg_ctx)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            value = (0 as u32);
        },
    }
    return value;
}

// source line 13221
#[inline(always)]
unsafe extern "C" fn dp_get_tsf_time(mut soc_hdl: *mut cdp_soc_t, mut tsf_id: u32, mut mac_id: u32, mut tsf: *mut u64, mut tsf_sync_soc_time: *mut u64) {
}

// source line 13236
#[inline(always)]
unsafe extern "C" fn dp_get_tsf2_scratch_reg(mut soc_hdl: *mut cdp_soc_t, mut mac_id: u8, mut value: *mut u64) {
    hal_get_tsf2_offset((*(((soc_hdl) as *mut dp_soc))).hal_soc, mac_id, value);
}

// source line 13250
#[inline(always)]
unsafe extern "C" fn dp_get_tqm_scratch_reg(mut soc_hdl: *mut cdp_soc_t, mut value: *mut u64) {
    hal_get_tqm_offset((*(((soc_hdl) as *mut dp_soc))).hal_soc, value);
}

// source line 13263
#[inline(always)]
unsafe extern "C" fn dp_set_tx_pause(mut soc_hdl: *mut cdp_soc_t, mut flag: bool) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    (*(soc)).is_tx_pause = flag;
}

// source line 13270
#[inline(always)]
unsafe extern "C" fn dp_rx_fisa_get_cmem_base(mut soc_hdl: *mut cdp_soc_t, mut size: u64) -> u64 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    if (((*(soc)).arch_ops).dp_get_fst_cmem_base).is_some() {
        return ((((*(soc)).arch_ops).dp_get_fst_cmem_base).unwrap_unchecked())(soc, size);
    }
    return (0 as u64);
}

// source line 13875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_find_missing_tx_comp(mut soc: *mut dp_soc) {
}

// source line 13890
unsafe extern "C" fn dp_runtime_suspend(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut tx_pending: i32 = 0 as i32;
    pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_runtime_suspend\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_pending = dp_get_tx_pending(dp_pdev_to_cdp_pdev(pdev));
    if (tx_pending) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: Abort suspend due to pending TX packets %d\0".as_ptr()) as *const u8), ((b"dp_runtime_suspend\0".as_ptr()) as *const u8), soc, tx_pending);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        dp_find_missing_tx_comp(soc);
        ((((*(soc)).arch_ops).dp_update_ring_hptp).unwrap_unchecked())(soc, ((1 as i32)) != 0);
        qdf_atomic_set((((&raw mut (*(soc)).tx_pending_rtpm)) as *mut atomic_t), (0 as i32));
        return (((3 as i32)) as u32);
    }
    if (dp_runtime_get_refcount(soc)) != 0 {
        qdf_trace_msg((((124 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: refcount: %d\0".as_ptr()) as *const u8), ((b"dp_runtime_suspend\0".as_ptr()) as *const u8), dp_runtime_get_refcount(soc));
        return (((3 as i32)) as u32);
    }
    if (((((*(soc)).intr_mode) as i32)) == ((2 as i32))) {
        qdf_timer_stop((((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t));
    }
    return (0 as u32);
}

// source line 13938
unsafe extern "C" fn dp_runtime_resume(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut suspend_wait: i32 = (0 as i32);
    if (((((*(soc)).intr_mode) as i32)) == ((2 as i32))) {
        qdf_timer_mod((((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t), (5 as i32));
    }
    '__kf_loop_1: while (((dp_runtime_get_refcount(soc)) != 0) && (((suspend_wait) < ((10 as i32))))) {
        qdf_sleep((((10 as i32)) as u32));
        { let __old = suspend_wait; let __nv = (__old).wrapping_add(1); suspend_wait = __nv; __old };
    }
    ((((*(soc)).arch_ops).dp_update_ring_hptp).unwrap_unchecked())(soc, ((0 as i32)) != 0);
    qdf_atomic_set((((&raw mut (*(soc)).tx_pending_rtpm)) as *mut atomic_t), (0 as i32));
    return (0 as u32);
}

// source line 13970
unsafe extern "C" fn dp_tx_get_success_ack_stats(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut vdev_stats: *mut cdp_vdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev_stats);
    let mut tx_success: u32 = 0 as u32;
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid vdev id %d\0".as_ptr()) as *const u8), ((b"dp_tx_get_success_ack_stats\0".as_ptr()) as *const u8), soc, ((vdev_id) as i32));
        return (0 as u32);
    }
    vdev_stats = ((qdf_mem_malloc_atomic_fl((4616u64), ((b"dp_tx_get_success_ack_stats\0".as_ptr()) as *const u8), (((13984 as i32)) as u32))) as *mut cdp_vdev_stats);
    if (!(!(vdev_stats).is_null())) {
        qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: DP alloc failure - unable to get alloc vdev stats\0".as_ptr()) as *const u8), ((b"dp_tx_get_success_ack_stats\0".as_ptr()) as *const u8), soc);
        dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
        return (0 as u32);
    }
    dp_aggregate_vdev_stats(vdev, vdev_stats, (((2 as i32)) as u32));
    tx_success = (((((*(vdev_stats)).tx).tx_success).num) as u32);
    __qdf_mem_free(((vdev_stats) as *mut core::ffi::c_void));
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return tx_success;
}

// source line 14010
unsafe extern "C" fn dp_register_data_stall_detect_cb(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut data_stall_detect_callback: Option<unsafe extern "C" fn(*mut data_stall_event_info)>) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev NULL!\0".as_ptr()) as *const u8), ((b"dp_register_data_stall_detect_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(pdev)).data_stall_detect_callback = data_stall_detect_callback;
    return (0 as u32);
}

// source line 14036
unsafe extern "C" fn dp_deregister_data_stall_detect_cb(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut data_stall_detect_callback: Option<unsafe extern "C" fn(*mut data_stall_event_info)>) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev NULL!\0".as_ptr()) as *const u8), ((b"dp_deregister_data_stall_detect_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(pdev)).data_stall_detect_callback = (Option::<unsafe extern "C" fn(*mut data_stall_event_info)>::None);
    return (0 as u32);
}

// source line 14065
unsafe extern "C" fn dp_txrx_post_data_stall_event(mut soc_hdl: *mut cdp_soc_t, mut indicator: u32, mut data_stall_type: u32, mut pdev_id: u32, mut vdev_id_bitmap: u32, mut recovery_type: u32) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut data_stall_info: data_stall_event_info = core::mem::zeroed::<data_stall_event_info>();
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, ((pdev_id) as u8));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev NULL!\0".as_ptr()) as *const u8), ((b"dp_txrx_post_data_stall_event\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(pdev)).data_stall_detect_callback).is_some())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: data stall cb not registered!\0".as_ptr()) as *const u8), ((b"dp_txrx_post_data_stall_event\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: data_stall_type: %x pdev_id: %d\0".as_ptr()) as *const u8), ((b"dp_txrx_post_data_stall_event\0".as_ptr()) as *const u8), data_stall_type, pdev_id);
    (data_stall_info).indicator = indicator;
    (data_stall_info).data_stall_type = data_stall_type;
    (data_stall_info).vdev_id_bitmap = vdev_id_bitmap;
    (data_stall_info).pdev_id = pdev_id;
    (data_stall_info).recovery_type = recovery_type;
    (((*(pdev)).data_stall_detect_callback).unwrap_unchecked())((((&raw mut (data_stall_info))) as *mut data_stall_event_info));
}

// source line 14109
unsafe extern "C" fn dp_txrx_ext_stats_request(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut req: *mut cdp_txrx_ext_stats) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    let mut i: i32 = (0 as i32);
    let mut tcl_ring_full: i32 = (0 as i32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"dp_txrx_ext_stats_request\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_aggregate_pdev_stats(pdev);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            { let __old = tcl_ring_full; let __nv = __old.wrapping_add((((*((((&raw mut (((*(soc)).stats).tx).tcl_ring_full)) as *mut u32)).wrapping_offset((i) as isize))) as i32)); tcl_ring_full = __nv; __nv };
        }
    }
    (*(req)).tx_msdu_enqueue = ((((((*(pdev)).stats).tx_i).processed).num) as u32);
    (*(req)).tx_msdu_overflow = ((tcl_ring_full) as u32);
    (*(req)).rx_mpdu_received = ((((*(soc)).ext_stats).rx_mpdu_received).wrapping_add((((*(pdev)).stats).err).fw_reported_rxdma_error));
    (*(req)).rx_mpdu_error = (((*(pdev)).stats).err).fw_reported_rxdma_error;
    (*(req)).rx_mpdu_delivered = ((*(soc)).ext_stats).rx_mpdu_received;
    (*(req)).rx_mpdu_missed = (((*(pdev)).stats).err).reo_error;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ext stats: tx_msdu_enq = %u, tx_msdu_overflow = %u, rx_mpdu_receive = %u, rx_mpdu_delivered = %u, rx_mpdu_missed = %u, rx_mpdu_error = %u\0".as_ptr()) as *const u8), ((b"dp_txrx_ext_stats_request\0".as_ptr()) as *const u8), (*(req)).tx_msdu_enqueue, (*(req)).tx_msdu_overflow, (*(req)).rx_mpdu_received, (*(req)).rx_mpdu_delivered, (*(req)).rx_mpdu_missed, (*(req)).rx_mpdu_error);
    return (0 as u32);
}

// source line 14164
unsafe extern "C" fn dp_mark_first_wakeup_packet(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut value: u8) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_mark_first_wakeup_packet\0".as_ptr()) as *const u8));
        return;
    }
    (*(pdev)).is_first_wakeup_packet = value;
}

// source line 14192
unsafe extern "C" fn dp_set_peer_txq_flush_config(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut mac: *mut u8, mut ac: u8, mut tid: u32, mut policy: u32) -> i32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    if (!(!(soc_hdl).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc is null\0".as_ptr()) as *const u8), ((b"dp_set_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    soc = cdp_soc_t_to_dp_soc(soc_hdl);
    return target_if_peer_txq_flush_config((*(soc)).ctrl_psoc, vdev_id, mac, ac, tid, policy);
}

// source line 14227
#[inline(always)]
unsafe extern "C" fn dp_register_packetdump_callback(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut dp_tx_packetdump_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>, mut dp_rx_packetdump_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL!\0".as_ptr()) as *const u8), ((b"dp_register_packetdump_callback\0".as_ptr()) as *const u8));
        return;
    }
    (*(pdev)).dp_tx_packetdump_cb = dp_tx_packetdump_cb;
    (*(pdev)).dp_rx_packetdump_cb = dp_rx_packetdump_cb;
}

// source line 14258
#[inline(always)]
unsafe extern "C" fn dp_deregister_packetdump_callback(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL!\0".as_ptr()) as *const u8), ((b"dp_deregister_packetdump_callback\0".as_ptr()) as *const u8));
        return;
    }
    (*(pdev)).dp_tx_packetdump_cb = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>::None);
    (*(pdev)).dp_rx_packetdump_cb = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>::None);
}

// source line 14284
unsafe extern "C" fn dp_set_bus_vote_lvl_high(mut soc_hdl: *mut cdp_soc_t, mut high: bool) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    (*(soc)).high_throughput = high;
}

// source line 14298
unsafe extern "C" fn dp_get_bus_vote_lvl_high(mut soc_hdl: *mut cdp_soc_t) -> bool {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    return (*(soc)).high_throughput;
}

// source line 14433
unsafe extern "C" fn dp_bus_suspend(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    let mut timeout: i32 = (500 as i32);
    let mut drain_wait_delay: i32 = (50 as i32);
    let mut tx_pending: i32 = 0 as i32;
    if core::hint::unlikely((!(!(pdev).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_bus_suspend\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    '__kf_loop_1: while ({ let __v: i32 = dp_get_tx_pending(((pdev) as *mut cdp_pdev)); tx_pending = __v; __v }) != 0 {
        qdf_sleep(((drain_wait_delay) as u32));
        if ((timeout) <= ((0 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TX frames are pending %d, abort suspend\0".as_ptr()) as *const u8), ((b"dp_bus_suspend\0".as_ptr()) as *const u8), tx_pending);
            dp_find_missing_tx_comp(soc);
            return (((15 as i32)) as u32);
        }
        timeout = ((timeout).wrapping_sub(drain_wait_delay));
    }
    if (((((*(soc)).intr_mode) as i32)) == ((2 as i32))) {
        qdf_timer_stop((((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t));
    }
    dp_peer_unmap_track_suspend(soc);
    dp_monitor_reap_timer_suspend(soc);
    return (0 as u32);
}

// source line 14469
unsafe extern "C" fn dp_bus_resume(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if core::hint::unlikely((!(!(pdev).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_bus_resume\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((*(soc)).intr_mode) as i32)) == ((2 as i32))) {
        qdf_timer_mod((((&raw mut (*(soc)).int_timer)) as *mut __qdf_timer_t), (5 as i32));
    }
    dp_peer_unmap_track_resume(soc);
    dp_monitor_reap_timer_start(soc, (((4 as i32)) as u32));
    ((((*(soc)).arch_ops).dp_update_ring_hptp).unwrap_unchecked())(soc, ((0 as i32)) != 0);
    return (0 as u32);
}

// source line 14499
unsafe extern "C" fn dp_process_wow_ack_rsp(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if core::hint::unlikely((!(!(pdev).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_process_wow_ack_rsp\0".as_ptr()) as *const u8));
        return;
    }
    dp_monitor_reap_timer_suspend(soc);
}

// source line 14524
unsafe extern "C" fn dp_process_target_suspend_req(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if core::hint::unlikely((!(!(pdev).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_process_target_suspend_req\0".as_ptr()) as *const u8));
        return;
    }
    dp_monitor_reap_timer_suspend(soc);
}

// source line 14583
unsafe extern "C" fn dp_soc_txrx_ops_attach(mut soc: *mut dp_soc) {
    (*(((*(soc)).cdp_soc).ops)).cmn_drv_ops = (((&raw mut (dp_ops_cmn))) as *mut cdp_cmn_ops);
    (*(((*(soc)).cdp_soc).ops)).ctrl_ops = (((&raw mut (dp_ops_ctrl))) as *mut cdp_ctrl_ops);
    (*(((*(soc)).cdp_soc).ops)).me_ops = (((&raw mut (dp_ops_me))) as *mut cdp_me_ops);
    (*(((*(soc)).cdp_soc).ops)).host_stats_ops = (((&raw mut (dp_ops_host_stats))) as *mut cdp_host_stats_ops);
    (*(((*(soc)).cdp_soc).ops)).wds_ops = (((&raw mut (dp_ops_wds))) as *mut cdp_wds_ops);
    (*(((*(soc)).cdp_soc).ops)).raw_ops = (((&raw mut (dp_ops_raw))) as *mut cdp_raw_ops);
    (*(((*(soc)).cdp_soc).ops)).misc_ops = (((&raw mut (dp_ops_misc))) as *mut cdp_misc_ops);
    (*(((*(soc)).cdp_soc).ops)).ocb_ops = (((&raw mut (dp_ops_ocb))) as *mut cdp_ocb_ops);
    (*(((*(soc)).cdp_soc).ops)).peer_ops = (((&raw mut (dp_ops_peer))) as *mut cdp_peer_ops);
    (*(((*(soc)).cdp_soc).ops)).mob_stats_ops = (((&raw mut (dp_ops_mob_stats))) as *mut cdp_mob_stats_ops);
    (*(((*(soc)).cdp_soc).ops)).cfg_ops = (((&raw mut (dp_ops_cfg))) as *mut cdp_cfg_ops);
    (*(((*(soc)).cdp_soc).ops)).flowctl_ops = (((&raw mut (dp_ops_flowctl))) as *mut cdp_flowctl_ops);
    (*(((*(soc)).cdp_soc).ops)).l_flowctl_ops = (((&raw mut (dp_ops_l_flowctl))) as *mut cdp_lflowctl_ops);
    (*(((*(soc)).cdp_soc).ops)).throttle_ops = (((&raw mut (dp_ops_throttle))) as *mut cdp_throttle_ops);
    (*(((*(soc)).cdp_soc).ops)).bus_ops = (((&raw mut (dp_ops_bus))) as *mut cdp_bus_ops);
    (*(((*(soc)).cdp_soc).ops)).cfr_ops = (((&raw mut (dp_ops_cfr))) as *mut cdp_cfr_ops);
}

// source line 14644
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_attach_wifi3(mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, mut params: *mut cdp_soc_attach_params) -> *mut cdp_soc_t {
    let mut dp_soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    dp_soc = dp_soc_attach(ctrl_psoc, params);
    return dp_soc_to_cdp_soc_t(dp_soc);
}

// source line 14654
#[inline(always)]
unsafe extern "C" fn dp_soc_set_def_pdev(mut soc: *mut dp_soc) {
    let mut lmac_id: i32 = 0 as i32;
    {
        lmac_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = lmac_id; let __nv = (__old).wrapping_add(1); lmac_id = __nv; __old }; }
            if !(((lmac_id) < ((2 as i32)))) { break '__kf_loop_1; }
            wlan_cfg_set_pdev_idx((*(soc)).wlan_cfg_ctx, (255 as i32), lmac_id);
        }
    }
}

// source line 14665
unsafe extern "C" fn dp_soc_unset_qref_debug_list(mut soc: *mut dp_soc) {
    let mut max_list_size: u32 = (((*((*(soc)).wlan_cfg_ctx)).qref_control_size) as u32);
    if ((max_list_size) == ((0 as u32))) {
        return;
    }
    __qdf_mem_free((((*(soc)).list_shared_qaddr_del) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(soc)).reo_write_list) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(soc)).list_qdesc_addr_free) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(soc)).list_qdesc_addr_alloc) as *mut core::ffi::c_void));
}

// source line 14678
unsafe extern "C" fn dp_soc_set_qref_debug_list(mut soc: *mut dp_soc) {
    let mut max_list_size: u32 = (((*((*(soc)).wlan_cfg_ctx)).qref_control_size) as u32);
    if ((max_list_size) == ((0 as u32))) {
        return;
    }
    (*(soc)).list_shared_qaddr_del = ((__qdf_mem_malloc((((24u64)).wrapping_mul(((max_list_size) as u64))), ((b"dp_soc_set_qref_debug_list\0".as_ptr()) as *const u8), (((14688 as i32)) as u32))) as *mut test_qaddr_del);
    (*(soc)).reo_write_list = ((__qdf_mem_malloc((((24u64)).wrapping_mul(((max_list_size) as u64))), ((b"dp_soc_set_qref_debug_list\0".as_ptr()) as *const u8), (((14692 as i32)) as u32))) as *mut test_qaddr_del);
    (*(soc)).list_qdesc_addr_free = ((__qdf_mem_malloc((((56u64)).wrapping_mul(((max_list_size) as u64))), ((b"dp_soc_set_qref_debug_list\0".as_ptr()) as *const u8), (((14696 as i32)) as u32))) as *mut test_mem_free);
    (*(soc)).list_qdesc_addr_alloc = ((__qdf_mem_malloc((((56u64)).wrapping_mul(((max_list_size) as u64))), ((b"dp_soc_set_qref_debug_list\0".as_ptr()) as *const u8), (((14700 as i32)) as u32))) as *mut test_mem_free);
}

// source line 14704
unsafe extern "C" fn dp_get_link_desc_id_start(mut arch_id: u16) -> u32 {
    match ((((arch_id) as i32)) as i128) {
        0 | 2 => '__kf_sw_1: {
            return (((32768 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((16384 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown arch_id 0x%x\0".as_ptr()) as *const u8), ((b"dp_get_link_desc_id_start\0".as_ptr()) as *const u8), ((arch_id) as i32));
            {
                {
                }
            }
            return (((32768 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 14727
#[inline(always)]
unsafe extern "C" fn dp_soc_init_tx_ilp(mut soc: *mut dp_soc) {
}

// source line 14740
unsafe extern "C" fn dp_soc_attach(mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, mut params: *mut cdp_soc_attach_params) -> *mut dp_soc {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut arch_id: u16 = 0 as u16;
    let mut hif_handle: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut qdf_osdev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut ol_ops: *mut ol_if_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_if_ops);
    let mut device_id: u16 = 0 as u16;
    '__lbl_fail0: {
        '__lbl_fail1: {
            '__lbl_fail2: {
                '__lbl_fail3: {
                    '__lbl_fail4: {
                        '__lbl_fail5: {
                            '__lbl_fail6: {
                                '__lbl_fail7: {
                                    '__lbl_fail8: {
                                        '__lbl_fail9: {
                                            '__lbl_fail10: {
                                                soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
                                                hif_handle = (*(params)).hif_handle;
                                                qdf_osdev = (*(params)).qdf_osdev;
                                                ol_ops = (*(params)).ol_ops;
                                                device_id = (*(params)).device_id;
                                                if (!(!(hif_handle).is_null())) {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HIF handle is NULL\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    break '__lbl_fail0;
                                                }
                                                arch_id = ((cdp_get_arch_type_from_devid(device_id)) as u16);
                                                soc = ((__qdf_mem_malloc(dp_get_soc_context_size(device_id), ((b"dp_soc_attach\0".as_ptr()) as *const u8), (((14755 as i32)) as u32))) as *mut dp_soc);
                                                if (!(!(soc).is_null())) {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP SOC memory allocation failed\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    break '__lbl_fail0;
                                                }
                                                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: soc memory allocated %pK\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8), soc);
                                                (*(soc)).hif_handle = hif_handle;
                                                (*(soc)).hal_soc = ((hif_get_hal_handle((*(soc)).hif_handle)) as *mut hal_soc_handle);
                                                if (!(!((*(soc)).hal_soc).is_null())) {
                                                    break '__lbl_fail1;
                                                }
                                                hif_get_cmem_info((*(soc)).hif_handle, (((&raw mut (*(soc)).cmem_base)) as *mut u64), (((&raw mut (*(soc)).cmem_total_size)) as *mut u64));
                                                (*(soc)).cmem_avail_size = (*(soc)).cmem_total_size;
                                                (*(soc)).device_id = ((device_id) as u32);
                                                (*(soc)).pcie_slot = ((((1 as i32)).wrapping_neg()) as i8);
                                                ((*(soc)).cdp_soc).ops = ((__qdf_mem_malloc((176u64), ((b"dp_soc_attach\0".as_ptr()) as *const u8), (((14774 as i32)) as u32))) as *mut cdp_ops);
                                                if (!(!(((*(soc)).cdp_soc).ops).is_null())) {
                                                    break '__lbl_fail1;
                                                }
                                                dp_soc_txrx_ops_attach(soc);
                                                ((*(soc)).cdp_soc).ol_ops = ol_ops;
                                                (*(soc)).ctrl_psoc = ctrl_psoc;
                                                (*(soc)).osdev = qdf_osdev;
                                                (*(soc)).num_hw_dscp_tid_map = (((2 as i32)) as u8);
                                                dp_soc_init_tx_ilp(soc);
                                                hal_rx_get_tlv_size((*(soc)).hal_soc, (((&raw mut (*(soc)).rx_pkt_tlv_size)) as *mut u16), (((&raw mut (*(soc)).rx_mon_pkt_tlv_size)) as *mut u16));
                                                (*(soc)).idle_link_bm_id = hal_get_idle_link_bm_id((*(soc)).hal_soc, (*(params)).mlo_chip_id);
                                                dp_soc_features::__bf_set_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*(soc)).features)) as *mut dp_soc_features), ((hal_dmac_cmn_src_rxbuf_ring_get((*(soc)).hal_soc)) as u8));
                                                (*(soc)).arch_id = arch_id;
                                                (*(soc)).link_desc_id_start = dp_get_link_desc_id_start((*(soc)).arch_id);
                                                dp_configure_arch_ops(soc);
                                                dp_rx_wbm_sg_list_reset(soc);
                                                dp_soc_cfg_history_attach(soc);
                                                dp_soc_tx_hw_desc_history_attach(soc);
                                                dp_soc_rx_history_attach(soc);
                                                dp_soc_mon_status_ring_history_attach(soc);
                                                dp_soc_tx_history_attach(soc);
                                                dp_soc_msdu_done_fail_desc_list_attach(soc);
                                                dp_soc_msdu_done_fail_history_attach(soc);
                                                wlan_set_srng_cfg((((&raw mut (*(soc)).wlan_srng_cfg)) as *mut *mut wlan_srng_cfg));
                                                (*(soc)).wlan_cfg_ctx = wlan_cfg_soc_attach((*(soc)).ctrl_psoc);
                                                if (!(!((*(soc)).wlan_cfg_ctx).is_null())) {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg_ctx failed\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    break '__lbl_fail2;
                                                }
                                                dp_soc_page_pool_attach(soc);
                                                qdf_ssr_driver_dump_register_region(((b"wlan_cfg_ctx\0".as_ptr()) as *mut u8), (((*(soc)).wlan_cfg_ctx) as *mut core::ffi::c_void), (824u64));
                                                wlan_dp_soc_cfg_sync_profile(((soc) as *mut cdp_soc_t));
                                                ((((*(soc)).arch_ops).soc_cfg_attach).unwrap_unchecked())(soc);
                                                qdf_ssr_driver_dump_register_region(((b"tcl_wbm_map_array\0".as_ptr()) as *mut u8), (((((&raw mut (*((*(soc)).wlan_cfg_ctx)).tcl_wbm_map_array)) as *mut *mut wlan_cfg_tcl_wbm_ring_num_map)) as *mut core::ffi::c_void), (4u64));
                                                if (dp_hw_link_desc_pool_banks_alloc(soc, (4294967295 as u32))) != 0 {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate link desc pool banks\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    break '__lbl_fail3;
                                                }
                                                if (dp_hw_link_desc_ring_alloc(soc)) != 0 {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate link_desc_ring\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    break '__lbl_fail4;
                                                }
                                                if (!((((0 as u32)) == (((((*(soc)).arch_ops).txrx_soc_attach).unwrap_unchecked())(soc, params))))) {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to do target specific attach\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    break '__lbl_fail5;
                                                }
                                                if (dp_soc_srng_alloc(soc)) != 0 {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate soc srng rings\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    break '__lbl_fail6;
                                                }
                                                if (dp_soc_tx_desc_sw_pools_alloc(soc)) != 0 {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_soc_tx_desc_sw_pools_alloc failed\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    break '__lbl_fail7;
                                                }
                                                if (!(dp_monitor_modularized_enable())) {
                                                    if (dp_mon_soc_attach_wrapper(soc)) != 0 {
                                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to attach monitor\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                        break '__lbl_fail8;
                                                    }
                                                }
                                                if ((hal_reo_shared_qaddr_setup((*(soc)).hal_soc, (((&raw mut (*(soc)).reo_qref)) as *mut reo_queue_ref_table))) != ((0 as u32))) {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to setup reo shared qaddr\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    break '__lbl_fail9;
                                                }
                                                if ((dp_sysfs_initialize_stats(soc)) != ((0 as u32))) {
                                                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to initialize dp stats sysfs file\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8));
                                                    dp_sysfs_deinitialize_stats(soc);
                                                }
                                                wlan_dp_lapb_flow_attach(soc);
                                                if (dp_setup_ipa_rx_refill_buf_ring(soc)) != 0 {
                                                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed rxrefill2 ring\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8), soc);
                                                    break '__lbl_fail9;
                                                }
                                                if (dp_setup_ipa_rx_alt_refill_buf_ring(soc)) != 0 {
                                                    qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed rxrefill3 ring\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8), soc);
                                                    break '__lbl_fail10;
                                                }
                                                dp_soc_swlm_attach(soc);
                                                dp_soc_set_interrupt_mode(soc);
                                                dp_soc_set_def_pdev(soc);
                                                dp_soc_set_qref_debug_list(soc);
                                                qdf_ssr_driver_dump_register_region(((b"dp_soc\0".as_ptr()) as *mut u8), ((soc) as *mut core::ffi::c_void), (19656u64));
                                                qdf_nbuf_ssr_register_region();
                                                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Mem stats: DMA = %u HEAP = %u SKB = %u\0".as_ptr()) as *const u8), ((b"dp_soc_attach\0".as_ptr()) as *const u8), qdf_dma_mem_stats_read(), qdf_heap_mem_stats_read(), qdf_skb_total_mem_stats_read());
                                                return soc;
                                            } // label: fail10
                                            dp_free_ipa_rx_refill_buf_ring(soc);
                                        } // label: fail9
                                        if (!(dp_monitor_modularized_enable())) {
                                            dp_mon_soc_detach_wrapper(soc);
                                        }
                                    } // label: fail8
                                    dp_soc_tx_desc_sw_pools_free(soc);
                                } // label: fail7
                                dp_soc_srng_free(soc);
                            } // label: fail6
                            ((((*(soc)).arch_ops).txrx_soc_detach).unwrap_unchecked())(soc);
                        } // label: fail5
                        dp_hw_link_desc_ring_free(soc);
                    } // label: fail4
                    dp_hw_link_desc_pool_banks_free(soc, (4294967295 as u32));
                } // label: fail3
                wlan_minidump_remove((((*(soc)).wlan_cfg_ctx) as *mut core::ffi::c_void), (824u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((25 as i32)) as u32), ((b"wlan_cfg_dp_soc_ctxt\0".as_ptr()) as *const u8));
                wlan_cfg_soc_detach((*(soc)).wlan_cfg_ctx);
            } // label: fail2
            dp_soc_msdu_done_fail_history_detach(soc);
            __qdf_mem_free(((((*(soc)).cdp_soc).ops) as *mut core::ffi::c_void));
        } // label: fail1
        __qdf_mem_free(((soc) as *mut core::ffi::c_void));
    } // label: fail0
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc)
}

// source line 14930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_init_wifi3(mut cdp_soc: *mut cdp_soc_t, mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, mut hif_handle: *mut hif_opaque_softc, mut htc_handle: *mut opaque_htc_handle, mut qdf_osdev: *mut __qdf_device, mut ol_ops: *mut ol_if_ops, mut device_id: u16) -> *mut core::ffi::c_void {
    let mut soc: *mut dp_soc = ((cdp_soc) as *mut dp_soc);
    return ((((*(soc)).arch_ops).txrx_soc_init).unwrap_unchecked())(soc, htc_handle, hif_handle);
}

// source line 14943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_pdev_for_mac_id(mut soc: *mut dp_soc, mut mac_id: u32) -> *mut core::ffi::c_void {
    if (wlan_cfg_per_pdev_lmac_ring((*(soc)).wlan_cfg_ctx)) != 0 {
        return (((if ((mac_id) < ((((1 as i32)) as u32))) { (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((mac_id) as isize)) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev) })) as *mut core::ffi::c_void);
    }
    return (((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset(((0 as i32)) as isize))) as *mut core::ffi::c_void);
}

// source line 14952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_num_mac_rings_for_dbs(mut soc: *mut dp_soc, mut max_mac_rings: *mut i32) {
    let mut dbs_enable: bool = ((0 as i32)) != 0;
    if ((*(((*(soc)).cdp_soc).ol_ops)).is_hw_dbs_capable).is_some() {
        dbs_enable = (((*(((*(soc)).cdp_soc).ol_ops)).is_hw_dbs_capable).unwrap_unchecked())((((((*(soc)).ctrl_psoc) as *mut core::ffi::c_void)) as *mut wlan_objmgr_psoc));
    }
    (*(max_mac_rings)) = (if (((dbs_enable) as i32)) != 0 { (*(max_mac_rings)) } else { (1 as i32) });
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: dbs_enable %d, max_mac_rings %d\0".as_ptr()) as *const u8), ((b"dp_update_num_mac_rings_for_dbs\0".as_ptr()) as *const u8), ((dbs_enable) as i32), (*(max_mac_rings)));
}

// source line 14977
unsafe extern "C" fn dp_get_cfr_rcc(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) -> bool {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_get_cfr_rcc\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(pdev)).cfr_rcc_mode;
}

// source line 15000
unsafe extern "C" fn dp_set_cfr_rcc(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut enable: bool) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_set_cfr_rcc\0".as_ptr()) as *const u8));
        return;
    }
    (*(pdev)).cfr_rcc_mode = enable;
}

// source line 15023
#[inline(always)]
unsafe extern "C" fn dp_get_cfr_dbg_stats(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut cfr_rcc_stats: *mut cdp_cfr_rcc_stats) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_get_cfr_dbg_stats\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy(((cfr_rcc_stats) as *mut core::ffi::c_void), (((((&raw mut ((*(pdev)).stats).rcc)) as *mut cdp_cfr_rcc_stats)) as *const core::ffi::c_void), (((104u64)) as u32));
}

// source line 15045
#[inline(always)]
unsafe extern "C" fn dp_clear_cfr_dbg_stats(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_clear_cfr_dbg_stats\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut ((*(pdev)).stats).rcc)) as *mut cdp_cfr_rcc_stats)) as *mut core::ffi::c_void), (((104u64)) as u32));
}

// source line 15070
unsafe extern "C" fn dp_bucket_index(mut delay: u32, mut array: *mut u16, mut delay_in_us: bool) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut thr_low: u32 = 0 as u32;
    let mut thr_high: u32 = 0 as u32;
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((12 as i32)))) { break '__kf_loop_1; }
            thr_low = (((*(array).wrapping_offset((i) as isize))) as u32);
            thr_high = (((*(array).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize))) as u32);
            if delay_in_us {
                thr_low = ((((((thr_low) as i64)).wrapping_mul((1000 as i64)))) as u32);
                thr_high = ((((((thr_high) as i64)).wrapping_mul((1000 as i64)))) as u32);
            }
            if ((((delay) >= (thr_low))) && (((delay) <= (thr_high)))) {
                return i;
            }
        }
    }
    return (((12 as i32)) as u8);
}

// source line 15169
unsafe extern "C" fn dp_update_curr_delay(mut tstats: *mut cdp_tid_tx_stats, mut delay: u32, mut delay_in_us: bool) {
}

// source line 15189
unsafe extern "C" fn dp_fill_delay_buckets(mut tstats: *mut cdp_tid_tx_stats, mut rstats: *mut cdp_tid_rx_stats, mut delay: u32, mut tid: u8, mut mode: u8, mut ring_id: u8, mut delay_in_us: bool) -> *mut cdp_delay_stats {
    let mut delay_index: u8 = (0 as u8);
    let mut stats: *mut cdp_delay_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_delay_stats);
    match ((((mode) as i32)) as i128) {
        0 => '__kf_sw_1: {
            if (!(!(tstats).is_null())) {
                break '__kf_sw_1;
            }
            delay_index = dp_bucket_index(delay, (((&raw mut (cdp_sw_enq_delay))) as *mut u16), delay_in_us);
            { let __lp = ((((((&raw mut ((*(tstats)).swq_delay).delay_bucket)) as *mut u64)).wrapping_offset((delay_index) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            stats = (((&raw mut (*(tstats)).swq_delay)) as *mut cdp_delay_stats);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (!(!(tstats).is_null())) {
                break '__kf_sw_1;
            }
            delay_index = dp_bucket_index(delay, (((&raw mut (cdp_fw_to_hw_delay))) as *mut u16), delay_in_us);
            { let __lp = ((((((&raw mut ((*(tstats)).hwtx_delay).delay_bucket)) as *mut u64)).wrapping_offset((delay_index) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            stats = (((&raw mut (*(tstats)).hwtx_delay)) as *mut cdp_delay_stats);
            dp_update_curr_delay(tstats, delay, delay_in_us);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (!(!(tstats).is_null())) {
                break '__kf_sw_1;
            }
            delay_index = dp_bucket_index(delay, (((&raw mut (cdp_intfrm_delay))) as *mut u16), delay_in_us);
            { let __lp = ((((((&raw mut ((*(tstats)).intfrm_delay).delay_bucket)) as *mut u64)).wrapping_offset((delay_index) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            stats = (((&raw mut (*(tstats)).intfrm_delay)) as *mut cdp_delay_stats);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (!(!(rstats).is_null())) {
                break '__kf_sw_1;
            }
            delay_index = dp_bucket_index(delay, (((&raw mut (cdp_intfrm_delay))) as *mut u16), delay_in_us);
            { let __lp = ((((((&raw mut ((*(rstats)).intfrm_delay).delay_bucket)) as *mut u64)).wrapping_offset((delay_index) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            stats = (((&raw mut (*(rstats)).intfrm_delay)) as *mut cdp_delay_stats);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (!(!(rstats).is_null())) {
                break '__kf_sw_1;
            }
            delay_index = dp_bucket_index(delay, (((&raw mut (cdp_intfrm_delay))) as *mut u16), delay_in_us);
            { let __lp = ((((((&raw mut ((*(rstats)).to_stack_delay).delay_bucket)) as *mut u64)).wrapping_offset((delay_index) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            stats = (((&raw mut (*(rstats)).to_stack_delay)) as *mut cdp_delay_stats);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"Incorrect delay mode: %d\0".as_ptr()) as *const u8), ((mode) as i32));
        },
    }
    return stats;
}

// source line 15263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_delay_stats(mut tstats: *mut cdp_tid_tx_stats, mut rstats: *mut cdp_tid_rx_stats, mut delay: u32, mut tid: u8, mut mode: u8, mut ring_id: u8, mut delay_in_us: bool) {
    let mut dstats: *mut cdp_delay_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_delay_stats);
    dstats = dp_fill_delay_buckets(tstats, rstats, delay, tid, mode, ring_id, delay_in_us);
    if core::hint::unlikely((!(!(dstats).is_null()))) {
        return;
    }
    if ((delay) != ((0 as u32))) {
        if ((delay) < ((*(dstats)).min_delay)) {
            (*(dstats)).min_delay = delay;
        }
        if ((delay) > ((*(dstats)).max_delay)) {
            (*(dstats)).max_delay = delay;
        }
        if (!(((*(dstats)).avg_delay) != 0)) {
            (*(dstats)).avg_delay = delay;
        } else {
            (*(dstats)).avg_delay = ((((delay).wrapping_add((*(dstats)).avg_delay))) >> (((1 as i32)) as u32));
        }
    }
}

// source line 15323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_peer_mac_list(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut newmac: *mut [u8; 6], mut mac_cnt: u16, mut limit: bool) -> u16 {
    let mut dp_soc: *mut dp_soc = ((soc) as *mut dp_soc);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(dp_soc, vdev_id, (((7 as i32)) as u32));
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut new_mac_cnt: u16 = (0 as u16);
    if (!(!(vdev).is_null())) {
        return new_mac_cnt;
    }
    if (((((limit) as i32)) != 0) && ((((*(vdev)).num_peers) > (((mac_cnt) as u32))))) {
        dp_vdev_unref_delete(dp_soc, vdev, (((7 as i32)) as u32));
        return (0 as u16);
    }
    qdf_spin_lock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock), ((b"dp_get_peer_mac_list\0".as_ptr()) as *const u8));
    {
        peer = (*((((&raw mut (*(vdev)).peer_list)) as *mut __anon_rec_3b32604b96ca))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_peer = ((*(peer)).peer_list_elem).tqe_next; peer = __v; __v }; }
            if !(!(peer).is_null()) { break '__kf_loop_1; }
            if (dp_peer::__bf_get_bss_peer(((peer) as *const dp_peer))) != 0 {
                continue '__kf_loop_1;
            }
            if ((((new_mac_cnt) as i32)) < (((mac_cnt) as i32))) {
                qdf_mem_copy(((((((newmac).wrapping_offset((new_mac_cnt) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                { let __old = new_mac_cnt; let __nv = (__old).wrapping_add(1); new_mac_cnt = __nv; __old };
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(vdev)).peer_list_lock)) as *mut qdf_spinlock));
    dp_vdev_unref_delete(dp_soc, vdev, (((7 as i32)) as u32));
    return new_mac_cnt;
}

// source line 15355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_get_peer_id(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut mac: *mut u8) -> u16 {
    let mut peer: *mut dp_peer = dp_peer_find_hash_find(((soc) as *mut dp_soc), mac, (0 as i32), vdev_id, (((7 as i32)) as u32));
    let mut peer_id: u16 = (((65535 as i32)) as u16);
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((137 as i32)) as u32), ((b"%pK: Peer is NULL!\0".as_ptr()) as *const u8), ((soc) as *mut dp_soc));
        return peer_id;
    }
    peer_id = (*(peer)).peer_id;
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return peer_id;
}

// source line 15478
unsafe extern "C" fn dp_pdev_srng_deinit(mut pdev: *mut dp_pdev) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut i: u8 = 0 as u8;
    if (!((dp_soc_features::__bf_get_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*(soc)).features)) as *const dp_soc_features))) != 0)) {
        dp_srng_deinit(soc, (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset(((*(pdev)).lmac_id) as isize))) as *mut dp_srng), (14 as i32), (((*(pdev)).lmac_id) as i32));
    }
    if (!((dp_soc::__bf_get_rxdma2sw_rings_not_supported(((soc) as *const dp_soc))) != 0)) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev) as i32)))) { break '__kf_loop_1; }
                let mut lmac_id: i32 = dp_get_lmac_id_for_pdev_id(soc, ((i) as u32), (((*(pdev)).pdev_id) as u32));
                wlan_minidump_remove(((*((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).base_vaddr_unaligned, ((((*((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((43 as i32)) as u32), ((b"rxdma_err_dst\0".as_ptr()) as *const u8));
                dp_srng_deinit(soc, (((((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (15 as i32), lmac_id);
            }
        }
    }
}

// source line 15517
unsafe extern "C" fn dp_pdev_srng_init(mut pdev: *mut dp_pdev) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut i: u32 = 0 as u32;
    let mut lmac_id: i32 = 0 as i32;
    let mut srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    '__lbl_fail1: {
        soc = (*(pdev)).soc;
        soc_cfg_ctx = (*(soc)).wlan_cfg_ctx;
        if (!((dp_soc_features::__bf_get_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*(soc)).features)) as *const dp_soc_features))) != 0)) {
            if (dp_srng_init(soc, (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset(((*(pdev)).lmac_id) as isize))) as *mut dp_srng), (14 as i32), (0 as i32), (((*(pdev)).lmac_id) as i32))) != 0 {
                qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_init failed rx refill ring\0".as_ptr()) as *const u8), ((b"dp_pdev_srng_init\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
        }
        if (!((wlan_cfg_per_pdev_lmac_ring(soc_cfg_ctx)) != 0)) {
            pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset(((0 as i32)) as isize));
        }
        if (!((dp_soc::__bf_get_rxdma2sw_rings_not_supported(((soc) as *const dp_soc))) != 0)) {
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev) as u32)))) { break '__kf_loop_1; }
                    lmac_id = dp_get_lmac_id_for_pdev_id(soc, i, (((*(pdev)).pdev_id) as u32));
                    srng = (((((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng);
                    if !((*(srng)).hal_srng).is_null() {
                        continue '__kf_loop_1;
                    }
                    if (dp_srng_init(soc, srng, (15 as i32), (0 as i32), lmac_id)) != 0 {
                        qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK:SRNG setup failed forrxdma_err_dst_ring\0".as_ptr()) as *const u8), ((b"dp_pdev_srng_init\0".as_ptr()) as *const u8), soc);
                        break '__lbl_fail1;
                    }
                    wlan_minidump_log(((*((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).base_vaddr_unaligned, ((((*((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).alloc_size) as u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((43 as i32)) as u32), ((b"rxdma_err_dst\0".as_ptr()) as *const u8));
                }
            }
        }
        return (0 as u32);
    } // label: fail1
    dp_pdev_srng_deinit(pdev);
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 15576
unsafe extern "C" fn dp_pdev_srng_free(mut pdev: *mut dp_pdev) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut i: u8 = 0 as u8;
    if (!((dp_soc_features::__bf_get_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*(soc)).features)) as *const dp_soc_features))) != 0)) {
        dp_srng_free(soc, (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset(((*(pdev)).lmac_id) as isize))) as *mut dp_srng));
    }
    if (!((dp_soc::__bf_get_rxdma2sw_rings_not_supported(((soc) as *const dp_soc))) != 0)) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev) as i32)))) { break '__kf_loop_1; }
                let mut lmac_id: i32 = dp_get_lmac_id_for_pdev_id(soc, ((i) as u32), (((*(pdev)).pdev_id) as u32));
                dp_srng_free(soc, (((((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng));
            }
        }
    }
}

// source line 15603
unsafe extern "C" fn dp_pdev_srng_alloc(mut pdev: *mut dp_pdev) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut ring_size: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut lmac_id: i32 = 0 as i32;
    let mut srng: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    '__lbl_fail1: {
        soc = (*(pdev)).soc;
        soc_cfg_ctx = (*(soc)).wlan_cfg_ctx;
        ring_size = ((wlan_cfg_get_dp_soc_rxdma_refill_ring_size(soc_cfg_ctx)) as u32);
        if (*(soc)).scan_radio_support {
            ring_size = ((wlan_cfg_get_dp_soc_rxdma_scan_radio_refill_ring_size(soc_cfg_ctx)) as u32);
        }
        if (!((dp_soc_features::__bf_get_dmac_cmn_src_rxbuf_ring_enabled((((&raw mut (*(soc)).features)) as *const dp_soc_features))) != 0)) {
            if (dp_srng_alloc(soc, (((((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset(((*(pdev)).lmac_id) as isize))) as *mut dp_srng), (14 as i32), ring_size, ((0 as i32)) != 0)) != 0 {
                qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_srng_alloc failed rx refill ring\0".as_ptr()) as *const u8), ((b"dp_pdev_srng_alloc\0".as_ptr()) as *const u8), soc);
                break '__lbl_fail1;
            }
        }
        ring_size = ((wlan_cfg_get_dp_soc_rxdma_err_dst_ring_size(soc_cfg_ctx)) as u32);
        if (!((wlan_cfg_per_pdev_lmac_ring(soc_cfg_ctx)) != 0)) {
            pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset(((0 as i32)) as isize));
        }
        if (!((dp_soc::__bf_get_rxdma2sw_rings_not_supported(((soc) as *const dp_soc))) != 0)) {
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev) as u32)))) { break '__kf_loop_1; }
                    lmac_id = dp_get_lmac_id_for_pdev_id(soc, i, (((*(pdev)).pdev_id) as u32));
                    srng = (((((((&raw mut (*(soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng);
                    if !((*(srng)).base_vaddr_unaligned).is_null() {
                        continue '__kf_loop_1;
                    }
                    if (dp_srng_alloc(soc, srng, (15 as i32), ring_size, ((0 as i32)) != 0)) != 0 {
                        qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK:SRNG setup failed forrxdma_err_dst_ring\0".as_ptr()) as *const u8), ((b"dp_pdev_srng_alloc\0".as_ptr()) as *const u8), soc);
                        break '__lbl_fail1;
                    }
                }
            }
        }
        return (0 as u32);
    } // label: fail1
    dp_pdev_srng_free(pdev);
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 15664
#[inline(always)]
unsafe extern "C" fn dp_init_link_peer_stats_enabled(mut pdev: *mut dp_pdev) {
    dp_pdev::__bf_set_link_peer_stats(((pdev) as *mut dp_pdev), ((wlan_cfg_is_peer_link_stats_enabled((*((*(pdev)).soc)).wlan_cfg_ctx)) as u8));
}

// source line 15719
unsafe extern "C" fn dp_ipa_rx_desc_list_init(mut pdev: *mut dp_pdev) -> u16 {
    return (0 as u16);
}

// source line 15725
unsafe extern "C" fn dp_pdev_init(mut txrx_soc: *mut cdp_soc_t, mut htc_handle: *mut opaque_htc_handle, mut qdf_osdev: *mut __qdf_device, mut pdev_id: u8) -> u32 {
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut nss_cfg: i32 = 0 as i32;
    let mut sojourn_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    '__lbl_fail0: {
        '__lbl_fail1: {
            '__lbl_fail2: {
                '__lbl_fail3: {
                    '__lbl_fail4: {
                        soc = ((txrx_soc) as *mut dp_soc);
                        pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((pdev_id) as isize));
                        soc_cfg_ctx = (*(soc)).wlan_cfg_ctx;
                        (*(pdev)).soc = soc;
                        (*(pdev)).pdev_id = pdev_id;
                        (*(pdev)).pdev_deinit = ((0 as i32)) != 0;
                        if (dp_wdi_event_attach(pdev)) != 0 {
                            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"dp_wdi_evet_attach failed\0".as_ptr()) as *const u8));
                            break '__lbl_fail0;
                        }
                        if (dp_pdev_srng_init(pdev)) != 0 {
                            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Failed to initialize pdev srng rings\0".as_ptr()) as *const u8), ((b"dp_pdev_init\0".as_ptr()) as *const u8), soc);
                            break '__lbl_fail1;
                        }
                        if wlan_cfg_is_ipa_enabled((*(soc)).wlan_cfg_ctx) {
                            hal_tx_init_data_ring((*(soc)).hal_soc, ((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset(((4 as i32)) as isize))).hal_srng);
                            dp_ipa_hal_tx_init_alt_data_ring(soc);
                        }
                        dp_tx_init_cmd_credit_ring(soc);
                        dp_tx_pdev_init(pdev);
                        nss_cfg = wlan_cfg_get_dp_soc_nss_cfg(soc_cfg_ctx);
                        wlan_cfg_set_dp_pdev_nss_enabled((*(pdev)).wlan_cfg_ctx, ((nss_cfg) & ((((1 as i32)) << ((((pdev_id) as i32)) as u32)))));
                        (*(pdev)).target_pdev_id = ((dp_calculate_target_pdev_id_from_host_pdev_id(soc, ((pdev_id) as u32))) as u8);
                        if (((((((*(soc)).preferred_hw_mode) as i32)) == ((7 as i32)))) && ((((((*(pdev)).lmac_id) as i32)) == ((2 as i32))))) {
                            (*(pdev)).target_pdev_id = (((2 as i32)) as u8);
                        }
                        if (wlan_cfg_get_dp_soc_nss_cfg((*(soc)).wlan_cfg_ctx)) != 0 {
                            dp_soc_reset_cpu_ring_map(soc);
                            dp_soc_reset_intr_mask(soc);
                        }
                        if (wlan_cfg_get_dp_soc_dpdk_cfg((*(soc)).ctrl_psoc)) != 0 {
                            dp_soc_reset_dpdk_intr_mask(soc);
                        }
                        {
                            (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
                            (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_last = (((&raw mut (*((((&raw mut (*(pdev)).vdev_list)) as *mut __anon_rec_0d534d29d0b3))).tqh_first)) as *mut *mut dp_vdev);
                        }
                        qdf_spinlock_create((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock), ((b"dp_pdev_init\0".as_ptr()) as *const u8), (15799 as i32));
                        (*(pdev)).vdev_count = (0 as u16);
                        (*(pdev)).is_lro_hash_configured = (0 as u8);
                        qdf_spinlock_create((((&raw mut (*(pdev)).tx_mutex)) as *mut qdf_spinlock), ((b"dp_pdev_init\0".as_ptr()) as *const u8), (15803 as i32));
                        (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
                        (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
                        (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = ((1 as i32)).wrapping_neg();
                        qdf_mem_zero((((((&raw mut (*(pdev)).stats)) as *mut cdp_pdev_stats)) as *mut core::ffi::c_void), (((81128u64)) as u32));
                        dp_local_peer_id_pool_init(pdev);
                        dp_dscp_tid_map_setup(pdev);
                        dp_pcp_tid_map_setup(pdev);
                        dp_pdev_set_default_reo(pdev);
                        qdf_mem_zero((((((&raw mut (*(pdev)).sojourn_stats)) as *mut cdp_tx_sojourn_stats)) as *mut core::ffi::c_void), (((144u64)) as u32));
                        (*(pdev)).sojourn_buf = qdf_nbuf_alloc_fl((*((*(pdev)).soc)).osdev, (144u64), (0 as i32), (4 as i32), (1 as i32), ((b"dp_pdev_init\0".as_ptr()) as *const u8), (((15822 as i32)) as u32));
                        if (!(!((*(pdev)).sojourn_buf).is_null())) {
                            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Failed to allocate sojourn buf\0".as_ptr()) as *const u8), ((b"dp_pdev_init\0".as_ptr()) as *const u8), soc);
                            break '__lbl_fail2;
                        }
                        sojourn_buf = ((qdf_nbuf_data((*(pdev)).sojourn_buf)) as *mut core::ffi::c_void);
                        qdf_mem_zero(sojourn_buf, (((144u64)) as u32));
                        qdf_event_create((((&raw mut (*(pdev)).fw_peer_stats_event)) as *mut qdf_evt));
                        qdf_event_create((((&raw mut (*(pdev)).fw_stats_event)) as *mut qdf_evt));
                        qdf_event_create((((&raw mut (*(pdev)).fw_obss_stats_event)) as *mut qdf_evt));
                        qdf_event_create((((&raw mut (*(pdev)).vdev_tx_nss_stats_event)) as *mut qdf_evt));
                        (*(pdev)).num_tx_allowed = ((wlan_cfg_get_max_tx_desc_pool((*(soc)).wlan_cfg_ctx)) as u32);
                        (*(pdev)).num_tx_spl_allowed = ((wlan_cfg_get_num_tx_spl_desc((*(soc)).wlan_cfg_ctx)) as u32);
                        (*(pdev)).num_reg_tx_allowed = (((*(pdev)).num_tx_allowed).wrapping_sub((*(pdev)).num_tx_spl_allowed));
                        if (dp_rxdma_ring_setup(soc, pdev)) != 0 {
                            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: RXDMA ring config failed\0".as_ptr()) as *const u8), ((b"dp_pdev_init\0".as_ptr()) as *const u8), soc);
                            break '__lbl_fail3;
                        }
                        if ((dp_pdev_bkp_stats_attach(pdev)) != ((0 as u32))) {
                            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_pdev_bkp_stats_attach failed\0".as_ptr()) as *const u8), ((b"dp_pdev_init\0".as_ptr()) as *const u8));
                            break '__lbl_fail3;
                        }
                        if (dp_monitor_pdev_init(pdev)) != 0 {
                            qdf_trace_msg((((124 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_monitor_pdev_init failed\0".as_ptr()) as *const u8), ((b"dp_pdev_init\0".as_ptr()) as *const u8), soc);
                            break '__lbl_fail4;
                        }
                        dp_rx_pdev_desc_pool_init(pdev);
                        dp_ipa_rx_desc_list_init(pdev);
                        dp_rx_pdev_buffers_alloc(pdev);
                        dp_init_tso_stats(pdev);
                        dp_init_link_peer_stats_enabled(pdev);
                        (*(pdev)).tx_fast_flag = (((4 as i32)) as u32);
                        if (dp_soc::__bf_get_hw_txrx_stats_en(((soc) as *const dp_soc))) != 0 {
                            { let __lp = ((&raw mut (*(pdev)).tx_fast_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
                        }
                        (*(pdev)).rx_fast_flag = ((0 as i32)) != 0;
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Mem stats: DMA = %u HEAP = %u SKB = %u\0".as_ptr()) as *const u8), ((b"dp_pdev_init\0".as_ptr()) as *const u8), qdf_dma_mem_stats_read(), qdf_heap_mem_stats_read(), qdf_skb_total_mem_stats_read());
                        return (0 as u32);
                    } // label: fail4
                    dp_pdev_bkp_stats_detach(pdev);
                } // label: fail3
                dp_rxdma_ring_cleanup(soc, pdev);
                qdf_nbuf_free((*(pdev)).sojourn_buf);
            } // label: fail2
            qdf_spinlock_destroy((((&raw mut (*(pdev)).tx_mutex)) as *mut qdf_spinlock));
            qdf_spinlock_destroy((((&raw mut (*(pdev)).vdev_list_lock)) as *mut qdf_spinlock));
            dp_pdev_srng_deinit(pdev);
        } // label: fail1
        dp_wdi_event_detach(pdev);
    } // label: fail0
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 15905
unsafe extern "C" fn dp_pdev_init_wifi3(mut txrx_soc: *mut cdp_soc_t, mut htc_handle: *mut opaque_htc_handle, mut qdf_osdev: *mut __qdf_device, mut pdev_id: u8) -> u32 {
    return dp_pdev_init(txrx_soc, htc_handle, qdf_osdev, pdev_id);
}

// source line 15914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_setup_direct_link_refill_ring(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) -> *mut dp_srng {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_setup_direct_link_refill_ring\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    }
    if (dp_srng_alloc(soc, (((&raw mut (*(pdev)).rx_refill_buf_ring4)) as *mut dp_srng), (14 as i32), (((640 as i32)) as u32), ((0 as i32)) != 0)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SRNG alloc failed for rx_refill_buf_ring4\0".as_ptr()) as *const u8), ((b"dp_setup_direct_link_refill_ring\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    }
    if (dp_srng_init(soc, (((&raw mut (*(pdev)).rx_refill_buf_ring4)) as *mut dp_srng), (14 as i32), (2 as i32), (0 as i32))) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SRNG init failed for rx_refill_buf_ring4\0".as_ptr()) as *const u8), ((b"dp_setup_direct_link_refill_ring\0".as_ptr()) as *const u8));
        dp_srng_free(soc, (((&raw mut (*(pdev)).rx_refill_buf_ring4)) as *mut dp_srng));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    }
    if (htt_srng_setup((*(soc)).htt_handle, ((pdev_id) as i32), ((*(pdev)).rx_refill_buf_ring4).hal_srng, (14 as i32))) != 0 {
        dp_srng_deinit(soc, (((&raw mut (*(pdev)).rx_refill_buf_ring4)) as *mut dp_srng), (14 as i32), (2 as i32));
        dp_srng_free(soc, (((&raw mut (*(pdev)).rx_refill_buf_ring4)) as *mut dp_srng));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    }
    return (((&raw mut (*(pdev)).rx_refill_buf_ring4)) as *mut dp_srng);
}

// source line 15949
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_destroy_direct_link_refill_ring(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_destroy_direct_link_refill_ring\0".as_ptr()) as *const u8));
        return;
    }
    dp_srng_deinit(soc, (((&raw mut (*(pdev)).rx_refill_buf_ring4)) as *mut dp_srng), (14 as i32), (0 as i32));
    dp_srng_free(soc, (((&raw mut (*(pdev)).rx_refill_buf_ring4)) as *mut dp_srng));
}

// source line 15966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_vlan_groupkey(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut vlan_id: u16, mut group_key: u16) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut status: u32 = 0 as u32;
    let mut vlan_map_size: u16 = 0 as u16;
    '__lbl_fail: {
        soc = cdp_soc_t_to_dp_soc(soc_hdl);
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((9 as i32)) as u32));
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Try: vdev_id %d, vdev %pK, multipass_en %d, vlan_id %d, group_key %d\0".as_ptr()) as *const u8), ((b"dp_set_vlan_groupkey\0".as_ptr()) as *const u8), ((vdev_id) as i32), vdev, (if !(vdev).is_null() { (((*(vdev)).multipass_en) as i32) } else { (0 as i32) }), ((vlan_id) as i32), ((group_key) as i32));
        if (((!(!(vdev).is_null()))) || ((!((*(vdev)).multipass_en)))) {
            status = (((4 as i32)) as u32);
            break '__lbl_fail;
        }
        if (!(!((*(vdev)).iv_vlan_map).is_null())) {
            vlan_map_size = (((8192 as u64)) as u16);
            (*(vdev)).iv_vlan_map = ((__qdf_mem_malloc(((vlan_map_size) as u64), ((b"dp_set_vlan_groupkey\0".as_ptr()) as *const u8), (((15985 as i32)) as u32))) as *mut u16);
            if (!(!((*(vdev)).iv_vlan_map).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: iv_vlan_map\0".as_ptr()) as *const u8), ((b"dp_set_vlan_groupkey\0".as_ptr()) as *const u8));
                status = (((2 as i32)) as u32);
                break '__lbl_fail;
            }
            qdf_mem_zero((((*(vdev)).iv_vlan_map) as *mut core::ffi::c_void), ((vlan_map_size) as u32));
        }
        if ((((vlan_id) as i32)) >= ((4096 as i32))) {
            status = (((4 as i32)) as u32);
            break '__lbl_fail;
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Successful setting: vdev_id %d, vlan_id %d, group_key %d\0".as_ptr()) as *const u8), ((b"dp_set_vlan_groupkey\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((vlan_id) as i32), ((group_key) as i32));
        (*((*(vdev)).iv_vlan_map).wrapping_offset((vlan_id) as isize)) = group_key;
        status = (0 as u32);
    } // label: fail
    if !(vdev).is_null() {
        dp_vdev_unref_delete(soc, vdev, (((9 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 16014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_remove_vlan_tag(mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) {
    let mut veth_hdr: vlan_ethhdr = core::mem::zeroed::<vlan_ethhdr>();
    let mut veh: *mut vlan_ethhdr = (((*(nbuf)).data) as *mut vlan_ethhdr);
    qdf_mem_copy((((((&raw mut (veth_hdr))) as *mut vlan_ethhdr)) as *mut core::ffi::c_void), ((veh) as *const core::ffi::c_void), (((18u64)) as u32));
    qdf_nbuf_pull_head(nbuf, (((4 as i32)) as u64));
    veh = (((*(nbuf)).data) as *mut vlan_ethhdr);
    qdf_mem_copy(((veh) as *mut core::ffi::c_void), (((((&raw mut (veth_hdr))) as *mut vlan_ethhdr)) as *const core::ffi::c_void), (((12 as i32)) as u32));
}

// source line 16034
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_vdev_multipass_deinit(mut vdev: *mut dp_vdev) {
    let mut txrx_peer: *mut dp_txrx_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
    qdf_spin_lock_bh((((&raw mut (*(vdev)).mpass_peer_mutex)) as *mut qdf_spinlock), ((b"dp_tx_vdev_multipass_deinit\0".as_ptr()) as *const u8));
    {
        txrx_peer = (*((((&raw mut (*(vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_txrx_peer = ((*(txrx_peer)).mpass_peer_list_elem).tqe_next; txrx_peer = __v; __v }; }
            if !(!(txrx_peer).is_null()) { break '__kf_loop_1; }
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peers present in mpass list : %d\0".as_ptr()) as *const u8), ((b"dp_tx_vdev_multipass_deinit\0".as_ptr()) as *const u8), (((*(txrx_peer)).peer_id) as i32));
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(vdev)).mpass_peer_mutex)) as *mut qdf_spinlock));
    if !((*(vdev)).iv_vlan_map).is_null() {
        __qdf_mem_free((((*(vdev)).iv_vlan_map) as *mut core::ffi::c_void));
        (*(vdev)).iv_vlan_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    }
    qdf_spinlock_destroy((((&raw mut (*(vdev)).mpass_peer_mutex)) as *mut qdf_spinlock));
}

// source line 16051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_multipass_list_init(mut vdev: *mut dp_vdev) {
    {
        (*((((&raw mut (*(vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_peer);
        (*((((&raw mut (*(vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_last = (((&raw mut (*((((&raw mut (*(vdev)).mpass_peer_list)) as *mut __anon_rec_212959c9caeb))).tqh_first)) as *mut *mut dp_txrx_peer);
    }
    qdf_spinlock_create((((&raw mut (*(vdev)).mpass_peer_mutex)) as *mut qdf_spinlock), ((b"dp_peer_multipass_list_init\0".as_ptr()) as *const u8), (16058 as i32));
}

// source line 16066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ssr_dump_srng_register(mut region_name: *mut u8, mut srng: *mut dp_srng, mut num: i32) {
    let mut ring: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    let mut ring_handle: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    if ((num) >= ((0 as i32))) {
        snprintf((((&raw mut (ring))) as *mut u8), (((30 as i32)) as u64), ((b"%s%s%d\0".as_ptr()) as *const u8), region_name, ((b"_\0".as_ptr()) as *mut u8), num);
    } else {
        snprintf((((&raw mut (ring))) as *mut u8), (((30 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), region_name);
    }
    snprintf((((&raw mut (ring_handle))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (ring))) as *mut u8), ((b"_handle\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_register_region((((&raw mut (ring_handle))) as *mut u8), (((*(srng)).hal_srng) as *mut core::ffi::c_void), (240u64));
    qdf_ssr_driver_dump_register_region((((&raw mut (ring))) as *mut u8), (*(srng)).base_vaddr_aligned, (((*(srng)).alloc_size) as u64));
}

// source line 16085
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ssr_dump_srng_unregister(mut region_name: *mut u8, mut num: i32) {
    let mut ring: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    let mut ring_handle: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    if ((num) >= ((0 as i32))) {
        snprintf((((&raw mut (ring))) as *mut u8), (((30 as i32)) as u64), ((b"%s%s%d\0".as_ptr()) as *const u8), region_name, ((b"_\0".as_ptr()) as *mut u8), num);
    } else {
        snprintf((((&raw mut (ring))) as *mut u8), (((30 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), region_name);
    }
    snprintf((((&raw mut (ring_handle))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (ring))) as *mut u8), ((b"_handle\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region((((&raw mut (ring))) as *mut u8));
    qdf_ssr_driver_dump_unregister_region((((&raw mut (ring_handle))) as *mut u8));
}

// source line 16101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ssr_dump_pdev_register(mut pdev: *mut dp_pdev, mut pdev_id: u8) {
    let mut pdev_str: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    snprintf((((&raw mut (pdev_str))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s%d\0".as_ptr()) as *const u8), ((b"dp_pdev\0".as_ptr()) as *mut u8), ((b"_\0".as_ptr()) as *mut u8), ((pdev_id) as i32));
    qdf_ssr_driver_dump_register_region((((&raw mut (pdev_str))) as *mut u8), ((pdev) as *mut core::ffi::c_void), (83648u64));
}

// source line 16109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ssr_dump_pdev_unregister(mut pdev_id: u8) {
    let mut pdev_str: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    snprintf((((&raw mut (pdev_str))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s%d\0".as_ptr()) as *const u8), ((b"dp_pdev\0".as_ptr()) as *mut u8), ((b"_\0".as_ptr()) as *mut u8), ((pdev_id) as i32));
    qdf_ssr_driver_dump_unregister_region((((&raw mut (pdev_str))) as *mut u8));
}

