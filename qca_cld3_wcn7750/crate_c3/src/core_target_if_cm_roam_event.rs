// ===========================================================================
// LAYER 1: Module Core Logic — target_if_cm_roam_event
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/connection_mgr/src/target_if_cm_roam_event.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_get_roam_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_cm_roam_rx_ops {
    let mut psoc_ext_priv: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"target_if_cm_get_roam_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    }
    psoc_ext_priv = wlan_psoc_mlme_get_ext_hdl(psoc);
    if (!(!(psoc_ext_priv).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc legacy private object is NULL\0".as_ptr()) as *const u8), ((b"target_if_cm_get_roam_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    }
    rx_ops = (((&raw mut (*(psoc_ext_priv)).rso_rx_ops)) as *mut wlan_cm_roam_rx_ops);
    return rx_ops;
}

// source line 60
unsafe extern "C" fn target_if_cm_roam_register_vendor_handoff_rx_ops(mut rx_ops: *mut wlan_cm_roam_rx_ops) {
    (*(rx_ops)).roam_vendor_handoff_event = Some(cm_roam_vendor_handoff_event_handler);
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_roam_register_rx_ops(mut rx_ops: *mut wlan_cm_roam_rx_ops) {
    (*(rx_ops)).roam_sync_event = Some(cm_roam_sync_event_handler);
    (*(rx_ops)).roam_sync_frame_event = Some(cm_roam_sync_frame_event_handler);
    (*(rx_ops)).roam_sync_key_event = Some(cm_roam_sync_key_event_handler);
    (*(rx_ops)).roam_event_rx = Some(cm_roam_event_handler);
    (*(rx_ops)).btm_denylist_event = Some(cm_btm_denylist_event_handler);
    (*(rx_ops)).vdev_disconnect_event = Some(cm_vdev_disconnect_event_handler);
    (*(rx_ops)).roam_scan_chan_list_event = Some(cm_roam_scan_ch_list_event_handler);
    (*(rx_ops)).roam_stats_event_rx = Some(cm_roam_stats_event_handler);
    (*(rx_ops)).roam_auth_offload_event = Some(cm_roam_auth_offload_event_handler);
    (*(rx_ops)).roam_pmkid_request_event_rx = Some(cm_roam_pmkid_request_handler);
    (*(rx_ops)).roam_candidate_frame_event = Some(cm_roam_candidate_event_handler);
    target_if_cm_roam_register_vendor_handoff_rx_ops(rx_ops);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_roam_event(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut roam_event: *mut roam_offload_roam_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_roam_event);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    '__lbl_done: {
        roam_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_roam_event);
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        roam_event = ((__qdf_mem_malloc((64u64), ((b"target_if_cm_roam_event\0".as_ptr()) as *const u8), (((111 as i32)) as u32))) as *mut roam_offload_roam_event);
        if (!(!(roam_event).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_roam_event(wmi_handle, event, len, roam_event);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_event\0".as_ptr()) as *const u8), qdf_status);
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_done;
        }
        (*(roam_event)).psoc = psoc;
        if (((((((*(roam_event)).reason) == ((((7 as i32)) as u32)))) && ((((*(roam_event)).notif_params) == ((0 as u32)))))) || ((((*(roam_event)).reason) == ((((5 as i32)) as u32))))) {
            target_if_stop_rso_stop_timer(roam_event);
        }
        roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
        if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_event_rx).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_event\0".as_ptr()) as *const u8));
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_done;
        }
        qdf_status = (((*(roam_rx_ops)).roam_event_rx).unwrap_unchecked())(roam_event);
    } // label: done
    __qdf_mem_free(((roam_event) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_roam_register_common_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_roam_register_common_events\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((17 as i32)) as u32), Some(target_if_cm_roam_event), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_register_common_events\0".as_ptr()) as *const u8), ret);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 180
unsafe extern "C" fn target_if_free_roam_synch_frame_ind(mut frame_ind: *mut roam_synch_frame_ind) {
    if !((*(frame_ind)).bcn_probe_rsp).is_null() {
        __qdf_mem_free((((*(frame_ind)).bcn_probe_rsp) as *mut core::ffi::c_void));
        (*(frame_ind)).bcn_probe_rsp_len = (0 as u32);
        (*(frame_ind)).bcn_probe_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(frame_ind)).link_bcn_probe_rsp).is_null() {
        __qdf_mem_free((((*(frame_ind)).link_bcn_probe_rsp) as *mut core::ffi::c_void));
        (*(frame_ind)).link_bcn_probe_rsp_len = (0 as u32);
        (*(frame_ind)).link_bcn_probe_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(frame_ind)).reassoc_req).is_null() {
        __qdf_mem_free((((*(frame_ind)).reassoc_req) as *mut core::ffi::c_void));
        (*(frame_ind)).reassoc_req_len = (0 as u32);
        (*(frame_ind)).reassoc_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(frame_ind)).reassoc_rsp).is_null() {
        __qdf_mem_free((((*(frame_ind)).reassoc_rsp) as *mut core::ffi::c_void));
        (*(frame_ind)).reassoc_rsp_len = (0 as u32);
        (*(frame_ind)).reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    __qdf_mem_free(((frame_ind) as *mut core::ffi::c_void));
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_roam_sync_frame_event(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut frame_ind_ptr: *mut roam_synch_frame_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_synch_frame_ind);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut status: i32 = 0 as i32;
    '__lbl_err: {
        status = (0 as i32);
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_sync_frame_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_sync_frame_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        frame_ind_ptr = ((__qdf_mem_malloc((72u64), ((b"target_if_cm_roam_sync_frame_event\0".as_ptr()) as *const u8), (((230 as i32)) as u32))) as *mut roam_synch_frame_ind);
        if (!(!(frame_ind_ptr).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_roam_sync_frame_event(wmi_handle, ((event) as *mut core::ffi::c_void), len, frame_ind_ptr);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_sync_frame_event\0".as_ptr()) as *const u8), qdf_status);
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
        if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_sync_frame_event).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_sync_frame_event\0".as_ptr()) as *const u8));
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        qdf_status = (((*(roam_rx_ops)).roam_sync_frame_event).unwrap_unchecked())(psoc, frame_ind_ptr);
        if (((0 as u32)) != (qdf_status)) {
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        __qdf_mem_free(((frame_ind_ptr) as *mut core::ffi::c_void));
        return (0 as i32);
    } // label: err
    target_if_free_roam_synch_frame_ind(frame_ind_ptr);
    return status;
    0 as i32
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_roam_sync_event(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut sync_ind: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    let mut status: i32 = 0 as i32;
    '__lbl_err: {
        sync_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
        status = (0 as i32);
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_sync_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_sync_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        target_if_prevent_pm_during_roam_sync(psoc);
        qdf_status = wmi_extract_roam_sync_event(wmi_handle, ((event) as *mut core::ffi::c_void), len, (((&raw mut (sync_ind))) as *mut *mut roam_offload_synch_ind));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_sync_event\0".as_ptr()) as *const u8), qdf_status);
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
        if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_sync_event).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_sync_event\0".as_ptr()) as *const u8));
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        qdf_status = (((*(roam_rx_ops)).roam_sync_event).unwrap_unchecked())(psoc, event, len, sync_ind);
        if (((0 as u32)) != (qdf_status)) {
            status = ((22 as i32)).wrapping_neg();
        }
    } // label: err
    if ((status) == (((22 as i32)).wrapping_neg())) {
        target_if_allow_pm_after_roam_sync(psoc);
    }
    if ((!(sync_ind).is_null()) && (!((*(sync_ind)).ric_tspec_data).is_null())) {
        __qdf_mem_free((((*(sync_ind)).ric_tspec_data) as *mut core::ffi::c_void));
    }
    if !(sync_ind).is_null() {
        __qdf_mem_free(((sync_ind) as *mut core::ffi::c_void));
    }
    return status;
    0 as i32
}

