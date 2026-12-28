// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_connect
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_connect.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fill_failure_resp_from_cm_id(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp, mut cm_id: u32, mut reason: u32) {
    (*(resp)).connect_status = (((16 as i32)) as u32);
    (*(resp)).cm_id = cm_id;
    (*(resp)).vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
    (*(resp)).reason = reason;
    cm_fill_bss_info_in_connect_rsp_by_cm_id(cm_ctx, cm_id, resp);
}

// source line 71
unsafe extern "C" fn cm_connect_cmd_timeout(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) -> u32 {
    let mut resp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    let mut status: u32 = 0 as u32;
    resp = ((__qdf_mem_malloc((336u64), ((b"cm_connect_cmd_timeout\0".as_ptr()) as *const u8), (((77 as i32)) as u32))) as *mut wlan_cm_connect_resp);
    if (!(!(resp).is_null())) {
        return (((2 as i32)) as u32);
    }
    cm_fill_failure_resp_from_cm_id(cm_ctx, resp, cm_id, (((13 as i32)) as u32));
    status = cm_sm_deliver_event((*(cm_ctx)).vdev, (((12 as i32)) as u32), (((336u64)) as u16), ((resp) as *mut core::ffi::c_void));
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        cm_connect_handle_event_post_fail(cm_ctx, cm_id);
    }
    return status;
}

// source line 168
unsafe extern "C" fn cm_activate_connect_req(mut cmd: *mut wlan_serialization_command) -> u32 {
    return cm_sm_deliver_event((*(cmd)).vdev, (((7 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (*(cmd)).cmd_id)) as *mut u32)) as *mut core::ffi::c_void));
}

// source line 178
unsafe extern "C" fn cm_ser_connect_cb(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut hang_reason: u32 = (((38 as i32)) as u32);
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd is NULL, reason: %d\0".as_ptr()) as *const u8), ((b"cm_ser_connect_cb\0".as_ptr()) as *const u8), reason);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    vdev = (*(cmd)).vdev;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_ser_connect_cb\0".as_ptr()) as *const u8), (((194 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            if ((((wlan_serialization_command::__bf_get_activation_reason(((cmd) as *const wlan_serialization_command))) as i32)) == ((5 as i32))) {
                status = cm_activate_connect_req(cmd);
            } else {
                status = cm_sm_deliver_event_sync(cm_ctx, (((7 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (*(cmd)).cmd_id)) as *mut u32)) as *mut core::ffi::c_void));
            }
            if (((0 as u32)) == (status)) {
                break '__kf_sw_1;
            }
            cm_connect_handle_event_post_fail(cm_ctx, (*(cmd)).cmd_id);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Active command timeout\0".as_ptr()) as *const u8), ((b"cm_ser_connect_cb\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(cmd)).cmd_id);
            cm_trigger_panic_on_cmd_timeout((*(cm_ctx)).vdev, hang_reason);
            cm_connect_cmd_timeout(cm_ctx, (*(cmd)).cmd_id);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cm_reset_active_cm_id(vdev, (*(cmd)).cmd_id);
            wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 245
