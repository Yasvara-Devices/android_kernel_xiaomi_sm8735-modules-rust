// ===========================================================================
// LAYER 1: Module Core Logic — wlan_p2p_roc
// Source: qcom/opensource/wlan/qcacld-3.0/components/p2p/core/src/wlan_p2p_roc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 51
unsafe extern "C" fn p2p_mgmt_rx_ops(mut psoc: *mut wlan_objmgr_psoc, mut isregister: bool) -> u32 {
    let mut frm_cb_info: mgmt_txrx_mgmt_frame_cb_info = core::mem::zeroed::<mgmt_txrx_mgmt_frame_cb_info>();
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"psoc:%pK, is register rx:%d\0".as_ptr()) as *const u8), psoc, ((isregister) as i32));
    (frm_cb_info).frm_type = (4 as i32);
    (frm_cb_info).mgmt_rx_cb = Some(tgt_p2p_mgmt_frame_rx_cb);
    if isregister {
        status = wlan_mgmt_txrx_register_rx_cb(psoc, (((5 as i32)) as u32), (((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info), (((1 as i32)) as u8));
    } else {
        status = wlan_mgmt_txrx_deregister_rx_cb(psoc, (((5 as i32)) as u32), (((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info), (((1 as i32)) as u8));
    }
    return status;
}

// source line 80
unsafe extern "C" fn p2p_scan_start(mut roc_ctx: *mut p2p_roc_context) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut req: *mut scan_start_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut go_num: u32 = 0 as u32;
    let mut ndp_num: u8 = 0 as u8;
    let mut nan_disc_enabled_num: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut is_dbs: bool = false;
    let mut opmode: u32 = 0 as u32;
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_fail: {
        p2p_soc_obj = (*(roc_ctx)).p2p_soc_obj;
        ndp_num = (0 as u8);
        nan_disc_enabled_num = (0 as u8);
        mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(p2p_soc_obj)).soc, (((*(roc_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"p2p_scan_start\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        req = ((__qdf_mem_malloc((2288u64), ((b"p2p_scan_start\0".as_ptr()) as *const u8), (((103 as i32)) as u32))) as *mut scan_start_request);
        if (!(!(req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_fail;
        }
        wlan_scan_init_default_params(vdev, req);
        if (!(((*(roc_ctx)).duration) != 0)) {
            (*(roc_ctx)).duration = (((200 as i32)) as u32);
            __qdf_trace_noop((((78 as i32)) as u32), ((b"use default duration %d\0".as_ptr()) as *const u8), (200 as i32));
        }
        pdev = wlan_vdev_get_pdev(vdev);
        (*(roc_ctx)).scan_id = wlan_scan_get_scan_id((*(p2p_soc_obj)).soc);
        (*(req)).vdev = vdev;
        ((*(req)).scan_req).scan_id = (*(roc_ctx)).scan_id;
        ((*(req)).scan_req).scan_type = (((2 as i32)) as u32);
        ((*(req)).scan_req).scan_req_id = (((*(p2p_soc_obj)).scan_req_id) as u32);
        (((*(req)).scan_req).chan_list).num_chan = (((1 as i32)) as u8);
        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))).freq = (*(roc_ctx)).chan_freq;
        ((*(req)).scan_req).dwell_time_passive = (*(roc_ctx)).duration;
        ((*(req)).scan_req).dwell_time_active = (0 as u32);
        ((*(req)).scan_req).scan_priority = (((3 as i32)) as u32);
        ((*(req)).scan_req).num_bssid = (((1 as i32)) as u32);
        qdf_set_macaddr_broadcast((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr));
        if (((((*(roc_ctx)).opmode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev((*(p2p_soc_obj)).soc)) as i32)) != 0)) {
            if (((*(roc_ctx)).roc_type) == ((((1 as i32)) as u32))) {
                qdf_mem_copy((((((&raw mut (((*(req)).scan_req).scan_random).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(roc_ctx)).tx_mgmt_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            } else {
                wlan_mlme_get_p2p_device_mac_addr((*(req)).vdev, (((&raw mut (mac_addr))) as *mut qdf_mac_addr));
                qdf_mem_copy((((((&raw mut (((*(req)).scan_req).scan_random).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            }
            (((*(req)).scan_req).scan_random).randomize = ((1 as i32)) != 0;
            { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1048576 as i32)) as u32))); *__lp = __nv; __nv };
        }
        if ((((*(req)).scan_req).dwell_time_passive) < ((((1500 as i32)) as u32))) {
            go_num = policy_mgr_mode_specific_connection_count((*(p2p_soc_obj)).soc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
            policy_mgr_mode_specific_num_active_sessions((*(p2p_soc_obj)).soc, (((11 as i32)) as u32), (((&raw mut (ndp_num))) as *mut u8));
            policy_mgr_mode_specific_num_active_sessions((*(p2p_soc_obj)).soc, (((16 as i32)) as u32), (((&raw mut (nan_disc_enabled_num))) as *mut u8));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"present go number:%d, NDP number:%d, NAN number:%d\0".as_ptr()) as *const u8), go_num, ((ndp_num) as i32), ((nan_disc_enabled_num) as i32));
            is_dbs = policy_mgr_is_hw_dbs_capable((*(p2p_soc_obj)).soc);
            if ((((((((opmode) == ((((7 as i32)) as u32)))) || (((opmode) == ((((2 as i32)) as u32)))))) || (((opmode) == ((((3 as i32)) as u32)))))) || ((((((*(roc_ctx)).opmode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev((*(p2p_soc_obj)).soc)) as i32)) != 0)))) {
                if (go_num) != 0 {
                    { let __lp = ((&raw mut ((*(req)).scan_req).dwell_time_passive)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((300 as i32)) as u32)); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((&raw mut ((*(req)).scan_req).dwell_time_passive)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((10 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            if (((go_num) != 0) && (((((*(req)).scan_req).dwell_time_passive) > ((((600 as i32)) as u32))))) {
                ((*(req)).scan_req).dwell_time_passive = (((600 as i32)) as u32);
            } else {
                if (ndp_num) != 0 {
                    if (((((is_dbs) as i32)) != 0) && (((((*(req)).scan_req).dwell_time_passive) > ((((350 as i32)) as u32))))) {
                        ((*(req)).scan_req).dwell_time_passive = (((350 as i32)) as u32);
                    } else {
                        if (((!(is_dbs))) && (((((*(req)).scan_req).dwell_time_passive) > ((((250 as i32)) as u32))))) {
                            ((*(req)).scan_req).dwell_time_passive = (((250 as i32)) as u32);
                        }
                    }
                } else {
                    if (nan_disc_enabled_num) != 0 {
                        if (((((is_dbs) as i32)) != 0) && (((((*(req)).scan_req).dwell_time_passive) > ((((350 as i32)) as u32))))) {
                            ((*(req)).scan_req).dwell_time_passive = (((350 as i32)) as u32);
                        } else {
                            if (((!(is_dbs))) && (((((*(req)).scan_req).dwell_time_passive) > ((((300 as i32)) as u32))))) {
                                ((*(req)).scan_req).dwell_time_passive = (((300 as i32)) as u32);
                            }
                        }
                    } else {
                        if ((((*(req)).scan_req).dwell_time_passive) > ((((1500 as i32)) as u32))) {
                            ((*(req)).scan_req).dwell_time_passive = (((1500 as i32)) as u32);
                        }
                    }
                }
            }
        }
        __qdf_trace_noop((((78 as i32)) as u32), ((b"FW requested roc duration is:%d\0".as_ptr()) as *const u8), ((*(req)).scan_req).dwell_time_passive);
        status = wlan_scan_start(req);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"start scan, scan req id:%d, scan id:%d, status:%d\0".as_ptr()) as *const u8), (((*(p2p_soc_obj)).scan_req_id) as i32), (*(roc_ctx)).scan_id, status);
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return status;
    0 as u32
}

// source line 246
unsafe extern "C" fn p2p_roc_abort(mut roc_ctx: *mut p2p_roc_context) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut req: *mut scan_cancel_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cancel_request);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    '__lbl_fail: {
        p2p_soc_obj = (*(roc_ctx)).p2p_soc_obj;
        __qdf_trace_noop((((78 as i32)) as u32), ((b"abort scan, scan req id:%d, scan id:%d\0".as_ptr()) as *const u8), (((*(p2p_soc_obj)).scan_req_id) as i32), (*(roc_ctx)).scan_id);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(p2p_soc_obj)).soc, (((*(roc_ctx)).vdev_id) as u8), (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"p2p_roc_abort\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        req = ((__qdf_mem_malloc((32u64), ((b"p2p_roc_abort\0".as_ptr()) as *const u8), (((264 as i32)) as u32))) as *mut scan_cancel_request);
        if (!(!(req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_fail;
        }
        (*(req)).vdev = vdev;
        ((*(req)).cancel_req).requester = (((*(p2p_soc_obj)).scan_req_id) as u32);
        ((*(req)).cancel_req).scan_id = (*(roc_ctx)).scan_id;
        ((*(req)).cancel_req).vdev_id = (*(roc_ctx)).vdev_id;
        ((*(req)).cancel_req).req_type = (((1 as i32)) as u32);
        qdf_mtrace((((78 as i32)) as u32), (((21 as i32)) as u32), ((((*(req)).cancel_req).req_type) as u16), ((*((*(req)).vdev)).vdev_objmgr).vdev_id, ((*(req)).cancel_req).scan_id);
        status = wlan_scan_cancel(req);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"abort scan, scan req id:%d, scan id:%d, status:%d\0".as_ptr()) as *const u8), (((*(p2p_soc_obj)).scan_req_id) as i32), (*(roc_ctx)).scan_id, status);
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return status;
    0 as u32
}

// source line 298
unsafe extern "C" fn p2p_send_roc_event(mut roc_ctx: *mut p2p_roc_context, mut evt: u32) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut p2p_evt: p2p_event = core::mem::zeroed::<p2p_event>();
    let mut start_param: *mut p2p_start_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_start_param);
    p2p_soc_obj = (*(roc_ctx)).p2p_soc_obj;
    if (((!(!(p2p_soc_obj).is_null()))) || ((!(!((*(p2p_soc_obj)).start_param).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid p2p soc object or start parameters\0".as_ptr()) as *const u8), ((b"p2p_send_roc_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    start_param = (*(p2p_soc_obj)).start_param;
    if (!(((*(start_param)).event_cb).is_some())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid p2p event callback to up layer\0".as_ptr()) as *const u8), ((b"p2p_send_roc_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (p2p_evt).vdev_id = (*(roc_ctx)).vdev_id;
    (p2p_evt).roc_event = evt;
    (p2p_evt).cookie = (((*(roc_ctx)).id) as u64);
    (p2p_evt).chan_freq = (*(roc_ctx)).chan_freq;
    (p2p_evt).duration = (*(roc_ctx)).duration;
    (p2p_evt).opmode = (*(roc_ctx)).opmode;
    (p2p_evt).flag = (*(roc_ctx)).flag;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"roc_event: %d, cookie:%llx flag:%d\0".as_ptr()) as *const u8), (p2p_evt).roc_event, (p2p_evt).cookie, (p2p_evt).flag);
    (((*(start_param)).event_cb).unwrap_unchecked())((*(start_param)).event_cb_data, (((&raw mut (p2p_evt))) as *mut p2p_event));
    return (0 as u32);
}

// source line 342
unsafe extern "C" fn p2p_destroy_roc_ctx(mut roc_ctx: *mut p2p_roc_context, mut up_layer_event: bool, mut in_roc_queue: bool) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (*(roc_ctx)).p2p_soc_obj;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p_soc_obj:%pK, roc_ctx:%pK, up_layer_event:%d, in_roc_queue:%d vdev_id:%d freq:%d duration:%d\0".as_ptr()) as *const u8), p2p_soc_obj, roc_ctx, ((up_layer_event) as i32), ((in_roc_queue) as i32), (*(roc_ctx)).vdev_id, (*(roc_ctx)).chan_freq, (*(roc_ctx)).duration);
    if up_layer_event {
        if (((*(roc_ctx)).roc_state) < ((((3 as i32)) as u32))) {
            p2p_send_roc_event(roc_ctx, (0 as u32));
        }
        p2p_send_roc_event(roc_ctx, (((1 as i32)) as u32));
    }
    p2p_cancel_tx_frame_by_roc(p2p_soc_obj, ((roc_ctx) as u64));
    if in_roc_queue {
        status = qdf_list_remove_node((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), ((roc_ctx) as *mut list_head));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove roc req, status %d\0".as_ptr()) as *const u8), ((b"p2p_destroy_roc_ctx\0".as_ptr()) as *const u8), status);
        }
    }
    qdf_idr_remove((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s), (*(roc_ctx)).id);
    __qdf_mem_free(((roc_ctx) as *mut core::ffi::c_void));
    return status;
}

// source line 383
unsafe extern "C" fn p2p_execute_cancel_roc_req(mut roc_ctx: *mut p2p_roc_context) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (*(roc_ctx)).p2p_soc_obj;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p execute cancel roc req\0".as_ptr()) as *const u8));
    (*(roc_ctx)).roc_state = (((4 as i32)) as u32);
    status = qdf_mc_timer_stop_sync((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop roc timer, roc %pK\0".as_ptr()) as *const u8), ((b"p2p_execute_cancel_roc_req\0".as_ptr()) as *const u8), roc_ctx);
    }
    status = p2p_roc_abort(roc_ctx);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to abort scan, status:%d, destroy roc %pK\0".as_ptr()) as *const u8), ((b"p2p_execute_cancel_roc_req\0".as_ptr()) as *const u8), status, roc_ctx);
        qdf_mc_timer_destroy((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s));
        p2p_mgmt_rx_ops((*(p2p_soc_obj)).soc, ((0 as i32)) != 0);
        p2p_destroy_roc_ctx(roc_ctx, ((1 as i32)) != 0, ((1 as i32)) != 0);
        return status;
    }
    return (0 as u32);
}

// source line 418
unsafe extern "C" fn p2p_roc_timeout(mut pdata: *mut core::ffi::c_void) {
    let mut roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK\0".as_ptr()) as *const u8), pdata);
    p2p_soc_obj = ((pdata) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid p2p soc object\0".as_ptr()) as *const u8), ((b"p2p_roc_timeout\0".as_ptr()) as *const u8));
        return;
    }
    roc_ctx = p2p_find_current_roc_ctx(p2p_soc_obj);
    if (!(!(roc_ctx).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"No P2P roc is pending\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK, roc ctx:%pK, vdev_id:%d, scan_id:%d, tx ctx:%pK, freq:%d, phy_mode:%d, duration:%d, roc_type:%d, roc_state:%d\0".as_ptr()) as *const u8), (*(roc_ctx)).p2p_soc_obj, roc_ctx, (*(roc_ctx)).vdev_id, (*(roc_ctx)).scan_id, (*(roc_ctx)).tx_ctx, (*(roc_ctx)).chan_freq, (((*(roc_ctx)).phy_mode) as i32), (*(roc_ctx)).duration, (*(roc_ctx)).roc_type, (*(roc_ctx)).roc_state);
    if (((*(roc_ctx)).roc_state) == ((((4 as i32)) as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cancellation already in progress\0".as_ptr()) as *const u8), ((b"p2p_roc_timeout\0".as_ptr()) as *const u8));
        return;
    }
    p2p_execute_cancel_roc_req(roc_ctx);
}

// source line 461
unsafe extern "C" fn p2p_execute_roc_req(mut roc_ctx: *mut p2p_roc_context) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    '__lbl_fail: {
        p2p_soc_obj = (*(roc_ctx)).p2p_soc_obj;
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK, roc ctx:%pK, vdev_id:%d, scan_id:%d, tx ctx:%pK, freq:%d, phy_mode:%d, duration:%d, roc_type:%d, roc_state:%d\0".as_ptr()) as *const u8), p2p_soc_obj, roc_ctx, (*(roc_ctx)).vdev_id, (*(roc_ctx)).scan_id, (*(roc_ctx)).tx_ctx, (*(roc_ctx)).chan_freq, (((*(roc_ctx)).phy_mode) as i32), (*(roc_ctx)).duration, (*(roc_ctx)).roc_type, (*(roc_ctx)).roc_state);
        qdf_runtime_pm_prevent_suspend((((&raw mut (*(p2p_soc_obj)).roc_runtime_lock)) as *mut qdf_runtime_lock));
        status = qdf_mc_timer_init((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(p2p_roc_timeout), ((p2p_soc_obj) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to init roc timer, status:%d\0".as_ptr()) as *const u8), ((b"p2p_execute_roc_req\0".as_ptr()) as *const u8), status);
            break '__lbl_fail;
        }
        (*(roc_ctx)).roc_state = (((1 as i32)) as u32);
        status = p2p_scan_start(roc_ctx);
        if ((status) != ((0 as u32))) {
            qdf_mc_timer_destroy((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s));
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start scan, status:%d\0".as_ptr()) as *const u8), ((b"p2p_execute_roc_req\0".as_ptr()) as *const u8), status);
            break '__lbl_fail;
        }
    } // label: fail
    if ((status) != ((0 as u32))) {
        p2p_destroy_roc_ctx(roc_ctx, ((1 as i32)) != 0, ((1 as i32)) != 0);
        qdf_runtime_pm_allow_suspend((((&raw mut (*(p2p_soc_obj)).roc_runtime_lock)) as *mut qdf_runtime_lock));
        return status;
    }
    (*(p2p_soc_obj)).cur_roc_vdev_id = (*(roc_ctx)).vdev_id;
    status = p2p_mgmt_rx_ops((*(p2p_soc_obj)).soc, ((1 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register mgmt rx callback, status:%d\0".as_ptr()) as *const u8), ((b"p2p_execute_roc_req\0".as_ptr()) as *const u8), status);
    }
    return status;
    0 as u32
}

// source line 521
unsafe extern "C" fn p2p_find_roc_ctx(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut cookie: u64) -> *mut p2p_roc_context {
    let mut curr_roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK, cookie:%llx\0".as_ptr()) as *const u8), p2p_soc_obj, cookie);
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        curr_roc_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut p2p_roc_context) };
        if ((((curr_roc_ctx) as u64)) == (cookie)) {
            return curr_roc_ctx;
        }
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
}

// source line 551
unsafe extern "C" fn p2p_process_scan_start_evt(mut roc_ctx: *mut p2p_roc_context) -> u32 {
    (*(roc_ctx)).roc_state = (((2 as i32)) as u32);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"scan started, scan id:%d\0".as_ptr()) as *const u8), (*(roc_ctx)).scan_id);
    return (0 as u32);
}

// source line 570
unsafe extern "C" fn p2p_process_ready_on_channel_evt(mut roc_ctx: *mut p2p_roc_context) -> u32 {
    let mut cookie: u64 = 0 as u64;
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    p2p_soc_obj = (*(roc_ctx)).p2p_soc_obj;
    (*(roc_ctx)).roc_state = (((3 as i32)) as u32);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"scan_id:%d, roc_state:%d\0".as_ptr()) as *const u8), (*(roc_ctx)).scan_id, (*(roc_ctx)).roc_state);
    status = qdf_mc_timer_start((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s), (((*(roc_ctx)).duration).wrapping_add((((10 as i32)) as u32))));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remain on Channel timer start failed\0".as_ptr()) as *const u8), ((b"p2p_process_ready_on_channel_evt\0".as_ptr()) as *const u8));
    }
    if (((*(roc_ctx)).roc_type) == ((0 as u32))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"user required roc, send roc event\0".as_ptr()) as *const u8));
        status = p2p_send_roc_event(roc_ctx, (0 as u32));
    }
    cookie = ((roc_ctx) as u64);
    p2p_ready_to_tx_frame(p2p_soc_obj, cookie);
    return status;
}

