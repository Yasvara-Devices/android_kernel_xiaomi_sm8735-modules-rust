// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_swlm
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_swlm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut dp_latency_mgr_ops: dp_swlm_ops = unsafe { { let mut __init: dp_swlm_ops = core::mem::zeroed();
__init.tcl_wr_coalesce_check = Some(dp_swlm_can_tcl_wr_coalesce);
__init } };
}
use __globals::dp_latency_mgr_ops;

// source line 45
unsafe extern "C" fn dp_swlm_is_tput_thresh_reached(mut soc: *mut dp_soc, mut rid: u8) -> bool {
    let mut params: *mut dp_swlm_params = (((&raw mut ((*(soc)).swlm).params)) as *mut dp_swlm_params);
    let mut rx_delta: i32 = 0 as i32;
    let mut tx_delta: i32 = 0 as i32;
    let mut tx_packet_delta: i32 = 0 as i32;
    let mut result: bool = ((0 as i32)) != 0;
    tx_delta = ((((((*((((&raw mut (((*(soc)).stats).tx).egress)) as *mut cdp_pkt_info)).wrapping_offset((rid) as isize))).bytes).wrapping_sub(((((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).prev_tx_bytes) as u64)))) as i32);
    ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).prev_tx_bytes = ((((*((((&raw mut (((*(soc)).stats).tx).egress)) as *mut cdp_pkt_info)).wrapping_offset((rid) as isize))).bytes) as u32);
    if ((((tx_delta) as u32)) > ((*(params)).tx_traffic_thresh)) {
        ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).sampling_session_tx_bytes = ((tx_delta) as u32);
        result = ((1 as i32)) != 0;
    }
    rx_delta = ((((((((*(soc)).stats).rx).ingress).bytes).wrapping_sub(((((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).prev_rx_bytes) as u64)))) as i32);
    ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).prev_rx_bytes = ((((((*(soc)).stats).rx).ingress).bytes) as u32);
    if (((!(result))) && (((((rx_delta) as u32)) > ((*(params)).rx_traffic_thresh)))) {
        ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).sampling_session_tx_bytes = ((tx_delta) as u32);
        result = ((1 as i32)) != 0;
    }
    tx_packet_delta = ((((((*((((&raw mut (((*(soc)).stats).tx).egress)) as *mut cdp_pkt_info)).wrapping_offset((rid) as isize))).num).wrapping_sub(((((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).prev_tx_packets) as u64)))) as i32);
    ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).prev_tx_packets = ((((*((((&raw mut (((*(soc)).stats).tx).egress)) as *mut cdp_pkt_info)).wrapping_offset((rid) as isize))).num) as u32);
    if ((((tx_packet_delta) as u32)) < ((*(params)).tx_pkt_thresh)) {
        result = ((0 as i32)) != 0;
    }
    return result;
}

