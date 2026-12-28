// ===========================================================================
// LAYER 1: Module Core Logic — target_if_pmo_gtk
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/src/target_if_pmo_gtk.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_gtk_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut gtk_req: *mut pmo_gtk_req) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut gtk_offload_opcode: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_gtk_offload_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_gtk_offload_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(gtk_req)).flags) == ((0 as u32))) {
        gtk_offload_opcode = (((16777216 as i32)) as u32);
    } else {
        gtk_offload_opcode = (((33554432 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_gtk_offload_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_send_gtk_offload_cmd(wmi_handle, vdev_id, gtk_req, ((*(gtk_req)).flags) != 0, gtk_offload_opcode);
    if (status) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send gtk offload cmd to fw\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_gtk_offload_req\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_send_gtk_response_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    let mut offload_req_opcode: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_gtk_response_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_gtk_response_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    offload_req_opcode = (((67108864 as i32)) as u32);
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_send_gtk_response_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_process_gtk_offload_getinfo_cmd(wmi_handle, vdev_id, ((offload_req_opcode) as u64));
    return status;
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pmo_gtk_offload_status_event(mut scn_handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut gtk_rsp_param: *mut pmo_gtk_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_gtk_rsp_params);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ret: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    '__lbl_out: {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(scn_handle);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"target_if_pmo_gtk_offload_status_event\0".as_ptr()) as *const u8));
            ret = ((((22 as i32)).wrapping_neg()) as u32);
            break '__lbl_out;
        }
        gtk_rsp_param = ((__qdf_mem_malloc((72u64), ((b"target_if_pmo_gtk_offload_status_event\0".as_ptr()) as *const u8), (((124 as i32)) as u32))) as *mut pmo_gtk_rsp_params);
        if (!(!(gtk_rsp_param).is_null())) {
            ret = ((((12 as i32)).wrapping_neg()) as u32);
            break '__lbl_out;
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_pmo_gtk_offload_status_event\0".as_ptr()) as *const u8));
            __qdf_mem_free(((gtk_rsp_param) as *mut core::ffi::c_void));
            ret = ((((22 as i32)).wrapping_neg()) as u32);
            break '__lbl_out;
        }
        if ((wmi_extract_gtk_rsp_event(wmi_handle, ((event) as *mut core::ffi::c_void), gtk_rsp_param, len)) != ((0 as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of gtk rsp event failed\0".as_ptr()) as *const u8), ((b"target_if_pmo_gtk_offload_status_event\0".as_ptr()) as *const u8));
            __qdf_mem_free(((gtk_rsp_param) as *mut core::ffi::c_void));
            ret = ((((22 as i32)).wrapping_neg()) as u32);
            break '__lbl_out;
        }
        ret = pmo_tgt_gtk_rsp_evt(psoc, ((((gtk_rsp_param) as *mut core::ffi::c_void)) as *mut pmo_gtk_rsp_params));
        if ((ret) != ((0 as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to rx_gtk_rsp_event\0".as_ptr()) as *const u8), ((b"target_if_pmo_gtk_offload_status_event\0".as_ptr()) as *const u8));
            ret = ((((22 as i32)).wrapping_neg()) as u32);
        }
        __qdf_mem_free(((gtk_rsp_param) as *mut core::ffi::c_void));
    } // label: out
    __qdf_trace_noop((((73 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ((ret) as i32);
    0 as i32
}

