// ===========================================================================
// LAYER 1: Module Core Logic — target_if_ext_twt_evt
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/twt/src/target_if_ext_twt_evt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
unsafe extern "C" fn target_if_twt_setup_complete_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut data: *mut twt_add_dialog_complete_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_add_dialog_complete_event);
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    '__lbl_done: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_twt_setup_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_setup_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        twt_rx_ops = wlan_twt_get_rx_ops(psoc);
        if (((!(!(twt_rx_ops).is_null()))) || ((!(((*(twt_rx_ops)).twt_setup_comp_cb).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid twt setup complete rx ops\0".as_ptr()) as *const u8), ((b"target_if_twt_setup_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        data = ((__qdf_mem_malloc((48u64), ((b"target_if_twt_setup_complete_event_handler\0".as_ptr()) as *const u8), (((59 as i32)) as u32))) as *mut twt_add_dialog_complete_event);
        if (!(!(data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_twt_add_dialog_comp_event(wmi_handle, event, (((&raw mut (*(data)).params)) as *mut twt_add_dialog_complete_event_param));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract twt add dialog event failed (status=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_setup_complete_event_handler\0".as_ptr()) as *const u8), qdf_status);
            break '__lbl_done;
        }
        if (((*(data)).params).num_additional_twt_params) != 0 {
            qdf_status = wmi_extract_twt_add_dialog_comp_additional_params(wmi_handle, event, len, (0 as u32), (((&raw mut (*(data)).additional_params)) as *mut twt_add_dialog_additional_params));
            if (((0 as u32)) != (qdf_status)) {
                break '__lbl_done;
            }
        }
        qdf_status = (((*(twt_rx_ops)).twt_setup_comp_cb).unwrap_unchecked())(psoc, data);
    } // label: done
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 88
unsafe extern "C" fn target_if_twt_teardown_complete_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut data: *mut twt_del_dialog_complete_event_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_del_dialog_complete_event_param);
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    '__lbl_done: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_twt_teardown_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_teardown_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        twt_rx_ops = wlan_twt_get_rx_ops(psoc);
        if (((!(!(twt_rx_ops).is_null()))) || ((!(((*(twt_rx_ops)).twt_teardown_comp_cb).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid twt teardown complete rx ops\0".as_ptr()) as *const u8), ((b"target_if_twt_teardown_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        data = ((__qdf_mem_malloc((20u64), ((b"target_if_twt_teardown_complete_event_handler\0".as_ptr()) as *const u8), (((117 as i32)) as u32))) as *mut twt_del_dialog_complete_event_param);
        if (!(!(data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_twt_del_dialog_comp_event(wmi_handle, event, data);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract twt del dialog event failed (status=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_teardown_complete_event_handler\0".as_ptr()) as *const u8), qdf_status);
            break '__lbl_done;
        }
        qdf_status = (((*(twt_rx_ops)).twt_teardown_comp_cb).unwrap_unchecked())(psoc, data);
    } // label: done
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 147
unsafe extern "C" fn target_if_twt_pause_complete_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut param: *mut twt_pause_dialog_complete_event_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_pause_dialog_complete_event_param);
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    '__lbl_done: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_twt_pause_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_pause_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        twt_rx_ops = wlan_twt_get_rx_ops(psoc);
        if (((!(!(twt_rx_ops).is_null()))) || ((!(((*(twt_rx_ops)).twt_pause_comp_cb).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid twt pause complete rx ops\0".as_ptr()) as *const u8), ((b"target_if_twt_pause_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        param = ((__qdf_mem_malloc((20u64), ((b"target_if_twt_pause_complete_event_handler\0".as_ptr()) as *const u8), (((176 as i32)) as u32))) as *mut twt_pause_dialog_complete_event_param);
        if (!(!(param).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_twt_pause_dialog_comp_event(wmi_handle, event, param);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract twt pause dialog event failed (status=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_pause_complete_event_handler\0".as_ptr()) as *const u8), qdf_status);
            break '__lbl_done;
        }
        qdf_status = (((*(twt_rx_ops)).twt_pause_comp_cb).unwrap_unchecked())(psoc, param);
    } // label: done
    __qdf_mem_free(((param) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 205
unsafe extern "C" fn target_if_twt_resume_complete_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut param: *mut twt_resume_dialog_complete_event_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_resume_dialog_complete_event_param);
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    '__lbl_done: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_twt_resume_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_resume_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        twt_rx_ops = wlan_twt_get_rx_ops(psoc);
        if (((!(!(twt_rx_ops).is_null()))) || ((!(((*(twt_rx_ops)).twt_resume_comp_cb).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid twt resume complete rx ops\0".as_ptr()) as *const u8), ((b"target_if_twt_resume_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        param = ((__qdf_mem_malloc((20u64), ((b"target_if_twt_resume_complete_event_handler\0".as_ptr()) as *const u8), (((234 as i32)) as u32))) as *mut twt_resume_dialog_complete_event_param);
        if (!(!(param).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_twt_resume_dialog_comp_event(wmi_handle, event, param);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract twt resume event failed (status=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_resume_complete_event_handler\0".as_ptr()) as *const u8), qdf_status);
            break '__lbl_done;
        }
        qdf_status = (((*(twt_rx_ops)).twt_resume_comp_cb).unwrap_unchecked())(psoc, param);
    } // label: done
    __qdf_mem_free(((param) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 263
unsafe extern "C" fn target_if_twt_nudge_complete_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut param: *mut twt_nudge_dialog_complete_event_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_nudge_dialog_complete_event_param);
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    '__lbl_done: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_twt_nudge_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_nudge_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        twt_rx_ops = wlan_twt_get_rx_ops(psoc);
        if (((!(!(twt_rx_ops).is_null()))) || ((!(((*(twt_rx_ops)).twt_nudge_comp_cb).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid twt nudge complete rx ops\0".as_ptr()) as *const u8), ((b"target_if_twt_nudge_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        param = ((__qdf_mem_malloc((28u64), ((b"target_if_twt_nudge_complete_event_handler\0".as_ptr()) as *const u8), (((292 as i32)) as u32))) as *mut twt_nudge_dialog_complete_event_param);
        if (!(!(param).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_twt_nudge_dialog_comp_event(wmi_handle, event, param);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract twt nudge event failed (status=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_nudge_complete_event_handler\0".as_ptr()) as *const u8), qdf_status);
            break '__lbl_done;
        }
        qdf_status = (((*(twt_rx_ops)).twt_nudge_comp_cb).unwrap_unchecked())(psoc, param);
    } // label: done
    __qdf_mem_free(((param) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 313
unsafe extern "C" fn target_if_twt_notify_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut data: *mut twt_notify_event_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_notify_event_param);
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    '__lbl_done: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_twt_notify_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_notify_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        twt_rx_ops = wlan_twt_get_rx_ops(psoc);
        if (((!(!(twt_rx_ops).is_null()))) || ((!(((*(twt_rx_ops)).twt_notify_comp_cb).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid twt notify rx ops\0".as_ptr()) as *const u8), ((b"target_if_twt_notify_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        data = ((__qdf_mem_malloc((8u64), ((b"target_if_twt_notify_event_handler\0".as_ptr()) as *const u8), (((342 as i32)) as u32))) as *mut twt_notify_event_param);
        if (!(!(data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_twt_notify_event(wmi_handle, event, data);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract twt notify event failed (status=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_notify_event_handler\0".as_ptr()) as *const u8), qdf_status);
            break '__lbl_done;
        }
        qdf_status = (((*(twt_rx_ops)).twt_notify_comp_cb).unwrap_unchecked())(psoc, data);
    } // label: done
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 362
unsafe extern "C" fn target_if_twt_ack_complete_event_handler(mut scn: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut data: *mut twt_ack_complete_event_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_ack_complete_event_param);
    let mut twt_rx_ops: *mut wlan_lmac_if_twt_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    '__lbl_done: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_twt_ack_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_ack_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        twt_rx_ops = wlan_twt_get_rx_ops(psoc);
        if (((!(!(twt_rx_ops).is_null()))) || ((!(((*(twt_rx_ops)).twt_ack_comp_cb).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid twt ack rx ops\0".as_ptr()) as *const u8), ((b"target_if_twt_ack_complete_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        data = ((__qdf_mem_malloc((24u64), ((b"target_if_twt_ack_complete_event_handler\0".as_ptr()) as *const u8), (((391 as i32)) as u32))) as *mut twt_ack_complete_event_param);
        if (!(!(data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_status = wmi_extract_twt_ack_comp_event(wmi_handle, event, data);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extract twt ack event failed (status=%d)\0".as_ptr()) as *const u8), ((b"target_if_twt_ack_complete_event_handler\0".as_ptr()) as *const u8), qdf_status);
            break '__lbl_done;
        }
        qdf_status = (((*(twt_rx_ops)).twt_ack_comp_cb).unwrap_unchecked())(psoc, data);
    } // label: done
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(qdf_status);
    0 as i32
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_register_ext_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null!\0".as_ptr()) as *const u8), ((b"target_if_twt_register_ext_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((192 as i32)) as u32), Some(target_if_twt_setup_complete_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt add dialog event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_register_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((193 as i32)) as u32), Some(target_if_twt_teardown_complete_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt del dialog event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_register_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((194 as i32)) as u32), Some(target_if_twt_pause_complete_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt pause dialog event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_register_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((195 as i32)) as u32), Some(target_if_twt_resume_complete_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt resume dialog event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_register_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((196 as i32)) as u32), Some(target_if_twt_nudge_complete_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt nudge dialog event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_register_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((198 as i32)) as u32), Some(target_if_twt_notify_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt notify event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_register_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((199 as i32)) as u32), Some(target_if_twt_ack_complete_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt ack event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_register_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    return status;
}

// source line 496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_deregister_ext_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_ext_events\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wmi_unified_unregister_event_handler(wmi_handle, (((192 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt add dialog event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_unregister_event_handler(wmi_handle, (((193 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt del dialog event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_unregister_event_handler(wmi_handle, (((194 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt pause dialog event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_unregister_event_handler(wmi_handle, (((195 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt resume dialog event\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_unregister_event_handler(wmi_handle, (((196 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt nudge dialog event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_unregister_event_handler(wmi_handle, (((198 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt notify event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    status = wmi_unified_unregister_event_handler(wmi_handle, (((199 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt ack complete event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_ext_events\0".as_ptr()) as *const u8));
        return status;
    }
    return status;
}

