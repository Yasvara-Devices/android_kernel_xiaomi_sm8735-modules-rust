// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_sta_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_sta_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
unsafe extern "C" fn send_set_sta_sa_query_param_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut max_retries: u32, mut retry_interval: u32) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut WMI_PMF_OFFLOAD_SET_SA_QUERY_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PMF_OFFLOAD_SET_SA_QUERY_CMD_fixed_param);
    let mut len: i32 = (((16u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_sta_sa_query_param_cmd_tlv\0".as_ptr()) as *const u8), (((50 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_PMF_OFFLOAD_SET_SA_QUERY_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (28704780 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).sa_query_max_retry_count = max_retries;
    (*(cmd)).sa_query_retry_interval = retry_interval;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"STA sa query: vdev_id:%d interval:%u retry count:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), retry_interval, max_retries);
    wmi_mtrace((((217089 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((217089 as i32)) as u32), ((b"send_set_sta_sa_query_param_cmd_tlv\0".as_ptr()) as *const u8), (((70 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to offload STA SA Query\0".as_ptr()) as *const u8), ((b"send_set_sta_sa_query_param_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 90
unsafe extern "C" fn send_set_sta_keep_alive_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut sta_keep_alive_params) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut WMI_STA_KEEPALIVE_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_STA_KEEPALIVE_CMD_fixed_param);
    let mut arp_rsp: *mut WMI_STA_KEEPALVE_ARP_RESPONSE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_STA_KEEPALVE_ARP_RESPONSE);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    len = (((40 as u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_sta_keep_alive_cmd_tlv\0".as_ptr()) as *const u8), (((103 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_STA_KEEPALIVE_CMD_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8323088 as u32);
    (*(cmd)).interval = (*(params)).timeperiod;
    (*(cmd)).enable = (((if ((*(params)).timeperiod) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    (*(cmd)).vdev_id = (((*(params)).vdev_id) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Keep Alive: vdev_id:%d interval:%u method:%d\0".as_ptr()) as *const u8), (((*(params)).vdev_id) as i32), (*(params)).timeperiod, (*(params)).method);
    arp_rsp = (((buf_ptr).wrapping_offset(((20u64)) as isize)) as *mut WMI_STA_KEEPALVE_ARP_RESPONSE);
    (*((((&raw mut (*(arp_rsp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8388624 as u32);
    if (((((*(params)).method) == ((((2 as i32)) as u32)))) || ((((*(params)).method) == ((((4 as i32)) as u32))))) {
        (*(cmd)).method = (*(params)).method;
        qdf_mem_copy((((((&raw mut (*(arp_rsp)).sender_prot_addr)) as *mut WMI_IPV4_ADDR)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).hostv4addr)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(arp_rsp)).target_prot_addr)) as *mut WMI_IPV4_ADDR)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).destv4addr)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
        {
            (*((((&raw mut (*(arp_rsp)).dest_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(params)).destmac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(params)).destmac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(params)).destmac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(params)).destmac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
            (*((((&raw mut (*(arp_rsp)).dest_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(params)).destmac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(params)).destmac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
        }
    } else {
        if (((((5 as i32)) as u32)) == ((*(params)).method)) {
            (*(cmd)).method = (((5 as i32)) as u32);
        } else {
            (*(cmd)).method = (((1 as i32)) as u32);
        }
    }
    wmi_mtrace((((114693 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((114693 as i32)) as u32), ((b"send_set_sta_keep_alive_cmd_tlv\0".as_ptr()) as *const u8), (((142 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set KeepAlive\0".as_ptr()) as *const u8), ((b"send_set_sta_keep_alive_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 162
unsafe extern "C" fn send_vdev_set_gtx_cfg_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut if_id: u32, mut gtx_info: *mut wmi_gtx_config) -> u32 {
    let mut cmd: *mut wmi_vdev_set_gtx_params_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_set_gtx_params_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: u32 = 0 as u32;
    let mut len: i32 = (((40u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_vdev_set_gtx_cfg_cmd_tlv\0".as_ptr()) as *const u8), (((170 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_set_gtx_params_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (14352420 as u32);
    (*(cmd)).vdev_id = if_id;
    (*((((&raw mut (*(cmd)).gtxRTMask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(gtx_info)).gtx_rt_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (*(cmd)).gtxRTMask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(gtx_info)).gtx_rt_mask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*(cmd)).userGtxMask = (*(gtx_info)).gtx_usrcfg;
    (*(cmd)).gtxPERThreshold = (*(gtx_info)).gtx_threshold;
    (*(cmd)).gtxPERMargin = (*(gtx_info)).gtx_margin;
    (*(cmd)).gtxTPCstep = (*(gtx_info)).gtx_tpcstep;
    (*(cmd)).gtxTPCMin = (*(gtx_info)).gtx_tpcmin;
    (*(cmd)).gtxBWMask = (*(gtx_info)).gtx_bwmask;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Setting vdev%d GTX values:htmcs 0x%x, vhtmcs 0x%x, usermask 0x%x, \t\t gtxPERThreshold %d, gtxPERMargin %d, gtxTPCstep %d, gtxTPCMin %d, \t\t gtxBWMask 0x%x.\0".as_ptr()) as *const u8), if_id, (*((((&raw mut (*(cmd)).gtxRTMask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(cmd)).gtxRTMask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*(cmd)).userGtxMask, (*(cmd)).gtxPERThreshold, (*(cmd)).gtxPERMargin, (*(cmd)).gtxTPCstep, (*(cmd)).gtxTPCMin, (*(cmd)).gtxBWMask);
    wmi_mtrace((((20494 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20494 as i32)) as u32), ((b"send_vdev_set_gtx_cfg_cmd_tlv\0".as_ptr()) as *const u8), (((198 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set GTX PARAMS\0".as_ptr()) as *const u8), ((b"send_vdev_set_gtx_cfg_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 213
unsafe extern "C" fn send_process_dhcp_ind_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut ta_dhcp_ind: *mut wmi_peer_set_param_cmd_fixed_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_set_param_fp: *mut wmi_peer_set_param_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_set_param_cmd_fixed_param);
    let mut len: i32 = (((24u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_process_dhcp_ind_cmd_tlv\0".as_ptr()) as *const u8), (((222 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    peer_set_param_fp = ((buf_ptr) as *mut wmi_peer_set_param_cmd_fixed_param);
    (*((((&raw mut (*(peer_set_param_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (6553620 as u32);
    (*(peer_set_param_fp)).vdev_id = (*(ta_dhcp_ind)).vdev_id;
    (*(peer_set_param_fp)).param_id = (*(ta_dhcp_ind)).param_id;
    (*(peer_set_param_fp)).param_value = (*(ta_dhcp_ind)).param_value;
    qdf_mem_copy((((((&raw mut (*(peer_set_param_fp)).peer_macaddr)) as *mut _wmi_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(ta_dhcp_ind)).peer_macaddr)) as *mut _wmi_mac_addr)) as *const core::ffi::c_void), (((8u64)) as u32));
    wmi_mtrace((((24580 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((24580 as i32)) as u32), ((b"send_process_dhcp_ind_cmd_tlv\0".as_ptr()) as *const u8), (((244 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_cmd_send WMI_PEER_SET_PARAM_CMD returned Error %d\0".as_ptr()) as *const u8), ((b"send_process_dhcp_ind_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 261
unsafe extern "C" fn send_get_link_speed_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut peer_macaddr: _wmi_mac_addr) -> u32 {
    let mut cmd: *mut wmi_peer_get_estimated_linkspeed_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_get_estimated_linkspeed_cmd_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    len = (((20u64)) as u32);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_get_link_speed_cmd_tlv\0".as_ptr()) as *const u8), (((270 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((buf_ptr) as *mut wmi_peer_get_estimated_linkspeed_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (17170448 as u32);
    qdf_mem_copy((((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (peer_macaddr))) as *mut _wmi_mac_addr)) as *const core::ffi::c_void), (((8u64)) as u32));
    wmi_mtrace((((24586 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((24586 as i32)) as u32), ((b"send_get_link_speed_cmd_tlv\0".as_ptr()) as *const u8), (((289 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send link speed command\0".as_ptr()) as *const u8), ((b"send_get_link_speed_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 306
unsafe extern "C" fn send_fw_profiling_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut cmd: u32, mut value1: u32, mut value2: u32) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut prof_trig_cmd: *mut wmi_wlan_profile_trigger_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wlan_profile_trigger_cmd_fixed_param);
    let mut hist_intvl_cmd: *mut wmi_wlan_profile_set_hist_intvl_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wlan_profile_set_hist_intvl_cmd_fixed_param);
    let mut profile_enable_cmd: *mut wmi_wlan_profile_enable_profile_id_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wlan_profile_enable_profile_id_cmd_fixed_param);
    let mut profile_getdata_cmd: *mut wmi_wlan_profile_get_prof_data_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wlan_profile_get_prof_data_cmd_fixed_param);
    match ((cmd) as i128) {
        65537 => '__kf_sw_1: {
            len = (((8u64)) as i32);
            buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), (((320 as i32)) as u32));
            if (!(!(buf).is_null())) {
                return (((2 as i32)) as u32);
            }
            prof_trig_cmd = ((qdf_nbuf_data(buf)) as *mut wmi_wlan_profile_trigger_cmd_fixed_param);
            (*((((&raw mut (*(prof_trig_cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8650756 as u32);
            (*(prof_trig_cmd)).enable = value1;
            wmi_mtrace((((65537 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
            ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((65537 as i32)) as u32), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), (((334 as i32)) as u32))) as i32);
            if (ret) != 0 {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PROFILE_TRIGGER cmd Failed with value %d\0".as_ptr()) as *const u8), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), value1);
                wmi_buf_free(buf);
                return ((ret) as u32);
            }
            break '__kf_sw_1;
        },
        65539 => '__kf_sw_1: {
            len = (((8u64)) as i32);
            buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), (((345 as i32)) as u32));
            if (!(!(buf).is_null())) {
                return (((2 as i32)) as u32);
            }
            profile_getdata_cmd = ((qdf_nbuf_data(buf)) as *mut wmi_wlan_profile_get_prof_data_cmd_fixed_param);
            (*((((&raw mut (*(profile_getdata_cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8781828 as u32);
            wmi_mtrace((((65539 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
            ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((65539 as i32)) as u32), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), (((359 as i32)) as u32))) as i32);
            if (ret) != 0 {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PROFILE_DATA cmd Failed for id %d value %d\0".as_ptr()) as *const u8), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), value1, value2);
                wmi_buf_free(buf);
                return ((ret) as u32);
            }
            break '__kf_sw_1;
        },
        65538 => '__kf_sw_1: {
            len = (((12u64)) as i32);
            buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), (((370 as i32)) as u32));
            if (!(!(buf).is_null())) {
                return (((2 as i32)) as u32);
            }
            hist_intvl_cmd = ((qdf_nbuf_data(buf)) as *mut wmi_wlan_profile_set_hist_intvl_cmd_fixed_param);
            (*((((&raw mut (*(hist_intvl_cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8716296 as u32);
            (*(hist_intvl_cmd)).profile_id = value1;
            (*(hist_intvl_cmd)).value = value2;
            wmi_mtrace((((65538 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
            ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((65538 as i32)) as u32), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), (((386 as i32)) as u32))) as i32);
            if (ret) != 0 {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HIST_INTVL cmd Failed for id %d value %d\0".as_ptr()) as *const u8), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), value1, value2);
                wmi_buf_free(buf);
                return ((ret) as u32);
            }
            break '__kf_sw_1;
        },
        65540 => '__kf_sw_1: {
            len = (((12u64)) as i32);
            buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), (((398 as i32)) as u32));
            if (!(!(buf).is_null())) {
                return (((2 as i32)) as u32);
            }
            profile_enable_cmd = ((qdf_nbuf_data(buf)) as *mut wmi_wlan_profile_enable_profile_id_cmd_fixed_param);
            (*((((&raw mut (*(profile_enable_cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8847368 as u32);
            (*(profile_enable_cmd)).profile_id = value1;
            (*(profile_enable_cmd)).enable = value2;
            wmi_mtrace((((65540 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
            ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((65540 as i32)) as u32), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), (((414 as i32)) as u32))) as i32);
            if (ret) != 0 {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: enable cmd Failed for id %d value %d\0".as_ptr()) as *const u8), ((b"send_fw_profiling_cmd_tlv\0".as_ptr()) as *const u8), value1, value2);
                wmi_buf_free(buf);
                return ((ret) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Invalid profiling command: %u\0".as_ptr()) as *const u8), cmd);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 438
unsafe extern "C" fn send_nat_keepalive_en_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    let mut cmd: *mut WMI_VDEV_IPSEC_NATKEEPALIVE_FILTER_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_IPSEC_NATKEEPALIVE_FILTER_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = (((12u64)) as i32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_nat_keepalive_en_cmd_tlv\0".as_ptr()) as *const u8), (((445 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_VDEV_IPSEC_NATKEEPALIVE_FILTER_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (12845064 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).action = (((1 as i32)) as u32);
    wmi_mtrace((((20495 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20495 as i32)) as u32), ((b"send_nat_keepalive_en_cmd_tlv\0".as_ptr()) as *const u8), (((459 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send NAT keepalive enable command\0".as_ptr()) as *const u8), ((b"send_nat_keepalive_en_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 476
unsafe extern "C" fn fill_multi_client_ll_info(mut cmd: *mut wmi_wlm_config_cmd_fixed_param, mut params: *mut wlm_latency_level_param) {
    (*(cmd)).client_id_bitmask = (*(params)).client_id_bitmask;
    {
        { let __lp = ((&raw mut (*(cmd)).flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(params)).force_reset) & ((1 as u32))))); *__lp = __nv; __nv };
    }
}

// source line 491
unsafe extern "C" fn send_wlm_latency_level_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wlm_latency_level_param) -> u32 {
    let mut cmd: *mut wmi_wlm_config_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wlm_config_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((32u64)) as u32);
    static mut ll: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((100 as i32)) as u32);
__init[1] = (((60 as i32)) as u32);
__init[2] = (((40 as i32)) as u32);
__init[3] = (((20 as i32)) as u32);
__init } };
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_wlm_latency_level_cmd_tlv\0".as_ptr()) as *const u8), (((499 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_wlm_config_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (44695580 as u32);
    (*(cmd)).vdev_id = (((*(params)).vdev_id) as u32);
    (*(cmd)).latency_level = (((*(params)).wlm_latency_level) as u32);
    (*(cmd)).ul_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((*(params)).wlm_latency_level) as isize));
    (*(cmd)).dl_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((*(params)).wlm_latency_level) as isize));
    (*(cmd)).flags = (*(params)).wlm_latency_flags;
    fill_multi_client_ll_info(cmd, params);
    wmi_mtrace((((245761 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((245761 as i32)) as u32), ((b"send_wlm_latency_level_cmd_tlv\0".as_ptr()) as *const u8), (((517 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send setting latency config command\0".as_ptr()) as *const u8), ((b"send_wlm_latency_level_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 535
unsafe extern "C" fn tdls_get_wmi_offchannel_mode(mut tdls_sw_mode: u8) -> u8 {
    let mut off_chan_mode: u8 = 0 as u8;
    match ((((tdls_sw_mode) as i32)) as i128) {
        1 => '__kf_sw_1: {
            off_chan_mode = (0 as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            off_chan_mode = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            off_chan_mode = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"unknown tdls_sw_mode: %d\0".as_ptr()) as *const u8), ((tdls_sw_mode) as i32));
            off_chan_mode = (((1 as i32)) as u8);
        },
    }
    return off_chan_mode;
}

// source line 565
unsafe extern "C" fn tdls_get_wmi_offchannel_bw(mut tdls_off_ch_bw_offset: u16) -> u8 {
    let mut off_chan_bw: u8 = 0 as u8;
    match ((((tdls_off_ch_bw_offset) as i32)) as i128) {
        0 => '__kf_sw_1: {
            off_chan_bw = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        1 | 3 => '__kf_sw_1: {
            off_chan_bw = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            off_chan_bw = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            off_chan_bw = (((8 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"unknown tdls offchannel bw offset: %d\0".as_ptr()) as *const u8), ((tdls_off_ch_bw_offset) as i32));
            off_chan_bw = (((1 as i32)) as u8);
        },
    }
    return off_chan_bw;
}

// source line 600
unsafe extern "C" fn send_set_tdls_offchan_mode_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut chan_switch_params: *mut tdls_channel_switch_params) -> u32 {
    let mut cmd: *mut wmi_tdls_set_offchan_mode_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tdls_set_offchan_mode_cmd_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut src_chan_info: *mut tdls_ch_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_ch_params);
    let mut chan_info: *mut wmi_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_channel);
    let mut i: u16 = 0 as u16;
    let mut len: u16 = (((40u64)) as u16);
    { let __old = len; let __nv = __old.wrapping_add((((((4 as u64)).wrapping_add((((28u64)).wrapping_mul((((*(chan_switch_params)).num_off_channels) as u64)))))) as u16)); len = __nv; __nv };
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_tdls_offchan_mode_cmd_tlv\0".as_ptr()) as *const u8), (((614 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_tdls_set_offchan_mode_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (23003172 as u32);
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(chan_switch_params)).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(chan_switch_params)).peer_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(chan_switch_params)).peer_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(chan_switch_params)).peer_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(chan_switch_params)).peer_mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(chan_switch_params)).peer_mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).vdev_id = (*(chan_switch_params)).vdev_id;
    (*(cmd)).offchan_mode = ((tdls_get_wmi_offchannel_mode((*(chan_switch_params)).tdls_sw_mode)) as u32);
    (*(cmd)).is_peer_responder = (((*(chan_switch_params)).is_responder) as u32);
    (*(cmd)).offchan_freq = (*(chan_switch_params)).tdls_off_chan_freq;
    (*(cmd)).offchan_num = (((*(chan_switch_params)).tdls_off_ch) as u32);
    (*(cmd)).offchan_bw_bitmap = ((tdls_get_wmi_offchannel_bw((((*(chan_switch_params)).tdls_off_ch_bw_offset) as u16))) as u32);
    (*(cmd)).offchan_oper_class = (((*(chan_switch_params)).oper_class) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Peer MAC Addr mac_addr31to0: 0x%x, mac_addr47to32: 0x%x\0".as_ptr()) as *const u8), ((*(cmd)).peer_macaddr).mac_addr31to0, ((*(cmd)).peer_macaddr).mac_addr47to32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id: %d, off channel mode: %d, off channel Num: %d, off channel frequency: %u off channel offset: 0x%x, is_peer_responder: %d, operating class: %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).offchan_mode, (*(cmd)).offchan_num, (*(cmd)).offchan_freq, (*(cmd)).offchan_bw_bitmap, (*(cmd)).is_peer_responder, (*(cmd)).offchan_oper_class);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((40u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((28u64)).wrapping_mul((((*(chan_switch_params)).num_off_channels) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    chan_info = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut wmi_channel);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(chan_switch_params)).num_off_channels) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(chan_info)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (5242904 as u32);
            src_chan_info = (((((((&raw mut (*(chan_switch_params)).allowed_off_channels)) as *mut tdls_ch_params)).wrapping_offset((i) as isize))) as *mut tdls_ch_params);
            (*(chan_info)).mhz = (*(src_chan_info)).ch_freq;
            (*(chan_info)).band_center_freq1 = (*(chan_info)).mhz;
            (*(chan_info)).band_center_freq2 = (0 as u32);
            if wlan_reg_is_24ghz_ch_freq((*(chan_info)).mhz) {
                { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4294967232 as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4294967232 as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            }
            if (*(src_chan_info)).dfs_set {
                { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((128 as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (*(chan_info)).reg_info_2)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4294902015 as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(chan_info)).reg_info_2)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(src_chan_info)).pwr) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (*(chan_info)).reg_info_1)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4278255615 as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(chan_info)).reg_info_1)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(src_chan_info)).pwr) as i32)) & ((255 as i32)))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"chan[%d] = %u TX power:%d DFS[%d]\0".as_ptr()) as *const u8), ((i) as i32), (*(chan_info)).mhz, (((*(src_chan_info)).pwr) as i32), (((*(src_chan_info)).dfs_set) as i32));
            { let __old = chan_info; let __nv = (__old).wrapping_offset(1); chan_info = __nv; __old };
        }
    }
    wmi_mtrace((((131075 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, ((len) as u32), (((131075 as i32)) as u32), ((b"send_set_tdls_offchan_mode_cmd_tlv\0".as_ptr()) as *const u8), (((689 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send tdls off chan command\0".as_ptr()) as *const u8), ((b"send_set_tdls_offchan_mode_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 707
unsafe extern "C" fn send_update_fw_tdls_state_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut tdls_param: *mut tdls_info, mut tdls_state: u32) -> u32 {
    let mut cmd: *mut wmi_tdls_set_state_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tdls_set_state_cmd_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u16 = (((68u64)) as u16);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_update_fw_tdls_state_cmd_tlv\0".as_ptr()) as *const u8), (((716 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_tdls_set_state_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (13107264 as u32);
    (*(cmd)).vdev_id = (*(tdls_param)).vdev_id;
    (*(cmd)).state = tdls_state;
    (*(cmd)).notification_interval_ms = (*(tdls_param)).notification_interval_ms;
    (*(cmd)).tx_discovery_threshold = (*(tdls_param)).tx_discovery_threshold;
    (*(cmd)).tx_teardown_threshold = (*(tdls_param)).tx_teardown_threshold;
    (*(cmd)).rssi_teardown_threshold = (*(tdls_param)).rssi_teardown_threshold;
    (*(cmd)).rssi_delta = (*(tdls_param)).rssi_delta;
    (*(cmd)).tdls_options = (*(tdls_param)).tdls_options;
    (*(cmd)).tdls_peer_traffic_ind_window = (*(tdls_param)).peer_traffic_ind_window;
    (*(cmd)).tdls_peer_traffic_response_timeout_ms = (*(tdls_param)).peer_traffic_response_timeout;
    (*(cmd)).tdls_puapsd_mask = (*(tdls_param)).puapsd_mask;
    (*(cmd)).tdls_puapsd_inactivity_time_ms = (*(tdls_param)).puapsd_inactivity_time;
    (*(cmd)).tdls_puapsd_rx_frame_threshold = (*(tdls_param)).puapsd_rx_frame_threshold;
    (*(cmd)).teardown_notification_ms = (*(tdls_param)).teardown_notification_ms;
    (*(cmd)).tdls_peer_kickout_threshold = (*(tdls_param)).tdls_peer_kickout_threshold;
    (*(cmd)).tdls_discovery_wake_timeout = (*(tdls_param)).tdls_discovery_wake_timeout;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev %d tdls_state: %d, state: %d, notification_interval_ms: %d, tx_discovery_threshold: %d, tx_teardown_threshold: %d, rssi_teardown_threshold: %d, rssi_delta: %d, tdls_options: 0x%x, tdls_peer_traffic_ind_window: %d, tdls_peer_traffic_response_timeout: %d, tdls_puapsd_mask: 0x%x, tdls_puapsd_inactivity_time: %d, tdls_puapsd_rx_frame_threshold: %d, teardown_notification_ms: %d, tdls_peer_kickout_threshold: %d, tdls_discovery_wake_timeout: %d\0".as_ptr()) as *const u8), (*(tdls_param)).vdev_id, tdls_state, (*(cmd)).state, (*(cmd)).notification_interval_ms, (*(cmd)).tx_discovery_threshold, (*(cmd)).tx_teardown_threshold, (*(cmd)).rssi_teardown_threshold, (*(cmd)).rssi_delta, (*(cmd)).tdls_options, (*(cmd)).tdls_peer_traffic_ind_window, (*(cmd)).tdls_peer_traffic_response_timeout_ms, (*(cmd)).tdls_puapsd_mask, (*(cmd)).tdls_puapsd_inactivity_time_ms, (*(cmd)).tdls_puapsd_rx_frame_threshold, (*(cmd)).teardown_notification_ms, (*(cmd)).tdls_peer_kickout_threshold, (*(cmd)).tdls_discovery_wake_timeout);
    wmi_mtrace((((131073 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, ((len) as u32), (((131073 as i32)) as u32), ((b"send_update_fw_tdls_state_cmd_tlv\0".as_ptr()) as *const u8), (((781 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send tdls set state command\0".as_ptr()) as *const u8), ((b"send_update_fw_tdls_state_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 799
unsafe extern "C" fn send_update_tdls_peer_state_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut peer_state: *mut tdls_peer_update_state, mut ch_mhz: *mut u32) -> u32 {
    let mut in_peer_cap: *mut tdls_peer_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer_params);
    let mut in_chan_info: *mut tdls_ch_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_ch_params);
    let mut cmd: *mut wmi_tdls_peer_update_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tdls_peer_update_cmd_fixed_param);
    let mut peer_cap: *mut wmi_tdls_peer_capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tdls_peer_capabilities);
    let mut chan_info: *mut wmi_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_channel);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut len: i32 = (((112 as u64)) as i32);
    in_peer_cap = (((&raw mut (*(peer_state)).peer_cap)) as *mut tdls_peer_params);
    { let __old = len; let __nv = __old.wrapping_add((((((4 as u64)).wrapping_add((((28u64)).wrapping_mul((((*(in_peer_cap)).peer_chanlen) as u64)))))) as i32)); len = __nv; __nv };
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_update_tdls_peer_state_cmd_tlv\0".as_ptr()) as *const u8), (((818 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((buf_ptr) as *mut wmi_tdls_peer_update_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (13172764 as u32);
    (*(cmd)).vdev_id = (*(peer_state)).vdev_id;
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).peer_state = (*(peer_state)).peer_state;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id: %d, peermac: %pM, peer_macaddr.mac_addr31to0: 0x%x, peer_macaddr.mac_addr47to32: 0x%x, peer_state: %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8), ((*(cmd)).peer_macaddr).mac_addr31to0, ((*(cmd)).peer_macaddr).mac_addr47to32, (*(cmd)).peer_state);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((32u64)) as isize); buf_ptr = __nv; __nv };
    peer_cap = ((buf_ptr) as *mut wmi_tdls_peer_capabilities);
    (*((((&raw mut (*(peer_cap)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (13303884 as u32);
    if ((((((((*(in_peer_cap)).peer_uapsd_queue) as i32)) & ((8 as i32)))) >> (((3 as i32)) as u32))) != 0 {
        { let __lp = ((&raw mut (*(peer_cap)).peer_qos)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((((*(in_peer_cap)).peer_uapsd_queue) as i32)) & ((4 as i32)))) >> (((2 as i32)) as u32))) != 0 {
        { let __lp = ((&raw mut (*(peer_cap)).peer_qos)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((((*(in_peer_cap)).peer_uapsd_queue) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) != 0 {
        { let __lp = ((&raw mut (*(peer_cap)).peer_qos)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(in_peer_cap)).peer_uapsd_queue) as i32)) & ((1 as i32)))) != 0 {
        { let __lp = ((&raw mut (*(peer_cap)).peer_qos)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(peer_cap)).peer_qos)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(in_peer_cap)).peer_max_sp) as i32)) & ((3 as i32)))) << (((5 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    (*(peer_cap)).buff_sta_support = (((*(in_peer_cap)).peer_buff_sta_support) as u32);
    (*(peer_cap)).off_chan_support = (((*(in_peer_cap)).peer_off_chan_support) as u32);
    (*(peer_cap)).peer_curr_operclass = (((*(in_peer_cap)).peer_curr_operclass) as u32);
    (*(peer_cap)).self_curr_operclass = (((*(in_peer_cap)).opclass_for_prefoffchan) as u32);
    (*(peer_cap)).peer_chan_len = (((*(in_peer_cap)).peer_chanlen) as u32);
    (*(peer_cap)).peer_operclass_len = (((*(in_peer_cap)).peer_oper_classlen) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"peer_operclass_len: %d\0".as_ptr()) as *const u8), (*(peer_cap)).peer_operclass_len);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(peer_cap)).peer_operclass)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(in_peer_cap)).peer_oper_class)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(peer_cap)).peer_operclass)) as *mut u8)) as *mut core::ffi::c_void), (32 as i32));
    (*(peer_cap)).is_peer_responder = (((*(in_peer_cap)).is_peer_responder) as u32);
    (*(peer_cap)).pref_offchan_freq = (*(in_peer_cap)).pref_offchan_freq;
    (*(peer_cap)).pref_offchan_num = (((*(in_peer_cap)).pref_off_channum) as u32);
    (*(peer_cap)).pref_offchan_bw = (((*(in_peer_cap)).pref_off_chan_bandwidth) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"peer_qos: 0x%x, buff_sta_support: %d, off_chan_support: %d, peer_curr_operclass: %d, self_curr_operclass: %d, peer_chan_len: %d, peer_operclass_len: %d, is_peer_responder: %d, pref_offchan_num: %d, pref_offchan_bw: %d, pref_offchan_freq: %u\0".as_ptr()) as *const u8), (*(peer_cap)).peer_qos, (*(peer_cap)).buff_sta_support, (*(peer_cap)).off_chan_support, (*(peer_cap)).peer_curr_operclass, (*(peer_cap)).self_curr_operclass, (*(peer_cap)).peer_chan_len, (*(peer_cap)).peer_operclass_len, (*(peer_cap)).is_peer_responder, (*(peer_cap)).pref_offchan_num, (*(peer_cap)).pref_offchan_bw, (*(peer_cap)).pref_offchan_freq);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((80u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((28u64)).wrapping_mul((((*(in_peer_cap)).peer_chanlen) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    chan_info = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut wmi_channel);
    in_chan_info = (((&raw mut (*(in_peer_cap)).peer_chan)) as *mut tdls_ch_params);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((((*(in_peer_cap)).peer_chanlen) as u32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(chan_info)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (5242904 as u32);
            (*(chan_info)).mhz = (*(ch_mhz).wrapping_offset((i) as isize));
            (*(chan_info)).band_center_freq1 = (*(chan_info)).mhz;
            (*(chan_info)).band_center_freq2 = (0 as u32);
            __qdf_trace_noop((((49 as i32)) as u32), ((b"chan[%d] = %u\0".as_ptr()) as *const u8), i, (*(chan_info)).mhz);
            if (*(in_chan_info)).dfs_set {
                {
                    { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((128 as u32))); *__lp = __nv; __nv };
                }
                __qdf_trace_noop((((49 as i32)) as u32), ((b"chan_freq[%d] DFS[%d]\0".as_ptr()) as *const u8), (*(in_chan_info)).ch_freq, (((*(in_chan_info)).dfs_set) as i32));
            }
            if (((*(chan_info)).mhz) < ((((3000 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4294967232 as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4294967232 as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(chan_info)).info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (*(chan_info)).reg_info_2)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4294902015 as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(chan_info)).reg_info_2)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(in_chan_info)).pwr) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (*(chan_info)).reg_info_1)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4278255615 as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(chan_info)).reg_info_1)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(in_chan_info)).pwr) as i32)) & ((255 as i32)))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Channel TX power[%d] = %u: %d\0".as_ptr()) as *const u8), i, (*(chan_info)).mhz, (((*(in_chan_info)).pwr) as i32));
            { let __old = chan_info; let __nv = (__old).wrapping_offset(1); chan_info = __nv; __old };
            { let __old = in_chan_info; let __nv = (__old).wrapping_offset(1); in_chan_info = __nv; __old };
        }
    }
    wmi_mtrace((((131074 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, ((len) as u32), (((131074 as i32)) as u32), ((b"send_update_tdls_peer_state_cmd_tlv\0".as_ptr()) as *const u8), (((941 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send tdls peer update state command\0".as_ptr()) as *const u8), ((b"send_update_tdls_peer_state_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 958
unsafe extern "C" fn extract_vdev_tdls_ev_param_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut param: *mut tdls_event_info) -> u32 {
    let mut param_buf: *mut WMI_TDLS_PEER_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TDLS_PEER_EVENTID_param_tlvs);
    let mut evt: *mut wmi_tdls_peer_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tdls_peer_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_TDLS_PEER_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL param_buf\0".as_ptr()) as *const u8), ((b"extract_vdev_tdls_ev_param_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    evt = (*(param_buf)).fixed_param;
    qdf_mem_zero(((param) as *mut core::ffi::c_void), (((16u64)) as u32));
    (*(param)).vdev_id = (((*(evt)).vdev_id) as u8);
    {
        (*((((&raw mut ((*(param)).peermac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(evt)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(param)).peermac).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(evt)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(param)).peermac).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(evt)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(param)).peermac).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(evt)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(param)).peermac).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(evt)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(param)).peermac).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(evt)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    match (((*(evt)).peer_status) as i128) {
        0 => '__kf_sw_1: {
            (*(param)).message_type = (0 as u16);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(param)).message_type = (((1 as i32)) as u16);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(param)).message_type = (((2 as i32)) as u16);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(param)).message_type = (((3 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Discarding unknown tdls event %d from target\0".as_ptr()) as *const u8), ((b"extract_vdev_tdls_ev_param_tlv\0".as_ptr()) as *const u8), (*(evt)).peer_status);
            return (((4 as i32)) as u32);
        },
    }
    match (((*(evt)).peer_reason) as i128) {
        0 => '__kf_sw_2: {
            (*(param)).peer_reason = (0 as u32);
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            (*(param)).peer_reason = (((1 as i32)) as u32);
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            (*(param)).peer_reason = (((2 as i32)) as u32);
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            (*(param)).peer_reason = (((6 as i32)) as u32);
            break '__kf_sw_2;
        },
        4 => '__kf_sw_2: {
            (*(param)).peer_reason = (((3 as i32)) as u32);
            break '__kf_sw_2;
        },
        5 => '__kf_sw_2: {
            (*(param)).peer_reason = (((4 as i32)) as u32);
            break '__kf_sw_2;
        },
        6 => '__kf_sw_2: {
            (*(param)).peer_reason = (((5 as i32)) as u32);
            break '__kf_sw_2;
        },
        7 => '__kf_sw_2: {
            (*(param)).peer_reason = (((7 as i32)) as u32);
            break '__kf_sw_2;
        },
        8 => '__kf_sw_2: {
            (*(param)).peer_reason = (((8 as i32)) as u32);
            break '__kf_sw_2;
        },
        9 => '__kf_sw_2: {
            (*(param)).peer_reason = (((9 as i32)) as u32);
            break '__kf_sw_2;
        },
        10 => '__kf_sw_2: {
            (*(param)).peer_reason = (((10 as i32)) as u32);
            break '__kf_sw_2;
        },
        11 => '__kf_sw_2: {
            (*(param)).peer_reason = (((11 as i32)) as u32);
            break '__kf_sw_2;
        },
        12 => '__kf_sw_2: {
            (*(param)).peer_reason = (((12 as i32)) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown reason %d in tdls event %d from target\0".as_ptr()) as *const u8), ((b"extract_vdev_tdls_ev_param_tlv\0".as_ptr()) as *const u8), (*(evt)).peer_reason, (*(evt)).peer_status);
            return (((4 as i32)) as u32);
        },
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"tdls event, peer: %pM, type: 0x%x, reason: %d, vdev: %d\0".as_ptr()) as *const u8), (((&raw mut ((*(param)).peermac).bytes)) as *mut u8), (((*(param)).message_type) as i32), (*(param)).peer_reason, (((*(param)).vdev_id) as i32));
    return (0 as u32);
}

// source line 1051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_tdls_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_set_tdls_offchan_mode_cmd = Some(send_set_tdls_offchan_mode_cmd_tlv);
    (*(ops)).send_update_fw_tdls_state_cmd = Some(send_update_fw_tdls_state_cmd_tlv);
    (*(ops)).send_update_tdls_peer_state_cmd = Some(send_update_tdls_peer_state_cmd_tlv);
    (*(ops)).extract_vdev_tdls_ev_param = Some(extract_vdev_tdls_ev_param_tlv);
}

// source line 1075
unsafe extern "C" fn send_process_set_ie_info_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut ie_info: *mut vdev_ie_info_param) -> u32 {
    let mut cmd: *mut wmi_vdev_set_ie_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_set_ie_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut ie_len_aligned: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    ie_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(ie_info)).length) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
    len = (((((28 as u64)).wrapping_add(((ie_len_aligned) as u64)))) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_process_set_ie_info_cmd_tlv\0".as_ptr()) as *const u8), (((1088 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    qdf_mem_zero(((buf_ptr) as *mut core::ffi::c_void), len);
    cmd = ((buf_ptr) as *mut wmi_vdev_set_ie_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (26411028 as u32);
    (*(cmd)).vdev_id = (*(ie_info)).vdev_id;
    (*(cmd)).ie_id = (*(ie_info)).ie_id;
    (*(cmd)).ie_len = (*(ie_info)).length;
    (*(cmd)).band = (*(ie_info)).band;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"IE:%d of size:%d sent for vdev:%d\0".as_ptr()) as *const u8), (*(ie_info)).ie_id, (*(ie_info)).length, (*(ie_info)).vdev_id);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((24u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((ie_len_aligned) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(ie_info)).data) as *const core::ffi::c_void), (*(cmd)).ie_len);
    wmi_mtrace((((20499 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((20499 as i32)) as u32), ((b"send_process_set_ie_info_cmd_tlv\0".as_ptr()) as *const u8), (((1119 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set IE command ret = %d\0".as_ptr()) as *const u8), ((b"send_process_set_ie_info_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 1135
unsafe extern "C" fn send_set_base_macaddr_indicate_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut custom_addr: *mut u8) -> u32 {
    let mut cmd: *mut wmi_pdev_set_base_macaddr_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_base_macaddr_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut err: i32 = 0 as i32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((16u64)) as u32), ((b"send_set_base_macaddr_indicate_cmd_tlv\0".as_ptr()) as *const u8), (((1142 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_pdev_set_base_macaddr_cmd_fixed_param);
    qdf_mem_zero(((cmd) as *mut core::ffi::c_void), (((16u64)) as u32));
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (11272204 as u32);
    {
        (*((((&raw mut (*(cmd)).base_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*(custom_addr).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*(custom_addr).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*(custom_addr).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(custom_addr).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).base_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*(custom_addr).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*(custom_addr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, (((255 as i32)) as u32));
    wmi_mtrace((((16397 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    err = ((wmi_unified_cmd_send_fl(wmi_handle, buf, (((16u64)) as u32), (((16397 as i32)) as u32), ((b"send_set_base_macaddr_indicate_cmd_tlv\0".as_ptr()) as *const u8), (((1161 as i32)) as u32))) as i32);
    if (err) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set_base_macaddr cmd\0".as_ptr()) as *const u8), ((b"send_set_base_macaddr_indicate_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1174
unsafe extern "C" fn wmi_get_wmi_reject_ap_type(mut reject_ap_type: u32) -> u32 {
    match ((reject_ap_type) as i128) {
        0 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1193
unsafe extern "C" fn wmi_get_reject_reason(mut reject_reason: u32) -> u32 {
    match ((reject_reason) as i128) {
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
            return (((17 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        17 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1237
unsafe extern "C" fn wmi_update_mlo_info(mut chan_list: *mut wmi_pdev_bssid_disallow_list_config_param, mut reject_list: *mut reject_ap_config_params) {
    {
        (*((((&raw mut (*(chan_list)).mld)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (((*(reject_list)).reject_mlo_ap_config_param).mld_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (((*(reject_list)).reject_mlo_ap_config_param).mld_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (((*(reject_list)).reject_mlo_ap_config_param).mld_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (((*(reject_list)).reject_mlo_ap_config_param).mld_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(chan_list)).mld)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (((*(reject_list)).reject_mlo_ap_config_param).mld_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (((*(reject_list)).reject_mlo_ap_config_param).mld_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(chan_list)).ml_failed_link_combo_count = ((((*(reject_list)).reject_mlo_ap_config_param).tried_link_count) as u32);
    qdf_mem_copy((((((&raw mut (*(chan_list)).ml_failed_links_combo_bitmap)) as *mut [u32; 10])) as *mut core::ffi::c_void), (((((&raw mut ((*(reject_list)).reject_mlo_ap_config_param).tried_links)) as *mut u32)) as *const core::ffi::c_void), (((((((*(chan_list)).ml_failed_link_combo_count) as u64)).wrapping_mul((2u64)))) as u32));
}

// source line 1256
unsafe extern "C" fn send_reject_ap_list_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut reject_params: *mut reject_ap_params) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut list_tlv_len: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut chan_list_fp: *mut wmi_pdev_dsm_filter_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_dsm_filter_fixed_param);
    let mut chan_list: *mut wmi_pdev_bssid_disallow_list_config_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_bssid_disallow_list_config_param);
    let mut reject_list: *mut reject_ap_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reject_ap_config_params);
    let mut num_of_reject_bssid: u8 = 0 as u8;
    '__lbl_error: {
        reject_list = (*(reject_params)).bssid_list;
        num_of_reject_bssid = (*(reject_params)).num_of_reject_bssid;
        list_tlv_len = (((((96u64)).wrapping_mul(((num_of_reject_bssid) as u64)))) as u32);
        len = (((((((4u64)).wrapping_add(((list_tlv_len) as u64)))).wrapping_add((4 as u64)))) as u32);
        buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_reject_ap_list_cmd_tlv\0".as_ptr()) as *const u8), (((1272 as i32)) as u32));
        if (!(!(buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        __qdf_trace_noop((((49 as i32)) as u32), ((b"num of reject BSSIDs %d\0".as_ptr()) as *const u8), ((num_of_reject_bssid) as i32));
        buf_ptr = qdf_nbuf_data(buf);
        chan_list_fp = ((buf_ptr) as *mut wmi_pdev_dsm_filter_fixed_param);
        (*((((&raw mut (*(chan_list_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (52887552 as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1179648 as i32)) as u32)) | (((list_tlv_len) & ((((65535 as i32)) as u32)))));
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        chan_list = ((buf_ptr) as *mut wmi_pdev_bssid_disallow_list_config_param);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_of_reject_bssid) as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(chan_list)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (52953180 as u32);
                {
                    (*((((&raw mut (*(chan_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (((*(reject_list).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (((*(reject_list).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (((*(reject_list).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (((*(reject_list).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                    (*((((&raw mut (*(chan_list)).bssid)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (((*(reject_list).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (((*(reject_list).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
                }
                (*(chan_list)).bssid_type = wmi_get_wmi_reject_ap_type(((*(reject_list).wrapping_offset((i) as isize))).reject_ap_type);
                (*(chan_list)).expected_rssi = ((*(reject_list).wrapping_offset((i) as isize))).expected_rssi;
                (*(chan_list)).remaining_disallow_duration = ((*(reject_list).wrapping_offset((i) as isize))).reject_duration;
                (*(chan_list)).reason = wmi_get_reject_reason(((*(reject_list).wrapping_offset((i) as isize))).reject_reason);
                (*(chan_list)).original_timeout = ((*(reject_list).wrapping_offset((i) as isize))).original_timeout;
                (*(chan_list)).timestamp = ((((*(reject_list).wrapping_offset((i) as isize))).received_time) as u32);
                (*(chan_list)).source = ((*(reject_list).wrapping_offset((i) as isize))).source;
                wmi_update_mlo_info(chan_list, ((((reject_list).wrapping_offset((i) as isize))) as *mut reject_ap_config_params));
                { let __old = chan_list; let __nv = (__old).wrapping_offset(1); chan_list = __nv; __old };
            }
        }
        wmi_mtrace((((16440 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
        status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((16440 as i32)) as u32), ((b"send_reject_ap_list_cmd_tlv\0".as_ptr()) as *const u8), (((1314 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_cmd_send WMI_PDEV_DSM_FILTER_CMDID returned Error %d\0".as_ptr()) as *const u8), ((b"send_reject_ap_list_cmd_tlv\0".as_ptr()) as *const u8), status);
            break '__lbl_error;
        }
        return (0 as u32);
    } // label: error
    wmi_buf_free(buf);
    return status;
    0 as u32
}

// source line 1327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_denylist_mgr_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_reject_ap_list_cmd = Some(send_reject_ap_list_cmd_tlv);
}

// source line 1342
unsafe extern "C" fn send_tx_power_per_mcs_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut txpower_adjust_params: *mut tx_power_per_mcs_rate) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut qdf_status: u32 = 0 as u32;
    let mut cmd: *mut wmi_pdev_set_custom_tx_power_per_mcs_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_custom_tx_power_per_mcs_cmd_fixed_param);
    let mut i: i32 = 0 as i32;
    let mut len_aligned: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut txpower_array: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (((64 as u64)) as u32);
    len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(txpower_adjust_params)).txpower_array_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as i32);
    { let __old = len; let __nv = __old.wrapping_add(((len_aligned) as u32)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_tx_power_per_mcs_cmd_tlv\0".as_ptr()) as *const u8), (((1357 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_status = (((2 as i32)) as u32);
        return qdf_status;
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_pdev_set_custom_tx_power_per_mcs_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (81068088 as u32);
    (*(cmd)).pdev_id = (*(txpower_adjust_params)).pdev_id;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cmd)).bitmap_of_2GHz_band)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(txpower_adjust_params)).bitmap_of_2G_band)) as *mut u32)).wrapping_offset((i) as isize));
            __qdf_trace_noop((((49 as i32)) as u32), ((b"2G_band[chain%d]: %d\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(cmd)).bitmap_of_2GHz_band)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(cmd)).bitmap_of_5GHz_band)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(txpower_adjust_params)).bitmap_of_5G_band)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cmd)).bitmap_of_6GHz_band)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(txpower_adjust_params)).bitmap_of_6G_band)) as *mut u32)).wrapping_offset((i) as isize));
            __qdf_trace_noop((((49 as i32)) as u32), ((b"5G_band[chain%d]: %d 6G_band[chain%d]: %d\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(cmd)).bitmap_of_5GHz_band)) as *mut u32)).wrapping_offset((i) as isize)), i, (*((((&raw mut (*(cmd)).bitmap_of_6GHz_band)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    (*(cmd)).txpower_array_len = (*(txpower_adjust_params)).txpower_array_len;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((60u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) | (((len_aligned) & ((65535 as i32)))))) as u32);
    txpower_array = (buf_ptr).wrapping_offset(((4 as u64)) as isize);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cmd)).txpower_array_len))) { break '__kf_loop_3; }
            (*(txpower_array).wrapping_offset((i) as isize)) = (*((((&raw mut (*(txpower_adjust_params)).txpower_array)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"txpower array:\0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), ((txpower_array) as *mut core::ffi::c_void), (((*(txpower_adjust_params)).txpower_array_len) as i32));
    wmi_mtrace((((16469 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    qdf_status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((16469 as i32)) as u32), ((b"send_tx_power_per_mcs_cmd_tlv\0".as_ptr()) as *const u8), (((1403 as i32)) as u32));
    if (((0 as u32)) != (qdf_status)) {
        wmi_buf_free(buf);
    }
    return qdf_status;
}

// source line 1418
unsafe extern "C" fn send_sar_limit_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut sar_limit_params: *mut sar_limit_cmd_params) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut qdf_status: u32 = 0 as u32;
    let mut cmd: *mut wmi_sar_limits_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_sar_limits_cmd_fixed_param);
    let mut i: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wmi_sar_rows_list: *mut wmi_sar_limit_cmd_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_sar_limit_cmd_row);
    let mut sar_rows_list: *mut sar_limit_cmd_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_row);
    let mut len: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_send_sar_limits: {
            len = (((20 as u64)) as u32);
            { let __old = len; let __nv = __old.wrapping_add((((((24u64)).wrapping_mul((((*(sar_limit_params)).num_limit_rows) as u64)))) as u32)); len = __nv; __nv };
            buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_sar_limit_cmd_tlv\0".as_ptr()) as *const u8), (((1431 as i32)) as u32));
            if (!(!(buf).is_null())) {
                qdf_status = (((2 as i32)) as u32);
                break '__lbl_end;
            }
            buf_ptr = qdf_nbuf_data(buf);
            cmd = ((buf_ptr) as *mut wmi_sar_limits_cmd_fixed_param);
            (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (38666252 as u32);
            (*(cmd)).sar_enable = (*(sar_limit_params)).sar_enable;
            (*(cmd)).commit_limits = (*(sar_limit_params)).commit_limits;
            (*(cmd)).num_limit_rows = (*(sar_limit_params)).num_limit_rows;
            __qdf_trace_noop((((49 as i32)) as u32), ((b"no of sar rows = %d, len = %d\0".as_ptr()) as *const u8), (*(sar_limit_params)).num_limit_rows, len);
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
            (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((24u64)).wrapping_mul((((*(sar_limit_params)).num_limit_rows) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
            if (((*(cmd)).num_limit_rows) == ((0 as u32))) {
                break '__lbl_send_sar_limits;
            }
            wmi_sar_rows_list = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut wmi_sar_limit_cmd_row);
            sar_rows_list = (*(sar_limit_params)).sar_limit_row_list;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sar_limit_params)).num_limit_rows))) { break '__kf_loop_1; }
                    (*((((&raw mut (*(wmi_sar_rows_list)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (38731796 as u32);
                    (*(wmi_sar_rows_list)).band_id = (*(sar_rows_list)).band_id;
                    (*(wmi_sar_rows_list)).chain_id = (*(sar_rows_list)).chain_id;
                    (*(wmi_sar_rows_list)).mod_id = (*(sar_rows_list)).mod_id;
                    (*(wmi_sar_rows_list)).limit_value = (*(sar_rows_list)).limit_value;
                    (*(wmi_sar_rows_list)).validity_bitmap = (*(sar_rows_list)).validity_bitmap;
                    __qdf_trace_noop((((49 as i32)) as u32), ((b"row %d, band_id = %d, chain_id = %d, mod_id = %d, limit_value = %d, validity_bitmap = %d\0".as_ptr()) as *const u8), i, (*(wmi_sar_rows_list)).band_id, (*(wmi_sar_rows_list)).chain_id, (*(wmi_sar_rows_list)).mod_id, (*(wmi_sar_rows_list)).limit_value, (*(wmi_sar_rows_list)).validity_bitmap);
                    { let __old = sar_rows_list; let __nv = (__old).wrapping_offset(1); sar_rows_list = __nv; __old };
                    { let __old = wmi_sar_rows_list; let __nv = (__old).wrapping_offset(1); wmi_sar_rows_list = __nv; __old };
                }
            }
        } // label: send_sar_limits
        wmi_mtrace((((167942 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
        qdf_status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((167942 as i32)) as u32), ((b"send_sar_limit_cmd_tlv\0".as_ptr()) as *const u8), (((1482 as i32)) as u32));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_SAR_LIMITS_CMDID\0".as_ptr()) as *const u8), ((b"send_sar_limit_cmd_tlv\0".as_ptr()) as *const u8));
            wmi_buf_free(buf);
        }
    } // label: end
    return qdf_status;
    0 as u32
}

// source line 1493
unsafe extern "C" fn get_sar_limit_cmd_tlv(mut wmi_handle: *mut wmi_unified) -> u32 {
    let mut cmd: *mut wmi_sar_get_limits_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_sar_get_limits_cmd_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    len = (((8u64)) as u32);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"get_sar_limit_cmd_tlv\0".as_ptr()) as *const u8), (((1503 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_sar_get_limits_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (46399492 as u32);
    (*(cmd)).reserved = (0 as u32);
    wmi_mtrace((((167943 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((167943 as i32)) as u32), ((b"get_sar_limit_cmd_tlv\0".as_ptr()) as *const u8), (((1519 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send get SAR limit cmd: %d\0".as_ptr()) as *const u8), ((b"get_sar_limit_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(wmi_buf);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return status;
}

// source line 1539
unsafe extern "C" fn wmi_sar2_result_string(mut result: u32) -> *const u8 {
    match ((result) as i128) {
        0 => '__kf_sw_1: {
            return ((b"WMI_SAR2_SUCCESS\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"WMI_SAR2_INVALID_ANTENNA_INDEX\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"WMI_SAR2_INVALID_TABLE_INDEX\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"WMI_SAR2_STATE_ERROR\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"WMI_SAR2_BDF_NO_TABLE\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown response\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1560
unsafe extern "C" fn extract_sar2_result_event_tlv(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> u32 {
    let mut sar2_fixed_param: *mut wmi_sar2_result_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_sar2_result_event_fixed_param);
    let mut param_buf: *mut WMI_SAR2_RESULT_EVENTID_param_tlvs = ((event) as *mut WMI_SAR2_RESULT_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sar2 result event buffer\0".as_ptr()) as *const u8), ((b"extract_sar2_result_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    sar2_fixed_param = (*(param_buf)).fixed_param;
    if (!(!(sar2_fixed_param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sar2 result event fixed param buffer\0".as_ptr()) as *const u8), ((b"extract_sar2_result_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"SAR2 result: %s\0".as_ptr()) as *const u8), wmi_sar2_result_string((*(sar2_fixed_param)).result));
    return (0 as u32);
}

// source line 1586
unsafe extern "C" fn extract_sar_limit_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut u8, mut event: *mut sar_limit_event) -> u32 {
    let mut fixed_param: *mut wmi_sar_get_limits_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_sar_get_limits_event_fixed_param);
    let mut param_buf: *mut WMI_SAR_GET_LIMITS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_SAR_GET_LIMITS_EVENTID_param_tlvs);
    let mut row_in: *mut wmi_sar_get_limit_event_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_sar_get_limit_event_row);
    let mut row_out: *mut sar_limit_event_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_event_row);
    let mut row: u32 = 0 as u32;
    if (!(!(evt_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: input event is NULL\0".as_ptr()) as *const u8), ((b"extract_sar_limit_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(event).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: output event is NULL\0".as_ptr()) as *const u8), ((b"extract_sar_limit_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    param_buf = ((evt_buf) as *mut WMI_SAR_GET_LIMITS_EVENTID_param_tlvs);
    fixed_param = (*(param_buf)).fixed_param;
    if (!(!(fixed_param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fixed param\0".as_ptr()) as *const u8), ((b"extract_sar_limit_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(event)).sar_enable = (*(fixed_param)).sar_enable;
    (*(event)).num_limit_rows = (*(fixed_param)).num_limit_rows;
    if (((*(event)).num_limit_rows) > ((*(param_buf)).num_sar_get_limits)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Num rows %d exceeds sar_get_limits rows len %d\0".as_ptr()) as *const u8), ((b"extract_sar_limit_event_tlv\0".as_ptr()) as *const u8), (*(event)).num_limit_rows, (*(param_buf)).num_sar_get_limits);
        return (((4 as i32)) as u32);
    }
    if (((*(event)).num_limit_rows) > ((((64 as i32)) as u32))) {
        {
            {
            }
        }
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Num rows %d exceeds max of %d\0".as_ptr()) as *const u8), ((b"extract_sar_limit_event_tlv\0".as_ptr()) as *const u8), (*(event)).num_limit_rows, (64 as i32));
        (*(event)).num_limit_rows = (((64 as i32)) as u32);
    }
    row_in = (*(param_buf)).sar_get_limits;
    if (!(!(row_in).is_null())) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"sar_get_limits is NULL\0".as_ptr()) as *const u8));
    } else {
        row_out = (((((((&raw mut (*(event)).sar_limit_row)) as *mut sar_limit_event_row)).wrapping_offset(((0 as i32)) as isize))) as *mut sar_limit_event_row);
        {
            row = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = row; let __nv = (__old).wrapping_add(1); row = __nv; __old }; }
                if !(((row) < ((*(event)).num_limit_rows))) { break '__kf_loop_1; }
                (*(row_out)).band_id = (*(row_in)).band_id;
                (*(row_out)).chain_id = (*(row_in)).chain_id;
                (*(row_out)).mod_id = (*(row_in)).mod_id;
                (*(row_out)).limit_value = (*(row_in)).limit_value;
                { let __old = row_out; let __nv = (__old).wrapping_offset(1); row_out = __nv; __old };
                { let __old = row_in; let __nv = (__old).wrapping_offset(1); row_in = __nv; __old };
            }
        }
    }
    return (0 as u32);
}

// source line 1655
unsafe extern "C" fn send_set_del_pmkid_cache_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut pmk_info: *mut wmi_unified_pmk_cache) -> u32 {
    let mut cmd: *mut wmi_pdev_update_pmk_cache_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_update_pmk_cache_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pmksa: *mut wmi_pmk_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pmk_cache);
    let mut len: u32 = 0 as u32;
    '__lbl_send_cmd: {
        len = (((16u64)) as u32);
        if (!(!(pmk_info).is_null())) {
            return (((4 as i32)) as u32);
        }
        if (!((*(pmk_info)).is_flush_all)) {
            { let __old = len; let __nv = __old.wrapping_add((((152 as u64)) as u32)); len = __nv; __nv };
        }
        buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_set_del_pmkid_cache_cmd_tlv\0".as_ptr()) as *const u8), (((1671 as i32)) as u32));
        if (!(!(buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        buf_ptr = qdf_nbuf_data(buf);
        cmd = ((buf_ptr) as *mut wmi_pdev_update_pmk_cache_cmd_fixed_param);
        (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (43843596 as u32);
        (*(cmd)).vdev_id = (((*(pmk_info)).vdev_id) as u32);
        if (*(pmk_info)).is_flush_all {
            (*(cmd)).op_flag = (((1 as i32)) as u32);
            (*(cmd)).num_cache = (0 as u32);
            break '__lbl_send_cmd;
        }
        (*(cmd)).num_cache = (((1 as i32)) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179796 as u64)) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        pmksa = ((buf_ptr) as *mut wmi_pmk_cache);
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (43909264 as u32);
        (*(pmksa)).pmk_len = (*(pmk_info)).pmk_len;
        qdf_mem_copy((((((&raw mut (*(pmksa)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pmk_info)).pmk)) as *mut u8)) as *const core::ffi::c_void), (*(pmksa)).pmk_len);
        (*(pmksa)).pmkid_len = (*(pmk_info)).pmkid_len;
        qdf_mem_copy((((((&raw mut (*(pmksa)).pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pmk_info)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (*(pmksa)).pmkid_len);
        qdf_mem_copy((((((&raw mut (*(pmksa)).bssid)) as *mut _wmi_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(pmk_info)).bssid)) as *mut wmi_host_mac_addr)) as *const core::ffi::c_void), (((8u64)) as u32));
        ((*(pmksa)).ssid).ssid_len = ((((*(pmk_info)).ssid).length) as u32);
        qdf_mem_copy((((((&raw mut ((*(pmksa)).ssid).ssid)) as *mut [u32; 8])) as *mut core::ffi::c_void), (((((&raw mut ((*(pmk_info)).ssid).ssid)) as *mut [u8; 32])) as *const core::ffi::c_void), ((*(pmksa)).ssid).ssid_len);
        (*(pmksa)).cache_id = (*(pmk_info)).cache_id;
        (*(pmksa)).cat_flag = (*(pmk_info)).cat_flag;
        (*(pmksa)).action_flag = (*(pmk_info)).action_flag;
    } // label: send_cmd
    wmi_mtrace((((16430 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((16430 as i32)) as u32), ((b"send_set_del_pmkid_cache_cmd_tlv\0".as_ptr()) as *const u8), (((1719 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set del pmkid cache command %d\0".as_ptr()) as *const u8), ((b"send_set_del_pmkid_cache_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
    0 as u32
}

// source line 1737
unsafe extern "C" fn send_del_ts_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut ac: u8) -> u32 {
    let mut cmd: *mut wmi_vdev_wmm_delts_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_wmm_delts_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = (((12u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_del_ts_cmd_tlv\0".as_ptr()) as *const u8), (((1744 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_wmm_delts_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (12976136 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).ac = ((ac) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Delts vdev:%d, ac:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).ac);
    wmi_mtrace((((20492 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20492 as i32)) as u32), ((b"send_del_ts_cmd_tlv\0".as_ptr()) as *const u8), (((1759 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev DELTS command\0".as_ptr()) as *const u8), ((b"send_del_ts_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1779
unsafe extern "C" fn send_aggr_qos_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut aggr_qos_rsp_msg: *mut aggr_add_ts_param) -> u32 {
    let mut i: i32 = (0 as i32);
    let mut cmd: *mut wmi_vdev_wmm_addts_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_wmm_addts_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = (((20u64)) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((((((1 as i32)) << ((i) as u32))) & ((((*(aggr_qos_rsp_msg)).tspecIdx) as i32)))) != 0 {
                (*((((&raw mut (*(aggr_qos_rsp_msg)).status)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_aggr_qos_cmd_tlv\0".as_ptr()) as *const u8), (((1798 as i32)) as u32));
                if (!(!(buf).is_null())) {
                    return (((2 as i32)) as u32);
                }
                cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_wmm_addts_cmd_fixed_param);
                (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (12910608 as u32);
                (*(cmd)).vdev_id = (((*(aggr_qos_rsp_msg)).vdev_id) as u32);
                (*(cmd)).ac = (((if ((((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*((((&raw mut (*(aggr_qos_rsp_msg)).tspec)) as *mut mac_tspec_ie)).wrapping_offset((i) as isize))).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((0 as i32)))) || (((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*((((&raw mut (*(aggr_qos_rsp_msg)).tspec)) as *mut mac_tspec_ie)).wrapping_offset((i) as isize))).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((3 as i32))))) { (0 as i32) } else { (if ((((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*((((&raw mut (*(aggr_qos_rsp_msg)).tspec)) as *mut mac_tspec_ie)).wrapping_offset((i) as isize))).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((1 as i32)))) || (((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*((((&raw mut (*(aggr_qos_rsp_msg)).tspec)) as *mut mac_tspec_ie)).wrapping_offset((i) as isize))).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((2 as i32))))) { (1 as i32) } else { (if ((((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*((((&raw mut (*(aggr_qos_rsp_msg)).tspec)) as *mut mac_tspec_ie)).wrapping_offset((i) as isize))).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((4 as i32)))) || (((((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*((((&raw mut (*(aggr_qos_rsp_msg)).tspec)) as *mut mac_tspec_ie)).wrapping_offset((i) as isize))).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as i32)) == ((5 as i32))))) { (2 as i32) } else { (3 as i32) }) }) })) as u32);
                (*(cmd)).medium_time_us = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(aggr_qos_rsp_msg)).tspec)) as *mut mac_tspec_ie)).wrapping_offset((i) as isize))).mediumTime)) as *const u16)) as i32)).wrapping_mul((32 as i32)))) as u32);
                (*(cmd)).downgrade_type = (0 as u32);
                __qdf_trace_noop((((49 as i32)) as u32), ((b"Addts vdev:%d, ac:%d, mediumTime:%d downgrade_type:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).ac, (*(cmd)).medium_time_us, (*(cmd)).downgrade_type);
                wmi_mtrace((((20491 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
                if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20491 as i32)) as u32), ((b"send_aggr_qos_cmd_tlv\0".as_ptr()) as *const u8), (((1820 as i32)) as u32))) != 0 {
                    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev ADDTS command\0".as_ptr()) as *const u8), ((b"send_aggr_qos_cmd_tlv\0".as_ptr()) as *const u8));
                    (*((((&raw mut (*(aggr_qos_rsp_msg)).status)) as *mut u32)).wrapping_offset((i) as isize)) = (((16 as i32)) as u32);
                    wmi_buf_free(buf);
                    return (((16 as i32)) as u32);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 1840
unsafe extern "C" fn send_add_ts_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut msg: *mut add_ts_param) -> u32 {
    let mut cmd: *mut wmi_vdev_wmm_addts_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_wmm_addts_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = (((20u64)) as i32);
    (*(msg)).status = (0 as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_add_ts_cmd_tlv\0".as_ptr()) as *const u8), (((1849 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_wmm_addts_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (12910608 as u32);
    (*(cmd)).vdev_id = (((*(msg)).vdev_id) as u32);
    (*(cmd)).ac = ((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut ((*(msg)).tspec).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc))) as u32);
    (*(cmd)).medium_time_us = ((((((core::ptr::read_unaligned(((&raw mut ((*(msg)).tspec).mediumTime)) as *const u16)) as i32)).wrapping_mul((32 as i32)))) as u32);
    (*(cmd)).downgrade_type = (((1 as i32)) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Addts vdev:%d, ac:%d, mediumTime:%d, downgrade_type:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).ac, (*(cmd)).medium_time_us, (*(cmd)).downgrade_type);
    wmi_mtrace((((20491 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20491 as i32)) as u32), ((b"send_add_ts_cmd_tlv\0".as_ptr()) as *const u8), (((1867 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev ADDTS command\0".as_ptr()) as *const u8), ((b"send_add_ts_cmd_tlv\0".as_ptr()) as *const u8));
        (*(msg)).status = (((16 as i32)) as u32);
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1885
unsafe extern "C" fn send_process_add_periodic_tx_ptrn_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut pattern: *mut periodic_tx_pattern, mut vdev_id: u8) -> u32 {
    let mut cmd: *mut WMI_ADD_PROACTIVE_ARP_RSP_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ADD_PROACTIVE_ARP_RSP_PATTERN_CMD_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ptrn_len: u32 = 0 as u32;
    let mut ptrn_len_aligned: u32 = 0 as u32;
    let mut j: i32 = 0 as i32;
    ptrn_len = (((*(pattern)).ucPtrnSize) as u32);
    ptrn_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = ((((ptrn_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
    len = (((((24 as u64)).wrapping_add(((ptrn_len_aligned) as u64)))) as u32);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_process_add_periodic_tx_ptrn_cmd_tlv\0".as_ptr()) as *const u8), (((1902 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(wmi_buf);
    cmd = ((buf_ptr) as *mut WMI_ADD_PROACTIVE_ARP_RSP_PATTERN_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (16711696 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).pattern_id = (((*(pattern)).ucPtrnId) as u32);
    (*(cmd)).timeout = (*(pattern)).usPtrnIntervalMs;
    (*(cmd)).length = (((*(pattern)).ucPtrnSize) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((ptrn_len_aligned) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(pattern)).ucPattern)) as *mut u8)) as *const core::ffi::c_void), ptrn_len);
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((((*(pattern)).ucPtrnSize) as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Add Ptrn: %02x\0".as_ptr()) as *const u8), (((((*(buf_ptr).wrapping_offset((j) as isize))) as i32)) & ((255 as i32))));
        }
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Add ptrn id: %d vdev_id: %d\0".as_ptr()) as *const u8), (*(cmd)).pattern_id, (*(cmd)).vdev_id);
    wmi_mtrace((((94210 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((94210 as i32)) as u32), ((b"send_process_add_periodic_tx_ptrn_cmd_tlv\0".as_ptr()) as *const u8), (((1934 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add pattern set state command\0".as_ptr()) as *const u8), ((b"send_process_add_periodic_tx_ptrn_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1950
unsafe extern "C" fn send_process_del_periodic_tx_ptrn_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut pattern_id: u8) -> u32 {
    let mut cmd: *mut WMI_DEL_PROACTIVE_ARP_RSP_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_DEL_PROACTIVE_ARP_RSP_PATTERN_CMD_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((12u64)) as u32);
    wmi_buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_process_del_periodic_tx_ptrn_cmd_tlv\0".as_ptr()) as *const u8), (((1960 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut WMI_DEL_PROACTIVE_ARP_RSP_PATTERN_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (16777224 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).pattern_id = ((pattern_id) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Del ptrn id: %d vdev_id: %d\0".as_ptr()) as *const u8), (*(cmd)).pattern_id, (*(cmd)).vdev_id);
    wmi_mtrace((((94211 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, wmi_buf, len, (((94211 as i32)) as u32), ((b"send_process_del_periodic_tx_ptrn_cmd_tlv\0".as_ptr()) as *const u8), (((1980 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send del pattern command\0".as_ptr()) as *const u8), ((b"send_process_del_periodic_tx_ptrn_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1995
unsafe extern "C" fn send_set_auto_shutdown_timer_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut timer_val: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wmi_auto_sh_cmd: *mut wmi_host_auto_shutdown_cfg_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_auto_shutdown_cfg_cmd_fixed_param);
    let mut len: i32 = (((8u64)) as i32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Set WMI_HOST_AUTO_SHUTDOWN_CFG_CMDID:TIMER_VAL=%d\0".as_ptr()) as *const u8), timer_val);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_auto_shutdown_timer_cmd_tlv\0".as_ptr()) as *const u8), (((2007 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    wmi_auto_sh_cmd = ((buf_ptr) as *mut wmi_host_auto_shutdown_cfg_cmd_fixed_param);
    (*(wmi_auto_sh_cmd)).timer_value = timer_val;
    (*((((&raw mut (*(wmi_auto_sh_cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (17891332 as u32);
    wmi_mtrace((((118795 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((118795 as i32)) as u32), ((b"send_set_auto_shutdown_timer_cmd_tlv\0".as_ptr()) as *const u8), (((2024 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_HOST_AUTO_SHUTDOWN_CFG_CMDID Err %d\0".as_ptr()) as *const u8), ((b"send_set_auto_shutdown_timer_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 2040
unsafe extern "C" fn send_set_led_flashing_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut flashing: *mut flashing_req_params) -> u32 {
    let mut cmd: *mut wmi_set_led_flashing_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_set_led_flashing_cmd_fixed_param);
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = (((20u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_led_flashing_cmd_tlv\0".as_ptr()) as *const u8), (((2049 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_set_led_flashing_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (23068688 as u32);
    (*(cmd)).pattern_id = (*(flashing)).pattern_id;
    (*(cmd)).led_x0 = (*(flashing)).led_x0;
    (*(cmd)).led_x1 = (*(flashing)).led_x1;
    wmi_mtrace((((16401 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((16401 as i32)) as u32), ((b"send_set_led_flashing_cmd_tlv\0".as_ptr()) as *const u8), (((2065 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_cmd_send WMI_PEER_SET_PARAM_CMD returned Error %d\0".as_ptr()) as *const u8), ((b"send_set_led_flashing_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 2081
unsafe extern "C" fn send_process_ch_avoid_update_cmd_tlv(mut wmi_handle: *mut wmi_unified) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ch_avoid_update_fp: *mut wmi_chan_avoid_update_cmd_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_chan_avoid_update_cmd_param);
    let mut len: i32 = (((4u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_process_ch_avoid_update_cmd_tlv\0".as_ptr()) as *const u8), (((2089 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    ch_avoid_update_fp = ((buf_ptr) as *mut wmi_chan_avoid_update_cmd_param);
    (*((((&raw mut (*(ch_avoid_update_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (18087936 as u32);
    wmi_mtrace((((167938 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((167938 as i32)) as u32), ((b"send_process_ch_avoid_update_cmd_tlv\0".as_ptr()) as *const u8), (((2103 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_cmd_send WMITLV_TABLE_WMI_CHAN_AVOID_UPDATE returned Error %d\0".as_ptr()) as *const u8), ((b"send_process_ch_avoid_update_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 2133
unsafe extern "C" fn send_pdev_set_pcl_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut msg: *mut wmi_pcl_chan_weights) -> u32 {
    let mut cmd: *mut wmi_pdev_set_pcl_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_pcl_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmd_args: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut chan_len: u32 = (*(msg)).saved_num_chan;
    len = (((((16 as u64)).wrapping_add(((((chan_len) as u64)).wrapping_mul((4u64)))))) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_pdev_set_pcl_cmd_tlv\0".as_ptr()) as *const u8), (((2147 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_pdev_set_pcl_cmd_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (33685512 as u32);
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, (((255 as i32)) as u32));
    (*(cmd)).num_chan = chan_len;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | (((((((chan_len) as u64)).wrapping_mul((4u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    cmd_args = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (chan_len))) { break '__kf_loop_1; }
            (*(cmd_args).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(msg)).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize))) as u32);
        }
    }
    wmi_mtrace((((16413 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((16413 as i32)) as u32), ((b"send_pdev_set_pcl_cmd_tlv\0".as_ptr()) as *const u8), (((2170 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_PDEV_SET_PCL_CMDID\0".as_ptr()) as *const u8), ((b"send_pdev_set_pcl_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2189
unsafe extern "C" fn send_pdev_set_dual_mac_config_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut msg: *mut policy_mgr_dual_mac_config) -> u32 {
    let mut cmd: *mut wmi_pdev_set_mac_config_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_mac_config_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = (((16u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_pdev_set_dual_mac_config_cmd_tlv\0".as_ptr()) as *const u8), (((2198 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_pdev_set_mac_config_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (33816588 as u32);
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, (((255 as i32)) as u32));
    (*(cmd)).concurrent_scan_config_bits = (*(msg)).scan_config;
    (*(cmd)).fw_mode_config_bits = (*(msg)).fw_mode_config;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"scan_config:%x fw_mode_config:%x\0".as_ptr()) as *const u8), (*(msg)).scan_config, (*(msg)).fw_mode_config);
    wmi_mtrace((((16415 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    if (wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((16415 as i32)) as u32), ((b"send_pdev_set_dual_mac_config_cmd_tlv\0".as_ptr()) as *const u8), (((2219 as i32)) as u32))) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_PDEV_SET_MAC_CONFIG_CMDID\0".as_ptr()) as *const u8), ((b"send_pdev_set_dual_mac_config_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_policy_mgr_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_pdev_set_dual_mac_config_cmd = Some(send_pdev_set_dual_mac_config_cmd_tlv);
}

// source line 2245
unsafe extern "C" fn send_adapt_dwelltime_params_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut dwelltime_params: *mut wmi_adaptive_dwelltime_params) -> u32 {
    let mut dwell_param: *mut wmi_scan_adaptive_dwell_config_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_scan_adaptive_dwell_config_fixed_param);
    let mut cmd: *mut wmi_scan_adaptive_dwell_parameters_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_scan_adaptive_dwell_parameters_tlv);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut err: i32 = 0 as i32;
    let mut len: i32 = (((12u64)) as i32);
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((20u64)) as i32)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_adapt_dwelltime_params_cmd_tlv\0".as_ptr()) as *const u8), (((2258 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    dwell_param = ((buf_ptr) as *mut wmi_scan_adaptive_dwell_config_fixed_param);
    (*((((&raw mut (*(dwell_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (35127304 as u32);
    (*(dwell_param)).enable = (((*(dwelltime_params)).is_enabled) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179668 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    cmd = ((buf_ptr) as *mut wmi_scan_adaptive_dwell_parameters_tlv);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (35061776 as u32);
    (*(cmd)).default_adaptive_dwell_mode = (*(dwelltime_params)).dwelltime_mode;
    (*(cmd)).adapative_lpf_weight = (((*(dwelltime_params)).lpf_weight) as u32);
    (*(cmd)).passive_monitor_interval_ms = (((*(dwelltime_params)).passive_mon_intval) as u32);
    (*(cmd)).wifi_activity_threshold_pct = (((*(dwelltime_params)).wifi_act_threshold) as u32);
    wmi_mtrace((((12295 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    err = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((12295 as i32)) as u32), ((b"send_adapt_dwelltime_params_cmd_tlv\0".as_ptr()) as *const u8), (((2288 as i32)) as u32))) as i32);
    if (err) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send adapt dwelltime cmd err=%d\0".as_ptr()) as *const u8), ((b"send_adapt_dwelltime_params_cmd_tlv\0".as_ptr()) as *const u8), err);
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2306
unsafe extern "C" fn send_dbs_scan_sel_params_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut dbs_scan_params: *mut wmi_dbs_scan_sel_params) -> u32 {
    let mut dbs_scan_param: *mut wmi_scan_dbs_duty_cycle_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_scan_dbs_duty_cycle_fixed_param);
    let mut cmd: *mut wmi_scan_dbs_duty_cycle_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_scan_dbs_duty_cycle_tlv_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut err: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut len: i32 = (((12u64)) as i32);
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((((((*(dbs_scan_params)).num_clients) as u64)).wrapping_mul((16u64)))) as i32)); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_dbs_scan_sel_params_cmd_tlv\0".as_ptr()) as *const u8), (((2321 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    dbs_scan_param = ((buf_ptr) as *mut wmi_scan_dbs_duty_cycle_fixed_param);
    (*((((&raw mut (*(dbs_scan_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (42467336 as u32);
    (*(dbs_scan_param)).num_clients = (*(dbs_scan_params)).num_clients;
    (*(dbs_scan_param)).pdev_id = (*(dbs_scan_params)).pdev_id;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((16u64)).wrapping_mul((((*(dbs_scan_params)).num_clients) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    buf_ptr = (buf_ptr).wrapping_offset(((((((4 as u64)) as u8)) as i32)) as isize);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(dbs_scan_params)).num_clients))) { break '__kf_loop_1; }
            cmd = ((buf_ptr) as *mut wmi_scan_dbs_duty_cycle_tlv_param);
            (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (42532876 as u32);
            (*(cmd)).module_id = (*((((&raw mut (*(dbs_scan_params)).module_id)) as *mut u32)).wrapping_offset((i) as isize));
            (*(cmd)).num_dbs_scans = (*((((&raw mut (*(dbs_scan_params)).num_dbs_scans)) as *mut u32)).wrapping_offset((i) as isize));
            (*(cmd)).num_non_dbs_scans = (*((((&raw mut (*(dbs_scan_params)).num_non_dbs_scans)) as *mut u32)).wrapping_offset((i) as isize));
            buf_ptr = (buf_ptr).wrapping_offset(((((((16u64)) as u8)) as i32)) as isize);
        }
    }
    wmi_mtrace((((12296 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    err = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((12296 as i32)) as u32), ((b"send_dbs_scan_sel_params_cmd_tlv\0".as_ptr()) as *const u8), (((2354 as i32)) as u32));
    if (((0 as u32)) != (err)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send dbs scan selection cmd err=%d\0".as_ptr()) as *const u8), ((b"send_dbs_scan_sel_params_cmd_tlv\0".as_ptr()) as *const u8), err);
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2371
unsafe extern "C" fn send_set_arp_stats_req_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut req_buf: *mut set_arp_stats) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wmi_set_arp: *mut wmi_vdev_set_arp_stats_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_set_arp_stats_cmd_fixed_param);
    let mut wmi_set_connect_stats: *mut wmi_vdev_set_connectivity_check_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_set_connectivity_check_stats);
    '__lbl_error: {
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        len = (((20u64)) as i32);
        if ((*(req_buf)).pkt_type_bitmap) != 0 {
            { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add((((20u64)) as i32)); len = __nv; __nv };
        }
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_set_arp_stats_req_cmd_tlv\0".as_ptr()) as *const u8), (((2385 as i32)) as u32));
        if (!(!(buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        buf_ptr = qdf_nbuf_data(buf);
        wmi_set_arp = ((buf_ptr) as *mut wmi_vdev_set_arp_stats_cmd_fixed_param);
        (*((((&raw mut (*(wmi_set_arp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (41418768 as u32);
        (*(wmi_set_arp)).vdev_id = (*(req_buf)).vdev_id;
        (*(wmi_set_arp)).set_clr = (((*(req_buf)).flag) as u32);
        (*(wmi_set_arp)).pkt_type = (((*(req_buf)).pkt_type) as u32);
        (*(wmi_set_arp)).ipv4 = (*(req_buf)).ip_addr;
        __qdf_trace_noop((((49 as i32)) as u32), ((b"NUD Stats: vdev_id %u set_clr %u pkt_type:%u ipv4 %u\0".as_ptr()) as *const u8), (*(wmi_set_arp)).vdev_id, (*(wmi_set_arp)).set_clr, (*(wmi_set_arp)).pkt_type, (*(wmi_set_arp)).ipv4);
        if ((*(req_buf)).pkt_type_bitmap) != 0 {
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
            (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179668 as u64)) as u32);
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
            wmi_set_connect_stats = ((buf_ptr) as *mut wmi_vdev_set_connectivity_check_stats);
            (*((((&raw mut (*(wmi_set_connect_stats)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (46792720 as u32);
            (*(wmi_set_connect_stats)).pkt_type_bitmap = (*(req_buf)).pkt_type_bitmap;
            (*(wmi_set_connect_stats)).tcp_src_port = (*(req_buf)).tcp_src_port;
            (*(wmi_set_connect_stats)).tcp_dst_port = (*(req_buf)).tcp_dst_port;
            (*(wmi_set_connect_stats)).icmp_ipv4 = (*(req_buf)).icmp_ipv4;
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Connectivity Stats: pkt_type_bitmap %u tcp_src_port:%u tcp_dst_port %u icmp_ipv4 %u\0".as_ptr()) as *const u8), (*(wmi_set_connect_stats)).pkt_type_bitmap, (*(wmi_set_connect_stats)).tcp_src_port, (*(wmi_set_connect_stats)).tcp_dst_port, (*(wmi_set_connect_stats)).icmp_ipv4);
        }
        wmi_mtrace((((20508 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
        status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20508 as i32)) as u32), ((b"send_set_arp_stats_req_cmd_tlv\0".as_ptr()) as *const u8), (((2443 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_SET_ARP_STATS_CMDID failed, Error %d\0".as_ptr()) as *const u8), ((b"send_set_arp_stats_req_cmd_tlv\0".as_ptr()) as *const u8), status);
            break '__lbl_error;
        }
        __qdf_trace_noop((((49 as i32)) as u32), ((b"set arp stats flag=%d, vdev=%d\0".as_ptr()) as *const u8), (((*(req_buf)).flag) as i32), (*(req_buf)).vdev_id);
        return (0 as u32);
    } // label: error
    wmi_buf_free(buf);
    return status;
    0 as u32
}

// source line 2465
unsafe extern "C" fn send_get_arp_stats_req_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut req_buf: *mut get_arp_stats) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut len: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut get_arp_stats: *mut wmi_vdev_get_arp_stats_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_arp_stats_cmd_fixed_param);
    '__lbl_error: {
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        len = (((8u64)) as i32);
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_get_arp_stats_req_cmd_tlv\0".as_ptr()) as *const u8), (((2475 as i32)) as u32));
        if (!(!(buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        buf_ptr = qdf_nbuf_data(buf);
        get_arp_stats = ((buf_ptr) as *mut wmi_vdev_get_arp_stats_cmd_fixed_param);
        (*((((&raw mut (*(get_arp_stats)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (41484292 as u32);
        (*(get_arp_stats)).vdev_id = (*(req_buf)).vdev_id;
        __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev=%d\0".as_ptr()) as *const u8), (*(req_buf)).vdev_id);
        wmi_mtrace((((20509 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
        status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20509 as i32)) as u32), ((b"send_get_arp_stats_req_cmd_tlv\0".as_ptr()) as *const u8), (((2495 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_GET_ARP_STATS_CMDID failed, Error %d\0".as_ptr()) as *const u8), ((b"send_get_arp_stats_req_cmd_tlv\0".as_ptr()) as *const u8), status);
            break '__lbl_error;
        }
        return (0 as u32);
    } // label: error
    wmi_buf_free(buf);
    return status;
    0 as u32
}

// source line 2517
unsafe extern "C" fn send_peer_unmap_conf_cmd_tlv(mut wmi: *mut wmi_unified, mut vdev_id: u8, mut peer_id_cnt: u32, mut peer_id_list: *mut u16) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_ids: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cmd: *mut wmi_peer_unmap_response_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_unmap_response_cmd_fixed_param);
    let mut peer_id_list_len: u32 = 0 as u32;
    let mut len: u32 = (((4u64)) as u32);
    let mut status: u32 = 0 as u32;
    if (((!((peer_id_cnt) != 0))) || ((!(!(peer_id_list).is_null())))) {
        return (((16 as i32)) as u32);
    }
    { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); len = __nv; __nv };
    peer_id_list_len = ((((((peer_id_cnt) as u64)).wrapping_mul((4u64)))) as u32);
    { let __old = len; let __nv = __old.wrapping_add(peer_id_list_len); len = __nv; __nv };
    buf = wmi_buf_alloc_fl(wmi, len, ((b"send_peer_unmap_conf_cmd_tlv\0".as_ptr()) as *const u8), (((2540 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"send_peer_unmap_conf_cmd_tlv\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_peer_unmap_response_cmd_fixed_param);
    buf_ptr = qdf_nbuf_data(buf);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (50921472 as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1048576 as i32)) as u32)) | (((peer_id_list_len) & ((((65535 as i32)) as u32)))));
    peer_ids = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (peer_id_cnt))) { break '__kf_loop_1; }
            (*(peer_ids).wrapping_offset((i) as isize)) = (((*(peer_id_list).wrapping_offset((i) as isize))) as u32);
        }
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id %d peer_id_cnt %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), peer_id_cnt);
    wmi_mtrace((((24605 as i32)) as u32), ((vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi, buf, len, (((24605 as i32)) as u32), ((b"send_peer_unmap_conf_cmd_tlv\0".as_ptr()) as *const u8), (((2568 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send peer unmap conf command: Err[%d]\0".as_ptr()) as *const u8), ((b"send_peer_unmap_conf_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
        return status;
    }
    return (0 as u32);
}

// source line 2579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_sta_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_set_sta_sa_query_param_cmd = Some(send_set_sta_sa_query_param_cmd_tlv);
    (*(ops)).send_set_sta_keep_alive_cmd = Some(send_set_sta_keep_alive_cmd_tlv);
    (*(ops)).send_vdev_set_gtx_cfg_cmd = Some(send_vdev_set_gtx_cfg_cmd_tlv);
    (*(ops)).send_process_dhcp_ind_cmd = Some(send_process_dhcp_ind_cmd_tlv);
    (*(ops)).send_get_link_speed_cmd = Some(send_get_link_speed_cmd_tlv);
    (*(ops)).send_fw_profiling_cmd = Some(send_fw_profiling_cmd_tlv);
    (*(ops)).send_nat_keepalive_en_cmd = Some(send_nat_keepalive_en_cmd_tlv);
    (*(ops)).send_wlm_latency_level_cmd = Some(send_wlm_latency_level_cmd_tlv);
    (*(ops)).send_process_set_ie_info_cmd = Some(send_process_set_ie_info_cmd_tlv);
    (*(ops)).send_set_base_macaddr_indicate_cmd = Some(send_set_base_macaddr_indicate_cmd_tlv);
    (*(ops)).send_tx_power_per_mcs_cmd = Some(send_tx_power_per_mcs_cmd_tlv);
    (*(ops)).send_sar_limit_cmd = Some(send_sar_limit_cmd_tlv);
    (*(ops)).get_sar_limit_cmd = Some(get_sar_limit_cmd_tlv);
    (*(ops)).extract_sar_limit_event = Some(extract_sar_limit_event_tlv);
    (*(ops)).extract_sar2_result_event = Some(extract_sar2_result_event_tlv);
    (*(ops)).send_set_del_pmkid_cache_cmd = Some(send_set_del_pmkid_cache_cmd_tlv);
    (*(ops)).send_del_ts_cmd = Some(send_del_ts_cmd_tlv);
    (*(ops)).send_aggr_qos_cmd = Some(send_aggr_qos_cmd_tlv);
    (*(ops)).send_add_ts_cmd = Some(send_add_ts_cmd_tlv);
    (*(ops)).send_process_add_periodic_tx_ptrn_cmd = Some(send_process_add_periodic_tx_ptrn_cmd_tlv);
    (*(ops)).send_process_del_periodic_tx_ptrn_cmd = Some(send_process_del_periodic_tx_ptrn_cmd_tlv);
    (*(ops)).send_set_auto_shutdown_timer_cmd = Some(send_set_auto_shutdown_timer_cmd_tlv);
    (*(ops)).send_set_led_flashing_cmd = Some(send_set_led_flashing_cmd_tlv);
    (*(ops)).send_process_ch_avoid_update_cmd = Some(send_process_ch_avoid_update_cmd_tlv);
    (*(ops)).send_pdev_set_pcl_cmd = Some(send_pdev_set_pcl_cmd_tlv);
    (*(ops)).send_adapt_dwelltime_params_cmd = Some(send_adapt_dwelltime_params_cmd_tlv);
    (*(ops)).send_dbs_scan_sel_params_cmd = Some(send_dbs_scan_sel_params_cmd_tlv);
    (*(ops)).send_set_arp_stats_req_cmd = Some(send_set_arp_stats_req_cmd_tlv);
    (*(ops)).send_get_arp_stats_req_cmd = Some(send_get_arp_stats_req_cmd_tlv);
    (*(ops)).send_peer_unmap_conf_cmd = Some(send_peer_unmap_conf_cmd_tlv);
    wmi_tdls_attach_tlv(wmi_handle);
    wmi_policy_mgr_attach_tlv(wmi_handle);
    wmi_denylist_mgr_attach_tlv(wmi_handle);
}

