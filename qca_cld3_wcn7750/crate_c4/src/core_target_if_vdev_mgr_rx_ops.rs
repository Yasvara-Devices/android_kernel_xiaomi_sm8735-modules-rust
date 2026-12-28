// ===========================================================================
// LAYER 1: Module Core Logic — target_if_vdev_mgr_rx_ops
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/src/target_if_vdev_mgr_rx_ops.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_t2_string_from_rsp_bit"]
    fn string_from_rsp_bit(bit: u32) -> *mut u8;
}

// source line 46
#[inline(always)]
unsafe extern "C" fn target_if_vdev_mgr_handle_recovery(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut recovery_reason: u32, mut rsp_pos: u16) {
    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"PSOC_%d VDEV_%d: %s rsp timeout\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), ((vdev_id) as i32), string_from_rsp_bit(((rsp_pos) as u32)));
    if target_if_vdev_mgr_is_panic_allowed() {
        __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), recovery_reason, ((b"target_if_vdev_mgr_handle_recovery\0".as_ptr()) as *const u8), (((54 as i32)) as u32));
    } else {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"PSOC_%d VDEV_%d: Panic not allowed\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), ((vdev_id) as i32));
    }
}

// source line 62
#[inline(always)]
unsafe extern "C" fn target_if_send_rso_stop_failure_rsp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return target_if_cm_send_rso_stop_failure_rsp(psoc, vdev_id);
}

