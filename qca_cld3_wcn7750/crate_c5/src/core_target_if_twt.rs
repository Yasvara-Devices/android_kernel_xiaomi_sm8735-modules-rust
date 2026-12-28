// ===========================================================================
// LAYER 1: Module Core Logic — target_if_twt
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/twt/src/target_if_twt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_register_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null!\0".as_ptr()) as *const u8), ((b"target_if_twt_register_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((190 as i32)) as u32), Some(target_if_twt_en_complete_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt enable event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_register_events\0".as_ptr()) as *const u8));
        if ((status) == ((((11 as i32)) as u32))) {
            status = (0 as u32);
        }
        return status;
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((191 as i32)) as u32), Some(target_if_twt_disable_comp_event_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt disable event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_register_events\0".as_ptr()) as *const u8));
        if ((status) == ((((11 as i32)) as u32))) {
            status = (0 as u32);
        }
        return status;
    }
    status = target_if_twt_register_ext_events(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt ext events\0".as_ptr()) as *const u8), ((b"target_if_twt_register_events\0".as_ptr()) as *const u8));
        if ((status) == ((((11 as i32)) as u32))) {
            status = (0 as u32);
        }
        return status;
    }
    return status;
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_deregister_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL!\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_events\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wmi_unified_unregister_event_handler(wmi_handle, (((190 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt enable event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_events\0".as_ptr()) as *const u8));
        if ((status) == ((((11 as i32)) as u32))) {
            status = (0 as u32);
        }
        return status;
    }
    status = wmi_unified_unregister_event_handler(wmi_handle, (((191 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt disable event cb\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_events\0".as_ptr()) as *const u8));
        if ((status) == ((((11 as i32)) as u32))) {
            status = (0 as u32);
        }
        return status;
    }
    status = target_if_twt_deregister_ext_events(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister twt ext events\0".as_ptr()) as *const u8), ((b"target_if_twt_deregister_events\0".as_ptr()) as *const u8));
        if ((status) == ((((11 as i32)) as u32))) {
            status = (0 as u32);
        }
        return status;
    }
    return status;
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut twt_tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txops is NULL\0".as_ptr()) as *const u8), ((b"target_if_twt_register_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_tx_ops = (((&raw mut (*(tx_ops)).twt_tx_ops)) as *mut wlan_lmac_if_twt_tx_ops);
    (*(twt_tx_ops)).enable_req = Some(target_if_twt_enable_req);
    (*(twt_tx_ops)).disable_req = Some(target_if_twt_disable_req);
    (*(twt_tx_ops)).register_events = Some(target_if_twt_register_events);
    (*(twt_tx_ops)).deregister_events = Some(target_if_twt_deregister_events);
    status = target_if_twt_register_ext_tx_ops(twt_tx_ops);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register twt ext tx ops\0".as_ptr()) as *const u8), ((b"target_if_twt_register_tx_ops\0".as_ptr()) as *const u8));
        return status;
    }
    return status;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_set_twt_ack_support(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"target_if_twt_set_twt_ack_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(twt_psoc)).twt_caps).twt_ack_supported = val;
    return (0 as u32);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_set_wake_dur_and_wake_intvl(mut psoc: *mut wlan_objmgr_psoc, mut min_wake_dur: u16, mut max_wake_dur: u16, mut min_wake_intvl: u16, mut max_wake_intvl: u16) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"target_if_twt_set_wake_dur_and_wake_intvl\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(twt_psoc)).twt_caps).min_wake_dur = min_wake_dur;
    ((*(twt_psoc)).twt_caps).max_wake_dur = max_wake_dur;
    ((*(twt_psoc)).twt_caps).min_wake_intvl = min_wake_intvl;
    ((*(twt_psoc)).twt_caps).max_wake_intvl = max_wake_intvl;
    return (0 as u32);
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_twt_fill_tgt_caps(mut psoc: *mut wlan_objmgr_psoc, mut wmi_handle: *mut wmi_unified) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    let mut caps: *mut twt_tgt_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_tgt_caps);
    if (((!(!(psoc).is_null()))) || ((!(!(wmi_handle).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle or psoc\0".as_ptr()) as *const u8), ((b"target_if_twt_fill_tgt_caps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"target_if_twt_fill_tgt_caps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    caps = (((&raw mut (*(twt_psoc)).twt_caps)) as *mut twt_tgt_caps);
    if wmi_service_enabled(wmi_handle, (((154 as i32)) as u32)) {
        (*(caps)).twt_requestor = ((1 as i32)) != 0;
    } else {
        (*(caps)).twt_requestor = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((155 as i32)) as u32)) {
        (*(caps)).twt_responder = ((1 as i32)) != 0;
    } else {
        (*(caps)).twt_responder = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((175 as i32)) as u32)) {
        (*(caps)).legacy_bcast_twt_support = ((1 as i32)) != 0;
    } else {
        (*(caps)).legacy_bcast_twt_support = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((222 as i32)) as u32)) {
        (*(caps)).twt_bcast_req_support = ((1 as i32)) != 0;
    } else {
        (*(caps)).twt_bcast_req_support = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((223 as i32)) as u32)) {
        (*(caps)).twt_bcast_res_support = ((1 as i32)) != 0;
    } else {
        (*(caps)).twt_bcast_res_support = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((225 as i32)) as u32)) {
        (*(caps)).twt_nudge_enabled = ((1 as i32)) != 0;
    } else {
        (*(caps)).twt_nudge_enabled = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((226 as i32)) as u32)) {
        (*(caps)).all_twt_enabled = ((1 as i32)) != 0;
    } else {
        (*(caps)).all_twt_enabled = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((227 as i32)) as u32)) {
        (*(caps)).twt_stats_enabled = ((1 as i32)) != 0;
    } else {
        (*(caps)).twt_stats_enabled = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((228 as i32)) as u32)) {
        (*(caps)).restricted_twt_support = ((1 as i32)) != 0;
    } else {
        (*(caps)).restricted_twt_support = ((0 as i32)) != 0;
    }
    if wmi_service_enabled(wmi_handle, (((327 as i32)) as u32)) {
        (*(caps)).p2p_go_concurrency_support = ((1 as i32)) != 0;
    } else {
        (*(caps)).p2p_go_concurrency_support = ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"req:%d res:%d legacy_bcast_twt_support:%d\0".as_ptr()) as *const u8), (((*(caps)).twt_requestor) as i32), (((*(caps)).twt_responder) as i32), (((*(caps)).legacy_bcast_twt_support) as i32));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"twt_bcast_req_support:%d twt_bcast_res_support:%d\0".as_ptr()) as *const u8), (((*(caps)).twt_bcast_req_support) as i32), (((*(caps)).twt_bcast_res_support) as i32));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"nudge_enabled:%d all_twt_enabled:%d stats_enabled:%d\0".as_ptr()) as *const u8), (((*(caps)).twt_nudge_enabled) as i32), (((*(caps)).all_twt_enabled) as i32), (((*(caps)).twt_stats_enabled) as i32));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"restricted_twt_support:%d p2p_go_concurrency_support %d\0".as_ptr()) as *const u8), (((*(caps)).restricted_twt_support) as i32), (((*(caps)).p2p_go_concurrency_support) as i32));
    return (0 as u32);
}

