// ===========================================================================
// LAYER 1: Module Core Logic — target_if_scan
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/scan/src/target_if_scan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
#[inline(always)]
unsafe extern "C" fn target_if_scan_get_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_scan_rx_ops {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_scan_get_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_rx_ops);
    }
    return (((&raw mut (*(rx_ops)).scan)) as *mut wlan_lmac_if_scan_rx_ops);
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_update_aux_support(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_if_update_aux_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"target_if_update_aux_support\0".as_ptr()) as *const u8), (((58 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"target_if_update_aux_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wmi_service_enabled(wmi_handle, (((300 as i32)) as u32)) {
        (*(scan_obj)).aux_mac_support = ((1 as i32)) != 0;
    } else {
        (*(scan_obj)).aux_mac_support = ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"aux_mac_support:%d\0".as_ptr()) as *const u8), (((*(scan_obj)).aux_mac_support) as i32));
    return (0 as u32);
}

// source line 74
unsafe extern "C" fn target_if_scan_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut event_info: *mut scan_event_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_event_info);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut scan_rx_ops: *mut wlan_lmac_if_scan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_rx_ops);
    let mut status: u32 = 0 as u32;
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\n\0".as_ptr()) as *const u8), ((b"target_if_scan_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\n\0".as_ptr()) as *const u8), ((b"target_if_scan_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_scan_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event_info = ((__qdf_mem_malloc((56u64), ((b"target_if_scan_event_handler\0".as_ptr()) as *const u8), (((98 as i32)) as u32))) as *mut scan_event_info);
    if (!(!(event_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (wmi_extract_vdev_scan_ev_param(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (*(event_info)).event)) as *mut scan_event))) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract wmi scan event\0".as_ptr()) as *const u8), ((b"target_if_scan_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    scan_rx_ops = target_if_scan_get_rx_ops(psoc);
    if (!(!(scan_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_scan_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(scan_rx_ops)).scan_ev_handler).is_some() {
        status = (((*(scan_rx_ops)).scan_ev_handler).unwrap_unchecked())(psoc, event_info);
        if ((status) != ((0 as u32))) {
            __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_nlo_complete_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut len: u32) -> i32 {
    let mut event_info: *mut scan_event_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_event_info);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut scan_rx_ops: *mut wlan_lmac_if_scan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_rx_ops);
    let mut status: u32 = 0 as u32;
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_nlo_complete_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_nlo_complete_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_nlo_complete_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event_info = ((__qdf_mem_malloc((56u64), ((b"target_if_nlo_complete_handler\0".as_ptr()) as *const u8), (((158 as i32)) as u32))) as *mut scan_event_info);
    if (!(!(event_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (wmi_extract_nlo_complete_ev_param(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (*(event_info)).event)) as *mut scan_event))) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract WMI PNO complete event\0".as_ptr()) as *const u8), ((b"target_if_nlo_complete_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"PNO complete event received for vdev %d\0".as_ptr()) as *const u8), ((*(event_info)).event).vdev_id);
    scan_rx_ops = target_if_scan_get_rx_ops(psoc);
    if (!(!(scan_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_nlo_complete_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(scan_rx_ops)).scan_ev_handler).is_some() {
        status = (((*(scan_rx_ops)).scan_ev_handler).unwrap_unchecked())(psoc, event_info);
        if ((status) != ((0 as u32))) {
            __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_nlo_match_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut len: u32) -> i32 {
    let mut event_info: *mut scan_event_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_event_info);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut scan_rx_ops: *mut wlan_lmac_if_scan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_rx_ops);
    let mut status: u32 = 0 as u32;
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_nlo_match_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_nlo_match_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_nlo_match_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event_info = ((__qdf_mem_malloc((56u64), ((b"target_if_nlo_match_event_handler\0".as_ptr()) as *const u8), (((218 as i32)) as u32))) as *mut scan_event_info);
    if (!(!(event_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (wmi_extract_nlo_match_ev_param(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (*(event_info)).event)) as *mut scan_event))) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract WMI PNO match event\0".as_ptr()) as *const u8), ((b"target_if_nlo_match_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"PNO match event received for vdev %d\0".as_ptr()) as *const u8), ((*(event_info)).event).vdev_id);
    scan_rx_ops = target_if_scan_get_rx_ops(psoc);
    if (!(!(scan_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_nlo_match_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(scan_rx_ops)).scan_ev_handler).is_some() {
        status = (((*(scan_rx_ops)).scan_ev_handler).unwrap_unchecked())(psoc, event_info);
        if ((status) != ((0 as u32))) {
            __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 253
unsafe extern "C" fn target_if_scan_register_pno_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_scan_register_pno_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_register_event(wmi_handle, (((92 as i32)) as u32), Some(target_if_nlo_match_event_handler));
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register nlo match event cb\0".as_ptr()) as *const u8), ((b"target_if_scan_register_pno_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_register_event(wmi_handle, (((93 as i32)) as u32), Some(target_if_nlo_complete_handler));
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register nlo scan comp event cb\0".as_ptr()) as *const u8), ((b"target_if_scan_register_pno_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 287
unsafe extern "C" fn target_if_scan_unregister_pno_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_scan_unregister_pno_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_unregister_event(wmi_handle, (((92 as i32)) as u32));
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister nlo match event cb\0".as_ptr()) as *const u8), ((b"target_if_scan_unregister_pno_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_unregister_event(wmi_handle, (((93 as i32)) as u32));
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister nlo scan comp event cb\0".as_ptr()) as *const u8), ((b"target_if_scan_unregister_pno_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 319
unsafe extern "C" fn target_if_pno_start(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut pno_scan_req_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_pno_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_pno_start_cmd(wmi_handle, req);
    if ((status) == ((0 as u32))) {
        if ((*(req)).mawc_params).enable {
            status = wmi_unified_nlo_mawc_cmd(wmi_handle, (((&raw mut (*(req)).mawc_params)) as *mut nlo_mawc_params));
        }
    }
    return status;
}

// source line 342
unsafe extern "C" fn target_if_pno_stop(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_pno_stop\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_pno_stop_cmd(wmi_handle, vdev_id);
}

// source line 388
unsafe extern "C" fn target_if_obss_scan_disable(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_obss_scan_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_obss_disable_cmd(wmi_handle, vdev_id);
}

// source line 404
unsafe extern "C" fn target_if_scan_cached_scan_report_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_rx_ops: *mut wlan_lmac_if_scan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_rx_ops);
    let mut scan_report: *mut wlan_scan_cache_scan_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_cache_scan_report);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_scan_cached_scan_report_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    pdev = target_if_get_pdev_from_scn_hdl(scn);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_if_scan_cached_scan_report_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_scan_cached_scan_report_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    scan_rx_ops = target_if_scan_get_rx_ops(psoc);
    if (((!(!(scan_rx_ops).is_null()))) || ((!(((*(scan_rx_ops)).cached_scan_report_ev_handler).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_rx_ops or handler is NULL\0".as_ptr()) as *const u8), ((b"target_if_scan_cached_scan_report_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_scan_cached_scan_report_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    scan_report = ((wmi_extract_cached_scan_report_ev_params(wmi_handle, ((data) as *mut core::ffi::c_void), data_len)) as *mut wlan_scan_cache_scan_report);
    if (!(!(scan_report).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    status = (((*(scan_rx_ops)).cached_scan_report_ev_handler).unwrap_unchecked())(pdev, ((scan_report) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(scan_report)).freq_list) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(scan_report)).bss_list) as *mut core::ffi::c_void));
    __qdf_mem_free(((scan_report) as *mut core::ffi::c_void));
    scan_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_cache_scan_report);
    return (0 as i32);
}

// source line 459
#[inline(always)]
unsafe extern "C" fn target_if_scan_register_cached_scan_report_handler(mut wmi_handle: *mut wmi_unified) -> u32 {
    return wmi_unified_register_event(wmi_handle, (((280 as i32)) as u32), Some(target_if_scan_cached_scan_report_handler));
}

// source line 467
#[inline(always)]
unsafe extern "C" fn target_if_scan_unregister_cached_scan_report_handler(mut wmi_handle: *mut wmi_unified) -> u32 {
    return wmi_unified_unregister_event(wmi_handle, (((280 as i32)) as u32));
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_scan_register_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_scan_register_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((3 as i32)) as u32), Some(target_if_scan_event_handler), (0 as u8));
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register Scan match event cb\0".as_ptr()) as *const u8), ((b"target_if_scan_register_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = target_if_scan_register_pno_event_handler(psoc, arg);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register pno event handler cb\0".as_ptr()) as *const u8), ((b"target_if_scan_register_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = target_if_scan_register_cached_scan_report_handler(wmi_handle);
    return status;
}

