// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_roam_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/wmi/src/wmi_unified_roam_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_gateway_params_cmd(mut wmi_handle: *mut wmi_unified, mut req: *mut gateway_update_req_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_gateway_params_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_gateway_params_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_rssi_monitoring_cmd(mut wmi_handle: *mut wmi_unified, mut req: *mut rssi_monitor_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_rssi_monitoring_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_rssi_monitoring_cmd).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_scan_offload_rssi_thresh_cmd(mut wmi_handle: *mut wmi_unified, mut roam_req: *mut wlan_roam_offload_scan_rssi_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_offload_rssi_thresh_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_offload_rssi_thresh_cmd).unwrap_unchecked())(wmi_handle, roam_req);
    }
    return (((16 as i32)) as u32);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_scan_offload_scan_period(mut wmi_handle: *mut wmi_unified, mut param: *mut wlan_roam_scan_period_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_offload_scan_period_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_offload_scan_period_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_mawc_params_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_mawc_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_mawc_params_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_mawc_params_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_scan_filter_cmd(mut wmi_handle: *mut wmi_unified, mut roam_req: *mut roam_scan_filter_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_filter_cmd).unwrap_unchecked())(wmi_handle, roam_req);
    }
    return (((16 as i32)) as u32);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_plm_stop_cmd(mut wmi_handle: *mut wmi_unified, mut plm: *const plm_req_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_plm_stop_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_plm_stop_cmd).unwrap_unchecked())(wmi_handle, plm);
    }
    return (((16 as i32)) as u32);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_plm_start_cmd(mut wmi_handle: *mut wmi_unified, mut plm: *const plm_req_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_plm_start_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_plm_start_cmd).unwrap_unchecked())(wmi_handle, plm);
    }
    return (((16 as i32)) as u32);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_ric_req_cmd(mut wmi_handle: *mut wmi_unified, mut msg: *mut core::ffi::c_void, mut is_add_ts: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_ric_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_ric_req_cmd).unwrap_unchecked())(wmi_handle, msg, is_add_ts);
    }
    return (((16 as i32)) as u32);
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_synch_complete_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_roam_synch_complete_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_roam_synch_complete_cmd).unwrap_unchecked())(wmi_handle, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_vendor_handoff_req_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut param_id: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_roam_vendor_handoff_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_roam_vendor_handoff_req_cmd).unwrap_unchecked())(wmi_handle, vdev_id, param_id);
    }
    return (((16 as i32)) as u32);
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_vendor_control_param_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut data: *mut *mut roam_vendor_handoff_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_vendor_control_param_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_vendor_control_param_event).unwrap_unchecked())(wmi_handle, event, len, data);
    }
    return (((16 as i32)) as u32);
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_synch_key_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut keys: *mut *mut wlan_crypto_key_entry, mut num_keys: *mut u8, mut mld_addr: *mut qdf_mac_addr) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_synch_key_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_synch_key_event).unwrap_unchecked())(wmi_handle, event, len, keys, num_keys, mld_addr);
    }
    return (((16 as i32)) as u32);
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_invoke_cmd(mut wmi_handle: *mut wmi_unified, mut roaminvoke: *mut roam_invoke_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_invoke_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_invoke_cmd).unwrap_unchecked())(wmi_handle, roaminvoke);
    }
    return (((16 as i32)) as u32);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_disconnect_roam_params(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_disconnect_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_disconnect_roam_params).is_some() {
        return (((*((*(wmi_handle)).ops)).send_disconnect_roam_params).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_idle_roam_params(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_idle_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_idle_roam_params).is_some() {
        return (((*((*(wmi_handle)).ops)).send_idle_roam_params).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_roam_preauth_status(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_roam_auth_status_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_preauth_status).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_preauth_status).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_pcl_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut set_pcl_cmd_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_set_pcl_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_set_pcl_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_mlo_config_cmd(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_mlo_config) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_mlo_config).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_mlo_config).unwrap_unchecked())(wmi_handle, req);
    }
    return (((16 as i32)) as u32);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_scan_offload_mode_cmd(mut wmi_handle: *mut wmi_unified, mut rso_cfg: *mut wlan_roam_scan_offload_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_offload_mode_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_offload_mode_cmd).unwrap_unchecked())(wmi_handle, rso_cfg);
    }
    return (((16 as i32)) as u32);
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_roam_scan_offload_ap_cmd(mut wmi_handle: *mut wmi_unified, mut ap_profile: *mut ap_profile_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_offload_ap_profile_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_offload_ap_profile_cmd).unwrap_unchecked())(wmi_handle, ap_profile);
    }
    return (((16 as i32)) as u32);
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_scan_offload_cmd(mut wmi_handle: *mut wmi_unified, mut command: u32, mut vdev_id: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_offload_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_offload_cmd).unwrap_unchecked())(wmi_handle, command, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_scan_offload_chan_list_cmd(mut wmi_handle: *mut wmi_unified, mut rso_ch_info: *mut wlan_roam_scan_channel_list) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_offload_chan_list_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_offload_chan_list_cmd).unwrap_unchecked())(wmi_handle, rso_ch_info);
    }
    return (((16 as i32)) as u32);
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_scan_offload_rssi_change_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_rssi_change_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_offload_rssi_change_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_offload_rssi_change_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_per_roam_config(mut wmi_handle: *mut wmi_unified, mut req_buf: *mut wlan_per_roam_config_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_per_roam_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_per_roam_config_cmd).unwrap_unchecked())(wmi_handle, req_buf);
    }
    return (((16 as i32)) as u32);
}

