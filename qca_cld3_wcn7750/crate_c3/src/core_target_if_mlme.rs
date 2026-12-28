// ===========================================================================
// LAYER 1: Module Core Logic — target_if_mlme
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/mlme/src/target_if_mlme.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
unsafe extern "C" fn target_if_mlme_get_wmi_handle_from_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wmi_unified {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"target_if_mlme_get_wmi_handle_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    wmi_handle = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_mlme_get_wmi_handle_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    return wmi_handle;
}

// source line 47
unsafe extern "C" fn target_if_mlme_send_csa_event_status_ind(mut vdev: *mut wlan_objmgr_vdev, mut csa_status: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut params: csa_event_status_ind = { let mut __init: csa_event_status_ind = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    (params).vdev_id = wlan_vdev_get_id(vdev);
    (params).status = csa_status;
    wmi_handle = target_if_mlme_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_send_csa_event_status_ind(wmi_handle, params);
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_mlme_register_tx_ops(mut tx_ops: *mut wlan_mlme_tx_ops) {
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_mlme_register_tx_ops\0".as_ptr()) as *const u8));
        return;
    }
    (*(tx_ops)).send_csa_event_status_ind = Some(target_if_mlme_send_csa_event_status_ind);
}

