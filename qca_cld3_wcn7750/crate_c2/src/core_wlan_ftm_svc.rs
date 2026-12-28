// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ftm_svc
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/ftm/core/src/wlan_ftm_svc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[inline(always)]
unsafe extern "C" fn wlan_psoc_get_ftm_txops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_ftm_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_ftm_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).ftm_tx_ops)) as *mut wlan_lmac_if_ftm_tx_ops);
}

// source line 44
unsafe extern "C" fn ftm_pdev_obj_init(mut ftm_pdev_obj: *mut wifi_ftm_pdev_priv_obj) -> u32 {
    (*(ftm_pdev_obj)).data = ((__qdf_mem_malloc((((2048 as i32)) as u64), ((b"ftm_pdev_obj_init\0".as_ptr()) as *const u8), (((46 as i32)) as u32))) as *mut u8);
    if (!(!((*(ftm_pdev_obj)).data).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(ftm_pdev_obj)).length = (0 as u64);
    (*(ftm_pdev_obj)).cmd_type = (((3 as i32)) as u32);
    return (0 as u32);
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ftm_pdev_obj_create_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ftm_pdev_obj: *mut wifi_ftm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_ftm_pdev_priv_obj);
    let mut device_mode: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut target_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((5 as i32)) as u32);
    }
    target_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(target_psoc_info).is_null())) {
        return (((5 as i32)) as u32);
    }
    device_mode = target_psoc_get_device_mode(target_psoc_info);
    if ((device_mode) != ((((5 as i32)) as u32))) {
        return (0 as u32);
    }
    ftm_pdev_obj = ((__qdf_mem_malloc((48u64), ((b"wlan_ftm_pdev_obj_create_notification\0".as_ptr()) as *const u8), (((79 as i32)) as u32))) as *mut wifi_ftm_pdev_priv_obj);
    if (!(!(ftm_pdev_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(ftm_pdev_obj)).pdev = pdev;
    status = ftm_pdev_obj_init(ftm_pdev_obj);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((ftm_pdev_obj) as *mut core::ffi::c_void));
        return status;
    }
    status = wlan_objmgr_pdev_component_obj_attach(pdev, (((23 as i32)) as u32), ((ftm_pdev_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((ftm_pdev_obj) as *mut core::ffi::c_void));
        return status;
    }
    return status;
}

// source line 108
unsafe extern "C" fn ftm_pdev_obj_deinit(mut ftm_pdev_obj: *mut wifi_ftm_pdev_priv_obj) -> u32 {
    if !((*(ftm_pdev_obj)).data).is_null() {
        __qdf_mem_free((((*(ftm_pdev_obj)).data) as *mut core::ffi::c_void));
        (*(ftm_pdev_obj)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (*(ftm_pdev_obj)).length = (0 as u64);
    }
    return (0 as u32);
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ftm_pdev_obj_destroy_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ftm_pdev_obj: *mut wifi_ftm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_ftm_pdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut target_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut device_mode: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((5 as i32)) as u32);
    }
    target_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(target_psoc_info).is_null())) {
        return (((5 as i32)) as u32);
    }
    device_mode = target_psoc_get_device_mode(target_psoc_info);
    if ((device_mode) != ((((5 as i32)) as u32))) {
        return (0 as u32);
    }
    ftm_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((23 as i32)) as u32))) as *mut wifi_ftm_pdev_priv_obj);
    if (!(!(ftm_pdev_obj).is_null())) {
        return (((5 as i32)) as u32);
    }
    status = wlan_objmgr_pdev_component_obj_detach(pdev, (((23 as i32)) as u32), ((ftm_pdev_obj) as *mut core::ffi::c_void));
    status = ftm_pdev_obj_deinit(ftm_pdev_obj);
    (*(ftm_pdev_obj)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    __qdf_mem_free(((ftm_pdev_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ftm_testmode_attach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ftm_tx_ops: *mut wlan_lmac_if_ftm_tx_ops = wlan_psoc_get_ftm_txops(psoc);
    if (!(!(ftm_tx_ops).is_null())) {
        return (((5 as i32)) as u32);
    }
    if ((*(ftm_tx_ops)).ftm_attach).is_some() {
        return (((*(ftm_tx_ops)).ftm_attach).unwrap_unchecked())(psoc);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ftm_testmode_detach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ftm_tx_ops: *mut wlan_lmac_if_ftm_tx_ops = wlan_psoc_get_ftm_txops(psoc);
    if (!(!(ftm_tx_ops).is_null())) {
        return (((5 as i32)) as u32);
    }
    if ((*(ftm_tx_ops)).ftm_detach).is_some() {
        return (((*(ftm_tx_ops)).ftm_detach).unwrap_unchecked())(psoc);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ftm_cmd_send(mut pdev: *mut wlan_objmgr_pdev, mut buf: *mut u8, mut len: u32, mut pdev_id: u8) -> u32 {
    let mut ftm_tx_ops: *mut wlan_lmac_if_ftm_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_ftm_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((17 as i32)) as u32);
    }
    ftm_tx_ops = wlan_psoc_get_ftm_txops(psoc);
    if (!(!(ftm_tx_ops).is_null())) {
        return (((5 as i32)) as u32);
    }
    if ((*(ftm_tx_ops)).ftm_cmd_send).is_some() {
        return (((*(ftm_tx_ops)).ftm_cmd_send).unwrap_unchecked())(pdev, buf, len, pdev_id);
    }
    return (0 as u32);
}