// source line 608
unsafe extern "C" fn p2p_process_scan_complete_evt(mut roc_ctx: *mut p2p_roc_context) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut size: u32 = 0 as u32;
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (*(roc_ctx)).p2p_soc_obj;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev_id:%d scan_id:%d\0".as_ptr()) as *const u8), (*(roc_ctx)).vdev_id, (*(roc_ctx)).scan_id);
    qdf_runtime_pm_allow_suspend((((&raw mut (*(p2p_soc_obj)).roc_runtime_lock)) as *mut qdf_runtime_lock));
    status = qdf_mc_timer_stop_sync((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop roc timer\0".as_ptr()) as *const u8), ((b"p2p_process_scan_complete_evt\0".as_ptr()) as *const u8));
    }
    status = qdf_mc_timer_destroy((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy roc timer\0".as_ptr()) as *const u8), ((b"p2p_process_scan_complete_evt\0".as_ptr()) as *const u8));
    }
    status = p2p_mgmt_rx_ops((*(p2p_soc_obj)).soc, ((0 as i32)) != 0);
    (*(p2p_soc_obj)).cur_roc_vdev_id = (4294967295 as u32);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister mgmt rx callback\0".as_ptr()) as *const u8), ((b"p2p_process_scan_complete_evt\0".as_ptr()) as *const u8));
    }
    if (((*(roc_ctx)).roc_type) == ((0 as u32))) {
        status = p2p_send_roc_event(roc_ctx, (((1 as i32)) as u32));
    }
    p2p_destroy_roc_ctx(roc_ctx, ((0 as i32)) != 0, ((1 as i32)) != 0);
    qdf_event_set((((&raw mut (*(p2p_soc_obj)).cleanup_roc_done)) as *mut qdf_evt));
    size = qdf_list_size((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s));
    if ((size) > ((0 as u32))) {
        status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), (((&raw mut (next_node))) as *mut *mut list_head));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to peek roc req from front, status %d\0".as_ptr()) as *const u8), ((b"p2p_process_scan_complete_evt\0".as_ptr()) as *const u8), status);
            return status;
        }
        roc_ctx = { {
}
(((((((next_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut p2p_roc_context) };
        status = p2p_execute_roc_req(roc_ctx);
    }
    return status;
}

// source line 659
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_mgmt_rx_action_ops(mut psoc: *mut wlan_objmgr_psoc, mut isregister: bool) -> u32 {
    let mut frm_cb_info: [mgmt_txrx_mgmt_frame_cb_info; 2] = core::mem::zeroed::<[mgmt_txrx_mgmt_frame_cb_info; 2]>();
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"psoc:%pK, is register rx:%d\0".as_ptr()) as *const u8), psoc, ((isregister) as i32));
    ((*((((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info)).wrapping_offset(((0 as i32)) as isize))).frm_type = (31 as i32);
    ((*((((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info)).wrapping_offset(((0 as i32)) as isize))).mgmt_rx_cb = Some(tgt_p2p_mgmt_frame_rx_cb);
    ((*((((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info)).wrapping_offset(((1 as i32)) as isize))).frm_type = (28 as i32);
    ((*((((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info)).wrapping_offset(((1 as i32)) as isize))).mgmt_rx_cb = Some(tgt_p2p_mgmt_frame_rx_cb);
    if isregister {
        status = wlan_mgmt_txrx_register_rx_cb(psoc, (((5 as i32)) as u32), (((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info), (((2 as i32)) as u8));
    } else {
        status = wlan_mgmt_txrx_deregister_rx_cb(psoc, (((5 as i32)) as u32), (((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info), (((2 as i32)) as u8));
    }
    return status;
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_find_current_roc_ctx(mut p2p_soc_obj: *mut p2p_soc_priv_obj) -> *mut p2p_roc_context {
    let mut roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        roc_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut p2p_roc_context) };
        if (((*(roc_ctx)).roc_state) != ((0 as u32))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK, roc ctx:%pK, vdev_id:%d, scan_id:%d, tx ctx:%pK, freq:%d, phy_mode:%d, duration:%d, roc_type:%d, roc_state:%d\0".as_ptr()) as *const u8), (*(roc_ctx)).p2p_soc_obj, roc_ctx, (*(roc_ctx)).vdev_id, (*(roc_ctx)).scan_id, (*(roc_ctx)).tx_ctx, (*(roc_ctx)).chan_freq, (((*(roc_ctx)).phy_mode) as i32), (*(roc_ctx)).duration, (*(roc_ctx)).roc_type, (*(roc_ctx)).roc_state);
            return roc_ctx;
        }
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
}

// source line 713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_find_roc_by_tx_ctx(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut cookie: u64) -> *mut p2p_roc_context {
    let mut curr_roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK, cookie:%llx\0".as_ptr()) as *const u8), p2p_soc_obj, cookie);
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        curr_roc_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut p2p_roc_context) };
        if (((((*(curr_roc_ctx)).tx_ctx) as u64)) == (cookie)) {
            return curr_roc_ctx;
        }
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
}

// source line 735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_find_roc_by_chan_freq(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut chan_freq: u32) -> *mut p2p_roc_context {
    let mut roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        roc_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut p2p_roc_context) };
        if (((*(roc_ctx)).chan_freq) == (chan_freq)) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK, roc ctx:%pK, vdev_id:%d, scan_id:%d, tx ctx:%pK, freq:%d, phy_mode:%d, duration:%d, roc_type:%d, roc_state:%d\0".as_ptr()) as *const u8), (*(roc_ctx)).p2p_soc_obj, roc_ctx, (*(roc_ctx)).vdev_id, (*(roc_ctx)).scan_id, (*(roc_ctx)).tx_ctx, (*(roc_ctx)).chan_freq, (((*(roc_ctx)).phy_mode) as i32), (*(roc_ctx)).duration, (*(roc_ctx)).roc_type, (*(roc_ctx)).roc_state);
            return roc_ctx;
        }
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
}

// source line 767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_restart_roc_timer(mut roc_ctx: *mut p2p_roc_context) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s)))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"roc restart duration:%d\0".as_ptr()) as *const u8), (*(roc_ctx)).duration);
        status = qdf_mc_timer_stop_sync((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop roc timer\0".as_ptr()) as *const u8), ((b"p2p_restart_roc_timer\0".as_ptr()) as *const u8));
            return status;
        }
        status = qdf_mc_timer_start((((&raw mut (*(roc_ctx)).roc_timer)) as *mut qdf_mc_timer_s), (*(roc_ctx)).duration);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remain on Channel timer start failed\0".as_ptr()) as *const u8), ((b"p2p_restart_roc_timer\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_cleanup_roc(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut vdev: *mut wlan_objmgr_vdev, mut sync: bool) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut param: *mut p2p_cleanup_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_cleanup_param);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_cleanup_roc\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p_soc_obj:%pK, vdev:%pK, sync:%d\0".as_ptr()) as *const u8), p2p_soc_obj, vdev, ((sync) as i32));
    param = ((__qdf_mem_malloc((16u64), ((b"p2p_cleanup_roc\0".as_ptr()) as *const u8), (((805 as i32)) as u32))) as *mut p2p_cleanup_param);
    if (!(!(param).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(param)).p2p_soc_obj = p2p_soc_obj;
    if !(vdev).is_null() {
        vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    } else {
        vdev_id = (4294967295 as u32);
    }
    (*(param)).vdev_id = vdev_id;
    qdf_event_reset((((&raw mut (*(p2p_soc_obj)).cleanup_roc_done)) as *mut qdf_evt));
    (msg).r#type = (((4 as i32)) as u16);
    (msg).bodyptr = ((param) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_cmd);
    status = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (821 as i32), ((b"p2p_cleanup_roc\0".as_ptr()) as *const u8));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((param) as *mut core::ffi::c_void));
        return status;
    }
    if (!(sync)) {
        return status;
    }
    status = qdf_wait_single_event((((&raw mut (*(p2p_soc_obj)).cleanup_roc_done)) as *mut qdf_evt), (((2000 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for cleanup roc timeout, %d\0".as_ptr()) as *const u8), ((b"p2p_cleanup_roc\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_cleanup_roc_queue(mut param: *mut p2p_cleanup_param) -> u32 {
    let mut vdev_id: u32 = 0 as u32;
    let mut count: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    if (((!(!(param).is_null()))) || ((!(!((*(param)).p2p_soc_obj).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cleanup param\0".as_ptr()) as *const u8), ((b"p2p_process_cleanup_roc_queue\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p2p_soc_obj = (*(param)).p2p_soc_obj;
    vdev_id = (*(param)).vdev_id;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"clean up idle roc request, roc queue size:%d, vdev id:%d\0".as_ptr()) as *const u8), qdf_list_size((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s)), vdev_id);
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        roc_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut p2p_roc_context) };
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK, roc ctx:%pK, vdev_id:%d, scan_id:%d, tx ctx:%pK, freq:%d, phy_mode:%d, duration:%d, roc_type:%d, roc_state:%d\0".as_ptr()) as *const u8), (*(roc_ctx)).p2p_soc_obj, roc_ctx, (*(roc_ctx)).vdev_id, (*(roc_ctx)).scan_id, (*(roc_ctx)).tx_ctx, (*(roc_ctx)).chan_freq, (((*(roc_ctx)).phy_mode) as i32), (*(roc_ctx)).duration, (*(roc_ctx)).roc_type, (*(roc_ctx)).roc_state);
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
        if (((((*(roc_ctx)).roc_state) == ((0 as u32)))) && (((((vdev_id) == ((4294967295 as u32)))) || (((vdev_id) == ((*(roc_ctx)).vdev_id)))))) {
            ret = qdf_list_remove_node((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), ((roc_ctx) as *mut list_head));
            if ((ret) == ((0 as u32))) {
                __qdf_mem_free(((roc_ctx) as *mut core::ffi::c_void));
            } else {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to remove roc ctx from queue\0".as_ptr()) as *const u8), ((b"p2p_process_cleanup_roc_queue\0".as_ptr()) as *const u8));
            }
        }
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"clean up started roc request, roc queue size:%d\0".as_ptr()) as *const u8), qdf_list_size((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s)));
    status = qdf_list_peek_front((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), (((&raw mut (p_node))) as *mut *mut list_head));
    '__kf_loop_2: while (((0 as u32)) == (status)) {
        roc_ctx = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut p2p_roc_context) };
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK, roc ctx:%pK, vdev_id:%d, scan_id:%d, tx ctx:%pK, freq:%d, phy_mode:%d, duration:%d, roc_type:%d, roc_state:%d\0".as_ptr()) as *const u8), (*(roc_ctx)).p2p_soc_obj, roc_ctx, (*(roc_ctx)).vdev_id, (*(roc_ctx)).scan_id, (*(roc_ctx)).tx_ctx, (*(roc_ctx)).chan_freq, (((*(roc_ctx)).phy_mode) as i32), (*(roc_ctx)).duration, (*(roc_ctx)).roc_type, (*(roc_ctx)).roc_state);
        status = qdf_list_peek_next((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), p_node, (((&raw mut (p_node))) as *mut *mut list_head));
        if (((((*(roc_ctx)).roc_state) != ((0 as u32)))) && (((((vdev_id) == ((4294967295 as u32)))) || (((vdev_id) == ((*(roc_ctx)).vdev_id)))))) {
            if (((*(roc_ctx)).roc_state) != ((((4 as i32)) as u32))) {
                p2p_execute_cancel_roc_req(roc_ctx);
            }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"count %d\0".as_ptr()) as *const u8), ((count) as i32));
    if (!((count) != 0)) {
        qdf_event_set((((&raw mut (*(p2p_soc_obj)).cleanup_roc_done)) as *mut qdf_evt));
    }
    return (0 as u32);
}

