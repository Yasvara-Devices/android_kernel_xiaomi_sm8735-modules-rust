// ===========================================================================
// LAYER 1: Module Core Logic — wlan_coap_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/coap/core/src/wlan_coap_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coap_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return tgt_coap_attach(psoc);
}

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coap_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return tgt_coap_detach(psoc);
}

// source line 36
unsafe extern "C" fn wlan_coap_vdev_obj_create_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut coap_priv: *mut wlan_coap_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_coap_comp_priv);
    let mut status: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    coap_priv = ((__qdf_mem_malloc((24u64), ((b"wlan_coap_vdev_obj_create_handler\0".as_ptr()) as *const u8), (((44 as i32)) as u32))) as *mut wlan_coap_comp_priv);
    if (!(!(coap_priv).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_component_obj_attach(vdev, (((48 as i32)) as u32), ((coap_priv) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((coap_priv) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 59
unsafe extern "C" fn wlan_coap_vdev_obj_destroy_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut coap_priv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev NULL\0".as_ptr()) as *const u8), ((b"wlan_coap_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coap_priv = ((wlan_get_vdev_coap_obj(vdev)) as *mut core::ffi::c_void);
    if (!(!(coap_priv).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: coap_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_coap_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_vdev_component_obj_detach(vdev, (((48 as i32)) as u32), coap_priv);
    __qdf_mem_free(coap_priv);
    return (0 as u32);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coap_init() -> u32 {
    let mut status: u32 = (0 as u32);
    status = wlan_objmgr_register_vdev_create_handler((((48 as i32)) as u32), Some(wlan_coap_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        return status;
    }
    status = wlan_objmgr_register_vdev_destroy_handler((((48 as i32)) as u32), Some(wlan_coap_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) == (status)) {
        return status;
    }
    wlan_objmgr_unregister_vdev_create_handler((((48 as i32)) as u32), Some(wlan_coap_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coap_deinit() -> u32 {
    wlan_objmgr_unregister_vdev_create_handler((((48 as i32)) as u32), Some(wlan_coap_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wlan_objmgr_unregister_vdev_destroy_handler((((48 as i32)) as u32), Some(wlan_coap_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coap_offload_reply_enable(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut coap_offload_reply_param) -> u32 {
    return tgt_send_coap_offload_reply_enable(vdev, params);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coap_offload_reply_disable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32, mut cbk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut coap_buf_info)>, mut context: *mut core::ffi::c_void) -> u32 {
    let mut coap_priv: *mut wlan_coap_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_coap_comp_priv);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev NULL\0".as_ptr()) as *const u8), ((b"wlan_coap_offload_reply_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coap_priv = wlan_get_vdev_coap_obj(vdev);
    (*(coap_priv)).req_id = req_id;
    (*(coap_priv)).cache_get_context = context;
    (*(coap_priv)).cache_get_cbk = cbk;
    return tgt_send_coap_offload_reply_disable(vdev, req_id);
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coap_offload_periodic_tx_enable(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut coap_offload_periodic_tx_param) -> u32 {
    return tgt_send_coap_offload_periodic_tx_enable(vdev, params);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coap_offload_periodic_tx_disable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> u32 {
    return tgt_send_coap_offload_periodic_tx_disable(vdev, req_id);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coap_offload_cache_get(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32, mut cbk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut coap_buf_info)>, mut context: *mut core::ffi::c_void) -> u32 {
    let mut coap_priv: *mut wlan_coap_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_coap_comp_priv);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev NULL\0".as_ptr()) as *const u8), ((b"wlan_coap_offload_cache_get\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coap_priv = wlan_get_vdev_coap_obj(vdev);
    (*(coap_priv)).req_id = req_id;
    (*(coap_priv)).cache_get_context = context;
    (*(coap_priv)).cache_get_cbk = cbk;
    return tgt_send_coap_offload_cache_get(vdev, req_id);
}

