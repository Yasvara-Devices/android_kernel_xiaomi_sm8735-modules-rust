// ===========================================================================
// LAYER 1: Module Core Logic — target_if_p2p
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/p2p/src/target_if_p2p.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[inline(always)]
unsafe extern "C" fn target_if_psoc_get_p2p_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_p2p_rx_ops {
    return (((&raw mut (*(((*(psoc)).soc_cb).rx_ops)).p2p)) as *mut wlan_lmac_if_p2p_rx_ops);
}

// source line 40
#[inline(always)]
unsafe extern "C" fn target_if_p2p_lo_register_tx_ops(mut p2p_tx_ops: *mut wlan_lmac_if_p2p_tx_ops) {
    (*(p2p_tx_ops)).lo_start = Some(target_if_p2p_lo_start);
    (*(p2p_tx_ops)).lo_stop = Some(target_if_p2p_lo_stop);
    (*(p2p_tx_ops)).reg_lo_ev_handler = Some(target_if_p2p_register_lo_event_handler);
    (*(p2p_tx_ops)).unreg_lo_ev_handler = Some(target_if_p2p_unregister_lo_event_handler);
}

// source line 62
unsafe extern "C" fn target_p2p_lo_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut event_info: *mut p2p_lo_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_lo_event);
    let mut p2p_rx_ops: *mut wlan_lmac_if_p2p_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_rx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"scn:%pK, data:%pK, datalen:%d\0".as_ptr()) as *const u8), scn, data, datalen);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_p2p_lo_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_p2p_lo_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_p2p_lo_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event_info = ((__qdf_mem_malloc((8u64), ((b"target_p2p_lo_event_handler\0".as_ptr()) as *const u8), (((90 as i32)) as u32))) as *mut p2p_lo_event);
    if (!(!(event_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (wmi_extract_p2p_lo_stop_ev_param(wmi_handle, ((data) as *mut core::ffi::c_void), event_info)) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract wmi p2p lo stop event\0".as_ptr()) as *const u8), ((b"target_p2p_lo_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    p2p_rx_ops = target_if_psoc_get_p2p_rx_ops(psoc);
    if ((*(p2p_rx_ops)).lo_ev_handler).is_some() {
        status = (((*(p2p_rx_ops)).lo_ev_handler).unwrap_unchecked())(psoc, event_info);
        __qdf_trace_noop((((73 as i32)) as u32), ((b"call lo event handler, status:%d\0".as_ptr()) as *const u8), status);
    } else {
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        __qdf_trace_noop((((73 as i32)) as u32), ((b"no valid lo event handler\0".as_ptr()) as *const u8));
    }
    return qdf_status_to_os_return(status);
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_register_lo_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"psoc:%pK, arg:%pK\0".as_ptr()) as *const u8), psoc, arg);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_register_lo_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_register_event(wmi_handle, (((81 as i32)) as u32), Some(target_p2p_lo_event_handler));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"wmi register lo event handle, status:%d\0".as_ptr()) as *const u8), status);
    if (((0 as u32)) != (status)) {
        return (((16 as i32)) as u32);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_unregister_lo_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"psoc:%pK, arg:%pK\0".as_ptr()) as *const u8), psoc, arg);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_unregister_lo_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_unregister_event(wmi_handle, (((81 as i32)) as u32));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"wmi unregister lo event handle, status:%d\0".as_ptr()) as *const u8), status);
    if (((0 as u32)) != (status)) {
        return (((16 as i32)) as u32);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_lo_start(mut psoc: *mut wlan_objmgr_psoc, mut lo_start: *mut p2p_lo_start) -> u32 {
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_lo_start\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(lo_start).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lo start parameters is null\0".as_ptr()) as *const u8), ((b"target_if_p2p_lo_start\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"psoc:%pK, vdev_id:%d\0".as_ptr()) as *const u8), psoc, (*(lo_start)).vdev_id);
    return wmi_unified_p2p_lo_start_cmd(wmi_handle, lo_start);
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_lo_stop(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> u32 {
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"psoc:%pK, vdev_id:%d\0".as_ptr()) as *const u8), psoc, vdev_id);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_lo_stop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_p2p_lo_stop_cmd(wmi_handle, ((vdev_id) as u8));
}

