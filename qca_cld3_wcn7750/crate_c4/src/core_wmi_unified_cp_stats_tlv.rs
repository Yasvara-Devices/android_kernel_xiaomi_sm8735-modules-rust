// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_cp_stats_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_cp_stats_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
unsafe extern "C" fn get_infra_cp_stats_id(mut r#type: u32) -> u32 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((18 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return ((((22 as i32)).wrapping_neg()) as u32);
        },
    }
    0 as u32
}

// source line 64
unsafe extern "C" fn get_infra_cp_stats_action(mut action: u32) -> u32 {
    match ((action) as i128) {
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return ((((22 as i32)).wrapping_neg()) as u32);
        },
    }
    0 as u32
}

// source line 84
unsafe extern "C" fn get_stats_req_twt_dialog_id(mut req: *mut infra_cp_stats_cmd_info) -> u32 {
    return (*(req)).dialog_id;
}

// source line 90
unsafe extern "C" fn wmi_get_converted_twt_get_stats_status(mut tgt_status: u32) -> u32 {
    match ((tgt_status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 105
#[inline(always)]
unsafe extern "C" fn wmi_extract_ctrl_path_twt_stats_tlv(mut tag_buf: *mut core::ffi::c_void, mut param: *mut twt_infra_cp_stats_event) {
    let mut wmi_stats_buf: *mut wmi_ctrl_path_twt_stats_struct = ((tag_buf) as *mut wmi_ctrl_path_twt_stats_struct);
    (*(param)).dialog_id = (*(wmi_stats_buf)).dialog_id;
    (*(param)).status = wmi_get_converted_twt_get_stats_status((*(wmi_stats_buf)).status);
    (*(param)).num_sp_cycles = (*(wmi_stats_buf)).num_sp_cycles;
    (*(param)).avg_sp_dur_us = (*(wmi_stats_buf)).avg_sp_dur_us;
    (*(param)).min_sp_dur_us = (*(wmi_stats_buf)).min_sp_dur_us;
    (*(param)).max_sp_dur_us = (*(wmi_stats_buf)).max_sp_dur_us;
    (*(param)).tx_mpdu_per_sp = (*(wmi_stats_buf)).tx_mpdu_per_sp;
    (*(param)).rx_mpdu_per_sp = (*(wmi_stats_buf)).rx_mpdu_per_sp;
    (*(param)).tx_bytes_per_sp = (*(wmi_stats_buf)).tx_bytes_per_sp;
    (*(param)).rx_bytes_per_sp = (*(wmi_stats_buf)).rx_bytes_per_sp;
    (*(param)).avg_eosp_sp_dur_us = (*(wmi_stats_buf)).avg_eosp_sp_dur_us;
    (*(param)).eosp_sp_count = (*(wmi_stats_buf)).eosp_sp_count;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"dialog_id = %u status = %u\0".as_ptr()) as *const u8), (*(wmi_stats_buf)).dialog_id, (*(wmi_stats_buf)).status);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"num_sp_cycles = %u avg_sp_dur_us = 0x%x, \t\t  min_sp_dur_us = 0x%x, max_sp_dur_us = 0x%x\0".as_ptr()) as *const u8), (*(wmi_stats_buf)).num_sp_cycles, (*(wmi_stats_buf)).avg_sp_dur_us, (*(wmi_stats_buf)).min_sp_dur_us, (*(wmi_stats_buf)).max_sp_dur_us);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"tx_mpdu_per_sp 0x%x, rx_mpdu_per_sp = 0x%x, \t\t  tx_bytes_per_sp = 0x%x, rx_bytes_per_sp = 0x%x, \t\t  avg_eosp_sp_dur_us = 0x%x, eosp_sp_count = 0x%x\0".as_ptr()) as *const u8), (*(wmi_stats_buf)).tx_mpdu_per_sp, (*(wmi_stats_buf)).rx_mpdu_per_sp, (*(wmi_stats_buf)).tx_bytes_per_sp, (*(wmi_stats_buf)).rx_bytes_per_sp, (*(wmi_stats_buf)).avg_eosp_sp_dur_us, (*(wmi_stats_buf)).eosp_sp_count);
}