// source line 78
unsafe extern "C" fn target_if_vdev_mgr_mac_addr_rsp_timeout(mut psoc: *mut wlan_objmgr_psoc, mut vdev_rsp: *mut vdev_response_timer, mut vdev_id: u8) {
    let mut rsp_pos: u16 = 0 as u16;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut recovery_reason: u32 = 0 as u32;
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_mac_addr_rsp_timeout\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((49 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev %d\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_mac_addr_rsp_timeout\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    rsp_pos = (((6 as i32)) as u16);
    recovery_reason = (((34 as i32)) as u32);
    target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, ((rsp_pos) as u32));
    target_if_vdev_mgr_handle_recovery(psoc, vdev_id, recovery_reason, rsp_pos);
    (((*(rx_ops)).vdev_mgr_set_mac_addr_response).unwrap_unchecked())(vdev, ((((11 as i32)).wrapping_neg()) as u8));
    wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
}

// source line 147
#[inline(always)]
unsafe extern "C" fn target_if_check_and_restart_vdev_mgr_rsp_timer(mut vdev_rsp: *mut vdev_response_timer) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_rsp_timer_cb(mut arg: *mut core::ffi::c_void) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut start_rsp: vdev_start_response = { let mut __init: vdev_start_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut stop_rsp: vdev_stop_response = { let mut __init: vdev_stop_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut del_rsp: vdev_delete_response = { let mut __init: vdev_delete_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut peer_del_all_rsp: peer_delete_all_response = { let mut __init: peer_delete_all_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut vdev_rsp: *mut vdev_response_timer = ((arg) as *mut vdev_response_timer);
    let mut recovery_reason: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut rsp_pos: u16 = (((7 as i32)) as u16);
    let mut status: u32 = 0 as u32;
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev response timer is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_timer_cb\0".as_ptr()) as *const u8));
        return;
    }
    psoc = (*(vdev_rsp)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_timer_cb\0".as_ptr()) as *const u8));
        return;
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_timer_cb\0".as_ptr()) as *const u8));
        return;
    }
    if (((((((((((((!((qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0))) && ((!((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0))))) && ((!((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0))))) && ((!((qdf_atomic_test_bit((3 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0))))) && ((!((qdf_atomic_test_bit((4 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0))))) && ((!((qdf_atomic_test_bit((5 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0))))) && ((!((qdf_atomic_test_bit((6 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0)))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"No response bit is set, ignoring actions :%d\0".as_ptr()) as *const u8), (((*(vdev_rsp)).vdev_id) as i32));
        return;
    }
    vdev_id = (*(vdev_rsp)).vdev_id;
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_timer_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return;
    }
    (*(vdev_rsp)).timer_status = (((15 as i32)) as u32);
    if (((qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0)) {
        (start_rsp).vdev_id = vdev_id;
        (start_rsp).status = (((6 as i32)) as u32);
        if (qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
            (start_rsp).resp_type = (0 as u32);
            rsp_pos = (0 as u16);
            recovery_reason = (((15 as i32)) as u32);
        } else {
            (start_rsp).resp_type = (((1 as i32)) as u32);
            rsp_pos = (((1 as i32)) as u16);
            recovery_reason = (((16 as i32)) as u32);
        }
        target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, ((rsp_pos) as u32));
        target_if_vdev_mgr_handle_recovery(psoc, vdev_id, recovery_reason, rsp_pos);
        (((*(rx_ops)).vdev_mgr_start_response).unwrap_unchecked())(psoc, (((&raw mut (start_rsp))) as *mut vdev_start_response));
    } else {
        if (qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
            rsp_pos = (((2 as i32)) as u16);
            (stop_rsp).vdev_id = vdev_id;
            recovery_reason = (((17 as i32)) as u32);
            target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, ((rsp_pos) as u32));
            target_if_vdev_mgr_handle_recovery(psoc, vdev_id, recovery_reason, rsp_pos);
            (((*(rx_ops)).vdev_mgr_stop_response).unwrap_unchecked())(psoc, (((&raw mut (stop_rsp))) as *mut vdev_stop_response));
        } else {
            if (qdf_atomic_test_bit((3 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
                status = target_if_check_and_restart_vdev_mgr_rsp_timer(vdev_rsp);
                if (((0 as u32)) == (status)) {
                    return;
                }
                (del_rsp).vdev_id = vdev_id;
                rsp_pos = (((3 as i32)) as u16);
                recovery_reason = (((18 as i32)) as u32);
                target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, ((rsp_pos) as u32));
                target_if_vdev_mgr_handle_recovery(psoc, vdev_id, recovery_reason, rsp_pos);
                (((*(rx_ops)).vdev_mgr_delete_response).unwrap_unchecked())(psoc, (((&raw mut (del_rsp))) as *mut vdev_delete_response));
            } else {
                if (qdf_atomic_test_bit((4 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
                    status = target_if_check_and_restart_vdev_mgr_rsp_timer(vdev_rsp);
                    if (((0 as u32)) == (status)) {
                        return;
                    }
                    (peer_del_all_rsp).vdev_id = vdev_id;
                    (peer_del_all_rsp).peer_type_bitmap = (*(vdev_rsp)).peer_type_bitmap;
                    rsp_pos = (((4 as i32)) as u16);
                    recovery_reason = (((19 as i32)) as u32);
                    target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, ((rsp_pos) as u32));
                    target_if_vdev_mgr_handle_recovery(psoc, vdev_id, recovery_reason, rsp_pos);
                    (((*(rx_ops)).vdev_mgr_peer_delete_all_response).unwrap_unchecked())(psoc, (((&raw mut (peer_del_all_rsp))) as *mut peer_delete_all_response));
                } else {
                    if (qdf_atomic_test_bit((5 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
                        rsp_pos = (((5 as i32)) as u16);
                        target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, ((rsp_pos) as u32));
                        __qdf_trace_noop((((104 as i32)) as u32), ((b"No rsp from FW received , continue with disconnect\0".as_ptr()) as *const u8));
                        target_if_send_rso_stop_failure_rsp(psoc, vdev_id);
                    } else {
                        if (qdf_atomic_test_bit((6 as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
                            __qdf_trace_noop((((104 as i32)) as u32), ((b"VDEV %d MAC addr update resp timeout\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                            target_if_vdev_mgr_mac_addr_rsp_timeout(psoc, vdev_rsp, vdev_id);
                        } else {
                            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: Unknown error\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_timer_cb\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), ((vdev_id) as i32));
                            return;
                        }
                    }
                }
            }
        }
    }
}

// source line 298
unsafe extern "C" fn target_if_vdev_mgr_rsp_flush_cb_mc(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!((*(msg)).bodyptr).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Message bodyptr is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_flush_cb_mc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_rsp = ((scheduler_qdf_mc_timer_deinit_return_data_ptr((((*(msg)).bodyptr) as *mut sched_qdf_mc_timer_cb_wrapper))) as *mut vdev_response_timer);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response timer is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_flush_cb_mc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = (*(vdev_rsp)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_flush_cb_mc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*(vdev_rsp)).rsp_status) != 0 {
        wlan_objmgr_psoc_release_ref(psoc, (((72 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 327
unsafe extern "C" fn target_if_vdev_mgr_rsp_cb_mc_ctx(mut arg: *mut core::ffi::c_void) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut vdev_rsp: *mut vdev_response_timer = ((arg) as *mut vdev_response_timer);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mc_timer_wrapper: *mut sched_qdf_mc_timer_cb_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sched_qdf_mc_timer_cb_wrapper);
    psoc = (*(vdev_rsp)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_cb_mc_ctx\0".as_ptr()) as *const u8));
        return;
    }
    (msg).r#type = (0 as u16);
    (msg).reserved = (((64206 as i32)) as u16);
    mc_timer_wrapper = scheduler_qdf_mc_timer_init(Some(target_if_vdev_mgr_rsp_timer_cb), arg);
    if (!(!(mc_timer_wrapper).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate sched_qdf_mc_timer_cb_wrapper\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_cb_mc_ctx\0".as_ptr()) as *const u8));
        return;
    }
    (msg).callback = Some(scheduler_qdf_mc_timer_callback_t_wrapper);
    (msg).bodyptr = ((mc_timer_wrapper) as *mut core::ffi::c_void);
    (msg).bodyval = (0 as u32);
    (msg).flush_callback = Some(target_if_vdev_mgr_rsp_flush_cb_mc);
    if ((scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((55 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (359 as i32), ((b"target_if_vdev_mgr_rsp_cb_mc_ctx\0".as_ptr()) as *const u8))) == ((0 as u32))) {
        return;
    }
    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not enqueue timer to timer queue\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_rsp_cb_mc_ctx\0".as_ptr()) as *const u8));
    __qdf_mem_free(((mc_timer_wrapper) as *mut core::ffi::c_void));
    if !(psoc).is_null() {
        wlan_objmgr_psoc_release_ref(psoc, (((72 as i32)) as u32));
    }
}

// source line 369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_rsp_timer_mgmt_cb(mut arg: *mut core::ffi::c_void) {
    target_if_vdev_mgr_rsp_cb_mc_ctx(arg);
}

// source line 384
unsafe extern "C" fn target_if_vdev_mgr_start_response_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_start_resp: vdev_start_response = core::mem::zeroed::<vdev_start_response>();
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mode: u32 = 0 as u32;
    '__lbl_err: {
        status = (((4 as i32)) as u32);
        vdev_start_resp = { let mut __init: vdev_start_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        mode = (((18 as i32)) as u32);
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_start_response).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (wmi_extract_vdev_start_resp(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (vdev_start_resp))) as *mut vdev_start_response))) != 0 {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI extract failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        vdev_id = (vdev_start_resp).vdev_id;
        vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
        if (!(!(vdev_rsp).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response timer is null VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
            return ((22 as i32)).wrapping_neg();
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((49 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null Vdev\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mode = wlan_vdev_mlme_get_opmode(vdev);
        wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
        if (((vdev_start_resp).resp_type) == ((((1 as i32)) as u32))) {
            status = target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((1 as i32)) as u32));
        } else {
            if ((((((mode) == ((((6 as i32)) as u32)))) || (((mode) == ((((1 as i32)) as u32)))))) || (((mode) == ((((3 as i32)) as u32))))) {
                target_if_wake_lock_timeout_release(psoc, (0 as u32));
                target_if_release_vdev_cmd_rt_lock(psoc, vdev_id);
            }
            status = target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (0 as u32));
        }
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: VDE MGR RSP Timer stop failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_response_handler\0".as_ptr()) as *const u8), ((((*(psoc)).soc_objmgr).psoc_id) as i32), ((vdev_id) as i32));
            break '__lbl_err;
        }
        status = (((*(rx_ops)).vdev_mgr_start_response).unwrap_unchecked())(psoc, (((&raw mut (vdev_start_resp))) as *mut vdev_start_response));
    } // label: err
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 476
unsafe extern "C" fn target_if_vdev_mgr_stop_response_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut rsp: vdev_stop_response = core::mem::zeroed::<vdev_stop_response>();
    let mut vdev_id: u32 = 0 as u32;
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    '__lbl_err: {
        status = (((4 as i32)) as u32);
        rsp = { let mut __init: vdev_stop_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_stop_response).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (wmi_extract_vdev_stopped_param(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (vdev_id))) as *mut u32))) != 0 {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI extract failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, ((vdev_id) as u8));
        if (!(!(vdev_rsp).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response timer is null VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8), vdev_id, ((wlan_psoc_get_id(psoc)) as i32));
            return ((22 as i32)).wrapping_neg();
        }
        status = target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((2 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: VDE MGR RSP Timer stop failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_response_handler\0".as_ptr()) as *const u8), ((((*(psoc)).soc_objmgr).psoc_id) as i32), vdev_id);
            break '__lbl_err;
        }
        (rsp).vdev_id = ((vdev_id) as u8);
        status = (((*(rx_ops)).vdev_mgr_stop_response).unwrap_unchecked())(psoc, (((&raw mut (rsp))) as *mut vdev_stop_response));
    } // label: err
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 539
unsafe extern "C" fn target_if_vdev_mgr_delete_response_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_del_resp: vdev_delete_response = core::mem::zeroed::<vdev_delete_response>();
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    '__lbl_err: {
        status = (((4 as i32)) as u32);
        vdev_del_resp = { let mut __init: vdev_delete_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_delete_response).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (wmi_extract_vdev_delete_resp(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (vdev_del_resp))) as *mut vdev_delete_response))) != 0 {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI extract failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, (vdev_del_resp).vdev_id);
        if (!(!(vdev_rsp).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response timer is null VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_response_handler\0".as_ptr()) as *const u8), (((vdev_del_resp).vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
            return ((22 as i32)).wrapping_neg();
        }
        target_if_release_vdev_cmd_rt_lock(psoc, (vdev_del_resp).vdev_id);
        status = target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((3 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: VDE MGR RSP Timer stop failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_response_handler\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), (((vdev_del_resp).vdev_id) as i32));
            break '__lbl_err;
        }
        status = (((*(rx_ops)).vdev_mgr_delete_response).unwrap_unchecked())(psoc, (((&raw mut (vdev_del_resp))) as *mut vdev_delete_response));
        target_if_wake_lock_timeout_release(psoc, (((2 as i32)) as u32));
    } // label: err
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 603
unsafe extern "C" fn target_if_vdev_mgr_peer_delete_all_response_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_peer_del_all_resp: peer_delete_all_response = core::mem::zeroed::<peer_delete_all_response>();
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    '__lbl_err: {
        status = (((4 as i32)) as u32);
        vdev_peer_del_all_resp = { let mut __init: peer_delete_all_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_peer_delete_all_response).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (wmi_extract_vdev_peer_delete_all_response_event(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (vdev_peer_del_all_resp))) as *mut peer_delete_all_response))) != 0 {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI extract failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, (vdev_peer_del_all_resp).vdev_id);
        if (!(!(vdev_rsp).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response timer is null VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8), (((vdev_peer_del_all_resp).vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
            return ((22 as i32)).wrapping_neg();
        }
        status = target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((4 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: VDE MGR RSP Timer stop failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_response_handler\0".as_ptr()) as *const u8), ((((*(psoc)).soc_objmgr).psoc_id) as i32), (((vdev_peer_del_all_resp).vdev_id) as i32));
            break '__lbl_err;
        }
        (vdev_peer_del_all_resp).peer_type_bitmap = (*(vdev_rsp)).peer_type_bitmap;
        status = (((*(rx_ops)).vdev_mgr_peer_delete_all_response).unwrap_unchecked())(psoc, (((&raw mut (vdev_peer_del_all_resp))) as *mut peer_delete_all_response));
    } // label: err
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_offload_bcn_tx_status_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_id: u32 = 0 as u32;
    let mut tx_status: u32 = 0 as u32;
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_offload_bcn_tx_status_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_offload_bcn_tx_status_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_offload_bcn_tx_status_event_handle).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_offload_bcn_tx_status_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_offload_bcn_tx_status_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wmi_extract_offload_bcn_tx_status_evt(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (vdev_id))) as *mut u32), (((&raw mut (tx_status))) as *mut u32))) != 0 {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI extract failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_offload_bcn_tx_status_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = (((*(rx_ops)).vdev_mgr_offload_bcn_tx_status_event_handle).unwrap_unchecked())(vdev_id, tx_status);
    return qdf_status_to_os_return(status);
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_tbttoffset_update_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut num_vdevs: u32 = (0 as u32);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_tbttoffset_update_handle).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wmi_extract_tbttoffset_num_vdevs(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (num_vdevs))) as *mut u32))) != 0 {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI extract failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = (((*(rx_ops)).vdev_mgr_tbttoffset_update_handle).unwrap_unchecked())(num_vdevs, ((0 as i32)) != 0);
    return qdf_status_to_os_return(status);
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_ext_tbttoffset_update_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut num_vdevs: u32 = (0 as u32);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_ext_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_ext_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_tbttoffset_update_handle).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_ext_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_ext_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wmi_extract_ext_tbttoffset_num_vdevs(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (num_vdevs))) as *mut u32))) != 0 {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI extract failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_ext_tbttoffset_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = (((*(rx_ops)).vdev_mgr_tbttoffset_update_handle).unwrap_unchecked())(num_vdevs, ((1 as i32)) != 0);
    return qdf_status_to_os_return(status);
}

