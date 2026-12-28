// ===========================================================================
// LAYER 1: Module Core Logic — target_if_mlo_mgr
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlo_mgr/src/target_if_mlo_mgr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
unsafe extern "C" fn target_if_mlo_link_set_active_resp_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlo_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_rx_ops);
    let mut resp: mlo_link_set_active_resp = core::mem::zeroed::<mlo_link_set_active_resp>();
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_set_active_resp_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_set_active_resp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_mlo_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).process_link_set_active_resp).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_set_active_resp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_set_active_resp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_zero((((((&raw mut (resp))) as *mut mlo_link_set_active_resp)) as *mut core::ffi::c_void), (((56u64)) as u32));
    if ((wmi_extract_mlo_link_set_active_resp(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (resp))) as *mut mlo_link_set_active_resp))) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract mlo link set active resp\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_set_active_resp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(rx_ops)).trace_link_set_active_cb).is_some() {
        (((*(rx_ops)).trace_link_set_active_cb).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_set_active_param), (((&raw mut (resp))) as *mut mlo_link_set_active_resp));
    }
    status = (((*(rx_ops)).process_link_set_active_resp).unwrap_unchecked())(psoc, (((&raw mut (resp))) as *mut mlo_link_set_active_resp));
    return qdf_status_to_os_return(status);
}

// source line 94
unsafe extern "C" fn target_if_mlo_link_removal_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut mlo_rx_ops: *mut wlan_lmac_if_mlo_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_rx_ops);
    let mut status: u32 = 0 as u32;
    let mut evt_params: mlo_link_removal_evt_params = core::mem::zeroed::<mlo_link_removal_evt_params>();
    '__lbl_exit: {
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_removal_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_removal_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mlo_rx_ops = target_if_mlo_get_rx_ops(psoc);
        if (((!(!(mlo_rx_ops).is_null()))) || ((!(((*(mlo_rx_ops)).mlo_link_removal_handler).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_removal_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_removal_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_extract_mlo_link_removal_evt_fixed_param(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (evt_params))) as *mut mlo_link_removal_evt_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract fixed param, ret = %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_removal_event_handler\0".as_ptr()) as *const u8), status);
            break '__lbl_exit;
        }
        status = wmi_extract_mlo_link_removal_tbtt_update(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (evt_params).tbtt_info)) as *mut mlo_link_removal_tbtt_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract TBTT update TLV, ret = %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_removal_event_handler\0".as_ptr()) as *const u8), status);
            break '__lbl_exit;
        }
        status = (((*(mlo_rx_ops)).mlo_link_removal_handler).unwrap_unchecked())(psoc, (((&raw mut (evt_params))) as *mut mlo_link_removal_evt_params));
    } // label: exit
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 207
unsafe extern "C" fn target_if_mlo_tlt_selection_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    return qdf_status_to_os_return((0 as u32));
}

