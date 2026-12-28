// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_roam_tlv
// Source: qcom/opensource/wlan/qcacld-3.0/components/wmi/src/wmi_unified_roam_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 49
unsafe extern "C" fn send_set_gateway_params_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut req: *mut gateway_update_req_param) -> u32 {
    let mut cmd: *mut wmi_roam_subnet_change_config_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_subnet_change_config_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: u32 = 0 as u32;
    let mut len: i32 = (((52u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_gateway_params_cmd_tlv\0".as_ptr()) as *const u8), (((57 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_roam_subnet_change_config_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (26345520 as u32);
    (*(cmd)).vdev_id = (*(req)).vdev_id;
    qdf_mem_copy((((((&raw mut (*(cmd)).inet_gw_ip_v4_addr)) as *mut WMI_IPV4_ADDR)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).ipv4_addr)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(cmd)).inet_gw_ip_v6_addr)) as *mut _WMI_IPV6_ADDR)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).ipv6_addr)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    {
        (*((((&raw mut (*(cmd)).inet_gw_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(req)).gw_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(req)).gw_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(req)).gw_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(req)).gw_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).inet_gw_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(req)).gw_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(req)).gw_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).max_retries = (*(req)).max_retries;
    (*(cmd)).timeout = (*(req)).timeout;
    (*(cmd)).num_skip_subnet_change_detection_bssid_list = (0 as u32);
    (*(cmd)).flag = (0 as u32);
    if ((*(req)).ipv4_addr_type) != 0 {
        { let __lp = ((&raw mut (*(cmd)).flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((*(req)).ipv6_addr_type) != 0 {
        { let __lp = ((&raw mut (*(cmd)).flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    wmi_mtrace((((45068 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45068 as i32)) as u32), ((b"send_set_gateway_params_cmd_tlv\0".as_ptr()) as *const u8), (((86 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send gw config parameter to fw, ret: %d\0".as_ptr()) as *const u8), ((b"send_set_gateway_params_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_lfr_subnet_detection_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_set_gateway_params_cmd = Some(send_set_gateway_params_cmd_tlv);
}

// source line 115
unsafe extern "C" fn send_set_rssi_monitoring_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut req: *mut rssi_monitor_param) -> u32 {
    let mut cmd: *mut wmi_rssi_breach_monitor_config_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rssi_breach_monitor_config_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: u32 = 0 as u32;
    let mut len: u32 = (((56u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_set_rssi_monitoring_cmd_tlv\0".as_ptr()) as *const u8), (((123 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_rssi_breach_monitor_config_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (26476596 as u32);
    (*(cmd)).vdev_id = (*(req)).vdev_id;
    (*(cmd)).request_id = (*(req)).request_id;
    (*(cmd)).lo_rssi_reenable_hysteresis = (0 as u32);
    (*(cmd)).hi_rssi_reenable_histeresis = (0 as u32);
    (*(cmd)).min_report_interval = (0 as u32);
    (*(cmd)).max_num_report = (((1 as i32)) as u32);
    if (*(req)).control {
        (*(cmd)).enabled_bitmap = (((9 as i32)) as u32);
        (*((((&raw mut (*(cmd)).low_rssi_breach_threshold)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(req)).min_rssi) as u32);
        (*((((&raw mut (*(cmd)).hi_rssi_breach_threshold)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(req)).max_rssi) as u32);
    } else {
        (*(cmd)).enabled_bitmap = (0 as u32);
        (*((((&raw mut (*(cmd)).low_rssi_breach_threshold)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
        (*((((&raw mut (*(cmd)).hi_rssi_breach_threshold)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    }
    wmi_mtrace((((118799 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((118799 as i32)) as u32), ((b"send_set_rssi_monitoring_cmd_tlv\0".as_ptr()) as *const u8), (((152 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_RSSI_BREACH_MONITOR_CONFIG_CMDID\0".as_ptr()) as *const u8), ((b"send_set_rssi_monitoring_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Sent WMI_RSSI_BREACH_MONITOR_CONFIG_CMDID to FW\0".as_ptr()) as *const u8));
    return ret;
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_rssi_monitor_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_set_rssi_monitoring_cmd = Some(send_set_rssi_monitoring_cmd_tlv);
}

// source line 181
unsafe extern "C" fn send_roam_scan_offload_rssi_thresh_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut roam_req: *mut wlan_roam_offload_scan_rssi_params) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rssi_threshold_fp: *mut wmi_roam_scan_rssi_threshold_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_rssi_threshold_fixed_param);
    let mut ext_thresholds: *mut wmi_roam_scan_extended_threshold_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_extended_threshold_param);
    let mut early_stop_thresholds: *mut wmi_roam_earlystop_rssi_thres_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_earlystop_rssi_thres_param);
    let mut dense_thresholds: *mut wmi_roam_dense_thres_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_dense_thres_param);
    let mut bg_scan_params: *mut wmi_roam_bg_scan_roaming_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_bg_scan_roaming_param);
    let mut data_rssi_param: *mut wmi_roam_data_rssi_roaming_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_data_rssi_roaming_param);
    len = (((60u64)) as i32);
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((40u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((12u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((20u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((20u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((16u64)) as i32)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_roam_scan_offload_rssi_thresh_cmd_tlv\0".as_ptr()) as *const u8), (((207 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    rssi_threshold_fp = ((buf_ptr) as *mut wmi_roam_scan_rssi_threshold_fixed_param);
    (*((((&raw mut (*(rssi_threshold_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (7340088 as u32);
    (*(rssi_threshold_fp)).vdev_id = (((*(roam_req)).vdev_id) as u32);
    (*(rssi_threshold_fp)).roam_scan_rssi_thresh = (((*(roam_req)).rssi_thresh) as u32);
    (*(rssi_threshold_fp)).roam_rssi_thresh_diff = (((*(roam_req)).rssi_thresh_diff) as u32);
    (*(rssi_threshold_fp)).hirssi_scan_max_count = (*(roam_req)).hi_rssi_scan_max_count;
    (*(rssi_threshold_fp)).hirssi_scan_delta = (*(roam_req)).hi_rssi_scan_rssi_delta;
    (*(rssi_threshold_fp)).hirssi_upper_bound = (((*(roam_req)).hi_rssi_scan_rssi_ub) as u32);
    (*(rssi_threshold_fp)).rssi_thresh_offset_5g = (*(roam_req)).rssi_thresh_offset_5g;
    (*(rssi_threshold_fp)).flags = (*(roam_req)).flags;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((60u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179688 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    ext_thresholds = ((buf_ptr) as *mut wmi_roam_scan_extended_threshold_param);
    (*(ext_thresholds)).penalty_threshold_5g = (*(roam_req)).penalty_threshold_5g;
    if (((*(roam_req)).raise_rssi_thresh_5g) >= (((96 as i32)).wrapping_neg())) {
        (*(ext_thresholds)).boost_threshold_5g = (*(roam_req)).boost_threshold_5g;
    }
    (*(ext_thresholds)).boost_algorithm_5g = (((1 as i32)) as u32);
    (*(ext_thresholds)).boost_factor_5g = (((*(roam_req)).raise_factor_5g) as u32);
    (*(ext_thresholds)).penalty_algorithm_5g = (((1 as i32)) as u32);
    (*(ext_thresholds)).penalty_factor_5g = (((*(roam_req)).drop_factor_5g) as u32);
    (*(ext_thresholds)).max_boost_5g = (((*(roam_req)).max_raise_rssi_5g) as u32);
    (*(ext_thresholds)).max_penalty_5g = (((*(roam_req)).max_drop_rssi_5g) as u32);
    (*(ext_thresholds)).good_rssi_threshold = (*(roam_req)).good_rssi_threshold;
    (*((((&raw mut (*(ext_thresholds)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (25428004 as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((40u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179660 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    early_stop_thresholds = ((buf_ptr) as *mut wmi_roam_earlystop_rssi_thres_param);
    (*(early_stop_thresholds)).roam_earlystop_thres_min = (((*(roam_req)).roam_earlystop_thres_min) as u32);
    (*(early_stop_thresholds)).roam_earlystop_thres_max = (((*(roam_req)).roam_earlystop_thres_max) as u32);
    (*((((&raw mut (*(early_stop_thresholds)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (27983880 as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179668 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    dense_thresholds = ((buf_ptr) as *mut wmi_roam_dense_thres_param);
    (*(dense_thresholds)).roam_dense_rssi_thres_offset = (((*(roam_req)).dense_rssi_thresh_offset) as u32);
    (*(dense_thresholds)).roam_dense_min_aps = (((*(roam_req)).dense_min_aps_cnt) as u32);
    (*(dense_thresholds)).roam_dense_traffic_thres = (((*(roam_req)).traffic_threshold) as u32);
    (*(dense_thresholds)).roam_dense_status = (((*(roam_req)).initial_dense_status) as u32);
    (*((((&raw mut (*(dense_thresholds)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (29622288 as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179668 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    bg_scan_params = ((buf_ptr) as *mut wmi_roam_bg_scan_roaming_param);
    (*(bg_scan_params)).roam_bg_scan_bad_rssi_thresh = (((*(roam_req)).bg_scan_bad_rssi_thresh) as u32);
    (*(bg_scan_params)).roam_bg_scan_client_bitmap = (*(roam_req)).bg_scan_client_bitmap;
    (*(bg_scan_params)).bad_rssi_thresh_offset_2g = (((*(roam_req)).roam_bad_rssi_thresh_offset_2g) as i32);
    (*(bg_scan_params)).flags = (0 as u32);
    if ((*(roam_req)).roam_bad_rssi_thresh_offset_2g) != 0 {
        { let __lp = ((&raw mut (*(bg_scan_params)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    (*((((&raw mut (*(bg_scan_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (44171280 as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179664 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    data_rssi_param = ((buf_ptr) as *mut wmi_roam_data_rssi_roaming_param);
    (*(data_rssi_param)).flags = (*(roam_req)).roam_data_rssi_threshold_triggers;
    (*(data_rssi_param)).roam_data_rssi_thres = (*(roam_req)).roam_data_rssi_threshold;
    (*(data_rssi_param)).rx_inactivity_ms = (*(roam_req)).rx_data_inactivity_time;
    (*((((&raw mut (*(data_rssi_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (61014028 as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev %d Data rssi threshold: %d, triggers: 0x%x, rx time: %d, rssi_thresh:%d\0".as_ptr()) as *const u8), (*(rssi_threshold_fp)).vdev_id, (*(data_rssi_param)).roam_data_rssi_thres, (*(data_rssi_param)).flags, (*(data_rssi_param)).rx_inactivity_ms, (*(rssi_threshold_fp)).roam_scan_rssi_thresh);
    wmi_mtrace((((45058 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45058 as i32)) as u32), ((b"send_roam_scan_offload_rssi_thresh_cmd_tlv\0".as_ptr()) as *const u8), (((332 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd WMI_ROAM_SCAN_RSSI_THRESHOLD returned Error %d\0".as_ptr()) as *const u8), ((b"send_roam_scan_offload_rssi_thresh_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 352
unsafe extern "C" fn send_roam_scan_offload_scan_period_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut wlan_roam_scan_period_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut scan_period_fp: *mut wmi_roam_scan_period_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_period_fixed_param);
    len = (((36u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_roam_scan_offload_scan_period_cmd_tlv\0".as_ptr()) as *const u8), (((364 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    scan_period_fp = ((buf_ptr) as *mut wmi_roam_scan_period_fixed_param);
    (*((((&raw mut (*(scan_period_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (7405600 as u32);
    (*(scan_period_fp)).vdev_id = (*(param)).vdev_id;
    (*(scan_period_fp)).roam_scan_period = (*(param)).scan_period;
    (*(scan_period_fp)).roam_scan_age = (*(param)).scan_age;
    (*(scan_period_fp)).inactivity_time_period = (*(param)).roam_scan_inactivity_time;
    (*(scan_period_fp)).roam_inactive_count = (*(param)).roam_inactive_data_packet_count;
    (*(scan_period_fp)).roam_full_scan_period = (((*(param)).full_scan_period).wrapping_mul((((1000 as i32)) as u32)));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"roam_scan_period=%d, roam_scan_age=%d, full_scan_period= %u\0".as_ptr()) as *const u8), (*(scan_period_fp)).roam_scan_period, (*(scan_period_fp)).roam_scan_age, (*(scan_period_fp)).roam_full_scan_period);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"inactiviy time:%d inactive cnt:%d\0".as_ptr()) as *const u8), (*(scan_period_fp)).inactivity_time_period, (*(scan_period_fp)).roam_inactive_count);
    wmi_mtrace((((45059 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45059 as i32)) as u32), ((b"send_roam_scan_offload_scan_period_cmd_tlv\0".as_ptr()) as *const u8), (((399 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
        return status;
    }
    return (0 as u32);
}

// source line 408
unsafe extern "C" fn send_roam_mawc_params_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_mawc_params) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wmi_roam_mawc_params: *mut wmi_roam_configure_mawc_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_configure_mawc_cmd_fixed_param);
    len = (((28u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_roam_mawc_params_cmd_tlv\0".as_ptr()) as *const u8), (((419 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    wmi_roam_mawc_params = ((buf_ptr) as *mut wmi_roam_configure_mawc_cmd_fixed_param);
    (*((((&raw mut (*(wmi_roam_mawc_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (28246040 as u32);
    (*(wmi_roam_mawc_params)).vdev_id = (((*(params)).vdev_id) as u32);
    if (*(params)).enable {
        (*(wmi_roam_mawc_params)).enable = (((1 as i32)) as u32);
    } else {
        (*(wmi_roam_mawc_params)).enable = (0 as u32);
    }
    (*(wmi_roam_mawc_params)).traffic_load_threshold = (*(params)).traffic_load_threshold;
    (*(wmi_roam_mawc_params)).best_ap_rssi_threshold = (*(params)).best_ap_rssi_threshold;
    (*(wmi_roam_mawc_params)).rssi_stationary_high_adjust = (((*(params)).rssi_stationary_high_adjust) as u32);
    (*(wmi_roam_mawc_params)).rssi_stationary_low_adjust = (((*(params)).rssi_stationary_low_adjust) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"MAWC roam en=%d, vdev=%d, tr=%d, ap=%d, high=%d, low=%d\0".as_ptr()) as *const u8), (*(wmi_roam_mawc_params)).enable, (*(wmi_roam_mawc_params)).vdev_id, (*(wmi_roam_mawc_params)).traffic_load_threshold, (*(wmi_roam_mawc_params)).best_ap_rssi_threshold, (*(wmi_roam_mawc_params)).rssi_stationary_high_adjust, (*(wmi_roam_mawc_params)).rssi_stationary_low_adjust);
    wmi_mtrace((((45069 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45069 as i32)) as u32), ((b"send_roam_mawc_params_cmd_tlv\0".as_ptr()) as *const u8), (((452 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_ROAM_CONFIGURE_MAWC_CMDID failed, Error %d\0".as_ptr()) as *const u8), ((b"send_roam_mawc_params_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
        return status;
    }
    return (0 as u32);
}

// source line 475
unsafe extern "C" fn send_roam_scan_filter_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut roam_req: *mut roam_scan_filter_params) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut blist_len: u32 = (0 as u32);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut roam_filter: *mut wmi_roam_filter_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_filter_fixed_param);
    let mut bssid_src_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bssid_dst_ptr: *mut _wmi_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _wmi_mac_addr);
    let mut ssid_ptr: *mut wmi_ssid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ssid);
    let mut bssid_preferred_factor_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut blist_param: *mut wmi_roam_lca_disallow_config_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_lca_disallow_config_tlv_param);
    let mut rssi_rej: *mut wmi_roam_rejection_list_config_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_rejection_list_config_param);
    len = (((36u64)) as u32);
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); len = __nv; __nv };
    if ((*(roam_req)).num_bssid_deny_list) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((((((((*(roam_req)).num_bssid_deny_list) as u64)).wrapping_mul((8u64)))) as u32)); len = __nv; __nv };
    }
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); len = __nv; __nv };
    if ((*(roam_req)).num_ssid_allow_list) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((((((((*(roam_req)).num_ssid_allow_list) as u64)).wrapping_mul((36u64)))) as u32)); len = __nv; __nv };
    }
    { let __old = len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); len = __nv; __nv };
    if ((*(roam_req)).num_bssid_preferred_list) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((((((((*(roam_req)).num_bssid_preferred_list) as u64)).wrapping_mul((8u64)))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((((((((*(roam_req)).num_bssid_preferred_list) as u64)).wrapping_mul((4u64)))) as u32)); len = __nv; __nv };
    }
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); len = __nv; __nv };
    if ((*(roam_req)).lca_disallow_config_present) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((((20u64)) as u32)); len = __nv; __nv };
        blist_len = (((20u64)) as u32);
    }
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); len = __nv; __nv };
    if ((*(roam_req)).num_rssi_rejection_ap) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((((((((*(roam_req)).num_rssi_rejection_ap) as u64)).wrapping_mul((20u64)))) as u32)); len = __nv; __nv };
    }
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_roam_scan_filter_cmd_tlv\0".as_ptr()) as *const u8), (((515 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    roam_filter = ((buf_ptr) as *mut wmi_roam_filter_fixed_param);
    (*((((&raw mut (*(roam_filter)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (25493536 as u32);
    (*(roam_filter)).vdev_id = (((*(roam_req)).vdev_id) as u32);
    (*(roam_filter)).flags = (0 as u32);
    (*(roam_filter)).op_bitmap = (*(roam_req)).op_bitmap;
    (*(roam_filter)).num_bssid_black_list = (*(roam_req)).num_bssid_deny_list;
    (*(roam_filter)).num_ssid_white_list = (*(roam_req)).num_ssid_allow_list;
    (*(roam_filter)).num_bssid_preferred_list = (*(roam_req)).num_bssid_preferred_list;
    (*(roam_filter)).num_rssi_rejection_ap = (*(roam_req)).num_rssi_rejection_ap;
    (*(roam_filter)).delta_rssi = (*(roam_req)).delta_rssi;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((36u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1245184 as i32)) as u64)) | ((((((((*(roam_req)).num_bssid_deny_list) as u64)).wrapping_mul((8u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    bssid_src_ptr = (((((&raw mut (*(roam_req)).bssid_avoid_list)) as *mut [qdf_mac_addr; 16])) as *mut u8);
    bssid_dst_ptr = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut _wmi_mac_addr);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(roam_req)).num_bssid_deny_list))) { break '__kf_loop_1; }
            {
                (*(bssid_dst_ptr)).mac_addr31to0 = (((((((((*(bssid_src_ptr).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*(bssid_src_ptr).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*(bssid_src_ptr).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(bssid_src_ptr).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                (*(bssid_dst_ptr)).mac_addr47to32 = (((((((*(bssid_src_ptr).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*(bssid_src_ptr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
            }
            { let __old = bssid_src_ptr; let __nv = __old.wrapping_offset(((6 as i32)) as isize); bssid_src_ptr = __nv; __nv };
            { let __old = bssid_dst_ptr; let __nv = (__old).wrapping_offset(1); bssid_dst_ptr = __nv; __old };
        }
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((4 as u64)).wrapping_add((((((*(roam_req)).num_bssid_deny_list) as u64)).wrapping_mul((8u64)))))) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1245184 as i32)) as u64)) | ((((((((*(roam_req)).num_ssid_allow_list) as u64)).wrapping_mul((36u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    ssid_ptr = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut wmi_ssid);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(roam_req)).num_ssid_allow_list))) { break '__kf_loop_2; }
            qdf_mem_copy((((((&raw mut (*(ssid_ptr)).ssid)) as *mut [u32; 8])) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(roam_req)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).ssid)) as *mut [u8; 32])) as *const core::ffi::c_void), ((((*((((&raw mut (*(roam_req)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).length) as u32));
            (*(ssid_ptr)).ssid_len = ((((*((((&raw mut (*(roam_req)).ssid_allowed_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))).length) as u32);
            { let __old = ssid_ptr; let __nv = (__old).wrapping_offset(1); ssid_ptr = __nv; __old };
        }
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((4 as u64)).wrapping_add((((((*(roam_req)).num_ssid_allow_list) as u64)).wrapping_mul((36u64)))))) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1245184 as i32)) as u64)) | ((((((((*(roam_req)).num_bssid_preferred_list) as u64)).wrapping_mul((8u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    bssid_src_ptr = (((((&raw mut (*(roam_req)).bssid_favored)) as *mut [qdf_mac_addr; 16])) as *mut u8);
    bssid_dst_ptr = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut _wmi_mac_addr);
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(roam_req)).num_bssid_preferred_list))) { break '__kf_loop_3; }
            {
                (*(bssid_dst_ptr)).mac_addr31to0 = (((((((((*(bssid_src_ptr).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*(bssid_src_ptr).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*(bssid_src_ptr).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(bssid_src_ptr).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                (*(bssid_dst_ptr)).mac_addr47to32 = (((((((*(bssid_src_ptr).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*(bssid_src_ptr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
            }
            { let __old = bssid_src_ptr; let __nv = __old.wrapping_offset(((6 as i32)) as isize); bssid_src_ptr = __nv; __nv };
            { let __old = bssid_dst_ptr; let __nv = (__old).wrapping_offset(1); bssid_dst_ptr = __nv; __old };
        }
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((4 as u64)).wrapping_add((((((*(roam_req)).num_bssid_preferred_list) as u64)).wrapping_mul((8u64)))))) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((((*(roam_req)).num_bssid_preferred_list) as u64)).wrapping_mul((4u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    bssid_preferred_factor_ptr = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(roam_req)).num_bssid_preferred_list))) { break '__kf_loop_4; }
            (*(bssid_preferred_factor_ptr)) = (((*((((&raw mut (*(roam_req)).bssid_favored_factor)) as *mut u8)).wrapping_offset((i) as isize))) as u32);
            { let __old = bssid_preferred_factor_ptr; let __nv = (__old).wrapping_offset(1); bssid_preferred_factor_ptr = __nv; __old };
        }
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((4 as u64)).wrapping_add((((((*(roam_req)).num_bssid_preferred_list) as u64)).wrapping_mul((4u64)))))) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1179648 as i32)) as u32)) | (((blist_len) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    if ((*(roam_req)).lca_disallow_config_present) != 0 {
        blist_param = ((buf_ptr) as *mut wmi_roam_lca_disallow_config_tlv_param);
        (*((((&raw mut (*(blist_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (43515920 as u32);
        (*(blist_param)).disallow_duration = (*(roam_req)).disallow_duration;
        (*(blist_param)).rssi_channel_penalization = (*(roam_req)).rssi_channel_penalization;
        (*(blist_param)).num_disallowed_aps = (*(roam_req)).num_disallowed_aps;
        (*(blist_param)).disallow_lca_enable_source_bitmap = (((129 as i32)) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((((*(roam_req)).num_rssi_rejection_ap) as u64)).wrapping_mul((20u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    {
        i = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(roam_req)).num_rssi_rejection_ap))) { break '__kf_loop_5; }
            rssi_rej = ((buf_ptr) as *mut wmi_roam_rejection_list_config_param);
            (*((((&raw mut (*(rssi_rej)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (43646992 as u32);
            {
                (*((((&raw mut (*(rssi_rej)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (((*((((&raw mut (*(roam_req)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (((*((((&raw mut (*(roam_req)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (((*((((&raw mut (*(roam_req)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (((*((((&raw mut (*(roam_req)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                (*((((&raw mut (*(rssi_rej)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (((*((((&raw mut (*(roam_req)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (((*((((&raw mut (*(roam_req)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
            }
            (*(rssi_rej)).remaining_disallow_duration = ((*((((&raw mut (*(roam_req)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).reject_duration;
            (*(rssi_rej)).requested_rssi = ((*((((&raw mut (*(roam_req)).rssi_rejection_ap)) as *mut reject_ap_config_params)).wrapping_offset((i) as isize))).expected_rssi;
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
        }
    }
    wmi_mtrace((((45067 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((45067 as i32)) as u32), ((b"send_roam_scan_filter_cmd_tlv\0".as_ptr()) as *const u8), (((632 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd WMI_ROAM_FILTER_CMDID returned Error %d\0".as_ptr()) as *const u8), ((b"send_roam_scan_filter_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 652
unsafe extern "C" fn send_plm_stop_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut plm: *const plm_req_params) -> u32 {
    let mut cmd: *mut wmi_vdev_plmreq_stop_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_plmreq_stop_cmd_fixed_param);
    let mut len: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    len = (((12u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_plm_stop_cmd_tlv\0".as_ptr()) as *const u8), (((662 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_plmreq_stop_cmd_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (15925256 as u32);
    (*(cmd)).vdev_id = (((*(plm)).vdev_id) as u32);
    (*(cmd)).meas_token = (((*(plm)).meas_token) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev %d meas token %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).meas_token);
    wmi_mtrace((((20497 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20497 as i32)) as u32), ((b"send_plm_stop_cmd_tlv\0".as_ptr()) as *const u8), (((682 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send plm stop wmi cmd\0".as_ptr()) as *const u8), ((b"send_plm_stop_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 701
unsafe extern "C" fn send_plm_start_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut plm: *const plm_req_params) -> u32 {
    let mut cmd: *mut wmi_vdev_plmreq_start_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_plmreq_start_cmd_fixed_param);
    let mut channel_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut len: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut count: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    len = (((52 as u64)) as i32);
    { let __old = len; let __nv = __old.wrapping_add((((((4u64)).wrapping_mul((((*(plm)).plm_num_ch) as u64)))) as i32)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_plm_start_cmd_tlv\0".as_ptr()) as *const u8), (((716 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_plmreq_start_cmd_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (15859756 as u32);
    (*(cmd)).vdev_id = (((*(plm)).vdev_id) as u32);
    (*(cmd)).meas_token = (((*(plm)).meas_token) as u32);
    (*(cmd)).dialog_token = (((*(plm)).diag_token) as u32);
    (*(cmd)).number_bursts = (((*(plm)).num_bursts) as u32);
    (*(cmd)).burst_interval = (((((((*(plm)).burst_int) as i32)).wrapping_mul((1000 as i32)))) as u32);
    (*(cmd)).off_duration = (((*(plm)).meas_duration) as u32);
    (*(cmd)).burst_cycle = (((*(plm)).burst_len) as u32);
    (*(cmd)).tx_power = (((*(plm)).desired_tx_pwr) as u32);
    {
        (*((((&raw mut (*(cmd)).dest_mac)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw const ((*(plm)).mac_addr).bytes)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw const ((*(plm)).mac_addr).bytes)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw const ((*(plm)).mac_addr).bytes)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw const ((*(plm)).mac_addr).bytes)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).dest_mac)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw const ((*(plm)).mac_addr).bytes)) as *const u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw const ((*(plm)).mac_addr).bytes)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).num_chans = (((*(plm)).plm_num_ch) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((48u64)) as isize); buf_ptr = __nv; __nv };
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev: %d measu token: %d dialog_token: %d number_bursts: %d burst_interval: %d off_duration: %d burst_cycle: %d tx_power: %d Number of channels: %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).meas_token, (*(cmd)).dialog_token, (*(cmd)).number_bursts, (*(cmd)).burst_interval, (*(cmd)).off_duration, (*(cmd)).burst_cycle, (*(cmd)).tx_power, (*(cmd)).num_chans);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((((*(cmd)).num_chans) as u64)).wrapping_mul((4u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    if ((*(cmd)).num_chans) != 0 {
        channel_list = ((buf_ptr) as *mut u32);
        {
            count = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((((count) as u32)) < ((*(cmd)).num_chans))) { break '__kf_loop_1; }
                (*(channel_list).wrapping_offset((count) as isize)) = (*((((&raw const (*(plm)).plm_ch_freq_list)) as *const u32)).wrapping_offset((count) as isize));
                __qdf_trace_noop((((49 as i32)) as u32), ((b"Ch[%d]: %d MHz\0".as_ptr()) as *const u8), ((count) as i32), (*(channel_list).wrapping_offset((count) as isize)));
            }
        }
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((((*(cmd)).num_chans) as u64)).wrapping_mul((4u64)))) as isize); buf_ptr = __nv; __nv };
    }
    wmi_mtrace((((20496 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20496 as i32)) as u32), ((b"send_plm_start_cmd_tlv\0".as_ptr()) as *const u8), (((763 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send plm start wmi cmd\0".as_ptr()) as *const u8), ((b"send_plm_start_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_ese_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_plm_stop_cmd = Some(send_plm_stop_cmd_tlv);
    (*(ops)).send_plm_start_cmd = Some(send_plm_start_cmd_tlv);
}

// source line 790
unsafe extern "C" fn convert_roam_trigger_reason(mut trigger_reason: u32) -> u32 {
    match ((trigger_reason) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        17 => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
        18 => '__kf_sw_1: {
            return (((18 as i32)) as u32);
        },
        19 => '__kf_sw_1: {
            return (((19 as i32)) as u32);
        },
        20 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 841
unsafe extern "C" fn wmi_get_roam_event_reason_string(mut reason: u32) -> *mut u8 {
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            return ((b"Default\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"Better AP\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"BMISS\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"Low Rssi\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"Suitable AP\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"Hand-off Failed\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"Roam Invoke failed\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"RSO status\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"BTM\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"Deauth\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid\0".as_ptr()) as *mut u8);
        },
    }
    return ((b"Invalid\0".as_ptr()) as *mut u8);
}

// source line 872
unsafe extern "C" fn wmi_convert_fw_reason_to_cm_reason(mut reason: u32) -> u32 {
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    return (0 as u32);
}

// source line 903
unsafe extern "C" fn wmi_convert_fw_notif_to_cm_notif(mut fw_notif: u32) -> u32 {
    match ((fw_notif) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    return (0 as u32);
}

// source line 938
unsafe extern "C" fn wmi_extract_pdev_hw_mode_trans_ind(mut fixed_param: *mut wmi_pdev_hw_mode_transition_event_fixed_param, mut vdev_mac_entry: *mut wmi_pdev_set_hw_mode_response_vdev_mac_entry, mut num_mac_freq: u32, mut mac_freq: *mut wmi_pdev_band_to_mac, mut hw_mode_trans_ind: *mut cm_hw_mode_trans_ind) {
    let mut i: u32 = 0 as u32;
    if (((*(fixed_param)).num_vdev_mac_entries) > ((((4 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of Vdev mac entries %d exceeded max vdev supported %d\0".as_ptr()) as *const u8), ((b"wmi_extract_pdev_hw_mode_trans_ind\0".as_ptr()) as *const u8), (*(fixed_param)).num_vdev_mac_entries, (4 as i32));
        return;
    }
    (*(hw_mode_trans_ind)).old_hw_mode_index = (*(fixed_param)).old_hw_mode_index;
    (*(hw_mode_trans_ind)).new_hw_mode_index = (*(fixed_param)).new_hw_mode_index;
    (*(hw_mode_trans_ind)).num_vdev_mac_entries = (*(fixed_param)).num_vdev_mac_entries;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"old_hw_mode_index:%d new_hw_mode_index:%d entries=%d num_mac_freq %d\0".as_ptr()) as *const u8), (*(fixed_param)).old_hw_mode_index, (*(fixed_param)).new_hw_mode_index, (*(fixed_param)).num_vdev_mac_entries, num_mac_freq);
    if (!(!(vdev_mac_entry).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_mac_entry\0".as_ptr()) as *const u8), ((b"wmi_extract_pdev_hw_mode_trans_ind\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(fixed_param)).num_vdev_mac_entries))) { break '__kf_loop_1; }
            let mut vdev_id: u32 = 0 as u32;
            let mut mac_id: u32 = 0 as u32;
            let mut pdev_id: u32 = 0 as u32;
            vdev_id = ((*(vdev_mac_entry).wrapping_offset((i) as isize))).vdev_id;
            pdev_id = ((*(vdev_mac_entry).wrapping_offset((i) as isize))).pdev_id;
            if ((pdev_id) == ((0 as u32))) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc level id received for mac id\0".as_ptr()) as *const u8), ((b"wmi_extract_pdev_hw_mode_trans_ind\0".as_ptr()) as *const u8));
                return;
            }
            if ((vdev_id) >= ((((6 as i32)) as u32))) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is invalid, max_bssid: %d\0".as_ptr()) as *const u8), ((b"wmi_extract_pdev_hw_mode_trans_ind\0".as_ptr()) as *const u8), vdev_id, (6 as i32));
                return;
            }
            mac_id = ((((*(vdev_mac_entry).wrapping_offset((i) as isize))).pdev_id).wrapping_sub((((1 as i32)) as u32)));
            ((*((((&raw mut (*(hw_mode_trans_ind)).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map)).wrapping_offset((i) as isize))).vdev_id = vdev_id;
            ((*((((&raw mut (*(hw_mode_trans_ind)).vdev_mac_map)) as *mut policy_mgr_vdev_mac_map)).wrapping_offset((i) as isize))).mac_id = mac_id;
            __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id:%d mac_id:%d\0".as_ptr()) as *const u8), vdev_id, mac_id);
        }
    }
    if (!(!(mac_freq).is_null())) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"mac_freq Null\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"num mac freq %d\0".as_ptr()) as *const u8), num_mac_freq);
    if ((num_mac_freq) > ((((3 as i32)) as u32))) {
        num_mac_freq = (((3 as i32)) as u32);
    }
    (*(hw_mode_trans_ind)).num_freq_map = num_mac_freq;
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mac_freq))) { break '__kf_loop_2; }
            ((*((((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map)).wrapping_offset((i) as isize))).mac_id = ((((*(mac_freq).wrapping_offset((i) as isize))).pdev_id).wrapping_sub((((1 as i32)) as u32)));
            ((*((((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map)).wrapping_offset((i) as isize))).start_freq = ((*(mac_freq).wrapping_offset((i) as isize))).start_freq;
            ((*((((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map)).wrapping_offset((i) as isize))).end_freq = ((*(mac_freq).wrapping_offset((i) as isize))).end_freq;
            __qdf_trace_noop((((49 as i32)) as u32), ((b"mac id %d freq %d %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map)).wrapping_offset((i) as isize))).mac_id, ((*((((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map)).wrapping_offset((i) as isize))).start_freq, ((*((((&raw mut (*(hw_mode_trans_ind)).mac_freq_map)) as *mut policy_mgr_pdev_mac_freq_map)).wrapping_offset((i) as isize))).end_freq);
        }
    }
}

// source line 1024
unsafe extern "C" fn extract_roam_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut len: u32, mut roam_event: *mut roam_offload_roam_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_event: *mut wmi_roam_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_event_fixed_param);
    let mut param_buf: *mut WMI_ROAM_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_EVENTID_param_tlvs);
    let mut hw_mode_trans_ind: *mut cm_hw_mode_trans_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_hw_mode_trans_ind);
    let mut hw_mode_trans_param: *mut wmi_pdev_hw_mode_transition_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_hw_mode_transition_event_fixed_param);
    '__lbl_end: {
        status = (0 as u32);
        wmi_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_event_fixed_param);
        param_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_EVENTID_param_tlvs);
        if (!(!(evt_buf).is_null())) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty roam_sync_event param buf\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        param_buf = ((evt_buf) as *mut WMI_ROAM_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"received null buf from target\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        wmi_event = (*(param_buf)).fixed_param;
        if (!(!(wmi_event).is_null())) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"received null event data from target\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        (*(roam_event)).vdev_id = (((*(wmi_event)).vdev_id) as u8);
        if (((((*(roam_event)).vdev_id) as i32)) >= ((6 as i32))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id from firmware: %u\0".as_ptr()) as *const u8), ((b"extract_roam_event_tlv\0".as_ptr()) as *const u8), (((*(roam_event)).vdev_id) as i32));
            return ((((22 as i32)).wrapping_neg()) as u32);
        }
        hw_mode_trans_param = (*(param_buf)).hw_mode_transition_fixed_param;
        if ((!(hw_mode_trans_param).is_null()) && ((((*(hw_mode_trans_param)).num_vdev_mac_entries) > ((*(param_buf)).num_wmi_pdev_set_hw_mode_response_vdev_mac_mapping)))) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"invalid vdev mac entries %d %d\0".as_ptr()) as *const u8), (*(hw_mode_trans_param)).num_vdev_mac_entries, (*(param_buf)).num_wmi_pdev_set_hw_mode_response_vdev_mac_mapping);
            return (((16 as i32)) as u32);
        }
        (*(roam_event)).reason = wmi_convert_fw_reason_to_cm_reason((*(wmi_event)).reason);
        (*(roam_event)).rssi = (*(wmi_event)).rssi;
        (*(roam_event)).notif = wmi_convert_fw_notif_to_cm_notif((*(wmi_event)).notif);
        (*(roam_event)).notif_params = (*(wmi_event)).notif_params;
        (*(roam_event)).notif_params1 = (*(wmi_event)).notif_params1;
        wlan_roam_debug_log((*(roam_event)).vdev_id, (((11 as i32)) as u8), (((65535 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(roam_event)).reason, (if (((*(roam_event)).reason) == ((0 as u32))) { (*(roam_event)).notif } else { (*(roam_event)).rssi }));
        __qdf_trace_noop((((49 as i32)) as u32), ((b"FW_ROAM_EVT: Reason:%s[%d], Notif %x for vdevid %x, rssi %d, params %d, params1 %d\0".as_ptr()) as *const u8), wmi_get_roam_event_reason_string((*(roam_event)).reason), (*(roam_event)).reason, (*(roam_event)).notif, (((*(roam_event)).vdev_id) as i32), (*(roam_event)).rssi, (*(roam_event)).notif_params, (*(roam_event)).notif_params1);
        if !((*(param_buf)).hw_mode_transition_fixed_param).is_null() {
            hw_mode_trans_ind = ((__qdf_mem_malloc((84u64), ((b"extract_roam_event_tlv\0".as_ptr()) as *const u8), (((1095 as i32)) as u32))) as *mut cm_hw_mode_trans_ind);
            if (!(!(hw_mode_trans_ind).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_end;
            }
            wmi_extract_pdev_hw_mode_trans_ind((*(param_buf)).hw_mode_transition_fixed_param, (*(param_buf)).wmi_pdev_set_hw_mode_response_vdev_mac_mapping, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_band_to_mac), hw_mode_trans_ind);
            (*(roam_event)).hw_mode_trans_ind = hw_mode_trans_ind;
        }
        if ((*(wmi_event)).notif_params1) != 0 {
            (*(roam_event)).deauth_disassoc_frame = (*(param_buf)).deauth_disassoc_frame;
        }
    } // label: end
    return status;
    0 as u32
}

// source line 1126
unsafe extern "C" fn send_set_ric_req_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut msg: *mut core::ffi::c_void, mut is_add_ts: u8) -> u32 {
    let mut cmd: *mut wmi_ric_request_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ric_request_fixed_param);
    let mut tspec_param: *mut wmi_ric_tspec = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ric_tspec);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tspec_ie: *mut mac_tspec_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_tspec_ie);
    let mut len: i32 = (((88 as u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_ric_req_cmd_tlv\0".as_ptr()) as *const u8), (((1137 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_ric_request_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (22347788 as u32);
    if (is_add_ts) != 0 {
        (*(cmd)).vdev_id = (((*(((msg) as *mut add_ts_param))).vdev_id) as u32);
    } else {
        (*(cmd)).vdev_id = (((*(((msg) as *mut del_ts_params))).sessionId) as u32);
    }
    (*(cmd)).num_ric_request = (((1 as i32)) as u32);
    (*(cmd)).is_add_ric = ((is_add_ts) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179716 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    tspec_param = ((buf_ptr) as *mut wmi_ric_tspec);
    (*((((&raw mut (*(tspec_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (22675520 as u32);
    if (is_add_ts) != 0 {
        tspec_ie = (((&raw mut (*(((msg) as *mut add_ts_param))).tspec)) as *mut mac_tspec_ie);
    } else {
        tspec_ie = (((&raw mut ((*(((msg) as *mut del_ts_params))).delTsInfo).tspec)) as *mut mac_tspec_ie);
    }
    if !(tspec_ie).is_null() {
        qdf_mem_copy((((((((&raw mut (*(tspec_param)).ts_info)) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), ((((((((&raw mut (*(tspec_ie)).tsinfo)) as *mut mac_ts_info)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), (((2 as i32)) as u32));
        (*(tspec_param)).nominal_msdu_size = ((core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).nomMsduSz)) as *const u16)) as u32);
        (*(tspec_param)).maximum_msdu_size = ((core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).maxMsduSz)) as *const u16)) as u32);
        (*(tspec_param)).min_service_interval = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).minSvcInterval)) as *const u32);
        (*(tspec_param)).max_service_interval = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).maxSvcInterval)) as *const u32);
        (*(tspec_param)).inactivity_interval = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).inactInterval)) as *const u32);
        (*(tspec_param)).suspension_interval = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).suspendInterval)) as *const u32);
        (*(tspec_param)).svc_start_time = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).svcStartTime)) as *const u32);
        (*(tspec_param)).min_data_rate = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).minDataRate)) as *const u32);
        (*(tspec_param)).mean_data_rate = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).meanDataRate)) as *const u32);
        (*(tspec_param)).peak_data_rate = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).peakDataRate)) as *const u32);
        (*(tspec_param)).max_burst_size = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).maxBurstSz)) as *const u32);
        (*(tspec_param)).delay_bound = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).delayBound)) as *const u32);
        (*(tspec_param)).min_phy_rate = core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).minPhyRate)) as *const u32);
        (*(tspec_param)).surplus_bw_allowance = ((core::ptr::read_unaligned(((&raw mut (*(tspec_ie)).surplusBw)) as *const u16)) as u32);
        (*(tspec_param)).medium_time = (0 as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Set RIC Req is_add_ts: %d\0".as_ptr()) as *const u8), ((is_add_ts) as i32));
    wmi_mtrace((((45065 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45065 as i32)) as u32), ((b"send_set_ric_req_cmd_tlv\0".as_ptr()) as *const u8), (((1197 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev Set RIC Req command\0".as_ptr()) as *const u8), ((b"send_set_ric_req_cmd_tlv\0".as_ptr()) as *const u8));
        if (is_add_ts) != 0 {
            (*(((msg) as *mut add_ts_param))).status = (((16 as i32)) as u32);
        }
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1220
unsafe extern "C" fn send_process_roam_synch_complete_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    let mut cmd: *mut wmi_roam_synch_complete_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_synch_complete_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u16 = (((8u64)) as u16);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_process_roam_synch_complete_cmd_tlv\0".as_ptr()) as *const u8), (((1229 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_roam_synch_complete_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (21823492 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    wmi_mtrace((((45064 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, ((len) as u32), (((45064 as i32)) as u32), ((b"send_process_roam_synch_complete_cmd_tlv\0".as_ptr()) as *const u8), (((1242 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send roam synch confirmation\0".as_ptr()) as *const u8), ((b"send_process_roam_synch_complete_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1260
unsafe extern "C" fn send_roam_invoke_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut roaminvoke: *mut roam_invoke_req) -> u32 {
    let mut cmd: *mut wmi_roam_invoke_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_invoke_cmd_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u16 = 0 as u16;
    let mut args_tlv_len: u16 = 0 as u16;
    let mut channel_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut bssid_list: *mut _wmi_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _wmi_mac_addr);
    let mut buf_len_tlv: *mut wmi_tlv_buf_len_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tlv_buf_len_param);
    args_tlv_len = (((((36 as u64)).wrapping_add({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(roaminvoke)).frame_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }))) as u16);
    len = (((((40u64)).wrapping_add(((args_tlv_len) as u64)))) as u16);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_roam_invoke_cmd_tlv\0".as_ptr()) as *const u8), (((1275 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_roam_invoke_cmd_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (23461924 as u32);
    (*(cmd)).vdev_id = (((*(roaminvoke)).vdev_id) as u32);
    { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    if ((*(roaminvoke)).is_same_bssid) != 0 {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((*(roaminvoke)).frame_len) != 0 {
        (*(cmd)).roam_scan_mode = (((3 as i32)) as u32);
        (*(cmd)).num_buf = (((1 as i32)) as u32);
    } else {
        (*(cmd)).roam_scan_mode = (0 as u32);
        (*(cmd)).num_buf = (0 as u32);
    }
    (*(cmd)).roam_ap_sel_mode = (0 as u32);
    (*(cmd)).roam_delay = (0 as u32);
    (*(cmd)).num_chan = (((1 as i32)) as u32);
    (*(cmd)).num_bssid = (((1 as i32)) as u32);
    if (*(roaminvoke)).forced_roaming {
        (*(cmd)).num_chan = (0 as u32);
        (*(cmd)).num_bssid = (0 as u32);
        (*(cmd)).roam_scan_mode = (((4 as i32)) as u32);
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
        (*(cmd)).reason = (((1 as i32)) as u32);
    } else {
        if qdf_is_macaddr_broadcast((((((&raw mut (*(roaminvoke)).target_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            (*(cmd)).num_chan = (0 as u32);
            (*(cmd)).num_bssid = (0 as u32);
            (*(cmd)).roam_scan_mode = (((4 as i32)) as u32);
            { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((24 as i32)) as u32))); *__lp = __nv; __nv };
            (*(cmd)).reason = (((2 as i32)) as u32);
        } else {
            (*(cmd)).reason = (((2 as i32)) as u32);
        }
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((40u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048580 as u64)) as u32);
    channel_list = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    (*(channel_list)) = (*(roaminvoke)).ch_freq;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1245192 as u64)) as u32);
    bssid_list = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut _wmi_mac_addr);
    {
        (*(bssid_list)).mac_addr31to0 = (((((((((*((((&raw mut ((*(roaminvoke)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(roaminvoke)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(roaminvoke)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(roaminvoke)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*(bssid_list)).mac_addr47to32 = (((((((*((((&raw mut ((*(roaminvoke)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(roaminvoke)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1245192 as u64)) as u32);
    buf_len_tlv = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut wmi_tlv_buf_len_param);
    (*((((&raw mut (*(buf_len_tlv)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (36569092 as u32);
    (*(buf_len_tlv)).buf_len = (*(roaminvoke)).frame_len;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1114112 as i32)) as u64)) | ((({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(roaminvoke)).frame_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) & ((((65535 as i32)) as u64)))))) as u32);
    qdf_mem_copy((((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut core::ffi::c_void), (((*(roaminvoke)).frame_buf) as *const core::ffi::c_void), (*(roaminvoke)).frame_len);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"flag:%d, MODE:%d, ap:%d, dly:%d, n_ch:%d, n_bssid:%d, ch_freq:%d, is_same_bss:%d\0".as_ptr()) as *const u8), (*(cmd)).flags, (*(cmd)).roam_scan_mode, (*(cmd)).roam_ap_sel_mode, (*(cmd)).roam_delay, (*(cmd)).num_chan, (*(cmd)).num_bssid, (*(roaminvoke)).ch_freq, (((*(roaminvoke)).is_same_bssid) as i32));
    wmi_mtrace((((45066 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, ((len) as u32), (((45066 as i32)) as u32), ((b"send_roam_invoke_cmd_tlv\0".as_ptr()) as *const u8), (((1363 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send roam invoke command\0".as_ptr()) as *const u8), ((b"send_roam_invoke_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1386
unsafe extern "C" fn convert_control_roam_trigger_reason_bitmap(mut trigger_reason_bitmap: u32) -> u32 {
    let mut fw_trigger_bitmap: u32 = (0 as u32);
    let mut all_bitmap: u32 = 0 as u32;
    all_bitmap = (((1048575 as u64)) as u32);
    if ((trigger_reason_bitmap) == (all_bitmap)) {
        return (((1048575 as u64)) as u32);
    }
    if (((((trigger_reason_bitmap) as u64)) & ((1 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((1 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((2 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((2 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((4 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((4 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((8 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((8 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((16 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((16 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((32 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((32 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((64 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((64 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((128 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((128 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((256 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((256 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((512 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((512 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((1024 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((1024 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((2048 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((2048 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((4096 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((4096 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((8192 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((8192 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((16384 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((16384 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((32768 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((32768 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((65536 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((65536 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((131072 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((131072 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((262144 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((262144 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    if (((((trigger_reason_bitmap) as u64)) & ((524288 as u64)))) != 0 {
        { let __old = fw_trigger_bitmap; let __nv = (__old | ((((524288 as u64)) as u32))); fw_trigger_bitmap = __nv; __nv };
    }
    return fw_trigger_bitmap;
}

// source line 1467
unsafe extern "C" fn get_internal_mandatory_roam_triggers() -> u32 {
    return (((512 as u64)) as u32);
}

// source line 1480
unsafe extern "C" fn convert_roam_trigger_scan_mode(mut scan_freq_scheme: u32) -> u32 {
    match ((scan_freq_scheme) as i128) {
        0 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1503
unsafe extern "C" fn wmi_fill_default_roam_trigger_parameters(mut roam_trigger_params: *mut wmi_configure_roam_trigger_parameters, mut roam_trigger: u32) {
    (*((((&raw mut (*(roam_trigger_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (60424228 as u32);
    (*(roam_trigger_params)).trigger_reason = roam_trigger;
    (*(roam_trigger_params)).enable = (0 as u32);
    (*(roam_trigger_params)).scan_mode = (0 as u32);
    (*(roam_trigger_params)).trigger_rssi_threshold = (((4294967295 as u32)) as i32);
    (*(roam_trigger_params)).cand_ap_min_rssi_threshold = (((4294967295 as u32)) as i32);
    (*(roam_trigger_params)).cand_ap_min_rssi_threshold_5g = (((4294967295 as u32)) as i32);
    (*(roam_trigger_params)).cand_ap_min_rssi_threshold_6g = (((4294967295 as u32)) as i32);
    (*(roam_trigger_params)).roam_score_delta_percentage = (4294967295 as u32);
    (*(roam_trigger_params)).reason_code = (4294967295 as u32);
}

// source line 1527
unsafe extern "C" fn wmi_fill_score_delta_params(mut roam_trigger_params: *mut wmi_configure_roam_trigger_parameters, mut triggers: *mut wlan_roam_triggers, mut trig_index: u8) {
    let mut wmi_trig_reason: u32 = 0 as u32;
    if ((((((trig_index) as i32)) >= ((20 as i32)))) || (((((trig_index) as i32)) == ((0 as i32))))) {
        return;
    }
    wmi_trig_reason = convert_roam_trigger_reason(((*((((&raw mut (*(triggers)).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((trig_index) as isize))).trigger_reason);
    ((*(roam_trigger_params).wrapping_offset((wmi_trig_reason) as isize))).roam_score_delta_percentage = ((*((((&raw mut (*(triggers)).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((trig_index) as isize))).roam_score_delta;
    ((*(roam_trigger_params).wrapping_offset((wmi_trig_reason) as isize))).trigger_reason = wmi_trig_reason;
    ((*(roam_trigger_params).wrapping_offset((wmi_trig_reason) as isize))).enable = (((1 as i32)) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: Score delta per: %d converted trig_reason: %d\0".as_ptr()) as *const u8), ((*(roam_trigger_params).wrapping_offset((wmi_trig_reason) as isize))).roam_score_delta_percentage, wmi_trig_reason);
}

// source line 1552
unsafe extern "C" fn wmi_fill_min_rssi_params(mut roam_trigger_params: *mut wmi_configure_roam_trigger_parameters, mut triggers: *mut wlan_roam_triggers, mut trig_index: u8) {
    let mut trig_reason: u32 = 0 as u32;
    let mut wmi_trig_reason: u32 = 0 as u32;
    if ((((trig_index) as i32)) >= ((3 as i32))) {
        return;
    }
    trig_reason = ((*((((&raw mut (*(triggers)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset((trig_index) as isize))).trigger_reason;
    wmi_trig_reason = convert_roam_trigger_reason(trig_reason);
    ((*(roam_trigger_params).wrapping_offset((wmi_trig_reason) as isize))).cand_ap_min_rssi_threshold = ((*((((&raw mut (*(triggers)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset((trig_index) as isize))).min_rssi;
    ((*(roam_trigger_params).wrapping_offset((wmi_trig_reason) as isize))).cand_ap_min_rssi_threshold_5g = ((*((((&raw mut (*(triggers)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset((trig_index) as isize))).min_rssi;
    ((*(roam_trigger_params).wrapping_offset((wmi_trig_reason) as isize))).cand_ap_min_rssi_threshold_6g = ((*((((&raw mut (*(triggers)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset((trig_index) as isize))).min_rssi;
    ((*(roam_trigger_params).wrapping_offset((wmi_trig_reason) as isize))).enable = (((1 as i32)) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: Min rssi thresh: %d converted trig_reason: %d\0".as_ptr()) as *const u8), ((*(roam_trigger_params).wrapping_offset((wmi_trig_reason) as isize))).cand_ap_min_rssi_threshold, wmi_trig_reason);
}

// source line 1590
unsafe extern "C" fn send_set_roam_trigger_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut triggers: *mut wlan_roam_triggers) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_roam_enable_disable_trigger_reason_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_enable_disable_trigger_reason_fixed_param);
    let mut len: u32 = (((12u64)) as u32);
    let mut ret: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut num_triggers_enabled: u32 = (0 as u32);
    let mut roam_scan_scheme_bitmap: u32 = (*(triggers)).roam_scan_scheme_bitmap;
    let mut total_tlv_len: u32 = (0 as u32);
    let mut roam_trigger_parameters: *mut wmi_configure_roam_trigger_parameters = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_configure_roam_trigger_parameters);
    let mut i: u8 = 0 as u8;
    let mut trigger_reason_bitmask: u32 = convert_control_roam_trigger_reason_bitmap((*(triggers)).trigger_bitmap);
    let mut trigger_parameters: [wmi_configure_roam_trigger_parameters; 20] = core::mem::zeroed::<[wmi_configure_roam_trigger_parameters; 20]>();
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((20 as i32)))) { break '__kf_loop_1; }
            wmi_fill_default_roam_trigger_parameters((((((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset((i) as isize))) as *mut wmi_configure_roam_trigger_parameters), ((i) as u32));
        }
    }
    roam_trigger_parameters = (((((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((17 as i32)) as isize))) as *mut wmi_configure_roam_trigger_parameters);
    (*(roam_trigger_parameters)).trigger_reason = (((17 as i32)) as u32);
    if ((((*(triggers)).vendor_btm_param).user_roam_reason) == ((0 as u32))) {
        (*(roam_trigger_parameters)).enable = (((1 as i32)) as u32);
    }
    (*(roam_trigger_parameters)).scan_mode = convert_roam_trigger_scan_mode(((*(triggers)).vendor_btm_param).scan_freq_scheme);
    (*(roam_trigger_parameters)).trigger_rssi_threshold = ((((*(triggers)).vendor_btm_param).connected_rssi_threshold) as i32);
    (*(roam_trigger_parameters)).cand_ap_min_rssi_threshold = ((((*(triggers)).vendor_btm_param).candidate_rssi_threshold_2g) as i32);
    (*(roam_trigger_parameters)).cand_ap_min_rssi_threshold_5g = ((((*(triggers)).vendor_btm_param).candidate_rssi_threshold_5g) as i32);
    (*(roam_trigger_parameters)).cand_ap_min_rssi_threshold_6g = ((((*(triggers)).vendor_btm_param).candidate_rssi_threshold_6g) as i32);
    (*(roam_trigger_parameters)).roam_score_delta_percentage = (*(triggers)).roam_score_delta;
    (*(roam_trigger_parameters)).reason_code = ((*(triggers)).vendor_btm_param).user_roam_reason;
    if wmi_service_enabled(wmi_handle, (((210 as i32)) as u32)) {
        roam_trigger_parameters = (((((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_configure_roam_trigger_parameters);
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((20 as i32)))) { break '__kf_loop_2; }
                if ((((*((((&raw mut (*(triggers)).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize))).roam_score_delta) == ((4294967295 as u32))) {
                    continue '__kf_loop_2;
                }
                wmi_fill_score_delta_params(roam_trigger_parameters, triggers, i);
                if ((((((i) as i32)) == ((14 as i32)))) && ((((((trigger_reason_bitmask) as u64)) & ((16384 as u64)))) != 0)) {
                    (*(roam_trigger_parameters)).enable = (((1 as i32)) as u32);
                } else {
                    (*(roam_trigger_parameters)).enable = (0 as u32);
                }
            }
        }
        wmi_fill_min_rssi_params((((((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_configure_roam_trigger_parameters), triggers, (0 as u8));
        wmi_fill_min_rssi_params((((((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_configure_roam_trigger_parameters), triggers, (((1 as i32)) as u8));
        wmi_fill_min_rssi_params((((((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_configure_roam_trigger_parameters), triggers, (((2 as i32)) as u8));
    }
    if (((((trigger_reason_bitmask) as u64)) & ((262144 as u64)))) != 0 {
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((18 as i32)) as isize))).enable = (((1 as i32)) as u32);
    } else {
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((18 as i32)) as isize))).enable = (0 as u32);
    }
    if ((((2 as u64)) & (((roam_scan_scheme_bitmap) as u64)))) != 0 {
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((1 as i32)) as isize))).scan_mode = (((1 as i32)) as u32);
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((1 as i32)) as isize))).enable = (((1 as i32)) as u32);
    }
    if ((((524288 as u64)) & (((roam_scan_scheme_bitmap) as u64)))) != 0 {
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((19 as i32)) as isize))).scan_mode = (((1 as i32)) as u32);
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((19 as i32)) as isize))).enable = (((1 as i32)) as u32);
    }
    if ((((4 as u64)) & (((roam_scan_scheme_bitmap) as u64)))) != 0 {
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((2 as i32)) as isize))).scan_mode = (((1 as i32)) as u32);
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((2 as i32)) as isize))).enable = (((1 as i32)) as u32);
    }
    if ((((8 as u64)) & (((roam_scan_scheme_bitmap) as u64)))) != 0 {
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((3 as i32)) as isize))).scan_mode = (((1 as i32)) as u32);
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((3 as i32)) as isize))).enable = (((1 as i32)) as u32);
    }
    if ((((1024 as u64)) & (((roam_scan_scheme_bitmap) as u64)))) != 0 {
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((10 as i32)) as isize))).scan_mode = (((1 as i32)) as u32);
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((10 as i32)) as isize))).enable = (((1 as i32)) as u32);
    }
    if ((((4096 as u64)) & (((roam_scan_scheme_bitmap) as u64)))) != 0 {
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((12 as i32)) as isize))).scan_mode = (((1 as i32)) as u32);
        ((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset(((12 as i32)) as isize))).enable = (((1 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((20 as i32)))) { break '__kf_loop_3; }
            if (((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset((i) as isize))).enable) != 0 {
                { let __old = num_triggers_enabled; let __nv = (__old).wrapping_add(1); num_triggers_enabled = __nv; __old };
            }
        }
    }
    { let __old = total_tlv_len; let __nv = __old.wrapping_add(((((((num_triggers_enabled) as u64)).wrapping_mul((40u64)))) as u32)); total_tlv_len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((((4 as u64)).wrapping_add(((total_tlv_len) as u64)))) as u32)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_set_roam_trigger_cmd_tlv\0".as_ptr()) as *const u8), (((1716 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_set_roam_trigger_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_roam_enable_disable_trigger_reason_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (53673992 as u32);
    (*(cmd)).vdev_id = (*(triggers)).vdev_id;
    (*(cmd)).trigger_reason_bitmask = trigger_reason_bitmask;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: Received trigger bitmap: 0x%x converted trigger_bitmap: 0x%x\0".as_ptr()) as *const u8), (*(triggers)).trigger_bitmap, (*(cmd)).trigger_reason_bitmask);
    { let __lp = ((&raw mut (*(cmd)).trigger_reason_bitmask)) as *mut u32; let __old = *__lp; let __nv = (__old | (get_internal_mandatory_roam_triggers())); *__lp = __nv; __nv };
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev id: %d final trigger_bitmap: 0x%x roam_scan_scheme:0x%x num_triggers_enabled:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).trigger_reason_bitmask, roam_scan_scheme_bitmap, num_triggers_enabled);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1179648 as i32)) as u32)) | (((total_tlv_len) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    roam_trigger_parameters = ((buf_ptr) as *mut wmi_configure_roam_trigger_parameters);
    {
        i = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((20 as i32)))) { break '__kf_loop_4; }
            if (((*((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset((i) as isize))).enable) != 0 {
                qdf_mem_copy(((roam_trigger_parameters) as *mut core::ffi::c_void), (((((((((&raw mut (trigger_parameters))) as *mut wmi_configure_roam_trigger_parameters)).wrapping_offset((i) as isize))) as *mut wmi_configure_roam_trigger_parameters)) as *const core::ffi::c_void), (((40u64)) as u32));
                { let __old = roam_trigger_parameters; let __nv = (__old).wrapping_offset(1); roam_trigger_parameters = __nv; __old };
            }
        }
    }
    wmi_mtrace((((45079 as i32)) as u32), (((*(triggers)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((45079 as i32)) as u32), ((b"send_set_roam_trigger_cmd_tlv\0".as_ptr()) as *const u8), (((1757 as i32)) as u32))) as i32);
    if (((0 as i32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set roam triggers command ret = %d\0".as_ptr()) as *const u8), ((b"send_set_roam_trigger_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return ((ret) as u32);
}

// source line 1790
unsafe extern "C" fn send_vdev_set_pcl_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut set_pcl_cmd_params) -> u32 {
    let mut cmd: *mut wmi_vdev_set_pcl_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_set_pcl_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ch_weight: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    let mut chan_len: u32 = (*((*(params)).weights)).saved_num_chan;
    len = (((12 as u64)).wrapping_add(((((chan_len) as u64)).wrapping_mul((4u64)))));
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_vdev_set_pcl_cmd_tlv\0".as_ptr()) as *const u8), (((1803 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_set_pcl_cmd_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (56819716 as u32);
    (*(cmd)).vdev_id = (((*(params)).vdev_id) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | (((((((chan_len) as u64)).wrapping_mul((4u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    ch_weight = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (chan_len))) { break '__kf_loop_1; }
            (*(ch_weight).wrapping_offset((i) as isize)) = (((*((((&raw mut (*((*(params)).weights)).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize))) as u32);
        }
    }
    wmi_mtrace((((20520 as i32)) as u32), (((*(params)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20520 as i32)) as u32), ((b"send_vdev_set_pcl_cmd_tlv\0".as_ptr()) as *const u8), (((1824 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_VDEV_SET_PCL_CMDID\0".as_ptr()) as *const u8), ((b"send_vdev_set_pcl_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1842
unsafe extern "C" fn extract_roam_btm_response_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut roam_btm_response_data, mut idx: u8) -> u32 {
    let mut param_buf: *mut WMI_ROAM_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    let mut src_data: *mut wmi_roam_btm_response_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_btm_response_info);
    param_buf = ((evt_buf) as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    if (((((((!(!(param_buf).is_null()))) || ((!(!((*(param_buf)).roam_btm_response_info).is_null()))))) || ((!(((*(param_buf)).num_roam_btm_response_info) != 0))))) || (((((idx) as u32)) >= ((*(param_buf)).num_roam_btm_response_info)))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty btm response param buf\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    src_data = (((((*(param_buf)).roam_btm_response_info).wrapping_offset((idx) as isize))) as *mut wmi_roam_btm_response_info);
    if (!(((*(src_data)).timestamp) != 0)) {
        return (0 as u32);
    }
    (*(dst)).present = ((1 as i32)) != 0;
    (*(dst)).btm_status = (*(src_data)).btm_status;
    {
        (*((((&raw mut ((*(dst)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(src_data)).target_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(dst)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(src_data)).target_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(dst)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(src_data)).target_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(dst)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(src_data)).target_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(dst)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(src_data)).target_bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(dst)).target_bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(src_data)).target_bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(dst)).vsie_reason = (*(src_data)).vsie_reason;
    (*(dst)).timestamp = (*(src_data)).timestamp;
    (*(dst)).btm_resp_dialog_token = (((*(src_data)).btm_resp_dialog_token) as u16);
    (*(dst)).btm_delay = (((*(src_data)).btm_resp_bss_termination_delay) as u8);
    (*(dst)).band = (((((*(src_data)).info) & ((7 as u32)))) as u8);
    if (((((*(dst)).band) as i32)) != ((0 as i32))) {
        (*(dst)).is_mlo = ((1 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 1886
unsafe extern "C" fn extract_roam_initial_info_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut roam_initial_data, mut idx: u8) -> u32 {
    let mut param_buf: *mut WMI_ROAM_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    let mut src_data: *mut wmi_roam_initial_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_initial_info);
    param_buf = ((evt_buf) as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    if (((((((!(!(param_buf).is_null()))) || ((!(!((*(param_buf)).roam_initial_info).is_null()))))) || ((!(((*(param_buf)).num_roam_initial_info) != 0))))) || (((((idx) as u32)) >= ((*(param_buf)).num_roam_initial_info)))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty roam_initial_info param buf\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    src_data = (((((*(param_buf)).roam_initial_info).wrapping_offset((idx) as isize))) as *mut wmi_roam_initial_info);
    (*(dst)).present = ((1 as i32)) != 0;
    (*(dst)).roam_full_scan_count = (*(src_data)).roam_full_scan_count;
    (*(dst)).rssi_th = (((*(src_data)).rssi_th) as u32);
    (*(dst)).cu_th = (*(src_data)).cu_th;
    (*(dst)).fw_cancel_timer_bitmap = (*(src_data)).timer_canceled;
    return (0 as u32);
}

// source line 1921
unsafe extern "C" fn extract_roam_msg_info_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut roam_msg_info, mut idx: u8) -> u32 {
    let mut param_buf: *mut WMI_ROAM_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    let mut src_data: *mut wmi_roam_msg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_msg_info);
    param_buf = ((evt_buf) as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    if (((((((!(!(param_buf).is_null()))) || ((!(!((*(param_buf)).roam_msg_info).is_null()))))) || ((!(((*(param_buf)).num_roam_msg_info) != 0))))) || (((((idx) as u32)) >= ((*(param_buf)).num_roam_msg_info)))) {
        return (0 as u32);
    }
    src_data = (((((*(param_buf)).roam_msg_info).wrapping_offset((idx) as isize))) as *mut wmi_roam_msg_info);
    (*(dst)).present = ((1 as i32)) != 0;
    (*(dst)).timestamp = (*(src_data)).timestamp;
    (*(dst)).msg_id = (*(src_data)).msg_id;
    (*(dst)).msg_param1 = (*(src_data)).msg_param1;
    (*(dst)).msg_param2 = (*(src_data)).msg_param2;
    return (0 as u32);
}

// source line 1946
unsafe extern "C" fn wmi_get_converted_roam_eapol_subtype(mut eapol_subtype: u32) -> u32 {
    match ((eapol_subtype) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1970
unsafe extern "C" fn wmi_get_converted_tx_status(mut roam_tx_status: u32) -> u32 {
    match ((roam_tx_status) as i128) {
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 2004
unsafe extern "C" fn extract_roam_frame_info_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut roam_frame_stats, mut frame_idx: u8, mut num_frames: u8) -> u32 {
    let mut param_buf: *mut WMI_ROAM_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    let mut src_data: *mut wmi_roam_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_frame_info);
    let mut dst_buf: *mut roam_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_frame_info);
    let mut i: u8 = 0 as u8;
    let mut subtype: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    param_buf = ((evt_buf) as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    if (((((((!(!(param_buf).is_null()))) || ((!(!((*(param_buf)).roam_frame_info).is_null()))))) || ((!(((*(param_buf)).num_roam_frame_info) != 0))))) || (((((((((frame_idx) as i32)).wrapping_add(((num_frames) as i32)))) as u32)) > ((*(param_buf)).num_roam_frame_info)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Empty roam_frame_info param buf frame_idx:%d num_frames:%d\0".as_ptr()) as *const u8), ((b"extract_roam_frame_info_tlv\0".as_ptr()) as *const u8), ((frame_idx) as i32), ((num_frames) as i32));
        return (0 as u32);
    }
    src_data = (((((*(param_buf)).roam_frame_info).wrapping_offset((frame_idx) as isize))) as *mut wmi_roam_frame_info);
    if ((((num_frames) as i32)) > ((54 as i32))) {
        num_frames = (((54 as i32)) as u8);
    }
    (*(dst)).num_frame = num_frames;
    dst_buf = (((&raw mut (*(dst)).frame_info)) as *mut roam_frame_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_frames) as i32)))) { break '__kf_loop_1; }
            (*(dst_buf)).timestamp = (*(src_data)).timestamp;
            {
                (*((((&raw mut ((*(dst_buf)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(src_data)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(dst_buf)).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(src_data)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(dst_buf)).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(src_data)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(dst_buf)).bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(src_data)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(dst_buf)).bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(src_data)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(dst_buf)).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(src_data)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
            (*(dst_buf)).r#type = (((((*(src_data)).frame_info) & ((3 as u32)))) as u8);
            subtype = (((((((*(src_data)).frame_info) >> (((2 as i32)) as u32))) & ((15 as u32)))) as u8);
            if (((((*(dst_buf)).r#type) as i32)) == ((3 as i32))) {
                (*(dst_buf)).r#type = (((3 as i32)) as u8);
                (*(dst_buf)).subtype = ((wmi_get_converted_roam_eapol_subtype(((subtype) as u32))) as u8);
            } else {
                (*(dst_buf)).subtype = ((((((subtype) as i32)) << (((4 as i32)) as u32))) as u8);
            }
            (*(dst_buf)).is_rsp = (((((((*(src_data)).frame_info) >> (((6 as i32)) as u32))) & ((1 as u32)))) as u8);
            (*(dst_buf)).seq_num = (((((((*(src_data)).frame_info) >> (((16 as i32)) as u32))) & ((65535 as u32)))) as u16);
            (*(dst_buf)).status_code = (((*(src_data)).status_code) as u16);
            if (((((((*(dst_buf)).r#type) as i32)) != ((3 as i32)))) && ((((((*(dst_buf)).subtype) as i32)) == ((176 as i32))))) {
                (*(dst_buf)).auth_algo = (((((((*(src_data)).frame_info) >> (((7 as i32)) as u32))) & ((15 as u32)))) as u8);
            }
            if (((((((((!(((*(dst_buf)).is_rsp) != 0))) && ((((((*(dst_buf)).subtype) as i32)) == ((176 as i32)))))) || ((((((*(dst_buf)).subtype) as i32)) == ((0 as i32)))))) || ((((((*(dst_buf)).subtype) as i32)) == ((32 as i32)))))) || ((((((*(dst_buf)).r#type) as i32)) == ((3 as i32))))) {
                (*(dst_buf)).tx_status = wmi_get_converted_tx_status((*(src_data)).status_code);
                (*(dst_buf)).status_code = (0 as u16);
            }
            (*(dst_buf)).retry_count = (((*(src_data)).retry_count) as u16);
            (*(dst_buf)).rssi = ((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul((*(src_data)).rssi_dbm_abs))) as i32);
            (*(dst_buf)).assoc_id = (((((*(src_data)).frame_info_ext) & ((65535 as u32)))) as u16);
            (*(dst_buf)).band = (((((((*(src_data)).frame_info_ext) >> (((16 as i32)) as u32))) & ((31 as u32)))) as u8);
            if (((((((*(dst_buf)).subtype) as i32)) == ((16 as i32)))) || ((((((*(dst_buf)).subtype) as i32)) == ((48 as i32))))) {
                idx = (((((((*(src_data)).frame_info_ext) >> (((26 as i32)) as u32))) & ((63 as u32)))) as u8);
                wmi_unified_extract_ml_roam_info(wmi_handle, evt_buf, dst_buf, (((*(dst_buf)).timestamp) as u64), idx);
            }
            { let __old = dst_buf; let __nv = (__old).wrapping_offset(1); dst_buf = __nv; __old };
            { let __old = src_data; let __nv = (__old).wrapping_offset(1); src_data = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 2115
unsafe extern "C" fn wmi_fill_data_synch_frame_event(mut rso_cfg: *mut rso_config, mut roam_sync_ind: *mut roam_offload_synch_ind) {
    let mut bcn_probersp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link_bcn_probersp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reassoc_rsp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reassoc_req_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(roam_sync_ind)).beacon_probe_resp_offset = (((2816u64)) as u16);
    bcn_probersp_ptr = (((roam_sync_ind) as *mut u8)).wrapping_offset(((((*(roam_sync_ind)).beacon_probe_resp_offset) as i32)) as isize);
    (*(roam_sync_ind)).beacon_probe_resp_length = ((((*(rso_cfg)).roam_sync_frame_ind).bcn_probe_rsp_len) as u16);
    qdf_mem_copy(((bcn_probersp_ptr) as *mut core::ffi::c_void), ((((*(rso_cfg)).roam_sync_frame_ind).bcn_probe_rsp) as *const core::ffi::c_void), (((*(roam_sync_ind)).beacon_probe_resp_length) as u32));
    __qdf_mem_free(((((*(rso_cfg)).roam_sync_frame_ind).bcn_probe_rsp) as *mut core::ffi::c_void));
    ((*(rso_cfg)).roam_sync_frame_ind).bcn_probe_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if !(((*(rso_cfg)).roam_sync_frame_ind).link_bcn_probe_rsp).is_null() {
        (*(roam_sync_ind)).link_beacon_probe_resp_offset = (((((2816u64)).wrapping_add((((*(roam_sync_ind)).beacon_probe_resp_length) as u64)))) as u16);
        (*(roam_sync_ind)).link_beacon_probe_resp_length = ((((*(rso_cfg)).roam_sync_frame_ind).link_bcn_probe_rsp_len) as u16);
        (*(roam_sync_ind)).is_link_beacon = ((*(rso_cfg)).roam_sync_frame_ind).is_link_beacon;
        link_bcn_probersp_ptr = (((roam_sync_ind) as *mut u8)).wrapping_offset(((((*(roam_sync_ind)).link_beacon_probe_resp_offset) as i32)) as isize);
        qdf_mem_copy(((link_bcn_probersp_ptr) as *mut core::ffi::c_void), ((((*(rso_cfg)).roam_sync_frame_ind).link_bcn_probe_rsp) as *const core::ffi::c_void), (((*(roam_sync_ind)).link_beacon_probe_resp_length) as u32));
        __qdf_mem_free(((((*(rso_cfg)).roam_sync_frame_ind).link_bcn_probe_rsp) as *mut core::ffi::c_void));
        ((*(rso_cfg)).roam_sync_frame_ind).link_bcn_probe_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    (*(roam_sync_ind)).reassoc_resp_offset = (((((((2816u64)).wrapping_add((((*(roam_sync_ind)).beacon_probe_resp_length) as u64)))).wrapping_add((((*(roam_sync_ind)).link_beacon_probe_resp_length) as u64)))) as u16);
    (*(roam_sync_ind)).reassoc_resp_length = ((((*(rso_cfg)).roam_sync_frame_ind).reassoc_rsp_len) as u16);
    reassoc_rsp_ptr = (((roam_sync_ind) as *mut u8)).wrapping_offset(((((*(roam_sync_ind)).reassoc_resp_offset) as i32)) as isize);
    qdf_mem_copy(((reassoc_rsp_ptr) as *mut core::ffi::c_void), ((((*(rso_cfg)).roam_sync_frame_ind).reassoc_rsp) as *const core::ffi::c_void), (((*(roam_sync_ind)).reassoc_resp_length) as u32));
    __qdf_mem_free(((((*(rso_cfg)).roam_sync_frame_ind).reassoc_rsp) as *mut core::ffi::c_void));
    ((*(rso_cfg)).roam_sync_frame_ind).reassoc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(roam_sync_ind)).reassoc_req_offset = (((((((((2816u64)).wrapping_add((((*(roam_sync_ind)).beacon_probe_resp_length) as u64)))).wrapping_add((((*(roam_sync_ind)).link_beacon_probe_resp_length) as u64)))).wrapping_add((((*(roam_sync_ind)).reassoc_resp_length) as u64)))) as u16);
    (*(roam_sync_ind)).reassoc_req_length = ((((*(rso_cfg)).roam_sync_frame_ind).reassoc_req_len) as u16);
    reassoc_req_ptr = (((roam_sync_ind) as *mut u8)).wrapping_offset(((((*(roam_sync_ind)).reassoc_req_offset) as i32)) as isize);
    qdf_mem_copy(((reassoc_req_ptr) as *mut core::ffi::c_void), ((((*(rso_cfg)).roam_sync_frame_ind).reassoc_req) as *const core::ffi::c_void), (((*(roam_sync_ind)).reassoc_req_length) as u32));
    __qdf_mem_free(((((*(rso_cfg)).roam_sync_frame_ind).reassoc_req) as *mut core::ffi::c_void));
    ((*(rso_cfg)).roam_sync_frame_ind).reassoc_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 2199
unsafe extern "C" fn wmi_fill_data_synch_event(mut roam_sync_ind: *mut roam_offload_synch_ind, mut param_buf: *mut WMI_ROAM_SYNCH_EVENTID_param_tlvs) {
    let mut bcn_probersp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reassoc_rsp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reassoc_req_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut synch_event: *mut wmi_roam_synch_event_fixed_param = (*(param_buf)).fixed_param;
    (*(roam_sync_ind)).beacon_probe_resp_offset = (((2816u64)) as u16);
    bcn_probersp_ptr = (((roam_sync_ind) as *mut u8)).wrapping_offset(((((*(roam_sync_ind)).beacon_probe_resp_offset) as i32)) as isize);
    (*(roam_sync_ind)).beacon_probe_resp_length = (((*(synch_event)).bcn_probe_rsp_len) as u16);
    qdf_mem_copy(((bcn_probersp_ptr) as *mut core::ffi::c_void), (((*(param_buf)).bcn_probe_rsp_frame) as *const core::ffi::c_void), (((*(roam_sync_ind)).beacon_probe_resp_length) as u32));
    (*(roam_sync_ind)).reassoc_resp_offset = (((((2816u64)).wrapping_add((((*(roam_sync_ind)).beacon_probe_resp_length) as u64)))) as u16);
    (*(roam_sync_ind)).reassoc_resp_length = (((*(synch_event)).reassoc_rsp_len) as u16);
    reassoc_rsp_ptr = (((roam_sync_ind) as *mut u8)).wrapping_offset(((((*(roam_sync_ind)).reassoc_resp_offset) as i32)) as isize);
    qdf_mem_copy(((reassoc_rsp_ptr) as *mut core::ffi::c_void), (((*(param_buf)).reassoc_rsp_frame) as *const core::ffi::c_void), (((*(roam_sync_ind)).reassoc_resp_length) as u32));
    (*(roam_sync_ind)).reassoc_req_offset = (((((((2816u64)).wrapping_add((((*(roam_sync_ind)).beacon_probe_resp_length) as u64)))).wrapping_add((((*(roam_sync_ind)).reassoc_resp_length) as u64)))) as u16);
    (*(roam_sync_ind)).reassoc_req_length = (((*(synch_event)).reassoc_req_len) as u16);
    reassoc_req_ptr = (((roam_sync_ind) as *mut u8)).wrapping_offset(((((*(roam_sync_ind)).reassoc_req_offset) as i32)) as isize);
    qdf_mem_copy(((reassoc_req_ptr) as *mut core::ffi::c_void), (((*(param_buf)).reassoc_req_frame) as *const core::ffi::c_void), (((*(roam_sync_ind)).reassoc_req_length) as u32));
}

// source line 2248
unsafe extern "C" fn wmi_fill_roam_mlo_info(mut wmi_handle: *mut wmi_unified, mut param_buf: *mut WMI_ROAM_SYNCH_EVENTID_param_tlvs, mut roam_sync_ind: *mut roam_offload_synch_ind) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut mlo_max_allowed_links: u8 = 0 as u8;
    let mut setup_links: *mut wmi_roam_ml_setup_links_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_ml_setup_links_param);
    let mut ml_key_param: *mut wmi_roam_ml_key_material_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_ml_key_material_param);
    let mut link: *mut ml_setup_link_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_setup_link_param);
    let mut key: *mut ml_key_material_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_key_material_param);
    mlo_max_allowed_links = wlan_mlme_get_sta_mlo_conn_max_num((*((*(wmi_handle)).soc)).wmi_psoc);
    if ((*(param_buf)).num_setup_links_param) != 0 {
        if (((((*(param_buf)).num_setup_links_param) > (((mlo_max_allowed_links) as u32)))) || ((((*(param_buf)).num_setup_links_param) > ((((3 as i32)) as u32))))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of links %d exceeded max vdev supported %d\0".as_ptr()) as *const u8), ((b"wmi_fill_roam_mlo_info\0".as_ptr()) as *const u8), (*(param_buf)).num_setup_links_param, ((mlo_max_allowed_links) as i32));
            return (((4 as i32)) as u32);
        }
        (*(roam_sync_ind)).num_setup_links = (((*(param_buf)).num_setup_links_param) as u8);
        setup_links = (*(param_buf)).setup_links_param;
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(roam_sync_ind)).num_setup_links) as i32)))) { break '__kf_loop_1; }
                link = (((((((&raw mut (*(roam_sync_ind)).ml_link)) as *mut ml_setup_link_param)).wrapping_offset((i) as isize))) as *mut ml_setup_link_param);
                (*(link)).link_id = (*(setup_links)).link_id;
                (*(link)).vdev_id = (((255 as i32)) as u32);
                if (((*(setup_links)).vdev_id) != ((4294967295 as u32))) {
                    (*(link)).vdev_id = (*(setup_links)).vdev_id;
                }
                (*(link)).channel = (*(setup_links)).channel;
                (*(link)).flags = (*(setup_links)).flags;
                {
                    (*((((&raw mut ((*(link)).link_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(setup_links)).link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).link_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(setup_links)).link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).link_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(setup_links)).link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).link_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(setup_links)).link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).link_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(setup_links)).link_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).link_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(setup_links)).link_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                }
                {
                    (*((((&raw mut ((*(link)).self_link_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(setup_links)).self_link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).self_link_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(setup_links)).self_link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).self_link_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(setup_links)).self_link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).self_link_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(setup_links)).self_link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).self_link_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(setup_links)).self_link_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut ((*(link)).self_link_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(setup_links)).self_link_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                }
                __qdf_trace_noop((((49 as i32)) as u32), ((b"link_id: %u vdev_id: %u flags: 0x%x addr: %pM self_addr:%pM\0".as_ptr()) as *const u8), (*(link)).link_id, (*(link)).vdev_id, (*(link)).flags, (((&raw mut ((*(link)).link_addr).bytes)) as *mut u8), (((&raw mut ((*(link)).self_link_addr).bytes)) as *mut u8));
                __qdf_trace_noop((((49 as i32)) as u32), ((b"channel: %u mhz center_freq1: %u center_freq2: %u\0".as_ptr()) as *const u8), ((*(link)).channel).mhz, ((*(link)).channel).band_center_freq1, ((*(link)).channel).band_center_freq2);
                { let __old = setup_links; let __nv = (__old).wrapping_offset(1); setup_links = __nv; __old };
            }
        }
    }
    if (!(((*(param_buf)).num_ml_key_material) != 0)) {
        return (0 as u32);
    }
    if (((*(param_buf)).num_ml_key_material) > ((((3 as i32)) as u32))) {
        (*(param_buf)).num_ml_key_material = (((3 as i32)) as u32);
    }
    (*(roam_sync_ind)).num_ml_key_material = (((*(param_buf)).num_ml_key_material) as u8);
    ml_key_param = (*(param_buf)).ml_key_material;
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(roam_sync_ind)).num_ml_key_material) as i32)))) { break '__kf_loop_2; }
            key = (((((((&raw mut (*(roam_sync_ind)).ml_key)) as *mut ml_key_material_param)).wrapping_offset((i) as isize))) as *mut ml_key_material_param);
            (*(key)).link_id = (*(ml_key_param)).link_id;
            (*(key)).key_idx = (*(ml_key_param)).key_ix;
            (*(key)).key_cipher = (*(ml_key_param)).key_cipher;
            qdf_mem_copy((((((&raw mut (*(key)).pn)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ml_key_param)).pn)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(key)).key_buff)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ml_key_param)).key_buff)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u32));
            __qdf_trace_noop((((49 as i32)) as u32), ((b"link_id: %u key_idx: %u key_cipher: %u\0".as_ptr()) as *const u8), (*(key)).link_id, (*(key)).key_idx, (*(key)).key_cipher);
            { let __old = ml_key_param; let __nv = (__old).wrapping_offset(1); ml_key_param = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 2340
unsafe extern "C" fn wmi_fill_roam_sync_buffer(mut wmi_handle: *mut wmi_unified, mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config, mut roam_sync_ind: *mut roam_offload_synch_ind, mut param_buf: *mut WMI_ROAM_SYNCH_EVENTID_param_tlvs) -> u32 {
    let mut synch_event: *mut wmi_roam_synch_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_synch_event_fixed_param);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wmi_fill_roam_sync_buffer\0".as_ptr()) as *const u8));
    let mut chan: *mut wmi_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_channel);
    let mut key: *mut wmi_key_material = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_key_material);
    let mut key_ext: *mut wmi_key_material_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_key_material_ext);
    let mut fils_info: *mut wmi_roam_fils_synch_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_fils_synch_tlv_param);
    let mut pmk_cache_info: *mut wmi_roam_pmk_cache_synch_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_pmk_cache_synch_tlv_param);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut kck_len: u8 = 0 as u8;
    let mut kek_len: u8 = 0 as u8;
    let mut roam_candidate: roam_scan_candidate_frame = { let mut __init: roam_scan_candidate_frame = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    synch_event = (*(param_buf)).fixed_param;
    (*(roam_sync_ind)).roamed_vdev_id = (((*(synch_event)).vdev_id) as u8);
    (*(roam_sync_ind)).auth_status = (*(synch_event)).auth_status;
    (*(roam_sync_ind)).roam_reason = (((*(synch_event)).roam_reason) as u8);
    (*(roam_sync_ind)).rssi = ((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul((*(synch_event)).rssi))) as i8);
    (*(roam_sync_ind)).is_beacon = (((*(synch_event)).is_beacon) as u8);
    {
        (*((((&raw mut ((*(roam_sync_ind)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(synch_event)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(roam_sync_ind)).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(synch_event)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(roam_sync_ind)).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(synch_event)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(roam_sync_ind)).bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(synch_event)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(roam_sync_ind)).bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(synch_event)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(roam_sync_ind)).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(synch_event)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"roamed_vdev_id %d auth_status %d roam_reason %d rssi %d is_beacon %d\0".as_ptr()) as *const u8), (((*(roam_sync_ind)).roamed_vdev_id) as i32), (*(roam_sync_ind)).auth_status, (((*(roam_sync_ind)).roam_reason) as i32), (((*(roam_sync_ind)).rssi) as i32), (((*(roam_sync_ind)).is_beacon) as i32));
    cdp_update_roaming_peer_in_vdev(((soc) as *mut cdp_soc_t), (((*(synch_event)).vdev_id) as u8), (((&raw mut ((*(roam_sync_ind)).bssid).bytes)) as *mut u8), (*(synch_event)).auth_status);
    if (((((!(((*(synch_event)).bcn_probe_rsp_len) != 0))) && ((!(((*(synch_event)).reassoc_req_len) != 0))))) && ((!(((*(synch_event)).reassoc_rsp_len) != 0)))) {
        if (!(!(((*(rso_cfg)).roam_sync_frame_ind).bcn_probe_rsp).is_null())) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3: bcn_probe_rsp is NULL\0".as_ptr()) as *const u8), ((b"wmi_fill_roam_sync_buffer\0".as_ptr()) as *const u8));
            {
                if (!(!(((*(rso_cfg)).roam_sync_frame_ind).bcn_probe_rsp).is_null())) {
                }
            }
            wlan_cm_free_roam_synch_frame_ind(rso_cfg);
            return status;
        }
        if (!(!(((*(rso_cfg)).roam_sync_frame_ind).reassoc_rsp).is_null())) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3: reassoc_rsp is NULL\0".as_ptr()) as *const u8), ((b"wmi_fill_roam_sync_buffer\0".as_ptr()) as *const u8));
            {
                if (!(!(((*(rso_cfg)).roam_sync_frame_ind).reassoc_rsp).is_null())) {
                }
            }
            wlan_cm_free_roam_synch_frame_ind(rso_cfg);
            return status;
        }
        if (!(!(((*(rso_cfg)).roam_sync_frame_ind).reassoc_req).is_null())) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LFR3: reassoc_req is NULL\0".as_ptr()) as *const u8), ((b"wmi_fill_roam_sync_buffer\0".as_ptr()) as *const u8));
            {
                if (!(!(((*(rso_cfg)).roam_sync_frame_ind).reassoc_req).is_null())) {
                }
            }
            wlan_cm_free_roam_synch_frame_ind(rso_cfg);
            return status;
        }
        wmi_fill_data_synch_frame_event(rso_cfg, roam_sync_ind);
    } else {
        wmi_fill_data_synch_event(roam_sync_ind, param_buf);
        (roam_candidate).vdev_id = (*(roam_sync_ind)).roamed_vdev_id;
        (roam_candidate).frame_length = (((*(roam_sync_ind)).beacon_probe_resp_length) as u32);
        (roam_candidate).frame = (((roam_sync_ind) as *mut u8)).wrapping_offset(((((*(roam_sync_ind)).beacon_probe_resp_offset) as i32)) as isize);
        (roam_candidate).rssi = (((*(roam_sync_ind)).rssi) as i32);
        (roam_candidate).roam_offload_candidate_frm = ((0 as i32)) != 0;
        wlan_cm_add_all_link_probe_rsp_to_scan_db(wlan_vdev_get_psoc(vdev), (((&raw mut (roam_candidate))) as *mut roam_scan_candidate_frame));
    }
    chan = (*(param_buf)).chan;
    if !(chan).is_null() {
        (*(roam_sync_ind)).chan_freq = (*(chan)).mhz;
        (*(roam_sync_ind)).phy_mode = wlan_cm_fw_to_host_phymode((((*(chan)).info) & ((((63 as i32)) as u32))));
        (*(roam_sync_ind)).chan = (*(chan));
    } else {
        (*(roam_sync_ind)).phy_mode = (0 as u32);
    }
    key = (*(param_buf)).key;
    key_ext = (*(param_buf)).key_ext;
    if !(key).is_null() {
        (*(roam_sync_ind)).kck_len = (((16 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).kck)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(key)).kck)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        (*(roam_sync_ind)).kek_len = (((16 as i32)) as u32);
        qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).kek)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(key)).kek)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).replay_ctr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(key)).replay_counter)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
    } else {
        if !(key_ext).is_null() {
            kck_len = (((if ((*(key_ext)).kck_len) != 0 { (*(key_ext)).kck_len } else { (((24 as i32)) as u32) })) as u8);
            kek_len = (((if ((*(key_ext)).kek_len) != 0 { (*(key_ext)).kek_len } else { (((32 as i32)) as u32) })) as u8);
            (*(roam_sync_ind)).kck_len = kck_len;
            qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).kck)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(key_ext)).key_buffer)) as *mut u8)) as *const core::ffi::c_void), ((kck_len) as u32));
            (*(roam_sync_ind)).kek_len = ((kek_len) as u32);
            qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).kek)) as *mut u8)) as *mut core::ffi::c_void), ((((((&raw mut (*(key_ext)).key_buffer)) as *mut u8)).wrapping_offset((((kck_len) as i32)) as isize)) as *const core::ffi::c_void), ((kek_len) as u32));
            qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).replay_ctr)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(key_ext)).key_buffer)) as *mut u8)).wrapping_offset((((kek_len) as i32)) as isize)).wrapping_offset((((kck_len) as i32)) as isize)) as *const core::ffi::c_void), (((8 as i32)) as u32));
        }
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ROAM_SYNC kek_len %d kck_len %d\0".as_ptr()) as *const u8), (*(roam_sync_ind)).kek_len, (((*(roam_sync_ind)).kck_len) as i32));
    if !((*(param_buf)).hw_mode_transition_fixed_param).is_null() {
        wmi_extract_pdev_hw_mode_trans_ind((*(param_buf)).hw_mode_transition_fixed_param, (*(param_buf)).wmi_pdev_set_hw_mode_response_vdev_mac_mapping, (*(param_buf)).num_mac_freq_mapping, (*(param_buf)).mac_freq_mapping, (((&raw mut (*(roam_sync_ind)).hw_mode_trans_ind)) as *mut cm_hw_mode_trans_ind));
        (*(roam_sync_ind)).hw_mode_trans_present = ((1 as i32)) != 0;
    } else {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"hw_mode transition fixed param is NULL\0".as_ptr()) as *const u8));
    }
    fils_info = (*(param_buf)).roam_fils_synch_info;
    if !(fils_info).is_null() {
        if (((((*(fils_info)).kek_len) > ((((64 as i32)) as u32)))) || ((((*(fils_info)).pmk_len) > ((((64 as i32)) as u32))))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid kek_len %d or pmk_len %d\0".as_ptr()) as *const u8), ((b"wmi_fill_roam_sync_buffer\0".as_ptr()) as *const u8), (*(fils_info)).kek_len, (*(fils_info)).pmk_len);
            wlan_cm_free_roam_synch_frame_ind(rso_cfg);
            return status;
        }
        (*(roam_sync_ind)).kek_len = (*(fils_info)).kek_len;
        qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).kek)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).kek)) as *mut u8)) as *const core::ffi::c_void), (*(fils_info)).kek_len);
        (*(roam_sync_ind)).pmk_len = (*(fils_info)).pmk_len;
        qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).pmk)) as *mut u8)) as *const core::ffi::c_void), (*(fils_info)).pmk_len);
        qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        (*(roam_sync_ind)).update_erp_next_seq_num = ((*(fils_info)).update_erp_next_seq_num) != 0;
        (*(roam_sync_ind)).next_erp_seq_num = (((*(fils_info)).next_erp_seq_num) as u16);
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Update ERP Seq Num %d, Next ERP Seq Num %d KEK len %d\0".as_ptr()) as *const u8), (((*(roam_sync_ind)).update_erp_next_seq_num) as i32), (((*(roam_sync_ind)).next_erp_seq_num) as i32), (*(roam_sync_ind)).kek_len);
    }
    pmk_cache_info = (*(param_buf)).roam_pmk_cache_synch_info;
    if ((!(pmk_cache_info).is_null()) && (((*(pmk_cache_info)).pmk_len) != 0)) {
        if (((*(pmk_cache_info)).pmk_len) > ((((64 as i32)) as u32))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pmk_len %d\0".as_ptr()) as *const u8), ((b"wmi_fill_roam_sync_buffer\0".as_ptr()) as *const u8), (*(pmk_cache_info)).pmk_len);
            wlan_cm_free_roam_synch_frame_ind(rso_cfg);
            return status;
        }
        (*(roam_sync_ind)).pmk_len = (*(pmk_cache_info)).pmk_len;
        qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pmk_cache_info)).pmk)) as *mut u8)) as *const core::ffi::c_void), (*(pmk_cache_info)).pmk_len);
        qdf_mem_copy((((((&raw mut (*(roam_sync_ind)).pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pmk_cache_info)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    }
    status = wmi_fill_roam_mlo_info(wmi_handle, param_buf, roam_sync_ind);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to fill roam mlo info\0".as_ptr()) as *const u8), ((b"wmi_fill_roam_sync_buffer\0".as_ptr()) as *const u8));
        return status;
    }
    wlan_cm_free_roam_synch_frame_ind(rso_cfg);
    return (0 as u32);
}

// source line 2546
unsafe extern "C" fn extract_roam_sync_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut len: u32, mut roam_sync_ind: *mut *mut roam_offload_synch_ind) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut synch_event: *mut wmi_roam_synch_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_synch_event_fixed_param);
    let mut param_buf: *mut WMI_ROAM_SYNCH_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_SYNCH_EVENTID_param_tlvs);
    let mut roam_sync: *mut roam_offload_synch_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut roam_synch_data_len: u32 = 0 as u32;
    let mut bcn_probe_rsp_len: u32 = 0 as u32;
    let mut link_bcn_probe_rsp_len: u32 = 0 as u32;
    let mut reassoc_rsp_len: u32 = 0 as u32;
    let mut reassoc_req_len: u32 = 0 as u32;
    let mut hw_mode_trans_param: *mut wmi_pdev_hw_mode_transition_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_hw_mode_transition_event_fixed_param);
    '__lbl_abort_roam: {
        status = (0 as u32);
        synch_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_synch_event_fixed_param);
        param_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_SYNCH_EVENTID_param_tlvs);
        roam_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_offload_synch_ind);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
        if (!(!(evt_buf).is_null())) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty roam_sync_event param buf\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        param_buf = ((evt_buf) as *mut WMI_ROAM_SYNCH_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"received null buf from target\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        synch_event = (*(param_buf)).fixed_param;
        if (!(!(synch_event).is_null())) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"received null event data from target\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        hw_mode_trans_param = (*(param_buf)).hw_mode_transition_fixed_param;
        if ((!(hw_mode_trans_param).is_null()) && ((((*(hw_mode_trans_param)).num_vdev_mac_entries) > ((*(param_buf)).num_wmi_pdev_set_hw_mode_response_vdev_mac_mapping)))) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"invalid vdev mac entries %d %d in roam sync\0".as_ptr()) as *const u8), (*(hw_mode_trans_param)).num_vdev_mac_entries, (*(param_buf)).num_wmi_pdev_set_hw_mode_response_vdev_mac_mapping);
            return (((16 as i32)) as u32);
        }
        if (((*(synch_event)).vdev_id) >= ((((6 as i32)) as u32))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"extract_roam_sync_event_tlv\0".as_ptr()) as *const u8), (*(synch_event)).vdev_id);
            return (((16 as i32)) as u32);
        }
        psoc = (*((*(wmi_handle)).soc)).wmi_psoc;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(synch_event)).vdev_id) as u8), (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: For vdev:%d object is NULL\0".as_ptr()) as *const u8), ((b"extract_roam_sync_event_tlv\0".as_ptr()) as *const u8), (*(synch_event)).vdev_id);
            return (((16 as i32)) as u32);
        }
        if (((((((*(synch_event)).bcn_probe_rsp_len) > ((*(param_buf)).num_bcn_probe_rsp_frame))) || ((((*(synch_event)).reassoc_req_len) > ((*(param_buf)).num_reassoc_req_frame))))) || ((((*(synch_event)).reassoc_rsp_len) > ((*(param_buf)).num_reassoc_rsp_frame)))) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Invalid sync payload: LEN bcn:%d, req:%d, rsp:%d, vdev:%d\0".as_ptr()) as *const u8), (*(synch_event)).bcn_probe_rsp_len, (*(synch_event)).reassoc_req_len, (*(synch_event)).reassoc_rsp_len, (*(synch_event)).vdev_id);
            status = (((16 as i32)) as u32);
            break '__lbl_abort_roam;
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"extract_roam_sync_event_tlv\0".as_ptr()) as *const u8), (((2618 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_abort_roam;
        }
        __qdf_trace_noop((((49 as i32)) as u32), ((b"synch payload: LEN bcn:%d, req:%d, rsp:%d\0".as_ptr()) as *const u8), (*(synch_event)).bcn_probe_rsp_len, (*(synch_event)).reassoc_req_len, (*(synch_event)).reassoc_rsp_len);
        if (((((!(((*(synch_event)).bcn_probe_rsp_len) != 0))) && ((!(((*(synch_event)).reassoc_req_len) != 0))))) && ((!(((*(synch_event)).reassoc_rsp_len) != 0)))) {
            bcn_probe_rsp_len = ((*(rso_cfg)).roam_sync_frame_ind).bcn_probe_rsp_len;
            link_bcn_probe_rsp_len = ((*(rso_cfg)).roam_sync_frame_ind).link_bcn_probe_rsp_len;
            reassoc_req_len = ((*(rso_cfg)).roam_sync_frame_ind).reassoc_req_len;
            reassoc_rsp_len = ((*(rso_cfg)).roam_sync_frame_ind).reassoc_rsp_len;
            roam_synch_data_len = ((((((((((((bcn_probe_rsp_len).wrapping_add(link_bcn_probe_rsp_len))).wrapping_add(reassoc_rsp_len))).wrapping_add(reassoc_req_len))) as u64)).wrapping_add((2816u64)))) as u32);
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Updated synch payload: LEN bcn:%d, link bcn: %d req:%d, rsp:%d\0".as_ptr()) as *const u8), bcn_probe_rsp_len, link_bcn_probe_rsp_len, reassoc_req_len, reassoc_rsp_len);
        } else {
            bcn_probe_rsp_len = (*(synch_event)).bcn_probe_rsp_len;
            reassoc_req_len = (*(synch_event)).reassoc_req_len;
            reassoc_rsp_len = (*(synch_event)).reassoc_rsp_len;
            roam_synch_data_len = ((((bcn_probe_rsp_len).wrapping_add(reassoc_rsp_len))).wrapping_add(reassoc_req_len));
            { let __old = roam_synch_data_len; let __nv = __old.wrapping_add((((2816u64)) as u32)); roam_synch_data_len = __nv; __nv };
        }
        roam_sync = ((__qdf_mem_malloc(((roam_synch_data_len) as u64), ((b"extract_roam_sync_event_tlv\0".as_ptr()) as *const u8), (((2669 as i32)) as u32))) as *mut roam_offload_synch_ind);
        if (!(!(roam_sync).is_null())) {
            {
                if (!(!(roam_sync).is_null())) {
                }
            }
            status = (((2 as i32)) as u32);
            break '__lbl_abort_roam;
        }
        (*(roam_sync_ind)) = roam_sync;
        status = wmi_fill_roam_sync_buffer(wmi_handle, vdev, rso_cfg, roam_sync, param_buf);
    } // label: abort_roam
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %d Failed to extract roam sync ind\0".as_ptr()) as *const u8), ((b"extract_roam_sync_event_tlv\0".as_ptr()) as *const u8), status);
        wlan_cm_roam_state_change(wlan_vdev_get_pdev(vdev), (((*(synch_event)).vdev_id) as u8), (((3 as i32)) as u32), (((36 as i32)) as u8));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 2709
unsafe extern "C" fn extract_roam_sync_frame_event_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut core::ffi::c_void, mut len: u32, mut frame_ptr: *mut roam_synch_frame_ind) -> u32 {
    let mut param_buf: *mut WMI_ROAM_SYNCH_FRAME_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_SYNCH_FRAME_EVENTID_param_tlvs);
    let mut frame_ind: *mut roam_synch_frame_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_synch_frame_ind);
    let mut frame_evt: *mut wmi_roam_synch_frame_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_synch_frame_event_fixed_param);
    if (!(!(event).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Event param null\0".as_ptr()) as *const u8), ((b"extract_roam_sync_frame_event_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    param_buf = ((event) as *mut WMI_ROAM_SYNCH_FRAME_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null buf from target\0".as_ptr()) as *const u8), ((b"extract_roam_sync_frame_event_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    frame_evt = (*(param_buf)).fixed_param;
    if (!(!(frame_evt).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null event data from target\0".as_ptr()) as *const u8), ((b"extract_roam_sync_frame_event_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (((*(frame_evt)).vdev_id) >= ((((6 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"extract_roam_sync_frame_event_tlv\0".as_ptr()) as *const u8), (*(frame_evt)).vdev_id);
        return (((16 as i32)) as u32);
    }
    if (((((((((((((*(frame_evt)).bcn_probe_rsp_len) > ((*(param_buf)).num_bcn_probe_rsp_frame))) || ((((*(frame_evt)).reassoc_req_len) > ((*(param_buf)).num_reassoc_req_frame))))) || ((((*(frame_evt)).reassoc_rsp_len) > ((*(param_buf)).num_reassoc_rsp_frame))))) || (((((*(frame_evt)).bcn_probe_rsp_len) != 0) && ((((((*(frame_evt)).bcn_probe_rsp_len) as u64)) < ((24u64)))))))) || (((((*(frame_evt)).reassoc_req_len) != 0) && ((((((*(frame_evt)).reassoc_req_len) as u64)) < ((24u64)))))))) || (((((*(frame_evt)).reassoc_rsp_len) != 0) && ((((((*(frame_evt)).reassoc_rsp_len) as u64)) < ((24u64))))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fixed/actual len err: bcn:%d/%d req:%d/%d rsp:%d/%d\0".as_ptr()) as *const u8), ((b"extract_roam_sync_frame_event_tlv\0".as_ptr()) as *const u8), (*(frame_evt)).bcn_probe_rsp_len, (*(param_buf)).num_bcn_probe_rsp_frame, (*(frame_evt)).reassoc_req_len, (*(param_buf)).num_reassoc_req_frame, (*(frame_evt)).reassoc_rsp_len, (*(param_buf)).num_reassoc_rsp_frame);
        return (((16 as i32)) as u32);
    }
    frame_ind = frame_ptr;
    (*(frame_ind)).vdev_id = (((*(frame_evt)).vdev_id) as u8);
    (*(frame_ind)).rssi = (((*(frame_evt)).bcn_probe_resp_rssi) as i8);
    if (!(((*(frame_ind)).rssi) != 0)) {
        (*(frame_ind)).rssi = ((((80 as i32)).wrapping_neg()) as i8);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"synch frame payload: vdev %d LEN %s bcn:%d, req:%d, rsp:%d RSSI: %d\0".as_ptr()) as *const u8), (*(frame_evt)).vdev_id, (if ((*(frame_evt)).reassoc_rsp_len) != 0 { ((b"Assoc\0".as_ptr()) as *mut u8) } else { ((b"Link\0".as_ptr()) as *mut u8) }), (*(frame_evt)).bcn_probe_rsp_len, (*(frame_evt)).reassoc_req_len, (*(frame_evt)).reassoc_rsp_len, (*(frame_evt)).bcn_probe_resp_rssi);
    if ((((*(frame_evt)).bcn_probe_rsp_len) != 0) && (((*(frame_evt)).reassoc_rsp_len) != 0)) {
        (*(frame_ind)).bcn_probe_rsp_len = (*(frame_evt)).bcn_probe_rsp_len;
        (*(frame_ind)).is_beacon = (((*(frame_evt)).is_beacon) as u8);
        (*(frame_ind)).bcn_probe_rsp = ((__qdf_mem_malloc((((*(frame_ind)).bcn_probe_rsp_len) as u64), ((b"extract_roam_sync_frame_event_tlv\0".as_ptr()) as *const u8), (((2784 as i32)) as u32))) as *mut u8);
        if (!(!((*(frame_ind)).bcn_probe_rsp).is_null())) {
            {
                if (!(!((*(frame_ind)).bcn_probe_rsp).is_null())) {
                }
            }
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((((*(frame_ind)).bcn_probe_rsp) as *mut core::ffi::c_void), (((*(param_buf)).bcn_probe_rsp_frame) as *const core::ffi::c_void), (*(frame_ind)).bcn_probe_rsp_len);
    } else {
        if ((*(frame_evt)).bcn_probe_rsp_len) != 0 {
            (*(frame_ind)).link_bcn_probe_rsp_len = (*(frame_evt)).bcn_probe_rsp_len;
            (*(frame_ind)).is_link_beacon = (((*(frame_evt)).is_beacon) as u8);
            if !((*(frame_ind)).link_bcn_probe_rsp).is_null() {
                __qdf_mem_free((((*(frame_ind)).bcn_probe_rsp) as *mut core::ffi::c_void));
            }
            (*(frame_ind)).link_bcn_probe_rsp = ((__qdf_mem_malloc((((*(frame_ind)).link_bcn_probe_rsp_len) as u64), ((b"extract_roam_sync_frame_event_tlv\0".as_ptr()) as *const u8), (((2802 as i32)) as u32))) as *mut u8);
            if (!(!((*(frame_ind)).link_bcn_probe_rsp).is_null())) {
                {
                    if (!(!((*(frame_ind)).link_bcn_probe_rsp).is_null())) {
                    }
                }
                return (((2 as i32)) as u32);
            }
            qdf_mem_copy((((*(frame_ind)).link_bcn_probe_rsp) as *mut core::ffi::c_void), (((*(param_buf)).bcn_probe_rsp_frame) as *const core::ffi::c_void), (*(frame_ind)).link_bcn_probe_rsp_len);
        }
    }
    if ((*(frame_evt)).reassoc_req_len) != 0 {
        (*(frame_ind)).reassoc_req_len = (*(frame_evt)).reassoc_req_len;
        (*(frame_ind)).reassoc_req = ((__qdf_mem_malloc((((*(frame_ind)).reassoc_req_len) as u64), ((b"extract_roam_sync_frame_event_tlv\0".as_ptr()) as *const u8), (((2816 as i32)) as u32))) as *mut u8);
        if (!(!((*(frame_ind)).reassoc_req).is_null())) {
            {
                if (!(!((*(frame_ind)).reassoc_req).is_null())) {
                }
            }
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((((*(frame_ind)).reassoc_req) as *mut core::ffi::c_void), (((*(param_buf)).reassoc_req_frame) as *const core::ffi::c_void), (*(frame_ind)).reassoc_req_len);
    }
    if ((*(frame_evt)).reassoc_rsp_len) != 0 {
        (*(frame_ind)).reassoc_rsp_len = (*(frame_evt)).reassoc_rsp_len;
        (*(frame_ind)).reassoc_rsp = ((__qdf_mem_malloc((((*(frame_ind)).reassoc_rsp_len) as u64), ((b"extract_roam_sync_frame_event_tlv\0".as_ptr()) as *const u8), (((2830 as i32)) as u32))) as *mut u8);
        if (!(!((*(frame_ind)).reassoc_rsp).is_null())) {
            {
                if (!(!((*(frame_ind)).reassoc_rsp).is_null())) {
                }
            }
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((((*(frame_ind)).reassoc_rsp) as *mut core::ffi::c_void), (((*(param_buf)).reassoc_rsp_frame) as *const core::ffi::c_void), (*(frame_ind)).reassoc_rsp_len);
    }
    return (0 as u32);
}

// source line 2843
unsafe extern "C" fn wmi_get_reject_reason(mut reason: u32) -> u32 {
    match ((reason) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
        17 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 2886
unsafe extern "C" fn roam_update_mlo_bl_info(mut roam_denylist: *mut roam_denylist_timeout, mut src_list: *mut wmi_roam_blacklist_with_timeout_tlv_param) {
    qdf_mem_copy((((((&raw mut ((*(roam_denylist)).reject_mlo_ap_info).tried_links)) as *mut [u32; 10])) as *mut core::ffi::c_void), (((((&raw mut (*(src_list)).ml_failed_links_combo_bitmap)) as *mut [u32; 10])) as *const core::ffi::c_void), (((((((*(src_list)).ml_failed_link_combo_count) as u64)).wrapping_mul((4u64)))) as u32));
    ((*(roam_denylist)).reject_mlo_ap_info).tried_link_count = (((*(src_list)).ml_failed_link_combo_count) as u8);
    {
        (*((((&raw mut (((*(roam_denylist)).reject_mlo_ap_info).mld_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(src_list)).mld)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (((*(roam_denylist)).reject_mlo_ap_info).mld_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).mld)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (((*(roam_denylist)).reject_mlo_ap_info).mld_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).mld)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (((*(roam_denylist)).reject_mlo_ap_info).mld_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).mld)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (((*(roam_denylist)).reject_mlo_ap_info).mld_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(src_list)).mld)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (((*(roam_denylist)).reject_mlo_ap_info).mld_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).mld)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
}

// source line 2904
unsafe extern "C" fn extract_btm_denylist_event(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut list: *mut *mut roam_denylist_event) -> u32 {
    let mut param_buf: *mut WMI_ROAM_BLACKLIST_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_BLACKLIST_EVENTID_param_tlvs);
    let mut resp_event: *mut wmi_roam_blacklist_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_blacklist_event_fixed_param);
    let mut src_list: *mut wmi_roam_blacklist_with_timeout_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_blacklist_with_timeout_tlv_param);
    let mut roam_denylist: *mut roam_denylist_timeout = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_denylist_timeout);
    let mut dst_list: *mut roam_denylist_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_denylist_event);
    let mut num_entries: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    param_buf = ((event) as *mut WMI_ROAM_BLACKLIST_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event buffer\0".as_ptr()) as *const u8), ((b"extract_btm_denylist_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    resp_event = (*(param_buf)).fixed_param;
    if (!(!(resp_event).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null event data from target\0".as_ptr()) as *const u8), ((b"extract_btm_denylist_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(resp_event)).vdev_id) >= ((((6 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"extract_btm_denylist_event\0".as_ptr()) as *const u8), (*(resp_event)).vdev_id);
        return (((4 as i32)) as u32);
    }
    num_entries = (*(param_buf)).num_blacklist_with_timeout;
    if ((num_entries) == ((0 as u32))) {
        return (0 as u32);
    }
    if ((num_entries) > ((((10 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num blacklist entries:%d exceeds maximum value\0".as_ptr()) as *const u8), ((b"extract_btm_denylist_event\0".as_ptr()) as *const u8), num_entries);
        return (((4 as i32)) as u32);
    }
    src_list = (*(param_buf)).blacklist_with_timeout;
    if ((((len) as u64)) < ((((8u64)).wrapping_add(((((num_entries) as u64)).wrapping_mul((92u64))))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length:%d\0".as_ptr()) as *const u8), ((b"extract_btm_denylist_event\0".as_ptr()) as *const u8), len);
        return (((4 as i32)) as u32);
    }
    dst_list = ((__qdf_mem_malloc((((8u64)).wrapping_add((((96u64)).wrapping_mul(((num_entries) as u64))))), ((b"extract_btm_denylist_event\0".as_ptr()) as *const u8), (((2950 as i32)) as u32))) as *mut roam_denylist_event);
    if (!(!(dst_list).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(dst_list)).vdev_id = (((*(resp_event)).vdev_id) as u8);
    roam_denylist = (((((((&raw mut (*(dst_list)).roam_denylist)) as *mut roam_denylist_timeout)).wrapping_offset(((0 as i32)) as isize))) as *mut roam_denylist_timeout);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_entries))) { break '__kf_loop_1; }
            {
                (*((((&raw mut ((*(roam_denylist)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(roam_denylist)).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(roam_denylist)).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(roam_denylist)).bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(roam_denylist)).bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(roam_denylist)).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
            (*(roam_denylist)).timeout = (*(src_list)).timeout;
            (*(roam_denylist)).received_time = (((*(src_list)).timestamp) as u64);
            (*(roam_denylist)).original_timeout = (*(src_list)).original_timeout;
            (*(roam_denylist)).reject_reason = wmi_get_reject_reason((*(src_list)).reason);
            (*(roam_denylist)).source = (*(src_list)).source;
            if (((*(src_list)).ml_failed_link_combo_count) > ((((10 as i32)) as u32))) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_count size %d exceeds max combo_count size %d\0".as_ptr()) as *const u8), ((b"extract_btm_denylist_event\0".as_ptr()) as *const u8), (*(src_list)).ml_failed_link_combo_count, (10 as i32));
                __qdf_mem_free(((dst_list) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            roam_update_mlo_bl_info(roam_denylist, src_list);
            { let __old = roam_denylist; let __nv = (__old).wrapping_offset(1); roam_denylist = __nv; __old };
            { let __old = src_list; let __nv = (__old).wrapping_offset(1); src_list = __nv; __old };
        }
    }
    (*(dst_list)).num_entries = num_entries;
    (*(list)) = dst_list;
    return (0 as u32);
}

// source line 2986
unsafe extern "C" fn extract_vdev_disconnect_event_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut data: *mut vdev_disconnect_event_data) -> u32 {
    let mut param_buf: *mut WMI_VDEV_DISCONNECT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_DISCONNECT_EVENTID_param_tlvs);
    let mut roam_vdev_disc_ev: *mut wmi_vdev_disconnect_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_disconnect_event_fixed_param);
    param_buf = ((event) as *mut WMI_VDEV_DISCONNECT_EVENTID_param_tlvs);
    roam_vdev_disc_ev = (*(param_buf)).fixed_param;
    if (!(!(roam_vdev_disc_ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam cap event is NULL\0".as_ptr()) as *const u8), ((b"extract_vdev_disconnect_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(roam_vdev_disc_ev)).vdev_id) >= ((((6 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id %d\0".as_ptr()) as *const u8), ((b"extract_vdev_disconnect_event_tlv\0".as_ptr()) as *const u8), (*(roam_vdev_disc_ev)).vdev_id);
        return (((4 as i32)) as u32);
    }
    (*(data)).vdev_id = (((*(roam_vdev_disc_ev)).vdev_id) as u8);
    (*(data)).reason = (*(roam_vdev_disc_ev)).reason;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Received disconnect roam event on vdev_id : %d, reason:%d\0".as_ptr()) as *const u8), (((*(data)).vdev_id) as i32), (*(data)).reason);
    return (0 as u32);
}

// source line 3015
unsafe extern "C" fn extract_roam_scan_chan_list_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut list: *mut *mut cm_roam_scan_ch_resp) -> u32 {
    let mut param_buf: *mut WMI_ROAM_SCAN_CHANNEL_LIST_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_SCAN_CHANNEL_LIST_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_roam_scan_channel_list_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_channel_list_event_fixed_param);
    let mut data: *mut cm_roam_scan_ch_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_roam_scan_ch_resp);
    let mut i: u8 = (0 as u8);
    let mut num_ch: u8 = (0 as u8);
    param_buf = ((event) as *mut WMI_ROAM_SCAN_CHANNEL_LIST_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL event received from target\0".as_ptr()) as *const u8), ((b"extract_roam_scan_chan_list_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    fixed_param = (*(param_buf)).fixed_param;
    if (!(!(fixed_param).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  NULL fixed param\0".as_ptr()) as *const u8), ((b"extract_roam_scan_chan_list_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if (((*(fixed_param)).vdev_id) >= ((((6 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"extract_roam_scan_chan_list_tlv\0".as_ptr()) as *const u8), (*(fixed_param)).vdev_id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    num_ch = (((if (((*(param_buf)).num_channel_list) < ((((100 as i32)) as u32))) { (*(param_buf)).num_channel_list } else { (((100 as i32)) as u32) })) as u8);
    data = ((__qdf_mem_malloc((((16u64)).wrapping_add(((((num_ch) as u64)).wrapping_mul((4u64))))), ((b"extract_roam_scan_chan_list_tlv\0".as_ptr()) as *const u8), (((3045 as i32)) as u32))) as *mut cm_roam_scan_ch_resp);
    if (!(!(data).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    (*(data)).chan_list = (((data).wrapping_offset(((1 as i32)) as isize)) as *mut u32);
    (*(data)).vdev_id = (((*(fixed_param)).vdev_id) as u16);
    (*(data)).command_resp = (*(fixed_param)).command_response;
    (*(data)).num_channels = (((*(param_buf)).num_channel_list) as u16);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_ch) as i32)))) { break '__kf_loop_1; }
            (*((*(data)).chan_list).wrapping_offset((i) as isize)) = (*((*(param_buf)).channel_list).wrapping_offset((i) as isize));
        }
    }
    (*(list)) = data;
    return (0 as u32);
}

// source line 3062
unsafe extern "C" fn extract_roam_stats_with_single_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut stats_info: *mut roam_stats_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = (*(stats_info)).vdev_id;
    status = wmi_unified_extract_roam_scan_stats(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_roam_scan_data), (0 as u8), (0 as u8), (0 as u8));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Roam scan stats extract failed vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    status = wmi_unified_extract_roam_11kv_stats(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_neighbor_report_data), (0 as u8), (0 as u8));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Roam 11kv stats extract failed vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    status = wmi_unified_extract_roam_trigger_stats(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_roam_trigger_info), (0 as u8), (0 as u8));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Extract roamtrigger stats failed vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    status = wmi_unified_extract_roam_btm_response(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).btm_rsp)) as *mut roam_btm_response_data)).wrapping_offset(((0 as i32)) as isize))) as *mut roam_btm_response_data), (0 as u8));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Roam btm rsp stats extract fail vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    return (0 as u32);
}

// source line 3102
unsafe extern "C" fn extract_roam_stats_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut len: u32, mut data: *mut *mut roam_stats_event) -> u32 {
    let mut param_buf: *mut WMI_ROAM_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_roam_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_stats_event_fixed_param);
    let mut stats_info: *mut roam_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_stats_event);
    let mut roam_msg_info: *mut roam_msg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_msg_info);
    let mut vdev_id: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut num_btm: u8 = 0 as u8;
    let mut num_frames: u8 = 0 as u8;
    let mut num_tlv: u8 = 0 as u8;
    let mut num_chan: u8 = 0 as u8;
    let mut num_ap: u8 = 0 as u8;
    let mut num_rpt: u8 = 0 as u8;
    let mut num_trigger_reason: u8 = 0 as u8;
    let mut rem_len: u32 = 0 as u32;
    let mut max_len: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    let mut __ticks__17: u64 = 0 as u64;
    let mut rate_limited__18: bool = false;
    let mut __ticks__20: u64 = 0 as u64;
    let mut rate_limited__21: bool = false;
    let mut __ticks__23: u64 = 0 as u64;
    let mut rate_limited__24: bool = false;
    let mut __ticks__26: u64 = 0 as u64;
    let mut rate_limited__27: bool = false;
    let mut __ticks__29: u64 = 0 as u64;
    let mut rate_limited__30: bool = false;
    let mut __ticks__32: u64 = 0 as u64;
    let mut rate_limited__33: bool = false;
    let mut __ticks__35: u64 = 0 as u64;
    let mut rate_limited__36: bool = false;
    let mut __ticks__38: u64 = 0 as u64;
    let mut rate_limited__39: bool = false;
    let mut __ticks__41: u64 = 0 as u64;
    let mut rate_limited__42: bool = false;
    '__lbl_err: {
        roam_msg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_msg_info);
        num_btm = (0 as u8);
        num_frames = (0 as u8);
        num_tlv = (0 as u8);
        num_chan = (0 as u8);
        num_ap = (0 as u8);
        num_rpt = (0 as u8);
        num_trigger_reason = (0 as u8);
        param_buf = ((evt_buf) as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL event received from target\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((4 as i32)) as u32);
        }
        fixed_param = (*(param_buf)).fixed_param;
        if (!(!(fixed_param).is_null())) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  NULL fixed param\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            return (((4 as i32)) as u32);
        }
        vdev_id = (((*(fixed_param)).vdev_id) as u8);
        if ((((vdev_id) as i32)) >= ((6 as i32))) {
            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
            return (((4 as i32)) as u32);
        }
        num_tlv = (((*(fixed_param)).roam_scan_trigger_count) as u8);
        if ((((num_tlv) as i32)) > ((5 as i32))) {
            { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Limiting roam triggers to 5\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
            num_tlv = (((5 as i32)) as u8);
        }
        if !((*(param_buf)).roam_trigger_reason).is_null() {
            num_trigger_reason = num_tlv;
        } else {
            num_trigger_reason = (0 as u8);
        }
        max_len = wmi_get_max_msg_len(wmi_handle);
        if ((((max_len) as i32)) < ((1536 as i32))) {
            max_len = (((1536 as i32)) as u16);
        }
        rem_len = ((((((max_len) as u64)).wrapping_sub((12u64)))) as u32);
        if ((((rem_len) as u64)) < (((((num_trigger_reason) as u64)).wrapping_mul((124u64))))) {
            { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam trigger data\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub(((((((num_trigger_reason) as u64)).wrapping_mul((124u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < (((((num_tlv) as u64)).wrapping_mul((32u64))))) {
            { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam scan data\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub(((((((num_tlv) as u64)).wrapping_mul((32u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < (((((num_tlv) as u64)).wrapping_mul((28u64))))) {
            { static mut __last_ticks__16: u64 = 0 as u64;
let mut __ticks__17: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__18: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__16).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__17))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam result data\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__16 = __ticks__17;
    rate_limited__18 = ((0 as i32)) != 0;
}
rate_limited__18 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub(((((((num_tlv) as u64)).wrapping_mul((28u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < (((((num_tlv) as u64)).wrapping_mul((32u64))))) {
            { static mut __last_ticks__19: u64 = 0 as u64;
let mut __ticks__20: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__21: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__19).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__20))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam neighbor report data\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__19 = __ticks__20;
    rate_limited__21 = ((0 as i32)) != 0;
}
rate_limited__21 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub(((((((num_tlv) as u64)).wrapping_mul((32u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < ((((((*(param_buf)).num_roam_scan_chan_info) as u64)).wrapping_mul((12u64))))) {
            { static mut __last_ticks__22: u64 = 0 as u64;
let mut __ticks__23: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__24: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__22).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__23))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam chan data num_tlv:%d\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8), (*(param_buf)).num_roam_scan_chan_info);
    __last_ticks__22 = __ticks__23;
    rate_limited__24 = ((0 as i32)) != 0;
}
rate_limited__24 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub((((((((*(param_buf)).num_roam_scan_chan_info) as u64)).wrapping_mul((12u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < ((((((*(param_buf)).num_roam_ap_info) as u64)).wrapping_mul((76u64))))) {
            { static mut __last_ticks__25: u64 = 0 as u64;
let mut __ticks__26: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__27: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__25).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__26))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam ap data num_tlv:%d\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8), (*(param_buf)).num_roam_ap_info);
    __last_ticks__25 = __ticks__26;
    rate_limited__27 = ((0 as i32)) != 0;
}
rate_limited__27 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub((((((((*(param_buf)).num_roam_ap_info) as u64)).wrapping_mul((76u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < ((((((*(param_buf)).num_roam_neighbor_report_chan_info) as u64)).wrapping_mul((8u64))))) {
            { static mut __last_ticks__28: u64 = 0 as u64;
let mut __ticks__29: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__30: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__28).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__29))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam neigb rpt chan data num_tlv:%d\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8), (*(param_buf)).num_roam_neighbor_report_chan_info);
    __last_ticks__28 = __ticks__29;
    rate_limited__30 = ((0 as i32)) != 0;
}
rate_limited__30 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub((((((((*(param_buf)).num_roam_neighbor_report_chan_info) as u64)).wrapping_mul((8u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < ((((((*(param_buf)).num_roam_btm_response_info) as u64)).wrapping_mul((36u64))))) {
            { static mut __last_ticks__31: u64 = 0 as u64;
let mut __ticks__32: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__33: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__31).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__32))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid btm rsp data\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__31 = __ticks__32;
    rate_limited__33 = ((0 as i32)) != 0;
}
rate_limited__33 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub((((((((*(param_buf)).num_roam_btm_response_info) as u64)).wrapping_mul((36u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < ((((((*(param_buf)).num_roam_initial_info) as u64)).wrapping_mul((20u64))))) {
            { static mut __last_ticks__34: u64 = 0 as u64;
let mut __ticks__35: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__36: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__34).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__35))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Initial roam info\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__34 = __ticks__35;
    rate_limited__36 = ((0 as i32)) != 0;
}
rate_limited__36 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub((((((((*(param_buf)).num_roam_initial_info) as u64)).wrapping_mul((20u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < ((((((*(param_buf)).num_roam_msg_info) as u64)).wrapping_mul((20u64))))) {
            { static mut __last_ticks__37: u64 = 0 as u64;
let mut __ticks__38: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__39: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__37).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__38))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam msg info\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__37 = __ticks__38;
    rate_limited__39 = ((0 as i32)) != 0;
}
rate_limited__39 };
            return (((4 as i32)) as u32);
        }
        { let __old = rem_len; let __nv = __old.wrapping_sub((((((((*(param_buf)).num_roam_msg_info) as u64)).wrapping_mul((20u64)))) as u32)); rem_len = __nv; __nv };
        if ((((rem_len) as u64)) < ((((((*(param_buf)).num_roam_frame_info) as u64)).wrapping_mul((36u64))))) {
            { static mut __last_ticks__40: u64 = 0 as u64;
let mut __ticks__41: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__42: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__40).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__41))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam frame info\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__40 = __ticks__41;
    rate_limited__42 = ((0 as i32)) != 0;
}
rate_limited__42 };
            return (((4 as i32)) as u32);
        }
        stats_info = ((__qdf_mem_malloc((38224u64), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8), (((3233 as i32)) as u32))) as *mut roam_stats_event);
        if (!(!(stats_info).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_err;
        }
        (*(data)) = stats_info;
        qdf_mem_set(((stats_info) as *mut core::ffi::c_void), (((38224u64)) as u32), (0 as u32));
        (*(stats_info)).vdev_id = vdev_id;
        (*(stats_info)).num_roam_msg_info = (((*(param_buf)).num_roam_msg_info) as u8);
        (*(stats_info)).num_tlv = num_tlv;
        if (!((num_tlv) != 0)) {
            extract_roam_stats_with_single_tlv(wmi_handle, evt_buf, stats_info);
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num_tlv) as i32)))) { break '__kf_loop_1; }
                status = wmi_unified_extract_roam_trigger_stats(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))) as *mut wmi_roam_trigger_info), i, num_btm);
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop_ret((((49 as i32)) as u32), ((b"Extract roam trigger stats failed vdev %d at %d iteration\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((i) as i32));
                    status = (((4 as i32)) as u32);
                    break '__lbl_err;
                }
                if ((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).trigger_reason) == ((((10 as i32)) as u32))) {
                    { let __old = num_btm; let __nv = __old.wrapping_add((((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).btm_trig_data).candidate_list_count) as u8)); num_btm = __nv; __nv };
                }
                status = wmi_unified_extract_roam_scan_stats(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), i, num_chan, num_ap);
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop_ret((((49 as i32)) as u32), ((b"Roam scan stats extract failed vdev %d at %d iteration\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((i) as i32));
                    status = (((4 as i32)) as u32);
                    break '__lbl_err;
                }
                { let __old = num_chan; let __nv = __old.wrapping_add(((((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).num_chan) as i32)) as u8)); num_chan = __nv; __nv };
                { let __old = num_ap; let __nv = __old.wrapping_add(((((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).num_ap) as i32)) as u8)); num_ap = __nv; __nv };
                num_frames = ((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).frame_info_count) as u8);
                status = wmi_unified_extract_roam_result_stats(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).result)) as *mut wmi_roam_result)).wrapping_offset((i) as isize))) as *mut wmi_roam_result), i);
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop_ret((((49 as i32)) as u32), ((b"Roam result stats extract failed vdev %d at %d iteration\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((i) as i32));
                    status = (((4 as i32)) as u32);
                    break '__lbl_err;
                }
                if (num_frames) != 0 {
                    status = wmi_unified_extract_roam_extract_frame_info(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).frame_stats)) as *mut roam_frame_stats)).wrapping_offset((i) as isize))) as *mut roam_frame_stats), i, num_frames);
                    if (((0 as u32)) != (status)) {
                        __qdf_trace_noop_ret((((49 as i32)) as u32), ((b"Roam frame stats extract failed vdev %d at %d iteration\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((i) as i32));
                        status = (((4 as i32)) as u32);
                        break '__lbl_err;
                    }
                }
                status = wmi_unified_extract_roam_11kv_stats(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset((i) as isize))) as *mut wmi_neighbor_report_data), i, num_rpt);
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop_ret((((49 as i32)) as u32), ((b"Roam 11kv stats extract fail vdev %d iter %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((i) as i32));
                }
                if ((*((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset((i) as isize))).present {
                    { let __old = num_rpt; let __nv = __old.wrapping_add(((((((*((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset((i) as isize))).num_freq) as i32)) as u8)); num_rpt = __nv; __nv };
                }
                status = wmi_unified_extract_roam_btm_response(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).btm_rsp)) as *mut roam_btm_response_data)).wrapping_offset((i) as isize))) as *mut roam_btm_response_data), i);
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop_ret((((49 as i32)) as u32), ((b"Roam btm rsp stats extract fail vdev %d at %d iteration\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((i) as i32));
                    status = (((4 as i32)) as u32);
                    break '__lbl_err;
                }
                status = wmi_unified_extract_roam_initial_info(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), (((((((&raw mut (*(stats_info)).roam_init_info)) as *mut roam_initial_data)).wrapping_offset((i) as isize))) as *mut roam_initial_data), i);
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop_ret((((49 as i32)) as u32), ((b"Initial roam stats extract fail vdev %d at %d iteration\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((i) as i32));
                    status = (((4 as i32)) as u32);
                    break '__lbl_err;
                }
            }
        }
        if ((!((*(param_buf)).roam_msg_info).is_null()) && (((*(param_buf)).num_roam_msg_info) != 0)) {
            roam_msg_info = ((__qdf_mem_malloc((((((*(param_buf)).num_roam_msg_info) as u64)).wrapping_mul((20u64))), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8), (((3346 as i32)) as u32))) as *mut roam_msg_info);
            if (!(!(roam_msg_info).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_err;
            }
            (*(stats_info)).roam_msg_info = roam_msg_info;
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(param_buf)).num_roam_msg_info))) { break '__kf_loop_2; }
                    status = wmi_unified_extract_roam_msg_info(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), ((((roam_msg_info).wrapping_offset((i) as isize))) as *mut roam_msg_info), i);
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam msg stats extract fail vdev %d\0".as_ptr()) as *const u8), ((b"extract_roam_stats_event_tlv\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                        status = (((4 as i32)) as u32);
                        break '__lbl_err;
                    }
                }
            }
        }
        return (0 as u32);
    } // label: err
    if !(stats_info).is_null() {
        if !(roam_msg_info).is_null() {
            __qdf_mem_free(((roam_msg_info) as *mut core::ffi::c_void));
        }
        __qdf_mem_free(((stats_info) as *mut core::ffi::c_void));
    }
    return status;
    0 as u32
}

// source line 3375
unsafe extern "C" fn extract_auth_offload_event_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut auth_event: *mut auth_offload_event) -> u32 {
    let mut rso_auth_start_ev: *mut wmi_roam_preauth_start_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_preauth_start_event_fixed_param);
    let mut param_buf: *mut WMI_ROAM_PREAUTH_START_EVENTID_param_tlvs = ((event) as *mut WMI_ROAM_PREAUTH_START_EVENTID_param_tlvs);
    rso_auth_start_ev = (*(param_buf)).fixed_param;
    if (!(!(rso_auth_start_ev).is_null())) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"received null event data from target\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(rso_auth_start_ev)).vdev_id) > ((((6 as i32)) as u32))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"received invalid vdev_id %d\0".as_ptr()) as *const u8), (*(rso_auth_start_ev)).vdev_id);
        return (((4 as i32)) as u32);
    }
    (*(auth_event)).vdev_id = (((*(rso_auth_start_ev)).vdev_id) as u8);
    (*(auth_event)).akm = (*(rso_auth_start_ev)).akm_suite_type;
    {
        (*((((&raw mut ((*(auth_event)).ap_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(rso_auth_start_ev)).candidate_ap_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ap_bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(rso_auth_start_ev)).candidate_ap_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ap_bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(rso_auth_start_ev)).candidate_ap_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ap_bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(rso_auth_start_ev)).candidate_ap_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ap_bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(rso_auth_start_ev)).candidate_ap_bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ap_bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(rso_auth_start_ev)).candidate_ap_bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    {
        (*((((&raw mut ((*(auth_event)).ta).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(rso_auth_start_ev)).transmit_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ta).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(rso_auth_start_ev)).transmit_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ta).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(rso_auth_start_ev)).transmit_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ta).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(rso_auth_start_ev)).transmit_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ta).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(rso_auth_start_ev)).transmit_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(auth_event)).ta).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(rso_auth_start_ev)).transmit_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    if (((((((qdf_is_macaddr_zero((((((&raw mut (*(auth_event)).ap_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_broadcast((((((&raw mut (*(auth_event)).ap_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0))) || ((((qdf_is_macaddr_group((((&raw mut (*(auth_event)).ap_bssid)) as *mut qdf_mac_addr))) as i32)) != 0)) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Invalid bssid\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Received Roam auth offload event for bss:%pM ta:%pM vdev_id: %d akm: %d\0".as_ptr()) as *const u8), (((&raw mut ((*(auth_event)).ap_bssid).bytes)) as *mut u8), (((&raw mut ((*(auth_event)).ta).bytes)) as *mut u8), (((*(auth_event)).vdev_id) as i32), (*(auth_event)).akm);
    return (0 as u32);
}

// source line 3427
unsafe extern "C" fn extract_roam_pmkid_request_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut len: u32, mut list: *mut *mut roam_pmkid_req_event) -> u32 {
    let mut param_buf: *mut WMI_ROAM_PMKID_REQUEST_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_PMKID_REQUEST_EVENTID_param_tlvs);
    let mut roam_pmkid_req_ev: *mut wmi_roam_pmkid_request_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_pmkid_request_event_fixed_param);
    let mut src_list: *mut wmi_roam_pmkid_request_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_pmkid_request_tlv_param);
    let mut roam_bsslist: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut num_entries: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut dst_list: *mut roam_pmkid_req_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_pmkid_req_event);
    if (((!(!(evt_buf).is_null()))) || ((!((len) != 0)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null event from target\0".as_ptr()) as *const u8), ((b"extract_roam_pmkid_request_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    param_buf = ((evt_buf) as *mut WMI_ROAM_PMKID_REQUEST_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null buf from target\0".as_ptr()) as *const u8), ((b"extract_roam_pmkid_request_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    roam_pmkid_req_ev = (*(param_buf)).fixed_param;
    if (!(!(roam_pmkid_req_ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null event data from target\0".as_ptr()) as *const u8), ((b"extract_roam_pmkid_request_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(roam_pmkid_req_ev)).vdev_id) >= ((((6 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"extract_roam_pmkid_request_tlv\0".as_ptr()) as *const u8), (*(roam_pmkid_req_ev)).vdev_id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    num_entries = (*(param_buf)).num_pmkid_request;
    if ((num_entries) > ((((10 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num bssid entries:%d exceeds maximum value\0".as_ptr()) as *const u8), ((b"extract_roam_pmkid_request_tlv\0".as_ptr()) as *const u8), num_entries);
        return (((4 as i32)) as u32);
    }
    src_list = (*(param_buf)).pmkid_request;
    if ((((len) as u64)) < ((((8u64)).wrapping_add(((((num_entries) as u64)).wrapping_mul((12u64))))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length: %d\0".as_ptr()) as *const u8), ((b"extract_roam_pmkid_request_tlv\0".as_ptr()) as *const u8), len);
        return (((4 as i32)) as u32);
    }
    dst_list = ((__qdf_mem_malloc((((24u64)).wrapping_add((((6u64)).wrapping_mul(((num_entries) as u64))))), ((b"extract_roam_pmkid_request_tlv\0".as_ptr()) as *const u8), (((3475 as i32)) as u32))) as *mut roam_pmkid_req_event);
    if (!(!(dst_list).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(dst_list)).vdev_id = (((*(roam_pmkid_req_ev)).vdev_id) as u8);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_entries))) { break '__kf_loop_1; }
            roam_bsslist = (((((((&raw mut (*(dst_list)).ap_bssid)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr);
            {
                (*((((&raw mut (*(roam_bsslist)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (*(roam_bsslist)).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (*(roam_bsslist)).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (*(roam_bsslist)).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (*(roam_bsslist)).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (*(roam_bsslist)).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(src_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
            if (((((((qdf_is_macaddr_zero(((roam_bsslist) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_broadcast(((roam_bsslist) as *const qdf_mac_addr))) as i32)) != 0))) || ((((qdf_is_macaddr_group(roam_bsslist)) as i32)) != 0)) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bssid\0".as_ptr()) as *const u8), ((b"extract_roam_pmkid_request_tlv\0".as_ptr()) as *const u8));
                __qdf_mem_free(((dst_list) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Received pmkid fallback for bssid: %pM vdev_id:%d\0".as_ptr()) as *const u8), (((&raw mut (*(roam_bsslist)).bytes)) as *mut u8), (*(roam_pmkid_req_ev)).vdev_id);
            { let __old = src_list; let __nv = (__old).wrapping_offset(1); src_list = __nv; __old };
        }
    }
    (*(dst_list)).num_entries = num_entries;
    (*(list)) = dst_list;
    return (0 as u32);
}

// source line 3504
unsafe extern "C" fn extract_roam_candidate_frame_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut data: *mut roam_scan_candidate_frame) -> u32 {
    let mut param_buf: *mut WMI_ROAM_FRAME_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_FRAME_EVENTID_param_tlvs);
    let mut frame_params: *mut wmi_roam_frame_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_frame_event_fixed_param);
    if (((!(!(event).is_null()))) || ((!((len) != 0)))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty roam candidate frame event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    param_buf = ((event) as *mut WMI_ROAM_FRAME_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null buf from target\0".as_ptr()) as *const u8), ((b"extract_roam_candidate_frame_tlv\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    frame_params = (*(param_buf)).fixed_param;
    if (((*(frame_params)).vdev_id) >= ((((6 as i32)) as u32))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Invalid VDEV id %d\0".as_ptr()) as *const u8), (*(frame_params)).vdev_id);
        return (((16 as i32)) as u32);
    }
    if (((*(frame_params)).frame_length) > ((*(param_buf)).num_frame)) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Invalid frame length %d expected : %d\0".as_ptr()) as *const u8), (*(frame_params)).frame_length, (*(param_buf)).num_frame);
        return (((16 as i32)) as u32);
    }
    if (!(!((*(param_buf)).frame).is_null())) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Frame pointer is Null\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(data)).vdev_id = (((*(frame_params)).vdev_id) as u8);
    (*(data)).rssi = (*(frame_params)).rssi;
    (*(data)).frame_length = (*(frame_params)).frame_length;
    (*(data)).frame = (*(param_buf)).frame;
    (*(data)).roam_offload_candidate_frm = ((1 as i32)) != 0;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Frame: vdev %d, rssi: %d, frame_length: %d\0".as_ptr()) as *const u8), (((*(data)).vdev_id) as i32), (*(data)).rssi, (*(data)).frame_length);
    mgmt_txrx_frame_hex_dump((((*(data)).frame) as *mut core::ffi::c_void), (((*(data)).frame_length) as i32), ((0 as i32)) != 0);
    return (0 as u32);
}

// source line 3556
unsafe extern "C" fn extract_peer_oper_mode_event_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut data: *mut peer_oper_mode_event) -> u32 {
    let mut param_buf: *mut WMI_PEER_OPER_MODE_CHANGE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_OPER_MODE_CHANGE_EVENTID_param_tlvs);
    let mut params: *mut wmi_peer_oper_mode_change_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_oper_mode_change_event_fixed_param);
    if (((!(!(event).is_null()))) || ((!((len) != 0)))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty operating mode change event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    param_buf = ((event) as *mut WMI_PEER_OPER_MODE_CHANGE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received null buf from target\0".as_ptr()) as *const u8), ((b"extract_peer_oper_mode_event_tlv\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    params = (*(param_buf)).fixed_param;
    {
        (*((((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(params)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(params)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(params)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(params)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(params)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(params)).peer_mac_address)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(data)).ind_type = (*(params)).ind_type;
    (*(data)).new_rxnss = (*(params)).new_rxnss;
    (*(data)).new_bw = (*(params)).new_bw;
    (*(data)).new_txnss = (*(params)).new_txnss;
    (*(data)).new_disablemu = (*(params)).new_disablemu;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"peer_mac_addr: %pM ind_type: %d new_rxnss: %d new_bw: %d new_txnss: %d new_disablemu: %d\0".as_ptr()) as *const u8), (((&raw mut ((*(data)).peer_mac_address).bytes)) as *mut u8), (*(data)).ind_type, (*(data)).new_rxnss, (*(data)).new_bw, (*(data)).new_txnss, (*(data)).new_disablemu);
    return (0 as u32);
}

// source line 3606
unsafe extern "C" fn convert_roam_vendor_control_param(mut param_id: u32) -> u32 {
    match ((param_id) as i128) {
        1 => '__kf_sw_1: {
            return (1 as u32);
        },
        2 => '__kf_sw_1: {
            return (2 as u32);
        },
        3 => '__kf_sw_1: {
            return (3 as u32);
        },
        4 => '__kf_sw_1: {
            return (4 as u32);
        },
        5 => '__kf_sw_1: {
            return (5 as u32);
        },
        6 => '__kf_sw_1: {
            return (6 as u32);
        },
        7 => '__kf_sw_1: {
            return (7 as u32);
        },
        8 => '__kf_sw_1: {
            return (8 as u32);
        },
        4294967295 => '__kf_sw_1: {
            return (4294967295 as u32);
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Invalid param id\0".as_ptr()) as *const u8));
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 3640
unsafe extern "C" fn convert_wmi_roam_vendor_control_param(mut param_id: u32) -> u32 {
    match ((param_id) as i128) {
        1 => '__kf_sw_1: {
            return (1 as u32);
        },
        2 => '__kf_sw_1: {
            return (2 as u32);
        },
        3 => '__kf_sw_1: {
            return (3 as u32);
        },
        4 => '__kf_sw_1: {
            return (4 as u32);
        },
        5 => '__kf_sw_1: {
            return (5 as u32);
        },
        6 => '__kf_sw_1: {
            return (6 as u32);
        },
        7 => '__kf_sw_1: {
            return (7 as u32);
        },
        8 => '__kf_sw_1: {
            return (8 as u32);
        },
        4294967295 => '__kf_sw_1: {
            return (4294967295 as u32);
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Invalid param id\0".as_ptr()) as *const u8));
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 3669
unsafe extern "C" fn extract_roam_vendor_control_param_event_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut len: u32, mut list: *mut *mut roam_vendor_handoff_params) -> u32 {
    let mut param_buf: *mut WMI_ROAM_GET_VENDOR_CONTROL_PARAM_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_GET_VENDOR_CONTROL_PARAM_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_roam_get_vendor_control_param_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_get_vendor_control_param_event_fixed_param);
    let mut num_entries: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut src_list: *mut wmi_vendor_control_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vendor_control_param);
    let mut dst_list: *mut roam_vendor_handoff_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_vendor_handoff_params);
    let mut param_info: *mut roam_param_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_param_info);
    if (((!(!(event).is_null()))) || ((!((len) != 0)))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty roam vendor control param event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    param_buf = ((event) as *mut WMI_ROAM_GET_VENDOR_CONTROL_PARAM_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null buf from target\0".as_ptr()) as *const u8), ((b"extract_roam_vendor_control_param_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fixed_param = (*(param_buf)).fixed_param;
    if (!(!(fixed_param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null event data from target\0".as_ptr()) as *const u8), ((b"extract_roam_vendor_control_param_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(fixed_param)).vdev_id) >= ((((6 as i32)) as u32))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Invalid VDEV id %d\0".as_ptr()) as *const u8), (*(fixed_param)).vdev_id);
        return (((16 as i32)) as u32);
    }
    num_entries = (*(param_buf)).num_vendor_control_param;
    src_list = (*(param_buf)).vendor_control_param;
    if ((((len) as u64)) < ((((16u64)).wrapping_add(((((num_entries) as u64)).wrapping_mul((12u64))))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length: %d\0".as_ptr()) as *const u8), ((b"extract_roam_vendor_control_param_event_tlv\0".as_ptr()) as *const u8), len);
        return (((16 as i32)) as u32);
    }
    if ((num_entries) > ((((8 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Too many vendor control params: %u (max allowed: %u)\0".as_ptr()) as *const u8), ((b"extract_roam_vendor_control_param_event_tlv\0".as_ptr()) as *const u8), num_entries, (8 as i32));
        return (((16 as i32)) as u32);
    }
    dst_list = ((__qdf_mem_malloc((72u64), ((b"extract_roam_vendor_control_param_event_tlv\0".as_ptr()) as *const u8), (((3718 as i32)) as u32))) as *mut roam_vendor_handoff_params);
    if (!(!(dst_list).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(dst_list)).vdev_id = (*(fixed_param)).vdev_id;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id:%d, num_tlv:%d\0".as_ptr()) as *const u8), (*(dst_list)).vdev_id, num_entries);
    param_info = (((((((&raw mut (*(dst_list)).param_info)) as *mut roam_param_info)).wrapping_offset(((0 as i32)) as isize))) as *mut roam_param_info);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_entries))) { break '__kf_loop_1; }
            (*(param_info)).param_id = convert_wmi_roam_vendor_control_param((*(src_list)).param_id);
            (*(param_info)).param_value = (*(src_list)).param_value;
            __qdf_trace_noop((((49 as i32)) as u32), ((b"param_info->param_id:%d, param_info->param_value:%d\0".as_ptr()) as *const u8), (*(param_info)).param_id, (*(param_info)).param_value);
            { let __old = param_info; let __nv = (__old).wrapping_offset(1); param_info = __nv; __old };
            { let __old = src_list; let __nv = (__old).wrapping_offset(1); src_list = __nv; __old };
        }
    }
    (*(dst_list)).num_entries = num_entries;
    (*(list)) = dst_list;
    return (0 as u32);
}

// source line 3752
unsafe extern "C" fn send_process_roam_vendor_handoff_req_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut param_id: u32) -> u32 {
    let mut cmd: *mut wmi_roam_get_vendor_control_param_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_get_vendor_control_param_cmd_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u16 = (((12u64)) as u16);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_process_roam_vendor_handoff_req_cmd_tlv\0".as_ptr()) as *const u8), (((3763 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_roam_get_vendor_control_param_cmd_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (71303176 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).param_id = convert_roam_vendor_control_param(param_id);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Send GET_VENDOR_CONTROL_PARAM cmd vdev_id:%d, param_id:0x%x\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).param_id);
    wmi_mtrace((((45085 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, ((len) as u32), (((45085 as i32)) as u32), ((b"send_process_roam_vendor_handoff_req_cmd_tlv\0".as_ptr()) as *const u8), (((3780 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send get vendor control param command\0".as_ptr()) as *const u8), ((b"send_process_roam_vendor_handoff_req_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 3797
#[inline(always)]
unsafe extern "C" fn wmi_roam_offload_attach_vendor_handoff_tlv(mut ops: *mut wmi_ops) {
    (*(ops)).extract_roam_vendor_control_param_event = Some(extract_roam_vendor_control_param_event_tlv);
    (*(ops)).send_process_roam_vendor_handoff_req_cmd = Some(send_process_roam_vendor_handoff_req_cmd_tlv);
}

// source line 3813
#[inline(always)]
unsafe extern "C" fn wlan_wmi_cipher_to_crypto(mut cipher: u8) -> u32 {
    match ((((cipher) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (0 as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 3863
unsafe extern "C" fn wmi_fill_keys_from_tlv(mut ml_keys: *mut *mut wmi_roam_ml_key_material_param, mut dst_key: *mut u8, mut dst_key_len: *mut u8, mut count: *mut u8, mut max_num_tlv: u8) {
    let mut rem_key_len: u8 = 0 as u8;
    let mut bytes_filled: u8 = 0 as u8;
    let mut key_len: u8 = 0 as u8;
    let mut total_key_len: u8 = 0 as u8;
    let mut max_key_len: u8 = (((48 as i32)) as u8);
    (*(dst_key_len)) = (((*((*(ml_keys)))).key_len) as u8);
    if (((((*(dst_key_len))) as i32)) > (((max_key_len) as i32))) {
        (*(dst_key_len)) = max_key_len;
    }
    total_key_len = (*(dst_key_len));
    rem_key_len = (*(dst_key_len));
    '__kf_loop_1: while (rem_key_len) != 0 {
        if (!(!((*(ml_keys))).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_keys is NULL. rem_key_len:%d\0".as_ptr()) as *const u8), ((b"wmi_fill_keys_from_tlv\0".as_ptr()) as *const u8), ((rem_key_len) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return;
        }
        if (((((*(count))) as i32)) >= (((max_num_tlv) as i32))) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Read all TLVs count:%d\0".as_ptr()) as *const u8), (((*(count))) as i32));
            return;
        }
        if ((((rem_key_len) as i32)) < ((32 as i32))) {
            key_len = rem_key_len;
        } else {
            key_len = (((32 as i32)) as u8);
        }
        bytes_filled = ((((((total_key_len) as i32)).wrapping_sub(((rem_key_len) as i32)))) as u8);
        qdf_mem_copy((((dst_key).wrapping_offset((((bytes_filled) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*((*(ml_keys)))).key_buff)) as *mut u8)) as *const core::ffi::c_void), ((key_len) as u32));
        { let __lp = (ml_keys) as *mut *mut wmi_roam_ml_key_material_param; let __old = *__lp; let __nv = (__old).wrapping_offset(1); *__lp = __nv; __old };
        { let __lp = (count) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __old = rem_key_len; let __nv = __old.wrapping_sub(((((key_len) as i32)) as u8)); rem_key_len = __nv; __nv };
    }
}

// source line 3906
unsafe extern "C" fn extract_roam_synch_key_event_tlv(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut data_len: u32, mut entries: *mut *mut wlan_crypto_key_entry, mut num_entries: *mut u8, mut mld_addr: *mut qdf_mac_addr) -> u32 {
    let mut param_buf: *mut WMI_ROAM_SYNCH_KEY_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_SYNCH_KEY_EVENTID_param_tlvs);
    let mut ml_keys: *mut wmi_roam_ml_key_material_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_ml_key_material_param);
    let mut key_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut all_keys: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    let mut dst_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut pairwise: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut key_alloc_buf: [*mut wlan_crypto_key; 12] = core::mem::zeroed::<[*mut wlan_crypto_key; 12]>();
    let mut flush_keybuf: bool = false;
    let mut total_num_tlv: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut k: u8 = 0 as u8;
    let mut count: u8 = 0 as u8;
    let mut total_links: u8 = 0 as u8;
    let mut dst_key_count: u8 = 0 as u8;
    let mut igtk_idx: u8 = 0 as u8;
    let mut bigtk_idx: u8 = 0 as u8;
    let mut slot_found: bool = false;
    let mut status: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut key_seed: wlan_crypto_ltf_keyseed_data = core::mem::zeroed::<wlan_crypto_ltf_keyseed_data>();
    let mut key_seed_len: u8 = 0 as u8;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    let mut __ticks__17: u64 = 0 as u64;
    let mut rate_limited__18: bool = false;
    let mut __ticks__20: u64 = 0 as u64;
    let mut rate_limited__21: bool = false;
    let mut __ticks__23: u64 = 0 as u64;
    let mut rate_limited__24: bool = false;
    '__lbl_free_keys: {
        '__lbl_free_entries: {
            param_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_SYNCH_KEY_EVENTID_param_tlvs);
            ml_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_ml_key_material_param);
            flush_keybuf = ((1 as i32)) != 0;
            j = (0 as u8);
            k = (0 as u8);
            count = (0 as u8);
            total_links = (0 as u8);
            dst_key_count = (0 as u8);
            igtk_idx = (0 as u8);
            bigtk_idx = (0 as u8);
            status = (0 as u32);
            param_buf = ((event) as *mut WMI_ROAM_SYNCH_KEY_EVENTID_param_tlvs);
            if (!(!(param_buf).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received null buf from target\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((4 as i32)) as u32);
            }
            total_num_tlv = (((*(param_buf)).num_ml_key_material) as u8);
            ml_keys = (*(param_buf)).ml_key_material;
            if (!(!(ml_keys).is_null())) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received ml keys param is null\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                return (((4 as i32)) as u32);
            }
            (*(entries)) = ((__qdf_mem_malloc((504 as u64), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), (((3938 as i32)) as u32))) as *mut wlan_crypto_key_entry);
            if (!(!((*(entries))).is_null())) {
                return (((2 as i32)) as u32);
            }
            {
                k = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((((k) as i32)) < ((12 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((k) as isize)) = ((__qdf_mem_malloc((432u64), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), (((3947 as i32)) as u32))) as *mut wlan_crypto_key);
                    if (!(!((*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((k) as isize))).is_null())) {
                        status = (((2 as i32)) as u32);
                        break '__lbl_free_entries;
                    }
                }
            }
            key_entry = (*(entries));
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((3 as i32)))) { break '__kf_loop_2; }
                    ((*(key_entry).wrapping_offset((j) as isize))).link_id = (((255 as i32)) as u8);
                }
            }
            '__kf_loop_3: while ((((!(ml_keys).is_null()) && (((((count) as i32)) < (((total_num_tlv) as i32)))))) && (((((dst_key_count) as i32)) < ((12 as i32))))) {
                dst_key = (*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((dst_key_count) as isize));
                __qdf_trace_noop((((49 as i32)) as u32), ((b"link_id:%d key_ix:%d key_cipher:%d key_len:%d key_flags:%d\0".as_ptr()) as *const u8), (*(ml_keys)).link_id, (*(ml_keys)).key_ix, (*(ml_keys)).key_cipher, (*(ml_keys)).key_len, (*(ml_keys)).key_flags);
                if (!(is_valid_keyix((((*(ml_keys)).key_ix) as u16)))) {
                    { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid key index:%d\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), (*(ml_keys)).key_ix);
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                    status = (((4 as i32)) as u32);
                    break '__lbl_free_entries;
                }
                if (((*(ml_keys)).link_id) == ((((15 as i32)) as u32))) {
                    {
                        (*((((&raw mut (*(mld_addr)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (*(mld_addr)).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (*(mld_addr)).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (*(mld_addr)).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (*(mld_addr)).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (*(mld_addr)).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    }
                    if (!(((*(ml_keys)).key_len) != 0)) {
                        { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received key_len as 0 for tlv:%d\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), ((count) as i32));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                        status = (((4 as i32)) as u32);
                        break '__lbl_free_entries;
                    }
                    if ((((*(ml_keys)).key_flags) & ((((8 as i32)) as u32)))) != 0 {
                        key_seed = { let mut __init: wlan_crypto_ltf_keyseed_data = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
                        if (((*(ml_keys)).key_len) > ((((48 as i32)) as u32))) {
                            (*(ml_keys)).key_len = (((48 as i32)) as u32);
                        }
                        wmi_fill_keys_from_tlv((((&raw mut (ml_keys))) as *mut *mut wmi_roam_ml_key_material_param), (((&raw mut (key_seed).key_seed)) as *mut u8), (((&raw mut (key_seed_len))) as *mut u8), (((&raw mut (count))) as *mut u8), total_num_tlv);
                        (key_seed).key_seed_len = ((key_seed_len) as u16);
                        __qdf_trace_noop((((49 as i32)) as u32), ((b"ML_KEY: Got LTF keyseed key for MLD: %pM key_seed_len:%d\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8), (((key_seed).key_seed_len) as i32));
                        {
                            j = (0 as u8);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as i32)) < ((3 as i32)))) { break '__kf_loop_4; }
                                (((*(key_entry).wrapping_offset((j) as isize))).keys).ltf_key_seed = key_seed;
                            }
                        }
                        continue '__kf_loop_3;
                    }
                    (*(dst_key)).valid = ((1 as i32)) != 0;
                    (*(dst_key)).keylen = (((*(ml_keys)).key_len) as u8);
                    (*(dst_key)).flags = (((*(ml_keys)).key_flags) as u16);
                    (*(dst_key)).keyix = (((*(ml_keys)).key_ix) as u16);
                    (*(dst_key)).key_type = (0 as u32);
                    (*(dst_key)).cipher_type = wlan_wmi_cipher_to_crypto((((*(ml_keys)).key_cipher) as u8));
                    (*(dst_key)).keylen = (((*(ml_keys)).key_len) as u8);
                    wmi_fill_keys_from_tlv((((&raw mut (ml_keys))) as *mut *mut wmi_roam_ml_key_material_param), (((&raw mut (*(dst_key)).keyval)) as *mut u8), (((&raw mut (*(dst_key)).keylen)) as *mut u8), (((&raw mut (count))) as *mut u8), total_num_tlv);
                    { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML_KEY: Got Pairwise key for MLD: %pM rem_len:%d\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8), (((*(dst_key)).keylen) as i32));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                    pairwise = dst_key;
                    {
                        j = (0 as u8);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as i32)) < ((3 as i32)))) { break '__kf_loop_5; }
                            dst_key = (*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((dst_key_count) as isize));
                            (*(dst_key)) = (*(pairwise));
                            (*((((&raw mut (((*(key_entry).wrapping_offset((j) as isize))).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(dst_key)).keyix) as isize)) = dst_key;
                            { let __old = dst_key_count; let __nv = (__old).wrapping_add(1); dst_key_count = __nv; __old };
                            if ((((dst_key_count) as i32)) >= ((12 as i32))) {
                                break '__kf_loop_5;
                            }
                        }
                    }
                    continue '__kf_loop_3;
                }
                slot_found = ((0 as i32)) != 0;
                {
                    j = (0 as u8);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((3 as i32)))) { break '__kf_loop_6; }
                        if (((*(ml_keys)).link_id) == ((((255 as i32)) as u32))) {
                            break '__kf_loop_6;
                        }
                        if ((((((((*(key_entry).wrapping_offset((j) as isize))).link_id) as i32)) == ((255 as i32)))) || (((((((*(key_entry).wrapping_offset((j) as isize))).link_id) as u32)) == ((*(ml_keys)).link_id)))) {
                            slot_found = ((1 as i32)) != 0;
                            break '__kf_loop_6;
                        }
                    }
                }
                if (!(slot_found)) {
                    { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not able to find a entry for link:%d j=%d\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), (*(ml_keys)).link_id, ((j) as i32));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
                    break '__kf_loop_3;
                }
                {
                    (*((((&raw mut (*(dst_key)).macaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (*(dst_key)).macaddr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (*(dst_key)).macaddr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (*(dst_key)).macaddr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (*(dst_key)).macaddr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (*(dst_key)).macaddr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ml_keys)).mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                }
                ((*(key_entry).wrapping_offset((j) as isize))).link_id = (((*(ml_keys)).link_id) as u8);
                qdf_copy_macaddr((((((&raw mut (((*(key_entry).wrapping_offset((j) as isize))).mac_addr).raw)) as *mut u8)) as *mut qdf_mac_addr), (((((((&raw mut (*(dst_key)).macaddr)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                all_keys = (((&raw mut ((*(key_entry).wrapping_offset((j) as isize))).keys)) as *mut wlan_crypto_keys);
                (*(dst_key)).valid = ((1 as i32)) != 0;
                (*(dst_key)).keyix = (((*(ml_keys)).key_ix) as u16);
                (*(dst_key)).cipher_type = wlan_wmi_cipher_to_crypto((((*(ml_keys)).key_cipher) as u8));
                qdf_mem_copy((((((&raw mut (*(dst_key)).keyrsc)) as *mut u64)) as *mut core::ffi::c_void), (((((&raw mut (*(ml_keys)).pn)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
                (*(dst_key)).keylen = (((*(ml_keys)).key_len) as u8);
                wmi_fill_keys_from_tlv((((&raw mut (ml_keys))) as *mut *mut wmi_roam_ml_key_material_param), (((&raw mut (*(dst_key)).keyval)) as *mut u8), (((&raw mut (*(dst_key)).keylen)) as *mut u8), (((&raw mut (count))) as *mut u8), total_num_tlv);
                if is_igtk((*(dst_key)).keyix) {
                    (*(dst_key)).key_type = (((1 as i32)) as u32);
                    igtk_idx = (((((((*(dst_key)).keyix) as i32)).wrapping_sub((4 as i32)))) as u8);
                    bigtk_idx = ((((((igtk_idx) as i32)).wrapping_sub((2 as i32)))) as u8);
                    __qdf_trace_noop((((49 as i32)) as u32), ((b"ML_KEY: Slot:%d link_id:%d addr: %pMKey is IGTK key_ix:%d igtk_idx:%d bigtk:%d\0".as_ptr()) as *const u8), ((j) as i32), ((((*(key_entry).wrapping_offset((j) as isize))).link_id) as i32), (((&raw mut (*(dst_key)).macaddr)) as *mut u8), (((*(dst_key)).keyix) as i32), ((igtk_idx) as i32), ((bigtk_idx) as i32));
                    (*((((&raw mut (*(all_keys)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_idx) as isize)) = dst_key;
                    (*(all_keys)).def_igtk_tx_keyid = igtk_idx;
                    bigtk_idx = (0 as u8);
                    igtk_idx = (0 as u8);
                } else {
                    if is_bigtk((*(dst_key)).keyix) {
                        (*(dst_key)).key_type = (((1 as i32)) as u32);
                        igtk_idx = (((((((*(dst_key)).keyix) as i32)).wrapping_sub((4 as i32)))) as u8);
                        bigtk_idx = ((((((igtk_idx) as i32)).wrapping_sub((2 as i32)))) as u8);
                        __qdf_trace_noop((((49 as i32)) as u32), ((b"ML_KEY: Slot:%d link_id:%d addr: %pMKey is BIGTK key_ix:%d igtk_idx:%d bigtk:%d\0".as_ptr()) as *const u8), ((j) as i32), ((((*(key_entry).wrapping_offset((j) as isize))).link_id) as i32), (((&raw mut (*(dst_key)).macaddr)) as *mut u8), (((*(dst_key)).keyix) as i32), ((igtk_idx) as i32), ((bigtk_idx) as i32));
                        (*((((&raw mut (*(all_keys)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_idx) as isize)) = dst_key;
                        (*(all_keys)).def_bigtk_tx_keyid = bigtk_idx;
                        bigtk_idx = (0 as u8);
                        igtk_idx = (0 as u8);
                    } else {
                        if is_gtk((*(dst_key)).keyix) {
                            __qdf_trace_noop((((49 as i32)) as u32), ((b"ML_KEY: Slot:%d link_id:%d addr: %pM Key is GTK key_ix:%d\0".as_ptr()) as *const u8), ((j) as i32), ((((*(key_entry).wrapping_offset((j) as isize))).link_id) as i32), (((&raw mut (*(dst_key)).macaddr)) as *mut u8), (((*(dst_key)).keyix) as i32));
                            (*(dst_key)).key_type = (((1 as i32)) as u32);
                            (*((((&raw mut (*(all_keys)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(dst_key)).keyix) as isize)) = dst_key;
                        } else {
                            __qdf_trace_noop((((49 as i32)) as u32), ((b"Key is Pairwise. Shouldn't reach here\0".as_ptr()) as *const u8));
                            (*(dst_key)).key_type = (0 as u32);
                            (*((((&raw mut (*(all_keys)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(dst_key)).keyix) as isize)) = dst_key;
                        }
                    }
                }
                { let __old = dst_key_count; let __nv = (__old).wrapping_add(1); dst_key_count = __nv; __old };
            }
            {
                j = (0 as u8);
                let mut __kf_first_7: bool = true;
                '__kf_loop_7: loop {
                    if __kf_first_7 { __kf_first_7 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((3 as i32)))) { break '__kf_loop_7; }
                    if ((((((*(key_entry).wrapping_offset((j) as isize))).link_id) as i32)) != ((255 as i32))) {
                        { let __old = total_links; let __nv = (__old).wrapping_add(1); total_links = __nv; __old };
                    } else {
                        { static mut __last_ticks__16: u64 = 0 as u64;
let mut __ticks__17: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__18: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__16).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__17))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Free keys for invalid entry at index:%d\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), ((j) as i32));
    __last_ticks__16 = __ticks__17;
    rate_limited__18 = ((0 as i32)) != 0;
}
rate_limited__18 };
                        wlan_crypto_free_key((((&raw mut ((*(key_entry).wrapping_offset((j) as isize))).keys)) as *mut wlan_crypto_keys));
                        (*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
                    }
                }
            }
            (*(num_entries)) = total_links;
            if (!(((*(num_entries))) != 0)) {
                break '__lbl_free_entries;
            }
            flush_keybuf = ((0 as i32)) != 0;
            { static mut __last_ticks__19: u64 = 0 as u64;
let mut __ticks__20: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__21: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__19).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__20))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML_KEYS: total_entries filled:%d total_num_tlv:%d dst_key_count:%d\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), (((*(num_entries))) as i32), ((total_num_tlv) as i32), ((dst_key_count) as i32));
    __last_ticks__19 = __ticks__20;
    rate_limited__21 = ((0 as i32)) != 0;
}
rate_limited__21 };
            break '__lbl_free_keys;
        } // label: free_entries
        qdf_mem_zero((((*(entries))) as *mut core::ffi::c_void), (((504 as u64)) as u32));
        __qdf_mem_free((((*(entries))) as *mut core::ffi::c_void));
        (*(entries)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    } // label: free_keys
    {
        k = (0 as u8);
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((((k) as i32)) < ((12 as i32)))) { break '__kf_loop_8; }
            if (!(!((*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((k) as isize))).is_null())) {
                continue '__kf_loop_8;
            }
            { static mut __last_ticks__22: u64 = 0 as u64;
let mut __ticks__23: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__24: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__22).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__23))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: flush keybuf :%d, key is valid %d\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), ((flush_keybuf) as i32), (((*((*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((k) as isize)))).valid) as i32));
    __last_ticks__22 = __ticks__23;
    rate_limited__24 = ((0 as i32)) != 0;
}
rate_limited__24 };
            if (((!(flush_keybuf))) && (((((*((*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((k) as isize)))).valid) as i32)) != 0)) {
                continue '__kf_loop_8;
            }
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Free key allocated at idx:%d\0".as_ptr()) as *const u8), ((b"extract_roam_synch_key_event_tlv\0".as_ptr()) as *const u8), ((k) as i32));
            qdf_mem_zero((((*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((k) as isize))) as *mut core::ffi::c_void), (((432u64)) as u32));
            __qdf_mem_free((((*((((&raw mut (key_alloc_buf))) as *mut *mut wlan_crypto_key)).wrapping_offset((k) as isize))) as *mut core::ffi::c_void));
        }
    }
    return status;
    0 as u32
}

// source line 4237
unsafe extern "C" fn wmi_convert_mlo_to_reg_band(mut wmi_band: u32) -> u32 {
    match ((wmi_band) as i128) {
        1 => '__kf_sw_1: {
            return (0 as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
    }
    return (((3 as i32)) as u32);
}

// source line 4256
unsafe extern "C" fn extract_roam_ml_info_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut dst: *mut roam_mlo_link_info, mut timestamp: u64, mut id: u8) -> u32 {
    let mut param_buf: *mut WMI_ROAM_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    let mut src_link_info: *mut wmi_mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_info);
    let mut parsed_tlv_count: u8 = (0 as u8);
    let mut wmi_band: u32 = 0 as u32;
    param_buf = ((evt_buf) as *mut WMI_ROAM_STATS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (((!(!((*(param_buf)).mlo_link_info).is_null()))) || ((!(((*(param_buf)).num_mlo_link_info) != 0)))) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Empty roam ml info param buf :%d\0".as_ptr()) as *const u8), (*(param_buf)).num_mlo_link_info);
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((dst) as *mut core::ffi::c_void), (((80u64)) as u32));
    src_link_info = (*(param_buf)).mlo_link_info;
    '__kf_loop_1: while !(src_link_info).is_null() {
        if ((((parsed_tlv_count) as u32)) >= ((*(param_buf)).num_mlo_link_info)) {
            break '__kf_loop_1;
        }
        if (((((*(src_link_info)).link_info) & ((63 as u32)))) != (((id) as u32))) {
            { let __old = src_link_info; let __nv = (__old).wrapping_offset(1); src_link_info = __nv; __old };
            { let __old = parsed_tlv_count; let __nv = (__old).wrapping_add(1); parsed_tlv_count = __nv; __old };
            continue '__kf_loop_1;
        }
        (*(dst)).present = ((1 as i32)) != 0;
        ((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).link_id = (((((((*(src_link_info)).link_info) >> (((10 as i32)) as u32))) & ((15 as u32)))) as u8);
        wmi_band = (((((*(src_link_info)).link_info) >> (((7 as i32)) as u32))) & ((7 as u32)));
        ((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).link_band = wmi_convert_mlo_to_reg_band(wmi_band);
        ((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).link_accepted = ((if ((((((*(src_link_info)).link_info) >> (((6 as i32)) as u32))) & ((1 as u32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
        {
            (*((((&raw mut (((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).link_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(src_link_info)).link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).link_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(src_link_info)).link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).link_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(src_link_info)).link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).link_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(src_link_info)).link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).link_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(src_link_info)).link_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).link_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(src_link_info)).link_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        }
        ((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).freq = (((((*(src_link_info)).link_info) >> (((14 as i32)) as u32))) & ((65535 as u32)));
        ((*((((&raw mut (*(dst)).ml_info)) as *mut roam_ml_info)).wrapping_offset(((*(dst)).num_links) as isize))).timestamp = timestamp;
        { let __lp = ((&raw mut (*(dst)).num_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __old = src_link_info; let __nv = (__old).wrapping_offset(1); src_link_info = __nv; __old };
        { let __old = parsed_tlv_count; let __nv = (__old).wrapping_add(1); parsed_tlv_count = __nv; __old };
    }
    return (0 as u32);
}

// source line 4332
unsafe extern "C" fn wmi_roam_offload_attach_mlo_tlv(mut ops: *mut wmi_ops) {
    (*(ops)).extract_roam_synch_key_event = Some(extract_roam_synch_key_event_tlv);
    (*(ops)).extract_roam_ml_info = Some(extract_roam_ml_info_tlv);
}

// source line 4343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_roam_offload_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).extract_roam_btm_response_stats = Some(extract_roam_btm_response_stats_tlv);
    (*(ops)).extract_roam_initial_info = Some(extract_roam_initial_info_tlv);
    (*(ops)).extract_roam_msg_info = Some(extract_roam_msg_info_tlv);
    (*(ops)).extract_roam_frame_info = Some(extract_roam_frame_info_tlv);
    (*(ops)).extract_roam_sync_event = Some(extract_roam_sync_event_tlv);
    (*(ops)).extract_roam_sync_frame_event = Some(extract_roam_sync_frame_event_tlv);
    (*(ops)).extract_roam_event = Some(extract_roam_event_tlv);
    (*(ops)).extract_btm_dl_event = Some(extract_btm_denylist_event);
    (*(ops)).extract_vdev_disconnect_event = Some(extract_vdev_disconnect_event_tlv);
    (*(ops)).extract_roam_scan_chan_list = Some(extract_roam_scan_chan_list_tlv);
    (*(ops)).extract_roam_stats_event = Some(extract_roam_stats_event_tlv);
    (*(ops)).extract_auth_offload_event = Some(extract_auth_offload_event_tlv);
    (*(ops)).extract_roam_pmkid_request = Some(extract_roam_pmkid_request_tlv);
    (*(ops)).send_set_ric_req_cmd = Some(send_set_ric_req_cmd_tlv);
    (*(ops)).send_process_roam_synch_complete_cmd = Some(send_process_roam_synch_complete_cmd_tlv);
    (*(ops)).send_roam_invoke_cmd = Some(send_roam_invoke_cmd_tlv);
    (*(ops)).send_vdev_set_pcl_cmd = Some(send_vdev_set_pcl_cmd_tlv);
    (*(ops)).send_set_roam_trigger_cmd = Some(send_set_roam_trigger_cmd_tlv);
    (*(ops)).extract_roam_candidate_frame = Some(extract_roam_candidate_frame_tlv);
    (*(ops)).extract_peer_oper_mode_event = Some(extract_peer_oper_mode_event_tlv);
    wmi_roam_offload_attach_vendor_handoff_tlv(ops);
    wmi_roam_offload_attach_mlo_tlv(ops);
}

// source line 4425
unsafe extern "C" fn wmi_fill_roam_offload_11r_params(mut akm: u32, mut roam_offload_11r: *mut wmi_roam_11r_offload_tlv_param, mut roam_req: *mut wlan_roam_scan_offload_params) {
    let mut src_11r_params: *mut wlan_rso_11r_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_rso_11r_params);
    let mut psk_msk: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u8 = 0 as u8;
    src_11r_params = (((&raw mut (*(roam_req)).rso_11r_info)) as *mut wlan_rso_11r_params);
    if ((((((akm) == ((((25 as i32)) as u32)))) || (((akm) == ((((26 as i32)) as u32)))))) && ((((((*(roam_req)).fils_roam_config).fils_ft_len) as i32)) != 0)) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"Update the FILS FT key to Firmware\0".as_ptr()) as *const u8));
        psk_msk = (((&raw mut ((*(roam_req)).fils_roam_config).fils_ft)) as *mut u8);
        len = ((*(roam_req)).fils_roam_config).fils_ft_len;
    } else {
        psk_msk = (((&raw mut (*(src_11r_params)).psk_pmk)) as *mut u8);
        len = (*(src_11r_params)).pmk_len;
    }
    (*(roam_offload_11r)).psk_msk_len = (((if ((((len) as i32)) > ((32 as i32))) { (32 as i32) } else { ((len) as i32) })) as u32);
    qdf_mem_copy((((((&raw mut (*(roam_offload_11r)).psk_msk)) as *mut u32)) as *mut core::ffi::c_void), ((psk_msk) as *const core::ffi::c_void), (*(roam_offload_11r)).psk_msk_len);
    (*(roam_offload_11r)).psk_msk_ext_len = (0 as u32);
    if ((((len) as i32)) > ((32 as i32))) {
        (*(roam_offload_11r)).psk_msk_ext_len = ((((len) as u32)).wrapping_sub((*(roam_offload_11r)).psk_msk_len));
        qdf_mem_copy((((((&raw mut (*(roam_offload_11r)).psk_msk_ext)) as *mut u32)) as *mut core::ffi::c_void), ((((((psk_msk).wrapping_offset(((*(roam_offload_11r)).psk_msk_len) as isize))) as *mut u8)) as *const core::ffi::c_void), (*(roam_offload_11r)).psk_msk_ext_len);
    }
}

// source line 4474
unsafe extern "C" fn wmi_is_ft_akm(mut akm: i32, mut roam_req: *mut wlan_roam_scan_offload_params) -> bool {
    match ((akm) as i128) {
        13 | 14 | 23 | 24 | 25 | 26 | 32 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        1 => '__kf_sw_1: {
            if ((((((((*(roam_req)).rso_11r_info).mdid).mdie_present) as i32)) != 0) && ((((((*(roam_req)).rso_11r_info).is_11r_assoc) as i32)) != 0)) {
                return ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 4505
unsafe extern "C" fn wmi_get_rso_buf_len(mut roam_req: *mut wlan_roam_scan_offload_params) -> u32 {
    let mut assoc_ies: *mut wmi_tlv_buf_len_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tlv_buf_len_param);
    let mut buf_len: u32 = 0 as u32;
    let mut fils_tlv_len: u32 = (0 as u32);
    let mut akm: i32 = (*(roam_req)).akm;
    buf_len = (((8 as u64)) as u32);
    if ((((((*(roam_req)).is_rso_stop) as i32)) != 0) || ((!((*(roam_req)).roam_offload_enabled)))) {
        { let __old = buf_len; let __nv = __old.wrapping_add((((16 as u64)) as u32)); buf_len = __nv; __nv };
        if (!(((*(roam_req)).is_rso_stop) != 0)) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev[%d]: %s roam offload: %d\0".as_ptr()) as *const u8), (*(roam_req)).vdev_id, (if ((((*(roam_req)).is_rso_stop) as i32)) != 0 { ((b"RSO stop cmd.\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (((*(roam_req)).roam_offload_enabled) as i32));
        }
        return buf_len;
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"wmi akm = %d\0".as_ptr()) as *const u8), akm);
    { let __old = buf_len; let __nv = __old.wrapping_add((((96u64)) as u32)); buf_len = __nv; __nv };
    { let __old = buf_len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); buf_len = __nv; __nv };
    if ((((((((akm) != ((1 as i32)))) || ((((((*(roam_req)).rso_ese_info).is_ese_assoc) as i32)) != 0))) || ((((wmi_is_ft_akm(akm, roam_req)) as i32)) != 0))) && (((akm) != ((0 as i32))))) {
        if ((*(roam_req)).rso_ese_info).is_ese_assoc {
            { let __old = buf_len; let __nv = __old.wrapping_add((((52u64)) as u32)); buf_len = __nv; __nv };
        } else {
            if wmi_is_ft_akm(akm, roam_req) {
                { let __old = buf_len; let __nv = __old.wrapping_add((((148u64)) as u32)); buf_len = __nv; __nv };
            } else {
                { let __old = buf_len; let __nv = __old.wrapping_add((((80u64)) as u32)); buf_len = __nv; __nv };
            }
        }
    }
    { let __old = buf_len; let __nv = __old.wrapping_add((((((16 as u64)).wrapping_add({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(roam_req)).assoc_ie_length) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }))) as u32)); buf_len = __nv; __nv };
    { let __old = buf_len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); buf_len = __nv; __nv };
    if (*(roam_req)).add_fils_tlv {
        fils_tlv_len = (((428u64)) as u32);
        { let __old = buf_len; let __nv = __old.wrapping_add(fils_tlv_len); buf_len = __nv; __nv };
    }
    if ((*(roam_req)).rso_11i_info).is_sae_same_pmk {
        { let __old = buf_len; let __nv = __old.wrapping_add((((12 as u64)) as u32)); buf_len = __nv; __nv };
    }
    { let __lp = ((&raw mut ((*(roam_req)).rso_mode_info).roam_scan_mode)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    return buf_len;
}

// source line 4577
unsafe extern "C" fn wmi_add_fils_tlv(mut wmi_handle: *mut wmi_unified, mut roam_req: *mut wlan_roam_scan_offload_params, mut buf_ptr: *mut u8, mut fils_tlv_len: u32) -> *mut u8 {
    let mut fils_tlv: *mut wmi_roam_fils_offload_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_fils_offload_tlv_param);
    let mut erp_info: *mut wmi_erp_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_erp_info);
    let mut roam_fils_params: *mut wlan_roam_fils_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_fils_params);
    if (!((*(roam_req)).add_fils_tlv)) {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        return buf_ptr;
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1180076 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    fils_tlv = ((buf_ptr) as *mut wmi_roam_fils_offload_tlv_param);
    (*((((&raw mut (*(fils_tlv)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (43778472 as u32);
    roam_fils_params = (((&raw mut (*(roam_req)).fils_roam_config)) as *mut wlan_roam_fils_params);
    erp_info = (((&raw mut (*(fils_tlv)).vdev_erp_info)) as *mut wmi_erp_info);
    (*(erp_info)).username_length = (*(roam_fils_params)).username_length;
    qdf_mem_copy((((((&raw mut (*(erp_info)).username)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_fils_params)).username)) as *mut u8)) as *const core::ffi::c_void), (*(erp_info)).username_length);
    (*(erp_info)).next_erp_seq_num = (*(roam_fils_params)).next_erp_seq_num;
    (*(erp_info)).rRk_length = (*(roam_fils_params)).rrk_length;
    qdf_mem_copy((((((&raw mut (*(erp_info)).rRk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_fils_params)).rrk)) as *mut u8)) as *const core::ffi::c_void), (*(erp_info)).rRk_length);
    (*(erp_info)).rIk_length = (*(roam_fils_params)).rik_length;
    qdf_mem_copy((((((&raw mut (*(erp_info)).rIk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_fils_params)).rik)) as *mut u8)) as *const core::ffi::c_void), (*(erp_info)).rIk_length);
    (*(erp_info)).realm_len = (*(roam_fils_params)).realm_len;
    qdf_mem_copy((((((&raw mut (*(erp_info)).realm)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_fils_params)).realm)) as *mut u8)) as *const core::ffi::c_void), (*(erp_info)).realm_len);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((428u64)) as isize); buf_ptr = __nv; __nv };
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: ERP: usrname_len:%d next_erp_seq_num:%d rRk_len:%d rIk_len:%d realm_len:%d\0".as_ptr()) as *const u8), (*(erp_info)).username_length, (*(erp_info)).next_erp_seq_num, (*(erp_info)).rRk_length, (*(erp_info)).rIk_length, (*(erp_info)).realm_len);
    return buf_ptr;
}

// source line 4641
#[inline(always)]
unsafe extern "C" fn wmi_fill_sae_single_pmk_param(mut src_11i: *mut wlan_rso_11i_params, mut roam_offload_11i: *mut wmi_roam_11i_offload_tlv_param) {
    if (*(src_11i)).is_sae_same_pmk {
        { let __lp = ((&raw mut (*(roam_offload_11i)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 4649
unsafe extern "C" fn wmi_fill_sae_single_pmk_tlv(mut roam_req: *mut wlan_roam_scan_offload_params, mut buf_ptr: *mut u8) -> *mut u8 {
    let mut sae_offload_param: *mut wmi_roam_sae_offload_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_sae_offload_tlv_param);
    if (!(((*(roam_req)).rso_11i_info).is_sae_same_pmk)) {
        return buf_ptr;
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179656 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    sae_offload_param = ((buf_ptr) as *mut wmi_roam_sae_offload_tlv_param);
    (*((((&raw mut (*(sae_offload_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (62914564 as u32);
    (*(sae_offload_param)).spmk_timeout = ((*(roam_req)).sae_offload_params).spmk_timeout;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"spmk_timeout:%d seconds\0".as_ptr()) as *const u8), (*(sae_offload_param)).spmk_timeout);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
    return buf_ptr;
}

// source line 4690
unsafe extern "C" fn wmi_fill_rso_tlvs(mut wmi_handle: *mut wmi_unified, mut buf: *mut u8, mut roam_req: *mut wlan_roam_scan_offload_params) -> u32 {
    let mut roam_offload_params: *mut wmi_roam_offload_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_offload_tlv_param);
    let mut roam_offload_11i: *mut wmi_roam_11i_offload_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_11i_offload_tlv_param);
    let mut roam_offload_11r: *mut wmi_roam_11r_offload_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_11r_offload_tlv_param);
    let mut roam_offload_ese: *mut wmi_roam_ese_offload_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_ese_offload_tlv_param);
    let mut assoc_ies: *mut wmi_tlv_buf_len_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tlv_buf_len_param);
    let mut fils_tlv_len: u32 = (0 as u32);
    let mut akm: i32 = (*(roam_req)).akm;
    let mut src_lfr3_params: *mut wlan_rso_lfr3_params = (((&raw mut (*(roam_req)).rso_lfr3_params)) as *mut wlan_rso_lfr3_params);
    let mut src_lfr3_caps: *mut wlan_rso_lfr3_caps = (((&raw mut (*(roam_req)).rso_lfr3_caps)) as *mut wlan_rso_lfr3_caps);
    let mut src_11i_info: *mut wlan_rso_11i_params = (((&raw mut (*(roam_req)).rso_11i_info)) as *mut wlan_rso_11i_params);
    let mut src_ese_info: *mut wlan_rso_ese_params = (((&raw mut (*(roam_req)).rso_ese_info)) as *mut wlan_rso_ese_params);
    let mut src_11r_info: *mut wlan_rso_11r_params = (((&raw mut (*(roam_req)).rso_11r_info)) as *mut wlan_rso_11r_params);
    if ((((((*(roam_req)).is_rso_stop) as i32)) != 0) || ((!((*(roam_req)).roam_offload_enabled)))) {
        (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
        { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
        (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
        { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
        (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
        { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
        (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
        { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
        (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
        { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
        (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1114112 as u32);
        return (0 as u32);
    }
    (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179744 as u64)) as u32);
    { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
    roam_offload_params = ((buf) as *mut wmi_roam_offload_tlv_param);
    (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (21495900 as u32);
    (*(roam_offload_params)).prefer_5g = (((*(src_lfr3_params)).prefer_5ghz) as u32);
    (*(roam_offload_params)).rssi_cat_gap = (((*(src_lfr3_params)).roam_rssi_cat_gap) as u32);
    (*(roam_offload_params)).select_5g_margin = (((*(src_lfr3_params)).select_5ghz_margin) as u32);
    (*(roam_offload_params)).handoff_delay_for_rx = (*(src_lfr3_params)).ho_delay_for_rx;
    (*(roam_offload_params)).max_mlme_sw_retries = (*(src_lfr3_params)).roam_retry_count;
    (*(roam_offload_params)).no_ack_timeout = (*(src_lfr3_params)).roam_preauth_no_ack_timeout;
    (*(roam_offload_params)).reassoc_failure_timeout = (*(src_lfr3_params)).reassoc_failure_timeout;
    (*(roam_offload_params)).roam_candidate_validity_time = (*(src_lfr3_params)).rct_validity_timer;
    (*(roam_offload_params)).roam_to_current_bss_disable = (((*(src_lfr3_params)).disable_self_roam) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: prefer_5g:%d rssi_cat_gap:%d select_5g_margin:%d ho_delay:%d max_sw_retry:%d no_ack_timeout:%d\0".as_ptr()) as *const u8), (*(roam_offload_params)).prefer_5g, (*(roam_offload_params)).rssi_cat_gap, (*(roam_offload_params)).select_5g_margin, (*(roam_offload_params)).handoff_delay_for_rx, (*(roam_offload_params)).max_mlme_sw_retries, (*(roam_offload_params)).no_ack_timeout);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: reassoc_fail_timeout:%d rct_validity_time:%d disable_self_roam:%d\0".as_ptr()) as *const u8), (*(roam_offload_params)).reassoc_failure_timeout, (*(roam_offload_params)).roam_candidate_validity_time, (*(roam_offload_params)).roam_to_current_bss_disable);
    (*(roam_offload_params)).capability = (*(src_lfr3_caps)).capability;
    (*(roam_offload_params)).ht_caps_info = (*(src_lfr3_caps)).ht_caps_info;
    (*(roam_offload_params)).ampdu_param = (*(src_lfr3_caps)).ampdu_param;
    (*(roam_offload_params)).ht_ext_cap = (*(src_lfr3_caps)).ht_ext_cap;
    (*(roam_offload_params)).ht_txbf = (*(src_lfr3_caps)).ht_txbf;
    (*(roam_offload_params)).asel_cap = (*(src_lfr3_caps)).asel_cap;
    (*(roam_offload_params)).qos_caps = (*(src_lfr3_caps)).qos_caps;
    (*(roam_offload_params)).qos_enabled = (*(src_lfr3_caps)).qos_enabled;
    (*(roam_offload_params)).wmm_caps = (*(src_lfr3_caps)).wmm_caps;
    qdf_mem_copy((((((((&raw mut (*(roam_offload_params)).mcsset)) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(src_lfr3_caps)).mcsset)) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: capability:0x%x ht_caps:0x%x ampdu_param:0%x ht_ext_cap:0x%x ht_txbf:0x%x asel_cap:0x%x qos_caps:0x%x qos_en:%d wmm_caps:0x%x\0".as_ptr()) as *const u8), (*(roam_offload_params)).capability, (*(roam_offload_params)).ht_caps_info, (*(roam_offload_params)).ampdu_param, (*(roam_offload_params)).ht_ext_cap, (*(roam_offload_params)).ht_txbf, (*(roam_offload_params)).asel_cap, (*(roam_offload_params)).qos_caps, (*(roam_offload_params)).qos_enabled, (*(roam_offload_params)).wmm_caps);
    { let __old = buf; let __nv = __old.wrapping_offset(((96u64)) as isize); buf = __nv; __nv };
    if ((((((((akm) != ((1 as i32)))) || ((((((*(roam_req)).rso_ese_info).is_ese_assoc) as i32)) != 0))) || ((((wmi_is_ft_akm(akm, roam_req)) as i32)) != 0))) && (((akm) != ((0 as i32))))) {
        if ((*(roam_req)).rso_ese_info).is_ese_assoc {
            (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
            { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
            (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
            { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
            (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179700 as u64)) as u32);
            { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
            roam_offload_ese = ((buf) as *mut wmi_roam_ese_offload_tlv_param);
            qdf_mem_copy((((((&raw mut (*(roam_offload_ese)).krk)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(src_ese_info)).krk)) as *mut u8)) as *const core::ffi::c_void), (((16u64)) as u32));
            qdf_mem_copy((((((&raw mut (*(roam_offload_ese)).btk)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(src_ese_info)).btk)) as *mut u8)) as *const core::ffi::c_void), (((32u64)) as u32));
            (*((((&raw mut (*(roam_offload_ese)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (21692464 as u32);
            { let __old = buf; let __nv = __old.wrapping_offset(((52u64)) as isize); buf = __nv; __nv };
        } else {
            if wmi_is_ft_akm(akm, roam_req) {
                (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
                { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
                (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179796 as u64)) as u32);
                { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
                roam_offload_11r = ((buf) as *mut wmi_roam_11r_offload_tlv_param);
                (*(roam_offload_11r)).r0kh_id_len = (*(src_11r_info)).r0kh_id_length;
                qdf_mem_copy((((((&raw mut (*(roam_offload_11r)).r0kh_id)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(src_11r_info)).r0kh_id)) as *mut u8)) as *const core::ffi::c_void), (*(src_11r_info)).r0kh_id_length);
                wmi_fill_roam_offload_11r_params(((akm) as u32), roam_offload_11r, roam_req);
                (*(roam_offload_11r)).mdie_present = ((((*(src_11r_info)).mdid).mdie_present) as u32);
                (*(roam_offload_11r)).mdid = ((((*(src_11r_info)).mdid).mobility_domain) as u32);
                (*(roam_offload_11r)).adaptive_11r = (((*(src_11r_info)).is_adaptive_11r) as u32);
                (*(roam_offload_11r)).ft_im_for_deauth = (((*(src_11r_info)).enable_ft_im_roaming) as u32);
                (*(roam_offload_11r)).ft_over_ds_enable = (((*(src_11r_info)).enable_ft_over_ds) as u32);
                if ((akm) == ((1 as i32))) {
                    (*(roam_offload_11r)).r0kh_id_len = (0 as u32);
                    (*(roam_offload_11r)).psk_msk_len = (0 as u32);
                }
                (*((((&raw mut (*(roam_offload_11r)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (21627024 as u32);
                { let __old = buf; let __nv = __old.wrapping_offset(((148u64)) as isize); buf = __nv; __nv };
                (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
                { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
                __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev[%d] 11r TLV psk_msk_len = %d psk_msk_ext:%d md:0x%x ft_over_ds_enable:%d\0".as_ptr()) as *const u8), (*(roam_req)).vdev_id, (*(roam_offload_11r)).psk_msk_len, (*(roam_offload_11r)).psk_msk_ext_len, (*(roam_offload_11r)).mdid, (*(roam_offload_11r)).ft_over_ds_enable);
                if ((*(roam_offload_11r)).psk_msk_len) != 0 {
                    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(roam_offload_11r)).psk_msk)) as *mut u32)) as *mut core::ffi::c_void), (2 as i32));
                }
            } else {
                (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179728 as u64)) as u32);
                { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
                roam_offload_11i = ((buf) as *mut wmi_roam_11i_offload_tlv_param);
                if ((((((*(src_11i_info)).roam_key_mgmt_offload_enabled) as i32)) != 0) && (((((*(src_11i_info)).fw_okc) as i32)) != 0)) {
                    { let __lp = ((&raw mut (*(roam_offload_11i)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((&raw mut (*(roam_offload_11i)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
                }
                if ((((((*(src_11i_info)).roam_key_mgmt_offload_enabled) as i32)) != 0) && (((((*(src_11i_info)).fw_pmksa_cache) as i32)) != 0)) {
                    { let __lp = ((&raw mut (*(roam_offload_11i)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((&raw mut (*(roam_offload_11i)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                }
                wmi_fill_sae_single_pmk_param(src_11i_info, roam_offload_11i);
                (*(roam_offload_11i)).pmk_len = (((if (((((*(src_11i_info)).pmk_len) as i32)) > ((32 as i32))) { (32 as i32) } else { (((*(src_11i_info)).pmk_len) as i32) })) as u32);
                qdf_mem_copy((((((&raw mut (*(roam_offload_11i)).pmk)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(src_11i_info)).psk_pmk)) as *mut u8)) as *const core::ffi::c_void), (*(roam_offload_11i)).pmk_len);
                (*(roam_offload_11i)).pmk_ext_len = (0 as u32);
                if (((((*(src_11i_info)).pmk_len) as i32)) > ((32 as i32))) {
                    (*(roam_offload_11i)).pmk_ext_len = (((if (((((((*(src_11i_info)).pmk_len) as i32)).wrapping_sub((32 as i32)))) < ((32 as i32))) { (((((*(src_11i_info)).pmk_len) as i32)).wrapping_sub((32 as i32))) } else { (32 as i32) })) as u32);
                }
                qdf_mem_copy((((((&raw mut (*(roam_offload_11i)).pmk_ext)) as *mut u32)) as *mut core::ffi::c_void), (((((((((&raw mut (*(src_11i_info)).psk_pmk)) as *mut u8)).wrapping_offset(((32 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (*(roam_offload_11i)).pmk_ext_len);
                (*((((&raw mut (*(roam_offload_11i)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (21561420 as u32);
                { let __old = buf; let __nv = __old.wrapping_offset(((80u64)) as isize); buf = __nv; __nv };
                (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
                { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
                (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
                { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
                qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: RSO_CFG: vdev:%d pmk_len = %d pmksa caching:%d OKC:%d sae_same_pmk:%d key_mgmt_offload:%d\0".as_ptr()) as *const u8), ((b"wmi_fill_rso_tlvs\0".as_ptr()) as *const u8), (*(roam_req)).vdev_id, (*(roam_offload_11i)).pmk_len, (((*(src_11i_info)).fw_pmksa_cache) as i32), (((*(src_11i_info)).fw_okc) as i32), (((*(src_11i_info)).is_sae_same_pmk) as i32), (((*(src_11i_info)).roam_key_mgmt_offload_enabled) as i32));
                if ((*(roam_offload_11i)).pmk_len) != 0 {
                    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(roam_offload_11i)).pmk)) as *mut u32)) as *mut core::ffi::c_void), (2 as i32));
                }
                if ((*(roam_offload_11i)).pmk_ext_len) != 0 {
                    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(roam_offload_11i)).pmk_ext)) as *mut u32)) as *mut core::ffi::c_void), (2 as i32));
                }
            }
        }
    } else {
        (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
        { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
        (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
        { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
        (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
        { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
    }
    (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179656 as u64)) as u32);
    { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
    assoc_ies = ((buf) as *mut wmi_tlv_buf_len_param);
    (*((((&raw mut (*(assoc_ies)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (36569092 as u32);
    (*(assoc_ies)).buf_len = (*(roam_req)).assoc_ie_length;
    { let __old = buf; let __nv = __old.wrapping_offset(((8u64)) as isize); buf = __nv; __nv };
    (*(((buf) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1114112 as i32)) as u64)) | ((({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(assoc_ies)).buf_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf = __nv; __nv };
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: akm:%d assoc_ies len:%d\0".as_ptr()) as *const u8), akm, (*(assoc_ies)).buf_len);
    if ((*(assoc_ies)).buf_len) != 0 {
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(roam_req)).assoc_ie)) as *mut u8)) as *const core::ffi::c_void), (*(assoc_ies)).buf_len);
    }
    { let __old = buf; let __nv = __old.wrapping_offset(({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(assoc_ies)).buf_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as isize); buf = __nv; __nv };
    buf = wmi_add_fils_tlv(wmi_handle, roam_req, buf, fils_tlv_len);
    buf = wmi_fill_sae_single_pmk_tlv(roam_req, buf);
    return (0 as u32);
}

// source line 5024
unsafe extern "C" fn wmi_fill_rso_start_scan_tlv(mut rso_req: *mut wlan_roam_scan_offload_params, mut scan_tlv: *mut wmi_start_scan_cmd_fixed_param) -> u32 {
    let mut src_scan_params: *mut wlan_roam_scan_params = (((&raw mut (*(rso_req)).rso_scan_params)) as *mut wlan_roam_scan_params);
    (*(scan_tlv)).scan_ctrl_flags = (((2092 as i32)) as u32);
    if ((*(rso_req)).is_rso_stop) != 0 {
        (*(scan_tlv)).dwell_time_active = (((100 as i32)) as u32);
        (*(scan_tlv)).dwell_time_passive = (((110 as i32)) as u32);
        (*(scan_tlv)).min_rest_time = (((50 as i32)) as u32);
        (*(scan_tlv)).max_rest_time = (((500 as i32)) as u32);
        (*(scan_tlv)).repeat_probe_time = (0 as u32);
        (*(scan_tlv)).probe_spacing_time = (0 as u32);
        (*(scan_tlv)).probe_delay = (0 as u32);
        (*(scan_tlv)).max_scan_time = (((30000 as i32)) as u32);
        (*(scan_tlv)).idle_time = (*(src_scan_params)).min_rest_time;
        (*(scan_tlv)).burst_duration = (0 as u32);
        return (0 as u32);
    }
    (*(scan_tlv)).dwell_time_active = (*(src_scan_params)).dwell_time_active;
    (*(scan_tlv)).dwell_time_passive = (*(src_scan_params)).dwell_time_passive;
    (*(scan_tlv)).min_dwell_time_6ghz = (*(src_scan_params)).min_dwell_time_6ghz;
    (*(scan_tlv)).burst_duration = (*(src_scan_params)).burst_duration;
    (*(scan_tlv)).min_rest_time = (*(src_scan_params)).min_rest_time;
    (*(scan_tlv)).max_rest_time = (*(src_scan_params)).max_rest_time;
    (*(scan_tlv)).repeat_probe_time = (*(src_scan_params)).repeat_probe_time;
    (*(scan_tlv)).probe_spacing_time = (*(src_scan_params)).probe_spacing_time;
    (*(scan_tlv)).probe_delay = (*(src_scan_params)).probe_delay;
    (*(scan_tlv)).max_scan_time = (((30000 as i32)) as u32);
    (*(scan_tlv)).idle_time = (*(src_scan_params)).idle_time;
    (*(scan_tlv)).n_probes = (*(src_scan_params)).n_probes;
    { let __lp = ((&raw mut (*(scan_tlv)).scan_ctrl_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(src_scan_params)).scan_ctrl_flags)); *__lp = __nv; __nv };
    (*(scan_tlv)).dwell_time_active_6ghz = (*(src_scan_params)).dwell_time_active_6ghz;
    (*(scan_tlv)).dwell_time_passive_6ghz = (*(src_scan_params)).dwell_time_passive_6ghz;
    {
        { let __lp = ((&raw mut (*(scan_tlv)).scan_ctrl_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(src_scan_params)).rso_adaptive_dwell_mode) << (((21 as i32)) as u32))) & ((((14680064 as i32)) as u32))))); *__lp = __nv; __nv };
    }
    if (*(rso_req)).roaming_scan_policy {
        { let __lp = ((&raw mut (*(scan_tlv)).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(scan_tlv)).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: dwell time: active %d passive %d, burst_duration:%d, active 6g %d passive 6g %d, min_rest_time %d max rest %d repeat probe time %d probe_spacing:%d\0".as_ptr()) as *const u8), (*(scan_tlv)).dwell_time_active, (*(scan_tlv)).dwell_time_passive, (*(scan_tlv)).burst_duration, (*(scan_tlv)).dwell_time_active_6ghz, (*(scan_tlv)).dwell_time_passive_6ghz, (*(scan_tlv)).min_rest_time, (*(scan_tlv)).max_rest_time, (*(scan_tlv)).repeat_probe_time, (*(scan_tlv)).probe_spacing_time);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: ctrl_flags:0x%x probe_delay:%d max_scan_time:%d idle_time:%d n_probes:%d\0".as_ptr()) as *const u8), (*(scan_tlv)).scan_ctrl_flags_ext, (*(scan_tlv)).probe_delay, (*(scan_tlv)).max_scan_time, (*(scan_tlv)).idle_time, (*(scan_tlv)).n_probes);
    return (0 as u32);
}

// source line 5097
unsafe extern "C" fn wmi_set_rso_stop_report_status(mut rso_fp: *mut wmi_roam_scan_mode_fixed_param) {
    { let __lp = ((&raw mut (*(rso_fp)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
}

// source line 5123
unsafe extern "C" fn send_roam_scan_offload_mode_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut rso_req: *mut wlan_roam_scan_offload_params) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut roam_scan_mode_fp: *mut wmi_roam_scan_mode_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_mode_fixed_param);
    let mut scan_cmd_fp: *mut wmi_start_scan_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_start_scan_cmd_fixed_param);
    let mut src_rso_mode_info: *mut wlan_roam_scan_mode_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_scan_mode_params);
    '__lbl_send_roam_scan_mode_cmd: {
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        src_rso_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_scan_mode_params);
        len = (196 as u64);
        { let __old = len; let __nv = __old.wrapping_add(((wmi_get_rso_buf_len(rso_req)) as u64)); len = __nv; __nv };
        if ((((*(rso_req)).rso_mode_info).roam_scan_mode) == ((((4 as i32)) as u32))) {
            len = (24u64);
        }
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_roam_scan_offload_mode_cmd_tlv\0".as_ptr()) as *const u8), (((5147 as i32)) as u32));
        if (!(!(buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        buf_ptr = qdf_nbuf_data(buf);
        src_rso_mode_info = (((&raw mut (*(rso_req)).rso_mode_info)) as *mut wlan_roam_scan_mode_params);
        roam_scan_mode_fp = ((buf_ptr) as *mut wmi_roam_scan_mode_fixed_param);
        (*((((&raw mut (*(roam_scan_mode_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (7274516 as u32);
        (*(roam_scan_mode_fp)).min_delay_roam_trigger_reason_bitmask = (*(src_rso_mode_info)).min_delay_roam_trigger_bitmask;
        (*(roam_scan_mode_fp)).min_delay_btw_scans = (((*(src_rso_mode_info)).min_delay_btw_scans).wrapping_mul((((1000 as i32)) as u32)));
        (*(roam_scan_mode_fp)).roam_scan_mode = (*(src_rso_mode_info)).roam_scan_mode;
        (*(roam_scan_mode_fp)).vdev_id = (*(rso_req)).vdev_id;
        __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev_id:%d roam scan mode:0x%x min_delay_bitmap:0x%x min_delay_btw_scans:%d\0".as_ptr()) as *const u8), (*(rso_req)).vdev_id, (*(roam_scan_mode_fp)).roam_scan_mode, (*(roam_scan_mode_fp)).min_delay_roam_trigger_reason_bitmask, (*(roam_scan_mode_fp)).min_delay_btw_scans);
        if (((*(src_rso_mode_info)).roam_scan_mode) == ((((4 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(roam_scan_mode_fp)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_send_roam_scan_mode_cmd;
        } else {
            wmi_set_rso_stop_report_status(roam_scan_mode_fp);
        }
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((24u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (5046440 as u32);
        scan_cmd_fp = ((buf_ptr) as *mut wmi_start_scan_cmd_fixed_param);
        wmi_fill_rso_start_scan_tlv(rso_req, scan_cmd_fp);
        (*(scan_cmd_fp)).ie_len = (0 as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((172u64)) as isize); buf_ptr = __nv; __nv };
        status = wmi_fill_rso_tlvs(wmi_handle, buf_ptr, rso_req);
        if (((0 as u32)) != (status)) {
            wmi_buf_free(buf);
            return status;
        }
    } // label: send_roam_scan_mode_cmd
    wmi_mtrace((((45057 as i32)) as u32), (((*(rso_req)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45057 as i32)) as u32), ((b"send_roam_scan_offload_mode_cmd_tlv\0".as_ptr()) as *const u8), (((5206 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
    0 as u32
}

// source line 5215
unsafe extern "C" fn send_update_mlo_roam_params(mut score_param: *mut wmi_roam_cnd_scoring_param, mut ap_profile: *mut ap_profile_params) {
    (*(score_param)).eht_weightage_pcnt = ((((*(ap_profile)).param).eht_caps_weightage) as u32);
    (*(score_param)).mlo_weightage_pcnt = ((*(ap_profile)).param).mlo_weightage;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"11be score params weightage: EHT %d MLO 0x%x\0".as_ptr()) as *const u8), (*(score_param)).eht_weightage_pcnt, (*(score_param)).mlo_weightage_pcnt);
}

// source line 5227
unsafe extern "C" fn convert_support_link_band_to_wmi(mut bands: u32) -> u32 {
    let mut target_bands: u32 = (0 as u32);
    if (((((bands) as u64)) & ((1 as u64)))) != 0 {
        { let __old = target_bands; let __nv = (__old | ((((1 as u64)) as u32))); target_bands = __nv; __nv };
    }
    if (((((bands) as u64)) & ((2 as u64)))) != 0 {
        { let __old = target_bands; let __nv = (__old | ((((2 as u64)) as u32))); target_bands = __nv; __nv };
    }
    if (((((bands) as u64)) & ((4 as u64)))) != 0 {
        { let __old = target_bands; let __nv = (__old | ((((4 as u64)) as u32))); target_bands = __nv; __nv };
    }
    return target_bands;
}

// source line 5243
unsafe extern "C" fn cmd_update_max_11be_connection_allowed(mut wmi_handle: *mut wmi_unified, mut cmd: *mut wmi_roam_mlo_config_cmd_fixed_param, mut vdev_id: u8) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    psoc = (*((*(wmi_handle)).soc)).wmi_psoc;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: For vdev:%d object is NULL\0".as_ptr()) as *const u8), ((b"cmd_update_max_11be_connection_allowed\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: For vdev:%d object is NULL\0".as_ptr()) as *const u8), ((b"cmd_update_max_11be_connection_allowed\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
        return;
    }
    (*(cmd)).max_link_combo_count = ((wlan_dlm_get_max_allowed_11be_failure(pdev)) as u32);
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
}

// source line 5289
unsafe extern "C" fn send_roam_mlo_config_tlv(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_mlo_config) -> u32 {
    let mut cmd: *mut wmi_roam_mlo_config_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_mlo_config_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((36u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_roam_mlo_config_tlv\0".as_ptr()) as *const u8), (((5297 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_roam_mlo_config_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (66125856 as u32);
    (*(cmd)).vdev_id = (((*(req)).vdev_id) as u32);
    (*(cmd)).support_link_num = (*(req)).support_link_num;
    (*(cmd)).support_link_band = convert_support_link_band_to_wmi((*(req)).support_link_band);
    cmd_update_max_11be_connection_allowed(wmi_handle, cmd, (*(req)).vdev_id);
    if (!(((*(req)).mlo_5gl_5gh_mlsr) != 0)) {
        { let __lp = ((&raw mut (*(cmd)).disallow_connect_modes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        (*((((&raw mut (*(cmd)).partner_link_addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(req)).partner_link_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(req)).partner_link_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(req)).partner_link_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(req)).partner_link_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).partner_link_addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(req)).partner_link_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(req)).partner_link_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG MLO: vdev_id:%d support_link_num:%d support_link_band:0x%0x disallow_connect_mode %d max 11be con allowed %d link addr:%pM\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).support_link_num, (*(cmd)).support_link_band, (*(cmd)).disallow_connect_modes, (*(cmd)).max_link_combo_count, (((&raw mut ((*(req)).partner_link_addr).bytes)) as *mut u8));
    wmi_mtrace((((45082 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((45082 as i32)) as u32), ((b"send_roam_mlo_config_tlv\0".as_ptr()) as *const u8), (((5327 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_ROAM_MLO_CONFIG_CMDID\0".as_ptr()) as *const u8), ((b"send_roam_mlo_config_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 5336
unsafe extern "C" fn wmi_roam_mlo_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_roam_mlo_config = Some(send_roam_mlo_config_tlv);
}

// source line 5363
unsafe extern "C" fn update_mlo_prefer_percentage(mut psoc: *mut wlan_objmgr_psoc, mut mlo_prefer_percentage: *mut i8) {
    wlan_mlme_get_mlo_prefer_percentage(psoc, mlo_prefer_percentage);
    { let __lp = (mlo_prefer_percentage) as *mut i8; let __old = *__lp; let __nv = __old.wrapping_add((((100 as i32)) as i8)); *__lp = __nv; __nv };
}

// source line 5393
unsafe extern "C" fn send_roam_scan_offload_ap_profile_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut ap_profile: *mut ap_profile_params) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut roam_ap_profile_fp: *mut wmi_roam_ap_profile_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_ap_profile_fixed_param);
    let mut score_param: *mut wmi_roam_cnd_scoring_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_cnd_scoring_param);
    let mut profile: *mut wmi_ap_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ap_profile);
    let mut score_delta_param: *mut wmi_roam_score_delta_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_score_delta_param);
    let mut min_rssi_param: *mut wmi_roam_cnd_min_rssi_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_cnd_min_rssi_param);
    let mut owe_ap_profile: *mut wmi_owe_ap_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_owe_ap_profile);
    let mut trig_reason: u32 = 0 as u32;
    let mut authmode_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut mlo_prefer_percentage: i8 = (0 as i8);
    let mut ssid: *mut wmi_ssid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ssid);
    let mut i: i32 = 0 as i32;
    len = (88 as u64);
    { let __old = len; let __nv = __old.wrapping_add((216 as u64)); len = __nv; __nv };
    if (!(wmi_service_enabled(wmi_handle, (((210 as i32)) as u32)))) {
        { let __old = len; let __nv = __old.wrapping_add((4 as u64)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((240 as u64)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((4 as u64)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((36 as u64)); len = __nv; __nv };
    } else {
        { let __old = len; let __nv = __old.wrapping_add((8 as u64)); len = __nv; __nv };
    }
    if ((*(ap_profile)).owe_ap_profile).is_owe_transition_conn {
        { let __old = len; let __nv = __old.wrapping_add((4 as u64)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add((40u64)); len = __nv; __nv };
    } else {
        { let __old = len; let __nv = __old.wrapping_add((4 as u64)); len = __nv; __nv };
    }
    if (((*(ap_profile)).profile).num_allowed_authmode) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((4 as u64)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((((((*(ap_profile)).profile).num_allowed_authmode) as u64)).wrapping_mul((4u64)))); len = __nv; __nv };
    } else {
        { let __old = len; let __nv = __old.wrapping_add((4 as u64)); len = __nv; __nv };
    }
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_roam_scan_offload_ap_profile_cmd_tlv\0".as_ptr()) as *const u8), (((5440 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    roam_ap_profile_fp = ((buf_ptr) as *mut wmi_roam_ap_profile_fixed_param);
    (*((((&raw mut (*(roam_ap_profile_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (11403272 as u32);
    (*(roam_ap_profile_fp)).vdev_id = (((*(ap_profile)).vdev_id) as u32);
    (*(roam_ap_profile_fp)).id = (0 as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
    profile = ((buf_ptr) as *mut wmi_ap_profile);
    (*((((&raw mut (*(profile)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (11468872 as u32);
    (*(profile)).flags = ((*(ap_profile)).profile).flags;
    (*(profile)).rssi_threshold = ((*(ap_profile)).profile).rssi_threshold;
    (*(profile)).bg_rssi_threshold = ((((*(ap_profile)).profile).bg_rssi_threshold) as u32);
    ((*(profile)).ssid).ssid_len = (((((*(ap_profile)).profile).ssid).length) as u32);
    qdf_mem_copy((((((&raw mut ((*(profile)).ssid).ssid)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(ap_profile)).profile).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), ((*(profile)).ssid).ssid_len);
    (*(profile)).rsn_authmode = ((*(ap_profile)).profile).rsn_authmode;
    (*(profile)).rsn_ucastcipherset = ((*(ap_profile)).profile).rsn_ucastcipherset;
    (*(profile)).rsn_mcastcipherset = ((*(ap_profile)).profile).rsn_mcastcipherset;
    (*(profile)).rsn_mcastmgmtcipherset = ((*(ap_profile)).profile).rsn_mcastmgmtcipherset;
    (*(profile)).rssi_abs_thresh = ((*(ap_profile)).profile).rssi_abs_thresh;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev %d AP PROFILE: flags:%x rssi_thres:%d bg_rssi_thres:%d ssid:%.*s authmode:%d uc cipher:%d mc cipher:%d mc mgmt cipher:%d rssi abs thresh:%d\0".as_ptr()) as *const u8), (*(roam_ap_profile_fp)).vdev_id, (*(profile)).flags, (*(profile)).rssi_threshold, (*(profile)).bg_rssi_threshold, ((*(profile)).ssid).ssid_len, (((&raw mut (((*(ap_profile)).profile).ssid).ssid)) as *mut u8), (*(profile)).rsn_authmode, (*(profile)).rsn_ucastcipherset, (*(profile)).rsn_mcastcipherset, (*(profile)).rsn_mcastmgmtcipherset, (*(profile)).rssi_abs_thresh);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((76u64)) as isize); buf_ptr = __nv; __nv };
    score_param = ((buf_ptr) as *mut wmi_roam_cnd_scoring_param);
    (*((((&raw mut (*(score_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (44892368 as u32);
    (*(score_param)).disable_bitmap = ((*(ap_profile)).param).disable_bitmap;
    (*(score_param)).rssi_weightage_pcnt = ((*(ap_profile)).param).rssi_weightage;
    (*(score_param)).ht_weightage_pcnt = ((*(ap_profile)).param).ht_weightage;
    (*(score_param)).vht_weightage_pcnt = ((*(ap_profile)).param).vht_weightage;
    (*(score_param)).he_weightage_pcnt = ((*(ap_profile)).param).he_weightage;
    (*(score_param)).bw_weightage_pcnt = ((*(ap_profile)).param).bw_weightage;
    (*(score_param)).band_weightage_pcnt = ((*(ap_profile)).param).band_weightage;
    (*(score_param)).nss_weightage_pcnt = ((*(ap_profile)).param).nss_weightage;
    (*(score_param)).security_weightage_pcnt = ((*(ap_profile)).param).security_weightage;
    (*(score_param)).esp_qbss_weightage_pcnt = ((*(ap_profile)).param).esp_qbss_weightage;
    (*(score_param)).beamforming_weightage_pcnt = ((*(ap_profile)).param).beamforming_weightage;
    (*(score_param)).pcl_weightage_pcnt = ((*(ap_profile)).param).pcl_weightage;
    (*(score_param)).oce_wan_weightage_pcnt = ((*(ap_profile)).param).oce_wan_weightage;
    (*(score_param)).oce_ap_tx_pwr_weightage_pcnt = ((*(ap_profile)).param).oce_ap_tx_pwr_weightage;
    (*(score_param)).oce_ap_subnet_id_weightage_pcnt = ((*(ap_profile)).param).oce_subnet_id_weightage;
    (*(score_param)).vendor_roam_score_algorithm_id = ((*(ap_profile)).param).vendor_roam_score_algorithm;
    (*(score_param)).sae_pk_ap_weightage_pcnt = ((*(ap_profile)).param).sae_pk_ap_weightage;
    update_mlo_prefer_percentage((*((*(wmi_handle)).soc)).wmi_psoc, (((&raw mut (mlo_prefer_percentage))) as *mut i8));
    (*(score_param)).mlo_etp_weightage_pcnt = ((mlo_prefer_percentage) as u32);
    (*(score_param)).mcc_score_factor_pcnt = ((*(ap_profile)).param).sta_sap_mcc_weightage;
    send_update_mlo_roam_params(score_param, ap_profile);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Score params weightage: disable_bitmap %x rssi %d ht %d vht %d he %d BW %d band %d NSS %d ESP %d BF %d PCL %d OCE WAN %d APTX %d roam score algo %d subnet id %d sae-pk %d security %d mlo_etp_weight_pct %d sta_sap_mcc_pcnt %d\0".as_ptr()) as *const u8), (*(score_param)).disable_bitmap, (*(score_param)).rssi_weightage_pcnt, (*(score_param)).ht_weightage_pcnt, (*(score_param)).vht_weightage_pcnt, (*(score_param)).he_weightage_pcnt, (*(score_param)).bw_weightage_pcnt, (*(score_param)).band_weightage_pcnt, (*(score_param)).nss_weightage_pcnt, (*(score_param)).esp_qbss_weightage_pcnt, (*(score_param)).beamforming_weightage_pcnt, (*(score_param)).pcl_weightage_pcnt, (*(score_param)).oce_wan_weightage_pcnt, (*(score_param)).oce_ap_tx_pwr_weightage_pcnt, (*(score_param)).vendor_roam_score_algorithm_id, (*(score_param)).oce_ap_subnet_id_weightage_pcnt, (*(score_param)).sae_pk_ap_weightage_pcnt, (*(score_param)).security_weightage_pcnt, (*(score_param)).mlo_etp_weightage_pcnt, (*(score_param)).mcc_score_factor_pcnt);
    ((*(score_param)).bw_scoring).score_pcnt = ((*(ap_profile)).param).bw_index_score;
    ((*(score_param)).band_scoring).score_pcnt = ((*(ap_profile)).param).band_index_score;
    ((*(score_param)).nss_scoring).score_pcnt = ((*(ap_profile)).param).nss_index_score;
    ((*(score_param)).security_scoring).score_pcnt = ((*(ap_profile)).param).security_index_score;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"bw_index_score %x band_index_score %x nss_index_score %x security_index_score %x\0".as_ptr()) as *const u8), ((*(score_param)).bw_scoring).score_pcnt, ((*(score_param)).band_scoring).score_pcnt, ((*(score_param)).nss_scoring).score_pcnt, ((*(score_param)).security_scoring).score_pcnt);
    ((*(score_param)).rssi_scoring).best_rssi_threshold = ((((1 as i32)).wrapping_neg()).wrapping_mul((((((*(ap_profile)).param).rssi_scoring).best_rssi_threshold) as i32)));
    ((*(score_param)).rssi_scoring).good_rssi_threshold = ((((1 as i32)).wrapping_neg()).wrapping_mul((((((*(ap_profile)).param).rssi_scoring).good_rssi_threshold) as i32)));
    ((*(score_param)).rssi_scoring).bad_rssi_threshold = ((((1 as i32)).wrapping_neg()).wrapping_mul((((((*(ap_profile)).param).rssi_scoring).bad_rssi_threshold) as i32)));
    ((*(score_param)).rssi_scoring).good_rssi_pcnt = (((((*(ap_profile)).param).rssi_scoring).good_rssi_pcnt) as u32);
    ((*(score_param)).rssi_scoring).bad_rssi_pcnt = (((((*(ap_profile)).param).rssi_scoring).bad_rssi_pcnt) as u32);
    ((*(score_param)).rssi_scoring).good_bucket_size = (((((*(ap_profile)).param).rssi_scoring).good_rssi_bucket_size) as u32);
    ((*(score_param)).rssi_scoring).bad_bucket_size = (((((*(ap_profile)).param).rssi_scoring).bad_rssi_bucket_size) as u32);
    ((*(score_param)).rssi_scoring).rssi_pref_5g_rssi_thresh = ((((1 as i32)).wrapping_neg()).wrapping_mul((((((*(ap_profile)).param).rssi_scoring).rssi_pref_5g_rssi_thresh) as i32)));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Rssi scoring threshold: best RSSI %d good RSSI %d bad RSSI %d prefer 5g threshold %d\0".as_ptr()) as *const u8), ((*(score_param)).rssi_scoring).best_rssi_threshold, ((*(score_param)).rssi_scoring).good_rssi_threshold, ((*(score_param)).rssi_scoring).bad_rssi_threshold, ((*(score_param)).rssi_scoring).rssi_pref_5g_rssi_thresh);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Good RSSI score for each slot %d bad RSSI score for each slot %d good bucket %d bad bucket %d\0".as_ptr()) as *const u8), ((*(score_param)).rssi_scoring).good_rssi_pcnt, ((*(score_param)).rssi_scoring).bad_rssi_pcnt, ((*(score_param)).rssi_scoring).good_bucket_size, ((*(score_param)).rssi_scoring).bad_bucket_size);
    ((*(score_param)).esp_qbss_scoring).num_slot = (((((*(ap_profile)).param).esp_qbss_scoring).num_slot) as u32);
    ((*(score_param)).esp_qbss_scoring).score_pcnt3_to_0 = (((*(ap_profile)).param).esp_qbss_scoring).score_pcnt3_to_0;
    ((*(score_param)).esp_qbss_scoring).score_pcnt7_to_4 = (((*(ap_profile)).param).esp_qbss_scoring).score_pcnt7_to_4;
    ((*(score_param)).esp_qbss_scoring).score_pcnt11_to_8 = (((*(ap_profile)).param).esp_qbss_scoring).score_pcnt11_to_8;
    ((*(score_param)).esp_qbss_scoring).score_pcnt15_to_12 = (((*(ap_profile)).param).esp_qbss_scoring).score_pcnt15_to_12;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ESP QBSS index weight: slots %d weight 0to3 %x weight 4to7 %x weight 8to11 %x weight 12to15 %x\0".as_ptr()) as *const u8), ((*(score_param)).esp_qbss_scoring).num_slot, ((*(score_param)).esp_qbss_scoring).score_pcnt3_to_0, ((*(score_param)).esp_qbss_scoring).score_pcnt7_to_4, ((*(score_param)).esp_qbss_scoring).score_pcnt11_to_8, ((*(score_param)).esp_qbss_scoring).score_pcnt15_to_12);
    ((*(score_param)).oce_wan_scoring).num_slot = (((((*(ap_profile)).param).oce_wan_scoring).num_slot) as u32);
    ((*(score_param)).oce_wan_scoring).score_pcnt3_to_0 = (((*(ap_profile)).param).oce_wan_scoring).score_pcnt3_to_0;
    ((*(score_param)).oce_wan_scoring).score_pcnt7_to_4 = (((*(ap_profile)).param).oce_wan_scoring).score_pcnt7_to_4;
    ((*(score_param)).oce_wan_scoring).score_pcnt11_to_8 = (((*(ap_profile)).param).oce_wan_scoring).score_pcnt11_to_8;
    ((*(score_param)).oce_wan_scoring).score_pcnt15_to_12 = (((*(ap_profile)).param).oce_wan_scoring).score_pcnt15_to_12;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"OCE WAN index weight: slots %d weight 0to3 %x weight 4to7 %x weight 8to11 %x weight 12to15 %x\0".as_ptr()) as *const u8), ((*(score_param)).oce_wan_scoring).num_slot, ((*(score_param)).oce_wan_scoring).score_pcnt3_to_0, ((*(score_param)).oce_wan_scoring).score_pcnt7_to_4, ((*(score_param)).oce_wan_scoring).score_pcnt11_to_8, ((*(score_param)).oce_wan_scoring).score_pcnt15_to_12);
    (*(score_param)).roam_score_delta_pcnt = ((*(ap_profile)).param).roam_score_delta;
    (*(score_param)).roam_score_delta_mask = ((*(ap_profile)).param).roam_trigger_bitmap;
    (*(score_param)).candidate_min_roam_score_delta = ((*(ap_profile)).param).cand_min_roam_score_delta;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Roam score delta:%d Roam_trigger_bitmap:%x cand min score delta = %d\0".as_ptr()) as *const u8), (*(score_param)).roam_score_delta_pcnt, (*(score_param)).roam_score_delta_mask, (*(score_param)).candidate_min_roam_score_delta);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((212u64)) as isize); buf_ptr = __nv; __nv };
    if (!(wmi_service_enabled(wmi_handle, (((210 as i32)) as u32)))) {
        let mut i: u8 = 0 as u8;
        let mut num_triggers_enabled: u8 = (0 as u8);
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((20 as i32)))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (*(ap_profile)).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize))).roam_score_delta) != ((4294967295 as u32))) {
                    { let __old = num_triggers_enabled; let __nv = (__old).wrapping_add(1); num_triggers_enabled = __nv; __old };
                }
            }
        }
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | (((((((num_triggers_enabled) as u64)).wrapping_mul((12u64)))) & ((((65535 as i32)) as u64)))))) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((20 as i32)))) { break '__kf_loop_2; }
                if ((((*((((&raw mut (*(ap_profile)).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize))).roam_score_delta) == ((4294967295 as u32))) {
                    continue '__kf_loop_2;
                }
                score_delta_param = ((buf_ptr) as *mut wmi_roam_score_delta_param);
                (*((((&raw mut (*(score_delta_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (52494344 as u32);
                trig_reason = ((*((((&raw mut (*(ap_profile)).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize))).trigger_reason;
                (*(score_delta_param)).roam_trigger_reason = convert_roam_trigger_reason(trig_reason);
                (*(score_delta_param)).roam_score_delta = ((*((((&raw mut (*(ap_profile)).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize))).roam_score_delta;
                { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
            }
        }
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179684 as u64)) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        min_rssi_param = ((buf_ptr) as *mut wmi_roam_cnd_min_rssi_param);
        (*((((&raw mut (*(min_rssi_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (52559880 as u32);
        trig_reason = ((*((((&raw mut (*(ap_profile)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((0 as i32)) as isize))).trigger_reason;
        (*(min_rssi_param)).roam_trigger_reason = convert_roam_trigger_reason(trig_reason);
        (*(min_rssi_param)).candidate_min_rssi = ((((*((((&raw mut (*(ap_profile)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((0 as i32)) as isize))).min_rssi) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
        min_rssi_param = ((buf_ptr) as *mut wmi_roam_cnd_min_rssi_param);
        (*((((&raw mut (*(min_rssi_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (52559880 as u32);
        trig_reason = ((*((((&raw mut (*(ap_profile)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((1 as i32)) as isize))).trigger_reason;
        (*(min_rssi_param)).roam_trigger_reason = convert_roam_trigger_reason(trig_reason);
        (*(min_rssi_param)).candidate_min_rssi = ((((*((((&raw mut (*(ap_profile)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((1 as i32)) as isize))).min_rssi) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
        min_rssi_param = ((buf_ptr) as *mut wmi_roam_cnd_min_rssi_param);
        (*((((&raw mut (*(min_rssi_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (52559880 as u32);
        trig_reason = ((*((((&raw mut (*(ap_profile)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((2 as i32)) as isize))).trigger_reason;
        (*(min_rssi_param)).roam_trigger_reason = convert_roam_trigger_reason(trig_reason);
        (*(min_rssi_param)).candidate_min_rssi = ((((*((((&raw mut (*(ap_profile)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((2 as i32)) as isize))).min_rssi) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
    } else {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    if ((*(ap_profile)).owe_ap_profile).is_owe_transition_conn {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179688 as u64)) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        owe_ap_profile = ((buf_ptr) as *mut wmi_owe_ap_profile);
        ssid = (((&raw mut (*(owe_ap_profile)).open_ssid_for_owe_transition)) as *mut wmi_ssid);
        (*((((&raw mut (*(owe_ap_profile)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (66388004 as u32);
        (*(ssid)).ssid_len = (((((*(ap_profile)).owe_ap_profile).ssid).length) as u32);
        qdf_mem_copy((((((&raw mut (*(ssid)).ssid)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(ap_profile)).owe_ap_profile).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), (((((*(ap_profile)).owe_ap_profile).ssid).length) as u32));
        __qdf_trace_noop((((49 as i32)) as u32), ((b"[OWE_TRANSITION]: open ssid:%.*s\0".as_ptr()) as *const u8), (*(ssid)).ssid_len, (((((&raw mut (*(ssid)).ssid)) as *mut u32)) as *mut u8));
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((40u64)) as isize); buf_ptr = __nv; __nv };
    } else {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    }
    if (((*(ap_profile)).profile).num_allowed_authmode) != 0 {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | (((((((((*(ap_profile)).profile).num_allowed_authmode) as u64)).wrapping_mul((4u64)))) & ((((65535 as i32)) as u64)))))) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        authmode_list = ((buf_ptr) as *mut u32);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(ap_profile)).profile).num_allowed_authmode))) { break '__kf_loop_3; }
                (*(authmode_list).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(ap_profile)).profile).allowed_authmode)) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
        __qdf_trace_noop((((49 as i32)) as u32), ((b"[Allowed Authmode]: num_allowed_authmode: %d\0".as_ptr()) as *const u8), ((*(ap_profile)).profile).num_allowed_authmode);
        qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), ((authmode_list) as *mut core::ffi::c_void), ((((((((*(ap_profile)).profile).num_allowed_authmode) as u64)).wrapping_mul((4u64)))) as i32));
    } else {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (1179648 as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    }
    wmi_mtrace((((45061 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45061 as i32)) as u32), ((b"send_roam_scan_offload_ap_profile_cmd_tlv\0".as_ptr()) as *const u8), (((5773 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 5791
unsafe extern "C" fn send_roam_scan_offload_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut command: u32, mut vdev_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd_fp: *mut wmi_roam_scan_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_error: {
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        len = (((12u64)) as i32);
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_roam_scan_offload_cmd_tlv\0".as_ptr()) as *const u8), (((5801 as i32)) as u32));
        if (!(!(buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        buf_ptr = qdf_nbuf_data(buf);
        cmd_fp = ((buf_ptr) as *mut wmi_roam_scan_cmd_fixed_param);
        (*((((&raw mut (*(cmd_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (17432584 as u32);
        (*(cmd_fp)).vdev_id = vdev_id;
        (*(cmd_fp)).command_arg = command;
        wmi_mtrace((((45063 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
        status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45063 as i32)) as u32), ((b"send_roam_scan_offload_cmd_tlv\0".as_ptr()) as *const u8), (((5816 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WMI --> WMI_ROAM_SCAN_CMD\0".as_ptr()) as *const u8), ((b"send_roam_scan_offload_cmd_tlv\0".as_ptr()) as *const u8));
        return (0 as u32);
    } // label: error
    wmi_buf_free(buf);
    return status;
    0 as u32
}

// source line 5838
unsafe extern "C" fn send_roam_scan_offload_chan_list_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut rso_ch_info: *mut wlan_roam_scan_channel_list) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: i32 = 0 as i32;
    let mut list_tlv_len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut chan_list_fp: *mut wmi_roam_chan_list_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_chan_list_fixed_param);
    let mut roam_chan_list_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut chan_count: u8 = 0 as u8;
    let mut chan_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_error: {
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        chan_count = (*(rso_ch_info)).chan_count;
        chan_list = (((&raw mut (*(rso_ch_info)).chan_freq_list)) as *mut u32);
        list_tlv_len = (((((4 as u64)).wrapping_add(((((chan_count) as u64)).wrapping_mul((4u64)))))) as i32);
        len = (((((20u64)).wrapping_add(((list_tlv_len) as u64)))) as i32);
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_roam_scan_offload_chan_list_cmd_tlv\0".as_ptr()) as *const u8), (((5855 as i32)) as u32));
        if (!(!(buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        buf_ptr = qdf_nbuf_data(buf);
        chan_list_fp = ((buf_ptr) as *mut wmi_roam_chan_list_fixed_param);
        (*((((&raw mut (*(chan_list_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (13434896 as u32);
        (*(chan_list_fp)).vdev_id = (*(rso_ch_info)).vdev_id;
        (*(chan_list_fp)).num_chan = ((chan_count) as u32);
        if (((((*(rso_ch_info)).chan_cache_type) as i32)) == ((1 as i32))) {
            (*(chan_list_fp)).chan_list_type = (((2 as i32)) as u32);
        } else {
            (*(chan_list_fp)).chan_list_type = (((3 as i32)) as u32);
        }
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((((*(chan_list_fp)).num_chan) as u64)).wrapping_mul((4u64)))) & ((((65535 as i32)) as u64)))))) as u32);
        roam_chan_list_array = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(chan_list_fp)).num_chan))) && (((i) < ((80 as i32)))))) { break '__kf_loop_1; }
                (*(roam_chan_list_array).wrapping_offset((i) as isize)) = (*(chan_list).wrapping_offset((i) as isize));
            }
        }
        __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev:%d num_chan:%d cache_type:%d\0".as_ptr()) as *const u8), (*(chan_list_fp)).vdev_id, (*(chan_list_fp)).num_chan, (((*(rso_ch_info)).chan_cache_type) as i32));
        wmi_mtrace((((45062 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
        status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45062 as i32)) as u32), ((b"send_roam_scan_offload_chan_list_cmd_tlv\0".as_ptr()) as *const u8), (((5889 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        return (0 as u32);
    } // label: error
    wmi_buf_free(buf);
    return status;
    0 as u32
}

// source line 5909
unsafe extern "C" fn send_roam_scan_offload_rssi_change_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_rssi_change_params) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rssi_change_fp: *mut wmi_roam_scan_rssi_change_threshold_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_rssi_change_threshold_fixed_param);
    '__lbl_error: {
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        len = (((20u64)) as i32);
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_roam_scan_offload_rssi_change_cmd_tlv\0".as_ptr()) as *const u8), (((5921 as i32)) as u32));
        if (!(!(buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        buf_ptr = qdf_nbuf_data(buf);
        rssi_change_fp = ((buf_ptr) as *mut wmi_roam_scan_rssi_change_threshold_fixed_param);
        (*((((&raw mut (*(rssi_change_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (7471120 as u32);
        (*(rssi_change_fp)).vdev_id = (*(params)).vdev_id;
        (*(rssi_change_fp)).roam_scan_rssi_change_thresh = (((*(params)).rssi_change_thresh) as u32);
        (*(rssi_change_fp)).bcn_rssi_weight = (*(params)).bcn_rssi_weight;
        (*(rssi_change_fp)).hirssi_delay_btw_scans = (*(params)).hirssi_delay_btw_scans;
        __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev %d rssi_change_thresh:%d bcn_rssi_weight:%d hirssi_delay_btw_scans:%d\0".as_ptr()) as *const u8), (*(rssi_change_fp)).vdev_id, (*(rssi_change_fp)).roam_scan_rssi_change_thresh, (*(rssi_change_fp)).bcn_rssi_weight, (*(rssi_change_fp)).hirssi_delay_btw_scans);
        wmi_mtrace((((45060 as i32)) as u32), (((*(rssi_change_fp)).vdev_id) as u16), (0 as u32));
        status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45060 as i32)) as u32), ((b"send_roam_scan_offload_rssi_change_cmd_tlv\0".as_ptr()) as *const u8), (((5948 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_error;
        }
        return (0 as u32);
    } // label: error
    wmi_buf_free(buf);
    return status;
    0 as u32
}

// source line 5967
unsafe extern "C" fn send_per_roam_config_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut req_buf: *mut wlan_per_roam_config_req) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wmi_per_config: *mut wmi_roam_per_config_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_per_config_fixed_param);
    len = (((36u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_per_roam_config_cmd_tlv\0".as_ptr()) as *const u8), (((5977 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    wmi_per_config = ((buf_ptr) as *mut wmi_roam_per_config_fixed_param);
    (*((((&raw mut (*(wmi_per_config)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (40370208 as u32);
    (*(wmi_per_config)).vdev_id = (((*(req_buf)).vdev_id) as u32);
    (*(wmi_per_config)).enable = ((*(req_buf)).per_config).enable;
    (*(wmi_per_config)).high_rate_thresh = ((((((*(req_buf)).per_config).tx_high_rate_thresh) << (((16 as i32)) as u32))) | (((((*(req_buf)).per_config).rx_high_rate_thresh) & ((((65535 as i32)) as u32)))));
    (*(wmi_per_config)).low_rate_thresh = ((((((*(req_buf)).per_config).tx_low_rate_thresh) << (((16 as i32)) as u32))) | (((((*(req_buf)).per_config).rx_low_rate_thresh) & ((((65535 as i32)) as u32)))));
    (*(wmi_per_config)).pkt_err_rate_thresh_pct = ((((((*(req_buf)).per_config).tx_rate_thresh_percnt) << (((16 as i32)) as u32))) | (((((*(req_buf)).per_config).rx_rate_thresh_percnt) & ((((65535 as i32)) as u32)))));
    (*(wmi_per_config)).per_rest_time = ((*(req_buf)).per_config).per_rest_time;
    (*(wmi_per_config)).pkt_err_rate_mon_time = ((((((*(req_buf)).per_config).tx_per_mon_time) << (((16 as i32)) as u32))) | (((((*(req_buf)).per_config).rx_per_mon_time) & ((((65535 as i32)) as u32)))));
    (*(wmi_per_config)).min_candidate_rssi = ((((*(req_buf)).per_config).min_candidate_rssi) as i32);
    wmi_mtrace((((45071 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((45071 as i32)) as u32), ((b"send_per_roam_config_cmd_tlv\0".as_ptr()) as *const u8), (((6012 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_ROAM_PER_CONFIG_CMDID failed, Error %d\0".as_ptr()) as *const u8), ((b"send_per_roam_config_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
        return status;
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"per roam enable=%d, vdev=%d\0".as_ptr()) as *const u8), ((*(req_buf)).per_config).enable, (((*(req_buf)).vdev_id) as i32));
    return (0 as u32);
}

// source line 6032
unsafe extern "C" fn send_limit_off_chan_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut limit_off_chan_param: *mut wmi_limit_off_chan_param) -> u32 {
    let mut cmd: *mut wmi_vdev_limit_offchan_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_limit_offchan_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((20u64)) as u32);
    let mut err: i32 = 0 as i32;
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_limit_off_chan_cmd_tlv\0".as_ptr()) as *const u8), (((6041 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_limit_offchan_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (43581456 as u32);
    (*(cmd)).vdev_id = (*(limit_off_chan_param)).vdev_id;
    { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((0 as u32))); *__lp = __nv; __nv };
    if (*(limit_off_chan_param)).status {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (*(limit_off_chan_param)).skip_dfs_chans {
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    (*(cmd)).max_offchan_time = (*(limit_off_chan_param)).max_offchan_time;
    (*(cmd)).rest_time = (*(limit_off_chan_param)).rest_time;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id=%d, flags =%x, max_offchan_time=%d, rest_time=%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).flags, (*(cmd)).max_offchan_time, (*(cmd)).rest_time);
    wmi_mtrace((((20511 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    err = ((wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((20511 as i32)) as u32), ((b"send_limit_off_chan_cmd_tlv\0".as_ptr()) as *const u8), (((6069 as i32)) as u32))) as i32);
    if (((0 as i32)) != (err)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send limit off chan cmd err=%d\0".as_ptr()) as *const u8), ((b"send_limit_off_chan_cmd_tlv\0".as_ptr()) as *const u8), err);
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6080
unsafe extern "C" fn send_roam_scan_send_hlp_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut hlp_params) -> u32 {
    let mut len: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hlp_params: *mut wmi_pdev_update_fils_hlp_pkt_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_update_fils_hlp_pkt_cmd_fixed_param);
    len = (((20u64)) as u32);
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(params)).hlp_ie_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_roam_scan_send_hlp_cmd_tlv\0".as_ptr()) as *const u8), (((6092 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    hlp_params = ((buf_ptr) as *mut wmi_pdev_update_fils_hlp_pkt_cmd_fixed_param);
    (*((((&raw mut (*(hlp_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (43974672 as u32);
    (*(hlp_params)).vdev_id = (((*(params)).vdev_id) as u32);
    (*(hlp_params)).size = (*(params)).hlp_ie_len;
    (*(hlp_params)).pkt_type = (((1 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | ((((((((((*(params)).hlp_ie_len).wrapping_sub((((1 as i32)) as u32)))) | ((((3 as u64)) as u32)))).wrapping_add((((1 as i32)) as u32)))) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(params)).hlp_ie)) as *mut u8)) as *const core::ffi::c_void), (*(params)).hlp_ie_len);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"send FILS HLP pkt vdev %d len %d\0".as_ptr()) as *const u8), (*(hlp_params)).vdev_id, (*(hlp_params)).size);
    wmi_mtrace((((16431 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((16431 as i32)) as u32), ((b"send_roam_scan_send_hlp_cmd_tlv\0".as_ptr()) as *const u8), (((6119 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send FILS HLP pkt cmd\0".as_ptr()) as *const u8), ((b"send_roam_scan_send_hlp_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_fils_sk_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_roam_scan_hlp_cmd = Some(send_roam_scan_send_hlp_cmd_tlv);
}

// source line 6143
unsafe extern "C" fn send_btm_config_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_btm_config) -> u32 {
    let mut cmd: *mut wmi_btm_config_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_btm_config_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((36u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_btm_config_cmd_tlv\0".as_ptr()) as *const u8), (((6151 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_btm_config_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (44564512 as u32);
    (*(cmd)).vdev_id = (((*(params)).vdev_id) as u32);
    (*(cmd)).flags = (*(params)).btm_offload_config;
    (*(cmd)).max_attempt_cnt = (*(params)).btm_max_attempt_cnt;
    (*(cmd)).solicited_timeout_ms = (*(params)).btm_solicited_timeout;
    (*(cmd)).stick_time_seconds = (*(params)).btm_sticky_time;
    (*(cmd)).disassoc_timer_threshold = (*(params)).disassoc_timer_threshold;
    (*(cmd)).btm_bitmap = (*(params)).btm_query_bitmask;
    (*(cmd)).btm_candidate_min_score = (*(params)).btm_candidate_min_score;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev_id:%u btm_offload:%u btm_query_bitmask:%u btm_candidate_min_score:%u\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).flags, (*(cmd)).btm_bitmap, (*(cmd)).btm_candidate_min_score);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: btm_solicited_timeout:%u btm_max_attempt_cnt:%u btm_sticky_time:%u disassoc_timer_threshold:%u\0".as_ptr()) as *const u8), (*(cmd)).solicited_timeout_ms, (*(cmd)).max_attempt_cnt, (*(cmd)).stick_time_seconds, (*(cmd)).disassoc_timer_threshold);
    wmi_mtrace((((45072 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((45072 as i32)) as u32), ((b"send_btm_config_cmd_tlv\0".as_ptr()) as *const u8), (((6177 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_ROAM_BTM_CONFIG_CMDID\0".as_ptr()) as *const u8), ((b"send_btm_config_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6198
unsafe extern "C" fn send_roam_bss_load_config_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_bss_load_config) -> u32 {
    let mut cmd: *mut wmi_roam_bss_load_config_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_bss_load_config_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((36u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_roam_bss_load_config_tlv\0".as_ptr()) as *const u8), (((6206 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_roam_bss_load_config_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (51052576 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    (*(cmd)).bss_load_threshold = (*(params)).bss_load_threshold;
    (*(cmd)).bss_load_alpha_pct = (*(params)).bss_load_alpha;
    (*(cmd)).monitor_time_window = (*(params)).bss_load_sample_time;
    (*(cmd)).rssi_2g_threshold = (*(params)).rssi_threshold_24ghz;
    (*(cmd)).rssi_5g_threshold = (*(params)).rssi_threshold_5ghz;
    (*(cmd)).rssi_6g_threshold = (*(params)).rssi_threshold_6ghz;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev:%d bss_load_thres:%d bss_alpha:%d monitor_time:%d rssi_2g:%d rssi_5g:%d, rssi_6g:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).bss_load_threshold, (*(cmd)).bss_load_alpha_pct, (*(cmd)).monitor_time_window, (*(cmd)).rssi_2g_threshold, (*(cmd)).rssi_5g_threshold, (*(cmd)).rssi_6g_threshold);
    wmi_mtrace((((45075 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((45075 as i32)) as u32), ((b"send_roam_bss_load_config_tlv\0".as_ptr()) as *const u8), (((6232 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_ROAM_BSS_LOAD_CONFIG_CMDID\0".as_ptr()) as *const u8), ((b"send_roam_bss_load_config_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6253
unsafe extern "C" fn send_disconnect_roam_params_tlv(mut wmi_handle: *mut wmi_unified, mut req: *mut wlan_roam_disconnect_params) -> u32 {
    let mut cmd: *mut wmi_roam_deauth_config_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_deauth_config_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((16u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_disconnect_roam_params_tlv\0".as_ptr()) as *const u8), (((6261 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_roam_deauth_config_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (52232204 as u32);
    (*(cmd)).vdev_id = (*(req)).vdev_id;
    (*(cmd)).enable = (((*(req)).enable) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev_id:%d enable:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).enable);
    wmi_mtrace((((45076 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((45076 as i32)) as u32), ((b"send_disconnect_roam_params_tlv\0".as_ptr()) as *const u8), (((6277 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_ROAM_DEAUTH_CONFIG_CMDID\0".as_ptr()) as *const u8), ((b"send_disconnect_roam_params_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6298
unsafe extern "C" fn send_idle_roam_params_tlv(mut wmi_handle: *mut wmi_unified, mut idle_roam_params: *mut wlan_roam_idle_params) -> u32 {
    let mut cmd: *mut wmi_roam_idle_config_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_idle_config_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((32u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_idle_roam_params_tlv\0".as_ptr()) as *const u8), (((6306 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_roam_idle_config_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (52297756 as u32);
    (*(cmd)).vdev_id = (*(idle_roam_params)).vdev_id;
    (*(cmd)).enable = (((*(idle_roam_params)).enable) as u32);
    (*(cmd)).band = (*(idle_roam_params)).band;
    (*(cmd)).rssi_delta = (*(idle_roam_params)).conn_ap_rssi_delta;
    (*(cmd)).min_rssi = (*(idle_roam_params)).conn_ap_min_rssi;
    (*(cmd)).idle_time = { let __a: u32 = (*(idle_roam_params)).inactive_time; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(cmd)).data_packet_count = (*(idle_roam_params)).data_pkt_count;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev_id:%d enable:%d band:%d rssi_delta:%d min_rssi:%d idle_time:%d data_pkt:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).enable, (*(cmd)).band, (*(cmd)).rssi_delta, (*(cmd)).min_rssi, (*(cmd)).idle_time, (*(cmd)).data_packet_count);
    wmi_mtrace((((45077 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((45077 as i32)) as u32), ((b"send_idle_roam_params_tlv\0".as_ptr()) as *const u8), (((6330 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_ROAM_IDLE_CONFIG_CMDID\0".as_ptr()) as *const u8), ((b"send_idle_roam_params_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6350
unsafe extern "C" fn send_roam_preauth_status_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_roam_auth_status_params) -> u32 {
    let mut cmd: *mut wmi_roam_preauth_status_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_preauth_status_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    len = (((40 as u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_roam_preauth_status_tlv\0".as_ptr()) as *const u8), (((6359 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_roam_preauth_status_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (53805072 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    (*(cmd)).preauth_status = (*(params)).preauth_status;
    {
        (*((((&raw mut (*(cmd)).candidate_ap_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).candidate_ap_bssid)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(params)).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1114128 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(params)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id:%d status:%d bssid:%pM\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).preauth_status, (((&raw mut ((*(params)).bssid).bytes)) as *mut u8));
    wmi_mtrace((((45080 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((45080 as i32)) as u32), ((b"send_roam_preauth_status_tlv\0".as_ptr()) as *const u8), (((6386 as i32)) as u32))) != 0 {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6424
unsafe extern "C" fn send_offload_11k_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_roam_11k_offload_params) -> u32 {
    let mut cmd: *mut wmi_11k_offload_report_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_11k_offload_report_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut neighbor_report_offload_params: *mut wmi_neighbor_report_11k_offload_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_neighbor_report_11k_offload_tlv_param);
    let mut neighbor_report_offload: *mut wmi_neighbor_report_offload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_neighbor_report_offload);
    let mut len: u32 = (((12u64)) as u32);
    if ((((*(params)).offload_11k_bitmask) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((((68 as u64)) as u32)); len = __nv; __nv };
    }
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_offload_11k_cmd_tlv\0".as_ptr()) as *const u8), (((6441 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_11k_offload_report_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (46596104 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    (*(cmd)).offload_11k = (*(params)).offload_11k_bitmask;
    if ((((*(params)).offload_11k_bitmask) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179712 as u64)) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        neighbor_report_offload_params = ((buf_ptr) as *mut wmi_neighbor_report_11k_offload_tlv_param);
        (*((((&raw mut (*(neighbor_report_offload_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (46727228 as u32);
        neighbor_report_offload = (((&raw mut (*(neighbor_report_offload_params)).neighbor_rep_ofld_params)) as *mut wmi_neighbor_report_offload);
        (*(neighbor_report_offload)).time_offset = ((*(params)).neighbor_report_params).time_offset;
        (*(neighbor_report_offload)).low_rssi_offset = ((*(params)).neighbor_report_params).low_rssi_offset;
        (*(neighbor_report_offload)).bmiss_count_trigger = ((*(params)).neighbor_report_params).bmiss_count_trigger;
        (*(neighbor_report_offload)).per_threshold_offset = ((*(params)).neighbor_report_params).per_threshold_offset;
        (*(neighbor_report_offload)).neighbor_report_cache_timeout = ((*(params)).neighbor_report_params).neighbor_report_cache_timeout;
        (*(neighbor_report_offload)).max_neighbor_report_req_cap = ((*(params)).neighbor_report_params).max_neighbor_report_req_cap;
        ((*(neighbor_report_offload)).ssid).ssid_len = (((((*(params)).neighbor_report_params).ssid).length) as u32);
        qdf_mem_copy((((((&raw mut ((*(neighbor_report_offload)).ssid).ssid)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(params)).neighbor_report_params).ssid).ssid)) as *mut [u8; 32])) as *const core::ffi::c_void), ((*(neighbor_report_offload)).ssid).ssid_len);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: vdev %d 11k_bitmask:%u time_offset:%u low_rssi_offset:%u bmiss_count_trigger:%u per_threshold_offset%u\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(params)).offload_11k_bitmask, ((*(params)).neighbor_report_params).time_offset, ((*(params)).neighbor_report_params).low_rssi_offset, ((*(params)).neighbor_report_params).bmiss_count_trigger, ((*(params)).neighbor_report_params).per_threshold_offset);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"RSO_CFG: neighbor_report_cache_timeout:%u max_neighbor_report_req_cap:%u SSID:%.*s\0".as_ptr()) as *const u8), ((*(params)).neighbor_report_params).neighbor_report_cache_timeout, ((*(params)).neighbor_report_params).max_neighbor_report_req_cap, (((((*(params)).neighbor_report_params).ssid).length) as i32), (((&raw mut (((*(params)).neighbor_report_params).ssid).ssid)) as *mut u8));
    wmi_mtrace((((249857 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((249857 as i32)) as u32), ((b"send_offload_11k_cmd_tlv\0".as_ptr()) as *const u8), (((6509 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send 11k offload command %d\0".as_ptr()) as *const u8), ((b"send_offload_11k_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 6526
unsafe extern "C" fn send_invoke_neighbor_report_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_invoke_neighbor_report_params) -> u32 {
    let mut cmd: *mut wmi_11k_offload_invoke_neighbor_report_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_11k_offload_invoke_neighbor_report_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (((48u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_invoke_neighbor_report_cmd_tlv\0".as_ptr()) as *const u8), (((6536 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_11k_offload_invoke_neighbor_report_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (46661676 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    (*(cmd)).flags = (*(params)).send_resp_to_host;
    ((*(cmd)).ssid).ssid_len = ((((*(params)).ssid).length) as u32);
    qdf_mem_copy((((((&raw mut ((*(cmd)).ssid).ssid)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(params)).ssid).ssid)) as *mut [u8; 32])) as *const core::ffi::c_void), ((*(cmd)).ssid).ssid_len);
    wmi_mtrace((((249858 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((249858 as i32)) as u32), ((b"send_invoke_neighbor_report_cmd_tlv\0".as_ptr()) as *const u8), (((6556 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send invoke neighbor report command %d\0".as_ptr()) as *const u8), ((b"send_invoke_neighbor_report_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 6566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_roam_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_roam_scan_offload_rssi_thresh_cmd = Some(send_roam_scan_offload_rssi_thresh_cmd_tlv);
    (*(ops)).send_roam_mawc_params_cmd = Some(send_roam_mawc_params_cmd_tlv);
    (*(ops)).send_roam_scan_filter_cmd = Some(send_roam_scan_filter_cmd_tlv);
    (*(ops)).send_roam_scan_offload_mode_cmd = Some(send_roam_scan_offload_mode_cmd_tlv);
    (*(ops)).send_roam_scan_offload_ap_profile_cmd = Some(send_roam_scan_offload_ap_profile_cmd_tlv);
    (*(ops)).send_roam_scan_offload_cmd = Some(send_roam_scan_offload_cmd_tlv);
    (*(ops)).send_roam_scan_offload_scan_period_cmd = Some(send_roam_scan_offload_scan_period_cmd_tlv);
    (*(ops)).send_roam_scan_offload_chan_list_cmd = Some(send_roam_scan_offload_chan_list_cmd_tlv);
    (*(ops)).send_roam_scan_offload_rssi_change_cmd = Some(send_roam_scan_offload_rssi_change_cmd_tlv);
    (*(ops)).send_per_roam_config_cmd = Some(send_per_roam_config_cmd_tlv);
    (*(ops)).send_limit_off_chan_cmd = Some(send_limit_off_chan_cmd_tlv);
    (*(ops)).send_btm_config = Some(send_btm_config_cmd_tlv);
    (*(ops)).send_offload_11k_cmd = Some(send_offload_11k_cmd_tlv);
    (*(ops)).send_invoke_neighbor_report_cmd = Some(send_invoke_neighbor_report_cmd_tlv);
    (*(ops)).send_roam_bss_load_config = Some(send_roam_bss_load_config_tlv);
    (*(ops)).send_idle_roam_params = Some(send_idle_roam_params_tlv);
    (*(ops)).send_disconnect_roam_params = Some(send_disconnect_roam_params_tlv);
    (*(ops)).send_roam_preauth_status = Some(send_roam_preauth_status_tlv);
    (*(ops)).extract_roam_event = Some(extract_roam_event_tlv);
    wmi_roam_mlo_attach_tlv(wmi_handle);
    wmi_lfr_subnet_detection_attach_tlv(wmi_handle);
    wmi_rssi_monitor_attach_tlv(wmi_handle);
    wmi_ese_attach_tlv(wmi_handle);
    wmi_roam_offload_attach_tlv(wmi_handle);
    wmi_fils_sk_attach_tlv(wmi_handle);
}

