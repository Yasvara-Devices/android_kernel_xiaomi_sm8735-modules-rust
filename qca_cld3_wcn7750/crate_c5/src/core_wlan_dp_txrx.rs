// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_txrx
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_txrx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_intf_get_pkt_type_bitmap_value(mut link_ctx: *mut core::ffi::c_void) -> u32 {
    let mut dp_link: *mut wlan_dp_link = ((link_ctx) as *mut wlan_dp_link);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP Link is NULL\0".as_ptr()) as *const u8), ((b"wlan_dp_intf_get_pkt_type_bitmap_value\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (0 as u32);
    }
    return (*((*(dp_link)).dp_intf)).pkt_type_bitmap;
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_skip_fisa(mut dp_ctx: *mut wlan_dp_psoc_context, mut value: u32) {
    qdf_atomic_set((((&raw mut ((*(dp_ctx)).skip_fisa_param).skip_fisa)) as *mut atomic_t), (((!((value) != 0))) as i32));
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_event_eapol_log(mut nbuf: *mut sk_buff, mut dir: u32) {
    let mut eapol_key_info: i16 = 0 as i16;
    let mut wlan_diag_event: host_event_wlan_eapol = core::mem::zeroed::<host_event_wlan_eapol>();
    if ((((dir) == ((0 as u32)))) && ((((1 as i32)) != (((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32))))) {
        return;
    } else {
        if (!(qdf_nbuf_is_ipv4_eapol_pkt(nbuf))) {
            return;
        }
    }
    eapol_key_info = (((*(((((*(nbuf)).data).wrapping_offset(((19 as i32)) as isize)) as *mut u16)))) as i16);
    (wlan_diag_event).event_sub_type = (((if ((dir) == ((0 as u32))) { (0 as i32) } else { (1 as i32) })) as u8);
    (wlan_diag_event).eapol_packet_type = (*(((*(nbuf)).data).wrapping_offset(((15 as i32)) as isize)));
    (wlan_diag_event).eapol_key_info = ((eapol_key_info) as u16);
    (wlan_diag_event).eapol_rate = (0 as u16);
    qdf_mem_copy((((((&raw mut (wlan_diag_event).dest_addr)) as *mut u8)) as *mut core::ffi::c_void), ((((*(nbuf)).data).wrapping_offset(((0 as i32)) as isize)) as *const core::ffi::c_void), (((6u64)) as u32));
    qdf_mem_copy((((((&raw mut (wlan_diag_event).src_addr)) as *mut u8)) as *mut core::ffi::c_void), ((((*(nbuf)).data).wrapping_offset(((6 as i32)) as isize)) as *const core::ffi::c_void), (((6u64)) as u32));
    {
        host_diag_event_report_payload((((2701 as i32)) as u16), (((18u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut host_event_wlan_eapol)) as *mut core::ffi::c_void));
    }
}

// source line 117
unsafe extern "C" fn dp_intf_is_tx_allowed(mut nbuf: *mut sk_buff, mut link_id: u8, mut soc: *mut core::ffi::c_void, mut peer_mac: *mut u8, mut peer_info: *mut cdp_peer_output_param) -> i32 {
    let mut peer_state: u32 = 0 as u32;
    cdp_peer_get_info_by_peer_addr(((soc) as *mut cdp_soc_t), peer_mac, link_id, peer_info);
    dp_set_peer_search_idx(nbuf, peer_info);
    peer_state = (*(peer_info)).state;
    if core::hint::likely((((((3 as i32)) as u32)) == (peer_state))) {
        return (1 as i32);
    }
    if (((((((2 as i32)) as u32)) == (peer_state))) && (((((((((((__fswab16(qdf_nbuf_get_protocol(nbuf))) as i32)) as u16)) as i32)) == ((34958 as i32)))) || (((((((((__fswab16(qdf_nbuf_get_protocol(nbuf))) as i32)) as u16)) as i32)) == ((34996 as i32))))))) {
        return (1 as i32);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Invalid peer state for Tx: %d\0".as_ptr()) as *const u8), ((b"dp_intf_is_tx_allowed\0".as_ptr()) as *const u8), peer_state);
    return (0 as i32);
}

// source line 151
unsafe extern "C" fn dp_tx_rx_is_dns_domain_name_match(mut nbuf: *mut sk_buff, mut dp_intf: *mut wlan_dp_intf) -> bool {
    let mut domain_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((*(dp_intf)).track_dns_domain_len) == ((0 as u32))) {
        return ((0 as i32)) != 0;
    }
    if (((((((*(dp_intf)).track_dns_domain_len).wrapping_add((((54 as i32)) as u32)))) as u64)) > (qdf_nbuf_len(nbuf))) {
        return ((0 as i32)) != 0;
    }
    domain_name = qdf_nbuf_get_dns_domain_name(nbuf, (*(dp_intf)).track_dns_domain_len);
    if ((qdf_str_ncmp(((domain_name) as *const u8), (((((&raw mut (*(dp_intf)).dns_payload)) as *mut u8)) as *const u8), (((*(dp_intf)).track_dns_domain_len) as u64))) == ((0 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 179
unsafe extern "C" fn dp_clear_tx_rx_connectivity_stats(mut dp_intf: *mut wlan_dp_intf) {
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Clear txrx connectivity stats\0".as_ptr()) as *const u8));
    qdf_mem_zero((((((&raw mut ((*(dp_intf)).dp_stats).arp_stats)) as *mut dp_arp_stats)) as *mut core::ffi::c_void), (((20u64)) as u32));
    qdf_mem_zero((((((&raw mut ((*(dp_intf)).dp_stats).dns_stats)) as *mut dp_dns_stats)) as *mut core::ffi::c_void), (((16u64)) as u32));
    qdf_mem_zero((((((&raw mut ((*(dp_intf)).dp_stats).tcp_stats)) as *mut dp_tcp_stats)) as *mut core::ffi::c_void), (((28u64)) as u32));
    qdf_mem_zero((((((&raw mut ((*(dp_intf)).dp_stats).icmpv4_stats)) as *mut dp_icmpv4_stats)) as *mut core::ffi::c_void), (((18u64)) as u32));
    (*(dp_intf)).pkt_type_bitmap = (0 as u32);
    (*(dp_intf)).track_arp_ip = (0 as u32);
    qdf_mem_zero((((((&raw mut (*(dp_intf)).dns_payload)) as *mut u8)) as *mut core::ffi::c_void), (*(dp_intf)).track_dns_domain_len);
    (*(dp_intf)).track_dns_domain_len = (0 as u32);
    (*(dp_intf)).track_src_port = (0 as u32);
    (*(dp_intf)).track_dest_port = (0 as u32);
    (*(dp_intf)).track_dest_ipv4 = (0 as u32);
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reset_all_intfs_connectivity_stats(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_reset_all_intfs_connectivity_stats\0".as_ptr()) as *const u8));
    {
        dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)); }
            if !(!(dp_intf).is_null()) { break '__kf_loop_1; }
            dp_clear_tx_rx_connectivity_stats(dp_intf);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock));
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_rx_collect_connectivity_stats_info(mut nbuf: *mut sk_buff, mut context: *mut core::ffi::c_void, mut action: u32, mut pkt_type: *mut u8) {
    let mut pkt_type_bitmap: u32 = 0 as u32;
    let mut dp_link: *mut wlan_dp_link = ((context) as *mut wlan_dp_link);
    let mut dp_intf: *mut wlan_dp_intf = (*(dp_link)).dp_intf;
    pkt_type_bitmap = (*(dp_intf)).pkt_type_bitmap;
    { let __old = pkt_type_bitmap; let __nv = (__old & ((!((*((*(dp_intf)).dp_ctx)).arp_connectivity_map)))); pkt_type_bitmap = __nv; __nv };
    if (!((pkt_type_bitmap) != 0)) {
        return;
    }
    match ((action) as i128) {
        0 | 6 => '__kf_sw_1: {
            if qdf_nbuf_is_icmp_pkt(nbuf) {
                if (((((qdf_nbuf_data_is_icmpv4_req(nbuf)) as i32)) != 0) && ((((*(dp_intf)).track_dest_ipv4) == (qdf_nbuf_get_icmpv4_tgt_ip(nbuf))))) {
                    (*(pkt_type)) = (((4 as i32)) as u8);
                    if ((action) == ((0 as u32))) {
                        { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).icmpv4_stats).tx_icmpv4_req_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ICMPv4 Req packet\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                    } else {
                        { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).icmpv4_stats).tx_host_fw_sent)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    }
                }
            } else {
                if qdf_nbuf_is_ipv4_tcp_pkt(nbuf) {
                    if (((((qdf_nbuf_data_is_tcp_syn(nbuf)) as i32)) != 0) && ((((*(dp_intf)).track_dest_port) == (((qdf_nbuf_data_get_tcp_dst_port(nbuf)) as u32))))) {
                        (*(pkt_type)) = (((6 as i32)) as u8);
                        if ((action) == ((0 as u32))) {
                            { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).tx_tcp_syn_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TCP Syn packet\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                        } else {
                            { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).tx_tcp_syn_host_fw_sent)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        }
                    } else {
                        if ((((((((((((*(dp_intf)).dp_stats).tcp_stats).is_tcp_syn_ack_rcv) as i32)) != 0) || (((((((*(dp_intf)).dp_stats).tcp_stats).is_tcp_ack_sent) as i32)) != 0))) && ((((qdf_nbuf_data_is_tcp_ack(nbuf)) as i32)) != 0))) && ((((*(dp_intf)).track_dest_port) == (((qdf_nbuf_data_get_tcp_dst_port(nbuf)) as u32))))) {
                            (*(pkt_type)) = (((8 as i32)) as u8);
                            if ((((action) == ((0 as u32)))) && (((((((*(dp_intf)).dp_stats).tcp_stats).is_tcp_syn_ack_rcv) as i32)) != 0)) {
                                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).tx_tcp_ack_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                                (((*(dp_intf)).dp_stats).tcp_stats).is_tcp_syn_ack_rcv = ((0 as i32)) != 0;
                                (((*(dp_intf)).dp_stats).tcp_stats).is_tcp_ack_sent = ((1 as i32)) != 0;
                                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TCP Ack packet\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                            } else {
                                if ((((action) == ((((6 as i32)) as u32)))) && (((((((*(dp_intf)).dp_stats).tcp_stats).is_tcp_ack_sent) as i32)) != 0)) {
                                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).tx_tcp_ack_host_fw_sent)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                                    (((*(dp_intf)).dp_stats).tcp_stats).is_tcp_ack_sent = ((0 as i32)) != 0;
                                }
                            }
                        }
                    }
                } else {
                    if qdf_nbuf_is_ipv4_udp_pkt(nbuf) {
                        if (((((qdf_nbuf_data_is_dns_query(nbuf)) as i32)) != 0) && ((((dp_tx_rx_is_dns_domain_name_match(nbuf, dp_intf)) as i32)) != 0)) {
                            (*(pkt_type)) = (((2 as i32)) as u8);
                            if ((action) == ((0 as u32))) {
                                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dns_stats).tx_dns_req_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DNS query packet\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                            } else {
                                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dns_stats).tx_host_fw_sent)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if qdf_nbuf_is_icmp_pkt(nbuf) {
                if (((((qdf_nbuf_data_is_icmpv4_rsp(nbuf)) as i32)) != 0) && ((((*(dp_intf)).track_dest_ipv4) == (qdf_nbuf_get_icmpv4_src_ip(nbuf))))) {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).icmpv4_stats).rx_icmpv4_rsp_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    (*(pkt_type)) = (((4 as i32)) as u8);
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ICMPv4 resp packet\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                }
            } else {
                if qdf_nbuf_is_ipv4_tcp_pkt(nbuf) {
                    if (((((qdf_nbuf_data_is_tcp_syn_ack(nbuf)) as i32)) != 0) && ((((*(dp_intf)).track_dest_port) == (((qdf_nbuf_data_get_tcp_src_port(nbuf)) as u32))))) {
                        { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).rx_tcp_syn_ack_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        (((*(dp_intf)).dp_stats).tcp_stats).is_tcp_syn_ack_rcv = ((1 as i32)) != 0;
                        (*(pkt_type)) = (((7 as i32)) as u8);
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TCP Syn ack packet\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                    }
                } else {
                    if qdf_nbuf_is_ipv4_udp_pkt(nbuf) {
                        if (((((qdf_nbuf_data_is_dns_response(nbuf)) as i32)) != 0) && ((((dp_tx_rx_is_dns_domain_name_match(nbuf, dp_intf)) as i32)) != 0)) {
                            { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dns_stats).rx_dns_rsp_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                            (*(pkt_type)) = (((2 as i32)) as u8);
                            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DNS resp packet\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            match (((((*(pkt_type))) as i32)) as i128) {
                4 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).icmpv4_stats).tx_dropped)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ICMPv4 Req packet dropped\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).tx_tcp_syn_dropped)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TCP syn packet dropped\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).tx_tcp_ack_dropped)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TCP ack packet dropped\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dns_stats).tx_dropped)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DNS query packet dropped\0".as_ptr()) as *const u8), ((b"dp_tx_rx_collect_connectivity_stats_info\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            match (((((*(pkt_type))) as i32)) as i128) {
                4 => '__kf_sw_3: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).icmpv4_stats).rx_delivered)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_3;
                },
                7 => '__kf_sw_3: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).rx_delivered)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_3;
                },
                2 => '__kf_sw_3: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dns_stats).rx_delivered)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            match (((((*(pkt_type))) as i32)) as i128) {
                4 => '__kf_sw_4: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).icmpv4_stats).rx_refused)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_4;
                },
                7 => '__kf_sw_4: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).rx_refused)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_4;
                },
                2 => '__kf_sw_4: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dns_stats).rx_refused)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    break '__kf_sw_4;
                },
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            match (((((*(pkt_type))) as i32)) as i128) {
                4 => '__kf_sw_5: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).icmpv4_stats).tx_ack_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_5;
                },
                6 => '__kf_sw_5: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).tx_tcp_syn_ack_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_5;
                },
                8 => '__kf_sw_5: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tcp_stats).tx_tcp_ack_ack_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_5;
                },
                2 => '__kf_sw_5: {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dns_stats).tx_ack_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    break '__kf_sw_5;
                },
                _ => '__kf_sw_5: {
                    break '__kf_sw_5;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 419
