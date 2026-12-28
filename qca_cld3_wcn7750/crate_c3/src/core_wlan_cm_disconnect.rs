// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_disconnect
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_disconnect.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_disconnect_resp(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) {
    let mut resp: wlan_cm_discon_rsp = core::mem::zeroed::<wlan_cm_discon_rsp>();
    let mut status: u32 = 0 as u32;
    qdf_mem_zero((((((&raw mut (resp))) as *mut wlan_cm_discon_rsp)) as *mut core::ffi::c_void), (((40u64)) as u32));
    status = cm_fill_disconnect_resp_from_cm_id(cm_ctx, cm_id, (((&raw mut (resp))) as *mut wlan_cm_discon_rsp));
    if (((0 as u32)) == (status)) {
        cm_disconnect_complete(cm_ctx, (((&raw mut (resp))) as *mut wlan_cm_discon_rsp));
    }
}

// source line 125
unsafe extern "C" fn cm_activate_disconnect_req(mut cmd: *mut wlan_serialization_command) -> u32 {
    return cm_sm_deliver_event((*(cmd)).vdev, (((15 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (*(cmd)).cmd_id)) as *mut u32)) as *mut core::ffi::c_void));
}

// source line 136
unsafe extern "C" fn cm_sm_deliver_disconnect_event(mut cm_ctx: *mut cnx_mgr, mut cmd: *mut wlan_serialization_command) -> u32 {
    if ((((wlan_serialization_command::__bf_get_activation_reason(((cmd) as *const wlan_serialization_command))) as i32)) == ((5 as i32))) {
        return cm_activate_disconnect_req(cmd);
    } else {
        return cm_sm_deliver_event_sync(cm_ctx, (((15 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (*(cmd)).cmd_id)) as *mut u32)) as *mut core::ffi::c_void));
    }
    0 as u32
}

