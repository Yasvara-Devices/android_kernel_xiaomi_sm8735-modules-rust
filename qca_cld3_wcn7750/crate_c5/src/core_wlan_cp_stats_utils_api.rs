// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cp_stats_utils_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/src/wlan_cp_stats_utils_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_wlan_cp_stats_psoc_init_fail1: {
        '__lbl_wlan_cp_stats_psoc_init_fail2: {
            '__lbl_wlan_cp_stats_pdev_init_fail1: {
                '__lbl_wlan_cp_stats_pdev_init_fail2: {
                    '__lbl_wlan_cp_stats_vdev_init_fail1: {
                        '__lbl_wlan_cp_stats_vdev_init_fail2: {
                            '__lbl_wlan_cp_stats_peer_init_fail1: {
                                '__lbl_wlan_cp_stats_peer_init_fail2: {
                                    status = (((16 as i32)) as u32);
                                    status = wlan_objmgr_register_psoc_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init\0".as_ptr()) as *const u8));
                                        break '__lbl_wlan_cp_stats_psoc_init_fail1;
                                    }
                                    status = wlan_objmgr_register_psoc_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc destroy handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init\0".as_ptr()) as *const u8));
                                        break '__lbl_wlan_cp_stats_psoc_init_fail2;
                                    }
                                    status = wlan_objmgr_register_pdev_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register pdev create handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init\0".as_ptr()) as *const u8));
                                        break '__lbl_wlan_cp_stats_pdev_init_fail1;
                                    }
                                    status = wlan_objmgr_register_pdev_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_pdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register pdev destroy handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init\0".as_ptr()) as *const u8));
                                        break '__lbl_wlan_cp_stats_pdev_init_fail2;
                                    }
                                    status = wlan_objmgr_register_vdev_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev create handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init\0".as_ptr()) as *const u8));
                                        break '__lbl_wlan_cp_stats_vdev_init_fail1;
                                    }
                                    status = wlan_objmgr_register_vdev_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev destroy handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init\0".as_ptr()) as *const u8));
                                        break '__lbl_wlan_cp_stats_vdev_init_fail2;
                                    }
                                    status = wlan_objmgr_register_peer_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register peer create handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init\0".as_ptr()) as *const u8));
                                        break '__lbl_wlan_cp_stats_peer_init_fail1;
                                    }
                                    status = wlan_objmgr_register_peer_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_peer_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register peer destroy handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init\0".as_ptr()) as *const u8));
                                        break '__lbl_wlan_cp_stats_peer_init_fail2;
                                    }
                                    return (0 as u32);
                                } // label: wlan_cp_stats_peer_init_fail2
                                wlan_objmgr_unregister_peer_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            } // label: wlan_cp_stats_peer_init_fail1
                            wlan_objmgr_unregister_vdev_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        } // label: wlan_cp_stats_vdev_init_fail2
                        wlan_objmgr_unregister_vdev_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    } // label: wlan_cp_stats_vdev_init_fail1
                    wlan_objmgr_unregister_pdev_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_pdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: wlan_cp_stats_pdev_init_fail2
                wlan_objmgr_unregister_pdev_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: wlan_cp_stats_pdev_init_fail1
            wlan_objmgr_unregister_psoc_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: wlan_cp_stats_psoc_init_fail2
        wlan_objmgr_unregister_psoc_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: wlan_cp_stats_psoc_init_fail1
    return status;
    0 as u32
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_deinit() -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    status = wlan_objmgr_unregister_psoc_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc destroy handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_pdev_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister pdev create handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_pdev_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_pdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister pdev destroy handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_vdev_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev create handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_vdev_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev destroy handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_peer_create_handler((((27 as i32)) as u32), Some(wlan_cp_stats_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister peer create handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_peer_destroy_handler((((27 as i32)) as u32), Some(wlan_cp_stats_peer_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister peer destroy handler\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_deinit\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_open\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    csc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats_context is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(csc)).cp_stats_open).is_some() {
        status = (((*(csc)).cp_stats_open).unwrap_unchecked())(psoc);
    }
    qdf_spinlock_create((((&raw mut (*(csc)).csc_lock)) as *mut qdf_spinlock), ((b"wlan_cp_stats_open\0".as_ptr()) as *const u8), (234 as i32));
    return status;
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_close\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    csc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if ((!(csc).is_null()) && (((*(csc)).cp_stats_close).is_some())) {
        (((*(csc)).cp_stats_close).unwrap_unchecked())(psoc);
        qdf_spinlock_destroy((((&raw mut (*(csc)).csc_lock)) as *mut qdf_spinlock));
    }
    return (0 as u32);
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    csc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats_context is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(csc)).cp_stats_enable).is_some() {
        status = (((*(csc)).cp_stats_enable).unwrap_unchecked())(psoc);
    }
    return status;
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is null!\n\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    csc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if ((!(csc).is_null()) && (((*(csc)).cp_stats_disable).is_some())) {
        (((*(csc)).cp_stats_disable).unwrap_unchecked())(psoc);
    }
    return (0 as u32);
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_comp_obj_cfg(mut obj_type: u32, mut cfg_state: u32, mut comp_id: u32, mut cmn_obj: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut cp_stats_comp_id: u32 = 0 as u32;
    if (!(!(cmn_obj).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: common object is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_comp_obj_cfg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cp_stats_comp_id = wlan_cp_stats_get_comp_id(comp_id);
    if ((cp_stats_comp_id) >= ((((1 as i32)) as u32))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid UMAC id provided to cp_stats\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_comp_obj_cfg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((obj_type) as i128) {
        0 => '__kf_sw_1: {
            psoc = ((cmn_obj) as *mut wlan_objmgr_psoc);
            csc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            pdev = ((cmn_obj) as *mut wlan_objmgr_pdev);
            csc = wlan_cp_stats_ctx_get_from_pdev(pdev);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            vdev = ((cmn_obj) as *mut wlan_objmgr_vdev);
            csc = wlan_cp_stats_ctx_get_from_vdev(vdev);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            peer = ((cmn_obj) as *mut wlan_objmgr_peer);
            csc = wlan_cp_stats_ctx_get_from_peer(peer);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid common object type\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_comp_obj_cfg\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        },
    }
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats_context is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_comp_obj_cfg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(csc)).cp_stats_comp_obj_config).is_some() {
        status = (((*(csc)).cp_stats_comp_obj_config).unwrap_unchecked())(obj_type, cfg_state, cp_stats_comp_id, cmn_obj, data);
    }
    return status;
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_vdev_mcast_rx_pnerr(mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_cs: *mut vdev_cp_stats = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if ((!(vdev_cs).is_null()) && (((*(vdev_cs)).mcast_rx_pnerr_stats_inc).is_some())) {
        (((*(vdev_cs)).mcast_rx_pnerr_stats_inc).unwrap_unchecked())(vdev, (((1 as i32)) as u64));
    }
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_peer_rx_pnerr(mut peer: *mut wlan_objmgr_peer) {
    let mut peer_cs: *mut peer_cp_stats = wlan_cp_stats_get_peer_stats_obj(peer);
    if ((!(peer_cs).is_null()) && (((*(peer_cs)).rx_pnerr_stats_inc).is_some())) {
        (((*(peer_cs)).rx_pnerr_stats_inc).unwrap_unchecked())(peer, (((1 as i32)) as u32));
    }
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cp_stats_twt_get_session_evt_handler(mut psoc: *mut wlan_objmgr_psoc, mut twt_params: *mut twt_session_stats_info) -> u32 {
    return wlan_cp_stats_twt_get_session_evt_handler(psoc, twt_params);
}

// source line 383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_is_bcn_rssi_history_report_cfg_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut cp_stats: *mut cp_stats_context = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if (!(!(cp_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CP Stats Context is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_is_bcn_rssi_history_report_cfg_enable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(cp_stats)).host_params).bcn_rssi_history_report_enable;
}

