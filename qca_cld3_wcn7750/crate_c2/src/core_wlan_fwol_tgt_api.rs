// ===========================================================================
// LAYER 1: Module Core Logic — wlan_fwol_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/src/wlan_fwol_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_fwol_register_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut tx_ops: *mut wlan_fwol_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc handle\0".as_ptr()) as *const u8), ((b"tgt_fwol_register_ev_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"tgt_fwol_register_ev_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = (((&raw mut (*(fwol_obj)).tx_ops)) as *mut wlan_fwol_tx_ops);
    if ((*(tx_ops)).reg_evt_handler).is_some() {
        status = (((*(tx_ops)).reg_evt_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        __qdf_trace_noop((((102 as i32)) as u32), ((b"reg_evt_handler, status:%d\0".as_ptr()) as *const u8), status);
    } else {
        qdf_trace_msg((((102 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: No reg_evt_handler\0".as_ptr()) as *const u8), ((b"tgt_fwol_register_ev_handler\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_fwol_unregister_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut tx_ops: *mut wlan_fwol_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NNULL psoc handle\0".as_ptr()) as *const u8), ((b"tgt_fwol_unregister_ev_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"tgt_fwol_unregister_ev_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = (((&raw mut (*(fwol_obj)).tx_ops)) as *mut wlan_fwol_tx_ops);
    if ((*(tx_ops)).unreg_evt_handler).is_some() {
        status = (((*(tx_ops)).unreg_evt_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        __qdf_trace_noop((((102 as i32)) as u32), ((b"unreg_evt_handler, status:%d\0".as_ptr()) as *const u8), status);
    } else {
        qdf_trace_msg((((102 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: No unreg_evt_handler\0".as_ptr()) as *const u8), ((b"tgt_fwol_unregister_ev_handler\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 96
unsafe extern "C" fn fwol_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut event: *mut wlan_fwol_rx_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_rx_event);
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer for eLNA message\0".as_ptr()) as *const u8), ((b"fwol_flush_callback\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    event = (((*(msg)).bodyptr) as *mut wlan_fwol_rx_event);
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    fwol_release_rx_event(event);
    return (0 as u32);
}

// source line 121
unsafe extern "C" fn tgt_fwol_get_elna_bypass_resp(mut psoc: *mut wlan_objmgr_psoc, mut resp: *mut get_elna_bypass_response) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut event: *mut wlan_fwol_rx_event = ((__qdf_mem_malloc((128u64), ((b"tgt_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8), (((128 as i32)) as u32))) as *mut wlan_fwol_rx_event);
    if (!(!(event).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((71 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc ref\0".as_ptr()) as *const u8), ((b"tgt_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8));
        fwol_release_rx_event(event);
        return status;
    }
    (*(event)).psoc = psoc;
    (*(event)).event_id = (((1 as i32)) as u32);
    (*(event)).get_elna_bypass_response = (*(resp));
    (msg).r#type = (((1 as i32)) as u16);
    (msg).bodyptr = ((event) as *mut core::ffi::c_void);
    (msg).callback = Some(fwol_process_event);
    (msg).flush_callback = Some(fwol_flush_callback);
    status = scheduler_post_message_debug((((102 as i32)) as u32), (((102 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (148 as i32), ((b"tgt_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8));
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    }
    qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send WLAN_FWOL_GET_ELNA_BYPASS_RESPONSE msg\0".as_ptr()) as *const u8), ((b"tgt_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8));
    fwol_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
    return status;
}

// source line 159
unsafe extern "C" fn tgt_fwol_register_elna_rx_ops(mut rx_ops: *mut wlan_fwol_rx_ops) {
    (*(rx_ops)).get_elna_bypass_resp = Some(tgt_fwol_get_elna_bypass_resp);
}

// source line 181
unsafe extern "C" fn notify_thermal_throttle_handler(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut thermal_throttle_info) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut thermal_cbs: *mut fwol_thermal_callbacks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fwol_thermal_callbacks);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc handle\0".as_ptr()) as *const u8), ((b"notify_thermal_throttle_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"notify_thermal_throttle_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    thermal_cbs = (((&raw mut (*(fwol_obj)).thermal_cbs)) as *mut fwol_thermal_callbacks);
    __qdf_trace_noop((((102 as i32)) as u32), ((b"thermal evt: pdev %d lvl %d\0".as_ptr()) as *const u8), (*(info)).pdev_id, (*(info)).level);
    if (((((*(info)).pdev_id) <= (((*(fwol_obj)).thermal_throttle).pdev_id))) || (((((*(fwol_obj)).thermal_throttle).pdev_id) == ((4294967295 as u32))))) {
        ((*(fwol_obj)).thermal_throttle).level = (*(info)).level;
        ((*(fwol_obj)).thermal_throttle).pdev_id = (*(info)).pdev_id;
        if ((*(thermal_cbs)).notify_thermal_throttle_handler).is_some() {
            status = (((*(thermal_cbs)).notify_thermal_throttle_handler).unwrap_unchecked())(psoc, info);
        } else {
            __qdf_trace_noop((((102 as i32)) as u32), ((b"no thermal throttle handler\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 219
unsafe extern "C" fn tgt_fwol_get_thermal_stats_resp(mut psoc: *mut wlan_objmgr_psoc, mut resp: *mut thermal_throttle_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut event: *mut wlan_fwol_rx_event = ((__qdf_mem_malloc((128u64), ((b"tgt_fwol_get_thermal_stats_resp\0".as_ptr()) as *const u8), (((226 as i32)) as u32))) as *mut wlan_fwol_rx_event);
    if (!(!(event).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((71 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc ref\0".as_ptr()) as *const u8), ((b"tgt_fwol_get_thermal_stats_resp\0".as_ptr()) as *const u8));
        fwol_release_rx_event(event);
        return status;
    }
    (*(event)).psoc = psoc;
    (*(event)).event_id = (((2 as i32)) as u32);
    wlan_fwol_rx_event::__fld_set_get_thermal_stats_response(((event) as *mut wlan_fwol_rx_event), (*(resp)));
    (msg).r#type = (((2 as i32)) as u16);
    (msg).bodyptr = ((event) as *mut core::ffi::c_void);
    (msg).callback = Some(fwol_process_event);
    (msg).flush_callback = Some(fwol_flush_callback);
    status = scheduler_post_message_debug((((102 as i32)) as u32), (((102 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (246 as i32), ((b"tgt_fwol_get_thermal_stats_resp\0".as_ptr()) as *const u8));
    if (((0 as u32)) == (status)) {
        return (0 as u32);
    }
    qdf_trace_msg((((102 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send WLAN_FWOL_EVT_GET_THERMAL_STATS_RESPONSE msg\0".as_ptr()) as *const u8), ((b"tgt_fwol_get_thermal_stats_resp\0".as_ptr()) as *const u8));
    fwol_flush_callback((((&raw mut (msg))) as *mut scheduler_msg));
    return status;
}

// source line 261
unsafe extern "C" fn tgt_fwol_register_thermal_stats_resp(mut rx_ops: *mut wlan_fwol_rx_ops) {
    (*(rx_ops)).get_thermal_stats_resp = Some(tgt_fwol_get_thermal_stats_resp);
}

// source line 273
unsafe extern "C" fn tgt_fwol_register_notify_thermal_throttle_evt(mut rx_ops: *mut wlan_fwol_rx_ops) {
    (*(rx_ops)).notify_thermal_throttle_handler = Some(notify_thermal_throttle_handler);
}

// source line 285
unsafe extern "C" fn tgt_fwol_register_thermal_rx_ops(mut rx_ops: *mut wlan_fwol_rx_ops) {
    tgt_fwol_register_notify_thermal_throttle_evt(rx_ops);
    tgt_fwol_register_thermal_stats_resp(rx_ops);
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_fwol_register_rx_ops(mut rx_ops: *mut wlan_fwol_rx_ops) -> u32 {
    tgt_fwol_register_elna_rx_ops(rx_ops);
    tgt_fwol_register_thermal_rx_ops(rx_ops);
    return (0 as u32);
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_fwol_pdev_param_send(mut pdev: *mut wlan_objmgr_pdev, mut pdev_param: pdev_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_pdev_param_send(wmi_handle, (((&raw mut (pdev_param))) as *mut pdev_params), (0 as u8));
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_fwol_vdev_param_send(mut psoc: *mut wlan_objmgr_psoc, mut vdev_param: vdev_set_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (vdev_param))) as *mut vdev_set_params));
}