// source line 328
unsafe extern "C" fn target_if_cm_btm_denylist_event(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut status: i32 = 0 as i32;
    let mut dst_list: *mut roam_denylist_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_denylist_event);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_done: {
        status = (0 as i32);
        dst_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_denylist_event);
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_cm_btm_denylist_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cm_btm_denylist_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_btm_denylist_event(wmi_handle, event, len, (((&raw mut (dst_list))) as *mut *mut roam_denylist_event));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_cm_btm_denylist_event\0".as_ptr()) as *const u8), qdf_status);
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(dst_list).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No APs in denylist received\0".as_ptr()) as *const u8), ((b"target_if_cm_btm_denylist_event\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (0 as i32);
        }
        roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
        if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).btm_denylist_event).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_cm_btm_denylist_event\0".as_ptr()) as *const u8));
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        qdf_status = (((*(roam_rx_ops)).btm_denylist_event).unwrap_unchecked())(psoc, dst_list);
        if (((0 as u32)) != (qdf_status)) {
            status = ((22 as i32)).wrapping_neg();
        }
    } // label: done
    __qdf_mem_free(((dst_list) as *mut core::ffi::c_void));
    return status;
    0 as i32
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_roam_vdev_disconnect_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut data: *mut vdev_disconnect_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_disconnect_event_data);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    '__lbl_done: {
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_vdev_disconnect_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_vdev_disconnect_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        data = ((__qdf_mem_malloc((24u64), ((b"target_if_cm_roam_vdev_disconnect_event_handler\0".as_ptr()) as *const u8), (((399 as i32)) as u32))) as *mut vdev_disconnect_event_data);
        if (!(!(data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_vdev_disconnect_event(wmi_handle, event, len, data);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_vdev_disconnect_event_handler\0".as_ptr()) as *const u8), qdf_status);
            break '__lbl_done;
        }
        (*(data)).psoc = psoc;
        roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
        if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).vdev_disconnect_event).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_vdev_disconnect_event_handler\0".as_ptr()) as *const u8));
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_done;
        }
        qdf_status = (((*(roam_rx_ops)).vdev_disconnect_event).unwrap_unchecked())(data);
    } // label: done
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_roam_scan_chan_list_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut status: i32 = (0 as i32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut data: *mut cm_roam_scan_ch_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_scan_ch_resp);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_chan_list_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_chan_list_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = wmi_extract_roam_scan_chan_list(wmi_handle, event, len, (((&raw mut (data))) as *mut *mut cm_roam_scan_ch_resp));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_chan_list_event_handler\0".as_ptr()) as *const u8), qdf_status);
        return ((22 as i32)).wrapping_neg();
    }
    roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
    if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_scan_chan_list_event).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_chan_list_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = (((*(roam_rx_ops)).roam_scan_chan_list_event).unwrap_unchecked())(data);
    if (((0 as u32)) != (qdf_status)) {
        status = ((22 as i32)).wrapping_neg();
    }
    return status;
}