// source line 140
unsafe extern "C" fn wmi_twt_extract_stats_struct(mut tag_buf: *mut core::ffi::c_void, mut params: *mut infra_cp_stats_event) {
    let mut twt_params: *mut twt_infra_cp_stats_event = ((*(params)).twt_infra_cp_stats).wrapping_offset(((*(params)).num_twt_infra_cp_stats) as isize);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"TWT stats struct found - num_twt_cp_stats %d\0".as_ptr()) as *const u8), (*(params)).num_twt_infra_cp_stats);
    { let __lp = ((&raw mut (*(params)).num_twt_infra_cp_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    wmi_extract_ctrl_path_twt_stats_tlv(tag_buf, twt_params);
}

// source line 169
unsafe extern "C" fn wmi_extract_ctrl_path_rrm_sta_stats_tlv(mut tag_buf: *mut core::ffi::c_void, mut param: *mut cp_sta_stats) {
    let mut wmi_stats_buf: *mut wmi_ctrl_path_sta_rrm_stats_struct = ((tag_buf) as *mut wmi_ctrl_path_sta_rrm_stats_struct);
    (((*(param)).group).counter_stats).group_transmitted_frame_count = (*(wmi_stats_buf)).dot11GroupTransmittedFrameCount;
    (((*(param)).group).counter_stats).group_received_frame_count = (*(wmi_stats_buf)).dot11GroupReceivedFrameCount;
    (((*(param)).group).counter_stats).transmitted_frame_count = (*(wmi_stats_buf)).dot11TransmittedFrameCount;
    (((*(param)).group).mac_stats).ack_failure_count = (*(wmi_stats_buf)).dot11AckFailureCount;
    (((*(param)).group).counter_stats).failed_count = (*(wmi_stats_buf)).dot11FailedCount;
    (((*(param)).group).counter_stats).fcs_error_count = (*(wmi_stats_buf)).dot11FCSErrorCount;
    (((*(param)).group).mac_stats).rts_success_count = (*(wmi_stats_buf)).dot11RTSSuccessCount;
    (((*(param)).group).mac_stats).rts_failure_count = (*(wmi_stats_buf)).dot11RTSFailureCount;
}

// source line 193
unsafe extern "C" fn wmi_rrm_extract_sta_stats_struct(mut tag_buf: *mut core::ffi::c_void, mut params: *mut infra_cp_stats_event) {
    let mut rrm_sta_stats: *mut cp_sta_stats = (*(params)).sta_stats;
    wmi_extract_ctrl_path_rrm_sta_stats_tlv(tag_buf, rrm_sta_stats);
}

// source line 210
unsafe extern "C" fn wmi_extract_ctrl_path_bmiss_stats_tlv(mut tag_buf: *mut core::ffi::c_void, mut param: *mut bmiss_infra_cp_stats_event) {
    let mut idx: i32 = (0 as i32);
    let mut wmi_stats_buf: *mut wmi_ctrl_path_bmiss_stats_struct = ((tag_buf) as *mut wmi_ctrl_path_bmiss_stats_struct);
    (*(param)).num_pre_bmiss = (*(wmi_stats_buf)).num_pre_bmiss;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((10 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(param)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).rssi = ((*((((&raw mut (*(wmi_stats_buf)).rssi_samples)) as *mut bmiss_stats_rssi_samples_t)).wrapping_offset((idx) as isize))).rssi;
            ((*((((&raw mut (*(param)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).sample_time = ((*((((&raw mut (*(wmi_stats_buf)).rssi_samples)) as *mut bmiss_stats_rssi_samples_t)).wrapping_offset((idx) as isize))).sample_time;
        }
    }
    (*(param)).rssi_sample_curr_index = (*(wmi_stats_buf)).rssi_sample_curr_index;
    (*(param)).num_first_bmiss = (*(wmi_stats_buf)).num_first_bmiss;
    (*(param)).num_final_bmiss = (*(wmi_stats_buf)).num_final_bmiss;
    (*(param)).num_null_sent_in_first_bmiss = (*(wmi_stats_buf)).num_null_sent_in_first_bmiss;
    (*(param)).num_null_failed_in_first_bmiss = (*(wmi_stats_buf)).num_null_failed_in_first_bmiss;
    (*(param)).num_null_failed_in_final_bmiss = (*(wmi_stats_buf)).num_null_failed_in_final_bmiss;
    ((*(param)).cons_bmiss_stats).num_of_bmiss_sequences = ((*(wmi_stats_buf)).cons_bmiss_stats).num_of_bmiss_sequences;
    ((*(param)).cons_bmiss_stats).num_bitmask_wraparound = ((*(wmi_stats_buf)).cons_bmiss_stats).num_bitmask_wraparound;
    ((*(param)).cons_bmiss_stats).num_bcn_hist_lost = ((*(wmi_stats_buf)).cons_bmiss_stats).num_bcn_hist_lost;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"num_pre_bmiss = %u\0".as_ptr()) as *const u8), (*(wmi_stats_buf)).num_pre_bmiss);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"num_first_bmiss = %u num_final_bmiss = %u, num_null_sent_in_first_bmiss = %u, num_null_failed_in_first_bmiss = %u\0".as_ptr()) as *const u8), (*(wmi_stats_buf)).num_first_bmiss, (*(wmi_stats_buf)).num_final_bmiss, (*(wmi_stats_buf)).num_null_sent_in_first_bmiss, (*(wmi_stats_buf)).num_null_failed_in_first_bmiss);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"num_null_sent_in_final_bmiss %u null_fail_cnt_final_bmiss = %u rssi_sample_curr_index = %u\0".as_ptr()) as *const u8), (*(wmi_stats_buf)).num_null_sent_in_final_bmiss, (*(wmi_stats_buf)).num_null_failed_in_final_bmiss, (*(wmi_stats_buf)).rssi_sample_curr_index);
    {
        idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((10 as i32)))) { break '__kf_loop_2; }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"rssi_sample-%u: rssi=%u\0".as_ptr()) as *const u8), idx, ((*((((&raw mut (*(wmi_stats_buf)).rssi_samples)) as *mut bmiss_stats_rssi_samples_t)).wrapping_offset((idx) as isize))).rssi);
            __qdf_trace_noop((((49 as i32)) as u32), ((b"rssi_sample-%u: sampletime=%u\0".as_ptr()) as *const u8), idx, ((*((((&raw mut (*(wmi_stats_buf)).rssi_samples)) as *mut bmiss_stats_rssi_samples_t)).wrapping_offset((idx) as isize))).sample_time);
        }
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"num_of_bmiss_sequences %u num_bitmask_wraparound = %u num_bcn_hist_lost = %u\0".as_ptr()) as *const u8), ((*(wmi_stats_buf)).cons_bmiss_stats).num_of_bmiss_sequences, ((*(wmi_stats_buf)).cons_bmiss_stats).num_bitmask_wraparound, ((*(wmi_stats_buf)).cons_bmiss_stats).num_bcn_hist_lost);
}

