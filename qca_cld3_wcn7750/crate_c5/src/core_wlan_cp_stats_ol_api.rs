// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cp_stats_ol_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_ol_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_psoc_obj_init_ol(mut psoc_cs: *mut psoc_cp_stats) -> u32 {
    qdf_spinlock_create((((&raw mut (*(psoc_cs)).psoc_cp_stats_lock)) as *mut qdf_spinlock), ((b"wlan_cp_stats_psoc_obj_init_ol\0".as_ptr()) as *const u8), (37 as i32));
    wlan_cp_stats_psoc_cs_init(psoc_cs);
    return (0 as u32);
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_psoc_obj_deinit_ol(mut psoc_cs: *mut psoc_cp_stats) -> u32 {
    wlan_cp_stats_psoc_cs_deinit(psoc_cs);
    qdf_spinlock_destroy((((&raw mut (*(psoc_cs)).psoc_cp_stats_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_pdev_obj_init_ol(mut pdev_cs: *mut pdev_cp_stats) -> u32 {
    qdf_spinlock_create((((&raw mut (*(pdev_cs)).pdev_cp_stats_lock)) as *mut qdf_spinlock), ((b"wlan_cp_stats_pdev_obj_init_ol\0".as_ptr()) as *const u8), (51 as i32));
    wlan_cp_stats_pdev_cs_init(pdev_cs);
    return (0 as u32);
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_pdev_obj_deinit_ol(mut pdev_cs: *mut pdev_cp_stats) -> u32 {
    wlan_cp_stats_pdev_cs_deinit(pdev_cs);
    qdf_spinlock_destroy((((&raw mut (*(pdev_cs)).pdev_cp_stats_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_vdev_obj_init_ol(mut vdev_cs: *mut vdev_cp_stats) -> u32 {
    qdf_spinlock_create((((&raw mut (*(vdev_cs)).vdev_cp_stats_lock)) as *mut qdf_spinlock), ((b"wlan_cp_stats_vdev_obj_init_ol\0".as_ptr()) as *const u8), (65 as i32));
    wlan_cp_stats_vdev_cs_init(vdev_cs);
    return (0 as u32);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_vdev_obj_deinit_ol(mut vdev_cs: *mut vdev_cp_stats) -> u32 {
    wlan_cp_stats_vdev_cs_deinit(vdev_cs);
    qdf_spinlock_destroy((((&raw mut (*(vdev_cs)).vdev_cp_stats_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_peer_obj_init_ol(mut peer_cs: *mut peer_cp_stats) -> u32 {
    qdf_spinlock_create((((&raw mut (*(peer_cs)).peer_cp_stats_lock)) as *mut qdf_spinlock), ((b"wlan_cp_stats_peer_obj_init_ol\0".as_ptr()) as *const u8), (79 as i32));
    wlan_cp_stats_peer_cs_init(peer_cs);
    return (0 as u32);
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_peer_obj_deinit_ol(mut peer_cs: *mut peer_cp_stats) -> u32 {
    wlan_cp_stats_peer_cs_deinit(peer_cs);
    qdf_spinlock_destroy((((&raw mut (*(peer_cs)).peer_cp_stats_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_open_ol(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_open_ol\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_close_ol(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_close_ol\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_enable_ol(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_enable_ol\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = target_if_cp_stats_get_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_enable_ol\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(tx_ops)).cp_stats_attach).is_some())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats_attach function ptr is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_enable_ol\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (((*(tx_ops)).cp_stats_attach).unwrap_unchecked())(psoc);
    if ((*(tx_ops)).cp_stats_legacy_attach).is_some() {
        (((*(tx_ops)).cp_stats_legacy_attach).unwrap_unchecked())(psoc);
    }
    return (0 as u32);
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_disable_ol(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_disable_ol\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = target_if_cp_stats_get_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_disable_ol\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(tx_ops)).cp_stats_legacy_detach).is_some())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats_legacy_detach function ptr is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_disable_ol\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (((*(tx_ops)).cp_stats_legacy_detach).unwrap_unchecked())(psoc);
    if (!(((*(tx_ops)).cp_stats_detach).is_some())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats_detach function ptr is null!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_disable_ol\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (((*(tx_ops)).cp_stats_detach).unwrap_unchecked())(psoc);
    return (0 as u32);
}

// source line 169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_ctx_init_ol(mut csc: *mut cp_stats_context) -> u32 {
    (*(csc)).cp_stats_open = Some(wlan_cp_stats_open_ol);
    (*(csc)).cp_stats_close = Some(wlan_cp_stats_close_ol);
    (*(csc)).cp_stats_enable = Some(wlan_cp_stats_enable_ol);
    (*(csc)).cp_stats_disable = Some(wlan_cp_stats_disable_ol);
    (*(csc)).cp_stats_psoc_obj_init = Some(wlan_cp_stats_psoc_obj_init_ol);
    (*(csc)).cp_stats_psoc_obj_deinit = Some(wlan_cp_stats_psoc_obj_deinit_ol);
    (*(csc)).cp_stats_pdev_obj_init = Some(wlan_cp_stats_pdev_obj_init_ol);
    (*(csc)).cp_stats_pdev_obj_deinit = Some(wlan_cp_stats_pdev_obj_deinit_ol);
    (*(csc)).cp_stats_vdev_obj_init = Some(wlan_cp_stats_vdev_obj_init_ol);
    (*(csc)).cp_stats_vdev_obj_deinit = Some(wlan_cp_stats_vdev_obj_deinit_ol);
    (*(csc)).cp_stats_peer_obj_init = Some(wlan_cp_stats_peer_obj_init_ol);
    (*(csc)).cp_stats_peer_obj_deinit = Some(wlan_cp_stats_peer_obj_deinit_ol);
    return (0 as u32);
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_ctx_deinit_ol(mut csc: *mut cp_stats_context) -> u32 {
    (*(csc)).cp_stats_open = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>::None);
    (*(csc)).cp_stats_close = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>::None);
    (*(csc)).cp_stats_enable = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>::None);
    (*(csc)).cp_stats_disable = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>::None);
    (*(csc)).cp_stats_psoc_obj_init = (Option::<unsafe extern "C" fn(*mut psoc_cp_stats) -> u32>::None);
    (*(csc)).cp_stats_psoc_obj_deinit = (Option::<unsafe extern "C" fn(*mut psoc_cp_stats) -> u32>::None);
    (*(csc)).cp_stats_pdev_obj_init = (Option::<unsafe extern "C" fn(*mut pdev_cp_stats) -> u32>::None);
    (*(csc)).cp_stats_pdev_obj_deinit = (Option::<unsafe extern "C" fn(*mut pdev_cp_stats) -> u32>::None);
    (*(csc)).cp_stats_vdev_obj_init = (Option::<unsafe extern "C" fn(*mut vdev_cp_stats) -> u32>::None);
    (*(csc)).cp_stats_vdev_obj_deinit = (Option::<unsafe extern "C" fn(*mut vdev_cp_stats) -> u32>::None);
    (*(csc)).cp_stats_peer_obj_init = (Option::<unsafe extern "C" fn(*mut peer_cp_stats) -> u32>::None);
    (*(csc)).cp_stats_peer_obj_deinit = (Option::<unsafe extern "C" fn(*mut peer_cp_stats) -> u32>::None);
    return (0 as u32);
}

