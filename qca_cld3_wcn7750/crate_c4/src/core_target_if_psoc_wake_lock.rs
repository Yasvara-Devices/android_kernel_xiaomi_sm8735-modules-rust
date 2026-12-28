// ===========================================================================
// LAYER 1: Module Core Logic — target_if_psoc_wake_lock
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/psoc/src/target_if_psoc_wake_lock.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wake_lock_init(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_wakelock: *mut psoc_mlme_wakelock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_wakelock);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_wakelock_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_id:%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_wake_lock_init\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    psoc_wakelock = (((*(rx_ops)).psoc_get_wakelock_info).unwrap_unchecked())(psoc);
    __qdf_wake_lock_create((((&raw mut (*(psoc_wakelock)).start_wakelock)) as *mut qdf_wake_lock), ((b"vdev_start\0".as_ptr()) as *const u8), ((b"target_if_wake_lock_init\0".as_ptr()) as *const u8), (((50 as i32)) as u32));
    __qdf_wake_lock_create((((&raw mut (*(psoc_wakelock)).stop_wakelock)) as *mut qdf_wake_lock), ((b"vdev_stop\0".as_ptr()) as *const u8), ((b"target_if_wake_lock_init\0".as_ptr()) as *const u8), (((51 as i32)) as u32));
    __qdf_wake_lock_create((((&raw mut (*(psoc_wakelock)).delete_wakelock)) as *mut qdf_wake_lock), ((b"vdev_delete\0".as_ptr()) as *const u8), ((b"target_if_wake_lock_init\0".as_ptr()) as *const u8), (((52 as i32)) as u32));
    __qdf_runtime_lock_init((((&raw mut (*(psoc_wakelock)).prevent_runtime_lock)) as *mut qdf_runtime_lock), ((b"&psoc_wakelock->prevent_runtime_lock\0".as_ptr()) as *const u8));
    __qdf_runtime_lock_init((((&raw mut (*(psoc_wakelock)).roam_sync_runtime_lock)) as *mut qdf_runtime_lock), ((b"&psoc_wakelock->roam_sync_runtime_lock\0".as_ptr()) as *const u8));
    (*(psoc_wakelock)).is_link_up = ((0 as i32)) != 0;
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wake_lock_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_wakelock: *mut psoc_mlme_wakelock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_wakelock);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_wakelock_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_id:%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_wake_lock_deinit\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    psoc_wakelock = (((*(rx_ops)).psoc_get_wakelock_info).unwrap_unchecked())(psoc);
    __qdf_wake_lock_destroy((((&raw mut (*(psoc_wakelock)).start_wakelock)) as *mut qdf_wake_lock), ((b"target_if_wake_lock_deinit\0".as_ptr()) as *const u8), (((74 as i32)) as u32));
    __qdf_wake_lock_destroy((((&raw mut (*(psoc_wakelock)).stop_wakelock)) as *mut qdf_wake_lock), ((b"target_if_wake_lock_deinit\0".as_ptr()) as *const u8), (((75 as i32)) as u32));
    __qdf_wake_lock_destroy((((&raw mut (*(psoc_wakelock)).delete_wakelock)) as *mut qdf_wake_lock), ((b"target_if_wake_lock_deinit\0".as_ptr()) as *const u8), (((76 as i32)) as u32));
    qdf_runtime_lock_deinit((((&raw mut (*(psoc_wakelock)).prevent_runtime_lock)) as *mut qdf_runtime_lock));
    qdf_runtime_lock_deinit((((&raw mut (*(psoc_wakelock)).roam_sync_runtime_lock)) as *mut qdf_runtime_lock));
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wake_lock_timeout_acquire(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32) -> u32 {
    let mut psoc_wakelock: *mut psoc_mlme_wakelock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_wakelock);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_wakelock_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_id:%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_wake_lock_timeout_acquire\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    psoc_wakelock = (((*(rx_ops)).psoc_get_wakelock_info).unwrap_unchecked())(psoc);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            qdf_wake_lock_timeout_acquire((((&raw mut (*(psoc_wakelock)).start_wakelock)) as *mut qdf_wake_lock), (((10000 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            qdf_wake_lock_timeout_acquire((((&raw mut (*(psoc_wakelock)).stop_wakelock)) as *mut qdf_wake_lock), (((8000 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_wake_lock_timeout_acquire((((&raw mut (*(psoc_wakelock)).delete_wakelock)) as *mut qdf_wake_lock), (((8000 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: operation mode is invalid\0".as_ptr()) as *const u8), ((b"target_if_wake_lock_timeout_acquire\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wake_lock_timeout_release(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32) -> u32 {
    let mut psoc_wakelock: *mut psoc_mlme_wakelock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_wakelock);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_wakelock_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_id:%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_wake_lock_timeout_release\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    psoc_wakelock = (((*(rx_ops)).psoc_get_wakelock_info).unwrap_unchecked())(psoc);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            qdf_wake_lock_release((((&raw mut (*(psoc_wakelock)).start_wakelock)) as *mut qdf_wake_lock), (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            qdf_wake_lock_release((((&raw mut (*(psoc_wakelock)).stop_wakelock)) as *mut qdf_wake_lock), (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_wake_lock_release((((&raw mut (*(psoc_wakelock)).delete_wakelock)) as *mut qdf_wake_lock), (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: operation mode is invalid\0".as_ptr()) as *const u8), ((b"target_if_wake_lock_timeout_release\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 154
unsafe extern "C" fn target_if_vote_for_link_down(mut psoc: *mut wlan_objmgr_psoc, mut psoc_wakelock: *mut psoc_mlme_wakelock) {
    let mut htc_handle: *mut core::ffi::c_void = ((lmac_get_htc_hdl(psoc)) as *mut core::ffi::c_void);
    if (!(!(htc_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_vote_for_link_down\0".as_ptr()) as *const u8));
        return;
    }
    if (*(psoc_wakelock)).is_link_up {
        htc_vote_link_down(((htc_handle) as *mut opaque_htc_handle), (((4 as i32)) as u32));
        qdf_runtime_pm_allow_suspend((((&raw mut (*(psoc_wakelock)).prevent_runtime_lock)) as *mut qdf_runtime_lock));
        (*(psoc_wakelock)).is_link_up = ((0 as i32)) != 0;
    }
}

// source line 173
unsafe extern "C" fn target_if_vote_for_link_up(mut psoc: *mut wlan_objmgr_psoc, mut psoc_wakelock: *mut psoc_mlme_wakelock) {
    let mut htc_handle: *mut core::ffi::c_void = ((lmac_get_htc_hdl(psoc)) as *mut core::ffi::c_void);
    if (!(!(htc_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_vote_for_link_up\0".as_ptr()) as *const u8));
        return;
    }
    if (!((*(psoc_wakelock)).is_link_up)) {
        htc_vote_link_up(((htc_handle) as *mut opaque_htc_handle), (((4 as i32)) as u32));
        qdf_runtime_pm_prevent_suspend((((&raw mut (*(psoc_wakelock)).prevent_runtime_lock)) as *mut qdf_runtime_lock));
        (*(psoc_wakelock)).is_link_up = ((1 as i32)) != 0;
    }
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_start_link_handler(mut vdev: *mut wlan_objmgr_vdev, mut is_restart: bool) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc_wakelock: *mut psoc_mlme_wakelock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_wakelock);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut curr_channel: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut prev_channel: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut ch_freq: u32 = 0 as u32;
    let mut prev_ch_freq: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut prev_ch_width: u32 = 0 as u32;
    let mut is_dfs: u32 = 0 as u32;
    let mut prev_ch_is_dfs: u32 = 0 as u32;
    let mut ch_state: u32 = 0 as u32;
    let mut prev_ch_state: u32 = 0 as u32;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    psoc = wlan_vdev_get_psoc(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_start_link_handler\0".as_ptr()) as *const u8));
        return;
    }
    curr_channel = wlan_vdev_mlme_get_des_chan(vdev);
    ch_freq = (((*(curr_channel)).ch_freq) as u32);
    ch_width = (*(curr_channel)).ch_width;
    is_dfs = ((wlan_reg_is_dfs_for_freq(pdev, ch_freq)) as u32);
    (ch_params).ch_width = ch_width;
    ch_state = wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, ch_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_wakelock_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_id:%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_start_link_handler\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    psoc_wakelock = (((*(rx_ops)).psoc_get_wakelock_info).unwrap_unchecked())(psoc);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
        if is_restart {
            prev_channel = wlan_vdev_mlme_get_bss_chan(vdev);
            prev_ch_freq = (((*(prev_channel)).ch_freq) as u32);
            prev_ch_width = (*(prev_channel)).ch_width;
            prev_ch_is_dfs = ((wlan_reg_is_dfs_for_freq(pdev, prev_ch_freq)) as u32);
            (ch_params).ch_width = prev_ch_width;
            prev_ch_state = wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, prev_ch_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
            if (((((prev_ch_is_dfs) != 0) || (((prev_ch_state) == ((((2 as i32)) as u32)))))) && ((!((((is_dfs) != 0) || (((ch_state) == ((((2 as i32)) as u32))))))))) {
                target_if_vote_for_link_down(psoc, psoc_wakelock);
            }
            if (((!((((prev_ch_is_dfs) != 0) || (((prev_ch_state) == ((((2 as i32)) as u32)))))))) && ((((is_dfs) != 0) || (((ch_state) == ((((2 as i32)) as u32))))))) {
                target_if_vote_for_link_up(psoc, psoc_wakelock);
            }
        } else {
            if (((is_dfs) != 0) || (((ch_state) == ((((2 as i32)) as u32))))) {
                target_if_vote_for_link_up(psoc, psoc_wakelock);
            }
        }
    }
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_stop_link_handler(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc_wakelock: *mut psoc_mlme_wakelock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_wakelock);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut curr_channel: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut ch_freq: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut is_dfs: u32 = 0 as u32;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    psoc = wlan_vdev_get_psoc(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_stop_link_handler\0".as_ptr()) as *const u8));
        return;
    }
    curr_channel = wlan_vdev_mlme_get_bss_chan(vdev);
    ch_freq = (((*(curr_channel)).ch_freq) as u32);
    ch_width = (*(curr_channel)).ch_width;
    is_dfs = ((wlan_reg_is_dfs_for_freq(pdev, ch_freq)) as u32);
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_wakelock_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_id:%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_stop_link_handler\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    psoc_wakelock = (((*(rx_ops)).psoc_get_wakelock_info).unwrap_unchecked())(psoc);
    (ch_params).ch_width = ch_width;
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
        if (((is_dfs) != 0) || (((wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, ch_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) == ((((2 as i32)) as u32))))) {
            target_if_vote_for_link_down(psoc, psoc_wakelock);
        }
    }
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_prevent_pm_during_roam_sync(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_wakelock: *mut psoc_mlme_wakelock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_wakelock);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_wakelock_info).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_id:%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_prevent_pm_during_roam_sync\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    psoc_wakelock = (((*(rx_ops)).psoc_get_wakelock_info).unwrap_unchecked())(psoc);
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(psoc_wakelock)).roam_sync_runtime_lock)) as *mut qdf_runtime_lock));
}

// source line 328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_allow_pm_after_roam_sync(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_wakelock: *mut psoc_mlme_wakelock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_wakelock);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_wakelock_info).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_id:%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_allow_pm_after_roam_sync\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    psoc_wakelock = (((*(rx_ops)).psoc_get_wakelock_info).unwrap_unchecked())(psoc);
    qdf_runtime_pm_allow_suspend((((&raw mut (*(psoc_wakelock)).roam_sync_runtime_lock)) as *mut qdf_runtime_lock));
}