// source line 474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_roam_stats_event(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut status: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut stats_info: *mut roam_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_stats_event);
    '__lbl_err: {
        status = (0 as i32);
        stats_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_stats_event);
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_stats_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_stats_event\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_roam_stats_event(wmi_handle, event, len, (((&raw mut (stats_info))) as *mut *mut roam_stats_event));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_stats_event\0".as_ptr()) as *const u8), qdf_status);
            return ((22 as i32)).wrapping_neg();
        }
        roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
        if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_stats_event_rx).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_stats_event\0".as_ptr()) as *const u8));
            status = ((22 as i32)).wrapping_neg();
            if !(stats_info).is_null() {
                if !((*(stats_info)).roam_msg_info).is_null() {
                    __qdf_mem_free((((*(stats_info)).roam_msg_info) as *mut core::ffi::c_void));
                }
                __qdf_mem_free(((stats_info) as *mut core::ffi::c_void));
            }
            break '__lbl_err;
        }
        qdf_status = (((*(roam_rx_ops)).roam_stats_event_rx).unwrap_unchecked())(psoc, stats_info);
        if (((0 as u32)) != (qdf_status)) {
            status = ((22 as i32)).wrapping_neg();
        }
    } // label: err
    return status;
    0 as i32
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_roam_auth_offload_event(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut status: i32 = (0 as i32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut auth_event: auth_offload_event = { let mut __init: auth_offload_event = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_auth_offload_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_auth_offload_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = wmi_extract_auth_offload_event(wmi_handle, event, len, (((&raw mut (auth_event))) as *mut auth_offload_event));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_auth_offload_event\0".as_ptr()) as *const u8), qdf_status);
        return ((22 as i32)).wrapping_neg();
    }
    roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
    if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_auth_offload_event).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_auth_offload_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = (((*(roam_rx_ops)).roam_auth_offload_event).unwrap_unchecked())((((&raw mut (auth_event))) as *mut auth_offload_event));
    if (((0 as i32)) != (status)) {
        status = ((22 as i32)).wrapping_neg();
    }
    return status;
}

