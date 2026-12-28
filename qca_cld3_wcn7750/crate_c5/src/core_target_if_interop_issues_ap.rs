// ===========================================================================
// LAYER 1: Module Core Logic — target_if_interop_issues_ap
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/interop_issues_ap/src/target_if_interop_issues_ap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 45
unsafe extern "C" fn target_if_interop_issues_ap_event_handler(mut sc: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut data: wlan_interop_issues_ap_event = { let mut __init: wlan_interop_issues_ap_event = core::mem::zeroed();
__init.pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
__init };
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    psoc = target_if_get_psoc_from_scn_hdl(sc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"target_if_interop_issues_ap_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (data).psoc = psoc;
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_interop_issues_ap_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((wmi_extract_interop_issues_ap_ev_param(wmi_handle, ((event) as *mut core::ffi::c_void), (((&raw mut (data))) as *mut wlan_interop_issues_ap_event))) as i32);
    if (ret) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"interop issues ap macaddr: %pM\0".as_ptr()) as *const u8), (((&raw mut ((data).rap_addr).bytes)) as *mut u8));
    return ((tgt_interop_issues_ap_info_callback(psoc, (((&raw mut (data))) as *mut wlan_interop_issues_ap_event))) as i32);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_interop_issues_ap_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret_val: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_interop_issues_ap_register_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_interop_issues_ap_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret_val = wmi_unified_register_event_handler(wmi_handle, (((216 as i32)) as u32), Some(target_if_interop_issues_ap_event_handler), (0 as u8));
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register event cb\0".as_ptr()) as *const u8), ((b"target_if_interop_issues_ap_register_event_handler\0".as_ptr()) as *const u8));
    }
    return ret_val;
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_interop_issues_ap_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_interop_issues_ap_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_interop_issues_ap_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(wmi_handle, (((216 as i32)) as u32));
    return (0 as u32);
}

// source line 149
unsafe extern "C" fn target_if_set_interop_issues_ap_req(mut psoc: *mut wlan_objmgr_psoc, mut rap: *mut wlan_interop_issues_ap_info) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_set_interop_issues_ap_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_set_rap_ps_cmd(wmi_handle, rap);
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_interop_issues_ap_register_tx_ops(mut psoc: *mut wlan_objmgr_psoc, mut tx_ops: *mut wlan_interop_issues_ap_tx_ops) -> u32 {
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_interop_issues_ap_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(tx_ops)).set_rap_ps = Some(target_if_set_interop_issues_ap_req);
    return (0 as u32);
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_interop_issues_ap_unregister_tx_ops(mut psoc: *mut wlan_objmgr_psoc, mut tx_ops: *mut wlan_interop_issues_ap_tx_ops) -> u32 {
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_interop_issues_ap_unregister_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(tx_ops)).set_rap_ps = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_interop_issues_ap_info) -> u32>::None);
    return (0 as u32);
}