// source line 91
unsafe extern "C" fn dp_swlm_can_tcl_wr_coalesce(mut soc: *mut dp_soc, mut tcl_data: *mut dp_swlm_tcl_data) -> i32 {
    let mut curr_time: u64 = 0 as u64;
    let mut tput_level_pass: i32 = 0 as i32;
    let mut coalesce: i32 = 0 as i32;
    let mut swlm: *mut dp_swlm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_swlm);
    let mut rid: u8 = 0 as u8;
    let mut params: *mut dp_swlm_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_swlm_params);
    '__lbl_coalescing_fail: {
        curr_time = qdf_get_log_timestamp_usecs();
        coalesce = (0 as i32);
        swlm = (((&raw mut (*(soc)).swlm)) as *mut dp_swlm);
        rid = (*(tcl_data)).ring_id;
        params = (((&raw mut ((*(soc)).swlm).params)) as *mut dp_swlm_params);
        if ((curr_time) >= (((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).expire_time)) {
            ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).expire_time = ((qdf_get_log_timestamp_usecs()).wrapping_add((((*(params)).sampling_time) as u64)));
            tput_level_pass = ((dp_swlm_is_tput_thresh_reached(soc, rid)) as i32);
            if (tput_level_pass) != 0 {
                { let __lp = ((&raw mut ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).tput_pass_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).tput_pass_cnt = (0 as u32);
                {
                    if core::hint::likely(!(swlm).is_null()) {
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((rid) as isize))).tput_criteria_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                break '__lbl_coalescing_fail;
            }
        }
        { let __lp = ((&raw mut ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).bytes_coalesced)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(tcl_data)).pkt_len); *__lp = __nv; __nv };
        if ((((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).tput_pass_cnt) > ((((3 as i32)) as u32))) {
            coalesce = (1 as i32);
            if ((((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).bytes_coalesced) > (((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).bytes_flush_thresh)) {
                coalesce = (0 as i32);
                {
                    if core::hint::likely(!(swlm).is_null()) {
                        { let __lp = ((&raw mut ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((rid) as isize))).bytes_thresh_reached)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
            } else {
                if ((curr_time) > (((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).coalesce_end_time)) {
                    coalesce = (0 as i32);
                    {
                        if core::hint::likely(!(swlm).is_null()) {
                            { let __lp = ((&raw mut ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((rid) as isize))).time_thresh_reached)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        }
    } // label: coalescing_fail
    if (!((coalesce) != 0)) {
        dp_swlm_tcl_reset_session_data(soc, rid);
        return (0 as i32);
    }
    qdf_timer_mod((((&raw mut ((*((((&raw mut (*(params)).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((rid) as isize))).flush_timer)) as *mut __qdf_timer_t), (1 as i32));
    return (1 as i32);
    0 as i32
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_swlm_stats(mut soc: *mut dp_soc) -> u32 {
    let mut swlm: *mut dp_swlm = (((&raw mut (*(soc)).swlm)) as *mut dp_swlm);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_1; }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TCL: %u Coalescing stats:\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), i);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Num coalesce success: %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).coalesce_success);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Num coalesce fail: %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).coalesce_fail);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Timer flush success: %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).timer_flush_success);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Timer flush fail: %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).timer_flush_fail);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Coalesce fail (TID): %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).tid_fail);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Coalesce fail (special frame): %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).sp_frames);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Coalesce fail (Low latency connection): %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).ll_connection);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Coalesce fail (bytes thresh crossed): %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).bytes_thresh_reached);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Coalesce fail (time thresh crossed): %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).time_thresh_reached);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Coalesce fail (TPUT sampling fail): %d\0".as_ptr()) as *const u8), ((b"dp_print_swlm_stats\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset((i) as isize))).tput_criteria_fail);
        }
    }
    return (0 as u32);
}