// source line 261
unsafe extern "C" fn wmi_bmiss_extract_stats_struct(mut tag_buf: *mut core::ffi::c_void, mut params: *mut infra_cp_stats_event) {
    let mut bmiss_params: *mut bmiss_infra_cp_stats_event = (*(params)).bmiss_infra_cp_stats;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"BMISS stats struct found\0".as_ptr()) as *const u8));
    wmi_extract_ctrl_path_bmiss_stats_tlv(tag_buf, bmiss_params);
}

// source line 389
unsafe extern "C" fn wmi_pmlo_extract_stats_struct(mut wmi_handle: *mut wmi_unified, mut tag_buf: *mut core::ffi::c_void, mut params: *mut infra_cp_stats_event) {
}

// source line 404
unsafe extern "C" fn wmi_stats_extract_tag_struct(mut wmi_handle: *mut wmi_unified, mut tag_type: u32, mut tag_buf: *mut core::ffi::c_void, mut params: *mut infra_cp_stats_event) {
    __qdf_trace_noop((((49 as i32)) as u32), ((b"tag_type %d\0".as_ptr()) as *const u8), tag_type);
    match ((tag_type) as i128) {
        906 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        939 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        955 => '__kf_sw_1: {
            wmi_twt_extract_stats_struct(tag_buf, params);
            break '__kf_sw_1;
        },
        1039 => '__kf_sw_1: {
            wmi_bmiss_extract_stats_struct(tag_buf, params);
            break '__kf_sw_1;
        },
        1145 => '__kf_sw_1: {
            wmi_pmlo_extract_stats_struct(wmi_handle, tag_buf, params);
            break '__kf_sw_1;
        },
        1200 => '__kf_sw_1: {
            wmi_rrm_extract_sta_stats_struct(tag_buf, params);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_stats_handler(mut wmi_handle: *mut wmi_unified, mut buff: *mut core::ffi::c_void, mut len: i32, mut params: *mut infra_cp_stats_event) -> u32 {
    let mut param_buf: *mut WMI_CTRL_PATH_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_CTRL_PATH_STATS_EVENTID_param_tlvs);
    let mut ev: *mut wmi_ctrl_path_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_ctrl_path_stats_event_fixed_param);
    let mut buf_ptr: *mut u8 = ((buff) as *mut u8);
    let mut curr_tlv_tag: u32 = 0 as u32;
    let mut curr_tlv_len: u32 = 0 as u32;
    let mut tag_start_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    param_buf = ((buff) as *mut WMI_CTRL_PATH_STATS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: param_buf is NULL\0".as_ptr()) as *const u8), ((b"wmi_stats_handler\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    curr_tlv_tag = (((*(ev)).tlv_header) >> (((16 as i32)) as u32));
    curr_tlv_len = (((*(ev)).tlv_header) & ((((65535 as i32)) as u32)));
    buf_ptr = (((*(param_buf)).fixed_param) as *mut u8);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Fixed param more %d req_id %d status %d\0".as_ptr()) as *const u8), (*(ev)).more, (*(ev)).request_id, (*(ev)).status);
    (*(params)).request_id = (*(ev)).request_id;
    (*(params)).status = (*(ev)).status;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset((((((curr_tlv_len) as u64)).wrapping_add((4 as u64)))) as isize); buf_ptr = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_sub(((((((curr_tlv_len) as u64)).wrapping_add((4 as u64)))) as i32)); len = __nv; __nv };
    curr_tlv_tag = (((*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32));
    curr_tlv_len = (((*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"curr_tlv_len %d curr_tlv_tag %d rem_len %d\0".as_ptr()) as *const u8), len, curr_tlv_len, curr_tlv_tag);
    '__kf_loop_1: while ((((((len) as u32)) >= (curr_tlv_len))) && (((curr_tlv_tag) >= ((((16 as i32)) as u32))))) {
        if ((curr_tlv_tag) == ((((18 as i32)) as u32))) {
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_sub((((4 as u64)) as i32)); len = __nv; __nv };
            if ((len) <= ((0 as i32))) {
                break '__kf_loop_1;
            }
        }
        curr_tlv_tag = (((*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32));
        curr_tlv_len = (((*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)));
        if ((curr_tlv_len) > (((len) as u32))) {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Invalid TLV len %d exceeds buf len %d\0".as_ptr()) as *const u8), curr_tlv_len, len);
            break '__kf_loop_1;
        }
        __qdf_trace_noop((((49 as i32)) as u32), ((b"curr_tlv_len %d curr_tlv_tag %d rem_len %d\0".as_ptr()) as *const u8), len, curr_tlv_len, curr_tlv_tag);
        if (curr_tlv_len) != 0 {
            tag_start_ptr = (buf_ptr).wrapping_offset(((4 as u64)) as isize);
            curr_tlv_tag = (((*(((tag_start_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32));
            wmi_stats_extract_tag_struct(wmi_handle, curr_tlv_tag, ((tag_start_ptr) as *mut core::ffi::c_void), params);
            { let __old = buf_ptr; let __nv = __old.wrapping_offset((((((curr_tlv_len) as u64)).wrapping_add((4 as u64)))) as isize); buf_ptr = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_sub(((((((curr_tlv_len) as u64)).wrapping_add((4 as u64)))) as i32)); len = __nv; __nv };
        }
        if ((len) <= ((0 as i32))) {
            break '__kf_loop_1;
        }
    }
    return (0 as u32);
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn extract_infra_cp_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut evt_buf_len: u32, mut params: *mut infra_cp_stats_event) -> u32 {
    wmi_stats_handler(wmi_handle, evt_buf, ((evt_buf_len) as i32), params);
    return (0 as u32);
}

// source line 540
unsafe extern "C" fn prepare_infra_cp_stats_buf(mut wmi_handle: *mut wmi_unified, mut stats_req: *mut infra_cp_stats_cmd_info, mut req_buf_len: *mut u32) -> *mut sk_buff {
    let mut cmd_fixed_param: *mut wmi_request_ctrl_path_stats_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_request_ctrl_path_stats_cmd_fixed_param);
    let mut index: u32 = 0 as u32;
    let mut req_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pdev_id_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut vdev_id_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut mac_addr_array: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dialog_id_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_pdev_ids: u32 = (*(stats_req)).num_pdev_ids;
    let mut num_vdev_ids: u32 = (*(stats_req)).num_vdev_ids;
    let mut num_mac_addr_list: u32 = (*(stats_req)).num_mac_addr_list;
    let mut num_dialog_ids: u32 = (((1 as i32)) as u32);
    (*(req_buf_len)) = (((((((((((((((((28 as u64)).wrapping_add((((4u64)).wrapping_mul(((num_pdev_ids) as u64)))))).wrapping_add((4 as u64)))).wrapping_add((((4u64)).wrapping_mul(((num_vdev_ids) as u64)))))).wrapping_add((4 as u64)))).wrapping_add((((8u64)).wrapping_mul(((num_mac_addr_list) as u64)))))).wrapping_add((4 as u64)))).wrapping_add((((4u64)).wrapping_mul(((num_dialog_ids) as u64)))))) as u32);
    req_buf = wmi_buf_alloc_fl(wmi_handle, (*(req_buf_len)), ((b"prepare_infra_cp_stats_buf\0".as_ptr()) as *const u8), (((565 as i32)) as u32));
    if (!(!(req_buf).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    cmd_fixed_param = ((qdf_nbuf_data(req_buf)) as *mut wmi_request_ctrl_path_stats_cmd_fixed_param);
    (*((((&raw mut (*(cmd_fixed_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (59244564 as u32);
    index = get_infra_cp_stats_id((*(stats_req)).stats_id);
    (*(cmd_fixed_param)).stats_id_mask = (((((1 as i32)) << ((index) as u32))) as u32);
    (*(cmd_fixed_param)).request_id = (*(stats_req)).request_id;
    (*(cmd_fixed_param)).action = get_infra_cp_stats_action((*(stats_req)).action);
    (*(cmd_fixed_param)).stat_periodicity = (*(stats_req)).stat_periodicity;
    buf_ptr = ((cmd_fixed_param) as *mut u8);
    buf_ptr = (buf_ptr).wrapping_offset(((24u64)) as isize);
    pdev_id_array = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((4u64)).wrapping_mul(((num_pdev_ids) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    buf_ptr = ((buf_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset(((((4u64)).wrapping_mul(((num_pdev_ids) as u64)))) as isize);
    vdev_id_array = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((4u64)).wrapping_mul(((num_vdev_ids) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    buf_ptr = ((buf_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset(((((4u64)).wrapping_mul(((num_vdev_ids) as u64)))) as isize);
    mac_addr_array = (buf_ptr).wrapping_offset(((4 as u64)) as isize);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1245184 as i32)) as u64)) | ((((((8u64)).wrapping_mul(((num_mac_addr_list) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    buf_ptr = ((buf_ptr).wrapping_offset(((4 as u64)) as isize)).wrapping_offset(((((8u64)).wrapping_mul(((num_mac_addr_list) as u64)))) as isize);
    dialog_id_array = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut u32);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((4u64)).wrapping_mul(((num_dialog_ids) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    {
        index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (num_pdev_ids))) { break '__kf_loop_1; }
            (*(pdev_id_array).wrapping_offset((index) as isize)) = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, (*((((&raw mut (*(stats_req)).pdev_id)) as *mut u32)).wrapping_offset((index) as isize)));
        }
    }
    {
        index = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (num_vdev_ids))) { break '__kf_loop_2; }
            (*(vdev_id_array).wrapping_offset((index) as isize)) = (*((((&raw mut (*(stats_req)).vdev_id)) as *mut u32)).wrapping_offset((index) as isize));
        }
    }
    {
        index = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) < (num_mac_addr_list))) && (((index) < ((((1 as i32)) as u32)))))) { break '__kf_loop_3; }
            qdf_mem_copy(((mac_addr_array) as *mut core::ffi::c_void), (((((((((&raw mut (*(stats_req)).peer_mac_addr)) as *mut [u8; 6])).wrapping_offset((index) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            { let __old = mac_addr_array; let __nv = __old.wrapping_offset(((6 as i32)) as isize); mac_addr_array = __nv; __nv };
        }
    }
    (*(dialog_id_array).wrapping_offset(((0 as i32)) as isize)) = get_stats_req_twt_dialog_id(stats_req);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"stats_id_mask 0x%x action 0x%x dialog_id %d\0".as_ptr()) as *const u8), (*(cmd_fixed_param)).stats_id_mask, (*(cmd_fixed_param)).action, (*(dialog_id_array).wrapping_offset(((0 as i32)) as isize)));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"num_pdev_ids %d num_vdev_ids %d num_dialog_ids %d \t\t   num_mac_addr %d\0".as_ptr()) as *const u8), num_pdev_ids, num_vdev_ids, num_dialog_ids, num_mac_addr_list);
    return req_buf;
}

// source line 652
unsafe extern "C" fn send_infra_cp_stats_request_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut infra_cp_stats_cmd_info) -> u32 {
    let mut len: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    buf = prepare_infra_cp_stats_buf(wmi_handle, param, (((&raw mut (len))) as *mut u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"buf_len %d\0".as_ptr()) as *const u8), len);
    wmi_mtrace((((90127 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((90127 as i32)) as u32), ((b"send_infra_cp_stats_request_cmd_tlv\0".as_ptr()) as *const u8), (((667 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 703
unsafe extern "C" fn send_stats_request_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut macaddr: *mut u8, mut param: *mut stats_request_params) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut cmd: *mut wmi_request_stats_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_request_stats_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u16 = (((24u64)) as u16);
    let mut is_qmi_send_support: bool = false;
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_stats_request_cmd_tlv\0".as_ptr()) as *const u8), (((713 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_request_stats_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (9371668 as u32);
    (*(cmd)).stats_id = (*(param)).stats_id;
    (*(cmd)).vdev_id = (((*(param)).vdev_id) as u32);
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, (((*(param)).pdev_id) as u32));
    is_qmi_send_support = (*(param)).is_qmi_send_support;
    {
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*(macaddr).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*(macaddr).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*(macaddr).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(macaddr).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*(macaddr).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*(macaddr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"STATS REQ STATS_ID:%d VDEV_ID:%d PDEV_ID:%d, is_qmi_send_support %d\0".as_ptr()) as *const u8), (*(cmd)).stats_id, (*(cmd)).vdev_id, (*(cmd)).pdev_id, ((is_qmi_send_support) as i32));
    wmi_mtrace((((90113 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_pm_chk(wmi_handle, buf, ((len) as u32), (((90113 as i32)) as u32), is_qmi_send_support)) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send stats request to fw =%d\0".as_ptr()) as *const u8), ((b"send_stats_request_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return qdf_status_from_os_return(ret);
}

// source line 758
unsafe extern "C" fn send_big_data_stats_request_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut stats_request_params) -> u32 {
    let mut ret: i32 = (0 as i32);
    let mut cmd: *mut wmi_vdev_get_big_data_p2_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_big_data_p2_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u16 = (((8u64)) as u16);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_big_data_stats_request_cmd_tlv\0".as_ptr()) as *const u8), (((766 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_get_big_data_p2_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (57868292 as u32);
    (*(cmd)).vdev_id = (((*(param)).vdev_id) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"STATS VDEV_ID:%d -->\0".as_ptr()) as *const u8), (*(cmd)).vdev_id);
    wmi_mtrace((((20522 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20522 as i32)) as u32), ((b"send_big_data_stats_request_cmd_tlv\0".as_ptr()) as *const u8), (((783 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send big data stats request to fw =%d\0".as_ptr()) as *const u8), ((b"send_big_data_stats_request_cmd_tlv\0".as_ptr()) as *const u8), ret);
        wmi_buf_free(buf);
    }
    return qdf_status_from_os_return(ret);
}

// source line 803
unsafe extern "C" fn extract_all_stats_counts_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut stats_param: *mut wmi_host_stats_event) -> u32 {
    let mut ev: *mut wmi_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_stats_event_fixed_param);
    let mut rssi_event: *mut wmi_per_chain_rssi_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_per_chain_rssi_stats);
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    let mut min_data_len: u64 = 0 as u64;
    let mut i: u32 = 0 as u32;
    qdf_mem_zero(((stats_param) as *mut core::ffi::c_void), (((72u64)) as u32));
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    ev = (*(param_buf)).fixed_param;
    rssi_event = (*(param_buf)).chain_stats;
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: event fixed param NULL\0".as_ptr()) as *const u8), ((b"extract_all_stats_counts_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((*(param_buf)).num_data) as u64)) > ((1472 as u64))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_data : %u is invalid\0".as_ptr()) as *const u8), ((b"extract_all_stats_counts_tlv\0".as_ptr()) as *const u8), (*(param_buf)).num_data);
        return (((5 as i32)) as u32);
    }
    {
        i = (((1 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: u32 = ((i) << (((1 as i32)) as u32)); i = __v; __v }; }
            if !(((i) <= ((((524288 as i32)) as u32)))) { break '__kf_loop_1; }
            match (((((*(ev)).stats_id) & (i))) as i128) {
                1 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                16 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                32 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                2048 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                1024 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                8192 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                32768 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                65536 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                131072 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                262144 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((262144 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                524288 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats_param)).stats_id)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((524288 as i32)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => {}
            }
        }
    }
    min_data_len = (((((((((((((((((((((*(ev)).num_pdev_stats) as u64)).wrapping_mul((240u64)))).wrapping_add((((((*(ev)).num_vdev_stats) as u64)).wrapping_mul((164u64)))))).wrapping_add((((((*(ev)).num_peer_stats) as u64)).wrapping_mul((20u64)))))).wrapping_add((((((*(ev)).num_bcnflt_stats) as u64)).wrapping_mul((24u64)))))).wrapping_add((((((*(ev)).num_chan_stats) as u64)).wrapping_mul((20u64)))))).wrapping_add((((((*(ev)).num_mib_stats) as u64)).wrapping_mul((160u64)))))).wrapping_add((((((*(ev)).num_bcn_stats) as u64)).wrapping_mul((12u64)))))).wrapping_add((((((*(ev)).num_peer_extd_stats) as u64)).wrapping_mul((44u64)))))).wrapping_add((((((*(ev)).num_mib_extd_stats) as u64)).wrapping_mul((60u64)))));
    if (((((*(param_buf)).num_data) as u64)) != (min_data_len)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: data len: %u isn't same as calculated: %llu\0".as_ptr()) as *const u8), ((b"extract_all_stats_counts_tlv\0".as_ptr()) as *const u8), (*(param_buf)).num_data, min_data_len);
        return (((5 as i32)) as u32);
    }
    (*(stats_param)).last_event = (*(ev)).last_event;
    (*(stats_param)).num_pdev_stats = (*(ev)).num_pdev_stats;
    (*(stats_param)).num_pdev_ext_stats = (*(param_buf)).num_pdev_extd_stats;
    (*(stats_param)).num_vdev_stats = (*(ev)).num_vdev_stats;
    (*(stats_param)).num_peer_stats = (*(ev)).num_peer_stats;
    (*(stats_param)).num_peer_extd_stats = (*(ev)).num_peer_extd_stats;
    (*(stats_param)).num_bcnflt_stats = (*(ev)).num_bcnflt_stats;
    (*(stats_param)).num_chan_stats = (*(ev)).num_chan_stats;
    (*(stats_param)).num_mib_stats = (*(ev)).num_mib_stats;
    (*(stats_param)).num_mib_extd_stats = (*(ev)).num_mib_extd_stats;
    (*(stats_param)).num_bcn_stats = (*(ev)).num_bcn_stats;
    (*(stats_param)).num_recv_bcn_stats = (*(param_buf)).num_recv_bcn_stats;
    (*(stats_param)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_target_to_host).unwrap_unchecked())(wmi_handle, (*(ev)).pdev_id);
    if (((!(!((*(param_buf)).chain_stats).is_null()))) || ((!(((*(param_buf)).num_chain_stats) != 0)))) {
        return (0 as u32);
    }
    if (((((544 as i32)) as u32)) != ((((*(rssi_event)).tlv_header) >> (((16 as i32)) as u32)))) {
        return (0 as u32);
    }
    if (((((4 as u64)) as u32)) != ((((*(rssi_event)).tlv_header) & ((((65535 as i32)) as u32))))) {
        return (0 as u32);
    }
    if (((*(rssi_event)).num_per_chain_rssi_stats) >= ((((*(rssi_event)).tlv_header) & ((((65535 as i32)) as u32))))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_per_chain_rssi_stats:%u is out of bounds\0".as_ptr()) as *const u8), ((b"extract_all_stats_counts_tlv\0".as_ptr()) as *const u8), (*(rssi_event)).num_per_chain_rssi_stats);
        return (((4 as i32)) as u32);
    }
    (*(stats_param)).num_rssi_stats = (*(rssi_event)).num_per_chain_rssi_stats;
    if !((*(param_buf)).vdev_extd_stats).is_null() {
        (*(stats_param)).num_vdev_extd_stats = (*(param_buf)).num_vdev_extd_stats;
    }
    if ((*(param_buf)).num_peer_extd2_stats) != 0 {
        (*(stats_param)).num_peer_adv_stats = (*(param_buf)).num_peer_extd2_stats;
    }
    return (0 as u32);
}

// source line 966
unsafe extern "C" fn extract_pdev_tx_stats(mut tx: *mut wmi_host_dbg_tx_stats, mut tx_stats: *mut wlan_dbg_tx_stats_v2) {
    (*(tx)).comp_queued = (*(tx_stats)).comp_queued;
    (*(tx)).comp_delivered = (*(tx_stats)).comp_delivered;
    (*(tx)).msdu_enqued = (*(tx_stats)).msdu_enqued;
    (*(tx)).mpdu_enqued = (*(tx_stats)).mpdu_enqued;
    (*(tx)).wmm_drop = (*(tx_stats)).wmm_drop;
    (*(tx)).local_enqued = (*(tx_stats)).local_enqued;
    (*(tx)).local_freed = (*(tx_stats)).local_freed;
    (*(tx)).hw_queued = (*(tx_stats)).hw_queued;
    (*(tx)).hw_reaped = (*(tx_stats)).hw_reaped;
    (*(tx)).underrun = (*(tx_stats)).underrun;
    (*(tx)).tx_abort = (*(tx_stats)).tx_abort;
    (*(tx)).mpdus_requed = (*(tx_stats)).mpdus_requed;
    (*(tx)).data_rc = (*(tx_stats)).data_rc;
    (*(tx)).self_triggers = (*(tx_stats)).self_triggers;
    (*(tx)).sw_retry_failure = (*(tx_stats)).sw_retry_failure;
    (*(tx)).illgl_rate_phy_err = (*(tx_stats)).illgl_rate_phy_err;
    (*(tx)).pdev_cont_xretry = (*(tx_stats)).pdev_cont_xretry;
    (*(tx)).pdev_tx_timeout = (*(tx_stats)).pdev_tx_timeout;
    (*(tx)).pdev_resets = (*(tx_stats)).pdev_resets;
    (*(tx)).stateless_tid_alloc_failure = (*(tx_stats)).stateless_tid_alloc_failure;
    (*(tx)).phy_underrun = (*(tx_stats)).phy_underrun;
    (*(tx)).txop_ovf = (*(tx_stats)).txop_ovf;
    return;
}

// source line 1002
unsafe extern "C" fn extract_pdev_rx_stats(mut rx: *mut wmi_host_dbg_rx_stats, mut rx_stats: *mut wlan_dbg_rx_stats_v2) {
    (*(rx)).mid_ppdu_route_change = (*(rx_stats)).mid_ppdu_route_change;
    (*(rx)).status_rcvd = (*(rx_stats)).status_rcvd;
    (*(rx)).r0_frags = (*(rx_stats)).r0_frags;
    (*(rx)).r1_frags = (*(rx_stats)).r1_frags;
    (*(rx)).r2_frags = (*(rx_stats)).r2_frags;
    (*(rx)).r3_frags = (0 as i32);
    (*(rx)).htt_msdus = (*(rx_stats)).htt_msdus;
    (*(rx)).htt_mpdus = (*(rx_stats)).htt_mpdus;
    (*(rx)).loc_msdus = (*(rx_stats)).loc_msdus;
    (*(rx)).loc_mpdus = (*(rx_stats)).loc_mpdus;
    (*(rx)).oversize_amsdu = (*(rx_stats)).oversize_amsdu;
    (*(rx)).phy_errs = (*(rx_stats)).phy_errs;
    (*(rx)).phy_err_drop = (*(rx_stats)).phy_err_drop;
    (*(rx)).mpdu_errs = (*(rx_stats)).mpdu_errs;
    return;
}

// source line 1035
unsafe extern "C" fn extract_pdev_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut pdev_stats: *mut wmi_host_pdev_stats) -> u32 {
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    let mut ev_param: *mut wmi_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_stats_event_fixed_param);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    ev_param = (*(param_buf)).fixed_param;
    (*(pdev_stats)).pdev_id = (((*((*(wmi_handle)).ops)).convert_target_pdev_id_to_host).unwrap_unchecked())(wmi_handle, (*(ev_param)).pdev_id);
    data = (*(param_buf)).data;
    if ((index) < ((*(ev_param)).num_pdev_stats)) {
        let mut ev: *mut wmi_pdev_stats_v2 = (((data).wrapping_offset((((((index) as u64)).wrapping_mul((240u64)))) as isize)) as *mut wmi_pdev_stats_v2);
        (*(pdev_stats)).chan_nf = (*(ev)).chan_nf;
        (*(pdev_stats)).tx_frame_count = (*(ev)).tx_frame_count;
        (*(pdev_stats)).rx_frame_count = (*(ev)).rx_frame_count;
        (*(pdev_stats)).rx_clear_count = (*(ev)).rx_clear_count;
        (*(pdev_stats)).cycle_count = (*(ev)).cycle_count;
        (*(pdev_stats)).phy_err_count = (*(ev)).phy_err_count;
        (*(pdev_stats)).chan_tx_pwr = (*(ev)).chan_tx_pwr;
        extract_pdev_tx_stats((((&raw mut ((*(pdev_stats)).pdev_stats).tx)) as *mut wmi_host_dbg_tx_stats), (((&raw mut ((*(ev)).pdev_stats).tx)) as *mut wlan_dbg_tx_stats_v2));
        extract_pdev_rx_stats((((&raw mut ((*(pdev_stats)).pdev_stats).rx)) as *mut wmi_host_dbg_rx_stats), (((&raw mut ((*(ev)).pdev_stats).rx)) as *mut wlan_dbg_rx_stats_v2));
    }
    return (0 as u32);
}

// source line 1080
unsafe extern "C" fn extract_vdev_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut vdev_stats: *mut wmi_host_vdev_stats) -> u32 {
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    let mut ev_param: *mut wmi_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_stats_event_fixed_param);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    ev_param = (*(param_buf)).fixed_param;
    data = (*(param_buf)).data;
    if ((index) < ((*(ev_param)).num_vdev_stats)) {
        let mut ev: *mut wmi_vdev_stats = ((((data).wrapping_offset(((((((*(ev_param)).num_pdev_stats) as u64)).wrapping_mul((240u64)))) as isize)).wrapping_offset((((((index) as u64)).wrapping_mul((164u64)))) as isize)) as *mut wmi_vdev_stats);
        (*(vdev_stats)).vdev_id = (*(ev)).vdev_id;
        ((*(vdev_stats)).vdev_snr).bcn_snr = ((*(ev)).vdev_snr).bcn_snr;
        ((*(vdev_stats)).vdev_snr).dat_snr = ((*(ev)).vdev_snr).dat_snr;
        qdf_mem_copy((((((&raw mut (*(vdev_stats)).tx_frm_cnt)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).tx_frm_cnt)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
        (*(vdev_stats)).rx_frm_cnt = (*(ev)).rx_frm_cnt;
        qdf_mem_copy((((((&raw mut (*(vdev_stats)).multiple_retry_cnt)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).multiple_retry_cnt)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(vdev_stats)).fail_cnt)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).fail_cnt)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
        (*(vdev_stats)).rts_fail_cnt = (*(ev)).rts_fail_cnt;
        (*(vdev_stats)).rts_succ_cnt = (*(ev)).rts_succ_cnt;
        (*(vdev_stats)).rx_err_cnt = (*(ev)).rx_err_cnt;
        (*(vdev_stats)).rx_discard_cnt = (*(ev)).rx_discard_cnt;
        (*(vdev_stats)).ack_fail_cnt = (*(ev)).ack_fail_cnt;
        qdf_mem_copy((((((&raw mut (*(vdev_stats)).tx_rate_history)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).tx_rate_history)) as *mut u32)) as *const core::ffi::c_void), (((40u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(vdev_stats)).bcn_rssi_history)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).bcn_rssi_history)) as *mut u32)) as *const core::ffi::c_void), (((40u64)) as u32));
    }
    return (0 as u32);
}

// source line 1134
unsafe extern "C" fn extract_peer_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_stats: *mut wmi_host_peer_stats) -> u32 {
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    let mut ev_param: *mut wmi_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_stats_event_fixed_param);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    ev_param = (*(param_buf)).fixed_param;
    data = (*(param_buf)).data;
    if ((index) < ((*(ev_param)).num_peer_stats)) {
        let mut ev: *mut wmi_peer_stats = (((((data).wrapping_offset(((((((*(ev_param)).num_pdev_stats) as u64)).wrapping_mul((240u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_vdev_stats) as u64)).wrapping_mul((164u64)))) as isize)).wrapping_offset((((((index) as u64)).wrapping_mul((20u64)))) as isize)) as *mut wmi_peer_stats);
        qdf_mem_set(((peer_stats) as *mut core::ffi::c_void), (((84u64)) as u32), (0 as u32));
        qdf_mem_copy((((((&raw mut (*(peer_stats)).peer_macaddr)) as *mut wmi_host_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr)) as *const core::ffi::c_void), (((8u64)) as u32));
        (*(peer_stats)).peer_rssi = (((*(ev)).peer_rssi) as i8);
        (*(peer_stats)).peer_tx_rate = (*(ev)).peer_tx_rate;
        (*(peer_stats)).peer_rx_rate = (*(ev)).peer_rx_rate;
    }
    return (0 as u32);
}

