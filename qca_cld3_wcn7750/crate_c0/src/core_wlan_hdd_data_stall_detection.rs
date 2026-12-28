// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_data_stall_detection
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_data_stall_detection.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 48
unsafe extern "C" fn hdd_data_stall_send_event(mut reason: u32) {
    let mut sta_data_stall: host_event_wlan_datastall = core::mem::zeroed::<host_event_wlan_datastall>();
    qdf_mem_zero((((((&raw mut (sta_data_stall))) as *mut host_event_wlan_datastall)) as *mut core::ffi::c_void), (((4u64)) as u32));
    (sta_data_stall).reason = reason;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Posting data stall event %x\0".as_ptr()) as *const u8), reason);
    {
        host_diag_event_report_payload((((2874 as i32)) as u16), (((4u64)) as u16), (((((&raw mut (sta_data_stall))) as *mut host_event_wlan_datastall)) as *mut core::ffi::c_void));
    }
    cdp_display_stats(((__cds_get_context((((71 as i32)) as u32), ((b"hdd_data_stall_send_event\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (((1 as i32)) as u16), (0 as u32));
}

// source line 75
unsafe extern "C" fn hdd_data_stall_process_event(mut msg: *mut scheduler_msg) -> u32 {
    let mut data_stall_info: *mut data_stall_event_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut data_stall_event_info);
    if (!(!(msg).is_null())) {
        return (((16 as i32)) as u32);
    }
    data_stall_info = (((*(msg)).bodyptr) as *mut data_stall_event_info);
    hdd_data_stall_send_event((*(data_stall_info)).data_stall_type);
    return (0 as u32);
}

// source line 97
unsafe extern "C" fn hdd_data_stall_process_cb(mut info: *mut data_stall_event_info) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut data_stall_event_info: *mut data_stall_event_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut data_stall_event_info);
    let mut status: u32 = 0 as u32;
    data_stall_event_info = ((__qdf_mem_malloc((20u64), ((b"hdd_data_stall_process_cb\0".as_ptr()) as *const u8), (((104 as i32)) as u32))) as *mut data_stall_event_info);
    if (!(!(data_stall_event_info).is_null())) {
        return;
    }
    (*(data_stall_event_info)).data_stall_type = (*(info)).data_stall_type;
    (*(data_stall_event_info)).indicator = (*(info)).indicator;
    (*(data_stall_event_info)).pdev_id = (*(info)).pdev_id;
    (*(data_stall_event_info)).recovery_type = (*(info)).recovery_type;
    (*(data_stall_event_info)).vdev_id_bitmap = (*(info)).vdev_id_bitmap;
    sys_build_message_header((((3 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg));
    (msg).callback = Some(hdd_data_stall_process_event);
    (msg).bodyptr = ((data_stall_event_info) as *mut core::ffi::c_void);
    (msg).bodyval = (0 as u32);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (((51 as i32)) as u32), (((55 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (122 as i32), ((b"hdd_data_stall_process_cb\0".as_ptr()) as *const u8));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((data_stall_event_info) as *mut core::ffi::c_void));
    }
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_register_data_stall_detect_cb() -> i32 {
    let mut status: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_register_data_stall_detect_cb\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Register data stall detect callback\0".as_ptr()) as *const u8));
    status = cdp_data_stall_cb_register(((soc) as *mut cdp_soc_t), (0 as u8), Some(hdd_data_stall_process_cb));
    return qdf_status_to_os_return(status);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_deregister_data_stall_detect_cb() -> i32 {
    let mut status: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_deregister_data_stall_detect_cb\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"De-Register data stall detect callback\0".as_ptr()) as *const u8));
    status = cdp_data_stall_cb_deregister(((soc) as *mut cdp_soc_t), (0 as u8), Some(hdd_data_stall_process_cb));
    return qdf_status_to_os_return(status);
}