// source line 810
unsafe extern "C" fn target_if_vdev_mgr_multi_vdev_restart_resp_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut restart_resp: multi_vdev_restart_resp = core::mem::zeroed::<multi_vdev_restart_resp>();
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut max_vdevs: u8 = 0 as u8;
    let mut vdev_idx: u8 = 0 as u8;
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_resp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_resp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_multi_vdev_restart_resp).is_some()))))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_resp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_resp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_zero((((((&raw mut (restart_resp))) as *mut multi_vdev_restart_resp)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (restart_resp).timestamp = qdf_get_log_timestamp();
    if (wmi_extract_multi_vdev_restart_resp_event(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (restart_resp))) as *mut multi_vdev_restart_resp))) != 0 {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI extract failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_resp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    max_vdevs = ((wlan_psoc_get_max_vdev_count(psoc)) as u8);
    {
        vdev_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_idx; let __nv = (__old).wrapping_add(1); vdev_idx = __nv; __old }; }
            if !(((((vdev_idx) as i32)) < (((max_vdevs) as i32)))) { break '__kf_loop_1; }
            if (!(__qdf_test_bit(((vdev_idx) as u32), (((&raw mut (restart_resp).vdev_id_bmap)) as *mut u64)))) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"PSOC_%d VDEV_%d: Restart resp received\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), ((vdev_idx) as i32));
            vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_idx);
            if (!(!(vdev_rsp).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: VDEV RSP is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_resp_handler\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), ((vdev_idx) as i32));
                continue '__kf_loop_1;
            }
            status = target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((1 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: VDE MGR RSP Timer stop failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_resp_handler\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), ((vdev_idx) as i32));
            }
        }
    }
    status = (((*(rx_ops)).vdev_mgr_multi_vdev_restart_resp).unwrap_unchecked())(psoc, (((&raw mut (restart_resp))) as *mut multi_vdev_restart_resp));
    return qdf_status_to_os_return(status);
}