// source line 1174
unsafe extern "C" fn extract_peer_extd_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut index: u32, mut peer_extd_stats: *mut wmi_host_peer_extd_stats) -> u32 {
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    let mut ev_param: *mut wmi_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_stats_event_fixed_param);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    ev_param = (*(param_buf)).fixed_param;
    data = (*(param_buf)).data;
    if (!(!(data).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((index) < ((*(ev_param)).num_peer_extd_stats)) {
        let mut ev: *mut wmi_peer_extd_stats = ((((((((((data).wrapping_offset(((((((*(ev_param)).num_pdev_stats) as u64)).wrapping_mul((240u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_vdev_stats) as u64)).wrapping_mul((164u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_peer_stats) as u64)).wrapping_mul((20u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_bcnflt_stats) as u64)).wrapping_mul((24u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_chan_stats) as u64)).wrapping_mul((20u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_mib_stats) as u64)).wrapping_mul((160u64)))) as isize)).wrapping_offset(((((((*(ev_param)).num_bcn_stats) as u64)).wrapping_mul((12u64)))) as isize)).wrapping_offset((((((index) as u64)).wrapping_mul((44u64)))) as isize)) as *mut wmi_peer_extd_stats);
        qdf_mem_zero(((peer_extd_stats) as *mut core::ffi::c_void), (((56u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(peer_extd_stats)).peer_macaddr)) as *mut wmi_host_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).peer_macaddr)) as *mut _wmi_mac_addr)) as *const core::ffi::c_void), (((8u64)) as u32));
        (*(peer_extd_stats)).rx_mc_bc_cnt = (*(ev)).rx_mc_bc_cnt;
    }
    return (0 as u32);
}

