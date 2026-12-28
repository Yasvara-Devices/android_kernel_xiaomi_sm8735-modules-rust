// ===========================================================================
// LAYER 1: Module Core Logic — wma_twt
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_twt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_bcast_twt_support(mut wh: *mut t_wma_handle, mut tgt_cfg: *mut wma_tgt_cfg) {
}

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_register_twt_events(mut wma_handle: *mut t_wma_handle) {
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_twt_peer_caps(mut params: *mut tAddStaParams, mut cmd: *mut peer_assoc_params) {
    (*(cmd)).twt_requester = ((*(params)).twt_requestor) != 0;
    (*(cmd)).twt_responder = ((*(params)).twt_responder) != 0;
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_twt_tgt_cap(mut wh: *mut t_wma_handle, mut tgt_cfg: *mut wma_tgt_cfg) {
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_twt_enable_cmd(mut pdev_id: u32, mut conf: *mut twt_enable_disable_conf) {
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_twt_disable_cmd(mut pdev_id: u32, mut conf: *mut twt_enable_disable_conf) {
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_twt_process_add_dialog(mut wma_handle: *mut t_wma_handle, mut params: *mut wmi_twt_add_dialog_param) -> u32 {
    return (0 as u32);
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_twt_process_del_dialog(mut wma_handle: *mut t_wma_handle, mut params: *mut wmi_twt_del_dialog_param) -> u32 {
    return (0 as u32);
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_twt_process_pause_dialog(mut wma_handle: *mut t_wma_handle, mut params: *mut wmi_twt_pause_dialog_cmd_param) -> u32 {
    return (0 as u32);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_twt_process_nudge_dialog(mut wma_handle: *mut t_wma_handle, mut params: *mut wmi_twt_nudge_dialog_cmd_param) -> u32 {
    return (0 as u32);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_twt_process_resume_dialog(mut wma_handle: *mut t_wma_handle, mut params: *mut wmi_twt_resume_dialog_cmd_param) -> u32 {
    return (0 as u32);
}

