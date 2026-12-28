// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_roam_offload_event
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_roam_offload_event.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 43
unsafe extern "C" fn cm_fw_roam_ser_cb(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd is NULL, reason: %d\0".as_ptr()) as *const u8), ((b"cm_fw_roam_ser_cb\0".as_ptr()) as *const u8), reason);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    vdev = (*(cmd)).vdev;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_fw_roam_ser_cb\0".as_ptr()) as *const u8), (((58 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            (*(cm_ctx)).active_cm_id = (*(cmd)).cmd_id;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Active command timeout\0".as_ptr()) as *const u8), ((b"cm_fw_roam_ser_cb\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(cmd)).cmd_id);
            cm_abort_fw_roam(cm_ctx, (*(cmd)).cmd_id);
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

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_abort_fw_roam(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut source: u32 = (((20 as i32)) as u32);
    let mut roam_req: *mut cm_roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
    let mut bssid: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (0 as u8);
__init.bytes[1] = (0 as u8);
__init.bytes[2] = (0 as u8);
__init.bytes[3] = (0 as u8);
__init.bytes[4] = (0 as u8);
__init.bytes[5] = (0 as u8);
__init };
    roam_req = cm_get_first_roam_command((*(cm_ctx)).vdev);
    if !(roam_req).is_null() {
        source = ((*(roam_req)).req).source;
        bssid = ((*(roam_req)).req).bssid;
    }
    mlme_cm_osif_roam_abort_ind((*(cm_ctx)).vdev);
    status = cm_sm_deliver_event((*(cm_ctx)).vdev, (((31 as i32)) as u32), (((4u64)) as u16), (((((&raw mut (cm_id))) as *mut u32)) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        cm_remove_cmd(cm_ctx, (((&raw mut (cm_id))) as *mut u32));
    }
    return status;
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_add_fw_roam_dummy_ser_cb(mut pdev: *mut wlan_objmgr_pdev, mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req) -> u32 {
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    status = wlan_objmgr_vdev_try_get_ref((*(cm_ctx)).vdev, (((77 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: unable to get reference\0".as_ptr()) as *const u8), ((b"cm_add_fw_roam_dummy_ser_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id);
        return status;
    }
    (cmd).cmd_type = (((27 as i32)) as u32);
    (cmd).cmd_id = (*(cm_req)).cm_id;
    (cmd).cmd_cb = Some(cm_fw_roam_ser_cb);
    (cmd).source = (0 as u32);
    wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u8));
    (cmd).cmd_timeout_duration = (((7000 as i32)) as u32);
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
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: ser cmd status %d\0".as_ptr()) as *const u8), ((b"cm_add_fw_roam_dummy_ser_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cm_req)).cm_id, ser_cmd_status);
            wlan_objmgr_vdev_release_ref((*(cm_ctx)).vdev, (((77 as i32)) as u32));
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_prepare_roam_cmd(mut cm_ctx: *mut cnx_mgr, mut roam_req: *mut *mut cm_req, mut source: u32) -> u32 {
    let mut req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    (*(roam_req)) = ((__qdf_mem_malloc((2536u64), ((b"cm_prepare_roam_cmd\0".as_ptr()) as *const u8), (((162 as i32)) as u32))) as *mut cm_req);
    if (!(!((*(roam_req))).is_null())) {
        return (((2 as i32)) as u32);
    }
    req = (*(roam_req));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_roam_req(((req) as *mut cm_req))) as *mut cm_roam_req)).req)) as *mut wlan_cm_roam_req)).source)) as *mut u32, source);
    return (0 as u32);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_add_fw_roam_cmd_to_list_n_ser(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find pdev for vdev id %d\0".as_ptr()) as *const u8), ((b"cm_add_fw_roam_cmd_to_list_n_ser\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    status = cm_add_roam_req_to_list(cm_ctx, cm_req);
    if (((0 as u32)) != (status)) {
        cm_abort_fw_roam(cm_ctx, (4294967295 as u32));
        cm_free_roam_req_mem(((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req));
        __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
        return status;
    }
    if wlan_vdev_mlme_is_mlo_link_vdev((*(cm_ctx)).vdev) {
        return status;
    }
    status = cm_add_fw_roam_dummy_ser_cb(pdev, cm_ctx, cm_req);
    if (((0 as u32)) != (status)) {
        cm_abort_fw_roam(cm_ctx, core::ptr::read_unaligned(((&raw mut (*((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req)).cm_id)) as *const u32));
        return status;
    }
    return status;
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_roam_start_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_fw_roam_start_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = cm_sm_deliver_event(vdev, (((17 as i32)) as u32), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: EV ROAM START not handled\0".as_ptr()) as *const u8), ((b"cm_fw_roam_start_req\0".as_ptr()) as *const u8));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_roam_start(mut cm_ctx: *mut cnx_mgr) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut scan_id: u32 = 0 as u32;
    let mut abort_host_scan_cap: bool = false;
    let mut cm_id: u32 = 0 as u32;
    let mut roam_req: *mut cm_roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
    '__lbl_error: {
        abort_host_scan_cap = ((0 as i32)) != 0;
        roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
        roam_req = cm_get_first_roam_command((*(cm_ctx)).vdev);
        if (!(!(roam_req).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find roam req from list\0".as_ptr()) as *const u8), ((b"cm_fw_roam_start\0".as_ptr()) as *const u8));
            cm_id = (4294967295 as u32);
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        cm_id = (*(roam_req)).cm_id;
        pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_fw_roam_start\0".as_ptr()) as *const u8), ((((*(roam_req)).req).vdev_id) as i32), (*(roam_req)).cm_id);
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_fw_roam_start\0".as_ptr()) as *const u8), ((((*(roam_req)).req).vdev_id) as i32), (*(roam_req)).cm_id);
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
        status = wlan_cm_roam_state_change(pdev, ((*(roam_req)).req).vdev_id, (((4 as i32)) as u32), (((51 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        mlme_cm_osif_roam_start_ind((*(cm_ctx)).vdev);
        abort_host_scan_cap = wlan_mlme_get_host_scan_abort_support(psoc);
        if abort_host_scan_cap {
            scan_id = (4294967294 as u32);
        } else {
            scan_id = (4294967295 as u32);
        }
        wlan_abort_scan(pdev, (4294967295 as u32), ((((*(roam_req)).req).vdev_id) as u32), scan_id, ((0 as i32)) != 0);
    } // label: error
    if (((0 as u32)) != (status)) {
        cm_abort_fw_roam(cm_ctx, cm_id);
    }
    return status;
    0 as u32
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fw_roam_abort_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut status: u32 = 0 as u32;
    let mut roam_req: *mut cm_roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
    let mut cm_id: u32 = 0 as u32;
    '__lbl_rel_ref: {
        status = (((16 as i32)) as u32);
        roam_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_req);
        cm_id = (4294967295 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_fw_roam_abort_req\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find pdev for vdev id %d\0".as_ptr()) as *const u8), ((b"cm_fw_roam_abort_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_rel_ref;
        }
        cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_fw_roam_abort_req\0".as_ptr()) as *const u8), (((334 as i32)) as u32));
        if (!(!(cm_ctx).is_null())) {
            break '__lbl_rel_ref;
        }
        roam_req = cm_get_first_roam_command(vdev);
        if !(roam_req).is_null() {
            cm_id = (*(roam_req)).cm_id;
        }
        if ((((mlme_get_roam_state(psoc, vdev_id)) == ((((4 as i32)) as u32)))) || (((mlme_get_roam_state(psoc, vdev_id)) == ((((5 as i32)) as u32))))) {
            status = wlan_cm_roam_state_change(pdev, vdev_id, (((2 as i32)) as u32), (((53 as i32)) as u8));
        } else {
            if ((mlme_get_roam_state(psoc, vdev_id)) == ((((6 as i32)) as u32))) {
                status = wlan_cm_roam_state_change(pdev, vdev_id, (0 as u32), (((53 as i32)) as u8));
            }
        }
        cm_abort_fw_roam(cm_ctx, cm_id);
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_sync_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut u8, mut len: u32, mut sync_ind: *mut roam_offload_synch_ind) -> u32 {
    if (!(!(sync_ind).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sync_ind\0".as_ptr()) as *const u8), ((b"cm_roam_sync_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (*(sync_ind)).hw_mode_trans_present {
        cm_handle_roam_sync_update_hw_mode((((&raw mut (*(sync_ind)).hw_mode_trans_ind)) as *mut cm_hw_mode_trans_ind));
    }
    return mlo_fw_roam_sync_req(psoc, (*(sync_ind)).roamed_vdev_id, ((sync_ind) as *mut core::ffi::c_void), (((8u64)) as u32));
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_sync_frame_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut frame_ind: *mut roam_synch_frame_ind) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut sync_frame_ind: *mut roam_synch_frame_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_synch_frame_ind);
    let mut roam_synch_frame_ind: *mut roam_synch_frame_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_synch_frame_ind);
    let mut roam_candidate: roam_scan_candidate_frame = core::mem::zeroed::<roam_scan_candidate_frame>();
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_complete: {
        sync_frame_ind = frame_ind;
        roam_candidate = { let mut __init: roam_scan_candidate_frame = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        status = (0 as u32);
        if (!(!(sync_frame_ind).is_null())) {
            return (((29 as i32)) as u32);
        }
        vdev_id = (*(sync_frame_ind)).vdev_id;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_sync_frame_event_handler\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_sync_frame_event_handler\0".as_ptr()) as *const u8), (((410 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_complete;
        }
        roam_synch_frame_ind = (((&raw mut (*(rso_cfg)).roam_sync_frame_ind)) as *mut roam_synch_frame_ind);
        if ((mlme_get_roam_state(psoc, vdev_id)) == ((((5 as i32)) as u32))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ignoring this event as it is unexpected\0".as_ptr()) as *const u8), ((b"cm_roam_sync_frame_event_handler\0".as_ptr()) as *const u8));
            wlan_cm_free_roam_synch_frame_ind(rso_cfg);
            status = (((16 as i32)) as u32);
            break '__lbl_complete;
        }
        if ((*(sync_frame_ind)).bcn_probe_rsp_len) != 0 {
            (*(roam_synch_frame_ind)).bcn_probe_rsp_len = (*(sync_frame_ind)).bcn_probe_rsp_len;
            (*(roam_synch_frame_ind)).is_beacon = (*(sync_frame_ind)).is_beacon;
            if !((*(roam_synch_frame_ind)).bcn_probe_rsp).is_null() {
                __qdf_mem_free((((*(roam_synch_frame_ind)).bcn_probe_rsp) as *mut core::ffi::c_void));
            }
            (*(roam_synch_frame_ind)).bcn_probe_rsp = (*(sync_frame_ind)).bcn_probe_rsp;
        }
        if ((*(sync_frame_ind)).link_bcn_probe_rsp_len) != 0 {
            (*(roam_synch_frame_ind)).link_bcn_probe_rsp_len = (*(sync_frame_ind)).link_bcn_probe_rsp_len;
            (*(roam_synch_frame_ind)).is_link_beacon = (*(sync_frame_ind)).is_link_beacon;
            if !((*(roam_synch_frame_ind)).link_bcn_probe_rsp).is_null() {
                __qdf_mem_free((((*(roam_synch_frame_ind)).link_bcn_probe_rsp) as *mut core::ffi::c_void));
            }
            (*(roam_synch_frame_ind)).link_bcn_probe_rsp = (*(sync_frame_ind)).link_bcn_probe_rsp;
        }
        if ((*(sync_frame_ind)).reassoc_req_len) != 0 {
            (*(roam_synch_frame_ind)).reassoc_req_len = (*(sync_frame_ind)).reassoc_req_len;
            if !((*(roam_synch_frame_ind)).reassoc_req).is_null() {
                __qdf_mem_free((((*(roam_synch_frame_ind)).reassoc_req) as *mut core::ffi::c_void));
            }
            (*(roam_synch_frame_ind)).reassoc_req = (*(sync_frame_ind)).reassoc_req;
        }
        if ((*(sync_frame_ind)).reassoc_rsp_len) != 0 {
            (*(roam_synch_frame_ind)).reassoc_rsp_len = (*(sync_frame_ind)).reassoc_rsp_len;
            if !((*(roam_synch_frame_ind)).reassoc_rsp).is_null() {
                __qdf_mem_free((((*(roam_synch_frame_ind)).reassoc_rsp) as *mut core::ffi::c_void));
            }
            (*(roam_synch_frame_ind)).reassoc_rsp = (*(sync_frame_ind)).reassoc_rsp;
        }
        if (((!(((*(sync_frame_ind)).bcn_probe_rsp_len) != 0))) && ((!(((*(sync_frame_ind)).link_bcn_probe_rsp_len) != 0)))) {
            break '__lbl_complete;
        }
        (roam_candidate).vdev_id = vdev_id;
        if ((*(sync_frame_ind)).bcn_probe_rsp_len) != 0 {
            (roam_candidate).frame_length = (*(sync_frame_ind)).bcn_probe_rsp_len;
            (roam_candidate).frame = (*(sync_frame_ind)).bcn_probe_rsp;
            (roam_candidate).rssi = (((*(sync_frame_ind)).rssi) as i32);
            (roam_candidate).roam_offload_candidate_frm = ((0 as i32)) != 0;
            wlan_cm_add_all_link_probe_rsp_to_scan_db(psoc, (((&raw mut (roam_candidate))) as *mut roam_scan_candidate_frame));
        }
        if ((*(sync_frame_ind)).link_bcn_probe_rsp_len) != 0 {
            (roam_candidate).frame_length = (*(sync_frame_ind)).link_bcn_probe_rsp_len;
            (roam_candidate).frame = (*(sync_frame_ind)).link_bcn_probe_rsp;
            (roam_candidate).rssi = (((*(sync_frame_ind)).rssi) as i32);
            (roam_candidate).roam_offload_candidate_frm = ((0 as i32)) != 0;
            wlan_cm_add_all_link_probe_rsp_to_scan_db(psoc, (((&raw mut (roam_candidate))) as *mut roam_scan_candidate_frame));
        }
    } // label: complete
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_sync_key_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut keys: *mut wlan_crypto_key_entry, mut num_keys: u8) -> u32 {
    return wlan_crypto_key_event_handler(psoc, keys, num_keys);
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_sync_event_handler_cb(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut u8, mut len: u32) -> u32 {
    let mut sync_ind: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut ie_len: u16 = (0 as u16);
    let mut vdev_id: u8 = 0 as u8;
    sync_ind = ((event) as *mut roam_offload_synch_ind);
    if (!(!(sync_ind).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam Sync ind ptr is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_sync_event_handler_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_sync_event_handler_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Psoc is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_sync_event_handler_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_sync_event_handler_cb\0".as_ptr()) as *const u8), (((533 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return (((29 as i32)) as u32);
    }
    wlan_roam_debug_log((*(sync_ind)).roamed_vdev_id, (((8 as i32)) as u8), (((65535 as i32)) as u16), (((((&raw mut ((*(sync_ind)).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), (0 as u32));
    if ((((mlme_get_roam_state(psoc, (*(sync_ind)).roamed_vdev_id)) == ((((5 as i32)) as u32)))) && ((!(is_multi_link_roam(sync_ind))))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Ignoring RSI as its already in progress on roamed vdev:%d\0".as_ptr()) as *const u8), ((b"cm_roam_sync_event_handler_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(sync_ind)).roamed_vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    status = cm_fw_roam_sync_start_ind(vdev, sync_ind);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3: vdev:%d CSR Roam synch cb failed\0".as_ptr()) as *const u8), ((b"cm_roam_sync_event_handler_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_cm_free_roam_synch_frame_ind(rso_cfg);
        return status;
    }
    if (((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0) && (((((*(sync_ind)).link_beacon_probe_resp_length) as i32)) != 0)) {
        if (((((*(sync_ind)).link_beacon_probe_resp_length) as i32)) > ((36 as i32))) {
            ie_len = (((2268 as i32)) as u16);
        } else {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3: MLO: vdev:%d Invalid link Beacon Length\0".as_ptr()) as *const u8), ((b"cm_roam_sync_event_handler_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
    } else {
        if (((((*(sync_ind)).beacon_probe_resp_length) as i32)) > ((36 as i32))) {
            if is_multi_link_roam(sync_ind) {
                ie_len = (((2268 as i32)) as u16);
            } else {
                ie_len = (((((((*(sync_ind)).beacon_probe_resp_length) as i32)).wrapping_sub((36 as i32)))) as u16);
            }
        } else {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3: vdev:%d Invalid Beacon Length:%d\0".as_ptr()) as *const u8), ((b"cm_roam_sync_event_handler_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(sync_ind)).beacon_probe_resp_length) as i32));
            return (((16 as i32)) as u32);
        }
    }
    if (((0 as u32)) != (cm_roam_pe_sync_callback(sync_ind, vdev_id, ie_len))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3: vdev:%d PE roam synch cb failed\0".as_ptr()) as *const u8), ((b"cm_roam_sync_event_handler_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((8 as i32)) as u32);
    }
    status = cm_roam_update_vdev(vdev, sync_ind);
    if (((0 as u32)) != (status)) {
        return status;
    }
    cm_update_phymode_on_roam(vdev_id, sync_ind);
    status = cm_fw_roam_sync_propagation(psoc, vdev_id, sync_ind);
    return status;
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_abort_event(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut rso_stop_req_bitmap: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Vdev is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Psoc is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Pdev is NULL\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    rso_stop_req_bitmap = mlme_get_rso_pending_disable_req_bitmap(psoc, vdev_id);
    if (rso_stop_req_bitmap) != 0 {
        mlme_clear_rso_pending_disable_req_bitmap(psoc, vdev_id);
        wlan_cm_disable_rso(pdev, vdev_id, ((rso_stop_req_bitmap) as u32), (((48 as i32)) as u8));
    }
    return (0 as u32);
}