// source line 215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_extract_mlo_link_removal_info_mgmt_rx(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut rx_event: *mut mgmt_rx_event_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut link_removal_info: *mut mgmt_rx_mlo_link_removal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_mlo_link_removal_info);
    if (!(!(rx_event).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rx_event\0".as_ptr()) as *const u8), ((b"target_if_extract_mlo_link_removal_info_mgmt_rx\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(rx_event)).link_removal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_mlo_link_removal_info);
    if (!(((*(rx_event)).num_link_removal_info) != 0)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Link removal TLVs are not present\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    link_removal_info = ((__qdf_mem_malloc((((((*(rx_event)).num_link_removal_info) as u64)).wrapping_mul((4u64))), ((b"target_if_extract_mlo_link_removal_info_mgmt_rx\0".as_ptr()) as *const u8), (((240 as i32)) as u32))) as *mut mgmt_rx_mlo_link_removal_info);
    if (!(!(link_removal_info).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't allocate memory for link_removal_info\0".as_ptr()) as *const u8), ((b"target_if_extract_mlo_link_removal_info_mgmt_rx\0".as_ptr()) as *const u8));
        (*(rx_event)).num_link_removal_info = (0 as i32);
        return (((2 as i32)) as u32);
    }
    status = wmi_extract_mgmt_rx_mlo_link_removal_info(wmi_handle, evt_buf, link_removal_info, (*(rx_event)).num_link_removal_info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract link removal TLVs\0".as_ptr()) as *const u8), ((b"target_if_extract_mlo_link_removal_info_mgmt_rx\0".as_ptr()) as *const u8));
        (*(rx_event)).num_link_removal_info = (0 as i32);
        __qdf_mem_free(((link_removal_info) as *mut core::ffi::c_void));
        return status;
    }
    (*(rx_event)).link_removal_info = link_removal_info;
    return (0 as u32);
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mlo_register_trace_link_set_active_cb(mut psoc: *mut wlan_objmgr_psoc, mut trace_link_set_active_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_set_active_param, *mut mlo_link_set_active_resp)>) {
    let mut mlo_rx_ops: *mut wlan_lmac_if_mlo_rx_ops = target_if_mlo_get_rx_ops(psoc);
    if (!(!(mlo_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_rx_ops null\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_trace_link_set_active_cb\0".as_ptr()) as *const u8));
        return;
    }
    (*(mlo_rx_ops)).trace_link_set_active_cb = trace_link_set_active_cb;
}

// source line 282
unsafe extern "C" fn target_if_send_mlo_link_switch_cnf_cmd(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut wlan_mlo_link_switch_cnf) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_if_send_mlo_link_switch_cnf_cmd\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(params).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: params is null\0".as_ptr()) as *const u8), ((b"target_if_send_mlo_link_switch_cnf_cmd\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_if_send_mlo_link_switch_cnf_cmd\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_send_mlo_link_switch_req_cnf_cmd(wmi_handle, params);
}

// source line 307
unsafe extern "C" fn target_if_mlo_link_state_switch_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut mlo_rx_ops: *mut wlan_lmac_if_mlo_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_rx_ops);
    let mut evt_params: mlo_link_switch_state_info = core::mem::zeroed::<mlo_link_switch_state_info>();
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_switch_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_switch_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_switch_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mlo_rx_ops = target_if_mlo_get_rx_ops(psoc);
        if (((!(!(mlo_rx_ops).is_null()))) || ((!(((*(mlo_rx_ops)).mlo_link_state_switch_event_handler).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_switch_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_extract_mlo_link_state_switch_evt(wmi_handle, ((data) as *mut core::ffi::c_void), ((datalen) as u8), (((&raw mut (evt_params))) as *mut mlo_link_switch_state_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract link state switch params\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_switch_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        status = (((*(mlo_rx_ops)).mlo_link_state_switch_event_handler).unwrap_unchecked())(psoc, (((&raw mut (evt_params))) as *mut mlo_link_switch_state_info));
    } // label: exit
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 354
unsafe extern "C" fn target_if_mlo_link_switch_request_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut mlo_rx_ops: *mut wlan_lmac_if_mlo_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_rx_ops);
    let mut status: u32 = 0 as u32;
    let mut req: wlan_mlo_link_switch_req = core::mem::zeroed::<wlan_mlo_link_switch_req>();
    '__lbl_exit: {
        req = { let mut __init: wlan_mlo_link_switch_req = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_switch_request_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_switch_request_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mlo_rx_ops = target_if_mlo_get_rx_ops(psoc);
        if (((!(!(mlo_rx_ops).is_null()))) || ((!(((*(mlo_rx_ops)).mlo_link_switch_request_handler).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_switch_request_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_switch_request_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_extract_mlo_link_switch_request_evt(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (req))) as *mut wlan_mlo_link_switch_req));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract fixed param, ret = %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_switch_request_event_handler\0".as_ptr()) as *const u8), status);
            break '__lbl_exit;
        }
        status = (((*(mlo_rx_ops)).mlo_link_switch_request_handler).unwrap_unchecked())(psoc, (((((&raw mut (req))) as *mut wlan_mlo_link_switch_req)) as *mut core::ffi::c_void));
    } // label: exit
    return ((status) as i32);
    0 as i32
}

// source line 402
#[inline(always)]
unsafe extern "C" fn target_if_mlo_register_link_switch_cnf_handler(mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops) {
    (*(mlo_tx_ops)).send_mlo_link_switch_cnf_cmd = Some(target_if_send_mlo_link_switch_cnf_cmd);
}

// source line 409
unsafe extern "C" fn target_if_mlo_register_link_switch_event_handler(mut wmi_handle: *mut wmi_unified) -> u32 {
    let mut status: u32 = wmi_unified_register_event_handler(wmi_handle, (((252 as i32)) as u32), Some(target_if_mlo_link_switch_request_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Register event:%d failed\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_link_switch_event_handler\0".as_ptr()) as *const u8), (252 as i32));
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((253 as i32)) as u32), Some(target_if_mlo_link_state_switch_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Register event:%d failed\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_link_switch_event_handler\0".as_ptr()) as *const u8), (253 as i32));
    }
    return status;
}

// source line 434
#[inline(always)]
unsafe extern "C" fn target_if_mlo_unregister_link_switch_event_handler(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_unregister_event(wmi_handle, (((252 as i32)) as u32));
}

// source line 481
unsafe extern "C" fn target_if_mlo_link_disable_request_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut mlo_rx_ops: *mut wlan_lmac_if_mlo_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_rx_ops);
    let mut status: u32 = 0 as u32;
    let mut evt_params: mlo_link_disable_request_evt_params = core::mem::zeroed::<mlo_link_disable_request_evt_params>();
    '__lbl_exit: {
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_disable_request_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_disable_request_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mlo_rx_ops = target_if_mlo_get_rx_ops(psoc);
        if (((!(!(mlo_rx_ops).is_null()))) || ((!(((*(mlo_rx_ops)).mlo_link_disable_request_handler).is_some())))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_disable_request_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_disable_request_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_extract_mlo_link_disable_request_evt(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (evt_params))) as *mut mlo_link_disable_request_evt_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract fixed param, ret = %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_disable_request_event_handler\0".as_ptr()) as *const u8), status);
            break '__lbl_exit;
        }
        status = (((*(mlo_rx_ops)).mlo_link_disable_request_handler).unwrap_unchecked())(psoc, (((((&raw mut (evt_params))) as *mut mlo_link_disable_request_evt_params)) as *mut core::ffi::c_void));
    } // label: exit
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 535
unsafe extern "C" fn target_if_mlo_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_register_event(wmi_handle, (((249 as i32)) as u32), Some(target_if_mlo_link_removal_event_handler));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't register handler for Link removal WMI event %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_event_handler\0".as_ptr()) as *const u8), status);
    }
    status = wmi_unified_register_event(wmi_handle, (((250 as i32)) as u32), Some(target_if_mlo_tlt_selection_event_handler));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't register handler for 3 Link mlo tlt WMI event %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_event_handler\0".as_ptr()) as *const u8), status);
    }
    status = wmi_unified_register_event_handler(wmi_handle, (((248 as i32)) as u32), Some(target_if_mlo_link_set_active_resp_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Register mlo link set active resp cb errcode %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_event_handler\0".as_ptr()) as *const u8), status);
        if ((status) == ((((11 as i32)) as u32))) {
            status = (0 as u32);
        }
    }
    target_if_mlo_register_vdev_tid_to_link_map_event(wmi_handle);
    target_if_mlo_register_mlo_link_state_info_event(wmi_handle);
    status = wmi_unified_register_event_handler(wmi_handle, (((251 as i32)) as u32), Some(target_if_mlo_link_disable_request_event_handler), (((2 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't register handler for link disable request WMI event %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_event_handler\0".as_ptr()) as *const u8), status);
        if ((status) == ((((11 as i32)) as u32))) {
            status = (0 as u32);
        }
    }
    status = target_if_mlo_register_link_switch_event_handler(wmi_handle);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't register handler for link switch WMI event %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_event_handler\0".as_ptr()) as *const u8), status);
        if ((status) == ((((11 as i32)) as u32))) {
            status = (0 as u32);
        }
    }
    return status;
}

// source line 612
unsafe extern "C" fn target_if_mlo_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mlo_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlo_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(wmi_handle, (((248 as i32)) as u32));
    wmi_unified_unregister_event(wmi_handle, (((249 as i32)) as u32));
    wmi_unified_unregister_event(wmi_handle, (((250 as i32)) as u32));
    target_if_mlo_unregister_vdev_tid_to_link_map_event(wmi_handle);
    target_if_mlo_unregister_mlo_link_state_info_event(wmi_handle);
    wmi_unified_unregister_event(wmi_handle, (((251 as i32)) as u32));
    target_if_mlo_unregister_link_switch_event_handler(wmi_handle);
    return (0 as u32);
}

// source line 655
unsafe extern "C" fn target_if_mlo_link_set_active(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut mlo_link_set_active_param) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlo_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_rx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_set_active\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    rx_ops = target_if_mlo_get_rx_ops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops NULL\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_set_active\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null handle\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_set_active\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_send_mlo_link_set_active_cmd(wmi_handle, param);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi mlo link set active send failed: %d\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_set_active\0".as_ptr()) as *const u8), ret);
    } else {
        if ((*(rx_ops)).trace_link_set_active_cb).is_some() {
            (((*(rx_ops)).trace_link_set_active_cb).unwrap_unchecked())(psoc, param, (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_set_active_resp));
        }
    }
    return ret;
}

