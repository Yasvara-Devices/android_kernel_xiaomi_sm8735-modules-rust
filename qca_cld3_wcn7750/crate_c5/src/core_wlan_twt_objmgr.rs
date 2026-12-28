// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_objmgr
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/core/src/wlan_twt_objmgr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_psoc_obj_create_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = ((__qdf_mem_malloc((80u64), ((b"wlan_twt_psoc_obj_create_handler\0".as_ptr()) as *const u8), (((34 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    ((*(twt_psoc_obj)).enable_context).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(twt_psoc_obj)).disable_context).context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(twt_psoc_obj)).twt_pmo_disabled = (0 as u32);
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((44 as i32)) as u32), ((twt_psoc_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((twt_psoc_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach twt psoc priv object\0".as_ptr()) as *const u8), ((b"wlan_twt_psoc_obj_create_handler\0".as_ptr()) as *const u8));
        return status;
    }
    qdf_atomic_init((((&raw mut (*(twt_psoc_obj)).twt_requestor_enable_pending)) as *mut atomic_t));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"twt psoc priv obj attach successful\0".as_ptr()) as *const u8));
    return status;
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_psoc_obj_destroy_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc_obj).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get twt obj in psoc\0".as_ptr()) as *const u8), ((b"wlan_twt_psoc_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((44 as i32)) as u32), ((twt_psoc_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach twt psoc priv object\0".as_ptr()) as *const u8), ((b"wlan_twt_psoc_obj_destroy_handler\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((twt_psoc_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_vdev_obj_create_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut twt_vdev_obj: *mut twt_vdev_priv_obj = ((__qdf_mem_malloc((20u64), ((b"wlan_twt_vdev_obj_create_handler\0".as_ptr()) as *const u8), (((89 as i32)) as u32))) as *mut twt_vdev_priv_obj);
    if (!(!(twt_vdev_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(twt_vdev_obj)).twt_wait_for_notify = ((0 as i32)) != 0;
    status = wlan_objmgr_vdev_component_obj_attach(vdev, (((44 as i32)) as u32), ((twt_vdev_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((twt_vdev_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach twt vdev priv object\0".as_ptr()) as *const u8), ((b"wlan_twt_vdev_obj_create_handler\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_trace_noop((((150 as i32)) as u32), ((b"twt vdev priv obj attach successful\0".as_ptr()) as *const u8));
    status = mlme_twt_vdev_create_notification(vdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev create notification failed\0".as_ptr()) as *const u8), ((b"wlan_twt_vdev_obj_create_handler\0".as_ptr()) as *const u8));
        return status;
    }
    return status;
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_vdev_obj_destroy_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut twt_vdev_obj: *mut twt_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_vdev_priv_obj);
    status = mlme_twt_vdev_destroy_notification(vdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev destroy notification failed\0".as_ptr()) as *const u8), ((b"wlan_twt_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return status;
    }
    twt_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((44 as i32)) as u32))) as *mut twt_vdev_priv_obj);
    if (!(!(twt_vdev_obj).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get twt obj in vdev\0".as_ptr()) as *const u8), ((b"wlan_twt_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((44 as i32)) as u32), ((twt_vdev_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach twt vdev priv object\0".as_ptr()) as *const u8), ((b"wlan_twt_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((twt_vdev_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_peer_obj_create_handler(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut twt_peer_obj: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_peer_obj_create_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_peer_obj = ((__qdf_mem_malloc((72u64), ((b"wlan_twt_peer_obj_create_handler\0".as_ptr()) as *const u8), (((160 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(twt_peer_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    twt_lock_create((((&raw mut (*(twt_peer_obj)).twt_peer_lock)) as *mut qdf_lock_s));
    status = wlan_objmgr_peer_component_obj_attach(peer, (((44 as i32)) as u32), ((twt_peer_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        twt_lock_destroy((((&raw mut (*(twt_peer_obj)).twt_peer_lock)) as *mut qdf_lock_s));
        __qdf_mem_free(((twt_peer_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer twt object attach failed\0".as_ptr()) as *const u8), ((b"wlan_twt_peer_obj_create_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((150 as i32)) as u32), ((b"twt peer priv obj attach successful\0".as_ptr()) as *const u8));
    return status;
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_peer_obj_destroy_handler(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut twt_peer_obj: *mut twt_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_peer_priv_obj);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    twt_peer_obj = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((44 as i32)) as u32))) as *mut twt_peer_priv_obj);
    if (!(!(twt_peer_obj).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt_peer_obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    twt_lock_destroy((((&raw mut (*(twt_peer_obj)).twt_peer_lock)) as *mut qdf_lock_s));
    status = wlan_objmgr_peer_component_obj_detach(peer, (((44 as i32)) as u32), ((twt_peer_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to detach twt peer priv object\0".as_ptr()) as *const u8), ((b"wlan_twt_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((twt_peer_obj) as *mut core::ffi::c_void));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"peer twt object detached\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_psoc_set_pmo_disable(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_psoc_set_pmo_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(twt_psoc_obj)).twt_pmo_disabled)) as *mut u32; let __old = *__lp; let __nv = (__old | (reason)); *__lp = __nv; __nv };
    __qdf_trace_noop((((150 as i32)) as u32), ((b"Psoc twt_disabled %x\0".as_ptr()) as *const u8), (*(twt_psoc_obj)).twt_pmo_disabled);
    return (0 as u32);
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_psoc_set_pmo_enable(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_psoc_set_pmo_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(twt_psoc_obj)).twt_pmo_disabled)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(reason)))); *__lp = __nv; __nv };
    __qdf_trace_noop((((150 as i32)) as u32), ((b"Psoc twt_disabled %x\0".as_ptr()) as *const u8), (*(twt_psoc_obj)).twt_pmo_disabled);
    return (0 as u32);
}

