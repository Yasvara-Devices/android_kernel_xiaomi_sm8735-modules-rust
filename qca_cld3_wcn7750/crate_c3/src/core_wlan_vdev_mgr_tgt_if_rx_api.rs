// ===========================================================================
// LAYER 1: Module Core Logic — wlan_vdev_mgr_tgt_if_rx_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/src/wlan_vdev_mgr_tgt_if_rx_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_vdev_mgr_reset_response_timer_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_vdev_mgr_reset_response_timer_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_vdev_mgr_get_response_timer_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_vdev_mgr_get_response_timer_info ; .previous");

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_reset_response_timer_info(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_mlme: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut i: i32 = 0 as i32;
    psoc_mlme = mlme_psoc_get_priv(psoc);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d PSOC_MLME is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_reset_response_timer_info\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            vdev_rsp = (((((((&raw mut (*(psoc_mlme)).psoc_vdev_rt)) as *mut vdev_response_timer)).wrapping_offset((i) as isize))) as *mut vdev_response_timer);
            qdf_atomic_set((((&raw mut (*(vdev_rsp)).rsp_timer_inuse)) as *mut atomic_t), (0 as i32));
            if ((*(vdev_rsp)).rt_lock).is_lock_acquired {
                ((*(vdev_rsp)).rt_lock).is_lock_acquired = ((0 as i32)) != 0;
                qdf_runtime_pm_allow_suspend((((&raw mut ((*(vdev_rsp)).rt_lock).vdev_cmd_rt_lock)) as *mut qdf_runtime_lock));
            }
            (*(vdev_rsp)).psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
        }
    }
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_get_response_timer_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> *mut vdev_response_timer {
    let mut psoc_mlme: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect vdev_id: %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_get_response_timer_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    }
    psoc_mlme = mlme_psoc_get_priv(psoc);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d PSOC_MLME is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_get_response_timer_info\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    }
    return (((((((&raw mut (*(psoc_mlme)).psoc_vdev_rt)) as *mut vdev_response_timer)).wrapping_offset((vdev_id) as isize))) as *mut vdev_response_timer);
}

