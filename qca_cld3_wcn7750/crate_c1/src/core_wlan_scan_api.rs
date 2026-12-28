// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/src/wlan_scan_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_passive_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: *mut u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_passive_dwelltime\0".as_ptr()) as *const u8), (((41 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    (*(dwell_time)) = ((*(scan_obj)).scan_def).passive_dwell;
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_set_passive_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_set_passive_dwelltime\0".as_ptr()) as *const u8), (((52 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    ((*(scan_obj)).scan_def).passive_dwell = dwell_time;
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_active_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: *mut u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_active_dwelltime\0".as_ptr()) as *const u8), (((63 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    (*(dwell_time)) = ((*(scan_obj)).scan_def).active_dwell;
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_set_active_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_set_active_dwelltime\0".as_ptr()) as *const u8), (((74 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    ((*(scan_obj)).scan_def).active_dwell = dwell_time;
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_active_2g_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: *mut u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_active_2g_dwelltime\0".as_ptr()) as *const u8), (((85 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    (*(dwell_time)) = ((*(scan_obj)).scan_def).active_dwell_2g;
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_set_active_2g_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_set_active_2g_dwelltime\0".as_ptr()) as *const u8), (((97 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    ((*(scan_obj)).scan_def).active_dwell_2g = dwell_time;
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_active_6g_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: *mut u32) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_active_6g_dwelltime\0".as_ptr()) as *const u8), (((109 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(dwell_time)) = ((*(scan_obj)).scan_def).active_dwell_6g;
    return (0 as u32);
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_set_active_6g_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: u32) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_set_active_6g_dwelltime\0".as_ptr()) as *const u8), (((123 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    ((*(scan_obj)).scan_def).active_dwell_6g = dwell_time;
    return (0 as u32);
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_passive_6g_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: *mut u32) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_passive_6g_dwelltime\0".as_ptr()) as *const u8), (((137 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(dwell_time)) = ((*(scan_obj)).scan_def).passive_dwell_6g;
    return (0 as u32);
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_set_passive_6g_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: u32) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_set_passive_6g_dwelltime\0".as_ptr()) as *const u8), (((151 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    ((*(scan_obj)).scan_def).passive_dwell_6g = dwell_time;
    return (0 as u32);
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_min_dwelltime_6g(mut psoc: *mut wlan_objmgr_psoc, mut min_dwell_time_6ghz: *mut u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_min_dwelltime_6g\0".as_ptr()) as *const u8), (((165 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    (*(min_dwell_time_6ghz)) = ((*(scan_obj)).scan_def).min_dwell_time_6g;
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_set_scan_mode_6g(mut psoc: *mut wlan_objmgr_psoc, mut scan_mode_6g: u32) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_set_scan_mode_6g\0".as_ptr()) as *const u8), (((176 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    ((*(scan_obj)).scan_def).scan_mode_6g = scan_mode_6g;
    return (0 as u32);
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_update_pno_dwell_time(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut pno_scan_req_params, mut scan_def: *mut scan_default_params) {
    let mut sap_or_p2p_present: bool = false;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    sap_or_p2p_present = (((policy_mgr_get_beaconing_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) || ((policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0));
    if sap_or_p2p_present {
        (*(req)).active_dwell_time = (*(scan_def)).conc_active_dwell;
        (*(req)).passive_dwell_time = (*(scan_def)).conc_passive_dwell;
    }
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_conc_active_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: *mut u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_conc_active_dwelltime\0".as_ptr()) as *const u8), (((216 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    (*(dwell_time)) = ((*(scan_obj)).scan_def).conc_active_dwell;
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_set_conc_active_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_set_conc_active_dwelltime\0".as_ptr()) as *const u8), (((228 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    ((*(scan_obj)).scan_def).conc_active_dwell = dwell_time;
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_conc_passive_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: *mut u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_conc_passive_dwelltime\0".as_ptr()) as *const u8), (((240 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    (*(dwell_time)) = ((*(scan_obj)).scan_def).conc_passive_dwell;
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_set_conc_passive_dwelltime(mut psoc: *mut wlan_objmgr_psoc, mut dwell_time: u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_set_conc_passive_dwelltime\0".as_ptr()) as *const u8), (((252 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    ((*(scan_obj)).scan_def).conc_passive_dwell = dwell_time;
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_dfs_chan_scan_allowed(mut psoc: *mut wlan_objmgr_psoc, mut enable_dfs_scan: *mut bool) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_dfs_chan_scan_allowed\0".as_ptr()) as *const u8), (((265 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    (*(enable_dfs_scan)) = ((*(scan_obj)).scan_def).allow_dfs_chan_in_scan;
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_set_dfs_chan_scan_allowed(mut psoc: *mut wlan_objmgr_psoc, mut enable_dfs_scan: bool) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_set_dfs_chan_scan_allowed\0".as_ptr()) as *const u8), (((278 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    ((*(scan_obj)).scan_def).allow_dfs_chan_in_scan = enable_dfs_scan;
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_honour_nl_scan_policy_flags(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_honour_nl_scan_policy_flags\0".as_ptr()) as *const u8), (((289 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((*(scan_obj)).scan_def).honour_nl_scan_policy_flags;
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_conc_max_resttime(mut psoc: *mut wlan_objmgr_psoc, mut rest_time: *mut u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_conc_max_resttime\0".as_ptr()) as *const u8), (((301 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    (*(rest_time)) = ((*(scan_obj)).scan_def).conc_max_rest_time;
}

// source line 308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_get_conc_min_resttime(mut psoc: *mut wlan_objmgr_psoc, mut rest_time: *mut u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_get_conc_min_resttime\0".as_ptr()) as *const u8), (((313 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    (*(rest_time)) = ((*(scan_obj)).scan_def).conc_min_rest_time;
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_is_snr_monitor_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_is_snr_monitor_enabled\0".as_ptr()) as *const u8), (((324 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    return (scan_default_params::__bf_get_scan_f_chan_stat_evnt((((&raw mut (*(scan_obj)).scan_def)) as *const scan_default_params))) != 0;
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_process_bcn_probe_rx_sync(mut psoc: *mut wlan_objmgr_psoc, mut buf: *mut sk_buff, mut rx_param: *mut mgmt_rx_event_params, mut frm_type: i32, mut is_gen_entry: bool) -> u32 {
    let mut bcn: *mut scan_bcn_probe_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_bcn_probe_event);
    let mut status: u32 = 0 as u32;
    '__lbl_free: {
        bcn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_bcn_probe_event);
        if ((((frm_type) != ((5 as i32)))) && (((frm_type) != ((6 as i32))))) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frame is not beacon or probe resp\0".as_ptr()) as *const u8), ((b"wlan_scan_process_bcn_probe_rx_sync\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_free;
        }
        bcn = ((qdf_mem_malloc_atomic_fl((40u64), ((b"wlan_scan_process_bcn_probe_rx_sync\0".as_ptr()) as *const u8), (((348 as i32)) as u32))) as *mut scan_bcn_probe_event);
        if (!(!(bcn).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_free;
        }
        (*(bcn)).rx_data = ((qdf_mem_malloc_atomic_fl((296u64), ((b"wlan_scan_process_bcn_probe_rx_sync\0".as_ptr()) as *const u8), (((354 as i32)) as u32))) as *mut mgmt_rx_event_params);
        if (!(!((*(bcn)).rx_data).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_free;
        }
        if ((frm_type) == ((5 as i32))) {
            (*(bcn)).frm_type = (((80 as i32)) as u32);
        } else {
            (*(bcn)).frm_type = (((128 as i32)) as u32);
        }
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((12 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: unable to get reference\0".as_ptr()) as *const u8), ((b"wlan_scan_process_bcn_probe_rx_sync\0".as_ptr()) as *const u8));
            break '__lbl_free;
        }
        (*(bcn)).psoc = psoc;
        (*(bcn)).buf = buf;
        (*(bcn)).save_rnr_info = ((1 as i32)) != 0;
        (*(bcn)).is_gen_entry = is_gen_entry;
        qdf_mem_copy((((*(bcn)).rx_data) as *mut core::ffi::c_void), ((rx_param) as *const core::ffi::c_void), (((296u64)) as u32));
        return __scm_handle_bcn_probe(bcn);
    } // label: free
    if ((!(bcn).is_null()) && (!((*(bcn)).rx_data).is_null())) {
        __qdf_mem_free((((*(bcn)).rx_data) as *mut core::ffi::c_void));
    }
    if !(bcn).is_null() {
        __qdf_mem_free(((bcn) as *mut core::ffi::c_void));
    }
    if !(buf).is_null() {
        qdf_nbuf_free(buf);
    }
    return status;
    0 as u32
}

// source line 398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_get_aging_time(mut psoc: *mut wlan_objmgr_psoc) -> u64 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_get_aging_time\0".as_ptr()) as *const u8), (((402 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return (((30000 as i32)) as u64);
    }
    return ((*(scan_obj)).scan_def).scan_cache_aging_time;
}

// source line 409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_set_aging_time(mut psoc: *mut wlan_objmgr_psoc, mut time: u64) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut status: u32 = (((16 as i32)) as u32);
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_set_aging_time\0".as_ptr()) as *const u8), (((415 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return status;
    }
    if (!((((({ let __a: u64 = time; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) >= ((0 as u64)))) && ((({ let __a: u64 = time; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) <= ((((200 as i32)) as u64))))))) {
        status = (((46 as i32)) as u32);
        return status;
    }
    ((*(scan_obj)).scan_def).scan_cache_aging_time = time;
    status = (0 as u32);
    return status;
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_start(mut req: *mut scan_start_request) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req or vdev within req is NULL\0".as_ptr()) as *const u8), ((b"wlan_scan_start\0".as_ptr()) as *const u8));
        scm_scan_free_scan_request_mem(req);
        return (((29 as i32)) as u32);
    }
    if (!(scm_is_scan_allowed((*(req)).vdev))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan disabled, rejecting the scan req\0".as_ptr()) as *const u8), ((b"wlan_scan_start\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        scm_scan_free_scan_request_mem(req);
        return (((3 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_try_get_ref((*(req)).vdev, (((12 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: unable to get reference\0".as_ptr()) as *const u8), ((b"wlan_scan_start\0".as_ptr()) as *const u8));
        scm_scan_free_scan_request_mem(req);
        return status;
    }
    (msg).bodyptr = ((req) as *mut core::ffi::c_void);
    (msg).callback = Some(scm_scan_start_req);
    (msg).flush_callback = Some(scm_scan_start_flush_callback);
    status = scheduler_post_message_debug((((72 as i32)) as u32), (((21 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (464 as i32), ((b"wlan_scan_start\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_vdev_release_ref((*(req)).vdev, (((12 as i32)) as u32));
        scm_scan_free_scan_request_mem(req);
    }
    return status;
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cancel(mut req: *mut scan_cancel_request) -> u32 {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut status: u32 = 0 as u32;
    '__lbl_req_free: {
        '__lbl_vdev_put: {
            msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
            if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req or vdev within req is NULL\0".as_ptr()) as *const u8), ((b"wlan_scan_cancel\0".as_ptr()) as *const u8));
                if !(req).is_null() {
                    __qdf_mem_free(((req) as *mut core::ffi::c_void));
                }
                return (((29 as i32)) as u32);
            }
            status = wlan_objmgr_vdev_try_get_ref((*(req)).vdev, (((12 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Failed to get vdev ref; status:%d\0".as_ptr()) as *const u8), ((b"wlan_scan_cancel\0".as_ptr()) as *const u8), status);
                break '__lbl_req_free;
            }
            (msg).bodyptr = ((req) as *mut core::ffi::c_void);
            (msg).callback = Some(scm_scan_cancel_req);
            (msg).flush_callback = Some(scm_scan_cancel_flush_callback);
            status = scheduler_post_message_debug((((72 as i32)) as u32), (((21 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (497 as i32), ((b"wlan_scan_cancel\0".as_ptr()) as *const u8));
            if (((0 as u32)) != (status)) {
                break '__lbl_vdev_put;
            }
            return (0 as u32);
        } // label: vdev_put
        wlan_objmgr_vdev_release_ref((*(req)).vdev, (((12 as i32)) as u32));
    } // label: req_free
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_get_scan_id(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut id: u32 = 0 as u32;
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    if (!(!(psoc).is_null())) {
        {
            {
            }
        }
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_scan_get_scan_id\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    scan = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_get_scan_id\0".as_ptr()) as *const u8), (((524 as i32)) as u32));
    if (!(!(scan).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan object null\0".as_ptr()) as *const u8), ((b"wlan_scan_get_scan_id\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    id = ((qdf_atomic_inc_return((((&raw mut (*(scan)).scan_ids)) as *mut atomic_t))) as u32);
    id = ((id) & ((((4095 as i32)) as u32)));
    id = ((id) | ((((40960 as i32)) as u32)));
    __qdf_trace_noop((((21 as i32)) as u32), ((b"scan_id: 0x%x\0".as_ptr()) as *const u8), id);
    return id;
}

// source line 542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_init_default_params(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request) -> u32 {
    let mut def: *mut scan_default_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_default_params);
    if ((((((!(!(vdev).is_null()))) as i32)) | ((((!(!(req).is_null()))) as i32)))) != 0 {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: 0x%pK, req: 0x%pK\0".as_ptr()) as *const u8), ((b"wlan_scan_init_default_params\0".as_ptr()) as *const u8), vdev, req);
        return (((4 as i32)) as u32);
    }
    def = wlan_vdev_get_def_scan_params(vdev);
    if (!(!(def).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_vdev_get_def_scan_params returned NULL\0".as_ptr()) as *const u8), ((b"wlan_scan_init_default_params\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_mem_zero(((req) as *mut core::ffi::c_void), (((2288u64)) as u32));
    (*(req)).vdev = vdev;
    ((*(req)).scan_req).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    ((*(req)).scan_req).scan_type = (0 as u32);
    ((*(req)).scan_req).scan_priority = (*(def)).scan_priority;
    ((*(req)).scan_req).dwell_time_active = (*(def)).active_dwell;
    ((*(req)).scan_req).dwell_time_active_2g = (*(def)).active_dwell_2g;
    ((*(req)).scan_req).min_dwell_time_6g = (*(def)).min_dwell_time_6g;
    ((*(req)).scan_req).dwell_time_active_6g = (*(def)).active_dwell_6g;
    ((*(req)).scan_req).dwell_time_passive_6g = (*(def)).passive_dwell_6g;
    ((*(req)).scan_req).dwell_time_passive = (*(def)).passive_dwell;
    ((*(req)).scan_req).min_rest_time = (*(def)).min_rest_time;
    ((*(req)).scan_req).max_rest_time = (*(def)).max_rest_time;
    ((*(req)).scan_req).repeat_probe_time = (*(def)).repeat_probe_time;
    ((*(req)).scan_req).probe_spacing_time = (*(def)).probe_spacing_time;
    ((*(req)).scan_req).idle_time = (*(def)).idle_time;
    ((*(req)).scan_req).max_scan_time = (*(def)).max_scan_time;
    ((*(req)).scan_req).probe_delay = (*(def)).probe_delay;
    ((*(req)).scan_req).burst_duration = (*(def)).burst_duration;
    ((*(req)).scan_req).n_probes = (*(def)).num_probes;
    ((*(req)).scan_req).adaptive_dwell_time_mode = (*(def)).adaptive_dwell_time_mode;
    ((*(req)).scan_req).scan_flags = (*(def)).scan_flags;
    ((*(req)).scan_req).scan_events = (*(def)).scan_events;
    (((*(req)).scan_req).scan_random).randomize = (*(def)).enable_mac_spoofing;
    return (0 as u32);
}

// source line 589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_register_requester(mut psoc: *mut wlan_objmgr_psoc, mut name: *mut u8, mut event_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) -> u16 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut requesters: *mut scan_requester_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_requester_info);
    let mut requester: u16 = (0 as u16);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_scan_register_requester\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    scan = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_register_requester\0".as_ptr()) as *const u8), (((603 as i32)) as u32));
    if (!(!(scan).is_null())) {
        return (0 as u16);
    }
    requesters = (((&raw mut (*(scan)).requesters)) as *mut scan_requester_info);
    qdf_spin_lock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock), ((b"wlan_scan_register_requester\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((200 as i32)))) { break '__kf_loop_1; }
            if ((((((*(requesters).wrapping_offset((i) as isize))).requester) as i32)) == ((0 as i32))) {
                ((*(requesters).wrapping_offset((i) as isize))).requester = (((((40960 as i32)) | (i))) as u16);
                j = (0 as i32);
                '__kf_loop_2: while ((((((*(name).wrapping_offset((j) as isize))) as i32)) != 0) && (((j) < ((39 as i32))))) {
                    (*((((&raw mut ((*(requesters).wrapping_offset((i) as isize))).module)) as *mut u8)).wrapping_offset((j) as isize)) = (*(name).wrapping_offset((j) as isize));
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __nv };
                }
                (*((((&raw mut ((*(requesters).wrapping_offset((i) as isize))).module)) as *mut u8)).wrapping_offset((j) as isize)) = (0 as u8);
                (((*(requesters).wrapping_offset((i) as isize))).ev_handler).func = event_cb;
                (((*(requesters).wrapping_offset((i) as isize))).ev_handler).arg = arg;
                requester = ((*(requesters).wrapping_offset((i) as isize))).requester;
                break '__kf_loop_1;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((21 as i32)) as u32), ((b"module: %s, event_cb: 0x%pK, arg: 0x%pK, reqid: %d\0".as_ptr()) as *const u8), name, event_cb, arg, ((requester) as i32));
    return requester;
}

// source line 633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_unregister_requester(mut psoc: *mut wlan_objmgr_psoc, mut requester: u16) {
    let mut idx: i32 = 0 as i32;
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut requesters: *mut scan_requester_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_requester_info);
    idx = ((((requester) as i32)) & ((40960 as i32)));
    if ((idx) != ((40960 as i32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: prefix didn't match for requester id %d\0".as_ptr()) as *const u8), ((b"wlan_scan_unregister_requester\0".as_ptr()) as *const u8), ((requester) as i32));
        return;
    }
    idx = ((((requester) as i32)) & ((8191 as i32)));
    if ((idx) >= ((200 as i32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: requester id %d greater than max value\0".as_ptr()) as *const u8), ((b"wlan_scan_unregister_requester\0".as_ptr()) as *const u8), ((requester) as i32));
        return;
    }
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_scan_unregister_requester\0".as_ptr()) as *const u8));
        return;
    }
    scan = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_unregister_requester\0".as_ptr()) as *const u8), (((656 as i32)) as u32));
    if (!(!(scan).is_null())) {
        return;
    }
    requesters = (((&raw mut (*(scan)).requesters)) as *mut scan_requester_info);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"reqid: %d\0".as_ptr()) as *const u8), ((requester) as i32));
    qdf_spin_lock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock), ((b"wlan_scan_unregister_requester\0".as_ptr()) as *const u8));
    ((*(requesters).wrapping_offset((idx) as isize))).requester = (0 as u16);
    (*((((&raw mut ((*(requesters).wrapping_offset((idx) as isize))).module)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (((*(requesters).wrapping_offset((idx) as isize))).ev_handler).func = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>::None);
    (((*(requesters).wrapping_offset((idx) as isize))).ev_handler).arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    qdf_spin_unlock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock));
}

// source line 670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_cfg_skip_6g_and_indoor_freq(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_cfg_skip_6g_and_indoor_freq\0".as_ptr()) as *const u8), (((674 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((*(scan_obj)).scan_def).skip_6g_and_indoor_freq;
}

// source line 681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_get_last_scan_ageout_time(mut psoc: *mut wlan_objmgr_psoc, mut last_scan_ageout_time: *mut u32) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_get_last_scan_ageout_time\0".as_ptr()) as *const u8), (((686 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        (*(last_scan_ageout_time)) = (0 as u32);
        return;
    }
    (*(last_scan_ageout_time)) = ((*(scan_obj)).scan_def).last_scan_ageout_time;
}

// source line 702
unsafe extern "C" fn wlan_scan_get_pno_scan_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_get_pno_scan_support\0".as_ptr()) as *const u8), (((706 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"wlan_scan_get_pno_scan_support\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((*(scan_obj)).pno_cfg).scan_support_enabled;
}

// source line 721
unsafe extern "C" fn wlan_scan_is_connected_scan_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_is_connected_scan_enabled\0".as_ptr()) as *const u8), (((725 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"wlan_scan_is_connected_scan_enabled\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((*(scan_obj)).scan_def).enable_connected_scan;
}

// source line 734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_get_feature_info(mut psoc: *mut wlan_objmgr_psoc, mut scan_feature_set: *mut wlan_scan_features) {
    (*(scan_feature_set)).pno_in_unassoc_state = wlan_scan_get_pno_scan_support(psoc);
    if (*(scan_feature_set)).pno_in_unassoc_state {
        (*(scan_feature_set)).pno_in_assoc_state = wlan_scan_is_connected_scan_enabled(psoc);
    }
}

// source line 757
unsafe extern "C" fn wlan_scan_update_hint_bssid(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut scan_start_request, mut ll_sap_freq: u32) {
    let mut hint_bssid: [hint_bssid; 10] = { let mut __init: [hint_bssid; 10] = core::mem::zeroed();
__init };
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut freq: u32 = 0 as u32;
    if (!((((*(req)).scan_req).num_hint_bssid) != 0)) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(req)).scan_req).num_hint_bssid))) { break '__kf_loop_1; }
            freq = ((((*((((&raw mut ((*(req)).scan_req).hint_bssid)) as *mut hint_bssid)).wrapping_offset((i) as isize))).freq_flags) >> (((16 as i32)) as u32));
            if (!((freq) != 0)) {
                continue '__kf_loop_1;
            }
            if (!(policy_mgr_2_freq_always_on_same_mac(psoc, ll_sap_freq, freq))) {
                qdf_mem_copy((((((&raw mut ((*((((&raw mut (hint_bssid))) as *mut hint_bssid)).wrapping_offset((count) as isize))).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut ((*(req)).scan_req).hint_bssid)) as *mut hint_bssid)).wrapping_offset((i) as isize))).bssid)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
                ((*((((&raw mut (hint_bssid))) as *mut hint_bssid)).wrapping_offset((count) as isize))).freq_flags = ((*((((&raw mut ((*(req)).scan_req).hint_bssid)) as *mut hint_bssid)).wrapping_offset((i) as isize))).freq_flags;
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    qdf_mem_zero((((((&raw mut ((*(req)).scan_req).hint_bssid)) as *mut hint_bssid)) as *mut core::ffi::c_void), (((120u64)) as u32));
    if (count) != 0 {
        qdf_mem_copy((((((&raw mut ((*(req)).scan_req).hint_bssid)) as *mut hint_bssid)) as *mut core::ffi::c_void), (((((&raw mut (hint_bssid))) as *mut hint_bssid)) as *const core::ffi::c_void), (((120u64)) as u32));
    }
    ((*(req)).scan_req).num_hint_bssid = count;
}

// source line 804
unsafe extern "C" fn wlan_scan_update_hint_s_ssid(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut scan_start_request, mut ll_sap_freq: u32) {
    let mut hint_s_ssid: [hint_short_ssid; 10] = { let mut __init: [hint_short_ssid; 10] = core::mem::zeroed();
__init };
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut freq: u32 = 0 as u32;
    if (!((((*(req)).scan_req).num_hint_s_ssid) != 0)) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(req)).scan_req).num_hint_s_ssid))) { break '__kf_loop_1; }
            freq = ((((*((((&raw mut ((*(req)).scan_req).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset((i) as isize))).freq_flags) >> (((16 as i32)) as u32));
            if (!((freq) != 0)) {
                continue '__kf_loop_1;
            }
            if (!(policy_mgr_2_freq_always_on_same_mac(psoc, ll_sap_freq, freq))) {
                qdf_mem_copy((((((&raw mut ((*((((&raw mut (hint_s_ssid))) as *mut hint_short_ssid)).wrapping_offset((count) as isize))).short_ssid)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut ((*(req)).scan_req).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset((i) as isize))).short_ssid)) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32));
                ((*((((&raw mut (hint_s_ssid))) as *mut hint_short_ssid)).wrapping_offset((count) as isize))).freq_flags = ((*((((&raw mut ((*(req)).scan_req).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset((i) as isize))).freq_flags;
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    qdf_mem_zero((((((&raw mut ((*(req)).scan_req).hint_s_ssid)) as *mut hint_short_ssid)) as *mut core::ffi::c_void), (((80u64)) as u32));
    if (count) != 0 {
        qdf_mem_copy((((((&raw mut ((*(req)).scan_req).hint_s_ssid)) as *mut hint_short_ssid)) as *mut core::ffi::c_void), (((((&raw mut (hint_s_ssid))) as *mut hint_short_ssid)) as *const core::ffi::c_void), (((80u64)) as u32));
    }
    ((*(req)).scan_req).num_hint_s_ssid = count;
}

// source line 840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_update_low_latency_profile_chnlist(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request) {
    let mut num_scan_channels: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut freq: u32 = 0 as u32;
    let mut ll_sap_freq: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_scan_update_low_latency_profile_chnlist\0".as_ptr()) as *const u8));
        return;
    }
    ll_sap_freq = policy_mgr_get_ll_ht_sap_freq(psoc);
    if (!((ll_sap_freq) != 0)) {
        return;
    }
    wlan_scan_update_hint_bssid(psoc, req, ll_sap_freq);
    wlan_scan_update_hint_s_ssid(psoc, req, ll_sap_freq);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((((*(req)).scan_req).chan_list).num_chan) as u32)))) { break '__kf_loop_1; }
            freq = ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq;
            if policy_mgr_2_freq_always_on_same_mac(psoc, ll_sap_freq, freq) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(({ let __old = num_scan_channels; let __nv = (__old).wrapping_add(1); num_scan_channels = __nv; __old }) as isize)) = (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize));
        }
    }
    if ((num_scan_channels) < ((((((*(req)).scan_req).chan_list).num_chan) as u32))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"For DBS: only 2.4Ghz chan and for SBS: mutually exclusive ll-sap 5GHz chan allowed, total-chan %d, remaining-chan %d, ll-sap chan %d\0".as_ptr()) as *const u8), (((((*(req)).scan_req).chan_list).num_chan) as i32), num_scan_channels, ll_sap_freq);
    }
    (((*(req)).scan_req).chan_list).num_chan = ((num_scan_channels) as u8);
}

