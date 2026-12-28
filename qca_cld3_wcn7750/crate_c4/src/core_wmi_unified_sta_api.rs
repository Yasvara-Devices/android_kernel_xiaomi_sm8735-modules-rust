// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_sta_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_sta_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_sta_sa_query_param_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut max_retries: u32, mut retry_interval: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_sta_sa_query_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_sta_sa_query_param_cmd).unwrap_unchecked())(wmi_handle, vdev_id, max_retries, retry_interval);
    }
    return (((16 as i32)) as u32);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_sta_keep_alive_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut sta_keep_alive_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_sta_keep_alive_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_sta_keep_alive_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_gtx_cfg_cmd(mut wmi_handle: *mut wmi_unified, mut if_id: u32, mut gtx_info: *mut wmi_gtx_config) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_set_gtx_cfg_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_set_gtx_cfg_cmd).unwrap_unchecked())(wmi_handle, if_id, gtx_info);
    }
    return (((16 as i32)) as u32);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_dhcp_ind(mut wmi_handle: *mut wmi_unified, mut ta_dhcp_ind: *mut wmi_peer_set_param_cmd_fixed_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_dhcp_ind_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_dhcp_ind_cmd).unwrap_unchecked())(wmi_handle, ta_dhcp_ind);
    }
    return (((16 as i32)) as u32);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_link_speed_cmd(mut wmi_handle: *mut wmi_unified, mut peer_macaddr: _wmi_mac_addr) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_link_speed_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_link_speed_cmd).unwrap_unchecked())(wmi_handle, peer_macaddr);
    }
    return (((16 as i32)) as u32);
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_fw_profiling_data_cmd(mut wmi_handle: *mut wmi_unified, mut cmd: u32, mut value1: u32, mut value2: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_fw_profiling_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_fw_profiling_cmd).unwrap_unchecked())(wmi_handle, cmd, value1, value2);
    }
    return (((16 as i32)) as u32);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_nat_keepalive_en_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_nat_keepalive_en_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_nat_keepalive_en_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wlm_latency_level_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut wlm_latency_level_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wlm_latency_level_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wlm_latency_level_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_set_ie_info_cmd(mut wmi_handle: *mut wmi_unified, mut ie_info: *mut vdev_ie_info_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_set_ie_info_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_set_ie_info_cmd).unwrap_unchecked())(wmi_handle, ie_info);
    }
    return (((16 as i32)) as u32);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_base_macaddr_indicate_cmd(mut wmi_handle: *mut wmi_unified, mut custom_addr: *mut u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_base_macaddr_indicate_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_base_macaddr_indicate_cmd).unwrap_unchecked())(wmi_handle, custom_addr);
    }
    return (((16 as i32)) as u32);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_tdls_offchan_mode_cmd(mut wmi_handle: *mut wmi_unified, mut chan_switch_params: *mut tdls_channel_switch_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_tdls_offchan_mode_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_tdls_offchan_mode_cmd).unwrap_unchecked())(wmi_handle, chan_switch_params);
    }
    return (((16 as i32)) as u32);
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_update_fw_tdls_state_cmd(mut wmi_handle: *mut wmi_unified, mut tdls_param: *mut tdls_info, mut tdls_state: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_update_fw_tdls_state_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_update_fw_tdls_state_cmd).unwrap_unchecked())(wmi_handle, tdls_param, tdls_state);
    }
    return (((16 as i32)) as u32);
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_update_tdls_peer_state_cmd(mut wmi_handle: *mut wmi_unified, mut peer_state: *mut tdls_peer_update_state, mut ch_mhz: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_update_tdls_peer_state_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_update_tdls_peer_state_cmd).unwrap_unchecked())(wmi_handle, peer_state, ch_mhz);
    }
    return (((16 as i32)) as u32);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_tdls_ev_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut tdls_event_info) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_tdls_ev_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_tdls_ev_param).unwrap_unchecked())(wmi_handle, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_reject_ap_list(mut wmi_handle: *mut wmi_unified, mut reject_params: *mut reject_ap_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_reject_ap_list_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_reject_ap_list_cmd).unwrap_unchecked())(wmi_handle, reject_params);
    }
    return (((16 as i32)) as u32);
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_tx_power_per_mcs_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut tx_power_per_mcs_rate) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_tx_power_per_mcs_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_tx_power_per_mcs_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_sar_limit_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut sar_limit_cmd_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_sar_limit_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_sar_limit_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_sar_limit_cmd(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).get_sar_limit_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).get_sar_limit_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_sar_limit_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut event: *mut sar_limit_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_sar_limit_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_sar_limit_event).unwrap_unchecked())(wmi_handle, evt_buf, event);
    }
    return (((16 as i32)) as u32);
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_sar2_result_event(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> u32 {
    let mut wmi_handle: *mut wmi_unified = ((handle) as *mut wmi_unified);
    if ((*((*(wmi_handle)).ops)).extract_sar2_result_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_sar2_result_event).unwrap_unchecked())(((wmi_handle) as *mut core::ffi::c_void), event, len);
    }
    return (((16 as i32)) as u32);
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_del_pmkid_cache(mut wmi_handle: *mut wmi_unified, mut req_buf: *mut wmi_unified_pmk_cache) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_del_pmkid_cache_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_del_pmkid_cache_cmd).unwrap_unchecked())(wmi_handle, req_buf);
    }
    return (((16 as i32)) as u32);
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_del_ts_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut ac: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_del_ts_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_del_ts_cmd).unwrap_unchecked())(wmi_handle, vdev_id, ac);
    }
    return (((16 as i32)) as u32);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_aggr_qos_cmd(mut wmi_handle: *mut wmi_unified, mut aggr_qos_rsp_msg: *mut aggr_add_ts_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_aggr_qos_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_aggr_qos_cmd).unwrap_unchecked())(wmi_handle, aggr_qos_rsp_msg);
    }
    return (((16 as i32)) as u32);
}

