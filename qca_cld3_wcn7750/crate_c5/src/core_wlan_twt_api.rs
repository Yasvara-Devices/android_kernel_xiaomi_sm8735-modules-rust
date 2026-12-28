// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/src/wlan_twt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_tx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_twt_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_get_tx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).twt_tx_ops)) as *mut wlan_lmac_if_twt_tx_ops);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_twt_rx_ops {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_get_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_twt_rx_ops);
    }
    return (((&raw mut (*(rx_ops)).twt_rx_ops)) as *mut wlan_lmac_if_twt_rx_ops);
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_psoc_get_comp_private_obj(mut psoc: *mut wlan_objmgr_psoc) -> *mut twt_psoc_priv_obj {
    let mut twt_psoc: *mut twt_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT PSOC component object is NULL\0".as_ptr()) as *const u8), ((b"wlan_twt_psoc_get_comp_private_obj\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    }
    return twt_psoc;
}

// source line 74
unsafe extern "C" fn wlan_twt_suspend_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    wlan_twt_psoc_set_pmo_disable(psoc, (((1 as i32)) as u32));
    return (0 as u32);
}

// source line 81
unsafe extern "C" fn wlan_twt_resume_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    wlan_twt_psoc_set_pmo_enable(psoc, (((1 as i32)) as u32));
    return (0 as u32);
}

