// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_pmo_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_pmo_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_add_wow_wakeup_event_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut bitmap: *mut u32, mut enable: bool) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_add_wow_wakeup_event_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_add_wow_wakeup_event_cmd).unwrap_unchecked())(wmi_handle, vdev_id, bitmap, enable);
    }
    return (((16 as i32)) as u32);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wow_patterns_to_fw_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut ptrn_id: u8, mut ptrn: *const u8, mut ptrn_len: u8, mut ptrn_offset: u8, mut mask: *const u8, mut mask_len: u8, mut user: bool, mut default_patterns: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wow_patterns_to_fw_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wow_patterns_to_fw_cmd).unwrap_unchecked())(wmi_handle, vdev_id, ptrn_id, ptrn, ptrn_len, ptrn_offset, mask, mask_len, user, default_patterns);
    }
    return (((16 as i32)) as u32);
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_enable_arp_ns_offload_cmd(mut wmi_handle: *mut wmi_unified, mut arp_offload_req: *mut pmo_arp_offload_params, mut ns_offload_req: *mut pmo_ns_offload_params, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_enable_arp_ns_offload_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_enable_arp_ns_offload_cmd).unwrap_unchecked())(wmi_handle, arp_offload_req, ns_offload_req, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_add_clear_mcbc_filter_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut multicast_addr: qdf_mac_addr, mut clear_list: bool) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_add_clear_mcbc_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_add_clear_mcbc_filter_cmd).unwrap_unchecked())(wmi_handle, vdev_id, multicast_addr, clear_list);
    }
    return (((16 as i32)) as u32);
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_multiple_add_clear_mcbc_filter_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut filter_param: *mut pmo_mcast_filter_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_multiple_add_clear_mcbc_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_multiple_add_clear_mcbc_filter_cmd).unwrap_unchecked())(wmi_handle, vdev_id, filter_param);
    }
    return (((16 as i32)) as u32);
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_conf_hw_filter_cmd(mut wmi_handle: *mut wmi_unified, mut req: *mut pmo_hw_filter_params) -> u32 {
    if (!(((*((*(wmi_handle)).ops)).send_conf_hw_filter_cmd).is_some())) {
        return (((11 as i32)) as u32);
    }
    return (((*((*(wmi_handle)).ops)).send_conf_hw_filter_cmd).unwrap_unchecked())(wmi_handle, req);
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_gtk_offload_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut params: *mut pmo_gtk_req, mut enable_offload: bool, mut gtk_offload_opcode: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_gtk_offload_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_gtk_offload_cmd).unwrap_unchecked())(wmi_handle, vdev_id, params, enable_offload, gtk_offload_opcode);
    }
    return (((16 as i32)) as u32);
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_igmp_offload_cmd(mut wmi_handle: *mut wmi_unified, mut pmo_igmp_req: *mut pmo_igmp_offload_req) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_igmp_offload_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_igmp_offload_cmd).unwrap_unchecked())(wmi_handle, pmo_igmp_req);
    }
    return (((16 as i32)) as u32);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_process_gtk_offload_getinfo_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut offload_req_opcode: u64) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_process_gtk_offload_getinfo_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_process_gtk_offload_getinfo_cmd).unwrap_unchecked())(wmi_handle, vdev_id, offload_req_opcode);
    }
    return (((16 as i32)) as u32);
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_enable_enhance_multicast_offload_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut action: bool) -> u32 {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    if ((!(ops).is_null()) && (((*(ops)).send_enable_enhance_multicast_offload_cmd).is_some())) {
        return (((*(ops)).send_enable_enhance_multicast_offload_cmd).unwrap_unchecked())(wmi_handle, vdev_id, action);
    }
    return (((16 as i32)) as u32);
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_gtk_rsp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut gtk_rsp_param: *mut pmo_gtk_rsp_params, mut len: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_gtk_rsp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_gtk_rsp_event).unwrap_unchecked())(wmi_handle, evt_buf, gtk_rsp_param, len);
    }
    return (((16 as i32)) as u32);
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wow_sta_ra_filter_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut default_pattern: u8, mut rate_limit_interval: u16) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wow_sta_ra_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wow_sta_ra_filter_cmd).unwrap_unchecked())(wmi_handle, vdev_id, default_pattern, rate_limit_interval);
    }
    return (((16 as i32)) as u32);
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_action_frame_patterns_cmd(mut wmi_handle: *mut wmi_unified, mut action_params: *mut pmo_action_wakeup_set_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_action_frame_patterns_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_action_frame_patterns_cmd).unwrap_unchecked())(wmi_handle, action_params);
    }
    return (((16 as i32)) as u32);
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_lphb_config_hbenable_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_hb_set_enable_cmd_fixed_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_lphb_config_hbenable_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_lphb_config_hbenable_cmd).unwrap_unchecked())(wmi_handle, params);
    }
    return (((16 as i32)) as u32);
}