// source line 284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_add_ts_cmd(mut wmi_handle: *mut wmi_unified, mut msg: *mut add_ts_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_add_ts_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_add_ts_cmd).unwrap_unchecked())(wmi_handle, msg);
    }
    return (((16 as i32)) as u32);
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_add_periodic_tx_ptrn_cmd(mut wmi_handle: *mut wmi_unified, mut pattern: *mut periodic_tx_pattern, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_add_periodic_tx_ptrn_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_add_periodic_tx_ptrn_cmd).unwrap_unchecked())(wmi_handle, pattern, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_del_periodic_tx_ptrn_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut pattern_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_del_periodic_tx_ptrn_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_del_periodic_tx_ptrn_cmd).unwrap_unchecked())(wmi_handle, vdev_id, pattern_id);
    }
    return (((16 as i32)) as u32);
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_auto_shutdown_timer_cmd(mut wmi_handle: *mut wmi_unified, mut timer_val: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_auto_shutdown_timer_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_auto_shutdown_timer_cmd).unwrap_unchecked())(wmi_handle, timer_val);
    }
    return (((16 as i32)) as u32);
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_led_flashing_cmd(mut wmi_handle: *mut wmi_unified, mut flashing: *mut flashing_req_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_led_flashing_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_led_flashing_cmd).unwrap_unchecked())(wmi_handle, flashing);
    }
    return (((16 as i32)) as u32);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_ch_avoid_update_cmd(mut wmi_handle: *mut wmi_unified) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_ch_avoid_update_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_ch_avoid_update_cmd).unwrap_unchecked())(wmi_handle);
    }
    return (((16 as i32)) as u32);
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pdev_set_pcl_cmd(mut wmi_handle: *mut wmi_unified, mut msg: *mut wmi_pcl_chan_weights) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_set_pcl_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_set_pcl_cmd).unwrap_unchecked())(wmi_handle, msg);
    }
    return (((16 as i32)) as u32);
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_pdev_set_dual_mac_config_cmd(mut wmi_handle: *mut wmi_unified, mut msg: *mut policy_mgr_dual_mac_config) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_pdev_set_dual_mac_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_pdev_set_dual_mac_config_cmd).unwrap_unchecked())(wmi_handle, msg);
    }
    return (((16 as i32)) as u32);
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_adapt_dwelltime_params_cmd(mut wmi_handle: *mut wmi_unified, mut dwelltime_params: *mut wmi_adaptive_dwelltime_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_adapt_dwelltime_params_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_adapt_dwelltime_params_cmd).unwrap_unchecked())(wmi_handle, dwelltime_params);
    }
    return (((16 as i32)) as u32);
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_dbs_scan_sel_params_cmd(mut wmi_handle: *mut wmi_unified, mut dbs_scan_params: *mut wmi_dbs_scan_sel_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_dbs_scan_sel_params_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_dbs_scan_sel_params_cmd).unwrap_unchecked())(wmi_handle, dbs_scan_params);
    }
    return (((16 as i32)) as u32);
}

// source line 398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_arp_stats_req(mut wmi_handle: *mut wmi_unified, mut req_buf: *mut set_arp_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_arp_stats_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_arp_stats_req_cmd).unwrap_unchecked())(wmi_handle, req_buf);
    }
    return (((16 as i32)) as u32);
}

// source line 408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_arp_stats_req(mut wmi_handle: *mut wmi_unified, mut req_buf: *mut get_arp_stats) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_get_arp_stats_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_get_arp_stats_req_cmd).unwrap_unchecked())(wmi_handle, req_buf);
    }
    return (((16 as i32)) as u32);
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_unmap_conf_send(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut peer_id_cnt: u32, mut peer_id_list: *mut u16) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_peer_unmap_conf_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_unmap_conf_cmd).unwrap_unchecked())(wmi_handle, vdev_id, peer_id_cnt, peer_id_list);
    }
    return (((16 as i32)) as u32);
}

