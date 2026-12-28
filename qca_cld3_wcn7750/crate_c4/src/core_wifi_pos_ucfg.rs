// ===========================================================================
// LAYER 1: Module Core Logic — wifi_pos_ucfg
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/src/wifi_pos_ucfg.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wifi_pos_process_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wifi_pos_req_msg, mut send_rsp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32, *mut u8)>) -> u32 {
    let mut err: u8 = 0 as u8;
    let mut app_pid: u32 = 0 as u32;
    let mut is_app_registered: bool = false;
    let mut wifi_pos_psoc_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    __qdf_trace_noop((((37 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    wifi_pos_psoc_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_psoc_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos_psoc_obj is null\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_process_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc_obj)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"ucfg_wifi_pos_process_req\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc_obj)).wifi_pos_send_rsp = send_rsp_cb;
    is_app_registered = (*(wifi_pos_psoc_obj)).is_app_registered;
    app_pid = (*(wifi_pos_psoc_obj)).app_pid;
    (*(wifi_pos_psoc_obj)).rsp_version = (*(req)).rsp_version;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc_obj)).wifi_pos_lock)) as *mut qdf_spinlock));
    if (!(((*(wifi_pos_psoc_obj)).wifi_pos_req_handler).is_some())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos_psoc_obj->wifi_pos_req_handler is null\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_process_req\0".as_ptr()) as *const u8));
        err = (((1 as i32)) as u8);
        ((send_rsp_cb).unwrap_unchecked())(psoc, app_pid, (((6 as i32)) as u32), (((1u64)) as u32), (((&raw mut (err))) as *mut u8));
        return (((29 as i32)) as u32);
    }
    if (((((*(req)).msg_type) != ((((1 as i32)) as u32)))) && ((((!(is_app_registered))) || (((app_pid) != ((*(req)).pid)))))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: requesting app is not registered, app_registered: %d, requesting pid: %d, stored pid: %d\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_process_req\0".as_ptr()) as *const u8), ((is_app_registered) as i32), (*(req)).pid, app_pid);
        err = (((2 as i32)) as u8);
        ((send_rsp_cb).unwrap_unchecked())(psoc, app_pid, (((6 as i32)) as u32), (((1u64)) as u32), (((&raw mut (err))) as *mut u8));
        return (((4 as i32)) as u32);
    }
    return (((*(wifi_pos_psoc_obj)).wifi_pos_req_handler).unwrap_unchecked())(psoc, req);
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wifi_pos_get_ftm_cap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut val: u32 = (0 as u32);
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to get wifi_pos psoc obj\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_get_ftm_cap\0".as_ptr()) as *const u8));
        return val;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"ucfg_wifi_pos_get_ftm_cap\0".as_ptr()) as *const u8));
    val = (*(wifi_pos_psoc)).fine_time_meas_cap;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
    return val;
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wifi_pos_set_ftm_cap(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to get wifi_pos psoc obj\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_set_ftm_cap\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"ucfg_wifi_pos_set_ftm_cap\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).fine_time_meas_cap = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wifi_pos_set_oem_6g_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to get wifi_pos psoc obj\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_set_oem_6g_supported\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"ucfg_wifi_pos_set_oem_6g_supported\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).oem_6g_support_disable = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wifi_pos_is_nl_rsp(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut val: u32 = (0 as u32);
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut tmp_psoc: *mut wlan_objmgr_psoc = wifi_pos_get_psoc();
    if !(tmp_psoc).is_null() {
        wifi_pos_psoc = wifi_pos_get_psoc_priv_obj(tmp_psoc);
    }
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to get wifi_pos psoc obj\0".as_ptr()) as *const u8), ((b"ucfg_wifi_pos_is_nl_rsp\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"ucfg_wifi_pos_is_nl_rsp\0".as_ptr()) as *const u8));
    val = (*(wifi_pos_psoc)).rsp_version;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
    if ((val) == ((((2 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

