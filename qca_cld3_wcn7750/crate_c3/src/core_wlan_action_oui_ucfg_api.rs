// ===========================================================================
// LAYER 1: Module Core Logic — wlan_action_oui_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/action_oui/dispatcher/src/wlan_action_oui_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_init\0".as_ptr()) as *const u8));
        status = wlan_objmgr_register_psoc_create_handler((((28 as i32)) as u32), Some(action_oui_psoc_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_init\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        status = wlan_objmgr_register_psoc_destroy_handler((((28 as i32)) as u32), Some(action_oui_psoc_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (((0 as u32)) == (status)) {
            qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: psoc create/delete notifications registered\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_init\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc delete handler\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_init\0".as_ptr()) as *const u8));
        wlan_objmgr_unregister_psoc_create_handler((((28 as i32)) as u32), Some(action_oui_psoc_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: exit
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_init\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_deinit() {
    let mut status: u32 = 0 as u32;
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_deinit\0".as_ptr()) as *const u8));
    status = wlan_objmgr_unregister_psoc_create_handler((((28 as i32)) as u32), Some(action_oui_psoc_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc create handler\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((28 as i32)) as u32), Some(action_oui_psoc_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc delete handler\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_deinit\0".as_ptr()) as *const u8));
    }
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_deinit\0".as_ptr()) as *const u8));
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) {
    action_oui_psoc_enable(psoc);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) {
    action_oui_psoc_disable(psoc);
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv: *mut action_oui_psoc_priv = action_oui_psoc_get_priv(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv)).action_oui_enable;
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_get_config(mut psoc: *mut wlan_objmgr_psoc, mut action_id: u32) -> *mut u8 {
    let mut psoc_priv: *mut action_oui_psoc_priv = action_oui_psoc_get_priv(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_get_config\0".as_ptr()) as *const u8));
        return ((b"\0".as_ptr()) as *mut u8);
    }
    if ((action_id) >= ((((26 as i32)) as u32))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action_oui id: %u\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_get_config\0".as_ptr()) as *const u8), action_id);
        return ((b"\0".as_ptr()) as *mut u8);
    }
    return (((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset((action_id) as isize))) as *mut u8);
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_parse(mut psoc: *mut wlan_objmgr_psoc, mut in_str: *const u8, mut action_id: u32) -> u32 {
    return action_oui_parse_string(psoc, in_str, action_id);
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_cleanup(mut psoc: *mut wlan_objmgr_psoc, mut action_id: u32) -> u32 {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        status = (((4 as i32)) as u32);
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_cleanup\0".as_ptr()) as *const u8));
        if ((action_id) >= ((((26 as i32)) as u32))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action_oui id: %u\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_cleanup\0".as_ptr()) as *const u8), action_id);
            break '__lbl_exit;
        }
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_cleanup\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_cleanup\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        status = wlan_action_oui_cleanup(psoc_priv, action_id);
    } // label: exit
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_cleanup\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_send(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut status: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    '__lbl_exit: {
        status = (((4 as i32)) as u32);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_send\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_send\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        {
            id = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((id) < ((((26 as i32)) as u32)))) { break '__kf_loop_1; }
                if ((id) >= ((((18 as i32)) as u32))) {
                    continue '__kf_loop_1;
                }
                status = action_oui_send(psoc_priv, id);
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Failed to send: %u\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_send\0".as_ptr()) as *const u8), id);
                }
            }
        }
    } // label: exit
    return status;
    0 as u32
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_send_by_id(mut psoc: *mut wlan_objmgr_psoc, mut id: u32) -> u32 {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        status = (((4 as i32)) as u32);
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_send_by_id\0".as_ptr()) as *const u8));
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_send_by_id\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_send_by_id\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if ((id) >= ((((18 as i32)) as u32))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: id %d not for firmware\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_send_by_id\0".as_ptr()) as *const u8), id);
            status = (0 as u32);
            break '__lbl_exit;
        }
        status = action_oui_send(psoc_priv, id);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Failed to send: %u\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_send_by_id\0".as_ptr()) as *const u8), id);
        }
    } // label: exit
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"ucfg_action_oui_send_by_id\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_action_oui_search(mut psoc: *mut wlan_objmgr_psoc, mut attr: *mut action_oui_search_attr, mut action_id: u32) -> bool {
    return wlan_action_oui_search(psoc, attr, action_id);
}