// source line 520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_scan_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_scan_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_unregister_event(wmi_handle, (((3 as i32)) as u32));
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister Scan match event cb\0".as_ptr()) as *const u8), ((b"target_if_scan_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = target_if_scan_unregister_pno_event_handler(psoc, arg);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister pno event cb\0".as_ptr()) as *const u8), ((b"target_if_scan_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = target_if_scan_unregister_cached_scan_report_handler(wmi_handle);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister cached scan report\0".as_ptr()) as *const u8), ((b"target_if_scan_unregister_event_handler\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_scan_start(mut pdev: *mut wlan_objmgr_pdev, mut req: *mut scan_start_request) -> u32 {
    let mut pdev_wmi_handle: *mut wmi_unified = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_scan_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_scan_start_cmd_send(pdev_wmi_handle, (((&raw mut (*(req)).scan_req)) as *mut scan_req_params));
}

// source line 568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_scan_cancel(mut pdev: *mut wlan_objmgr_pdev, mut req: *mut scan_cancel_param) -> u32 {
    let mut pdev_wmi_handle: *mut wmi_unified = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_scan_cancel\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_scan_stop_cmd_send(pdev_wmi_handle, req);
}

// source line 601
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_is_platform_eht_capable(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 610
unsafe extern "C" fn target_if_scan_request_cached_scan_report(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_scan_request_cached_scan_report\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_cached_scan_report_cmd_send(wmi_handle);
}

// source line 624
unsafe extern "C" fn target_if_scan_get_cached_scan_report_fw_cap(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((325 as i32)) as u32));
}

