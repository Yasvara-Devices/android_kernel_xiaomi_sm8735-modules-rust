// ===========================================================================
// LAYER 1: Module Core Logic — target_if_pmo_lphb
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/src/target_if_pmo_lphb.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_lphb_enable(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_enable: *mut pmo_lphb_enable_req) -> u32 {
    let mut hb_enable_fp: wmi_hb_set_enable_cmd_fixed_param = core::mem::zeroed::<wmi_hb_set_enable_cmd_fixed_param>();
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(ts_lphb_enable).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LPHB Enable configuration is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((73 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: PMO_HB_SET_ENABLE enable=%d, item=%d, session=%d\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_enable\0".as_ptr()) as *const u8), (((*(ts_lphb_enable)).enable) as i32), (((*(ts_lphb_enable)).item) as i32), (((*(ts_lphb_enable)).session) as i32));
    if (((((((*(ts_lphb_enable)).item) as i32)) != ((1 as i32)))) && ((((((*(ts_lphb_enable)).item) as i32)) != ((2 as i32))))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LPHB configuration wrong item %d\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_enable\0".as_ptr()) as *const u8), (((*(ts_lphb_enable)).item) as i32));
        return (((16 as i32)) as u32);
    }
    (hb_enable_fp).vdev_id = (((*(ts_lphb_enable)).session) as u32);
    (hb_enable_fp).enable = (((*(ts_lphb_enable)).enable) as u32);
    (hb_enable_fp).item = (((*(ts_lphb_enable)).item) as u32);
    (hb_enable_fp).session = (((*(ts_lphb_enable)).session) as u32);
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_lphb_config_hbenable_cmd(wmi_handle, (((&raw mut (hb_enable_fp))) as *mut wmi_hb_set_enable_cmd_fixed_param));
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_lphb_tcp_params(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_tcp_param: *mut pmo_lphb_tcp_params) -> u32 {
    let mut hb_tcp_params_fp: wmi_hb_set_tcp_params_cmd_fixed_param = { let mut __init: wmi_hb_set_tcp_params_cmd_fixed_param = core::mem::zeroed();
__init.tlv_header = (0 as u32);
__init };
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(ts_lphb_tcp_param).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TCP params LPHB configuration is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_tcp_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((73 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: PMO --> WMI_HB_SET_TCP_PARAMS srv_ip=%08x, dev_ip=%08x, src_port=%d, dst_port=%d, timeout=%d, session=%d, gateway_mac= %pM, time_period_sec=%d,tcp_sn=%d\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_tcp_params\0".as_ptr()) as *const u8), (*(ts_lphb_tcp_param)).srv_ip, (*(ts_lphb_tcp_param)).dev_ip, (((*(ts_lphb_tcp_param)).src_port) as i32), (((*(ts_lphb_tcp_param)).dst_port) as i32), (((*(ts_lphb_tcp_param)).timeout) as i32), (((*(ts_lphb_tcp_param)).session) as i32), (((&raw mut ((*(ts_lphb_tcp_param)).gateway_mac).bytes)) as *mut u8), (((*(ts_lphb_tcp_param)).time_period_sec) as i32), (*(ts_lphb_tcp_param)).tcp_sn);
    (hb_tcp_params_fp).vdev_id = (((*(ts_lphb_tcp_param)).session) as u32);
    (hb_tcp_params_fp).srv_ip = (*(ts_lphb_tcp_param)).srv_ip;
    (hb_tcp_params_fp).dev_ip = (*(ts_lphb_tcp_param)).dev_ip;
    (hb_tcp_params_fp).seq = (*(ts_lphb_tcp_param)).tcp_sn;
    (hb_tcp_params_fp).src_port = (((*(ts_lphb_tcp_param)).src_port) as u32);
    (hb_tcp_params_fp).dst_port = (((*(ts_lphb_tcp_param)).dst_port) as u32);
    (hb_tcp_params_fp).interval = (((*(ts_lphb_tcp_param)).time_period_sec) as u32);
    (hb_tcp_params_fp).timeout = (((*(ts_lphb_tcp_param)).timeout) as u32);
    (hb_tcp_params_fp).session = (((*(ts_lphb_tcp_param)).session) as u32);
    {
        (*((((&raw mut (hb_tcp_params_fp).gateway_mac)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(ts_lphb_tcp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(ts_lphb_tcp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ts_lphb_tcp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ts_lphb_tcp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (hb_tcp_params_fp).gateway_mac)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(ts_lphb_tcp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(ts_lphb_tcp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_tcp_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_lphb_config_tcp_params_cmd(wmi_handle, (((&raw mut (hb_tcp_params_fp))) as *mut wmi_hb_set_tcp_params_cmd_fixed_param));
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_lphb_tcp_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_tcp_filter: *mut pmo_lphb_tcp_filter_req) -> u32 {
    let mut hb_tcp_filter_fp: wmi_hb_set_tcp_pkt_filter_cmd_fixed_param = { let mut __init: wmi_hb_set_tcp_pkt_filter_cmd_fixed_param = core::mem::zeroed();
__init.tlv_header = (0 as u32);
__init };
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(ts_lphb_tcp_filter).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TCP PKT FILTER LPHB configuration is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_tcp_pkt_filter\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((73 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SET_TCP_PKT_FILTER length=%d, offset=%d, session=%d, filter=%2x:%2x:%2x:%2x:%2x:%2x ...\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_tcp_pkt_filter\0".as_ptr()) as *const u8), (((*(ts_lphb_tcp_filter)).length) as i32), (((*(ts_lphb_tcp_filter)).offset) as i32), (((*(ts_lphb_tcp_filter)).session) as i32), (((*((((&raw mut (*(ts_lphb_tcp_filter)).filter)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_tcp_filter)).filter)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_tcp_filter)).filter)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_tcp_filter)).filter)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_tcp_filter)).filter)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_tcp_filter)).filter)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
    (hb_tcp_filter_fp).vdev_id = (((*(ts_lphb_tcp_filter)).session) as u32);
    (hb_tcp_filter_fp).length = (((*(ts_lphb_tcp_filter)).length) as u32);
    (hb_tcp_filter_fp).offset = (((*(ts_lphb_tcp_filter)).offset) as u32);
    (hb_tcp_filter_fp).session = (((*(ts_lphb_tcp_filter)).session) as u32);
    memcpy((((((&raw mut (hb_tcp_filter_fp).filter)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((((&raw mut (*(ts_lphb_tcp_filter)).filter)) as *mut [u8; 64])) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_tcp_pkt_filter\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_lphb_config_tcp_pkt_filter_cmd(wmi_handle, (((&raw mut (hb_tcp_filter_fp))) as *mut wmi_hb_set_tcp_pkt_filter_cmd_fixed_param));
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_lphb_udp_params(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_udp_param: *mut pmo_lphb_udp_params) -> u32 {
    let mut hb_udp_params_fp: wmi_hb_set_udp_params_cmd_fixed_param = { let mut __init: wmi_hb_set_udp_params_cmd_fixed_param = core::mem::zeroed();
__init.tlv_header = (0 as u32);
__init };
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(ts_lphb_udp_param).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: UDP param for LPHB configuration is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_udp_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((73 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: HB_SET_UDP_PARAMS srv_ip=%d, dev_ip=%d, src_port=%d, dst_port=%d, interval=%d, timeout=%d, session=%d, gateway_mac= %pM\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_udp_params\0".as_ptr()) as *const u8), (*(ts_lphb_udp_param)).srv_ip, (*(ts_lphb_udp_param)).dev_ip, (((*(ts_lphb_udp_param)).src_port) as i32), (((*(ts_lphb_udp_param)).dst_port) as i32), (((*(ts_lphb_udp_param)).interval) as i32), (((*(ts_lphb_udp_param)).timeout) as i32), (((*(ts_lphb_udp_param)).session) as i32), (((&raw mut ((*(ts_lphb_udp_param)).gateway_mac).bytes)) as *mut u8));
    (hb_udp_params_fp).vdev_id = (((*(ts_lphb_udp_param)).session) as u32);
    (hb_udp_params_fp).srv_ip = (*(ts_lphb_udp_param)).srv_ip;
    (hb_udp_params_fp).dev_ip = (*(ts_lphb_udp_param)).dev_ip;
    (hb_udp_params_fp).src_port = (((*(ts_lphb_udp_param)).src_port) as u32);
    (hb_udp_params_fp).dst_port = (((*(ts_lphb_udp_param)).dst_port) as u32);
    (hb_udp_params_fp).interval = (((*(ts_lphb_udp_param)).interval) as u32);
    (hb_udp_params_fp).timeout = (((*(ts_lphb_udp_param)).timeout) as u32);
    (hb_udp_params_fp).session = (((*(ts_lphb_udp_param)).session) as u32);
    {
        (*((((&raw mut (hb_udp_params_fp).gateway_mac)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(ts_lphb_udp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(ts_lphb_udp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ts_lphb_udp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ts_lphb_udp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (hb_udp_params_fp).gateway_mac)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(ts_lphb_udp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(ts_lphb_udp_param)).gateway_mac).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_udp_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_lphb_config_udp_params_cmd(wmi_handle, (((&raw mut (hb_udp_params_fp))) as *mut wmi_hb_set_udp_params_cmd_fixed_param));
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_lphb_udp_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_udp_filter: *mut pmo_lphb_udp_filter_req) -> u32 {
    let mut hb_udp_filter_fp: wmi_hb_set_udp_pkt_filter_cmd_fixed_param = { let mut __init: wmi_hb_set_udp_pkt_filter_cmd_fixed_param = core::mem::zeroed();
__init.tlv_header = (0 as u32);
__init };
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(ts_lphb_udp_filter).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LPHB UDP packet filter configuration is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_udp_pkt_filter\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((73 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SET_UDP_PKT_FILTER length=%d, offset=%d, session=%d, filter=%2x:%2x:%2x:%2x:%2x:%2x ...\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_udp_pkt_filter\0".as_ptr()) as *const u8), (((*(ts_lphb_udp_filter)).length) as i32), (((*(ts_lphb_udp_filter)).offset) as i32), (((*(ts_lphb_udp_filter)).session) as i32), (((*((((&raw mut (*(ts_lphb_udp_filter)).filter)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_udp_filter)).filter)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_udp_filter)).filter)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_udp_filter)).filter)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_udp_filter)).filter)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(ts_lphb_udp_filter)).filter)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
    (hb_udp_filter_fp).vdev_id = (((*(ts_lphb_udp_filter)).session) as u32);
    (hb_udp_filter_fp).length = (((*(ts_lphb_udp_filter)).length) as u32);
    (hb_udp_filter_fp).offset = (((*(ts_lphb_udp_filter)).offset) as u32);
    (hb_udp_filter_fp).session = (((*(ts_lphb_udp_filter)).session) as u32);
    qdf_mem_copy((((((&raw mut (hb_udp_filter_fp).filter)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((&raw mut (*(ts_lphb_udp_filter)).filter)) as *mut [u8; 64])) as *const core::ffi::c_void), (((32 as i32)) as u32));
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_lphb_udp_pkt_filter\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_lphb_config_udp_pkt_filter_cmd(wmi_handle, (((&raw mut (hb_udp_filter_fp))) as *mut wmi_hb_set_udp_pkt_filter_cmd_fixed_param));
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_lphb_evt_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut u8) -> u32 {
    let mut hb_fp: *mut wmi_hb_ind_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_hb_ind_event_fixed_param);
    let mut slphb_indication: *mut pmo_lphb_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_lphb_rsp);
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_out: {
        slphb_indication = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_lphb_rsp);
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_lphb_evt_handler\0".as_ptr()) as *const u8));
            qdf_status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        hb_fp = ((event) as *mut wmi_hb_ind_event_fixed_param);
        if (!(!(hb_fp).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi_hb_ind_event_fixed_param buffer\0".as_ptr()) as *const u8), ((b"target_if_pmo_lphb_evt_handler\0".as_ptr()) as *const u8));
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        __qdf_trace_noop((((73 as i32)) as u32), ((b"lphb indication received with\nvdev_id=%d, session=%d, reason=%d\0".as_ptr()) as *const u8), (*(hb_fp)).vdev_id, (*(hb_fp)).session, (*(hb_fp)).reason);
        slphb_indication = ((__qdf_mem_malloc((3u64), ((b"target_if_pmo_lphb_evt_handler\0".as_ptr()) as *const u8), (((261 as i32)) as u32))) as *mut pmo_lphb_rsp);
        if (!(!(slphb_indication).is_null())) {
            qdf_status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        (*(slphb_indication)).session_idx = (((*(hb_fp)).session) as u8);
        (*(slphb_indication)).protocol_type = (((*(hb_fp)).reason) as u8);
        (*(slphb_indication)).event_reason = (((*(hb_fp)).reason) as u8);
        qdf_status = pmo_tgt_lphb_rsp_evt(psoc, slphb_indication);
        if ((qdf_status) != ((0 as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to lphb_rsp_event\0".as_ptr()) as *const u8), ((b"target_if_pmo_lphb_evt_handler\0".as_ptr()) as *const u8));
        }
    } // label: out
    if !(slphb_indication).is_null() {
        __qdf_mem_free(((slphb_indication) as *mut core::ffi::c_void));
    }
    return qdf_status;
    0 as u32
}

