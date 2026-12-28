// ===========================================================================
// LAYER 1: Module Core Logic — target_if_disa
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/disa/src/target_if_disa.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_encrypt_decrypt_event_handler(mut scn_handle: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut resp: disa_encrypt_decrypt_resp_params = core::mem::zeroed::<disa_encrypt_decrypt_resp_params>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(data).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pointer\0".as_ptr()) as *const u8), ((b"target_if_encrypt_decrypt_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn_handle);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"target_if_encrypt_decrypt_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_encrypt_decrypt_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((wmi_extract_encrypt_decrypt_resp_params(((wmi_handle) as *mut core::ffi::c_void), ((data) as *mut core::ffi::c_void), (((&raw mut (resp))) as *mut disa_encrypt_decrypt_resp_params))) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of encrypt decrypt resp params failed\0".as_ptr()) as *const u8), ((b"target_if_encrypt_decrypt_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    tgt_disa_encrypt_decrypt_resp(psoc, (((&raw mut (resp))) as *mut disa_encrypt_decrypt_resp_params));
    return (0 as i32);
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_disa_register_ev_handlers(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_disa_register_ev_handlers\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_register_event(wmi_handle, (((173 as i32)) as u32), Some(target_if_encrypt_decrypt_event_handler));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register Scan match event cb\0".as_ptr()) as *const u8), ((b"target_if_disa_register_ev_handlers\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return status;
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_disa_unregister_ev_handlers(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_disa_unregister_ev_handlers\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_unregister_event(wmi_handle, (((173 as i32)) as u32));
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister Scan match event cb\0".as_ptr()) as *const u8), ((b"target_if_disa_unregister_ev_handlers\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return status;
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_disa_encrypt_decrypt_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut disa_encrypt_decrypt_req_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_disa_encrypt_decrypt_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_encrypt_decrypt_send_cmd(((wmi_handle) as *mut core::ffi::c_void), req);
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_disa_register_tx_ops(mut disa_tx_ops: *mut wlan_disa_tx_ops) {
    if (!(!(disa_tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: disa_tx_ops is null\0".as_ptr()) as *const u8), ((b"target_if_disa_register_tx_ops\0".as_ptr()) as *const u8));
        return;
    }
    (*(disa_tx_ops)).disa_encrypt_decrypt_req = Some(target_if_disa_encrypt_decrypt_req);
    (*(disa_tx_ops)).disa_register_ev_handlers = Some(target_if_disa_register_ev_handlers);
    (*(disa_tx_ops)).disa_unregister_ev_handlers = Some(target_if_disa_unregister_ev_handlers);
}

