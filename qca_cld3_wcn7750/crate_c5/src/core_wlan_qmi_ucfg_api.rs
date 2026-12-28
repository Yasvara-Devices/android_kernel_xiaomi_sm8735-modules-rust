// ===========================================================================
// LAYER 1: Module Core Logic — wlan_qmi_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/qmi/dispatcher/src/wlan_qmi_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_qmi_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_destroy_psoc: {
        status = wlan_objmgr_register_psoc_create_handler((((49 as i32)) as u32), Some(qmi_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler for QMI\0".as_ptr()) as *const u8), ((b"ucfg_qmi_init\0".as_ptr()) as *const u8));
            return status;
        }
        status = wlan_objmgr_register_psoc_destroy_handler((((49 as i32)) as u32), Some(qmi_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc destroy handler for QMI\0".as_ptr()) as *const u8), ((b"ucfg_qmi_init\0".as_ptr()) as *const u8));
            break '__lbl_fail_destroy_psoc;
        }
        return status;
    } // label: fail_destroy_psoc
    wlan_objmgr_unregister_psoc_create_handler((((49 as i32)) as u32), Some(qmi_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_qmi_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((157 as i32)) as u32), ((b"QMI module dispatcher deinit\0".as_ptr()) as *const u8));
    status = wlan_objmgr_unregister_psoc_destroy_handler((((49 as i32)) as u32), Some(qmi_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister QMI psoc delete handle:%d\0".as_ptr()) as *const u8), ((b"ucfg_qmi_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((49 as i32)) as u32), Some(qmi_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister QMI psoc create handle:%d\0".as_ptr()) as *const u8), ((b"ucfg_qmi_deinit\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 92
unsafe extern "C" fn ucfg_qmi_wfds_register_os_if_callbacks(mut qmi_ctx: *mut wlan_qmi_psoc_context, mut cb_obj: *mut wlan_qmi_psoc_callbacks) {
    ((*(qmi_ctx)).qmi_cbs).qmi_wfds_init = (*(cb_obj)).qmi_wfds_init;
    ((*(qmi_ctx)).qmi_cbs).qmi_wfds_deinit = (*(cb_obj)).qmi_wfds_deinit;
    ((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_config_msg = (*(cb_obj)).qmi_wfds_send_config_msg;
    ((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_req_mem_msg = (*(cb_obj)).qmi_wfds_send_req_mem_msg;
    ((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_ipcc_map_n_cfg_msg = (*(cb_obj)).qmi_wfds_send_ipcc_map_n_cfg_msg;
    ((*(qmi_ctx)).qmi_cbs).qmi_wfds_send_misc_req_msg = (*(cb_obj)).qmi_wfds_send_misc_req_msg;
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_qmi_register_os_if_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut wlan_qmi_psoc_callbacks) {
    let mut qmi_ctx: *mut wlan_qmi_psoc_context = qmi_psoc_get_priv(psoc);
    if (!(!(qmi_ctx).is_null())) {
        qdf_trace_msg((((157 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QMI context is NULL\0".as_ptr()) as *const u8), ((b"ucfg_qmi_register_os_if_callbacks\0".as_ptr()) as *const u8));
        return;
    }
    ucfg_qmi_wfds_register_os_if_callbacks(qmi_ctx, cb_obj);
}

