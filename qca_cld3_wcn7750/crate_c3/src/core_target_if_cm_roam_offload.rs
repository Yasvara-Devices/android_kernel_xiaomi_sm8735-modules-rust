// ===========================================================================
// LAYER 1: Module Core Logic — target_if_cm_roam_offload
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/connection_mgr/src/target_if_cm_roam_offload.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 38
unsafe extern "C" fn target_if_cm_roam_get_wmi_handle_from_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wmi_unified {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_get_wmi_handle_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    wmi_handle = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_get_wmi_handle_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    return wmi_handle;
}

// source line 68
unsafe extern "C" fn target_if_cm_roam_send_vdev_set_pcl_cmd(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut set_pcl_req) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut params: set_pcl_cmd_params = core::mem::zeroed::<set_pcl_cmd_params>();
    wmi_handle = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    (params).weights = (((&raw mut (*(req)).chan_weights)) as *mut wmi_pcl_chan_weights);
    (params).vdev_id = (*(req)).vdev_id;
    return wmi_unified_vdev_set_pcl_cmd(wmi_handle, (((&raw mut (params))) as *mut set_pcl_cmd_params));
}

// source line 92
unsafe extern "C" fn target_if_cm_roam_send_roam_invoke_cmd(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut roam_invoke_req) -> u32 {
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_roam_invoke_cmd(wmi_handle, req);
}

// source line 111
unsafe extern "C" fn target_if_cm_roam_send_roam_sync_complete(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_roam_sync_complete\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_roam_synch_complete_cmd(wmi_handle, wlan_vdev_get_id(vdev));
    target_if_allow_pm_after_roam_sync(psoc);
    return status;
}

// source line 144
unsafe extern "C" fn target_if_roam_set_param(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut roam_param: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    (roam_param).vdev_id = ((vdev_id) as u32);
    (roam_param).param_id = param_id;
    (roam_param).param_value = param_value;
    return wmi_unified_roam_set_param_send(wmi_handle, (((&raw mut (roam_param))) as *mut vdev_set_params));
}

