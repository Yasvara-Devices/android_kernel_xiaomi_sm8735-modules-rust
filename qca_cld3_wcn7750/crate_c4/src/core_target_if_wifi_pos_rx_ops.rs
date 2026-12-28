// ===========================================================================
// LAYER 1: Module Core Logic — target_if_wifi_pos_rx_ops
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/src/target_if_wifi_pos_rx_ops.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
unsafe extern "C" fn target_if_wifi_pos_get_rxops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_wifi_pos_rx_ops {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: passed psoc is NULL\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_get_rxops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    }
    rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_get_rxops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    }
    return (((&raw mut (*(rx_ops)).wifi_pos_rx_ops)) as *mut wlan_lmac_if_wifi_pos_rx_ops);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wifi_pos_oem_rsp_ev_handler(mut scn: *mut core::ffi::c_void, mut data_buf: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ring_idx: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut cookie: u32 = (0 as u32);
    let mut indirect: *mut wmi_host_oem_indirect_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_oem_indirect_data);
    let mut oem_rsp: oem_data_rsp = { let mut __init: oem_data_rsp = core::mem::zeroed();
__init.rsp_len_1 = (0 as u32);
__init };
    let mut priv_obj: *mut wifi_pos_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wifi_pos_rx_ops: *mut wlan_lmac_if_wifi_pos_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    let mut oem_resp_param: wmi_oem_response_param = { let mut __init: wmi_oem_response_param = core::mem::zeroed();
__init.num_data1 = (0 as u32);
__init };
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_oem_rsp_ev_handler\0".as_ptr()) as *const u8));
        return (28 as i32);
    }
    wlan_objmgr_psoc_get_ref(psoc, (((41 as i32)) as u32));
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_oem_rsp_ev_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        return (28 as i32);
    }
    priv_obj = wifi_pos_get_psoc_priv_obj(wifi_pos_get_psoc());
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_oem_rsp_ev_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        return (28 as i32);
    }
    wifi_pos_rx_ops = target_if_wifi_pos_get_rxops(psoc);
    if (((!(!(wifi_pos_rx_ops).is_null()))) || ((!(((*(wifi_pos_rx_ops)).oem_rsp_event_rx).is_some())))) {
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac callbacks not registered\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_oem_rsp_ev_handler\0".as_ptr()) as *const u8));
        return (28 as i32);
    }
    ret = ((wmi_extract_oem_response_param(wmi_handle, ((data_buf) as *mut core::ffi::c_void), (((&raw mut (oem_resp_param))) as *mut wmi_oem_response_param))) as i32);
    (oem_rsp).rsp_len_1 = (oem_resp_param).num_data1;
    (oem_rsp).data_1 = (oem_resp_param).data_1;
    if ((oem_resp_param).num_data2) != 0 {
        (oem_rsp).rsp_len_2 = (oem_resp_param).num_data2;
        (oem_rsp).data_2 = (oem_resp_param).data_2;
    }
    indirect = (((&raw mut (oem_resp_param).indirect_data)) as *mut wmi_host_oem_indirect_data);
    status = target_if_wifi_pos_get_indirect_data(priv_obj, indirect, (((&raw mut (oem_rsp))) as *mut oem_data_rsp), (((&raw mut (cookie))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get indirect data failed status: %d\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_oem_rsp_ev_handler\0".as_ptr()) as *const u8), status);
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        return (4 as i32);
    }
    ret = (((*(wifi_pos_rx_ops)).oem_rsp_event_rx).unwrap_unchecked())(psoc, (((&raw mut (oem_rsp))) as *mut oem_data_rsp));
    if !(indirect).is_null() {
        ring_idx = (((((*(indirect)).pdev_id).wrapping_sub((((1 as i32)) as u32)))) as u8);
    }
    status = target_if_wifi_pos_replenish_ring(priv_obj, ring_idx, (oem_rsp).vaddr, cookie);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: replenish failed status: %d\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_oem_rsp_ev_handler\0".as_ptr()) as *const u8), status);
        ret = (16 as i32);
    }
    wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
    return ret;
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_oem_cap_ev_handler(mut scn: *mut core::ffi::c_void, mut buf: *mut u8, mut len: u32) -> i32 {
    return (0 as i32);
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_oem_meas_rpt_ev_handler(mut scn: *mut core::ffi::c_void, mut buf: *mut u8, mut len: u32) -> i32 {
    return (0 as i32);
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_oem_err_rpt_ev_handler(mut scn: *mut core::ffi::c_void, mut buf: *mut u8, mut len: u32) -> i32 {
    return (0 as i32);
}

// source line 158
unsafe extern "C" fn target_if_wifi_pos_get_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_wifi_pos_rx_ops {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_get_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    }
    return (((&raw mut (*(rx_ops)).wifi_pos_rx_ops)) as *mut wlan_lmac_if_wifi_pos_rx_ops);
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wifi_pos_pasn_peer_create_ev_handler(mut scn: *mut core::ffi::c_void, mut buf: *mut u8, mut len: u32) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_wifi_pos_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    let mut data: *mut wifi_pos_pasn_peer_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_pasn_peer_data);
    let mut status: u32 = 0 as u32;
    data = ((__qdf_mem_malloc((388u64), ((b"target_if_wifi_pos_pasn_peer_create_ev_handler\0".as_ptr()) as *const u8), (((181 as i32)) as u32))) as *mut wifi_pos_pasn_peer_data);
    if (!(!(data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_pasn_peer_create_ev_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_objmgr_psoc_get_ref(psoc, (((41 as i32)) as u32));
    if (!((wlan_psoc_nif_fw_ext2_cap_get(psoc, (((64 as i32)) as u32))) != 0)) {
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Firmware doesn't support Peer delete all\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_pasn_peer_create_ev_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_pasn_peer_create_req(wmi_handle, ((buf) as *mut core::ffi::c_void), data);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extract PASN peer create failed\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_pasn_peer_create_ev_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    rx_ops = target_if_wifi_pos_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).wifi_pos_ranging_peer_create_cb).is_some())))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_pasn_peer_create_ev_handler\0".as_ptr()) as *const u8), (if (!(!(rx_ops).is_null())) { ((b"rx_ops\0".as_ptr()) as *mut u8) } else { ((b"rx_ops_cb\0".as_ptr()) as *mut u8) }));
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (((*(rx_ops)).wifi_pos_ranging_peer_create_cb).unwrap_unchecked())(psoc, (((&raw mut (*(data)).peer_info)) as *mut wlan_pasn_request), (*(data)).vdev_id, (*(data)).num_peers);
    wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wifi_pos_pasn_peer_delete_ev_handler(mut scn: *mut core::ffi::c_void, mut buf: *mut u8, mut len: u32) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_wifi_pos_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    let mut data: *mut wifi_pos_pasn_peer_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_pasn_peer_data);
    let mut status: u32 = 0 as u32;
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_pasn_peer_delete_ev_handler\0".as_ptr()) as *const u8));
        return (28 as i32);
    }
    wlan_objmgr_psoc_get_ref(psoc, (((41 as i32)) as u32));
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_pasn_peer_delete_ev_handler\0".as_ptr()) as *const u8));
        return (28 as i32);
    }
    data = ((__qdf_mem_malloc((388u64), ((b"target_if_wifi_pos_pasn_peer_delete_ev_handler\0".as_ptr()) as *const u8), (((262 as i32)) as u32))) as *mut wifi_pos_pasn_peer_data);
    if (!(!(data).is_null())) {
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        return (2 as i32);
    }
    status = wmi_extract_pasn_peer_delete_req(wmi_handle, ((buf) as *mut core::ffi::c_void), data);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extract PASN peer delete failed\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_pasn_peer_delete_ev_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
        return (29 as i32);
    }
    rx_ops = target_if_wifi_pos_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).wifi_pos_ranging_peer_delete_cb).is_some())))) {
        qdf_trace_msg((((37 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"target_if_wifi_pos_pasn_peer_delete_ev_handler\0".as_ptr()) as *const u8), (if (!(!(rx_ops).is_null())) { ((b"rx_ops\0".as_ptr()) as *mut u8) } else { ((b"rx_ops_cb\0".as_ptr()) as *mut u8) }));
        wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
        __qdf_mem_free(((data) as *mut core::ffi::c_void));
        return (29 as i32);
    }
    (((*(rx_ops)).wifi_pos_ranging_peer_delete_cb).unwrap_unchecked())(psoc, (((&raw mut (*(data)).peer_info)) as *mut wlan_pasn_request), (*(data)).vdev_id, (*(data)).num_peers);
    wlan_objmgr_psoc_release_ref(psoc, (((41 as i32)) as u32));
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    return (0 as i32);
}

