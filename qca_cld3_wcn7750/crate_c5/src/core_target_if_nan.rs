// ===========================================================================
// LAYER 1: Module Core Logic — target_if_nan
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/nan/src/target_if_nan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
unsafe extern "C" fn target_if_nan_event_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Empty message for NAN Discovery event\0".as_ptr()) as *const u8), ((b"target_if_nan_event_flush_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = (*((((*(msg)).bodyptr) as *mut nan_event_params))).psoc;
    wlan_objmgr_psoc_release_ref(psoc, (((20 as i32)) as u32));
    __qdf_mem_free((*(msg)).bodyptr);
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as u32);
}

// source line 51
unsafe extern "C" fn target_if_nan_event_dispatcher(mut msg: *mut scheduler_msg) -> u32 {
    let mut nan_rx_ops: *mut wlan_nan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_nan_rx_ops);
    let mut nan_rsp: *mut nan_event_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_event_params);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    nan_rsp = (((*(msg)).bodyptr) as *mut nan_event_params);
    psoc = (*(nan_rsp)).psoc;
    nan_rx_ops = nan_psoc_get_rx_ops(psoc);
    if (!(!(nan_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_rx_ops is null\0".as_ptr()) as *const u8), ((b"target_if_nan_event_dispatcher\0".as_ptr()) as *const u8));
        status = (((29 as i32)) as u32);
    } else {
        status = (((*(nan_rx_ops)).nan_discovery_event_rx).unwrap_unchecked())(msg);
    }
    target_if_nan_event_flush_cb(msg);
    return status;
}

// source line 73
unsafe extern "C" fn target_if_ndp_event_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut ptr: *mut core::ffi::c_void = (*(msg)).bodyptr;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    match (((((*(msg)).r#type) as i32)) as i128) {
        5 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut nan_datapath_initiator_rsp))).vdev;
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut nan_datapath_indication_event))).vdev;
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut nan_datapath_confirm_event))).vdev;
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut nan_datapath_responder_rsp))).vdev;
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut nan_datapath_end_rsp_event))).vdev;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut nan_datapath_end_indication_event))).vdev;
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut nan_datapath_sch_update_event))).vdev;
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut nan_datapath_host_event))).vdev;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    }
    __qdf_mem_free((*(msg)).bodyptr);
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as u32);
}

// source line 115
unsafe extern "C" fn target_if_ndp_event_dispatcher(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut nan_rx_ops: *mut wlan_nan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_nan_rx_ops);
    '__lbl_free_res: {
        ptr = (*(msg)).bodyptr;
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        match (((((*(msg)).r#type) as i32)) as i128) {
            5 => '__kf_sw_1: {
                vdev = (*(((ptr) as *mut nan_datapath_initiator_rsp))).vdev;
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                vdev = (*(((ptr) as *mut nan_datapath_indication_event))).vdev;
                break '__kf_sw_1;
            },
            11 => '__kf_sw_1: {
                vdev = (*(((ptr) as *mut nan_datapath_confirm_event))).vdev;
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                vdev = (*(((ptr) as *mut nan_datapath_responder_rsp))).vdev;
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                vdev = (*(((ptr) as *mut nan_datapath_end_rsp_event))).vdev;
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                vdev = (*(((ptr) as *mut nan_datapath_end_indication_event))).vdev;
                break '__kf_sw_1;
            },
            15 => '__kf_sw_1: {
                vdev = (*(((ptr) as *mut nan_datapath_sch_update_event))).vdev;
                break '__kf_sw_1;
            },
            17 => '__kf_sw_1: {
                vdev = (*(((ptr) as *mut nan_datapath_host_event))).vdev;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid msg type %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_event_dispatcher\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
                status = (((4 as i32)) as u32);
                break '__lbl_free_res;
            },
        }
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_event_dispatcher\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_free_res;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_event_dispatcher\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_free_res;
        }
        nan_rx_ops = nan_psoc_get_rx_ops(psoc);
        if (!(!(nan_rx_ops).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_rx_ops is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_event_dispatcher\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_free_res;
        }
        status = (((*(nan_rx_ops)).nan_datapath_event_rx).unwrap_unchecked())(msg);
    } // label: free_res
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    }
    __qdf_mem_free((*(msg)).bodyptr);
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return status;
    0 as u32
}

