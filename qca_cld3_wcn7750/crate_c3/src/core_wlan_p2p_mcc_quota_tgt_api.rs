// ===========================================================================
// LAYER 1: Module Core Logic — wlan_p2p_mcc_quota_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/src/wlan_p2p_mcc_quota_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_mcc_quota_event_cb(mut psoc: *mut wlan_objmgr_psoc, mut event_info: *mut mcc_quota_info) -> u32 {
    if (!(!(event_info).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mcc quota event information\0".as_ptr()) as *const u8), ((b"tgt_p2p_mcc_quota_event_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"tgt_p2p_mcc_quota_event_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return p2p_mcc_quota_event_process(psoc, event_info);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_p2p_register_mcc_quota_ev_handler(mut psoc: *mut wlan_objmgr_psoc, mut reg: bool) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut p2p_tx_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid lmac if tx ops\0".as_ptr()) as *const u8), ((b"tgt_p2p_register_mcc_quota_ev_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p2p_tx_ops = (((&raw mut (*(tx_ops)).p2p)) as *mut wlan_lmac_if_p2p_tx_ops);
    if ((*(p2p_tx_ops)).reg_mcc_quota_ev_handler).is_some() {
        status = (((*(p2p_tx_ops)).reg_mcc_quota_ev_handler).unwrap_unchecked())(psoc, reg);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"register %d mcc quota event, status:%d\0".as_ptr()) as *const u8), ((reg) as i32), status);
    return status;
}

