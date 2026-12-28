// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_vdev_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_vdev_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wmi_unified_vdev_set_neighbour_rx_cmd_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wmi_unified_vdev_set_neighbour_rx_cmd_send ; .previous");

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_tbttoffset_num_vdevs(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut num_vdevs: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_tbttoffset_num_vdevs).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_tbttoffset_num_vdevs).unwrap_unchecked())(wmi_handle, evt_buf, num_vdevs);
    }
    return (((16 as i32)) as u32);
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_multiple_vdev_restart_req_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut multiple_vdev_restart_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_multiple_vdev_restart_req_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_multiple_vdev_restart_req_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_multiple_vdev_set_param_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut multiple_vdev_set_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_multiple_vdev_set_param_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_multiple_vdev_set_param_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_beacon_send_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut beacon_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_beacon_send_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_beacon_send_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_start_resp(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut vdev_rsp: *mut vdev_start_response) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_start_resp).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_start_resp).unwrap_unchecked())(wmi_handle, evt_buf, vdev_rsp);
    }
    return (((16 as i32)) as u32);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_delete_resp(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut delete_rsp: *mut vdev_delete_response) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_delete_resp).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_delete_resp).unwrap_unchecked())(wmi_handle, evt_buf, delete_rsp);
    }
    return (((16 as i32)) as u32);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_peer_delete_all_response_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut delete_rsp: *mut peer_delete_all_response) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_peer_delete_all_response_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_peer_delete_all_response_event).unwrap_unchecked())(wmi_handle, evt_buf, delete_rsp);
    }
    return (((16 as i32)) as u32);
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_vdev_stopped_param(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut vdev_id: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_vdev_stopped_param).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_vdev_stopped_param).unwrap_unchecked())(wmi_handle, evt_buf, vdev_id);
    }
    return (((16 as i32)) as u32);
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_ext_tbttoffset_num_vdevs(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut num_vdevs: *mut u32) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_ext_tbttoffset_num_vdevs).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_ext_tbttoffset_num_vdevs).unwrap_unchecked())(wmi_handle, evt_buf, num_vdevs);
    }
    return (((16 as i32)) as u32);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_config_ratemask_cmd_send(mut wmi_handle: *mut wmi_unified, mut param: *mut config_ratemask_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_config_ratemask_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_config_ratemask_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_peer_filter_set_tx_cmd_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut set_tx_peer_filter) -> u32 {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    if ((*(ops)).send_peer_filter_set_tx_cmd).is_some() {
        return (((*(ops)).send_peer_filter_set_tx_cmd).unwrap_unchecked())(wmi_handle, macaddr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_neighbour_rx_cmd_send(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut set_neighbour_rx_params) -> u32 {
    if ((*((*(wmi_handle)).ops)).send_vdev_set_neighbour_rx_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_vdev_set_neighbour_rx_cmd).unwrap_unchecked())(wmi_handle, macaddr, param);
    }
    return (((16 as i32)) as u32);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_peer_vlan_config(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: peer_vlan_config_param) -> u32 {
    let mut peer_mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    qdf_mem_copy((((((&raw mut (peer_mac))) as *mut u8)) as *mut core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if ((*((*(wmi_handle)).ops)).send_peer_vlan_config_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).send_peer_vlan_config_cmd).unwrap_unchecked())(wmi_handle, (((&raw mut (peer_mac))) as *mut u8), (((&raw mut (param))) as *mut peer_vlan_config_param));
    }
    return (((16 as i32)) as u32);
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_multi_vdev_restart_resp_event(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut restart_rsp: *mut multi_vdev_restart_resp) -> u32 {
    if ((*((*(wmi_handle)).ops)).extract_multi_vdev_restart_resp_event).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_multi_vdev_restart_resp_event).unwrap_unchecked())(wmi_handle, evt_buf, restart_rsp);
    }
    return (((16 as i32)) as u32);
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_multisoc_tbtt_sync_cmd(mut wmi_handle: *mut wmi_unified, mut param: *mut rnr_tbtt_multisoc_sync_param) -> u32 {
    if ((*((*(wmi_handle)).ops)).multisoc_tbtt_sync_cmd).is_some() {
        return (((*((*(wmi_handle)).ops)).multisoc_tbtt_sync_cmd).unwrap_unchecked())(wmi_handle, param);
    }
    return (((16 as i32)) as u32);
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_param_sr_prohibit_send(mut wmi_hdl: *mut wmi_unified, mut srp_param: *mut sr_prohibit_param) -> u32 {
    if ((*((*(wmi_hdl)).ops)).vdev_param_sr_prohibit_send).is_some() {
        return (((*((*(wmi_hdl)).ops)).vdev_param_sr_prohibit_send).unwrap_unchecked())(wmi_hdl, srp_param);
    }
    return (((16 as i32)) as u32);
}