// source line 885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_get_entry_by_mac_addr(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr, mut frame: *mut element_info) -> u32 {
    return scm_scan_get_entry_by_mac_addr(pdev, bssid, frame);
}

// source line 892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_register_mbssid_cb(mut psoc: *mut wlan_objmgr_psoc, mut cb: Option<unsafe extern "C" fn(*mut u8, u32, u8, *mut u8) -> u32>) -> u32 {
    return scm_scan_register_mbssid_cb(psoc, cb);
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_get_entry_by_bssid(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr) -> *mut scan_cache_entry {
    return scm_scan_get_entry_by_bssid(pdev, bssid);
}

// source line 905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_flush_locally_generated_entry(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr) -> bool {
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut status: bool = ((1 as i32)) != 0;
    entry = wlan_scan_get_entry_by_bssid(pdev, bssid);
    if (!(!(entry).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!((scan_cache_entry::__bf_get_is_gen_entry(((entry) as *const scan_cache_entry))) != 0)) {
        status = ((0 as i32)) != 0;
    } else {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Flushing the candidate scan entry\0".as_ptr()) as *const u8), (((&raw mut (*(bssid)).bytes)) as *mut u8));
    }
    util_scan_free_cache_entry(entry);
    return status;
}

// source line 927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_get_mld_addr_by_link_addr(mut pdev: *mut wlan_objmgr_pdev, mut link_addr: *mut qdf_mac_addr, mut mld_mac_addr: *mut qdf_mac_addr) -> u32 {
    return scm_get_mld_addr_by_link_addr(pdev, link_addr, mld_mac_addr);
}

