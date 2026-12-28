// ===========================================================================
// LAYER 1: Module Core Logic — wlan_psoc_mlme_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/mlme_objmgr/dispatcher/src/wlan_psoc_mlme_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_mlme_psoc_get_priv: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad mlme_psoc_get_priv ; .previous");

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_psoc_get_priv(mut psoc: *mut wlan_objmgr_psoc) -> *mut psoc_mlme_obj {
    let mut psoc_mlme: *mut psoc_mlme_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (0 as u32))) as *mut psoc_mlme_obj);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC MLME component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_psoc_get_priv\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    }
    return psoc_mlme;
}

// source line 48
unsafe extern "C" fn mlme_psoc_obj_create_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_mlme: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_init_failed: {
        status = (0 as u32);
        psoc_mlme = ((__qdf_mem_malloc((2080u64), ((b"mlme_psoc_obj_create_handler\0".as_ptr()) as *const u8), (((54 as i32)) as u32))) as *mut psoc_mlme_obj);
        if (!(!(psoc_mlme).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate PSOS mlme Object\0".as_ptr()) as *const u8), ((b"mlme_psoc_obj_create_handler\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        (*(psoc_mlme)).psoc = psoc;
        status = mlme_psoc_ops_ext_hdl_create(psoc_mlme);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate psoc ext handle\0".as_ptr()) as *const u8), ((b"mlme_psoc_obj_create_handler\0".as_ptr()) as *const u8));
            break '__lbl_init_failed;
        }
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (0 as u32), ((psoc_mlme) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc_ctx with psoc\0".as_ptr()) as *const u8), ((b"mlme_psoc_obj_create_handler\0".as_ptr()) as *const u8));
            break '__lbl_init_failed;
        }
        wlan_mlme_psoc_init_peer_trans_history(psoc_mlme);
        return (0 as u32);
    } // label: init_failed
    __qdf_mem_free(((psoc_mlme) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 86
unsafe extern "C" fn mlme_psoc_obj_destroy_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_mlme: *mut psoc_mlme_obj = mlme_psoc_get_priv(psoc);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC MLME component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_psoc_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_mlme_psoc_flush_peer_trans_history(psoc);
    wlan_minidump_remove(((psoc_mlme) as *mut core::ffi::c_void), (2080u64), ((psoc) as *mut core::ffi::c_void), (((49 as i32)) as u32), ((b"psoc_mlme\0".as_ptr()) as *const u8));
    wlan_objmgr_psoc_component_obj_detach(psoc, (0 as u32), ((psoc_mlme) as *mut core::ffi::c_void));
    mlme_psoc_ops_ext_hdl_destroy(psoc_mlme);
    __qdf_mem_free(((psoc_mlme) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_mlme_init() -> u32 {
    if ((wlan_objmgr_register_psoc_create_handler((0 as u32), Some(mlme_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_psoc_destroy_handler((0 as u32), Some(mlme_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        if ((wlan_objmgr_unregister_psoc_create_handler((0 as u32), Some(mlme_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
            return (((16 as i32)) as u32);
        }
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_mlme_deinit() -> u32 {
    if ((wlan_objmgr_unregister_psoc_create_handler((0 as u32), Some(mlme_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_psoc_destroy_handler((0 as u32), Some(mlme_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

