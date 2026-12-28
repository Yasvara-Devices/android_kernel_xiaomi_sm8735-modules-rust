// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_vdev_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_vdev_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
unsafe extern "C" fn send_vdev_config_ratemask_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut config_ratemask_params) -> u32 {
    let mut cmd: *mut wmi_vdev_config_ratemask_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_config_ratemask_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = (((28u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_vdev_config_ratemask_cmd_tlv\0".as_ptr()) as *const u8), (((35 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"send_vdev_config_ratemask_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_config_ratemask_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (29818904 as u32);
    (*(cmd)).vdev_id = (((*(param)).vdev_id) as u32);
    (*(cmd)).r#type = (((*(param)).r#type) as u32);
    (*(cmd)).mask_lower32 = (*(param)).lower32;
    (*(cmd)).mask_higher32 = (*(param)).higher32;
    (*(cmd)).mask_lower32_2 = (*(param)).lower32_2;
    (*(cmd)).mask_higher32_2 = (*(param)).higher32_2;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id %d type %d lower32 0x%x lower32_2 0x%x\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).r#type, (*(cmd)).mask_lower32, (*(cmd)).mask_lower32_2);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"higher32 0x%x higher32_2 0x%x\0".as_ptr()) as *const u8), (*(cmd)).mask_higher32, (*(cmd)).mask_higher32_2);
    wmi_mtrace((((20500 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20500 as i32)) as u32), ((b"send_vdev_config_ratemask_cmd_tlv\0".as_ptr()) as *const u8), (((59 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting vdev ratemask failed\0".as_ptr()) as *const u8), ((b"send_vdev_config_ratemask_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 69
unsafe extern "C" fn send_beacon_send_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut beacon_params) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut cmd: *mut wmi_bcn_send_from_host = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bcn_send_from_host);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut dma_addr: u64 = 0 as u64;
    let mut dtim_flag: u32 = (0 as u32);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, (((32u64)) as u32), ((b"send_beacon_send_cmd_tlv\0".as_ptr()) as *const u8), (((78 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"send_beacon_send_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    if (*(param)).is_dtim_count_zero {
        { let __old = dtim_flag; let __nv = (__old | ((((1 as i32)) as u32))); dtim_flag = __nv; __nv };
        if (*(param)).is_bitctl_reqd {
            { let __old = dtim_flag; let __nv = (__old | ((((2 as i32)) as u32))); dtim_flag = __nv; __nv };
        }
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_bcn_send_from_host);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (10354716 as u32);
    (*(cmd)).vdev_id = (((*(param)).vdev_id) as u32);
    (*(cmd)).data_len = ((qdf_nbuf_len((*(param)).wbuf)) as u32);
    (*(cmd)).frame_ctrl = (((*(param)).frame_ctrl) as u32);
    (*(cmd)).dtim_flag = dtim_flag;
    dma_addr = qdf_nbuf_get_frag_paddr((*(param)).wbuf, (0 as u32));
    (*(cmd)).frag_ptr_lo = qdf_get_lower_32_bits(dma_addr);
    (*(cmd)).frag_ptr_hi = ((qdf_get_upper_32_bits(dma_addr)) & ((((31 as i32)) as u32)));
    (*(cmd)).bcn_antenna = (*(param)).bcn_txant;
    wmi_mtrace((((28674 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, (((32u64)) as u32), (((28674 as i32)) as u32), ((b"send_beacon_send_cmd_tlv\0".as_ptr()) as *const u8), (((109 as i32)) as u32));
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send bcn: %d\0".as_ptr()) as *const u8), ((b"send_beacon_send_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(wmi_buf);
    }
    return ret;
}

// source line 119
unsafe extern "C" fn extract_tbttoffset_num_vdevs_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut num_vdevs: *mut u32) -> u32 {
    let mut param_buf: *mut WMI_TBTTOFFSET_UPDATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TBTTOFFSET_UPDATE_EVENTID_param_tlvs);
    let mut tbtt_offset_event: *mut wmi_tbtt_offset_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tbtt_offset_event_fixed_param);
    let mut vdev_map: u32 = 0 as u32;
    param_buf = ((evt_buf) as *mut WMI_TBTTOFFSET_UPDATE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tbtt update ext event buffer\0".as_ptr()) as *const u8), ((b"extract_tbttoffset_num_vdevs_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tbtt_offset_event = (*(param_buf)).fixed_param;
    vdev_map = (*(tbtt_offset_event)).vdev_map;
    (*(num_vdevs)) = wmi_vdev_map_to_num_vdevs(vdev_map);
    return (0 as u32);
}

// source line 139
unsafe extern "C" fn send_peer_filter_set_tx_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut set_tx_peer_filter) -> u32 {
    let mut cmd: *mut wmi_peer_tx_filter_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_tx_filter_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((20u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_peer_filter_set_tx_cmd_tlv\0".as_ptr()) as *const u8), (((147 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_peer_tx_filter_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (70713360 as u32);
    (*(cmd)).vdev_id = (((*(param)).vdev_id) as u32);
    (*(cmd)).action = (*(param)).action;
    {
        (*((((&raw mut (*(cmd)).addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*(macaddr).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*(macaddr).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*(macaddr).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(macaddr).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*(macaddr).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*(macaddr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    wmi_mtrace((((24610 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((24610 as i32)) as u32), ((b"send_peer_filter_set_tx_cmd_tlv\0".as_ptr()) as *const u8), (((163 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set neighbour rx param\0".as_ptr()) as *const u8), ((b"send_peer_filter_set_tx_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 173
unsafe extern "C" fn send_vdev_set_neighbour_rx_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut set_neighbour_rx_params) -> u32 {
    let mut cmd: *mut wmi_vdev_filter_nrp_config_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_filter_nrp_config_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = (((44u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_vdev_set_neighbour_rx_cmd_tlv\0".as_ptr()) as *const u8), (((181 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"send_vdev_set_neighbour_rx_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_filter_nrp_config_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (31653928 as u32);
    (*(cmd)).vdev_id = (((*(param)).vdev_id) as u32);
    (*(cmd)).bssid_idx = (*(param)).idx;
    (*(cmd)).action = (*(param)).action;
    (*(cmd)).r#type = (*(param)).r#type;
    {
        (*((((&raw mut (*(cmd)).addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*(macaddr).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*(macaddr).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*(macaddr).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(macaddr).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*(macaddr).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*(macaddr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).flag = (0 as u32);
    wmi_mtrace((((20503 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20503 as i32)) as u32), ((b"send_vdev_set_neighbour_rx_cmd_tlv\0".as_ptr()) as *const u8), (((200 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set neighbour rx param\0".as_ptr()) as *const u8), ((b"send_vdev_set_neighbour_rx_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 210
unsafe extern "C" fn extract_vdev_start_resp_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut vdev_rsp: *mut vdev_start_response) -> u32 {
    let mut param_buf: *mut WMI_VDEV_START_RESP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_START_RESP_EVENTID_param_tlvs);
    let mut ev: *mut wmi_vdev_start_response_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_start_response_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_VDEV_START_RESP_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid start response event buffer\0".as_ptr()) as *const u8), ((b"extract_vdev_start_resp_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid start response event buffer\0".as_ptr()) as *const u8), ((b"extract_vdev_start_resp_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((vdev_rsp) as *mut core::ffi::c_void), (((44u64)) as u32));
    (*(vdev_rsp)).vdev_id = (((*(ev)).vdev_id) as u8);
    (*(vdev_rsp)).requestor_id = (*(ev)).requestor_id;
    match (((*(ev)).resp_type) as i128) {
        0 => '__kf_sw_1: {
            (*(vdev_rsp)).resp_type = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(vdev_rsp)).resp_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid start response event buffer\0".as_ptr()) as *const u8), ((b"extract_vdev_start_resp_tlv\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    (*(vdev_rsp)).status = (*(ev)).status;
    (*(vdev_rsp)).chain_mask = (*(ev)).chain_mask;
    (*(vdev_rsp)).smps_mode = (*(ev)).smps_mode;
    (*(vdev_rsp)).mac_id = (*(ev)).mac_id;
    (*(vdev_rsp)).cfgd_tx_streams = (*(ev)).cfgd_tx_streams;
    (*(vdev_rsp)).cfgd_rx_streams = (*(ev)).cfgd_rx_streams;
    (*(vdev_rsp)).max_allowed_tx_power = (((*(ev)).max_allowed_tx_power) as u32);
    if ((*(ev)).min_device_tx_pwr_valid) != 0 {
        (*(vdev_rsp)).min_allowed_tx_power = (((*(ev)).min_device_tx_pwr) as u32);
    }
    return (0 as u32);
}

// source line 257
unsafe extern "C" fn extract_vdev_delete_resp_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut delete_rsp: *mut vdev_delete_response) -> u32 {
    let mut param_buf: *mut WMI_VDEV_DELETE_RESP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_DELETE_RESP_EVENTID_param_tlvs);
    let mut ev: *mut wmi_vdev_delete_resp_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_delete_resp_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_VDEV_DELETE_RESP_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev delete response event buffer\0".as_ptr()) as *const u8), ((b"extract_vdev_delete_resp_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev delete response event\0".as_ptr()) as *const u8), ((b"extract_vdev_delete_resp_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((delete_rsp) as *mut core::ffi::c_void), (((1u64)) as u32));
    (*(delete_rsp)).vdev_id = (((*(ev)).vdev_id) as u8);
    return (0 as u32);
}

// source line 281
unsafe extern "C" fn extract_vdev_peer_delete_all_response_event_tlv(mut wmi_hdl: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut peer_delete_all_response) -> u32 {
    let mut param_buf: *mut WMI_VDEV_DELETE_ALL_PEER_RESP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_DELETE_ALL_PEER_RESP_EVENTID_param_tlvs);
    let mut ev: *mut wmi_vdev_delete_all_peer_resp_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_delete_all_peer_resp_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_VDEV_DELETE_ALL_PEER_RESP_EVENTID_param_tlvs);
    ev = (*(param_buf)).fixed_param;
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer_delete all response\0".as_ptr()) as *const u8), ((b"extract_vdev_peer_delete_all_response_event_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(param)).vdev_id = (((*(ev)).vdev_id) as u8);
    (*(param)).status = (((*(ev)).status) as u8);
    return (0 as u32);
}

// source line 305
unsafe extern "C" fn extract_vdev_stopped_param_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut vdev_id: *mut u32) -> u32 {
    let mut param_buf: *mut WMI_VDEV_STOPPED_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_STOPPED_EVENTID_param_tlvs);
    let mut resp_event: *mut wmi_vdev_stopped_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_stopped_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_VDEV_STOPPED_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event buffer\0".as_ptr()) as *const u8), ((b"extract_vdev_stopped_param_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    resp_event = (*(param_buf)).fixed_param;
    (*(vdev_id)) = (*(resp_event)).vdev_id;
    return (0 as u32);
}

// source line 322
unsafe extern "C" fn extract_ext_tbttoffset_num_vdevs_tlv(mut wmi_hdl: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut num_vdevs: *mut u32) -> u32 {
    let mut param_buf: *mut WMI_TBTTOFFSET_EXT_UPDATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TBTTOFFSET_EXT_UPDATE_EVENTID_param_tlvs);
    let mut tbtt_offset_ext_event: *mut wmi_tbtt_offset_ext_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tbtt_offset_ext_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TBTTOFFSET_EXT_UPDATE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tbtt update ext event buffer\0".as_ptr()) as *const u8), ((b"extract_ext_tbttoffset_num_vdevs_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tbtt_offset_ext_event = (*(param_buf)).fixed_param;
    (*(num_vdevs)) = (*(tbtt_offset_ext_event)).num_vdevs;
    return (0 as u32);
}

// source line 342
unsafe extern "C" fn extract_tbttoffset_update_params_tlv(mut wmi_hdl: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut idx: u8, mut tbtt_param: *mut tbttoffset_params) -> u32 {
    let mut param_buf: *mut WMI_TBTTOFFSET_UPDATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TBTTOFFSET_UPDATE_EVENTID_param_tlvs);
    let mut tbtt_offset_event: *mut wmi_tbtt_offset_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tbtt_offset_event_fixed_param);
    let mut vdev_map: u32 = 0 as u32;
    param_buf = ((evt_buf) as *mut WMI_TBTTOFFSET_UPDATE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tbtt update event buffer\0".as_ptr()) as *const u8), ((b"extract_tbttoffset_update_params_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tbtt_offset_event = (*(param_buf)).fixed_param;
    vdev_map = (*(tbtt_offset_event)).vdev_map;
    (*(tbtt_param)).vdev_id = wmi_vdev_map_to_vdev_id(vdev_map, ((idx) as u32));
    if (((*(tbtt_param)).vdev_id) == ((((255 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    (*(tbtt_param)).tbttoffset = (*((*(param_buf)).tbttoffset_list).wrapping_offset(((*(tbtt_param)).vdev_id) as isize));
    if !((*(param_buf)).tbtt_qtime_low_us_list).is_null() {
        (*(tbtt_param)).vdev_tbtt_qtime_lo = (*((*(param_buf)).tbtt_qtime_low_us_list).wrapping_offset(((*(tbtt_param)).vdev_id) as isize));
    }
    if !((*(param_buf)).tbtt_qtime_high_us_list).is_null() {
        (*(tbtt_param)).vdev_tbtt_qtime_hi = (*((*(param_buf)).tbtt_qtime_high_us_list).wrapping_offset(((*(tbtt_param)).vdev_id) as isize));
    }
    return (0 as u32);
}

// source line 374
unsafe extern "C" fn extract_ext_tbttoffset_update_params_tlv(mut wmi_hdl: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut idx: u8, mut tbtt_param: *mut tbttoffset_params) -> u32 {
    let mut param_buf: *mut WMI_TBTTOFFSET_EXT_UPDATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TBTTOFFSET_EXT_UPDATE_EVENTID_param_tlvs);
    let mut tbtt_offset_info: *mut wmi_tbtt_offset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tbtt_offset_info);
    param_buf = ((evt_buf) as *mut WMI_TBTTOFFSET_EXT_UPDATE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tbtt update event buffer\0".as_ptr()) as *const u8), ((b"extract_ext_tbttoffset_update_params_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tbtt_offset_info = (((((*(param_buf)).tbtt_offset_info).wrapping_offset((idx) as isize))) as *mut wmi_tbtt_offset_info);
    (*(tbtt_param)).vdev_id = (*(tbtt_offset_info)).vdev_id;
    (*(tbtt_param)).tbttoffset = (*(tbtt_offset_info)).tbttoffset;
    (*(tbtt_param)).vdev_tbtt_qtime_lo = (*(tbtt_offset_info)).tbtt_qtime_low_us;
    (*(tbtt_param)).vdev_tbtt_qtime_hi = (*(tbtt_offset_info)).tbtt_qtime_high_us;
    return (0 as u32);
}

// source line 397
unsafe extern "C" fn extract_muedca_params_tlv(mut wmi_hdl: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut muedca_param_list: *mut muedca_params) -> u32 {
    let mut param_buf: *mut WMI_MUEDCA_PARAMS_CONFIG_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_MUEDCA_PARAMS_CONFIG_EVENTID_param_tlvs);
    let mut muedca_param: *mut wmi_muedca_params_config_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_muedca_params_config_event_fixed_param);
    let mut i: i32 = 0 as i32;
    param_buf = ((evt_buf) as *mut WMI_MUEDCA_PARAMS_CONFIG_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid muedca evt buffer\0".as_ptr()) as *const u8), ((b"extract_muedca_params_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    muedca_param = (*(param_buf)).fixed_param;
    (*(muedca_param_list)).pdev_id = (((*((*(wmi_hdl)).ops)).convert_target_pdev_id_to_host).unwrap_unchecked())(wmi_hdl, (*(muedca_param)).pdev_id);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(muedca_param_list)).muedca_aifsn)) as *mut u8)).wrapping_offset((i) as isize)) = (((((*((((&raw mut (*(muedca_param)).aifsn)) as *mut u32)).wrapping_offset((i) as isize))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (*(muedca_param_list)).muedca_ecwmin)) as *mut u8)).wrapping_offset((i) as isize)) = (((((*((((&raw mut (*(muedca_param)).ecwmin)) as *mut u32)).wrapping_offset((i) as isize))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (*(muedca_param_list)).muedca_ecwmax)) as *mut u8)).wrapping_offset((i) as isize)) = (((((*((((&raw mut (*(muedca_param)).ecwmax)) as *mut u32)).wrapping_offset((i) as isize))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (*(muedca_param_list)).muedca_timer)) as *mut u8)).wrapping_offset((i) as isize)) = (((((*((((&raw mut (*(muedca_param)).muedca_expiration_time)) as *mut u32)).wrapping_offset((i) as isize))) & ((((255 as i32)) as u32)))) as u8);
        }
    }
    return (0 as u32);
}

// source line 431
unsafe extern "C" fn vdev_param_sr_prohibit_send_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut sr_prohibit_param) -> u32 {
    let mut cmd: *mut wmi_vdev_param_enable_sr_prohibit_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_param_enable_sr_prohibit_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = (((16u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"vdev_param_sr_prohibit_send_tlv\0".as_ptr()) as *const u8), (((438 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"vdev_param_sr_prohibit_send_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_param_enable_sr_prohibit_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (72876044 as u32);
    (*(cmd)).vdev_id = (((*(param)).vdev_id) as u32);
    (*(cmd)).tidmap = (0 as u32);
    (*(cmd)).prohibit_enable = (((*(param)).sr_he_siga_val15_allowed) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"SR Prohibit enabled: %d\0".as_ptr()) as *const u8), (*(cmd)).prohibit_enable);
    wmi_mtrace((((20532 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20532 as i32)) as u32), ((b"vdev_param_sr_prohibit_send_tlv\0".as_ptr()) as *const u8), (((457 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set neighbour rx param\0".as_ptr()) as *const u8), ((b"vdev_param_sr_prohibit_send_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 466
unsafe extern "C" fn wmi_vdev_attach_sr_cmds_tlv(mut wmi_ops: *mut wmi_ops) {
    if (!(!(wmi_ops).is_null())) {
        return;
    }
    (*(wmi_ops)).vdev_param_sr_prohibit_send = Some(vdev_param_sr_prohibit_send_tlv);
}

// source line 481
unsafe extern "C" fn set_peer_tx_vlan_config(mut cmd: *mut wmi_peer_config_vlan_cmd_fixed_param, mut cfg: *mut peer_vlan_config_param) {
    {
        { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((peer_vlan_config_param::__bf_get_tx_cmd(((cfg) as *const peer_vlan_config_param))) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((peer_vlan_config_param::__bf_get_tx_strip_insert(((cfg) as *const peer_vlan_config_param))) as u32)) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    if (((((peer_vlan_config_param::__bf_get_tx_strip_insert_inner(((cfg) as *const peer_vlan_config_param))) as i32)) != 0) && ((((peer_vlan_config_param::__bf_get_tx_strip_insert(((cfg) as *const peer_vlan_config_param))) as i32)) != 0)) {
        {
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((peer_vlan_config_param::__bf_get_tx_strip_insert_inner(((cfg) as *const peer_vlan_config_param))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).insert_vlan_tci)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65535 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).insert_vlan_tci)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(cfg)).insert_vlan_inner_tci) as u32)) & ((65535 as u32))))); *__lp = __nv; __nv };
        }
    }
    if (((((peer_vlan_config_param::__bf_get_tx_strip_insert_outer(((cfg) as *const peer_vlan_config_param))) as i32)) != 0) && ((((peer_vlan_config_param::__bf_get_tx_strip_insert(((cfg) as *const peer_vlan_config_param))) as i32)) != 0)) {
        {
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((peer_vlan_config_param::__bf_get_tx_strip_insert_outer(((cfg) as *const peer_vlan_config_param))) as u32)) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).insert_vlan_tci)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294901760 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).insert_vlan_tci)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(cfg)).insert_vlan_outer_tci) as u32)) & ((65535 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
        }
    }
}

// source line 510
unsafe extern "C" fn wmi_set_peer_vlan_config(mut cmd: *mut wmi_peer_config_vlan_cmd_fixed_param, mut param: *mut peer_vlan_config_param) {
    if (peer_vlan_config_param::__bf_get_tx_cmd(((param) as *const peer_vlan_config_param))) != 0 {
        set_peer_tx_vlan_config(cmd, param);
    }
    if (peer_vlan_config_param::__bf_get_rx_cmd(((param) as *const peer_vlan_config_param))) != 0 {
        {
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((peer_vlan_config_param::__bf_get_rx_cmd(((param) as *const peer_vlan_config_param))) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((peer_vlan_config_param::__bf_get_rx_strip_c_tag(((param) as *const peer_vlan_config_param))) as u32)) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((64 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((peer_vlan_config_param::__bf_get_rx_strip_s_tag(((param) as *const peer_vlan_config_param))) as u32)) & ((1 as u32)))) << (((6 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((128 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((peer_vlan_config_param::__bf_get_rx_insert_c_tag(((param) as *const peer_vlan_config_param))) as u32)) & ((1 as u32)))) << (((7 as i32)) as u32)))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((256 as u32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cmd)).peer_vlan_config_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((peer_vlan_config_param::__bf_get_rx_insert_s_tag(((param) as *const peer_vlan_config_param))) as u32)) & ((1 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
        }
    }
}

// source line 540
unsafe extern "C" fn send_peer_vlan_config_cmd_tlv(mut wmi: *mut wmi_unified, mut peer_addr: *mut u8, mut param: *mut peer_vlan_config_param) -> u32 {
    let mut cmd: *mut wmi_peer_config_vlan_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_config_vlan_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((24u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi, len, ((b"send_peer_vlan_config_cmd_tlv\0".as_ptr()) as *const u8), (((548 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_peer_config_vlan_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (55574548 as u32);
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*(peer_addr).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*(peer_addr).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*(peer_addr).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(peer_addr).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*(peer_addr).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*(peer_addr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).vdev_id = (((*(param)).vdev_id) as u32);
    wmi_set_peer_vlan_config(cmd, param);
    if (wmi_unified_cmd_send_fl(wmi, buf, len, (((24606 as i32)) as u32), ((b"send_peer_vlan_config_cmd_tlv\0".as_ptr()) as *const u8), (((564 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send peer hw vlan acceleration command\0".as_ptr()) as *const u8), ((b"send_peer_vlan_config_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_vdev_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut wmi_ops: *mut wmi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ops);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi handle\0".as_ptr()) as *const u8), ((b"wmi_vdev_attach_tlv\0".as_ptr()) as *const u8));
        return;
    }
    wmi_ops = (*(wmi_handle)).ops;
    (*(wmi_ops)).extract_vdev_delete_resp = Some(extract_vdev_delete_resp_tlv);
    (*(wmi_ops)).extract_vdev_stopped_param = Some(extract_vdev_stopped_param_tlv);
    (*(wmi_ops)).extract_vdev_start_resp = Some(extract_vdev_start_resp_tlv);
    (*(wmi_ops)).extract_vdev_peer_delete_all_response_event = Some(extract_vdev_peer_delete_all_response_event_tlv);
    (*(wmi_ops)).extract_tbttoffset_num_vdevs = Some(extract_tbttoffset_num_vdevs_tlv);
    (*(wmi_ops)).extract_tbttoffset_update_params = Some(extract_tbttoffset_update_params_tlv);
    (*(wmi_ops)).extract_ext_tbttoffset_update_params = Some(extract_ext_tbttoffset_update_params_tlv);
    (*(wmi_ops)).extract_ext_tbttoffset_num_vdevs = Some(extract_ext_tbttoffset_num_vdevs_tlv);
    (*(wmi_ops)).extract_muedca_params_handler = Some(extract_muedca_params_tlv);
    (*(wmi_ops)).send_vdev_set_neighbour_rx_cmd = Some(send_vdev_set_neighbour_rx_cmd_tlv);
    (*(wmi_ops)).send_beacon_send_cmd = Some(send_beacon_send_cmd_tlv);
    (*(wmi_ops)).send_vdev_config_ratemask_cmd = Some(send_vdev_config_ratemask_cmd_tlv);
    (*(wmi_ops)).send_peer_filter_set_tx_cmd = Some(send_peer_filter_set_tx_cmd_tlv);
    (*(wmi_ops)).send_peer_vlan_config_cmd = Some(send_peer_vlan_config_cmd_tlv);
    wmi_vdev_attach_sr_cmds_tlv(wmi_ops);
}