unsafe extern "C" fn dp_get_transmit_mac_addr(mut dp_link: *mut wlan_dp_link, mut nbuf: *mut sk_buff, mut mac_addr_tx_allowed: *mut qdf_mac_addr) {
    let mut dp_intf: *mut wlan_dp_intf = (*(dp_link)).dp_intf;
    let mut is_mc_bc_addr: bool = ((0 as i32)) != 0;
    let mut state: i32 = 0 as i32;
    if (!(!((*(dp_link)).vdev).is_null())) {
        return;
    }
    match (((*(dp_intf)).device_mode) as i128) {
        11 => '__kf_sw_1: {
            state = wlan_nan_get_ndi_state((*(dp_link)).vdev);
            if ((((((((state) == ((1 as i32)))) || (((state) == ((7 as i32)))))) || (((state) == ((6 as i32)))))) || (((state) == ((4 as i32))))) {
                if (((((__anon_rec_a55ed686e158::__bf_get_is_bcast((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != 0) || ((((__anon_rec_a55ed686e158::__bf_get_is_mcast((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != 0)) {
                    is_mc_bc_addr = ((1 as i32)) != 0;
                }
                if is_mc_bc_addr {
                    qdf_copy_macaddr(mac_addr_tx_allowed, (((((&raw mut (*(dp_intf)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                } else {
                    qdf_copy_macaddr(mac_addr_tx_allowed, ((((qdf_nbuf_data(nbuf)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                }
            }
            break '__kf_sw_1;
        },
        0 | 2 => '__kf_sw_1: {
            if wlan_cm_is_vdev_active((*(dp_link)).vdev) {
                qdf_copy_macaddr(mac_addr_tx_allowed, (((((&raw mut ((*(dp_link)).conn_info).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 477
unsafe extern "C" fn dp_fix_broadcast_eapol(mut dp_link: *mut wlan_dp_link, mut nbuf: *mut sk_buff) {
    let mut eth_hdr: *mut qdf_ether_header_t = ((qdf_nbuf_data(nbuf)) as *mut qdf_ether_header_t);
    let mut ap_mac_addr: *mut u8 = (((((((&raw mut (((*(dp_link)).conn_info).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    if core::hint::unlikely(((((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) == ((1 as i32)))) && ((((__anon_rec_a55ed686e158::__bf_get_is_bcast((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) != 0))) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"SA: %pM override DA: %pM with AP mac address %pM\0".as_ptr()) as *const u8), (((((((&raw mut (*(eth_hdr)).ether_shost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (*(eth_hdr)).ether_dhost)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), ap_mac_addr);
        qdf_mem_copy((((((&raw mut (*(eth_hdr)).ether_dhost)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((ap_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
}

// source line 517
unsafe extern "C" fn dp_mark_icmp_req_to_fw(mut dp_ctx: *mut wlan_dp_psoc_context, mut nbuf: *mut sk_buff) {
    let mut curr_time: u64 = 0 as u64;
    let mut time_delta: u64 = 0 as u64;
    let mut time_interval_ms: i32 = ((*(dp_ctx)).dp_cfg).icmp_req_to_fw_mark_interval;
    static mut prev_marked_icmp_time: u64 = 0 as u64;
    if (!((((*(dp_ctx)).dp_cfg).icmp_req_to_fw_mark_interval) != 0)) {
        return;
    }
    if ((((qdf_nbuf_get_icmp_subtype(nbuf)) != ((((15 as i32)) as u32)))) && (((qdf_nbuf_get_icmpv6_subtype(nbuf)) != ((((17 as i32)) as u32))))) {
        return;
    }
    if ((time_interval_ms) == (((1 as i32)).wrapping_neg())) {
        __anon_rec_a55ed686e158::__bf_set_to_fw((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
    }
    if (((((qdf_nbuf_is_ipv4_pkt(nbuf)) as i32)) != 0) && ((((qdf_nbuf_is_ipv4_fragment(nbuf)) as i32)) != 0)) {
        return;
    }
    curr_time = qdf_get_log_timestamp();
    time_delta = ((curr_time).wrapping_sub(prev_marked_icmp_time));
    if ((time_delta) >= (((((((time_interval_ms).wrapping_mul((192 as i32)))).wrapping_mul((100 as i32)))) as u64))) {
        __anon_rec_a55ed686e158::__bf_set_to_fw((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
        prev_marked_icmp_time = curr_time;
    }
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_start_xmit(mut dp_link: *mut wlan_dp_link, mut nbuf: *mut sk_buff) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut stats: *mut dp_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_rx_stats);
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut subtype: u32 = 0 as u32;
    let mut is_arp: bool = false;
    let mut is_eapol: bool = false;
    let mut is_dhcp: bool = false;
    let mut pkt_type: u8 = 0 as u8;
    let mut mac_addr_tx_allowed: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut cpu: i32 = 0 as i32;
    let mut peer_info: cdp_peer_output_param = core::mem::zeroed::<cdp_peer_output_param>();
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    '__lbl_drop_pkt_accounting: {
        '__lbl_drop_pkt: {
            '__lbl_drop_pkt_and_release_nbuf: {
                dp_intf = (*(dp_link)).dp_intf;
                dp_ctx = (*(dp_intf)).dp_ctx;
                soc = __cds_get_context((((71 as i32)) as u32), ((b"dp_start_xmit\0".as_ptr()) as *const u8));
                subtype = (0 as u32);
                is_arp = ((0 as i32)) != 0;
                is_eapol = ((0 as i32)) != 0;
                is_dhcp = ((0 as i32)) != 0;
                mac_addr_tx_allowed = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (0 as u8);
__init.bytes[1] = (0 as u8);
__init.bytes[2] = (0 as u8);
__init.bytes[3] = (0 as u8);
__init.bytes[4] = (0 as u8);
__init.bytes[5] = (0 as u8);
__init };
                cpu = qdf_get_smp_processor_id();
                peer_info = { let mut __init: cdp_peer_output_param = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
                stats = (((&raw mut ((*(dp_intf)).dp_stats).tx_rx_stats)) as *mut dp_tx_rx_stats);
                { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu) as isize))).tx_called)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                (*(stats)).cont_txtimeout_cnt = (0 as u32);
                if core::hint::unlikely(cds_is_driver_transitioning()) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: driver is transitioning, drop pkt\0".as_ptr()) as *const u8), ((b"dp_start_xmit\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    break '__lbl_drop_pkt;
                }
                if core::hint::unlikely((*(dp_ctx)).is_suspend) {
                    { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Device is system suspended, drop pkt\0".as_ptr()) as *const u8), ((b"dp_start_xmit\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                    break '__lbl_drop_pkt;
                }
                __anon_rec_a0a318d712e1::__bf_set_flag_notify_comp((((&raw mut ((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m)) as *mut __anon_rec_a0a318d712e1), (((1 as i32)) as u8));
                pkt_type = __anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158));
                if ((((pkt_type) as i32)) == ((2 as i32))) {
                    if (((((qdf_nbuf_data_is_arp_req(nbuf)) as i32)) != 0) && ((((*(dp_intf)).track_arp_ip) == (qdf_nbuf_get_arp_tgt_ip(nbuf))))) {
                        is_arp = ((1 as i32)) != 0;
                        { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).arp_stats).tx_arp_req_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ARP packet\0".as_ptr()) as *const u8), ((b"dp_start_xmit\0".as_ptr()) as *const u8));
                    }
                } else {
                    if ((((pkt_type) as i32)) == ((1 as i32))) {
                        subtype = qdf_nbuf_get_eapol_subtype(nbuf);
                        if ((subtype) == ((((2 as i32)) as u32))) {
                            { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).eapol_stats).eapol_m2_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                            is_eapol = ((1 as i32)) != 0;
                        } else {
                            if ((subtype) == ((((4 as i32)) as u32))) {
                                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).eapol_stats).eapol_m4_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                                is_eapol = ((1 as i32)) != 0;
                            }
                        }
                    } else {
                        if ((((pkt_type) as i32)) == ((4 as i32))) {
                            subtype = qdf_nbuf_get_dhcp_subtype(nbuf);
                            if ((subtype) == ((((5 as i32)) as u32))) {
                                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dhcp_stats).dhcp_dis_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                                is_dhcp = ((1 as i32)) != 0;
                            } else {
                                if ((subtype) == ((((6 as i32)) as u32))) {
                                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dhcp_stats).dhcp_req_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                                    is_dhcp = ((1 as i32)) != 0;
                                }
                            }
                        } else {
                            if ((((((pkt_type) as i32)) == ((5 as i32)))) || (((((pkt_type) as i32)) == ((6 as i32))))) {
                                dp_mark_icmp_req_to_fw(dp_ctx, nbuf);
                            }
                        }
                    }
                }
                wlan_dp_pkt_add_timestamp(dp_intf, (0 as u32), nbuf);
                if ((*(dp_intf)).pkt_type_bitmap) != 0 {
                    dp_tx_rx_collect_connectivity_stats_info(nbuf, ((dp_link) as *mut core::ffi::c_void), (0 as u32), (((&raw mut (pkt_type))) as *mut u8));
                }
                dp_get_transmit_mac_addr(dp_link, nbuf, (((&raw mut (mac_addr_tx_allowed))) as *mut qdf_mac_addr));
                if qdf_is_macaddr_zero((((((&raw mut (mac_addr_tx_allowed))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: tx not allowed, transmit operation suspended\0".as_ptr()) as *const u8), ((b"dp_start_xmit\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                    break '__lbl_drop_pkt;
                }
                dp_get_tx_resource(dp_link, (((&raw mut (mac_addr_tx_allowed))) as *mut qdf_mac_addr));
                if (!((qdf_nbuf_ipa_owned_get(nbuf)) != 0)) {
                    nbuf = dp_nbuf_orphan(dp_intf, nbuf);
                    if (!(!(nbuf).is_null())) {
                        break '__lbl_drop_pkt_accounting;
                    }
                }
                qdf_net_buf_debug_acquire_skb(nbuf, ((b"components/dp/core/src/wlan_dp_txrx.c\0".as_ptr()) as *const u8), (((666 as i32)) as u32));
                qdf_net_stats_add_tx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), ((qdf_nbuf_len(nbuf)) as u32));
                if (qdf_nbuf_is_tso(nbuf)) != 0 {
                    qdf_net_stats_add_tx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), qdf_nbuf_get_tso_num_seg(nbuf));
                } else {
                    qdf_net_stats_add_tx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), (((1 as i32)) as u32));
                    { let __lp = ((&raw mut (*(dp_ctx)).no_tx_offload_pkt_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                dp_event_eapol_log(nbuf, (0 as u32));
                __anon_rec_a55ed686e158::__bf_set_packet_track((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
                qdf_nbuf_set_state(nbuf, (((11 as i32)) as u8));
                qdf_dp_trace_set_track(nbuf, (0 as u32));
                if (!((dp_intf_is_tx_allowed(nbuf, (*(dp_link)).link_id, soc, (((&raw mut (mac_addr_tx_allowed).bytes)) as *mut u8), (((&raw mut (peer_info))) as *mut cdp_peer_output_param))) != 0)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Tx not allowed for sta:%pM\0".as_ptr()) as *const u8), ((b"dp_start_xmit\0".as_ptr()) as *const u8), (((&raw mut (mac_addr_tx_allowed).bytes)) as *mut u8));
                    break '__lbl_drop_pkt_and_release_nbuf;
                }
                if ((((pkt_type) as i32)) == ((5 as i32))) {
                    wlan_dp_stc_mark_ping_ts(dp_ctx, (peer_info).peer_id);
                }
                if ((dp_nbuf_nontso_linearize(nbuf)) != ((0 as u32))) {
                    { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  nbuf %pK linearize failed. drop the pkt\0".as_ptr()) as *const u8), ((b"dp_start_xmit\0".as_ptr()) as *const u8), nbuf);
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                    break '__lbl_drop_pkt_and_release_nbuf;
                }
                if (!(((((*(dp_intf)).txrx_ops).tx).tx).is_some())) {
                    { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX function not registered by the data path\0".as_ptr()) as *const u8), ((b"dp_start_xmit\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                    break '__lbl_drop_pkt_and_release_nbuf;
                }
                dp_fix_broadcast_eapol(dp_link, nbuf);
                if !((((((*(dp_intf)).txrx_ops).tx).tx).unwrap_unchecked())(((soc) as *mut cdp_soc_t), (*(dp_link)).link_id, nbuf)).is_null() {
                    __qdf_trace_noop_ret((((69 as i32)) as u32), ((b"Failed to send packet from adapter %u\0".as_ptr()) as *const u8), (((*(dp_link)).link_id) as i32));
                    break '__lbl_drop_pkt_and_release_nbuf;
                }
                return (0 as u32);
            } // label: drop_pkt_and_release_nbuf
            qdf_net_buf_debug_release_skb(nbuf);
        } // label: drop_pkt
        if ((*(dp_intf)).pkt_type_bitmap) != 0 {
            dp_tx_rx_collect_connectivity_stats_info(nbuf, ((dp_link) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (pkt_type))) as *mut u8));
        }
        qdf_dp_trace_data_pkt(nbuf, (((255 as i32)) as u8), (((1 as i32)) as u32), (0 as u16), (0 as u32));
        qdf_nbuf_kfree(nbuf);
    } // label: drop_pkt_accounting
    qdf_net_stats_inc_tx_dropped((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
    { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu) as isize))).tx_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if is_arp {
        { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).arp_stats).tx_dropped)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ARP packet dropped\0".as_ptr()) as *const u8), ((b"dp_start_xmit\0".as_ptr()) as *const u8));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
    } else {
        if is_eapol {
            { let __lp = ((((((&raw mut (((*(dp_intf)).dp_stats).eapol_stats).tx_dropped)) as *mut u16)).wrapping_offset((((subtype).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        } else {
            if is_dhcp {
                { let __lp = ((((((&raw mut (((*(dp_intf)).dp_stats).dhcp_stats).tx_dropped)) as *mut u16)).wrapping_offset((((subtype).wrapping_sub((((5 as i32)) as u32)))) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
        }
    }
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_timeout(mut dp_intf: *mut wlan_dp_intf) {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"dp_tx_timeout\0".as_ptr()) as *const u8));
    let mut diff_time: u64 = 0 as u64;
    cdp_dump_flow_pool_info(((soc) as *mut cdp_soc_t));
    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tx_rx_stats).tx_timeout_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tx_rx_stats).cont_txtimeout_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    diff_time = ((qdf_system_ticks()).wrapping_sub((((*(dp_intf)).dp_stats).tx_rx_stats).last_txtimeout));
    if (((((((*(dp_intf)).dp_stats).tx_rx_stats).cont_txtimeout_cnt) > ((((1 as i32)) as u32)))) && (((diff_time) > (((qdf_system_msecs_to_ticks((((5000 as i32)) as u32))).wrapping_mul((((2 as i32)) as u64))))))) {
        (((*(dp_intf)).dp_stats).tx_rx_stats).cont_txtimeout_cnt = (0 as u32);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Reset continuous tx timeout stat\0".as_ptr()) as *const u8), ((b"dp_tx_timeout\0".as_ptr()) as *const u8));
    }
    (((*(dp_intf)).dp_stats).tx_rx_stats).last_txtimeout = qdf_system_ticks();
    if (((((*(dp_intf)).dp_stats).tx_rx_stats).cont_txtimeout_cnt) > ((((4 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data stall due to continuous TX timeouts\0".as_ptr()) as *const u8), ((b"dp_tx_timeout\0".as_ptr()) as *const u8));
        (((*(dp_intf)).dp_stats).tx_rx_stats).cont_txtimeout_cnt = (0 as u32);
        if dp_is_data_stall_event_enabled((((65536 as u64)) as u32)) {
            cdp_post_data_stall_event(((soc) as *mut cdp_soc_t), (((1 as i32)) as u32), (((256 as i32)) as u32), (0 as u32), (((255 as i32)) as u32), (((2 as i32)) as u32));
        }
    }
}

// source line 901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sta_notify_tx_comp_cb(mut nbuf: *mut sk_buff, mut ctx: *mut core::ffi::c_void, mut flag: u16) {
    let mut dp_link: *mut wlan_dp_link = ((ctx) as *mut wlan_dp_link);
    let mut dp_intf: *mut wlan_dp_intf = (*(dp_link)).dp_intf;
    let mut subtype: u32 = 0 as u32;
    let mut dest_mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut status: u32 = 0 as u32;
    if (is_dp_intf_valid(dp_intf)) != 0 {
        return;
    }
    dest_mac_addr = ((qdf_nbuf_data(nbuf)) as *mut qdf_mac_addr);
    match ((((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)) as i128) {
        2 => '__kf_sw_1: {
            if (((((flag) as u64)) & ((32 as u64)))) != 0 {
                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).arp_stats).tx_host_fw_sent)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
            if (((((flag) as u64)) & ((2 as u64)))) != 0 {
                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).arp_stats).tx_ack_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            subtype = qdf_nbuf_get_eapol_subtype(nbuf);
            if (((((!((((((flag) as u64)) & ((2 as u64)))) != 0))) && (((subtype) != ((0 as u32)))))) && (((subtype) <= ((((4 as i32)) as u32))))) {
                { let __lp = ((((((&raw mut (((*(dp_intf)).dp_stats).eapol_stats).tx_noack_cnt)) as *mut u16)).wrapping_offset((((subtype).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            subtype = qdf_nbuf_get_dhcp_subtype(nbuf);
            if (((((!((((((flag) as u64)) & ((2 as u64)))) != 0))) && (((subtype) != ((0 as u32)))))) && (((subtype) <= ((((8 as i32)) as u32))))) {
                { let __lp = ((((((&raw mut (((*(dp_intf)).dp_stats).dhcp_stats).tx_noack_cnt)) as *mut u16)).wrapping_offset((((subtype).wrapping_sub((((5 as i32)) as u32)))) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    status = wlan_objmgr_vdev_try_get_ref((*(dp_link)).vdev, (((16 as i32)) as u32));
    if (((0 as u32)) == (status)) {
        wlan_tdls_update_tx_pkt_cnt((*(dp_link)).vdev, dest_mac_addr);
        wlan_objmgr_vdev_release_ref((*(dp_link)).vdev, (((16 as i32)) as u32));
    }
}

// source line 951
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_rx_packet_cbk(mut context: *mut core::ffi::c_void, mut rxbuf: *mut sk_buff) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut status: u32 = 0 as u32;
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf_next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cpu_index: u32 = 0 as u32;
    let mut stats: *mut dp_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_rx_stats);
    let mut r#type: u32 = 0 as u32;
    if (((!(!(context).is_null()))) || ((!(!(rxbuf).is_null())))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null params being passed\0".as_ptr()) as *const u8), ((b"dp_mon_rx_packet_cbk\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    dp_link = ((context) as *mut wlan_dp_link);
    dp_intf = (*(dp_link)).dp_intf;
    if (!(!(dp_intf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_intf is NULL for dp_link %pK\0".as_ptr()) as *const u8), ((b"dp_mon_rx_packet_cbk\0".as_ptr()) as *const u8), dp_link);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    cpu_index = ((qdf_get_cpu()) as u32);
    stats = (((&raw mut ((*(dp_intf)).dp_stats).tx_rx_stats)) as *mut dp_tx_rx_stats);
    nbuf = rxbuf;
    '__kf_loop_1: while !(nbuf).is_null() {
        nbuf_next = qdf_nbuf_next(nbuf);
        qdf_nbuf_set_dev(nbuf, (*(dp_intf)).dev);
        { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_packets)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        qdf_net_stats_add_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), (((1 as i32)) as u32));
        qdf_net_stats_add_rx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), ((qdf_nbuf_len(nbuf)) as u32));
        qdf_net_buf_debug_release_skb(nbuf);
        skb_reset_mac_header(nbuf);
        if !(qdf_nbuf_next(nbuf)).is_null() {
            status = ((((*((*(dp_intf)).dp_ctx)).dp_ops).dp_nbuf_push_pkt).unwrap_unchecked())(nbuf, (((3 as i32)) as u32));
        } else {
            r#type = (((if (((qdf_in_atomic()) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as u32);
            status = ((((*((*(dp_intf)).dp_ctx)).dp_ops).dp_nbuf_push_pkt).unwrap_unchecked())(nbuf, r#type);
        }
        if (((0 as u32)) == (status)) {
            { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_delivered)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_refused)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        }
        nbuf = nbuf_next;
    }
    return (0 as u32);
}

// source line 1026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_monitor_set_rx_monitor_cb(mut txrx: *mut ol_txrx_ops, mut rx_monitor_cb: Option<unsafe extern "C" fn(*mut ol_osif_vdev_t, *mut sk_buff, *mut core::ffi::c_void)>) {
    ((*(txrx)).rx).mon = rx_monitor_cb;
}

// source line 1032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_monitor_callback(mut context: *mut ol_osif_vdev_t, mut rxbuf: *mut sk_buff, mut rx_status: *mut core::ffi::c_void) {
    dp_mon_rx_packet_cbk(((context) as *mut core::ffi::c_void), rxbuf);
}

// source line 1052
unsafe extern "C" fn dp_is_rx_wake_lock_needed(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff, mut is_arp_req: bool) -> bool {
    if core::hint::unlikely(is_arp_req) {
        if qdf_nbuf_is_arp_local(nbuf, (((&raw mut (*(dp_intf)).ipv4_addr)) as *mut u8)) {
            return ((1 as i32)) != 0;
        }
    } else {
        if core::hint::likely((((!(qdf_nbuf_pkt_type_is_mcast(nbuf)))) && ((!(qdf_nbuf_pkt_type_is_bcast(nbuf)))))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1068
#[inline(always)]
unsafe extern "C" fn wlan_dp_rx_is_ring_latency_sensitive_reo(mut ring_id: u8) -> bool {
    return dp_rx_is_ring_latency_sensitive_reo(ring_id);
}

// source line 1086
unsafe extern "C" fn dp_resolve_rx_ol_mode(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"dp_resolve_rx_ol_mode\0".as_ptr()) as *const u8));
    if (!((((cdp_cfg_get(((soc) as *mut cdp_soc_t), (((6 as i32)) as u32))) ^ (cdp_cfg_get(((soc) as *mut cdp_soc_t), (((7 as i32)) as u32))))) != 0)) {
        (if (((cdp_cfg_get(((soc) as *mut cdp_soc_t), (((6 as i32)) as u32))) != 0) && ((cdp_cfg_get(((soc) as *mut cdp_soc_t), (((7 as i32)) as u32))) != 0)) { { qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Can't enable both LRO and GRO, disabling Rx offload\0".as_ptr()) as *const u8), ((b"dp_resolve_rx_ol_mode\0".as_ptr()) as *const u8)); } } else { { qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: LRO and GRO both are disabled\0".as_ptr()) as *const u8), ((b"dp_resolve_rx_ol_mode\0".as_ptr()) as *const u8)); } });
        (*(dp_ctx)).ol_enable = (0 as u32);
    } else {
        if (cdp_cfg_get(((soc) as *mut cdp_soc_t), (((6 as i32)) as u32))) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Rx offload LRO is enabled\0".as_ptr()) as *const u8), ((b"dp_resolve_rx_ol_mode\0".as_ptr()) as *const u8));
            (*(dp_ctx)).ol_enable = (((1 as i32)) as u32);
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Rx offload: GRO is enabled\0".as_ptr()) as *const u8), ((b"dp_resolve_rx_ol_mode\0".as_ptr()) as *const u8));
            (*(dp_ctx)).ol_enable = (((2 as i32)) as u32);
        }
    }
}

// source line 1123
unsafe extern "C" fn dp_gro_rx_bh_disable(mut dp_intf: *mut wlan_dp_intf, mut napi_to_use: *mut napi_struct, mut nbuf: *mut sk_buff) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    let mut rx_aggregation: u32 = 0 as u32;
    let mut rx_ctx_id: u8 = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
    let mut low_tput_force_flush: u8 = (0 as u8);
    let mut gro_disallowed: i32 = 0 as i32;
    rx_aggregation = ((qdf_atomic_read((((&raw mut ((*(dp_ctx)).dp_agg_param).rx_aggregation)) as *mut atomic_t))) as u32);
    gro_disallowed = qdf_atomic_read((((&raw mut (*(dp_intf)).gro_disallowed)) as *mut atomic_t));
    wlan_dp_stc_check_n_track_rx_flow_features(dp_ctx, nbuf);
    if ((((((dp_get_current_throughput_level(dp_ctx)) == ((((1 as i32)) as u32)))) || ((!((rx_aggregation) != 0))))) || ((gro_disallowed) != 0)) {
        status = ((((*(dp_ctx)).dp_ops).dp_rx_napi_gro_flush).unwrap_unchecked())(napi_to_use, nbuf, (((&raw mut (low_tput_force_flush))) as *mut u8));
        if (!((low_tput_force_flush) != 0)) {
            { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tx_rx_stats).rx_gro_low_tput_flush)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if (!((rx_aggregation) != 0)) {
            (*((((&raw mut ((*(dp_ctx)).dp_agg_param).gro_force_flush)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (((1 as i32)) as u8);
        }
        if (gro_disallowed) != 0 {
            (*((((&raw mut (*(dp_intf)).gro_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (((1 as i32)) as u8);
        }
    } else {
        status = ((((*(dp_ctx)).dp_ops).dp_rx_napi_gro_receive).unwrap_unchecked())(napi_to_use, nbuf);
    }
    return status;
}

// source line 1262
#[inline(always)]
unsafe extern "C" fn dp_lro_rx(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) -> u32 {
    return (((11 as i32)) as u32);
}

// source line 1269
#[inline(always)]
unsafe extern "C" fn dp_is_lro_enabled(mut dp_ctx: *mut wlan_dp_psoc_context) -> i32 {
    return (11 as i32);
}

// source line 1278
#[inline(always)]
unsafe extern "C" fn dp_gro_rx_get_napi_from_id(mut ring_id: u8) -> *mut napi_struct {
    let mut hif: *mut hif_opaque_softc = ((__cds_get_context((((61 as i32)) as u32), ((b"dp_gro_rx_get_napi_from_id\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    let mut grp_id: i32 = wlan_cfg_get_intr_idx_from_rx_ring_id(ring_id);
    if core::hint::unlikely(((grp_id) == (((22 as i32)).wrapping_neg()))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut napi_struct);
    }
    return hif_get_dp_rx_napi(hif, ((grp_id) as u8));
}

// source line 1303
unsafe extern "C" fn dp_gro_rx(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) -> u32 {
    let mut napi_to_use: *mut napi_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut napi_struct);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut ring_id: u8 = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_gro_rx\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if ((((((((*((*(dp_intf)).dp_ctx)).enable_dp_rx_threads) as i32)) != 0) && ((!((*(dp_intf)).runtime_disable_rx_thread))))) && ((!(wlan_dp_rx_is_ring_latency_sensitive_reo(ring_id))))) {
        napi_to_use = dp_rx_get_napi_context(soc, ring_id);
    } else {
        napi_to_use = dp_gro_rx_get_napi_from_id(ring_id);
    }
    if (!(!(napi_to_use).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no napi to use for GRO!\0".as_ptr()) as *const u8), ((b"dp_gro_rx\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return status;
    }
    return dp_gro_rx_bh_disable(dp_intf, napi_to_use, nbuf);
}

// source line 1337
unsafe extern "C" fn dp_gro_rx_legacy(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) -> u32 {
    let mut napi_to_use: *mut napi_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut napi_struct);
    let mut status: u32 = 0 as u32;
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    '__lbl_out: {
        status = (((16 as i32)) as u32);
        dp_ctx = (*(dp_intf)).dp_ctx;
        if (((0 as u32)) != ((*(dp_intf)).device_mode)) {
            return (((11 as i32)) as u32);
        }
        if (((qdf_atomic_read((((&raw mut (*(dp_ctx)).disable_rx_ol_in_low_tput)) as *mut atomic_t))) != 0) || ((qdf_atomic_read((((&raw mut (*(dp_ctx)).disable_rx_ol_in_concurrency)) as *mut atomic_t))) != 0)) {
            return (((11 as i32)) as u32);
        }
        napi_to_use = ((((*(dp_ctx)).dp_ops).dp_gro_rx_legacy_get_napi).unwrap_unchecked())(nbuf, (*(dp_ctx)).enable_rxthread);
        if (!(!(napi_to_use).is_null())) {
            break '__lbl_out;
        }
        status = dp_gro_rx_bh_disable(dp_intf, napi_to_use, nbuf);
    } // label: out
    return status;
    0 as u32
}

// source line 1369
unsafe extern "C" fn dp_register_rx_ol_cb(mut dp_ctx: *mut wlan_dp_psoc_context, mut wifi3_0_target: bool) {
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context is NULL\0".as_ptr()) as *const u8), ((b"dp_register_rx_ol_cb\0".as_ptr()) as *const u8));
        return;
    }
    (*(dp_ctx)).en_tcp_delack_no_lro = ((0 as i32)) != 0;
    if (!((dp_is_lro_enabled(dp_ctx)) != 0)) {
        ((((*(dp_ctx)).dp_ops).dp_register_rx_offld_flush_cb).unwrap_unchecked())((0 as u32));
        (*(dp_ctx)).receive_offload_cb = Some(dp_lro_rx);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: LRO is enabled\0".as_ptr()) as *const u8), ((b"dp_register_rx_ol_cb\0".as_ptr()) as *const u8));
    } else {
        if (((*(dp_ctx)).ol_enable) == ((((2 as i32)) as u32))) {
            qdf_atomic_set((((&raw mut ((*(dp_ctx)).dp_agg_param).rx_aggregation)) as *mut atomic_t), (1 as i32));
            if wifi3_0_target {
                (*(dp_ctx)).receive_offload_cb = Some(dp_gro_rx);
            } else {
                if (*(dp_ctx)).enable_rxthread {
                    ((((*(dp_ctx)).dp_ops).dp_register_rx_offld_flush_cb).unwrap_unchecked())((((1 as i32)) as u32));
                } else {
                    ((((*(dp_ctx)).dp_ops).dp_register_rx_offld_flush_cb).unwrap_unchecked())((((2 as i32)) as u32));
                }
                (*(dp_ctx)).receive_offload_cb = Some(dp_gro_rx_legacy);
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: GRO is enabled\0".as_ptr()) as *const u8), ((b"dp_register_rx_ol_cb\0".as_ptr()) as *const u8));
        } else {
            if (((*(dp_ctx)).dp_cfg).enable_tcp_delack) != 0 {
                (*(dp_ctx)).en_tcp_delack_no_lro = ((1 as i32)) != 0;
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TCP Del ACK is enabled\0".as_ptr()) as *const u8), ((b"dp_register_rx_ol_cb\0".as_ptr()) as *const u8));
            }
        }
    }
}

// source line 1414
unsafe extern "C" fn dp_rx_ol_send_config(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut lro_config: cdp_lro_hash_config = { let mut __init: cdp_lro_hash_config = core::mem::zeroed();
__init.lro_enable = (0 as u32);
__init };
    let mut status: u32 = (0 as u32);
    if (((((((*(dp_ctx)).dp_cfg).gro_enable) as i32)) != 0) || ((((((*(dp_ctx)).dp_cfg).lro_enable) as i32)) != 0)) {
        (lro_config).lro_enable = (((1 as i32)) as u32);
        cdp_lro_hash_config::__bf_set_tcp_flag((((&raw mut (lro_config))) as *mut cdp_lro_hash_config), (((16 as u64)) as u32));
        cdp_lro_hash_config::__bf_set_tcp_flag_mask((((&raw mut (lro_config))) as *mut cdp_lro_hash_config), (((247 as u64)) as u32));
    }
    qdf_get_random_bytes((((((&raw mut (lro_config).toeplitz_hash_ipv4)) as *mut u32)) as *mut core::ffi::c_void), (((20 as u64)) as i32));
    qdf_get_random_bytes((((((&raw mut (lro_config).toeplitz_hash_ipv6)) as *mut u32)) as *mut core::ffi::c_void), (((44 as u64)) as i32));
    status = ((((*(dp_ctx)).sb_ops).dp_lro_config_cmd).unwrap_unchecked())((*(dp_ctx)).psoc, (((&raw mut (lro_config))) as *mut cdp_lro_hash_config));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: LRO Config: lro_enable: 0x%x tcp_flag 0x%x tcp_flag_mask 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_ol_send_config\0".as_ptr()) as *const u8), (lro_config).lro_enable, ((cdp_lro_hash_config::__bf_get_tcp_flag((((&raw mut (lro_config))) as *const cdp_lro_hash_config))) as i32), ((cdp_lro_hash_config::__bf_get_tcp_flag_mask((((&raw mut (lro_config))) as *const cdp_lro_hash_config))) as i32));
    return status;
}

// source line 1449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_ol_init(mut dp_ctx: *mut wlan_dp_psoc_context, mut is_wifi3_0_target: bool) -> u32 {
    let mut status: u32 = (0 as u32);
    dp_resolve_rx_ol_mode(dp_ctx);
    dp_register_rx_ol_cb(dp_ctx, is_wifi3_0_target);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ol init\0".as_ptr()) as *const u8), ((b"dp_rx_ol_init\0".as_ptr()) as *const u8));
    if (!(is_wifi3_0_target)) {
        status = dp_rx_ol_send_config(dp_ctx);
        if (status) != 0 {
            (*(dp_ctx)).ol_enable = (0 as u32);
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send LRO/GRO configuration! %u\0".as_ptr()) as *const u8), ((b"dp_rx_ol_init\0".as_ptr()) as *const u8), status);
            return status;
        }
    }
    return (0 as u32);
}

// source line 1470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_disable_rx_ol_for_low_tput(mut dp_ctx: *mut wlan_dp_psoc_context, mut disable: bool) {
    if disable {
        qdf_atomic_set((((&raw mut (*(dp_ctx)).disable_rx_ol_in_low_tput)) as *mut atomic_t), (1 as i32));
    } else {
        qdf_atomic_set((((&raw mut (*(dp_ctx)).disable_rx_ol_in_low_tput)) as *mut atomic_t), (0 as i32));
    }
}

// source line 1492
#[inline(always)]
unsafe extern "C" fn dp_tsf_timestamp_rx(mut dp_ctx: *mut wlan_dp_psoc_context, mut netbuf: *mut sk_buff) {
    ((((*(dp_ctx)).dp_ops).dp_tsf_timestamp_rx).unwrap_unchecked())(((*(dp_ctx)).dp_ops).callback_ctx, netbuf);
}

// source line 1505
#[inline(always)]
unsafe extern "C" fn dp_rx_gro_flush(mut dp_intf: *mut wlan_dp_intf, mut rx_ctx_id: u8) -> u32 {
    let mut napi: *mut napi_struct = dp_gro_rx_get_napi_from_id(rx_ctx_id);
    if core::hint::unlikely((!(!(napi).is_null()))) {
        return (((16 as i32)) as u32);
    }
    local_bh_disable();
    napi_gro_flush(napi, ((0 as i32)) != 0);
    local_bh_enable();
    return (0 as u32);
}

// source line 1521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_gro_flush_cbk(mut link_ctx: *mut core::ffi::c_void, mut rx_ctx_id: i32) -> u32 {
    let mut dp_link: *mut wlan_dp_link = ((link_ctx) as *mut wlan_dp_link);
    if core::hint::unlikely((((((!(!(dp_link).is_null()))) || ((!(!((*(dp_link)).dp_intf).is_null()))))) || ((!(!((*((*(dp_link)).dp_intf)).dp_ctx).is_null()))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null params being passed\0".as_ptr()) as *const u8), ((b"dp_rx_gro_flush_cbk\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return dp_rx_gro_flush((*(dp_link)).dp_intf, ((rx_ctx_id) as u8));
}

// source line 1535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_thread_gro_flush_ind_cbk(mut link_ctx: *mut core::ffi::c_void, mut rx_ctx_id: i32) -> u32 {
    let mut dp_link: *mut wlan_dp_link = ((link_ctx) as *mut wlan_dp_link);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut gro_flush_code: u32 = (((1 as i32)) as u32);
    if core::hint::unlikely((((((!(!(dp_link).is_null()))) || ((!(!((*(dp_link)).dp_intf).is_null()))))) || ((!(!((*((*(dp_link)).dp_intf)).dp_ctx).is_null()))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null params being passed\0".as_ptr()) as *const u8), ((b"dp_rx_thread_gro_flush_ind_cbk\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    if ((((((*(dp_intf)).runtime_disable_rx_thread) as i32)) != 0) || ((((wlan_dp_rx_is_ring_latency_sensitive_reo(((rx_ctx_id) as u8))) as i32)) != 0)) {
        return dp_rx_gro_flush(dp_intf, ((rx_ctx_id) as u8));
    }
    if dp_is_low_tput_gro_enable((*(dp_intf)).dp_ctx) {
        { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tx_rx_stats).rx_gro_flush_skip)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        gro_flush_code = (((2 as i32)) as u32);
    }
    return dp_rx_gro_flush_ind(((__cds_get_context((((71 as i32)) as u32), ((b"dp_rx_thread_gro_flush_ind_cbk\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), rx_ctx_id, gro_flush_code);
}

// source line 1561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pkt_thread_enqueue_cbk(mut link_ctx: *mut core::ffi::c_void, mut nbuf_list: *mut sk_buff) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut link_id: u8 = 0 as u8;
    let mut ring_id: u8 = 0 as u8;
    let mut head_ptr: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if core::hint::unlikely((((!(!(link_ctx).is_null()))) || ((!(!(nbuf_list).is_null()))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null params being passed\0".as_ptr()) as *const u8), ((b"dp_rx_pkt_thread_enqueue_cbk\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    dp_link = ((link_ctx) as *mut wlan_dp_link);
    if (!(is_dp_link_valid(dp_link))) {
        return (((16 as i32)) as u32);
    }
    ring_id = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf_list)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
    dp_intf = (*(dp_link)).dp_intf;
    if ((((((((*(dp_intf)).runtime_disable_rx_thread) as i32)) != 0) || ((((wlan_dp_rx_is_ring_latency_sensitive_reo(ring_id)) as i32)) != 0))) && (((((*(dp_intf)).txrx_ops).rx).rx_stack).is_some())) {
        return (((((*(dp_intf)).txrx_ops).rx).rx_stack).unwrap_unchecked())(((dp_link) as *mut core::ffi::c_void), nbuf_list);
    }
    link_id = (*(dp_link)).link_id;
    head_ptr = nbuf_list;
    '__kf_loop_1: while !(head_ptr).is_null() {
        qdf_nbuf_cb_update_vdev_id(head_ptr, link_id);
        head_ptr = qdf_nbuf_next(head_ptr);
    }
    return dp_rx_enqueue_pkt(((__cds_get_context((((71 as i32)) as u32), ((b"dp_rx_pkt_thread_enqueue_cbk\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), nbuf_list);
}

// source line 1598
#[inline(always)]
unsafe extern "C" fn wlan_dp_nbuf_push_pkt(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff, mut r#type: u32) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    wlan_dp_stc_check_n_track_rx_flow_features(dp_ctx, nbuf);
    return ((((*(dp_ctx)).dp_ops).dp_nbuf_push_pkt).unwrap_unchecked())(nbuf, r#type);
}

// source line 1635
#[inline(always)]
unsafe extern "C" fn wlan_dp_set_fisa_disallowed_for_intf(mut soc: *mut cdp_soc_t, mut dp_intf: *mut wlan_dp_intf, mut rx_ctx_id: u8, mut val: u8) {
    (*((((&raw mut (*(dp_intf)).fisa_disallowed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = val;
}

// source line 1651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_rx_deliver_to_stack(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    let mut status: i32 = (16 as i32);
    let mut nbuf_receive_offload_ok: bool = ((0 as i32)) != 0;
    let mut push_type: u32 = 0 as u32;
    let mut rx_ctx_id: u8 = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"wlan_dp_rx_deliver_to_stack\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut gro_disallowed: i32 = 0 as i32;
    if (((((__anon_rec_32cab81bb447::__bf_get_tcp_proto((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) != 0) && ((!((__anon_rec_0514e34a0cc9::__bf_get_peer_cached_buf_frm((((&raw mut ((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m)) as *const __anon_rec_0514e34a0cc9))) != 0)))) {
        nbuf_receive_offload_ok = ((1 as i32)) != 0;
    }
    gro_disallowed = qdf_atomic_read((((&raw mut (*(dp_intf)).gro_disallowed)) as *mut atomic_t));
    if ((((gro_disallowed) == ((0 as i32)))) && ((((((*((((&raw mut (*(dp_intf)).gro_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) as i32)) != ((0 as i32))))) {
        if core::hint::likely(!(soc).is_null()) {
            wlan_dp_set_fisa_disallowed_for_intf(soc, dp_intf, rx_ctx_id, (0 as u8));
        }
        (*((((&raw mut (*(dp_intf)).gro_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (0 as u8);
    } else {
        if (((gro_disallowed) != 0) && ((((((*((((&raw mut (*(dp_intf)).gro_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) as i32)) == ((0 as i32))))) {
            if core::hint::likely(!(soc).is_null()) {
                wlan_dp_set_fisa_disallowed_for_intf(soc, dp_intf, rx_ctx_id, (((1 as i32)) as u8));
            }
        }
    }
    if (((((((((nbuf_receive_offload_ok) as i32)) != 0) && (((*(dp_ctx)).receive_offload_cb).is_some()))) && ((!(((*((((&raw mut ((*(dp_ctx)).dp_agg_param).gro_force_flush)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) != 0))))) && ((!(((*((((&raw mut (*(dp_intf)).gro_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) != 0)))) {
        status = (((((*(dp_ctx)).receive_offload_cb).unwrap_unchecked())(dp_intf, nbuf)) as i32);
        if (((0 as i32)) == (status)) {
            { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tx_rx_stats).rx_aggregated)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return ((status) as u32);
        }
        if ((status) == ((47 as i32))) {
            { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tx_rx_stats).rx_gro_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return ((status) as u32);
        }
    }
    if (((qdf_atomic_read((((&raw mut ((*(dp_ctx)).dp_agg_param).rx_aggregation)) as *mut atomic_t))) != 0) && (((((*((((&raw mut ((*(dp_ctx)).dp_agg_param).gro_force_flush)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) as i32)) != 0)) {
        (*((((&raw mut ((*(dp_ctx)).dp_agg_param).gro_force_flush)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (0 as u8);
    }
    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).tx_rx_stats).rx_non_aggregated)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((((qdf_nbuf_get_gso_segs(nbuf)) as i32)) == ((0 as i32))) {
        { let __lp = ((&raw mut (*(dp_ctx)).no_rx_offload_pkt_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if core::hint::likely(((((((((*(dp_ctx)).enable_dp_rx_threads) as i32)) != 0) || (((((*(dp_ctx)).enable_rxthread) as i32)) != 0))) && ((((!((((((preempt_count()) as u64)) & ((65280 as u64)))) != 0))) || ((((!(wlan_dp_rx_is_ring_latency_sensitive_reo(rx_ctx_id)))) && ((!((*(dp_intf)).runtime_disable_rx_thread))))))))) {
        push_type = (((2 as i32)) as u32);
    } else {
        if core::hint::unlikely((__anon_rec_0514e34a0cc9::__bf_get_peer_cached_buf_frm((((&raw mut ((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m)) as *const __anon_rec_0514e34a0cc9))) != 0) {
            push_type = (0 as u32);
        } else {
            push_type = (((1 as i32)) as u32);
        }
    }
    return wlan_dp_nbuf_push_pkt(dp_intf, nbuf, push_type);
}

// source line 1793
#[inline(always)]
unsafe extern "C" fn dp_is_gratuitous_arp_unsolicited_na(mut dp_ctx: *mut wlan_dp_psoc_context, mut nbuf: *mut sk_buff) -> bool {
    if core::hint::unlikely((((*(dp_ctx)).dp_ops).dp_is_gratuitous_arp_unsolicited_na).is_some()) {
        return ((((*(dp_ctx)).dp_ops).dp_is_gratuitous_arp_unsolicited_na).unwrap_unchecked())(nbuf);
    }
    return ((0 as i32)) != 0;
}

// source line 1802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_flush_packet_cbk(mut dp_link_context: *mut core::ffi::c_void, mut link_id: u8) -> u32 {
    let mut dp_link: *mut wlan_dp_link = ((dp_link_context) as *mut wlan_dp_link);
    let mut dp_intf: *mut wlan_dp_intf = (*(dp_link)).dp_intf;
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_rx_flush_packet_cbk\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if core::hint::unlikely((!(!(soc).is_null()))) {
        return (((16 as i32)) as u32);
    }
    dp_ctx = (*(dp_intf)).dp_ctx;
    if core::hint::unlikely((!(!(dp_ctx).is_null()))) {
        return (((16 as i32)) as u32);
    }
    qdf_atomic_inc((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
    if wlan_dp_cfg_is_rx_fisa_enabled((((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg)) {
        wlan_dp_rx_fisa_flush_by_vdev_id(((((soc) as *mut dp_soc)) as *mut core::ffi::c_void), link_id);
    }
    if (*(dp_ctx)).enable_dp_rx_threads {
        dp_txrx_flush_pkts_by_vdev_id(soc, link_id);
    }
    qdf_atomic_dec((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
    return (0 as u32);
}

// source line 1831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_rx_fisa_cbk(mut dp_soc: *mut core::ffi::c_void, mut dp_vdev: *mut core::ffi::c_void, mut nbuf_list: *mut sk_buff) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    return dp_fisa_rx(dp_ctx, ((dp_vdev) as *mut dp_vdev), nbuf_list);
}

// source line 1839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_rx_fisa_flush_by_ctx_id(mut dp_soc: *mut core::ffi::c_void, mut ring_num: i32) -> u32 {
    return dp_rx_fisa_flush_by_ctx_id(((dp_soc) as *mut dp_soc), ring_num);
}

// source line 1844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_rx_fisa_flush_by_vdev_id(mut dp_soc: *mut core::ffi::c_void, mut vdev_id: u8) -> u32 {
    return dp_rx_fisa_flush_by_vdev_id(((dp_soc) as *mut dp_soc), vdev_id);
}

// source line 1850
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_packet_cbk(mut dp_link_context: *mut core::ffi::c_void, mut rxBuf: *mut sk_buff) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cpu_index: u32 = 0 as u32;
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut dest_mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut wake_lock: bool = ((0 as i32)) != 0;
    let mut track_arp: bool = ((0 as i32)) != 0;
    let mut is_arp_req: bool = false;
    let mut subtype: u32 = (0 as u32);
    let mut is_eapol: bool = false;
    let mut send_over_nl: bool = false;
    let mut is_dhcp: bool = false;
    let mut is_ip_mcast: bool = false;
    let mut stats: *mut dp_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_rx_stats);
    let mut status: u32 = 0 as u32;
    let mut pkt_type: u8 = 0 as u8;
    if core::hint::unlikely((((!(!(dp_link_context).is_null()))) || ((!(!(rxBuf).is_null()))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null params being passed\0".as_ptr()) as *const u8), ((b"dp_rx_packet_cbk\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    dp_link = ((dp_link_context) as *mut wlan_dp_link);
    dp_intf = (*(dp_link)).dp_intf;
    dp_ctx = (*(dp_intf)).dp_ctx;
    cpu_index = ((qdf_get_cpu()) as u32);
    stats = (((&raw mut ((*(dp_intf)).dp_stats).tx_rx_stats)) as *mut dp_tx_rx_stats);
    next = rxBuf;
    '__kf_loop_1: while !(next).is_null() {
        nbuf = next;
        next = qdf_nbuf_next(nbuf);
        qdf_nbuf_set_next(nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
        is_arp_req = ((0 as i32)) != 0;
        is_eapol = ((0 as i32)) != 0;
        is_dhcp = ((0 as i32)) != 0;
        is_ip_mcast = ((0 as i32)) != 0;
        send_over_nl = ((0 as i32)) != 0;
        if qdf_nbuf_is_ipv4_arp_pkt(nbuf) {
            if (((((qdf_nbuf_data_is_arp_rsp(nbuf)) as i32)) != 0) && ((((*(dp_intf)).track_arp_ip) == (qdf_nbuf_get_arp_src_ip(nbuf))))) {
                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).arp_stats).rx_arp_rsp_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                __qdf_trace_noop((((69 as i32)) as u32), ((b"ARP packet received\0".as_ptr()) as *const u8));
                track_arp = ((1 as i32)) != 0;
            } else {
                if qdf_nbuf_data_is_arp_req(nbuf) {
                    is_arp_req = ((1 as i32)) != 0;
                }
            }
        } else {
            if qdf_nbuf_is_ipv4_eapol_pkt(nbuf) {
                subtype = qdf_nbuf_get_eapol_subtype(nbuf);
                send_over_nl = ((1 as i32)) != 0;
                dp_rx_pkt_da_check(dp_intf, nbuf);
                if ((subtype) == ((((1 as i32)) as u32))) {
                    { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).eapol_stats).eapol_m1_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                    is_eapol = ((1 as i32)) != 0;
                } else {
                    if ((subtype) == ((((3 as i32)) as u32))) {
                        { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).eapol_stats).eapol_m3_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        is_eapol = ((1 as i32)) != 0;
                    }
                }
            } else {
                if qdf_nbuf_is_ipv4_dhcp_pkt(nbuf) {
                    subtype = qdf_nbuf_get_dhcp_subtype(nbuf);
                    if ((subtype) == ((((7 as i32)) as u32))) {
                        { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dhcp_stats).dhcp_off_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        is_dhcp = ((1 as i32)) != 0;
                    } else {
                        if ((subtype) == ((((8 as i32)) as u32))) {
                            { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).dhcp_stats).dhcp_ack_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                            is_dhcp = ((1 as i32)) != 0;
                        }
                    }
                } else {
                    if (((((qdf_nbuf_data_is_ipv4_mcast_pkt((*(nbuf)).data)) as i32)) != 0) || ((((qdf_nbuf_data_is_ipv6_mcast_pkt((*(nbuf)).data)) as i32)) != 0)) {
                        is_ip_mcast = ((1 as i32)) != 0;
                    }
                }
            }
        }
        if qdf_nbuf_is_icmp_pkt(nbuf) {
            wlan_dp_stc_mark_ping_ts(dp_ctx, (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).peer_id);
        }
        wlan_dp_pkt_add_timestamp(dp_intf, (((3 as i32)) as u32), nbuf);
        if ((*(dp_intf)).pkt_type_bitmap) != 0 {
            dp_tx_rx_collect_connectivity_stats_info(nbuf, ((dp_link) as *mut core::ffi::c_void), (((1 as i32)) as u32), (((&raw mut (pkt_type))) as *mut u8));
        }
        if (((((((*(dp_link)).conn_info).proxy_arp_service) as i32)) != 0) && ((((dp_is_gratuitous_arp_unsolicited_na(dp_ctx, nbuf)) as i32)) != 0)) {
            qdf_atomic_inc((((&raw mut (*(stats)).rx_usolict_arp_n_mcast_drp)) as *mut atomic_t));
            qdf_nbuf_free(nbuf);
            continue '__kf_loop_1;
        }
        dp_event_eapol_log(nbuf, (((1 as i32)) as u32));
        qdf_dp_trace_log_pkt((*(dp_link)).link_id, nbuf, (((1 as i32)) as u32), (((255 as i32)) as u8), (*(dp_intf)).device_mode);
        dest_mac_addr = (((qdf_nbuf_data(nbuf)).wrapping_offset(((0 as i32)) as isize)) as *mut qdf_mac_addr);
        mac_addr = (((qdf_nbuf_data(nbuf)).wrapping_offset(((6 as i32)) as isize)) as *mut qdf_mac_addr);
        status = wlan_objmgr_vdev_try_get_ref((*(dp_link)).vdev, (((16 as i32)) as u32));
        if (((0 as u32)) == (status)) {
            wlan_tdls_update_rx_pkt_cnt((*(dp_link)).vdev, mac_addr, dest_mac_addr);
            wlan_objmgr_vdev_release_ref((*(dp_link)).vdev, (((16 as i32)) as u32));
        }
        if dp_rx_pkt_tracepoints_enabled() {
            qdf_trace_dp_packet(nbuf, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t), (0 as u64), (0 as u8));
        }
        qdf_nbuf_set_dev(nbuf, (*(dp_intf)).dev);
        qdf_nbuf_set_protocol_eth_tye_trans(nbuf);
        { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_packets)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        qdf_net_stats_add_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), (((1 as i32)) as u32));
        qdf_net_stats_add_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), ((qdf_nbuf_get_gso_segs(nbuf)) as u32));
        qdf_net_stats_add_rx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), ((qdf_nbuf_len(nbuf)) as u32));
        dp_nud_incr_gw_rx_pkt_cnt(dp_intf, mac_addr);
        if (((((((*(dp_ctx)).dp_cfg).multicast_replay_filter) as i32)) != 0) && ((((qdf_nbuf_is_mcast_replay(nbuf)) as i32)) != 0)) {
            qdf_atomic_inc((((&raw mut (*(stats)).rx_usolict_arp_n_mcast_drp)) as *mut atomic_t));
            qdf_nbuf_free(nbuf);
            continue '__kf_loop_1;
        }
        if (((((((!(dp_is_current_high_throughput(dp_ctx)))) && ((((*(dp_ctx)).dp_cfg).rx_wakelock_timeout) != 0))) && ((((((*(dp_link)).conn_info).is_authenticated) as i32)) != 0))) && ((!(is_ip_mcast)))) {
            wake_lock = dp_is_rx_wake_lock_needed(dp_intf, nbuf, is_arp_req);
        }
        if wake_lock {
            cds_host_diag_log_work((((&raw mut (*(dp_ctx)).rx_wake_lock)) as *mut qdf_wake_lock), ((*(dp_ctx)).dp_cfg).rx_wakelock_timeout, (((10 as i32)) as u32));
            qdf_wake_lock_timeout_acquire((((&raw mut (*(dp_ctx)).rx_wake_lock)) as *mut qdf_wake_lock), ((*(dp_ctx)).dp_cfg).rx_wakelock_timeout);
        }
        qdf_net_buf_debug_release_skb(nbuf);
        dp_tsf_timestamp_rx(dp_ctx, nbuf);
        if (((((send_over_nl) as i32)) != 0) && ((((*(dp_ctx)).dp_ops).dp_send_rx_pkt_over_nl).is_some())) {
            if ((((*(dp_ctx)).dp_ops).dp_send_rx_pkt_over_nl).unwrap_unchecked())((*(dp_intf)).dev, (((((&raw mut ((*(dp_link)).conn_info).peer_macaddr)) as *mut qdf_mac_addr)) as *mut u8), nbuf, ((0 as i32)) != 0) {
                qdf_status = (0 as u32);
            } else {
                qdf_status = (((4 as i32)) as u32);
            }
            qdf_nbuf_dev_kfree(nbuf);
        } else {
            qdf_status = wlan_dp_rx_deliver_to_stack(dp_intf, nbuf);
        }
        if (((0 as u32)) == (qdf_status)) {
            { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_delivered)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            if track_arp {
                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).arp_stats).rx_delivered)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
            if is_eapol {
                { let __lp = ((((((&raw mut (((*(dp_intf)).dp_stats).eapol_stats).rx_delivered)) as *mut u16)).wrapping_offset((((subtype).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            } else {
                if is_dhcp {
                    { let __lp = ((((((&raw mut (((*(dp_intf)).dp_stats).dhcp_stats).rx_delivered)) as *mut u16)).wrapping_offset((((subtype).wrapping_sub((((5 as i32)) as u32)))) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                }
            }
            if ((*(dp_intf)).pkt_type_bitmap) != 0 {
                dp_tx_rx_collect_connectivity_stats_info(nbuf, ((dp_link) as *mut core::ffi::c_void), (((4 as i32)) as u32), (((&raw mut (pkt_type))) as *mut u8));
            }
        } else {
            { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_refused)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            if track_arp {
                { let __lp = ((&raw mut (((*(dp_intf)).dp_stats).arp_stats).rx_refused)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
            if is_eapol {
                { let __lp = ((((((&raw mut (((*(dp_intf)).dp_stats).eapol_stats).rx_refused)) as *mut u16)).wrapping_offset((((subtype).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            } else {
                if is_dhcp {
                    { let __lp = ((((((&raw mut (((*(dp_intf)).dp_stats).dhcp_stats).rx_refused)) as *mut u16)).wrapping_offset((((subtype).wrapping_sub((((5 as i32)) as u32)))) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                }
            }
            if ((*(dp_intf)).pkt_type_bitmap) != 0 {
                dp_tx_rx_collect_connectivity_stats_info(nbuf, ((dp_link) as *mut core::ffi::c_void), (((5 as i32)) as u32), (((&raw mut (pkt_type))) as *mut u8));
            }
        }
    }
    return (0 as u32);
}

