// ===========================================================================
// LAYER 1: Module Core Logic — target_if_fwol
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/fw_offload/src/target_if_fwol.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 47
unsafe extern "C" fn target_if_fwol_set_elna_bypass(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut set_elna_bypass_request) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_fwol_set_elna_bypass\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_send_set_elna_bypass_cmd(wmi_handle, req);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set eLNA bypass %d\0".as_ptr()) as *const u8), ((b"target_if_fwol_set_elna_bypass\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 73
unsafe extern "C" fn target_if_fwol_get_elna_bypass(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut get_elna_bypass_request) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_elna_bypass\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_send_get_elna_bypass_cmd(wmi_handle, req);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set eLNA bypass %d\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_elna_bypass\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 99
unsafe extern "C" fn target_if_fwol_get_elna_bypass_resp(mut scn: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut resp: get_elna_bypass_response = core::mem::zeroed::<get_elna_bypass_response>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut rx_ops: *mut wlan_fwol_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_rx_ops);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"scn:%pK, data:%pK, datalen:%d\0".as_ptr()) as *const u8), scn, event_buf, len);
    if (((!(!(scn).is_null()))) || ((!(!(event_buf).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8), scn, event_buf);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = (((&raw mut (*(fwol_obj)).rx_ops)) as *mut wlan_fwol_rx_ops);
    if ((*(rx_ops)).get_elna_bypass_resp).is_some() {
        status = wmi_extract_get_elna_bypass_resp(wmi_handle, ((event_buf) as *mut core::ffi::c_void), (((&raw mut (resp))) as *mut get_elna_bypass_response));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eLNA bypass\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = (((*(rx_ops)).get_elna_bypass_resp).unwrap_unchecked())(psoc, (((&raw mut (resp))) as *mut get_elna_bypass_response));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_elna_bypass_resp failed.\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        qdf_trace_msg((((73 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: No get_elna_bypass_resp callback\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_elna_bypass_resp\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 155
unsafe extern "C" fn target_if_fwol_register_elna_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) {
    let mut rc: u32 = wmi_unified_register_event(get_wmi_unified_hdl_from_psoc(psoc), (((221 as i32)) as u32), Some(target_if_fwol_get_elna_bypass_resp));
    if (((0 as u32)) != (rc)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Failed to register get eLNA bypass event cb\0".as_ptr()) as *const u8));
    }
}

// source line 168
unsafe extern "C" fn target_if_fwol_unregister_elna_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) {
    let mut rc: u32 = wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((221 as i32)) as u32));
    if (((0 as u32)) != (rc)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Failed to unregister get eLNA bypass event cb\0".as_ptr()) as *const u8));
    }
}

// source line 181
unsafe extern "C" fn target_if_fwol_register_elna_tx_ops(mut tx_ops: *mut wlan_fwol_tx_ops) {
    (*(tx_ops)).set_elna_bypass = Some(target_if_fwol_set_elna_bypass);
    (*(tx_ops)).get_elna_bypass = Some(target_if_fwol_get_elna_bypass);
}

// source line 239
unsafe extern "C" fn target_if_fwol_register_dscp_up_tx_ops(mut tx_ops: *mut wlan_fwol_tx_ops) {
}

// source line 254
unsafe extern "C" fn target_if_fwol_get_thermal_stats(mut psoc: *mut wlan_objmgr_psoc, mut req_type: u32, mut therm_stats_offset: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_thermal_stats\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_send_get_thermal_stats_cmd(wmi_handle, req_type, therm_stats_offset);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send get thermal stats cmd %d\0".as_ptr()) as *const u8), ((b"target_if_fwol_get_thermal_stats\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 276
unsafe extern "C" fn target_if_fwol_register_thermal_stats_tx_ops(mut tx_ops: *mut wlan_fwol_tx_ops) {
    (*(tx_ops)).get_thermal_stats = Some(target_if_fwol_get_thermal_stats);
}

// source line 282
unsafe extern "C" fn target_if_fwol_handle_thermal_lvl_stats_evt(mut psoc: *mut wlan_objmgr_psoc, mut rx_ops: *mut wlan_fwol_rx_ops, mut info: *mut thermal_throttle_info) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    if ((((*(rx_ops)).get_thermal_stats_resp).is_some()) && (((*(info)).therm_throt_levels) != 0)) {
        status = (((*(rx_ops)).get_thermal_stats_resp).unwrap_unchecked())(psoc, info);
    }
    return status;
}

// source line 295
unsafe extern "C" fn target_if_fwol_is_thermal_stats_enable(mut fwol_obj: *mut wlan_fwol_psoc_obj) -> bool {
    return (((((((*(fwol_obj)).capability_info).fw_thermal_stats_cap) as i32)) != 0) && (((((((*(fwol_obj)).cfg).thermal_temp_cfg).therm_stats_offset) as i32)) != 0));
}

// source line 325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_fwol_notify_thermal_throttle(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut thermal_throttle_info) -> u32 {
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut rx_ops: *mut wlan_fwol_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_rx_ops);
    let mut status: u32 = 0 as u32;
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"target_if_fwol_notify_thermal_throttle\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    rx_ops = (((&raw mut (*(fwol_obj)).rx_ops)) as *mut wlan_fwol_rx_ops);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops Null\0".as_ptr()) as *const u8), ((b"target_if_fwol_notify_thermal_throttle\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(info).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: info Null\0".as_ptr()) as *const u8), ((b"target_if_fwol_notify_thermal_throttle\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*(rx_ops)).notify_thermal_throttle_handler).is_some() {
        if (((*(info)).level) == ((((4 as i32)) as u32))) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"Invalid thermal target lvl\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        status = (((*(rx_ops)).notify_thermal_throttle_handler).unwrap_unchecked())(psoc, info);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"notify thermal_throttle failed.\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
    } else {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"No notify thermal_throttle callback\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return status;
}

// source line 377
unsafe extern "C" fn target_if_fwol_thermal_throttle_event_handler(mut scn: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut info: thermal_throttle_info = { let mut __init: thermal_throttle_info = core::mem::zeroed();
__init.temperature = (0 as u32);
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_psoc_obj);
    let mut rx_ops: *mut wlan_fwol_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fwol_rx_ops);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"scn:%pK, data:%pK, datalen:%d\0".as_ptr()) as *const u8), scn, event_buf, len);
    if (((!(!(scn).is_null()))) || ((!(!(event_buf).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_fwol_thermal_throttle_event_handler\0".as_ptr()) as *const u8), scn, event_buf);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_fwol_thermal_throttle_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_fwol_thermal_throttle_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    fwol_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"target_if_fwol_thermal_throttle_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_thermal_stats(wmi_handle, ((event_buf) as *mut core::ffi::c_void), (((&raw mut (info).temperature)) as *mut u32), (((&raw mut (info).level)) as *mut u32), (((&raw mut (info).therm_throt_levels)) as *mut u32), (((&raw mut (info).level_info)) as *mut thermal_throt_level_stats), (((&raw mut (info).pdev_id)) as *mut u32));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Failed to convert thermal target level\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = (((&raw mut (*(fwol_obj)).rx_ops)) as *mut wlan_fwol_rx_ops);
    if (!(!(rx_ops).is_null())) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"rx_ops Null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = target_if_fwol_handle_thermal_lvl_stats_evt(psoc, rx_ops, (((&raw mut (info))) as *mut thermal_throttle_info));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"thermal stats level response failed.\0".as_ptr()) as *const u8));
    }
    if ((*(rx_ops)).notify_thermal_throttle_handler).is_some() {
        if (((info).level) == ((((4 as i32)) as u32))) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"Failed to convert thermal target lvl\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = (((*(rx_ops)).notify_thermal_throttle_handler).unwrap_unchecked())(psoc, (((&raw mut (info))) as *mut thermal_throttle_info));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"notify thermal_throttle failed.\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"No notify thermal_throttle callback\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 459
unsafe extern "C" fn target_if_fwol_register_thermal_throttle_handler(mut psoc: *mut wlan_objmgr_psoc) {
    let mut status: u32 = 0 as u32;
    let mut fwol_obj: *mut wlan_fwol_psoc_obj = fwol_get_psoc_obj(psoc);
    if (!(!(fwol_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get FWOL Obj\0".as_ptr()) as *const u8), ((b"target_if_fwol_register_thermal_throttle_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (((!((((*(fwol_obj)).cfg).thermal_temp_cfg).thermal_mitigation_enable))) && ((!(target_if_fwol_is_thermal_stats_enable(fwol_obj))))) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"thermal mitigation or stats offload not enabled\0".as_ptr()) as *const u8));
        return;
    }
    status = wmi_unified_register_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((45 as i32)) as u32), Some(target_if_fwol_thermal_throttle_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Failed to register thermal stats event cb\0".as_ptr()) as *const u8));
    }
}

// source line 491
unsafe extern "C" fn target_if_fwol_unregister_thermal_throttle_handler(mut psoc: *mut wlan_objmgr_psoc) {
    let mut status: u32 = wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((45 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Failed to unregister thermal stats event cb\0".as_ptr()) as *const u8));
    }
}

// source line 524
unsafe extern "C" fn target_if_fwol_set_mdns_config(mut psoc: *mut wlan_objmgr_psoc, mut mdns_info: *mut mdns_config_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_fwol_set_mdns_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_send_set_mdns_config_cmd(wmi_handle, mdns_info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set mDNS Config %d\0".as_ptr()) as *const u8), ((b"target_if_fwol_set_mdns_config\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 544
unsafe extern "C" fn target_if_fwol_register_mdns_tx_ops(mut tx_ops: *mut wlan_fwol_tx_ops) {
    (*(tx_ops)).set_mdns_config = Some(target_if_fwol_set_mdns_config);
}

// source line 556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_fwol_register_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    target_if_fwol_register_elna_event_handler(psoc, arg);
    target_if_fwol_register_thermal_throttle_handler(psoc);
    return (0 as u32);
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_fwol_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    target_if_fwol_unregister_thermal_throttle_handler(psoc);
    target_if_fwol_unregister_elna_event_handler(psoc, arg);
    return (0 as u32);
}

// source line 575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_fwol_register_tx_ops(mut tx_ops: *mut wlan_fwol_tx_ops) -> u32 {
    target_if_fwol_register_elna_tx_ops(tx_ops);
    target_if_fwol_register_dscp_up_tx_ops(tx_ops);
    target_if_fwol_register_mdns_tx_ops(tx_ops);
    target_if_fwol_register_thermal_stats_tx_ops(tx_ops);
    (*(tx_ops)).reg_evt_handler = Some(target_if_fwol_register_event_handler);
    (*(tx_ops)).unreg_evt_handler = Some(target_if_fwol_unregister_event_handler);
    return (0 as u32);
}

