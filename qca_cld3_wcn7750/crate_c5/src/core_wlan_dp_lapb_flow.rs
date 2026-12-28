// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_lapb_flow
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_lapb_flow.c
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
    pub static mut dp_lapb_flow_ops: wlan_lapb_ops = unsafe { { let mut __init: wlan_lapb_ops = core::mem::zeroed();
__init.wlan_dp_lapb_handle_frame = Some(wlan_dp_lapb_handle_frame);
__init } };
}
use __globals::dp_lapb_flow_ops;

// source line 42
unsafe extern "C" fn dp_lapb_tcl_hp_update_timer_handler(mut arg: *mut __qdf_hrtimer_data_internal_t) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut lapb_ctx: *mut wlan_lapb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lapb);
    let mut hal_ring_hdl: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    let mut ring_id: u8 = 0 as u8;
    '__lbl_timer_restart: {
        '__lbl_fail: {
            lapb_ctx = { {
}
(((((((arg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_lapb) };
            ring_id = (*(lapb_ctx)).ring_id;
            soc = (*(lapb_ctx)).soc;
            hal_ring_hdl = ((*((((&raw mut (*(soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((ring_id) as isize))).hal_srng;
            if core::hint::unlikely((dp_hal_srng_try_access_start((*(soc)).hal_soc, hal_ring_hdl, (((20000 as i32)) as u32))) != 0) {
                break '__lbl_timer_restart;
            }
            if (hif_rtpm_get((0 as u8), (((4 as i32)) as u32))) != 0 {
                hal_srng_access_end_reap((((*(soc)).hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
                hal_srng_set_event(hal_ring_hdl, (((1 as u64)) as i32));
                hal_srng_inc_flush_cnt(hal_ring_hdl);
                break '__lbl_fail;
            }
            hal_srng_access_end((((*(soc)).hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
            hif_rtpm_put((((4 as i32)) as u8), (((4 as i32)) as u32));
            { let __lp = ((&raw mut ((*(lapb_ctx)).stats).timer_expired)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } // label: fail
        return (0 as u32);
    } // label: timer_restart
    qdf_hrtimer_forward((((&raw mut (*(lapb_ctx)).lapb_flow_timer)) as *mut __qdf_hrtimer_data_internal_t), qdf_ktime_get(), qdf_time_ns_to_ktime((((200000 as i32)) as u64)));
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 92
#[inline(always)]
unsafe extern "C" fn dp_lapb_tcl_hp_update_timer(mut soc: *mut dp_soc, mut max_latency: u32) {
    let mut lapb_ctx: *mut wlan_lapb = (((&raw mut (*(soc)).lapb)) as *mut wlan_lapb);
    let mut lapb_flow_timer: *mut __qdf_hrtimer_data_internal_t = (((&raw mut (*(lapb_ctx)).lapb_flow_timer)) as *mut __qdf_hrtimer_data_internal_t);
    let mut time_remaining: u64 = 0 as u64;
    if qdf_hrtimer_callback_running(lapb_flow_timer) {
        return;
    }
    if (!(qdf_hrtimer_is_queued(lapb_flow_timer))) {
        qdf_hrtimer_start(lapb_flow_timer, qdf_time_ms_to_ktime(((max_latency) as u64)), (((1 as i32)) as u32));
        return;
    }
    time_remaining = ((qdf_ktime_to_ms(qdf_hrtimer_get_remaining(lapb_flow_timer))) as u64);
    if ((time_remaining) > (((max_latency) as u64))) {
        qdf_hrtimer_start(lapb_flow_timer, qdf_time_ms_to_ktime(((max_latency) as u64)), (((1 as i32)) as u32));
    }
}

// source line 127
#[inline(always)]
unsafe extern "C" fn dp_lapb_handle_tcl_hp_update(mut soc: *mut dp_soc, mut coalesce: *mut i32, mut msdu_info: *mut dp_tx_msdu_info_s) {
    let mut lapb_ctx: *mut wlan_lapb = (((&raw mut (*(soc)).lapb)) as *mut wlan_lapb);
    let mut lapb_flow_timer: *mut __qdf_hrtimer_data_internal_t = (((&raw mut (*(lapb_ctx)).lapb_flow_timer)) as *mut __qdf_hrtimer_data_internal_t);
    if (((*(msdu_info)).frm_type) == ((((1 as i32)) as u32))) {
        if ((*(msdu_info)).skip_hp_update) != 0 {
            if (((((qdf_hrtimer_is_queued(lapb_flow_timer)) as i32)) != 0) && ((!(qdf_hrtimer_callback_running(lapb_flow_timer))))) {
                qdf_hrtimer_kill(lapb_flow_timer);
            }
            (*(coalesce)) = (1 as i32);
            return;
        }
    }
    if (((((qdf_hrtimer_is_queued(lapb_flow_timer)) as i32)) != 0) && ((!(qdf_hrtimer_callback_running(lapb_flow_timer))))) {
        qdf_hrtimer_kill(lapb_flow_timer);
    }
    (*(coalesce)) = (0 as i32);
    { let __lp = ((&raw mut ((*(lapb_ctx)).stats).app_spcl_ind_recvd)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 163
#[inline(always)]
unsafe extern "C" fn dp_lapb_update_dscp_if_needed(mut nbuf: *mut sk_buff, mut spl_dscp: u8, mut def_dscp: u8) {
    let mut dscp: u8 = 0 as u8;
    let mut ecn: u8 = 0 as u8;
    let mut tos: u8 = 0 as u8;
    if qdf_nbuf_data_is_ipv4_pkt(qdf_nbuf_data(nbuf)) {
        tos = qdf_nbuf_data_get_ipv4_tos(qdf_nbuf_data(nbuf));
    } else {
        if qdf_nbuf_is_ipv6_pkt(nbuf) {
            tos = qdf_nbuf_data_get_ipv6_tc(qdf_nbuf_data(nbuf));
        } else {
            return;
        }
    }
    ecn = ((((((tos) as i32)) & ((!((252 as i32)))))) as u8);
    dscp = ((((((((tos) as i32)) & ((252 as i32)))) >> (((2 as i32)) as u32))) as u8);
    if ((((spl_dscp) as i32)) == (((dscp) as i32))) {
        tos = ((((((((def_dscp) as i32)) << (((2 as i32)) as u32))) | (((ecn) as i32)))) as u8);
        if qdf_nbuf_data_is_ipv4_pkt(qdf_nbuf_data(nbuf)) {
            qdf_nbuf_data_set_ipv4_tos(qdf_nbuf_data(nbuf), tos);
            qdf_nbuf_set_tx_ip_cksum(nbuf);
            if qdf_nbuf_is_ipv4_last_fragment(nbuf) {
                { let __lp = ((&raw mut (*(nbuf)).mark)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((268435456 as i32)) as u32))); *__lp = __nv; __nv };
            }
        } else {
            if qdf_nbuf_is_ipv6_pkt(nbuf) {
                qdf_nbuf_data_set_ipv6_tc(qdf_nbuf_data(nbuf), tos);
            }
        }
    }
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_lapb_handle_app_ind(mut nbuf: *mut sk_buff) -> u32 {
    let mut spl_dscp: u8 = 0 as u8;
    let mut def_dscp: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    if (!((((((((*(nbuf)).mark) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))) == ((((11 as i32)) as u32))))) {
        return (0 as u32);
    }
    status = dp_svc_get_app_ind_special_dscp_by_id((((((((*(nbuf)).mark) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8), (((&raw mut (spl_dscp))) as *mut u8));
    if ((status) != ((0 as u32))) {
        return (0 as u32);
    }
    status = dp_svc_get_app_ind_default_dscp_by_id((((((((*(nbuf)).mark) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8), (((&raw mut (def_dscp))) as *mut u8));
    if ((status) != ((0 as u32))) {
        return (0 as u32);
    }
    dp_lapb_update_dscp_if_needed(nbuf, spl_dscp, def_dscp);
    return (0 as u32);
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_lapb_handle_frame(mut soc: *mut dp_soc, mut nbuf: *mut sk_buff, mut coalesce: *mut i32, mut msdu_info: *mut dp_tx_msdu_info_s) {
    let mut latency: u32 = 0 as u32;
    let mut lapb_ctx: *mut wlan_lapb = (((&raw mut (*(soc)).lapb)) as *mut wlan_lapb);
    if (!((((((((*(nbuf)).mark) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))) == ((((11 as i32)) as u32))))) {
        return;
    }
    if ((((((*(nbuf)).mark) & ((((268435456 as i32)) as u32)))) >> (((28 as i32)) as u32))) != 0 {
        dp_lapb_handle_tcl_hp_update(soc, coalesce, msdu_info);
    } else {
        dp_svc_get_buffer_latency_tolerance_by_id((((((((*(nbuf)).mark) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8), (((&raw mut (latency))) as *mut u32));
        dp_lapb_tcl_hp_update_timer(soc, latency);
        (*(coalesce)) = (1 as i32);
    }
    {
        if core::hint::likely(!(lapb_ctx).is_null()) {
            { let __lp = ((&raw mut ((*(lapb_ctx)).stats).pkt_recvd)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_lapb_flow_attach(mut soc: *mut dp_soc) -> u32 {
    let mut lapb_ctx: *mut wlan_lapb = (((&raw mut (*(soc)).lapb)) as *mut wlan_lapb);
    let mut cfg: *mut wlan_cfg_dp_soc_ctxt = (*(soc)).wlan_cfg_ctx;
    if (!(wlan_cfg_is_lapb_enabled(cfg))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: LAPB: ini is disabled\0".as_ptr()) as *const u8), ((b"wlan_dp_lapb_flow_attach\0".as_ptr()) as *const u8));
        (*(lapb_ctx)).is_init = ((0 as i32)) != 0;
        return (((11 as i32)) as u32);
    }
    (*(lapb_ctx)).ring_id = (((((((*(soc)).num_tcl_data_rings) as i32)).wrapping_sub((1 as i32)))) as u8);
    (*(lapb_ctx)).ops = (((&raw mut (dp_lapb_flow_ops))) as *mut wlan_lapb_ops);
    qdf_hrtimer_init((((&raw mut (*(lapb_ctx)).lapb_flow_timer)) as *mut __qdf_hrtimer_data_internal_t), Some(dp_lapb_tcl_hp_update_timer_handler), (((1 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    (*(lapb_ctx)).soc = soc;
    (*(lapb_ctx)).is_init = ((1 as i32)) != 0;
    qdf_mem_set((((((&raw mut (*(lapb_ctx)).stats)) as *mut wlan_lapb_stats)) as *mut core::ffi::c_void), (0 as u32), (((12u64)) as u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: LAPB attach\0".as_ptr()) as *const u8), ((b"wlan_dp_lapb_flow_attach\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_lapb_flow_detach(mut soc: *mut dp_soc) -> u32 {
    let mut lapb_ctx: *mut wlan_lapb = (((&raw mut (*(soc)).lapb)) as *mut wlan_lapb);
    if (!((*(lapb_ctx)).is_init)) {
        return (0 as u32);
    }
    (*(lapb_ctx)).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lapb_ops);
    (*(lapb_ctx)).is_init = ((0 as i32)) != 0;
    qdf_hrtimer_cancel((((&raw mut (*(lapb_ctx)).lapb_flow_timer)) as *mut __qdf_hrtimer_data_internal_t));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: LAPB detach\0".as_ptr()) as *const u8), ((b"wlan_dp_lapb_flow_detach\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_lapb_display_stats(mut soc: *mut dp_soc) -> u32 {
    let mut lapb_ctx: *mut wlan_lapb = (((&raw mut (*(soc)).lapb)) as *mut wlan_lapb);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: LAPB stats\0".as_ptr()) as *const u8), ((b"wlan_dp_lapb_display_stats\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Packet received: %u\0".as_ptr()) as *const u8), ((b"wlan_dp_lapb_display_stats\0".as_ptr()) as *const u8), ((*(lapb_ctx)).stats).pkt_recvd);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Timer expired: %u\0".as_ptr()) as *const u8), ((b"wlan_dp_lapb_display_stats\0".as_ptr()) as *const u8), ((*(lapb_ctx)).stats).timer_expired);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: App ind received: %u\0".as_ptr()) as *const u8), ((b"wlan_dp_lapb_display_stats\0".as_ptr()) as *const u8), ((*(lapb_ctx)).stats).app_spcl_ind_recvd);
    return (0 as u32);
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_lapb_clear_stats(mut soc: *mut dp_soc) {
    let mut lapb_ctx: *mut wlan_lapb = (((&raw mut (*(soc)).lapb)) as *mut wlan_lapb);
    qdf_mem_set((((((&raw mut (*(lapb_ctx)).stats)) as *mut wlan_lapb_stats)) as *mut core::ffi::c_void), (0 as u32), (((12u64)) as u32));
}

