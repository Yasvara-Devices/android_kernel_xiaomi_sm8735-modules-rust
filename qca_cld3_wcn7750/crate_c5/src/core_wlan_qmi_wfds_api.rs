// ===========================================================================
// LAYER 1: Module Core Logic — wlan_qmi_wfds_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/qmi/dispatcher/src/wlan_qmi_wfds_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_qmi_wfds_init(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut qmi_ctx: *mut wlan_qmi_psoc_context = qmi_psoc_get_priv(psoc);
    if (!(!(qmi_ctx).is_null())) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QMI context is NULL\0".as_ptr()) as *const u8), ((b"wlan_qmi_wfds_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(qmi_ctx)).qmi_cbs).qmi_wfds_init).is_some() {
        return ((((*(qmi_ctx)).qmi_cbs).qmi_wfds_init).unwrap_unchecked())();
    }
    return (((16 as i32)) as u32);
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_qmi_wfds_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut qmi_ctx: *mut wlan_qmi_psoc_context = qmi_psoc_get_priv(psoc);
    if (!(!(qmi_ctx).is_null())) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QMI context is NULL\0".as_ptr()) as *const u8), ((b"wlan_qmi_wfds_deinit\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(qmi_ctx)).qmi_cbs).qmi_wfds_deinit).is_some() {
        ((((*(qmi_ctx)).qmi_cbs).qmi_wfds_deinit).unwrap_unchecked())();
    }
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_qmi_wfds_send_config_msg(mut psoc: *mut wlan_objmgr_psoc, mut src_info: *mut wlan_qmi_wfds_config_req_msg) -> u32 {
    let mut qmi_ctx: *mut wlan_qmi_psoc_context = qmi_psoc_get_priv(psoc);
    if (!(!(qmi_ctx).is_null())) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QMI context is NULL\0".as_ptr()) as *const u8), ((b"wlan_qmi_wfds_send_config_msg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_config_msg).is_some() {
        return ((((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_config_msg).unwrap_unchecked())(src_info);
    }
    return (((16 as i32)) as u32);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_qmi_wfds_send_req_mem_msg(mut psoc: *mut wlan_objmgr_psoc, mut src_info: *mut wlan_qmi_wfds_mem_req_msg) -> u32 {
    let mut qmi_ctx: *mut wlan_qmi_psoc_context = qmi_psoc_get_priv(psoc);
    if (!(!(qmi_ctx).is_null())) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QMI context is NULL\0".as_ptr()) as *const u8), ((b"wlan_qmi_wfds_send_req_mem_msg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_req_mem_msg).is_some() {
        return ((((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_req_mem_msg).unwrap_unchecked())(src_info);
    }
    return (((16 as i32)) as u32);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_qmi_wfds_ipcc_map_n_cfg_msg(mut psoc: *mut wlan_objmgr_psoc, mut src_info: *mut wlan_qmi_wfds_ipcc_map_n_cfg_req_msg) -> u32 {
    let mut qmi_ctx: *mut wlan_qmi_psoc_context = qmi_psoc_get_priv(psoc);
    if (!(!(qmi_ctx).is_null())) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QMI context is NULL\0".as_ptr()) as *const u8), ((b"wlan_qmi_wfds_ipcc_map_n_cfg_msg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_ipcc_map_n_cfg_msg).is_some() {
        return ((((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_ipcc_map_n_cfg_msg).unwrap_unchecked())(src_info);
    }
    return (((16 as i32)) as u32);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_qmi_wfds_send_misc_req_msg(mut psoc: *mut wlan_objmgr_psoc, mut is_ssr: bool) -> u32 {
    let mut qmi_ctx: *mut wlan_qmi_psoc_context = qmi_psoc_get_priv(psoc);
    if (!(!(qmi_ctx).is_null())) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QMI context is NULL\0".as_ptr()) as *const u8), ((b"wlan_qmi_wfds_send_misc_req_msg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_misc_req_msg).is_some() {
        return ((((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_misc_req_msg).unwrap_unchecked())(is_ssr);
    }
    return (((16 as i32)) as u32);
}

