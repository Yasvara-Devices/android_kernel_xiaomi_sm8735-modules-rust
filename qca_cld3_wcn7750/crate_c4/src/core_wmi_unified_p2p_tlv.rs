// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_p2p_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_p2p_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
unsafe extern "C" fn send_set_p2pgo_noa_req_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut noa: *mut p2p_ps_params) -> u32 {
    let mut cmd: *mut wmi_p2p_set_noa_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_set_noa_cmd_fixed_param);
    let mut noa_discriptor: *mut wmi_p2p_noa_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_noa_descriptor);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut duration: u32 = 0 as u32;
    '__lbl_end: {
        len = (((40 as u64)) as u16);
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_p2pgo_noa_req_cmd_tlv\0".as_ptr()) as *const u8), (((44 as i32)) as u32));
        if (!(!(buf).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        buf_ptr = qdf_nbuf_data(buf);
        cmd = ((buf_ptr) as *mut wmi_p2p_set_noa_cmd_fixed_param);
        (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (14090252 as u32);
        duration = (if (((((*(noa)).count) as i32)) == ((1 as i32))) { (*(noa)).single_noa_duration } else { (*(noa)).duration });
        (*(cmd)).vdev_id = (((*(noa)).session_id) as u32);
        (*(cmd)).enable = (((if (duration) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
        (*(cmd)).num_noa = (((1 as i32)) as u32);
        (*((((buf_ptr).wrapping_offset(((16u64)) as isize)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179668 as u64)) as u32);
        noa_discriptor = ((((buf_ptr).wrapping_offset(((16u64)) as isize)).wrapping_offset(((4 as u64)) as isize)) as *mut wmi_p2p_noa_descriptor);
        (*((((&raw mut (*(noa_discriptor)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (5832720 as u32);
        (*(noa_discriptor)).type_count = (((*(noa)).count) as u32);
        (*(noa_discriptor)).duration = duration;
        (*(noa_discriptor)).interval = (*(noa)).interval;
        (*(noa_discriptor)).start_time = (*(noa)).start;
        __qdf_trace_noop((((49 as i32)) as u32), ((b"SET P2P GO NOA:vdev_id:%d count:%d duration:%d interval:%d start:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (((*(noa)).count) as i32), (*(noa_discriptor)).duration, (*(noa)).interval, (*(noa)).start);
        wmi_mtrace((((126978 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
        status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((126978 as i32)) as u32), ((b"send_set_p2pgo_noa_req_cmd_tlv\0".as_ptr()) as *const u8), (((80 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_FWTEST_P2P_SET_NOA_PARAM_CMDID\0".as_ptr()) as *const u8), ((b"send_set_p2pgo_noa_req_cmd_tlv\0".as_ptr()) as *const u8));
            wmi_buf_free(buf);
        }
    } // label: end
    return status;
    0 as u32
}

// source line 97
unsafe extern "C" fn send_set_p2pgo_oppps_req_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut oppps: *mut p2p_ps_params) -> u32 {
    let mut cmd: *mut wmi_p2p_set_oppps_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_set_oppps_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        buf = wmi_buf_alloc_fl(wmi_handle, (((12u64)) as u32), ((b"send_set_p2pgo_oppps_req_cmd_tlv\0".as_ptr()) as *const u8), (((104 as i32)) as u32));
        if (!(!(buf).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        cmd = ((qdf_nbuf_data(buf)) as *mut wmi_p2p_set_oppps_cmd_fixed_param);
        (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (14024712 as u32);
        (*(cmd)).vdev_id = (((*(oppps)).session_id) as u32);
        if ((*(oppps)).ctwindow) != 0 {
            { let __lp = ((&raw mut (*(cmd)).oppps_attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).oppps_attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).oppps_attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((254 as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).oppps_attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(oppps)).ctwindow) & ((((127 as i32)) as u32)))) << (((1 as i32)) as u32))) & ((((254 as i32)) as u32))))); *__lp = __nv; __nv };
        }
        __qdf_trace_noop((((49 as i32)) as u32), ((b"SET P2P GO OPPPS:vdev_id:%d ctwindow:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(oppps)).ctwindow);
        wmi_mtrace((((53257 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
        status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((12u64)) as u32), (((53257 as i32)) as u32), ((b"send_set_p2pgo_oppps_req_cmd_tlv\0".as_ptr()) as *const u8), (((124 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_P2P_SET_OPPPS_PARAM_CMDID\0".as_ptr()) as *const u8), ((b"send_set_p2pgo_oppps_req_cmd_tlv\0".as_ptr()) as *const u8));
            wmi_buf_free(buf);
        }
    } // label: end
    return status;
    0 as u32
}

// source line 142
unsafe extern "C" fn extract_p2p_noa_ev_param_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut p2p_noa_info) -> u32 {
    let mut param_tlvs: *mut WMI_P2P_NOA_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_P2P_NOA_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_p2p_noa_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_noa_event_fixed_param);
    let mut i: u8 = 0 as u8;
    let mut wmi_noa_info: *mut wmi_p2p_noa_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_noa_info);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut descriptors: u32 = 0 as u32;
    param_tlvs = ((evt_buf) as *mut WMI_P2P_NOA_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid P2P NoA event buffer\0".as_ptr()) as *const u8), ((b"extract_p2p_noa_ev_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: noa information param is null\0".as_ptr()) as *const u8), ((b"extract_p2p_noa_ev_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fixed_param = (*(param_tlvs)).fixed_param;
    buf_ptr = ((fixed_param) as *mut u8);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
    wmi_noa_info = ((buf_ptr) as *mut wmi_p2p_noa_info);
    if (!(((((*(wmi_noa_info)).noa_attributes) & ((((1 as i32)) as u32)))) != 0)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: noa attr is not modified\0".as_ptr()) as *const u8), ((b"extract_p2p_noa_ev_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).vdev_id = (*(fixed_param)).vdev_id;
    (*(param)).index = (((((((((*(wmi_noa_info)).noa_attributes) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8)) as u32);
    (*(param)).opps_ps = (((((((((*(wmi_noa_info)).noa_attributes) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8)) as u32);
    (*(param)).ct_window = (((((((((*(wmi_noa_info)).noa_attributes) & ((((16646144 as i32)) as u32)))) >> (((17 as i32)) as u32))) as u8)) as u32);
    descriptors = (((((*(wmi_noa_info)).noa_attributes) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
    (*(param)).num_desc = ((((descriptors) as u8)) as u32);
    if (((*(param)).num_desc) > ((((4 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num desc: %d\0".as_ptr()) as *const u8), ((b"extract_p2p_noa_ev_param_tlv\0".as_ptr()) as *const u8), (*(param)).num_desc);
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"index %u, opps_ps %u, ct_window %u, num_descriptors = %u\0".as_ptr()) as *const u8), (*(param)).index, (*(param)).opps_ps, (*(param)).ct_window, (*(param)).num_desc);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(param)).num_desc))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(param)).noa_desc)) as *mut noa_descriptor)).wrapping_offset((i) as isize))).type_count = ((((((*((((&raw mut (*(wmi_noa_info)).noa_descriptors)) as *mut wmi_p2p_noa_descriptor)).wrapping_offset((i) as isize))).type_count) as u8)) as u32);
            ((*((((&raw mut (*(param)).noa_desc)) as *mut noa_descriptor)).wrapping_offset((i) as isize))).duration = ((*((((&raw mut (*(wmi_noa_info)).noa_descriptors)) as *mut wmi_p2p_noa_descriptor)).wrapping_offset((i) as isize))).duration;
            ((*((((&raw mut (*(param)).noa_desc)) as *mut noa_descriptor)).wrapping_offset((i) as isize))).interval = ((*((((&raw mut (*(wmi_noa_info)).noa_descriptors)) as *mut wmi_p2p_noa_descriptor)).wrapping_offset((i) as isize))).interval;
            ((*((((&raw mut (*(param)).noa_desc)) as *mut noa_descriptor)).wrapping_offset((i) as isize))).start_time = ((*((((&raw mut (*(wmi_noa_info)).noa_descriptors)) as *mut wmi_p2p_noa_descriptor)).wrapping_offset((i) as isize))).start_time;
            __qdf_trace_noop((((49 as i32)) as u32), ((b"NoA descriptor[%d] type_count %u, duration %u, interval %u, start_time = %u\0".as_ptr()) as *const u8), ((i) as i32), ((*((((&raw mut (*(param)).noa_desc)) as *mut noa_descriptor)).wrapping_offset((i) as isize))).type_count, ((*((((&raw mut (*(param)).noa_desc)) as *mut noa_descriptor)).wrapping_offset((i) as isize))).duration, ((*((((&raw mut (*(param)).noa_desc)) as *mut noa_descriptor)).wrapping_offset((i) as isize))).interval, ((*((((&raw mut (*(param)).noa_desc)) as *mut noa_descriptor)).wrapping_offset((i) as isize))).start_time);
        }
    }
    return (0 as u32);
}

// source line 211
unsafe extern "C" fn extract_mac_addr_rx_filter_evt_param_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut p2p_set_mac_filter_evt) -> u32 {
    let mut param_buf: *mut WMI_VDEV_ADD_MAC_ADDR_TO_RX_FILTER_STATUS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_ADD_MAC_ADDR_TO_RX_FILTER_STATUS_EVENTID_param_tlvs);
    let mut event: *mut wmi_vdev_add_mac_addr_to_rx_filter_status_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_add_mac_addr_to_rx_filter_status_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_VDEV_ADD_MAC_ADDR_TO_RX_FILTER_STATUS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action frame filter mac event\0".as_ptr()) as *const u8), ((b"extract_mac_addr_rx_filter_evt_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    event = (*(param_buf)).fixed_param;
    if (!(!(event).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fixed param\0".as_ptr()) as *const u8), ((b"extract_mac_addr_rx_filter_evt_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(param)).vdev_id = (*(event)).vdev_id;
    (*(param)).status = (*(event)).status;
    return (0 as u32);
}

// source line 237
unsafe extern "C" fn send_p2p_ap_assist_dfs_group_params_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut p2p_ap_assist_dfs_group_params) -> u32 {
    let mut cmd: *mut wmi_p2p_go_dfs_ap_config_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_go_dfs_ap_config_fixed_param);
    let mut len: u32 = 0 as u32;
    let mut is_valid_bssid: bool = ((0 as i32)) != 0;
    let mut is_valid_non_tx_bssid: bool = ((0 as i32)) != 0;
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac_buf: *mut _wmi_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _wmi_mac_addr);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMA context is invalid!\0".as_ptr()) as *const u8), ((b"send_p2p_ap_assist_dfs_group_params_cmd_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    len = (((20 as u64)) as u32);
    if (!(qdf_is_macaddr_zero((((((&raw mut (*(params)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        is_valid_bssid = ((1 as i32)) != 0;
        { let __old = len; let __nv = __old.wrapping_add((((8u64)) as u32)); len = __nv; __nv };
    }
    if (!(qdf_is_macaddr_zero((((((&raw mut (*(params)).non_tx_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        is_valid_non_tx_bssid = ((1 as i32)) != 0;
        { let __old = len; let __nv = __old.wrapping_add((((8u64)) as u32)); len = __nv; __nv };
    }
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_p2p_ap_assist_dfs_group_params_cmd_tlv\0".as_ptr()) as *const u8), (((265 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_p2p_ap_assist_dfs_group_params_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    buf = qdf_nbuf_data(wmi_buf);
    cmd = ((buf) as *mut wmi_p2p_go_dfs_ap_config_fixed_param);
    { let __old = buf; let __nv = __old.wrapping_offset(((12u64)) as isize); buf = __nv; __nv };
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (81592328 as u32);
    (*(cmd)).vdev_id = (((*(params)).vdev_id) as u32);
    (*(cmd)).set = ((is_valid_bssid) as u32);
    (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1245184 as i32)) as u64)) | (((((((is_valid_bssid) as u64)).wrapping_mul((8u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    if is_valid_bssid {
        mac_buf = (((buf).wrapping_offset(((4 as u64)) as isize)) as *mut _wmi_mac_addr);
        {
            (*(mac_buf)).mac_addr31to0 = (((((((((*((((((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
            (*(mac_buf)).mac_addr47to32 = (((((((*((((((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
        }
    }
    { let __old = buf; let __nv = __old.wrapping_offset(((((4 as u64)).wrapping_add(((((is_valid_bssid) as u64)).wrapping_mul((8u64)))))) as isize); buf = __nv; __nv };
    (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1245184 as i32)) as u64)) | (((((((is_valid_non_tx_bssid) as u64)).wrapping_mul((8u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    if is_valid_non_tx_bssid {
        mac_buf = (((buf).wrapping_offset(((4 as u64)) as isize)) as *mut _wmi_mac_addr);
        {
            (*(mac_buf)).mac_addr31to0 = (((((((((*((((((((&raw mut ((*(params)).non_tx_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((((((&raw mut ((*(params)).non_tx_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((((((&raw mut ((*(params)).non_tx_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((((((&raw mut ((*(params)).non_tx_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
            (*(mac_buf)).mac_addr47to32 = (((((((*((((((((&raw mut ((*(params)).non_tx_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((((((&raw mut ((*(params)).non_tx_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
        }
    }
    status = wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((53260 as i32)) as u32), ((b"send_p2p_ap_assist_dfs_group_params_cmd_tlv\0".as_ptr()) as *const u8), (((302 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send P2P DFS assisted AP params\0".as_ptr()) as *const u8), ((b"send_p2p_ap_assist_dfs_group_params_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 313
unsafe extern "C" fn extract_p2p_ap_assist_dfs_group_bmiss_param_tlv(mut wmi_handle: *mut wmi_unified, mut ev_buf: *mut core::ffi::c_void, mut data: *mut u8) -> u32 {
    let mut buf: *mut WMI_P2P_CLI_DFS_AP_BMISS_DETECTED_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_P2P_CLI_DFS_AP_BMISS_DETECTED_EVENTID_param_tlvs);
    let mut event: *mut wmi_p2p_cli_dfs_ap_bmiss_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_cli_dfs_ap_bmiss_fixed_param);
    buf = ((ev_buf) as *mut WMI_P2P_CLI_DFS_AP_BMISS_DETECTED_EVENTID_param_tlvs);
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event data\0".as_ptr()) as *const u8), ((b"extract_p2p_ap_assist_dfs_group_bmiss_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    event = (*(buf)).fixed_param;
    if (!(!(event).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fixed param\0".as_ptr()) as *const u8), ((b"extract_p2p_ap_assist_dfs_group_bmiss_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(data)) = (((*(event)).vdev_id) as u8);
    return (0 as u32);
}

// source line 343
unsafe extern "C" fn send_p2p_lo_start_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut p2p_lo_start) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_p2p_lo_start_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_lo_start_cmd_fixed_param);
    let mut len: i32 = (((44u64)) as i32);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
    let mut device_types_len_aligned: i32 = 0 as i32;
    let mut probe_resp_len_aligned: i32 = 0 as i32;
    if (!(!(param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lo start param is null\0".as_ptr()) as *const u8), ((b"send_p2p_lo_start_cmd_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id: %d\0".as_ptr()) as *const u8), (*(param)).vdev_id);
    device_types_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(param)).dev_types_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as i32);
    probe_resp_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(param)).probe_resp_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as i32);
    { let __old = len; let __nv = __old.wrapping_add((((((((8 as u64)).wrapping_add(((device_types_len_aligned) as u64)))).wrapping_add(((probe_resp_len_aligned) as u64)))) as i32)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_p2p_lo_start_cmd_tlv\0".as_ptr()) as *const u8), (((371 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_p2p_lo_start_cmd_fixed_param);
    buf_ptr = qdf_nbuf_data(buf);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (35782696 as u32);
    (*(cmd)).vdev_id = (*(param)).vdev_id;
    (*(cmd)).ctl_flags = (*(param)).ctl_flags;
    (*(cmd)).channel = (*(param)).freq;
    (*(cmd)).period = (*(param)).period;
    (*(cmd)).interval = (*(param)).interval;
    (*(cmd)).count = (*(param)).count;
    (*(cmd)).device_types_len = (*(param)).dev_types_len;
    (*(cmd)).prob_resp_len = (*(param)).probe_resp_len;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((44u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) | (((device_types_len_aligned) & ((65535 as i32)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(param)).device_types) as *const core::ffi::c_void), (*(param)).dev_types_len);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset((device_types_len_aligned) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) | (((probe_resp_len_aligned) & ((65535 as i32)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(param)).probe_resp_tmplt) as *const core::ffi::c_void), (*(param)).probe_resp_len);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Sending WMI_P2P_LO_START command, channel=%d, period=%d, interval=%d, count=%d\0".as_ptr()) as *const u8), (*(cmd)).channel, (*(cmd)).period, (*(cmd)).interval, (*(cmd)).count);
    wmi_mtrace((((53258 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((53258 as i32)) as u32), ((b"send_p2p_lo_start_cmd_tlv\0".as_ptr()) as *const u8), (((412 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send p2p lo start: %d\0".as_ptr()) as *const u8), ((b"send_p2p_lo_start_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
        return status;
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Successfully sent WMI_P2P_LO_START\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 431
unsafe extern "C" fn send_p2p_lo_stop_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_p2p_lo_stop_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_lo_stop_cmd_fixed_param);
    let mut len: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    len = (((8u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_p2p_lo_stop_cmd_tlv\0".as_ptr()) as *const u8), (((442 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_p2p_lo_stop_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (35848196 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Sending WMI_P2P_LO_STOP command\0".as_ptr()) as *const u8));
    wmi_mtrace((((53259 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((53259 as i32)) as u32), ((b"send_p2p_lo_stop_cmd_tlv\0".as_ptr()) as *const u8), (((459 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send p2p lo stop: %d\0".as_ptr()) as *const u8), ((b"send_p2p_lo_stop_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
        return status;
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Successfully sent WMI_P2P_LO_STOP\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 480
unsafe extern "C" fn extract_p2p_lo_stop_ev_param_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut p2p_lo_event) -> u32 {
    let mut param_tlvs: *mut WMI_P2P_LISTEN_OFFLOAD_STOPPED_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_P2P_LISTEN_OFFLOAD_STOPPED_EVENTID_param_tlvs);
    let mut lo_param: *mut wmi_p2p_lo_stopped_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_p2p_lo_stopped_event_fixed_param);
    param_tlvs = ((evt_buf) as *mut WMI_P2P_LISTEN_OFFLOAD_STOPPED_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid P2P lo stop event buffer\0".as_ptr()) as *const u8), ((b"extract_p2p_lo_stop_ev_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lo stop event param is null\0".as_ptr()) as *const u8), ((b"extract_p2p_lo_stop_ev_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    lo_param = (*(param_tlvs)).fixed_param;
    (*(param)).vdev_id = (*(lo_param)).vdev_id;
    (*(param)).reason_code = (*(lo_param)).reason;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id:%d, reason:%d\0".as_ptr()) as *const u8), (*(param)).vdev_id, (*(param)).reason_code);
    return (0 as u32);
}

// source line 508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_p2p_listen_offload_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_p2p_lo_start_cmd = Some(send_p2p_lo_start_cmd_tlv);
    (*(ops)).send_p2p_lo_stop_cmd = Some(send_p2p_lo_stop_cmd_tlv);
    (*(ops)).extract_p2p_lo_stop_ev_param = Some(extract_p2p_lo_stop_ev_param_tlv);
}

// source line 740
#[inline(always)]
unsafe extern "C" fn wmi_p2p_attach_usd_tlv(mut ops: *mut wmi_ops) {
}

// source line 745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_p2p_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_set_p2pgo_oppps_req_cmd = Some(send_set_p2pgo_oppps_req_cmd_tlv);
    (*(ops)).send_set_p2pgo_noa_req_cmd = Some(send_set_p2pgo_noa_req_cmd_tlv);
    (*(ops)).extract_p2p_noa_ev_param = Some(extract_p2p_noa_ev_param_tlv);
    (*(ops)).extract_mac_addr_rx_filter_evt_param = Some(extract_mac_addr_rx_filter_evt_param_tlv);
    (*(ops)).send_p2p_ap_assist_dfs_group_params = Some(send_p2p_ap_assist_dfs_group_params_cmd_tlv);
    (*(ops)).extract_p2p_ap_assist_dfs_group_bmiss = Some(extract_p2p_ap_assist_dfs_group_bmiss_param_tlv);
    wmi_p2p_attach_usd_tlv(ops);
    wmi_p2p_listen_offload_attach_tlv(wmi_handle);
}