// source line 166
unsafe extern "C" fn target_if_cm_roam_rt_stats_config(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut rstats_config: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    status = target_if_roam_set_param(wmi_handle, vdev_id, (((1 as i32)) as u32), ((rstats_config) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMI_ROAM_PARAM_ROAM_EVENTS_CONFIG\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_rt_stats_config\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 198
unsafe extern "C" fn target_if_cm_roam_mcc_disallow(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut is_mcc_disallowed: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    status = target_if_roam_set_param(wmi_handle, vdev_id, (((7 as i32)) as u32), ((is_mcc_disallowed) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set roam mcc disallow\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_mcc_disallow\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 230
unsafe extern "C" fn target_if_cm_roam_linkspeed_state(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut is_linkspeed_good: bool) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    status = target_if_roam_set_param(wmi_handle, vdev_id, (((2 as i32)) as u32), ((is_linkspeed_good) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMI_ROAM_PARAM_LINKSPEED_STATE\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_linkspeed_state\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 270
unsafe extern "C" fn target_if_cm_roam_vendor_handoff_config(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut param_id: u32) -> u32 {
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_roam_vendor_handoff_req_cmd(wmi_handle, vdev_id, param_id);
}

// source line 290
unsafe extern "C" fn target_if_cm_roam_register_vendor_handoff_ops(mut tx_ops: *mut wlan_cm_roam_tx_ops) {
    (*(tx_ops)).send_roam_vendor_handoff_config = Some(target_if_cm_roam_vendor_handoff_config);
}

// source line 312
#[inline(always)]
unsafe extern "C" fn target_if_cm_roam_register_linkspeed_state(mut tx_ops: *mut wlan_cm_roam_tx_ops) {
    (*(tx_ops)).send_roam_linkspeed_state = Some(target_if_cm_roam_linkspeed_state);
}

// source line 333
unsafe extern "C" fn target_if_cm_roam_ho_delay_config(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut roam_ho_delay: u16) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    status = target_if_roam_set_param(wmi_handle, vdev_id, (((4 as i32)) as u32), ((roam_ho_delay) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMI_ROAM_PARAM_ROAM_HO_DELAY_RUNTIME_CONFIG\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_ho_delay_config\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 367
unsafe extern "C" fn target_if_cm_exclude_rm_partial_scan_freq(mut vdev: *mut wlan_objmgr_vdev, mut exclude_rm_partial_scan_freq: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    status = target_if_roam_set_param(wmi_handle, vdev_id, (((5 as i32)) as u32), ((exclude_rm_partial_scan_freq) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMI_ROAM_PARAM_ROAM_CONTROL_FULL_SCAN_CHANNEL_OPTIMIZATION\0".as_ptr()) as *const u8), ((b"target_if_cm_exclude_rm_partial_scan_freq\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 402
unsafe extern "C" fn target_if_cm_roam_full_scan_6ghz_on_disc(mut vdev: *mut wlan_objmgr_vdev, mut roam_full_scan_6ghz_on_disc: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    status = target_if_roam_set_param(wmi_handle, vdev_id, (((6 as i32)) as u32), ((roam_full_scan_6ghz_on_disc) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMI_ROAM_PARAM_ROAM_CONTROL_FULL_SCAN_6GHZ_PSC_ONLY_WITH_RNR\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_full_scan_6ghz_on_disc\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 434
unsafe extern "C" fn target_if_cm_roam_rssi_diff_6ghz(mut vdev: *mut wlan_objmgr_vdev, mut roam_rssi_diff_6ghz: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    status = target_if_roam_set_param(wmi_handle, vdev_id, (((8 as i32)) as u32), ((roam_rssi_diff_6ghz) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMI_ROAM_PARAM_ROAM_RSSI_BOOST_FOR_6GHZ_CAND_AP\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_rssi_diff_6ghz\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 469
unsafe extern "C" fn target_if_cm_roam_rssi_delta_6ghz_to_non_6ghz(mut vdev: *mut wlan_objmgr_vdev, mut roam_rssi_delta_6ghz_to_non_6ghz: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    status = target_if_roam_set_param(wmi_handle, vdev_id, (((12 as i32)) as u32), ((roam_rssi_delta_6ghz_to_non_6ghz) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMI_ROAM_PARAM_ROAM_RSSI_PENALTY_FOR_NON_6GHZ_CAND_AP\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_rssi_delta_6ghz_to_non_6ghz\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 507
unsafe extern "C" fn target_if_cm_roam_scan_offload_rssi_params(mut vdev: *mut wlan_objmgr_vdev, mut roam_rssi_params: *mut wlan_roam_offload_scan_rssi_params) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    status = target_if_cm_roam_scan_offload_rssi_thresh(wmi_handle, roam_rssi_params);
    return status;
}

// source line 525
unsafe extern "C" fn target_if_check_hi_rssi_5ghz_support(mut wmi_handle: *mut wmi_unified, mut roam_rssi_params: *mut wlan_roam_offload_scan_rssi_params) {
    if ((((((*(roam_rssi_params)).flags) & ((((1 as i32)) as u32)))) != 0) && ((((wmi_service_enabled(wmi_handle, (((303 as i32)) as u32))) as i32)) != 0)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"FW supports Hi RSSI roam in 5 GHz\0".as_ptr()) as *const u8));
        { let __lp = ((&raw mut (*(roam_rssi_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(roam_rssi_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 543
unsafe extern "C" fn target_if_cm_roam_register_lfr3_ops(mut tx_ops: *mut wlan_cm_roam_tx_ops) {
    (*(tx_ops)).send_vdev_set_pcl_cmd = Some(target_if_cm_roam_send_vdev_set_pcl_cmd);
    (*(tx_ops)).send_roam_invoke_cmd = Some(target_if_cm_roam_send_roam_invoke_cmd);
    (*(tx_ops)).send_roam_sync_complete_cmd = Some(target_if_cm_roam_send_roam_sync_complete);
    (*(tx_ops)).send_roam_rt_stats_config = Some(target_if_cm_roam_rt_stats_config);
    (*(tx_ops)).send_roam_ho_delay_config = Some(target_if_cm_roam_ho_delay_config);
    (*(tx_ops)).send_roam_mcc_disallow = Some(target_if_cm_roam_mcc_disallow);
    (*(tx_ops)).send_exclude_rm_partial_scan_freq = Some(target_if_cm_exclude_rm_partial_scan_freq);
    (*(tx_ops)).send_roam_full_scan_6ghz_on_disc = Some(target_if_cm_roam_full_scan_6ghz_on_disc);
    (*(tx_ops)).send_roam_scan_offload_rssi_params = Some(target_if_cm_roam_scan_offload_rssi_params);
    target_if_cm_roam_register_vendor_handoff_ops(tx_ops);
    target_if_cm_roam_register_linkspeed_state(tx_ops);
}

// source line 631
unsafe extern "C" fn target_if_vdev_set_param(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut param: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    if (!(target_if_is_vdev_valid(((vdev_id) as u8)))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is invalid, reject the req: param id %d val %d\0".as_ptr()) as *const u8), ((b"target_if_vdev_set_param\0".as_ptr()) as *const u8), vdev_id, param_id, param_value);
        return (((4 as i32)) as u32);
    }
    (param).vdev_id = vdev_id;
    (param).param_id = param_id;
    (param).param_value = param_value;
    return wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (param))) as *mut vdev_set_params));
}

// source line 649
unsafe extern "C" fn target_if_cm_roam_scan_offload_mode(mut wmi_handle: *mut wmi_unified, mut rso_mode_cfg: *mut wlan_roam_scan_offload_params) -> u32 {
    return wmi_unified_roam_scan_offload_mode_cmd(wmi_handle, rso_mode_cfg);
}

// source line 658
unsafe extern "C" fn target_if_check_index_setparam(mut param: *mut dev_set_param, mut paramid: u32, mut paramvalue: u32, mut index: u8, mut n_params: u8) -> u32 {
    if ((((index) as i32)) >= (((n_params) as i32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Index:%d OOB to fill param\0".as_ptr()) as *const u8), ((b"target_if_check_index_setparam\0".as_ptr()) as *const u8), ((index) as i32));
        return (((16 as i32)) as u32);
    }
    ((*(param).wrapping_offset((index) as isize))).param_id = paramid;
    ((*(param).wrapping_offset((index) as isize))).param_value = paramvalue;
    return (0 as u32);
}

// source line 689
unsafe extern "C" fn target_if_cm_roam_scan_bmiss_cnt(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_beacon_miss_cnt) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut setparam: [dev_set_param; 2] = core::mem::zeroed::<[dev_set_param; 2]>();
    let mut params: set_multiple_pdev_vdev_param = core::mem::zeroed::<set_multiple_pdev_vdev_param>();
    let mut index: u8 = 0 as u8;
    '__lbl_error: {
        params = core::mem::zeroed::<set_multiple_pdev_vdev_param>();
        index = (0 as u8);
        __qdf_trace_noop((((73 as i32)) as u32), ((b"vdev_id:%d, first_bcnt: %d, final_bcnt: %d\0".as_ptr()) as *const u8), (*(req)).vdev_id, (((*(req)).roam_bmiss_first_bcnt) as i32), (((*(req)).roam_bmiss_final_bcnt) as i32));
        status = target_if_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((18 as i32)) as u32), (((*(req)).roam_bmiss_first_bcnt) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        status = target_if_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((19 as i32)) as u32), (((*(req)).roam_bmiss_final_bcnt) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        (params).param_type = (((1 as i32)) as u32);
        (params).dev_id = (((*(req)).vdev_id) as u8);
        (params).n_params = index;
        (params).params = (((&raw mut (setparam))) as *mut dev_set_param);
        status = wmi_unified_multiple_vdev_param_send(wmi_handle, (((&raw mut (params))) as *mut set_multiple_pdev_vdev_param));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set bmiss first,final bcntset params\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_bmiss_cnt\0".as_ptr()) as *const u8));
        }
    } // label: error
    return status;
    0 as u32
}

// source line 748
unsafe extern "C" fn target_if_cm_roam_scan_bmiss_timeout(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_bmiss_timeout) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut bmiss_timeout_onwakeup: u8 = 0 as u8;
    let mut bmiss_timeout_onsleep: u8 = 0 as u8;
    let mut setparam: [dev_set_param; 2] = core::mem::zeroed::<[dev_set_param; 2]>();
    let mut params: set_multiple_pdev_vdev_param = core::mem::zeroed::<set_multiple_pdev_vdev_param>();
    let mut index: u8 = 0 as u8;
    '__lbl_error: {
        params = core::mem::zeroed::<set_multiple_pdev_vdev_param>();
        index = (0 as u8);
        vdev_id = (*(req)).vdev_id;
        bmiss_timeout_onwakeup = (*(req)).bmiss_timeout_onwakeup;
        bmiss_timeout_onsleep = (*(req)).bmiss_timeout_onsleep;
        __qdf_trace_noop((((73 as i32)) as u32), ((b"vdev_id %d bmiss_timeout_onwakeup: %dsec, bmiss_timeout_onsleep: %dsec\0".as_ptr()) as *const u8), vdev_id, ((bmiss_timeout_onwakeup) as i32), ((bmiss_timeout_onsleep) as i32));
        status = target_if_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((183 as i32)) as u32), (((*(req)).bmiss_timeout_onwakeup) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        status = target_if_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((184 as i32)) as u32), (((*(req)).bmiss_timeout_onsleep) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        (params).param_type = (((1 as i32)) as u32);
        (params).dev_id = (((*(req)).vdev_id) as u8);
        (params).n_params = index;
        (params).params = (((&raw mut (setparam))) as *mut dev_set_param);
        status = wmi_unified_multiple_vdev_param_send(wmi_handle, (((&raw mut (params))) as *mut set_multiple_pdev_vdev_param));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set bmiss first,final bcntset params\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_bmiss_timeout\0".as_ptr()) as *const u8));
        }
    } // label: error
    return status;
    0 as u32
}

// source line 803
unsafe extern "C" fn target_if_cm_roam_reason_vsie(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_reason_vsie_enable) {
    let mut status: u32 = target_if_vdev_set_param(wmi_handle, (*(req)).vdev_id, (((157 as i32)) as u32), (((*(req)).enable_roam_reason_vsie) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set vdev param %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_reason_vsie\0".as_ptr()) as *const u8), (157 as i32));
    }
}

// source line 827
unsafe extern "C" fn target_if_cm_roam_triggers(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_roam_triggers) -> u32 {
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(target_if_is_vdev_valid((((*(req)).vdev_id) as u8)))) {
        return (((4 as i32)) as u32);
    }
    return wmi_unified_set_roam_triggers(wmi_handle, req);
}

// source line 853
unsafe extern "C" fn target_if_cm_roam_scan_get_cckm_mode(mut vdev: *mut wlan_objmgr_vdev, mut auth_mode: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_offload_enable: bool = false;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_get_cckm_mode\0".as_ptr()) as *const u8));
        return (((7 as i32)) as u32);
    }
    wlan_mlme_get_roaming_offload(psoc, (((&raw mut (roam_offload_enable))) as *mut bool));
    if roam_offload_enable {
        return auth_mode;
    } else {
        return (((7 as i32)) as u32);
    }
    0 as u32
}

// source line 881
unsafe extern "C" fn target_if_cm_roam_disconnect_params(mut wmi_handle: *mut wmi_unified, mut command: u8, mut req: *mut wlan_roam_disconnect_params) {
    let mut status: u32 = 0 as u32;
    match ((((command) as i32)) as i128) {
        1 | 4 => '__kf_sw_1: {
            if (!((*(req)).enable)) {
                return;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(req)).enable = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    status = wmi_unified_send_disconnect_roam_params(wmi_handle, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send disconnect roam parameters\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_disconnect_params\0".as_ptr()) as *const u8));
    }
}

// source line 912
unsafe extern "C" fn target_if_cm_roam_idle_params(mut wmi_handle: *mut wmi_unified, mut command: u8, mut req: *mut wlan_roam_idle_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut db2dbm_enabled: bool = false;
    match ((((command) as i32)) as i128) {
        1 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(req)).enable = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    db2dbm_enabled = wmi_service_enabled(wmi_handle, (((171 as i32)) as u32));
    if (!(db2dbm_enabled)) {
        { let __lp = ((&raw mut (*(req)).conn_ap_min_rssi)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).conn_ap_min_rssi)) as *mut i32; let __old = *__lp; let __nv = (__old & ((255 as i32))); *__lp = __nv; __nv };
    }
    status = wmi_unified_send_idle_roam_params(wmi_handle, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send idle roam parameters\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_idle_params\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 989
unsafe extern "C" fn target_if_cm_roam_scan_offload_rssi_thresh(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_offload_scan_rssi_params) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut db2dbm_enabled: bool = wmi_service_enabled(wmi_handle, (((171 as i32)) as u32));
    if (!(db2dbm_enabled)) {
        { let __lp = ((&raw mut (*(req)).rssi_thresh)) as *mut i8; let __old = *__lp; let __nv = __old.wrapping_sub(((((96 as i32)).wrapping_neg()) as i8)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).rssi_thresh)) as *mut i8; let __old = *__lp; let __nv = (__old & ((((255 as i32)) as i8))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).hi_rssi_scan_rssi_ub)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).bg_scan_bad_rssi_thresh)) as *mut i8; let __old = *__lp; let __nv = __old.wrapping_sub(((((96 as i32)).wrapping_neg()) as i8)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).roam_data_rssi_threshold)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).good_rssi_threshold)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((((96 as i32)).wrapping_neg()) as u32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).good_rssi_threshold)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((255 as i32)) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = ((&raw mut (*(req)).hi_rssi_scan_rssi_ub)) as *mut i32; let __old = *__lp; let __nv = (__old & ((255 as i32))); *__lp = __nv; __nv };
    if (((*(req)).raise_rssi_thresh_5g) < (((96 as i32)).wrapping_neg())) {
        if db2dbm_enabled {
            (*(req)).penalty_threshold_5g = ((((128 as i32)).wrapping_neg()) as u32);
            (*(req)).boost_threshold_5g = (((127 as i32)) as u32);
        } else {
            (*(req)).penalty_threshold_5g = (0 as u32);
        }
    } else {
        if db2dbm_enabled {
            (*(req)).boost_threshold_5g = (((*(req)).raise_rssi_thresh_5g) as u32);
        } else {
            (*(req)).boost_threshold_5g = (((((((*(req)).raise_rssi_thresh_5g).wrapping_sub(((96 as i32)).wrapping_neg()))) & ((255 as i32)))) as u32);
        }
    }
    if (((*(req)).drop_rssi_thresh_5g) < (((96 as i32)).wrapping_neg())) {
        if db2dbm_enabled {
            (*(req)).penalty_threshold_5g = ((((128 as i32)).wrapping_neg()) as u32);
        } else {
            (*(req)).penalty_threshold_5g = (0 as u32);
        }
    } else {
        if db2dbm_enabled {
            (*(req)).penalty_threshold_5g = (((*(req)).drop_rssi_thresh_5g) as u32);
        } else {
            (*(req)).penalty_threshold_5g = (((((((*(req)).drop_rssi_thresh_5g).wrapping_sub(((96 as i32)).wrapping_neg()))) & ((255 as i32)))) as u32);
        }
    }
    if (*(req)).early_stop_scan_enable {
        if (!(db2dbm_enabled)) {
            { let __lp = ((&raw mut (*(req)).roam_earlystop_thres_min)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(req)).roam_earlystop_thres_max)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        }
    } else {
        if db2dbm_enabled {
            (*(req)).roam_earlystop_thres_min = ((128 as i32)).wrapping_neg();
            (*(req)).roam_earlystop_thres_max = ((128 as i32)).wrapping_neg();
        } else {
            (*(req)).roam_earlystop_thres_min = (0 as i32);
            (*(req)).roam_earlystop_thres_max = (0 as i32);
        }
    }
    if ((*(req)).hi_rssi_scan_rssi_delta) != 0 {
        target_if_check_hi_rssi_5ghz_support(wmi_handle, req);
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"RSO_CFG: vdev %d: db2dbm enabled:%d, good_rssi_threshold:%d, early_stop_thresholds en:%d, min:%d, max:%d, roam_scan_rssi_thresh:%d, roam_rssi_thresh_diff:%d\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32), ((db2dbm_enabled) as i32), (*(req)).good_rssi_threshold, (((*(req)).early_stop_scan_enable) as i32), (*(req)).roam_earlystop_thres_min, (*(req)).roam_earlystop_thres_max, (((*(req)).rssi_thresh) as i32), (((*(req)).rssi_thresh_diff) as i32));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"RSO_CFG: hirssi max cnt:%d, delta:%d, hirssi upper bound:%d, dense rssi thresh offset:%d, dense min aps cnt:%d, traffic_threshold:%d, dense_status:%d\0".as_ptr()) as *const u8), (*(req)).hi_rssi_scan_max_count, (*(req)).hi_rssi_scan_rssi_delta, (*(req)).hi_rssi_scan_rssi_ub, (*(req)).dense_rssi_thresh_offset, (*(req)).dense_min_aps_cnt, (*(req)).traffic_threshold, (*(req)).initial_dense_status);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"RSO_CFG: raise rssi threshold 5g:%d, drop rssi threshold 5g:%d, penalty threshold 5g:%d, boost threshold 5g:%d\0".as_ptr()) as *const u8), (*(req)).raise_rssi_thresh_5g, (*(req)).drop_rssi_thresh_5g, (*(req)).penalty_threshold_5g, (*(req)).boost_threshold_5g);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"RSO_CFG: raise factor 5g:%d, drop factor 5g:%d, max raise rssi 5g:%d, max drop rssi 5g:%d, rssi threshold offset 5g:%d\0".as_ptr()) as *const u8), (((*(req)).raise_factor_5g) as i32), (((*(req)).raise_factor_5g) as i32), (*(req)).max_raise_rssi_5g, (*(req)).max_drop_rssi_5g, (*(req)).rssi_thresh_offset_5g);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"RSO_CFG: BG Scan Bad RSSI:%d, bitmap:0x%x Offset for 2G to 5G Roam:%d\0".as_ptr()) as *const u8), (((*(req)).bg_scan_bad_rssi_thresh) as i32), (*(req)).bg_scan_client_bitmap, (((*(req)).roam_bad_rssi_thresh_offset_2g) as i32));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"RSO_CFG: Roam data rssi triggers:0x%x, threshold:%d, rx time:%d\0".as_ptr()) as *const u8), (*(req)).roam_data_rssi_threshold_triggers, (*(req)).roam_data_rssi_threshold, (*(req)).rx_data_inactivity_time);
    status = wmi_unified_roam_scan_offload_rssi_thresh_cmd(wmi_handle, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_scan_offload_rssi_thresh_cmd failed %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_offload_rssi_thresh\0".as_ptr()) as *const u8), status);
        return status;
    }
    return status;
}

// source line 1122
unsafe extern "C" fn target_if_cm_roam_scan_offload_scan_period(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_scan_period_params) -> u32 {
    if (!(target_if_is_vdev_valid((((*(req)).vdev_id) as u8)))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id:%d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_offload_scan_period\0".as_ptr()) as *const u8), (*(req)).vdev_id);
        return (((16 as i32)) as u32);
    }
    return wmi_unified_roam_scan_offload_scan_period(wmi_handle, req);
}

// source line 1146
unsafe extern "C" fn target_if_cm_roam_scan_offload_ap_profile(mut vdev: *mut wlan_objmgr_vdev, mut wmi_handle: *mut wmi_unified, mut req: *mut ap_profile_params) -> u32 {
    let mut rsn_authmode: u32 = 0 as u32;
    let mut db2dbm_enabled: bool = false;
    if (!(target_if_is_vdev_valid((*(req)).vdev_id))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id:%d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_offload_ap_profile\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    rsn_authmode = ((*(req)).profile).rsn_authmode;
    if ((((rsn_authmode) == ((((17 as i32)) as u32)))) || (((rsn_authmode) == ((((18 as i32)) as u32))))) {
        ((*(req)).profile).rsn_authmode = target_if_cm_roam_scan_get_cckm_mode(vdev, rsn_authmode);
    }
    db2dbm_enabled = wmi_service_enabled(wmi_handle, (((171 as i32)) as u32));
    if (!((((*(req)).profile).rssi_abs_thresh) != 0)) {
        if db2dbm_enabled {
            ((*(req)).profile).rssi_abs_thresh = ((((128 as i32)).wrapping_neg()) as u32);
        }
    } else {
        if (!(db2dbm_enabled)) {
            { let __lp = ((&raw mut ((*(req)).profile).rssi_abs_thresh)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((((96 as i32)).wrapping_neg()) as u32)); *__lp = __nv; __nv };
        }
    }
    if (!(db2dbm_enabled)) {
        { let __lp = ((&raw mut ((*((((&raw mut (*(req)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((0 as i32)) as isize))).min_rssi)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*((((&raw mut (*(req)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((0 as i32)) as isize))).min_rssi)) as *mut i32; let __old = *__lp; let __nv = (__old & ((255 as i32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*((((&raw mut (*(req)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((1 as i32)) as isize))).min_rssi)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*((((&raw mut (*(req)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((1 as i32)) as isize))).min_rssi)) as *mut i32; let __old = *__lp; let __nv = (__old & ((255 as i32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*((((&raw mut (*(req)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((2 as i32)) as isize))).min_rssi)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*((((&raw mut (*(req)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((2 as i32)) as isize))).min_rssi)) as *mut i32; let __old = *__lp; let __nv = (__old & ((255 as i32))); *__lp = __nv; __nv };
    }
    return wmi_unified_send_roam_scan_offload_ap_cmd(wmi_handle, req);
}

// source line 1206
unsafe extern "C" fn target_if_cm_roam_scan_mawc_params(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_mawc_params) -> u32 {
    if (!(wmi_service_enabled(wmi_handle, (((171 as i32)) as u32)))) {
        { let __lp = ((&raw mut (*(req)).best_ap_rssi_threshold)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((((96 as i32)).wrapping_neg()) as u32)); *__lp = __nv; __nv };
    }
    return wmi_unified_roam_mawc_params_cmd(wmi_handle, req);
}

// source line 1226
unsafe extern "C" fn target_if_cm_roam_scan_filter(mut wmi_handle: *mut wmi_unified, mut command: u8, mut req: *mut wlan_roam_scan_filter_params) -> u32 {
    let mut status: u32 = (0 as u32);
    if (!(target_if_is_vdev_valid(((*(req)).filter_params).vdev_id))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id:%d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_scan_filter\0".as_ptr()) as *const u8), ((((*(req)).filter_params).vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    if ((((command) as i32)) != ((2 as i32))) {
        match (((((*(req)).reason) as i32)) as i128) {
            29 | 26 | 27 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            40 => '__kf_sw_1: {
                if ((((command) as i32)) == ((1 as i32))) {
                    { let __lp = ((&raw mut ((*(req)).filter_params).op_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((24 as i32)) as u32))); *__lp = __nv; __nv };
                } else {
                    __qdf_trace_noop((((73 as i32)) as u32), ((b"Roam Filter need not be sent\0".as_ptr()) as *const u8));
                    return (0 as u32);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                if ((((command) as i32)) != ((1 as i32))) {
                    __qdf_trace_noop((((73 as i32)) as u32), ((b"Roam Filter need not be sent\0".as_ptr()) as *const u8));
                    return (0 as u32);
                }
            },
        }
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"RSO_CFG: vdev %d op_bitmap:0x%x num_rssi_rejection_ap:%d delta_rssi:%d\0".as_ptr()) as *const u8), ((((*(req)).filter_params).vdev_id) as i32), ((*(req)).filter_params).op_bitmap, ((*(req)).filter_params).num_rssi_rejection_ap, ((*(req)).filter_params).delta_rssi);
    status = wmi_unified_roam_scan_filter_cmd(wmi_handle, (((&raw mut (*(req)).filter_params)) as *mut roam_scan_filter_params));
    return status;
}

// source line 1281
unsafe extern "C" fn target_if_cm_roam_scan_btm_offload(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_btm_config) -> u32 {
    return wmi_unified_send_btm_config(wmi_handle, req);
}

// source line 1297
unsafe extern "C" fn target_if_cm_roam_offload_11k_params(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_11k_offload_params) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(wmi_service_enabled(wmi_handle, (((147 as i32)) as u32)))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW doesn't support 11k offload\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_offload_11k_params\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if ((((*(req)).offload_11k_bitmask) != 0) && ((!(((((*(req)).neighbor_report_params).ssid).length) != 0)))) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"SSID Len 0\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    status = wmi_unified_offload_11k_cmd(wmi_handle, req);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send 11k offload command\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_offload_11k_params\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 1333
unsafe extern "C" fn target_if_cm_roam_bss_load_config(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_bss_load_config) {
    let mut status: u32 = 0 as u32;
    let mut db2dbm_enabled: bool = wmi_service_enabled(wmi_handle, (((171 as i32)) as u32));
    if (!(db2dbm_enabled)) {
        { let __lp = ((&raw mut (*(req)).rssi_threshold_6ghz)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).rssi_threshold_6ghz)) as *mut i32; let __old = *__lp; let __nv = (__old & ((255 as i32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).rssi_threshold_5ghz)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).rssi_threshold_5ghz)) as *mut i32; let __old = *__lp; let __nv = (__old & ((255 as i32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).rssi_threshold_24ghz)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((96 as i32)).wrapping_neg()); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(req)).rssi_threshold_24ghz)) as *mut i32; let __old = *__lp; let __nv = (__old & ((255 as i32))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"RSO_CFG: bss load trig params vdev_id:%u threshold:%u sample_time:%u 5Ghz RSSI threshold:%d 2.4G rssi threshold:%d\0".as_ptr()) as *const u8), (*(req)).vdev_id, (*(req)).bss_load_threshold, (*(req)).bss_load_sample_time, (*(req)).rssi_threshold_5ghz, (*(req)).rssi_threshold_24ghz);
    status = wmi_unified_send_bss_load_config(wmi_handle, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send bss load trigger config command\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_bss_load_config\0".as_ptr()) as *const u8));
    }
}

// source line 1363
unsafe extern "C" fn target_if_get_wmi_roam_offload_flag(mut flag: u32) -> u32 {
    let mut roam_offload_flag: u32 = (0 as u32);
    if (((flag) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = roam_offload_flag; let __nv = (__old | ((((1 as i32)) as u32))); roam_offload_flag = __nv; __nv };
    }
    if (((flag) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = roam_offload_flag; let __nv = (__old | ((((2 as i32)) as u32))); roam_offload_flag = __nv; __nv };
    }
    if (((flag) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = roam_offload_flag; let __nv = (__old | ((((4 as i32)) as u32))); roam_offload_flag = __nv; __nv };
    }
    if (((flag) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = roam_offload_flag; let __nv = (__old | ((((8 as i32)) as u32))); roam_offload_flag = __nv; __nv };
    }
    if (((flag) & ((((32 as i32)) as u32)))) != 0 {
        { let __old = roam_offload_flag; let __nv = (__old | ((((16 as i32)) as u32))); roam_offload_flag = __nv; __nv };
    }
    return roam_offload_flag;
}

// source line 1395
unsafe extern "C" fn target_if_cm_roam_send_roam_init(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut wlan_roam_offload_init_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut flag: u32 = 0 as u32;
    wmi_handle = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    flag = target_if_get_wmi_roam_offload_flag((*(params)).roam_offload_flag);
    status = target_if_vdev_set_param(wmi_handle, (((*(params)).vdev_id) as u32), (((58 as i32)) as u32), flag);
    return status;
}

// source line 1421
unsafe extern "C" fn target_if_cm_roam_scan_rssi_change_cmd(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_rssi_change_params) -> u32 {
    return wmi_unified_roam_scan_offload_rssi_change_cmd(wmi_handle, params);
}

// source line 1443
unsafe extern "C" fn target_if_cm_roam_offload_chan_list(mut wmi_handle: *mut wmi_unified, mut rso_chan_info: *mut wlan_roam_scan_channel_list) -> u32 {
    return wmi_unified_roam_scan_offload_chan_list_cmd(wmi_handle, rso_chan_info);
}

// source line 1459
unsafe extern "C" fn target_if_cm_roam_send_time_sync_cmd(mut wmi_handle: *mut wmi_unified) {
    wmi_send_time_stamp_sync_cmd_tlv(wmi_handle);
    return;
}

// source line 1466
unsafe extern "C" fn target_if_cm_roam_oem_eht_mlo_bitmap(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut oem_eht_bitmap: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_oem_eht_mlo_bitmap\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return status;
    }
    status = wlan_mlme_get_oem_eht_mlo_config(psoc, (((&raw mut (oem_eht_bitmap))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = target_if_roam_set_param(wmi_handle, wlan_vdev_get_id(vdev), (((10 as i32)) as u32), oem_eht_bitmap);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set roam oem eht bitmap\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_oem_eht_mlo_bitmap\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 1517
unsafe extern "C" fn target_if_cm_roam_send_mlo_config(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_roam_mlo_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_roam_mlo_config_cmd(wmi_handle, req);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send WMI_ROAM_MLO_CONFIG_CMDID command\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_mlo_config\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 1536
unsafe extern "C" fn target_if_cm_roam_register_mlo_req_ops(mut tx_ops: *mut wlan_cm_roam_tx_ops) {
    (*(tx_ops)).send_roam_mlo_config = Some(target_if_cm_roam_send_mlo_config);
}

// source line 1565
unsafe extern "C" fn target_if_cm_roam_send_start(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_roam_start_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut bss_load_enabled: bool = false;
    let mut eht_capab: bool = false;
    let mut is_mcc_disallowed: bool = false;
    '__lbl_end: {
        status = (0 as u32);
        eht_capab = ((0 as i32)) != 0;
        wmi_handle = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
        if (!(!(wmi_handle).is_null())) {
            return (((16 as i32)) as u32);
        }
        target_if_cm_roam_send_time_sync_cmd(wmi_handle);
        status = target_if_cm_roam_scan_offload_rssi_thresh(wmi_handle, (((&raw mut (*(req)).rssi_params)) as *mut wlan_roam_offload_scan_rssi_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending roam scan offload rssi thresh failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_bmiss_cnt(wmi_handle, (((&raw mut (*(req)).beacon_miss_cnt)) as *mut wlan_roam_beacon_miss_cnt));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev set bmiss bcnt param failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_bmiss_timeout(wmi_handle, (((&raw mut (*(req)).bmiss_timeout)) as *mut wlan_roam_bmiss_timeout));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev set bmiss timeout param failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        target_if_cm_roam_reason_vsie(wmi_handle, (((&raw mut (*(req)).reason_vsie_enable)) as *mut wlan_roam_reason_vsie_enable));
        target_if_cm_roam_triggers(vdev, (((&raw mut (*(req)).roam_triggers)) as *mut wlan_roam_triggers));
        if ((((*(req)).scan_period_params).empty_scan_refresh_period) > ((0 as u32))) {
            status = target_if_cm_roam_scan_offload_scan_period(wmi_handle, (((&raw mut (*(req)).scan_period_params)) as *mut wlan_roam_scan_period_params));
            if (((0 as u32)) != (status)) {
                break '__lbl_end;
            }
        }
        status = target_if_cm_roam_scan_rssi_change_cmd(wmi_handle, (((&raw mut (*(req)).rssi_change_params)) as *mut wlan_roam_rssi_change_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Sending rssi change threshold failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8), ((*(req)).rssi_change_params).vdev_id);
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_offload_ap_profile(vdev, wmi_handle, (((&raw mut (*(req)).profile_params)) as *mut ap_profile_params));
        if (((0 as u32)) != (status)) {
            break '__lbl_end;
        }
        status = target_if_cm_roam_offload_chan_list(wmi_handle, (((&raw mut (*(req)).rso_chan_info)) as *mut wlan_roam_scan_channel_list));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Send channel list command failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8), ((*(req)).rso_chan_info).vdev_id);
            break '__lbl_end;
        }
        if wmi_service_enabled(wmi_handle, (((145 as i32)) as u32)) {
            status = target_if_cm_roam_scan_mawc_params(wmi_handle, (((&raw mut (*(req)).mawc_params)) as *mut wlan_roam_mawc_params));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending roaming MAWC params failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
        } else {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"MAWC roaming not supported by firmware\0".as_ptr()) as *const u8));
        }
        status = target_if_cm_roam_scan_offload_mode(wmi_handle, (((&raw mut (*(req)).rso_config)) as *mut wlan_roam_scan_offload_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Send RSO mode cmd failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8), ((*(req)).rso_config).vdev_id);
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_filter(wmi_handle, (((1 as i32)) as u8), (((&raw mut (*(req)).scan_filter_params)) as *mut wlan_roam_scan_filter_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending start for roam scan filter failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_btm_offload(wmi_handle, (((&raw mut (*(req)).btm_config)) as *mut wlan_roam_btm_config));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending BTM config to fw failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = target_if_cm_roam_offload_11k_params(wmi_handle, (((&raw mut (*(req)).roam_11k_params)) as *mut wlan_roam_11k_offload_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 11k offload enable not sent, status %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8), status);
            break '__lbl_end;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_start\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wlan_mlme_get_bss_load_enabled(psoc, (((&raw mut (bss_load_enabled))) as *mut bool));
        if bss_load_enabled {
            target_if_cm_roam_bss_load_config(wmi_handle, (((&raw mut (*(req)).bss_load_config)) as *mut wlan_roam_bss_load_config));
        }
        target_if_cm_roam_disconnect_params(wmi_handle, (((1 as i32)) as u8), (((&raw mut (*(req)).disconnect_params)) as *mut wlan_roam_disconnect_params));
        target_if_cm_roam_idle_params(wmi_handle, (((1 as i32)) as u8), (((&raw mut (*(req)).idle_params)) as *mut wlan_roam_idle_params));
        wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capab))) as *mut bool));
        if eht_capab {
            target_if_cm_roam_send_mlo_config(vdev, (((&raw mut (*(req)).roam_mlo_params)) as *mut wlan_roam_mlo_config));
        }
        vdev_id = wlan_vdev_get_id(vdev);
        if ((*(req)).wlan_roam_rt_stats_config) != 0 {
            target_if_cm_roam_rt_stats_config(vdev, vdev_id, (*(req)).wlan_roam_rt_stats_config);
        }
        if ((*(req)).wlan_roam_ho_delay_config) != 0 {
            target_if_cm_roam_ho_delay_config(vdev, vdev_id, (*(req)).wlan_roam_ho_delay_config);
        }
        if ((*(req)).wlan_exclude_rm_partial_scan_freq) != 0 {
            target_if_cm_exclude_rm_partial_scan_freq(vdev, (*(req)).wlan_exclude_rm_partial_scan_freq);
        }
        if ((*(req)).wlan_roam_full_scan_6ghz_on_disc) != 0 {
            target_if_cm_roam_full_scan_6ghz_on_disc(vdev, (*(req)).wlan_roam_full_scan_6ghz_on_disc);
        }
        is_mcc_disallowed = (!(wlan_cm_same_band_sta_allowed(psoc)));
        target_if_cm_roam_mcc_disallow(vdev, vdev_id, ((is_mcc_disallowed) as u8));
        if ((*(req)).wlan_roam_rssi_diff_6ghz) != 0 {
            target_if_cm_roam_rssi_diff_6ghz(vdev, (*(req)).wlan_roam_rssi_diff_6ghz);
        }
        if ((*(req)).wlan_roam_rssi_delta_6ghz_to_non_6ghz) != 0 {
            target_if_cm_roam_rssi_delta_6ghz_to_non_6ghz(vdev, (*(req)).wlan_roam_rssi_delta_6ghz_to_non_6ghz);
        }
        status = target_if_cm_roam_oem_eht_mlo_bitmap(vdev);
    } // label: end
    return status;
    0 as u32
}

// source line 1741
unsafe extern "C" fn target_if_start_rso_stop_timer(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_start_rso_stop_timer\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VEV_%d: PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_start_rso_stop_timer\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d No vdev rsp timer\0".as_ptr()) as *const u8), ((b"target_if_start_rso_stop_timer\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    (*(vdev_rsp)).expire_time = (((10000 as i32)) as u32);
    return target_if_vdev_mgr_rsp_timer_start(psoc, vdev_rsp, (((5 as i32)) as u32));
}

// source line 1776
unsafe extern "C" fn target_if_is_vdev_rsp_valid(mut psoc: *mut wlan_objmgr_psoc, mut vdev_rsp: *mut *mut vdev_response_timer, mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops, mut vdev_id: u8) -> bool {
    (*(vdev_rsp)) = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!((*(vdev_rsp))).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO_ROAM: vdev rsp not found for vdev:%d\0".as_ptr()) as *const u8), ((b"target_if_is_vdev_rsp_valid\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    if (qdf_atomic_test_bit((5 as i32), (((((&raw mut (*((*(vdev_rsp)))).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"MLO_ROAM: RSO bit set on vdev id %d\0".as_ptr()) as *const u8), (((*((*(vdev_rsp)))).vdev_id) as i32));
        return ((1 as i32)) != 0;
    }
    (*(vdev_rsp)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    return ((0 as i32)) != 0;
}

// source line 1813
unsafe extern "C" fn target_if_find_active_rso_stop_rsp(mut roam_event: *mut roam_offload_roam_event) -> *mut vdev_response_timer {
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        vdev_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
        rx_ops = target_if_vdev_mgr_get_rx_ops((*(roam_event)).psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_find_active_rso_stop_rsp\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(roam_event)).psoc, (*(roam_event)).vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
        }
        if target_if_is_vdev_rsp_valid((*(roam_event)).psoc, (((&raw mut (vdev_rsp))) as *mut *mut vdev_response_timer), rx_ops, (*(roam_event)).vdev_id) {
            break '__lbl_end;
        }
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        if (!(!(mlo_dev_ctx).is_null())) {
            break '__lbl_end;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                status = wlan_objmgr_vdev_try_get_ref((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)), (((90 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    continue '__kf_loop_1;
                }
                if target_if_is_vdev_rsp_valid((*(roam_event)).psoc, (((&raw mut (vdev_rsp))) as *mut *mut vdev_response_timer), rx_ops, wlan_vdev_get_id((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) {
                    mlo_release_vdev_ref((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                    break '__lbl_end;
                }
                mlo_release_vdev_ref((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            }
        }
        if ((((i) as i32)) == ((2 as i32))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RSO bit not set on any mlo vdev\0".as_ptr()) as *const u8), ((b"target_if_find_active_rso_stop_rsp\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
    } // label: end
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    }
    return vdev_rsp;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer)
}

// source line 1879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_stop_rso_stop_timer(mut roam_event: *mut roam_offload_roam_event) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    (*(roam_event)).rso_timer_stopped = ((0 as i32)) != 0;
    if (((((*(roam_event)).reason) == ((((7 as i32)) as u32)))) && ((((*(roam_event)).notif) == ((((11 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"HO_FAIL happened, wait for HO_FAIL event vdev_id: %u\0".as_ptr()) as *const u8), (((*(roam_event)).vdev_id) as i32));
    }
    vdev_rsp = target_if_find_active_rso_stop_rsp(roam_event);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response timer is null VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_stop_rso_stop_timer\0".as_ptr()) as *const u8), (((*(roam_event)).vdev_id) as i32), ((wlan_psoc_get_id((*(roam_event)).psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    let __kf_sw_s_1: usize = match (((*(roam_event)).reason) as i128) {
        7 => 0,
        5 => 1,
        _ => 2,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if (((((*(roam_event)).notif) != ((((4 as i32)) as u32)))) && ((((*(roam_event)).notif) != ((((5 as i32)) as u32))))) {
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 1 {
            status = target_if_vdev_mgr_rsp_timer_stop((*(roam_event)).psoc, vdev_rsp, (((5 as i32)) as u32));
            (*(roam_event)).rso_timer_stopped = ((1 as i32)) != 0;
            if (((0 as u32)) != (status)) {
                (*(roam_event)).rso_timer_stopped = ((0 as i32)) != 0;
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: VDEV MGR RSO Stop RSP Timer stop failed\0".as_ptr()) as *const u8), ((b"target_if_stop_rso_stop_timer\0".as_ptr()) as *const u8), ((((*((*(roam_event)).psoc)).soc_objmgr).psoc_id) as i32), (((*(roam_event)).vdev_id) as i32));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            return status;
        }
    }
    return status;
}

// source line 1938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_send_rso_stop_failure_rsp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut roam_rx_ops: *mut wlan_cm_roam_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rx_ops);
    let mut roam_event: roam_offload_roam_event = { let mut __init: roam_offload_roam_event = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    (roam_event).vdev_id = vdev_id;
    (roam_event).psoc = psoc;
    (roam_event).reason = (((7 as i32)) as u32);
    (roam_event).notif = (((5 as i32)) as u32);
    (roam_event).rso_timer_stopped = ((1 as i32)) != 0;
    roam_rx_ops = target_if_cm_get_roam_rx_ops(psoc);
    if (((!(!(roam_rx_ops).is_null()))) || ((!(((*(roam_rx_ops)).roam_event_rx).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid roam rx ops\0".as_ptr()) as *const u8), ((b"target_if_cm_send_rso_stop_failure_rsp\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (((*(roam_rx_ops)).roam_event_rx).unwrap_unchecked())((((&raw mut (roam_event))) as *mut roam_offload_roam_event));
    return (0 as u32);
}

// source line 1962
unsafe extern "C" fn target_if_cm_roam_abort_rso_stop_timer(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).vdev_mgr_start_response).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_abort_rso_stop_timer\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev response timer is null VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_abort_rso_stop_timer\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    return target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((5 as i32)) as u32));
}

// source line 1995
unsafe extern "C" fn target_if_cm_roam_send_stop(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_roam_stop_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut timer_start_status: u32 = 0 as u32;
    let mut rso_stop_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    '__lbl_end: {
        status = (0 as u32);
        timer_start_status = (((11 as i32)) as u32);
        rso_stop_status = (((4 as i32)) as u32);
        wmi_handle = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
        if (!(!(wmi_handle).is_null())) {
            return (((16 as i32)) as u32);
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_stop\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        status = target_if_cm_roam_offload_11k_params(wmi_handle, (((&raw mut (*(req)).roam_11k_params)) as *mut wlan_roam_11k_offload_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 11k offload disable not sent, status %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_stop\0".as_ptr()) as *const u8), status);
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_btm_offload(wmi_handle, (((&raw mut (*(req)).btm_config)) as *mut wlan_roam_btm_config));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending BTM config to fw failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_stop\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (*(req)).start_rso_stop_timer {
            timer_start_status = target_if_start_rso_stop_timer(vdev);
        }
        rso_stop_status = target_if_cm_roam_scan_offload_mode(wmi_handle, (((&raw mut (*(req)).rso_config)) as *mut wlan_roam_scan_offload_params));
        if (((0 as u32)) != (rso_stop_status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Send RSO mode cmd failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_stop\0".as_ptr()) as *const u8), ((*(req)).rso_config).vdev_id);
            break '__lbl_end;
        }
        target_if_cm_roam_scan_offload_rssi_thresh(wmi_handle, (((&raw mut (*(req)).rssi_params)) as *mut wlan_roam_offload_scan_rssi_params));
        if (!(((*(req)).middle_of_roaming) != 0)) {
            status = target_if_cm_roam_scan_filter(wmi_handle, (((2 as i32)) as u8), (((&raw mut (*(req)).scan_filter_params)) as *mut wlan_roam_scan_filter_params));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: clear for roam scan filter failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_stop\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
        }
        target_if_cm_roam_disconnect_params(wmi_handle, (((2 as i32)) as u8), (((&raw mut (*(req)).disconnect_params)) as *mut wlan_roam_disconnect_params));
        target_if_cm_roam_idle_params(wmi_handle, (((2 as i32)) as u8), (((&raw mut (*(req)).idle_params)) as *mut wlan_roam_idle_params));
        vdev_id = wlan_vdev_get_id(vdev);
        if (((((*(req)).rso_config).rso_mode_info).roam_scan_mode) == ((0 as u32))) {
            ((*(req)).roam_triggers).vdev_id = ((vdev_id) as u32);
            ((*(req)).roam_triggers).trigger_bitmap = (0 as u32);
            ((*(req)).roam_triggers).roam_scan_scheme_bitmap = (0 as u32);
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((20 as i32)))) { break '__kf_loop_1; }
                    ((*((((&raw mut ((*(req)).roam_triggers).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize))).roam_score_delta = (4294967295 as u32);
                }
            }
            target_if_cm_roam_triggers(vdev, (((&raw mut (*(req)).roam_triggers)) as *mut wlan_roam_triggers));
        }
    } // label: end
    if (((0 as u32)) == (timer_start_status)) {
        if (((0 as u32)) == (rso_stop_status)) {
            (*(req)).send_rso_stop_resp = ((0 as i32)) != 0;
        } else {
            target_if_cm_roam_abort_rso_stop_timer(psoc, wlan_vdev_get_id(vdev));
        }
    }
    return status;
    0 as u32
}

// source line 2118
unsafe extern "C" fn target_if_cm_roam_send_update_config(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_roam_update_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut is_mcc_disallowed: bool = false;
    '__lbl_end: {
        status = (0 as u32);
        wmi_handle = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
        if (!(!(wmi_handle).is_null())) {
            return (((16 as i32)) as u32);
        }
        status = target_if_cm_roam_scan_bmiss_cnt(wmi_handle, (((&raw mut (*(req)).beacon_miss_cnt)) as *mut wlan_roam_beacon_miss_cnt));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev set bmiss bcnt param failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_update_config\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_bmiss_timeout(wmi_handle, (((&raw mut (*(req)).bmiss_timeout)) as *mut wlan_roam_bmiss_timeout));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev set bmiss timeout param failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_update_config\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_filter(wmi_handle, (((4 as i32)) as u8), (((&raw mut (*(req)).scan_filter_params)) as *mut wlan_roam_scan_filter_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending update for roam scan filter failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_update_config\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_offload_rssi_thresh(wmi_handle, (((&raw mut (*(req)).rssi_params)) as *mut wlan_roam_offload_scan_rssi_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending roam scan offload rssi thresh failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_update_config\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if ((((*(req)).scan_period_params).empty_scan_refresh_period) > ((0 as u32))) {
            status = target_if_cm_roam_scan_offload_scan_period(wmi_handle, (((&raw mut (*(req)).scan_period_params)) as *mut wlan_roam_scan_period_params));
            if (((0 as u32)) != (status)) {
                break '__lbl_end;
            }
        }
        status = target_if_cm_roam_scan_rssi_change_cmd(wmi_handle, (((&raw mut (*(req)).rssi_change_params)) as *mut wlan_roam_rssi_change_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Sending rssi change threshold failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_update_config\0".as_ptr()) as *const u8), ((*(req)).rssi_change_params).vdev_id);
            break '__lbl_end;
        }
        status = target_if_cm_roam_scan_offload_ap_profile(vdev, wmi_handle, (((&raw mut (*(req)).profile_params)) as *mut ap_profile_params));
        if (((0 as u32)) != (status)) {
            break '__lbl_end;
        }
        status = target_if_cm_roam_offload_chan_list(wmi_handle, (((&raw mut (*(req)).rso_chan_info)) as *mut wlan_roam_scan_channel_list));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Send channel list command failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_update_config\0".as_ptr()) as *const u8), ((*(req)).rso_chan_info).vdev_id);
            break '__lbl_end;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_update_config\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev_id = wlan_vdev_get_id(vdev);
        if ((mlme_get_roam_state(psoc, vdev_id)) == ((((2 as i32)) as u32))) {
            status = target_if_cm_roam_scan_offload_mode(wmi_handle, (((&raw mut (*(req)).rso_config)) as *mut wlan_roam_scan_offload_params));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Send RSO mode cmd failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_update_config\0".as_ptr()) as *const u8), ((*(req)).rso_config).vdev_id);
                break '__lbl_end;
            }
            target_if_cm_roam_disconnect_params(wmi_handle, (((4 as i32)) as u8), (((&raw mut (*(req)).disconnect_params)) as *mut wlan_roam_disconnect_params));
            target_if_cm_roam_idle_params(wmi_handle, (((4 as i32)) as u8), (((&raw mut (*(req)).idle_params)) as *mut wlan_roam_idle_params));
            target_if_cm_roam_triggers(vdev, (((&raw mut (*(req)).roam_triggers)) as *mut wlan_roam_triggers));
            if ((*(req)).wlan_roam_rt_stats_config) != 0 {
                target_if_cm_roam_rt_stats_config(vdev, vdev_id, (*(req)).wlan_roam_rt_stats_config);
            }
            if ((*(req)).wlan_roam_ho_delay_config) != 0 {
                target_if_cm_roam_ho_delay_config(vdev, vdev_id, (*(req)).wlan_roam_ho_delay_config);
            }
            if ((*(req)).wlan_exclude_rm_partial_scan_freq) != 0 {
                target_if_cm_exclude_rm_partial_scan_freq(vdev, (*(req)).wlan_exclude_rm_partial_scan_freq);
            }
            if ((*(req)).wlan_roam_full_scan_6ghz_on_disc) != 0 {
                target_if_cm_roam_full_scan_6ghz_on_disc(vdev, (*(req)).wlan_roam_full_scan_6ghz_on_disc);
            }
            is_mcc_disallowed = (!(wlan_cm_same_band_sta_allowed(psoc)));
            target_if_cm_roam_mcc_disallow(vdev, vdev_id, ((is_mcc_disallowed) as u8));
            if ((*(req)).wlan_roam_rssi_diff_6ghz) != 0 {
                target_if_cm_roam_rssi_diff_6ghz(vdev, (*(req)).wlan_roam_rssi_diff_6ghz);
            }
            if ((*(req)).wlan_roam_rssi_delta_6ghz_to_non_6ghz) != 0 {
                target_if_cm_roam_rssi_delta_6ghz_to_non_6ghz(vdev, (*(req)).wlan_roam_rssi_delta_6ghz_to_non_6ghz);
            }
            status = target_if_cm_roam_oem_eht_mlo_bitmap(vdev);
        }
    } // label: end
    return status;
    0 as u32
}

// source line 2260
unsafe extern "C" fn target_if_cm_roam_update_freqs(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_roam_scan_channel_list) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = target_if_cm_roam_offload_chan_list(wmi_handle, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Send channel list command failed\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_update_freqs\0".as_ptr()) as *const u8), (*(req)).vdev_id);
    }
    return status;
}

// source line 2286
unsafe extern "C" fn target_if_cm_roam_abort(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(target_if_is_vdev_valid(vdev_id))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id:%d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_abort\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_roam_scan_offload_cmd(wmi_handle, (((1 as i32)) as u32), ((vdev_id) as u32));
}

// source line 2312
unsafe extern "C" fn target_if_cm_roam_per_config(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_per_roam_config_req) -> u32 {
    let mut wmi_handle: *mut wmi_unified = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_set_per_roam_config(wmi_handle, req);
}

// source line 2333
unsafe extern "C" fn target_if_cm_roam_send_disable_config(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut roam_disable_cfg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    '__lbl_end: {
        status = (((16 as i32)) as u32);
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev mlme obj!\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_disable_config\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (((((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) != ((2 as i32)))) || ((((((((*(vdev_mlme)).mgmt).generic).subtype) as i32)) != ((0 as i32))))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: This isn't a STA: %d\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_disable_config\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
            break '__lbl_end;
        }
        wmi_handle = target_if_cm_roam_get_wmi_handle_from_vdev(vdev);
        if (!(!(wmi_handle).is_null())) {
            break '__lbl_end;
        }
        status = target_if_vdev_set_param(wmi_handle, (((*(req)).vdev_id) as u32), (((162 as i32)) as u32), (((*(req)).cfg) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set wmi_vdev_param_roam_11kv_ctrl\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_send_disable_config\0".as_ptr()) as *const u8));
        }
    } // label: end
    return status;
    0 as u32
}

// source line 2378
unsafe extern "C" fn target_if_cm_roam_register_rso_req_ops(mut tx_ops: *mut wlan_cm_roam_tx_ops) {
    (*(tx_ops)).send_roam_offload_init_req = Some(target_if_cm_roam_send_roam_init);
    (*(tx_ops)).send_roam_start_req = Some(target_if_cm_roam_send_start);
    (*(tx_ops)).send_roam_stop_offload = Some(target_if_cm_roam_send_stop);
    (*(tx_ops)).send_roam_update_config = Some(target_if_cm_roam_send_update_config);
    (*(tx_ops)).send_roam_abort = Some(target_if_cm_roam_abort);
    (*(tx_ops)).send_roam_per_config = Some(target_if_cm_roam_per_config);
    (*(tx_ops)).send_roam_triggers = Some(target_if_cm_roam_triggers);
    (*(tx_ops)).send_roam_disable_config = Some(target_if_cm_roam_send_disable_config);
    (*(tx_ops)).send_roam_idle_trigger = Some(target_if_cm_roam_idle_params);
    (*(tx_ops)).send_roam_frequencies = Some(target_if_cm_roam_update_freqs);
    target_if_cm_roam_register_mlo_req_ops(tx_ops);
}

// source line 2394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cm_roam_register_tx_ops(mut tx_ops: *mut wlan_cm_roam_tx_ops) -> u32 {
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_cm_roam_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    target_if_cm_roam_register_lfr3_ops(tx_ops);
    target_if_cm_roam_register_rso_req_ops(tx_ops);
    return (0 as u32);
}

