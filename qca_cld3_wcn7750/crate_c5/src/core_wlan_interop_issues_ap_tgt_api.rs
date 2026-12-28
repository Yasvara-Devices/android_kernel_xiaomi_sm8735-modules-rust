// ===========================================================================
// LAYER 1: Module Core Logic — wlan_interop_issues_ap_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/interop_issues_ap/dispatcher/src/wlan_interop_issues_ap_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
unsafe extern "C" fn wlan_interop_issues_ap_flush_cbk(mut msg: *mut scheduler_msg) -> u32 {
    if !((*(msg)).bodyptr).is_null() {
        __qdf_mem_free((*(msg)).bodyptr);
        (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (0 as u32);
}

// source line 40
unsafe extern "C" fn wlan_interop_issues_ap_info_cbk(mut msg: *mut scheduler_msg) -> u32 {
    let mut data: *mut wlan_interop_issues_ap_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_interop_issues_ap_event);
    let mut cbs: *mut wlan_interop_issues_ap_callbacks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_interop_issues_ap_callbacks);
    let mut status: u32 = 0 as u32;
    '__lbl_err: {
        status = (0 as u32);
        data = (((*(msg)).bodyptr) as *mut wlan_interop_issues_ap_event);
        (*(data)).pdev = wlan_objmgr_get_pdev_by_id((*(data)).psoc, (((*(data)).pdev_id) as u8), (((51 as i32)) as u32));
        if (!(!((*(data)).pdev).is_null())) {
            qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null.\0".as_ptr()) as *const u8), ((b"wlan_interop_issues_ap_info_cbk\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_err;
        }
        cbs = interop_issues_ap_psoc_get_cbs((*(data)).psoc);
        if ((!(cbs).is_null()) && (((*(cbs)).os_if_interop_issues_ap_event_handler).is_some())) {
            (((*(cbs)).os_if_interop_issues_ap_event_handler).unwrap_unchecked())((((*(msg)).bodyptr) as *mut wlan_interop_issues_ap_event));
        }
        wlan_objmgr_pdev_release_ref((*(data)).pdev, (((51 as i32)) as u32));
    } // label: err
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return status;
    0 as u32
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_interop_issues_ap_info_callback(mut psoc: *mut wlan_objmgr_psoc, mut rap: *mut wlan_interop_issues_ap_event) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    let mut data: *mut wlan_interop_issues_ap_event = ((__qdf_mem_malloc((32u64), ((b"tgt_interop_issues_ap_info_callback\0".as_ptr()) as *const u8), (((74 as i32)) as u32))) as *mut wlan_interop_issues_ap_event);
    if (!(!(data).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy(((data) as *mut core::ffi::c_void), ((rap) as *const core::ffi::c_void), (((32u64)) as u32));
    (msg).bodyptr = ((data) as *mut core::ffi::c_void);
    (msg).callback = Some(wlan_interop_issues_ap_info_cbk);
    (msg).flush_callback = Some(wlan_interop_issues_ap_flush_cbk);
    status = scheduler_post_message_debug((((108 as i32)) as u32), (((108 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (86 as i32), ((b"tgt_interop_issues_ap_info_callback\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((108 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scheduler msg posting failed\0".as_ptr()) as *const u8), ((b"tgt_interop_issues_ap_info_callback\0".as_ptr()) as *const u8));
        __qdf_mem_free((msg).bodyptr);
        (msg).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return status;
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_set_interop_issues_ap_req(mut psoc: *mut wlan_objmgr_psoc, mut rap: *mut wlan_interop_issues_ap_info) -> u32 {
    let mut obj: *mut interop_issues_ap_psoc_priv_obj = interop_issues_ap_get_psoc_priv_obj(psoc);
    if (((!(!(obj).is_null()))) || ((!((((*(obj)).tx_ops).set_rap_ps).is_some())))) {
        return (((29 as i32)) as u32);
    }
    return ((((*(obj)).tx_ops).set_rap_ps).unwrap_unchecked())(psoc, rap);
}

