// ===========================================================================
// LAYER 1: Module Core Logic — wlan_disa_obj_mgmt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/disa/dispatcher/src/wlan_disa_obj_mgmt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_err_free_ctx: {
            __qdf_trace_noop((((92 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if ((disa_allocate_ctx()) != ((0 as u32))) {
                qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to allocate disa ctx\0".as_ptr()) as *const u8), ((b"disa_init\0".as_ptr()) as *const u8));
                status = (((5 as i32)) as u32);
                break '__lbl_out;
            }
            status = wlan_objmgr_register_psoc_create_handler((((21 as i32)) as u32), Some(disa_psoc_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to register psoc create handler\0".as_ptr()) as *const u8), ((b"disa_init\0".as_ptr()) as *const u8));
                break '__lbl_err_free_ctx;
            }
            status = wlan_objmgr_register_psoc_destroy_handler((((21 as i32)) as u32), Some(disa_psoc_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to register psoc destroy handler\0".as_ptr()) as *const u8), ((b"disa_init\0".as_ptr()) as *const u8));
                wlan_objmgr_unregister_psoc_create_handler((((21 as i32)) as u32), Some(disa_psoc_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } else {
                break '__lbl_out;
            }
        } // label: err_free_ctx
        disa_free_ctx();
    } // label: out
    __qdf_trace_noop((((92 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((92 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    status = wlan_objmgr_unregister_psoc_destroy_handler((((21 as i32)) as u32), Some(disa_psoc_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister psoc create handle\0".as_ptr()) as *const u8), ((b"disa_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((21 as i32)) as u32), Some(disa_psoc_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister psoc create handle\0".as_ptr()) as *const u8), ((b"disa_deinit\0".as_ptr()) as *const u8));
    }
    disa_free_ctx();
    __qdf_trace_noop((((92 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_psoc_object_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut disa_priv: *mut disa_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disa_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        __qdf_trace_noop((((92 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        disa_priv = ((__qdf_mem_malloc((48u64), ((b"disa_psoc_object_created_notification\0".as_ptr()) as *const u8), (((130 as i32)) as u32))) as *mut disa_psoc_priv_obj);
        if (!(!(disa_priv).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((21 as i32)) as u32), ((disa_priv) as *mut core::ffi::c_void), (0 as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach disa_priv with psoc\0".as_ptr()) as *const u8), ((b"disa_psoc_object_created_notification\0".as_ptr()) as *const u8));
            __qdf_mem_free(((disa_priv) as *mut core::ffi::c_void));
            break '__lbl_out;
        }
        qdf_spinlock_create((((&raw mut (*(disa_priv)).lock)) as *mut qdf_spinlock), ((b"disa_psoc_object_created_notification\0".as_ptr()) as *const u8), (145 as i32));
        target_if_disa_register_tx_ops((((&raw mut (*(disa_priv)).disa_tx_ops)) as *mut wlan_disa_tx_ops));
    } // label: out
    __qdf_trace_noop((((92 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_psoc_object_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut disa_priv: *mut disa_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disa_psoc_priv_obj);
    let mut status: u32 = (0 as u32);
    __qdf_trace_noop((((92 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    disa_priv = disa_psoc_get_priv(psoc);
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((21 as i32)) as u32), ((disa_priv) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach disa_priv with psoc\0".as_ptr()) as *const u8), ((b"disa_psoc_object_destroyed_notification\0".as_ptr()) as *const u8));
    }
    qdf_spinlock_destroy((((&raw mut (*(disa_priv)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((disa_priv) as *mut core::ffi::c_void));
    __qdf_trace_noop((((92 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return tgt_disa_register_ev_handlers(psoc);
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return tgt_disa_unregister_ev_handlers(psoc);
}