// source line 889
unsafe extern "C" fn target_if_vdev_csa_complete(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        status = (((16 as i32)) as u32);
        ret = (0 as i32);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_csa_complete\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((49 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_csa_complete\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d VDEV_MLME is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_csa_complete\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((!((*(vdev_mlme)).ops).is_null()) && (((*((*(vdev_mlme)).ops)).mlme_vdev_csa_complete).is_some())) {
            status = (((*((*(vdev_mlme)).ops)).mlme_vdev_csa_complete).unwrap_unchecked())(vdev_mlme);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev csa complete failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_csa_complete\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
            }
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 935
unsafe extern "C" fn target_if_pdev_csa_status_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut csa_status: pdev_csa_switch_count_status = core::mem::zeroed::<pdev_csa_switch_count_status>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_pdev_csa_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_pdev_csa_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_set_max_channel_switch_time).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_pdev_csa_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_pdev_csa_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"target_if_pdev_csa_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_zero((((((&raw mut (csa_status))) as *mut pdev_csa_switch_count_status)) as *mut core::ffi::c_void), (((24u64)) as u32));
    status = wmi_extract_pdev_csa_switch_count_status(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (csa_status))) as *mut pdev_csa_switch_count_status));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extracting CSA switch count status event failed\0".as_ptr()) as *const u8), ((b"target_if_pdev_csa_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((csa_status).current_switch_count) == ((((1 as i32)) as u32))) {
        (((*(rx_ops)).vdev_mgr_set_max_channel_switch_time).unwrap_unchecked())(psoc, (csa_status).vdev_ids, (csa_status).num_vdevs);
    }
    if (wlan_psoc_nif_fw_ext_cap_get(psoc, (((33554432 as i32)) as u32))) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((csa_status).num_vdevs))) { break '__kf_loop_1; }
                if (!(((csa_status).current_switch_count) != 0)) {
                    target_if_vdev_csa_complete(psoc, (((*((csa_status).vdev_ids).wrapping_offset((i) as isize))) as u8));
                }
            }
        }
    }
    return target_if_csa_switch_count_status(psoc, tgt_hdl, csa_status);
}

