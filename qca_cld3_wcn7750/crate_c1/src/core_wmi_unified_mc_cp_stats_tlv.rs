// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_mc_cp_stats_tlv
// Source: qcom/opensource/wlan/qcacld-3.0/components/wmi/src/wmi_unified_mc_cp_stats_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
unsafe extern "C" fn extract_per_chain_rssi_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut rssi_stats: *mut wmi_host_per_chain_rssi_stats) -> u32 {
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fw_rssi_stats: *mut wmi_rssi_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rssi_stats);
    let mut rssi_event: *mut wmi_per_chain_rssi_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_per_chain_rssi_stats);
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    if (!(!(evt_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: evt_buf is null\0".as_ptr()) as *const u8), ((b"extract_per_chain_rssi_stats_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    rssi_event = (*(param_buf)).chain_stats;
    if ((index) >= ((*(rssi_event)).num_per_chain_rssi_stats)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid index: %u\0".as_ptr()) as *const u8), ((b"extract_per_chain_rssi_stats_tlv\0".as_ptr()) as *const u8), index);
        return (((4 as i32)) as u32);
    }
    data = (((((((rssi_event).wrapping_offset(((1 as i32)) as isize))) as *mut wmi_per_chain_rssi_stats)) as *mut u8)).wrapping_offset(((4 as u64)) as isize);
    fw_rssi_stats = ((((((data) as *mut wmi_rssi_stats)).wrapping_offset((index) as isize))) as *mut wmi_rssi_stats);
    if (((*(fw_rssi_stats)).vdev_id) >= ((((6 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    (*(rssi_stats)).vdev_id = (*(fw_rssi_stats)).vdev_id;
    qdf_mem_copy((((((&raw mut (*(rssi_stats)).rssi_avg_beacon)) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (*(fw_rssi_stats)).rssi_avg_beacon)) as *mut i32)) as *const core::ffi::c_void), (((32u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(rssi_stats)).rssi_avg_data)) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (*(fw_rssi_stats)).rssi_avg_data)) as *mut i32)) as *const core::ffi::c_void), (((32u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(rssi_stats)).peer_macaddr)) as *mut wmi_host_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(fw_rssi_stats)).peer_macaddr)) as *mut _wmi_mac_addr)) as *const core::ffi::c_void), (((8u64)) as u32));
    return (0 as u32);
}

