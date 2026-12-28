// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_offload_tcp
// Source: qcom/opensource/datarmnet-ext/offload/rmnet_offload_tcp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 22
unsafe extern "C" fn rmnet_offload_tcp_flag_flush(mut pkt: *mut rmnet_offload_info) -> bool {
    let mut tp: *mut rmnet_offload_tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_tcphdr);
    let mut __tp: rmnet_offload_tcphdr = core::mem::zeroed::<rmnet_offload_tcphdr>();
    let mut flush_mask: u32 = 0 as u32;
    let mut flags: u8 = 0 as u8;
    tp = ((rmnet_frag_header_ptr((*(pkt)).roi_frag_desc, ((((*(pkt)).roi_hdrs).roh_ip_len) as u32), (((20u64)) as u32), (((((&raw mut (__tp))) as *mut rmnet_offload_tcphdr)) as *mut core::ffi::c_void))) as *mut rmnet_offload_tcphdr);
    if (!(!(tp).is_null())) {
        return ((1 as i32)) != 0;
    }
    flush_mask = (((175 as i32)) as u32);
    flags = (*(tp)).rotcp_flags;
    if (rmnet_frag_descriptor::__bf_get_tcp_flags_set((((*(pkt)).roi_frag_desc) as *const rmnet_frag_descriptor))) != 0 {
        flags = ((((((__fswab16((*((*(pkt)).roi_frag_desc)).tcp_flags)) as i32)) as u16)) as u8);
    }
    if (((((!(((*(pkt)).roi_payload_len) != 0))) && ((((((flags) as i32)) & ((16 as i32)))) != 0))) || ((((((flags) as u32)) & (flush_mask))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 55
unsafe extern "C" fn rmnet_offload_tcp_option_mismatch(mut flow: *mut rmnet_offload_flow, mut pkt: *mut rmnet_offload_info) -> bool {
    let mut flow_hdr: *mut rmnet_offload_tcp_opts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_tcp_opts);
    let mut __flow_hdr: rmnet_offload_tcp_opts = core::mem::zeroed::<rmnet_offload_tcp_opts>();
    let mut pkt_hdr: *mut rmnet_offload_tcp_opts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_tcp_opts);
    let mut __pkt_hdr: rmnet_offload_tcp_opts = core::mem::zeroed::<rmnet_offload_tcp_opts>();
    let mut flow_desc: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut opt_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    flow_desc = { {
}
((((((((*((((&raw mut (*(flow)).rof_pkts)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) };
    flow_hdr = ((rmnet_frag_header_ptr(flow_desc, ((((*(flow)).rof_hdrs).roh_ip_len) as u32), ((((*(flow)).rof_hdrs).roh_trans_len) as u32), (((((&raw mut (__flow_hdr))) as *mut rmnet_offload_tcp_opts)) as *mut core::ffi::c_void))) as *mut rmnet_offload_tcp_opts);
    if (!(!(flow_hdr).is_null())) {
        return ((1 as i32)) != 0;
    }
    pkt_hdr = ((rmnet_frag_header_ptr((*(pkt)).roi_frag_desc, ((((*(pkt)).roi_hdrs).roh_ip_len) as u32), ((((*(pkt)).roi_hdrs).roh_trans_len) as u32), (((((&raw mut (__pkt_hdr))) as *mut rmnet_offload_tcp_opts)) as *mut core::ffi::c_void))) as *mut rmnet_offload_tcp_opts);
    if (!(!(pkt_hdr).is_null())) {
        return ((1 as i32)) != 0;
    }
    opt_len = ((((((rmnet_offload_tcphdr::__bf_get_rotcp_doff((((&raw mut (*(flow_hdr)).rotopt_tcp)) as *const rmnet_offload_tcphdr))) as i32)).wrapping_mul((4 as i32)))) as u32);
    if ((((((((rmnet_offload_tcphdr::__bf_get_rotcp_doff((((&raw mut (*(pkt_hdr)).rotopt_tcp)) as *const rmnet_offload_tcphdr))) as i32)).wrapping_mul((4 as i32)))) as u32)) != (opt_len)) {
        return ((1 as i32)) != 0;
    }
    {
        i = (((20u64)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((4 as i32)) as u32)); i = __nv; __nv }; }
            if !(((i) < (opt_len))) { break '__kf_loop_1; }
            if ((((*(((((((&raw mut (*(flow_hdr)).rotopt_buf)) as *mut u8)).wrapping_offset((i) as isize)) as *mut u32)))) ^ ((*(((((((&raw mut (*(pkt_hdr)).rotopt_buf)) as *mut u8)).wrapping_offset((i) as isize)) as *mut u32)))))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 98
unsafe extern "C" fn rmnet_offload_tcp_merge_check(mut flow: *mut rmnet_offload_flow, mut pkt: *mut rmnet_offload_info) -> i32 {
    let mut tcp_byte_limit: u64 = 0 as u64;
    let mut gso_len: u32 = 0 as u32;
    if rmnet_offload_tcp_flag_flush(pkt) {
        rmnet_offload_stats_update((((13 as i32)) as u32));
        return (0 as i32);
    }
    if (!(((*(flow)).rof_pkts_held) != 0)) {
        return (2 as i32);
    }
    if rmnet_offload_tcp_option_mismatch(flow, pkt) {
        rmnet_offload_stats_update((((14 as i32)) as u32));
        return (1 as i32);
    }
    if (((((*(pkt)).roi_hdrs).roh_tcp_seq) ^ (((*(flow)).rof_hdrs).roh_tcp_seq))) != 0 {
        rmnet_offload_stats_update((((15 as i32)) as u32));
        return (0 as i32);
    }
    gso_len = (({ let __kf_elvis = (((*((*(pkt)).roi_frag_desc)).gso_size) as i32); if (__kf_elvis) != 0 { __kf_elvis } else { (((*(pkt)).roi_payload_len) as i32) } }) as u32);
    if ((gso_len) != ((((*(flow)).rof_gso_len) as u32))) {
        rmnet_offload_stats_update((((16 as i32)) as u32));
        return (1 as i32);
    }
    tcp_byte_limit = rmnet_offload_knob_get((0 as u32));
    if (((((((((*(pkt)).roi_payload_len) as i32)).wrapping_add((((*(flow)).rof_len) as i32)))) as u64)) >= (tcp_byte_limit)) {
        rmnet_offload_stats_update((((17 as i32)) as u32));
        return (1 as i32);
    }
    (*(pkt)).roi_first_pkt = ((0 as i32)) != 0;
    return (2 as i32);
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_tcp_ingress(mut flow: *mut rmnet_offload_flow, mut pkt: *mut rmnet_offload_info, mut force_flush: bool, mut flush_list: *mut list_head) -> bool {
    let mut rc: i32 = 0 as i32;
    if force_flush {
        rmnet_offload_stats_update((((12 as i32)) as u32));
        rmnet_offload_engine_flush_flow(flow, flush_list);
        rmnet_offload_flush_current_pkt(pkt, flush_list);
        return ((1 as i32)) != 0;
    }
    rc = rmnet_offload_tcp_merge_check(flow, pkt);
    if ((rc) == ((2 as i32))) {
        rmnet_offload_engine_add_flow_pkt(flow, pkt);
    } else {
        if ((rc) == ((1 as i32))) {
            rmnet_offload_engine_flush_flow(flow, flush_list);
            rmnet_offload_engine_add_flow_pkt(flow, pkt);
        } else {
            rmnet_offload_engine_flush_flow(flow, flush_list);
            rmnet_offload_flush_current_pkt(pkt, flush_list);
        }
    }
    return ((1 as i32)) != 0;
}

