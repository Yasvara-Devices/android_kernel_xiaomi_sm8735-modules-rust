// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_11be_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_11be_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_link_set_active_resp(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut resp: *mut mlo_link_set_active_resp) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_link_set_active_resp).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_link_set_active_resp).unwrap_unchecked())(wmi, evt_buf, resp);
    }
    return (((16 as i32)) as u32);
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_mlo_link_set_active_cmd(mut wmi: *mut wmi_unified, mut param: *mut mlo_link_set_active_param) -> u32 {
    if ((*((*(wmi)).ops)).send_mlo_link_set_active_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_mlo_link_set_active_cmd).unwrap_unchecked())(wmi, param);
    }
    return (((16 as i32)) as u32);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_mlo_peer_tid_to_link_map_cmd(mut wmi: *mut wmi_unified, mut params: *mut wmi_host_tid_to_link_map_params, mut t2lm_info: bool) -> u32 {
    if ((*((*(wmi)).ops)).send_mlo_peer_tid_to_link_map).is_some() {
        return (((*((*(wmi)).ops)).send_mlo_peer_tid_to_link_map).unwrap_unchecked())(wmi, params, t2lm_info);
    }
    return (((16 as i32)) as u32);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_mlo_vdev_tid_to_link_map_cmd(mut wmi: *mut wmi_unified, mut params: *mut wmi_host_tid_to_link_map_ap_params) -> u32 {
    if ((*((*(wmi)).ops)).send_mlo_vdev_tid_to_link_map).is_some() {
        return (((*((*(wmi)).ops)).send_mlo_vdev_tid_to_link_map).unwrap_unchecked())(wmi, params);
    }
    return (((16 as i32)) as u32);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_mlo_link_switch_req_cnf_cmd(mut wmi: *mut wmi_unified, mut params: *mut wlan_mlo_link_switch_cnf) -> u32 {
    if ((*((*(wmi)).ops)).send_mlo_link_switch_req_cnf_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_mlo_link_switch_req_cnf_cmd).unwrap_unchecked())(wmi, params);
    }
    return (((16 as i32)) as u32);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_link_switch_request_evt(mut wmi: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut req: *mut wlan_mlo_link_switch_req) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_link_switch_request_event).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_link_switch_request_event).unwrap_unchecked())(wmi, buf, req);
    }
    return (((16 as i32)) as u32);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_link_state_switch_evt(mut wmi: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut len: u8, mut info: *mut mlo_link_switch_state_info) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_link_state_switch_evt).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_link_state_switch_evt).unwrap_unchecked())(wmi, buf, len, info);
    }
    return (0 as u32);
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_mlo_link_state_request_cmd(mut wmi: *mut wmi_unified, mut params: *mut wmi_host_link_state_params) -> u32 {
    if ((*((*(wmi)).ops)).send_mlo_link_state_request).is_some() {
        return (((*((*(wmi)).ops)).send_mlo_link_state_request).unwrap_unchecked())(wmi, params);
    }
    return (((16 as i32)) as u32);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_link_set_bss_params_cmd(mut wmi: *mut wmi_unified, mut params: *mut wmi_host_link_bss_params) -> u32 {
    if ((*((*(wmi)).ops)).send_link_set_bss_params_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_link_set_bss_params_cmd).unwrap_unchecked())(wmi, params);
    }
    return (((16 as i32)) as u32);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_vdev_tid_to_link_map_event(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut resp: *mut mlo_vdev_host_tid_to_link_map_resp) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_vdev_tid_to_link_map_event).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_vdev_tid_to_link_map_event).unwrap_unchecked())(wmi, ((evt_buf) as *mut u8), resp);
    }
    return (((16 as i32)) as u32);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_vdev_bcast_tid_to_link_map_event(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut bcast: *mut mlo_bcast_t2lm_info) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_vdev_bcast_tid_to_link_map_event).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_vdev_bcast_tid_to_link_map_event).unwrap_unchecked())(wmi, evt_buf, bcast);
    }
    return (((16 as i32)) as u32);
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_link_state_info_event(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut params: *mut ml_link_state_info_event) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_link_state_event).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_link_state_event).unwrap_unchecked())(wmi, evt_buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_link_disable_request_evt(mut wmi: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut params: *mut mlo_link_disable_request_evt_params) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_link_disable_request_evt_param).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_link_disable_request_evt_param).unwrap_unchecked())(wmi, buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mgmt_rx_ml_cu_params(mut wmi: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut cu_params: *mut mlo_mgmt_ml_info) -> u32 {
    if ((*((*(wmi)).ops)).extract_mgmt_rx_ml_cu_params).is_some() {
        return (((*((*(wmi)).ops)).extract_mgmt_rx_ml_cu_params).unwrap_unchecked())(wmi, evt_buf, cu_params);
    }
    return (((16 as i32)) as u32);
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_mlo_link_removal_cmd(mut wmi: *mut wmi_unified, mut param: *const mlo_link_removal_cmd_params) -> u32 {
    if ((*((*(wmi)).ops)).send_mlo_link_removal_cmd).is_some() {
        return (((*((*(wmi)).ops)).send_mlo_link_removal_cmd).unwrap_unchecked())(wmi, param);
    }
    return (((16 as i32)) as u32);
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_mlo_vdev_pause(mut wmi: *mut wmi_unified, mut info: *mut mlo_vdev_pause) -> u32 {
    if ((*((*(wmi)).ops)).send_mlo_vdev_pause).is_some() {
        return (((*((*(wmi)).ops)).send_mlo_vdev_pause).unwrap_unchecked())(wmi, info);
    }
    return (((16 as i32)) as u32);
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_link_removal_evt_fixed_param(mut wmi: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut params: *mut mlo_link_removal_evt_params) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_link_removal_evt_fixed_param).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_link_removal_evt_fixed_param).unwrap_unchecked())(wmi, buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_3_link_tlt_selection_fixed_param(mut wmi: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut params: *mut mlo_tlt_selection_evt_params) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_3_link_tlt_selection_fixed_param).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_3_link_tlt_selection_fixed_param).unwrap_unchecked())(wmi, buf, params);
    }
    return (((16 as i32)) as u32);
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mlo_link_removal_tbtt_update(mut wmi: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut tbtt_info: *mut mlo_link_removal_tbtt_info) -> u32 {
    if ((*((*(wmi)).ops)).extract_mlo_link_removal_tbtt_update).is_some() {
        return (((*((*(wmi)).ops)).extract_mlo_link_removal_tbtt_update).unwrap_unchecked())(wmi, buf, tbtt_info);
    }
    return (((16 as i32)) as u32);
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_mgmt_rx_mlo_link_removal_info(mut wmi: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut link_removal_info: *mut mgmt_rx_mlo_link_removal_info, mut num_link_removal_info: i32) -> u32 {
    if ((*((*(wmi)).ops)).extract_mgmt_rx_mlo_link_removal_info).is_some() {
        return (((*((*(wmi)).ops)).extract_mgmt_rx_mlo_link_removal_info).unwrap_unchecked())(wmi, buf, link_removal_info, num_link_removal_info);
    }
    return (((16 as i32)) as u32);
}