// source line 83
unsafe extern "C" fn extract_peer_adv_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut peer_adv_stats: *mut wmi_host_peer_adv_stats) -> u32 {
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    let mut adv_stats: *mut wmi_peer_extd2_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_extd2_stats);
    let mut i: i32 = 0 as i32;
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    adv_stats = (*(param_buf)).peer_extd2_stats;
    if (!(!(adv_stats).is_null())) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"no peer_adv stats in event buffer\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(param_buf)).num_peer_extd2_stats))) { break '__kf_loop_1; }
            {
                (*((((&raw mut ((*(peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut ((*(adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut ((*(adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut ((*(adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut ((*(adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut ((*(adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut ((*(peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut ((*(adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
            ((*(peer_adv_stats).wrapping_offset((i) as isize))).fcs_count = ((*(adv_stats).wrapping_offset((i) as isize))).rx_fcs_err;
            ((*(peer_adv_stats).wrapping_offset((i) as isize))).rx_bytes = ((((((((*(adv_stats).wrapping_offset((i) as isize))).rx_bytes_u32) as u64)) << (((32 as i32)) as u32))) | (((((*(adv_stats).wrapping_offset((i) as isize))).rx_bytes_l32) as u64)));
            ((*(peer_adv_stats).wrapping_offset((i) as isize))).rx_count = ((*(adv_stats).wrapping_offset((i) as isize))).rx_mpdus;
        }
    }
    return (0 as u32);
}

// source line 123
unsafe extern "C" fn extract_mib_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut mib_stats: *mut mib_stats_metrics) -> u32 {
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    let mut ev_param: *mut wmi_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_stats_event_fixed_param);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ev: *mut wmi_mib_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mib_stats);
    let mut ev_extd: *mut wmi_mib_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mib_extd_stats);
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    ev_param = (*(param_buf)).fixed_param;
    data = (*(param_buf)).data;
    ev = (((((((data).wrapping_offset(((((((*(ev_param)).num_pdev_stats) as u64)).wrapping_mul((240u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_vdev_stats) as u64)).wrapping_mul((164u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_peer_stats) as u64)).wrapping_mul((20u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_bcnflt_stats) as u64)).wrapping_mul((24u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_chan_stats) as u64)).wrapping_mul((20u64)))) as isize)) as *mut wmi_mib_stats);
    qdf_mem_zero(((mib_stats) as *mut core::ffi::c_void), (((176u64)) as u32));
    ((*(mib_stats)).mib_counters).tx_frags = (*(ev)).tx_mpdu_grp_frag_cnt;
    ((*(mib_stats)).mib_counters).group_tx_frames = (*(ev)).tx_msdu_grp_frm_cnt;
    ((*(mib_stats)).mib_counters).failed_cnt = (*(ev)).tx_msdu_fail_cnt;
    ((*(mib_stats)).mib_counters).rx_frags = (*(ev)).rx_mpdu_frag_cnt;
    ((*(mib_stats)).mib_counters).group_rx_frames = (*(ev)).rx_msdu_grp_frm_cnt;
    ((*(mib_stats)).mib_counters).fcs_error_cnt = (*(ev)).rx_mpdu_fcs_err;
    ((*(mib_stats)).mib_counters).tx_frames = (*(ev)).tx_msdu_frm_cnt;
    ((*(mib_stats)).mib_mac_statistics).retry_cnt = (*(ev)).tx_msdu_retry_cnt;
    ((*(mib_stats)).mib_mac_statistics).frame_dup_cnt = (*(ev)).rx_frm_dup_cnt;
    ((*(mib_stats)).mib_mac_statistics).rts_success_cnt = (*(ev)).tx_rts_success_cnt;
    ((*(mib_stats)).mib_mac_statistics).rts_fail_cnt = (*(ev)).tx_rts_fail_cnt;
    ((*(mib_stats)).mib_qos_counters).qos_tx_frag_cnt = (*(ev)).tx_Qos_mpdu_grp_frag_cnt;
    ((*(mib_stats)).mib_qos_counters).qos_retry_cnt = (*(ev)).tx_Qos_msdu_retry_UP;
    ((*(mib_stats)).mib_qos_counters).qos_failed_cnt = (*(ev)).tx_Qos_msdu_fail_UP;
    ((*(mib_stats)).mib_qos_counters).qos_frame_dup_cnt = (*(ev)).rx_Qos_frm_dup_cnt_UP;
    ((*(mib_stats)).mib_qos_counters).qos_rts_success_cnt = (*(ev)).tx_Qos_rts_success_cnt_UP;
    ((*(mib_stats)).mib_qos_counters).qos_rts_fail_cnt = (*(ev)).tx_Qos_rts_fail_cnt_UP;
    ((*(mib_stats)).mib_qos_counters).qos_rx_frag_cnt = (*(ev)).rx_Qos_mpdu_frag_cnt_UP;
    ((*(mib_stats)).mib_qos_counters).qos_tx_frame_cnt = (*(ev)).tx_Qos_msdu_frm_cnt_UP;
    ((*(mib_stats)).mib_qos_counters).qos_discarded_frame_cnt = (*(ev)).rx_Qos_msdu_discard_cnt_UP;
    ((*(mib_stats)).mib_qos_counters).qos_mpdu_rx_cnt = (*(ev)).rx_Qos_mpdu_cnt;
    ((*(mib_stats)).mib_qos_counters).qos_retries_rx_cnt = (*(ev)).rx_Qos_mpdu_retryBit_cnt;
    ((*(mib_stats)).mib_rsna_stats).tkip_icv_err = (*(ev)).rsna_TKIP_icv_err_cnt;
    ((*(mib_stats)).mib_rsna_stats).tkip_replays = (*(ev)).rsna_TKIP_replay_err_cnt;
    ((*(mib_stats)).mib_rsna_stats).ccmp_decrypt_err = (*(ev)).rsna_CCMP_decrypt_err_cnt;
    ((*(mib_stats)).mib_rsna_stats).ccmp_replays = (*(ev)).rsna_CCMP_replay_err_cnt;
    ((*(mib_stats)).mib_counters_group3).tx_ampdu_cnt = (*(ev)).tx_ampdu_cnt;
    ((*(mib_stats)).mib_counters_group3).tx_mpdus_in_ampdu_cnt = (*(ev)).tx_mpdu_cnt_in_ampdu;
    ((*(mib_stats)).mib_counters_group3).tx_octets_in_ampdu_cnt = (((((*(ev)).tx_octets_in_ampdu).upload).high) as u64);
    ((*(mib_stats)).mib_counters_group3).tx_octets_in_ampdu_cnt = ((((*(mib_stats)).mib_counters_group3).tx_octets_in_ampdu_cnt) << (((32 as i32)) as u32));
    { let __lp = ((&raw mut ((*(mib_stats)).mib_counters_group3).tx_octets_in_ampdu_cnt)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((*(ev)).tx_octets_in_ampdu).upload).low) as u64)); *__lp = __nv; __nv };
    ((*(mib_stats)).mib_counters_group3).ampdu_rx_cnt = (*(ev)).rx_ampdu_cnt;
    ((*(mib_stats)).mib_counters_group3).mpdu_in_rx_ampdu_cnt = (*(ev)).rx_mpdu_cnt_in_ampdu;
    ((*(mib_stats)).mib_counters_group3).rx_octets_in_ampdu_cnt = (((((*(ev)).rx_octets_in_ampdu).upload).rx_octets_in_ampdu_high) as u64);
    ((*(mib_stats)).mib_counters_group3).rx_octets_in_ampdu_cnt = ((((*(mib_stats)).mib_counters_group3).rx_octets_in_ampdu_cnt) << (((32 as i32)) as u32));
    { let __lp = ((&raw mut ((*(mib_stats)).mib_counters_group3).rx_octets_in_ampdu_cnt)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((*(ev)).rx_octets_in_ampdu).upload).rx_octets_in_ampdu_low) as u64)); *__lp = __nv; __nv };
    if ((*(ev_param)).num_mib_extd_stats) != 0 {
        ev_extd = (((((((ev) as *mut u8)).wrapping_offset(((((((*(ev_param)).num_mib_stats) as u64)).wrapping_mul((160u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_bcn_stats) as u64)).wrapping_mul((12u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_peer_extd_stats) as u64)).wrapping_mul((44u64)))) as isize)) as *mut wmi_mib_extd_stats);
        ((*(mib_stats)).mib_mac_statistics).multi_retry_cnt = (*(ev_extd)).tx_msdu_multi_retry_cnt;
        ((*(mib_stats)).mib_mac_statistics).tx_ack_fail_cnt = (*(ev_extd)).tx_ack_fail_cnt;
        ((*(mib_stats)).mib_qos_counters).qos_multi_retry_cnt = (*(ev_extd)).tx_qos_msdu_multi_retry_up;
        ((*(mib_stats)).mib_qos_counters).tx_qos_ack_fail_cnt_up = (*(ev_extd)).tx_qos_ack_fail_cnt_up;
        ((*(mib_stats)).mib_rsna_stats).cmac_icv_err = (*(ev_extd)).rsna_cmac_icv_err_cnt;
        ((*(mib_stats)).mib_rsna_stats).cmac_replays = (*(ev_extd)).rsna_cmac_replay_err_cnt;
        ((*(mib_stats)).mib_counters_group3).rx_ampdu_deli_crc_err_cnt = (*(ev_extd)).rx_ampdu_deli_crc_err_cnt;
    }
    return (0 as u32);
}

// source line 251
unsafe extern "C" fn wmi_cp_stats_attach_mib_stats_tlv(mut ops: *mut wmi_ops) {
    (*(ops)).extract_mib_stats = Some(extract_mib_stats_tlv);
}

// source line 269
unsafe extern "C" fn send_request_peer_stats_info_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut peer_stats_request_params) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut cmd: *mut wmi_request_peer_stats_info_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_request_peer_stats_info_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u16 = (((24u64)) as u16);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_request_peer_stats_info_cmd_tlv\0".as_ptr()) as *const u8), (((277 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_request_peer_stats_info_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (39452692 as u32);
    (*(cmd)).request_type = (*(param)).request_type;
    (*(cmd)).vdev_id = (*(param)).vdev_id;
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(param)).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(param)).peer_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(param)).peer_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(param)).peer_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(param)).peer_mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(param)).peer_mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(cmd)).reset_after_request = (*(param)).reset_after_request;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"PEER STATS REQ VDEV_ID:%d PEER:%pM TYPE:%d RESET:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (((&raw mut (*(param)).peer_mac_addr)) as *mut u8), (*(cmd)).request_type, (*(cmd)).reset_after_request);
    wmi_mtrace((((90124 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((90124 as i32)) as u32), ((b"send_request_peer_stats_info_cmd_tlv\0".as_ptr()) as *const u8), (((298 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send peer stats request to fw =%d\0".as_ptr()) as *const u8), ((b"send_request_peer_stats_info_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return qdf_status_from_os_return(ret);
}

// source line 316
unsafe extern "C" fn extract_peer_stats_count_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut stats_param: *mut wmi_host_stats_event) -> u32 {
    let mut param_buf: *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs);
    let mut ev_param: *mut wmi_peer_stats_info_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_stats_info_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    ev_param = (*(param_buf)).fixed_param;
    if (!(!(ev_param).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((!(((*(param_buf)).num_peer_stats_info) != 0))) || ((((*(param_buf)).num_peer_stats_info) < ((*(ev_param)).num_peers)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: actual num of peers stats info: %d is less than provided peers: %d\0".as_ptr()) as *const u8), ((b"extract_peer_stats_count_tlv\0".as_ptr()) as *const u8), (*(param_buf)).num_peer_stats_info, (*(ev_param)).num_peers);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((5 as i32)) as u32);
    }
    if (!(!(stats_param).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(stats_param)).num_peer_stats_info_ext = (*(ev_param)).num_peers;
    return (0 as u32);
}

// source line 345
unsafe extern "C" fn dump_peer_stats_info(mut stats: *mut wmi_peer_stats_info) {
    let mut mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut i: i32 = 0 as i32;
    {
        (*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(stats)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(stats)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(stats)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(stats)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(stats)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (mac))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(stats)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"mac %pM\0".as_ptr()) as *const u8), (((&raw mut (mac))) as *mut u8));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"tx_bytes %d %d tx_packets %d %d tx_retries %d tx_failed %d\0".as_ptr()) as *const u8), ((*(stats)).tx_bytes).low_32, ((*(stats)).tx_bytes).high_32, ((*(stats)).tx_packets).low_32, ((*(stats)).tx_packets).high_32, (*(stats)).tx_retries, (*(stats)).tx_failed);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"rx_bytes %d %d rx_packets %d %d\0".as_ptr()) as *const u8), ((*(stats)).rx_bytes).low_32, ((*(stats)).rx_bytes).high_32, ((*(stats)).rx_packets).low_32, ((*(stats)).rx_packets).high_32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"tx_rate_code %x rx_rate_code %x tx_rate %x rx_rate %x peer_rssi %d tx_succeed %d\0".as_ptr()) as *const u8), (*(stats)).last_tx_rate_code, (*(stats)).last_rx_rate_code, (*(stats)).last_tx_bitrate_kbps, (*(stats)).last_rx_bitrate_kbps, (*(stats)).peer_rssi, (*(stats)).tx_succeed);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(stats)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((i) as isize))) != 0 {
                __qdf_trace_noop((((49 as i32)) as u32), ((b"chain%d_rssi %d\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(stats)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((i) as isize)));
            }
        }
    }
}

// source line 385
unsafe extern "C" fn extract_peer_tx_pkt_per_mcs_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_stats_info: *mut wmi_host_peer_stats_info) -> u32 {
    let mut param_buf: *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    param_buf = ((evt_buf) as *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs);
    if ((((index).wrapping_add((*(peer_stats_info)).num_tx_rate_counts))) <= ((*(param_buf)).num_tx_rate_counts)) {
        (*(peer_stats_info)).tx_pkt_per_mcs = ((__qdf_mem_malloc((((((*(peer_stats_info)).num_tx_rate_counts) as u64)).wrapping_mul((4u64))), ((b"extract_peer_tx_pkt_per_mcs_tlv\0".as_ptr()) as *const u8), (((398 as i32)) as u32))) as *mut u32);
        if (!(!((*(peer_stats_info)).tx_pkt_per_mcs).is_null())) {
            return (((2 as i32)) as u32);
        }
        {
            { { let __v: i32 = (0 as i32); j = __v; __v }; { let __v: i32 = ((index) as i32); i = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
                if !(((((j) as u32)) < ((*(peer_stats_info)).num_tx_rate_counts))) { break '__kf_loop_1; }
                (*((*(peer_stats_info)).tx_pkt_per_mcs).wrapping_offset((j) as isize)) = (*((*(param_buf)).tx_rate_counts).wrapping_offset((i) as isize));
            }
        }
    } else {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid idx %d curr peer tx_rate_counts %d total tx_rate_count %d\0".as_ptr()) as *const u8), ((b"extract_peer_tx_pkt_per_mcs_tlv\0".as_ptr()) as *const u8), index, (*(peer_stats_info)).num_tx_rate_counts, (*(param_buf)).num_tx_rate_counts);
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 427
unsafe extern "C" fn extract_peer_rx_pkt_per_mcs_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_stats_info: *mut wmi_host_peer_stats_info) -> u32 {
    let mut param_buf: *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    param_buf = ((evt_buf) as *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs);
    if ((((index).wrapping_add((*(peer_stats_info)).num_rx_rate_counts))) <= ((*(param_buf)).num_rx_rate_counts)) {
        (*(peer_stats_info)).rx_pkt_per_mcs = ((__qdf_mem_malloc((((((*(peer_stats_info)).num_rx_rate_counts) as u64)).wrapping_mul((4u64))), ((b"extract_peer_rx_pkt_per_mcs_tlv\0".as_ptr()) as *const u8), (((440 as i32)) as u32))) as *mut u32);
        if (!(!((*(peer_stats_info)).rx_pkt_per_mcs).is_null())) {
            return (((2 as i32)) as u32);
        }
        {
            { { let __v: i32 = (0 as i32); j = __v; __v }; { let __v: i32 = ((index) as i32); i = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
                if !(((((j) as u32)) < ((*(peer_stats_info)).num_rx_rate_counts))) { break '__kf_loop_1; }
                (*((*(peer_stats_info)).rx_pkt_per_mcs).wrapping_offset((j) as isize)) = (*((*(param_buf)).rx_rate_counts).wrapping_offset((i) as isize));
            }
        }
    } else {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid idx %d curr peer rx_rate_counts %d total rx_rate_count %d\0".as_ptr()) as *const u8), ((b"extract_peer_rx_pkt_per_mcs_tlv\0".as_ptr()) as *const u8), index, (*(peer_stats_info)).num_rx_rate_counts, (*(param_buf)).num_rx_rate_counts);
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 468
unsafe extern "C" fn extract_peer_stats_info_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_stats_info: *mut wmi_host_peer_stats_info) -> u32 {
    let mut param_buf: *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs);
    let mut ev_param: *mut wmi_peer_stats_info_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_stats_info_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_PEER_STATS_INFO_EVENTID_param_tlvs);
    ev_param = (*(param_buf)).fixed_param;
    if ((index) < ((*(ev_param)).num_peers)) {
        let mut ev: *mut wmi_peer_stats_info = (((((*(param_buf)).peer_stats_info).wrapping_offset((index) as isize))) as *mut wmi_peer_stats_info);
        let mut i: i32 = 0 as i32;
        dump_peer_stats_info(ev);
        {
            (*((((&raw mut ((*(peer_stats_info)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut ((*(peer_stats_info)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut ((*(peer_stats_info)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut ((*(peer_stats_info)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut ((*(peer_stats_info)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut ((*(peer_stats_info)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        }
        (*(peer_stats_info)).tx_packets = ((*(ev)).tx_packets).low_32;
        (*(peer_stats_info)).tx_bytes = ((((*(ev)).tx_bytes).high_32) as u64);
        { let __lp = ((&raw mut (*(peer_stats_info)).tx_bytes)) as *mut u64; let __old = *__lp; let __nv = (__old << (((32 as i32)) as u32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(peer_stats_info)).tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(ev)).tx_bytes).low_32) as u64)); *__lp = __nv; __nv };
        (*(peer_stats_info)).rx_packets = ((*(ev)).rx_packets).low_32;
        (*(peer_stats_info)).rx_bytes = ((((*(ev)).rx_bytes).high_32) as u64);
        { let __lp = ((&raw mut (*(peer_stats_info)).rx_bytes)) as *mut u64; let __old = *__lp; let __nv = (__old << (((32 as i32)) as u32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(peer_stats_info)).rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*(ev)).rx_bytes).low_32) as u64)); *__lp = __nv; __nv };
        (*(peer_stats_info)).tx_retries = (*(ev)).tx_retries;
        (*(peer_stats_info)).tx_failed = (*(ev)).tx_failed;
        (*(peer_stats_info)).tx_succeed = (*(ev)).tx_succeed;
        (*(peer_stats_info)).peer_rssi = (*(ev)).peer_rssi;
        (*(peer_stats_info)).last_tx_bitrate_kbps = (*(ev)).last_tx_bitrate_kbps;
        (*(peer_stats_info)).last_tx_rate_code = (*(ev)).last_tx_rate_code;
        (*(peer_stats_info)).last_rx_bitrate_kbps = (*(ev)).last_rx_bitrate_kbps;
        (*(peer_stats_info)).last_rx_rate_code = (*(ev)).last_rx_rate_code;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(peer_stats_info)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(ev)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((i) as isize));
            }
        }
        (*(peer_stats_info)).num_tx_rate_counts = (*(ev)).num_tx_rate_counts;
        (*(peer_stats_info)).num_rx_rate_counts = (*(ev)).num_rx_rate_counts;
    }
    return (0 as u32);
}

// source line 524
unsafe extern "C" fn extract_big_data_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut stats: *mut big_data_stats_event) -> u32 {
    let mut param_buf: *mut WMI_VDEV_SEND_BIG_DATA_P2_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_SEND_BIG_DATA_P2_EVENTID_param_tlvs);
    let mut event: *mut wmi_vdev_send_big_data_p2_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_send_big_data_p2_event_fixed_param);
    let mut dp_stats_param_buf: *mut wmi_big_data_dp_stats_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_big_data_dp_stats_tlv_param);
    param_buf = ((evt_buf) as *mut WMI_VDEV_SEND_BIG_DATA_P2_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid buffer\0".as_ptr()) as *const u8), ((b"extract_big_data_stats_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    event = (*(param_buf)).fixed_param;
    if (!(!(event).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid fixed param\0".as_ptr()) as *const u8), ((b"extract_big_data_stats_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dp_stats_param_buf = (*(param_buf)).big_data_dp_stats;
    if (!(!(dp_stats_param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid dp stats param\0".as_ptr()) as *const u8), ((b"extract_big_data_stats_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(stats)).vdev_id = (*(event)).vdev_id;
    (*(stats)).ani_level = (*(event)).ani_level;
    (*(stats)).tsf_out_of_sync = (*(event)).tsf_out_of_sync;
    (*(stats)).last_data_tx_pwr = (*(dp_stats_param_buf)).last_data_tx_pwr;
    (*(stats)).target_power_dsss = (*(dp_stats_param_buf)).target_power_dsss;
    (*(stats)).target_power_ofdm = (*(dp_stats_param_buf)).target_power_ofdm;
    (*(stats)).last_tx_data_rix = (*(dp_stats_param_buf)).last_tx_data_rix;
    (*(stats)).last_tx_data_rate_kbps = (*(dp_stats_param_buf)).last_tx_data_rate_kbps;
    return (0 as u32);
}

// source line 575
unsafe extern "C" fn extract_recv_bcn_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut recv_bcn_stats: *mut wmi_host_recv_bcn_stats) -> u32 {
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    let mut ev: *mut wmi_recv_bcn_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_recv_bcn_stats);
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(!((*(param_buf)).recv_bcn_stats).is_null())) {
        return (((16 as i32)) as u32);
    }
    ev = ((*(param_buf)).recv_bcn_stats).wrapping_offset((index) as isize);
    (*(recv_bcn_stats)).vdev_id = (*(ev)).vdev_id;
    qdf_mem_copy((((((&raw mut (*(recv_bcn_stats)).bcn_history)) as *mut wmi_bcn_his_info)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).bcn_history)) as *mut wmi_bcn_his_info)) as *const core::ffi::c_void), (((80 as u64)) as u32));
    return (0 as u32);
}

// source line 600
unsafe extern "C" fn wmi_attach_big_data_stats_handler(mut ops: *mut wmi_ops) {
    (*(ops)).extract_big_data_stats = Some(extract_big_data_stats_tlv);
}

// source line 610
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_mc_cp_stats_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).extract_per_chain_rssi_stats = Some(extract_per_chain_rssi_stats_tlv);
    (*(ops)).extract_peer_adv_stats = Some(extract_peer_adv_stats_tlv);
    wmi_cp_stats_attach_mib_stats_tlv(ops);
    (*(ops)).send_request_peer_stats_info_cmd = Some(send_request_peer_stats_info_cmd_tlv);
    (*(ops)).extract_peer_stats_count = Some(extract_peer_stats_count_tlv);
    (*(ops)).extract_peer_stats_info = Some(extract_peer_stats_info_tlv);
    (*(ops)).extract_recv_bcn_stats = Some(extract_recv_bcn_stats_tlv);
    (*((*(wmi_handle)).ops)).extract_peer_tx_pkt_per_mcs = Some(extract_peer_tx_pkt_per_mcs_tlv);
    (*((*(wmi_handle)).ops)).extract_peer_rx_pkt_per_mcs = Some(extract_peer_rx_pkt_per_mcs_tlv);
    wmi_attach_big_data_stats_handler(ops);
}

