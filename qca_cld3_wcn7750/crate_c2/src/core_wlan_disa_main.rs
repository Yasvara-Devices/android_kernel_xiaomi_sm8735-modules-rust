// ===========================================================================
// LAYER 1: Module Core Logic — wlan_disa_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/disa/core/src/wlan_disa_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut gp_disa_ctx: *mut wlan_disa_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_disa_ctx);
}
use __globals::gp_disa_ctx;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_allocate_ctx() -> u32 {
    if !(gp_disa_ctx).is_null() {
        __qdf_trace_noop((((92 as i32)) as u32), ((b"already allocated disa_ctx\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    gp_disa_ctx = ((__qdf_mem_malloc((40u64), ((b"disa_allocate_ctx\0".as_ptr()) as *const u8), (((38 as i32)) as u32))) as *mut wlan_disa_ctx);
    if (!(!(gp_disa_ctx).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(gp_disa_ctx)).lock)) as *mut qdf_spinlock), ((b"disa_allocate_ctx\0".as_ptr()) as *const u8), (42 as i32));
    return (0 as u32);
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_free_ctx() {
    if (!(!(gp_disa_ctx).is_null())) {
        qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: disa ctx is already freed\0".as_ptr()) as *const u8), ((b"disa_free_ctx\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    qdf_spinlock_destroy((((&raw mut (*(gp_disa_ctx)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((gp_disa_ctx) as *mut core::ffi::c_void));
    gp_disa_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_disa_ctx);
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_get_context() -> *mut wlan_disa_ctx {
    return gp_disa_ctx;
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disa_core_encrypt_decrypt_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut disa_encrypt_decrypt_req_params, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut disa_encrypt_decrypt_resp_params)>, mut cookie: *mut core::ffi::c_void) -> u32 {
    let mut disa_ctx: *mut wlan_disa_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_disa_ctx);
    let mut status: u32 = (0 as u32);
    __qdf_trace_noop((((92 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    disa_ctx = disa_get_context();
    if (!(!(disa_ctx).is_null())) {
        qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DISA context is NULL!\0".as_ptr()) as *const u8), ((b"disa_core_encrypt_decrypt_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(disa_ctx)).lock)) as *mut qdf_spinlock), ((b"disa_core_encrypt_decrypt_req\0".as_ptr()) as *const u8));
    if (!((*(disa_ctx)).request_active)) {
        (*(disa_ctx)).callback = cb;
        (*(disa_ctx)).callback_context = cookie;
        (*(disa_ctx)).request_active = ((1 as i32)) != 0;
    } else {
        status = (((4 as i32)) as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(disa_ctx)).lock)) as *mut qdf_spinlock));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: A request is already active!\0".as_ptr()) as *const u8), ((b"disa_core_encrypt_decrypt_req\0".as_ptr()) as *const u8));
        return status;
    }
    status = disa_psoc_get_ref(psoc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((92 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DISA cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"disa_core_encrypt_decrypt_req\0".as_ptr()) as *const u8));
        return status;
    }
    status = tgt_disa_encrypt_decrypt_req(psoc, req);
    disa_psoc_put_ref(psoc);
    __qdf_trace_noop((((92 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
}

