// ===========================================================================
// LAYER 1: Module Core Logic — target_if_pmo_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/src/target_if_pmo_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[inline(always)]
unsafe extern "C" fn tgt_if_pmo_reg_pkt_filter_ops(mut pmo_tx_ops: *mut wlan_pmo_tx_ops) {
    (*(pmo_tx_ops)).send_set_pkt_filter = Some(target_if_pmo_send_pkt_filter_req);
    (*(pmo_tx_ops)).send_clear_pkt_filter = Some(target_if_pmo_clear_pkt_filter_req);
}

// source line 46
unsafe extern "C" fn update_pmo_igmp_tx_ops(mut pmo_tx_ops: *mut wlan_pmo_tx_ops) {
    (*(pmo_tx_ops)).send_igmp_offload_req = Some(target_if_pmo_send_igmp_offload_req);
}

// source line 57
unsafe extern "C" fn tgt_if_pmo_icmp_tx_ops(mut pmo_tx_ops: *mut wlan_pmo_tx_ops) {
    (*(pmo_tx_ops)).send_icmp_offload_req = Some(target_if_pmo_send_icmp_offload_req);
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_register_tx_ops(mut pmo_tx_ops: *mut wlan_pmo_tx_ops) {
    if (!(!(pmo_tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo_tx_ops is null\0".as_ptr()) as *const u8), ((b"target_if_pmo_register_tx_ops\0".as_ptr()) as *const u8));
        return;
    }
    (*(pmo_tx_ops)).send_arp_offload_req = Some(target_if_pmo_send_arp_offload_req);
    (*(pmo_tx_ops)).send_conf_hw_filter_req = Some(target_if_pmo_conf_hw_filter);
    (*(pmo_tx_ops)).send_ns_offload_req = Some(target_if_pmo_send_ns_offload_req);
    (*(pmo_tx_ops)).send_enable_wow_wakeup_event_req = Some(target_if_pmo_enable_wow_wakeup_event);
    (*(pmo_tx_ops)).send_disable_wow_wakeup_event_req = Some(target_if_pmo_disable_wow_wakeup_event);
    (*(pmo_tx_ops)).send_add_wow_pattern = Some(target_if_pmo_send_wow_patterns_to_fw);
    (*(pmo_tx_ops)).del_wow_pattern = Some(target_if_pmo_del_wow_patterns_to_fw);
    (*(pmo_tx_ops)).send_enhance_mc_offload_req = Some(target_if_pmo_send_enhance_mc_offload_req);
    (*(pmo_tx_ops)).send_set_mc_filter_req = Some(target_if_pmo_set_mc_filter_req);
    (*(pmo_tx_ops)).send_clear_mc_filter_req = Some(target_if_pmo_clear_mc_filter_req);
    (*(pmo_tx_ops)).get_multiple_mc_filter_support = Some(target_if_pmo_get_multiple_mc_filter_support);
    (*(pmo_tx_ops)).send_set_multiple_mc_filter_req = Some(target_if_pmo_set_multiple_mc_filter_req);
    (*(pmo_tx_ops)).send_clear_multiple_mc_filter_req = Some(target_if_pmo_clear_multiple_mc_filter_req);
    (*(pmo_tx_ops)).send_ra_filter_req = Some(target_if_pmo_send_ra_filter_req);
    (*(pmo_tx_ops)).send_gtk_offload_req = Some(target_if_pmo_send_gtk_offload_req);
    (*(pmo_tx_ops)).send_get_gtk_rsp_cmd = Some(target_if_pmo_send_gtk_response_req);
    (*(pmo_tx_ops)).send_action_frame_pattern_req = Some(target_if_pmo_send_action_frame_patterns);
    (*(pmo_tx_ops)).send_lphb_enable = Some(target_if_pmo_send_lphb_enable);
    (*(pmo_tx_ops)).send_lphb_tcp_params = Some(target_if_pmo_send_lphb_tcp_params);
    (*(pmo_tx_ops)).send_lphb_tcp_filter_req = Some(target_if_pmo_send_lphb_tcp_pkt_filter);
    (*(pmo_tx_ops)).send_lphb_upd_params = Some(target_if_pmo_send_lphb_udp_params);
    (*(pmo_tx_ops)).send_lphb_udp_filter_req = Some(target_if_pmo_send_lphb_udp_pkt_filter);
    (*(pmo_tx_ops)).send_vdev_param_update_req = Some(target_if_pmo_send_vdev_update_param_req);
    (*(pmo_tx_ops)).send_vdev_sta_ps_param_req = Some(target_if_pmo_send_vdev_ps_param_req);
    (*(pmo_tx_ops)).psoc_update_wow_bus_suspend = Some(target_if_pmo_psoc_update_bus_suspend);
    (*(pmo_tx_ops)).psoc_get_host_credits = Some(target_if_pmo_psoc_get_host_credits);
    update_pmo_igmp_tx_ops(pmo_tx_ops);
    (*(pmo_tx_ops)).psoc_get_pending_cmnds = Some(target_if_pmo_psoc_get_pending_cmnds);
    (*(pmo_tx_ops)).update_target_suspend_flag = Some(target_if_pmo_update_target_suspend_flag);
    (*(pmo_tx_ops)).update_target_suspend_acked_flag = Some(target_if_pmo_update_target_suspend_acked_flag);
    (*(pmo_tx_ops)).is_target_suspended = Some(target_if_pmo_is_target_suspended);
    (*(pmo_tx_ops)).psoc_send_wow_enable_req = Some(target_if_pmo_psoc_send_wow_enable_req);
    (*(pmo_tx_ops)).psoc_send_supend_req = Some(target_if_pmo_psoc_send_suspend_req);
    (*(pmo_tx_ops)).psoc_set_runtime_pm_in_progress = Some(target_if_pmo_set_runtime_pm_in_progress);
    (*(pmo_tx_ops)).psoc_get_runtime_pm_in_progress = Some(target_if_pmo_get_runtime_pm_in_progress);
    (*(pmo_tx_ops)).psoc_send_host_wakeup_ind = Some(target_if_pmo_psoc_send_host_wakeup_ind);
    (*(pmo_tx_ops)).psoc_send_target_resume_req = Some(target_if_pmo_psoc_send_target_resume_req);
    (*(pmo_tx_ops)).psoc_send_d0wow_enable_req = Some(target_if_pmo_psoc_send_d0wow_enable_req);
    (*(pmo_tx_ops)).psoc_send_d0wow_disable_req = Some(target_if_pmo_psoc_send_d0wow_disable_req);
    (*(pmo_tx_ops)).psoc_send_idle_roam_suspend_mode = Some(target_if_pmo_psoc_send_idle_monitor_cmd);
    tgt_if_pmo_reg_pkt_filter_ops(pmo_tx_ops);
    tgt_if_pmo_icmp_tx_ops(pmo_tx_ops);
    (*(pmo_tx_ops)).psoc_set_wow_enable_ack_failed = Some(target_if_pmo_set_wow_enable_ack_failed);
}