// source line 564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmkid_request_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut data: *mut roam_pmkid_req_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_pmkid_req_event);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    '__lbl_done: {
        data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_pmkid_req_event);
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_pmkid_request_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_pmkid_request_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_roam_pmkid_request(wmi_handle, event, len, (((&raw mut (data))) as *mut *mut roam_pmkid_req_event));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_pmkid_request_event_handler\0".as_ptr()) as *const u8), qdf_status);
            break '__lbl_done;
        }
        (*(data)).psoc = psoc;
        roam_rx_ops = target_if_cm_get_roam_rx_ops((*(data)).psoc);
        if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_pmkid_request_event_rx).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_pmkid_request_event_handler\0".as_ptr()) as *const u8));
            qdf_status = (((4 as i32)) as u32);
            break '__lbl_done;
        }
        qdf_status = (((*(roam_rx_ops)).roam_pmkid_request_event_rx).unwrap_unchecked())(data);
    } // label: done
    if !(data).is_null() {
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
    }
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_roam_frame_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut frame: roam_scan_candidate_frame = { let mut __init: roam_scan_candidate_frame = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut qdf_status: u32 = 0 as u32;
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_roam_frame_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_roam_frame_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = wmi_extract_roam_candidate_frame_event(wmi_handle, event, len, (((&raw mut (frame))) as *mut roam_scan_candidate_frame));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_roam_frame_event_handler\0".as_ptr()) as *const u8), qdf_status);
        return ((22 as i32)).wrapping_neg();
    }
    roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
    if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_candidate_frame_event).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_roam_frame_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_status = (((*(roam_rx_ops)).roam_candidate_frame_event).unwrap_unchecked())(psoc, (((&raw mut (frame))) as *mut roam_scan_candidate_frame));
    if (((0 as u32)) != (qdf_status)) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 659
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_roam_vendor_control_param_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vendor_handoff_params: *mut roam_vendor_handoff_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_vendor_handoff_params);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut qdf_status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        vendor_handoff_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_vendor_handoff_params);
        ret = (0 as i32);
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_get_roam_vendor_control_param_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_get_roam_vendor_control_param_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_roam_vendor_control_param_event(wmi_handle, event, len, (((&raw mut (vendor_handoff_params))) as *mut *mut roam_vendor_handoff_params));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_get_roam_vendor_control_param_event_handler\0".as_ptr()) as *const u8), qdf_status);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
        if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_vendor_handoff_event).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_get_roam_vendor_control_param_event_handler\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (((*(roam_rx_ops)).roam_vendor_handoff_event).unwrap_unchecked())(psoc, vendor_handoff_params);
    } // label: done
    if !(vendor_handoff_params).is_null() {
        __qdf_mem_free(((vendor_handoff_params) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 708
unsafe extern "C" fn target_if_register_roam_vendor_control_param_event(mut handle: *mut wmi_unified) -> u32 {
    let mut ret: u32 = wmi_unified_register_event_handler(handle, (((264 as i32)) as u32), Some(target_if_get_roam_vendor_control_param_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event(%u) registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_register_roam_vendor_control_param_event\0".as_ptr()) as *const u8), (264 as i32), ret);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 734
unsafe extern "C" fn target_if_update_pairwise_key_peer_mac(mut crypto_entry: *mut wlan_crypto_key_entry, mut ap_link_addr: *mut qdf_mac_addr) {
    let mut i: u8 = 0 as u8;
    if (((((*(crypto_entry)).link_id) as i32)) == ((255 as i32))) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*((*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize)))).key_type) == ((0 as u32))) {
                qdf_copy_macaddr((((((&raw mut (*((*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize)))).macaddr)) as *mut u8)) as *mut qdf_mac_addr), ((ap_link_addr) as *const qdf_mac_addr));
            }
        }
    }
}

