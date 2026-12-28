// ===========================================================================
// LAYER 1: Module Core Logic — target_if_ftm
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/ftm/src/target_if_ftm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[inline(always)]
unsafe extern "C" fn target_if_ftm_get_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_ftm_rx_ops {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_ftm_rx_ops);
    }
    return (((&raw mut (*(rx_ops)).ftm_rx_ops)) as *mut wlan_lmac_if_ftm_rx_ops);
}

// source line 47
unsafe extern "C" fn target_if_ftm_process_utf_event(mut sc: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut event: wmi_host_pdev_utf_event = core::mem::zeroed::<wmi_host_pdev_utf_event>();
    let mut ftm_rx_ops: *mut wlan_lmac_if_ftm_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_ftm_rx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut pdev_id: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    psoc = target_if_get_psoc_from_scn_hdl(sc);
    if (!(!(psoc).is_null())) {
        return (4 as i32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((32 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        return (4 as i32);
    }
    (event).datalen = ((len) as u16);
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        wlan_objmgr_psoc_release_ref(psoc, (((32 as i32)) as u32));
        return (4 as i32);
    }
    if ((wmi_extract_pdev_utf_event(wmi_handle, event_buf, (((&raw mut (event))) as *mut wmi_host_pdev_utf_event))) != ((0 as u32))) {
        wlan_objmgr_psoc_release_ref(psoc, (((32 as i32)) as u32));
        return (4 as i32);
    }
    pdev_id = (event).pdev_id;
    pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((32 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        pdev_id = (0 as u32);
        pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((32 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            wlan_objmgr_psoc_release_ref(psoc, (((32 as i32)) as u32));
            return (4 as i32);
        }
    }
    ftm_rx_ops = target_if_ftm_get_rx_ops(psoc);
    if (!(!(ftm_rx_ops).is_null())) {
        return (4 as i32);
    }
    if ((*(ftm_rx_ops)).ftm_ev_handler).is_some() {
        status = (((*(ftm_rx_ops)).ftm_ev_handler).unwrap_unchecked())(pdev, (event).data, (((event).datalen) as u32));
        if (((0 as u32)) != (status)) {
            status = (((4 as i32)) as u32);
        }
    } else {
        status = (((4 as i32)) as u32);
    }
    wlan_objmgr_pdev_release_ref(pdev, (((32 as i32)) as u32));
    wlan_objmgr_psoc_release_ref(psoc, (((32 as i32)) as u32));
    return ((status) as i32);
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ftm_cmd_send(mut pdev: *mut wlan_objmgr_pdev, mut buf: *mut u8, mut len: u32, mut pdev_id: u8) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut param: pdev_utf_params = core::mem::zeroed::<pdev_utf_params>();
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_if_ftm_cmd_send\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    handle = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null handle\0".as_ptr()) as *const u8), ((b"target_if_ftm_cmd_send\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (param).utf_payload = buf;
    (param).len = len;
    ret = wmi_unified_pdev_utf_cmd_send(handle, (((&raw mut (param))) as *mut pdev_utf_params), pdev_id);
    if (((0 as u32)) != (ret)) {
    }
    return ret;
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ftm_attach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_ftm_attach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null handle\0".as_ptr()) as *const u8), ((b"target_if_ftm_attach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((57 as i32)) as u32), Some(target_if_ftm_process_utf_event), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ftm_detach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_ftm_detach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null handle\0".as_ptr()) as *const u8), ((b"target_if_ftm_detach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = ((wmi_unified_unregister_event_handler(handle, (((57 as i32)) as u32))) as i32);
    if (ret) != 0 {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_ftm_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut ftm_tx_ops: *mut wlan_lmac_if_ftm_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_ftm_tx_ops);
    if (!(!(tx_ops).is_null())) {
        return (((16 as i32)) as u32);
    }
    ftm_tx_ops = (((&raw mut (*(tx_ops)).ftm_tx_ops)) as *mut wlan_lmac_if_ftm_tx_ops);
    (*(ftm_tx_ops)).ftm_attach = Some(target_if_ftm_attach);
    (*(ftm_tx_ops)).ftm_detach = Some(target_if_ftm_detach);
    (*(ftm_tx_ops)).ftm_cmd_send = Some(target_if_ftm_cmd_send);
    return (0 as u32);
}

