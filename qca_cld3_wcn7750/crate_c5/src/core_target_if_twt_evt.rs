// ===========================================================================
// LAYER 1: Module Core Logic — target_if_twt_evt
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/twt/src/target_if_twt_evt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_en_complete_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    let mut event: twt_enable_complete_event_param = core::mem::zeroed::<twt_enable_complete_event_param>();
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_twt_en_complete_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_twt_en_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
        if (!(!(rx_ops).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_twt_en_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        twt_rx_ops = (((&raw mut (*(rx_ops)).twt_rx_ops)) as *mut wlan_lmac_if_twt_rx_ops);
        if (((!(!(twt_rx_ops).is_null()))) || ((!(((*(twt_rx_ops)).twt_enable_comp_cb).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT rx_ops comp_cb is NULL\0".as_ptr()) as *const u8), ((b"target_if_twt_en_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_en_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_extract_twt_enable_comp_event(wmi_handle, data, (((&raw mut (event))) as *mut twt_enable_complete_event_param));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT enable extract event failed(status=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_en_complete_event_handler\0".as_ptr()) as *const u8), status);
            break '__lbl_end;
        }
        status = (((*(twt_rx_ops)).twt_enable_comp_cb).unwrap_unchecked())(psoc, (((&raw mut (event))) as *mut twt_enable_complete_event_param));
    } // label: end
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_disable_comp_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    let mut event: twt_disable_complete_event_param = core::mem::zeroed::<twt_disable_complete_event_param>();
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_twt_disable_comp_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_twt_disable_comp_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
        if (!(!(rx_ops).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_twt_disable_comp_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        twt_rx_ops = (((&raw mut (*(rx_ops)).twt_rx_ops)) as *mut wlan_lmac_if_twt_rx_ops);
        if (((!(!(twt_rx_ops).is_null()))) || ((!(((*(twt_rx_ops)).twt_disable_comp_cb).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT rx_ops comp_cb is NULL\0".as_ptr()) as *const u8), ((b"target_if_twt_disable_comp_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_disable_comp_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_extract_twt_disable_comp_event(wmi_handle, data, (((&raw mut (event))) as *mut twt_disable_complete_event_param));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT disable extract event failed(status=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_disable_comp_event_handler\0".as_ptr()) as *const u8), status);
            break '__lbl_end;
        }
        status = (((*(twt_rx_ops)).twt_disable_comp_cb).unwrap_unchecked())(psoc, (((&raw mut (event))) as *mut twt_disable_complete_event_param));
    } // label: end
    return qdf_status_to_os_return(status);
    0 as i32
}