// source line 637
#[inline(always)]
unsafe extern "C" fn target_if_register_cached_scan_report_ops(mut scan: *mut wlan_lmac_if_scan_tx_ops) {
    (*(scan)).get_cached_scan_report = Some(target_if_scan_request_cached_scan_report);
    (*(scan)).get_cached_scan_report_fw_cap = Some(target_if_scan_get_cached_scan_report_fw_cap);
}

// source line 652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_scan_tx_ops_register(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut scan: *mut wlan_lmac_if_scan_tx_ops = (((&raw mut (*(tx_ops)).scan)) as *mut wlan_lmac_if_scan_tx_ops);
    if (!(!(scan).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan txops NULL\0".as_ptr()) as *const u8), ((b"target_if_scan_tx_ops_register\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(scan)).scan_start = Some(target_if_scan_start);
    (*(scan)).scan_cancel = Some(target_if_scan_cancel);
    (*(scan)).pno_start = Some(target_if_pno_start);
    (*(scan)).pno_stop = Some(target_if_pno_stop);
    (*(scan)).obss_disable = Some(target_if_obss_scan_disable);
    (*(scan)).scan_reg_ev_handler = Some(target_if_scan_register_event_handler);
    (*(scan)).scan_unreg_ev_handler = Some(target_if_scan_unregister_event_handler);
    (*(scan)).is_platform_eht_capable = Some(target_if_is_platform_eht_capable);
    target_if_register_cached_scan_report_ops(scan);
    return (0 as u32);
}

// source line 677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_scan_set_max_active_scans(mut psoc: *mut wlan_objmgr_psoc, mut max_active_scans: u32) -> u32 {
    let mut scan_rx_ops: *mut wlan_lmac_if_scan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_rx_ops);
    let mut status: u32 = 0 as u32;
    scan_rx_ops = target_if_scan_get_rx_ops(psoc);
    if (!(!(scan_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_scan_set_max_active_scans\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(scan_rx_ops)).scan_set_max_active_scans).is_some() {
        status = (((*(scan_rx_ops)).scan_set_max_active_scans).unwrap_unchecked())(psoc, max_active_scans);
    } else {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_set_max_active_scans uninitialized\0".as_ptr()) as *const u8), ((b"target_if_scan_set_max_active_scans\0".as_ptr()) as *const u8));
        status = (((5 as i32)) as u32);
    }
    return status;
}

