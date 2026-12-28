// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_offload_udp
// Source: qcom/opensource/datarmnet-ext/offload/rmnet_offload_udp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 15
unsafe extern "C" fn rmnet_offload_udp_merge_check(mut flow: *mut rmnet_offload_flow, mut pkt: *mut rmnet_offload_info) -> i32 {
    let mut udp_byte_limit: u64 = 0 as u64;
    let mut gso_len: u16 = 0 as u16;
    if (!(((*(flow)).rof_pkts_held) != 0)) {
        return (2 as i32);
    }
    gso_len = (({ let __kf_elvis = (((*((*(pkt)).roi_frag_desc)).gso_size) as i32); if (__kf_elvis) != 0 { __kf_elvis } else { (((*(pkt)).roi_payload_len) as i32) } }) as u16);
    if ((((gso_len) as i32)) != ((((*(flow)).rof_gso_len) as i32))) {
        rmnet_offload_stats_update((((19 as i32)) as u32));
        return (1 as i32);
    }
    udp_byte_limit = rmnet_offload_knob_get((((1 as i32)) as u32));
    if (((((((((*(pkt)).roi_payload_len) as i32)).wrapping_add((((*(flow)).rof_len) as i32)))) as u64)) >= (udp_byte_limit)) {
        rmnet_offload_stats_update((((20 as i32)) as u32));
        return (1 as i32);
    }
    (*(pkt)).roi_first_pkt = ((0 as i32)) != 0;
    return (2 as i32);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_udp_ingress(mut flow: *mut rmnet_offload_flow, mut pkt: *mut rmnet_offload_info, mut force_flush: bool, mut flush_list: *mut list_head) -> bool {
    let mut rc: i32 = 0 as i32;
    if force_flush {
        rmnet_offload_stats_update((((18 as i32)) as u32));
        rmnet_offload_engine_flush_flow(flow, flush_list);
        rmnet_offload_flush_current_pkt(pkt, flush_list);
        return ((1 as i32)) != 0;
    }
    rc = rmnet_offload_udp_merge_check(flow, pkt);
    if ((rc) == ((2 as i32))) {
        rmnet_offload_engine_add_flow_pkt(flow, pkt);
    } else {
        if ((rc) == ((1 as i32))) {
            rmnet_offload_engine_flush_flow(flow, flush_list);
            rmnet_offload_engine_add_flow_pkt(flow, pkt);
        }
    }
    return ((1 as i32)) != 0;
}