// source line 204
unsafe extern "C" fn target_p2p_ap_assist_dfs_bmiss_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut p2p_rx_ops: *mut wlan_lmac_if_p2p_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_rx_ops);
    let mut vdev_id: u8 = 0 as u8;
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_p2p_ap_assist_dfs_bmiss_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_p2p_ap_assist_dfs_bmiss_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_p2p_ap_assist_dfs_bmiss_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wmi_extract_p2p_ap_assist_dfs_group_bmiss(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (vdev_id))) as *mut u8))) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract event\0".as_ptr()) as *const u8), ((b"target_p2p_ap_assist_dfs_bmiss_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((vdev_id) as i32)) >= ((255 as i32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid VDEV %d\0".as_ptr()) as *const u8), ((b"target_p2p_ap_assist_dfs_bmiss_event_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    p2p_rx_ops = target_if_psoc_get_p2p_rx_ops(psoc);
    if ((*(p2p_rx_ops)).ap_assist_dfs_group_bmiss_ev_handler).is_some() {
        status = (((*(p2p_rx_ops)).ap_assist_dfs_group_bmiss_ev_handler).unwrap_unchecked())(psoc, vdev_id);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"p2p ap assist bmiss handler error %d\0".as_ptr()) as *const u8), status);
        }
    }
    return qdf_status_to_os_return(status);
}

// source line 255
unsafe extern "C" fn target_if_p2p_reg_assist_dfs_group_bmiss_evt_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_reg_assist_dfs_group_bmiss_evt_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_register_event(wmi_handle, (((279 as i32)) as u32), Some(target_p2p_ap_assist_dfs_bmiss_event_handler));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Failed to register event handler %d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 276
unsafe extern "C" fn target_if_p2p_unreg_assist_dfs_group_bmiss_evt_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_unreg_assist_dfs_group_bmiss_evt_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_unregister_event(wmi_handle, (((279 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Failed to unregister event handler %d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 297
unsafe extern "C" fn target_if_p2p_send_ap_assist_dfs_group_params(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut p2p_ap_assist_dfs_group_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_send_ap_assist_dfs_group_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_p2p_send_ap_assist_dfs_group_params(wmi_handle, params);
}

// source line 312
#[inline(always)]
unsafe extern "C" fn target_if_p2p_register_ap_assist_dfs_tx_ops(mut p2p_tx_ops: *mut wlan_lmac_if_p2p_tx_ops) {
    (*(p2p_tx_ops)).reg_ap_assist_bmiss_ev_handler = Some(target_if_p2p_reg_assist_dfs_group_bmiss_evt_handler);
    (*(p2p_tx_ops)).unreg_ap_assist_bmiss_ev_handler = Some(target_if_p2p_unreg_assist_dfs_group_bmiss_evt_handler);
    (*(p2p_tx_ops)).send_ap_assist_dfs_group_params = Some(target_if_p2p_send_ap_assist_dfs_group_params);
}

// source line 334
unsafe extern "C" fn target_p2p_noa_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut event_info: *mut p2p_noa_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_info);
    let mut p2p_rx_ops: *mut wlan_lmac_if_p2p_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_rx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"scn:%pK, data:%pK, datalen:%d\0".as_ptr()) as *const u8), scn, data, datalen);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_p2p_noa_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_p2p_noa_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_p2p_noa_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event_info = ((__qdf_mem_malloc((84u64), ((b"target_p2p_noa_event_handler\0".as_ptr()) as *const u8), (((362 as i32)) as u32))) as *mut p2p_noa_info);
    if (!(!(event_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (wmi_extract_p2p_noa_ev_param(wmi_handle, ((data) as *mut core::ffi::c_void), event_info)) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to extract wmi p2p noa event\0".as_ptr()) as *const u8), ((b"target_p2p_noa_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    p2p_rx_ops = target_if_psoc_get_p2p_rx_ops(psoc);
    if ((*(p2p_rx_ops)).noa_ev_handler).is_some() {
        status = (((*(p2p_rx_ops)).noa_ev_handler).unwrap_unchecked())(psoc, event_info);
        __qdf_trace_noop((((73 as i32)) as u32), ((b"call noa event handler, status:%d\0".as_ptr()) as *const u8), status);
    } else {
        __qdf_mem_free(((event_info) as *mut core::ffi::c_void));
        __qdf_trace_noop((((73 as i32)) as u32), ((b"no valid noa event handler\0".as_ptr()) as *const u8));
    }
    return qdf_status_to_os_return(status);
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_register_noa_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"psoc:%pK, arg:%pK\0".as_ptr()) as *const u8), psoc, arg);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_register_noa_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = ((wmi_unified_register_event(wmi_handle, (((80 as i32)) as u32), Some(target_p2p_noa_event_handler))) as i32);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"wmi register noa event handle, status:%d\0".as_ptr()) as *const u8), status);
    return (((if ((status) == ((0 as i32))) { (0 as i32) } else { (16 as i32) })) as u32);
}

