// ===========================================================================
// LAYER 1: Module Core Logic — target_if_action_oui
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/action_oui/src/target_if_action_oui.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
unsafe extern "C" fn target_if_action_oui_send_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut action_oui_request) -> u32 {
    let mut wmi_hdl: *mut core::ffi::c_void = ((GET_WMI_HDL_FROM_PSOC(psoc)) as *mut core::ffi::c_void);
    if (!(!(wmi_hdl).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_send_action_oui_cmd(((wmi_hdl) as *mut wmi_unified), req);
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_action_oui_register_tx_ops(mut tx_ops: *mut action_oui_tx_ops) {
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: action_oui tx_ops is null\0".as_ptr()) as *const u8), ((b"target_if_action_oui_register_tx_ops\0".as_ptr()) as *const u8));
        return;
    }
    (*(tx_ops)).send_req = Some(target_if_action_oui_send_req);
}

