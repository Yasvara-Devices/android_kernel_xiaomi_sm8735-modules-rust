// ===========================================================================
// LAYER 1: Module Core Logic — wifi_pos_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/src/wifi_pos_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_wifi_pos_rx_ops {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wifi_pos_get_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    }
    rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_get_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    }
    return (((&raw mut (*(rx_ops)).wifi_pos_rx_ops)) as *mut wlan_lmac_if_wifi_pos_rx_ops);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_legacy_ops() -> *mut wifi_pos_legacy_ops {
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_obj).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_legacy_ops);
    }
    return (*(wifi_pos_obj)).legacy_ops;
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_legacy_ops(mut psoc: *mut wlan_objmgr_psoc, mut legacy_ops: *mut wifi_pos_legacy_ops) -> u32 {
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(wifi_pos_obj)).legacy_ops = legacy_ops;
    return (0 as u32);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_tx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_wifi_pos_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wifi_pos_get_tx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_tx_ops);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_get_tx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).wifi_pos_tx_ops)) as *mut wlan_lmac_if_wifi_pos_tx_ops);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_psoc_destroy_handler: {
        '__lbl_fail_vdev_create_handler: {
            '__lbl_fail_vdev_destroy_handler: {
                '__lbl_fail_peer_create_handler: {
                    '__lbl_fail_peer_destroy_handler: {
                        wifi_pos_lock_init();
                        status = wlan_objmgr_register_psoc_create_handler((((9 as i32)) as u32), Some(wifi_pos_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_psoc_create_handler failed, status: %d\0".as_ptr()) as *const u8), ((b"wifi_pos_init\0".as_ptr()) as *const u8), status);
                            return status;
                        }
                        status = wlan_objmgr_register_psoc_destroy_handler((((9 as i32)) as u32), Some(wifi_pos_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_psoc_destroy_handler failed, status: %d\0".as_ptr()) as *const u8), ((b"wifi_pos_init\0".as_ptr()) as *const u8), status);
                            break '__lbl_fail_psoc_destroy_handler;
                        }
                        status = wlan_objmgr_register_vdev_create_handler((((9 as i32)) as u32), Some(wifi_pos_vdev_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_vdev_create_handler failed, status: %d\0".as_ptr()) as *const u8), ((b"wifi_pos_init\0".as_ptr()) as *const u8), status);
                            break '__lbl_fail_vdev_create_handler;
                        }
                        status = wlan_objmgr_register_vdev_destroy_handler((((9 as i32)) as u32), Some(wifi_pos_vdev_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_vdev_destroy_handler failed, status: %d\0".as_ptr()) as *const u8), ((b"wifi_pos_init\0".as_ptr()) as *const u8), status);
                            break '__lbl_fail_vdev_destroy_handler;
                        }
                        status = wlan_objmgr_register_peer_create_handler((((9 as i32)) as u32), Some(wifi_pos_peer_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer create register notification failed\0".as_ptr()) as *const u8), ((b"wifi_pos_init\0".as_ptr()) as *const u8));
                            break '__lbl_fail_peer_create_handler;
                        }
                        status = wlan_objmgr_register_peer_destroy_handler((((9 as i32)) as u32), Some(wifi_pos_peer_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer destroy register notification failed\0".as_ptr()) as *const u8), ((b"wifi_pos_init\0".as_ptr()) as *const u8));
                            break '__lbl_fail_peer_destroy_handler;
                        }
                        return status;
                    } // label: fail_peer_destroy_handler
                    wlan_objmgr_unregister_peer_create_handler((((9 as i32)) as u32), Some(wifi_pos_peer_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: fail_peer_create_handler
                wlan_objmgr_unregister_vdev_destroy_handler((((9 as i32)) as u32), Some(wifi_pos_vdev_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: fail_vdev_destroy_handler
            wlan_objmgr_unregister_vdev_create_handler((((9 as i32)) as u32), Some(wifi_pos_vdev_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: fail_vdev_create_handler
        wlan_objmgr_unregister_psoc_destroy_handler((((9 as i32)) as u32), Some(wifi_pos_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: fail_psoc_destroy_handler
    wlan_objmgr_unregister_psoc_create_handler((((9 as i32)) as u32), Some(wifi_pos_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_deinit() -> u32 {
    let mut status: u32 = wlan_objmgr_unregister_peer_destroy_handler((((9 as i32)) as u32), Some(wifi_pos_peer_object_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister peer destroy handle\0".as_ptr()) as *const u8), ((b"wifi_pos_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_peer_create_handler((((9 as i32)) as u32), Some(wifi_pos_peer_object_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister peer create handle\0".as_ptr()) as *const u8), ((b"wifi_pos_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_vdev_destroy_handler((((9 as i32)) as u32), Some(wifi_pos_vdev_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unregister_vdev_destroy_handler failed, status: %d\0".as_ptr()) as *const u8), ((b"wifi_pos_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_vdev_create_handler((((9 as i32)) as u32), Some(wifi_pos_vdev_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unregister_vdev_create_handler failed, status: %d\0".as_ptr()) as *const u8), ((b"wifi_pos_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((9 as i32)) as u32), Some(wifi_pos_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unregister_psoc_create_handler failed, status: %d\0".as_ptr()) as *const u8), ((b"wifi_pos_deinit\0".as_ptr()) as *const u8), status);
        return status;
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((9 as i32)) as u32), Some(wifi_pos_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unregister_psoc_destroy_handler failed, status: %d\0".as_ptr()) as *const u8), ((b"wifi_pos_deinit\0".as_ptr()) as *const u8), status);
    }
    wifi_pos_lock_deinit();
    return (0 as u32);
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_wifi_pos_tx_ops = wifi_pos_get_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null\0".as_ptr()) as *const u8), ((b"wifi_pos_psoc_enable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = (((*(tx_ops)).wifi_pos_register_events).unwrap_unchecked())(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_if_wifi_pos_register_events failed\0".as_ptr()) as *const u8), ((b"wifi_pos_psoc_enable\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_wifi_pos_tx_ops = wifi_pos_get_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null\0".as_ptr()) as *const u8), ((b"wifi_pos_psoc_disable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = (((*(tx_ops)).wifi_pos_deregister_events).unwrap_unchecked())(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_if_wifi_pos_deregister_events failed\0".as_ptr()) as *const u8), ((b"wifi_pos_psoc_disable\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_peer_private_object(mut peer: *mut wlan_objmgr_peer) -> *mut wlan_wifi_pos_peer_priv_obj {
    let mut peer_priv: *mut wlan_wifi_pos_peer_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_wifi_pos_peer_priv_obj);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL\0".as_ptr()) as *const u8), ((b"wifi_pos_get_peer_private_object\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_wifi_pos_peer_priv_obj);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((9 as i32)) as u32))) as *mut wlan_wifi_pos_peer_priv_obj);
    return peer_priv;
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_oem_target_type(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_oem_target_type\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_oem_target_type\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).oem_target_type = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_oem_fw_version(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_oem_fw_version\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_oem_fw_version\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).oem_fw_version = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_drv_ver_major(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_drv_ver_major\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_drv_ver_major\0".as_ptr()) as *const u8));
    core::ptr::write_unaligned(((&raw mut ((*(wifi_pos_psoc)).driver_version).major)) as *mut u8, val);
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_drv_ver_minor(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_drv_ver_minor\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_drv_ver_minor\0".as_ptr()) as *const u8));
    core::ptr::write_unaligned(((&raw mut ((*(wifi_pos_psoc)).driver_version).minor)) as *mut u8, val);
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_drv_ver_patch(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_drv_ver_patch\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_drv_ver_patch\0".as_ptr()) as *const u8));
    core::ptr::write_unaligned(((&raw mut ((*(wifi_pos_psoc)).driver_version).patch)) as *mut u8, val);
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_drv_ver_build(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_drv_ver_build\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_drv_ver_build\0".as_ptr()) as *const u8));
    core::ptr::write_unaligned(((&raw mut ((*(wifi_pos_psoc)).driver_version).build)) as *mut u8, val);
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_dwell_time_min(mut psoc: *mut wlan_objmgr_psoc, mut val: u16) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_dwell_time_min\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_dwell_time_min\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).allowed_dwell_time_min = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_dwell_time_max(mut psoc: *mut wlan_objmgr_psoc, mut val: u16) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_dwell_time_max\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_dwell_time_max\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).allowed_dwell_time_max = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_current_dwell_time_max(mut psoc: *mut wlan_objmgr_psoc, mut val: u16) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_current_dwell_time_max\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_current_dwell_time_max\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).current_dwell_time_max = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_current_dwell_time_min(mut psoc: *mut wlan_objmgr_psoc, mut val: u16) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_set_current_dwell_time_min\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_current_dwell_time_min\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).current_dwell_time_max = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_app_pid(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut app_pid: u32 = 0 as u32;
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_get_app_pid\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_get_app_pid\0".as_ptr()) as *const u8));
    app_pid = (*(wifi_pos_psoc)).app_pid;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
    return app_pid;
}

// source line 477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_is_app_registered(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut is_app_registered: bool = false;
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_is_app_registered\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_is_app_registered\0".as_ptr()) as *const u8));
    is_app_registered = (*(wifi_pos_psoc)).is_app_registered;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
    return is_app_registered;
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_register_get_phy_mode_cb(mut psoc: *mut wlan_objmgr_psoc, mut handler: Option<unsafe extern "C" fn(u32, u32, *mut u32)>) -> u32 {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wifi_pos_register_get_phy_mode_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((handler).is_some())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null callback\0".as_ptr()) as *const u8), ((b"wifi_pos_register_get_phy_mode_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wifi_pos_psoc = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_register_get_phy_mode_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(wifi_pos_psoc)).wifi_pos_get_phy_mode = handler;
    return (0 as u32);
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_register_get_fw_phy_mode_for_freq_cb(mut psoc: *mut wlan_objmgr_psoc, mut handler: Option<unsafe extern "C" fn(u32, u32, *mut u32)>) -> u32 {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wifi_pos_register_get_fw_phy_mode_for_freq_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((handler).is_some())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null callback\0".as_ptr()) as *const u8), ((b"wifi_pos_register_get_fw_phy_mode_for_freq_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wifi_pos_psoc = wifi_pos_get_psoc_priv_obj(psoc);
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_register_get_fw_phy_mode_for_freq_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(wifi_pos_psoc)).wifi_pos_get_fw_phy_mode_for_freq = handler;
    return (0 as u32);
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_register_send_action(mut psoc: *mut wlan_objmgr_psoc, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, *mut u8, u32)>) -> u32 {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut tmp_psoc: *mut wlan_objmgr_psoc = wifi_pos_get_psoc();
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wifi_pos_register_send_action\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((handler).is_some())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null callback\0".as_ptr()) as *const u8), ((b"wifi_pos_register_send_action\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if !(tmp_psoc).is_null() {
        wifi_pos_psoc = wifi_pos_get_psoc_priv_obj(tmp_psoc);
    }
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_register_send_action\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(wifi_pos_psoc)).wifi_pos_send_action = handler;
    return (0 as u32);
}

// source line 688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_register_osif_callbacks(mut ops: *mut wifi_pos_osif_ops) -> u32 {
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_register_osif_callbacks\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(wifi_pos_obj)).osif_cb = ops;
    return (0 as u32);
}

// source line 703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_osif_callbacks() -> *mut wifi_pos_osif_ops {
    let mut wifi_pos_obj: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_obj).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wifi_pos priv obj is null\0".as_ptr()) as *const u8), ((b"wifi_pos_get_osif_callbacks\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_osif_ops);
    }
    return (*(wifi_pos_obj)).osif_cb;
}

// source line 717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_rsta_sec_ltf_cap(mut val: bool) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to get wifi_pos psoc obj\0".as_ptr()) as *const u8), ((b"wifi_pos_set_rsta_sec_ltf_cap\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_rsta_sec_ltf_cap\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).enable_rsta_secure_ltf_support = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_rsta_sec_ltf_cap() -> bool {
    let mut value: bool = false;
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to get wifi_pos psoc obj\0".as_ptr()) as *const u8), ((b"wifi_pos_get_rsta_sec_ltf_cap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_get_rsta_sec_ltf_cap\0".as_ptr()) as *const u8));
    value = (*(wifi_pos_psoc)).enable_rsta_secure_ltf_support;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
    return value;
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_rsta_11az_ranging_cap(mut val: u32) {
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to get wifi_pos psoc obj\0".as_ptr()) as *const u8), ((b"wifi_pos_set_rsta_11az_ranging_cap\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_set_rsta_11az_ranging_cap\0".as_ptr()) as *const u8));
    (*(wifi_pos_psoc)).enable_rsta_11az_ranging = val;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_rsta_11az_ranging_cap() -> u32 {
    let mut value: u32 = 0 as u32;
    let mut wifi_pos_psoc: *mut wifi_pos_psoc_priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(wifi_pos_psoc).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to get wifi_pos psoc obj\0".as_ptr()) as *const u8), ((b"wifi_pos_get_rsta_11az_ranging_cap\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock), ((b"wifi_pos_get_rsta_11az_ranging_cap\0".as_ptr()) as *const u8));
    value = (*(wifi_pos_psoc)).enable_rsta_11az_ranging;
    qdf_spin_unlock_bh((((&raw mut (*(wifi_pos_psoc)).wifi_pos_lock)) as *mut qdf_spinlock));
    return value;
}

