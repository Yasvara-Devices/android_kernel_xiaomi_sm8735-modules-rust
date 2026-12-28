// ===========================================================================
// LAYER 1: Module Core Logic — target_if_reg_lte
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/regulatory/src/target_if_reg_lte.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
unsafe extern "C" fn tgt_reg_ch_avoid_event_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_rx_ops);
    let mut ch_avoid_event: ch_avoid_ind_type = core::mem::zeroed::<ch_avoid_ind_type>();
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    psoc = target_if_get_psoc_from_scn_hdl(handle);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_ch_avoid_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(reg_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_ch_avoid_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(reg_rx_ops)).reg_ch_avoid_event_handler).is_some())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_ch_avoid_event_handler is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_ch_avoid_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"tgt_reg_ch_avoid_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((wmi_extract_reg_ch_avoid_event(wmi_handle, event_buf, (((&raw mut (ch_avoid_event))) as *mut ch_avoid_ind_type), len)) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of CH avoid event failed\0".as_ptr()) as *const u8), ((b"tgt_reg_ch_avoid_event_handler\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    status = (((*(reg_rx_ops)).reg_ch_avoid_event_handler).unwrap_unchecked())(psoc, (((&raw mut (ch_avoid_event))) as *mut ch_avoid_ind_type));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to process CH avoid event\0".as_ptr()) as *const u8), ((b"tgt_reg_ch_avoid_event_handler\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_if_regulatory_register_ch_avoid_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_register_event(wmi_handle, (((98 as i32)) as u32), Some(tgt_reg_ch_avoid_event_handler));
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_if_regulatory_unregister_ch_avoid_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_unregister_event(wmi_handle, (((98 as i32)) as u32));
}