// source line 309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_limit_off_chan_cmd(mut wmi_handle: *mut wmi_unified, mut limit_off_chan_param: *mut wmi_limit_off_chan_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_limit_off_chan_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_limit_off_chan_cmd).unwrap_unchecked())(wmi_handle, limit_off_chan_param);
    }
    return (((16 as i32)) as u32);
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_roam_send_hlp_cmd(mut wmi_handle: *mut wmi_unified, mut req_buf: *mut hlp_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_hlp_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_hlp_cmd).unwrap_unchecked())(wmi_handle, req_buf);
    }
    return (((16 as i32)) as u32);
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_btm_config(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_btm_config) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_btm_config).is_some() {
        return (((*((*(wmi_handle)).ops)).send_btm_config).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_bss_load_config(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_bss_load_config) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_bss_load_config).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_bss_load_config).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_offload_11k_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_11k_offload_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_offload_11k_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_offload_11k_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_invoke_neighbor_report_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_invoke_neighbor_report_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_invoke_neighbor_report_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_invoke_neighbor_report_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_get_roam_scan_ch_list(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_roam_scan_ch_list_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_roam_scan_ch_list_req_cmd).unwrap_unchecked())(wmi_handle, ((vdev_id) as u32));
    }
    return (((16 as i32)) as u32);
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut roam_event: *mut roam_offload_roam_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_event).unwrap_unchecked())(wmi_handle, ((event) as *mut core::ffi::c_void), data_len, roam_event);
    }
    return (((16 as i32)) as u32);
}

// source line 401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_set_roam_triggers(mut wmi_handle: *mut wmi_unified, mut triggers: *mut wlan_roam_triggers) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_set_roam_trigger_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_set_roam_trigger_cmd).unwrap_unchecked())(wmi_handle, triggers);
    }
    return (((16 as i32)) as u32);
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_sync_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut len: u32, mut sync_ind: *mut *mut roam_offload_synch_ind) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_sync_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_sync_event).unwrap_unchecked())(wmi_handle, evt_buf, len, sync_ind);
    }
    return (((16 as i32)) as u32);
}

