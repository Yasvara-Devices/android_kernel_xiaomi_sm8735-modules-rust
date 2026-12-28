// ===========================================================================
// LAYER 1: Module Core Logic — target_if_coap
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/coap/src/target_if_coap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
unsafe extern "C" fn target_if_wow_coap_buf_info_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut coap_priv: *mut wlan_coap_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_coap_comp_priv);
    let mut info: coap_buf_info = core::mem::zeroed::<coap_buf_info>();
    let mut cur: *mut coap_buf_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_node);
    let mut next: *mut coap_buf_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_node);
    '__lbl_out: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        info = { let mut __init: coap_buf_info = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_wow_coap_buf_info_event_handler\0".as_ptr()) as *const u8), scn, data);
            return ((22 as i32)).wrapping_neg();
        }
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_wow_coap_buf_info_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_wow_coap_buf_info_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        qdf_list_create((((&raw mut (info).info_list)) as *mut qdf_list_s), (0 as u32));
        status = wmi_unified_coap_extract_buf_info(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (info))) as *mut coap_buf_info));
        if (((0 as u32)) != (status)) {
            break '__lbl_out;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (info).vdev_id, (((99 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %d\0".as_ptr()) as *const u8), ((b"target_if_wow_coap_buf_info_event_handler\0".as_ptr()) as *const u8), (((info).vdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        coap_priv = wlan_get_vdev_coap_obj(vdev);
        if (((!(((*(coap_priv)).cache_get_cbk).is_some()))) || ((!(!((*(coap_priv)).cache_get_context).is_null())))) {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req id %d: callback or context is NULL\0".as_ptr()) as *const u8), ((b"target_if_wow_coap_buf_info_event_handler\0".as_ptr()) as *const u8), (*(coap_priv)).req_id);
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        (((*(coap_priv)).cache_get_cbk).unwrap_unchecked())((*(coap_priv)).cache_get_context, (((&raw mut (info))) as *mut coap_buf_info));
    } // label: out
    {
        { { let __v: *mut coap_buf_node = { {
}
((((((((*((((&raw mut (*((((&raw mut (info).info_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; cur = __v; __v }; { let __v: *mut coap_buf_node = { {
}
(((((((((*(cur)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut coap_buf_node = next; cur = __v; __v }; { let __v: *mut coap_buf_node = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cur)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (info).info_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            qdf_list_remove_node((((&raw mut (info).info_list)) as *mut qdf_list_s), (((&raw mut (*(cur)).node)) as *mut list_head));
            __qdf_mem_free((((*(cur)).payload) as *mut core::ffi::c_void));
            __qdf_mem_free(((cur) as *mut core::ffi::c_void));
        }
    }
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((99 as i32)) as u32));
    }
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 106
unsafe extern "C" fn target_if_coap_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret_val: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_coap_register_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_coap_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret_val = wmi_unified_register_event_handler(wmi_handle, (((267 as i32)) as u32), Some(target_if_wow_coap_buf_info_event_handler), (0 as u8));
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register coap buf info event cb\0".as_ptr()) as *const u8), ((b"target_if_coap_register_event_handler\0".as_ptr()) as *const u8));
    }
    return ret_val;
}

// source line 142
unsafe extern "C" fn target_if_coap_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_coap_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_coap_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(wmi_handle, (((267 as i32)) as u32));
    return (0 as u32);
}

// source line 170
unsafe extern "C" fn target_if_coap_offload_reply_enable(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coap_offload_reply_param) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    wmi_handle = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_coap_offload_reply_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_coap_add_pattern_cmd(wmi_handle, param);
}

// source line 194
unsafe extern "C" fn target_if_coap_offload_reply_disable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    wmi_handle = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_coap_offload_reply_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_coap_del_pattern_cmd(wmi_handle, wlan_vdev_get_id(vdev), req_id);
}

// source line 221
unsafe extern "C" fn target_if_coap_offload_periodic_tx_enable(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coap_offload_periodic_tx_param) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    wmi_handle = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_coap_offload_periodic_tx_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_coap_add_keepalive_pattern_cmd(wmi_handle, param);
}

// source line 246
unsafe extern "C" fn target_if_coap_offload_periodic_tx_disable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev_id: u8 = 0 as u8;
    pdev = wlan_vdev_get_pdev(vdev);
    wmi_handle = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_coap_offload_periodic_tx_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    return wmi_unified_coap_del_keepalive_pattern_cmd(wmi_handle, vdev_id, req_id);
}

// source line 273
unsafe extern "C" fn target_if_coap_offload_cache_get(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    wmi_handle = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_coap_offload_cache_get\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_coap_cache_get(wmi_handle, wlan_vdev_get_id(vdev), req_id);
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_coap_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut coap_ops: *mut wlan_lmac_if_coap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_coap_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if tx ops is NULL!\0".as_ptr()) as *const u8), ((b"target_if_coap_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coap_ops = (((&raw mut (*(tx_ops)).coap_ops)) as *mut wlan_lmac_if_coap_tx_ops);
    (*(coap_ops)).attach = Some(target_if_coap_register_event_handler);
    (*(coap_ops)).detach = Some(target_if_coap_unregister_event_handler);
    (*(coap_ops)).offload_reply_enable = Some(target_if_coap_offload_reply_enable);
    (*(coap_ops)).offload_reply_disable = Some(target_if_coap_offload_reply_disable);
    (*(coap_ops)).offload_periodic_tx_enable = Some(target_if_coap_offload_periodic_tx_enable);
    (*(coap_ops)).offload_periodic_tx_disable = Some(target_if_coap_offload_periodic_tx_disable);
    (*(coap_ops)).offload_cache_get = Some(target_if_coap_offload_cache_get);
    return (0 as u32);
}