// source line 687
unsafe extern "C" fn target_if_mlo_vdev_tid_to_link_map_event_handler(mut scn: *mut core::ffi::c_void, mut event_buff: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut event: mlo_vdev_host_tid_to_link_map_resp = { let mut __init: mlo_vdev_host_tid_to_link_map_resp = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlo_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_rx_ops);
    let mut status: u32 = 0 as u32;
    if (!(!(event_buff).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received NULL event ptr from FW\0".as_ptr()) as *const u8), ((b"target_if_mlo_vdev_tid_to_link_map_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_mlo_vdev_tid_to_link_map_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_mlo_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).process_mlo_vdev_tid_to_link_map_event).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mlo_vdev_tid_to_link_map_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlo_vdev_tid_to_link_map_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wmi_extract_mlo_vdev_tid_to_link_map_event(wmi_handle, ((event_buff) as *mut core::ffi::c_void), (((&raw mut (event))) as *mut mlo_vdev_host_tid_to_link_map_resp))) != 0 {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract TID-to-link mapping event\0".as_ptr()) as *const u8), ((b"target_if_mlo_vdev_tid_to_link_map_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = (((*(rx_ops)).process_mlo_vdev_tid_to_link_map_event).unwrap_unchecked())(psoc, (((&raw mut (event))) as *mut mlo_vdev_host_tid_to_link_map_resp));
    return qdf_status_to_os_return(status);
}