// source line 88
unsafe extern "C" fn wlan_twt_register_pmo_handler() {
    pmo_register_suspend_handler((((44 as i32)) as u32), Some(wlan_twt_suspend_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    pmo_register_resume_handler((((44 as i32)) as u32), Some(wlan_twt_resume_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 97
#[inline(always)]
unsafe extern "C" fn wlan_twt_unregister_pmo_handler() {
    pmo_unregister_suspend_handler((((44 as i32)) as u32), Some(wlan_twt_suspend_handler));
    pmo_unregister_resume_handler((((44 as i32)) as u32), Some(wlan_twt_resume_handler));
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_wlan_twt_psoc_init_fail1: {
        '__lbl_wlan_twt_psoc_init_fail2: {
            '__lbl_wlan_twt_vdev_init_fail1: {
                '__lbl_wlan_twt_vdev_init_fail2: {
                    '__lbl_wlan_twt_peer_init_fail1: {
                        '__lbl_wlan_twt_peer_init_fail2: {
                            status = (((16 as i32)) as u32);
                            status = wlan_objmgr_register_psoc_create_handler((((44 as i32)) as u32), Some(wlan_twt_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_twt_init\0".as_ptr()) as *const u8));
                                break '__lbl_wlan_twt_psoc_init_fail1;
                            }
                            status = wlan_objmgr_register_psoc_destroy_handler((((44 as i32)) as u32), Some(wlan_twt_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc destroy handler\0".as_ptr()) as *const u8), ((b"wlan_twt_init\0".as_ptr()) as *const u8));
                                break '__lbl_wlan_twt_psoc_init_fail2;
                            }
                            status = wlan_objmgr_register_vdev_create_handler((((44 as i32)) as u32), Some(wlan_twt_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev create handler\0".as_ptr()) as *const u8), ((b"wlan_twt_init\0".as_ptr()) as *const u8));
                                break '__lbl_wlan_twt_vdev_init_fail1;
                            }
                            status = wlan_objmgr_register_vdev_destroy_handler((((44 as i32)) as u32), Some(wlan_twt_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev destroy handler\0".as_ptr()) as *const u8), ((b"wlan_twt_init\0".as_ptr()) as *const u8));
                                break '__lbl_wlan_twt_vdev_init_fail2;
                            }
                            status = wlan_objmgr_register_peer_create_handler((((44 as i32)) as u32), Some(wlan_twt_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register peer create handler\0".as_ptr()) as *const u8), ((b"wlan_twt_init\0".as_ptr()) as *const u8));
                                break '__lbl_wlan_twt_peer_init_fail1;
                            }
                            status = wlan_objmgr_register_peer_destroy_handler((((44 as i32)) as u32), Some(wlan_twt_peer_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register peer destroy handler\0".as_ptr()) as *const u8), ((b"wlan_twt_init\0".as_ptr()) as *const u8));
                                break '__lbl_wlan_twt_peer_init_fail2;
                            }
                            return (0 as u32);
                        } // label: wlan_twt_peer_init_fail2
                        wlan_objmgr_unregister_peer_create_handler((((44 as i32)) as u32), Some(wlan_twt_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    } // label: wlan_twt_peer_init_fail1
                    wlan_objmgr_unregister_vdev_destroy_handler((((44 as i32)) as u32), Some(wlan_twt_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: wlan_twt_vdev_init_fail2
                wlan_objmgr_unregister_vdev_create_handler((((44 as i32)) as u32), Some(wlan_twt_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: wlan_twt_vdev_init_fail1
            wlan_objmgr_unregister_psoc_destroy_handler((((44 as i32)) as u32), Some(wlan_twt_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: wlan_twt_psoc_init_fail2
        wlan_objmgr_unregister_psoc_create_handler((((44 as i32)) as u32), Some(wlan_twt_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: wlan_twt_psoc_init_fail1
    return status;
    0 as u32
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_deinit() -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    status = wlan_objmgr_unregister_psoc_create_handler((((44 as i32)) as u32), Some(wlan_twt_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_twt_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((44 as i32)) as u32), Some(wlan_twt_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc destroy handler\0".as_ptr()) as *const u8), ((b"wlan_twt_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_vdev_create_handler((((44 as i32)) as u32), Some(wlan_twt_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev create handler\0".as_ptr()) as *const u8), ((b"wlan_twt_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_vdev_destroy_handler((((44 as i32)) as u32), Some(wlan_twt_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev destroy handler\0".as_ptr()) as *const u8), ((b"wlan_twt_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_peer_create_handler((((44 as i32)) as u32), Some(wlan_twt_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister peer create handler\0".as_ptr()) as *const u8), ((b"wlan_twt_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_peer_destroy_handler((((44 as i32)) as u32), Some(wlan_twt_peer_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister peer destroy handler\0".as_ptr()) as *const u8), ((b"wlan_twt_deinit\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn twt_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = (((29 as i32)) as u32);
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).register_events).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"twt_psoc_enable\0".as_ptr()) as *const u8), (if (!(!(tx_ops).is_null())) { ((b"tx_ops\0".as_ptr()) as *mut u8) } else { ((b"register_events\0".as_ptr()) as *mut u8) }));
        return (((29 as i32)) as u32);
    }
    status = (((*(tx_ops)).register_events).unwrap_unchecked())(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt_register_events failed (status=%d)\0".as_ptr()) as *const u8), ((b"twt_psoc_enable\0".as_ptr()) as *const u8), status);
    }
    wlan_twt_register_pmo_handler();
    return status;
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn twt_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = (((29 as i32)) as u32);
    let mut tx_ops: *mut wlan_lmac_if_twt_tx_ops = wlan_twt_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).deregister_events).is_some())))) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"twt_psoc_disable\0".as_ptr()) as *const u8), (if (!(!(tx_ops).is_null())) { ((b"tx_ops\0".as_ptr()) as *mut u8) } else { ((b"deregister_events\0".as_ptr()) as *mut u8) }));
        return (((29 as i32)) as u32);
    }
    status = (((*(tx_ops)).deregister_events).unwrap_unchecked())(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: twt_deregister_events failed (status=%d)\0".as_ptr()) as *const u8), ((b"twt_psoc_disable\0".as_ptr()) as *const u8), status);
    }
    wlan_twt_unregister_pmo_handler();
    return status;
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_set_peer_twt_capabilities(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut qdf_mac_addr, mut peer_cap: u8) -> u32 {
    return wlan_twt_set_peer_capabilities(psoc, peer_mac, peer_cap);
}

