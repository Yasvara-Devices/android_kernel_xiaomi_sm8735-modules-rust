// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_tgt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/src/wlan_scan_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 38
#[inline(always)]
unsafe extern "C" fn wlan_psoc_get_scan_txops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_scan_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_get_scan_txops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).scan)) as *mut wlan_lmac_if_scan_tx_ops);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_pno_start(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut pno_scan_req_params) -> u32 {
    let mut scan_ops: *mut wlan_lmac_if_scan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL PSOC\0".as_ptr()) as *const u8), ((b"tgt_scan_pno_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    scan_ops = wlan_psoc_get_scan_txops(psoc);
    if (!(!(scan_ops).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan_ops\0".as_ptr()) as *const u8), ((b"tgt_scan_pno_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        if (!(((*(scan_ops)).pno_start).is_some())) {
        }
    }
    if ((*(scan_ops)).pno_start).is_some() {
        return (((*(scan_ops)).pno_start).unwrap_unchecked())(psoc, req);
    }
    return (0 as u32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_pno_stop(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8) -> u32 {
    let mut scan_ops: *mut wlan_lmac_if_scan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL PSOC\0".as_ptr()) as *const u8), ((b"tgt_scan_pno_stop\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    scan_ops = wlan_psoc_get_scan_txops(psoc);
    if (!(!(scan_ops).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan_ops\0".as_ptr()) as *const u8), ((b"tgt_scan_pno_stop\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        if (!(((*(scan_ops)).pno_stop).is_some())) {
        }
    }
    if ((*(scan_ops)).pno_stop).is_some() {
        return (((*(scan_ops)).pno_stop).unwrap_unchecked())(psoc, vdev_id);
    }
    return (0 as u32);
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_obss_disable(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut scan_ops: *mut wlan_lmac_if_scan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL PSOC\0".as_ptr()) as *const u8), ((b"tgt_scan_obss_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    scan_ops = wlan_psoc_get_scan_txops(psoc);
    if (!(!(scan_ops).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan_ops\0".as_ptr()) as *const u8), ((b"tgt_scan_obss_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    {
        if (!(((*(scan_ops)).obss_disable).is_some())) {
        }
    }
    if ((*(scan_ops)).obss_disable).is_some() {
        return (((*(scan_ops)).obss_disable).unwrap_unchecked())(psoc, vdev_id);
    }
    return (0 as u32);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_start(mut req: *mut scan_start_request) -> u32 {
    let mut scan_ops: *mut wlan_lmac_if_scan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (*(req)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"tgt_scan_start\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (((!(!(psoc).is_null()))) || ((!(!(pdev).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc: 0x%pK or pdev: 0x%pK is NULL\0".as_ptr()) as *const u8), ((b"tgt_scan_start\0".as_ptr()) as *const u8), psoc, pdev);
        return (((29 as i32)) as u32);
    }
    scan_ops = wlan_psoc_get_scan_txops(psoc);
    if (!(!(scan_ops).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan_ops\0".as_ptr()) as *const u8), ((b"tgt_scan_start\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    {
        if (!(((*(scan_ops)).scan_start).is_some())) {
        }
    }
    if ((*(scan_ops)).scan_start).is_some() {
        return (((*(scan_ops)).scan_start).unwrap_unchecked())(pdev, req);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_cancel(mut req: *mut scan_cancel_request) -> u32 {
    let mut scan_ops: *mut wlan_lmac_if_scan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (*(req)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"tgt_scan_cancel\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (((!(!(psoc).is_null()))) || ((!(!(pdev).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc: 0x%pK or pdev: 0x%pK is NULL\0".as_ptr()) as *const u8), ((b"tgt_scan_cancel\0".as_ptr()) as *const u8), psoc, pdev);
        return (((29 as i32)) as u32);
    }
    scan_ops = wlan_psoc_get_scan_txops(psoc);
    if (!(!(scan_ops).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan_ops\0".as_ptr()) as *const u8), ((b"tgt_scan_cancel\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    {
        if (!(((*(scan_ops)).scan_cancel).is_some())) {
        }
    }
    if ((*(scan_ops)).scan_cancel).is_some() {
        return (((*(scan_ops)).scan_cancel).unwrap_unchecked())(pdev, (((&raw mut (*(req)).cancel_req)) as *mut scan_cancel_param));
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_register_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_ops: *mut wlan_lmac_if_scan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    scan_ops = wlan_psoc_get_scan_txops(psoc);
    if (!(!(scan_ops).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan_ops\0".as_ptr()) as *const u8), ((b"tgt_scan_register_ev_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        if (!(((*(scan_ops)).scan_reg_ev_handler).is_some())) {
        }
    }
    if ((*(scan_ops)).scan_reg_ev_handler).is_some() {
        return (((*(scan_ops)).scan_reg_ev_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_unregister_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_ops: *mut wlan_lmac_if_scan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    scan_ops = wlan_psoc_get_scan_txops(psoc);
    if (!(!(scan_ops).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan_ops\0".as_ptr()) as *const u8), ((b"tgt_scan_unregister_ev_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        if (!(((*(scan_ops)).scan_unreg_ev_handler).is_some())) {
        }
    }
    if ((*(scan_ops)).scan_unreg_ev_handler).is_some() {
        return (((*(scan_ops)).scan_unreg_ev_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event_info: *mut scan_event_info) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut event: *mut scan_event = (((&raw mut (*(event_info)).event)) as *mut scan_event);
    let mut vdev_id: u8 = (((*(event)).vdev_id) as u8);
    let mut status: u32 = 0 as u32;
    if (((!(!(psoc).is_null()))) || ((!(!(event_info).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc: 0x%pK, event_info: 0x%pK\0".as_ptr()) as *const u8), ((b"tgt_scan_event_handler\0".as_ptr()) as *const u8), psoc, event_info);
        return (((29 as i32)) as u32);
    }
    (*(event_info)).vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((12 as i32)) as u32));
    if (!(!((*(event_info)).vdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev, vdev_id: %d, psoc: 0x%pK\0".as_ptr()) as *const u8), ((b"tgt_scan_event_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32), psoc);
        return (((4 as i32)) as u32);
    }
    (msg).bodyptr = ((event_info) as *mut core::ffi::c_void);
    (msg).callback = Some(scm_scan_event_handler);
    (msg).flush_callback = Some(scm_scan_event_flush_callback);
    status = scheduler_post_message_debug((((21 as i32)) as u32), (((21 as i32)) as u32), (((21 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (309 as i32), ((b"tgt_scan_event_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_vdev_release_ref((*(event_info)).vdev, (((12 as i32)) as u32));
    }
    return status;
}

// source line 317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_bcn_probe_rx_callback(mut psoc: *mut wlan_objmgr_psoc, mut peer: *mut wlan_objmgr_peer, mut buf: *mut sk_buff, mut rx_param: *mut mgmt_rx_event_params, mut frm_type: i32) -> u32 {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut bcn: *mut scan_bcn_probe_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_bcn_probe_event);
    let mut status: u32 = 0 as u32;
    let mut scan_queue_size: u32 = 0 as u32;
    '__lbl_free: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        bcn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_bcn_probe_event);
        scan_queue_size = (0 as u32);
        if ((((frm_type) != ((5 as i32)))) && (((frm_type) != ((6 as i32))))) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frame is not beacon or probe resp\0".as_ptr()) as *const u8), ((b"tgt_scan_bcn_probe_rx_callback\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_free;
        }
        bcn = ((qdf_mem_malloc_atomic_fl((40u64), ((b"tgt_scan_bcn_probe_rx_callback\0".as_ptr()) as *const u8), (((334 as i32)) as u32))) as *mut scan_bcn_probe_event);
        if (!(!(bcn).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_free;
        }
        (*(bcn)).rx_data = ((qdf_mem_malloc_atomic_fl((296u64), ((b"tgt_scan_bcn_probe_rx_callback\0".as_ptr()) as *const u8), (((340 as i32)) as u32))) as *mut mgmt_rx_event_params);
        if (!(!((*(bcn)).rx_data).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_free;
        }
        if ((frm_type) == ((5 as i32))) {
            (*(bcn)).frm_type = (((80 as i32)) as u32);
        } else {
            (*(bcn)).frm_type = (((128 as i32)) as u32);
        }
        status = scheduler_get_queue_size((((21 as i32)) as u32), (((&raw mut (scan_queue_size))) as *mut u32));
        if (((!((((0 as u32)) == (status))))) || (((scan_queue_size) > ((((150 as i32)) as u32))))) {
            __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"Dropping beacon/probe frame, queue size %d\0".as_ptr()) as *const u8), scan_queue_size);
            status = (((16 as i32)) as u32);
            break '__lbl_free;
        }
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((12 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: unable to get reference\0".as_ptr()) as *const u8), ((b"tgt_scan_bcn_probe_rx_callback\0".as_ptr()) as *const u8));
            break '__lbl_free;
        }
        (*(bcn)).psoc = psoc;
        (*(bcn)).buf = buf;
        (*(bcn)).save_rnr_info = ((0 as i32)) != 0;
        qdf_mem_copy((((*(bcn)).rx_data) as *mut core::ffi::c_void), ((rx_param) as *const core::ffi::c_void), (((296u64)) as u32));
        (msg).bodyptr = ((bcn) as *mut core::ffi::c_void);
        (msg).callback = Some(scm_handle_bcn_probe);
        (msg).flush_callback = Some(scm_bcn_probe_flush_callback);
        status = scheduler_post_message_debug((((21 as i32)) as u32), (((21 as i32)) as u32), (((21 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (378 as i32), ((b"tgt_scan_bcn_probe_rx_callback\0".as_ptr()) as *const u8));
        if (((0 as u32)) == (status)) {
            return status;
        }
        wlan_objmgr_psoc_release_ref(psoc, (((12 as i32)) as u32));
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

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_set_max_active_scans(mut psoc: *mut wlan_objmgr_psoc, mut max_active_scans: u32) -> u32 {
    let mut scan_params: *mut scan_default_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_default_params);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"tgt_scan_set_max_active_scans\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    scan_params = wlan_scan_psoc_get_def_params(psoc);
    if (!(!(scan_params).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_scan_psoc_get_def_params returned NULL\0".as_ptr()) as *const u8), ((b"tgt_scan_set_max_active_scans\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(scan_params)).max_active_scans_allowed = max_active_scans;
    return (0 as u32);
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_get_cached_scan_report_fw_cap(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut scan_ops: *mut wlan_lmac_if_scan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    if (!(!(pdev).is_null())) {
        return ((29 as i32)) != 0;
    }
    scan_ops = wlan_psoc_get_scan_txops(wlan_pdev_get_psoc(pdev));
    if ((!(scan_ops).is_null()) && (((*(scan_ops)).get_cached_scan_report_fw_cap).is_some())) {
        return (((*(scan_ops)).get_cached_scan_report_fw_cap).unwrap_unchecked())(pdev);
    }
    return ((29 as i32)) != 0;
}

// source line 433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_request_cached_scan_report(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut scan_ops: *mut wlan_lmac_if_scan_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_scan_tx_ops);
    if (!(!(pdev).is_null())) {
        return (((29 as i32)) as u32);
    }
    scan_ops = wlan_psoc_get_scan_txops(wlan_pdev_get_psoc(pdev));
    if ((!(scan_ops).is_null()) && (((*(scan_ops)).get_cached_scan_report).is_some())) {
        return (((*(scan_ops)).get_cached_scan_report).unwrap_unchecked())(pdev);
    }
    return (((29 as i32)) as u32);
}

// source line 447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_scan_cached_scan_report_ev_handler(mut pdev: *mut wlan_objmgr_pdev, mut cached_scan_report: *mut core::ffi::c_void) -> u32 {
    let mut pdev_ev_handler: *mut pdev_scan_ev_handler = wlan_pdev_get_pdev_scan_ev_handlers(pdev);
    if (((!(!(pdev_ev_handler).is_null()))) || ((!(((*(pdev_ev_handler)).cached_scan_ev_handler).is_some())))) {
        return (((29 as i32)) as u32);
    }
    (((*(pdev_ev_handler)).cached_scan_ev_handler).unwrap_unchecked())(pdev, cached_scan_report);
    return (0 as u32);
}