// source line 425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_sync_frame_event(mut wmi_handle: *mut wmi_unified, mut event: *mut core::ffi::c_void, mut len: u32, mut frame_ptr: *mut roam_synch_frame_ind) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_sync_frame_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_sync_frame_event).unwrap_unchecked())(wmi_handle, event, len, frame_ptr);
    }
    return (((16 as i32)) as u32);
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_btm_denylist_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut dst_list: *mut *mut roam_denylist_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_btm_dl_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_btm_dl_event).unwrap_unchecked())(wmi_handle, event, data_len, dst_list);
    }
    return (((16 as i32)) as u32);
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_disconnect_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut data: *mut vdev_disconnect_event_data) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_disconnect_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_disconnect_event).unwrap_unchecked())(wmi_handle, event, data_len, data);
    }
    return (((16 as i32)) as u32);
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_scan_chan_list(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut data: *mut *mut cm_roam_scan_ch_resp) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_scan_chan_list).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_scan_chan_list).unwrap_unchecked())(wmi_handle, event, data_len, data);
    }
    return (((16 as i32)) as u32);
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_roam_btm_response(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut roam_btm_response_data, mut idx: u8) -> u32 {
    if ((*((*(wmi)).ops)).extract_roam_btm_response_stats).is_some() {
        return (((*((*(wmi)).ops)).extract_roam_btm_response_stats).unwrap_unchecked())(wmi, evt_buf, dst, idx);
    }
    return (((16 as i32)) as u32);
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_roam_initial_info(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut roam_initial_data, mut idx: u8) -> u32 {
    if ((*((*(wmi)).ops)).extract_roam_initial_info).is_some() {
        return (((*((*(wmi)).ops)).extract_roam_initial_info).unwrap_unchecked())(wmi, evt_buf, dst, idx);
    }
    return (((16 as i32)) as u32);
}

// source line 499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_roam_msg_info(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut roam_msg_info, mut idx: u8) -> u32 {
    if ((*((*(wmi)).ops)).extract_roam_msg_info).is_some() {
        return (((*((*(wmi)).ops)).extract_roam_msg_info).unwrap_unchecked())(wmi, evt_buf, dst, idx);
    }
    return (((16 as i32)) as u32);
}

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_roam_extract_frame_info(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut roam_frame_stats, mut idx: u8, mut num_frames: u8) -> u32 {
    if ((*((*(wmi)).ops)).extract_roam_frame_info).is_some() {
        return (((*((*(wmi)).ops)).extract_roam_frame_info).unwrap_unchecked())(wmi, evt_buf, dst, idx, num_frames);
    }
    return (((16 as i32)) as u32);
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_extract_roam_ml_info(mut wmi_handle: *mut wmi_unified, mut event: *mut core::ffi::c_void, mut dst: *mut roam_mlo_link_info, mut timestamp: u64, mut idx: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_stats_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_ml_info).unwrap_unchecked())(wmi_handle, event, dst, timestamp, idx);
    }
    return (((16 as i32)) as u32);
}

// source line 536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_stats_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut stats_info: *mut *mut roam_stats_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_stats_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_stats_event).unwrap_unchecked())(wmi_handle, event, data_len, stats_info);
    }
    return (((16 as i32)) as u32);
}

// source line 550
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_auth_offload_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut auth_event: *mut auth_offload_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_auth_offload_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_auth_offload_event).unwrap_unchecked())(wmi_handle, event, data_len, auth_event);
    }
    return (((16 as i32)) as u32);
}

// source line 563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_pmkid_request(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut list: *mut *mut roam_pmkid_req_event) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_pmkid_request).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_pmkid_request).unwrap_unchecked())(wmi_handle, event, data_len, list);
    }
    return (((16 as i32)) as u32);
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_roam_candidate_frame_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut data: *mut roam_scan_candidate_frame) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_roam_candidate_frame).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_roam_candidate_frame).unwrap_unchecked())(wmi_handle, event, len, data);
    }
    return (((16 as i32)) as u32);
}

