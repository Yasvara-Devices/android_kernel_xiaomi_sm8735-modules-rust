// ===========================================================================
// LAYER 1: Module Core Logic — wlan_disa_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/disa/dispatcher/src/wlan_disa_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_disa_encrypt_decrypt_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut disa_encrypt_decrypt_req_params) -> u32 {
    let mut disa_tx_ops: *mut wlan_disa_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_disa_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    __qdf_trace_noop((((92 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    disa_tx_ops = (((&raw mut (*(disa_psoc_get_priv(psoc))).disa_tx_ops)) as *mut wlan_disa_tx_ops);
    {
        if (!(((*(disa_tx_ops)).disa_encrypt_decrypt_req).is_some())) {
        }
    }
    if ((*(disa_tx_ops)).disa_encrypt_decrypt_req).is_some() {
        status = (((*(disa_tx_ops)).disa_encrypt_decrypt_req).unwrap_unchecked())(psoc, req);
    }
    __qdf_trace_noop((((92 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_disa_encrypt_decrypt_resp(mut psoc: *mut wlan_objmgr_psoc, mut resp: *mut disa_encrypt_decrypt_resp_params) -> u32 {
    let mut disa_ctx: *mut wlan_disa_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_disa_ctx);
    let mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut disa_encrypt_decrypt_resp_params)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut disa_encrypt_decrypt_resp_params)>::None);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    __qdf_trace_noop((((92 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(resp).is_null())) {
        qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: encrypt/decrypt resp is null\0".as_ptr()) as *const u8), ((b"tgt_disa_encrypt_decrypt_resp\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    disa_ctx = disa_get_context();
    if (!(!(disa_ctx).is_null())) {
        qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DISA context is NULL!\0".as_ptr()) as *const u8), ((b"tgt_disa_encrypt_decrypt_resp\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(disa_ctx)).lock)) as *mut qdf_spinlock), ((b"tgt_disa_encrypt_decrypt_resp\0".as_ptr()) as *const u8));
    cb = (*(disa_ctx)).callback;
    (*(disa_ctx)).callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut disa_encrypt_decrypt_resp_params)>::None);
    cookie = (*(disa_ctx)).callback_context;
    (*(disa_ctx)).callback_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(disa_ctx)).request_active = ((0 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(disa_ctx)).lock)) as *mut qdf_spinlock));
    if (cb).is_some() {
        ((cb).unwrap_unchecked())(cookie, resp);
    }
    __qdf_trace_noop((((92 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_disa_register_ev_handlers(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut disa_tx_ops: *mut wlan_disa_tx_ops = (((&raw mut (*(disa_psoc_get_priv(psoc))).disa_tx_ops)) as *mut wlan_disa_tx_ops);
    {
        if (!(((*(disa_tx_ops)).disa_register_ev_handlers).is_some())) {
        }
    }
    if ((*(disa_tx_ops)).disa_register_ev_handlers).is_some() {
        return (((*(disa_tx_ops)).disa_register_ev_handlers).unwrap_unchecked())(psoc);
    }
    return (0 as u32);
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_disa_unregister_ev_handlers(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut disa_tx_ops: *mut wlan_disa_tx_ops = (((&raw mut (*(disa_psoc_get_priv(psoc))).disa_tx_ops)) as *mut wlan_disa_tx_ops);
    {
        if (!(((*(disa_tx_ops)).disa_unregister_ev_handlers).is_some())) {
        }
    }
    if ((*(disa_tx_ops)).disa_unregister_ev_handlers).is_some() {
        return (((*(disa_tx_ops)).disa_unregister_ev_handlers).unwrap_unchecked())(psoc);
    }
    return (0 as u32);
}