// source line 730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mlo_register_vdev_tid_to_link_map_event(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_register_event_handler(wmi_handle, (((268 as i32)) as u32), Some(target_if_mlo_vdev_tid_to_link_map_event_handler), (((2 as i32)) as u8));
}

// source line 739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mlo_unregister_vdev_tid_to_link_map_event(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_unregister_event_handler(wmi_handle, (((268 as i32)) as u32));
}

// source line 746
unsafe extern "C" fn target_if_mlo_link_state_info_event_handler(mut scn: *mut core::ffi::c_void, mut event_buff: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    let mut mlo_rx_ops: *mut wlan_lmac_if_mlo_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_rx_ops);
    let mut event: ml_link_state_info_event = { let mut __init: ml_link_state_info_event = core::mem::zeroed();
__init.status = (0 as u32);
__init };
    if (!(!(event_buff).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received NULL event ptr from FW\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_info_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_info_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mlo_rx_ops = target_if_mlo_get_rx_ops(psoc);
    if (((!(!(mlo_rx_ops).is_null()))) || ((!(((*(mlo_rx_ops)).process_mlo_link_state_info_event).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback not registered\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_info_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_info_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wmi_extract_mlo_link_state_info_event(wmi_handle, ((event_buff) as *mut core::ffi::c_void), (((&raw mut (event))) as *mut ml_link_state_info_event))) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract link status event\0".as_ptr()) as *const u8), ((b"target_if_mlo_link_state_info_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = (((*(mlo_rx_ops)).process_mlo_link_state_info_event).unwrap_unchecked())(psoc, (((&raw mut (event))) as *mut ml_link_state_info_event));
    return qdf_status_to_os_return(status);
}

// source line 788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mlo_register_mlo_link_state_info_event(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_register_event_handler(wmi_handle, (((272 as i32)) as u32), Some(target_if_mlo_link_state_info_event_handler), (((2 as i32)) as u8));
}

// source line 797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mlo_unregister_mlo_link_state_info_event(mut wmi_handle: *mut wmi_unified) {
    wmi_unified_unregister_event_handler(wmi_handle, (((272 as i32)) as u32));
}

// source line 813
#[inline(always)]
unsafe extern "C" fn target_if_fill_provisioned_links(mut params: *mut wmi_host_tid_to_link_map_params, mut t2lm: *mut wlan_t2lm_info) {
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(params)).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset(((*(params)).num_dir) as isize))).t2lm_provisioned_links)) as *mut [u16; 8])) as *mut core::ffi::c_void), (((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut [u16; 8])) as *const core::ffi::c_void), (((16 as u64)) as u32));
}