// source line 923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_roc_req(mut roc_ctx: *mut p2p_roc_context) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut curr_roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut status: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    p2p_soc_obj = (*(roc_ctx)).p2p_soc_obj;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc obj:%pK, roc ctx:%pK, vdev_id:%d, scan_id:%d, tx_ctx:%pK, freq:%d, phy_mode:%d, duration:%d, roc_type:%d, roc_state:%d\0".as_ptr()) as *const u8), p2p_soc_obj, roc_ctx, (*(roc_ctx)).vdev_id, (*(roc_ctx)).scan_id, (*(roc_ctx)).tx_ctx, (*(roc_ctx)).chan_freq, (((*(roc_ctx)).phy_mode) as i32), (*(roc_ctx)).duration, (*(roc_ctx)).roc_type, (*(roc_ctx)).roc_state);
    status = qdf_list_insert_back((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), (((&raw mut (*(roc_ctx)).node)) as *mut list_head));
    if (((0 as u32)) != (status)) {
        p2p_destroy_roc_ctx(roc_ctx, ((1 as i32)) != 0, ((0 as i32)) != 0);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Failed to insert roc req, status %d\0".as_ptr()) as *const u8), status);
        return status;
    }
    size = qdf_list_size((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s));
    if ((size) == ((((1 as i32)) as u32))) {
        status = p2p_execute_roc_req(roc_ctx);
    } else {
        if ((size) > ((((1 as i32)) as u32))) {
            curr_roc_ctx = p2p_find_current_roc_ctx(p2p_soc_obj);
        }
    }
    return status;
}

