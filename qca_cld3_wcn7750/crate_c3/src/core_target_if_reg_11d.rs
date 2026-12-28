// ===========================================================================
// LAYER 1: Module Core Logic — target_if_reg_11d
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/regulatory/src/target_if_reg_11d.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_if_regulatory_is_11d_offloaded(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((((!(reg_rx_ops).is_null()) && (((*(reg_rx_ops)).reg_ignore_fw_reg_offload_ind).is_some()))) && (((((((*(reg_rx_ops)).reg_ignore_fw_reg_offload_ind).unwrap_unchecked())(psoc)) as i32)) != 0)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Ignore fw reg 11d offload indication\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((132 as i32)) as u32));
}

// source line 56
unsafe extern "C" fn tgt_reg_11d_new_cc_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_rx_ops);
    let mut reg_11d_new_cc: reg_11d_new_country = core::mem::zeroed::<reg_11d_new_country>();
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    psoc = target_if_get_psoc_from_scn_hdl(handle);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_11d_new_cc_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (((!(!(reg_rx_ops).is_null()))) || ((!(((*(reg_rx_ops)).reg_11d_new_cc_handler).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_11d_new_cc_handler is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_11d_new_cc_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"tgt_reg_11d_new_cc_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((wmi_extract_reg_11d_new_cc_event(wmi_handle, event_buf, (((&raw mut (reg_11d_new_cc))) as *mut reg_11d_new_country), len)) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of new country event failed\0".as_ptr()) as *const u8), ((b"tgt_reg_11d_new_cc_handler\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    status = (((*(reg_rx_ops)).reg_11d_new_cc_handler).unwrap_unchecked())(psoc, (((&raw mut (reg_11d_new_cc))) as *mut reg_11d_new_country));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to process new country code event\0".as_ptr()) as *const u8), ((b"tgt_reg_11d_new_cc_handler\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"processed 11d new country code event\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_if_regulatory_register_11d_new_cc_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_register_event(wmi_handle, (((152 as i32)) as u32), Some(tgt_reg_11d_new_cc_handler));
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_if_regulatory_unregister_11d_new_cc_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_unregister_event(wmi_handle, (((152 as i32)) as u32));
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_if_regulatory_start_11d_scan(mut psoc: *mut wlan_objmgr_psoc, mut reg_start_11d_scan_req: *mut reg_start_11d_scan_req) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_send_start_11d_scan_cmd(wmi_handle, reg_start_11d_scan_req);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_if_regulatory_stop_11d_scan(mut psoc: *mut wlan_objmgr_psoc, mut reg_stop_11d_scan_req: *mut reg_stop_11d_scan_req) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_send_stop_11d_scan_cmd(wmi_handle, reg_stop_11d_scan_req);
}

