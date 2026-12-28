// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_vdev_disconnect
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_vdev_disconnect.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 42
unsafe extern "C" fn cm_abort_connect_request_timers(mut vdev: *mut wlan_objmgr_vdev) {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut status: u32 = 0 as u32;
    qdf_mem_zero((((((&raw mut (msg))) as *mut scheduler_msg)) as *mut core::ffi::c_void), (((48u64)) as u32));
    (msg).bodyval = ((wlan_vdev_get_id(vdev)) as u32);
    (msg).r#type = (((5296 as i32)) as u16);
    status = scheduler_post_message_debug((((31 as i32)) as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (52 as i32), ((b"cm_abort_connect_request_timers\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"msg CM_ABORT_CONN_TIMER post fail\0".as_ptr()) as *const u8));
    }
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect_start_ind(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_disconnect_req) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut user_disconnect: bool = false;
    if (((!(!(vdev).is_null()))) || ((!(!(req).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev or req is NULL\0".as_ptr()) as *const u8), ((b"cm_disconnect_start_ind\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d pdev not found\0".as_ptr()) as *const u8), ((b"cm_disconnect_start_ind\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d psoc not found\0".as_ptr()) as *const u8), ((b"cm_disconnect_start_ind\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    mlo_sta_stop_reconfig_timer(vdev);
    if (((*(req)).source) != ((((17 as i32)) as u32))) {
        ml_nlink_conn_change_notify(psoc, wlan_vdev_get_id(vdev), (((8 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    if cm_csr_is_ss_wait_for_key((*(req)).vdev_id) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Stop Wait for key timer\0".as_ptr()) as *const u8));
        cm_stop_wait_for_key_timer(psoc, (*(req)).vdev_id);
        cm_csr_set_ss_none((*(req)).vdev_id);
    }
    user_disconnect = ((if (((((*(req)).source) == ((((5 as i32)) as u32)))) || ((((*(req)).source) == ((((17 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0;
    if user_disconnect {
        wlan_p2p_cleanup_roc_by_vdev(vdev, ((0 as i32)) != 0);
    }
    if (((*(req)).source) == ((((5 as i32)) as u32))) {
        wlan_tdls_notify_sta_disconnect((*(req)).vdev_id, ((0 as i32)) != 0, ((1 as i32)) != 0, vdev);
    }
    cm_abort_connect_request_timers(vdev);
    if (((((*(req)).source) != ((((15 as i32)) as u32)))) && ((((*(req)).source) != ((((17 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Free copied reassoc rsp\0".as_ptr()) as *const u8));
        mlo_roam_free_copied_reassoc_rsp(vdev);
    }
    wlan_t2lm_clear_all_tid_mapping(vdev);
    return (0 as u32);
}

// source line 123
unsafe extern "C" fn cm_cp_stats_cstats_disconn_req_event(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_discon_req) {
    let mut stat: cstats_sta_disconnect_req = { let mut __init: cstats_sta_disconnect_req = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((10 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((26 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, ((*(req)).req).vdev_id);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).reason_code)) as *mut u16, ((((*(req)).req).reason_code) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).source)) as *mut u8, ((((*(req)).req).source) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).is_no_disassoc_disconnect)) as *mut u8, ((((*(req)).req).is_no_disassoc_disconnect) as u8));
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (((*(req)).req).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (((*(req)).req).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (((*(req)).req).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (((*(req)).req).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sta_disconnect_req)) as *mut core::ffi::c_void), (((30u64)) as u32));
}

// source line 144
unsafe extern "C" fn cm_cp_stats_cstats_disconn_resp_event(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) {
    let mut stat: cstats_sta_disconnect_resp = { let mut __init: cstats_sta_disconnect_resp = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((11 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((29 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).cm_id)) as *mut u32, ((*(rsp)).req).cm_id);
    core::ptr::write_unaligned(((&raw mut (stat).reason_code)) as *mut u16, (((((*(rsp)).req).req).reason_code) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).source)) as *mut u8, (((((*(rsp)).req).req).source) as u8));
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((((*(rsp)).req).req).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((((*(rsp)).req).req).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((((*(rsp)).req).req).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((((*(rsp)).req).req).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sta_disconnect_resp)) as *mut core::ffi::c_void), (((33u64)) as u32));
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_disconnect_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_discon_req) -> u32 {
    let mut discon_req: *mut wlan_cm_vdev_discon_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_vdev_discon_req);
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut status: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((!(!(vdev).is_null()))) || ((!(!(req).is_null())))) {
        return (((16 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: pdev not found\0".as_ptr()) as *const u8), ((b"cm_handle_disconnect_req\0".as_ptr()) as *const u8), ((((*(req)).req).vdev_id) as i32), (*(req)).cm_id);
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: psoc not found\0".as_ptr()) as *const u8), ((b"cm_handle_disconnect_req\0".as_ptr()) as *const u8), ((((*(req)).req).vdev_id) as i32), (*(req)).cm_id);
        return (((4 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_handle_disconnect_req\0".as_ptr()) as *const u8), (((206 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    qdf_mem_zero((((((&raw mut (msg))) as *mut scheduler_msg)) as *mut core::ffi::c_void), (((48u64)) as u32));
    discon_req = ((__qdf_mem_malloc((24u64), ((b"cm_handle_disconnect_req\0".as_ptr()) as *const u8), (((213 as i32)) as u32))) as *mut wlan_cm_vdev_discon_req);
    if (!(!(discon_req).is_null())) {
        return (((2 as i32)) as u32);
    }
    cm_cp_stats_cstats_disconn_req_event(vdev, req);
    cm_csr_handle_diconnect_req(vdev, req);
    wlan_roam_reset_roam_params(vdev);
    cm_roam_restore_default_config(pdev, vdev_id);
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) == ((0 as u32)))) && ((!(wlan_vdev_mlme_is_link_sta_vdev(vdev))))) {
        wlan_cm_roam_state_change(pdev, vdev_id, (0 as u32), (((4 as i32)) as u8));
    }
    if !(((*(rso_cfg)).roam_scan_freq_lst).freq_list).is_null() {
        __qdf_mem_free(((((*(rso_cfg)).roam_scan_freq_lst).freq_list) as *mut core::ffi::c_void));
    }
    ((*(rso_cfg)).roam_scan_freq_lst).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    ((*(rso_cfg)).roam_scan_freq_lst).num_chan = (0 as u8);
    qdf_mem_copy(((discon_req) as *mut core::ffi::c_void), ((req) as *const core::ffi::c_void), (((24u64)) as u32));
    (msg).bodyptr = ((discon_req) as *mut core::ffi::c_void);
    (msg).r#type = (((5292 as i32)) as u16);
    status = scheduler_post_message_debug((((31 as i32)) as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (237 as i32), ((b"cm_handle_disconnect_req\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: msg post fail\0".as_ptr()) as *const u8), ((b"cm_handle_disconnect_req\0".as_ptr()) as *const u8), ((((*(req)).req).vdev_id) as i32), (*(req)).cm_id);
        __qdf_mem_free(((discon_req) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 247
unsafe extern "C" fn cm_disconnect_diag_event(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut connect_status: host_event_wlan_status_payload_type = core::mem::zeroed::<host_event_wlan_status_payload_type>();
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_disconnect_diag_event\0".as_ptr()) as *const u8), (((259 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    qdf_mem_zero((((((&raw mut (connect_status))) as *mut host_event_wlan_status_payload_type)) as *mut core::ffi::c_void), (((41u64)) as u32));
    qdf_mem_copy((((((&raw mut (connect_status))) as *mut host_event_wlan_status_payload_type)) as *mut core::ffi::c_void), (((((&raw mut (((*(mlme_obj)).cfg).sta).event_payload)) as *mut host_event_wlan_status_payload_type)) as *const core::ffi::c_void), (((41u64)) as u32));
    (connect_status).rssi = (((*(mlme_obj)).cfg).sta).current_rssi;
    (connect_status).eventId = (((1 as i32)) as u8);
    if (((((*(rsp)).req).req).reason_code) == ((((14 as i32)) as u32))) {
        (connect_status).reason = (((2 as i32)) as u8);
    } else {
        if (((((*(rsp)).req).req).source) == ((((6 as i32)) as u32))) {
            match (((((*(rsp)).req).req).reason_code) as i128) {
                2 | 6 | 3 => '__kf_sw_1: {
                    (connect_status).reason = (((4 as i32)) as u8);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    (connect_status).reason = (((3 as i32)) as u8);
                    break '__kf_sw_1;
                },
            }
            (connect_status).reasonDisconnect = (((((*(rsp)).req).req).reason_code) as u8);
        } else {
            if (((((*(rsp)).req).req).source) == ((((7 as i32)) as u32))) {
                (connect_status).reason = (((4 as i32)) as u8);
                (connect_status).reasonDisconnect = (((((*(rsp)).req).req).reason_code) as u8);
            } else {
                (connect_status).reason = (((1 as i32)) as u8);
            }
        }
    }
    {
        host_diag_event_report_payload((((2739 as i32)) as u16), (((41u64)) as u16), (((((&raw mut (connect_status))) as *mut host_event_wlan_status_payload_type)) as *mut core::ffi::c_void));
    }
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect_complete_ind(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut op_mode: u32 = 0 as u32;
    if (((!(!(vdev).is_null()))) || ((!(!(rsp).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev or rsp is NULL\0".as_ptr()) as *const u8), ((b"cm_disconnect_complete_ind\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cm_csr_disconnect_done_ind(vdev, rsp);
    vdev_id = wlan_vdev_get_id(vdev);
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: pdev not found\0".as_ptr()) as *const u8), ((b"cm_disconnect_complete_ind\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((*(rsp)).req).cm_id);
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: psoc not found\0".as_ptr()) as *const u8), ((b"cm_disconnect_complete_ind\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((*(rsp)).req).cm_id);
        return (((4 as i32)) as u32);
    }
    cm_cp_stats_cstats_disconn_resp_event(vdev, rsp);
    cm_disconnect_diag_event(vdev, rsp);
    wlan_tdls_notify_sta_disconnect(vdev_id, ((0 as i32)) != 0, ((0 as i32)) != 0, vdev);
    policy_mgr_decr_session_set_pcl(psoc, op_mode, vdev_id);
    if (((((*(rsp)).req).req).source) != ((((17 as i32)) as u32))) {
        wlan_clear_mlo_sta_link_removed_flag(vdev);
        ml_nlink_conn_change_notify(psoc, vdev_id, (((9 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    return (0 as u32);
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_vdev_down_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut resp: *mut del_bss_resp = ((__qdf_mem_malloc((8u64), ((b"cm_send_vdev_down_req\0".as_ptr()) as *const u8), (((348 as i32)) as u32))) as *mut del_bss_resp);
    if (!(!(resp).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(resp)).status = (0 as u32);
    (*(resp)).vdev_id = wlan_vdev_get_id(vdev);
    return wlan_vdev_mlme_sm_deliver_evt(vdev, (((26 as i32)) as u32), (((8u64)) as u16), ((resp) as *mut core::ffi::c_void));
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_disconnect(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut source: u32, mut reason_code: u32, mut bssid: *mut qdf_mac_addr) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d: vdev not found\0".as_ptr()) as *const u8), ((b"cm_disconnect\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = wlan_cm_disconnect(vdev, source, reason_code, bssid);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return status;
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_sb_disconnect_req(mut msg: *mut scheduler_msg) -> u32 {
    let mut ind: *mut cm_vdev_discon_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_discon_ind);
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        return (((16 as i32)) as u32);
    }
    ind = (((*(msg)).bodyptr) as *mut cm_vdev_discon_ind);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(ind)).psoc, ((*(ind)).disconnect_param).vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d: vdev not found\0".as_ptr()) as *const u8), ((b"cm_send_sb_disconnect_req\0".as_ptr()) as *const u8), ((((*(ind)).disconnect_param).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = wlan_mlo_mgr_link_switch_defer_disconnect_req(vdev, ((*(ind)).disconnect_param).source, ((*(ind)).disconnect_param).reason_code);
    if ((((status) != ((((6 as i32)) as u32)))) && ((((0 as u32)) != (status)))) {
        status = mlo_disconnect(vdev, ((*(ind)).disconnect_param).source, ((*(ind)).disconnect_param).reason_code, (((&raw mut ((*(ind)).disconnect_param).bssid)) as *mut qdf_mac_addr));
    }
    __qdf_mem_free(((ind) as *mut core::ffi::c_void));
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return status;
}

// source line 416
unsafe extern "C" fn cm_copy_peer_disconnect_ies(mut vdev: *mut wlan_objmgr_vdev, mut ap_ie: *mut element_info) {
    let mut discon_ie: *mut element_info = mlme_get_peer_disconnect_ies(vdev);
    if (!(!(discon_ie).is_null())) {
        return;
    }
    (*(ap_ie)).len = (*(discon_ie)).len;
    (*(ap_ie)).ptr = (*(discon_ie)).ptr;
}

// source line 454
#[inline(always)]
unsafe extern "C" fn cm_fill_disconnect_resp(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_discon_rsp) -> u32 {
    if (!(cm_get_active_disconnect_req(vdev, (((&raw mut (*(resp)).req)) as *mut wlan_cm_vdev_discon_req)))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_disconnect_resp(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ind: *mut cm_vdev_disconnect_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_disconnect_rsp);
    let mut resp: wlan_cm_discon_rsp = core::mem::zeroed::<wlan_cm_discon_rsp>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        return (((16 as i32)) as u32);
    }
    ind = (((*(msg)).bodyptr) as *mut cm_vdev_disconnect_rsp);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(ind)).psoc, (*(ind)).vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d : vdev not found\0".as_ptr()) as *const u8), ((b"cm_handle_disconnect_resp\0".as_ptr()) as *const u8), (((*(ind)).vdev_id) as i32));
        __qdf_mem_free(((ind) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (resp))) as *mut wlan_cm_discon_rsp)) as *mut core::ffi::c_void), (((40u64)) as u32));
    status = cm_fill_disconnect_resp(vdev, (((&raw mut (resp))) as *mut wlan_cm_discon_rsp));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Active disconnect not found for vdev %d\0".as_ptr()) as *const u8), ((b"cm_handle_disconnect_resp\0".as_ptr()) as *const u8), (((*(ind)).vdev_id) as i32));
        __qdf_mem_free(((ind) as *mut core::ffi::c_void));
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    if (((((resp).req).req).source) == ((((6 as i32)) as u32))) {
        cm_copy_peer_disconnect_ies(vdev, (((&raw mut (resp).ap_discon_ie)) as *mut element_info));
    }
    status = wlan_cm_disconnect_rsp(vdev, (((&raw mut (resp))) as *mut wlan_cm_discon_rsp));
    mlme_free_peer_disconnect_ies(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    __qdf_mem_free(((ind) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 507
unsafe extern "C" fn wlan_cm_mlo_update_disconnecting_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: *mut u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut num_links: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        '__lbl_release_mlo_ref: {
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            vdev_list = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
            num_links = (0 as u16);
            i = (0 as u16);
            status = (0 as u32);
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(vdev_id)), (((1 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d vdev not found\0".as_ptr()) as *const u8), ((b"wlan_cm_mlo_update_disconnecting_vdev_id\0".as_ptr()) as *const u8), (((*(vdev_id))) as i32));
                return (((29 as i32)) as u32);
            }
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                status = (0 as u32);
                break '__lbl_done;
            }
            mlo_get_ml_vdev_list(vdev, (((&raw mut (num_links))) as *mut u16), (((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev));
            if (!((num_links) != 0)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No VDEVs under vdev id: %d\0".as_ptr()) as *const u8), ((b"wlan_cm_mlo_update_disconnecting_vdev_id\0".as_ptr()) as *const u8), (((*(vdev_id))) as i32));
                status = (((29 as i32)) as u32);
                break '__lbl_done;
            }
            if ((((num_links) as u64)) > ((2 as u64))) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of VDEVs num_links:%u\0".as_ptr()) as *const u8), ((b"wlan_cm_mlo_update_disconnecting_vdev_id\0".as_ptr()) as *const u8), ((num_links) as i32));
                status = (((4 as i32)) as u32);
                break '__lbl_release_mlo_ref;
            }
            {
                i = (0 as u16);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_links) as i32)))) { break '__kf_loop_1; }
                    if (((((((wlan_vdev_mlme_is_mlo_link_vdev((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((((((wlan_cm_is_vdev_disconnecting((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0) || ((((wlan_cm_is_vdev_connecting((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32)) != 0))))) && (((wlan_cm_get_active_req_type((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) == ((((2 as i32)) as u32))))) {
                        (*(vdev_id)) = wlan_vdev_get_id((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                        break '__kf_loop_1;
                    }
                }
            }
        } // label: release_mlo_ref
        {
            i = (0 as u16);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num_links) as i32)))) { break '__kf_loop_2; }
                mlo_release_vdev_ref((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
            }
        }
    } // label: done
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_rso_stop_continue_disconnect(mut psoc: *mut wlan_objmgr_psoc, mut rso_stop_vdev_id: u8, mut is_ho_fail: bool) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut req: *mut wlan_cm_vdev_discon_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_vdev_discon_req);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_done: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        status = (0 as u32);
        vdev_id = rso_stop_vdev_id;
        wlan_cm_mlo_update_disconnecting_vdev_id(psoc, (((&raw mut (vdev_id))) as *mut u8));
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d vdev not found\0".as_ptr()) as *const u8), ((b"wlan_cm_rso_stop_continue_disconnect\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((29 as i32)) as u32);
        }
        req = ((__qdf_mem_malloc((24u64), ((b"wlan_cm_rso_stop_continue_disconnect\0".as_ptr()) as *const u8), (((597 as i32)) as u32))) as *mut wlan_cm_vdev_discon_req);
        if (!(!(req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_done;
        }
        if (!(cm_get_active_disconnect_req(vdev, req))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d: Active disconnect not found\0".as_ptr()) as *const u8), ((b"wlan_cm_rso_stop_continue_disconnect\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            status = (((14 as i32)) as u32);
            break '__lbl_done;
        }
        if is_ho_fail {
            ((*(req)).req).source = (((8 as i32)) as u32);
            ((*(req)).req).reason_code = (((65520 as i32)) as u32);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Updating source(%d) and reason code (%d) to RSO reason and source as ho fail is received in RSO stop\0".as_ptr()) as *const u8), ((((*(req)).req).vdev_id) as i32), (*(req)).cm_id, ((*(req)).req).source, ((*(req)).req).reason_code);
        }
        wlan_cm_disc_cont_after_rso_stop(vdev, req);
    } // label: done
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

