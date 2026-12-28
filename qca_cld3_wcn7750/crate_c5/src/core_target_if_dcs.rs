// ===========================================================================
// LAYER 1: Module Core Logic — target_if_dcs
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dcs/src/target_if_dcs.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
unsafe extern "C" fn target_if_dcs_interference_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ev: wlan_host_dcs_event = core::mem::zeroed::<wlan_host_dcs_event>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_target_if_dcs_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_target_if_dcs_rx_ops);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_dcs_interference_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_dcs_interference_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_dcs_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).process_dcs_event).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_dcs_interference_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_dcs_interference_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((wmi_extract_dcs_interference_type(((wmi_handle) as *mut core::ffi::c_void), ((data) as *mut core::ffi::c_void), (((&raw mut (ev).dcs_param)) as *mut wlan_host_dcs_interference_param))) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract dcs interference type\0".as_ptr()) as *const u8), ((b"target_if_dcs_interference_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((ev).dcs_param).interference_type) == ((((2 as i32)) as u32)))) && (((wmi_extract_dcs_im_tgt_stats(((wmi_handle) as *mut core::ffi::c_void), ((data) as *mut core::ffi::c_void), (((&raw mut (ev).wlan_stat)) as *mut wlan_host_dcs_im_tgt_stats))) != ((0 as u32))))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract WLAN IM stats\0".as_ptr()) as *const u8), ((b"target_if_dcs_interference_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((ev).dcs_param).interference_type) == ((((4 as i32)) as u32)))) && (((wmi_extract_dcs_awgn_info(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (ev).awgn_info)) as *mut wlan_host_dcs_awgn_info))) != ((0 as u32))))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract AWGN info\0".as_ptr()) as *const u8), ((b"target_if_dcs_interference_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = (((*(rx_ops)).process_dcs_event).unwrap_unchecked())(psoc, (((&raw mut (ev))) as *mut wlan_host_dcs_event));
    return qdf_status_to_os_return(status);
}

// source line 99
unsafe extern "C" fn target_if_dcs_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret_val: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dcs_register_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_dcs_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret_val = wmi_unified_register_event_handler(wmi_handle, (((33 as i32)) as u32), Some(target_if_dcs_interference_event_handler), (0 as u8));
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register dcs interference event cb\0".as_ptr()) as *const u8), ((b"target_if_dcs_register_event_handler\0".as_ptr()) as *const u8));
    }
    return ret_val;
}

// source line 127
unsafe extern "C" fn target_if_dcs_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dcs_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_dcs_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(wmi_handle, (((33 as i32)) as u32));
    return (0 as u32);
}

// source line 157
unsafe extern "C" fn target_if_dcs_cmd_send(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u32, mut is_host_pdev_id: bool, mut dcs_enable: u32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_dcs_cmd_send\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null handle\0".as_ptr()) as *const u8), ((b"target_if_dcs_cmd_send\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_send_dcs_pdev_param(wmi_handle, pdev_id, is_host_pdev_id, dcs_enable);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi dcs cmd send failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_dcs_cmd_send\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 192
unsafe extern "C" fn target_if_send_dcs_cmd_for_vdev(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dcs_enable: u32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_send_dcs_cmd_for_vdev\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_send_dcs_cmd_for_vdev\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_send_dcs_vdev_param(wmi_handle, vdev_id, dcs_enable);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi dcs cmd send failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_send_dcs_cmd_for_vdev\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_level_dcs_is_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_vdev_level_dcs_is_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((311 as i32)) as u32));
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dcs_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut dcs_tx_ops: *mut wlan_target_if_dcs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_target_if_dcs_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dcs_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dcs_tx_ops = (((&raw mut (*(tx_ops)).dcs_tx_ops)) as *mut wlan_target_if_dcs_tx_ops);
    if (!(!(dcs_tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dcs_register_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dcs_tx_ops)).dcs_attach = Some(target_if_dcs_register_event_handler);
    (*(dcs_tx_ops)).dcs_detach = Some(target_if_dcs_unregister_event_handler);
    (*(dcs_tx_ops)).dcs_cmd_send = Some(target_if_dcs_cmd_send);
    (*(dcs_tx_ops)).dcs_cmd_send_for_vdev = Some(target_if_send_dcs_cmd_for_vdev);
    (*(dcs_tx_ops)).dcs_vdev_support = Some(target_if_vdev_level_dcs_is_supported);
    return (0 as u32);
}