// source line 229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_lphb_config_tcp_params_cmd(mut wmi_handle: *mut wmi_unified, mut lphb_conf_req: *mut wmi_hb_set_tcp_params_cmd_fixed_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_lphb_config_tcp_params_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_lphb_config_tcp_params_cmd).unwrap_unchecked())(wmi_handle, lphb_conf_req);
    }
    return (((16 as i32)) as u32);
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_lphb_config_tcp_pkt_filter_cmd(mut wmi_handle: *mut wmi_unified, mut g_hb_tcp_filter_fp: *mut wmi_hb_set_tcp_pkt_filter_cmd_fixed_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_lphb_config_tcp_pkt_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_lphb_config_tcp_pkt_filter_cmd).unwrap_unchecked())(wmi_handle, g_hb_tcp_filter_fp);
    }
    return (((16 as i32)) as u32);
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_lphb_config_udp_params_cmd(mut wmi_handle: *mut wmi_unified, mut lphb_conf_req: *mut wmi_hb_set_udp_params_cmd_fixed_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_lphb_config_udp_params_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_lphb_config_udp_params_cmd).unwrap_unchecked())(wmi_handle, lphb_conf_req);
    }
    return (((16 as i32)) as u32);
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_lphb_config_udp_pkt_filter_cmd(mut wmi_handle: *mut wmi_unified, mut lphb_conf_req: *mut wmi_hb_set_udp_pkt_filter_cmd_fixed_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_lphb_config_udp_pkt_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_lphb_config_udp_pkt_filter_cmd).unwrap_unchecked())(wmi_handle, lphb_conf_req);
    }
    return (((16 as i32)) as u32);
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_enable_disable_packet_filter_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut enable: bool) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_enable_disable_packet_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_enable_disable_packet_filter_cmd).unwrap_unchecked())(wmi_handle, vdev_id, enable);
    }
    return (((16 as i32)) as u32);
}

// source line 286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_config_packet_filter_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut rcv_filter_param: *mut pmo_rcv_pkt_fltr_cfg, mut filter_id: u8, mut enable: bool) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_config_packet_filter_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_config_packet_filter_cmd).unwrap_unchecked())(wmi_handle, vdev_id, rcv_filter_param, filter_id, enable);
    }
    return (((16 as i32)) as u32);
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wow_delete_pattern_cmd(mut wmi_handle: *mut wmi_unified, mut ptrn_id: u8, mut vdev_id: u8) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wow_delete_pattern_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wow_delete_pattern_cmd).unwrap_unchecked())(wmi_handle, ptrn_id, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_host_wakeup_ind_to_fw_cmd(mut wmi_handle: *mut wmi_unified, mut tx_pending_ind: bool) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_host_wakeup_ind_to_fw_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_host_wakeup_ind_to_fw_cmd).unwrap_unchecked())(wmi_handle, tx_pending_ind);
    }
    return (((16 as i32)) as u32);
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_wow_timer_pattern_cmd(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut cookie: u32, mut time: u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_wow_timer_pattern_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_wow_timer_pattern_cmd).unwrap_unchecked())(wmi_handle, vdev_id, cookie, time);
    }
    return (((16 as i32)) as u32);
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_config_icmp_offload_cmd(mut wmi_handle: *mut wmi_unified, mut pmo_icmp_req: *mut pmo_icmp_offload) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_icmp_offload_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_icmp_offload_config_cmd).unwrap_unchecked())(wmi_handle, pmo_icmp_req);
    }
    return (((16 as i32)) as u32);
}