// source line 180
unsafe extern "C" fn dp_swlm_tcl_flush_timer(mut arg: *mut core::ffi::c_void) {
    let mut tcl: *mut dp_swlm_tcl_params = ((arg) as *mut dp_swlm_tcl_params);
    let mut soc: *mut dp_soc = (*(tcl)).soc;
    let mut swlm: *mut dp_swlm = (((&raw mut (*(soc)).swlm)) as *mut dp_swlm);
    let mut ret: i32 = ((((*(soc)).arch_ops).dp_flush_tx_ring).unwrap_unchecked())((*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset(((0 as i32)) as isize)), (((*(tcl)).ring_id) as i32));
    if (ret) != 0 {
        {
            if core::hint::likely(!(swlm).is_null()) {
                { let __lp = ((&raw mut ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset(((*(tcl)).ring_id) as isize))).timer_flush_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return;
    }
    {
        if core::hint::likely(!(swlm).is_null()) {
            { let __lp = ((&raw mut ((*((((&raw mut ((*(swlm)).stats).tcl)) as *mut __anon_rec_b428589478ca)).wrapping_offset(((*(tcl)).ring_id) as isize))).timer_flush_success)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
}

// source line 203
#[inline(always)]
unsafe extern "C" fn dp_soc_swlm_tcl_attach(mut soc: *mut dp_soc) -> u32 {
    let mut swlm: *mut dp_swlm = (((&raw mut (*(soc)).swlm)) as *mut dp_swlm);
    let mut i: i32 = 0 as i32;
    ((*(swlm)).params).rx_traffic_thresh = (((50 as i32)) as u32);
    ((*(swlm)).params).tx_traffic_thresh = (((50 as i32)) as u32);
    ((*(swlm)).params).sampling_time = (((250 as i32)) as u32);
    ((*(swlm)).params).time_flush_thresh = (((1000 as i32)) as u32);
    ((*(swlm)).params).tx_thresh_multiplier = (((2 as i32)) as u32);
    ((*(swlm)).params).tx_pkt_thresh = (((2 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut ((*(swlm)).params).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((i) as isize))).soc = soc;
            ((*((((&raw mut ((*(swlm)).params).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((i) as isize))).ring_id = ((i) as u32);
            ((*((((&raw mut ((*(swlm)).params).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((i) as isize))).bytes_flush_thresh = (0 as u32);
            qdf_timer_init((((*(soc)).osdev) as *mut core::ffi::c_void), (((&raw mut ((*((((&raw mut ((*(swlm)).params).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((i) as isize))).flush_timer)) as *mut __qdf_timer_t), Some(dp_swlm_tcl_flush_timer), (((((((((&raw mut ((*(swlm)).params).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((i) as isize))) as *mut dp_swlm_tcl_params)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
        }
    }
    return (0 as u32);
}

// source line 237
#[inline(always)]
unsafe extern "C" fn dp_soc_swlm_tcl_detach(mut swlm: *mut dp_swlm, mut ring_id: u8) -> u32 {
    qdf_timer_stop((((&raw mut ((*((((&raw mut ((*(swlm)).params).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((ring_id) as isize))).flush_timer)) as *mut __qdf_timer_t));
    qdf_timer_free((((&raw mut ((*((((&raw mut ((*(swlm)).params).tcl)) as *mut dp_swlm_tcl_params)).wrapping_offset((ring_id) as isize))).flush_timer)) as *mut __qdf_timer_t));
    return (0 as u32);
}

// source line 246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_swlm_attach(mut soc: *mut dp_soc) -> u32 {
    let mut cfg: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut swlm: *mut dp_swlm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_swlm);
    let mut ret: u32 = 0 as u32;
    '__lbl_swlm_tcl_setup_fail: {
        cfg = (*(soc)).wlan_cfg_ctx;
        swlm = (((&raw mut (*(soc)).swlm)) as *mut dp_swlm);
        if (!(wlan_cfg_is_swlm_enabled(cfg))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SWLM feature is disabled\0".as_ptr()) as *const u8), ((b"dp_soc_swlm_attach\0".as_ptr()) as *const u8));
            dp_swlm::__bf_set_is_init(((swlm) as *mut dp_swlm), (0 as u8));
            dp_swlm::__bf_set_is_enabled(((swlm) as *mut dp_swlm), (0 as u8));
            return (((11 as i32)) as u32);
        }
        (*(swlm)).ops = (((&raw mut (dp_latency_mgr_ops))) as *mut dp_swlm_ops);
        ret = dp_soc_swlm_tcl_attach(soc);
        if (((0 as u32)) != (ret)) {
            break '__lbl_swlm_tcl_setup_fail;
        }
        dp_swlm::__bf_set_is_init(((swlm) as *mut dp_swlm), (((1 as i32)) as u8));
        dp_swlm::__bf_set_is_enabled(((swlm) as *mut dp_swlm), (((1 as i32)) as u8));
        return (0 as u32);
    } // label: swlm_tcl_setup_fail
    dp_swlm::__bf_set_is_enabled(((swlm) as *mut dp_swlm), (0 as u8));
    return ret;
    0 as u32
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_soc_swlm_detach(mut soc: *mut dp_soc) -> u32 {
    let mut swlm: *mut dp_swlm = (((&raw mut (*(soc)).swlm)) as *mut dp_swlm);
    let mut ret: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!((dp_swlm::__bf_get_is_enabled(((swlm) as *const dp_swlm))) != 0)) {
        return (0 as u32);
    }
    dp_swlm::__bf_set_is_enabled(((swlm) as *mut dp_swlm), (0 as u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(soc)).num_tcl_data_rings) as i32)))) { break '__kf_loop_1; }
            ret = dp_soc_swlm_tcl_detach(swlm, ((i) as u8));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
        }
    }
    (*(swlm)).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_swlm_ops);
    return (0 as u32);
}