// source line 1008
unsafe extern "C" fn target_if_vdev_mgr_csa_ie_received_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = (0 as u8);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut csa_event: csa_offload_params = { let mut __init: csa_offload_params = core::mem::zeroed();
__init.channel = (0 as u8);
__init };
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_csa_ie_received_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_csa_ie_received_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_csa_received).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_csa_ie_received_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_csa_ie_received_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_csa_ie_received_event(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (vdev_id))) as *mut u8), (((&raw mut (csa_event))) as *mut csa_offload_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extracting CSA IE Received event failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_csa_ie_received_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((49 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null Vdev\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_csa_ie_received_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    pdev = wlan_vdev_get_pdev(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
    if ((((((csa_event).new_op_class) as i32)) != 0) && ((((wlan_reg_is_6ghz_op_class(pdev, (csa_event).new_op_class)) as i32)) != 0)) {
        (csa_event).csa_chan_freq = wlan_reg_chan_band_to_freq(pdev, (csa_event).channel, (((4 as u64)) as u8));
    } else {
        (csa_event).csa_chan_freq = wlan_reg_legacy_chan_to_freq(pdev, (csa_event).channel);
    }
    return (((((*(rx_ops)).vdev_mgr_csa_received).unwrap_unchecked())(psoc, vdev_id, (((&raw mut (csa_event))) as *mut csa_offload_params))) as i32);
}

// source line 1086
unsafe extern "C" fn target_if_update_macaddr_conf_evt_handler(mut scn: *mut core::ffi::c_void, mut event_buff: *mut u8, mut len: u32) -> i32 {
    let mut ret: i8 = 0 as i8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev_id: u8 = 0 as u8;
    let mut resp_status: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    '__lbl_out: {
        '__lbl_send_rsp: {
            if (!(!(event_buff).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received NULL event ptr from FW\0".as_ptr()) as *const u8), ((b"target_if_update_macaddr_conf_evt_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            psoc = target_if_get_psoc_from_scn_hdl(scn);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_update_macaddr_conf_evt_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
            if (!(!(wmi_handle).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_update_macaddr_conf_evt_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            status = wmi_extract_update_mac_address_event(wmi_handle, ((event_buff) as *mut core::ffi::c_void), (((&raw mut (vdev_id))) as *mut u8), (((&raw mut (resp_status))) as *mut u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract update MAC address event\0".as_ptr()) as *const u8), ((b"target_if_update_macaddr_conf_evt_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
            if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_set_mac_addr_response).is_some())))) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_update_macaddr_conf_evt_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((49 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV NULL\0".as_ptr()) as *const u8), ((b"target_if_update_macaddr_conf_evt_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (!(wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev))) {
                ret = (0 as i8);
                break '__lbl_send_rsp;
            }
            vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
            if (!(!(vdev_rsp).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response timer is null VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_update_macaddr_conf_evt_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
                ret = ((((22 as i32)).wrapping_neg()) as i8);
                break '__lbl_out;
            }
            status = target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((6 as i32)) as u32));
            ret = ((qdf_status_to_os_return(status)) as i8);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: VDE MGR RSP Timer stop failed\0".as_ptr()) as *const u8), ((b"target_if_update_macaddr_conf_evt_handler\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), ((vdev_id) as i32));
                break '__lbl_out;
            }
        } // label: send_rsp
        (((*(rx_ops)).vdev_mgr_set_mac_addr_response).unwrap_unchecked())(vdev, resp_status);
    } // label: out
    wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
    return ((ret) as i32);
    0 as i32
}