// source line 959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_cancel_roc_req(mut cancel_roc_ctx: *mut cancel_roc_context) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut curr_roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut status: u32 = 0 as u32;
    p2p_soc_obj = (*(cancel_roc_ctx)).p2p_soc_obj;
    curr_roc_ctx = p2p_find_roc_ctx(p2p_soc_obj, (*(cancel_roc_ctx)).cookie);
    if (!(!(curr_roc_ctx).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Failed to find roc req by cookie, cookie %llx\0".as_ptr()) as *const u8), (*(cancel_roc_ctx)).cookie);
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"roc ctx:%pK vdev_id:%d, scan_id:%d, roc_type:%d, roc_state:%d opmode:%d\0".as_ptr()) as *const u8), curr_roc_ctx, (*(curr_roc_ctx)).vdev_id, (*(curr_roc_ctx)).scan_id, (*(curr_roc_ctx)).roc_type, (*(curr_roc_ctx)).roc_state, (*(curr_roc_ctx)).opmode);
    if (((*(curr_roc_ctx)).roc_state) == ((0 as u32))) {
        status = p2p_destroy_roc_ctx(curr_roc_ctx, ((1 as i32)) != 0, ((1 as i32)) != 0);
    } else {
        if (((*(curr_roc_ctx)).roc_state) == ((((4 as i32)) as u32))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Receive cancel roc req when roc req is canceling, cookie %llx\0".as_ptr()) as *const u8), (*(cancel_roc_ctx)).cookie);
            status = (0 as u32);
        } else {
            status = p2p_execute_cancel_roc_req(curr_roc_ctx);
        }
    }
    return status;
}