// source line 1221
unsafe extern "C" fn extract_pmf_bcn_protect_stats_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut pmf_bcn_stats: *mut wmi_host_pmf_bcn_protect_stats) -> u32 {
    let mut param_buf: *mut WMI_UPDATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    let mut ev_param: *mut wmi_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_stats_event_fixed_param);
    param_buf = ((evt_buf) as *mut WMI_UPDATE_STATS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    ev_param = (*(param_buf)).fixed_param;
    if ((((((*(ev_param)).stats_id) & ((((32768 as i32)) as u32)))) != 0) && (!((*(param_buf)).pmf_bcn_protect_stats).is_null())) {
        (*(pmf_bcn_stats)).igtk_mic_fail_cnt = (*((*(param_buf)).pmf_bcn_protect_stats)).igtk_mic_fail_cnt;
        (*(pmf_bcn_stats)).igtk_replay_cnt = (*((*(param_buf)).pmf_bcn_protect_stats)).igtk_replay_cnt;
        (*(pmf_bcn_stats)).bcn_mic_fail_cnt = (*((*(param_buf)).pmf_bcn_protect_stats)).bcn_mic_fail_cnt;
        (*(pmf_bcn_stats)).bcn_replay_cnt = (*((*(param_buf)).pmf_bcn_protect_stats)).bcn_replay_cnt;
    }
    return (0 as u32);
}

