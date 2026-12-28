// ===========================================================================
// LAYER 1: Module Core Logic — target_if_tdls
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/tdls/src/target_if_tdls.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 38
#[inline(always)]
unsafe extern "C" fn target_if_tdls_get_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_tdls_rx_ops {
    return (((&raw mut (*(((*(psoc)).soc_cb).rx_ops)).tdls_rx_ops)) as *mut wlan_lmac_if_tdls_rx_ops);
}

// source line 44
unsafe extern "C" fn target_if_tdls_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut tdls_rx_ops: *mut wlan_lmac_if_tdls_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tdls_rx_ops);
    let mut info: tdls_event_info = core::mem::zeroed::<tdls_event_info>();
    let mut status: u32 = 0 as u32;
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_tdls_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_tdls_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_tdls_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wmi_extract_vdev_tdls_ev_param(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (info))) as *mut tdls_event_info))) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract wmi tdls event\0".as_ptr()) as *const u8), ((b"target_if_tdls_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    tdls_rx_ops = target_if_tdls_get_rx_ops(psoc);
    if ((!(tdls_rx_ops).is_null()) && (((*(tdls_rx_ops)).tdls_ev_handler).is_some())) {
        status = (((*(tdls_rx_ops)).tdls_ev_handler).unwrap_unchecked())(psoc, (((&raw mut (info))) as *mut tdls_event_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to handle tdls event\0".as_ptr()) as *const u8), ((b"target_if_tdls_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_tdls_update_fw_state(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut tdls_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut tdls_state: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_tdls_update_fw_state\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((2 as i32)) as u32)) == ((*(param)).tdls_state)) {
        tdls_state = (((1 as i32)) as u32);
    } else {
        if (((((((3 as i32)) as u32)) == ((*(param)).tdls_state))) || ((((((4 as i32)) as u32)) == ((*(param)).tdls_state)))) {
            tdls_state = (((4 as i32)) as u32);
        } else {
            tdls_state = (0 as u32);
        }
    }
    status = wmi_unified_update_fw_tdls_state_cmd(wmi_handle, param, tdls_state);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"vdev_id %d\0".as_ptr()) as *const u8), (*(param)).vdev_id);
    return status;
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_tdls_set_offchan_mode(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut tdls_channel_switch_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_tdls_set_offchan_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_set_tdls_offchan_mode_cmd(wmi_handle, params);
    return status;
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_tdls_register_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_tdls_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_register_event(wmi_handle, (((112 as i32)) as u32), Some(target_if_tdls_event_handler));
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_tdls_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_tdls_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_unregister_event(wmi_handle, (((112 as i32)) as u32));
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_tdls_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut tdls_txops: *mut wlan_lmac_if_tdls_tx_ops = (((&raw mut (*(tx_ops)).tdls_tx_ops)) as *mut wlan_lmac_if_tdls_tx_ops);
    (*(tdls_txops)).update_fw_state = Some(target_if_tdls_update_fw_state);
    (*(tdls_txops)).set_offchan_mode = Some(target_if_tdls_set_offchan_mode);
    (*(tdls_txops)).tdls_reg_ev_handler = Some(target_if_tdls_register_event_handler);
    (*(tdls_txops)).tdls_unreg_ev_handler = Some(target_if_tdls_unregister_event_handler);
    return (0 as u32);
}