// source line 92
unsafe extern "C" fn tgt_vdev_mgr_start_response_handler(mut psoc: *mut wlan_objmgr_psoc, mut rsp: *mut vdev_start_response) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_tgt_vdev_mgr_start_response_handler_end: {
        status = (((16 as i32)) as u32);
        if (((!(!(rsp).is_null()))) || ((!(!(psoc).is_null())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(rsp)).vdev_id, (((49 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
            break '__lbl_tgt_vdev_mgr_start_response_handler_end;
        }
        if ((!((*(vdev_mlme)).ops).is_null()) && (((*((*(vdev_mlme)).ops)).mlme_vdev_ext_start_rsp).is_some())) {
            status = (((*((*(vdev_mlme)).ops)).mlme_vdev_ext_start_rsp).unwrap_unchecked())(vdev_mlme, rsp);
        }
    } // label: tgt_vdev_mgr_start_response_handler_end
    wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
    return status;
    0 as u32
}

// source line 129
unsafe extern "C" fn tgt_vdev_mgr_stop_response_handler(mut psoc: *mut wlan_objmgr_psoc, mut rsp: *mut vdev_stop_response) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_tgt_vdev_mgr_stop_response_handler_end: {
        status = (((16 as i32)) as u32);
        if (((!(!(rsp).is_null()))) || ((!(!(psoc).is_null())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(rsp)).vdev_id, (((49 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
            break '__lbl_tgt_vdev_mgr_stop_response_handler_end;
        }
        if ((!((*(vdev_mlme)).ops).is_null()) && (((*((*(vdev_mlme)).ops)).mlme_vdev_ext_stop_rsp).is_some())) {
            status = (((*((*(vdev_mlme)).ops)).mlme_vdev_ext_stop_rsp).unwrap_unchecked())(vdev_mlme, rsp);
        }
    } // label: tgt_vdev_mgr_stop_response_handler_end
    wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
    return status;
    0 as u32
}

// source line 166
unsafe extern "C" fn tgt_vdev_mgr_delete_response_handler(mut psoc: *mut wlan_objmgr_psoc, mut rsp: *mut vdev_delete_response) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    status = mlme_vdev_ops_ext_hdl_delete_rsp(psoc, rsp);
    return status;
}

// source line 176
unsafe extern "C" fn tgt_vdev_mgr_peer_delete_all_response_handler(mut psoc: *mut wlan_objmgr_psoc, mut rsp: *mut peer_delete_all_response) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_tgt_vdev_mgr_peer_delete_all_response_handler_end: {
        status = (((16 as i32)) as u32);
        if (((!(!(rsp).is_null()))) || ((!(!(psoc).is_null())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(rsp)).vdev_id, (((49 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL for vdev_id %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
            break '__lbl_tgt_vdev_mgr_peer_delete_all_response_handler_end;
        }
        if ((!((*(vdev_mlme)).ops).is_null()) && (((*((*(vdev_mlme)).ops)).mlme_vdev_ext_peer_delete_all_rsp).is_some())) {
            status = (((*((*(vdev_mlme)).ops)).mlme_vdev_ext_peer_delete_all_rsp).unwrap_unchecked())(vdev_mlme, rsp);
        }
    } // label: tgt_vdev_mgr_peer_delete_all_response_handler_end
    wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
    return status;
    0 as u32
}

// source line 216
unsafe extern "C" fn tgt_vdev_mgr_offload_bcn_tx_status_event_handler(mut vdev_id: u32, mut tx_status: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    return status;
}

// source line 225
unsafe extern "C" fn tgt_vdev_mgr_tbttoffset_update_handler(mut num_vdevs: u32, mut is_ext: bool) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    return status;
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_ext_tbttoffset_update_handle(mut num_vdevs: u32, mut is_ext: bool) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    return status;
}

// source line 240
unsafe extern "C" fn tgt_vdev_mgr_multi_vdev_restart_resp_handler(mut psoc: *mut wlan_objmgr_psoc, mut resp: *mut multi_vdev_restart_resp) -> u32 {
    return mlme_vdev_ops_ext_hdl_multivdev_restart_resp(psoc, resp);
}

// source line 249
unsafe extern "C" fn tgt_psoc_get_wakelock_info(mut psoc: *mut wlan_objmgr_psoc) -> *mut psoc_mlme_wakelock {
    let mut psoc_mlme: *mut psoc_mlme_obj = mlme_psoc_get_priv(psoc);
    if (!(!(psoc_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_MLME is NULL\0".as_ptr()) as *const u8), ((b"tgt_psoc_get_wakelock_info\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_wakelock);
    }
    return (((&raw mut (*(psoc_mlme)).psoc_mlme_wakelock)) as *mut psoc_mlme_wakelock);
}

// source line 263
#[inline(always)]
unsafe extern "C" fn tgt_psoc_reg_wakelock_info_rx_op(mut mlme_rx_ops: *mut wlan_lmac_if_mlme_rx_ops) {
    (*(mlme_rx_ops)).psoc_get_wakelock_info = Some(tgt_psoc_get_wakelock_info);
}

// source line 277
#[inline(always)]
unsafe extern "C" fn tgt_vdev_mgr_reg_set_mac_address_response(mut mlme_rx_ops: *mut wlan_lmac_if_mlme_rx_ops) {
    (*(mlme_rx_ops)).vdev_mgr_set_mac_addr_response = Some(wlan_vdev_mlme_notify_set_mac_addr_response);
}

// source line 290
unsafe extern "C" fn tgt_vdev_mgr_set_max_channel_switch_time(mut psoc: *mut wlan_objmgr_psoc, mut vdev_ids: *mut u32, mut num_vdevs: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut current_time: u64 = qdf_mc_timer_get_system_time();
    let mut max_chan_switch_time: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_vdevs))) { break '__kf_loop_1; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(vdev_ids).wrapping_offset((i) as isize))) as u8), (((49 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_max_channel_switch_time\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
            if (!(!(vdev_mlme).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_max_channel_switch_time\0".as_ptr()) as *const u8), (*(vdev_ids).wrapping_offset((i) as isize)), ((wlan_psoc_get_id(psoc)) as i32));
                wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
                continue '__kf_loop_1;
            }
            status = wlan_util_vdev_mgr_compute_max_channel_switch_time(vdev, (((&raw mut (max_chan_switch_time))) as *mut u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get the max channel switch time value\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_max_channel_switch_time\0".as_ptr()) as *const u8));
                wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
                continue '__kf_loop_1;
            }
            (((*(vdev_mlme)).mgmt).ap).last_bcn_ts_ms = current_time;
            (((*(vdev_mlme)).mgmt).ap).max_chan_switch_time = max_chan_switch_time;
            wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
        }
    }
}

// source line 340
unsafe extern "C" fn tgt_vdev_mgr_csa_received_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut csa_event: *mut csa_offload_params) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_csa_received_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(csa_event).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA IE Received Event is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_csa_received_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(((*(csa_event)).switch_mode) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA IE Received without no-Tx mode, ignoring 1st SAP / GO movement\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_csa_received_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return policy_mgr_sta_sap_dfs_scc_conc_check(psoc, vdev_id, csa_event);
}

// source line 373
unsafe extern "C" fn tgt_vdev_mgr_quiet_offload_handler(mut psoc: *mut wlan_objmgr_psoc, mut quiet_event: *mut vdev_sta_quiet_event) -> u32 {
    return wlan_util_vdev_mgr_quiet_offload(psoc, quiet_event);
}

// source line 379
#[inline(always)]
unsafe extern "C" fn tgt_vdev_mgr_reg_quiet_offload(mut mlme_rx_ops: *mut wlan_lmac_if_mlme_rx_ops) {
    (*(mlme_rx_ops)).vdev_mgr_quiet_offload = Some(tgt_vdev_mgr_quiet_offload_handler);
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_register_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    let mut mlme_rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (((&raw mut (*(rx_ops)).mops)) as *mut wlan_lmac_if_mlme_rx_ops);
    (*(mlme_rx_ops)).vdev_mgr_offload_bcn_tx_status_event_handle = Some(tgt_vdev_mgr_offload_bcn_tx_status_event_handler);
    (*(mlme_rx_ops)).vdev_mgr_tbttoffset_update_handle = Some(tgt_vdev_mgr_tbttoffset_update_handler);
    (*(mlme_rx_ops)).vdev_mgr_start_response = Some(tgt_vdev_mgr_start_response_handler);
    (*(mlme_rx_ops)).vdev_mgr_stop_response = Some(tgt_vdev_mgr_stop_response_handler);
    (*(mlme_rx_ops)).vdev_mgr_delete_response = Some(tgt_vdev_mgr_delete_response_handler);
    (*(mlme_rx_ops)).vdev_mgr_peer_delete_all_response = Some(tgt_vdev_mgr_peer_delete_all_response_handler);
    (*(mlme_rx_ops)).psoc_get_vdev_response_timer_info = Some(tgt_vdev_mgr_get_response_timer_info);
    (*(mlme_rx_ops)).vdev_mgr_multi_vdev_restart_resp = Some(tgt_vdev_mgr_multi_vdev_restart_resp_handler);
    (*(mlme_rx_ops)).vdev_mgr_set_max_channel_switch_time = Some(tgt_vdev_mgr_set_max_channel_switch_time);
    (*(mlme_rx_ops)).vdev_mgr_csa_received = Some(tgt_vdev_mgr_csa_received_handler);
    tgt_psoc_reg_wakelock_info_rx_op((((&raw mut (*(rx_ops)).mops)) as *mut wlan_lmac_if_mlme_rx_ops));
    tgt_vdev_mgr_reg_set_mac_address_response(mlme_rx_ops);
    tgt_vdev_mgr_reg_quiet_offload(mlme_rx_ops);
}