// source line 183
unsafe extern "C" fn target_if_nan_ndp_initiator_req(mut ndp_req: *mut nan_datapath_initiator_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pe_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut nan_rx_ops: *mut wlan_nan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_nan_rx_ops);
    let mut ndp_rsp: nan_datapath_initiator_rsp = { let mut __init: nan_datapath_initiator_rsp = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    if (!(!(ndp_req).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ndp_req is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_initiator_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc((*(ndp_req)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_initiator_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_initiator_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    nan_rx_ops = nan_psoc_get_rx_ops(psoc);
    if (!(!(nan_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_rx_ops is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_initiator_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_ndp_initiator_req_cmd_send(wmi_handle, ndp_req);
    if (((0 as u32)) == (status)) {
        return status;
    }
    (ndp_rsp).vdev = (*(ndp_req)).vdev;
    (ndp_rsp).transaction_id = (*(ndp_req)).transaction_id;
    (ndp_rsp).ndp_instance_id = (*(ndp_req)).service_instance_id;
    (ndp_rsp).status = (((9003 as i32)) as u32);
    (pe_msg).r#type = (((5 as i32)) as u16);
    (pe_msg).bodyptr = (((((&raw mut (ndp_rsp))) as *mut nan_datapath_initiator_rsp)) as *mut core::ffi::c_void);
    if ((*(nan_rx_ops)).nan_datapath_event_rx).is_some() {
        (((*(nan_rx_ops)).nan_datapath_event_rx).unwrap_unchecked())((((&raw mut (pe_msg))) as *mut scheduler_msg));
    }
    return status;
}

// source line 232
unsafe extern "C" fn target_if_nan_dmesg_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut msg: nan_dump_msg = core::mem::zeroed::<nan_dump_msg>();
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_nan_dmesg_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_nan_dmesg_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_nan_msg(wmi_handle, data, (((&raw mut (msg))) as *mut nan_dump_msg));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_nan_dmesg_handler\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((msg).msg).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg not present %d\0".as_ptr()) as *const u8), ((b"target_if_nan_dmesg_handler\0".as_ptr()) as *const u8), (msg).data_len);
        return ((22 as i32)).wrapping_neg();
    }
    qdf_trace_msg((((73 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %s\0".as_ptr()) as *const u8), ((b"target_if_nan_dmesg_handler\0".as_ptr()) as *const u8), (msg).msg);
    return (0 as i32);
}

// source line 268
unsafe extern "C" fn target_if_ndp_initiator_rsp_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut rsp: *mut nan_datapath_initiator_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_initiator_rsp);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_initiator_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_initiator_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rsp = ((__qdf_mem_malloc((24u64), ((b"target_if_ndp_initiator_rsp_handler\0".as_ptr()) as *const u8), (((289 as i32)) as u32))) as *mut nan_datapath_initiator_rsp);
    if (!(!(rsp).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = wmi_extract_ndp_initiator_rsp(wmi_handle, data, rsp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_initiator_rsp_handler\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (msg).bodyptr = ((rsp) as *mut core::ffi::c_void);
    (msg).r#type = (((5 as i32)) as u16);
    (msg).callback = Some(target_if_ndp_event_dispatcher);
    (msg).flush_callback = Some(target_if_ndp_event_flush_cb);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"NDP_INITIATOR_RSP sent: %d\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (307 as i32), ((b"target_if_ndp_initiator_rsp_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        target_if_ndp_event_flush_cb((((&raw mut (msg))) as *mut scheduler_msg));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 316
unsafe extern "C" fn target_if_ndp_ind_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut rsp: *mut nan_datapath_indication_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_indication_event);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_ind_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_ind_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rsp = ((__qdf_mem_malloc((856u64), ((b"target_if_ndp_ind_handler\0".as_ptr()) as *const u8), (((337 as i32)) as u32))) as *mut nan_datapath_indication_event);
    if (!(!(rsp).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = wmi_extract_ndp_ind(wmi_handle, data, rsp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_ind_handler\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (msg).bodyptr = ((rsp) as *mut core::ffi::c_void);
    (msg).r#type = (((10 as i32)) as u16);
    (msg).callback = Some(target_if_ndp_event_dispatcher);
    (msg).flush_callback = Some(target_if_ndp_event_flush_cb);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"NDP_INDICATION sent: %d\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (355 as i32), ((b"target_if_ndp_ind_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        target_if_ndp_event_flush_cb((((&raw mut (msg))) as *mut scheduler_msg));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 364
unsafe extern "C" fn target_if_ndp_confirm_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut rsp: *mut nan_datapath_confirm_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_confirm_event);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_confirm_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_confirm_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rsp = ((__qdf_mem_malloc((400u64), ((b"target_if_ndp_confirm_handler\0".as_ptr()) as *const u8), (((385 as i32)) as u32))) as *mut nan_datapath_confirm_event);
    if (!(!(rsp).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = wmi_extract_ndp_confirm(wmi_handle, data, rsp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_confirm_handler\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (msg).bodyptr = ((rsp) as *mut core::ffi::c_void);
    (msg).r#type = (((11 as i32)) as u16);
    (msg).callback = Some(target_if_ndp_event_dispatcher);
    (msg).flush_callback = Some(target_if_ndp_event_flush_cb);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"NDP_CONFIRM sent: %d\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (403 as i32), ((b"target_if_ndp_confirm_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        target_if_ndp_event_flush_cb((((&raw mut (msg))) as *mut scheduler_msg));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 412
unsafe extern "C" fn target_if_nan_ndp_responder_req(mut req: *mut nan_datapath_responder_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pe_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut nan_rx_ops: *mut wlan_nan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_nan_rx_ops);
    let mut rsp: nan_datapath_responder_rsp = { let mut __init: nan_datapath_responder_rsp = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    if (!(!(req).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid req.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_responder_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc((*(req)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_responder_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_responder_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    nan_rx_ops = nan_psoc_get_rx_ops(psoc);
    if (!(!(nan_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_rx_ops is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_responder_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wmi_unified_ndp_responder_req_cmd_send(wmi_handle, req);
    if (((0 as u32)) == (status)) {
        return status;
    }
    (rsp).vdev = (*(req)).vdev;
    (rsp).transaction_id = (*(req)).transaction_id;
    (rsp).status = (((1 as i32)) as u32);
    (rsp).reason = (((9004 as i32)) as u32);
    (pe_msg).bodyptr = (((((&raw mut (rsp))) as *mut nan_datapath_responder_rsp)) as *mut core::ffi::c_void);
    (pe_msg).r#type = (((7 as i32)) as u16);
    if ((*(nan_rx_ops)).nan_datapath_event_rx).is_some() {
        (((*(nan_rx_ops)).nan_datapath_event_rx).unwrap_unchecked())((((&raw mut (pe_msg))) as *mut scheduler_msg));
    }
    return status;
}

// source line 461
unsafe extern "C" fn target_if_ndp_responder_rsp_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut rsp: *mut nan_datapath_responder_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_responder_rsp);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_responder_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_ndp_responder_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rsp = ((__qdf_mem_malloc((32u64), ((b"target_if_ndp_responder_rsp_handler\0".as_ptr()) as *const u8), (((482 as i32)) as u32))) as *mut nan_datapath_responder_rsp);
    if (!(!(rsp).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = wmi_extract_ndp_responder_rsp(wmi_handle, data, rsp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_responder_rsp_handler\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (msg).bodyptr = ((rsp) as *mut core::ffi::c_void);
    (msg).r#type = (((7 as i32)) as u16);
    (msg).callback = Some(target_if_ndp_event_dispatcher);
    (msg).flush_callback = Some(target_if_ndp_event_flush_cb);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"NDP_INITIATOR_RSP sent: %d\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (500 as i32), ((b"target_if_ndp_responder_rsp_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        target_if_ndp_event_flush_cb((((&raw mut (msg))) as *mut scheduler_msg));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 509
unsafe extern "C" fn target_if_nan_ndp_end_req(mut req: *mut nan_datapath_end_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut nan_rx_ops: *mut wlan_nan_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_nan_rx_ops);
    let mut end_rsp: nan_datapath_end_rsp_event = { let mut __init: nan_datapath_end_rsp_event = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    if (!(!(req).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req is null\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_end_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc((*(req)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_end_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_end_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    nan_rx_ops = nan_psoc_get_rx_ops(psoc);
    if (!(!(nan_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan_rx_ops is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_ndp_end_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wmi_unified_ndp_end_req_cmd_send(wmi_handle, req);
    if (((0 as u32)) == (status)) {
        return status;
    }
    (end_rsp).vdev = (*(req)).vdev;
    (msg).r#type = (((9 as i32)) as u16);
    (end_rsp).status = (((1 as i32)) as u32);
    (end_rsp).reason = (((9012 as i32)) as u32);
    (end_rsp).transaction_id = (*(req)).transaction_id;
    (msg).bodyptr = (((((&raw mut (end_rsp))) as *mut nan_datapath_end_rsp_event)) as *mut core::ffi::c_void);
    if ((*(nan_rx_ops)).nan_datapath_event_rx).is_some() {
        (((*(nan_rx_ops)).nan_datapath_event_rx).unwrap_unchecked())((((&raw mut (msg))) as *mut scheduler_msg));
    }
    return status;
}

// source line 558
unsafe extern "C" fn target_if_ndp_end_rsp_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut end_rsp: *mut nan_datapath_end_rsp_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_end_rsp_event);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_end_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_ndp_end_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    end_rsp = ((__qdf_mem_malloc((24u64), ((b"target_if_ndp_end_rsp_handler\0".as_ptr()) as *const u8), (((579 as i32)) as u32))) as *mut nan_datapath_end_rsp_event);
    if (!(!(end_rsp).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = wmi_extract_ndp_end_rsp(wmi_handle, data, end_rsp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_end_rsp_handler\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((end_rsp) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (msg).bodyptr = ((end_rsp) as *mut core::ffi::c_void);
    (msg).r#type = (((9 as i32)) as u16);
    (msg).callback = Some(target_if_ndp_event_dispatcher);
    (msg).flush_callback = Some(target_if_ndp_event_flush_cb);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"NDP_END_RSP sent: %d\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (597 as i32), ((b"target_if_ndp_end_rsp_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        target_if_ndp_event_flush_cb((((&raw mut (msg))) as *mut scheduler_msg));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 606
unsafe extern "C" fn target_if_ndp_end_ind_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut rsp: *mut nan_datapath_end_indication_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_end_indication_event);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_end_ind_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_ndp_end_ind_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_ndp_end_ind(wmi_handle, data, (((&raw mut (rsp))) as *mut *mut nan_datapath_end_indication_event));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_end_ind_handler\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    (*(rsp)).vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc((*((*(wmi_handle)).soc)).wmi_psoc, (((11 as i32)) as u32), (((20 as i32)) as u32));
    if (!(!((*(rsp)).vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_end_ind_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (msg).bodyptr = ((rsp) as *mut core::ffi::c_void);
    (msg).r#type = (((12 as i32)) as u16);
    (msg).callback = Some(target_if_ndp_event_dispatcher);
    (msg).flush_callback = Some(target_if_ndp_event_flush_cb);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"NDP_END_IND sent: %d\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (648 as i32), ((b"target_if_ndp_end_ind_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        target_if_ndp_event_flush_cb((((&raw mut (msg))) as *mut scheduler_msg));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 657
unsafe extern "C" fn target_if_ndp_sch_update_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut rsp: *mut nan_datapath_sch_update_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_sch_update_event);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_sch_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_ndp_sch_update_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rsp = ((__qdf_mem_malloc((1128u64), ((b"target_if_ndp_sch_update_handler\0".as_ptr()) as *const u8), (((678 as i32)) as u32))) as *mut nan_datapath_sch_update_event);
    if (!(!(rsp).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = wmi_extract_ndp_sch_update(wmi_handle, data, rsp);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_sch_update_handler\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (msg).bodyptr = ((rsp) as *mut core::ffi::c_void);
    (msg).r#type = (((15 as i32)) as u16);
    (msg).callback = Some(target_if_ndp_event_dispatcher);
    (msg).flush_callback = Some(target_if_ndp_event_flush_cb);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"NDP_SCHEDULE_UPDATE sent: %d\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (696 as i32), ((b"target_if_ndp_sch_update_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        target_if_ndp_event_flush_cb((((&raw mut (msg))) as *mut scheduler_msg));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 705
unsafe extern "C" fn target_if_nan_end_all_ndps_req(mut req: *mut core::ffi::c_void) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev_id: u8 = 0 as u8;
    vdev = (*(((req) as *mut nan_datapath_end_all_ndps))).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL!\0".as_ptr()) as *const u8), ((b"target_if_nan_end_all_ndps_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_end_all_ndps_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_end_all_ndps_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_terminate_all_ndps_req_cmd(wmi_handle, ((vdev_id) as u32));
}

// source line 734
unsafe extern "C" fn target_if_ndp_host_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut host_evt: *mut nan_datapath_host_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_host_event);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_host_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_ndp_host_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    host_evt = ((__qdf_mem_malloc((16u64), ((b"target_if_ndp_host_event_handler\0".as_ptr()) as *const u8), (((755 as i32)) as u32))) as *mut nan_datapath_host_event);
    if (!(!(host_evt).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = wmi_extract_ndp_host_event(wmi_handle, data, host_evt);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_host_event_handler\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((host_evt) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(host_evt)).vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"target_if_ndp_host_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((host_evt) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (msg).bodyptr = ((host_evt) as *mut core::ffi::c_void);
    (msg).r#type = (((17 as i32)) as u16);
    (msg).callback = Some(target_if_ndp_event_dispatcher);
    (msg).flush_callback = Some(target_if_ndp_event_flush_cb);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"NDP_HOST_UPDATE sent: %d\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (779 as i32), ((b"target_if_ndp_host_event_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to post msg, status: %d\0".as_ptr()) as *const u8), ((b"target_if_ndp_host_event_handler\0".as_ptr()) as *const u8), status);
        target_if_ndp_event_flush_cb((((&raw mut (msg))) as *mut scheduler_msg));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 789
unsafe extern "C" fn target_if_nan_datapath_req(mut req: *mut core::ffi::c_void, mut req_type: u32) -> u32 {
    match ((req_type) as i128) {
        4 => '__kf_sw_1: {
            target_if_nan_ndp_initiator_req(((req) as *mut nan_datapath_initiator_req));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            target_if_nan_ndp_responder_req(((req) as *mut nan_datapath_responder_req));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            target_if_nan_ndp_end_req(((req) as *mut nan_datapath_end_req));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            target_if_nan_end_all_ndps_req(req);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid req type\0".as_ptr()) as *const u8), ((b"target_if_nan_datapath_req\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 812
unsafe extern "C" fn target_if_nan_generic_req(mut psoc: *mut wlan_objmgr_psoc, mut nan_req: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_generic_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(nan_req).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid req.\0".as_ptr()) as *const u8), ((b"target_if_nan_generic_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_generic_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_nan_req_cmd(wmi_handle, ((nan_req) as *mut nan_msg_params));
}

// source line 836
unsafe extern "C" fn target_if_nan_disable_req(mut nan_req: *mut nan_disable_req) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(nan_req).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid req.\0".as_ptr()) as *const u8), ((b"target_if_nan_disable_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = (*(nan_req)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_disable_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null.\0".as_ptr()) as *const u8), ((b"target_if_nan_disable_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_unified_nan_disable_req_cmd(wmi_handle, nan_req);
}

// source line 861
unsafe extern "C" fn target_if_nan_discovery_req(mut req: *mut core::ffi::c_void, mut req_type: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(!(req).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid req.\0".as_ptr()) as *const u8), ((b"target_if_nan_discovery_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((req_type) as i128) {
        2 => '__kf_sw_1: {
            status = target_if_nan_disable_req(((req) as *mut nan_disable_req));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            {
                let mut nan_req: *mut nan_generic_req = ((req) as *mut nan_generic_req);
                status = target_if_nan_generic_req((*(nan_req)).psoc, (((((&raw mut (*(nan_req)).params)) as *mut nan_msg_params)) as *mut core::ffi::c_void));
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut nan_req: *mut nan_enable_req = ((req) as *mut nan_enable_req);
                status = target_if_nan_generic_req((*(nan_req)).psoc, (((((&raw mut (*(nan_req)).params)) as *mut nan_msg_params)) as *mut core::ffi::c_void));
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NAN req type\0".as_ptr()) as *const u8), ((b"target_if_nan_discovery_req\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_nan_register_tx_ops(mut tx_ops: *mut wlan_nan_tx_ops) {
    (*(tx_ops)).nan_discovery_req_tx = Some(target_if_nan_discovery_req);
    (*(tx_ops)).nan_datapath_req_tx = Some(target_if_nan_datapath_req);
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_nan_register_rx_ops(mut rx_ops: *mut wlan_nan_rx_ops) {
    (*(rx_ops)).nan_discovery_event_rx = Some(nan_discovery_event_handler);
    (*(rx_ops)).nan_datapath_event_rx = Some(nan_datapath_event_handler);
}

// source line 909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_nan_rsp_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut len: u32) -> i32 {
    let mut nan_rsp: *mut nan_event_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_event_params);
    let mut temp_evt_params: nan_event_params = { let mut __init: nan_event_params = core::mem::zeroed();
__init.psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
__init };
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_nan_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_nan_rsp_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_nan_event_rsp(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (temp_evt_params))) as *mut nan_event_params), (((&raw mut (buf_ptr))) as *mut *mut u8), wlan_get_nan_config(psoc));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing of event failed, %d\0".as_ptr()) as *const u8), ((b"target_if_nan_rsp_handler\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    nan_rsp = ((__qdf_mem_malloc((((32u64)).wrapping_add((((temp_evt_params).buf_len) as u64))), ((b"target_if_nan_rsp_handler\0".as_ptr()) as *const u8), (((937 as i32)) as u32))) as *mut nan_event_params);
    if (!(!(nan_rsp).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    qdf_mem_copy(((nan_rsp) as *mut core::ffi::c_void), (((((&raw mut (temp_evt_params))) as *mut nan_event_params)) as *const core::ffi::c_void), (((32u64)) as u32));
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((20 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to obtain psoc ref\0".as_ptr()) as *const u8), ((b"target_if_nan_rsp_handler\0".as_ptr()) as *const u8));
        return ((13 as i32)).wrapping_neg();
    }
    (*(nan_rsp)).psoc = psoc;
    qdf_mem_copy((((((&raw mut (*(nan_rsp)).buf)) as *mut u8)) as *mut core::ffi::c_void), ((buf_ptr) as *const core::ffi::c_void), (*(nan_rsp)).buf_len);
    (msg).bodyptr = ((nan_rsp) as *mut core::ffi::c_void);
    (msg).r#type = (((*(nan_rsp)).evt_type) as u16);
    (msg).callback = Some(target_if_nan_event_dispatcher);
    (msg).flush_callback = Some(target_if_nan_event_flush_cb);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"NAN Event sent: %d\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (959 as i32), ((b"target_if_nan_rsp_handler\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to post msg, status: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_rsp_handler\0".as_ptr()) as *const u8), status);
        target_if_nan_event_flush_cb((((&raw mut (msg))) as *mut scheduler_msg));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 969
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_nan_register_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((29 as i32)) as u32), Some(target_if_nan_rsp_handler), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((157 as i32)) as u32), Some(target_if_ndp_initiator_rsp_handler), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((163 as i32)) as u32), Some(target_if_nan_dmesg_handler), (0 as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        target_if_nan_deregister_events(psoc);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((158 as i32)) as u32), Some(target_if_ndp_ind_handler), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        target_if_nan_deregister_events(psoc);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((159 as i32)) as u32), Some(target_if_ndp_confirm_handler), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        target_if_nan_deregister_events(psoc);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((160 as i32)) as u32), Some(target_if_ndp_responder_rsp_handler), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        target_if_nan_deregister_events(psoc);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((161 as i32)) as u32), Some(target_if_ndp_end_ind_handler), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        target_if_nan_deregister_events(psoc);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((162 as i32)) as u32), Some(target_if_ndp_end_rsp_handler), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        target_if_nan_deregister_events(psoc);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((164 as i32)) as u32), Some(target_if_ndp_sch_update_handler), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        target_if_nan_deregister_events(psoc);
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(handle, (((165 as i32)) as u32), Some(target_if_ndp_host_event_handler), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event registration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_register_events\0".as_ptr()) as *const u8), ret);
        target_if_nan_deregister_events(psoc);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_nan_deregister_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    let mut handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_unregister_event_handler(handle, (((164 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event deregistration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8), ret);
        status = ret;
    }
    ret = wmi_unified_unregister_event_handler(handle, (((162 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event deregistration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8), ret);
        status = ret;
    }
    ret = wmi_unified_unregister_event_handler(handle, (((161 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event deregistration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8), ret);
        status = ret;
    }
    ret = wmi_unified_unregister_event_handler(handle, (((160 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event deregistration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8), ret);
        status = ret;
    }
    ret = wmi_unified_unregister_event_handler(handle, (((159 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event deregistration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8), ret);
        status = ret;
    }
    ret = wmi_unified_unregister_event_handler(handle, (((158 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event deregistration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8), ret);
        status = ret;
    }
    ret = wmi_unified_unregister_event_handler(handle, (((163 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event deregistration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8), ret);
        status = ret;
    }
    ret = wmi_unified_unregister_event_handler(handle, (((157 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event deregistration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8), ret);
        status = ret;
    }
    ret = wmi_unified_unregister_event_handler(handle, (((165 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi event deregistration failed, ret: %d\0".as_ptr()) as *const u8), ((b"target_if_nan_deregister_events\0".as_ptr()) as *const u8), ret);
        status = ret;
    }
    if (((0 as u32)) != (status)) {
        return (((16 as i32)) as u32);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_nan_set_vdev_feature_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut status: u32 = 0 as u32;
    let mut nan_features: u32 = 0 as u32;
    let mut param: vdev_set_params = core::mem::zeroed::<vdev_set_params>();
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_nan_set_vdev_feature_config\0".as_ptr()) as *const u8));
        return;
    }
    if (!(target_if_is_vdev_valid(vdev_id))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is invalid, reject the req: param id %d\0".as_ptr()) as *const u8), ((b"target_if_nan_set_vdev_feature_config\0".as_ptr()) as *const u8), ((vdev_id) as i32), (163 as i32));
        return;
    }
    ucfg_get_nan_feature_config(psoc, (((&raw mut (nan_features))) as *mut u32));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"vdev_id:%d NAN features:0x%x\0".as_ptr()) as *const u8), ((vdev_id) as i32), nan_features);
    (param).vdev_id = ((vdev_id) as u32);
    (param).param_id = (((163 as i32)) as u32);
    (param).param_value = nan_features;
    status = wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (param))) as *mut vdev_set_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set NAN_CONFIG_FEATURES(status = %d)\0".as_ptr()) as *const u8), ((b"target_if_nan_set_vdev_feature_config\0".as_ptr()) as *const u8), status);
    }
}

