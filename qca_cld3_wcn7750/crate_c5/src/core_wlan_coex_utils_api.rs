// ===========================================================================
// LAYER 1: Module Core Logic — wlan_coex_utils_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/coex/dispatcher/src/wlan_coex_utils_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_create_psoc: {
        '__lbl_fail_psoc_destroy: {
            status = wlan_objmgr_register_psoc_create_handler((((33 as i32)) as u32), Some(wlan_coex_psoc_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_coex_init\0".as_ptr()) as *const u8));
                break '__lbl_fail_create_psoc;
            }
            status = wlan_objmgr_register_psoc_destroy_handler((((33 as i32)) as u32), Some(wlan_coex_psoc_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create psoc delete handler\0".as_ptr()) as *const u8), ((b"wlan_coex_init\0".as_ptr()) as *const u8));
                break '__lbl_fail_psoc_destroy;
            }
            __qdf_trace_noop((((112 as i32)) as u32), ((b"coex psoc create and delete handler registered\0".as_ptr()) as *const u8));
            return status;
        } // label: fail_psoc_destroy
        wlan_objmgr_unregister_psoc_create_handler((((33 as i32)) as u32), Some(wlan_coex_psoc_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: fail_create_psoc
    return status;
    0 as u32
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_deinit() -> u32 {
    let mut status: u32 = wlan_objmgr_unregister_psoc_destroy_handler((((33 as i32)) as u32), Some(wlan_coex_psoc_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc delete handler\0".as_ptr()) as *const u8), ((b"wlan_coex_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((33 as i32)) as u32), Some(wlan_coex_psoc_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_coex_deinit\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 119
unsafe extern "C" fn wlan_coex_set_btc_chain_mode_with_ini(mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    wlan_coex_set_btc_chain_mode_with_ini(psoc);
    return wlan_coex_psoc_init(psoc);
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_coex_psoc_deinit(psoc);
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dbam_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_dbam_attach(psoc);
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dbam_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_dbam_detach(psoc);
}