// source line 409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_unregister_noa_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"psoc:%pK, arg:%pK\0".as_ptr()) as *const u8), psoc, arg);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_unregister_noa_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_unregister_event(wmi_handle, (((80 as i32)) as u32));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"wmi unregister noa event handle, status:%d\0".as_ptr()) as *const u8), status);
    if (((0 as u32)) != (status)) {
        return (((16 as i32)) as u32);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_set_ps(mut psoc: *mut wlan_objmgr_psoc, mut ps_config: *mut p2p_ps_config) -> u32 {
    let mut cmd: p2p_ps_params = core::mem::zeroed::<p2p_ps_params>();
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_set_ps\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(ps_config).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ps config parameters is null\0".as_ptr()) as *const u8), ((b"target_if_p2p_set_ps\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"psoc:%pK, vdev_id:%d, opp_ps:%d\0".as_ptr()) as *const u8), psoc, (*(ps_config)).vdev_id, (*(ps_config)).opp_ps);
    (cmd).opp_ps = (((*(ps_config)).opp_ps) as u8);
    (cmd).ctwindow = (*(ps_config)).ct_window;
    (cmd).count = (((*(ps_config)).count) as u8);
    (cmd).duration = (*(ps_config)).duration;
    (cmd).interval = (*(ps_config)).interval;
    (cmd).single_noa_duration = (*(ps_config)).single_noa_duration;
    (cmd).ps_selection = (((*(ps_config)).ps_selection) as u8);
    (cmd).session_id = (((*(ps_config)).vdev_id) as u8);
    (cmd).start = (*(ps_config)).start;
    if ((*(ps_config)).opp_ps) != 0 {
        status = wmi_unified_set_p2pgo_oppps_req(wmi_handle, (((&raw mut (cmd))) as *mut p2p_ps_params));
    } else {
        status = wmi_unified_set_p2pgo_noa_req_cmd(wmi_handle, (((&raw mut (cmd))) as *mut p2p_ps_params));
    }
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set uapsd param, %d\0".as_ptr()) as *const u8), ((b"target_if_p2p_set_ps\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_set_noa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut disable_noa: bool) -> u32 {
    let mut param: vdev_set_params = core::mem::zeroed::<vdev_set_params>();
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_set_noa\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"psoc:%pK, vdev_id:%d disable_noa:%d\0".as_ptr()) as *const u8), psoc, vdev_id, ((disable_noa) as i32));
    (param).vdev_id = vdev_id;
    (param).param_id = (((110 as i32)) as u32);
    (param).param_value = ((disable_noa) as u32);
    return wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (param))) as *mut vdev_set_params));
}

