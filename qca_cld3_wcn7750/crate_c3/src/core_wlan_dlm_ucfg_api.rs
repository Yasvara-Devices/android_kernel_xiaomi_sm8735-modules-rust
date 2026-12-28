// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dlm_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/src/wlan_dlm_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_create_pdev: {
        '__lbl_fail_destroy_pdev: {
            '__lbl_fail_create_psoc: {
                '__lbl_fail_destroy_psoc: {
                    status = wlan_objmgr_register_pdev_create_handler((((32 as i32)) as u32), Some(dlm_pdev_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev create register notification failed\0".as_ptr()) as *const u8), ((b"ucfg_dlm_init\0".as_ptr()) as *const u8));
                        break '__lbl_fail_create_pdev;
                    }
                    status = wlan_objmgr_register_pdev_destroy_handler((((32 as i32)) as u32), Some(dlm_pdev_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev destroy register notification failed\0".as_ptr()) as *const u8), ((b"ucfg_dlm_init\0".as_ptr()) as *const u8));
                        break '__lbl_fail_destroy_pdev;
                    }
                    status = wlan_objmgr_register_psoc_create_handler((((32 as i32)) as u32), Some(dlm_psoc_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc create register notification failed\0".as_ptr()) as *const u8), ((b"ucfg_dlm_init\0".as_ptr()) as *const u8));
                        break '__lbl_fail_create_psoc;
                    }
                    status = wlan_objmgr_register_psoc_destroy_handler((((32 as i32)) as u32), Some(dlm_psoc_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc destroy register notification failed\0".as_ptr()) as *const u8), ((b"ucfg_dlm_init\0".as_ptr()) as *const u8));
                        break '__lbl_fail_destroy_psoc;
                    }
                    return (0 as u32);
                } // label: fail_destroy_psoc
                wlan_objmgr_unregister_psoc_create_handler((((32 as i32)) as u32), Some(dlm_psoc_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: fail_create_psoc
            wlan_objmgr_unregister_pdev_destroy_handler((((32 as i32)) as u32), Some(dlm_pdev_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: fail_destroy_pdev
        wlan_objmgr_unregister_pdev_create_handler((((32 as i32)) as u32), Some(dlm_pdev_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: fail_create_pdev
    return status;
    0 as u32
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_deinit() -> u32 {
    let mut status: u32 = wlan_objmgr_unregister_psoc_destroy_handler((((32 as i32)) as u32), Some(dlm_psoc_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    status = wlan_objmgr_unregister_psoc_create_handler((((32 as i32)) as u32), Some(dlm_psoc_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    status = wlan_objmgr_unregister_pdev_destroy_handler((((32 as i32)) as u32), Some(dlm_pdev_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    status = wlan_objmgr_unregister_pdev_create_handler((((32 as i32)) as u32), Some(dlm_pdev_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_psoc_set_suspended(mut psoc: *mut wlan_objmgr_psoc, mut state: bool) -> u32 {
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = dlm_get_psoc_obj(psoc);
    if (!(!(dlm_psoc_obj).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DLM psoc obj NULL\0".as_ptr()) as *const u8), ((b"ucfg_dlm_psoc_set_suspended\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dlm_psoc_obj)).is_suspended = state;
    return (0 as u32);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_psoc_get_suspended(mut psoc: *mut wlan_objmgr_psoc, mut state: *mut bool) -> u32 {
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = dlm_get_psoc_obj(psoc);
    if (!(!(dlm_psoc_obj).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DLM psoc obj NULL\0".as_ptr()) as *const u8), ((b"ucfg_dlm_psoc_get_suspended\0".as_ptr()) as *const u8));
        (*(state)) = ((1 as i32)) != 0;
        return (((16 as i32)) as u32);
    }
    (*(state)) = (*(dlm_psoc_obj)).is_suspended;
    return (0 as u32);
}

// source line 147
unsafe extern "C" fn ucfg_dlm_suspend_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    ucfg_dlm_psoc_set_suspended(psoc, ((1 as i32)) != 0);
    return (0 as u32);
}

// source line 154
unsafe extern "C" fn ucfg_dlm_resume_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    ucfg_dlm_psoc_set_suspended(psoc, ((0 as i32)) != 0);
    dlm_update_reject_ap_list_to_fw(psoc);
    return (0 as u32);
}

// source line 162
#[inline(always)]
unsafe extern "C" fn ucfg_dlm_register_pmo_handler() {
    pmo_register_suspend_handler((((32 as i32)) as u32), Some(ucfg_dlm_suspend_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    pmo_register_resume_handler((((32 as i32)) as u32), Some(ucfg_dlm_resume_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 171
#[inline(always)]
unsafe extern "C" fn ucfg_dlm_unregister_pmo_handler() {
    pmo_unregister_suspend_handler((((32 as i32)) as u32), Some(ucfg_dlm_suspend_handler));
    pmo_unregister_resume_handler((((32 as i32)) as u32), Some(ucfg_dlm_resume_handler));
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    ucfg_dlm_register_pmo_handler();
    return dlm_cfg_psoc_open(psoc);
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    ucfg_dlm_unregister_pmo_handler();
    return (0 as u32);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_add_bssid_to_reject_list(mut pdev: *mut wlan_objmgr_pdev, mut ap_info: *mut reject_ap_info) -> u32 {
    return dlm_add_bssid_to_reject_list(pdev, ap_info);
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_add_userspace_deny_list(mut pdev: *mut wlan_objmgr_pdev, mut bssid_deny_list: *mut qdf_mac_addr, mut num_of_bssid: u8) -> u32 {
    return dlm_add_userspace_deny_list(pdev, bssid_deny_list, num_of_bssid);
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_dump_deny_list_ap(mut pdev: *mut wlan_objmgr_pdev) {
    wlan_dlm_dump_denylist_bssid(pdev);
    return;
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_update_bssid_connect_params(mut pdev: *mut wlan_objmgr_pdev, mut bssid: qdf_mac_addr, mut con_state: u32) {
    wlan_dlm_update_bssid_connect_params(pdev, bssid, con_state);
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dlm_wifi_off(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut cfg: *mut dlm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_config);
    let mut status: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dlm_wifi_off\0".as_ptr()) as *const u8));
        return;
    }
    dlm_ctx = dlm_get_pdev_obj(pdev);
    dlm_psoc_obj = dlm_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (((!(!(dlm_ctx).is_null()))) || ((!(!(dlm_psoc_obj).is_null())))) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dlm_ctx or dlm_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dlm_wifi_off\0".as_ptr()) as *const u8));
        return;
    }
    status = qdf_mutex_acquire((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to acquire reject_ap_list_lock\0".as_ptr()) as *const u8), ((b"ucfg_dlm_wifi_off\0".as_ptr()) as *const u8));
        return;
    }
    cfg = (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config);
    dlm_flush_reject_ap_list(dlm_ctx);
    dlm_send_reject_ap_list_to_fw(pdev, (((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), cfg);
    qdf_mutex_release((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
}