unsafe extern "C" fn cm_ser_connect_req(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req) -> u32 {
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    if cm_is_link_switch_connect_req(cm_req) {
        return cm_sm_deliver_event_sync(cm_ctx, (((7 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (*(cm_req)).cm_id)) as *mut u32)) as *mut core::ffi::c_void));
    }
    status = wlan_objmgr_vdev_try_get_ref((*(cm_ctx)).vdev, (((77 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: unable to get reference\0".as_ptr()) as *const u8), ((b"cm_ser_connect_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
        return status;
    }
    (cmd).cmd_type = (((22 as i32)) as u32);
    (cmd).cmd_id = (*(cm_req)).cm_id;
    (cmd).cmd_cb = Some(cm_ser_connect_cb);
    (cmd).source = (0 as u32);
    wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
    (cmd).cmd_timeout_duration = (*(cm_ctx)).connect_timeout;
    (cmd).vdev = (*(cm_ctx)).vdev;
    wlan_serialization_command::__bf_set_is_blocking((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u8));
    ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
    match ((ser_cmd_status) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: ser cmd status %d\0".as_ptr()) as *const u8), ((b"cm_ser_connect_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, ser_cmd_status);
            wlan_objmgr_vdev_release_ref((*(cm_ctx)).vdev, (((77 as i32)) as u32));
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_handle_event_post_fail(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) {
    let mut resp: *mut wlan_cm_connect_resp = ((__qdf_mem_malloc((336u64), ((b"cm_connect_handle_event_post_fail\0".as_ptr()) as *const u8), (((305 as i32)) as u32))) as *mut wlan_cm_connect_resp);
    if (!(!(resp).is_null())) {
        return;
    }
    cm_fill_failure_resp_from_cm_id(cm_ctx, resp, cm_id, (((2 as i32)) as u32));
    cm_connect_complete(cm_ctx, resp);
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
}

// source line 317
unsafe extern "C" fn cm_connectivity_connecting_event(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) {
    wlan_connectivity_connecting_event(vdev, req);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_connect_start_fail(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_connect_req, mut reason: u32) -> u32 {
    let mut resp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    let mut status: u32 = 0 as u32;
    resp = ((__qdf_mem_malloc((336u64), ((b"cm_send_connect_start_fail\0".as_ptr()) as *const u8), (((338 as i32)) as u32))) as *mut wlan_cm_connect_resp);
    if (!(!(resp).is_null())) {
        return (((2 as i32)) as u32);
    }
    cm_connectivity_connecting_event((*(cm_ctx)).vdev, (((&raw mut (*(req)).req)) as *mut wlan_cm_connect_req));
    cm_fill_failure_resp_from_cm_id(cm_ctx, resp, (*(req)).cm_id, reason);
    status = cm_sm_deliver_event_sync(cm_ctx, (((12 as i32)) as u32), (((336u64)) as u16), ((resp) as *mut core::ffi::c_void));
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    return status;
}

// source line 354
unsafe extern "C" fn cm_cont_connect_for_event(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut cm_id: u32, mut event: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_cont_connect_for_event\0".as_ptr()) as *const u8), (((366 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return;
    }
    status = cm_sm_deliver_event(vdev, event, (((4u64)) as u16), (((((&raw mut (cm_id))) as *mut u32)) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        cm_connect_handle_event_post_fail(cm_ctx, cm_id);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_ser_connect_after_mode_change_resp(mut cm_ctx: *mut cnx_mgr, mut cm_id: *mut u32, mut event: u32) -> u32 {
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut reason: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    '__lbl_send_failure: {
        reason = (((14 as i32)) as u32);
        if (!(!(cm_id).is_null())) {
            return (((16 as i32)) as u32);
        }
        cm_req = cm_get_req_by_cm_id_fl(cm_ctx, (*(cm_id)), ((b"cm_ser_connect_after_mode_change_resp\0".as_ptr()) as *const u8), (((397 as i32)) as u32));
        if (!(!(cm_req).is_null())) {
            return (((4 as i32)) as u32);
        }
        pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_ser_connect_after_mode_change_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(cm_req)).cm_id);
            break '__lbl_send_failure;
        }
        match ((event) as i128) {
            4 | 38 => '__kf_sw_1: {
                status = cm_ser_connect_req(pdev, cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
                if (((0 as u32)) != (status)) {
                    reason = (((12 as i32)) as u32);
                    break '__kf_sw_1;
                }
                return status;
            },
            5 => '__kf_sw_1: {
                reason = (((11 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: send_failure
    return cm_send_connect_start_fail(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req), reason);
    0 as u32
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_hw_mode_change_resp(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut cm_id: u32, mut status: u32) {
    let mut event: u32 = (((4 as i32)) as u32);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Continue connect after HW mode change, status %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, status);
    if (((0 as u32)) != (status)) {
        event = (((5 as i32)) as u32);
    }
    cm_cont_connect_for_event(wlan_pdev_get_psoc(pdev), vdev_id, cm_id, event);
}

// source line 444
unsafe extern "C" fn cm_check_for_hw_mode_change(mut psoc: *mut wlan_objmgr_psoc, mut scan_list: *mut qdf_list_s, mut vdev_id: u8, mut connect_id: u32) -> u32 {
    return policy_mgr_change_hw_mode_sta_connect(psoc, scan_list, vdev_id, connect_id);
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_bearer_switch_resp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut cm_id: u32, mut status: u32) {
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Continue connect after bearer switch %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, status);
    cm_cont_connect_for_event(psoc, vdev_id, cm_id, (((38 as i32)) as u32));
}

// source line 474
unsafe extern "C" fn cm_check_for_bearer_switch(mut psoc: *mut wlan_objmgr_psoc, mut scan_list: *mut qdf_list_s, mut vdev_id: u8, mut cm_id: u32) -> u32 {
    return wlan_ll_sap_switch_bearer_on_sta_connect_start(psoc, scan_list, vdev_id, cm_id);
}

// source line 489
#[inline(always)]
unsafe extern "C" fn cm_delete_pmksa_for_bssid(mut cm_ctx: *mut cnx_mgr, mut bssid: *mut qdf_mac_addr) {
    let mut pmksa: wlan_crypto_pmksa = core::mem::zeroed::<wlan_crypto_pmksa>();
    qdf_mem_zero((((((&raw mut (pmksa))) as *mut wlan_crypto_pmksa)) as *mut core::ffi::c_void), (((152u64)) as u32));
    qdf_copy_macaddr((((&raw mut (pmksa).bssid)) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
    wlan_crypto_set_del_pmksa((*(cm_ctx)).vdev, (((&raw mut (pmksa))) as *mut wlan_crypto_pmksa), ((0 as i32)) != 0);
}

// source line 501
#[inline(always)]
unsafe extern "C" fn cm_delete_pmksa_for_single_pmk_bssid(mut cm_ctx: *mut cnx_mgr, mut bssid: *mut qdf_mac_addr) {
    cm_delete_pmksa_for_bssid(cm_ctx, bssid);
}

// source line 515
#[inline(always)]
unsafe extern "C" fn cm_set_pmf_caps(mut req: *mut wlan_cm_connect_req, mut filter: *mut scan_filter) {
    if (((((((*(req)).crypto).rsn_caps) as i32)) & ((64 as i32)))) != 0 {
        (*(filter)).pmf_cap = (((2 as i32)) as u32);
    } else {
        if (((((((*(req)).crypto).rsn_caps) as i32)) & ((128 as i32)))) != 0 {
            (*(filter)).pmf_cap = (((1 as i32)) as u32);
        } else {
            (*(filter)).pmf_cap = (0 as u32);
        }
    }
}

// source line 528
#[inline(always)]
unsafe extern "C" fn cm_set_vdev_link_id(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_connect_req) {
    let mut link_id: u8 = ((*((*((*(req)).cur_candidate)).entry)).ml_info).self_link_id;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: setting link ID to %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(req)).cm_id, ((link_id) as i32));
    wlan_vdev_set_link_id((*(cm_ctx)).vdev, link_id);
}

// source line 541
#[inline(always)]
unsafe extern "C" fn cm_is_ml_connection(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut cm_connect_req) -> bool {
    let mut mld_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut eht_capab: bool = false;
    wlan_psoc_mlme_get_11be_capab(wlan_vdev_get_psoc(vdev), (((&raw mut (eht_capab))) as *mut bool));
    mld_mac = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    if (((((((((((((eht_capab) as i32)) != 0) && ((!(qdf_is_macaddr_zero(((mld_mac) as *const qdf_mac_addr))))))) && (({ let mut mode: u32 = (*((*((*(req)).cur_candidate)).entry)).phy_mode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0))) && (!(((*((*((*(req)).cur_candidate)).entry)).ie_list).ehtop).is_null()))) && (!(((*((*((*(req)).cur_candidate)).entry)).ie_list).multi_link_bv).is_null()))) && ((((wlan_cm_is_eht_allowed_for_current_security(wlan_vdev_get_psoc(vdev), (*((*(req)).cur_candidate)).entry, ((1 as i32)) != 0)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 562
unsafe extern "C" fn cm_update_vdev_mlme_macaddr(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_connect_req) -> u32 {
    let mut mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut vdev: *mut wlan_objmgr_vdev = (*(cm_ctx)).vdev;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return (0 as u32);
    }
    mac = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    if cm_is_ml_connection(vdev, req) {
        wlan_vdev_obj_lock(vdev);
        wlan_vdev_mlme_set_macaddr(vdev, (((&raw mut ((*(vdev)).vdev_mlme).linkaddr)) as *mut u8));
        wlan_vdev_obj_unlock(vdev);
        wlan_vdev_mlme_set_mlo_vdev(vdev);
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: setting ML link address %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(req)).cm_id, (((&raw mut (*(mac)).bytes)) as *mut u8));
    } else {
        if wlan_vdev_mlme_is_mlo_link_vdev(vdev) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: MLIE is not present for partner%pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(req)).cm_id, (((&raw mut (*(mac)).bytes)) as *mut u8));
            return (((4 as i32)) as u32);
        }
        if (!(qdf_is_macaddr_zero(((mac) as *const qdf_mac_addr)))) {
            wlan_vdev_obj_lock(vdev);
            wlan_vdev_mlme_set_macaddr(vdev, (((&raw mut (*(mac)).bytes)) as *mut u8));
            wlan_vdev_obj_unlock(vdev);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: setting non-ML address %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(req)).cm_id, (((&raw mut (*(mac)).bytes)) as *mut u8));
        }
        wlan_vdev_mlme_clear_mlo_vdev(vdev);
    }
    return (0 as u32);
}

// source line 623
unsafe extern "C" fn cm_get_bss_peer_mld_addr(mut req: *mut cm_connect_req) -> *mut qdf_mac_addr {
    if ((((!(req).is_null()) && (!((*(req)).cur_candidate).is_null()))) && (!((*((*(req)).cur_candidate)).entry).is_null())) {
        return (((&raw mut ((*((*((*(req)).cur_candidate)).entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr);
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr)
}

// source line 637
unsafe extern "C" fn cm_bss_peer_is_assoc_peer(mut req: *mut cm_connect_req) -> bool {
    if !(req).is_null() {
        return (!(((*(req)).req).is_non_assoc_link));
    }
    return ((0 as i32)) != 0;
}

// source line 652
unsafe extern "C" fn cm_candidate_mlo_update(mut validate_bss_info: *mut validate_bss_data) {
    (*(validate_bss_info)).is_mlo = (!((!(!(((*((*(validate_bss_info)).scan_entry)).ie_list).multi_link_bv).is_null()))));
}

// source line 686
unsafe extern "C" fn cm_create_bss_peer(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_connect_req) {
    let mut status: u32 = 0 as u32;
    let mut bssid: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut mld_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut is_assoc_link: bool = false;
    let mut eht_capab: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut resp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_peer_create_fail: {
        mld_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
        is_assoc_link = ((0 as i32)) != 0;
        if (!(!(cm_ctx).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cm_ctx\0".as_ptr()) as *const u8), ((b"cm_create_bss_peer\0".as_ptr()) as *const u8));
            return;
        }
        vdev = (*(cm_ctx)).vdev;
        if (((((mlo_is_sta_bridge_vdev(vdev)) as i32)) != 0) && (!(req).is_null())) {
            wlan_vdev_obj_lock(vdev);
            bssid = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
            wlan_vdev_obj_unlock(vdev);
            mld_mac = mlo_get_sta_ctx_bss_mld_addr(vdev);
            status = mlme_cm_bss_peer_create_req(vdev, bssid, mld_mac, is_assoc_link);
            break '__lbl_peer_create_fail;
        }
        if (((((!(!(req).is_null()))) || ((!(!((*(req)).cur_candidate).is_null()))))) || ((!(!((*((*(req)).cur_candidate)).entry).is_null())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid req\0".as_ptr()) as *const u8), ((b"cm_create_bss_peer\0".as_ptr()) as *const u8));
            return;
        }
        wlan_psoc_mlme_get_11be_capab(wlan_vdev_get_psoc(vdev), (((&raw mut (eht_capab))) as *mut bool));
        if (((((((eht_capab) as i32)) != 0) && ((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0))) && ((((wlan_cm_is_eht_allowed_for_current_security(wlan_vdev_get_psoc(vdev), (*((*(req)).cur_candidate)).entry, ((1 as i32)) != 0)) as i32)) != 0)) {
            cm_set_vdev_link_id(cm_ctx, req);
            mld_mac = cm_get_bss_peer_mld_addr(req);
            mlo_set_sta_ctx_bss_mld_addr(vdev, mld_mac);
            is_assoc_link = cm_bss_peer_is_assoc_peer(req);
        }
        bssid = (((&raw mut (*((*((*(req)).cur_candidate)).entry)).bssid)) as *mut qdf_mac_addr);
        status = mlme_cm_bss_peer_create_req(vdev, bssid, mld_mac, is_assoc_link);
    } // label: peer_create_fail
    if (((0 as u32)) != (status)) {
        vdev_id = wlan_vdev_get_id(vdev);
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: peer create request failed %d\0".as_ptr()) as *const u8), ((b"cm_create_bss_peer\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(req)).cm_id, status);
        resp = ((__qdf_mem_malloc((336u64), ((b"cm_create_bss_peer\0".as_ptr()) as *const u8), (((741 as i32)) as u32))) as *mut wlan_cm_connect_resp);
        if (!(!(resp).is_null())) {
            return;
        }
        cm_fill_failure_resp_from_cm_id(cm_ctx, resp, (*(req)).cm_id, (((4 as i32)) as u32));
        cm_sm_deliver_event_sync(cm_ctx, (((11 as i32)) as u32), (((336u64)) as u16), ((resp) as *mut core::ffi::c_void));
        __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    }
}

// source line 755
unsafe extern "C" fn cm_if_mgr_validate_candidate(mut cm_ctx: *mut cnx_mgr, mut scan_entry: *mut scan_cache_entry) -> u32 {
    let mut event_data: if_mgr_event_data = { let mut __init: if_mgr_event_data = core::mem::zeroed();
__init.status = (0 as u32);
__init };
    ((event_data).validate_bss_info).scan_entry = scan_entry;
    ((event_data).validate_bss_info).chan_freq = ((*(scan_entry)).channel).chan_freq;
    ((event_data).validate_bss_info).beacon_interval = (*(scan_entry)).bcn_int;
    qdf_copy_macaddr((((&raw mut ((event_data).validate_bss_info).peer_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(scan_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    cm_candidate_mlo_update((((&raw mut (event_data).validate_bss_info)) as *mut validate_bss_data));
    return if_mgr_deliver_event((*(cm_ctx)).vdev, (((4 as i32)) as u32), (((&raw mut (event_data))) as *mut if_mgr_event_data));
}

// source line 782
unsafe extern "C" fn cm_create_fils_realm_hash(mut fils_info: *mut wlan_fils_con_info, mut tmp_hash: *mut u8) -> u32 {
    let mut hash: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(((*(fils_info)).realm_len) != 0)) {
        return (((11 as i32)) as u32);
    }
    hash = ((__qdf_mem_malloc((((32 as i32)) as u64), ((b"cm_create_fils_realm_hash\0".as_ptr()) as *const u8), (((791 as i32)) as u32))) as *mut u8);
    if (!(!(hash).is_null())) {
        return (((2 as i32)) as u32);
    }
    data = (((&raw mut (*(fils_info)).realm)) as *mut u8);
    qdf_get_hash(((b"sha256\0".as_ptr()) as *mut u8), (((1 as i32)) as u8), (((&raw mut (data))) as *mut *mut u8), (((&raw mut (*(fils_info)).realm_len)) as *mut u32), ((hash) as *mut i8));
    qdf_mem_copy(((tmp_hash) as *mut core::ffi::c_void), ((hash) as *const core::ffi::c_void), (((2 as i32)) as u32));
    __qdf_mem_free(((hash) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 803
unsafe extern "C" fn cm_update_fils_scan_filter(mut filter: *mut scan_filter, mut cm_req: *mut cm_connect_req) {
    let mut realm_hash: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut status: u32 = 0 as u32;
    if (!((((*(cm_req)).req).fils_info).is_fils_connection)) {
        return;
    }
    status = cm_create_fils_realm_hash((((&raw mut ((*(cm_req)).req).fils_info)) as *mut wlan_fils_con_info), (((&raw mut (realm_hash))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return;
    }
    ((*(filter)).fils_scan_filter).realm_check = ((1 as i32)) != 0;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: creating realm based on fils info\0".as_ptr()) as *const u8), ((((*(cm_req)).req).vdev_id) as i32), (*(cm_req)).cm_id);
    qdf_mem_copy((((((&raw mut ((*(filter)).fils_scan_filter).fils_realm)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (realm_hash))) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u32));
}

// source line 824
#[inline(always)]
unsafe extern "C" fn cm_is_fils_connection(mut resp: *mut wlan_cm_connect_resp) -> bool {
    return (*(resp)).is_fils_connection;
}

// source line 829
unsafe extern "C" fn cm_set_fils_key(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp) -> u32 {
    let mut fils_ie: *mut fils_connect_rsp_params = ((*(resp)).connect_ies).fils_ie;
    if (!(!(fils_ie).is_null())) {
        return (((4 as i32)) as u32);
    }
    cm_store_fils_key(cm_ctx, ((1 as i32)) != 0, (0 as u8), (((*(fils_ie)).tk_len) as u16), (((&raw mut (*(fils_ie)).tk)) as *mut u8), (((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr), (*(resp)).cm_id);
    cm_store_fils_key(cm_ctx, ((0 as i32)) != 0, (((2 as i32)) as u8), (((*(fils_ie)).gtk_len) as u16), (((&raw mut (*(fils_ie)).gtk)) as *mut u8), (((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr), (*(resp)).cm_id);
    cm_set_key(cm_ctx, ((1 as i32)) != 0, (0 as u8), (((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr));
    cm_set_key(cm_ctx, ((0 as i32)) != 0, (((2 as i32)) as u8), (((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr));
    return (0 as u32);
}

// source line 875
unsafe extern "C" fn cm_get_vdev_id_with_active_vdev_op(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev_arg: *mut vdev_op_search_arg = ((arg) as *mut vdev_op_search_arg);
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut opmode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if (!(!(vdev_arg).is_null())) {
        return;
    }
    if (((((*(vdev_arg)).current_vdev_id) as i32)) == (((vdev_id) as i32))) {
        return;
    }
    if ((((opmode) == ((0 as u32)))) || (((opmode) == ((((2 as i32)) as u32))))) {
        if cm_is_vdev_disconnecting(vdev) {
            (*(vdev_arg)).sta_cli_vdev_id = vdev_id;
        }
        return;
    }
    if ((((((opmode) == ((((1 as i32)) as u32)))) || (((opmode) == ((((3 as i32)) as u32)))))) || (((opmode) == ((((11 as i32)) as u32))))) {
        if (((((wlan_ser_is_non_scan_cmd_type_in_vdev_queue(vdev, (((20 as i32)) as u32))) as i32)) != 0) || ((((wlan_ser_is_non_scan_cmd_type_in_vdev_queue(vdev, (((21 as i32)) as u32))) as i32)) != 0)) {
            (*(vdev_arg)).sap_go_vdev_id = vdev_id;
        }
        return;
    }
}

// source line 920
unsafe extern "C" fn cm_is_any_other_vdev_connecting_disconnecting(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req) -> bool {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut cur_vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    let mut vdev_arg: vdev_op_search_arg = core::mem::zeroed::<vdev_op_search_arg>();
    pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_is_any_other_vdev_connecting_disconnecting\0".as_ptr()) as *const u8), ((cur_vdev_id) as i32), (*(cm_req)).cm_id);
        return ((0 as i32)) != 0;
    }
    (vdev_arg).current_vdev_id = cur_vdev_id;
    (vdev_arg).sap_go_vdev_id = (((255 as i32)) as u8);
    (vdev_arg).sta_cli_vdev_id = (((255 as i32)) as u8);
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(cm_get_vdev_id_with_active_vdev_op), (((((&raw mut (vdev_arg))) as *mut vdev_op_search_arg)) as *mut core::ffi::c_void), (0 as u8), (((77 as i32)) as u32));
    if (((((vdev_arg).sta_cli_vdev_id) as i32)) != ((255 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Abort connection as sta/cli vdev %d is disconnecting\0".as_ptr()) as *const u8), ((b"cm_is_any_other_vdev_connecting_disconnecting\0".as_ptr()) as *const u8), ((cur_vdev_id) as i32), (*(cm_req)).cm_id, (((vdev_arg).sta_cli_vdev_id) as i32));
        return ((1 as i32)) != 0;
    }
    if ((!(((*(cm_req)).connect_req).cur_candidate).is_null()) && ((((((vdev_arg).sap_go_vdev_id) as i32)) != ((255 as i32))))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Avoid next candidate as SAP/GO/NDI vdev %d has pending vdev op\0".as_ptr()) as *const u8), ((b"cm_is_any_other_vdev_connecting_disconnecting\0".as_ptr()) as *const u8), ((cur_vdev_id) as i32), (*(cm_req)).cm_id, (((vdev_arg).sap_go_vdev_id) as i32));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_inform_dlm_connect_complete(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_connect_resp) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_inform_dlm_connect_complete\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(resp)).cm_id);
        return (((16 as i32)) as u32);
    }
    if (((0 as u32)) == ((*(resp)).connect_status)) {
        wlan_dlm_update_bssid_connect_params(pdev, (*(resp)).bssid, (0 as u32));
    }
    return (0 as u32);
}

// source line 997
unsafe extern "C" fn cm_is_retry_with_same_candidate(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_connect_req, mut resp: *mut wlan_cm_connect_resp) -> bool {
    let mut max_retry_count: u8 = 0 as u8;
    let mut key_mgmt: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut sae_connection: bool = false;
    let mut is_mlo_vdev: bool = false;
    let mut status: u32 = 0 as u32;
    let mut mlo_link_num: u8 = 0 as u8;
    let mut freq: u32 = 0 as u32;
    '__lbl_use_same_candidate: {
        max_retry_count = (((1 as i32)) as u8);
        is_mlo_vdev = ((0 as i32)) != 0;
        psoc = wlan_pdev_get_psoc(wlan_vdev_get_pdev((*(cm_ctx)).vdev));
        key_mgmt = ((*((*((*(req)).cur_candidate)).entry)).neg_sec_info).key_mgmt;
        freq = ((*((*((*(req)).cur_candidate)).entry)).channel).chan_freq;
        is_mlo_vdev = wlan_vdev_mlme_is_mlo_vdev((*(cm_ctx)).vdev);
        mlo_link_num = wlan_mlme_get_sta_mlo_conn_max_num(psoc);
        if (((((*(resp)).status_code) == ((((53 as i32)) as u32)))) || ((((*(resp)).status_code) == ((((30 as i32)) as u32))))) {
            break '__lbl_use_same_candidate;
        }
        sae_connection = (((key_mgmt) & ((((402656256 as i32)) as u32)))) != 0;
        if sae_connection {
            wlan_mlme_get_sae_assoc_retry_count(psoc, (((&raw mut (max_retry_count))) as *mut u8));
        }
        if (((((*(resp)).reason) == ((((6 as i32)) as u32)))) && (((qdf_list_size((*(req)).candidate_list)) == ((((1 as i32)) as u32))))) {
            if policy_mgr_will_freq_lead_to_mcc(psoc, freq) {
                return ((0 as i32)) != 0;
            }
            break '__lbl_use_same_candidate;
        }
        if (((((*(resp)).reason) == ((((10 as i32)) as u32)))) && ((((((sae_connection) as i32)) != 0) || ((((mlme_get_reconn_after_assoc_timeout_flag(psoc, (*(resp)).vdev_id)) as i32)) != 0)))) {
            break '__lbl_use_same_candidate;
        }
        return ((0 as i32)) != 0;
    } // label: use_same_candidate
    if (((((*(req)).cur_candidate_retries) as i32)) >= (((max_retry_count) as i32))) {
        return ((0 as i32)) != 0;
    }
    status = cm_if_mgr_validate_candidate(cm_ctx, (*((*(req)).cur_candidate)).entry);
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Retry again with %pM, status code %d reason %d key_mgmt 0x%x retry count %d max retry %d\0".as_ptr()) as *const u8), ((b"cm_is_retry_with_same_candidate\0".as_ptr()) as *const u8), (((*(resp)).vdev_id) as i32), (*(resp)).cm_id, (((&raw mut ((*(resp)).bssid).bytes)) as *mut u8), (*(resp)).status_code, (*(resp)).reason, key_mgmt, (((*(req)).cur_candidate_retries) as i32), ((max_retry_count) as i32));
    { let __lp = ((&raw mut (*(req)).cur_candidate_retries)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ((1 as i32)) != 0;
    false
}

// source line 1100
unsafe extern "C" fn cm_is_time_allowed_for_connect_attempt(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_connect_req) -> bool {
    let mut time_since_connect_active: u64 = 0 as u64;
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    time_since_connect_active = ((qdf_mc_timer_get_system_time()).wrapping_sub((*(req)).connect_active_time));
    if ((time_since_connect_active) >= ((((25000 as i32)) as u64))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Max time allocated (%d ms) for connect completed, cur time %lu, active time %lu and diff %lu\0".as_ptr()) as *const u8), ((b"cm_is_time_allowed_for_connect_attempt\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(req)).cm_id, (25000 as i32), qdf_mc_timer_get_system_time(), (*(req)).connect_active_time, time_since_connect_active);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1121
#[inline(always)]
unsafe extern "C" fn cm_update_advance_filter(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut filter: *mut scan_filter, mut cm_req: *mut cm_connect_req) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    (*(filter)).bss_type = (((1 as i32)) as u32);
    scan_filter::__bf_set_enable_adaptive_11r(((filter) as *mut scan_filter), ((wlan_mlme_adaptive_11r_enabled(psoc)) as u16));
    if ((wlan_vdev_mlme_get_opmode((*(cm_ctx)).vdev)) != ((0 as u32))) {
        return;
    }
    if (!(((*(cm_req)).req).is_non_assoc_link)) {
        wlan_cm_dual_sta_roam_update_connect_channels(psoc, filter);
    }
    (*(filter)).dot11mode = ((*(cm_req)).req).dot11mode_filter;
    cm_update_fils_scan_filter(filter, cm_req);
    (*(filter)).mrsno_gen = wlan_vdev_get_rsno_gen_supported((*(cm_ctx)).vdev);
}

// source line 1145
unsafe extern "C" fn cm_update_security_filter(mut filter: *mut scan_filter, mut req: *mut wlan_cm_connect_req) {
    if (((((((wlan_cm_connect_req::__bf_get_force_rsne_override(((req) as *const wlan_cm_connect_req))) as i32)) != 0) || ((((wlan_cm_connect_req::__bf_get_is_wps_connection(((req) as *const wlan_cm_connect_req))) as i32)) != 0))) || ((((wlan_cm_connect_req::__bf_get_is_osen_connection(((req) as *const wlan_cm_connect_req))) as i32)) != 0)) {
        scan_filter::__bf_set_ignore_auth_enc_type(((filter) as *mut scan_filter), (((1 as i32)) as u16));
        return;
    }
    (*(filter)).authmodeset = ((*(req)).crypto).auth_type;
    (*(filter)).ucastcipherset = ((*(req)).crypto).ciphers_pairwise;
    (*(filter)).key_mgmt = ((*(req)).crypto).akm_suites;
    (*(filter)).mcastcipherset = ((*(req)).crypto).group_cipher;
    (*(filter)).mgmtcipherset = ((*(req)).crypto).mgmt_ciphers;
    cm_set_pmf_caps(req, filter);
}

// source line 1171
unsafe extern "C" fn cm_set_fils_wep_key(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp) {
    let mut cipher: i32 = 0 as i32;
    let mut broadcast_mac: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    if cm_is_fils_connection(resp) {
        cm_set_fils_key(cm_ctx, resp);
        return;
    }
    cipher = wlan_crypto_get_param((*(cm_ctx)).vdev, (((1 as i32)) as u32));
    if ((cipher) < ((0 as i32))) {
        return;
    }
    if (!((((cipher) & ((98304 as i32)))) != 0)) {
        return;
    }
    cm_set_key(cm_ctx, ((1 as i32)) != 0, (0 as u8), (((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr));
    cm_set_key(cm_ctx, ((0 as i32)) != 0, (0 as u8), (((&raw mut (broadcast_mac))) as *mut qdf_mac_addr));
}

// source line 1196
unsafe extern "C" fn cm_teardown_tdls(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    wlan_tdls_check_and_teardown_links_sync(psoc, vdev);
}

// source line 1208
unsafe extern "C" fn cm_handle_connect_start_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
        cm_teardown_tdls(vdev);
    }
    wlan_cm_set_force_20mhz_in_24ghz(vdev, ((((((*(req)).ht_caps) as i32)) & ((2 as i32)))) != 0);
    return (0 as u32);
}

// source line 1363
unsafe extern "C" fn cm_connect_prepare_scan_filter(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req, mut filter: *mut scan_filter, mut security_valid_for_6ghz: bool) {
    if (!(qdf_is_macaddr_zero((((((&raw mut ((*(cm_req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        (*(filter)).num_of_bssid = (((1 as i32)) as u8);
        qdf_copy_macaddr((((((((&raw mut (*(filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr), (((((&raw mut ((*(cm_req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
    qdf_copy_macaddr((((&raw mut (*(filter)).bssid_hint)) as *mut qdf_mac_addr), (((((&raw mut ((*(cm_req)).req).bssid_hint)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (*(filter)).num_of_ssid = (((1 as i32)) as u8);
    qdf_mem_copy((((((((((&raw mut (*(filter)).ssid_list)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_ssid)) as *mut core::ffi::c_void), (((((&raw mut ((*(cm_req)).req).ssid)) as *mut wlan_ssid)) as *const core::ffi::c_void), (((33u64)) as u32));
    if (((*(cm_req)).req).chan_freq) != 0 {
        (*(filter)).num_of_channels = (((1 as i32)) as u16);
        (*((((&raw mut (*(filter)).chan_freq_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(cm_req)).req).chan_freq;
    }
    if (!(security_valid_for_6ghz)) {
        scan_filter::__bf_set_ignore_6ghz_channel(((filter) as *mut scan_filter), (((1 as i32)) as u16));
    }
    if ((*(cm_req)).req).is_non_assoc_link {
        scan_filter::__bf_set_ignore_6ghz_channel(((filter) as *mut scan_filter), (0 as u16));
    }
    cm_update_security_filter(filter, (((&raw mut (*(cm_req)).req)) as *mut wlan_cm_connect_req));
    cm_update_advance_filter(pdev, cm_ctx, filter, cm_req);
}

// source line 1397
unsafe extern "C" fn cm_is_scan_support(mut cm_req: *mut cm_connect_req) -> u32 {
    if ((*(cm_req)).req).is_non_assoc_link {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1423
unsafe extern "C" fn cm_update_mlo_filter(mut pdev: *mut wlan_objmgr_pdev, mut cm_req: *mut cm_connect_req, mut filter: *mut scan_filter) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    (*(filter)).band_bitmap = ((wlan_mlme_get_sta_mlo_conn_band_bmp(psoc)) as u32);
    if ((*(cm_req)).req).is_non_assoc_link {
        (*(filter)).band_bitmap = (((*(filter)).band_bitmap) | ((((112 as i32)) as u32)));
        scan_filter::__bf_set_match_mld_addr(((filter) as *mut scan_filter), (((1 as i32)) as u16));
        qdf_copy_macaddr((((&raw mut (*(filter)).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut ((*(cm_req)).req).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        scan_filter::__bf_set_match_link_id(((filter) as *mut scan_filter), (((1 as i32)) as u16));
        (*(filter)).link_id = ((*(cm_req)).req).link_id;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: band bitmap: 0x%x\0".as_ptr()) as *const u8), ((((*(cm_req)).req).vdev_id) as i32), (*(cm_req)).cm_id, (*(filter)).band_bitmap);
    return (0 as u32);
}

// source line 1455
unsafe extern "C" fn cm_fill_nontx_scan_params(mut req: *mut cm_nontx_mbssid_scan_params, mut bssid: *mut qdf_mac_addr, mut short_ssid: u32, mut freq: u32) -> u32 {
    let mut idx: u8 = 0 as u8;
    let mut chan_list: *mut chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_list);
    let mut bssid_list: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut num_bss: u8 = 0 as u8;
    let mut bssid_hint: *mut hint_bssid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hint_bssid);
    '__lbl_fill_chan: {
        chan_list = (((&raw mut (*(req)).chan_list)) as *mut chan_list);
        bssid_list = (((((((&raw mut (*(req)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr);
        if wlan_reg_is_6ghz_chan_freq(((freq) as u16)) {
            num_bss = (((*(req)).num_hint_bssid) as u8);
            bssid_hint = (((((((&raw mut (*(req)).hint_bssid)) as *mut hint_bssid)).wrapping_offset(((0 as i32)) as isize))) as *mut hint_bssid);
            if ((((num_bss) as i32)) >= ((10 as i32))) {
                return (((1 as i32)) as u32);
            }
            {
                idx = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((((idx) as i32)) < (((num_bss) as i32)))) { break '__kf_loop_1; }
                    if qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), (((((&raw mut ((*(bssid_hint).wrapping_offset((idx) as isize))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                        return (((6 as i32)) as u32);
                    }
                }
            }
            qdf_copy_macaddr((((&raw mut ((*(bssid_hint).wrapping_offset((num_bss) as isize))).bssid)) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
            ((*(bssid_hint).wrapping_offset((num_bss) as isize))).freq_flags = ((freq) << (((16 as i32)) as u32));
            { let __lp = ((&raw mut (*(req)).num_hint_bssid)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            ((*((((&raw mut (*(req)).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset((num_bss) as isize))).short_ssid = short_ssid;
            ((*((((&raw mut (*(req)).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset((num_bss) as isize))).freq_flags = ((freq) << (((16 as i32)) as u32));
            { let __lp = ((&raw mut (*(req)).num_hint_s_ssid)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__lbl_fill_chan;
        }
        if (((*(req)).num_bssid) >= ((((4 as i32)) as u32))) {
            return (((1 as i32)) as u32);
        }
        {
            idx = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as u32)) < ((*(req)).num_bssid))) { break '__kf_loop_2; }
                if qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), ((((((bssid_list).wrapping_offset((idx) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    return (((6 as i32)) as u32);
                }
            }
        }
        qdf_copy_macaddr(((((bssid_list).wrapping_offset(((*(req)).num_bssid) as isize))) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
        { let __lp = ((&raw mut (*(req)).num_bssid)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: fill_chan
    {
        idx = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((((*(chan_list)).num_chan) as i32)))) { break '__kf_loop_3; }
            if ((((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).freq) == (freq)) {
                return (0 as u32);
            }
        }
    }
    ((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset(({ let __lp = ((&raw mut (*(chan_list)).num_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))).freq = freq;
    return (0 as u32);
    0 as u32
}

// source line 1505
unsafe extern "C" fn cm_prepare_scan_params_for_nontx(mut pdev: *mut wlan_objmgr_pdev, mut candidate_list: *mut qdf_list_s, mut cm_req: *mut cm_connect_req) {
    let mut status: u32 = 0 as u32;
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut rnr: *mut rnr_bss_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rnr_bss_info);
    let mut link_info: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut score_config: *mut scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scoring_cfg);
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut idx: u8 = 0 as u8;
    let mut cur_cnt: u8 = 0 as u8;
    let mut short_ssid: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                cur_cnt = (0 as u8);
                short_ssid = (0 as u32);
                psoc = wlan_pdev_get_psoc(pdev);
                if (!(!(psoc).is_null())) {
                    return;
                }
                mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
                if (!(!(mlme_psoc_obj).is_null())) {
                    return;
                }
                score_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg);
                if (((((((!(((*(score_config)).scan_nontx_search_thresh) != 0))) || (((*(cm_req)).scan_id) != 0))) || (!((*(cm_req)).candidate_list).is_null()))) || ((((cm_is_nontx_scan_params_valid(cm_req)) as i32)) != 0)) {
                    return;
                }
                qdf_list_peek_front(candidate_list, (((&raw mut (cur_node))) as *mut *mut list_head));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(cur_node).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                qdf_list_peek_next(candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                scan_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
                scan_entry = (*(scan_node)).entry;
                mld_addr = util_scan_entry_mldaddr(scan_entry);
                if (((!((((*(scan_entry)).mbssid_info).profile_num) != 0))) || ((!(!(mld_addr).is_null())))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!((short_ssid) != 0)) {
                    {
                        idx = (0 as u8);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                            if !(((((idx) as i32)) < (((((*(scan_entry)).rnr).count) as i32)))) { break '__kf_loop_1; }
                            rnr = (((((((&raw mut ((*(scan_entry)).rnr).bss_info)) as *mut rnr_bss_info)).wrapping_offset((idx) as isize))) as *mut rnr_bss_info);
                            if (((((!((*(rnr)).mld_info_valid))) || (((((core::ptr::read_unaligned(((&raw mut ((*(rnr)).mld_info).mld_id)) as *const u8)) as i32)) == ((255 as i32)))))) || ((((((core::ptr::read_unaligned(((&raw mut ((*(rnr)).mld_info).mld_id)) as *const u8)) as i32)) != 0) && (((((core::ptr::read_unaligned(((&raw mut ((*(rnr)).mld_info).mld_id)) as *const u8)) as i32)) != (((((*(scan_entry)).mbssid_info).profile_num) as i32))))))) {
                                continue '__kf_loop_1;
                            }
                            short_ssid = (*(rnr)).short_ssid;
                            break '__kf_loop_1;
                        }
                    }
                    if (!((short_ssid) != 0)) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                {
                    idx = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((((idx) as i32)) < (((((*(scan_entry)).ml_info).num_links) as i32)))) { break '__kf_loop_2; }
                        link_info = (((((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((idx) as isize))) as *mut partner_link_info);
                        if (((!((*(link_info)).is_valid_link))) || (!(cm_get_entry(candidate_list, (((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), mld_addr)).is_null())) {
                            continue '__kf_loop_2;
                        } else {
                            if ((((cur_cnt) as i32)) >= ((((*(score_config)).scan_nontx_search_thresh) as i32))) {
                                (*(link_info)).is_valid_link = ((0 as i32)) != 0;
                                continue '__kf_loop_2;
                            }
                        }
                        status = cm_fill_nontx_scan_params((((&raw mut (*(cm_req)).nontx_scan_req)) as *mut cm_nontx_mbssid_scan_params), (((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), short_ssid, (((*(link_info)).freq) as u32));
                        if (((((0 as u32)) != (status))) && (((status) != ((((6 as i32)) as u32))))) {
                            return;
                        }
                        if (!(((*(cm_req)).nontx_scan_req).is_scan_params_valid)) {
                            ((*(cm_req)).nontx_scan_req).is_scan_params_valid = ((1 as i32)) != 0;
                        }
                    }
                }
                status = cm_fill_nontx_scan_params((((&raw mut (*(cm_req)).nontx_scan_req)) as *mut cm_nontx_mbssid_scan_params), (((&raw mut (*(scan_entry)).bssid)) as *mut qdf_mac_addr), short_ssid, ((*(scan_entry)).channel).chan_freq);
                if (((((0 as u32)) != (status))) && (((status) != ((((6 as i32)) as u32))))) {
                    return;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                { let __old = cur_cnt; let __nv = (__old).wrapping_add(1); cur_cnt = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1644
unsafe extern "C" fn cm_connect_fetch_candidates(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req, mut fetched_candidate_list: *mut *mut qdf_list_s, mut num_bss_found: *mut u32) -> u32 {
    let mut filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut num_bss: u32 = (0 as u32);
    let mut op_mode: u32 = 0 as u32;
    let mut candidate_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    let mut security_valid_for_6ghz: bool = false;
    let mut rsnxe: *const u8 = wlan_get_rsnxe_data_from_ie_ptr((((((*(cm_req)).req).assoc_ie).ptr) as *const u8), (((((*(cm_req)).req).assoc_ie).len) as i32));
    security_valid_for_6ghz = wlan_cm_6ghz_allowed_for_akm(wlan_pdev_get_psoc(pdev), (((*(cm_req)).req).crypto).akm_suites, (((*(cm_req)).req).crypto).rsn_caps, rsnxe, ((*(cm_req)).req).sae_pwe, (wlan_cm_connect_req::__bf_get_is_wps_connection((((&raw mut (*(cm_req)).req)) as *const wlan_cm_connect_req))) != 0);
    if (((((((*(cm_req)).req).chan_freq) != 0) && ((!(security_valid_for_6ghz))))) && ((((wlan_reg_is_6ghz_chan_freq(((((*(cm_req)).req).chan_freq) as u16))) as i32)) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: 6ghz freq (%d) given and 6Ghz not allowed for the security in connect req\0".as_ptr()) as *const u8), ((b"cm_connect_fetch_candidates\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, ((*(cm_req)).req).chan_freq);
        return (((4 as i32)) as u32);
    }
    filter = ((__qdf_mem_malloc((728u64), ((b"cm_connect_fetch_candidates\0".as_ptr()) as *const u8), (((1678 as i32)) as u32))) as *mut scan_filter);
    if (!(!(filter).is_null())) {
        return (((2 as i32)) as u32);
    }
    cm_connect_prepare_scan_filter(pdev, cm_ctx, cm_req, filter, security_valid_for_6ghz);
    cm_update_mlo_filter(pdev, cm_req, filter);
    candidate_list = wlan_scan_get_result(pdev, filter);
    if !(candidate_list).is_null() {
        num_bss = qdf_list_size(candidate_list);
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: num_entries found %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, num_bss);
    }
    (*(num_bss_found)) = num_bss;
    op_mode = wlan_vdev_mlme_get_opmode((*(cm_ctx)).vdev);
    if (((((num_bss) != 0) && (((op_mode) == ((0 as u32)))))) && ((!(((*(cm_req)).req).is_non_assoc_link)))) {
        cm_calculate_scores(cm_ctx, pdev, filter, candidate_list, (!(((*(cm_req)).scan_id) != 0)));
        cm_prepare_scan_params_for_nontx(pdev, candidate_list, cm_req);
    }
    __qdf_mem_free(((filter) as *mut core::ffi::c_void));
    if (((!(!(candidate_list).is_null()))) || ((!((qdf_list_size(candidate_list)) != 0)))) {
        if !(candidate_list).is_null() {
            wlan_scan_purge_results(candidate_list);
        }
        return (((13 as i32)) as u32);
    }
    (*(fetched_candidate_list)) = candidate_list;
    return (0 as u32);
}

// source line 1715
unsafe extern "C" fn cm_connect_get_candidates(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req) -> u32 {
    let mut num_bss: u32 = (0 as u32);
    let mut candidate_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    let mut status: u32 = cm_connect_fetch_candidates(pdev, cm_ctx, cm_req, (((&raw mut (candidate_list))) as *mut *mut qdf_list_s), (((&raw mut (num_bss))) as *mut u32));
    if (((((0 as u32)) != (status))) || ((((!(((*(cm_req)).scan_id) != 0))) && ((((cm_is_nontx_scan_params_valid(cm_req)) as i32)) != 0)))) {
        if !(candidate_list).is_null() {
            wlan_scan_purge_results(candidate_list);
        }
        if cm_is_nontx_scan_params_valid(cm_req) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x:  Do scan for ssid for nontx profiles\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
        } else {
            qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: no valid candidate found, num_bss %d scan_id %d\0".as_ptr()) as *const u8), ((b"cm_connect_get_candidates\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, num_bss, (*(cm_req)).scan_id);
        }
        if ((((((*(cm_req)).scan_id) != 0) || ((((num_bss) != 0) && ((!(cm_is_nontx_scan_params_valid(cm_req)))))))) || ((((0 as u32)) != (cm_is_scan_support(cm_req))))) {
            return (((13 as i32)) as u32);
        }
        status = cm_sm_deliver_event_sync(cm_ctx, (((1 as i32)) as u32), (((2512u64)) as u16), ((cm_req) as *mut core::ffi::c_void));
        if (((0 as u32)) == (status)) {
            status = (((24 as i32)) as u32);
        }
        return status;
    }
    (*(cm_req)).candidate_list = candidate_list;
    return status;
}

// source line 1771
unsafe extern "C" fn cm_update_candidate_list(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req, mut prev_candidate: *mut scan_cache_node, mut new_entry_added: *mut bool) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut num_bss: u32 = 0 as u32;
    let mut candidate_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut scan_entry: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut bssid: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut found: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                num_bss = (0 as u32);
                candidate_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
                vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
                cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
                if (!(!(pdev).is_null())) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_update_candidate_list\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
                    return;
                }
                status = cm_connect_fetch_candidates(pdev, cm_ctx, cm_req, (((&raw mut (candidate_list))) as *mut *mut qdf_list_s), (((&raw mut (num_bss))) as *mut u32));
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: failed to fetch bss: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, num_bss);
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((qdf_list_peek_front(candidate_list, (((&raw mut (cur_node))) as *mut *mut list_head))) != ((0 as u32))) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: failed to peer front of candidate_list\0".as_ptr()) as *const u8), ((b"cm_update_candidate_list\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(cur_node).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                qdf_list_peek_next(candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                scan_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
                bssid = (((&raw mut (*((*(scan_entry)).entry)).bssid)) as *mut qdf_mac_addr);
                if (((((qdf_is_macaddr_zero(((bssid) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_broadcast(((bssid) as *const qdf_mac_addr))) as i32)) != 0)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                found = cm_find_bss_from_candidate_list((*(cm_req)).candidate_list, bssid, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut scan_cache_node));
                if found {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                status = qdf_list_remove_node(candidate_list, cur_node);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: failed to remove node for %pM from candidate list\0".as_ptr()) as *const u8), ((b"cm_update_candidate_list\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                status = qdf_list_insert_after((*(cm_req)).candidate_list, (((&raw mut (*(scan_entry)).node)) as *mut list_head), (((&raw mut (*(prev_candidate)).node)) as *mut list_head));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: failed to insert node for %pM to candidate list\0".as_ptr()) as *const u8), ((b"cm_update_candidate_list\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8));
                    util_scan_free_cache_entry((*(scan_entry)).entry);
                    __qdf_mem_free(((scan_entry) as *mut core::ffi::c_void));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                (*(new_entry_added)) = ((1 as i32)) != 0;
                prev_candidate = scan_entry;
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: insert new node %pM to candidate list\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: free_list
            4 => {
                if !(candidate_list).is_null() {
                    wlan_scan_purge_results(candidate_list);
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_if_mgr_inform_connect_complete(mut vdev: *mut wlan_objmgr_vdev, mut connect_status: u32) -> u32 {
    let mut connect_complete: *mut if_mgr_event_data = ((__qdf_mem_malloc((56u64), ((b"cm_if_mgr_inform_connect_complete\0".as_ptr()) as *const u8), (((1868 as i32)) as u32))) as *mut if_mgr_event_data);
    if (!(!(connect_complete).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(connect_complete)).status = connect_status;
    if_mgr_deliver_event(vdev, (((1 as i32)) as u32), connect_complete);
    __qdf_mem_free(((connect_complete) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1881
unsafe extern "C" fn cm_if_mgr_inform_connect_start(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return if_mgr_deliver_event(vdev, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut if_mgr_event_data));
}

// source line 1887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_connect_req_in_non_init_state(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req, mut cm_state_substate: u32) -> u32 {
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    if cm_is_connect_req_reassoc((((&raw mut (*(cm_req)).req)) as *mut wlan_cm_connect_req)) {
        wlan_cm_connect_req::__bf_set_reassoc_in_non_init((((&raw mut (*(cm_req)).req)) as *mut wlan_cm_connect_req), (((1 as i32)) as u8));
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Reassoc received in %d state\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, cm_state_substate);
    }
    if cm_is_link_switch_connect_req(cm_req) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Ignore connect req from source %d state %d\0".as_ptr()) as *const u8), ((b"cm_handle_connect_req_in_non_init_state\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, ((*(cm_req)).req).source, cm_state_substate);
        return (((4 as i32)) as u32);
    }
    let __kf_sw_s_1: usize = match ((cm_state_substate) as i128) {
        4 => 0,
        2 => 1,
        9 => 2,
        8 => 3,
        7 => 4,
        3 => 5,
        _ => 6,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if cm_roam_offload_enabled(wlan_vdev_get_psoc((*(cm_ctx)).vdev)) {
                cm_flush_pending_request(cm_ctx, (((251658240 as i32)) as u32), ((0 as i32)) != 0);
            }
        }
        if __kf_sw_s_1 <= 2 {
            cm_initiate_internal_disconnect(cm_ctx);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            cm_vdev_scan_cancel(wlan_vdev_get_pdev((*(cm_ctx)).vdev), (*(cm_ctx)).vdev);
        }
        if __kf_sw_s_1 <= 4 {
            cm_flush_pending_request(cm_ctx, (((201326592 as i32)) as u32), ((0 as i32)) != 0);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            if ((*(cm_ctx)).connect_count) != 0 {
                cm_flush_pending_request(cm_ctx, (((201326592 as i32)) as u32), ((1 as i32)) != 0);
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Connect req in invalid state %d\0".as_ptr()) as *const u8), ((b"cm_handle_connect_req_in_non_init_state\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, cm_state_substate);
            return (((16 as i32)) as u32);
        }
    }
    return cm_add_connect_req_to_list(cm_ctx, cm_req);
}

// source line 1998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_start(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_connect_req) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reason: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_connect_err: {
        reason = (((14 as i32)) as u32);
        vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
        pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_connect_start\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
            break '__lbl_connect_err;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_connect_start\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
            break '__lbl_connect_err;
        }
        if (!(((*(cm_req)).scan_id) != 0)) {
            cm_if_mgr_inform_connect_start((*(cm_ctx)).vdev);
            status = mlme_cm_connect_start_ind((*(cm_ctx)).vdev, (((&raw mut (*(cm_req)).req)) as *mut wlan_cm_connect_req));
            if (((0 as u32)) != (status)) {
                reason = (((1 as i32)) as u32);
                break '__lbl_connect_err;
            }
        }
        if mlo_is_sta_bridge_vdev((*(cm_ctx)).vdev) {
            status = cm_ser_connect_req(pdev, cm_ctx, cm_req);
            if (((0 as u32)) != (status)) {
                reason = (((12 as i32)) as u32);
                break '__lbl_connect_err;
            }
            return (0 as u32);
        }
        status = cm_connect_get_candidates(pdev, cm_ctx, cm_req);
        if ((status) == ((((24 as i32)) as u32))) {
            return (0 as u32);
        }
        if (((0 as u32)) != (status)) {
            reason = (((1 as i32)) as u32);
            break '__lbl_connect_err;
        }
        status = cm_check_for_bearer_switch(psoc, (*(cm_req)).candidate_list, vdev_id, (*(cm_req)).cm_id);
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Connect will continue after bearer switch\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
            return (0 as u32);
        }
        status = cm_check_for_hw_mode_change(psoc, (*(cm_req)).candidate_list, vdev_id, (*(cm_req)).cm_id);
        if (((((0 as u32)) != (status))) && (((status) != ((((6 as i32)) as u32))))) {
            reason = (((11 as i32)) as u32);
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to set HW mode change\0".as_ptr()) as *const u8), ((b"cm_connect_start\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
            break '__lbl_connect_err;
        } else {
            if (((0 as u32)) == (status)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Connect will continue after HW mode change\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
                return (0 as u32);
            }
        }
        status = cm_ser_connect_req(pdev, cm_ctx, cm_req);
        if (((0 as u32)) != (status)) {
            reason = (((12 as i32)) as u32);
            break '__lbl_connect_err;
        }
        return (0 as u32);
    } // label: connect_err
    return cm_send_connect_start_fail(cm_ctx, cm_req, reason);
    0 as u32
}

// source line 2090
unsafe extern "C" fn cm_modify_partner_info_based_on_dbs_or_sbs_mode(mut psoc: *mut wlan_objmgr_psoc, mut cm_id: u32, mut scan_entry: *mut scan_cache_entry, mut partner_info: *mut mlo_partner_info) {
    let mut i: u16 = 0 as u16;
    let mut assoc_freq: u32 = 0 as u32;
    let mut partner_freq: u32 = 0 as u32;
    let mut tmp_link_info: mlo_link_info = core::mem::zeroed::<mlo_link_info>();
    let mut best_partner_idx: u8 = 0 as u8;
    let mut best_partner_idx_2g: u8 = 0 as u8;
    let mut best_partner_idx_5g: u8 = 0 as u8;
    let mut vdev_id: u16 = ((((((cm_id) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u16);
    assoc_freq = ((*(scan_entry)).channel).chan_freq;
    best_partner_idx_2g = (*(partner_info)).num_partner_links;
    best_partner_idx_5g = (*(partner_info)).num_partner_links;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(partner_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            partner_freq = ((((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).chan_freq) as u32);
            if (((!(policy_mgr_is_hw_dbs_capable(psoc)))) && ((!(wlan_reg_is_24ghz_ch_freq(partner_freq))))) {
                best_partner_idx_5g = ((i) as u8);
            } else {
                if (!(policy_mgr_2_freq_always_on_same_mac(psoc, assoc_freq, partner_freq))) {
                    if wlan_reg_is_24ghz_ch_freq(partner_freq) {
                        best_partner_idx_2g = ((i) as u8);
                    } else {
                        best_partner_idx_5g = ((i) as u8);
                    }
                    break '__kf_loop_1;
                }
            }
        }
    }
    if ((((((best_partner_idx_5g) as i32)) == ((((*(partner_info)).num_partner_links) as i32)))) && (((((best_partner_idx_2g) as i32)) == ((((*(partner_info)).num_partner_links) as i32))))) {
        return;
    }
    if ((((best_partner_idx_5g) as i32)) != ((((*(partner_info)).num_partner_links) as i32))) {
        best_partner_idx = best_partner_idx_5g;
    } else {
        if ((((best_partner_idx_2g) as i32)) != ((((*(partner_info)).num_partner_links) as i32))) {
            best_partner_idx = best_partner_idx_2g;
        } else {
            return;
        }
    }
    if ((((best_partner_idx) as i32)) == ((0 as i32))) {
        return;
    }
    tmp_link_info = (*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((best_partner_idx) as isize));
    (*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((best_partner_idx) as isize)) = tmp_link_info;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Updated no. of partner links: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, (((*(partner_info)).num_partner_links) as i32));
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(partner_info)).num_partner_links) as i32)))) { break '__kf_loop_2; }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Partner link id: %d mac:%pM freq: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, ((((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32), (((&raw mut (((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8), ((((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).chan_freq) as i32));
        }
    }
}

// source line 2155
unsafe extern "C" fn cm_adjust_partner_links_based_on_oui(mut psoc: *mut wlan_objmgr_psoc, mut scan_entry: *mut scan_cache_entry, mut partner_info: *mut mlo_partner_info, mut cm_req: *mut cm_req) {
    let mut attr: action_oui_search_attr = { let mut __init: action_oui_search_attr = core::mem::zeroed();
__init.ie_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    let mut max_def_link: u8 = (((1 as i32)) as u8);
    (attr).ie_data = util_scan_entry_ie_data(scan_entry);
    (attr).ie_length = ((util_scan_entry_ie_len(scan_entry)) as u32);
    if (!(wlan_action_oui_search(psoc, (((&raw mut (attr))) as *mut action_oui_search_attr), (((16 as i32)) as u32)))) {
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Downgrade %pM partner links from %d to %d\0".as_ptr()) as *const u8), (((((*(cm_req)).connect_req).req).vdev_id) as i32), (*(cm_req)).cm_id, (((&raw mut (((*(scan_entry)).ml_info).mld_mac_addr).bytes)) as *mut u8), (((*(partner_info)).num_partner_links) as i32), ((max_def_link) as i32));
    qdf_mem_zero((((((((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((max_def_link) as isize))) as *mut mlo_link_info)) as *mut core::ffi::c_void), (((((48u64)).wrapping_mul((((((((*(partner_info)).num_partner_links) as i32)).wrapping_sub(((max_def_link) as i32)))) as u64)))) as u32));
    (*(partner_info)).num_partner_links = max_def_link;
}

// source line 2183
unsafe extern "C" fn cm_connect_req_update_ml_partner_info(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req, mut same_candidate_used: bool) {
    let mut eht_capable: bool = ((0 as i32)) != 0;
    let mut conn_req: *mut cm_connect_req = (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlo_support_link_num: u8 = 0 as u8;
    let mut scan_entry: *mut scan_cache_entry = (*((*(conn_req)).cur_candidate)).entry;
    let mut partner_info: *mut mlo_partner_info = (((&raw mut ((*(conn_req)).req).ml_parnter_info)) as *mut mlo_partner_info);
    psoc = wlan_vdev_get_psoc((*(cm_ctx)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"cm_connect_req_update_ml_partner_info\0".as_ptr()) as *const u8));
        return;
    }
    wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capable))) as *mut bool));
    if (((((((same_candidate_used) as i32)) != 0) || ((!(eht_capable))))) || ((!(cm_bss_peer_is_assoc_peer(conn_req))))) {
        return;
    }
    mlo_support_link_num = wlan_mlme_get_sta_mlo_conn_max_num(psoc);
    cm_get_ml_partner_info(psoc, conn_req, mlo_support_link_num);
    cm_modify_partner_info_based_on_dbs_or_sbs_mode(psoc, (*(cm_req)).cm_id, scan_entry, partner_info);
    if ((((((mlo_support_link_num) as i32)) <= ((2 as i32)))) || ((((((((*(conn_req)).req).ml_parnter_info).num_partner_links) as i32)) < ((2 as i32))))) {
        return;
    }
    cm_adjust_partner_links_based_on_oui(psoc, scan_entry, partner_info, cm_req);
}

// source line 2228
unsafe extern "C" fn cm_override_partner_link_akm(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req) {
    let mut cur_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(((*(cm_req)).connect_req).cur_candidate).is_null())) {
        return;
    }
    assoc_vdev = wlan_mlo_get_assoc_link_vdev((*(cm_ctx)).vdev);
    if (!(!(assoc_vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc vdev not found\0".as_ptr()) as *const u8), ((b"cm_override_partner_link_akm\0".as_ptr()) as *const u8));
        return;
    }
    cur_entry = (*(((*(cm_req)).connect_req).cur_candidate)).entry;
    ((*(cur_entry)).neg_sec_info).key_mgmt = ((wlan_crypto_get_param(assoc_vdev, (((7 as i32)) as u32))) as u32);
}

// source line 2279
unsafe extern "C" fn cm_get_valid_candidate(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req, mut resp: *mut wlan_cm_connect_resp, mut same_candidate_used: *mut bool) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut new_candidate: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut prev_candidate: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut use_same_candidate: bool = false;
    let mut akm: i32 = 0 as i32;
    let mut pmksa_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut canidate_list_updated: bool = false;
    let mut dlm_canidate_list_updated: bool = false;
    '__lbl_flush_single_pmk: {
        '__lbl_try_same_candidate: {
            scan_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
            cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            new_candidate = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
            status = (0 as u32);
            vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
            use_same_candidate = ((0 as i32)) != 0;
            canidate_list_updated = ((0 as i32)) != 0;
            dlm_canidate_list_updated = ((0 as i32)) != 0;
            psoc = wlan_vdev_get_psoc((*(cm_ctx)).vdev);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_get_valid_candidate\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
                return (((16 as i32)) as u32);
            }
            prev_candidate = ((*(cm_req)).connect_req).cur_candidate;
            if cm_is_any_other_vdev_connecting_disconnecting(cm_ctx, cm_req) {
                status = (((16 as i32)) as u32);
                break '__lbl_flush_single_pmk;
            }
            if ((((((*(cm_req)).connect_req).connect_attempts) as i32)) >= ((((*(cm_ctx)).max_connect_attempts) as i32))) {
                qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: %d attempts tried, max %d\0".as_ptr()) as *const u8), ((b"cm_get_valid_candidate\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, ((((*(cm_req)).connect_req).connect_attempts) as i32), (((*(cm_ctx)).max_connect_attempts) as i32));
                status = (((16 as i32)) as u32);
                break '__lbl_flush_single_pmk;
            }
            if (((((((*(cm_req)).connect_req).connect_attempts) as i32)) != 0) && ((!(cm_is_time_allowed_for_connect_attempt(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req)))))) {
                status = (((16 as i32)) as u32);
                break '__lbl_flush_single_pmk;
            }
            if ((((!(prev_candidate).is_null()) && (!(resp).is_null()))) && ((((cm_is_retry_with_same_candidate(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req), resp)) as i32)) != 0)) {
                new_candidate = prev_candidate;
                use_same_candidate = ((1 as i32)) != 0;
                break '__lbl_try_same_candidate;
            }
            if !(prev_candidate).is_null() {
                cm_update_candidate_list(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req), prev_candidate, (((&raw mut (canidate_list_updated))) as *mut bool));
                cm_update_dlm_mlo_score(wlan_vdev_get_pdev((*(cm_ctx)).vdev), ((*(cm_req)).connect_req).candidate_list, (((&raw mut (*(prev_candidate)).node)) as *mut list_head), (((&raw mut (dlm_canidate_list_updated))) as *mut bool));
                if (((((dlm_canidate_list_updated) as i32)) != 0) || ((((canidate_list_updated) as i32)) != 0)) {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: dump updated candidate list\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
                    cm_print_candidate_list(((*(cm_req)).connect_req).candidate_list);
                }
                qdf_list_peek_next(((*(cm_req)).connect_req).candidate_list, (((&raw mut (*(prev_candidate)).node)) as *mut list_head), (((&raw mut (cur_node))) as *mut *mut list_head));
            } else {
                qdf_list_peek_front(((*(cm_req)).connect_req).candidate_list, (((&raw mut (cur_node))) as *mut *mut list_head));
            }
            '__kf_loop_1: while !(cur_node).is_null() {
                qdf_list_peek_next(((*(cm_req)).connect_req).candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                scan_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
                status = cm_if_mgr_validate_candidate(cm_ctx, (*(scan_node)).entry);
                if (((0 as u32)) == (status)) {
                    new_candidate = scan_node;
                    break '__kf_loop_1;
                }
                cm_store_n_send_failed_candidate(cm_ctx, (*(cm_req)).cm_id);
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            }
            if (!(!(cur_node).is_null())) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: No more candidates left\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
                ((*(cm_req)).connect_req).cur_candidate = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
                status = (((16 as i32)) as u32);
                break '__lbl_flush_single_pmk;
            }
            ((*(cm_req)).connect_req).cur_candidate_retries = (0 as u8);
        } // label: try_same_candidate
        { let __lp = ((&raw mut ((*(cm_req)).connect_req).connect_attempts)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*(cm_req)).connect_req).cur_candidate = new_candidate;
        cm_connect_req_update_ml_partner_info(cm_ctx, cm_req, use_same_candidate);
        if (((!(use_same_candidate))) && ((((wlan_vdev_mlme_is_mlo_link_vdev((*(cm_ctx)).vdev)) as i32)) != 0)) {
            cm_override_partner_link_akm(cm_ctx, cm_req);
        }
    } // label: flush_single_pmk
    akm = wlan_crypto_get_param((*(cm_ctx)).vdev, (((7 as i32)) as u32));
    if ((((((!(prev_candidate).is_null()) && ((!(use_same_candidate))))) && ((((util_scan_entry_single_pmk(psoc, (*(prev_candidate)).entry)) as i32)) != 0))) && ((((((akm) & ((1024 as i32)))) != 0) || ((((akm) & ((134217728 as i32)))) != 0)))) {
        pmksa_mac = (((&raw mut (*((*(prev_candidate)).entry)).bssid)) as *mut qdf_mac_addr);
        cm_delete_pmksa_for_single_pmk_bssid(cm_ctx, pmksa_mac);
        pmksa_mac = util_scan_entry_mldaddr((*(prev_candidate)).entry);
        if !(pmksa_mac).is_null() {
            cm_delete_pmksa_for_single_pmk_bssid(cm_ctx, pmksa_mac);
        }
    }
    if !(same_candidate_used).is_null() {
        (*(same_candidate_used)) = use_same_candidate;
    }
    return status;
    0 as u32
}

// source line 2459
unsafe extern "C" fn cm_send_bss_select_ind(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_connect_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_req: wlan_cm_vdev_connect_req = core::mem::zeroed::<wlan_cm_vdev_connect_req>();
    let mut resp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    (vdev_req).vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
    (vdev_req).cm_id = (*(req)).cm_id;
    (vdev_req).bss = (*(req)).cur_candidate;
    status = mlme_cm_bss_select_ind((*(cm_ctx)).vdev, (((&raw mut (vdev_req))) as *mut wlan_cm_vdev_connect_req));
    if (((((0 as u32)) == (status))) || (((status) == ((((11 as i32)) as u32))))) {
        return status;
    }
    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: mlme candidate select indication failed %d\0".as_ptr()) as *const u8), ((b"cm_send_bss_select_ind\0".as_ptr()) as *const u8), (((vdev_req).vdev_id) as i32), (*(req)).cm_id, status);
    resp = ((__qdf_mem_malloc((336u64), ((b"cm_send_bss_select_ind\0".as_ptr()) as *const u8), (((2477 as i32)) as u32))) as *mut wlan_cm_connect_resp);
    if (!(!(resp).is_null())) {
        return (((16 as i32)) as u32);
    }
    cm_fill_failure_resp_from_cm_id(cm_ctx, resp, (*(req)).cm_id, (((3 as i32)) as u32));
    cm_sm_deliver_event_sync(cm_ctx, (((11 as i32)) as u32), (((336u64)) as u16), ((resp) as *mut core::ffi::c_void));
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 2491
unsafe extern "C" fn cm_update_ser_timer_for_new_candidate(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) {
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    (cmd).cmd_type = (((22 as i32)) as u32);
    (cmd).cmd_id = cm_id;
    (cmd).cmd_timeout_duration = (*(cm_ctx)).connect_timeout;
    (cmd).vdev = (*(cm_ctx)).vdev;
    wlan_serialization_update_timer((((&raw mut (cmd))) as *mut wlan_serialization_command));
}

// source line 2504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_try_next_candidate(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut same_candidate_used: bool = false;
    '__lbl_connect_err: {
        same_candidate_used = ((0 as i32)) != 0;
        cm_req = cm_get_req_by_cm_id_fl(cm_ctx, (*(resp)).cm_id, ((b"cm_try_next_candidate\0".as_ptr()) as *const u8), (((2511 as i32)) as u32));
        if (!(!(cm_req).is_null())) {
            return (((16 as i32)) as u32);
        }
        if mlo_is_sta_bridge_vdev((*(cm_ctx)).vdev) {
            break '__lbl_connect_err;
        }
        status = cm_get_valid_candidate(cm_ctx, cm_req, resp, (((&raw mut (same_candidate_used))) as *mut bool));
        if (((0 as u32)) != (status)) {
            break '__lbl_connect_err;
        }
        if (!(same_candidate_used)) {
            cm_store_first_candidate_rsp(cm_ctx, (*(resp)).cm_id, resp);
            mlme_cm_osif_failed_candidate_ind((*(cm_ctx)).vdev, resp);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Try with next candidate %pM\0".as_ptr()) as *const u8), (((*(resp)).vdev_id) as i32), (*(resp)).cm_id, (((&raw mut ((*((*(((*(cm_req)).connect_req).cur_candidate)).entry)).bssid).bytes)) as *mut u8));
        }
        cm_update_ser_timer_for_new_candidate(cm_ctx, (*(resp)).cm_id);
        status = cm_send_bss_select_ind(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
        if ((status) == ((((11 as i32)) as u32))) {
            status = cm_update_vdev_mlme_macaddr(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
            if (((0 as u32)) != (status)) {
                break '__lbl_connect_err;
            }
            cm_create_bss_peer(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
        } else {
            if (((0 as u32)) != (status)) {
                break '__lbl_connect_err;
            }
        }
        return (0 as u32);
    } // label: connect_err
    return cm_sm_deliver_event_sync(cm_ctx, (((12 as i32)) as u32), (((336u64)) as u16), ((resp) as *mut core::ffi::c_void));
    0 as u32
}

// source line 2566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_resp_cmid_match_list_head(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp) -> bool {
    return cm_check_cmid_match_list_head(cm_ctx, (((&raw mut (*(resp)).cm_id)) as *mut u32));
}

// source line 2572
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fill_vdev_crypto_params(mut cm_ctx: *mut cnx_mgr, mut req: *mut wlan_cm_connect_req) {
    wlan_crypto_set_vdev_param((*(cm_ctx)).vdev, (0 as u32), ((*(req)).crypto).auth_type);
    wlan_crypto_set_vdev_param((*(cm_ctx)).vdev, (((7 as i32)) as u32), ((*(req)).crypto).akm_suites);
    wlan_crypto_set_vdev_param((*(cm_ctx)).vdev, (((1 as i32)) as u32), ((*(req)).crypto).ciphers_pairwise);
    wlan_crypto_set_vdev_param((*(cm_ctx)).vdev, (((2 as i32)) as u32), ((*(req)).crypto).group_cipher);
    wlan_crypto_set_vdev_param((*(cm_ctx)).vdev, (((3 as i32)) as u32), ((*(req)).crypto).mgmt_ciphers);
    wlan_crypto_set_vdev_param((*(cm_ctx)).vdev, (((5 as i32)) as u32), ((((*(req)).crypto).rsn_caps) as u32));
}

// source line 2591
unsafe extern "C" fn cm_if_mgr_inform_connect_active(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return if_mgr_deliver_event(vdev, (((20 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut if_mgr_event_data));
}

// source line 2596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_active(mut cm_ctx: *mut cnx_mgr, mut cm_id: *mut u32) -> u32 {
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: u32 = 0 as u32;
    let mut req: *mut wlan_cm_connect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_req);
    '__lbl_connect_err: {
        status = cm_if_mgr_inform_connect_active((*(cm_ctx)).vdev);
        (*(cm_ctx)).active_cm_id = (*(cm_id));
        cm_req = cm_get_req_by_cm_id_fl(cm_ctx, (*(cm_id)), ((b"cm_connect_active\0".as_ptr()) as *const u8), (((2605 as i32)) as u32));
        if (!(!(cm_req).is_null())) {
            cm_remove_cmd_from_serialization(cm_ctx, (*(cm_id)));
            return (((4 as i32)) as u32);
        }
        if (((0 as u32)) != (status)) {
            break '__lbl_connect_err;
        }
        ((*(cm_req)).connect_req).connect_active_time = qdf_mc_timer_get_system_time();
        req = (((&raw mut ((*(cm_req)).connect_req).req)) as *mut wlan_cm_connect_req);
        wlan_vdev_mlme_set_ssid((*(cm_ctx)).vdev, (((((&raw mut ((*(req)).ssid).ssid)) as *mut u8)) as *const u8), ((*(req)).ssid).length);
        if (!(wlan_vdev_mlme_is_mlo_link_vdev((*(cm_ctx)).vdev))) {
            mlme_cm_osif_connect_active_notify(wlan_vdev_get_id((*(cm_ctx)).vdev));
            mlo_sta_set_all_vdevs_connect_req_bmap((*(cm_ctx)).vdev);
            if (!(wlan_cm_check_mlo_roam_auth_status((*(cm_ctx)).vdev))) {
                wlan_crypto_free_vdev_key((*(cm_ctx)).vdev);
            }
        }
        cm_fill_vdev_crypto_params(cm_ctx, req);
        cm_store_wep_key(cm_ctx, req, (*(cm_id)));
        if mlo_is_sta_bridge_vdev((*(cm_ctx)).vdev) {
            status = (0 as u32);
        } else {
            status = cm_get_valid_candidate(cm_ctx, cm_req, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool));
        }
        if (((0 as u32)) != (status)) {
            break '__lbl_connect_err;
        }
        status = cm_send_bss_select_ind(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
        if ((status) == ((((11 as i32)) as u32))) {
            status = cm_update_vdev_mlme_macaddr(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
            if (((0 as u32)) != (status)) {
                break '__lbl_connect_err;
            }
            cm_create_bss_peer(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
        } else {
            if (((0 as u32)) != (status)) {
                break '__lbl_connect_err;
            }
        }
        return (0 as u32);
    } // label: connect_err
    return cm_send_connect_start_fail(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req), (((5 as i32)) as u32));
    0 as u32
}

// source line 2672
unsafe extern "C" fn cm_copy_fils_info(mut req: *mut wlan_cm_vdev_connect_req, mut cm_req: *mut cm_req) {
    (*(req)).fils_info = (((&raw mut (((*(cm_req)).connect_req).req).fils_info)) as *mut wlan_fils_con_info);
}

// source line 2678
#[inline(always)]
unsafe extern "C" fn cm_set_fils_connection(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp) {
    let mut key_mgmt: i32 = 0 as i32;
    if (((((0 as u32)) == ((*(resp)).connect_status))) || (((((*(resp)).is_fils_connection) as i32)) != 0)) {
        return;
    }
    key_mgmt = wlan_crypto_get_param((*(cm_ctx)).vdev, (((7 as i32)) as u32));
    if (((key_mgmt) & ((3932160 as i32)))) != 0 {
        (*(resp)).is_fils_connection = ((1 as i32)) != 0;
    }
}

// source line 2714
#[inline(always)]
unsafe extern "C" fn cm_update_ml_partner_info(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req, mut connect_req: *mut wlan_cm_vdev_connect_req) {
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return;
    }
    qdf_mem_copy((((((&raw mut (*(connect_req)).ml_parnter_info)) as *mut mlo_partner_info)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).ml_parnter_info)) as *mut mlo_partner_info)) as *const core::ffi::c_void), (((176u64)) as u32));
}

// source line 2734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_per_peer_key_mgmt_crypto_params(mut vdev: *mut wlan_objmgr_vdev, mut neg_sec_info: *mut security_info) {
    let mut akm: u32 = 0 as u32;
    let mut key_mgmt: u32 = (0 as u32);
    akm = wlan_crypto_get_secure_akm_available((*(neg_sec_info)).key_mgmt);
    if ((akm) == ((((29 as i32)) as u32))) {
        key_mgmt = (*(neg_sec_info)).key_mgmt;
    } else {
        { let __old = key_mgmt; let __nv = (__old | ((((((1 as i32)) << ((akm) as u32))) as u32))); key_mgmt = __nv; __nv };
    }
    wlan_crypto_set_vdev_param(vdev, (((7 as i32)) as u32), key_mgmt);
    (*(neg_sec_info)).key_mgmt = key_mgmt;
}

// source line 2760
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_per_peer_ucastcipher_crypto_params(mut vdev: *mut wlan_objmgr_vdev, mut neg_sec_info: *mut security_info) {
    let mut ucastcipherset: i32 = (0 as i32);
    if ((((*(neg_sec_info)).ucastcipherset) & ((((1024 as i32)) as u32)))) != 0 {
        { let __old = ucastcipherset; let __nv = (__old | ((1024 as i32))); ucastcipherset = __nv; __nv };
    } else {
        if ((((*(neg_sec_info)).ucastcipherset) & ((((128 as i32)) as u32)))) != 0 {
            { let __old = ucastcipherset; let __nv = (__old | ((128 as i32))); ucastcipherset = __nv; __nv };
        } else {
            if ((((*(neg_sec_info)).ucastcipherset) & ((((512 as i32)) as u32)))) != 0 {
                { let __old = ucastcipherset; let __nv = (__old | ((512 as i32))); ucastcipherset = __nv; __nv };
            } else {
                if ((((*(neg_sec_info)).ucastcipherset) & ((((8 as i32)) as u32)))) != 0 {
                    { let __old = ucastcipherset; let __nv = (__old | ((8 as i32))); ucastcipherset = __nv; __nv };
                } else {
                    if ((((*(neg_sec_info)).ucastcipherset) & ((((2 as i32)) as u32)))) != 0 {
                        { let __old = ucastcipherset; let __nv = (__old | ((2 as i32))); ucastcipherset = __nv; __nv };
                    } else {
                        ucastcipherset = (((*(neg_sec_info)).ucastcipherset) as i32);
                    }
                }
            }
        }
    }
    wlan_crypto_set_vdev_param(vdev, (((1 as i32)) as u32), ((ucastcipherset) as u32));
    (*(neg_sec_info)).ucastcipherset = ((ucastcipherset) as u32);
}

// source line 2797
unsafe extern "C" fn cm_update_per_peer_crypto_params(mut vdev: *mut wlan_objmgr_vdev, mut connect_req: *mut cm_connect_req) {
    let mut neg_sec_info: *mut security_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut security_info);
    let mut rsn_caps: u16 = 0 as u16;
    if (!(((((*(connect_req)).req).crypto).wpa_versions) != 0)) {
        return;
    }
    neg_sec_info = (((&raw mut (*((*((*(connect_req)).cur_candidate)).entry)).neg_sec_info)) as *mut security_info);
    rsn_caps = (((*(connect_req)).req).crypto).rsn_caps;
    if (!(((((((((*(neg_sec_info)).rsn_caps) as i32)) & ((128 as i32)))) != 0) && ((((((rsn_caps) as i32)) & ((128 as i32)))) != 0)))) {
        { let __old = rsn_caps; let __nv = (__old & ((((!((128 as i32)))) as u16))); rsn_caps = __nv; __nv };
        { let __old = rsn_caps; let __nv = (__old & ((((!((64 as i32)))) as u16))); rsn_caps = __nv; __nv };
        { let __old = rsn_caps; let __nv = (__old & ((((!((16384 as i32)))) as u16))); rsn_caps = __nv; __nv };
    }
    wlan_crypto_set_vdev_param(vdev, (((5 as i32)) as u32), ((rsn_caps) as u32));
    cm_update_per_peer_key_mgmt_crypto_params(vdev, neg_sec_info);
    cm_update_per_peer_ucastcipher_crypto_params(vdev, neg_sec_info);
}

// source line 2837
unsafe extern "C" fn cm_dump_connect_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_connect_req, mut conn_req: *mut cm_connect_req, mut neg_sec_info: *mut security_info) {
    let mut log_str: [u8; 93] = { let mut __init: [u8; 93] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut str_len: u32 = (((93 as i32)) as u32);
    let mut country_code: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut len: u32 = (0 as u32);
    if util_scan_entry_is_hidden_ap((*((*(req)).bss)).entry) {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"[hidden]\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    }
    if (((*(req)).owe_trans_ssid).length) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"[OWE wildcard ssid]\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    }
    if (wlan_cm_vdev_connect_req::__bf_get_is_wps_connection(((req) as *const wlan_cm_vdev_connect_req))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"[WPS]\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    }
    if (wlan_cm_vdev_connect_req::__bf_get_is_osen_connection(((req) as *const wlan_cm_vdev_connect_req))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"[OSEN]\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    }
    if (wlan_cm_vdev_connect_req::__bf_get_force_rsne_override(((req) as *const wlan_cm_vdev_connect_req))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"[RSN OVERRIDE]\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    }
    if (((((*(req)).rsno_gen_used) as i32)) > ((1 as i32))) {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"[RSNO_%d]\0".as_ptr()) as *const u8), (((((*(req)).rsno_gen_used) as i32)).wrapping_sub((1 as i32))))) as u32)); len = __nv; __nv };
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        { let __old = len; let __nv = __old.wrapping_add(util_scan_get_ml_info((*((*(req)).bss)).entry, (((&raw mut (log_str))) as *mut u8), str_len, len)); len = __nv; __nv };
    }
    wlan_reg_get_cc_and_src(psoc, (((&raw mut (country_code))) as *mut u8));
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Connecting to %.*s %pM rssi %d freq %d phymode %d akm 0x%x uc 0x%x mc 0x%x, CC: %c%c %s\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32), (*(req)).cm_id, (((((*(conn_req)).req).ssid).length) as i32), (((&raw mut (((*(conn_req)).req).ssid).ssid)) as *mut u8), (((&raw mut ((*((*((*(req)).bss)).entry)).bssid).bytes)) as *mut u8), (((*((*((*(req)).bss)).entry)).rssi_raw) as i32), ((*((*((*(req)).bss)).entry)).channel).chan_freq, (*((*((*(req)).bss)).entry)).phy_mode, (*(neg_sec_info)).key_mgmt, (*(neg_sec_info)).ucastcipherset, (*(neg_sec_info)).mcastcipherset, (((*((((&raw mut (country_code))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (country_code))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((&raw mut (log_str))) as *mut u8));
}

// source line 2882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_resume_connect_after_peer_create(mut cm_ctx: *mut cnx_mgr, mut cm_id: *mut u32) -> u32 {
    let mut req: wlan_cm_vdev_connect_req = core::mem::zeroed::<wlan_cm_vdev_connect_req>();
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: u32 = 0 as u32;
    let mut neg_sec_info: *mut security_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut security_info);
    let mut country_code: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut conn_req: *mut cm_connect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_connect_req);
    '__lbl_connect_req: {
        req = { let mut __init: wlan_cm_vdev_connect_req = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        country_code = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        conn_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_connect_req);
        psoc = wlan_pdev_get_psoc(wlan_vdev_get_pdev((*(cm_ctx)).vdev));
        cm_req = cm_get_req_by_cm_id_fl(cm_ctx, (*(cm_id)), ((b"cm_resume_connect_after_peer_create\0".as_ptr()) as *const u8), (((2893 as i32)) as u32));
        if (!(!(cm_req).is_null())) {
            return (((16 as i32)) as u32);
        }
        conn_req = (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req);
        if (((((mlo_is_sta_bridge_vdev((*(cm_ctx)).vdev)) as i32)) != 0) && (!(conn_req).is_null())) {
            (req).vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
            (req).cm_id = (*(cm_id));
            wlan_cm_vdev_connect_req::__bf_set_force_rsne_override((((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), wlan_cm_connect_req::__bf_get_force_rsne_override((((&raw mut (*(conn_req)).req)) as *const wlan_cm_connect_req)));
            wlan_cm_vdev_connect_req::__bf_set_is_wps_connection((((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), wlan_cm_connect_req::__bf_get_is_wps_connection((((&raw mut (*(conn_req)).req)) as *const wlan_cm_connect_req)));
            wlan_cm_vdev_connect_req::__bf_set_is_osen_connection((((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), wlan_cm_connect_req::__bf_get_is_osen_connection((((&raw mut (*(conn_req)).req)) as *const wlan_cm_connect_req)));
            (req).assoc_ie = ((*(conn_req)).req).assoc_ie;
            (req).scan_ie = ((*(conn_req)).req).scan_ie;
            cm_copy_fils_info((((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), cm_req);
            (req).ht_caps = ((*(conn_req)).req).ht_caps;
            (req).ht_caps_mask = ((*(conn_req)).req).ht_caps_mask;
            (req).vht_caps = ((*(conn_req)).req).vht_caps;
            (req).vht_caps_mask = ((*(conn_req)).req).vht_caps_mask;
            (req).is_non_assoc_link = ((*(conn_req)).req).is_non_assoc_link;
            cm_update_ml_partner_info((*(cm_ctx)).vdev, (((&raw mut (*(conn_req)).req)) as *mut wlan_cm_connect_req), (((&raw mut (req))) as *mut wlan_cm_vdev_connect_req));
            wlan_reg_get_cc_and_src(psoc, (((&raw mut (country_code))) as *mut u8));
            break '__lbl_connect_req;
        }
        cm_update_per_peer_crypto_params((*(cm_ctx)).vdev, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
        (req).vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
        (req).cm_id = (*(cm_id));
        wlan_cm_vdev_connect_req::__bf_set_force_rsne_override((((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), wlan_cm_connect_req::__bf_get_force_rsne_override((((&raw mut ((*(cm_req)).connect_req).req)) as *const wlan_cm_connect_req)));
        wlan_cm_vdev_connect_req::__bf_set_is_wps_connection((((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), wlan_cm_connect_req::__bf_get_is_wps_connection((((&raw mut ((*(cm_req)).connect_req).req)) as *const wlan_cm_connect_req)));
        wlan_cm_vdev_connect_req::__bf_set_is_osen_connection((((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), wlan_cm_connect_req::__bf_get_is_osen_connection((((&raw mut ((*(cm_req)).connect_req).req)) as *const wlan_cm_connect_req)));
        (req).assoc_ie = (((*(cm_req)).connect_req).req).assoc_ie;
        (req).scan_ie = (((*(cm_req)).connect_req).req).scan_ie;
        (req).bss = ((*(cm_req)).connect_req).cur_candidate;
        cm_copy_fils_info((((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), cm_req);
        (req).ht_caps = (((*(cm_req)).connect_req).req).ht_caps;
        (req).ht_caps_mask = (((*(cm_req)).connect_req).req).ht_caps_mask;
        (req).vht_caps = (((*(cm_req)).connect_req).req).vht_caps;
        (req).vht_caps_mask = (((*(cm_req)).connect_req).req).vht_caps_mask;
        (req).is_non_assoc_link = (((*(cm_req)).connect_req).req).is_non_assoc_link;
        cm_update_ml_partner_info((*(cm_ctx)).vdev, (((&raw mut ((*(cm_req)).connect_req).req)) as *mut wlan_cm_connect_req), (((&raw mut (req))) as *mut wlan_cm_vdev_connect_req));
        neg_sec_info = (((&raw mut (*((*(((*(cm_req)).connect_req).cur_candidate)).entry)).neg_sec_info)) as *mut security_info);
        if (((((util_scan_entry_is_hidden_ap((*((req).bss)).entry)) as i32)) != 0) && (((((*(neg_sec_info)).key_mgmt) & ((((4194304 as i32)) as u32)))) != 0)) {
            (req).owe_trans_ssid = (((*(cm_req)).connect_req).req).ssid;
        }
        (req).rsno_gen_used = (*(neg_sec_info)).rsn_gen_selected;
        cm_dump_connect_req(psoc, (*(cm_ctx)).vdev, (((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), conn_req, neg_sec_info);
        cm_cp_stats_cstats_log_connecting_event((*(cm_ctx)).vdev, (((&raw mut (req))) as *mut wlan_cm_vdev_connect_req), cm_req);
    } // label: connect_req
    status = mlme_cm_connect_req((*(cm_ctx)).vdev, (((&raw mut (req))) as *mut wlan_cm_vdev_connect_req));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: connect request failed\0".as_ptr()) as *const u8), ((b"cm_resume_connect_after_peer_create\0".as_ptr()) as *const u8), (((req).vdev_id) as i32), (req).cm_id);
        mlme_cm_bss_peer_delete_req((*(cm_ctx)).vdev);
        status = cm_send_connect_start_fail(cm_ctx, (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req), (((5 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 2965
unsafe extern "C" fn cm_inform_bcn_probe_handler(mut cm_ctx: *mut cnx_mgr, mut bss: *mut scan_cache_entry, mut cm_id: u32) {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_inform_bcn_probe_handler\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id);
        return;
    }
    util_scan_entry_renew_timestamp(pdev, bss);
}

// source line 2981
unsafe extern "C" fn cm_update_partner_link_scan_db(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32, mut candidate_list: *mut qdf_list_s, mut cur_bss: *mut scan_cache_entry) {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut candidate: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut bss: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    qdf_list_peek_front(candidate_list, (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next(candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        candidate = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        bss = (*(candidate)).entry;
        if (((!(qdf_is_macaddr_equal((((((&raw mut (*(bss)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(cur_bss)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))) && ((((qdf_is_macaddr_equal((((((&raw mut ((*(bss)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut ((*(cur_bss)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Inform Partner bssid: %pM to kernel\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id, (((&raw mut ((*(bss)).bssid).bytes)) as *mut u8));
            cm_inform_bcn_probe_handler(cm_ctx, bss, cm_id);
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
}

// source line 3040
unsafe extern "C" fn cm_update_scan_db_on_connect_success(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp) {
    let mut bcn_probe_rsp: *mut element_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut element_info);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut rssi: i32 = 0 as i32;
    let mut cur_candidate: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    if (!(cm_is_vdev_connected((*(cm_ctx)).vdev))) {
        return;
    }
    cm_req = cm_get_req_by_cm_id_fl(cm_ctx, (*(resp)).cm_id, ((b"cm_update_scan_db_on_connect_success\0".as_ptr()) as *const u8), (((3051 as i32)) as u32));
    if (!(!(cm_req).is_null())) {
        return;
    }
    if (wlan_cm_connect_resp::__bf_get_is_reassoc(((resp) as *const wlan_cm_connect_resp))) != 0 {
        cur_candidate = core::ptr::read_unaligned(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).cur_candidate)) as *const *mut scan_cache_node);
    } else {
        cur_candidate = ((*(cm_req)).connect_req).cur_candidate;
    }
    if (!(!(cur_candidate).is_null())) {
        return;
    }
    if !((((*(resp)).connect_ies).bcn_probe_rsp).ptr).is_null() {
        bcn_probe_rsp = (((&raw mut ((*(resp)).connect_ies).bcn_probe_rsp)) as *mut element_info);
    } else {
        bcn_probe_rsp = (((&raw mut (*((*(cur_candidate)).entry)).raw_frame)) as *mut element_info);
    }
    rssi = (((*((*(cur_candidate)).entry)).rssi_raw) as i32);
    cm_inform_bcn_probe(cm_ctx, (*(bcn_probe_rsp)).ptr, (*(bcn_probe_rsp)).len, (*(resp)).freq, rssi, (*(resp)).cm_id);
    if (((!((wlan_cm_connect_resp::__bf_get_is_reassoc(((resp) as *const wlan_cm_connect_resp))) != 0))) && ((((wlan_vdev_mlme_is_mlo_vdev((*(cm_ctx)).vdev)) as i32)) != 0)) {
        cm_update_partner_link_scan_db(cm_ctx, (*(resp)).cm_id, ((*(cm_req)).connect_req).candidate_list, (*(cur_candidate)).entry);
    }
}

// source line 3090
#[inline(always)]
unsafe extern "C" fn cm_clear_vdev_mlo_cap(mut vdev: *mut wlan_objmgr_vdev) {
    wlan_vdev_mlme_clear_mlo_vdev(vdev);
}

// source line 3124
unsafe extern "C" fn cm_is_connect_id_reassoc_in_non_init(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) -> bool {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    let mut is_reassoc: bool = ((0 as i32)) != 0;
    if ((prefix) != ((((201326592 as i32)) as u32))) {
        return is_reassoc;
    }
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) == (cm_id)) {
            if (wlan_cm_connect_req::__bf_get_reassoc_in_non_init((((&raw mut ((*(cm_req)).connect_req).req)) as *const wlan_cm_connect_req))) != 0 {
                is_reassoc = ((1 as i32)) != 0;
            }
            return is_reassoc;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    return is_reassoc;
}

// source line 3164
unsafe extern "C" fn cm_osif_connect_complete(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp) {
    let mut first_failure_resp: wlan_cm_connect_resp = { let mut __init: wlan_cm_connect_resp = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut status: u32 = (((16 as i32)) as u32);
    let mut connect_rsp: *mut wlan_cm_connect_resp = resp;
    if (((0 as u32)) != ((*(resp)).connect_status)) {
        status = cm_get_first_candidate_rsp(cm_ctx, (*(resp)).cm_id, (((&raw mut (first_failure_resp))) as *mut wlan_cm_connect_resp));
        if (((0 as u32)) == (status)) {
            connect_rsp = (((&raw mut (first_failure_resp))) as *mut wlan_cm_connect_resp);
            if (wlan_cm_connect_resp::__bf_get_send_disconnect(((resp) as *const wlan_cm_connect_resp))) != 0 {
                wlan_cm_connect_resp::__bf_set_send_disconnect(((connect_rsp) as *mut wlan_cm_connect_resp), wlan_cm_connect_resp::__bf_get_send_disconnect(((resp) as *const wlan_cm_connect_resp)));
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: sent disconnect rsp for first candidate\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(resp)).cm_id);
            }
        }
    }
    mlme_cm_osif_connect_complete((*(cm_ctx)).vdev, connect_rsp);
    if (((0 as u32)) == (status)) {
        cm_free_connect_rsp_ies(connect_rsp);
    }
}

// source line 3202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_notify_connect_complete(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp, mut acquire_lock: bool) -> u32 {
    let mut sm_state: u32 = cm_get_state(cm_ctx);
    mlme_cm_connect_complete_ind((*(cm_ctx)).vdev, resp);
    mlo_sta_link_connect_notify((*(cm_ctx)).vdev, resp);
    if (((((0 as u32)) != ((*(resp)).connect_status))) && (((sm_state) == ((0 as u32))))) {
        if acquire_lock {
            cm_req_lock_acquire(cm_ctx);
        }
        if cm_is_connect_id_reassoc_in_non_init(cm_ctx, (*(resp)).cm_id) {
            wlan_cm_connect_resp::__bf_set_send_disconnect(((resp) as *mut wlan_cm_connect_resp), (((1 as i32)) as u8));
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Set send disconnect to true to indicate disconnect instead of connect resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(resp)).cm_id);
        }
        if acquire_lock {
            cm_req_lock_release(cm_ctx);
        }
    }
    cm_osif_connect_complete(cm_ctx, resp);
    cm_if_mgr_inform_connect_complete((*(cm_ctx)).vdev, (*(resp)).connect_status);
    mlo_mgr_check_if_all_partner_links_rejected((*(cm_ctx)).vdev, resp);
    cm_inform_dlm_connect_complete((*(cm_ctx)).vdev, resp);
    if (((((((0 as u32)) != ((*(resp)).connect_status))) && (((sm_state) == ((0 as u32)))))) && ((!(cm_is_link_switch_connect_resp(resp))))) {
        cm_clear_vdev_mlo_cap((*(cm_ctx)).vdev);
    }
    return (0 as u32);
}

// source line 3245
unsafe extern "C" fn cm_get_ch_width_from_phymode(mut phy_mode: u32) -> u32 {
    let mut ch_width: u32 = 0 as u32;
    if ({ let mut mode: u32 = phy_mode;
((((mode) == ((((40 as i32)) as u32)))) as i32) }) != 0 {
        ch_width = (((7 as i32)) as u32);
    } else {
        if ({ let mut mode: u32 = phy_mode;
((((((((((((mode) == ((((39 as i32)) as u32)))) || (((mode) == ((((20 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) as i32) }) != 0 {
            ch_width = (((3 as i32)) as u32);
        } else {
            if ({ let mut mode: u32 = phy_mode;
((((((((((((mode) == ((((37 as i32)) as u32)))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) as i32) }) != 0 {
                ch_width = (((2 as i32)) as u32);
            } else {
                if ({ let mut mode: u32 = phy_mode;
((((((((((((((((((((((((((((((((((mode) == ((((10 as i32)) as u32)))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) as i32) }) != 0 {
                    ch_width = (((1 as i32)) as u32);
                } else {
                    ch_width = (0 as u32);
                }
            }
        }
    }
    return ch_width;
}

// source line 3264
unsafe extern "C" fn cm_update_link_channel_info(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr, mut freq: u32) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut link_id: u8 = 0 as u8;
    let mut cache_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut channel: wlan_channel = { let mut __init: wlan_channel = core::mem::zeroed();
__init.ch_freq = (0 as u16);
__init };
    pdev = wlan_vdev_get_pdev(vdev);
    cache_entry = wlan_scan_get_scan_entry_by_mac_freq(pdev, mac_addr, ((freq) as u16));
    if (!(!(cache_entry).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"not found the mac_addr from scan entry\0".as_ptr()) as *const u8));
        return;
    }
    link_id = ((*(cache_entry)).ml_info).self_link_id;
    (channel).ch_freq = ((((*(cache_entry)).channel).chan_freq) as u16);
    (channel).ch_ieee = wlan_reg_freq_to_chan(pdev, (((channel).ch_freq) as u32));
    (channel).ch_phymode = (*(cache_entry)).phy_mode;
    (channel).ch_cfreq1 = ((*(cache_entry)).channel).cfreq0;
    (channel).ch_cfreq2 = ((*(cache_entry)).channel).cfreq1;
    (channel).ch_width = cm_get_ch_width_from_phymode((*(cache_entry)).phy_mode);
    if (((channel).ch_width) == ((0 as u32))) {
        (channel).ch_cfreq1 = (((channel).ch_freq) as u32);
    }
    util_scan_free_cache_entry(cache_entry);
    mlo_mgr_update_ap_channel_info(vdev, link_id, ((mac_addr) as *mut u8), channel);
}

// source line 3309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_scan_mlme_info(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp) {
    let mut mlme_info: mlme_info = core::mem::zeroed::<mlme_info>();
    let mut bss_info: bss_info = core::mem::zeroed::<bss_info>();
    '__lbl_update_standby: {
        mlme_info = { let mut __init: mlme_info = core::mem::zeroed();
__init.bad_ap_time = (0 as u64);
__init };
        bss_info = { let mut __init: bss_info = core::mem::zeroed();
__init.freq = (0 as u32);
__init };
        if qdf_is_macaddr_zero((((((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            break '__lbl_update_standby;
        }
        if (((0 as u32)) == ((*(resp)).connect_status)) {
            (mlme_info).assoc_state = (((2 as i32)) as u32);
        } else {
            (mlme_info).assoc_state = (0 as u32);
        }
        qdf_copy_macaddr((((&raw mut (bss_info).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        (bss_info).freq = (*(resp)).freq;
        ((bss_info).ssid).length = ((*(resp)).ssid).length;
        qdf_mem_copy((((((&raw mut ((bss_info).ssid).ssid)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((&raw mut ((*(resp)).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), ((((bss_info).ssid).length) as u32));
        wlan_scan_update_mlme_by_bssinfo(wlan_vdev_get_pdev((*(cm_ctx)).vdev), (((&raw mut (bss_info))) as *mut bss_info), (((&raw mut (mlme_info))) as *mut mlme_info));
        cm_update_link_channel_info((*(cm_ctx)).vdev, (((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr), (*(resp)).freq);
    } // label: update_standby
    cm_standby_link_update_mlme_by_bssid((*(cm_ctx)).vdev, (mlme_info).assoc_state, (*(resp)).ssid);
}

// source line 3343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_complete(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_connect_resp) -> u32 {
    let mut sm_state: u32 = 0 as u32;
    let mut send_ind: bool = ((1 as i32)) != 0;
    if (!(!(cm_get_req_by_cm_id_fl(cm_ctx, (*(resp)).cm_id, ((b"cm_connect_complete\0".as_ptr()) as *const u8), (((3353 as i32)) as u32))).is_null())) {
        return (0 as u32);
    }
    sm_state = cm_get_state(cm_ctx);
    cm_set_fils_connection(cm_ctx, resp);
    if (((((0 as u32)) == ((*(resp)).connect_status))) && (((sm_state) == ((((2 as i32)) as u32))))) {
        cm_update_scan_db_on_connect_success(cm_ctx, resp);
        cm_set_fils_wep_key(cm_ctx, resp);
    }
    if (((((wlan_cm_connect_resp::__bf_get_is_reassoc(((resp) as *const wlan_cm_connect_resp))) as i32)) != 0) && ((((0 as u32)) != ((*(resp)).connect_status)))) {
        send_ind = ((0 as i32)) != 0;
    }
    if send_ind {
        cm_notify_connect_complete(cm_ctx, resp, ((1 as i32)) != 0);
    }
    cm_update_scan_mlme_info(cm_ctx, resp);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: \0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(resp)).cm_id);
    cm_remove_cmd(cm_ctx, (((&raw mut (*(resp)).cm_id)) as *mut u32));
    if cm_is_link_switch_connect_resp(resp) {
        cm_reset_active_cm_id((*(cm_ctx)).vdev, (*(resp)).cm_id);
        mlo_mgr_link_switch_connect_done((*(cm_ctx)).vdev, (*(resp)).connect_status);
    }
    return (0 as u32);
}

// source line 3389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_add_connect_req_to_list(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_connect_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    cm_req = { {
}
(((((((req) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
    (*(req)).cm_id = cm_get_cm_id(cm_ctx, ((*(req)).req).source);
    (*(cm_req)).cm_id = (*(req)).cm_id;
    status = cm_add_req_to_list_and_indicate_osif(cm_ctx, cm_req, ((*(req)).req).source);
    return status;
}

// source line 3404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_rsp(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_connect_resp) -> u32 {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut qdf_status: u32 = 0 as u32;
    let mut cm_id: u32 = 0 as u32;
    let mut prefix: u32 = 0 as u32;
    let mut pmksa_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_post_err: {
        pmksa_mac = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (0 as u8);
__init.bytes[1] = (0 as u8);
__init.bytes[2] = (0 as u8);
__init.bytes[3] = (0 as u8);
__init.bytes[4] = (0 as u8);
__init.bytes[5] = (0 as u8);
__init };
        cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_connect_rsp\0".as_ptr()) as *const u8), (((3413 as i32)) as u32));
        if (!(!(cm_ctx).is_null())) {
            return (((4 as i32)) as u32);
        }
        cm_id = (*(cm_ctx)).active_cm_id;
        prefix = ((cm_id) & ((((251658240 as i32)) as u32)));
        if ((((prefix) != ((((201326592 as i32)) as u32)))) || (((cm_id) != ((*(resp)).cm_id)))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x:  Active cm_id 0x%x is different\0".as_ptr()) as *const u8), ((b"cm_connect_rsp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(resp)).cm_id, cm_id);
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_post_err;
        }
        cm_connect_rsp_get_mld_addr_or_bssid(resp, (((&raw mut (pmksa_mac))) as *mut qdf_mac_addr));
        if (((0 as u32)) == ((*(resp)).connect_status)) {
            if cm_is_cm_id_current_candidate_single_pmk(cm_ctx, cm_id) {
                wlan_crypto_selective_clear_sae_single_pmk_entries(vdev, (((&raw mut (pmksa_mac))) as *mut qdf_mac_addr));
            }
            qdf_status = cm_sm_deliver_event(vdev, (((8 as i32)) as u32), (((336u64)) as u16), ((resp) as *mut core::ffi::c_void));
            if (((0 as u32)) == (qdf_status)) {
                return qdf_status;
            }
            break '__lbl_post_err;
        }
        if (((*(resp)).status_code) == ((((53 as i32)) as u32))) {
            cm_delete_pmksa_for_bssid(cm_ctx, (((&raw mut (pmksa_mac))) as *mut qdf_mac_addr));
        }
        qdf_status = cm_sm_deliver_event(vdev, (((11 as i32)) as u32), (((336u64)) as u16), ((resp) as *mut core::ffi::c_void));
        if (((0 as u32)) == (qdf_status)) {
            return qdf_status;
        }
        if cm_is_cm_id_current_candidate_single_pmk(cm_ctx, cm_id) {
            cm_delete_pmksa_for_single_pmk_bssid(cm_ctx, (((&raw mut (pmksa_mac))) as *mut qdf_mac_addr));
        }
    } // label: post_err
    cm_connect_complete(cm_ctx, resp);
    return qdf_status;
    0 as u32
}

// source line 3486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_bss_peer_create_resp_mlo_attach(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut link_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut partner_info: mlo_partner_info = core::mem::zeroed::<mlo_partner_info>();
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return (0 as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((29 as i32)) as u32);
    }
    link_peer = wlan_objmgr_get_peer_by_mac(psoc, ((peer_mac) as *mut u8), (((77 as i32)) as u32));
    if (!(!(link_peer).is_null())) {
        return (((29 as i32)) as u32);
    }
    (partner_info).num_partner_links = (((1 as i32)) as u8);
    qdf_mem_copy((((((&raw mut (((*((((&raw mut (partner_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))).link_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(vdev)).vdev_mlme).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    ((*((((&raw mut (partner_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))).link_id = wlan_vdev_get_link_id(vdev);
    status = wlan_mlo_peer_create(vdev, link_peer, (((&raw mut (partner_info))) as *mut mlo_partner_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), (0 as u16));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach MLO peer %pM\0".as_ptr()) as *const u8), ((b"cm_bss_peer_create_resp_mlo_attach\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
    }
    wlan_objmgr_peer_release_ref(link_peer, (((77 as i32)) as u32));
    return status;
}

// source line 3525
#[inline(always)]
unsafe extern "C" fn cm_bss_peer_delete_for_new_req(mut vdev: *mut wlan_objmgr_vdev, mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) -> u32 {
    return mlme_cm_force_bss_peer_delete_req(vdev);
}

// source line 3544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_bss_peer_create_rsp(mut vdev: *mut wlan_objmgr_vdev, mut status: u32, mut peer_mac: *mut qdf_mac_addr) -> u32 {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut qdf_status: u32 = 0 as u32;
    let mut cm_id: u32 = 0 as u32;
    let mut prefix: u32 = 0 as u32;
    let mut resp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    '__lbl_post_err: {
        '__lbl_next_candidate: {
            cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_bss_peer_create_rsp\0".as_ptr()) as *const u8), (((3554 as i32)) as u32));
            if (!(!(cm_ctx).is_null())) {
                return (((4 as i32)) as u32);
            }
            cm_id = (*(cm_ctx)).active_cm_id;
            prefix = ((cm_id) & ((((251658240 as i32)) as u32)));
            if ((prefix) != ((((201326592 as i32)) as u32))) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: active req is not connect req\0".as_ptr()) as *const u8), ((b"cm_bss_peer_create_rsp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id);
                mlme_cm_bss_peer_delete_req(vdev);
                return (((4 as i32)) as u32);
            }
            if (((0 as u32)) == (status)) {
                qdf_status = cm_bss_peer_create_resp_mlo_attach(vdev, peer_mac);
                if (((0 as u32)) != (qdf_status)) {
                    mlme_cm_bss_peer_delete_req(vdev);
                    break '__lbl_next_candidate;
                }
                qdf_status = cm_sm_deliver_event(vdev, (((10 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (cm_id))) as *mut u32)) as *mut core::ffi::c_void));
                if (((0 as u32)) == (qdf_status)) {
                    return qdf_status;
                }
                cm_bss_peer_delete_for_new_req(vdev, cm_ctx, cm_id);
                return qdf_status;
            }
        } // label: next_candidate
        resp = ((__qdf_mem_malloc((336u64), ((b"cm_bss_peer_create_rsp\0".as_ptr()) as *const u8), (((3588 as i32)) as u32))) as *mut wlan_cm_connect_resp);
        if (!(!(resp).is_null())) {
            qdf_status = (((2 as i32)) as u32);
            break '__lbl_post_err;
        }
        cm_fill_failure_resp_from_cm_id(cm_ctx, resp, cm_id, (((4 as i32)) as u32));
        qdf_status = cm_sm_deliver_event(vdev, (((11 as i32)) as u32), (((336u64)) as u16), ((resp) as *mut core::ffi::c_void));
        __qdf_mem_free(((resp) as *mut core::ffi::c_void));
        if (((0 as u32)) == (qdf_status)) {
            return qdf_status;
        }
    } // label: post_err
    cm_connect_handle_event_post_fail(cm_ctx, cm_id);
    return qdf_status;
    0 as u32
}

// source line 3615
unsafe extern "C" fn cm_copy_crypto_prarams(mut dst_params: *mut wlan_cm_connect_crypto_info, mut src_params: *mut wlan_crypto_params) {
    { let __lp = ((&raw mut (*(dst_params)).akm_suites)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(src_params)).key_mgmt)); *__lp = __nv; __nv };
    (*(dst_params)).auth_type = (*(src_params)).authmodeset;
    { let __lp = ((&raw mut (*(dst_params)).ciphers_pairwise)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(src_params)).ucastcipherset)); *__lp = __nv; __nv };
    (*(dst_params)).group_cipher = (*(src_params)).mcastcipherset;
    (*(dst_params)).mgmt_ciphers = (*(src_params)).mgmtcipherset;
    (*(dst_params)).rsn_caps = (*(src_params)).rsn_caps;
}

// source line 3632
unsafe extern "C" fn cm_set_crypto_params_from_ie(mut req: *mut wlan_cm_connect_req) {
    let mut crypto_params: wlan_crypto_params = core::mem::zeroed::<wlan_crypto_params>();
    let mut status: u32 = 0 as u32;
    let mut wsc_oui: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut osen_oui: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut oui_cpu: u32 = 0 as u32;
    if (!(!(((*(req)).assoc_ie).ptr).is_null())) {
        return;
    }
    oui_cpu = (82989056 as u32);
    qdf_mem_copy((((((&raw mut (wsc_oui))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (oui_cpu))) as *mut u32)) as *const core::ffi::c_void), (((4 as i32)) as u32));
    oui_cpu = (312110928 as u32);
    qdf_mem_copy((((((&raw mut (osen_oui))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (oui_cpu))) as *mut u32)) as *const core::ffi::c_void), (((4 as i32)) as u32));
    if !(wlan_get_vendor_ie_ptr_from_oui((((((&raw mut (osen_oui))) as *mut u8)) as *const u8), (((4 as i32)) as u8), ((((*(req)).assoc_ie).ptr) as *const u8), ((((*(req)).assoc_ie).len) as u16))).is_null() {
        wlan_cm_connect_req::__bf_set_is_osen_connection(((req) as *mut wlan_cm_connect_req), (((1 as i32)) as u8));
    }
    if !(wlan_get_vendor_ie_ptr_from_oui((((((&raw mut (wsc_oui))) as *mut u8)) as *const u8), (((4 as i32)) as u8), ((((*(req)).assoc_ie).ptr) as *const u8), ((((*(req)).assoc_ie).len) as u16))).is_null() {
        wlan_cm_connect_req::__bf_set_is_wps_connection(((req) as *mut wlan_cm_connect_req), (((1 as i32)) as u8));
    }
    status = wlan_get_crypto_params_from_rsn_ie((((&raw mut (crypto_params))) as *mut wlan_crypto_params), ((((*(req)).assoc_ie).ptr) as *const u8), ((((*(req)).assoc_ie).len) as u16));
    if (((0 as u32)) == (status)) {
        cm_copy_crypto_prarams((((&raw mut (*(req)).crypto)) as *mut wlan_cm_connect_crypto_info), (((&raw mut (crypto_params))) as *mut wlan_crypto_params));
        return;
    }
    status = wlan_get_crypto_params_from_wpa_ie((((&raw mut (crypto_params))) as *mut wlan_crypto_params), ((((*(req)).assoc_ie).ptr) as *const u8), ((((*(req)).assoc_ie).len) as u16));
    if (((0 as u32)) == (status)) {
        cm_copy_crypto_prarams((((&raw mut (*(req)).crypto)) as *mut wlan_cm_connect_crypto_info), (((&raw mut (crypto_params))) as *mut wlan_crypto_params));
        return;
    }
    status = wlan_get_crypto_params_from_wapi_ie((((&raw mut (crypto_params))) as *mut wlan_crypto_params), ((((*(req)).assoc_ie).ptr) as *const u8), ((((*(req)).assoc_ie).len) as u16));
    if (((0 as u32)) == (status)) {
        cm_copy_crypto_prarams((((&raw mut (*(req)).crypto)) as *mut wlan_cm_connect_crypto_info), (((&raw mut (crypto_params))) as *mut wlan_crypto_params));
    }
}

// source line 3681
unsafe extern "C" fn cm_allocate_and_copy_ies_and_keys(mut target: *mut wlan_cm_connect_req, mut source: *mut wlan_cm_connect_req) -> u32 {
    ((*(target)).assoc_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (((*(target)).crypto).wep_keys).key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (((*(target)).crypto).wep_keys).seq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(target)).scan_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if !(((*(source)).scan_ie).ptr).is_null() {
        ((*(target)).scan_ie).ptr = ((__qdf_mem_malloc(((((*(source)).scan_ie).len) as u64), ((b"cm_allocate_and_copy_ies_and_keys\0".as_ptr()) as *const u8), (((3691 as i32)) as u32))) as *mut u8);
        if (!(!(((*(target)).scan_ie).ptr).is_null())) {
            ((*(target)).scan_ie).len = (0 as u32);
        } else {
            qdf_mem_copy(((((*(target)).scan_ie).ptr) as *mut core::ffi::c_void), ((((*(source)).scan_ie).ptr) as *const core::ffi::c_void), ((*(source)).scan_ie).len);
        }
    }
    if !(((*(source)).assoc_ie).ptr).is_null() {
        ((*(target)).assoc_ie).ptr = ((__qdf_mem_malloc(((((*(source)).assoc_ie).len) as u64), ((b"cm_allocate_and_copy_ies_and_keys\0".as_ptr()) as *const u8), (((3700 as i32)) as u32))) as *mut u8);
        if (!(!(((*(target)).assoc_ie).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy(((((*(target)).assoc_ie).ptr) as *mut core::ffi::c_void), ((((*(source)).assoc_ie).ptr) as *const core::ffi::c_void), ((*(source)).assoc_ie).len);
    }
    if !((((*(source)).crypto).wep_keys).key).is_null() {
        (((*(target)).crypto).wep_keys).key = ((__qdf_mem_malloc((((((*(source)).crypto).wep_keys).key_len) as u64), ((b"cm_allocate_and_copy_ies_and_keys\0".as_ptr()) as *const u8), (((3710 as i32)) as u32))) as *mut u8);
        if (!(!((((*(target)).crypto).wep_keys).key).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((((((*(target)).crypto).wep_keys).key) as *mut core::ffi::c_void), (((((*(source)).crypto).wep_keys).key) as *const core::ffi::c_void), (((((*(source)).crypto).wep_keys).key_len) as u32));
    }
    if !((((*(source)).crypto).wep_keys).seq).is_null() {
        (((*(target)).crypto).wep_keys).seq = ((__qdf_mem_malloc((((((*(source)).crypto).wep_keys).seq_len) as u64), ((b"cm_allocate_and_copy_ies_and_keys\0".as_ptr()) as *const u8), (((3721 as i32)) as u32))) as *mut u8);
        if (!(!((((*(target)).crypto).wep_keys).seq).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((((((*(target)).crypto).wep_keys).seq) as *mut core::ffi::c_void), (((((*(source)).crypto).wep_keys).seq) as *const core::ffi::c_void), (((((*(source)).crypto).wep_keys).seq_len) as u32));
    }
    return (0 as u32);
}

// source line 3733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_start_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut connect_req: *mut cm_connect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_connect_req);
    let mut status: u32 = 0 as u32;
    '__lbl_err: {
        cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_connect_start_req\0".as_ptr()) as *const u8), (((3741 as i32)) as u32));
        if (!(!(cm_ctx).is_null())) {
            return (((4 as i32)) as u32);
        }
        cm_vdev_scan_cancel(wlan_vdev_get_pdev((*(cm_ctx)).vdev), (*(cm_ctx)).vdev);
        cm_req = ((__qdf_mem_malloc((2536u64), ((b"cm_connect_start_req\0".as_ptr()) as *const u8), (((3751 as i32)) as u32))) as *mut cm_req);
        if (!(!(cm_req).is_null())) {
            return (((2 as i32)) as u32);
        }
        if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)) {
            (*(req)).is_non_assoc_link = ((1 as i32)) != 0;
        }
        connect_req = (((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req);
        (*(connect_req)).req = (*(req));
        status = cm_allocate_and_copy_ies_and_keys((((&raw mut (*(connect_req)).req)) as *mut wlan_cm_connect_req), req);
        if (((0 as u32)) != (status)) {
            break '__lbl_err;
        }
        cm_set_crypto_params_from_ie((((&raw mut (*(connect_req)).req)) as *mut wlan_cm_connect_req));
        ucfg_cm_handle_legacy_conn_pre_start(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev));
        status = cm_handle_connect_start_req(vdev, req);
        if (((0 as u32)) != (status)) {
            break '__lbl_err;
        }
        status = cm_sm_deliver_event(vdev, (0 as u32), (((2512u64)) as u16), ((connect_req) as *mut core::ffi::c_void));
    } // label: err
    if (((0 as u32)) != (status)) {
        cm_free_connect_req_mem(connect_req);
        __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
    }
    return status;
    0 as u32
}

