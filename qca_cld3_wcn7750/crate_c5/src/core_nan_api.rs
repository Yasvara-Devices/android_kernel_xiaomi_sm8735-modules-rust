// ===========================================================================
// LAYER 1: Module Core Logic — nan_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/nan/core/src/nan_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
unsafe extern "C" fn nan_psoc_obj_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut nan_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    '__lbl_nan_psoc_notif_failed: {
        status = (0 as u32);
        __qdf_trace_noop((((83 as i32)) as u32), ((b"nan_psoc_create_notif called\0".as_ptr()) as *const u8));
        nan_obj = ((__qdf_mem_malloc((376u64), ((b"nan_psoc_obj_created_notification\0".as_ptr()) as *const u8), (((43 as i32)) as u32))) as *mut nan_psoc_priv_obj);
        if (!(!(nan_obj).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_spinlock_create((((&raw mut (*(nan_obj)).lock)) as *mut qdf_spinlock), ((b"nan_psoc_obj_created_notification\0".as_ptr()) as *const u8), (47 as i32));
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((15 as i32)) as u32), ((nan_obj) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: obj attach with psoc failed\0".as_ptr()) as *const u8), ((b"nan_psoc_obj_created_notification\0".as_ptr()) as *const u8));
            break '__lbl_nan_psoc_notif_failed;
        }
        target_if_nan_register_tx_ops((((&raw mut (*(nan_obj)).tx_ops)) as *mut wlan_nan_tx_ops));
        target_if_nan_register_rx_ops((((&raw mut (*(nan_obj)).rx_ops)) as *mut wlan_nan_rx_ops));
        return (0 as u32);
    } // label: nan_psoc_notif_failed
    qdf_spinlock_destroy((((&raw mut (*(nan_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((nan_obj) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 68
unsafe extern "C" fn nan_psoc_obj_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    __qdf_trace_noop((((83 as i32)) as u32), ((b"nan_psoc_delete_notif called\0".as_ptr()) as *const u8));
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((15 as i32)) as u32), ((nan_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_obj detach failed\0".as_ptr()) as *const u8), ((b"nan_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((83 as i32)) as u32), ((b"nan_obj deleted with status %d\0".as_ptr()) as *const u8), status);
    qdf_spinlock_destroy((((&raw mut (*(nan_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((nan_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 103
unsafe extern "C" fn nan_vdev_obj_created_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut nan_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_nan_vdev_notif_failed: {
        status = (0 as u32);
        __qdf_trace_noop((((83 as i32)) as u32), ((b"nan_vdev_create_notif called\0".as_ptr()) as *const u8));
        if ucfg_is_nan_vdev(vdev) {
            psoc = wlan_vdev_get_psoc(vdev);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"nan_vdev_obj_created_notification\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            target_if_nan_set_vdev_feature_config(psoc, wlan_vdev_get_id(vdev));
        }
        if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((((11 as i32)) as u32)))) && (((wlan_vdev_mlme_get_opmode(vdev)) != ((((16 as i32)) as u32))))) {
            __qdf_trace_noop((((83 as i32)) as u32), ((b"not a ndi vdev. do nothing\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        nan_obj = ((__qdf_mem_malloc((144u64), ((b"nan_vdev_obj_created_notification\0".as_ptr()) as *const u8), (((127 as i32)) as u32))) as *mut nan_vdev_priv_obj);
        if (!(!(nan_obj).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_spinlock_create((((&raw mut (*(nan_obj)).lock)) as *mut qdf_spinlock), ((b"nan_vdev_obj_created_notification\0".as_ptr()) as *const u8), (131 as i32));
        status = wlan_objmgr_vdev_component_obj_attach(vdev, (((15 as i32)) as u32), ((nan_obj) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: obj attach with vdev failed\0".as_ptr()) as *const u8), ((b"nan_vdev_obj_created_notification\0".as_ptr()) as *const u8));
            break '__lbl_nan_vdev_notif_failed;
        }
        return (0 as u32);
    } // label: nan_vdev_notif_failed
    qdf_spinlock_destroy((((&raw mut (*(nan_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((nan_obj) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 159
unsafe extern "C" fn nan_vdev_obj_destroyed_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut nan_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut status: u32 = (0 as u32);
    __qdf_trace_noop((((83 as i32)) as u32), ((b"nan_vdev_delete_notif called\0".as_ptr()) as *const u8));
    if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((((11 as i32)) as u32)))) && (((wlan_vdev_mlme_get_opmode(vdev)) != ((((16 as i32)) as u32))))) {
        __qdf_trace_noop((((83 as i32)) as u32), ((b"not a ndi vdev. do nothing\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    nan_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_vdev_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((15 as i32)) as u32), ((nan_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_obj detach failed\0".as_ptr()) as *const u8), ((b"nan_vdev_obj_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((83 as i32)) as u32), ((b"nan_obj deleted with status %d\0".as_ptr()) as *const u8), status);
    qdf_spinlock_destroy((((&raw mut (*(nan_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((nan_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 202
unsafe extern "C" fn nan_peer_obj_created_notification(mut peer: *mut wlan_objmgr_peer, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut nan_peer_obj: *mut nan_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_peer_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_nan_peer_notif_failed: {
        status = (0 as u32);
        nan_peer_obj = ((__qdf_mem_malloc((48u64), ((b"nan_peer_obj_created_notification\0".as_ptr()) as *const u8), (((208 as i32)) as u32))) as *mut nan_peer_priv_obj);
        if (!(!(nan_peer_obj).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_spinlock_create((((&raw mut (*(nan_peer_obj)).lock)) as *mut qdf_spinlock), ((b"nan_peer_obj_created_notification\0".as_ptr()) as *const u8), (212 as i32));
        status = wlan_objmgr_peer_component_obj_attach(peer, (((15 as i32)) as u32), ((nan_peer_obj) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((83 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: obj attach with peer failed\0".as_ptr()) as *const u8), ((b"nan_peer_obj_created_notification\0".as_ptr()) as *const u8));
            break '__lbl_nan_peer_notif_failed;
        }
        return (0 as u32);
    } // label: nan_peer_notif_failed
    qdf_spinlock_destroy((((&raw mut (*(nan_peer_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((nan_peer_obj) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 240
unsafe extern "C" fn nan_peer_obj_destroyed_notification(mut peer: *mut wlan_objmgr_peer, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut nan_peer_obj: *mut nan_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_peer_priv_obj);
    let mut status: u32 = (0 as u32);
    nan_peer_obj = nan_get_peer_priv_obj(peer);
    if (!(!(nan_peer_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_peer_obj is NULL\0".as_ptr()) as *const u8), ((b"nan_peer_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    status = wlan_objmgr_peer_component_obj_detach(peer, (((15 as i32)) as u32), ((nan_peer_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_peer_obj detach failed\0".as_ptr()) as *const u8), ((b"nan_peer_obj_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((83 as i32)) as u32), ((b"nan_peer_obj deleted with status %d\0".as_ptr()) as *const u8), status);
    qdf_spinlock_destroy((((&raw mut (*(nan_peer_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((nan_peer_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_err_psoc_destroy_reg: {
        '__lbl_err_vdev_create_reg: {
            '__lbl_err_vdev_destroy_reg: {
                '__lbl_err_peer_create_reg: {
                    status = wlan_objmgr_register_psoc_create_handler((((15 as i32)) as u32), Some(nan_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_register_psoc_create_handler failed\0".as_ptr()) as *const u8), ((b"nan_init\0".as_ptr()) as *const u8));
                        return status;
                    }
                    status = wlan_objmgr_register_psoc_destroy_handler((((15 as i32)) as u32), Some(nan_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_register_psoc_destroy_handler failed\0".as_ptr()) as *const u8), ((b"nan_init\0".as_ptr()) as *const u8));
                        break '__lbl_err_psoc_destroy_reg;
                    }
                    status = wlan_objmgr_register_vdev_create_handler((((15 as i32)) as u32), Some(nan_vdev_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_register_psoc_create_handler failed\0".as_ptr()) as *const u8), ((b"nan_init\0".as_ptr()) as *const u8));
                        break '__lbl_err_vdev_create_reg;
                    }
                    status = wlan_objmgr_register_vdev_destroy_handler((((15 as i32)) as u32), Some(nan_vdev_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_register_psoc_destroy_handler failed\0".as_ptr()) as *const u8), ((b"nan_init\0".as_ptr()) as *const u8));
                        break '__lbl_err_vdev_destroy_reg;
                    }
                    status = wlan_objmgr_register_peer_create_handler((((15 as i32)) as u32), Some(nan_peer_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_register_peer_create_handler failed\0".as_ptr()) as *const u8), ((b"nan_init\0".as_ptr()) as *const u8));
                        break '__lbl_err_peer_create_reg;
                    }
                    status = wlan_objmgr_register_peer_destroy_handler((((15 as i32)) as u32), Some(nan_peer_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_register_peer_destroy_handler failed\0".as_ptr()) as *const u8), ((b"nan_init\0".as_ptr()) as *const u8));
                    } else {
                        return (0 as u32);
                    }
                    wlan_objmgr_unregister_peer_create_handler((((15 as i32)) as u32), Some(nan_peer_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: err_peer_create_reg
                wlan_objmgr_unregister_vdev_destroy_handler((((15 as i32)) as u32), Some(nan_vdev_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: err_vdev_destroy_reg
            wlan_objmgr_unregister_vdev_create_handler((((15 as i32)) as u32), Some(nan_vdev_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: err_vdev_create_reg
        wlan_objmgr_unregister_psoc_destroy_handler((((15 as i32)) as u32), Some(nan_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: err_psoc_destroy_reg
    wlan_objmgr_unregister_psoc_create_handler((((15 as i32)) as u32), Some(nan_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_deinit() -> u32 {
    let mut ret: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    status = wlan_objmgr_unregister_psoc_create_handler((((15 as i32)) as u32), Some(nan_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_unregister_psoc_create_handler failed\0".as_ptr()) as *const u8), ((b"nan_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((15 as i32)) as u32), Some(nan_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_deregister_psoc_destroy_handler failed\0".as_ptr()) as *const u8), ((b"nan_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_vdev_create_handler((((15 as i32)) as u32), Some(nan_vdev_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_unregister_psoc_create_handler failed\0".as_ptr()) as *const u8), ((b"nan_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_vdev_destroy_handler((((15 as i32)) as u32), Some(nan_vdev_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_deregister_psoc_destroy_handler failed\0".as_ptr()) as *const u8), ((b"nan_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_peer_create_handler((((15 as i32)) as u32), Some(nan_peer_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_unregister_peer_create_handler failed\0".as_ptr()) as *const u8), ((b"nan_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_peer_destroy_handler((((15 as i32)) as u32), Some(nan_peer_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_deregister_peer_destroy_handler failed\0".as_ptr()) as *const u8), ((b"nan_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    return ret;
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = target_if_nan_register_events(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_if_nan_register_events failed\0".as_ptr()) as *const u8), ((b"nan_psoc_enable\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = target_if_nan_deregister_events(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_if_nan_deregister_events failed\0".as_ptr()) as *const u8), ((b"nan_psoc_disable\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 439
unsafe extern "C" fn wlan_is_nan_allowed_on_6ghz_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut status: u32 = 0 as u32;
    let mut chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut len_6g: u32 = 0 as u32;
    let mut i: u16 = 0 as u16;
    let mut ret: bool = false;
    '__lbl_end: {
        len_6g = (((2160 as u64)) as u32);
        ret = ((0 as i32)) != 0;
        chan_list = ((__qdf_mem_malloc(((len_6g) as u64), ((b"wlan_is_nan_allowed_on_6ghz_freq\0".as_ptr()) as *const u8), (((448 as i32)) as u32))) as *mut regulatory_channel);
        if (!(!(chan_list).is_null())) {
            return ret;
        }
        status = wlan_reg_get_6g_ap_master_chan_list(pdev, (((2 as i32)) as u32), chan_list);
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((60 as i32)))) { break '__kf_loop_1; }
                if ((((freq) == (((*(chan_list).wrapping_offset((i) as isize))).center_freq))) && (((((*(chan_list).wrapping_offset((i) as isize))).state) == ((((3 as i32)) as u32))))) {
                    ret = ((1 as i32)) != 0;
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    __qdf_mem_free(((chan_list) as *mut core::ffi::c_void));
    return ret;
    false
}

// source line 469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_nan_allowed_on_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut nan_allowed: bool = ((1 as i32)) != 0;
    if wlan_reg_is_6ghz_chan_freq(((freq) as u16)) {
        nan_allowed = wlan_is_nan_allowed_on_6ghz_freq(pdev, freq);
        return nan_allowed;
    }
    if wlan_reg_is_etsi_srd_chan_for_freq(pdev, freq) {
        wlan_mlme_get_srd_master_mode_for_vdev(wlan_pdev_get_psoc(pdev), (((16 as i32)) as u32), (((&raw mut (nan_allowed))) as *mut bool));
    }
    if wlan_reg_is_freq_indoor(pdev, freq) {
        wlan_mlme_get_indoor_support_for_nan(wlan_pdev_get_psoc(pdev), (((&raw mut (nan_allowed))) as *mut bool));
    } else {
        if (((((wlan_reg_is_dfs_for_freq(pdev, freq)) as i32)) != 0) || ((((wlan_reg_is_passive_for_freq(pdev, freq)) as i32)) != 0)) {
            nan_allowed = ((0 as i32)) != 0;
        }
    }
    return nan_allowed;
}

// source line 501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_mlo_sta_nan_ndi_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_nan_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_nan_obj is null\0".as_ptr()) as *const u8), ((b"wlan_is_mlo_sta_nan_ndi_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_tgt_caps::__bf_get_mlo_sta_nan_ndi_allowed((((&raw mut (*(psoc_nan_obj)).nan_caps)) as *const nan_tgt_caps))) != 0;
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_is_sta_sap_nan_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"wlan_nan_is_sta_sap_nan_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((if ((((nan_cfg_params::__bf_get_support_sta_sap_ndp((((&raw mut (*(psoc_priv)).cfg_param)) as *const nan_cfg_params))) as i32)) < (((nan_tgt_caps::__bf_get_sta_sap_ndp_support((((&raw mut (*(psoc_priv)).nan_caps)) as *const nan_tgt_caps))) as i32))) { ((nan_cfg_params::__bf_get_support_sta_sap_ndp((((&raw mut (*(psoc_priv)).cfg_param)) as *const nan_cfg_params))) as i32) } else { ((nan_tgt_caps::__bf_get_sta_sap_ndp_support((((&raw mut (*(psoc_priv)).nan_caps)) as *const nan_tgt_caps))) as i32) })) != 0;
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_nan_sap_override_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut chan_freq: u32) -> u32 {
    let mut nan_freq_2g: u32 = (0 as u32);
    let mut sta_freq: u32 = (0 as u32);
    if policy_mgr_is_vdev_ll_lt_sap(psoc, vdev_id) {
        return chan_freq;
    }
    nan_freq_2g = policy_mgr_mode_specific_get_channel(psoc, (((5 as i32)) as u32));
    if (((((policy_mgr_is_non_ml_sta_present(psoc)) as i32)) != 0) && ((!(policy_mgr_is_mlo_sta_present(psoc))))) {
        sta_freq = policy_mgr_mode_specific_get_channel(psoc, (0 as u32));
        if wlan_reg_is_24ghz_ch_freq(sta_freq) {
            nan_freq_2g = sta_freq;
        }
    }
    if (!((nan_freq_2g) != 0)) {
        return chan_freq;
    }
    return nan_freq_2g;
}

// source line 562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_cstats_log_nan_enable_resp_evt(mut nan_event: *mut nan_event_params) {
    let mut stat: cstats_nan_disc_enable_resp = { let mut __init: cstats_nan_disc_enable_resp = core::mem::zeroed();
__init };
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(nan_event)).psoc, (*(nan_event)).vdev_id, (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev!\0".as_ptr()) as *const u8), ((b"nan_cstats_log_nan_enable_resp_evt\0".as_ptr()) as *const u8));
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((30 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((21 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).is_enable_success)) as *mut u8, (((*(nan_event)).is_nan_enable_success) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).mac_id)) as *mut u8, (*(nan_event)).mac_id);
    core::ptr::write_unaligned(((&raw mut (stat).disc_state)) as *mut u8, ((nan_get_discovery_state((*(nan_event)).psoc)) as u8));
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_disc_enable_resp)) as *mut core::ffi::c_void), (((25u64)) as u32));
}

// source line 594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nan_cstats_log_nan_disable_resp_evt(mut vdev_id: u8, mut psoc: *mut wlan_objmgr_psoc) {
    let mut stat: cstats_nan_disc_disable_resp = { let mut __init: cstats_nan_disc_disable_resp = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((32 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((19 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, (((16 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, vdev_id);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).disc_state)) as *mut u8, ((nan_get_discovery_state(psoc)) as u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_disc_disable_resp)) as *mut core::ffi::c_void), (((23u64)) as u32));
}

