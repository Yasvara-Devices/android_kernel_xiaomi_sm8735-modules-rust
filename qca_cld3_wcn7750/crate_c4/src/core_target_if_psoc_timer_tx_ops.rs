// ===========================================================================
// LAYER 1: Module Core Logic — target_if_psoc_timer_tx_ops
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/psoc/src/target_if_psoc_timer_tx_ops.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_psoc_vdev_rsp_timer_inuse(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id passed VDEV_%d\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_inuse\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (!(((!(rx_ops).is_null()) && (((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_inuse\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response is NULL for VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_inuse\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    if (qdf_atomic_read((((&raw mut (*(vdev_rsp)).rsp_timer_inuse)) as *mut atomic_t))) != 0 {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response timer still inuse VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_inuse\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((6 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_psoc_vdev_rsp_timer_init(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id passed VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_init\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (!(((!(rx_ops).is_null()) && (((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_init\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response is NULL for VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_init\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    (*(vdev_rsp)).psoc = psoc;
    (*(vdev_rsp)).vdev_id = vdev_id;
    qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(vdev_rsp)).rsp_timer)) as *mut __qdf_timer_t), Some(target_if_vdev_mgr_rsp_timer_mgmt_cb), ((vdev_rsp) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    qdf_atomic_init((((&raw mut (*(vdev_rsp)).rsp_timer_inuse)) as *mut atomic_t));
    qdf_atomic_inc((((&raw mut (*(vdev_rsp)).rsp_timer_inuse)) as *mut atomic_t));
    __qdf_runtime_lock_init((((&raw mut ((*(vdev_rsp)).rt_lock).vdev_cmd_rt_lock)) as *mut qdf_runtime_lock), ((b"&vdev_rsp->rt_lock.vdev_cmd_rt_lock\0".as_ptr()) as *const u8));
    ((*(vdev_rsp)).rt_lock).is_lock_acquired = ((0 as i32)) != 0;
    return (0 as u32);
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_psoc_vdev_rsp_timer_deinit(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id passed VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_deinit\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (!(((!(rx_ops).is_null()) && (((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_deinit\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response is NULL for VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_psoc_vdev_rsp_timer_deinit\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    qdf_timer_free((((&raw mut (*(vdev_rsp)).rsp_timer)) as *mut __qdf_timer_t));
    qdf_atomic_set((((&raw mut (*(vdev_rsp)).rsp_timer_inuse)) as *mut atomic_t), (0 as i32));
    ((*(vdev_rsp)).rt_lock).is_lock_acquired = ((0 as i32)) != 0;
    qdf_runtime_lock_deinit((((&raw mut ((*(vdev_rsp)).rt_lock).vdev_cmd_rt_lock)) as *mut qdf_runtime_lock));
    (*(vdev_rsp)).psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_flush_psoc_vdev_timers(mut psoc: *mut wlan_objmgr_psoc) {
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut i: i32 = 0 as i32;
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (!(((!(rx_ops).is_null()) && (((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_flush_psoc_vdev_timers\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, ((i) as u8));
            if ((((!(vdev_rsp).is_null()) && ((qdf_atomic_read((((&raw mut (*(vdev_rsp)).rsp_timer_inuse)) as *mut atomic_t))) != 0))) && ((((qdf_timer_sync_cancel((((&raw mut (*(vdev_rsp)).rsp_timer)) as *mut __qdf_timer_t))) as i32)) != 0)) {
                target_if_vdev_mgr_rsp_timer_cb(((vdev_rsp) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_rsp_timer_mod(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut mseconds: i32) -> u32 {
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_timer_mod\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (!(((!(rx_ops).is_null()) && (((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_timer_mod\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((16 as i32)) as u32);
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    qdf_timer_mod((((&raw mut (*(vdev_rsp)).rsp_timer)) as *mut __qdf_timer_t), mseconds);
    return (0 as u32);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_release_vdev_cmd_rt_lock(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id passed VDEV_%d\0".as_ptr()) as *const u8), ((b"target_if_release_vdev_cmd_rt_lock\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (!(((!(rx_ops).is_null()) && (((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_release_vdev_cmd_rt_lock\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response is NULL for VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_release_vdev_cmd_rt_lock\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    if ((*(vdev_rsp)).rt_lock).is_lock_acquired {
        qdf_runtime_pm_allow_suspend((((&raw mut ((*(vdev_rsp)).rt_lock).vdev_cmd_rt_lock)) as *mut qdf_runtime_lock));
        ((*(vdev_rsp)).rt_lock).is_lock_acquired = ((0 as i32)) != 0;
    }
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_acquire_vdev_cmd_rt_lock(mut vdev_rsp: *mut vdev_response_timer) {
    let mut status: u32 = 0 as u32;
    if ((*(vdev_rsp)).rt_lock).is_lock_acquired {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Lock has already been acquired\0".as_ptr()) as *const u8), ((b"target_if_acquire_vdev_cmd_rt_lock\0".as_ptr()) as *const u8));
        {
            {
            }
        }
    }
    status = qdf_runtime_pm_prevent_suspend((((&raw mut ((*(vdev_rsp)).rt_lock).vdev_cmd_rt_lock)) as *mut qdf_runtime_lock));
    if (((0 as u32)) == (status)) {
        ((*(vdev_rsp)).rt_lock).is_lock_acquired = ((1 as i32)) != 0;
    }
}

