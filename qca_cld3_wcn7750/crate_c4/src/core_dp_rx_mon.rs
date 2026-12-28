// ===========================================================================
// LAYER 1: Module Core Logic — dp_rx_mon
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_rx_mon.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_handle_cfr_mu_info(mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info, mut cdp_rx_ppdu: *mut cdp_rx_indication_ppdu) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_user_status: *mut mon_rx_user_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mon_rx_user_status);
    let mut rx_stats_peruser: *mut cdp_rx_stats_ppdu_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_rx_stats_ppdu_user);
    let mut num_users: u32 = 0 as u32;
    let mut user_id: i32 = 0 as i32;
    let mut sw_peer_id: u16 = 0 as u16;
    num_users = ((((*(ppdu_info)).com_info).num_users) as u32);
    {
        user_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = user_id; let __nv = (__old).wrapping_add(1); user_id = __nv; __old }; }
            if !(((((user_id) as u32)) < (num_users))) { break '__kf_loop_1; }
            if ((user_id) >= ((37 as i32))) {
                return;
            }
            rx_user_status = (((((((&raw mut (*(ppdu_info)).rx_user_status)) as *mut mon_rx_user_status)).wrapping_offset((user_id) as isize))) as *mut mon_rx_user_status);
            rx_stats_peruser = (((((((&raw mut (*(cdp_rx_ppdu)).user)) as *mut cdp_rx_stats_ppdu_user)).wrapping_offset((user_id) as isize))) as *mut cdp_rx_stats_ppdu_user);
            sw_peer_id = ((mon_rx_user_status::__bf_get_sw_peer_id(((rx_user_status) as *const mon_rx_user_status))) as u16);
            peer = dp_peer_get_ref_by_id(soc, sw_peer_id, (((6 as i32)) as u32));
            if (!(!(peer).is_null())) {
                (*(rx_stats_peruser)).peer_id = (((65535 as i32)) as u16);
                continue '__kf_loop_1;
            }
            qdf_mem_copy((((((&raw mut (*(rx_stats_peruser)).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            dp_peer_unref_delete(peer, (((6 as i32)) as u32));
        }
    }
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_populate_cfr_ppdu_info(mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info, mut cdp_rx_ppdu: *mut cdp_rx_indication_ppdu) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut chain: i32 = 0 as i32;
    let mut sw_peer_id: u16 = 0 as u16;
    let mut rx_user_status: *mut mon_rx_user_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mon_rx_user_status);
    let mut num_users: u32 = ((((*(ppdu_info)).com_info).num_users) as u32);
    (*(cdp_rx_ppdu)).ppdu_id = ((*(ppdu_info)).com_info).ppdu_id;
    (*(cdp_rx_ppdu)).timestamp = ((*(ppdu_info)).rx_status).tsft;
    __anon_rec_137a4a6a6640::__bf_set_ppdu_type((((&raw mut (*(cdp_rx_ppdu)).u)) as *mut __anon_rec_137a4a6a6640), mon_rx_status::__bf_get_reception_type((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status)));
    {
        chain = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chain; let __nv = (__old).wrapping_add(1); chain = __nv; __old }; }
            if !(((chain) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cdp_rx_ppdu)).per_chain_rssi)) as *mut u8)).wrapping_offset((chain) as isize)) = (((*((((&raw mut ((*(ppdu_info)).rx_status).rssi)) as *mut i8)).wrapping_offset((chain) as isize))) as u8);
        }
    }
    __anon_rec_137a4a6a6640::__bf_set_ltf_size((((&raw mut (*(cdp_rx_ppdu)).u)) as *mut __anon_rec_137a4a6a6640), mon_rx_status::__bf_get_ltf_size((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status)));
    (*(cdp_rx_ppdu)).beamformed = ((mon_rx_status::__bf_get_beamformed((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status))) as u8);
    __anon_rec_137a4a6a6640::__bf_set_ldpc((((&raw mut (*(cdp_rx_ppdu)).u)) as *mut __anon_rec_137a4a6a6640), mon_rx_status::__bf_get_ldpc((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status)));
    if ((((((mon_rx_status::__bf_get_sgi((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status))) as i32)) == ((3 as i32)))) && (((((mon_rx_status::__bf_get_preamble_type((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status))) as i32)) == ((3 as i32))))) {
        __anon_rec_137a4a6a6640::__bf_set_gi((((&raw mut (*(cdp_rx_ppdu)).u)) as *mut __anon_rec_137a4a6a6640), (((1 as i32)) as u32));
    } else {
        __anon_rec_137a4a6a6640::__bf_set_gi((((&raw mut (*(cdp_rx_ppdu)).u)) as *mut __anon_rec_137a4a6a6640), mon_rx_status::__bf_get_sgi((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status)));
    }
    if ((((mon_rx_status::__bf_get_preamble_type((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status))) as i32)) == ((3 as i32))) {
        __anon_rec_137a4a6a6640::__bf_set_stbc((((&raw mut (*(cdp_rx_ppdu)).u)) as *mut __anon_rec_137a4a6a6640), mon_rx_status::__bf_get_is_stbc((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status)));
    } else {
        if ((((mon_rx_status::__bf_get_preamble_type((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status))) as i32)) == ((4 as i32))) {
            __anon_rec_137a4a6a6640::__bf_set_stbc((((&raw mut (*(cdp_rx_ppdu)).u)) as *mut __anon_rec_137a4a6a6640), ((((((((((*(ppdu_info)).rx_status).he_data3) as i32)) >> (((15 as i32)) as u32))) & ((1 as i32)))) as u32));
            __anon_rec_137a4a6a6640::__bf_set_dcm((((&raw mut (*(cdp_rx_ppdu)).u)) as *mut __anon_rec_137a4a6a6640), ((((((((((*(ppdu_info)).rx_status).he_data3) as i32)) >> (((12 as i32)) as u32))) & ((1 as i32)))) as u32));
        }
    }
    {
        if core::hint::unlikely((!(((num_users) <= ((((37 as i32)) as u32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"num_users <= 37\0".as_ptr()) as *mut u8), ((b"dp_rx_mon_populate_cfr_ppdu_info\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_rx_mon.c\0".as_ptr()) as *mut u8), (141 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    dp_rx_mon_handle_cfr_mu_info(pdev, ppdu_info, cdp_rx_ppdu);
    rx_user_status = (((((((&raw mut (*(ppdu_info)).rx_user_status)) as *mut mon_rx_user_status)).wrapping_offset((((num_users).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut mon_rx_user_status);
    sw_peer_id = ((mon_rx_user_status::__bf_get_sw_peer_id(((rx_user_status) as *const mon_rx_user_status))) as u16);
    (*(cdp_rx_ppdu)).num_users = ((num_users) as u8);
    peer = dp_peer_get_ref_by_id(soc, sw_peer_id, (((6 as i32)) as u32));
    if (!(!(peer).is_null())) {
        cdp_rx_indication_ppdu::__bf_set_peer_id(((cdp_rx_ppdu) as *mut cdp_rx_indication_ppdu), (((65535 as i32)) as u32));
        return;
    }
    cdp_rx_indication_ppdu::__bf_set_peer_id(((cdp_rx_ppdu) as *mut cdp_rx_indication_ppdu), (((*(peer)).peer_id) as u32));
    (*(cdp_rx_ppdu)).vdev_id = (*((*(peer)).vdev)).vdev_id;
    dp_peer_unref_delete(peer, (((6 as i32)) as u32));
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_cfr_rcc_mode_status(mut pdev: *mut dp_pdev) -> bool {
    return (*(pdev)).cfr_rcc_mode;
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_populate_cfr_info(mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info, mut cdp_rx_ppdu: *mut cdp_rx_indication_ppdu) {
    let mut cfr_info: *mut cdp_rx_ppdu_cfr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_rx_ppdu_cfr_info);
    if core::hint::likely((!(dp_cfr_rcc_mode_status(pdev)))) {
        return;
    }
    cfr_info = (((&raw mut (*(cdp_rx_ppdu)).cfr_info)) as *mut cdp_rx_ppdu_cfr_info);
    (*(cfr_info)).bb_captured_channel = ((*(ppdu_info)).cfr_info).bb_captured_channel;
    (*(cfr_info)).bb_captured_timeout = ((*(ppdu_info)).cfr_info).bb_captured_timeout;
    (*(cfr_info)).bb_captured_reason = ((*(ppdu_info)).cfr_info).bb_captured_reason;
    (*(cfr_info)).rx_location_info_valid = ((*(ppdu_info)).cfr_info).rx_location_info_valid;
    (*(cfr_info)).chan_capture_status = ((*(ppdu_info)).cfr_info).chan_capture_status;
    (*(cfr_info)).rtt_che_buffer_pointer_high8 = ((*(ppdu_info)).cfr_info).rtt_che_buffer_pointer_high8;
    (*(cfr_info)).rtt_che_buffer_pointer_low32 = ((*(ppdu_info)).cfr_info).rtt_che_buffer_pointer_low32;
    (*(cfr_info)).rtt_cfo_measurement = ((*(ppdu_info)).cfr_info).rtt_cfo_measurement;
    (*(cfr_info)).agc_gain_info0 = ((*(ppdu_info)).cfr_info).agc_gain_info0;
    (*(cfr_info)).agc_gain_info1 = ((*(ppdu_info)).cfr_info).agc_gain_info1;
    (*(cfr_info)).agc_gain_info2 = ((*(ppdu_info)).cfr_info).agc_gain_info2;
    (*(cfr_info)).agc_gain_info3 = ((*(ppdu_info)).cfr_info).agc_gain_info3;
    (*(cfr_info)).rx_start_ts = ((*(ppdu_info)).cfr_info).rx_start_ts;
    (*(cfr_info)).mcs_rate = ((*(ppdu_info)).cfr_info).mcs_rate;
    (*(cfr_info)).gi_type = ((*(ppdu_info)).cfr_info).gi_type;
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_update_cfr_dbg_stats(mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info) {
    let mut cfr: *mut hal_rx_ppdu_cfr_info = (((&raw mut (*(ppdu_info)).cfr_info)) as *mut hal_rx_ppdu_cfr_info);
    {
        if core::hint::likely(!(pdev).is_null()) {
            { let __lp = ((((((&raw mut (((*(pdev)).stats).rcc).chan_capture_status)) as *mut u64)).wrapping_offset(((*(cfr)).chan_capture_status) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
        }
    }
    if (*(cfr)).rx_location_info_valid {
        {
            if core::hint::likely(!(pdev).is_null()) {
                { let __lp = ((&raw mut (((*(pdev)).stats).rcc).rx_loc_info_valid_cnt)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            }
        }
        if (*(cfr)).bb_captured_channel {
            {
                if core::hint::likely(!(pdev).is_null()) {
                    { let __lp = ((&raw mut (((*(pdev)).stats).rcc).bb_captured_channel_cnt)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
            {
                if core::hint::likely(!(pdev).is_null()) {
                    { let __lp = ((((((&raw mut (((*(pdev)).stats).rcc).reason_cnt)) as *mut u64)).wrapping_offset(((*(cfr)).bb_captured_reason) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                }
            }
        } else {
            if (*(cfr)).bb_captured_timeout {
                {
                    if core::hint::likely(!(pdev).is_null()) {
                        { let __lp = ((&raw mut (((*(pdev)).stats).rcc).bb_captured_timeout_cnt)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
                {
                    if core::hint::likely(!(pdev).is_null()) {
                        { let __lp = ((((((&raw mut (((*(pdev)).stats).rcc).reason_cnt)) as *mut u64)).wrapping_offset(((*(cfr)).bb_captured_reason) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_handle_cfr(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info) {
    let mut ppdu_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cdp_rx_ppdu: *mut cdp_rx_indication_ppdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_rx_indication_ppdu);
    dp_update_cfr_dbg_stats(pdev, ppdu_info);
    if (!(((*(ppdu_info)).cfr_info).bb_captured_channel)) {
        return;
    }
    ppdu_nbuf = qdf_nbuf_alloc_fl((*(soc)).osdev, (368u64), (0 as i32), (0 as i32), (0 as i32), ((b"dp_rx_handle_cfr\0".as_ptr()) as *const u8), (((247 as i32)) as u32));
    if !(ppdu_nbuf).is_null() {
        cdp_rx_ppdu = (((*(ppdu_nbuf)).data) as *mut cdp_rx_indication_ppdu);
        dp_rx_mon_populate_cfr_info(pdev, ppdu_info, cdp_rx_ppdu);
        dp_rx_mon_populate_cfr_ppdu_info(pdev, ppdu_info, cdp_rx_ppdu);
        qdf_nbuf_put_tail(ppdu_nbuf, (368u64));
        dp_wdi_event_handler((((268 as i32)) as u32), soc, ((ppdu_nbuf) as *mut core::ffi::c_void), (((65535 as i32)) as u16), ((1 as i32)).wrapping_neg(), (*(pdev)).pdev_id);
    }
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_populate_cfr_non_assoc_sta(mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info, mut cdp_rx_ppdu: *mut cdp_rx_indication_ppdu) {
    if (!(dp_cfr_rcc_mode_status(pdev))) {
        return;
    }
    if ((*(ppdu_info)).cfr_info).bb_captured_channel {
        dp_rx_mon_populate_cfr_ppdu_info(pdev, ppdu_info, cdp_rx_ppdu);
    }
}

// source line 1700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_handle_smart_mesh_mode(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info, mut nbuf: *mut sk_buff, mut mac_id: u8) -> i32 {
    let mut size: u8 = (0 as u8);
    let mut mon_vdev: *mut dp_mon_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_vdev);
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, mac_id);
    if (!(!((*(mon_mac)).mvdev).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"[%s]:[%d] Monitor vdev is NULL !!\0".as_ptr()) as *const u8), ((b"dp_rx_handle_smart_mesh_mode\0".as_ptr()) as *const u8), (1711 as i32));
        return (1 as i32);
    }
    mon_vdev = (*((*(mon_mac)).mvdev)).monitor_vdev;
    if (!(!(((*(ppdu_info)).msdu_info).first_msdu_payload).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"[%s]:[%d] First msdu payload not present\0".as_ptr()) as *const u8), ((b"dp_rx_handle_smart_mesh_mode\0".as_ptr()) as *const u8), (1720 as i32));
        return (1 as i32);
    }
    size = ((((((((((((*(ppdu_info)).msdu_info).first_msdu_payload) as usize as isize).wrapping_sub((qdf_nbuf_data(nbuf)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add((((4 as i32)) as i64)))) as u8);
    ((*(ppdu_info)).msdu_info).first_msdu_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(qdf_nbuf_pull_head(nbuf, ((size) as u64))).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"[%s]:[%d] No header present\0".as_ptr()) as *const u8), ((b"dp_rx_handle_smart_mesh_mode\0".as_ptr()) as *const u8), (1732 as i32));
        return (1 as i32);
    }
    qdf_nbuf_trim_tail(nbuf, ((qdf_nbuf_len(nbuf)).wrapping_sub(((((*(ppdu_info)).msdu_info).payload_len) as u64))));
    if (!((qdf_nbuf_update_radiotap((((&raw mut ((*(mon_mac)).ppdu_info).rx_status)) as *mut mon_rx_status), nbuf, qdf_nbuf_headroom(nbuf))) != 0)) {
        {
            if core::hint::likely(!(pdev).is_null()) {
                { let __lp = ((&raw mut (((*(pdev)).stats).dropped).mon_radiotap_update_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return (1 as i32);
    }
    (((*(mon_vdev)).osif_rx_mon).unwrap_unchecked())((*((*(mon_mac)).mvdev)).osif_vdev, nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    mon_rx_status::__bf_set_monitor_direct_used((((&raw mut ((*(mon_mac)).ppdu_info).rx_status)) as *mut mon_rx_status), (0 as u32));
    return (0 as i32);
}

// source line 2109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_nbuf_prepare(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) -> *mut sk_buff {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nbuf_retry_count: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    {
        nbuf_retry_count = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = nbuf_retry_count; let __nv = (__old).wrapping_add(1); nbuf_retry_count = __nv; __old }; }
            if !(((nbuf_retry_count) < ((20 as i32)))) { break '__kf_loop_1; }
            nbuf = qdf_nbuf_alloc_no_recycler_fl((1472 as u64), (128 as i32), (128 as i32), ((b"dp_rx_nbuf_prepare\0".as_ptr()) as *const u8), (((2122 as i32)) as u32));
            if (!(!(nbuf).is_null())) {
                {
                    if core::hint::likely(!(pdev).is_null()) {
                        { let __lp = ((&raw mut (((*(pdev)).stats).replenish).nbuf_alloc_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                continue '__kf_loop_1;
            }
            buf = qdf_nbuf_data(nbuf);
            memset(((buf) as *mut core::ffi::c_void), (0 as i32), (1472 as u64));
            ret = qdf_nbuf_map_nbytes_single((*(soc)).osdev, nbuf, (((2 as i32)) as u32), (((1472 as u64)) as i32));
            if core::hint::unlikely((((0 as u32)) != (ret))) {
                qdf_nbuf_free(nbuf);
                {
                    if core::hint::likely(!(pdev).is_null()) {
                        { let __lp = ((&raw mut (((*(pdev)).stats).replenish).map_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                continue '__kf_loop_1;
            }
            break '__kf_loop_1;
        }
    }
    if core::hint::unlikely(((nbuf_retry_count) >= ((20 as i32)))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    return nbuf;
}

// source line 2157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_process(mut soc: *mut dp_soc, mut int_ctx: *mut dp_intr, mut mac_id: u32, mut quota: u32) -> u32 {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    if ((!(mon_soc).is_null()) && (((*(mon_soc)).mon_rx_process).is_some())) {
        return (((*(mon_soc)).mon_rx_process).unwrap_unchecked())(soc, int_ctx, mac_id, quota);
    }
    return (0 as u32);
}

// source line 2233
#[inline(always)]
unsafe extern "C" fn dp_send_mgmt_packet_to_stack(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut pdev: *mut dp_pdev, mut mon_mac: *mut dp_mon_mac) -> u32 {
    return (0 as u32);
}

// source line 2241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_process_dest_pktlog(mut soc: *mut dp_soc, mut mac_id: u32, mut mpdu: *mut sk_buff) -> u32 {
    let mut event: u32 = 0 as u32;
    let mut msdu_timestamp: u32 = (0 as u32);
    let mut pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut r#type: u8 = 0 as u8;
    let mut subtype: u8 = 0 as u8;
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
    if (*(mon_pdev)).rx_pktlog_cbf {
        if (qdf_nbuf_get_nr_frags(mpdu)) != 0 {
            data = qdf_nbuf_get_frag_addr(mpdu, (0 as u8));
        } else {
            data = ((qdf_nbuf_data(mpdu)) as *mut core::ffi::c_void);
        }
        event = (((292 as i32)) as u32);
        wh = ((data) as *mut ieee80211_frame);
        r#type = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((12 as i32)))) as u8);
        subtype = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) as u8);
        if ((((((r#type) as i32)) == ((0 as i32)))) && (((((subtype) as i32)) == ((224 as i32))))) {
            msdu_timestamp = (((((*(mon_mac)).ppdu_info).rx_status).tsft) as u32);
            dp_rx_populate_cbf_hdr(soc, mac_id, event, mpdu, msdu_timestamp);
        }
    }
    return (0 as u32);
}

// source line 2287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_deliver(mut soc: *mut dp_soc, mut mac_id: u32, mut head_msdu: *mut sk_buff, mut tail_msdu: *mut sk_buff) -> u32 {
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut rs: *mut cdp_mon_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_mon_status);
    let mut mon_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut mon_mpdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut mon_vdev: *mut dp_mon_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_vdev);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    '__lbl_mon_deliver_fail: {
        pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
        mon_mpdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        if (!(!(pdev).is_null())) {
            break '__lbl_mon_deliver_fail;
        }
        mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
        mon_pdev = (*(pdev)).monitor_pdev;
        if (((((((((!(!(mon_mac).is_null()))) && ((!(!((*(mon_mac)).mvdev).is_null()))))) && ((!(((*(mon_pdev)).mcopy_mode) != 0))))) && ((!((*(mon_pdev)).rx_pktlog_cbf))))) && ((((*(mon_mac)).mon_chan_num) == ((65535 as i32))))) {
            break '__lbl_mon_deliver_fail;
        }
        rs = (((&raw mut (*(mon_mac)).rx_mon_recv_status)) as *mut cdp_mon_status);
        mon_mpdu = dp_rx_mon_restitch_mpdu(soc, mac_id, head_msdu, tail_msdu, rs);
        if (!(!(mon_mpdu).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: MPDU restitch failed, free buffers\0".as_ptr()) as *const u8), ((b"dp_rx_mon_deliver\0".as_ptr()) as *const u8));
            break '__lbl_mon_deliver_fail;
        }
        dp_rx_mon_process_dest_pktlog(soc, mac_id, mon_mpdu);
        if ((*(mon_pdev)).mcopy_mode) != 0 {
            return dp_send_mgmt_packet_to_stack(soc, mon_mpdu, pdev, mon_mac);
        }
        if ((((((!((*(mon_mac)).mvdev).is_null()) && (!((*((*(mon_mac)).mvdev)).osif_vdev).is_null()))) && (!((*((*(mon_mac)).mvdev)).monitor_vdev).is_null()))) && (((*((*((*(mon_mac)).mvdev)).monitor_vdev)).osif_rx_mon).is_some())) {
            mon_vdev = (*((*(mon_mac)).mvdev)).monitor_vdev;
            (((*(mon_mac)).ppdu_info).rx_status).ppdu_id = (((((*(mon_mac)).ppdu_info).com_info).ppdu_id) as u16);
            (((*(mon_mac)).ppdu_info).rx_status).device_id = (((*(soc)).device_id) as u16);
            (((*(mon_mac)).ppdu_info).rx_status).chan_noise_floor = (*(pdev)).chan_noise_floor;
            dp_handle_tx_capture(soc, pdev, mon_mpdu);
            if (!((qdf_nbuf_update_radiotap((((&raw mut ((*(mon_mac)).ppdu_info).rx_status)) as *mut mon_rx_status), mon_mpdu, qdf_nbuf_headroom(mon_mpdu))) != 0)) {
                {
                    if core::hint::likely(!(pdev).is_null()) {
                        { let __lp = ((&raw mut (((*(pdev)).stats).dropped).mon_radiotap_update_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                qdf_nbuf_free(mon_mpdu);
                return (((4 as i32)) as u32);
            }
            dp_rx_mon_update_pf_tag_to_buf_headroom(soc, mon_mpdu);
            (((*(mon_vdev)).osif_rx_mon).unwrap_unchecked())((*((*(mon_mac)).mvdev)).osif_vdev, mon_mpdu, (((((&raw mut ((*(mon_mac)).ppdu_info).rx_status)) as *mut mon_rx_status)) as *mut core::ffi::c_void));
        } else {
            __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: mon_mpdu=%pK monitor_vdev %pK osif_vdev %pK\0".as_ptr()) as *const u8), soc, mon_mpdu, (*(mon_mac)).mvdev, (if !((*(mon_mac)).mvdev).is_null() { (*((*(mon_mac)).mvdev)).osif_vdev } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_osif_vdev_t) }));
            qdf_nbuf_free(mon_mpdu);
            return (((4 as i32)) as u32);
        }
        return (0 as u32);
    } // label: mon_deliver_fail
    mon_skb = head_msdu;
    '__kf_loop_1: while !(mon_skb).is_null() {
        skb_next = qdf_nbuf_next(mon_skb);
        __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: [%s][%d] mon_skb=%pK len %u\0".as_ptr()) as *const u8), soc, ((b"dp_rx_mon_deliver\0".as_ptr()) as *const u8), (2371 as i32), mon_skb, (*(mon_skb)).len);
        qdf_nbuf_free(mon_skb);
        mon_skb = skb_next;
    }
    return (((4 as i32)) as u32);
    0 as u32
}

// source line 2379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_deliver_non_std(mut soc: *mut dp_soc, mut mac_id: u32) -> u32 {
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut osif_rx_mon: Option<unsafe extern "C" fn(*mut ol_osif_vdev_t, *mut sk_buff, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut ol_osif_vdev_t, *mut sk_buff, *mut core::ffi::c_void)>::None);
    let mut dummy_msdu: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_vdev: *mut dp_mon_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_vdev);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    '__lbl_mon_deliver_non_std_fail: {
        '__lbl_allocate_dummy_msdu_fail: {
            pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
            if (((!(!(pdev).is_null()))) || ((!(!((*(pdev)).monitor_pdev).is_null())))) {
                break '__lbl_mon_deliver_non_std_fail;
            }
            mon_pdev = (*(pdev)).monitor_pdev;
            mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
            if (((((((!(!(mon_mac).is_null()))) || ((!(!((*(mon_mac)).mvdev).is_null()))))) || ((!(!((*((*(mon_mac)).mvdev)).monitor_vdev).is_null()))))) || ((!(((*((*((*(mon_mac)).mvdev)).monitor_vdev)).osif_rx_mon).is_some())))) {
                break '__lbl_mon_deliver_non_std_fail;
            }
            mon_vdev = (*((*(mon_mac)).mvdev)).monitor_vdev;
            osif_rx_mon = (*(mon_vdev)).osif_rx_mon;
            dummy_msdu = qdf_nbuf_alloc_fl((*(soc)).osdev, (((512 as i32)) as u64), (512 as i32), (4 as i32), (0 as i32), ((b"dp_rx_mon_deliver_non_std\0".as_ptr()) as *const u8), (((2404 as i32)) as u32));
            if (!(!(dummy_msdu).is_null())) {
                break '__lbl_allocate_dummy_msdu_fail;
            }
            qdf_nbuf_set_pktlen(dummy_msdu, (0 as u32));
            qdf_nbuf_set_next(dummy_msdu, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            (((*(mon_mac)).ppdu_info).rx_status).ppdu_id = (((((*(mon_mac)).ppdu_info).com_info).ppdu_id) as u16);
            if (!((qdf_nbuf_update_radiotap((((&raw mut ((*(mon_mac)).ppdu_info).rx_status)) as *mut mon_rx_status), dummy_msdu, qdf_nbuf_headroom(dummy_msdu))) != 0)) {
                {
                    if core::hint::likely(!(pdev).is_null()) {
                        { let __lp = ((&raw mut (((*(pdev)).stats).dropped).mon_radiotap_update_err)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                qdf_nbuf_free(dummy_msdu);
                break '__lbl_mon_deliver_non_std_fail;
            }
            ((osif_rx_mon).unwrap_unchecked())((*((*(mon_mac)).mvdev)).osif_vdev, dummy_msdu, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            return (0 as u32);
        } // label: allocate_dummy_msdu_fail
        __qdf_trace_noop((((133 as i32)) as u32), ((b"%pK: mon_skb=%pK \0".as_ptr()) as *const u8), soc, dummy_msdu);
    } // label: mon_deliver_non_std_fail
    return (((4 as i32)) as u32);
    0 as u32
}

// source line 2447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_process_peer_based_pktlog(mut soc: *mut dp_soc, mut ppdu_info: *mut hal_rx_ppdu_info, mut status_nbuf: *mut sk_buff, mut pdev_id: u32) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut rx_user_status: *mut mon_rx_user_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mon_rx_user_status);
    let mut num_users: u32 = ((((*(ppdu_info)).com_info).num_users) as u32);
    let mut sw_peer_id: u16 = 0 as u16;
    if (!((num_users) != 0)) {
        return;
    }
    {
        if core::hint::unlikely((!(((num_users) <= ((((37 as i32)) as u32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"num_users <= 37\0".as_ptr()) as *mut u8), ((b"dp_rx_process_peer_based_pktlog\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_rx_mon.c\0".as_ptr()) as *mut u8), (2460 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    rx_user_status = (((((((&raw mut (*(ppdu_info)).rx_user_status)) as *mut mon_rx_user_status)).wrapping_offset((((num_users).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut mon_rx_user_status);
    sw_peer_id = ((mon_rx_user_status::__bf_get_sw_peer_id(((rx_user_status) as *const mon_rx_user_status))) as u16);
    peer = dp_peer_get_ref_by_id(soc, sw_peer_id, (((6 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return;
    }
    if (((((((((*(peer)).peer_id) as i32)) != ((65535 as i32)))) && (!((*(peer)).monitor_peer).is_null()))) && (((((*((*(peer)).monitor_peer)).peer_based_pktlog_filter) as i32)) != 0)) {
        dp_wdi_event_handler((((265 as i32)) as u32), soc, ((status_nbuf) as *mut core::ffi::c_void), (*(peer)).peer_id, ((1 as i32)).wrapping_neg(), ((pdev_id) as u8));
    }
    dp_peer_unref_delete(peer, (((6 as i32)) as u32));
}

// source line 2484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_rx_add_tlv(mut id: u8, mut len: u16, mut value: *mut core::ffi::c_void, mut mpdu_nbuf: *mut sk_buff) -> u32 {
    let mut dest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut num_bytes_pushed: u32 = (0 as u32);
    dest = qdf_nbuf_push_head(mpdu_nbuf, (1u64));
    if core::hint::likely(!(dest).is_null()) {
        (*(dest)) = id;
        { let __old = num_bytes_pushed; let __nv = __old.wrapping_add((((1u64)) as u32)); num_bytes_pushed = __nv; __nv };
    }
    dest = qdf_nbuf_push_head(mpdu_nbuf, (2u64));
    if core::hint::likely(!(dest).is_null()) {
        (*(((dest) as *mut u16))) = len;
        { let __old = num_bytes_pushed; let __nv = __old.wrapping_add((((2u64)) as u32)); num_bytes_pushed = __nv; __nv };
    }
    dest = qdf_nbuf_push_head(mpdu_nbuf, ((len) as u64));
    if core::hint::likely(!(dest).is_null()) {
        qdf_mem_copy(((dest) as *mut core::ffi::c_void), ((value) as *const core::ffi::c_void), ((len) as u32));
        { let __old = num_bytes_pushed; let __nv = __old.wrapping_add(((len) as u32)); num_bytes_pushed = __nv; __nv };
    }
    return num_bytes_pushed;
}

// source line 2514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_rx_stats_update_rssi_dbm_params(mut mon_pdev: *mut dp_mon_pdev, mut ppdu_info: *mut hal_rx_ppdu_info) {
    ((*(ppdu_info)).rx_status).rssi_offset = ((*(mon_pdev)).rssi_offsets).rssi_offset;
    ((*(ppdu_info)).rx_status).rssi_dbm_conv_support = (*(mon_pdev)).rssi_dbm_conv_support;
    ((*(ppdu_info)).rx_status).chan_noise_floor = ((((*(mon_pdev)).rssi_offsets).rssi_offset) as i16);
}