// source line 995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_scan_event_cb(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event, mut arg: *mut core::ffi::c_void) {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut curr_roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, scan event:%d flag:%d\0".as_ptr()) as *const u8), arg, (*(event)).r#type, (*(event)).flag);
    p2p_soc_obj = ((arg) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid P2P context\0".as_ptr()) as *const u8), ((b"p2p_scan_event_cb\0".as_ptr()) as *const u8));
        return;
    }
    curr_roc_ctx = p2p_find_current_roc_ctx(p2p_soc_obj);
    if (!(!(curr_roc_ctx).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find valid P2P roc context\0".as_ptr()) as *const u8), ((b"p2p_scan_event_cb\0".as_ptr()) as *const u8));
        return;
    }
    if (((!(((((((*(event)).flag) as u64)) & ((1 as u64)))) != 0))) && ((((*(curr_roc_ctx)).opmode) == ((((7 as i32)) as u32))))) {
        (*(curr_roc_ctx)).flag = (0 as u32);
        (*(curr_roc_ctx)).flag = (((((1 as u64)) | ((((*(curr_roc_ctx)).flag) as u64)))) as u32);
    } else {
        (*(curr_roc_ctx)).flag = (*(event)).flag;
    }
    qdf_mtrace((((21 as i32)) as u32), (((78 as i32)) as u32), (((*(event)).r#type) as u16), (((*(event)).vdev_id) as u8), (*(event)).scan_id);
    match (((*(event)).r#type) as i128) {
        0 => '__kf_sw_1: {
            p2p_process_scan_start_evt(curr_roc_ctx);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            p2p_process_ready_on_channel_evt(curr_roc_ctx);
            break '__kf_sw_1;
        },
        1 | 4 | 6 => '__kf_sw_1: {
            p2p_process_scan_complete_evt(curr_roc_ctx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"drop scan event, %d\0".as_ptr()) as *const u8), (*(event)).r#type);
        },
    }
}

