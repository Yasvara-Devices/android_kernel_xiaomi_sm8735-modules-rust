// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_manager
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_manager.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static scan_probe_time_dwell_time_map: [probe_time_dwell_time; 11] = unsafe { { let mut __init: [probe_time_dwell_time; 11] = core::mem::zeroed();
__init[0].dwell_time = (((28 as i32)) as u8);
__init[0].probe_time = (((11 as i32)) as u8);
__init[1].dwell_time = (((28 as i32)) as u8);
__init[1].probe_time = (((20 as i32)) as u8);
__init[2].dwell_time = (((28 as i32)) as u8);
__init[2].probe_time = (((20 as i32)) as u8);
__init[3].dwell_time = (((28 as i32)) as u8);
__init[3].probe_time = (((20 as i32)) as u8);
__init[4].dwell_time = (((28 as i32)) as u8);
__init[4].probe_time = (((20 as i32)) as u8);
__init[5].dwell_time = (((28 as i32)) as u8);
__init[5].probe_time = (((20 as i32)) as u8);
__init[6].dwell_time = (((28 as i32)) as u8);
__init[6].probe_time = (((20 as i32)) as u8);
__init[7].dwell_time = (((28 as i32)) as u8);
__init[7].probe_time = (((11 as i32)) as u8);
__init[8].dwell_time = (((28 as i32)) as u8);
__init[8].probe_time = (((11 as i32)) as u8);
__init[9].dwell_time = (((28 as i32)) as u8);
__init[9].probe_time = (((11 as i32)) as u8);
__init[10].dwell_time = (((28 as i32)) as u8);
__init[10].probe_time = (((8 as i32)) as u8);
__init } };
}
use __globals::scan_probe_time_dwell_time_map;

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_free_scan_request_mem(mut req: *mut scan_start_request) -> u32 {
    let mut ie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(req).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null request\0".as_ptr()) as *const u8), ((b"scm_scan_free_scan_request_mem\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    ie = (((((*(req)).scan_req).extraie).ptr) as *mut core::ffi::c_void);
    if !(ie).is_null() {
        (((*(req)).scan_req).extraie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (((*(req)).scan_req).extraie).len = (0 as u32);
        __qdf_mem_free(ie);
    }
    ie = (((((*(req)).scan_req).htcap).ptr) as *mut core::ffi::c_void);
    if !(ie).is_null() {
        (((*(req)).scan_req).htcap).len = (0 as u32);
        (((*(req)).scan_req).htcap).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        __qdf_mem_free(ie);
    }
    ie = (((((*(req)).scan_req).vhtcap).ptr) as *mut core::ffi::c_void);
    if !(ie).is_null() {
        (((*(req)).scan_req).vhtcap).len = (0 as u32);
        (((*(req)).scan_req).vhtcap).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        __qdf_mem_free(ie);
    }
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 81
unsafe extern "C" fn scm_scan_get_pdev_global_event_handlers(mut listeners: *mut scan_event_listeners, mut pdev_ev_handler: *mut pdev_scan_ev_handler) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut cb_handlers: *mut cb_handler = (((((((&raw mut (*(pdev_ev_handler)).cb_handlers)) as *mut cb_handler)).wrapping_offset(((0 as i32)) as isize))) as *mut cb_handler);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = cb_handlers; let __nv = (__old).wrapping_offset(1); cb_handlers = __nv; __old } }; }
            if !(((i) < ((((100 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((*(cb_handlers)).func).is_some()) && ((((*(listeners)).count) < ((((101 as i32)) as u32))))) {
                ((*((((&raw mut (*(listeners)).cb)) as *mut cb_handler)).wrapping_offset(((*(listeners)).count) as isize))).func = (*(cb_handlers)).func;
                ((*((((&raw mut (*(listeners)).cb)) as *mut cb_handler)).wrapping_offset(((*(listeners)).count) as isize))).arg = (*(cb_handlers)).arg;
                { let __lp = ((&raw mut (*(listeners)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    return (0 as u32);
}

// source line 102
unsafe extern "C" fn scm_scan_get_requester_event_handler(mut listeners: *mut scan_event_listeners, mut requesters: *mut scan_requester_info, mut requester_id: u16) -> u32 {
    let mut idx: u32 = 0 as u32;
    let mut ev_handler: *mut cb_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_handler);
    idx = ((((((requester_id) as i32)) & ((40960 as i32)))) as u32);
    if ((idx) != ((((40960 as i32)) as u32))) {
        return (0 as u32);
    }
    idx = ((((((requester_id) as i32)) & ((8191 as i32)))) as u32);
    if ((idx) < ((((200 as i32)) as u32))) {
        ev_handler = (((&raw mut ((*(requesters).wrapping_offset((idx) as isize))).ev_handler)) as *mut cb_handler);
        if ((*(ev_handler)).func).is_some() {
            if (((*(listeners)).count) < ((((101 as i32)) as u32))) {
                ((*((((&raw mut (*(listeners)).cb)) as *mut cb_handler)).wrapping_offset(((*(listeners)).count) as isize))).func = (*(ev_handler)).func;
                ((*((((&raw mut (*(listeners)).cb)) as *mut cb_handler)).wrapping_offset(((*(listeners)).count) as isize))).arg = (*(ev_handler)).arg;
                { let __lp = ((&raw mut (*(listeners)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        return (0 as u32);
    } else {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid requester id\0".as_ptr()) as *const u8), ((b"scm_scan_get_requester_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    0 as u32
}

// source line 133
unsafe extern "C" fn scm_scan_post_event(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event) {
    let mut i: u32 = (0 as u32);
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut pdev_ev_handler: *mut pdev_scan_ev_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_scan_ev_handler);
    let mut cb_handlers: *mut cb_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_handler);
    let mut requesters: *mut scan_requester_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_requester_info);
    let mut listeners: *mut scan_event_listeners = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_event_listeners);
    if (((!(!(vdev).is_null()))) || ((!(!(event).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: 0x%pK, event: 0x%pK\0".as_ptr()) as *const u8), ((b"scm_scan_post_event\0".as_ptr()) as *const u8), vdev, event);
        return;
    }
    if (!(((*(event)).requester) != 0)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid requester id\0".as_ptr()) as *const u8), ((b"scm_scan_post_event\0".as_ptr()) as *const u8));
        {
            {
            }
        }
    }
    scan = wlan_vdev_get_scan_obj(vdev);
    pdev_ev_handler = wlan_vdev_get_pdev_scan_ev_handlers(vdev);
    if (!(!(pdev_ev_handler).is_null())) {
        return;
    }
    cb_handlers = (((((((&raw mut (*(pdev_ev_handler)).cb_handlers)) as *mut cb_handler)).wrapping_offset(((0 as i32)) as isize))) as *mut cb_handler);
    requesters = (((&raw mut (*(scan)).requesters)) as *mut scan_requester_info);
    listeners = ((qdf_mem_malloc_atomic_fl((1624u64), ((b"scm_scan_post_event\0".as_ptr()) as *const u8), (((158 as i32)) as u32))) as *mut scan_event_listeners);
    if (!(!(listeners).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: couldn't allocate listeners list\0".as_ptr()) as *const u8), ((b"scm_scan_post_event\0".as_ptr()) as *const u8));
        return;
    }
    (*(listeners)).count = (0 as u32);
    qdf_spin_lock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock), ((b"scm_scan_post_event\0".as_ptr()) as *const u8));
    scm_scan_get_pdev_global_event_handlers(listeners, pdev_ev_handler);
    scm_scan_get_requester_event_handler(listeners, requesters, (((*(event)).requester) as u16));
    qdf_spin_unlock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock));
    scm_listener_duration_init(scan);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(listeners)).count))) { break '__kf_loop_1; }
            scm_listener_cb_exe_dur_start(scan, ((i) as u8));
            ((((*((((&raw mut (*(listeners)).cb)) as *mut cb_handler)).wrapping_offset((i) as isize))).func).unwrap_unchecked())(vdev, event, ((*((((&raw mut (*(listeners)).cb)) as *mut cb_handler)).wrapping_offset((i) as isize))).arg);
            scm_listener_cb_exe_dur_end(scan, ((i) as u8));
        }
    }
    __qdf_mem_free(((listeners) as *mut core::ffi::c_void));
}

// source line 195
unsafe extern "C" fn scm_release_serialization_command(mut vdev: *mut wlan_objmgr_vdev, mut scan_id: u32) -> u32 {
    let mut cmd: wlan_serialization_queued_cmd_info = { let mut __init: wlan_serialization_queued_cmd_info = core::mem::zeroed();
__init.requestor = (0 as u32);
__init };
    (cmd).requestor = (((3 as i32)) as u32);
    (cmd).cmd_type = (0 as u32);
    (cmd).cmd_id = scan_id;
    (cmd).req_type = (0 as u32);
    (cmd).vdev = vdev;
    (cmd).queue_type = (((1 as i32)) as u8);
    wlan_serialization_remove_cmd((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
    return (0 as u32);
}

// source line 214
unsafe extern "C" fn scm_post_internal_scan_complete_event(mut req: *mut scan_start_request, mut reason: u32) -> u32 {
    let mut event: scan_event = { let mut __init: scan_event = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    (event).r#type = (((1 as i32)) as u32);
    (event).reason = reason;
    (event).chan_freq = (0 as u32);
    (event).vdev_id = ((*(req)).scan_req).vdev_id;
    (event).requester = ((*(req)).scan_req).scan_req_id;
    (event).scan_id = ((*(req)).scan_req).scan_id;
    (event).scan_start_req = req;
    scm_scan_post_event((*(req)).vdev, (((&raw mut (event))) as *mut scan_event));
    return (0 as u32);
}

// source line 235
#[inline(always)]
unsafe extern "C" fn scm_scan_get_pdev_priv_info(mut pdev_id: u8, mut scan_obj: *mut wlan_scan_obj) -> *mut pdev_scan_info {
    return (((((((&raw mut (*(scan_obj)).pdev_info)) as *mut pdev_scan_info)).wrapping_offset((pdev_id) as isize))) as *mut pdev_scan_info);
}

// source line 241
unsafe extern "C" fn scm_update_last_scan_time(mut req: *mut scan_start_request) -> u32 {
    let mut pdev_id: u8 = 0 as u8;
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut pdev_scan_info: *mut pdev_scan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_scan_info);
    scan_obj = wlan_vdev_get_scan_obj((*(req)).vdev);
    pdev_id = wlan_scan_vdev_get_pdev_id((*(req)).vdev);
    pdev_scan_info = scm_scan_get_pdev_priv_info(pdev_id, scan_obj);
    (*(pdev_scan_info)).last_scan_time = qdf_system_ticks();
    return (0 as u32);
}

// source line 257
unsafe extern "C" fn scm_activate_scan_request(mut req: *mut scan_start_request) -> u32 {
    let mut status: u32 = tgt_scan_start(req);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_scan_start failed, status: %d\0".as_ptr()) as *const u8), ((b"scm_activate_scan_request\0".as_ptr()) as *const u8), status);
        scm_post_internal_scan_complete_event(req, (((2 as i32)) as u32));
        return status;
    }
    status = scm_update_last_scan_time(req);
    return status;
}

// source line 279
unsafe extern "C" fn scm_cancel_scan_request(mut req: *mut scan_start_request) -> u32 {
    let mut cancel_req: scan_cancel_request = { let mut __init: scan_cancel_request = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut status: u32 = 0 as u32;
    (cancel_req).vdev = (*(req)).vdev;
    ((cancel_req).cancel_req).scan_id = ((*(req)).scan_req).scan_id;
    ((cancel_req).cancel_req).requester = ((*(req)).scan_req).scan_req_id;
    ((cancel_req).cancel_req).req_type = (((1 as i32)) as u32);
    ((cancel_req).cancel_req).vdev_id = ((*(req)).scan_req).vdev_id;
    status = tgt_scan_cancel((((&raw mut (cancel_req))) as *mut scan_cancel_request));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_scan_cancel failed: status: %d, scanid: %d\0".as_ptr()) as *const u8), ((b"scm_cancel_scan_request\0".as_ptr()) as *const u8), status, ((*(req)).scan_req).scan_id);
    }
    scm_post_internal_scan_complete_event(req, (((2 as i32)) as u32));
    return status;
}

// source line 301
unsafe extern "C" fn scm_scan_serialize_callback(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut req: *mut scan_start_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
    let mut status: u32 = 0 as u32;
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd is NULL, reason: %d\0".as_ptr()) as *const u8), ((b"scm_scan_serialize_callback\0".as_ptr()) as *const u8), reason);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    if (!(!((*(cmd)).umac_cmd).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd->umac_cmd is NULL , reason: %d\0".as_ptr()) as *const u8), ((b"scm_scan_serialize_callback\0".as_ptr()) as *const u8), reason);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    req = (((*(cmd)).umac_cmd) as *mut scan_start_request);
    if (!(!((*(req)).vdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev. req:0x%pK, reason:%d\n\0".as_ptr()) as *const u8), ((b"scm_scan_serialize_callback\0".as_ptr()) as *const u8), req, reason);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    qdf_mtrace((((76 as i32)) as u32), (((21 as i32)) as u32), ((reason) as u16), ((((*(req)).scan_req).vdev_id) as u8), ((*(req)).scan_req).scan_id);
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            status = scm_activate_scan_request(req);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = scm_post_internal_scan_complete_event(req, (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = scm_cancel_scan_request(req);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(cmd)).umac_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            wlan_objmgr_vdev_release_ref((*(req)).vdev, (((12 as i32)) as u32));
            status = scm_scan_free_scan_request_mem(req);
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

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_is_scan_allowed(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut scan_psoc_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut scan_vdev_obj: *mut scan_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_vdev_obj);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"scm_is_scan_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    scan_psoc_obj = wlan_vdev_get_scan_obj(vdev);
    if (!(!(scan_psoc_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't find scan psoc object\0".as_ptr()) as *const u8), ((b"scm_is_scan_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((*(scan_psoc_obj)).scan_disabled) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan disabled %x, for psoc\0".as_ptr()) as *const u8), ((b"scm_is_scan_allowed\0".as_ptr()) as *const u8), (*(scan_psoc_obj)).scan_disabled);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't find scan vdev object\0".as_ptr()) as *const u8), ((b"scm_is_scan_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((*(scan_vdev_obj)).scan_disabled) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan disabled %x on vdev_id:%d\0".as_ptr()) as *const u8), ((b"scm_is_scan_allowed\0".as_ptr()) as *const u8), (*(scan_vdev_obj)).scan_disabled, ((wlan_vdev_get_id(vdev)) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 428
unsafe extern "C" fn scm_update_dbs_scan_ctrl_ext_flag(mut req: *mut scan_start_request) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_dbs_policy: u32 = 0 as u32;
    let mut ndi_present: bool = false;
    '__lbl_end: {
        scan_dbs_policy = (0 as u32);
        psoc = wlan_vdev_get_psoc((*(req)).vdev);
        if (!(policy_mgr_is_dbs_scan_allowed(psoc))) {
            scan_dbs_policy = (((1 as i32)) as u32);
            break '__lbl_end;
        }
        if (!(wlan_scan_cfg_honour_nl_scan_policy_flags(psoc))) {
            __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"nl scan policy flags not honoured, goto end\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        ndi_present = (policy_mgr_mode_specific_connection_count(psoc, (((4 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
        if (((((ndi_present) as i32)) != 0) || ((((policy_mgr_is_hw_dbs_2x2_capable(psoc)) as i32)) != 0)) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"NDP present or HW 2x2 capable, go for DBS scan\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (scan_req_params::__bf_get_scan_policy_high_accuracy((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0 {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"high accuracy scan received, going for non-dbs scan\0".as_ptr()) as *const u8));
            scan_dbs_policy = (((1 as i32)) as u32);
            break '__lbl_end;
        }
        if (((((scan_req_params::__bf_get_scan_policy_low_power((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) as i32)) != 0) || ((((scan_req_params::__bf_get_scan_policy_low_span((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) as i32)) != 0)) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"low power/span scan received, going for dbs scan\0".as_ptr()) as *const u8));
            scan_dbs_policy = (((2 as i32)) as u32);
            break '__lbl_end;
        }
    } // label: end
    { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | (((scan_dbs_policy) & ((((3 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 483
unsafe extern "C" fn scm_update_passive_dwell_time(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    if (((((((policy_mgr_is_sta_connected_2g(psoc)) as i32)) != 0) && ((!(policy_mgr_is_hw_dbs_capable(psoc)))))) && ((((ucfg_scan_get_bt_activity(psoc)) as i32)) != 0)) {
        ((*(req)).scan_req).dwell_time_passive = (((28 as i32)) as u32);
    }
}

// source line 523
#[inline(always)]
unsafe extern "C" fn scm_scan_get_burst_duration(mut max_ch_time: i32, mut miracast_enabled: bool) -> i32 {
    let mut burst_duration: i32 = (0 as i32);
    if miracast_enabled {
        if ((max_ch_time) <= ((40 as i32))) {
            burst_duration = max_ch_time;
        } else {
            burst_duration = (40 as i32);
        }
    } else {
        burst_duration = (((6 as i32)).wrapping_mul(max_ch_time));
        if ((burst_duration) > ((240 as i32))) {
            let mut channels: u8 = (({ let __a: i32 = (240 as i32); let __b: i32 = max_ch_time; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            if (channels) != 0 {
                burst_duration = ((((channels) as i32)).wrapping_mul(max_ch_time));
            } else {
                burst_duration = (240 as i32);
            }
        }
    }
    return burst_duration;
}

// source line 572
unsafe extern "C" fn scm_req_update_concurrency_params(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request, mut scan_obj: *mut wlan_scan_obj) {
    let mut ap_present: bool = false;
    let mut go_present: bool = false;
    let mut sta_active: bool = false;
    let mut p2p_cli_present: bool = false;
    let mut ndi_present: bool = false;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut sap_peer_count: u16 = (0 as u16);
    let mut go_peer_count: u16 = (0 as u16);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut dwell_active_2g_frm_req: u32 = 0 as u32;
    psoc = wlan_vdev_get_psoc(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (((!(!(psoc).is_null()))) || ((!(!(pdev).is_null())))) {
        return;
    }
    ap_present = (policy_mgr_mode_specific_connection_count(psoc, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
    go_present = (policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
    p2p_cli_present = (policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
    sta_active = (policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
    ndi_present = (policy_mgr_mode_specific_connection_count(psoc, (((4 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
    if ap_present {
        sap_peer_count = wlan_util_get_peer_count_for_mode(pdev, (((1 as i32)) as u32));
    }
    if go_present {
        go_peer_count = wlan_util_get_peer_count_for_mode(pdev, (((3 as i32)) as u32));
    }
    if (!((scan_req_params::__bf_get_scan_f_passive((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0)) {
        scm_update_passive_dwell_time(vdev, req);
    }
    dwell_active_2g_frm_req = ((*(req)).scan_req).dwell_time_active_2g;
    if (policy_mgr_get_connection_count(psoc)) != 0 {
        if (!((scan_req_params::__bf_get_scan_f_passive((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0)) {
            ((*(req)).scan_req).dwell_time_active = ((*(scan_obj)).scan_def).conc_active_dwell;
            ((*(req)).scan_req).dwell_time_active_2g = ((*(scan_obj)).scan_def).conc_active_dwell;
        }
        if (!((scan_req_params::__bf_get_scan_f_pause_home_channel((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0)) {
            ((*(req)).scan_req).dwell_time_passive = ((*(scan_obj)).scan_def).conc_passive_dwell;
        }
        ((*(req)).scan_req).max_rest_time = ((*(scan_obj)).scan_def).conc_max_rest_time;
        ((*(req)).scan_req).min_rest_time = ((*(scan_obj)).scan_def).conc_min_rest_time;
        ((*(req)).scan_req).idle_time = ((*(scan_obj)).scan_def).conc_idle_time;
    }
    if ((wlan_vdev_is_up((*(req)).vdev)) != ((0 as u32))) {
        ((*(req)).scan_req).adaptive_dwell_time_mode = ((*(scan_obj)).scan_def).adaptive_dwell_time_mode_nc;
    }
    if (((((((ap_present) as i32)) != 0) && ((((sap_peer_count) as i32)) != 0))) || ((((((go_present) as i32)) != 0) && ((((go_peer_count) as i32)) != 0)))) {
        if (((((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0) && ((((policy_mgr_is_sap_go_on_2g(psoc)) as i32)) != 0))) || ((!(policy_mgr_is_hw_dbs_capable(psoc))))) {
            if ap_present {
                ((*(req)).scan_req).dwell_time_active_2g = (if ((((*(req)).scan_req).dwell_time_active) < ((((28 as i32)) as u32))) { ((*(req)).scan_req).dwell_time_active } else { (((28 as i32)) as u32) });
            } else {
                ((*(req)).scan_req).dwell_time_active_2g = (0 as u32);
            }
        }
        ((*(req)).scan_req).min_rest_time = ((*(req)).scan_req).max_rest_time;
    }
    if policy_mgr_current_concurrency_is_mcc(psoc) {
        ((*(req)).scan_req).min_rest_time = ((*(scan_obj)).scan_def).conc_max_rest_time;
    }
    if ((((*(vdev)).vdev_mlme).vdev_opmode) == ((((1 as i32)) as u32))) {
        ((*(req)).scan_req).dwell_time_active_2g = (((40 as i32)) as u32);
    }
    if ((((*(req)).scan_req).scan_type) == ((0 as u32))) {
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                if (((((((ap_present) as i32)) != 0) && ((((go_present) as i32)) != 0))) && ((((sta_active) as i32)) != 0)) {
                    if ((((*(req)).scan_req).dwell_time_active) <= ((((25 as i32)) as u32))) {
                        ((*(req)).scan_req).burst_duration = ((*(req)).scan_req).dwell_time_active;
                    } else {
                        ((*(req)).scan_req).burst_duration = (((25 as i32)) as u32);
                    }
                    break '__kf_loop_1;
                }
                if ((((((*(scan_obj)).miracast_enabled) as i32)) != 0) && ((((policy_mgr_is_mcc_in_24G(psoc)) as i32)) != 0)) {
                    ((*(req)).scan_req).max_rest_time = ((*(scan_obj)).scan_def).sta_miracast_mcc_rest_time;
                }
                if go_present {
                    if (((*(scan_obj)).scan_def).go_scan_burst_duration) != 0 {
                        ((*(req)).scan_req).burst_duration = ((((*(scan_obj)).scan_def).go_scan_burst_duration) as u32);
                    } else {
                        ((*(req)).scan_req).burst_duration = ((scm_scan_get_burst_duration(((((*(req)).scan_req).dwell_time_active) as i32), (*(scan_obj)).miracast_enabled)) as u32);
                    }
                    break '__kf_loop_1;
                }
                if (((((sta_active) as i32)) != 0) || ((((p2p_cli_present) as i32)) != 0)) {
                    if (((*(scan_obj)).scan_def).sta_scan_burst_duration) != 0 {
                        ((*(req)).scan_req).burst_duration = ((((*(scan_obj)).scan_def).sta_scan_burst_duration) as u32);
                    }
                    break '__kf_loop_1;
                }
                if (((((go_present) as i32)) != 0) && ((((sta_active) as i32)) != 0)) {
                    ((*(req)).scan_req).burst_duration = ((*(req)).scan_req).dwell_time_active;
                    break '__kf_loop_1;
                }
                if (((((ndi_present) as i32)) != 0) || ((((((p2p_cli_present) as i32)) != 0) && ((((sta_active) as i32)) != 0)))) {
                    ((*(req)).scan_req).burst_duration = (0 as u32);
                    break '__kf_loop_1;
                }
            }
            if !(((0 as i32)) != 0) { break '__kf_loop_1; }
        }
        if ap_present {
            let mut ssid_num: u8 = ((((((*(req)).scan_req).num_ssids).wrapping_mul(((*(req)).scan_req).num_bssid))) as u8);
            ((*(req)).scan_req).repeat_probe_time = ((((*((((&raw const (scan_probe_time_dwell_time_map))) as *const probe_time_dwell_time)).wrapping_offset(((if ((((ssid_num) as i32)) < ((10 as i32))) { ((ssid_num) as i32) } else { (10 as i32) })) as isize))).probe_time) as u32);
            ((*(req)).scan_req).n_probes = (if ((((*(req)).scan_req).repeat_probe_time) > ((0 as u32))) { { let __a: u32 = ((*(req)).scan_req).dwell_time_active; let __b: u32 = ((*(req)).scan_req).repeat_probe_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (0 as u32) });
        }
    }
    if ap_present {
        let mut ap_chan_freq: u16 = 0 as u16;
        let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
        ap_chan_freq = ((policy_mgr_get_channel(psoc, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u16);
        if (sap_peer_count) != 0 {
            if (((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0) && ((((((wlan_reg_is_5ghz_ch_freq(((ap_chan_freq) as u32))) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq(ap_chan_freq)) as i32)) != 0)))) {
                ((*(req)).scan_req).dwell_time_active = (if ((((*(req)).scan_req).dwell_time_active) < ((((28 as i32)) as u32))) { ((*(req)).scan_req).dwell_time_active } else { (((28 as i32)) as u32) });
            }
            if (((!(policy_mgr_is_hw_dbs_capable(psoc)))) || ((((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((ap_chan_freq) as u32))) as i32)) != 0)))) {
                ((*(req)).scan_req).dwell_time_passive = ((*(req)).scan_req).dwell_time_active;
            }
        }
        if (((*(scan_obj)).scan_def).ap_scan_burst_duration) != 0 {
            ((*(req)).scan_req).burst_duration = ((((*(scan_obj)).scan_def).ap_scan_burst_duration) as u32);
        } else {
            ((*(req)).scan_req).burst_duration = (0 as u32);
            if wlan_reg_is_dfs_for_freq(pdev, ((ap_chan_freq) as u32)) {
                ((*(req)).scan_req).burst_duration = (((((3 as i32)) as u32)).wrapping_mul(((*(req)).scan_req).dwell_time_active));
            }
        }
    }
    if ndi_present {
        ((*(req)).scan_req).dwell_time_active = (((60 as i32)) as u32);
        ((*(req)).scan_req).dwell_time_active_2g = (if ((dwell_active_2g_frm_req) < ((((60 as i32)) as u32))) { dwell_active_2g_frm_req } else { (((60 as i32)) as u32) });
        __qdf_trace_noop((((21 as i32)) as u32), ((b"NDP active modify dwell time 2ghz %d\0".as_ptr()) as *const u8), ((*(req)).scan_req).dwell_time_active_2g);
    }
    if sta_active {
        ((*(req)).scan_req).dwell_time_active_6g = ((*(scan_obj)).scan_def).active_dwell_time_6g_conc;
        if (!((scan_req_params::__bf_get_scan_f_pause_home_channel((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0)) {
            ((*(req)).scan_req).dwell_time_passive_6g = ((*(scan_obj)).scan_def).passive_dwell_time_6g_conc;
        }
    }
}

// source line 827
#[inline(always)]
unsafe extern "C" fn scm_update_5ghz_6ghz_chlist(mut req: *mut scan_start_request, mut intf_freq: u32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut i: u32 = 0 as u32;
    let mut num_scan_channels: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev((*(req)).vdev);
    if (!(!(pdev).is_null())) {
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    num_scan_channels = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((((*(req)).scan_req).chan_list).num_chan) as u32)))) { break '__kf_loop_1; }
            if (!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq))) {
                if (((!((intf_freq) != 0))) || ((((policy_mgr_2_freq_always_on_same_mac(psoc, intf_freq, ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                    continue '__kf_loop_1;
                }
            }
            (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(({ let __old = num_scan_channels; let __nv = (__old).wrapping_add(1); num_scan_channels = __nv; __old }) as isize)) = (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize));
        }
    }
    if ((num_scan_channels) < ((((((*(req)).scan_req).chan_list).num_chan) as u32))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"5g chan skipped (%d, %d)\0".as_ptr()) as *const u8), (((((*(req)).scan_req).chan_list).num_chan) as i32), num_scan_channels);
    }
    (((*(req)).scan_req).chan_list).num_chan = ((num_scan_channels) as u8);
}

// source line 867
#[inline(always)]
unsafe extern "C" fn scm_update_24g_chlist(mut req: *mut scan_start_request) {
    let mut i: u32 = 0 as u32;
    let mut num_scan_channels: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((((*(req)).scan_req).chan_list).num_chan) as u32)))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(({ let __old = num_scan_channels; let __nv = (__old).wrapping_add(1); num_scan_channels = __nv; __old }) as isize)) = (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize));
        }
    }
    if ((num_scan_channels) < ((((((*(req)).scan_req).chan_list).num_chan) as u32))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"2g chan skipped (%d, %d)\0".as_ptr()) as *const u8), (((((*(req)).scan_req).chan_list).num_chan) as i32), num_scan_channels);
    }
    (((*(req)).scan_req).chan_list).num_chan = ((num_scan_channels) as u8);
}

// source line 895
unsafe extern "C" fn scm_filter_6g_and_indoor_freq(mut pdev: *mut wlan_objmgr_pdev, mut req: *mut scan_start_request) {
    let mut i: u32 = 0 as u32;
    let mut num_scan_channels: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    num_scan_channels = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((((*(req)).scan_req).chan_list).num_chan) as u32)))) { break '__kf_loop_1; }
            freq = ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq;
            if wlan_reg_is_6ghz_chan_freq(((freq) as u16)) {
                continue '__kf_loop_1;
            }
            if wlan_reg_is_freq_indoor(pdev, freq) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(({ let __old = num_scan_channels; let __nv = (__old).wrapping_add(1); num_scan_channels = __nv; __old }) as isize)) = (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize));
        }
    }
    if ((num_scan_channels) < ((((((*(req)).scan_req).chan_list).num_chan) as u32))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"6g and indoor channel chan skipped (%d, %d)\0".as_ptr()) as *const u8), (((((*(req)).scan_req).chan_list).num_chan) as i32), num_scan_channels);
    }
    (((*(req)).scan_req).chan_list).num_chan = ((num_scan_channels) as u8);
}

// source line 930
#[inline(always)]
unsafe extern "C" fn scm_scan_chlist_concurrency_modify(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut trim: u16 = 0 as u16;
    let mut dfs_ap_freq: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    scan_obj = wlan_vdev_get_scan_obj((*(req)).vdev);
    if (!(!(scan_obj).is_null())) {
        return;
    }
    if (((!(((wlan_vdev_mlme_get_opmode((*(req)).vdev)) == ((0 as u32)))))) && ((!(((wlan_vdev_mlme_get_opmode((*(req)).vdev)) == ((((2 as i32)) as u32))))))) {
        return;
    }
    if policy_mgr_scan_trim_5g_chnls_for_dfs_ap(psoc, (((&raw mut (dfs_ap_freq))) as *mut u32)) {
        scm_update_5ghz_6ghz_chlist(req, dfs_ap_freq);
    }
    if ((*(scan_obj)).scan_def).conc_chlist_trim {
        trim = policy_mgr_scan_trim_chnls_for_connected_ap(pdev);
        if (((((trim) as i32)) & ((1 as i32)))) != 0 {
            scm_update_5ghz_6ghz_chlist(req, (0 as u32));
        }
        if (((((trim) as i32)) & ((2 as i32)))) != 0 {
            scm_update_24g_chlist(req);
        }
    }
    if (((((((((((*(scan_obj)).scan_def).skip_6g_and_indoor_freq) as i32)) != 0) && ((!(policy_mgr_is_hw_dbs_capable(psoc)))))) && (((wlan_vdev_mlme_get_opmode((*(req)).vdev)) == ((0 as u32)))))) && ((policy_mgr_mode_specific_connection_count(psoc, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)) {
        scm_filter_6g_and_indoor_freq(pdev, req);
    }
}

// source line 1006
unsafe extern "C" fn scm_update_channel_list(mut req: *mut scan_start_request, mut scan_obj: *mut wlan_scan_obj) {
    let mut i: u8 = 0 as u8;
    let mut num_scan_channels: u8 = (0 as u8);
    let mut scan_vdev_obj: *mut scan_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_vdev_obj);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut first_scan_done: bool = ((1 as i32)) != 0;
    let mut p2p_search: bool = ((0 as i32)) != 0;
    let mut skip_dfs_ch: bool = ((1 as i32)) != 0;
    let mut first_freq: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev((*(req)).vdev);
    scan_vdev_obj = wlan_get_vdev_scan_obj((*(req)).vdev);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj\0".as_ptr()) as *const u8), ((b"scm_update_channel_list\0".as_ptr()) as *const u8));
        return;
    }
    if (!((*(scan_vdev_obj)).first_scan_done)) {
        first_scan_done = ((0 as i32)) != 0;
        (*(scan_vdev_obj)).first_scan_done = ((1 as i32)) != 0;
    }
    if ((((*(req)).scan_req).scan_type) == ((((1 as i32)) as u32))) {
        p2p_search = ((1 as i32)) != 0;
    }
    first_freq = ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))).freq;
    if (((((((((*(req)).scan_req).chan_list).num_chan) as i32)) == ((1 as i32)))) && ((!(utils_dfs_is_freq_in_nol(pdev, first_freq))))) {
        if (((((((wlan_reg_is_6ghz_chan_freq(((first_freq) as u16))) as i32)) != 0) && ((((wlan_reg_is_6ghz_band_set(pdev)) as i32)) != 0))) && (((((((*(req)).scan_req).scan_type) == ((((4 as i32)) as u32)))) || (((((*(req)).scan_req).scan_type) == ((0 as u32))))))) {
            scm_add_rnr_info(pdev, req);
        }
        return;
    }
    if (((((!(((wlan_vdev_mlme_get_opmode((*(req)).vdev)) == ((0 as u32)))))) && ((!(((wlan_vdev_mlme_get_opmode((*(req)).vdev)) == ((((2 as i32)) as u32)))))))) && ((!(p2p_search)))) {
        skip_dfs_ch = ((0 as i32)) != 0;
    }
    if (((((((((((*(scan_obj)).scan_def).allow_dfs_chan_in_scan) as i32)) != 0) && ((((((((*(scan_obj)).scan_def).allow_dfs_chan_in_first_scan) as i32)) != 0) || ((((first_scan_done) as i32)) != 0))))) && ((!((((((((*(scan_obj)).scan_def).skip_dfs_chan_in_p2p_search) as i32)) != 0) && ((((p2p_search) as i32)) != 0))))))) && ((!((*(scan_obj)).miracast_enabled)))) {
        skip_dfs_ch = ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((((*(req)).scan_req).chan_list).num_chan) as i32)))) { break '__kf_loop_1; }
            let mut freq: u32 = ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq;
            if (((((wlan_reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_band_set(pdev))))) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Skip 6 GHz freq = %d\0".as_ptr()) as *const u8), freq);
                continue '__kf_loop_1;
            }
            if (((((skip_dfs_ch) as i32)) != 0) && ((((wlan_reg_chan_has_dfs_attribute_for_freq(pdev, freq)) as i32)) != 0)) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Skip DFS freq %d\0".as_ptr()) as *const u8), freq);
                continue '__kf_loop_1;
            }
            if utils_dfs_is_freq_in_nol(pdev, freq) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Skip NOL freq %d\0".as_ptr()) as *const u8), freq);
                continue '__kf_loop_1;
            }
            (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(({ let __old = num_scan_channels; let __nv = (__old).wrapping_add(1); num_scan_channels = __nv; __old }) as isize)) = (*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((i) as isize));
        }
    }
    (((*(req)).scan_req).chan_list).num_chan = num_scan_channels;
    if (!((scan_req_params::__bf_get_scan_f_skip_6ghz((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0)) {
        scm_update_6ghz_channel_list(req, scan_obj);
    }
    scm_scan_chlist_concurrency_modify((*(req)).vdev, req);
}

// source line 1108
unsafe extern "C" fn scm_req_update_dwell_time_as_per_scan_mode(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (((((scan_req_params::__bf_get_scan_policy_low_span((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) as i32)) != 0) && ((((wlan_scan_cfg_honour_nl_scan_policy_flags(psoc)) as i32)) != 0)) {
        ((*(req)).scan_req).adaptive_dwell_time_mode = (((4 as i32)) as u32);
        ((*(req)).scan_req).dwell_time_active = (if ((((*(req)).scan_req).dwell_time_active) < ((((40 as i32)) as u32))) { ((*(req)).scan_req).dwell_time_active } else { (((40 as i32)) as u32) });
        ((*(req)).scan_req).dwell_time_active_2g = (if ((((*(req)).scan_req).dwell_time_active_2g) < ((((40 as i32)) as u32))) { ((*(req)).scan_req).dwell_time_active_2g } else { (((40 as i32)) as u32) });
        ((*(req)).scan_req).dwell_time_passive = (if ((((*(req)).scan_req).dwell_time_passive) < ((((110 as i32)) as u32))) { ((*(req)).scan_req).dwell_time_passive } else { (((110 as i32)) as u32) });
    }
}

// source line 1142
unsafe extern "C" fn scm_update_aux_scan_ctrl_ext_flag(mut req: *mut scan_start_request) {
    if (scan_req_params::__bf_get_scan_policy_low_span((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0 {
        { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        if (scan_req_params::__bf_get_scan_policy_low_power((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0 {
            { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
        } else {
            if (scan_req_params::__bf_get_scan_policy_high_accuracy((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0 {
                { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 1163
unsafe extern "C" fn scm_scan_req_update_params(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut scan_start_request, mut scan_obj: *mut wlan_scan_obj) {
    let mut custom_chan_list: *mut chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_list);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!((((*(req)).scan_req).repeat_probe_time) != 0)) {
        ((*(req)).scan_req).repeat_probe_time = { let __a: u32 = ((*(req)).scan_req).dwell_time_active; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    if (scan_req_params::__bf_get_scan_f_passive((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0 {
        { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (!((((*(req)).scan_req).n_probes) != 0)) {
        ((*(req)).scan_req).n_probes = (if ((((*(req)).scan_req).repeat_probe_time) > ((0 as u32))) { { let __a: u32 = ((*(req)).scan_req).dwell_time_active; let __b: u32 = ((*(req)).scan_req).repeat_probe_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (0 as u32) });
    }
    if ((((((*(req)).scan_req).scan_type) == ((((1 as i32)) as u32)))) || (((((*(req)).scan_req).scan_type) == ((((2 as i32)) as u32))))) {
        ((*(req)).scan_req).adaptive_dwell_time_mode = (((4 as i32)) as u32);
        ((*(req)).scan_req).dwell_time_active_2g = (0 as u32);
        if ((((*(req)).scan_req).scan_type) == ((((2 as i32)) as u32))) {
            ((*(req)).scan_req).repeat_probe_time = (0 as u32);
        } else {
            scan_req_params::__bf_set_scan_f_filter_prb_req((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
            if (!((((*(req)).scan_req).num_ssids) != 0)) {
                scan_req_params::__bf_set_scan_f_bcast_probe((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
            }
            { let __lp = ((&raw mut ((*(req)).scan_req).dwell_time_active)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((20 as i32)) as u32)); *__lp = __nv; __nv };
            if (((((((((*(req)).scan_req).chan_list).num_chan) as i32)) == ((3 as i32)))) && ((!((*(scan_obj)).miracast_enabled)))) {
                ((*(req)).scan_req).repeat_probe_time = { let __a: u32 = ((*(req)).scan_req).dwell_time_active; let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                ((*(req)).scan_req).repeat_probe_time = { let __a: u32 = ((*(req)).scan_req).dwell_time_active; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            if (((*(scan_obj)).scan_def).p2p_scan_burst_duration) != 0 {
                ((*(req)).scan_req).burst_duration = ((((*(scan_obj)).scan_def).p2p_scan_burst_duration) as u32);
            } else {
                ((*(req)).scan_req).burst_duration = (((((3 as i32)) as u32)).wrapping_mul(((*(req)).scan_req).dwell_time_active));
                if ((((*(req)).scan_req).burst_duration) > ((((180 as i32)) as u32))) {
                    let mut channels: u8 = (({ let __a: u32 = (((180 as i32)) as u32); let __b: u32 = ((*(req)).scan_req).dwell_time_active; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
                    if (channels) != 0 {
                        ((*(req)).scan_req).burst_duration = ((((channels) as u32)).wrapping_mul(((*(req)).scan_req).dwell_time_active));
                    } else {
                        ((*(req)).scan_req).burst_duration = (((180 as i32)) as u32);
                    }
                }
            }
            scan_req_params::__bf_set_scan_ev_bss_chan((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (0 as u32));
        }
    } else {
        scan_req_params::__bf_set_scan_f_cck_rates((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        if (!((((*(req)).scan_req).num_ssids) != 0)) {
            scan_req_params::__bf_set_scan_f_bcast_probe((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        }
        scan_req_params::__bf_set_scan_f_add_ds_ie_in_probe((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        scan_req_params::__bf_set_scan_f_filter_prb_req((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        scan_req_params::__bf_set_scan_f_add_tpc_ie_in_probe((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
    }
    scm_update_dbs_scan_ctrl_ext_flag(req);
    psoc = wlan_vdev_get_psoc(vdev);
    if wlan_scan_get_aux_support(psoc) {
        scm_update_aux_scan_ctrl_ext_flag(req);
    }
    if (((!((((((scan_req_params::__bf_get_scan_f_passive((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) as i32)) != 0) && ((((((((*(req)).scan_req).chan_list).num_chan) as i32)) == ((1 as i32)))))))) && (((((*(req)).scan_req).scan_type) != ((((3 as i32)) as u32))))) {
        scm_req_update_concurrency_params(vdev, req, scan_obj);
    }
    if ((((*(req)).scan_req).scan_type) == ((((3 as i32)) as u32))) {
        { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((((wlan_vdev_mlme_get_opmode(vdev)) == ((((7 as i32)) as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((2 as i32)) as u32)))))) && ((!(qdf_is_macaddr_zero((((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))))) && ((!(qdf_is_macaddr_broadcast((((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
        { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((524288 as i32)) as u32))); *__lp = __nv; __nv };
    }
    scm_req_update_dwell_time_as_per_scan_mode(vdev, req);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"scan_ctrl_flags_ext %0x\0".as_ptr()) as *const u8), ((*(req)).scan_req).scan_ctrl_flags_ext);
    pdev = wlan_vdev_get_pdev(vdev);
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    if (((((ucfg_scan_get_wide_band_scan(pdev)) as i32)) != 0) || ((((scan_req_params::__bf_get_scan_f_report_cca_busy_for_each_20mhz((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) as i32)) != 0)) {
        scan_req_params::__bf_set_scan_f_wide_band((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
    } else {
        scan_req_params::__bf_set_scan_f_wide_band((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (0 as u32));
    }
    custom_chan_list = (((&raw mut ((*((((&raw mut (*(scan_obj)).pdev_info)) as *mut pdev_scan_info)).wrapping_offset((pdev_id) as isize))).custom_chan_list)) as *mut chan_list);
    if ((*(custom_chan_list)).num_chan) != 0 {
        qdf_mem_copy((((((&raw mut ((*(req)).scan_req).chan_list)) as *mut chan_list)) as *mut core::ffi::c_void), ((custom_chan_list) as *const core::ffi::c_void), (((1228u64)) as u32));
    } else {
        if (!(((((*(req)).scan_req).chan_list).num_chan) != 0)) {
            ucfg_scan_init_chanlist_params(req, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        }
    }
    scm_update_channel_list(req, scan_obj);
    wlan_scan_update_low_latency_profile_chnlist(vdev, req);
}

// source line 1307
#[inline(always)]
unsafe extern "C" fn scm_print_scan_req_info(mut req: *mut scan_req_params) {
    let mut buff_len: u32 = 0 as u32;
    let mut chan_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut buff_size: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut count: u8 = (0 as u8);
    let mut chan_lst: *mut chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_list);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Scan start: scan id %d vdev %d Dwell time: act %d pass %d act_2G %d act_6G %d pass_6G %d, probe time %d n_probes %d flags %x ext_flag %x events %x policy %d is_wb: %d pri %d\0".as_ptr()) as *const u8), (*(req)).scan_id, (*(req)).vdev_id, (*(req)).dwell_time_active, (*(req)).dwell_time_passive, (*(req)).dwell_time_active_2g, (*(req)).dwell_time_active_6g, (*(req)).dwell_time_passive_6g, (*(req)).repeat_probe_time, (*(req)).n_probes, (*(req)).scan_flags, (*(req)).scan_ctrl_flags_ext, (*(req)).scan_events, (*(req)).scan_policy_type, ((scan_req_params::__bf_get_scan_f_wide_band(((req) as *const scan_req_params))) as i32), (*(req)).scan_priority);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Scan Type %d rest time: min %d max %d probe spacing %d idle %d probe delay %d scan offset %d burst duration %d adaptive dwell mode %d\0".as_ptr()) as *const u8), (*(req)).scan_type, (*(req)).min_rest_time, (*(req)).max_rest_time, (*(req)).probe_spacing_time, (*(req)).idle_time, (*(req)).probe_delay, (*(req)).scan_offset_time, (*(req)).burst_duration, (*(req)).adaptive_dwell_time_mode);
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < ((*(req)).num_ssids))) { break '__kf_loop_1; }
            __qdf_trace_noop((((21 as i32)) as u32), ((b"SSID[%d]: %.*s\0".as_ptr()) as *const u8), ((idx) as i32), ((((*((((&raw mut (*(req)).ssid)) as *mut wlan_ssid)).wrapping_offset((idx) as isize))).length) as i32), (((&raw mut ((*((((&raw mut (*(req)).ssid)) as *mut wlan_ssid)).wrapping_offset((idx) as isize))).ssid)) as *mut u8));
        }
    }
    chan_lst = (((&raw mut (*(req)).chan_list)) as *mut chan_list);
    if (!(((*(chan_lst)).num_chan) != 0)) {
        return;
    }
    if (scan_req_params::__bf_get_scan_f_wide_band(((req) as *const scan_req_params))) != 0 {
        buff_size = (((15 as i32)) as u8);
    } else {
        buff_size = (((11 as i32)) as u8);
    }
    buff_len = (((((((if (((25 as i32)) < ((((*(chan_lst)).num_chan) as i32))) { (25 as i32) } else { (((*(chan_lst)).num_chan) as i32) })).wrapping_mul(((buff_size) as i32)))).wrapping_add((1 as i32)))) as u32);
    chan_buff = ((__qdf_mem_malloc(((buff_len) as u64), ((b"scm_print_scan_req_info\0".as_ptr()) as *const u8), (((1354 as i32)) as u32))) as *mut u8);
    if (!(!(chan_buff).is_null())) {
        return;
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Total freq %d\0".as_ptr()) as *const u8), (((*(chan_lst)).num_chan) as i32));
    {
        idx = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((((*(chan_lst)).num_chan) as i32)))) { break '__kf_loop_2; }
            if (scan_req_params::__bf_get_scan_f_wide_band(((req) as *const scan_req_params))) != 0 {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((chan_buff).wrapping_offset((len) as isize), ((((buff_len).wrapping_sub(len))) as u64), ((b"%d(0x%02x)[%d] \0".as_ptr()) as *const u8), ((*((((&raw mut (*(chan_lst)).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).freq, ((*((((&raw mut (*(chan_lst)).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).flags, ((*((((&raw mut (*(chan_lst)).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).phymode)) as u32)); len = __nv; __nv };
            } else {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((chan_buff).wrapping_offset((len) as isize), ((((buff_len).wrapping_sub(len))) as u64), ((b"%d(0x%02x) \0".as_ptr()) as *const u8), ((*((((&raw mut (*(chan_lst)).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).freq, ((*((((&raw mut (*(chan_lst)).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).flags)) as u32)); len = __nv; __nv };
            }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            if ((((count) as i32)) >= ((25 as i32))) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Freq list: %s\0".as_ptr()) as *const u8), chan_buff);
                len = (0 as u32);
                count = (0 as u8);
            }
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Freq list: %s\0".as_ptr()) as *const u8), chan_buff);
    }
    __qdf_mem_free(((chan_buff) as *mut core::ffi::c_void));
}

// source line 1386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_start_req(mut msg: *mut scheduler_msg) -> u32 {
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut req: *mut scan_start_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_err: {
        cmd = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
        status = (0 as u32);
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg received is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_start_req\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return (((29 as i32)) as u32);
        }
        if (!(!((*(msg)).bodyptr).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bodyptr is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_start_req\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return (((29 as i32)) as u32);
        }
        req = (((*(msg)).bodyptr) as *mut scan_start_request);
        if (!(scm_is_scan_allowed((*(req)).vdev))) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan disabled, rejecting the scan req\0".as_ptr()) as *const u8), ((b"scm_scan_start_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_err;
        }
        scan_obj = wlan_vdev_get_scan_obj((*(req)).vdev);
        if (!(!(scan_obj).is_null())) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Couldn't find scan object\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_err;
        }
        scm_scan_req_update_params((*(req)).vdev, req, scan_obj);
        scm_print_scan_req_info((((&raw mut (*(req)).scan_req)) as *mut scan_req_params));
        if (!(((((*(req)).scan_req).chan_list).num_chan) != 0)) {
            qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Reject 0 channel Scan\0".as_ptr()) as *const u8), ((b"scm_scan_start_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_err;
        }
        (cmd).cmd_type = (0 as u32);
        (cmd).cmd_id = ((*(req)).scan_req).scan_id;
        (cmd).cmd_cb = Some(scm_scan_serialize_callback);
        (cmd).umac_cmd = ((req) as *mut core::ffi::c_void);
        (cmd).source = (((3 as i32)) as u32);
        wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
        (cmd).cmd_timeout_duration = ((((*(req)).scan_req).max_scan_time).wrapping_add((((10 as i32)) as u32)));
        (cmd).vdev = (*(req)).vdev;
        if (*(scan_obj)).disable_timeout {
            (cmd).cmd_timeout_duration = (0 as u32);
        }
        qdf_mtrace((((21 as i32)) as u32), (((76 as i32)) as u32), (0 as u16), ((*((*(req)).vdev)).vdev_objmgr).vdev_id, ((*(req)).scan_req).scan_id);
        ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
        match ((ser_cmd_status) as i128) {
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"ser cmd status %d\0".as_ptr()) as *const u8), ser_cmd_status);
                break '__lbl_err;
            },
        }
        return status;
    } // label: err
    scm_post_internal_scan_complete_event(req, (((5 as i32)) as u32));
    if !(req).is_null() {
        wlan_objmgr_vdev_release_ref((*(req)).vdev, (((12 as i32)) as u32));
        scm_scan_free_scan_request_mem(req);
    }
    return status;
    0 as u32
}

// source line 1481
#[inline(always)]
unsafe extern "C" fn get_serialization_cancel_type(mut r#type: u32) -> u32 {
    let mut serialization_type: u32 = 0 as u32;
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            serialization_type = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            serialization_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            serialization_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            serialization_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: invalid scan_cancel_req_type: %d\0".as_ptr()) as *const u8), ((b"get_serialization_cancel_type\0".as_ptr()) as *const u8), r#type);
            serialization_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return serialization_type;
}

// source line 1509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_cancel_req(mut msg: *mut scheduler_msg) -> u32 {
    let mut cmd: wlan_serialization_queued_cmd_info = { let mut __init: wlan_serialization_queued_cmd_info = core::mem::zeroed();
__init.requestor = (0 as u32);
__init };
    let mut ser_cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut req: *mut scan_cancel_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cancel_request);
    let mut status: u32 = (0 as u32);
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg received is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_cancel_req\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    if (!(!((*(msg)).bodyptr).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bodyptr is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_cancel_req\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    req = (((*(msg)).bodyptr) as *mut scan_cancel_request);
    if ((((((*(req)).wait_tgt_cancel) as i32)) != 0) && (((((*(req)).cancel_req).req_type) == ((((1 as i32)) as u32))))) {
        (ser_cmd).cmd_type = (0 as u32);
        (ser_cmd).cmd_id = ((*(req)).cancel_req).scan_id;
        (ser_cmd).cmd_cb = (Option::<unsafe extern "C" fn(*mut wlan_serialization_command, u32) -> u32>::None);
        (ser_cmd).umac_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (ser_cmd).source = (((3 as i32)) as u32);
        wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (ser_cmd))) as *mut wlan_serialization_command), (0 as u8));
        (ser_cmd).vdev = (*(req)).vdev;
        if wlan_serialization_is_cmd_present_in_active_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), (((&raw mut (ser_cmd))) as *mut wlan_serialization_command)) {
            ser_cmd_status = (((1 as i32)) as u32);
        } else {
            if wlan_serialization_is_cmd_present_in_pending_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), (((&raw mut (ser_cmd))) as *mut wlan_serialization_command)) {
                ser_cmd_status = (0 as u32);
            } else {
                ser_cmd_status = (((4 as i32)) as u32);
            }
        }
    } else {
        (cmd).requestor = (0 as u32);
        (cmd).cmd_type = (0 as u32);
        (cmd).cmd_id = ((*(req)).cancel_req).scan_id;
        (cmd).vdev = (*(req)).vdev;
        (cmd).queue_type = (((3 as i32)) as u8);
        (cmd).req_type = get_serialization_cancel_type(((*(req)).cancel_req).req_type);
        ser_cmd_status = wlan_serialization_cancel_request((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"status: %d, reqid: %d, scanid: %d, vdevid: %d, type: %d\0".as_ptr()) as *const u8), ser_cmd_status, ((*(req)).cancel_req).requester, ((*(req)).cancel_req).scan_id, ((*(req)).cancel_req).vdev_id, ((*(req)).cancel_req).req_type);
    match ((ser_cmd_status) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            status = tgt_scan_cancel(req);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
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
    wlan_objmgr_vdev_release_ref((*(req)).vdev, (((12 as i32)) as u32));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
}

// source line 1599
unsafe extern "C" fn scm_pno_event_handler(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut scan_event) -> u32 {
    let mut scan_vdev_obj: *mut scan_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_vdev_obj);
    let mut scan_psoc_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut pno_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>::None);
    let mut cb_arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
    scan_psoc_obj = wlan_vdev_get_scan_obj(vdev);
    if (((!(!(scan_vdev_obj).is_null()))) || ((!(!(scan_psoc_obj).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj %pK scan_obj %pK\0".as_ptr()) as *const u8), ((b"scm_pno_event_handler\0".as_ptr()) as *const u8), scan_vdev_obj, scan_psoc_obj);
        return (((4 as i32)) as u32);
    }
    match (((*(event)).r#type) as i128) {
        11 => '__kf_sw_1: {
            if (!((*(scan_vdev_obj)).pno_match_evt_received)) {
                return (0 as u32);
            }
            qdf_wake_lock_release((((&raw mut ((*(scan_psoc_obj)).pno_cfg).pno_wake_lock)) as *mut qdf_wake_lock), (((13 as i32)) as u32));
            qdf_wake_lock_timeout_acquire((((&raw mut ((*(scan_psoc_obj)).pno_cfg).pno_wake_lock)) as *mut qdf_wake_lock), (((1000 as i32)) as u32));
            qdf_runtime_pm_allow_suspend((((&raw mut ((*(scan_psoc_obj)).pno_cfg).pno_runtime_pm_lock)) as *mut qdf_runtime_lock));
            (*(scan_vdev_obj)).pno_match_evt_received = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            (*(scan_vdev_obj)).pno_match_evt_received = ((1 as i32)) != 0;
            qdf_wake_lock_timeout_acquire((((&raw mut ((*(scan_psoc_obj)).pno_cfg).pno_wake_lock)) as *mut qdf_wake_lock), (((5000 as i32)) as u32));
            qdf_runtime_pm_prevent_suspend((((&raw mut ((*(scan_psoc_obj)).pno_cfg).pno_runtime_pm_lock)) as *mut qdf_runtime_lock));
            return (0 as u32);
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    qdf_spin_lock_bh((((&raw mut (*(scan_psoc_obj)).lock)) as *mut qdf_spinlock), ((b"scm_pno_event_handler\0".as_ptr()) as *const u8));
    pno_cb = (((*(scan_psoc_obj)).pno_cfg).pno_cb).func;
    cb_arg = (((*(scan_psoc_obj)).pno_cfg).pno_cb).arg;
    qdf_spin_unlock_bh((((&raw mut (*(scan_psoc_obj)).lock)) as *mut qdf_spinlock));
    if (pno_cb).is_some() {
        ((pno_cb).unwrap_unchecked())(vdev, event, cb_arg);
    }
    return (0 as u32);
}

// source line 1670
unsafe extern "C" fn scm_scan_update_scan_event(mut scan: *mut wlan_scan_obj, mut event: *mut scan_event, mut scan_start_req: *mut scan_start_request) -> u32 {
    if (!(!(event).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (((!(!(scan).is_null()))) || ((!(!(scan_start_req).is_null())))) {
        (*(event)).scan_start_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
        return (((29 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(scan)).scan_start_request_buff)) as *mut scan_start_request)) as *mut core::ffi::c_void), ((scan_start_req) as *const core::ffi::c_void), (((2288u64)) as u32));
    ((((*(scan)).scan_start_request_buff).scan_req).extraie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((((*(scan)).scan_start_request_buff).scan_req).extraie).len = (0 as u32);
    ((((*(scan)).scan_start_request_buff).scan_req).htcap).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((((*(scan)).scan_start_request_buff).scan_req).htcap).len = (0 as u32);
    ((((*(scan)).scan_start_request_buff).scan_req).vhtcap).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((((*(scan)).scan_start_request_buff).scan_req).vhtcap).len = (0 as u32);
    (*(event)).scan_start_req = (((&raw mut (*(scan)).scan_start_request_buff)) as *mut scan_start_request);
    return (0 as u32);
}

// source line 1698
unsafe extern "C" fn scm_update_last_scan_time_per_channel(mut vdev: *mut wlan_objmgr_vdev, mut chan_freq: u32, mut time: u32) {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut chan_info: *mut chan_list_scan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_list_scan_info);
    let mut chan_found: bool = ((0 as i32)) != 0;
    let mut pdev_id: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    scan_obj = wlan_vdev_get_scan_obj(vdev);
    if (!(!(scan_obj).is_null())) {
        return;
    }
    pdev_id = wlan_scan_vdev_get_pdev_id(vdev);
    chan_info = (((&raw mut ((*((((&raw mut (*(scan_obj)).pdev_info)) as *mut pdev_scan_info)).wrapping_offset((pdev_id) as isize))).chan_scan_info)) as *mut chan_list_scan_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(chan_info)).num_chan) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(chan_info)).ch_scan_info)) as *mut chan_list_info)).wrapping_offset((i) as isize))).freq) == (chan_freq)) {
                ((*((((&raw mut (*(chan_info)).ch_scan_info)) as *mut chan_list_info)).wrapping_offset((i) as isize))).last_scan_time = time;
                chan_found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(chan_found)) {
        ((*((((&raw mut (*(chan_info)).ch_scan_info)) as *mut chan_list_info)).wrapping_offset(((*(chan_info)).num_chan) as isize))).freq = chan_freq;
        ((*((((&raw mut (*(chan_info)).ch_scan_info)) as *mut chan_list_info)).wrapping_offset(((*(chan_info)).num_chan) as isize))).last_scan_time = time;
        { let __lp = ((&raw mut (*(chan_info)).num_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 1731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_event_handler(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut event: *mut scan_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_event);
    let mut event_info: *mut scan_event_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_event_info);
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut queued_cmd: *mut wlan_serialization_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_serialization_command);
    let mut scan_start_req: *mut scan_start_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    '__lbl_exit: {
        cmd = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL msg received \0".as_ptr()) as *const u8), ((b"scm_scan_event_handler\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return (((29 as i32)) as u32);
        }
        if (!(!((*(msg)).bodyptr).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan event received\0".as_ptr()) as *const u8), ((b"scm_scan_event_handler\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return (((29 as i32)) as u32);
        }
        event_info = (((*(msg)).bodyptr) as *mut scan_event_info);
        vdev = (*(event_info)).vdev;
        event = (((&raw mut (*(event_info)).event)) as *mut scan_event);
        scan = wlan_vdev_get_scan_obj(vdev);
        scm_duration_init(scan);
        scm_event_duration_start(scan);
        __qdf_trace_noop((((21 as i32)) as u32), ((b"vdevid:%d, type:%d, reason:%d, freq:%d, reqstr:%d,scanid:%d (0x%x), timestamp:%u\0".as_ptr()) as *const u8), (*(event)).vdev_id, (*(event)).r#type, (*(event)).reason, (*(event)).chan_freq, (*(event)).requester, (*(event)).scan_id, (*(event)).scan_id, (*(event)).timestamp);
        if (((*(event)).r#type) == ((((3 as i32)) as u32))) {
            scm_update_last_scan_time_per_channel(vdev, (*(event)).chan_freq, ((qdf_get_time_of_the_day_ms()) as u32));
        }
        match (((*(event)).r#type) as i128) {
            11 | 12 => '__kf_sw_1: {
                scm_pno_event_handler(vdev, event);
                break '__lbl_exit;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        (cmd).cmd_type = (0 as u32);
        (cmd).cmd_id = (*(event)).scan_id;
        (cmd).cmd_cb = (Option::<unsafe extern "C" fn(*mut wlan_serialization_command, u32) -> u32>::None);
        (cmd).umac_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (cmd).source = (((3 as i32)) as u32);
        wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
        (cmd).vdev = vdev;
        if (!(wlan_serialization_is_cmd_present_in_active_queue((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc), (((&raw mut (cmd))) as *mut wlan_serialization_command)))) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Received scan event while request not in active queue\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        queued_cmd = wlan_serialization_get_scan_cmd_using_scan_id(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev), (((*(event)).scan_id) as u16), (((1 as i32)) as u8));
        if (!(!(queued_cmd).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL queued_cmd\0".as_ptr()) as *const u8), ((b"scm_scan_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (!(!((*(queued_cmd)).umac_cmd).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL umac_cmd\0".as_ptr()) as *const u8), ((b"scm_scan_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        scan_start_req = (((*(queued_cmd)).umac_cmd) as *mut scan_start_request);
        if ((((*(scan_start_req)).scan_req).scan_req_id) != ((*(event)).requester)) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req ID mismatch, scan_req_id:%d, event_req_id:%d\0".as_ptr()) as *const u8), ((b"scm_scan_event_handler\0".as_ptr()) as *const u8), ((*(scan_start_req)).scan_req).scan_req_id, (*(event)).requester);
            break '__lbl_exit;
        }
        if !(scan).is_null() {
            scm_scan_update_scan_event(scan, event, scan_start_req);
        }
        let __kf_sw_s_2: usize = match (((*(event)).r#type) as i128) {
            1 => 0,
            6 => 1,
            4 => 2,
            _ => 3,
        };
        '__kf_sw_2: {
            if __kf_sw_s_2 <= 0 {
                if (((*(event)).reason) == ((((1 as i32)) as u32))) {
                    scm_11d_decide_country_code(vdev);
                }
            }
            if __kf_sw_s_2 <= 2 {
                scm_release_serialization_command(vdev, (*(event)).scan_id);
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 3 {
                break '__kf_sw_2;
            }
        }
        scm_to_post_scan_duration_set(scan);
        scm_scan_post_event(vdev, event);
    } // label: exit
    __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
    scm_event_duration_end(scan);
    wlan_objmgr_vdev_release_ref(vdev, (((12 as i32)) as u32));
    return (0 as u32);
    0 as u32
}

// source line 1854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_event_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut event_info: *mut scan_event_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_event_info);
    let mut event: *mut scan_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_event);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg or msg->bodyptr is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_event_flush_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    event_info = (((*(msg)).bodyptr) as *mut scan_event_info);
    vdev = (*(event_info)).vdev;
    event = (((&raw mut (*(event_info)).event)) as *mut scan_event);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Flush scan event vdev %d type %d reason %d freq: %d req %d scanid %d\0".as_ptr()) as *const u8), (*(event)).vdev_id, (*(event)).r#type, (*(event)).reason, (*(event)).chan_freq, (*(event)).requester, (*(event)).scan_id);
    __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
    wlan_objmgr_vdev_release_ref(vdev, (((12 as i32)) as u32));
    return (0 as u32);
}

// source line 1880
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_bcn_probe_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut bcn: *mut scan_bcn_probe_event = (((*(msg)).bodyptr) as *mut scan_bcn_probe_event);
    if (!(!(bcn).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bcn is NULL\0".as_ptr()) as *const u8), ((b"scm_bcn_probe_flush_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if !((*(bcn)).psoc).is_null() {
        wlan_objmgr_psoc_release_ref((*(bcn)).psoc, (((12 as i32)) as u32));
    }
    if !((*(bcn)).rx_data).is_null() {
        __qdf_mem_free((((*(bcn)).rx_data) as *mut core::ffi::c_void));
    }
    if !((*(bcn)).buf).is_null() {
        qdf_nbuf_free((*(bcn)).buf);
    }
    __qdf_mem_free(((bcn) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_start_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut req: *mut scan_start_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg or msg->bodyptr is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_start_flush_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    req = (((*(msg)).bodyptr) as *mut scan_start_request);
    scm_post_internal_scan_complete_event(req, (((2 as i32)) as u32));
    wlan_objmgr_vdev_release_ref((*(req)).vdev, (((12 as i32)) as u32));
    scm_scan_free_scan_request_mem(req);
    return (0 as u32);
}

// source line 1918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_cancel_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut req: *mut scan_cancel_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cancel_request);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg or msg->bodyptr is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_cancel_flush_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    req = (((*(msg)).bodyptr) as *mut scan_cancel_request);
    wlan_objmgr_vdev_release_ref((*(req)).vdev, (((12 as i32)) as u32));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_disable_obss_pdev_scan(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut scan_vdev_obj: *mut scan_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_vdev_obj);
    let mut status: u32 = 0 as u32;
    let mut pdev_objmgr: *mut wlan_objmgr_pdev_objmgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev_objmgr);
    let mut vdev_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut index: u16 = 0 as u16;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                index = (0 as u16);
                scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_disable_obss_pdev_scan\0".as_ptr()) as *const u8), (((1946 as i32)) as u32));
                if (!(!(scan_obj).is_null())) {
                    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan object null\0".as_ptr()) as *const u8), ((b"scm_disable_obss_pdev_scan\0".as_ptr()) as *const u8));
                    return;
                }
                if (!((*(scan_obj)).obss_scan_offload)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                pdev_objmgr = (((&raw mut (*(pdev)).pdev_objmgr)) as *mut wlan_objmgr_pdev_objmgr);
                wlan_pdev_obj_lock(pdev);
                vdev_list = (((&raw mut (*(pdev_objmgr)).wlan_vdev_list)) as *mut qdf_list_s);
                vdev = wlan_pdev_vdev_list_peek_head(vdev_list);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_1
            1 => {
                if (!(!(vdev).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __qdf_trace_noop((((21 as i32)) as u32), ((b"wlan_vdev_list[%d]: %pK\0".as_ptr()) as *const u8), ((index) as i32), vdev);
                scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
                if (!(!(scan_vdev_obj).is_null())) {
                    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj\0".as_ptr()) as *const u8), ((b"scm_disable_obss_pdev_scan\0".as_ptr()) as *const u8));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!((*(scan_vdev_obj)).is_obbs_scan_enabled)) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"OBSS scan is not enabled for vdev id: %d\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                status = tgt_scan_obss_disable(vdev);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: disable obss scan failed\0".as_ptr()) as *const u8), ((b"scm_disable_obss_pdev_scan\0".as_ptr()) as *const u8));
                }
                (*(scan_vdev_obj)).is_obbs_scan_enabled = ((0 as i32)) != 0;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                vdev = wlan_vdev_get_next_vdev_of_pdev(vdev_list, vdev);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_1
            3 => {
                wlan_pdev_obj_unlock(pdev);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            4 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_set_obss_scan_enable(mut vdev: *mut wlan_objmgr_vdev) {
    let mut scan_vdev_obj: *mut scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj\0".as_ptr()) as *const u8), ((b"scm_set_obss_scan_enable\0".as_ptr()) as *const u8));
        return;
    }
    (*(scan_vdev_obj)).is_obbs_scan_enabled = ((1 as i32)) != 0;
}

