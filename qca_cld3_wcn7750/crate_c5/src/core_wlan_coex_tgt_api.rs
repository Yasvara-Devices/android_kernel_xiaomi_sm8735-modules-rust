// ===========================================================================
// LAYER 1: Module Core Logic — wlan_coex_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/coex/dispatcher/src/wlan_coex_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[inline(always)]
unsafe extern "C" fn wlan_psoc_get_coex_txops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_coex_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_get_coex_txops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coex_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).coex_ops)) as *mut wlan_lmac_if_coex_tx_ops);
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_send_coex_config(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coex_config_params) -> u32 {
    let mut coex_ops: *mut wlan_lmac_if_coex_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coex_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev\0".as_ptr()) as *const u8), ((b"tgt_send_coex_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"tgt_send_coex_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pdev\0".as_ptr()) as *const u8), ((b"tgt_send_coex_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    coex_ops = wlan_psoc_get_coex_txops(psoc);
    if ((!(coex_ops).is_null()) && (((*(coex_ops)).coex_config_send).is_some())) {
        return (((*(coex_ops)).coex_config_send).unwrap_unchecked())(pdev, param);
    }
    return (0 as u32);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_send_coex_multi_config(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coex_multi_config) -> u32 {
    let mut coex_ops: *mut wlan_lmac_if_coex_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coex_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev\0".as_ptr()) as *const u8), ((b"tgt_send_coex_multi_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"tgt_send_coex_multi_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pdev\0".as_ptr()) as *const u8), ((b"tgt_send_coex_multi_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    coex_ops = wlan_psoc_get_coex_txops(psoc);
    if ((!(coex_ops).is_null()) && (((*(coex_ops)).coex_multi_config_send).is_some())) {
        return (((*(coex_ops)).coex_multi_config_send).unwrap_unchecked())(pdev, param);
    }
    return (0 as u32);
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_get_coex_multi_config_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut coex_ops: *mut wlan_lmac_if_coex_tx_ops = wlan_psoc_get_coex_txops(psoc);
    if ((!(coex_ops).is_null()) && (((*(coex_ops)).coex_get_multi_config_support).is_some())) {
        return (((*(coex_ops)).coex_get_multi_config_support).unwrap_unchecked())(psoc);
    }
    return ((0 as i32)) != 0;
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_send_dbam_config(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coex_dbam_config_params) -> u32 {
    let mut dbam_tx_ops: *mut wlan_lmac_if_dbam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dbam_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"tgt_send_dbam_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    dbam_tx_ops = wlan_psoc_get_dbam_tx_ops(psoc);
    if ((!(dbam_tx_ops).is_null()) && (((*(dbam_tx_ops)).set_dbam_config).is_some())) {
        return (((*(dbam_tx_ops)).set_dbam_config).unwrap_unchecked())(psoc, param);
    }
    return (0 as u32);
}

