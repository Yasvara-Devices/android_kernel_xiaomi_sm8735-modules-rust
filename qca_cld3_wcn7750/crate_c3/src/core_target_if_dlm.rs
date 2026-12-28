// ===========================================================================
// LAYER 1: Module Core Logic — target_if_dlm
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/denylist_mgr/src/target_if_dlm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dlm_send_reject_ap_list(mut pdev: *mut wlan_objmgr_pdev, mut reject_params: *mut reject_ap_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_dlm_send_reject_ap_list\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_send_reject_ap_list(wmi_handle, reject_params);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dlm_register_tx_ops(mut dlm_tx_ops: *mut wlan_dlm_tx_ops) {
    if (!(!(dlm_tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_tx_ops is null\0".as_ptr()) as *const u8), ((b"target_if_dlm_register_tx_ops\0".as_ptr()) as *const u8));
        return;
    }
    (*(dlm_tx_ops)).dlm_send_reject_ap_list = Some(target_if_dlm_send_reject_ap_list);
}