// source line 830
#[inline(always)]
unsafe extern "C" fn target_if_fill_timer(mut params: *mut wmi_host_tid_to_link_map_params, mut t2lm: *mut wlan_t2lm_info) {
    if (*(t2lm)).mapping_switch_time_present {
        (*(params)).mapping_switch_time = (*(t2lm)).mapping_switch_time;
    }
    if (*(t2lm)).expected_duration_present {
        (*(params)).expected_duration = (*(t2lm)).expected_duration;
    }
}

// source line 858
unsafe extern "C" fn target_if_mlo_send_tid_to_link_mapping(mut vdev: *mut wlan_objmgr_vdev, mut t2lm: *mut wlan_t2lm_info) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut params: wmi_host_tid_to_link_map_params = { let mut __init: wmi_host_tid_to_link_map_params = core::mem::zeroed();
__init.pdev_id = (0 as u8);
__init };
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut tid: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_if_mlo_send_tid_to_link_mapping\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_if_mlo_send_tid_to_link_mapping\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (params).pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    qdf_mem_copy((((((&raw mut (params).peer_macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((*(vdev)).vdev_objmgr).bss_peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    __qdf_trace_noop((((153 as i32)) as u32), ((b"Fill T2LM WMI info for peer: %pM pdev_id:%d\0".as_ptr()) as *const u8), (((&raw mut (params).peer_macaddr)) as *mut u8), (((params).pdev_id) as i32));
    ((*((((&raw mut (params).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset(((params).num_dir) as isize))).direction = (*(t2lm)).direction;
    ((*((((&raw mut (params).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset(((params).num_dir) as isize))).default_link_mapping = (*(t2lm)).default_link_mapping;
    if (!(((*((((&raw mut (params).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset(((params).num_dir) as isize))).default_link_mapping)) {
        target_if_fill_provisioned_links((((&raw mut (params))) as *mut wmi_host_tid_to_link_map_params), t2lm);
    }
    target_if_fill_timer((((&raw mut (params))) as *mut wmi_host_tid_to_link_map_params), t2lm);
    __qdf_trace_noop((((153 as i32)) as u32), ((b"mapping_switch_time_present %d MST %d\0".as_ptr()) as *const u8), (((*(t2lm)).mapping_switch_time_present) as i32), (((params).mapping_switch_time) as i32));
    __qdf_trace_noop((((153 as i32)) as u32), ((b"expected_switch_time_present %d EDT %d\0".as_ptr()) as *const u8), (((*(t2lm)).expected_duration_present) as i32), (params).expected_duration);
    __qdf_trace_noop((((153 as i32)) as u32), ((b"num_dir:%d direction:%d default_link_mapping:%d\0".as_ptr()) as *const u8), (((params).num_dir) as i32), ((*((((&raw mut (params).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset(((params).num_dir) as isize))).direction, ((((*((((&raw mut (params).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset(((params).num_dir) as isize))).default_link_mapping) as i32));
    {
        tid = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
            if !(((tid) < ((8 as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((153 as i32)) as u32), ((b"tid:%d hw_link_map:%x ieee_link_map:%x\0".as_ptr()) as *const u8), tid, (((*((((&raw mut ((*((((&raw mut (params).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset(((params).num_dir) as isize))).t2lm_provisioned_links)) as *mut u16)).wrapping_offset((tid) as isize))) as i32), (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((tid) as isize))) as i32));
        }
    }
    { let __lp = ((&raw mut (params).num_dir)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    status = wmi_send_mlo_peer_tid_to_link_map_cmd(wmi_handle, (((&raw mut (params))) as *mut wmi_host_tid_to_link_map_params), ((1 as i32)) != 0);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((153 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send T2LM WMI command for pdev_id:%d peer_mac: %pM\0".as_ptr()) as *const u8), ((b"target_if_mlo_send_tid_to_link_mapping\0".as_ptr()) as *const u8), (((params).pdev_id) as i32), (((&raw mut (params).peer_macaddr)) as *mut u8));
        return status;
    }
    return status;
}

// source line 925
unsafe extern "C" fn target_if_request_ml_link_state_info(mut psoc: *mut wlan_objmgr_psoc, mut cmd: *mut mlo_link_state_cmd_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut params: wmi_host_link_state_params = { let mut __init: wmi_host_link_state_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_if_request_ml_link_state_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_if_request_ml_link_state_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd is null\0".as_ptr()) as *const u8), ((b"target_if_request_ml_link_state_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (params).vdev_id = (*(cmd)).vdev_id;
    qdf_mem_copy((((((&raw mut (params).mld_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(cmd)).mld_mac)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = wmi_send_mlo_link_state_request_cmd(wmi_handle, (((&raw mut (params))) as *mut wmi_host_link_state_params));
    return status;
}

// source line 986
unsafe extern "C" fn target_if_mlo_send_wsi_link_info_cmd(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut mlo_wsi_link_stats) -> u32 {
    return (0 as u32);
}

// source line 993
unsafe extern "C" fn target_if_send_link_set_bss_params_cmd(mut psoc: *mut wlan_objmgr_psoc, mut cmd: *mut mlo_link_bss_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut params: wmi_host_link_bss_params = { let mut __init: wmi_host_link_bss_params = core::mem::zeroed();
__init.link_id = (0 as u8);
__init };
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_if_send_link_set_bss_params_cmd\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_if_send_link_set_bss_params_cmd\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd is null\0".as_ptr()) as *const u8), ((b"target_if_send_link_set_bss_params_cmd\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (params).link_id = (((*(cmd)).link_id) as u8);
    qdf_mem_copy((((((((((&raw mut (params).ap_mld_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (*(cmd)).ap_mld_mac)) as *mut i8)).wrapping_offset(((0 as i32)) as isize))) as *mut i8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    ((params).chan).ch_freq = (*((*(cmd)).chan)).ch_freq;
    ((params).chan).ch_cfreq1 = (*((*(cmd)).chan)).ch_cfreq1;
    ((params).chan).ch_cfreq2 = (*((*(cmd)).chan)).ch_cfreq2;
    ((params).chan).ch_phymode = (*((*(cmd)).chan)).ch_phymode;
    status = wmi_send_link_set_bss_params_cmd(wmi_handle, (((&raw mut (params))) as *mut wmi_host_link_bss_params));
    return status;
}

// source line 1028
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mlo_send_link_removal_cmd(mut psoc: *mut wlan_objmgr_psoc, mut param: *const mlo_link_removal_cmd_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mlo_send_link_removal_cmd\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null handle\0".as_ptr()) as *const u8), ((b"target_if_mlo_send_link_removal_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_send_mlo_link_removal_cmd(wmi_handle, param);
}

// source line 1048
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mlo_send_vdev_pause(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut mlo_vdev_pause) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_mlo_send_vdev_pause\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null handle\0".as_ptr()) as *const u8), ((b"target_if_mlo_send_vdev_pause\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_send_mlo_vdev_pause(wmi_handle, info);
}

// source line 1107
unsafe extern "C" fn target_if_mlo_register_peer_ptqm_migrate_send(mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops) {
}

// source line 1121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mlo_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlo_tx_ops = (((&raw mut (*(tx_ops)).mlo_ops)) as *mut wlan_lmac_if_mlo_tx_ops);
    if (!(!(mlo_tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mlo_register_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlo_tx_ops)).register_events = Some(target_if_mlo_register_event_handler);
    (*(mlo_tx_ops)).unregister_events = Some(target_if_mlo_unregister_event_handler);
    (*(mlo_tx_ops)).link_set_active = Some(target_if_mlo_link_set_active);
    (*(mlo_tx_ops)).send_tid_to_link_mapping = Some(target_if_mlo_send_tid_to_link_mapping);
    (*(mlo_tx_ops)).send_link_removal_cmd = Some(target_if_mlo_send_link_removal_cmd);
    (*(mlo_tx_ops)).request_link_state_info_cmd = Some(target_if_request_ml_link_state_info);
    (*(mlo_tx_ops)).send_link_set_bss_params_cmd = Some(target_if_send_link_set_bss_params_cmd);
    (*(mlo_tx_ops)).send_vdev_pause = Some(target_if_mlo_send_vdev_pause);
    target_if_mlo_register_link_switch_cnf_handler(mlo_tx_ops);
    (*(mlo_tx_ops)).send_wsi_link_info_cmd = Some(target_if_mlo_send_wsi_link_info_cmd);
    target_if_mlo_register_peer_ptqm_migrate_send(mlo_tx_ops);
    return (0 as u32);
}

