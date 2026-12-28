// ===========================================================================
// LAYER 1: Module Core Logic — wlan_action_oui_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/action_oui/dispatcher/src/wlan_action_oui_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_action_oui_send(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut action_oui_request) -> u32 {
    let mut tx_ops: *mut action_oui_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"tgt_action_oui_send\0".as_ptr()) as *const u8));
    tx_ops = (((&raw mut (*(action_oui_psoc_get_priv(psoc))).tx_ops)) as *mut action_oui_tx_ops);
    {
        if (!(((*(tx_ops)).send_req).is_some())) {
        }
    }
    if ((*(tx_ops)).send_req).is_some() {
        status = (((*(tx_ops)).send_req).unwrap_unchecked())(psoc, req);
    }
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"tgt_action_oui_send\0".as_ptr()) as *const u8));
    return status;
}

