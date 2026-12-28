// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_stc
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_stc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_stc_track_flow_features(mut dp_stc: *mut wlan_dp_stc, mut nbuf: *mut sk_buff, mut flow_entry: *mut wlan_dp_stc_flow_table_entry, mut vdev_id: u8, mut peer_id: u16, mut pkt_len: u16, mut metadata: u32) -> u32 {
    let mut curr_pkt_ts: u64 = 0 as u64;
    let mut pkt_iat: u64 = 0 as u64;
    let mut s: u16 = 0 as u16;
    let mut w: u16 = 0 as u16;
    let mut txrx_min_max_stats: *mut wlan_dp_stc_txrx_min_max_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_txrx_min_max_stats);
    let mut win_1: *mut wlan_dp_stc_txrx_min_max_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_txrx_min_max_stats);
    let mut win_2: *mut wlan_dp_stc_txrx_min_max_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_txrx_min_max_stats);
    let mut time_delta: u32 = 0 as u32;
    let mut bytes: u32 = 0 as u32;
    let mut burst_stats: *mut wlan_dp_stc_burst_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_burst_stats);
    let mut burst_dur: u32 = 0 as u32;
    let mut burst_size: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                curr_pkt_ts = dp_stc_get_timestamp();
                pkt_iat = (0 as u64);
                if (((*(flow_entry)).metadata) != (metadata)) {
                    qdf_mem_zero(((flow_entry) as *mut core::ffi::c_void), (((384u64)) as u32));
                    (*(flow_entry)).metadata = metadata;
                }
                if ((*(flow_entry)).prev_pkt_arrival_ts) != 0 {
                    pkt_iat = ((curr_pkt_ts).wrapping_sub((*(flow_entry)).prev_pkt_arrival_ts));
                    {
                        { let __lp = ((&raw mut ((*(flow_entry)).txrx_stats).pkt_iat_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(pkt_iat); *__lp = __nv; __nv };
                        if ((((((*(flow_entry)).txrx_stats).pkt_iat_min) == ((0 as u64)))) || (((((*(flow_entry)).txrx_stats).pkt_iat_min) > (pkt_iat)))) {
                            ((*(flow_entry)).txrx_stats).pkt_iat_min = pkt_iat;
                        }
                        if ((((*(flow_entry)).txrx_stats).pkt_iat_max) < (pkt_iat)) {
                            ((*(flow_entry)).txrx_stats).pkt_iat_max = pkt_iat;
                        }
                    }
                }
                { let __lp = ((&raw mut ((*(flow_entry)).txrx_stats).bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((pkt_len) as u64)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(flow_entry)).txrx_stats).pkts)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    if ((((((*(flow_entry)).txrx_stats).pkt_size_min) == ((0 as u32)))) || (((((*(flow_entry)).txrx_stats).pkt_size_min) > (((pkt_len) as u32))))) {
                        ((*(flow_entry)).txrx_stats).pkt_size_min = ((pkt_len) as u32);
                    }
                    if ((((*(flow_entry)).txrx_stats).pkt_size_max) < (((pkt_len) as u32))) {
                        ((*(flow_entry)).txrx_stats).pkt_size_max = ((pkt_len) as u32);
                    }
                }
                s = ((__anon_rec_396bdd23e807::__bf_get_sample_idx((((&raw mut ((*(flow_entry)).idx).s)) as *const __anon_rec_396bdd23e807))) as u16);
                w = ((__anon_rec_396bdd23e807::__bf_get_win_idx((((&raw mut ((*(flow_entry)).idx).s)) as *const __anon_rec_396bdd23e807))) as u16);
                if ((((((s) as i32)) < ((5 as i32)))) && (((((w) as i32)) < ((2 as i32))))) {
                    if ((((((w) as i32)) != ((0 as i32)))) && ((!(((*(flow_entry)).win_transition_complete) != 0)))) {
                        win_1 = (((((((((((&raw mut (*(flow_entry)).txrx_min_max_stats)) as *mut [wlan_dp_stc_txrx_min_max_stats; 2])).wrapping_offset((s) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats);
                        win_2 = (((((((((((&raw mut (*(flow_entry)).txrx_min_max_stats)) as *mut [wlan_dp_stc_txrx_min_max_stats; 2])).wrapping_offset((s) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats)).wrapping_offset((w) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats);
                        (*(win_2)).pkt_size_min = (*(win_1)).pkt_size_min;
                        (*(win_2)).pkt_size_max = (*(win_1)).pkt_size_max;
                        (*(win_2)).pkt_iat_min = (*(win_1)).pkt_iat_min;
                        (*(win_2)).pkt_iat_max = (*(win_1)).pkt_iat_max;
                        (*(flow_entry)).win_transition_complete = (((1 as i32)) as u8);
                    } else {
                        (*(flow_entry)).win_transition_complete = (0 as u8);
                    }
                    txrx_min_max_stats = (((((((((((&raw mut (*(flow_entry)).txrx_min_max_stats)) as *mut [wlan_dp_stc_txrx_min_max_stats; 2])).wrapping_offset((s) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats)).wrapping_offset((w) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats);
                    {
                        if (((((*(txrx_min_max_stats)).pkt_size_min) == ((0 as u32)))) || ((((*(txrx_min_max_stats)).pkt_size_min) > (((pkt_len) as u32))))) {
                            (*(txrx_min_max_stats)).pkt_size_min = ((pkt_len) as u32);
                        }
                        if (((*(txrx_min_max_stats)).pkt_size_max) < (((pkt_len) as u32))) {
                            (*(txrx_min_max_stats)).pkt_size_max = ((pkt_len) as u32);
                        }
                    }
                    {
                        if (((((*(txrx_min_max_stats)).pkt_iat_min) == ((0 as u64)))) || ((((*(txrx_min_max_stats)).pkt_iat_min) > (pkt_iat)))) {
                            (*(txrx_min_max_stats)).pkt_iat_min = pkt_iat;
                        }
                        if (((*(txrx_min_max_stats)).pkt_iat_max) < (pkt_iat)) {
                            (*(txrx_min_max_stats)).pkt_iat_max = pkt_iat;
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: check_burst
            1 => {
                let __kf_sw_s_1: usize = match (((*(flow_entry)).burst_state) as i128) {
                    0 => 0,
                    1 => 1,
                    2 => 2,
                    _ => 3,
                };
                '__kf_sw_1: {
                    if __kf_sw_s_1 <= 0 {
                        (*(flow_entry)).burst_start_time = curr_pkt_ts;
                        (*(flow_entry)).burst_state = (((1 as i32)) as u32);
                    }
                    if __kf_sw_s_1 <= 1 {
                        {
                            time_delta = ((((curr_pkt_ts).wrapping_sub((*(flow_entry)).burst_start_time))) as u32);
                            bytes = (*(flow_entry)).burst_start_detect_bytes;
                            if ((((time_delta) < ((((10000000 as i32)) as u32)))) && (((((bytes).wrapping_add(((pkt_len) as u32)))) < ((((5000 as i32)) as u32))))) {
                                { let __lp = ((&raw mut (*(flow_entry)).burst_start_detect_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((pkt_len) as u32)); *__lp = __nv; __nv };
                            } else {
                                if ((((time_delta) > ((((10000000 as i32)) as u32)))) && (((bytes) < ((((5000 as i32)) as u32))))) {
                                    (*(flow_entry)).burst_state = (0 as u32);
                                    (*(flow_entry)).burst_start_detect_bytes = (0 as u32);
                                    (*(flow_entry)).cur_burst_bytes = (0 as u32);
                                    __kforge_lbl = 1; continue '__kforge_sm;
                                } else {
                                    if ((((time_delta) < ((((10000000 as i32)) as u32)))) && (((((bytes).wrapping_add(((pkt_len) as u32)))) > ((((5000 as i32)) as u32))))) {
                                        { let __lp = ((&raw mut (*(flow_entry)).burst_start_detect_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((pkt_len) as u32)); *__lp = __nv; __nv };
                                        (*(flow_entry)).burst_state = (((2 as i32)) as u32);
                                        { let __lp = ((&raw mut ((*(flow_entry)).burst_stats).burst_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                        { let __lp = ((&raw mut (*(flow_entry)).cur_burst_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(flow_entry)).burst_start_detect_bytes); *__lp = __nv; __nv };
                                    } else {
                                        (*(flow_entry)).burst_start_time = curr_pkt_ts;
                                        (*(flow_entry)).burst_state = (((1 as i32)) as u32);
                                        (*(flow_entry)).burst_start_detect_bytes = ((pkt_len) as u32);
                                        (*(flow_entry)).cur_burst_bytes = (0 as u32);
                                    }
                                }
                            }
                            break '__kf_sw_1;
                        }
                    }
                    if __kf_sw_s_1 <= 2 {
                        {
                            if ((pkt_iat) > ((((1500000000 as i32)) as u64))) {
                                (*(flow_entry)).burst_state = (0 as u32);
                                burst_stats = (((&raw mut (*(flow_entry)).burst_stats)) as *mut wlan_dp_stc_burst_stats);
                                burst_dur = (((((*(flow_entry)).prev_pkt_arrival_ts).wrapping_sub((*(flow_entry)).burst_start_time))) as u32);
                                burst_size = (*(flow_entry)).cur_burst_bytes;
                                {
                                    { let __lp = ((&raw mut (*(burst_stats)).burst_duration_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((burst_dur) as u64)); *__lp = __nv; __nv };
                                    if (((((*(burst_stats)).burst_duration_min) == ((0 as u64)))) || ((((*(burst_stats)).burst_duration_min) > (((burst_dur) as u64))))) {
                                        (*(burst_stats)).burst_duration_min = ((burst_dur) as u64);
                                    }
                                    if (((*(burst_stats)).burst_duration_max) < (((burst_dur) as u64))) {
                                        (*(burst_stats)).burst_duration_max = ((burst_dur) as u64);
                                    }
                                }
                                {
                                    { let __lp = ((&raw mut (*(burst_stats)).burst_size_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((burst_size) as u64)); *__lp = __nv; __nv };
                                    if (((((*(burst_stats)).burst_size_min) == ((0 as u32)))) || ((((*(burst_stats)).burst_size_min) > (burst_size)))) {
                                        (*(burst_stats)).burst_size_min = burst_size;
                                    }
                                    if (((*(burst_stats)).burst_size_max) < (burst_size)) {
                                        (*(burst_stats)).burst_size_max = burst_size;
                                    }
                                }
                                (*(flow_entry)).burst_start_time = curr_pkt_ts;
                                (*(flow_entry)).burst_state = (0 as u32);
                                (*(flow_entry)).burst_start_detect_bytes = (0 as u32);
                                (*(flow_entry)).cur_burst_bytes = (0 as u32);
                                pkt_iat = (0 as u64);
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            { let __lp = ((&raw mut (*(flow_entry)).cur_burst_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((pkt_len) as u32)); *__lp = __nv; __nv };
                            break '__kf_sw_1;
                        }
                    }
                    if __kf_sw_s_1 <= 3 {
                        break '__kf_sw_1;
                    }
                }
                (*(flow_entry)).prev_pkt_arrival_ts = curr_pkt_ts;
                return (0 as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 207
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_get_valid_sampling_flow_count(mut dp_stc: *mut wlan_dp_stc) -> i32 {
    return qdf_atomic_read((((&raw mut (*((*(dp_stc)).sampling_flow_table)).num_valid_entries)) as *mut atomic_t));
}

// source line 213
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_get_avail_flow_quota(mut dp_stc: *mut wlan_dp_stc, mut bidi: *mut u8, mut tx: *mut u8, mut rx: *mut u8) {
    let mut s_table: *mut wlan_dp_stc_sampling_table = (*(dp_stc)).sampling_flow_table;
    (*(bidi)) = (((((16 as i32)).wrapping_sub(qdf_atomic_read((((&raw mut (*(s_table)).num_bidi_flows)) as *mut atomic_t))))) as u8);
    (*(tx)) = (((((8 as i32)).wrapping_sub(qdf_atomic_read((((&raw mut (*(s_table)).num_tx_only_flows)) as *mut atomic_t))))) as u8);
    (*(rx)) = (((((8 as i32)).wrapping_sub(qdf_atomic_read((((&raw mut (*(s_table)).num_rx_only_flows)) as *mut atomic_t))))) as u8);
}

// source line 229
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_fill_rx_flow_candidate(mut dp_stc: *mut wlan_dp_stc, mut candidate: *mut wlan_dp_stc_sampling_candidate, mut rx_flow_id: u16, mut rx_flow_metadata: u32) {
    (*(candidate)).rx_flow_id = rx_flow_id;
    (*(candidate)).rx_flow_metadata = rx_flow_metadata;
    { let __lp = ((&raw mut (*(candidate)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(candidate)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
}

// source line 241
#[inline(always)]
unsafe extern "C" fn wlan_dp_get_rx_flow_hdl(mut dp_ctx: *mut wlan_dp_psoc_context, mut flow_id: u8) -> *mut dp_fisa_rx_sw_ft {
    let mut fisa_hdl: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    return (((((((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft)).wrapping_offset((flow_id) as isize))) as *mut dp_fisa_rx_sw_ft);
}

// source line 249
#[inline(always)]
unsafe extern "C" fn wlan_dp_get_tx_flow_hdl(mut dp_ctx: *mut wlan_dp_psoc_context, mut flow_id: u8) -> *mut wlan_dp_spm_flow_info {
    if (!(!((*(dp_ctx)).gl_flow_recs).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    }
    return (((((*(dp_ctx)).gl_flow_recs).wrapping_offset((flow_id) as isize))) as *mut wlan_dp_spm_flow_info);
}

// source line 258
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_fill_bidi_flow_candidate(mut dp_stc: *mut wlan_dp_stc, mut candidate: *mut wlan_dp_stc_sampling_candidate, mut tx_flow_id: u16, mut tx_flow_metadata: u32, mut rx_flow_id: u16, mut rx_flow_metadata: u32) {
    (*(candidate)).tx_flow_id = tx_flow_id;
    (*(candidate)).tx_flow_metadata = tx_flow_metadata;
    (*(candidate)).rx_flow_id = rx_flow_id;
    (*(candidate)).rx_flow_metadata = rx_flow_metadata;
    { let __lp = ((&raw mut (*(candidate)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(candidate)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(candidate)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
}

// source line 275
#[inline(always)]
unsafe extern "C" fn wlan_dp_move_candidate_to_sample_table(mut dp_stc: *mut wlan_dp_stc, mut candidate: *mut wlan_dp_stc_sampling_candidate, mut s_entry: *mut wlan_dp_stc_sampling_table_entry) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut s_table: *mut wlan_dp_stc_sampling_table = (*(dp_stc)).sampling_flow_table;
    qdf_atomic_inc((((&raw mut (*((*(dp_stc)).sampling_flow_table)).num_valid_entries)) as *mut atomic_t));
    (*(s_entry)).dir = (*(candidate)).dir;
    match (((*(candidate)).dir) as i128) {
        1 => '__kf_sw_1: {
            qdf_atomic_inc((((&raw mut (*(s_table)).num_tx_only_flows)) as *mut atomic_t));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_atomic_inc((((&raw mut (*(s_table)).num_rx_only_flows)) as *mut atomic_t));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_atomic_inc((((&raw mut (*(s_table)).num_bidi_flows)) as *mut atomic_t));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    (*(s_entry)).peer_id = (*(candidate)).peer_id;
    if ((((((*(candidate)).flags) as u64)) & ((2 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(s_entry)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
        (*(s_entry)).tx_flow_id = (*(candidate)).tx_flow_id;
        (*(s_entry)).tx_flow_metadata = (*(candidate)).tx_flow_metadata;
    }
    if ((((((*(candidate)).flags) as u64)) & ((4 as u64)))) != 0 {
        let mut rx_flow: *mut dp_fisa_rx_sw_ft = wlan_dp_get_rx_flow_hdl(dp_ctx, (((*(candidate)).rx_flow_id) as u8));
        { let __lp = ((&raw mut (*(s_entry)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
        (*(s_entry)).rx_flow_id = (*(candidate)).rx_flow_id;
        (*(s_entry)).rx_flow_metadata = (*(candidate)).rx_flow_metadata;
        wlan_dp_stc_populate_flow_tuple((((&raw mut ((*(s_entry)).flow_samples).flow_tuple)) as *mut flow_info), (((&raw mut (*(rx_flow)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info));
        (*(s_entry)).tuple_hash = (*(rx_flow)).flow_tuple_hash;
    }
    (*(s_entry)).state = (((1 as i32)) as u32);
    (*(candidate)).flags = (0 as u32);
}

// source line 324
#[inline(always)]
unsafe extern "C" fn wlan_dp_get_free_sampling_table_entry(mut dp_stc: *mut wlan_dp_stc) -> *mut wlan_dp_stc_sampling_table_entry {
    let mut i: i32 = 0 as i32;
    let mut s_table: *mut wlan_dp_stc_sampling_table = (*(dp_stc)).sampling_flow_table;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(s_table)).entries)) as *mut wlan_dp_stc_sampling_table_entry)).wrapping_offset((i) as isize))).state) == ((0 as u32))) {
                return (((((((&raw mut (*(s_table)).entries)) as *mut wlan_dp_stc_sampling_table_entry)).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_sampling_table_entry);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_sampling_table_entry);
}

// source line 339
#[inline(always)]
unsafe extern "C" fn wlan_dp_txrx_samples_ready(mut s_entry: *mut wlan_dp_stc_sampling_table_entry) -> bool {
    if ((((((*(s_entry)).flags) as u64)) & ((4 as u64)))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 348
#[inline(always)]
unsafe extern "C" fn wlan_dp_txrx_samples_reported(mut s_entry: *mut wlan_dp_stc_sampling_table_entry) -> bool {
    if ((((((*(s_entry)).flags1) as u64)) & ((1 as u64)))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 357
#[inline(always)]
unsafe extern "C" fn wlan_dp_burst_samples_ready(mut s_entry: *mut wlan_dp_stc_sampling_table_entry) -> bool {
    if ((((((*(s_entry)).flags) as u64)) & ((8 as u64)))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 366
#[inline(always)]
unsafe extern "C" fn wlan_dp_burst_samples_reported(mut s_entry: *mut wlan_dp_stc_sampling_table_entry) -> bool {
    if ((((((*(s_entry)).flags1) as u64)) & ((2 as u64)))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 375
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_find_ul_flow(mut dp_stc: *mut wlan_dp_stc, mut rx_flow_id: u16, mut rx_flow_tuple_hash: u64, mut tx_flow_id: *mut u16, mut tx_flow_metadata: *mut u64) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut max_tx_flow: u16 = (((384 as i32)) as u16);
    let mut flow_id: u16 = 0 as u16;
    if (!(!((*(dp_ctx)).gl_flow_recs).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        flow_id = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = flow_id; let __nv = (__old).wrapping_add(1); flow_id = __nv; __old }; }
            if !(((((flow_id) as i32)) < (((max_tx_flow) as i32)))) { break '__kf_loop_1; }
            let mut flow: *mut wlan_dp_spm_flow_info = wlan_dp_get_tx_flow_hdl(dp_ctx, ((flow_id) as u8));
            if (((((!((*(flow)).is_populated))) || (((((*(flow)).selected_to_sample) as i32)) != 0))) || (((((*(flow)).classified) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            if (((*(flow)).flow_tuple_hash) != (rx_flow_tuple_hash)) {
                continue '__kf_loop_1;
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: Found Bi-Di flow tx %d (mdata %llu) rx %d\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_find_ul_flow\0".as_ptr()) as *const u8), ((flow_id) as i32), (*(flow)).guid, ((rx_flow_id) as i32));
            (*(tx_flow_id)) = flow_id;
            (*(tx_flow_metadata)) = (*(flow)).guid;
            return (0 as u32);
        }
    }
    return (((4 as i32)) as u32);
}

// source line 409
#[inline(always)]
unsafe extern "C" fn wlan_dp_send_txrx_sample(mut dp_stc: *mut wlan_dp_stc, mut s_entry: *mut wlan_dp_stc_sampling_table_entry) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut psoc: *mut wlan_objmgr_psoc = (*(dp_ctx)).psoc;
    let mut flags: u32 = (((1 as u64)) as u32);
    if ((((((*(dp_stc)).logmask) as u64)) & ((1 as u64)))) != 0 {
        { let __old = flags; let __nv = (__old | ((((8 as u64)) as u32))); flags = __nv; __nv };
    }
    if (((*(dp_ctx)).dp_ops).send_flow_stats_event).is_some() {
        return ((((((*(dp_ctx)).dp_ops).send_flow_stats_event).unwrap_unchecked())(psoc, (((&raw mut (*(s_entry)).flow_samples)) as *mut wlan_dp_stc_flow_samples), flags)) as u32);
    }
    return (0 as u32);
}

// source line 427
#[inline(always)]
unsafe extern "C" fn wlan_dp_send_flow_report(mut dp_stc: *mut wlan_dp_stc, mut s_entry: *mut wlan_dp_stc_sampling_table_entry) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut psoc: *mut wlan_objmgr_psoc = (*(dp_ctx)).psoc;
    let mut flags: u32 = (0 as u32);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: Send NL msg flow report: %d\0".as_ptr()) as *const u8), ((b"wlan_dp_send_flow_report\0".as_ptr()) as *const u8), (((*(dp_stc)).send_classified_flow_stats) as i32));
    if (!(((*(dp_stc)).send_classified_flow_stats) != 0)) {
        return (0 as u32);
    }
    if wlan_dp_txrx_samples_ready(s_entry) {
        { let __old = flags; let __nv = (__old | ((((1 as u64)) as u32))); flags = __nv; __nv };
    }
    if wlan_dp_burst_samples_ready(s_entry) {
        { let __old = flags; let __nv = (__old | ((((2 as u64)) as u32))); flags = __nv; __nv };
    }
    if ((((((*(dp_stc)).logmask) as u64)) & ((2 as u64)))) != 0 {
        { let __old = flags; let __nv = (__old | ((((8 as u64)) as u32))); flags = __nv; __nv };
    }
    if (((*(dp_ctx)).dp_ops).send_flow_report_event).is_some() {
        return ((((((*(dp_ctx)).dp_ops).send_flow_report_event).unwrap_unchecked())(psoc, (((&raw mut (*(s_entry)).flow_samples)) as *mut wlan_dp_stc_flow_samples), flags)) as u32);
    }
    return (0 as u32);
}

// source line 455
#[inline(always)]
unsafe extern "C" fn wlan_dp_send_burst_sample(mut dp_stc: *mut wlan_dp_stc, mut s_entry: *mut wlan_dp_stc_sampling_table_entry) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut psoc: *mut wlan_objmgr_psoc = (*(dp_ctx)).psoc;
    let mut flags: u32 = (((2 as u64)) as u32);
    if ((((((*(dp_stc)).logmask) as u64)) & ((1 as u64)))) != 0 {
        { let __old = flags; let __nv = (__old | ((((8 as u64)) as u32))); flags = __nv; __nv };
    }
    if (((*(dp_ctx)).dp_ops).send_flow_stats_event).is_some() {
        return ((((((*(dp_ctx)).dp_ops).send_flow_stats_event).unwrap_unchecked())(psoc, (((&raw mut (*(s_entry)).flow_samples)) as *mut wlan_dp_stc_flow_samples), flags)) as u32);
    }
    return (0 as u32);
}

// source line 473
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_remove_sampling_table_entry(mut dp_stc: *mut wlan_dp_stc, mut s_entry: *mut wlan_dp_stc_sampling_table_entry) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut s_table: *mut wlan_dp_stc_sampling_table = (*(dp_stc)).sampling_flow_table;
    let mut rx_flow: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    if ((((((*(s_entry)).flags) as u64)) & ((1 as u64)))) != 0 {
        let mut tx_flow: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
        let mut tx_flow_id: u16 = (*(s_entry)).tx_flow_id;
        tx_flow = wlan_dp_get_tx_flow_hdl(dp_ctx, ((tx_flow_id) as u8));
        if (((*(tx_flow)).guid) == ((((*(s_entry)).tx_flow_metadata) as u64))) {
            (*(tx_flow)).track_flow_stats = (0 as u8);
        }
    }
    if ((((((*(s_entry)).flags) as u64)) & ((2 as u64)))) != 0 {
        let mut flow_id: u16 = (*(s_entry)).rx_flow_id;
        rx_flow = wlan_dp_get_rx_flow_hdl(dp_ctx, ((flow_id) as u8));
        if (((*(s_entry)).rx_flow_metadata) == ((*(rx_flow)).metadata)) {
            (*(rx_flow)).track_flow_stats = (0 as u8);
        }
    }
    match (((*(s_entry)).dir) as i128) {
        1 => '__kf_sw_1: {
            qdf_atomic_dec((((&raw mut (*(s_table)).num_tx_only_flows)) as *mut atomic_t));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_atomic_dec((((&raw mut (*(s_table)).num_rx_only_flows)) as *mut atomic_t));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_atomic_dec((((&raw mut (*(s_table)).num_bidi_flows)) as *mut atomic_t));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    qdf_atomic_dec((((&raw mut (*((*(dp_stc)).sampling_flow_table)).num_valid_entries)) as *mut atomic_t));
    qdf_mem_zero(((s_entry) as *mut core::ffi::c_void), (((1496u64)) as u32));
    (*(s_entry)).state = (0 as u32);
    return (0 as u32);
}

// source line 520
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_get_tx_flow_pkts(mut dp_stc: *mut wlan_dp_stc, mut c_entry: *mut wlan_dp_stc_classified_flow_entry) -> u64 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut tx_flow: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    if (qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64))) != 0 {
        let mut num_tx_pkts: u64 = 0 as u64;
        let mut pkt_delta: u64 = 0 as u64;
        tx_flow = wlan_dp_get_tx_flow_hdl(dp_ctx, (((*(c_entry)).tx_flow_id) as u8));
        num_tx_pkts = (*(tx_flow)).num_pkts;
        pkt_delta = ((num_tx_pkts).wrapping_sub((((*(c_entry)).prev_tx_pkts) as u64)));
        (*(c_entry)).prev_tx_pkts = ((num_tx_pkts) as u32);
        return pkt_delta;
    }
    return (0 as u64);
}

// source line 542
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_get_rx_flow_pkts(mut dp_stc: *mut wlan_dp_stc, mut c_entry: *mut wlan_dp_stc_classified_flow_entry) -> u64 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut rx_flow: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    if (qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64))) != 0 {
        let mut num_rx_pkts: u64 = 0 as u64;
        let mut pkt_delta: u64 = 0 as u64;
        rx_flow = wlan_dp_get_rx_flow_hdl(dp_ctx, (((*(c_entry)).rx_flow_id) as u8));
        num_rx_pkts = (*(rx_flow)).num_pkts;
        pkt_delta = ((num_rx_pkts).wrapping_sub((((*(c_entry)).prev_rx_pkts) as u64)));
        (*(c_entry)).prev_rx_pkts = ((num_rx_pkts) as u32);
        return pkt_delta;
    }
    return (0 as u64);
}

// source line 564
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_get_known_traffic_pkt(mut dp_stc: *mut wlan_dp_stc, mut peer_tc: *mut wlan_dp_stc_peer_traffic_context) -> u64 {
    let mut c_table: *mut wlan_dp_stc_classified_flow_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_classified_flow_table);
    let mut c_entry: *mut wlan_dp_stc_classified_flow_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_classified_flow_entry);
    let mut tx_flow_pkts: u64 = (0 as u64);
    let mut rx_flow_pkts: u64 = (0 as u64);
    let mut state: u32 = 0 as u32;
    let mut c_id: u16 = 0 as u16;
    c_table = (*(dp_stc)).classified_flow_table;
    {
        c_id = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c_id; let __nv = (__old).wrapping_add(1); c_id = __nv; __old }; }
            if !(((((c_id) as i32)) < ((256 as i32)))) { break '__kf_loop_1; }
            c_entry = (((((((&raw mut (*(c_table)).entries)) as *mut wlan_dp_stc_classified_flow_entry)).wrapping_offset((c_id) as isize))) as *mut wlan_dp_stc_classified_flow_entry);
            state = ((qdf_atomic_read((((&raw mut (*(c_entry)).state)) as *mut atomic_t))) as u32);
            if ((state) != ((((2 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            if (((((*(c_entry)).peer_id) as i32)) != ((((*(peer_tc)).peer_id) as i32))) {
                continue '__kf_loop_1;
            }
            { let __old = tx_flow_pkts; let __nv = __old.wrapping_add(wlan_dp_stc_get_tx_flow_pkts(dp_stc, c_entry)); tx_flow_pkts = __nv; __nv };
            { let __old = rx_flow_pkts; let __nv = __old.wrapping_add(wlan_dp_stc_get_rx_flow_pkts(dp_stc, c_entry)); rx_flow_pkts = __nv; __nv };
        }
    }
    return ((tx_flow_pkts).wrapping_add(rx_flow_pkts));
}

// source line 591
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_set_bk_tput(mut dp_stc: *mut wlan_dp_stc, mut peer_tc: *mut wlan_dp_stc_peer_traffic_context, mut bk_tput_active: u8) {
    let mut val: i32 = 0 as i32;
    let mut send_fw_ind: u8 = 0 as u8;
    static mut prev_bk_tput_active: u8 = 0 as u8;
    static mut hysterisis_period: u8 = 0 as u8;
    if ((((prev_bk_tput_active) as i32)) != (((bk_tput_active) as i32))) {
        prev_bk_tput_active = bk_tput_active;
        hysterisis_period = (((1 as i32)) as u8);
        return;
    }
    if (hysterisis_period) != 0 {
        { let __old = hysterisis_period; let __nv = (__old).wrapping_add(1); hysterisis_period = __nv; __old };
        prev_bk_tput_active = bk_tput_active;
    }
    if ((((hysterisis_period) as i32)) < ((2 as i32))) {
        return;
    }
    hysterisis_period = (0 as u8);
    if (bk_tput_active) != 0 {
        val = qdf_atomic_test_and_set_bit((((1 as u64)) as i32), (((((&raw mut (*(peer_tc)).non_flow_traffic)) as *mut u64)) as *mut u64));
        send_fw_ind = (((if ((val) == ((0 as i32))) { (1 as i32) } else { (0 as i32) })) as u8);
    } else {
        val = qdf_atomic_test_and_clear_bit((((1 as u64)) as i32), (((((&raw mut (*(peer_tc)).non_flow_traffic)) as *mut u64)) as *mut u64));
        send_fw_ind = (((if ((val) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u8);
    }
    if (send_fw_ind) != 0 {
        qdf_atomic_set((((&raw mut (*(peer_tc)).send_fw_ind)) as *mut atomic_t), (1 as i32));
    }
}

// source line 640
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_get_peer_tx_pkts(mut dp_stc: *mut wlan_dp_stc, mut peer_tc: *mut wlan_dp_stc_peer_traffic_context) -> u64 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut val: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    let mut delta: u64 = 0 as u64;
    status = cdp_txrx_get_peer_param(((wlan_psoc_get_dp_handle((*(dp_ctx)).psoc)) as *mut cdp_soc_t), (((255 as i32)) as u8), (((&raw mut ((*(peer_tc)).mac_addr).bytes)) as *mut u8), (((7 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
    if (((0 as u32)) != (status)) {
        return (0 as u64);
    }
    delta = (((((val).pkt_info).pkts).num).wrapping_sub((*(peer_tc)).prev_tx_pkts));
    (*(peer_tc)).prev_tx_pkts = (((val).pkt_info).pkts).num;
    return delta;
}

// source line 662
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_get_peer_rx_pkts(mut dp_stc: *mut wlan_dp_stc, mut peer_tc: *mut wlan_dp_stc_peer_traffic_context) -> u64 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut val: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    let mut delta: u64 = 0 as u64;
    status = cdp_txrx_get_peer_param(((wlan_psoc_get_dp_handle((*(dp_ctx)).psoc)) as *mut cdp_soc_t), (((255 as i32)) as u8), (((&raw mut ((*(peer_tc)).mac_addr).bytes)) as *mut u8), (((8 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
    if (((0 as u32)) != (status)) {
        return (0 as u64);
    }
    delta = (((((val).pkt_info).pkts).num).wrapping_sub((*(peer_tc)).prev_rx_pkts));
    (*(peer_tc)).prev_rx_pkts = (((val).pkt_info).pkts).num;
    return delta;
}

// source line 685
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_check_bk_tput(mut dp_stc: *mut wlan_dp_stc, mut peer_tc: *mut wlan_dp_stc_peer_traffic_context, mut cur_ts: u64) {
    let mut time_delta: u64 = 0 as u64;
    let mut tx_pkts: u64 = 0 as u64;
    let mut rx_pkts: u64 = 0 as u64;
    let mut c_num_pkts: u64 = 0 as u64;
    let mut bk_tput: u64 = 0 as u64;
    time_delta = ((cur_ts).wrapping_sub((*(peer_tc)).prev_tput_check_ts));
    if ((time_delta) < ((((1000000000 as i32)) as u64))) {
        return;
    }
    (*(peer_tc)).prev_tput_check_ts = cur_ts;
    c_num_pkts = wlan_dp_stc_get_known_traffic_pkt(dp_stc, peer_tc);
    tx_pkts = wlan_dp_stc_get_peer_tx_pkts(dp_stc, peer_tc);
    rx_pkts = wlan_dp_stc_get_peer_rx_pkts(dp_stc, peer_tc);
    if ((c_num_pkts) > (((tx_pkts).wrapping_add(rx_pkts)))) {
        return;
    }
    bk_tput = { let __a: u64 = ((((((tx_pkts).wrapping_add(rx_pkts))).wrapping_sub(c_num_pkts))).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = time_delta; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    wlan_dp_stc_set_bk_tput(dp_stc, peer_tc, (((if ((bk_tput) > ((((26000 as i32)) as u64))) { (1 as i32) } else { (0 as i32) })) as u8));
}

// source line 718
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_check_ping_activity(mut dp_stc: *mut wlan_dp_stc, mut peer_id: u16) {
    let mut peer_tc: *mut wlan_dp_stc_peer_traffic_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_peer_traffic_context);
    let mut cur_ts: u64 = dp_stc_get_timestamp();
    peer_tc = (((((((&raw mut (*(dp_stc)).peer_tc)) as *mut wlan_dp_stc_peer_traffic_context)).wrapping_offset((peer_id) as isize))) as *mut wlan_dp_stc_peer_traffic_context);
    if (!(((*(peer_tc)).valid) != 0)) {
        return;
    }
    if (((qdf_atomic_test_bit((((2 as u64)) as i32), (((((&raw mut (*(peer_tc)).non_flow_traffic)) as *mut u64)) as *mut u64))) != 0) && (((((cur_ts).wrapping_sub((*(peer_tc)).last_ping_ts))) > ((((10000000000 as i64)) as u64))))) {
        (*(peer_tc)).last_ping_ts = (0 as u64);
        qdf_atomic_clear_bit((((2 as u64)) as i32), (((((&raw mut (*(peer_tc)).non_flow_traffic)) as *mut u64)) as *mut u64));
        qdf_atomic_set((((&raw mut (*(peer_tc)).send_fw_ind)) as *mut atomic_t), (1 as i32));
    }
}

// source line 740
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_purge_classified_flow(mut dp_stc: *mut wlan_dp_stc, mut c_entry: *mut wlan_dp_stc_classified_flow_entry) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut c_table: *mut wlan_dp_stc_classified_flow_table = (*(dp_stc)).classified_flow_table;
    let mut peer_tc: *mut wlan_dp_stc_peer_traffic_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_peer_traffic_context);
    let mut tx_flow: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    let mut rx_flow: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    if (((qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(c_entry)).del_flags)) as *mut u64)) as *mut u64))) != 0) && ((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64))) != 0)) {
        rx_flow = wlan_dp_get_rx_flow_hdl(dp_ctx, (((*(c_entry)).rx_flow_id) as u8));
        (*(rx_flow)).classified = (0 as u8);
    }
    if (((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(c_entry)).del_flags)) as *mut u64)) as *mut u64))) != 0) && ((qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64))) != 0)) {
        tx_flow = wlan_dp_get_tx_flow_hdl(dp_ctx, (((*(c_entry)).tx_flow_id) as u8));
        (*(tx_flow)).classified = (0 as u8);
    }
    peer_tc = (((((((&raw mut (*(dp_stc)).peer_tc)) as *mut wlan_dp_stc_peer_traffic_context)).wrapping_offset(((*(c_entry)).peer_id) as isize))) as *mut wlan_dp_stc_peer_traffic_context);
    if ((((((*(peer_tc)).valid) as i32)) != 0) && (((((*(c_entry)).flow_active) as i32)) != 0)) {
        wlan_dp_stc_dec_traffic_type(peer_tc, (*(c_entry)).traffic_type);
    }
    qdf_mem_zero(((c_entry) as *mut core::ffi::c_void), (((40u64)) as u32));
    qdf_atomic_set((((&raw mut (*(c_entry)).state)) as *mut atomic_t), (0 as i32));
    qdf_atomic_dec((((&raw mut (*(c_table)).num_valid_entries)) as *mut atomic_t));
}

// source line 787
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_check_and_retire_flow(mut dp_stc: *mut wlan_dp_stc, mut c_entry: *mut wlan_dp_stc_classified_flow_entry) {
    if (((qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(c_entry)).del_flags)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(c_entry)).del_flags)) as *mut u64)) as *mut u64))) != 0)) {
        wlan_dp_stc_purge_classified_flow(dp_stc, c_entry);
    }
}

// source line 800
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_check_flow_inactivity(mut dp_stc: *mut wlan_dp_stc, mut c_entry: *mut wlan_dp_stc_classified_flow_entry) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut peer_tc: *mut wlan_dp_stc_peer_traffic_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_peer_traffic_context);
    let mut tx_flow: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    let mut rx_flow: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut cur_ts: u64 = dp_stc_get_timestamp();
    let mut tx_flow_valid: i32 = 0 as i32;
    let mut rx_flow_valid: i32 = 0 as i32;
    tx_flow_valid = qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64));
    rx_flow_valid = qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64));
    if (tx_flow_valid) != 0 {
        let mut flow_active_ts: u64 = 0 as u64;
        tx_flow = wlan_dp_get_tx_flow_hdl(dp_ctx, (((*(c_entry)).tx_flow_id) as u8));
        flow_active_ts = (*(tx_flow)).active_ts;
        cur_ts = dp_stc_get_timestamp();
        if ((((cur_ts).wrapping_sub(flow_active_ts))) < ((((20000000000 as i64)) as u64))) {
            return;
        }
    }
    if (rx_flow_valid) != 0 {
        let mut flow_active_ts: u64 = 0 as u64;
        rx_flow = wlan_dp_get_rx_flow_hdl(dp_ctx, (((*(c_entry)).rx_flow_id) as u8));
        flow_active_ts = (*(rx_flow)).last_accessed_ts;
        cur_ts = dp_stc_get_timestamp();
        if ((((cur_ts).wrapping_sub(flow_active_ts))) < ((((20000000000 as i64)) as u64))) {
            return;
        }
    }
    (*(c_entry)).flow_active = (0 as u8);
    peer_tc = (((((((&raw mut (*(dp_stc)).peer_tc)) as *mut wlan_dp_stc_peer_traffic_context)).wrapping_offset(((*(c_entry)).peer_id) as isize))) as *mut wlan_dp_stc_peer_traffic_context);
    if (!(((*(peer_tc)).valid) != 0)) {
        return;
    }
    wlan_dp_stc_dec_traffic_type(peer_tc, (*(c_entry)).traffic_type);
}

// source line 857
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_check_flow_resumption(mut dp_stc: *mut wlan_dp_stc, mut c_entry: *mut wlan_dp_stc_classified_flow_entry) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut peer_tc: *mut wlan_dp_stc_peer_traffic_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_peer_traffic_context);
    let mut tx_flow: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    let mut rx_flow: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut cur_ts: u64 = 0 as u64;
    let mut tx_flow_valid: i32 = 0 as i32;
    let mut rx_flow_valid: i32 = 0 as i32;
    '__lbl_flow_active: {
        dp_ctx = (*(dp_stc)).dp_ctx;
        cur_ts = dp_stc_get_timestamp();
        tx_flow_valid = qdf_atomic_test_bit((0 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64));
        rx_flow_valid = qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64));
        if (tx_flow_valid) != 0 {
            tx_flow = wlan_dp_get_tx_flow_hdl(dp_ctx, (((*(c_entry)).tx_flow_id) as u8));
            if ((((cur_ts).wrapping_sub((*(tx_flow)).active_ts))) < ((((500000000 as i32)) as u64))) {
                break '__lbl_flow_active;
            }
        }
        if (rx_flow_valid) != 0 {
            rx_flow = wlan_dp_get_rx_flow_hdl(dp_ctx, (((*(c_entry)).rx_flow_id) as u8));
            if ((((cur_ts).wrapping_sub((*(rx_flow)).last_accessed_ts))) < ((((500000000 as i32)) as u64))) {
                break '__lbl_flow_active;
            }
        }
        return;
    } // label: flow_active
    (*(c_entry)).flow_active = (((1 as i32)) as u8);
    peer_tc = (((((((&raw mut (*(dp_stc)).peer_tc)) as *mut wlan_dp_stc_peer_traffic_context)).wrapping_offset(((*(c_entry)).peer_id) as isize))) as *mut wlan_dp_stc_peer_traffic_context);
    if (!(((*(peer_tc)).valid) != 0)) {
        return;
    }
    wlan_dp_stc_inc_traffic_type(peer_tc, (*(c_entry)).traffic_type);
}

// source line 910
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_process_add_classified_flow(mut dp_stc: *mut wlan_dp_stc, mut c_entry: *mut wlan_dp_stc_classified_flow_entry) {
    let mut peer_tc: *mut wlan_dp_stc_peer_traffic_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_peer_traffic_context);
    let mut traffic_type: u32 = (*(c_entry)).traffic_type;
    let mut peer_id: u16 = (*(c_entry)).peer_id;
    peer_tc = (((((((&raw mut (*(dp_stc)).peer_tc)) as *mut wlan_dp_stc_peer_traffic_context)).wrapping_offset((peer_id) as isize))) as *mut wlan_dp_stc_peer_traffic_context);
    if (!(((*(peer_tc)).valid) != 0)) {
        return;
    }
    wlan_dp_stc_inc_traffic_type(peer_tc, traffic_type);
}

// source line 925
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_send_active_traffic_map_ind(mut dp_stc: *mut wlan_dp_stc, mut peer_id: u16) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut sb_ops: *mut wlan_dp_psoc_sb_ops = (((&raw mut (*(dp_ctx)).sb_ops)) as *mut wlan_dp_psoc_sb_ops);
    let mut peer_tc: *mut wlan_dp_stc_peer_traffic_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_peer_traffic_context);
    let mut req_buf: dp_active_traffic_map_params = core::mem::zeroed::<dp_active_traffic_map_params>();
    let mut wmi_active_traffic_map: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    peer_tc = (((((((&raw mut (*(dp_stc)).peer_tc)) as *mut wlan_dp_stc_peer_traffic_context)).wrapping_offset((peer_id) as isize))) as *mut wlan_dp_stc_peer_traffic_context);
    if (!(((*(peer_tc)).valid) != 0)) {
        return (0 as u32);
    }
    if ((qdf_atomic_read((((&raw mut (*(peer_tc)).send_fw_ind)) as *mut atomic_t))) == ((0 as i32))) {
        return (0 as u32);
    }
    qdf_atomic_set((((&raw mut (*(peer_tc)).send_fw_ind)) as *mut atomic_t), (0 as i32));
    if (qdf_atomic_read((((&raw mut (*(peer_tc)).num_streaming)) as *mut atomic_t))) != 0 {
        { let __old = wmi_active_traffic_map; let __nv = (__old | ((((1 as i32)) as u32))); wmi_active_traffic_map = __nv; __nv };
    }
    if (qdf_atomic_test_bit((((2 as u64)) as i32), (((((&raw mut (*(peer_tc)).non_flow_traffic)) as *mut u64)) as *mut u64))) != 0 {
        { let __old = wmi_active_traffic_map; let __nv = (__old | ((((2 as i32)) as u32))); wmi_active_traffic_map = __nv; __nv };
    }
    if (qdf_atomic_test_bit((((1 as u64)) as i32), (((((&raw mut (*(peer_tc)).non_flow_traffic)) as *mut u64)) as *mut u64))) != 0 {
        { let __old = wmi_active_traffic_map; let __nv = (__old | ((((4 as i32)) as u32))); wmi_active_traffic_map = __nv; __nv };
    }
    if (qdf_atomic_read((((&raw mut (*(peer_tc)).num_gaming)) as *mut atomic_t))) != 0 {
        { let __old = wmi_active_traffic_map; let __nv = (__old | ((((65536 as i32)) as u32))); wmi_active_traffic_map = __nv; __nv };
    }
    if (qdf_atomic_read((((&raw mut (*(peer_tc)).num_voice_call)) as *mut atomic_t))) != 0 {
        { let __old = wmi_active_traffic_map; let __nv = (__old | ((((131072 as i32)) as u32))); wmi_active_traffic_map = __nv; __nv };
    }
    if (qdf_atomic_read((((&raw mut (*(peer_tc)).num_video_call)) as *mut atomic_t))) != 0 {
        { let __old = wmi_active_traffic_map; let __nv = (__old | ((((262144 as i32)) as u32))); wmi_active_traffic_map = __nv; __nv };
    }
    (req_buf).vdev_id = (((*(peer_tc)).vdev_id) as u32);
    qdf_mem_copy((((((&raw mut ((req_buf).mac).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut ((*(peer_tc)).mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (req_buf).active_traffic_map = wmi_active_traffic_map;
    status = (((*(sb_ops)).dp_send_active_traffic_map).unwrap_unchecked())((*(dp_ctx)).psoc, (((&raw mut (req_buf))) as *mut dp_active_traffic_map_params));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: Active traffic map ind failed for peer %d\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_send_active_traffic_map_ind\0".as_ptr()) as *const u8), ((peer_id) as i32));
        return status;
    }
    return status;
}

// source line 980
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_process_classified_flow(mut dp_stc: *mut wlan_dp_stc, mut c_entry: *mut wlan_dp_stc_classified_flow_entry) {
    let mut state: u32 = ((qdf_atomic_read((((&raw mut (*(c_entry)).state)) as *mut atomic_t))) as u32);
    match ((state) as i128) {
        0 => '__kf_sw_1: {
            return;
        },
        2 => '__kf_sw_1: {
            wlan_dp_stc_check_and_retire_flow(dp_stc, c_entry);
            if ((*(c_entry)).flow_active) != 0 {
                wlan_dp_stc_check_flow_inactivity(dp_stc, c_entry);
            } else {
                wlan_dp_stc_check_flow_resumption(dp_stc, c_entry);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1011
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_is_traffic_type_known(mut traffic_type: u32) -> bool {
    if ((((traffic_type) == ((((5 as i32)) as u32)))) || (((traffic_type) == ((((6 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1021
#[inline(always)]
unsafe extern "C" fn is_flow_tuple_ipv4(mut flow_tuple: *mut flow_info) -> bool {
    if core::hint::likely(((((((*(flow_tuple)).flags) as u64)) | ((1 as u64)))) != 0) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1029
#[inline(always)]
unsafe extern "C" fn is_flow_tuple_ipv6(mut flow_tuple: *mut flow_info) -> bool {
    if core::hint::likely(((((((*(flow_tuple)).flags) as u64)) | ((2 as u64)))) != 0) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1037
#[inline(always)]
unsafe extern "C" fn dp_print_tuple_to_str(mut flow_tuple: *mut flow_info, mut buf: *mut u8, mut buf_len: u16) -> *mut u8 {
    let mut len: u16 = (0 as u16);
    if is_flow_tuple_ipv4(flow_tuple) {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"0x%x\0".as_ptr()) as *const u8), ((*(flow_tuple)).src_ip).ipv4_addr)) as u16)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" 0x%x\0".as_ptr()) as *const u8), ((*(flow_tuple)).dst_ip).ipv4_addr)) as u16)); len = __nv; __nv };
    } else {
        if is_flow_tuple_ipv6(flow_tuple) {
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" 0x%x-0x%x-0x%x-0x%x\0".as_ptr()) as *const u8), (*((((&raw mut ((*(flow_tuple)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)))) as u16)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" 0x%x-0x%x-0x%x-0x%x\0".as_ptr()) as *const u8), (*((((&raw mut ((*(flow_tuple)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)))) as u16)); len = __nv; __nv };
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %u\0".as_ptr()) as *const u8), (((*(flow_tuple)).src_port) as i32))) as u16)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %u\0".as_ptr()) as *const u8), (((*(flow_tuple)).dst_port) as i32))) as u16)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %u\0".as_ptr()) as *const u8), (((*(flow_tuple)).proto) as i32))) as u16)); len = __nv; __nv };
    return buf;
}

// source line 1076
unsafe extern "C" fn wlan_dp_stc_move_to_classified_table(mut dp_stc: *mut wlan_dp_stc, mut s_entry: *mut wlan_dp_stc_sampling_table_entry) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    let mut c_table: *mut wlan_dp_stc_classified_flow_table = (*(dp_stc)).classified_flow_table;
    let mut c_entry: *mut wlan_dp_stc_classified_flow_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_classified_flow_entry);
    let mut tx_flow: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    let mut rx_flow: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut c_id: u16 = 0 as u16;
    let mut buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if ((qdf_atomic_read((((&raw mut (*(c_table)).num_valid_entries)) as *mut atomic_t))) == ((256 as i32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: No space available in classified flow table\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_move_to_classified_table\0".as_ptr()) as *const u8));
        return;
    }
    if ((((((*(s_entry)).flags) as u64)) & ((1 as u64)))) != 0 {
        tx_flow = wlan_dp_get_tx_flow_hdl(dp_ctx, (((*(s_entry)).tx_flow_id) as u8));
        (*(tx_flow)).classified = (((1 as i32)) as u8);
        (*(tx_flow)).selected_to_sample = (0 as u8);
    }
    if ((((((*(s_entry)).flags) as u64)) & ((2 as u64)))) != 0 {
        rx_flow = wlan_dp_get_rx_flow_hdl(dp_ctx, (((*(s_entry)).rx_flow_id) as u8));
        (*(rx_flow)).classified = (((1 as i32)) as u8);
        (*(rx_flow)).selected_to_sample = (0 as u8);
    }
    if (!(wlan_dp_stc_is_traffic_type_known((((*(s_entry)).traffic_type) as u32)))) {
        wlan_dp_stc_remove_sampling_table_entry(dp_stc, s_entry);
        return;
    }
    {
        c_id = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c_id; let __nv = (__old).wrapping_add(1); c_id = __nv; __old }; }
            if !(((((c_id) as i32)) < ((256 as i32)))) { break '__kf_loop_1; }
            let mut state: u32 = 0 as u32;
            c_entry = (((((((&raw mut (*(c_table)).entries)) as *mut wlan_dp_stc_classified_flow_entry)).wrapping_offset((c_id) as isize))) as *mut wlan_dp_stc_classified_flow_entry);
            state = ((qdf_atomic_read((((&raw mut (*(c_entry)).state)) as *mut atomic_t))) as u32);
            if ((state) > ((0 as u32))) {
                continue '__kf_loop_1;
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: Move flow (%s) to classified flow %d for peer %d\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_move_to_classified_table\0".as_ptr()) as *const u8), dp_print_tuple_to_str((((&raw mut ((*(s_entry)).flow_samples).flow_tuple)) as *mut flow_info), (((&raw mut (buf))) as *mut u8), (((256 as i32)) as u16)), ((c_id) as i32), (((*(s_entry)).peer_id) as i32));
            qdf_atomic_set((((&raw mut (*(c_entry)).state)) as *mut atomic_t), (2 as i32));
            (*(c_entry)).traffic_type = (((*(s_entry)).traffic_type) as u32);
            (*(c_entry)).peer_id = (*(s_entry)).peer_id;
            qdf_atomic_inc((((&raw mut (*(c_table)).num_valid_entries)) as *mut atomic_t));
            if ((((((*(s_entry)).flags) as u64)) & ((1 as u64)))) != 0 {
                (*(c_entry)).tx_flow_id = (*(s_entry)).tx_flow_id;
                qdf_atomic_set_bit((0 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64));
                (*(tx_flow)).classified = (((1 as i32)) as u8);
                (*(tx_flow)).c_flow_id = ((c_id) as u8);
            }
            if ((((((*(s_entry)).flags) as u64)) & ((2 as u64)))) != 0 {
                (*(c_entry)).rx_flow_id = (*(s_entry)).rx_flow_id;
                qdf_atomic_set_bit((1 as i32), (((((&raw mut (*(c_entry)).flags)) as *mut u64)) as *mut u64));
                (*(rx_flow)).classified = (((1 as i32)) as u8);
                (*(rx_flow)).c_flow_id = c_id;
            }
            (*(c_entry)).flow_active = (((1 as i32)) as u8);
            wlan_dp_stc_remove_sampling_table_entry(dp_stc, s_entry);
            wlan_dp_stc_process_add_classified_flow(dp_stc, c_entry);
            break '__kf_loop_1;
        }
    }
}

// source line 1162
unsafe extern "C" fn wlan_dp_stc_flow_monitor_work_handler(mut arg: *mut core::ffi::c_void) {
    let mut dp_stc: *mut wlan_dp_stc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut fst: *mut dp_rx_fst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_fst);
    let mut candidate_idx: u32 = 0 as u32;
    let mut bidi: u8 = 0 as u8;
    let mut tx: u8 = 0 as u8;
    let mut rx: u8 = 0 as u8;
    let mut rx_flow_id: u16 = 0 as u16;
    let mut tx_flow_id: u16 = 0 as u16;
    let mut flow_id: u16 = 0 as u16;
    let mut rx_flow_tuple_hash: u64 = 0 as u64;
    let mut rx_flow: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut candidates: *mut wlan_dp_stc_sampling_candidate = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_sampling_candidate);
    let mut s_entry: *mut wlan_dp_stc_sampling_table_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_sampling_table_entry);
    let mut c_table: *mut wlan_dp_stc_classified_flow_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_classified_flow_table);
    let mut cur_ts: u64 = 0 as u64;
    let mut tx_flow_metadata: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut peer_id: u16 = 0 as u16;
    let mut start_timer: bool = false;
    let mut candidate_selected: bool = false;
    let mut pkt_rate: u64 = 0 as u64;
    let mut tx_flow: *mut wlan_dp_spm_flow_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_spm_flow_info);
    let mut tx_flow_id__1: u16 = 0 as u16;
    let mut rx_flow_id__2: u16 = 0 as u16;
    let mut c_entry: *mut wlan_dp_stc_classified_flow_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_classified_flow_entry);
    let mut peer_tc: *mut wlan_dp_stc_peer_traffic_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_peer_traffic_context);
    '__lbl_skip_classified_table_check: {
        '__lbl_other_checks: {
            dp_stc = ((arg) as *mut wlan_dp_stc);
            dp_ctx = (*(dp_stc)).dp_ctx;
            fst = (*(dp_ctx)).rx_fst;
            candidate_idx = (0 as u32);
            candidates = (((&raw mut (*(dp_stc)).candidates)) as *mut wlan_dp_stc_sampling_candidate);
            c_table = (*(dp_stc)).classified_flow_table;
            cur_ts = dp_stc_get_timestamp();
            start_timer = ((0 as i32)) != 0;
            candidate_selected = ((0 as i32)) != 0;
            if ((wlan_dp_stc_get_valid_sampling_flow_count(dp_stc)) == ((32 as i32))) {
                break '__lbl_other_checks;
            }
            wlan_dp_stc_get_avail_flow_quota(dp_stc, (((&raw mut (bidi))) as *mut u8), (((&raw mut (tx))) as *mut u8), (((&raw mut (rx))) as *mut u8));
            {
                rx_flow_id = (0 as u16);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rx_flow_id; let __nv = (__old).wrapping_add(1); rx_flow_id = __nv; __old }; }
                    if !(((((rx_flow_id) as i32)) < ((((*(fst)).max_entries) as i32)))) { break '__kf_loop_1; }
                    if (((!((rx) != 0))) && ((!((bidi) != 0)))) {
                        break '__kf_loop_1;
                    }
                    rx_flow = wlan_dp_get_rx_flow_hdl(dp_ctx, ((rx_flow_id) as u8));
                    if (((((!(((*(rx_flow)).is_populated) != 0))) || (((((*(rx_flow)).selected_to_sample) as i32)) != 0))) || (((((*(rx_flow)).classified) as i32)) != 0)) {
                        continue '__kf_loop_1;
                    }
                    if ((((cur_ts).wrapping_sub((*(rx_flow)).flow_init_ts))) < ((((3000000000 as i64)) as u64))) {
                        continue '__kf_loop_1;
                    }
                    pkt_rate = { let __a: u64 = (((*(rx_flow)).num_pkts).wrapping_mul((((1000000000 as i64)) as u64))); let __b: u64 = ((cur_ts).wrapping_sub((*(rx_flow)).flow_init_ts)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    if ((pkt_rate) < ((((15 as i32)) as u64))) {
                        continue '__kf_loop_1;
                    }
                    rx_flow_tuple_hash = wlan_dp_fisa_get_flow_tuple_hash(rx_flow);
                    status = wlan_dp_stc_find_ul_flow(dp_stc, rx_flow_id, rx_flow_tuple_hash, (((&raw mut (tx_flow_id))) as *mut u16), (((&raw mut (tx_flow_metadata))) as *mut u64));
                    if (((0 as u32)) != (status)) {
                        if (((((rx) as i32)) != 0) && (((((*(rx_flow)).is_flow_udp) as i32)) != 0)) {
                            wlan_dp_stc_fill_rx_flow_candidate(dp_stc, ((((candidates).wrapping_offset((candidate_idx) as isize))) as *mut wlan_dp_stc_sampling_candidate), rx_flow_id, (*(rx_flow)).metadata);
                            ((*(candidates).wrapping_offset((candidate_idx) as isize))).peer_id = (*(rx_flow)).peer_id;
                            ((*(candidates).wrapping_offset((candidate_idx) as isize))).dir = (((2 as i32)) as u32);
                            { let __old = candidate_idx; let __nv = (__old).wrapping_add(1); candidate_idx = __nv; __old };
                            { let __old = rx; let __nv = (__old).wrapping_sub(1); rx = __nv; __old };
                            candidate_selected = ((1 as i32)) != 0;
                        }
                        continue '__kf_loop_1;
                    }
                    if (bidi) != 0 {
                        wlan_dp_stc_fill_bidi_flow_candidate(dp_stc, ((((candidates).wrapping_offset((candidate_idx) as isize))) as *mut wlan_dp_stc_sampling_candidate), tx_flow_id, ((tx_flow_metadata) as u32), rx_flow_id, (*(rx_flow)).metadata);
                        ((*(candidates).wrapping_offset((candidate_idx) as isize))).peer_id = (*(rx_flow)).peer_id;
                        ((*(candidates).wrapping_offset((candidate_idx) as isize))).dir = (((3 as i32)) as u32);
                        { let __old = candidate_idx; let __nv = (__old).wrapping_add(1); candidate_idx = __nv; __old };
                        { let __old = bidi; let __nv = (__old).wrapping_sub(1); bidi = __nv; __old };
                        candidate_selected = ((1 as i32)) != 0;
                        continue '__kf_loop_1;
                    }
                }
            }
            if (!(candidate_selected)) {
                break '__lbl_other_checks;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                    if (!((((((((*(candidates).wrapping_offset((i) as isize))).flags) as u64)) & ((1 as u64)))) != 0)) {
                        continue '__kf_loop_2;
                    }
                    s_entry = wlan_dp_get_free_sampling_table_entry(dp_stc);
                    if (!(!(s_entry).is_null())) {
                        {
                            {
                                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"wlan_dp_stc_flow_monitor_work_handler\0".as_ptr()) as *const u8), ((b"components/dp/core/src/wlan_dp_stc.c\0".as_ptr()) as *mut u8), (1271 as i32)) };
                                dump_stack();
                                {
                                    {
                                    }
                                }
                            }
                        }
                        break '__kf_loop_2;
                    }
                    wlan_dp_move_candidate_to_sample_table(dp_stc, ((((candidates).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_sampling_candidate), s_entry);
                    if ((((((*(s_entry)).flags) as u64)) & ((1 as u64)))) != 0 {
                        tx_flow_id__1 = (*(s_entry)).tx_flow_id;
                        tx_flow = wlan_dp_get_tx_flow_hdl(dp_ctx, ((tx_flow_id__1) as u8));
                        (*(tx_flow)).selected_to_sample = (((1 as i32)) as u8);
                    }
                    if ((((((*(s_entry)).flags) as u64)) & ((2 as u64)))) != 0 {
                        rx_flow_id__2 = (*(s_entry)).rx_flow_id;
                        rx_flow = wlan_dp_get_rx_flow_hdl(dp_ctx, ((rx_flow_id__2) as u8));
                        (*(rx_flow)).selected_to_sample = (((1 as i32)) as u8);
                    }
                    start_timer = ((1 as i32)) != 0;
                }
            }
            if (((((start_timer) as i32)) != 0) && ((((*(dp_stc)).sample_timer_state) < ((((2 as i32)) as u32))))) {
                qdf_timer_mod((((&raw mut (*(dp_stc)).flow_sampling_timer)) as *mut __qdf_timer_t), (600 as i32));
            }
        } // label: other_checks
        {
            flow_id = (0 as u16);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = flow_id; let __nv = (__old).wrapping_add(1); flow_id = __nv; __old }; }
                if !(((((flow_id) as i32)) < ((32 as i32)))) { break '__kf_loop_3; }
                s_entry = (((((((&raw mut (*((*(dp_stc)).sampling_flow_table)).entries)) as *mut wlan_dp_stc_sampling_table_entry)).wrapping_offset((flow_id) as isize))) as *mut wlan_dp_stc_sampling_table_entry);
                if (((*(s_entry)).state) == ((0 as u32))) {
                    continue '__kf_loop_3;
                }
                if (((*(s_entry)).state) == ((((5 as i32)) as u32))) {
                    wlan_dp_stc_remove_sampling_table_entry(dp_stc, s_entry);
                }
                if (((((wlan_dp_txrx_samples_ready(s_entry)) as i32)) != 0) && ((!(wlan_dp_txrx_samples_reported(s_entry))))) {
                    { let __lp = ((&raw mut (*(s_entry)).flags1)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                    wlan_dp_send_txrx_sample(dp_stc, s_entry);
                }
                if (((((wlan_dp_burst_samples_ready(s_entry)) as i32)) != 0) && ((!(wlan_dp_burst_samples_reported(s_entry))))) {
                    { let __lp = ((&raw mut (*(s_entry)).flags1)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
                    wlan_dp_send_burst_sample(dp_stc, s_entry);
                    (*(s_entry)).burst_stats_report_ts = cur_ts;
                }
                if (((((((wlan_dp_burst_samples_reported(s_entry)) as i32)) != 0) && (((*(s_entry)).burst_stats_report_ts) != 0))) && (((((cur_ts).wrapping_sub((*(s_entry)).burst_stats_report_ts))) > ((((10000000000 as i64)) as u64))))) {
                    wlan_dp_stc_remove_sampling_table_entry(dp_stc, s_entry);
                }
                if (((*(s_entry)).state) == ((((7 as i32)) as u32))) {
                    if (!(((((((*(s_entry)).flags1) as u64)) & ((4 as u64)))) != 0)) {
                        wlan_dp_send_flow_report(dp_stc, s_entry);
                        { let __lp = ((&raw mut (*(s_entry)).flags1)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
                    }
                    wlan_dp_stc_move_to_classified_table(dp_stc, s_entry);
                }
            }
        }
        if (!((qdf_atomic_read((((&raw mut (*(c_table)).num_valid_entries)) as *mut atomic_t))) != 0)) {
            break '__lbl_skip_classified_table_check;
        }
        {
            flow_id = (0 as u16);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = flow_id; let __nv = (__old).wrapping_add(1); flow_id = __nv; __old }; }
                if !(((((flow_id) as i32)) < ((256 as i32)))) { break '__kf_loop_4; }
                c_entry = (((((((&raw mut (*(c_table)).entries)) as *mut wlan_dp_stc_classified_flow_entry)).wrapping_offset((flow_id) as isize))) as *mut wlan_dp_stc_classified_flow_entry);
                wlan_dp_stc_process_classified_flow(dp_stc, c_entry);
            }
        }
    } // label: skip_classified_table_check
    {
        peer_id = (0 as u16);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = peer_id; let __nv = (__old).wrapping_add(1); peer_id = __nv; __old }; }
            if !(((((peer_id) as i32)) < ((64 as i32)))) { break '__kf_loop_5; }
            peer_tc = (((((((&raw mut (*(dp_stc)).peer_tc)) as *mut wlan_dp_stc_peer_traffic_context)).wrapping_offset((peer_id) as isize))) as *mut wlan_dp_stc_peer_traffic_context);
            if (!(((*(peer_tc)).valid) != 0)) {
                continue '__kf_loop_5;
            }
            wlan_dp_stc_check_ping_activity(dp_stc, peer_id);
            wlan_dp_stc_check_bk_tput(dp_stc, peer_tc, cur_ts);
            wlan_dp_stc_send_active_traffic_map_ind(dp_stc, peer_id);
        }
    }
}

// source line 1403
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_trigger_sampling(mut dp_stc: *mut wlan_dp_stc, mut flow_id: u16, mut track: u8, mut dir: u32) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_stc)).dp_ctx;
    match ((dir) as i128) {
        0 => '__kf_sw_1: {
            {
                let mut tx_flow: *mut wlan_dp_spm_flow_info = wlan_dp_get_tx_flow_hdl(dp_ctx, ((flow_id) as u8));
                (*(tx_flow)).track_flow_stats = track;
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut rx_flow: *mut dp_fisa_rx_sw_ft = wlan_dp_get_rx_flow_hdl(dp_ctx, ((flow_id) as u8));
                (*(rx_flow)).track_flow_stats = track;
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: RX flow %d track %d\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_trigger_sampling\0".as_ptr()) as *const u8), ((flow_id) as i32), ((track) as i32));
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1434
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_save_delta_stats(mut dst: *mut wlan_dp_stc_txrx_stats, mut cur: *mut wlan_dp_stc_txrx_stats, mut r#ref: *mut wlan_dp_stc_txrx_stats) {
    (*(dst)).bytes = (((*(cur)).bytes).wrapping_sub((*(r#ref)).bytes));
    (*(dst)).pkts = (((*(cur)).pkts).wrapping_sub((*(r#ref)).pkts));
    (*(dst)).pkt_iat_sum = (((*(cur)).pkt_iat_sum).wrapping_sub((*(r#ref)).pkt_iat_sum));
}

// source line 1444
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_save_min_max_state(mut dst: *mut wlan_dp_stc_txrx_stats, mut src: *mut wlan_dp_stc_txrx_min_max_stats) {
    (*(dst)).pkt_size_min = (*(src)).pkt_size_min;
    (*(dst)).pkt_size_max = (*(src)).pkt_size_max;
    (*(dst)).pkt_iat_min = (*(src)).pkt_iat_min;
    (*(dst)).pkt_iat_max = (*(src)).pkt_iat_max;
}

// source line 1454
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_save_burst_samples(mut dp_stc: *mut wlan_dp_stc, mut s_entry: *mut wlan_dp_stc_sampling_table_entry) {
    let mut flow: *mut wlan_dp_stc_flow_table_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_flow_table_entry);
    let mut burst_sample: *mut wlan_dp_stc_burst_samples = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_burst_samples);
    let mut burst_dur: u32 = 0 as u32;
    let mut burst_size: u32 = 0 as u32;
    let mut burst_stats: *mut wlan_dp_stc_burst_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_burst_stats);
    let mut burst_stats__1: *mut wlan_dp_stc_burst_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_burst_stats);
    '__lbl_save_rx_flow_samples: {
        burst_sample = (((&raw mut ((*(s_entry)).flow_samples).burst_sample)) as *mut wlan_dp_stc_burst_samples);
        if (!(((((((*(s_entry)).flags) as u64)) & ((1 as u64)))) != 0)) {
            break '__lbl_save_rx_flow_samples;
        }
        flow = (((((((&raw mut (*((*(dp_stc)).tx_flow_table)).entries)) as *mut wlan_dp_stc_flow_table_entry)).wrapping_offset(((*(s_entry)).tx_flow_id) as isize))) as *mut wlan_dp_stc_flow_table_entry);
        qdf_mem_copy((((((&raw mut ((*(burst_sample)).txrx_samples).tx)) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(flow)).txrx_stats)) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(burst_sample)).tx)) as *mut wlan_dp_stc_burst_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(flow)).burst_stats)) as *mut wlan_dp_stc_burst_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
        if (((*(flow)).burst_state) == ((((2 as i32)) as u32))) {
            burst_stats = (((&raw mut (*(burst_sample)).tx)) as *mut wlan_dp_stc_burst_stats);
            burst_dur = (((((*(flow)).prev_pkt_arrival_ts).wrapping_sub((*(flow)).burst_start_time))) as u32);
            burst_size = (*(flow)).cur_burst_bytes;
            {
                { let __lp = ((&raw mut (*(burst_stats)).burst_duration_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((burst_dur) as u64)); *__lp = __nv; __nv };
                if (((((*(burst_stats)).burst_duration_min) == ((0 as u64)))) || ((((*(burst_stats)).burst_duration_min) > (((burst_dur) as u64))))) {
                    (*(burst_stats)).burst_duration_min = ((burst_dur) as u64);
                }
                if (((*(burst_stats)).burst_duration_max) < (((burst_dur) as u64))) {
                    (*(burst_stats)).burst_duration_max = ((burst_dur) as u64);
                }
            }
            {
                { let __lp = ((&raw mut (*(burst_stats)).burst_size_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((burst_size) as u64)); *__lp = __nv; __nv };
                if (((((*(burst_stats)).burst_size_min) == ((0 as u32)))) || ((((*(burst_stats)).burst_size_min) > (burst_size)))) {
                    (*(burst_stats)).burst_size_min = burst_size;
                }
                if (((*(burst_stats)).burst_size_max) < (burst_size)) {
                    (*(burst_stats)).burst_size_max = burst_size;
                }
            }
        }
    } // label: save_rx_flow_samples
    if (!(((((((*(s_entry)).flags) as u64)) & ((2 as u64)))) != 0)) {
        return;
    }
    flow = (((((((&raw mut (*((*(dp_stc)).rx_flow_table)).entries)) as *mut wlan_dp_stc_flow_table_entry)).wrapping_offset(((*(s_entry)).rx_flow_id) as isize))) as *mut wlan_dp_stc_flow_table_entry);
    qdf_mem_copy((((((&raw mut ((*(burst_sample)).txrx_samples).rx)) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(flow)).txrx_stats)) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
    ((*(burst_sample)).txrx_samples).win_size = (((30000 as i32)) as u32);
    qdf_mem_copy((((((&raw mut (*(burst_sample)).rx)) as *mut wlan_dp_stc_burst_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(flow)).burst_stats)) as *mut wlan_dp_stc_burst_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
    if (((*(flow)).burst_state) == ((((2 as i32)) as u32))) {
        burst_stats__1 = (((&raw mut (*(burst_sample)).rx)) as *mut wlan_dp_stc_burst_stats);
        burst_dur = (((((*(flow)).prev_pkt_arrival_ts).wrapping_sub((*(flow)).burst_start_time))) as u32);
        burst_size = (*(flow)).cur_burst_bytes;
        {
            { let __lp = ((&raw mut (*(burst_stats__1)).burst_duration_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((burst_dur) as u64)); *__lp = __nv; __nv };
            if (((((*(burst_stats__1)).burst_duration_min) == ((0 as u64)))) || ((((*(burst_stats__1)).burst_duration_min) > (((burst_dur) as u64))))) {
                (*(burst_stats__1)).burst_duration_min = ((burst_dur) as u64);
            }
            if (((*(burst_stats__1)).burst_duration_max) < (((burst_dur) as u64))) {
                (*(burst_stats__1)).burst_duration_max = ((burst_dur) as u64);
            }
        }
        {
            { let __lp = ((&raw mut (*(burst_stats__1)).burst_size_sum)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((burst_size) as u64)); *__lp = __nv; __nv };
            if (((((*(burst_stats__1)).burst_size_min) == ((0 as u32)))) || ((((*(burst_stats__1)).burst_size_min) > (burst_size)))) {
                (*(burst_stats__1)).burst_size_min = burst_size;
            }
            if (((*(burst_stats__1)).burst_size_max) < (burst_size)) {
                (*(burst_stats__1)).burst_size_max = burst_size;
            }
        }
    }
}

// source line 1521
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_stop_flow_tracking(mut dp_stc: *mut wlan_dp_stc, mut s_entry: *mut wlan_dp_stc_sampling_table_entry) {
    let mut flow_id: u32 = 0 as u32;
    if ((((((*(s_entry)).flags) as u64)) & ((1 as u64)))) != 0 {
        flow_id = (((*(s_entry)).tx_flow_id) as u32);
        wlan_dp_stc_trigger_sampling(dp_stc, ((flow_id) as u16), (0 as u8), (0 as u32));
    }
    if ((((((*(s_entry)).flags) as u64)) & ((2 as u64)))) != 0 {
        flow_id = (((*(s_entry)).rx_flow_id) as u32);
        wlan_dp_stc_trigger_sampling(dp_stc, ((flow_id) as u16), (0 as u8), (((1 as i32)) as u32));
    }
}

// source line 1538
#[inline(always)]
unsafe extern "C" fn wlan_dp_stc_sample_flow(mut dp_stc: *mut wlan_dp_stc, mut s_entry: *mut wlan_dp_stc_sampling_table_entry) -> bool {
    let mut tx_stats: wlan_dp_stc_txrx_stats = { let mut __init: wlan_dp_stc_txrx_stats = core::mem::zeroed();
__init.bytes = (0 as u64);
__init };
    let mut rx_stats: wlan_dp_stc_txrx_stats = { let mut __init: wlan_dp_stc_txrx_stats = core::mem::zeroed();
__init.bytes = (0 as u64);
__init };
    let mut txrx_samples: *mut wlan_dp_stc_txrx_samples = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_txrx_samples);
    let mut flow_samples: *mut wlan_dp_stc_flow_samples = (((&raw mut (*(s_entry)).flow_samples)) as *mut wlan_dp_stc_flow_samples);
    let mut sample_idx: u8 = 0 as u8;
    let mut win_idx: u8 = 0 as u8;
    let mut sampling_pending: bool = ((0 as i32)) != 0;
    let mut flow: *mut wlan_dp_stc_flow_table_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_flow_table_entry);
    let mut flow_id: u32 = 0 as u32;
    match (((*(s_entry)).state) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                let mut burst_sample: *mut wlan_dp_stc_burst_samples = (((&raw mut (*(flow_samples)).burst_sample)) as *mut wlan_dp_stc_burst_samples);
                (*(s_entry)).next_sample_idx = (0 as u8);
                (*(s_entry)).next_win_idx = (0 as u8);
                if ((((((*(s_entry)).flags) as u64)) & ((1 as u64)))) != 0 {
                    flow_id = (((*(s_entry)).tx_flow_id) as u32);
                    wlan_dp_stc_trigger_sampling(dp_stc, ((flow_id) as u16), (((1 as i32)) as u8), (0 as u32));
                    flow = (((((((&raw mut (*((*(dp_stc)).tx_flow_table)).entries)) as *mut wlan_dp_stc_flow_table_entry)).wrapping_offset((flow_id) as isize))) as *mut wlan_dp_stc_flow_table_entry);
                    (*(flow)).metadata = (*(s_entry)).tx_flow_metadata;
                    ((*(flow)).idx).sample_win_idx = (((((((((*(s_entry)).next_sample_idx) as i32)) << (((16 as i32)) as u32))) | ((((*(s_entry)).next_win_idx) as i32)))) as u32);
                    qdf_mem_copy((((((&raw mut (*(s_entry)).tx_stats_ref)) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(flow)).txrx_stats)) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
                    qdf_mem_copy((((((&raw mut ((*(burst_sample)).txrx_samples).tx)) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(s_entry)).tx_stats_ref)) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
                }
                if ((((((*(s_entry)).flags) as u64)) & ((2 as u64)))) != 0 {
                    flow_id = (((*(s_entry)).rx_flow_id) as u32);
                    wlan_dp_stc_trigger_sampling(dp_stc, ((flow_id) as u16), (((1 as i32)) as u8), (((1 as i32)) as u32));
                    flow = (((((((&raw mut (*((*(dp_stc)).rx_flow_table)).entries)) as *mut wlan_dp_stc_flow_table_entry)).wrapping_offset((flow_id) as isize))) as *mut wlan_dp_stc_flow_table_entry);
                    (*(flow)).metadata = (*(s_entry)).rx_flow_metadata;
                    ((*(flow)).idx).sample_win_idx = (((((((((*(s_entry)).next_sample_idx) as i32)) << (((16 as i32)) as u32))) | ((((*(s_entry)).next_win_idx) as i32)))) as u32);
                    qdf_mem_copy((((((&raw mut (*(s_entry)).rx_stats_ref)) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(flow)).txrx_stats)) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
                    qdf_mem_copy((((((&raw mut ((*(burst_sample)).txrx_samples).rx)) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(s_entry)).rx_stats_ref)) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
                }
                (*(s_entry)).max_num_sample_attempts = (((50 as i32)) as u8);
                (*(s_entry)).state = (((2 as i32)) as u32);
                sampling_pending = ((1 as i32)) != 0;
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            sample_idx = (*(s_entry)).next_sample_idx;
            win_idx = (*(s_entry)).next_win_idx;
            txrx_samples = (((((((((((&raw mut (*(flow_samples)).txrx_samples)) as *mut [wlan_dp_stc_txrx_samples; 2])).wrapping_offset((sample_idx) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((win_idx) as isize))) as *mut wlan_dp_stc_txrx_samples);
            if ((((((win_idx) as i32)).wrapping_add((1 as i32)))) == ((2 as i32))) {
                (*(s_entry)).next_win_idx = (0 as u8);
                { let __lp = ((&raw mut (*(s_entry)).next_sample_idx)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(txrx_samples)).win_size = (((1200 as i32)) as u32);
            } else {
                { let __lp = ((&raw mut (*(s_entry)).next_win_idx)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(txrx_samples)).win_size = (((600 as i32)) as u32);
            }
            { let __lp = ((&raw mut (*(s_entry)).max_num_sample_attempts)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if ((((((*(s_entry)).flags) as u64)) & ((1 as u64)))) != 0 {
                flow_id = (((*(s_entry)).tx_flow_id) as u32);
                flow = (((((((&raw mut (*((*(dp_stc)).tx_flow_table)).entries)) as *mut wlan_dp_stc_flow_table_entry)).wrapping_offset((flow_id) as isize))) as *mut wlan_dp_stc_flow_table_entry);
                if (((*(s_entry)).tx_flow_metadata) != ((*(flow)).metadata)) {
                    (*(s_entry)).state = (((5 as i32)) as u32);
                    break '__kf_sw_1;
                }
                ((*(flow)).idx).sample_win_idx = (((((((((*(s_entry)).next_sample_idx) as i32)) << (((16 as i32)) as u32))) | ((((*(s_entry)).next_win_idx) as i32)))) as u32);
                qdf_mem_copy((((((&raw mut (tx_stats))) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(flow)).txrx_stats)) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
                wlan_dp_stc_save_delta_stats((((&raw mut (*(txrx_samples)).tx)) as *mut wlan_dp_stc_txrx_stats), (((&raw mut (tx_stats))) as *mut wlan_dp_stc_txrx_stats), (((&raw mut (*(s_entry)).tx_stats_ref)) as *mut wlan_dp_stc_txrx_stats));
                wlan_dp_stc_save_min_max_state((((&raw mut (*(txrx_samples)).tx)) as *mut wlan_dp_stc_txrx_stats), (((((((((((&raw mut (*(flow)).txrx_min_max_stats)) as *mut [wlan_dp_stc_txrx_min_max_stats; 2])).wrapping_offset((sample_idx) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats)).wrapping_offset((win_idx) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats));
            }
            if ((((((*(s_entry)).flags) as u64)) & ((2 as u64)))) != 0 {
                flow_id = (((*(s_entry)).rx_flow_id) as u32);
                flow = (((((((&raw mut (*((*(dp_stc)).rx_flow_table)).entries)) as *mut wlan_dp_stc_flow_table_entry)).wrapping_offset((flow_id) as isize))) as *mut wlan_dp_stc_flow_table_entry);
                if (((*(s_entry)).rx_flow_metadata) != ((*(flow)).metadata)) {
                    (*(s_entry)).state = (((5 as i32)) as u32);
                    break '__kf_sw_1;
                }
                ((*(flow)).idx).sample_win_idx = (((((((((*(s_entry)).next_sample_idx) as i32)) << (((16 as i32)) as u32))) | ((((*(s_entry)).next_win_idx) as i32)))) as u32);
                qdf_mem_copy((((((&raw mut (rx_stats))) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(flow)).txrx_stats)) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
                wlan_dp_stc_save_delta_stats((((&raw mut (*(txrx_samples)).rx)) as *mut wlan_dp_stc_txrx_stats), (((&raw mut (rx_stats))) as *mut wlan_dp_stc_txrx_stats), (((&raw mut (*(s_entry)).rx_stats_ref)) as *mut wlan_dp_stc_txrx_stats));
                wlan_dp_stc_save_min_max_state((((&raw mut (*(txrx_samples)).rx)) as *mut wlan_dp_stc_txrx_stats), (((((((((((&raw mut (*(flow)).txrx_min_max_stats)) as *mut [wlan_dp_stc_txrx_min_max_stats; 2])).wrapping_offset((sample_idx) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats)).wrapping_offset((win_idx) as isize))) as *mut wlan_dp_stc_txrx_min_max_stats));
            }
            if (((((*(s_entry)).next_win_idx) as i32)) == ((0 as i32))) {
                qdf_mem_copy((((((&raw mut (*(s_entry)).tx_stats_ref)) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (tx_stats))) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
                qdf_mem_copy((((((&raw mut (*(s_entry)).rx_stats_ref)) as *mut wlan_dp_stc_txrx_stats)) as *mut core::ffi::c_void), (((((&raw mut (rx_stats))) as *mut wlan_dp_stc_txrx_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
            }
            if (((((*(s_entry)).next_sample_idx) as i32)) == ((5 as i32))) {
                { let __lp = ((&raw mut (*(s_entry)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
                (*(s_entry)).state = (((3 as i32)) as u32);
            }
            sampling_pending = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(s_entry)).max_num_sample_attempts)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if core::hint::unlikely((!(((*(s_entry)).max_num_sample_attempts) != 0))) {
                wlan_dp_stc_save_burst_samples(dp_stc, s_entry);
                { let __lp = ((&raw mut (*(s_entry)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
                (*(s_entry)).state = (((4 as i32)) as u32);
                wlan_dp_stc_stop_flow_tracking(dp_stc, s_entry);
                break '__kf_sw_1;
            }
            sampling_pending = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return sampling_pending;
}

// source line 1760
unsafe extern "C" fn wlan_dp_stc_flow_sampling_timer(mut arg: *mut core::ffi::c_void) {
    let mut dp_stc: *mut wlan_dp_stc = ((arg) as *mut wlan_dp_stc);
    let mut s_entry: *mut wlan_dp_stc_sampling_table_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_sampling_table_entry);
    let mut sampling_pending: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            s_entry = (((((((&raw mut (*((*(dp_stc)).sampling_flow_table)).entries)) as *mut wlan_dp_stc_sampling_table_entry)).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_sampling_table_entry);
            { let __old = sampling_pending; let __nv = (__old | ((((wlan_dp_stc_sample_flow(dp_stc, s_entry)) as i32)) != 0)); sampling_pending = __nv; __nv };
        }
    }
    if sampling_pending {
        qdf_timer_mod((((&raw mut (*(dp_stc)).flow_sampling_timer)) as *mut __qdf_timer_t), (600 as i32));
    } else {
        (*(dp_stc)).sample_timer_state = (((1 as i32)) as u32);
    }
    return;
}

// source line 1782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_stc_handle_flow_stats_policy(mut r#type: u32, mut action: u32) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut dp_stc: *mut wlan_dp_stc = (*(dp_ctx)).dp_stc;
    if (!(!(dp_stc).is_null())) {
        return (((11 as i32)) as u32);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: type %d action %d\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_handle_flow_stats_policy\0".as_ptr()) as *const u8), r#type, action);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            if ((action) == ((0 as u32))) {
                (*(dp_stc)).send_flow_stats = (((1 as i32)) as u8);
            } else {
                if ((action) == ((((1 as i32)) as u32))) {
                    (*(dp_stc)).send_flow_stats = (0 as u8);
                } else {
                    return (((4 as i32)) as u32);
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((action) == ((0 as u32))) {
                (*(dp_stc)).send_classified_flow_stats = (((1 as i32)) as u8);
            } else {
                if ((action) == ((((1 as i32)) as u32))) {
                    (*(dp_stc)).send_classified_flow_stats = (0 as u8);
                } else {
                    return (((4 as i32)) as u32);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1816
#[inline(always)]
unsafe extern "C" fn wlan_dp_is_flow_exact_match(mut tuple1: *mut flow_info, mut tuple2: *mut flow_info) -> bool {
    if ((((((((((*(tuple1)).src_port) as i32)) ^ ((((*(tuple2)).src_port) as i32)))) != 0) || (((((((*(tuple1)).dst_port) as i32)) ^ ((((*(tuple2)).dst_port) as i32)))) != 0))) || (((((((*(tuple1)).proto) as i32)) ^ ((((*(tuple2)).proto) as i32)))) != 0)) {
        return ((0 as i32)) != 0;
    }
    if ((((((((*(tuple1)).flags) as u64)) & ((1 as u64)))) != 0) && ((((((((*(tuple1)).src_ip).ipv4_addr) ^ (((*(tuple2)).src_ip).ipv4_addr))) != 0) || ((((((*(tuple1)).dst_ip).ipv4_addr) ^ (((*(tuple2)).dst_ip).ipv4_addr))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    if ((((((((*(tuple1)).flags) as u64)) & ((2 as u64)))) != 0) && (((((((((((((((((((*((((&raw mut ((*(tuple1)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) ^ ((*((((&raw mut ((*(tuple2)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))) != 0) || (((((*((((&raw mut ((*(tuple1)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) ^ ((*((((&raw mut ((*(tuple2)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))) != 0))) || (((((*((((&raw mut ((*(tuple1)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) ^ ((*((((&raw mut ((*(tuple2)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))) != 0))) || (((((*((((&raw mut ((*(tuple1)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) ^ ((*((((&raw mut ((*(tuple2)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))))) != 0))) || (((((*((((&raw mut ((*(tuple1)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) ^ ((*((((&raw mut ((*(tuple2)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))) != 0))) || (((((*((((&raw mut ((*(tuple1)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) ^ ((*((((&raw mut ((*(tuple2)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))) != 0))) || (((((*((((&raw mut ((*(tuple1)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) ^ ((*((((&raw mut ((*(tuple2)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))) != 0))) || (((((*((((&raw mut ((*(tuple1)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) ^ ((*((((&raw mut ((*(tuple2)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_stc_handle_flow_classify_result(mut flow_classify_result: *mut wlan_dp_stc_flow_classify_result) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut dp_stc: *mut wlan_dp_stc = (*(dp_ctx)).dp_stc;
    let mut s_table: *mut wlan_dp_stc_sampling_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_sampling_table);
    let mut flow_tuple: *mut flow_info = (((&raw mut (*(flow_classify_result)).flow_tuple)) as *mut flow_info);
    let mut s_entry: *mut wlan_dp_stc_sampling_table_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_sampling_table_entry);
    let mut hash: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if (!(!(dp_stc).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC context detached! Tuple (%s), result %d\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_handle_flow_classify_result\0".as_ptr()) as *const u8), dp_print_tuple_to_str(flow_tuple, (((&raw mut (buf))) as *mut u8), (((256 as i32)) as u16)), (((*(flow_classify_result)).traffic_type) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    hash = wlan_dp_get_flow_hash(dp_ctx, flow_tuple);
    s_table = (*(dp_stc)).sampling_flow_table;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            s_entry = (((((((&raw mut (*(s_table)).entries)) as *mut wlan_dp_stc_sampling_table_entry)).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_sampling_table_entry);
            if (((*(s_entry)).state) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            if (!((((((wlan_dp_txrx_samples_reported(s_entry)) as i32)) != 0) || ((((wlan_dp_burst_samples_reported(s_entry)) as i32)) != 0)))) {
                continue '__kf_loop_1;
            }
            if (((*(s_entry)).tuple_hash) != (hash)) {
                continue '__kf_loop_1;
            }
            if (!(wlan_dp_is_flow_exact_match(flow_tuple, (((&raw mut ((*(s_entry)).flow_samples).flow_tuple)) as *mut flow_info)))) {
                continue '__kf_loop_1;
            }
            (*(s_entry)).traffic_type = (*(flow_classify_result)).traffic_type;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: sampling flow %d tuple (%s) result %d burst_reported %d\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_handle_flow_classify_result\0".as_ptr()) as *const u8), i, dp_print_tuple_to_str(flow_tuple, (((&raw mut (buf))) as *mut u8), (((256 as i32)) as u16)), (((*(flow_classify_result)).traffic_type) as i32), ((wlan_dp_burst_samples_reported(s_entry)) as i32));
            if (((((wlan_dp_stc_is_traffic_type_known((((*(s_entry)).traffic_type) as u32))) as i32)) != 0) || ((((wlan_dp_burst_samples_reported(s_entry)) as i32)) != 0)) {
                (*(s_entry)).state = (((7 as i32)) as u32);
            }
            break '__kf_loop_1;
        }
    }
    if ((i) == ((32 as i32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: Could not find the classified flow in table\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_handle_flow_classify_result\0".as_ptr()) as *const u8));
    }
}

// source line 1921
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_stc_peer_event_notify(mut soc: *mut cdp_soc_t, mut event: u32, mut peer_id: u16, mut vdev_id: u8, mut peer_mac_addr: *mut u8) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut dp_stc: *mut wlan_dp_stc = (*(dp_ctx)).dp_stc;
    let mut peer_tc: *mut wlan_dp_stc_peer_traffic_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_peer_traffic_context);
    if (!(!(dp_stc).is_null())) {
        return (((11 as i32)) as u32);
    }
    if ((((peer_id) as i32)) >= ((64 as i32))) {
        return (((4 as i32)) as u32);
    }
    peer_tc = (((((((&raw mut (*(dp_stc)).peer_tc)) as *mut wlan_dp_stc_peer_traffic_context)).wrapping_offset((peer_id) as isize))) as *mut wlan_dp_stc_peer_traffic_context);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: notify for peer %d, event %d, valid %d\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_peer_event_notify\0".as_ptr()) as *const u8), ((peer_id) as i32), event, (((*(peer_tc)).valid) as i32));
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            if ((*(peer_tc)).valid) != 0 {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: Peer map notify for active peer\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_peer_event_notify\0".as_ptr()) as *const u8));
                {
                    {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"wlan_dp_stc_peer_event_notify\0".as_ptr()) as *const u8), ((b"components/dp/core/src/wlan_dp_stc.c\0".as_ptr()) as *mut u8), (1944 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
                return (((8 as i32)) as u32);
            }
            (*(peer_tc)).vdev_id = vdev_id;
            (*(peer_tc)).peer_id = peer_id;
            qdf_mem_copy((((((&raw mut ((*(peer_tc)).mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (*(peer_tc)).valid = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (!(((*(peer_tc)).valid) != 0)) {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: Peer unmap notify for inactive peer\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_peer_event_notify\0".as_ptr()) as *const u8));
                {
                    {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"wlan_dp_stc_peer_event_notify\0".as_ptr()) as *const u8), ((b"components/dp/core/src/wlan_dp_stc.c\0".as_ptr()) as *mut u8), (1957 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
                return (((8 as i32)) as u32);
            }
            if ((qdf_mem_cmp((((((&raw mut ((*(peer_tc)).mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != ((0 as i32))) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: peer unmap notify: mac addr mismatch\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_peer_event_notify\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            (*(peer_tc)).valid = (0 as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_stc_get_logmask(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut dp_stc: *mut wlan_dp_stc = (*(dp_ctx)).dp_stc;
    if (!(!(dp_stc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: module not initialized\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_get_logmask\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(dp_stc)).logmask;
}

// source line 1987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_stc_update_logmask(mut dp_ctx: *mut wlan_dp_psoc_context, mut mask: u32) {
    let mut dp_stc: *mut wlan_dp_stc = (*(dp_ctx)).dp_stc;
    if (!(!(dp_stc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: module not initialized\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_update_logmask\0".as_ptr()) as *const u8));
        return;
    }
    (*(dp_stc)).logmask = mask;
}

// source line 2001
unsafe extern "C" fn wlan_dp_stc_is_traffic_conext_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_is_traffic_conext_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((320 as i32)) as u32));
}

// source line 2015
unsafe extern "C" fn wlan_dp_stc_clients_available(mut dp_ctx: *mut wlan_dp_psoc_context) -> bool {
    if wlan_dp_stc_is_traffic_conext_supported((*(dp_ctx)).psoc) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: TCAM client available\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_clients_available\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_stc_cfg_init(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    (*(config)).stc_enable = (*(cfg_psoc_get_values(psoc))).__CFG_DP_STC_ENABLE_internal;
}

// source line 2031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_stc_attach(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut dp_stc: *mut wlan_dp_stc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc);
    let mut s_table: *mut wlan_dp_stc_sampling_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_sampling_table);
    let mut rx_flow_table: *mut wlan_dp_stc_rx_flow_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_rx_flow_table);
    let mut tx_flow_table: *mut wlan_dp_stc_tx_flow_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_tx_flow_table);
    let mut c_table: *mut wlan_dp_stc_classified_flow_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_classified_flow_table);
    let mut status: u32 = 0 as u32;
    '__lbl_sampling_table_alloc_fail: {
        '__lbl_rx_flow_table_alloc_fail: {
            '__lbl_tx_flow_table_alloc_fail: {
                '__lbl_classified_table_alloc_fail: {
                    '__lbl_periodic_work_creation_fail: {
                        '__lbl_timer_init_fail: {
                            soc = (((*(dp_ctx)).cdp_soc) as *mut dp_soc);
                            if (!(wlan_dp_cfg_is_stc_enabled((((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg)))) {
                                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: feature not enabled via cfg\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                                (*(dp_ctx)).dp_stc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc);
                                return (((11 as i32)) as u32);
                            }
                            if (!(wlan_dp_stc_clients_available(dp_ctx))) {
                                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: No clients available, skip attach\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                                (*(dp_ctx)).dp_stc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc);
                                return (((11 as i32)) as u32);
                            }
                            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: attach\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                            dp_stc = ((dp_context_alloc_mem(soc, (((15 as i32)) as u32), (8176u64))) as *mut wlan_dp_stc);
                            if (!(!(dp_stc).is_null())) {
                                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC context alloc failed\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                                return (((2 as i32)) as u32);
                            }
                            s_table = ((dp_context_alloc_mem(soc, (((16 as i32)) as u32), (47888u64))) as *mut wlan_dp_stc_sampling_table);
                            if (!(!(s_table).is_null())) {
                                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC sampling flow table alloc failed\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                                status = (((2 as i32)) as u32);
                                break '__lbl_sampling_table_alloc_fail;
                            }
                            (*(dp_stc)).sampling_flow_table = s_table;
                            rx_flow_table = ((dp_context_alloc_mem(soc, (((17 as i32)) as u32), (147456u64))) as *mut wlan_dp_stc_rx_flow_table);
                            if (!(!(rx_flow_table).is_null())) {
                                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC RX flow table alloc failed\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                                status = (((2 as i32)) as u32);
                                break '__lbl_rx_flow_table_alloc_fail;
                            }
                            (*(dp_stc)).rx_flow_table = rx_flow_table;
                            tx_flow_table = ((dp_context_alloc_mem(soc, (((18 as i32)) as u32), (147456u64))) as *mut wlan_dp_stc_tx_flow_table);
                            if (!(!(tx_flow_table).is_null())) {
                                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC TX flow table alloc failed\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                                status = (((2 as i32)) as u32);
                                break '__lbl_tx_flow_table_alloc_fail;
                            }
                            (*(dp_stc)).tx_flow_table = tx_flow_table;
                            c_table = ((dp_context_alloc_mem(soc, (((19 as i32)) as u32), (10248u64))) as *mut wlan_dp_stc_classified_flow_table);
                            if (!(!(c_table).is_null())) {
                                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC classified flow table alloc failed\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                                status = (((2 as i32)) as u32);
                                break '__lbl_classified_table_alloc_fail;
                            }
                            (*(dp_stc)).classified_flow_table = c_table;
                            (*(dp_ctx)).dp_stc = dp_stc;
                            (*(dp_stc)).dp_ctx = dp_ctx;
                            status = __qdf_periodic_work_create((((&raw mut (*(dp_stc)).flow_monitor_work)) as *mut qdf_periodic_work), Some(wlan_dp_stc_flow_monitor_work_handler), ((dp_stc) as *mut core::ffi::c_void), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8), (((2103 as i32)) as u32));
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC flow monitor work creation failed\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                                break '__lbl_periodic_work_creation_fail;
                            }
                            (*(dp_stc)).flow_monitor_interval = (((100 as i32)) as u32);
                            (*(dp_stc)).periodic_work_state = (0 as u32);
                            status = qdf_timer_init((((*(dp_ctx)).qdf_dev) as *mut core::ffi::c_void), (((&raw mut (*(dp_stc)).flow_sampling_timer)) as *mut __qdf_timer_t), Some(wlan_dp_stc_flow_sampling_timer), ((dp_stc) as *mut core::ffi::c_void), (0 as u32));
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC flow sampling timer init failed\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8));
                                break '__lbl_timer_init_fail;
                            }
                            (*(dp_stc)).sample_timer_state = (0 as u32);
                            dp_fisa_rx_add_tcp_flow_to_fst(dp_ctx);
                            return (0 as u32);
                        } // label: timer_init_fail
                        __qdf_periodic_work_destroy((((&raw mut (*(dp_stc)).flow_monitor_work)) as *mut qdf_periodic_work), ((b"wlan_dp_stc_attach\0".as_ptr()) as *const u8), (((2127 as i32)) as u32));
                    } // label: periodic_work_creation_fail
                    dp_context_free_mem(soc, (((19 as i32)) as u32), ((c_table) as *mut core::ffi::c_void));
                } // label: classified_table_alloc_fail
                dp_context_free_mem(soc, (((18 as i32)) as u32), ((tx_flow_table) as *mut core::ffi::c_void));
            } // label: tx_flow_table_alloc_fail
            dp_context_free_mem(soc, (((17 as i32)) as u32), ((rx_flow_table) as *mut core::ffi::c_void));
        } // label: rx_flow_table_alloc_fail
        dp_context_free_mem(soc, (((16 as i32)) as u32), ((s_table) as *mut core::ffi::c_void));
    } // label: sampling_table_alloc_fail
    dp_context_free_mem(soc, (((15 as i32)) as u32), ((dp_stc) as *mut core::ffi::c_void));
    (*(dp_ctx)).dp_stc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc);
    return status;
    0 as u32
}

// source line 2144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_stc_detach(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut dp_stc: *mut wlan_dp_stc = (*(dp_ctx)).dp_stc;
    let mut soc: *mut dp_soc = (((*(dp_ctx)).cdp_soc) as *mut dp_soc);
    if (!(!(dp_stc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: module not initialized, skip detach\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_detach\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STC: detach\0".as_ptr()) as *const u8), ((b"wlan_dp_stc_detach\0".as_ptr()) as *const u8));
    qdf_timer_sync_cancel((((&raw mut (*(dp_stc)).flow_sampling_timer)) as *mut __qdf_timer_t));
    qdf_periodic_work_stop_sync((((&raw mut (*(dp_stc)).flow_monitor_work)) as *mut qdf_periodic_work));
    __qdf_periodic_work_destroy((((&raw mut (*(dp_stc)).flow_monitor_work)) as *mut qdf_periodic_work), ((b"wlan_dp_stc_detach\0".as_ptr()) as *const u8), (((2157 as i32)) as u32));
    dp_context_free_mem(soc, (((19 as i32)) as u32), (((*(dp_stc)).classified_flow_table) as *mut core::ffi::c_void));
    dp_context_free_mem(soc, (((18 as i32)) as u32), (((*(dp_stc)).tx_flow_table) as *mut core::ffi::c_void));
    dp_context_free_mem(soc, (((17 as i32)) as u32), (((*(dp_stc)).rx_flow_table) as *mut core::ffi::c_void));
    dp_context_free_mem(soc, (((16 as i32)) as u32), (((*(dp_stc)).sampling_flow_table) as *mut core::ffi::c_void));
    dp_context_free_mem(soc, (((15 as i32)) as u32), ((dp_stc) as *mut core::ffi::c_void));
    (*(dp_ctx)).dp_stc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc);
    return (0 as u32);
}