// source line 1169
#[inline(always)]
unsafe extern "C" fn target_if_register_set_mac_addr_evt_cbk(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_register_event_handler(wmi_handle, (((256 as i32)) as u32), Some(target_if_update_macaddr_conf_evt_handler), (((2 as i32)) as u8));
}

// source line 1177
#[inline(always)]
unsafe extern "C" fn target_if_unregister_set_mac_addr_evt_cbk(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_unregister_event_handler(wmi_handle, (((256 as i32)) as u32));
}

// source line 1204
unsafe extern "C" fn target_if_quiet_offload_event_handler(mut scn: *mut core::ffi::c_void, mut event_buff: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut sta_quiet_event: vdev_sta_quiet_event = { let mut __init: vdev_sta_quiet_event = core::mem::zeroed();
__init };
    if (!(!(event_buff).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received NULL event ptr from FW\0".as_ptr()) as *const u8), ((b"target_if_quiet_offload_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_quiet_offload_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_quiet_offload_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_quiet_offload_event(wmi_handle, ((event_buff) as *mut core::ffi::c_void), (((&raw mut (sta_quiet_event))) as *mut vdev_sta_quiet_event));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract quiet IE offload event\0".as_ptr()) as *const u8), ((b"target_if_quiet_offload_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_quiet_offload).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_quiet_offload_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (((*(rx_ops)).vdev_mgr_quiet_offload).unwrap_unchecked())(psoc, (((&raw mut (sta_quiet_event))) as *mut vdev_sta_quiet_event));
    return (0 as i32);
}

// source line 1250
#[inline(always)]
unsafe extern "C" fn target_if_register_quiet_offload_event(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_register_event_handler(wmi_handle, (((257 as i32)) as u32), Some(target_if_quiet_offload_event_handler), (((2 as i32)) as u8));
}

// source line 1258
#[inline(always)]
unsafe extern "C" fn target_if_unregister_quiet_offload_event(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_unregister_event_handler(wmi_handle, (((257 as i32)) as u32));
}

// source line 1275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_wmi_event_register(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut retval: u32 = (0 as u32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_register\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_register\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    retval = wmi_unified_register_event_handler(wmi_handle, (((10 as i32)) as u32), Some(target_if_vdev_mgr_stop_response_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (retval)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register for stop response\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_register\0".as_ptr()) as *const u8));
    }
    retval = wmi_unified_register_event_handler(wmi_handle, (((171 as i32)) as u32), Some(target_if_vdev_mgr_delete_response_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (retval)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register for delete response\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_register\0".as_ptr()) as *const u8));
    }
    retval = wmi_unified_register_event_handler(wmi_handle, (((7 as i32)) as u32), Some(target_if_vdev_mgr_start_response_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (retval)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register for start response\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_register\0".as_ptr()) as *const u8));
    }
    retval = wmi_unified_register_event_handler(wmi_handle, (((144 as i32)) as u32), Some(target_if_vdev_mgr_peer_delete_all_response_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (retval)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register for peer delete all response\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_register\0".as_ptr()) as *const u8));
    }
    retval = wmi_unified_register_event_handler(wmi_handle, (((229 as i32)) as u32), Some(target_if_vdev_mgr_multi_vdev_restart_resp_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (retval)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register for multivdev restart response\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_register\0".as_ptr()) as *const u8));
    }
    if wmi_service_enabled(wmi_handle, (0 as u32)) {
        retval = wmi_unified_register_event_handler(wmi_handle, (((145 as i32)) as u32), Some(target_if_pdev_csa_status_event_handler), (((2 as i32)) as u8));
        if (((0 as u32)) != (retval)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register for csa event handler\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_register\0".as_ptr()) as *const u8));
        }
    }
    retval = wmi_unified_register_event_handler(wmi_handle, (((271 as i32)) as u32), Some(target_if_vdev_mgr_csa_ie_received_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (retval)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register for CSA IE Received Event\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_register\0".as_ptr()) as *const u8));
    }
    target_if_register_set_mac_addr_evt_cbk(wmi_handle);
    target_if_register_quiet_offload_event(wmi_handle);
    return retval;
}

// source line 1357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_wmi_event_unregister(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_unregister\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_event_unregister\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    target_if_unregister_quiet_offload_event(wmi_handle);
    target_if_unregister_set_mac_addr_evt_cbk(wmi_handle);
    wmi_unified_unregister_event_handler(wmi_handle, (((271 as i32)) as u32));
    wmi_unified_unregister_event_handler(wmi_handle, (((229 as i32)) as u32));
    wmi_unified_unregister_event_handler(wmi_handle, (((144 as i32)) as u32));
    wmi_unified_unregister_event_handler(wmi_handle, (((7 as i32)) as u32));
    wmi_unified_unregister_event_handler(wmi_handle, (((171 as i32)) as u32));
    wmi_unified_unregister_event_handler(wmi_handle, (((10 as i32)) as u32));
    return (0 as u32);
}