// source line 155
unsafe extern "C" fn cm_ser_disconnect_cb(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut hang_reason: u32 = (((39 as i32)) as u32);
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd is NULL, reason: %d\0".as_ptr()) as *const u8), ((b"cm_ser_disconnect_cb\0".as_ptr()) as *const u8), reason);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    vdev = (*(cmd)).vdev;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_ser_disconnect_cb\0".as_ptr()) as *const u8), (((172 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            status = cm_sm_deliver_disconnect_event(cm_ctx, cmd);
            if (((0 as u32)) == (status)) {
                break '__kf_sw_1;
            }
            cm_send_disconnect_resp(cm_ctx, (*(cmd)).cmd_id);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Active command timeout\0".as_ptr()) as *const u8), ((b"cm_ser_disconnect_cb\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(cmd)).cmd_id);
            cm_trigger_panic_on_cmd_timeout((*(cm_ctx)).vdev, hang_reason);
            cm_send_disconnect_resp(cm_ctx, (*(cmd)).cmd_id);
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

// source line 213
unsafe extern "C" fn cm_ser_disconnect_req(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_disconnect_req) -> u32 {
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    status = wlan_objmgr_vdev_try_get_ref((*(cm_ctx)).vdev, (((77 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: unable to get reference\0".as_ptr()) as *const u8), ((b"cm_ser_disconnect_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(req)).cm_id);
        return status;
    }
    (cmd).cmd_type = (((23 as i32)) as u32);
    (cmd).cmd_id = (*(req)).cm_id;
    (cmd).cmd_cb = Some(cm_ser_disconnect_cb);
    (cmd).source = (0 as u32);
    wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
    (cmd).cmd_timeout_duration = (((27000 as i32)) as u32);
    (cmd).vdev = (*(cm_ctx)).vdev;
    wlan_serialization_command::__bf_set_is_blocking((((&raw mut (cmd))) as *mut wlan_serialization_command), ((cm_ser_get_blocking_cmd()) as u8));
    ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
    match ((ser_cmd_status) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: ser cmd status %d\0".as_ptr()) as *const u8), ((b"cm_ser_disconnect_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(req)).cm_id, ser_cmd_status);
            wlan_objmgr_vdev_release_ref((*(cm_ctx)).vdev, (((77 as i32)) as u32));
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 258
unsafe extern "C" fn cm_if_mgr_inform_disconnect_complete(mut vdev: *mut wlan_objmgr_vdev) {
    let mut disconnect_complete: *mut if_mgr_event_data = ((__qdf_mem_malloc((56u64), ((b"cm_if_mgr_inform_disconnect_complete\0".as_ptr()) as *const u8), (((262 as i32)) as u32))) as *mut if_mgr_event_data);
    if (!(!(disconnect_complete).is_null())) {
        return;
    }
    (*(disconnect_complete)).status = (0 as u32);
    if_mgr_deliver_event(vdev, (((3 as i32)) as u32), disconnect_complete);
    __qdf_mem_free(((disconnect_complete) as *mut core::ffi::c_void));
}

// source line 274
unsafe extern "C" fn cm_if_mgr_inform_disconnect_start(mut vdev: *mut wlan_objmgr_vdev) {
    let mut disconnect_start: *mut if_mgr_event_data = ((__qdf_mem_malloc((56u64), ((b"cm_if_mgr_inform_disconnect_start\0".as_ptr()) as *const u8), (((278 as i32)) as u32))) as *mut if_mgr_event_data);
    if (!(!(disconnect_start).is_null())) {
        return;
    }
    (*(disconnect_start)).status = (0 as u32);
    if_mgr_deliver_event(vdev, (((2 as i32)) as u32), disconnect_start);
    __qdf_mem_free(((disconnect_start) as *mut core::ffi::c_void));
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_initiate_internal_disconnect(mut cm_ctx: *mut cnx_mgr) {
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut disconnect_req: *mut cm_disconnect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_disconnect_req);
    let mut status: u32 = 0 as u32;
    cm_req = ((__qdf_mem_malloc((2536u64), ((b"cm_initiate_internal_disconnect\0".as_ptr()) as *const u8), (((295 as i32)) as u32))) as *mut cm_req);
    if (!(!(cm_req).is_null())) {
        return;
    }
    disconnect_req = ((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req);
    ((*(disconnect_req)).req).vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
    ((*(disconnect_req)).req).source = (((9 as i32)) as u32);
    if wlan_vdev_mlme_is_mlo_vdev((*(cm_ctx)).vdev) {
        mlo_internal_disconnect_links((*(cm_ctx)).vdev);
    }
    status = cm_add_disconnect_req_to_list(cm_ctx, disconnect_req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: failed to add disconnect req\0".as_ptr()) as *const u8), ((b"cm_initiate_internal_disconnect\0".as_ptr()) as *const u8), ((((*(disconnect_req)).req).vdev_id) as i32), (*(disconnect_req)).cm_id);
        __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
        return;
    }
    cm_disconnect_start(cm_ctx, disconnect_req);
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect_start(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_disconnect_req) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    let mut is_link_switch_discon: bool = cm_is_link_switch_disconnect_req(req);
    pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
    if (!(!(pdev).is_null())) {
        cm_send_disconnect_resp(cm_ctx, (*(req)).cm_id);
        return (((4 as i32)) as u32);
    }
    if (((((wlan_vdev_mlme_is_mlo_vdev((*(cm_ctx)).vdev)) as i32)) != 0) && ((!(is_link_switch_discon)))) {
        mlo_internal_disconnect_links((*(cm_ctx)).vdev);
    }
    cm_vdev_scan_cancel(pdev, (*(cm_ctx)).vdev);
    mlme_cm_disconnect_start_ind((*(cm_ctx)).vdev, (((&raw mut (*(req)).req)) as *mut wlan_cm_disconnect_req));
    cm_if_mgr_inform_disconnect_start((*(cm_ctx)).vdev);
    mlme_cm_osif_disconnect_start_ind((*(cm_ctx)).vdev, ((*(req)).req).source);
    if (!(is_link_switch_discon)) {
        status = cm_ser_disconnect_req(pdev, cm_ctx, req);
    } else {
        status = cm_sm_deliver_event((*(cm_ctx)).vdev, (((15 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (*(req)).cm_id)) as *mut u32)) as *mut core::ffi::c_void));
    }
    if (((0 as u32)) != (status)) {
        cm_send_disconnect_resp(cm_ctx, (*(req)).cm_id);
    }
    return status;
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_scan_mlme_on_disconnect(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut cm_disconnect_req) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut bss_info: bss_info = core::mem::zeroed::<bss_info>();
    let mut mlme: mlme_info = { let mut __init: mlme_info = core::mem::zeroed();
__init.bad_ap_time = (0 as u64);
__init };
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut status: u32 = 0 as u32;
    if cm_is_link_switch_disconnect_req(req) {
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_update_scan_mlme_on_disconnect\0".as_ptr()) as *const u8), ((((*(req)).req).vdev_id) as i32), (*(req)).cm_id);
        return;
    }
    chan = wlan_vdev_get_active_channel(vdev);
    if (!(!(chan).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: failed to get active channel\0".as_ptr()) as *const u8), ((b"cm_update_scan_mlme_on_disconnect\0".as_ptr()) as *const u8), ((((*(req)).req).vdev_id) as i32), (*(req)).cm_id);
        return;
    }
    status = wlan_vdev_mlme_get_ssid(vdev, (((&raw mut ((bss_info).ssid).ssid)) as *mut u8), (((&raw mut ((bss_info).ssid).length)) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: failed to get ssid\0".as_ptr()) as *const u8), ((b"cm_update_scan_mlme_on_disconnect\0".as_ptr()) as *const u8), ((((*(req)).req).vdev_id) as i32), (*(req)).cm_id);
        return;
    }
    (mlme).assoc_state = (0 as u32);
    qdf_copy_macaddr((((&raw mut (bss_info).bssid)) as *mut qdf_mac_addr), (((((&raw mut ((*(req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (bss_info).freq = (((*(chan)).ch_freq) as u32);
    cm_standby_link_update_mlme_by_bssid(vdev, (mlme).assoc_state, (bss_info).ssid);
    wlan_scan_update_mlme_by_bssinfo(pdev, (((&raw mut (bss_info))) as *mut bss_info), (((&raw mut (mlme))) as *mut mlme_info));
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect_active(mut cm_ctx: *mut cnx_mgr, mut cm_id: *mut u32) -> u32 {
    let mut req: *mut wlan_cm_vdev_discon_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_vdev_discon_req);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: u32 = (((11 as i32)) as u32);
    (*(cm_ctx)).active_cm_id = (*(cm_id));
    cm_req = cm_get_req_by_cm_id_fl(cm_ctx, (*(cm_id)), ((b"cm_disconnect_active\0".as_ptr()) as *const u8), (((413 as i32)) as u32));
    if (!(!(cm_req).is_null())) {
        cm_remove_cmd_from_serialization(cm_ctx, (*(cm_id)));
        return (((4 as i32)) as u32);
    }
    if ((((wlan_vdev_mlme_get_opmode((*(cm_ctx)).vdev)) == ((0 as u32)))) && (((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).source)) as *const u32)) != ((((15 as i32)) as u32))))) {
        status = mlme_cm_rso_stop_req((*(cm_ctx)).vdev);
    }
    if ((status) != ((((11 as i32)) as u32))) {
        return status;
    }
    req = ((__qdf_mem_malloc((24u64), ((b"cm_disconnect_active\0".as_ptr()) as *const u8), (((435 as i32)) as u32))) as *mut wlan_cm_vdev_discon_req);
    if (!(!(req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(req)).cm_id = (*(cm_id));
    ((*(req)).req).vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
    ((*(req)).req).source = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).source)) as *const u32);
    ((*(req)).req).reason_code = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).reason_code)) as *const u32);
    ((*(req)).req).is_no_disassoc_disconnect = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).is_no_disassoc_disconnect)) as *const bool);
    cm_disconnect_continue_after_rso_stop((*(cm_ctx)).vdev, req);
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect_continue_after_rso_stop(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_discon_req) -> u32 {
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (0 as u8);
__init.bytes[1] = (0 as u8);
__init.bytes[2] = (0 as u8);
__init.bytes[3] = (0 as u8);
__init.bytes[4] = (0 as u8);
__init.bytes[5] = (0 as u8);
__init };
    let mut cm_ctx: *mut cnx_mgr = cm_get_cm_ctx_fl(vdev, ((b"cm_disconnect_continue_after_rso_stop\0".as_ptr()) as *const u8), (((459 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    cm_req = cm_get_req_by_cm_id_fl(cm_ctx, (*(req)).cm_id, ((b"cm_disconnect_continue_after_rso_stop\0".as_ptr()) as *const u8), (((464 as i32)) as u32));
    if (!(!(cm_req).is_null())) {
        return (((4 as i32)) as u32);
    }
    wlan_vdev_get_bss_peer_mac((*(cm_ctx)).vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
    qdf_copy_macaddr((((&raw mut ((*(req)).req).bssid)) as *mut qdf_mac_addr), (((((&raw mut (bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    if (((((qdf_is_macaddr_zero((((((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_broadcast((((((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
        qdf_copy_macaddr((((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).bssid)) as *mut qdf_mac_addr), (((((&raw mut ((*(req)).req).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
    cm_update_scan_mlme_on_disconnect((*(cm_ctx)).vdev, ((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: disconnect %pM source %d reason %d\0".as_ptr()) as *const u8), ((((*(req)).req).vdev_id) as i32), (*(req)).cm_id, (((&raw mut (((*(req)).req).bssid).bytes)) as *mut u8), ((*(req)).req).source, ((*(req)).req).reason_code);
    status = mlme_cm_disconnect_req((*(cm_ctx)).vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: disconnect req fail\0".as_ptr()) as *const u8), ((b"cm_disconnect_continue_after_rso_stop\0".as_ptr()) as *const u8), ((((*(req)).req).vdev_id) as i32), (*(req)).cm_id);
        cm_send_disconnect_resp(cm_ctx, (*(req)).cm_id);
    }
    return status;
}

// source line 499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_rso_stop_rsp(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_discon_req) -> u32 {
    let mut cm_ctx: *mut cnx_mgr = cm_get_cm_ctx_fl(vdev, ((b"cm_handle_rso_stop_rsp\0".as_ptr()) as *const u8), (((502 as i32)) as u32));
    let mut cm_id: u32 = 0 as u32;
    if (!(!(cm_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    cm_id = (*(cm_ctx)).active_cm_id;
    if (((((((*(req)).cm_id) & ((((251658240 as i32)) as u32)))) != ((((218103808 as i32)) as u32)))) || (((cm_id) != ((*(req)).cm_id)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: active req is not disconnect req\0".as_ptr()) as *const u8), ((b"cm_handle_rso_stop_rsp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(req)).cm_id);
        return (((4 as i32)) as u32);
    }
    return cm_sm_deliver_event(vdev, (((37 as i32)) as u32), (((24u64)) as u16), ((req) as *mut core::ffi::c_void));
}

// source line 523
unsafe extern "C" fn cm_inform_dlm_disconnect_complete(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_discon_rsp) {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_inform_dlm_disconnect_complete\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((*(resp)).req).cm_id);
        return;
    }
    wlan_dlm_update_bssid_connect_params(pdev, (((*(resp)).req).req).bssid, (((1 as i32)) as u32));
}

// source line 550
#[inline(always)]
unsafe extern "C" fn cm_clear_vdev_mlo_cap(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) {
    wlan_vdev_mlme_clear_mlo_vdev(vdev);
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_notify_disconnect_complete(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_discon_rsp) -> u32 {
    mlme_cm_disconnect_complete_ind((*(cm_ctx)).vdev, resp);
    mlo_sta_link_disconn_notify((*(cm_ctx)).vdev, resp);
    mlme_cm_osif_disconnect_complete((*(cm_ctx)).vdev, resp);
    cm_if_mgr_inform_disconnect_complete((*(cm_ctx)).vdev);
    cm_inform_dlm_disconnect_complete((*(cm_ctx)).vdev, resp);
    return (0 as u32);
}

// source line 589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect_complete(mut cm_ctx: *mut cnx_mgr, mut resp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut link_switch_status: u32 = (0 as u32);
    let mut is_link_switch_cmd: bool = cm_is_link_switch_disconnect_resp(resp);
    if (!(!(cm_get_req_by_cm_id_fl(cm_ctx, ((*(resp)).req).cm_id, ((b"cm_disconnect_complete\0".as_ptr()) as *const u8), (((599 as i32)) as u32))).is_null())) {
        return (0 as u32);
    }
    cm_notify_disconnect_complete(cm_ctx, resp);
    if (((((((((*(cm_ctx)).disconnect_count) as i32)) > ((1 as i32)))) || (((((*(cm_ctx)).connect_count) as i32)) != 0))) && ((((is_link_switch_cmd) as i32)) != 0)) {
        link_switch_status = (((10 as i32)) as u32);
    }
    if ((((((*(resp)).req).cm_id) == ((*(cm_ctx)).active_cm_id))) && ((!(is_link_switch_cmd)))) {
        cm_flush_pending_request(cm_ctx, (((218103808 as i32)) as u32), ((0 as i32)) != 0);
    }
    if (((((((*(cm_ctx)).disconnect_count) as i32)) == ((1 as i32)))) && ((!(is_link_switch_cmd)))) {
        if (!(wlan_cm_check_mlo_roam_auth_status((*(cm_ctx)).vdev))) {
            cm_clear_vdev_mlo_cap((*(cm_ctx)).vdev, resp);
        }
    }
    cm_remove_cmd(cm_ctx, (((&raw mut ((*(resp)).req).cm_id)) as *mut u32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: disconnect count %d connect count %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), ((*(resp)).req).cm_id, (((*(cm_ctx)).disconnect_count) as i32), (((*(cm_ctx)).connect_count) as i32));
    if (((((!(((*(cm_ctx)).disconnect_count) != 0))) && (((((*(cm_ctx)).connect_count) as i32)) != 0))) && ((!(is_link_switch_cmd)))) {
        cm_flush_pending_request(cm_ctx, (((201326592 as i32)) as u32), ((1 as i32)) != 0);
    }
    if (((!(((*(cm_ctx)).disconnect_count) != 0))) && ((!(is_link_switch_cmd)))) {
        qdf_event_set((((&raw mut (*(cm_ctx)).disconnect_complete)) as *mut qdf_evt));
    }
    if is_link_switch_cmd {
        cm_reset_active_cm_id((*(cm_ctx)).vdev, ((*(resp)).req).cm_id);
        mlo_mgr_link_switch_disconnect_done((*(cm_ctx)).vdev, link_switch_status, is_link_switch_cmd);
    }
    return (0 as u32);
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_discon_req_in_non_connected_state(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_disconnect_req, mut cm_state_substate: u32) -> u32 {
    let mut cur_state: u32 = cm_get_state(cm_ctx);
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    if ((((cur_state) == ((((1 as i32)) as u32)))) && (((((((((*(cm_req)).req).source) != ((((5 as i32)) as u32)))) && (((((*(cm_req)).req).source) != ((((12 as i32)) as u32)))))) && (((((*(cm_req)).req).source) != ((((13 as i32)) as u32))))))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: ignore disconnect req from source %d in state %d\0".as_ptr()) as *const u8), ((b"cm_handle_discon_req_in_non_connected_state\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, ((*(cm_req)).req).source, cm_state_substate);
        return (((4 as i32)) as u32);
    }
    if cm_is_link_switch_disconnect_req(cm_req) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Ignore disconnect req from source %d state %d\0".as_ptr()) as *const u8), ((b"cm_handle_discon_req_in_non_connected_state\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, ((*(cm_req)).req).source, cm_state_substate);
        return (((4 as i32)) as u32);
    }
    let __kf_sw_s_1: usize = match ((cm_state_substate) as i128) {
        3 => 0,
        4 => 1,
        9 => 2,
        8 => 3,
        7 => 4,
        0 => 5,
        14 => 6,
        _ => 7,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            mlme_cm_osif_update_id_and_src((*(cm_ctx)).vdev, (((20 as i32)) as u32), (4294967295 as u32));
            if (((!(wlan_vdev_mlme_is_mlo_vdev((*(cm_ctx)).vdev)))) || ((!(wlan_vdev_mlme_is_mlo_link_vdev((*(cm_ctx)).vdev))))) {
                cm_flush_pending_request(cm_ctx, (((218103808 as i32)) as u32), ((0 as i32)) != 0);
            }
            if ((*(cm_ctx)).connect_count) != 0 {
                cm_flush_pending_request(cm_ctx, (((201326592 as i32)) as u32), ((1 as i32)) != 0);
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            if cm_roam_offload_enabled(wlan_vdev_get_psoc((*(cm_ctx)).vdev)) {
                cm_flush_pending_request(cm_ctx, (((251658240 as i32)) as u32), ((0 as i32)) != 0);
            }
        }
        if __kf_sw_s_1 <= 2 {
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            cm_vdev_scan_cancel(wlan_vdev_get_pdev((*(cm_ctx)).vdev), (*(cm_ctx)).vdev);
        }
        if __kf_sw_s_1 <= 4 {
            mlme_cm_osif_update_id_and_src((*(cm_ctx)).vdev, (((20 as i32)) as u32), (4294967295 as u32));
            cm_flush_pending_request(cm_ctx, (((201326592 as i32)) as u32), ((0 as i32)) != 0);
            cm_flush_pending_request(cm_ctx, (((218103808 as i32)) as u32), ((0 as i32)) != 0);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: dropping disconnect req from source %d in INIT state\0".as_ptr()) as *const u8), ((b"cm_handle_discon_req_in_non_connected_state\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, ((*(cm_req)).req).source);
            return (((6 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 6 {
            if wlan_vdev_mlme_is_mlo_link_switch_in_progress((*(cm_ctx)).vdev) {
                qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Notfiy MLO MGR to abort link switch\0".as_ptr()) as *const u8), ((b"cm_handle_discon_req_in_non_connected_state\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
                mlo_mgr_link_switch_disconnect_done((*(cm_ctx)).vdev, (((10 as i32)) as u32), ((0 as i32)) != 0);
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: disconnect req in invalid state %d\0".as_ptr()) as *const u8), ((b"cm_handle_discon_req_in_non_connected_state\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, cm_state_substate);
            return (((16 as i32)) as u32);
        }
    }
    return cm_add_disconnect_req_to_list(cm_ctx, cm_req);
}

// source line 810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_add_disconnect_req_to_list(mut cm_ctx: *mut cnx_mgr, mut req: *mut cm_disconnect_req) -> u32 {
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

// source line 825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect_start_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_disconnect_req) -> u32 {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut disconnect_req: *mut cm_disconnect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_disconnect_req);
    let mut status: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_disconnect_start_req\0".as_ptr()) as *const u8), (((833 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    cm_req = ((__qdf_mem_malloc((2536u64), ((b"cm_disconnect_start_req\0".as_ptr()) as *const u8), (((841 as i32)) as u32))) as *mut cm_req);
    if (!(!(cm_req).is_null())) {
        return (((2 as i32)) as u32);
    }
    if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
        (*(req)).is_no_disassoc_disconnect = ((1 as i32)) != 0;
    }
    disconnect_req = ((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req);
    (*(disconnect_req)).req = (*(req));
    status = cm_sm_deliver_event(vdev, (((13 as i32)) as u32), (((24u64)) as u16), ((disconnect_req) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect_start_req_sync(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_disconnect_req) -> u32 {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut status: u32 = 0 as u32;
    let mut timeout: u32 = 0 as u32;
    let mut is_assoc_vdev: bool = ((0 as i32)) != 0;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_disconnect_start_req_sync\0".as_ptr()) as *const u8), (((871 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
        (*(req)).is_no_disassoc_disconnect = ((1 as i32)) != 0;
        is_assoc_vdev = ((1 as i32)) != 0;
    }
    qdf_event_reset((((&raw mut (*(cm_ctx)).disconnect_complete)) as *mut qdf_evt));
    status = cm_disconnect_start_req(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: Disconnect failed with status %d\0".as_ptr()) as *const u8), ((b"cm_disconnect_start_req_sync\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
        return status;
    }
    if is_assoc_vdev {
        timeout = (((48000 as i32)) as u32);
    } else {
        timeout = (((32000 as i32)) as u32);
    }
    status = qdf_wait_single_event((((&raw mut (*(cm_ctx)).disconnect_complete)) as *mut qdf_evt), timeout);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: Disconnect timeout with status %d\0".as_ptr()) as *const u8), ((b"cm_disconnect_start_req_sync\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect_rsp(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut qdf_status: u32 = 0 as u32;
    let mut cm_id: u32 = 0 as u32;
    let mut prefix: u32 = 0 as u32;
    '__lbl_disconnect_complete: {
        cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_disconnect_rsp\0".as_ptr()) as *const u8), (((910 as i32)) as u32));
        if (!(!(cm_ctx).is_null())) {
            return (((4 as i32)) as u32);
        }
        cm_id = (*(cm_ctx)).active_cm_id;
        prefix = ((cm_id) & ((((251658240 as i32)) as u32)));
        if ((((prefix) != ((((218103808 as i32)) as u32)))) || (((cm_id) != (((*(resp)).req).cm_id)))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Active cm_id 0x%x is different\0".as_ptr()) as *const u8), ((b"cm_disconnect_rsp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((*(resp)).req).cm_id, cm_id);
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_disconnect_complete;
        }
        qdf_status = cm_sm_deliver_event(vdev, (((16 as i32)) as u32), (((40u64)) as u16), ((resp) as *mut core::ffi::c_void));
        if (((0 as u32)) != (qdf_status)) {
            break '__lbl_disconnect_complete;
        }
        return qdf_status;
    } // label: disconnect_complete
    return cm_disconnect_complete(cm_ctx, resp);
    0 as u32
}

// source line 942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_bss_peer_delete_req(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr) -> u32 {
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d: delete peer%pM\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
    return mlme_cm_bss_peer_delete_req(vdev);
}

// source line 951
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_vdev_down_req(mut vdev: *mut wlan_objmgr_vdev, mut status: u32) -> u32 {
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d: down req status %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), status);
    return mlme_cm_vdev_down_req(vdev);
}

