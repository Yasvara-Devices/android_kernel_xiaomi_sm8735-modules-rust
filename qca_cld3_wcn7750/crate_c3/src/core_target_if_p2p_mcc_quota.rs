// ===========================================================================
// LAYER 1: Module Core Logic — target_if_p2p_mcc_quota
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/p2p/src/target_if_p2p_mcc_quota.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
unsafe extern "C" fn target_if_mcc_quota_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut event_info: *mut mcc_quota_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mcc_quota_info);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    let mut p2p_rx_ops: *mut wlan_lmac_if_p2p_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_rx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"scn:%pK, data:%pK, datalen:%d\0".as_ptr()) as *const u8), scn, data, datalen);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_mcc_quota_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mcc_quota_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_if_mcc_quota_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event_info = ((__qdf_mem_malloc((40u64), ((b"target_if_mcc_quota_event_handler\0".as_ptr()) as *const u8), (((69 as i32)) as u32))) as *mut mcc_quota_info);
    if (!(!(event_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (wmi_extract_mcc_quota_ev_param(wmi_handle, ((data) as *mut core::ffi::c_void), event_info)) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to extract mcc quota event\0".as_ptr()) as *const u8), ((b"target_if_mcc_quota_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get soc rx ops\0".as_ptr()) as *const u8), ((b"target_if_mcc_quota_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    p2p_rx_ops = (((&raw mut (*(rx_ops)).p2p)) as *mut wlan_lmac_if_p2p_rx_ops);
    if ((*(p2p_rx_ops)).mcc_quota_ev_handler).is_some() {
        status = (((*(p2p_rx_ops)).mcc_quota_ev_handler).unwrap_unchecked())(psoc, event_info);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"quota event handler, status:%d\0".as_ptr()) as *const u8), status);
        }
    } else {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"no valid mcc quota event handler\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(status);
}

// source line 108
unsafe extern "C" fn target_if_register_mcc_quota_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut reg: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_register_mcc_quota_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if reg {
        status = wmi_unified_register_event_handler(wmi_handle, (((258 as i32)) as u32), Some(target_if_mcc_quota_event_handler), (((2 as i32)) as u8));
        __qdf_trace_noop((((73 as i32)) as u32), ((b"wmi register mcc_quota event handle, status:%d\0".as_ptr()) as *const u8), status);
    } else {
        status = wmi_unified_unregister_event_handler(wmi_handle, (((258 as i32)) as u32));
        __qdf_trace_noop((((73 as i32)) as u32), ((b"wmi unregister mcc_quota event handle, status:%d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mcc_quota_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    let mut p2p_tx_ops: *mut wlan_lmac_if_p2p_tx_ops = (((&raw mut (*(tx_ops)).p2p)) as *mut wlan_lmac_if_p2p_tx_ops);
    (*(p2p_tx_ops)).reg_mcc_quota_ev_handler = Some(target_if_register_mcc_quota_event_handler);
}

