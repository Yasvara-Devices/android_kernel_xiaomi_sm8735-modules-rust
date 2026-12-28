// ===========================================================================
// LAYER 1: Module Core Logic — target_if_wfa_testcmd
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/wfa_config/src/target_if_wfa_testcmd.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
unsafe extern "C" fn target_if_wfa_get_wmi_handle_from_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wmi_unified {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"target_if_wfa_get_wmi_handle_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    wmi_handle = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_wfa_get_wmi_handle_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    return wmi_handle;
}

// source line 57
unsafe extern "C" fn target_if_wfa_send_cmd(mut vdev: *mut wlan_objmgr_vdev, mut wfa_test: *mut set_wfatest_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = target_if_wfa_get_wmi_handle_from_vdev(vdev);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_wfa_test_cmd(wmi_handle, wfa_test);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wfatestcmd_register_tx_ops(mut tx_ops: *mut wlan_wfa_cmd_tx_ops) -> u32 {
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_wfatestcmd_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(tx_ops)).send_wfa_test_cmd = Some(target_if_wfa_send_cmd);
    return (0 as u32);
}

