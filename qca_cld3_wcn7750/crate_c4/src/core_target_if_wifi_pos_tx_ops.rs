// ===========================================================================
// LAYER 1: Module Core Logic — target_if_wifi_pos_tx_ops
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/src/target_if_wifi_pos_tx_ops.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
unsafe extern "C" fn target_if_wifi_pos_oem_data_req(mut pdev: *mut wlan_objmgr_pdev, mut req: *mut oem_data_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_hdl: *mut wmi_unified = get_wmi_unified_hdl_from_pdev(pdev);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"Send oem data req to target\0".as_ptr()) as *const u8));
    if (((!(!(req).is_null()))) || ((!(!((*(req)).data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: oem_data_req is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_oem_data_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMA closed, can't send oem data req cmd\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_oem_data_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_start_oem_data_cmd(wmi_hdl, (*(req)).data_len, (*(req)).data);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi cmd send failed\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_oem_data_req\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 99
#[inline(always)]
unsafe extern "C" fn target_if_wifi_pos_parse_measreq_chan_info(mut pdev: *mut wlan_objmgr_pdev, mut data_len: u32, mut data: *mut u8, mut chinfo: *mut rtt_channel_info) -> u32 {
    return (((11 as i32)) as u32);
}

// source line 146
unsafe extern "C" fn target_if_wifi_pos_send_rtt_pasn_auth_status(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut wlan_pasn_auth_status) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi: *mut wmi_unified = GET_WMI_HDL_FROM_PSOC(psoc);
    if (((!(!(psoc).is_null()))) || ((!(!(wmi).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_send_rtt_pasn_auth_status\0".as_ptr()) as *const u8), (if (!(!(psoc).is_null())) { ((b"psoc\0".as_ptr()) as *mut u8) } else { ((b"wmi_handle\0".as_ptr()) as *mut u8) }));
        return (((4 as i32)) as u32);
    }
    status = wmi_send_rtt_pasn_auth_status_cmd(wmi, data);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send pasn auth status cmd failed\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_send_rtt_pasn_auth_status\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 167
unsafe extern "C" fn target_if_wifi_pos_send_rtt_pasn_deauth(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi: *mut wmi_unified = GET_WMI_HDL_FROM_PSOC(psoc);
    if (((!(!(psoc).is_null()))) || ((!(!(wmi).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_send_rtt_pasn_deauth\0".as_ptr()) as *const u8), (if (!(!(psoc).is_null())) { ((b"psoc\0".as_ptr()) as *mut u8) } else { ((b"wmi_handle\0".as_ptr()) as *mut u8) }));
        return (((4 as i32)) as u32);
    }
    status = wmi_send_rtt_pasn_deauth_cmd(wmi, peer_mac);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send pasn deauth cmd failed\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_send_rtt_pasn_deauth\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 185
unsafe extern "C" fn target_if_wifi_pos_register_11az_ops(mut tx_ops: *mut wlan_lmac_if_wifi_pos_tx_ops) {
    (*(tx_ops)).send_rtt_pasn_auth_status = Some(target_if_wifi_pos_send_rtt_pasn_auth_status);
    (*(tx_ops)).send_rtt_pasn_deauth = Some(target_if_wifi_pos_send_rtt_pasn_deauth);
}

// source line 202
unsafe extern "C" fn target_if_wifi_pos_register_11az_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = (0 as u32);
    status = wmi_unified_register_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((262 as i32)) as u32), Some(target_if_wifi_pos_pasn_peer_create_ev_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register pasn peer create event_handler failed\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_register_11az_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_register_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((263 as i32)) as u32), Some(target_if_wifi_pos_pasn_peer_delete_ev_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register pasn peer delete event_handler failed\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_register_11az_events\0".as_ptr()) as *const u8));
        return status;
    }
    return status;
}

// source line 230
unsafe extern "C" fn target_if_wifi_pos_unregister_11az_events(mut psoc: *mut wlan_objmgr_psoc) {
    if (((!(!(psoc).is_null()))) || ((!(!(GET_WMI_HDL_FROM_PSOC(psoc)).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or psoc->tgt_if_handle is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_unregister_11az_events\0".as_ptr()) as *const u8));
        return;
    }
    wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((262 as i32)) as u32));
    wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((263 as i32)) as u32));
}

// source line 258
unsafe extern "C" fn target_if_wifi_pos_register_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    if (((!(!(psoc).is_null()))) || ((!(!(GET_WMI_HDL_FROM_PSOC(psoc)).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or psoc->tgt_if_handle is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_register_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_register_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((166 as i32)) as u32), Some(target_if_wifi_pos_oem_rsp_ev_handler), (0 as u8));
    ret = wmi_unified_register_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((26 as i32)) as u32), Some(wifi_pos_oem_cap_ev_handler), (0 as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_event_handler failed: err %d\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_register_events\0".as_ptr()) as *const u8), ret);
        return (((4 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((27 as i32)) as u32), Some(wifi_pos_oem_meas_rpt_ev_handler), (0 as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_event_handler failed: err %d\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_register_events\0".as_ptr()) as *const u8), ret);
        return (((4 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((28 as i32)) as u32), Some(wifi_pos_oem_err_rpt_ev_handler), (0 as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_event_handler failed: err %d\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_register_events\0".as_ptr()) as *const u8), ret);
        return (((4 as i32)) as u32);
    }
    target_if_wifi_pos_register_11az_events(psoc);
    return (0 as u32);
}

// source line 312
unsafe extern "C" fn target_if_wifi_pos_deregister_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (((!(!(psoc).is_null()))) || ((!(!(GET_WMI_HDL_FROM_PSOC(psoc)).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or psoc->tgt_if_handle is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_deregister_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((166 as i32)) as u32));
    wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((26 as i32)) as u32));
    wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((27 as i32)) as u32));
    wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((28 as i32)) as u32));
    target_if_wifi_pos_unregister_11az_events(psoc);
    return (0 as u32);
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wifi_pos_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    let mut wifi_pos_tx_ops: *mut wlan_lmac_if_wifi_pos_tx_ops = (((&raw mut (*(tx_ops)).wifi_pos_tx_ops)) as *mut wlan_lmac_if_wifi_pos_tx_ops);
    (*(wifi_pos_tx_ops)).wifi_pos_register_events = Some(target_if_wifi_pos_register_events);
    (*(wifi_pos_tx_ops)).wifi_pos_deregister_events = Some(target_if_wifi_pos_deregister_events);
    (*(wifi_pos_tx_ops)).data_req_tx = Some(target_if_wifi_pos_oem_data_req);
    (*(wifi_pos_tx_ops)).wifi_pos_convert_pdev_id_host_to_target = Some(target_if_wifi_pos_convert_pdev_id_host_to_target);
    (*(wifi_pos_tx_ops)).wifi_pos_convert_pdev_id_target_to_host = Some(target_if_wifi_pos_convert_pdev_id_target_to_host);
    (*(wifi_pos_tx_ops)).wifi_pos_get_vht_ch_width = Some(target_if_wifi_pos_get_vht_ch_width);
    (*(wifi_pos_tx_ops)).data_req_tx = Some(target_if_wifi_pos_oem_data_req);
    (*(wifi_pos_tx_ops)).wifi_pos_parse_measreq_chan_info = Some(target_if_wifi_pos_parse_measreq_chan_info);
    target_if_wifi_pos_register_11az_ops(wifi_pos_tx_ops);
}