// source line 754
unsafe extern "C" fn target_if_roam_synch_key_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut keys: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut mld_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut ml_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut vdev_list: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut num_keys: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    '__lbl_done: {
        keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
        ml_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
        num_keys = (0 as u8);
        ret = (0 as i32);
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_roam_synch_key_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_roam_synch_key_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_extract_roam_synch_key_event(wmi_handle, event, len, (((&raw mut (keys))) as *mut *mut wlan_crypto_key_entry), (((&raw mut (num_keys))) as *mut u8), (((&raw mut (mld_addr))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of roam sync key event failed\0".as_ptr()) as *const u8), ((b"target_if_roam_synch_key_event_handler\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        wlan_mlo_get_mlpeer_by_peer_mladdr((((&raw mut (mld_addr))) as *mut qdf_mac_addr), (((&raw mut (ml_ctx))) as *mut *mut wlan_mlo_dev_context));
        if (!(!(ml_ctx).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML context is not found mld addr: %pM\0".as_ptr()) as *const u8), ((b"target_if_roam_synch_key_event_handler\0".as_ptr()) as *const u8), (((&raw mut (mld_addr).bytes)) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        __qdf_trace_noop((((73 as i32)) as u32), ((b"num_keys:%d ML context is found mld addr: %pM\0".as_ptr()) as *const u8), ((num_keys) as i32), (((&raw mut (mld_addr).bytes)) as *mut u8));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num_keys) as i32)))) { break '__kf_loop_1; }
                ((*(keys).wrapping_offset((i) as isize))).vdev_id = (((255 as i32)) as u8);
                {
                    j = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                        vdev_list = (*((((&raw mut (*(ml_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((j) as isize));
                        if (!(!(vdev_list).is_null())) {
                            continue '__kf_loop_2;
                        }
                        if ((((((*(keys).wrapping_offset((i) as isize))).link_id) as i32)) == (((wlan_vdev_get_link_id(vdev_list)) as i32))) {
                            ((*(keys).wrapping_offset((i) as isize))).vdev_id = wlan_vdev_get_id(vdev_list);
                            qdf_copy_macaddr((((((&raw mut (((*(keys).wrapping_offset((i) as isize))).mac_addr).raw)) as *mut u8)) as *mut qdf_mac_addr), (((((((&raw mut ((*(vdev_list)).vdev_mlme).linkaddr)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                            link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev_list)).mlo_dev_ctx, ((((*(keys).wrapping_offset((i) as isize))).link_id) as i32));
                            if (!(!(link_info).is_null())) {
                                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link info not found for link_id:%d\0".as_ptr()) as *const u8), ((b"target_if_roam_synch_key_event_handler\0".as_ptr()) as *const u8), ((((*(keys).wrapping_offset((i) as isize))).link_id) as i32));
                                break '__kf_loop_2;
                            }
                            __qdf_trace_noop((((73 as i32)) as u32), ((b"i:%d link_id:%d vdev_id:%d self link_addr: %pM AP link addr: %pM\0".as_ptr()) as *const u8), ((i) as i32), ((((*(keys).wrapping_offset((i) as isize))).link_id) as i32), ((((*(keys).wrapping_offset((i) as isize))).vdev_id) as i32), (((&raw mut (((*(keys).wrapping_offset((i) as isize))).mac_addr).raw)) as *mut u8), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
                            target_if_update_pairwise_key_peer_mac(((((keys).wrapping_offset((i) as isize))) as *mut wlan_crypto_key_entry), (((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr));
                            break '__kf_loop_2;
                        }
                    }
                }
                if ((((((((((*(keys).wrapping_offset((i) as isize))).vdev_id) as i32)) == ((255 as i32)))) && (((((((*(keys).wrapping_offset((i) as isize))).link_id) as i32)) != ((255 as i32)))))) && (!((*(ml_ctx)).link_ctx).is_null())) {
                    {
                        j = (0 as u8);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as i32)) < ((3 as i32)))) { break '__kf_loop_3; }
                            link_info = (((((((&raw mut (*((*(ml_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((j) as isize))) as *mut mlo_link_info);
                            if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                                continue '__kf_loop_3;
                            }
                            if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                                continue '__kf_loop_3;
                            }
                            if (((((*(link_info)).link_id) as i32)) == (((((*(keys).wrapping_offset((i) as isize))).link_id) as i32))) {
                                __qdf_trace_noop((((73 as i32)) as u32), ((b"i:%d Standby vdev: link_id:%d ap_link_addr: %pM\0".as_ptr()) as *const u8), ((i) as i32), ((((*(keys).wrapping_offset((i) as isize))).link_id) as i32), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
                                qdf_copy_macaddr((((((&raw mut (((*(keys).wrapping_offset((i) as isize))).mac_addr).raw)) as *mut u8)) as *mut qdf_mac_addr), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                                target_if_update_pairwise_key_peer_mac(((((keys).wrapping_offset((i) as isize))) as *mut wlan_crypto_key_entry), (((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr));
                            }
                        }
                    }
                }
            }
        }
        roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
        if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_sync_key_event).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_roam_synch_key_event_handler\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        status = (((*(roam_rx_ops)).roam_sync_key_event).unwrap_unchecked())(psoc, keys, num_keys);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Add keys failed\0".as_ptr()) as *const u8), ((b"target_if_roam_synch_key_event_handler\0".as_ptr()) as *const u8));
            ret = (0 as i32);
        }
    } // label: done
    if !(keys).is_null() {
        qdf_mem_zero(((keys) as *mut core::ffi::c_void), (((504 as u64)) as u32));
        __qdf_mem_free(((keys) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 884
unsafe extern "C" fn target_if_register_mlo_roam_events(mut handle: *mut wmi_unified) {
    let mut status: u32 = wmi_unified_register_event_handler(handle, (((273 as i32)) as u32), Some(target_if_roam_synch_key_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event(%u) registration failed, status: %d\0".as_ptr()) as *const u8), ((b"target_if_register_mlo_roam_events\0".as_ptr()) as *const u8), (273 as i32), status);
    }
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_roam_offload_register_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((77 as i32)) as u32), Some(target_if_cm_roam_sync_event), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8), ret);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((78 as i32)) as u32), Some(target_if_cm_roam_sync_frame_event), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8), ret);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((207 as i32)) as u32), Some(target_if_cm_btm_denylist_event), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event(%u) registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8), (207 as i32), ret);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((236 as i32)) as u32), Some(target_if_cm_roam_vdev_disconnect_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event(%u) registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8), (236 as i32), ret);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((231 as i32)) as u32), Some(target_if_cm_roam_scan_chan_list_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event(%u) registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8), (231 as i32), ret);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((226 as i32)) as u32), Some(target_if_cm_roam_stats_event), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8), ret);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((219 as i32)) as u32), Some(target_if_cm_roam_auth_offload_event), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event(%u) registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8), (219 as i32), ret);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((230 as i32)) as u32), Some(target_if_pmkid_request_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event(%u) registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8), (226 as i32), ret);
        return (((16 as i32)) as u32);
    }
    target_if_register_roam_vendor_control_param_event(handle);
    ret = wmi_unified_register_event_handler(handle, (((255 as i32)) as u32), Some(target_if_roam_frame_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event(%u) registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_roam_offload_register_events\0".as_ptr()) as *const u8), (255 as i32), ret);
        return (((16 as i32)) as u32);
    }
    target_if_register_mlo_roam_events(handle);
    return (0 as u32);
}

