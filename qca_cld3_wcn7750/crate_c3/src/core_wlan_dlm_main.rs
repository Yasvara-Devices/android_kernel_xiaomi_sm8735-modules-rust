// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dlm_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/core/src/wlan_dlm_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_get_pdev_obj(mut pdev: *mut wlan_objmgr_pdev) -> *mut dlm_pdev_priv_obj {
    let mut dlm_pdev_obj: *mut dlm_pdev_priv_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((32 as i32)) as u32))) as *mut dlm_pdev_priv_obj);
    return dlm_pdev_obj;
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_get_psoc_obj(mut psoc: *mut wlan_objmgr_psoc) -> *mut dlm_psoc_priv_obj {
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((32 as i32)) as u32))) as *mut dlm_psoc_priv_obj);
    return dlm_psoc_obj;
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_pdev_object_created_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_pdev_priv_obj);
    let mut status: u32 = 0 as u32;
    dlm_ctx = ((__qdf_mem_malloc((72u64), ((b"dlm_pdev_object_created_notification\0".as_ptr()) as *const u8), (((63 as i32)) as u32))) as *mut dlm_pdev_priv_obj);
    if (!(!(dlm_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = qdf_mutex_create((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s), ((b"dlm_pdev_object_created_notification\0".as_ptr()) as *const u8), (68 as i32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create mutex\0".as_ptr()) as *const u8), ((b"dlm_pdev_object_created_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((dlm_ctx) as *mut core::ffi::c_void));
        return status;
    }
    qdf_list_create((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s), (((22 as i32)) as u32));
    target_if_dlm_register_tx_ops((((&raw mut (*(dlm_ctx)).dlm_tx_ops)) as *mut wlan_dlm_tx_ops));
    status = wlan_objmgr_pdev_component_obj_attach(pdev, (((32 as i32)) as u32), ((dlm_ctx) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach pdev_ctx with pdev\0".as_ptr()) as *const u8), ((b"dlm_pdev_object_created_notification\0".as_ptr()) as *const u8));
        qdf_list_destroy((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s));
        qdf_mutex_destroy((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
        __qdf_mem_free(((dlm_ctx) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_pdev_object_destroyed_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dlm_ctx: *mut dlm_pdev_priv_obj = dlm_get_pdev_obj(pdev);
    if (!(!(dlm_ctx).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DLM Pdev obj is NULL\0".as_ptr()) as *const u8), ((b"dlm_pdev_object_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dlm_flush_reject_ap_list(dlm_ctx);
    qdf_list_destroy((((&raw mut (*(dlm_ctx)).reject_ap_list)) as *mut qdf_list_s));
    qdf_mutex_destroy((((&raw mut (*(dlm_ctx)).reject_ap_list_lock)) as *mut qdf_lock_s));
    wlan_objmgr_pdev_component_obj_detach(pdev, (((32 as i32)) as u32), ((dlm_ctx) as *mut core::ffi::c_void));
    __qdf_mem_free(((dlm_ctx) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_psoc_object_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dlm_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    dlm_psoc_obj = ((__qdf_mem_malloc((56u64), ((b"dlm_psoc_object_created_notification\0".as_ptr()) as *const u8), (((124 as i32)) as u32))) as *mut dlm_psoc_priv_obj);
    if (!(!(dlm_psoc_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((32 as i32)) as u32), ((dlm_psoc_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc_ctx with psoc\0".as_ptr()) as *const u8), ((b"dlm_psoc_object_created_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((dlm_psoc_obj) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_psoc_object_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = dlm_get_psoc_obj(psoc);
    if (!(!(dlm_psoc_obj).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DLM psoc obj NULL\0".as_ptr()) as *const u8), ((b"dlm_psoc_object_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_psoc_component_obj_detach(psoc, (((32 as i32)) as u32), ((dlm_psoc_obj) as *mut core::ffi::c_void));
    __qdf_mem_free(((dlm_psoc_obj) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 161
unsafe extern "C" fn dlm_init_max_11be_connection_trial(mut psoc: *mut wlan_objmgr_psoc, mut dlm_cfg: *mut dlm_config) {
    (*(dlm_cfg)).max_11be_con_failure_allowed = (((*(cfg_psoc_get_values(psoc))).__CFG_MAX_11BE_CON_FAIL_ALLOWED_PER_AP_internal) as u8);
}

// source line 174
unsafe extern "C" fn dlm_init_cfg(mut psoc: *mut wlan_objmgr_psoc, mut dlm_cfg: *mut dlm_config) {
    (*(dlm_cfg)).avoid_list_exipry_time = (((*(cfg_psoc_get_values(psoc))).__CFG_AVOID_LIST_EXPIRY_TIME_internal) as u64);
    (*(dlm_cfg)).deny_list_exipry_time = (((*(cfg_psoc_get_values(psoc))).__CFG_DENY_LIST_EXPIRY_TIME_internal) as u64);
    (*(dlm_cfg)).bad_bssid_counter_reset_time = (((*(cfg_psoc_get_values(psoc))).__CFG_BAD_BSSID_RESET_TIME_internal) as u64);
    (*(dlm_cfg)).bad_bssid_counter_thresh = (((*(cfg_psoc_get_values(psoc))).__CFG_BAD_BSSID_COUNTER_THRESHOLD_internal) as u8);
    (*(dlm_cfg)).delta_rssi = (((*(cfg_psoc_get_values(psoc))).__CFG_DENYLIST_RSSI_THRESHOLD_internal) as u32);
    (*(dlm_cfg)).monitor_con_stability_time = (((*(cfg_psoc_get_values(psoc))).__CFG_MONITOR_CON_STABILITY_POST_CONNECTION_TIME_internal) as u64);
    dlm_init_max_11be_connection_trial(psoc, dlm_cfg);
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlm_cfg_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dlm_psoc_obj: *mut dlm_psoc_priv_obj = dlm_get_psoc_obj(psoc);
    if (!(!(dlm_psoc_obj).is_null())) {
        qdf_trace_msg((((109 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DLM psoc obj NULL\0".as_ptr()) as *const u8), ((b"dlm_cfg_psoc_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dlm_init_cfg(psoc, (((&raw mut (*(dlm_psoc_obj)).dlm_cfg)) as *mut dlm_config));
    return (0 as u32);
}

