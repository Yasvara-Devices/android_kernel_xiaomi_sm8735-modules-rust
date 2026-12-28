// ===========================================================================
// LAYER 1: Module Core Logic — target_if_coex
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/coex/src/target_if_coex.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
unsafe extern "C" fn target_if_coex_config_send(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut coex_config_params) -> u32 {
    let mut pdev_wmi_handle: *mut wmi_unified = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_coex_config_send\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_send_coex_config_cmd(pdev_wmi_handle, param);
}

// source line 56
unsafe extern "C" fn target_if_coex_multi_config_send(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut coex_multi_config) -> u32 {
    let mut pdev_wmi_handle: *mut wmi_unified = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_coex_multi_config_send\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_send_coex_multi_config_cmd(pdev_wmi_handle, param);
}

// source line 78
unsafe extern "C" fn target_if_coex_get_multi_config_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_coex_get_multi_config_support\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((184 as i32)) as u32));
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_coex_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut coex_ops: *mut wlan_lmac_if_coex_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coex_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_coex_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coex_ops = (((&raw mut (*(tx_ops)).coex_ops)) as *mut wlan_lmac_if_coex_tx_ops);
    (*(coex_ops)).coex_config_send = Some(target_if_coex_config_send);
    (*(coex_ops)).coex_multi_config_send = Some(target_if_coex_multi_config_send);
    (*(coex_ops)).coex_get_multi_config_support = Some(target_if_coex_get_multi_config_support);
    return (0 as u32);
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbam_process_event(mut psoc: *mut wlan_objmgr_psoc, mut resp: u32) -> u32 {
    let mut coex_obj: *mut coex_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_psoc_obj);
    let mut cb: *mut wlan_coex_callback = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_coex_callback);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_dbam_process_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coex_obj = wlan_psoc_get_coex_obj_fl(psoc, ((b"target_if_dbam_process_event\0".as_ptr()) as *const u8), (((123 as i32)) as u32));
    if (!(!(coex_obj).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get coex_obj\0".as_ptr()) as *const u8), ((b"target_if_dbam_process_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cb = (((&raw mut (*(coex_obj)).cb)) as *mut wlan_coex_callback);
    if ((*(cb)).set_dbam_config_cb).is_some() {
        (((*(cb)).set_dbam_config_cb).unwrap_unchecked())((*(cb)).set_dbam_config_ctx, (((&raw mut (resp))) as *mut u32));
    }
    return (0 as u32);
}

// source line 145
unsafe extern "C" fn target_if_dbam_response_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_dbam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dbam_rx_ops);
    let mut resp: coex_dbam_config_resp = { let mut __init: coex_dbam_config_resp = core::mem::zeroed();
__init.dbam_resp = (0 as u32);
__init };
    __qdf_trace_noop((((73 as i32)) as u32), ((b"scn:%pK, data:%pK, datalen:%d\0".as_ptr()) as *const u8), scn, data, len);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_dbam_response_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is Null\0".as_ptr()) as *const u8), ((b"target_if_dbam_response_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = wlan_psoc_get_dbam_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).dbam_resp_event).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_dbam_response_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_dbam_response_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_dbam_config_response(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (resp))) as *mut coex_dbam_config_resp));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract dbam config response\0".as_ptr()) as *const u8), ((b"target_if_dbam_response_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = (((*(rx_ops)).dbam_resp_event).unwrap_unchecked())(psoc, (resp).dbam_resp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: process dbam response event failed\0".as_ptr()) as *const u8), ((b"target_if_dbam_response_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 202
unsafe extern "C" fn target_if_dbam_config_send(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut coex_dbam_config_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_dbam_config_send\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_send_dbam_config_cmd(wmi_handle, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send DBAM config %d\0".as_ptr()) as *const u8), ((b"target_if_dbam_config_send\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 221
unsafe extern "C" fn target_if_dbam_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_dbam_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((265 as i32)) as u32), Some(target_if_dbam_response_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register dbam complete event cb\0".as_ptr()) as *const u8), ((b"target_if_dbam_register_event_handler\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 243
unsafe extern "C" fn target_if_dbam_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_dbam_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(wmi_handle, (((265 as i32)) as u32));
    return (0 as u32);
}

// source line 259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbam_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut dbam_tx_ops: *mut wlan_lmac_if_dbam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dbam_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dbam_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dbam_tx_ops = (((&raw mut (*(tx_ops)).dbam_tx_ops)) as *mut wlan_lmac_if_dbam_tx_ops);
    if (!(!(dbam_tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if dbam ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dbam_register_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dbam_tx_ops)).set_dbam_config = Some(target_if_dbam_config_send);
    (*(dbam_tx_ops)).dbam_event_attach = Some(target_if_dbam_register_event_handler);
    (*(dbam_tx_ops)).dbam_event_detach = Some(target_if_dbam_unregister_event_handler);
    return (0 as u32);
}

