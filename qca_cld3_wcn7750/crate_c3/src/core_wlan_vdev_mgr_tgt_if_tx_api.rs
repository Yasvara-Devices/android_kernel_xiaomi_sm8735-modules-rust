// ===========================================================================
// LAYER 1: Module Core Logic — wlan_vdev_mgr_tgt_if_tx_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/src/wlan_vdev_mgr_tgt_if_tx_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 42
#[inline(always)]
unsafe extern "C" fn wlan_vdev_mlme_get_lmac_txops(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_lmac_if_mlme_tx_ops {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    return target_if_vdev_mgr_get_tx_ops(psoc);
}

// source line 53
#[inline(always)]
unsafe extern "C" fn wlan_vdev_mgr_fill_mlo_params(mut vdev_info: *mut cdp_vdev_info, mut param: *mut vdev_create_params) {
    (*(vdev_info)).mld_mac_addr = (((&raw mut (*(param)).mlo_mac)) as *mut u8);
}

// source line 69
#[inline(always)]
unsafe extern "C" fn wlan_vdev_mgr_fill_mlo_bridge_vap_params(mut vdev_info: *mut cdp_vdev_info, mut vdev: *mut wlan_objmgr_vdev) {
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_create_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_create_params) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut soc_txrx_handle: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut vdev_id: u32 = 0 as u32;
    let mut vdev_info: cdp_vdev_info = { let mut __init: cdp_vdev_info = core::mem::zeroed();
__init.vdev_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_create_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_create_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_create_send\0".as_ptr()) as *const u8), vdev_id);
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_create_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_create_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_create_send\0".as_ptr()) as *const u8), vdev_id, ((wlan_psoc_get_id(psoc)) as i32), status);
        return status;
    }
    (vdev_info).vdev_mac_addr = wlan_vdev_mlme_get_macaddr(vdev);
    (vdev_info).vdev_id = ((vdev_id) as u8);
    (vdev_info).vdev_stats_id = (*(param)).vdev_stats_id;
    (vdev_info).op_mode = wlan_util_vdev_get_cdp_txrx_opmode(vdev);
    (vdev_info).subtype = wlan_util_vdev_get_cdp_txrx_subtype(vdev);
    (vdev_info).qdf_opmode = wlan_vdev_mlme_get_opmode(vdev);
    wlan_vdev_mgr_fill_mlo_bridge_vap_params((((&raw mut (vdev_info))) as *mut cdp_vdev_info), vdev);
    wlan_vdev_mgr_fill_mlo_params((((&raw mut (vdev_info))) as *mut cdp_vdev_info), param);
    pdev = wlan_vdev_get_pdev(vdev);
    soc_txrx_handle = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    if (!(!(soc_txrx_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return cdp_vdev_attach(soc_txrx_handle, wlan_objmgr_pdev_get_pdev_id(pdev), (((&raw mut (vdev_info))) as *mut cdp_vdev_info));
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_create_complete(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut param: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut inactivity: *mut vdev_mlme_inactivity_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_inactivity_params);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    vdev = (*(vdev_mlme)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_set_param_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_create_complete\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    inactivity = (((&raw mut ((*(vdev_mlme)).mgmt).inactivity_params)) as *mut vdev_mlme_inactivity_params);
    (param).vdev_id = ((vdev_id) as u32);
    (param).param_value = (*(inactivity)).keepalive_min_idle_inactive_time_secs;
    (param).param_id = (((35 as i32)) as u32);
    status = (((*(txops)).vdev_set_param_send).unwrap_unchecked())(vdev, (((&raw mut (param))) as *mut vdev_set_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Failed to set min idle inactive time!\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_create_complete\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    (param).param_value = (*(inactivity)).keepalive_max_idle_inactive_time_secs;
    (param).param_id = (((36 as i32)) as u32);
    status = (((*(txops)).vdev_set_param_send).unwrap_unchecked())(vdev, (((&raw mut (param))) as *mut vdev_set_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Failed to set max idle inactive time!\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_create_complete\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    (param).param_value = (*(inactivity)).keepalive_max_unresponsive_time_secs;
    (param).param_id = (((37 as i32)) as u32);
    status = (((*(txops)).vdev_set_param_send).unwrap_unchecked())(vdev, (((&raw mut (param))) as *mut vdev_set_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Failed to set max unresponse inactive time!\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_create_complete\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    return status;
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_start_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_start_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_start_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_start_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_start_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_start_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_start_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_delete_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_delete_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut soc_txrx_handle: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_delete_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_delete_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_delete_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    soc_txrx_handle = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    if !(soc_txrx_handle).is_null() {
        cdp_vdev_detach(soc_txrx_handle, wlan_vdev_get_id(vdev), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    status = (((*(txops)).vdev_delete_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_delete_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_peer_flush_tids_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut peer_flush_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_peer_flush_tids_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).peer_flush_tids_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_peer_flush_tids_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).peer_flush_tids_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_peer_flush_tids_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return (0 as u32);
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_stop_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_stop_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_stop_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_stop_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_stop_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_stop_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_stop_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_beacon_stop(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    return (0 as u32);
}

// source line 325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_beacon_free(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    return (0 as u32);
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_up_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_up_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut soc_txrx_handle: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_up_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_up_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_up_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    soc_txrx_handle = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    if (((!(!(soc_txrx_handle).is_null()))) || (((((vdev_id) as i32)) == ((255 as i32))))) {
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_up_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_up_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_down_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_down_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_down_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_down_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_down_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_down_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((wlan_util_is_vdev_active(pdev, (((49 as i32)) as u32))) == ((0 as u32))) {
        if ((opmode) == ((((1 as i32)) as u32))) {
            utils_dfs_cancel_precac_timer(pdev);
        }
    }
    status = (((*(txops)).vdev_down_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_down_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_set_neighbour_rx_cmd_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut set_neighbour_rx_params) -> u32 {
    return (0 as u32);
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_nac_rssi_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_scan_nac_rssi_params) -> u32 {
    return (0 as u32);
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_sifs_trigger_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut sifs_trigger_param) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_sifs_trigger_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_sifs_trigger_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_sifs_trigger_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_sifs_trigger_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_sifs_trigger_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_set_custom_aggr_size_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut set_custom_aggr_size_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_custom_aggr_size_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_set_custom_aggr_size_cmd_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_custom_aggr_size_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_set_custom_aggr_size_cmd_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_custom_aggr_size_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_config_ratemask_cmd_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut config_ratemask_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_config_ratemask_cmd_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_config_ratemask_cmd_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_config_ratemask_cmd_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_config_ratemask_cmd_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_beacon_cmd_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut beacon_params) -> u32 {
    return (0 as u32);
}

// source line 515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_beacon_tmpl_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut beacon_tmpl_params) -> u32 {
    return (0 as u32);
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_fils_enable_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut config_fils_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_fils_enable_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops fils Enable\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_fils_enable_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_fils_enable_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops fils Enable Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_fils_enable_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_multiple_vdev_restart_send(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut multiple_vdev_restart_params) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_multiple_vdev_restart_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, (((*((*(param)).vdev_ids).wrapping_offset(((0 as i32)) as isize))) as u8), (((49 as i32)) as u32));
    if !(vdev).is_null() {
        txops = wlan_vdev_mlme_get_lmac_txops(vdev);
        if (((!(!(txops).is_null()))) || ((!(((*(txops)).multiple_vdev_restart_req_cmd).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_multiple_vdev_restart_send\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        status = (((*(txops)).multiple_vdev_restart_req_cmd).unwrap_unchecked())(pdev, param);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx Ops Error: %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_multiple_vdev_restart_send\0".as_ptr()) as *const u8), status);
        }
        wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
    }
    return status;
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_multiple_vdev_set_param(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut multiple_vdev_set_param) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_multiple_vdev_set_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, (((*((((&raw mut (*(param)).vdev_ids)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8), (((49 as i32)) as u32));
    if !(vdev).is_null() {
        txops = wlan_vdev_mlme_get_lmac_txops(vdev);
        if (((!(!(txops).is_null()))) || ((!(((*(txops)).multiple_vdev_set_param_cmd).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_multiple_vdev_set_param\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        status = (((*(txops)).multiple_vdev_set_param_cmd).unwrap_unchecked())(pdev, param);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx Ops Error: %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_multiple_vdev_set_param\0".as_ptr()) as *const u8), status);
        }
        wlan_objmgr_vdev_release_ref(vdev, (((49 as i32)) as u32));
    }
    return status;
}

// source line 619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_set_tx_rx_decap_type(mut mlme_obj: *mut vdev_mlme_obj, mut param_id: u32, mut value: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_tx_rx_decap_type\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_set_tx_rx_decap_type).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_tx_rx_decap_type\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_set_tx_rx_decap_type).unwrap_unchecked())(vdev, param_id, value);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_tx_rx_decap_type\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_set_param_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut vdev_set_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_set_param_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_param_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_set_param_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_set_param_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_sta_ps_param_send(mut mlme_obj: *mut vdev_mlme_obj, mut param: *mut sta_ps_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_sta_ps_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = (*(mlme_obj)).vdev;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_sta_ps_param_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_sta_ps_param_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_sta_ps_param_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_sta_ps_param_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_peer_delete_all_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut peer_delete_all_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_peer_delete_all_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).peer_delete_all_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_peer_delete_all_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).peer_delete_all_send).unwrap_unchecked())(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_peer_delete_all_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 736
#[inline(always)]
unsafe extern "C" fn tgt_vdev_mgr_fill_mlo_params(mut vdev_info: *mut cdp_vdev_info, mut vdev: *mut wlan_objmgr_vdev) {
    (*(vdev_info)).mld_mac_addr = wlan_vdev_mlme_get_mldaddr(vdev);
}

// source line 749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_cdp_vdev_attach(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut soc_txrx_handle: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut vdev_info: cdp_vdev_info = { let mut __init: cdp_vdev_info = core::mem::zeroed();
__init.vdev_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    vdev = (*(mlme_obj)).vdev;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_cdp_vdev_attach\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    soc_txrx_handle = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    if (!(!(soc_txrx_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    (vdev_info).vdev_mac_addr = wlan_vdev_mlme_get_macaddr(vdev);
    (vdev_info).vdev_id = wlan_vdev_get_id(vdev);
    (vdev_info).op_mode = wlan_util_vdev_get_cdp_txrx_opmode(vdev);
    (vdev_info).subtype = wlan_util_vdev_get_cdp_txrx_subtype(vdev);
    (vdev_info).qdf_opmode = wlan_vdev_mlme_get_opmode(vdev);
    tgt_vdev_mgr_fill_mlo_params((((&raw mut (vdev_info))) as *mut cdp_vdev_info), vdev);
    return cdp_vdev_attach(soc_txrx_handle, wlan_objmgr_pdev_get_pdev_id(pdev), (((&raw mut (vdev_info))) as *mut cdp_vdev_info));
}

// source line 781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_cdp_vdev_detach(mut mlme_obj: *mut vdev_mlme_obj) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut soc_txrx_handle: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    vdev = (*(mlme_obj)).vdev;
    psoc = wlan_vdev_get_psoc(vdev);
    soc_txrx_handle = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    if !(soc_txrx_handle).is_null() {
        return cdp_vdev_detach(soc_txrx_handle, wlan_vdev_get_id(vdev), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return (((4 as i32)) as u32);
}

// source line 797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_mgr_send_set_mac_addr(mut mac_addr: qdf_mac_addr, mut mld_addr: qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_send_set_mac_addr).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_send_set_mac_addr\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_send_set_mac_addr).unwrap_unchecked())(mac_addr, mld_addr, vdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_mgr_send_set_mac_addr\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
    }
    return status;
}

// source line 820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_vdev_peer_set_param_send(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac_addr: *mut u8, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    vdev_id = wlan_vdev_get_id(vdev);
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_peer_set_param_send).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_vdev_peer_set_param_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = (((*(txops)).vdev_peer_set_param_send).unwrap_unchecked())(vdev, peer_mac_addr, param_id, param_value);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: peer %pM param_id %d param_value %d Error %d\0".as_ptr()) as *const u8), ((b"tgt_vdev_peer_set_param_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), peer_mac_addr, param_id, param_value, status);
    }
    return status;
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_sap_is_suspend_supported(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev not found\0".as_ptr()) as *const u8), ((b"tgt_sap_is_suspend_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    txops = wlan_vdev_mlme_get_lmac_txops(vdev);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).is_sap_suspend_support_enabled).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_sap_is_suspend_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (((*(txops)).is_sap_suspend_support_enabled).unwrap_unchecked())(vdev);
}

// source line 863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_sap_suspend_param_send(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut vdev_suspend_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        if (!(!(param).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"tgt_sap_suspend_param_send\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(param)).vdev_id) as u8), (((67 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vdev not found\0".as_ptr()) as *const u8), ((b"tgt_sap_suspend_param_send\0".as_ptr()) as *const u8), (*(param)).vdev_id);
            return (((16 as i32)) as u32);
        }
        txops = wlan_vdev_mlme_get_lmac_txops(vdev);
        if (((!(!(txops).is_null()))) || ((!(((*(txops)).vdev_set_param_send).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV: No Tx Ops\0".as_ptr()) as *const u8), ((b"tgt_sap_suspend_param_send\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        status = (((*(txops)).sap_suspend_param_send).unwrap_unchecked())(vdev, param);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: Tx Ops Error : %d\0".as_ptr()) as *const u8), ((b"tgt_sap_suspend_param_send\0".as_ptr()) as *const u8), (*(param)).vdev_id, status);
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return status;
    0 as u32
}