// source line 498
unsafe extern "C" fn target_p2p_mac_rx_filter_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut event_info: p2p_set_mac_filter_evt = core::mem::zeroed::<p2p_set_mac_filter_evt>();
    let mut p2p_rx_ops: *mut wlan_lmac_if_p2p_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_rx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_p2p_mac_rx_filter_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_p2p_mac_rx_filter_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"target_p2p_mac_rx_filter_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wmi_extract_mac_addr_rx_filter_evt_param(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (event_info))) as *mut p2p_set_mac_filter_evt))) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to extract wmi p2p noa event\0".as_ptr()) as *const u8), ((b"target_p2p_mac_rx_filter_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"vdev_id %d status %d\0".as_ptr()) as *const u8), (event_info).vdev_id, (event_info).status);
    p2p_rx_ops = target_if_psoc_get_p2p_rx_ops(psoc);
    if ((!(p2p_rx_ops).is_null()) && (((*(p2p_rx_ops)).add_mac_addr_filter_evt_handler).is_some())) {
        status = (((*(p2p_rx_ops)).add_mac_addr_filter_evt_handler).unwrap_unchecked())(psoc, (((&raw mut (event_info))) as *mut p2p_set_mac_filter_evt));
    } else {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"no add mac addr filter event handler\0".as_ptr()) as *const u8));
    }
    return qdf_status_to_os_return(status);
}

// source line 541
unsafe extern "C" fn target_if_p2p_register_macaddr_rx_filter_evt_handler(mut psoc: *mut wlan_objmgr_psoc, mut reg: bool) -> u32 {
    let mut status: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"psoc:%pK, register %d mac addr rx evt\0".as_ptr()) as *const u8), psoc, ((reg) as i32));
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_register_macaddr_rx_filter_evt_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if reg {
        status = ((wmi_unified_register_event(wmi_handle, (((82 as i32)) as u32), Some(target_p2p_mac_rx_filter_event_handler))) as i32);
    } else {
        status = ((wmi_unified_unregister_event(wmi_handle, (((82 as i32)) as u32))) as i32);
    }
    return (((if ((status) == ((0 as i32))) { (0 as i32) } else { (16 as i32) })) as u32);
}

// source line 566
unsafe extern "C" fn target_if_p2p_set_mac_addr_rx_filter_cmd(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut set_rx_mac_filter) -> u32 {
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_p2p_set_mac_addr_rx_filter_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_unified_set_mac_addr_rx_filter(wmi_handle, param);
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    let mut p2p_tx_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lmac tx_ops is null\0".as_ptr()) as *const u8), ((b"target_if_p2p_register_tx_ops\0".as_ptr()) as *const u8));
        return;
    }
    p2p_tx_ops = (((&raw mut (*(tx_ops)).p2p)) as *mut wlan_lmac_if_p2p_tx_ops);
    (*(p2p_tx_ops)).set_ps = Some(target_if_p2p_set_ps);
    (*(p2p_tx_ops)).set_noa = Some(target_if_p2p_set_noa);
    (*(p2p_tx_ops)).reg_noa_ev_handler = Some(target_if_p2p_register_noa_event_handler);
    (*(p2p_tx_ops)).unreg_noa_ev_handler = Some(target_if_p2p_unregister_noa_event_handler);
    (*(p2p_tx_ops)).reg_mac_addr_rx_filter_handler = Some(target_if_p2p_register_macaddr_rx_filter_evt_handler);
    (*(p2p_tx_ops)).set_mac_addr_rx_filter_cmd = Some(target_if_p2p_set_mac_addr_rx_filter_cmd);
    target_if_mcc_quota_register_tx_ops(tx_ops);
    target_if_p2p_lo_register_tx_ops(p2p_tx_ops);
    target_if_p2p_register_ap_assist_dfs_tx_ops(p2p_tx_ops);
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_p2p_is_fw_cancel_one_shot_noa_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = lmac_get_wmi_unified_hdl(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_p2p_is_fw_cancel_one_shot_noa_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((329 as i32)) as u32));
}

