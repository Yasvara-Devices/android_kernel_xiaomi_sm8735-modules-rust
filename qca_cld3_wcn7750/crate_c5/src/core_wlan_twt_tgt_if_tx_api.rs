// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_tgt_if_tx_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/src/wlan_twt_tgt_if_tx_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_enable_req_send(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_enable_param) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).enable_req).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt enable_req tx_ops is null\0".as_ptr()) as *const u8), ((b"tgt_twt_enable_req_send\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = (((*(tx_ops)).enable_req).unwrap_unchecked())(psoc, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops enable_req failed (status=%d)\0".as_ptr()) as *const u8), ((b"tgt_twt_enable_req_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    return status;
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_twt_disable_req_send(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut twt_disable_param) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    let mut status: u32 = 0 as u32;
    tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).disable_req).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt disable_req tx_ops is null\0".as_ptr()) as *const u8), ((b"tgt_twt_disable_req_send\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = (((*(tx_ops)).disable_req).unwrap_unchecked())(psoc, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops disable_req failed (status=%d)\0".as_ptr()) as *const u8), ((b"tgt_twt_disable_req_send\0".as_ptr()) as *const u8), status);
        return status;
    }
    return status;
}

