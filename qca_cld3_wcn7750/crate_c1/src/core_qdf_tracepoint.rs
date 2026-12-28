// ===========================================================================
// LAYER 1: Module Core Logic — qdf_tracepoint
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_tracepoint.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
unsafe extern "C" fn qdf_trace_dp_tx_ip_packet(mut nbuf: *mut sk_buff, mut trans_hdr: *mut u8, mut ip_proto: u8, mut ip_id: u16, mut tso_desc: *mut qdf_tso_seg_elem_t, mut latency: u64, mut status: u8) {
    if ((((((ip_proto) as i32)) == ((6 as i32)))) && ((((__qdf_trace_dp_tx_comp_tcp_pkt_enabled()) as i32)) != 0)) {
        let mut tcph: *mut qdf_net_tcphdr_t = ((trans_hdr) as *mut qdf_net_tcphdr_t);
        let mut tcp_seq: u32 = 0 as u32;
        if !(tso_desc).is_null() {
            tcp_seq = (((*(tso_desc)).seg).tso_flags).tcp_seq_num;
        } else {
            tcp_seq = __fswab32((*(tcph)).seq);
        }
        __qdf_trace_dp_tx_comp_tcp_pkt(nbuf, tcp_seq, __fswab32((*(tcph)).ack_seq), ((((__fswab16((*(tcph)).source)) as i32)) as u16), ((((__fswab16((*(tcph)).dest)) as i32)) as u16), latency, status);
    } else {
        if ((((((ip_proto) as i32)) == ((17 as i32)))) && ((((__qdf_trace_dp_tx_comp_udp_pkt_enabled()) as i32)) != 0)) {
            let mut udph: *mut qdf_net_udphdr_t = ((trans_hdr) as *mut qdf_net_udphdr_t);
            __qdf_trace_dp_tx_comp_udp_pkt(nbuf, ((((__fswab16(ip_id)) as i32)) as u16), ((((__fswab16((*(udph)).src_port)) as i32)) as u16), ((((__fswab16((*(udph)).dst_port)) as i32)) as u16), latency, status);
        } else {
            if __qdf_trace_dp_tx_comp_generic_ip_pkt_enabled() {
                __qdf_trace_dp_tx_comp_generic_ip_pkt(nbuf, ip_proto, ip_id, (((((((((*(((trans_hdr) as *mut u32)))) << (((24 as i32)) as u32))) & ((4278190080 as u32)))) | ((((((*(((trans_hdr) as *mut u32)))) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))))) | ((((((((*(((trans_hdr) as *mut u32)))) << (((8 as i32)) as u32))) & ((((16711680 as i32)) as u32)))) | ((((((*(((trans_hdr) as *mut u32)))) >> (((8 as i32)) as u32))) & ((((65280 as i32)) as u32))))))), latency);
            }
        }
    }
}

// source line 60
unsafe extern "C" fn qdf_trace_dp_rx_ip_packet(mut nbuf: *mut sk_buff, mut trans_hdr: *mut u8, mut ip_proto: u8, mut ip_id: u16, mut latency: u64) {
    if ((((((ip_proto) as i32)) == ((6 as i32)))) && ((((__qdf_trace_dp_rx_tcp_pkt_enabled()) as i32)) != 0)) {
        let mut tcph: *mut qdf_net_tcphdr_t = ((trans_hdr) as *mut qdf_net_tcphdr_t);
        __qdf_trace_dp_rx_tcp_pkt(nbuf, __fswab32((*(tcph)).seq), __fswab32((*(tcph)).ack_seq), ((((__fswab16((*(tcph)).source)) as i32)) as u16), ((((__fswab16((*(tcph)).dest)) as i32)) as u16), latency, (0 as u8));
    } else {
        if ((((((ip_proto) as i32)) == ((17 as i32)))) && ((((__qdf_trace_dp_rx_udp_pkt_enabled()) as i32)) != 0)) {
            let mut udph: *mut qdf_net_udphdr_t = ((trans_hdr) as *mut qdf_net_udphdr_t);
            __qdf_trace_dp_rx_udp_pkt(nbuf, ((((__fswab16(ip_id)) as i32)) as u16), ((((__fswab16((*(udph)).src_port)) as i32)) as u16), ((((__fswab16((*(udph)).dst_port)) as i32)) as u16), latency, (0 as u8));
        } else {
            if __qdf_trace_dp_rx_generic_ip_pkt_enabled() {
                __qdf_trace_dp_rx_generic_ip_pkt(nbuf, ip_proto, ip_id, (((((((((*(((trans_hdr) as *mut u32)))) << (((24 as i32)) as u32))) & ((4278190080 as u32)))) | ((((((*(((trans_hdr) as *mut u32)))) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))))) | ((((((((*(((trans_hdr) as *mut u32)))) << (((8 as i32)) as u32))) & ((((16711680 as i32)) as u32)))) | ((((((*(((trans_hdr) as *mut u32)))) >> (((8 as i32)) as u32))) & ((((65280 as i32)) as u32))))))), latency);
            }
        }
    }
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_trace_dp_packet(mut nbuf: *mut sk_buff, mut dir: u32, mut tso_desc: *mut qdf_tso_seg_elem_t, mut enq_time: u64, mut status: u8) {
    let mut data: *mut u8 = qdf_nbuf_data(nbuf);
    let mut latency: u64 = 0 as u64;
    let mut ether_type: u16 = 0 as u16;
    let mut ip_offset: u8 = (((14 as i32)) as u8);
    if ((dir) == ((0 as u32))) {
        latency = ((((qdf_ktime_to_us(qdf_ktime_real_get())) as u64)).wrapping_sub(enq_time));
    } else {
        latency = qdf_nbuf_get_timedelta_us(nbuf);
    }
    ether_type = (((((((((((*((((data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | ((((((((*((((data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)))) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))) as u16);
    if core::hint::unlikely(((((ether_type) as i32)) == ((33024 as i32)))) {
        ether_type = (((((((((((*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | ((((((((*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)))) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))) as u16);
        ip_offset = (((18 as i32)) as u8);
    } else {
        if core::hint::unlikely(((((ether_type) as i32)) == ((34984 as i32)))) {
            ether_type = (((((((((((*((((data).wrapping_offset(((20 as i32)) as isize)) as *mut u16)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | ((((((((*((((data).wrapping_offset(((20 as i32)) as isize)) as *mut u16)))) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))) as u16);
            ip_offset = (((22 as i32)) as u8);
        }
    }
    match ((((ether_type) as i32)) as i128) {
        2048 | 34525 => '__kf_sw_1: {
            {
                let mut net_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                let mut trans_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                let mut ip_proto: u8 = 0 as u8;
                let mut ip_id: u16 = (0 as u16);
                net_hdr = (data).wrapping_offset((((ip_offset) as i32)) as isize);
                if ((((ether_type) as i32)) == ((2048 as i32))) {
                    ip_proto = (*(((net_hdr) as *mut qdf_net_iphdr_t))).ip_proto;
                    ip_id = (*(((net_hdr) as *mut qdf_net_iphdr_t))).ip_id;
                    trans_hdr = (net_hdr).wrapping_offset(((20 as i32)) as isize);
                } else {
                    ip_proto = (*(((net_hdr) as *mut qdf_net_ipv6hdr_t))).ipv6_nexthdr;
                    trans_hdr = (net_hdr).wrapping_offset(((40 as i32)) as isize);
                }
                if ((dir) == ((0 as u32))) {
                    qdf_trace_dp_tx_ip_packet(nbuf, trans_hdr, ip_proto, ip_id, tso_desc, latency, status);
                } else {
                    qdf_trace_dp_rx_ip_packet(nbuf, trans_hdr, ip_proto, ip_id, latency);
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            if ((((dir) == ((0 as u32)))) && ((((__qdf_trace_dp_tx_comp_pkt_enabled()) as i32)) != 0)) {
                __qdf_trace_dp_tx_comp_pkt(nbuf, ether_type, latency);
            } else {
                if __qdf_trace_dp_rx_pkt_enabled() {
                    __qdf_trace_dp_rx_pkt(nbuf, ether_type, latency);
                }
            }
            break '__kf_sw_1;
        },
    }
}

