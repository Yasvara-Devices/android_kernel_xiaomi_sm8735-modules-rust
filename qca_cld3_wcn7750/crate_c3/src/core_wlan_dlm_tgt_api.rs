// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dlm_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/src/wlan_dlm_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dlm_send_reject_list_to_fw(mut pdev: *mut wlan_objmgr_pdev, mut reject_params: *mut reject_ap_params) -> u32 {
    let mut dlm_tx_ops: *mut wlan_dlm_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dlm_tx_ops);
    let mut dlm_priv: *mut dlm_pdev_priv_obj = dlm_get_pdev_obj(pdev);
    if (!(!(dlm_priv).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_priv is NULL\0".as_ptr()) as *const u8), ((b"tgt_dlm_send_reject_list_to_fw\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dlm_tx_ops = (((&raw mut (*(dlm_priv)).dlm_tx_ops)) as *mut wlan_dlm_tx_ops);
    if (!(!(dlm_tx_ops).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_dlm_send_reject_list_to_fw\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(dlm_tx_ops)).dlm_send_reject_ap_list).is_some() {
        return (((*(dlm_tx_ops)).dlm_send_reject_ap_list).unwrap_unchecked())(pdev, reject_params);
    }
    qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx ops not registered, failed to send reject list to FW\0".as_ptr()) as *const u8), ((b"tgt_dlm_send_reject_list_to_fw\0".as_ptr()) as *const u8));
    return (((16 as i32)) as u32);
}

