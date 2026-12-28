// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_tgt_if_ext_tx_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/src/wlan_twt_tgt_if_ext_tx_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_setup_req_send(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_add_dialog_param) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_twt_setup_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(req).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_twt_setup_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).setup_req).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: setup_req tx_ops is null\0".as_ptr()) as *const u8), ((b"tgt_twt_setup_req_send\0".as_ptr()) as *const u8));
        status = (((29 as i32)) as u32);
        return status;
    }
    status = (((*(tx_ops)).setup_req).unwrap_unchecked())(psoc, req);
    return status;
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_teardown_req_send(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_del_dialog_param) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_twt_teardown_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(req).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_twt_teardown_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).teardown_req).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: teardown_req tx_ops is null\0".as_ptr()) as *const u8), ((b"tgt_twt_teardown_req_send\0".as_ptr()) as *const u8));
        status = (((29 as i32)) as u32);
        return status;
    }
    status = (((*(tx_ops)).teardown_req).unwrap_unchecked())(psoc, req);
    return status;
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_pause_req_send(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_pause_dialog_cmd_param) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_twt_pause_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(req).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_twt_pause_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).pause_req).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pause tx_ops is null\0".as_ptr()) as *const u8), ((b"tgt_twt_pause_req_send\0".as_ptr()) as *const u8));
        status = (((29 as i32)) as u32);
        return status;
    }
    status = (((*(tx_ops)).pause_req).unwrap_unchecked())(psoc, req);
    return status;
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_resume_req_send(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_resume_dialog_cmd_param) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_twt_resume_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(req).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_twt_resume_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).resume_req).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: resume tx_ops is null\0".as_ptr()) as *const u8), ((b"tgt_twt_resume_req_send\0".as_ptr()) as *const u8));
        status = (((29 as i32)) as u32);
        return status;
    }
    status = (((*(tx_ops)).resume_req).unwrap_unchecked())(psoc, req);
    return status;
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_nudge_req_send(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_nudge_dialog_cmd_param) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_twt_nudge_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(req).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_twt_nudge_req_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).nudge_req).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nudge tx_ops is null\0".as_ptr()) as *const u8), ((b"tgt_twt_nudge_req_send\0".as_ptr()) as *const u8));
        status = (((29 as i32)) as u32);
        return status;
    }
    status = (((*(tx_ops)).nudge_req).unwrap_unchecked())(psoc, req);
    return status;
}

// source line 177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_ac_pdev_param_send(mut psoc: *mut wlan_objmgr_psoc, mut twt_ac: u32) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).set_ac_param).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set_ac_param is null\0".as_ptr()) as *const u8), ((b"tgt_twt_ac_pdev_param_send\0".as_ptr()) as *const u8));
        status = (((29 as i32)) as u32);
        return status;
    }
    status = (((*(tx_ops)).set_ac_param).unwrap_unchecked())(psoc, twt_ac, (0 as u8));
    return status;
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_send_unavailability_mode(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut unavailability_mode: bool) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).unavailability_mode).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unavailability_mode ops is null\0".as_ptr()) as *const u8), ((b"tgt_twt_send_unavailability_mode\0".as_ptr()) as *const u8));
        status = (((29 as i32)) as u32);
        return status;
    }
    status = (((*(tx_ops)).unavailability_mode).unwrap_unchecked())(psoc, vdev, unavailability_mode);
    return status;
}