// source line 1250
unsafe extern "C" fn wmi_infra_cp_stats_ops_attach_tlv(mut ops: *mut wmi_ops) {
    (*(ops)).send_infra_cp_stats_request_cmd = Some(send_infra_cp_stats_request_cmd_tlv);
}

// source line 1295
unsafe extern "C" fn wmi_inst_rssi_stats_ops_attach_tlv(mut ops: *mut wmi_ops) {
}

// source line 1300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_cp_stats_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_stats_request_cmd = Some(send_stats_request_cmd_tlv);
    (*(ops)).send_big_data_stats_request_cmd = Some(send_big_data_stats_request_cmd_tlv);
    (*(ops)).extract_all_stats_count = Some(extract_all_stats_counts_tlv);
    (*(ops)).extract_pdev_stats = Some(extract_pdev_stats_tlv);
    (*(ops)).extract_vdev_stats = Some(extract_vdev_stats_tlv);
    (*(ops)).extract_peer_stats = Some(extract_peer_stats_tlv);
    (*(ops)).extract_peer_extd_stats = Some(extract_peer_extd_stats_tlv);
    wmi_infra_cp_stats_ops_attach_tlv(ops);
    { { let __lp = ((&raw mut (*(ops)).extract_pmf_bcn_protect_stats)) as *mut Option<unsafe extern "C" fn(*mut wmi_unified, *mut core::ffi::c_void, *mut wmi_host_pmf_bcn_protect_stats) -> u32>; let __v: Option<unsafe extern "C" fn(*mut wmi_unified, *mut core::ffi::c_void, *mut wmi_host_pmf_bcn_protect_stats) -> u32> = Some(extract_pmf_bcn_protect_stats_tlv); *__lp = __v; __v }; wmi_inst_rssi_stats_ops_attach_tlv(ops) };
    wmi_mc_cp_stats_attach_tlv(wmi_handle);
}