// source line 935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_get_scan_entry_by_mac_freq(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr, mut freq: u16) -> *mut scan_cache_entry {
    return scm_scan_get_scan_entry_by_mac_freq(pdev, bssid, freq);
}

// source line 943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_entry_by_bssid_and_security(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr, mut vdev_id: u8) -> *mut scan_cache_entry {
    return scm_scan_get_entry_by_bssid_and_security(pdev, bssid, vdev_id);
}

// source line 951
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_get_aux_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut aux_scan: bool = wlan_mlme_is_aux_scan_support(psoc);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"aux scan is %s\0".as_ptr()) as *const u8), (if (((aux_scan) as i32)) != 0 { ((b"supported\0".as_ptr()) as *mut u8) } else { ((b"not supported\0".as_ptr()) as *mut u8) }));
    return aux_scan;
}

// source line 965
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_register_cached_scan_ev_handler(mut pdev: *mut wlan_objmgr_pdev) {
    let mut pdev_ev_handler: *mut pdev_scan_ev_handler = wlan_pdev_get_pdev_scan_ev_handlers(pdev);
    if (!(!(pdev_ev_handler).is_null())) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"null pdev_ev_handler\0".as_ptr()) as *const u8));
        return;
    }
    (*(pdev_ev_handler)).cached_scan_ev_handler = Some(scm_scan_cached_scan_report_ev_handler);
}

// source line 979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_deregister_cached_scan_ev_handler(mut pdev: *mut wlan_objmgr_pdev) {
    let mut pdev_ev_handler: *mut pdev_scan_ev_handler = wlan_pdev_get_pdev_scan_ev_handlers(pdev);
    if (!(!(pdev_ev_handler).is_null())) {
        return;
    }
    if ((*(pdev_ev_handler)).cached_scan_ev_handler).is_some() {
        (*(pdev_ev_handler)).cached_scan_ev_handler = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>::None);
    }
}

// source line 992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_scan_set_obss_scan_enable(mut vdev: *mut wlan_objmgr_vdev) {
    scm_set_obss_scan_enable(vdev);
}

