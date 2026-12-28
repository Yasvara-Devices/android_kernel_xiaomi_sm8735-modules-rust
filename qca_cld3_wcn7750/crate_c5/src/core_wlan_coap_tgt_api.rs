// ===========================================================================
// LAYER 1: Module Core Logic — wlan_coap_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/coap/dispatcher/src/wlan_coap_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[inline(always)]
unsafe extern "C" fn wlan_psoc_get_coap_txops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_coap_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_get_coap_txops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).coap_ops)) as *mut wlan_lmac_if_coap_tx_ops);
}

// source line 41
#[inline(always)]
unsafe extern "C" fn wlan_vdev_get_coap_txops(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_lmac_if_coap_tx_ops {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"wlan_vdev_get_coap_txops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    }
    return wlan_psoc_get_coap_txops(psoc);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_coap_attach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut coap_tx_ops: *mut wlan_lmac_if_coap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_coap_attach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    coap_tx_ops = wlan_psoc_get_coap_txops(psoc);
    if (!(!(coap_tx_ops).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"tgt_coap_attach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(coap_tx_ops)).attach).is_some())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attach function is null!\0".as_ptr()) as *const u8), ((b"tgt_coap_attach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(coap_tx_ops)).attach).unwrap_unchecked())(psoc);
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_coap_detach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut coap_tx_ops: *mut wlan_lmac_if_coap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_coap_detach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    coap_tx_ops = wlan_psoc_get_coap_txops(psoc);
    if (!(!(coap_tx_ops).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"tgt_coap_detach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(coap_tx_ops)).detach).is_some())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: coap_detach function is null!\0".as_ptr()) as *const u8), ((b"tgt_coap_detach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(coap_tx_ops)).detach).unwrap_unchecked())(psoc);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_send_coap_offload_reply_enable(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coap_offload_reply_param) -> u32 {
    let mut coap_ops: *mut wlan_lmac_if_coap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev\0".as_ptr()) as *const u8), ((b"tgt_send_coap_offload_reply_enable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    coap_ops = wlan_vdev_get_coap_txops(vdev);
    if ((!(coap_ops).is_null()) && (((*(coap_ops)).offload_reply_enable).is_some())) {
        return (((*(coap_ops)).offload_reply_enable).unwrap_unchecked())(vdev, param);
    }
    return (0 as u32);
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_send_coap_offload_reply_disable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> u32 {
    let mut coap_ops: *mut wlan_lmac_if_coap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev\0".as_ptr()) as *const u8), ((b"tgt_send_coap_offload_reply_disable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    coap_ops = wlan_vdev_get_coap_txops(vdev);
    if ((!(coap_ops).is_null()) && (((*(coap_ops)).offload_reply_disable).is_some())) {
        return (((*(coap_ops)).offload_reply_disable).unwrap_unchecked())(vdev, req_id);
    }
    return (0 as u32);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_send_coap_offload_periodic_tx_enable(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coap_offload_periodic_tx_param) -> u32 {
    let mut coap_ops: *mut wlan_lmac_if_coap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev\0".as_ptr()) as *const u8), ((b"tgt_send_coap_offload_periodic_tx_enable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    coap_ops = wlan_vdev_get_coap_txops(vdev);
    if ((!(coap_ops).is_null()) && (((*(coap_ops)).offload_periodic_tx_enable).is_some())) {
        return (((*(coap_ops)).offload_periodic_tx_enable).unwrap_unchecked())(vdev, param);
    }
    return (0 as u32);
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_send_coap_offload_periodic_tx_disable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> u32 {
    let mut coap_ops: *mut wlan_lmac_if_coap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev\0".as_ptr()) as *const u8), ((b"tgt_send_coap_offload_periodic_tx_disable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    coap_ops = wlan_vdev_get_coap_txops(vdev);
    if ((!(coap_ops).is_null()) && (((*(coap_ops)).offload_periodic_tx_disable).is_some())) {
        return (((*(coap_ops)).offload_periodic_tx_disable).unwrap_unchecked())(vdev, req_id);
    }
    return (0 as u32);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_send_coap_offload_cache_get(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> u32 {
    let mut coap_ops: *mut wlan_lmac_if_coap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev\0".as_ptr()) as *const u8), ((b"tgt_send_coap_offload_cache_get\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    coap_ops = wlan_vdev_get_coap_txops(vdev);
    if ((!(coap_ops).is_null()) && (((*(coap_ops)).offload_cache_get).is_some())) {
        return (((*(coap_ops)).offload_cache_get).unwrap_unchecked())(vdev, req_id);
    }
    return (0 as u32);
}

