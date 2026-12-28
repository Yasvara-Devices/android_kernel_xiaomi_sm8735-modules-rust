// ===========================================================================
// LAYER 1: Module Core Logic — os_if_dp_txrx
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/dp/src/os_if_dp_txrx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_dp_classify_pkt(mut skb: *mut sk_buff) {
    let mut eh: *mut ethhdr = (((*(skb)).data) as *mut ethhdr);
    qdf_mem_zero((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut core::ffi::c_void), (((48u64)) as u32));
    if is_broadcast_ether_addr(((((eh) as *mut u8)) as *const u8)) {
        __anon_rec_a55ed686e158::__bf_set_is_bcast((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
    } else {
        if is_multicast_ether_addr(((((eh) as *mut u8)) as *const u8)) {
            __anon_rec_a55ed686e158::__bf_set_is_mcast((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
        }
    }
    if qdf_nbuf_is_ipv4_arp_pkt(skb) {
        __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((2 as i32)) as u8));
    } else {
        if qdf_nbuf_is_ipv4_dhcp_pkt(skb) {
            __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((4 as i32)) as u8));
        } else {
            if qdf_nbuf_is_ipv4_eapol_pkt(skb) {
                __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
            } else {
                if qdf_nbuf_is_ipv4_wapi_pkt(skb) {
                    __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((3 as i32)) as u8));
                } else {
                    if qdf_nbuf_is_icmp_pkt(skb) {
                        __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((5 as i32)) as u8));
                    } else {
                        if qdf_nbuf_is_icmpv6_pkt(skb) {
                            __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((6 as i32)) as u8));
                        }
                    }
                }
            }
        }
    }
}

// source line 92
unsafe extern "C" fn osif_dp_mark_critical_pkt(mut skb: *mut sk_buff) {
    if qdf_nbuf_is_ipv4_eapol_pkt(skb) {
        __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
    } else {
        if qdf_nbuf_is_ipv4_arp_pkt(skb) {
            __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((2 as i32)) as u8));
        } else {
            if qdf_nbuf_is_ipv4_dhcp_pkt(skb) {
                __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((4 as i32)) as u8));
            } else {
                if qdf_nbuf_is_ipv6_dhcp_pkt(skb) {
                    __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((7 as i32)) as u8));
                } else {
                    if qdf_nbuf_is_icmpv6_pkt(skb) {
                        __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((6 as i32)) as u8));
                    }
                }
            }
        }
    }
    __anon_rec_099dc4e4abc5::__bf_set_is_critical((((&raw mut ((((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).flags).bits)) as *mut __anon_rec_099dc4e4abc5), (((1 as i32)) as u8));
}

// source line 139
#[inline(always)]
unsafe extern "C" fn osif_dp_mark_pkt_type_by_priority(mut skb: *mut sk_buff) -> bool {
    return ((0 as i32)) != 0;
}

// source line 151
unsafe extern "C" fn osif_dp_mark_non_critical_pkt(mut skb: *mut sk_buff) {
    if osif_dp_mark_pkt_type_by_priority(skb) {
        return;
    }
    if qdf_nbuf_is_icmp_pkt(skb) {
        __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((5 as i32)) as u8));
    } else {
        if qdf_nbuf_is_ipv4_wapi_pkt(skb) {
            __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((3 as i32)) as u8));
        }
    }
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_dp_mark_pkt_type(mut skb: *mut sk_buff) {
    let mut eh: *mut ethhdr = (((*(skb)).data) as *mut ethhdr);
    qdf_mem_zero((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut core::ffi::c_void), (((48u64)) as u32));
    if is_broadcast_ether_addr(((((eh) as *mut u8)) as *const u8)) {
        __anon_rec_a55ed686e158::__bf_set_is_bcast((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
    } else {
        if is_multicast_ether_addr(((((eh) as *mut u8)) as *const u8)) {
            __anon_rec_a55ed686e158::__bf_set_is_mcast((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
        }
    }
    if (((((*(skb)).queue_mapping) as i32)) == ((16 as i32))) {
        osif_dp_mark_critical_pkt(skb);
    } else {
        osif_dp_mark_non_critical_pkt(skb);
    }
}

// source line 213
#[inline(always)]
unsafe extern "C" fn osif_dp_napi_flush(mut napi: *mut napi_struct) {
    if (((*(napi)).gro).rx_count) != 0 {
        netif_receive_skb_list((((&raw mut ((*(napi)).gro).rx_list)) as *mut list_head));
        qdf_init_list_head((((&raw mut ((*(napi)).gro).rx_list)) as *mut list_head));
        ((*(napi)).gro).rx_count = (0 as u32);
    }
}

// source line 248
#[inline(always)]
unsafe extern "C" fn osif_dp_rx_thread_napi_gro_flush(mut napi: *mut napi_struct, mut flush_code: u32) {
    if ((*(napi)).poll).is_some() {
        if ((flush_code) != ((((2 as i32)) as u32))) {
            napi_gro_flush(napi, ((0 as i32)) != 0);
        }
        osif_dp_napi_flush(napi);
    }
}

// source line 288
unsafe extern "C" fn osif_dp_rx_napi_gro_flush(mut napi_to_use: *mut napi_struct, mut nbuf: *mut sk_buff, mut low_tput_force_flush: *mut u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut gro_ret: u32 = 0 as u32;
    skb_set_hash(nbuf, (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).flow_id, (((3 as i32)) as u32));
    local_bh_disable();
    gro_ret = napi_gro_receive(napi_to_use, nbuf);
    {
        (*(low_tput_force_flush)) = (((1 as i32)) as u8);
        osif_dp_rx_thread_napi_gro_flush(napi_to_use, (((1 as i32)) as u32));
    }
    local_bh_enable();
    return status;
}

// source line 325
unsafe extern "C" fn osif_dp_rx_napi_gro_receive(mut napi_to_use: *mut napi_struct, mut nbuf: *mut sk_buff) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut gro_ret: u32 = 0 as u32;
    skb_set_hash(nbuf, (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).flow_id, (((3 as i32)) as u32));
    local_bh_disable();
    gro_ret = napi_gro_receive(napi_to_use, nbuf);
    local_bh_enable();
    return status;
}

// source line 350
unsafe extern "C" fn osif_dp_rxthread_napi_normal_gro_flush(mut data: *mut core::ffi::c_void) {
    let mut qca_napi: *mut qca_napi_info = ((data) as *mut qca_napi_info);
    local_bh_disable();
    osif_dp_rx_thread_napi_gro_flush((((&raw mut (*(qca_napi)).rx_thread_napi)) as *mut napi_struct), (((1 as i32)) as u32));
    local_bh_enable();
}

// source line 370
unsafe extern "C" fn osif_dp_hif_napi_gro_flush(mut data: *mut core::ffi::c_void) {
    let mut qca_napi: *mut qca_napi_info = ((data) as *mut qca_napi_info);
    local_bh_disable();
    napi_gro_flush((((&raw mut (*(qca_napi)).napi)) as *mut napi_struct), ((0 as i32)) != 0);
    local_bh_enable();
}

// source line 395
unsafe extern "C" fn osif_dp_qdf_lro_flush(mut data: *mut core::ffi::c_void) {
}

// source line 403
unsafe extern "C" fn __osif_check_for_prio_filter_in_clsact_qdisc(mut block: *mut tcf_block, mut prio: u32) -> u32 {
    let mut chain: *mut tcf_chain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcf_chain);
    let mut tp: *mut tcf_proto = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcf_proto);
    let mut tp_next: *mut tcf_proto = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcf_proto);
    let mut ret: u32 = (((2 as i32)) as u32);
    mutex_lock((((&raw mut (*(block)).lock)) as *mut mutex));
    {
        chain = { {
}
((((((((*((((&raw mut (*(block)).chain_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tcf_chain) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut tcf_chain = { {
}
(((((((((*(chain)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tcf_chain) }; chain = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(chain)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(block)).chain_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            mutex_lock((((&raw mut (*(chain)).filter_chain_lock)) as *mut mutex));
            tp = { {
}
(*(chain)).filter_chain };
            '__kf_loop_2: while !(tp).is_null() {
                tp_next = { {
}
(*(tp)).next };
                if (((*(tp)).prio) == (((prio) << (((16 as i32)) as u32)))) {
                    ret = (((1 as i32)) as u32);
                    break '__kf_loop_2;
                }
                tp = tp_next;
            }
            mutex_unlock((((&raw mut (*(chain)).filter_chain_lock)) as *mut mutex));
            if ((ret) == ((((1 as i32)) as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(block)).lock)) as *mut mutex));
    return ret;
}

// source line 466
unsafe extern "C" fn osif_check_for_prio_filter_in_clsact_qdisc(mut qdisc: *mut Qdisc, mut prio: u32) -> u32 {
    let mut cops: *const Qdisc_class_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const Qdisc_class_ops);
    let mut ingress_block: *mut tcf_block = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcf_block);
    cops = (*((*(qdisc)).ops)).cl_ops;
    if core::hint::unlikely((((!(!(cops).is_null()))) || ((!(((*(cops)).tcf_block).is_some()))))) {
        return (((2 as i32)) as u32);
    }
    ingress_block = (((*(cops)).tcf_block).unwrap_unchecked())(qdisc, (((65522 as u32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut netlink_ext_ack));
    if core::hint::unlikely((!(!(ingress_block).is_null()))) {
        return (((2 as i32)) as u32);
    }
    return __osif_check_for_prio_filter_in_clsact_qdisc(ingress_block, prio);
}

// source line 495
unsafe extern "C" fn osif_dp_rx_check_qdisc_configured(mut ndev: *mut net_device, mut prio: u32) -> u32 {
    let mut ingress_q: *mut netdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netdev_queue);
    let mut ingress_qdisc: *mut Qdisc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut Qdisc);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut disable_gro: bool = false;
    let mut status: u32 = 0 as u32;
    '__lbl_reset_wl: {
        '__lbl_reset: {
            dev = ndev;
            disable_gro = ((0 as i32)) != 0;
            if (!(!((*(dev)).ingress_queue).is_null())) {
                break '__lbl_reset_wl;
            }
            if (!((rtnl_trylock()) != 0)) {
                return (((3 as i32)) as u32);
            }
            ingress_q = { {
}
(*(dev)).ingress_queue };
            if core::hint::unlikely((!(!(ingress_q).is_null()))) {
                break '__lbl_reset;
            }
            ingress_qdisc = { {
}
(*(ingress_q)).qdisc };
            if core::hint::unlikely((!(!(ingress_qdisc).is_null()))) {
                break '__lbl_reset;
            }
            if qdf_str_eq((((&raw const (*((*(ingress_qdisc)).ops)).id)) as *const u8), ((b"ingress\0".as_ptr()) as *const u8)) {
                disable_gro = ((1 as i32)) != 0;
            } else {
                if qdf_str_eq((((&raw const (*((*(ingress_qdisc)).ops)).id)) as *const u8), ((b"clsact\0".as_ptr()) as *const u8)) {
                    status = osif_check_for_prio_filter_in_clsact_qdisc(ingress_qdisc, prio);
                    if ((status) == ((((2 as i32)) as u32))) {
                        break '__lbl_reset;
                    }
                    disable_gro = ((1 as i32)) != 0;
                }
            }
            if disable_gro {
                rtnl_unlock();
                return (0 as u32);
            }
        } // label: reset
        rtnl_unlock();
    } // label: reset_wl
    return (((11 as i32)) as u32);
    0 as u32
}

// source line 552
unsafe extern "C" fn osif_dp_register_arp_unsolicited_cbk(mut cb_obj: *mut wlan_dp_psoc_callbacks) {
    (*(cb_obj)).dp_is_gratuitous_arp_unsolicited_na = (Option::<unsafe extern "C" fn(*mut sk_buff) -> bool>::None);
}

// source line 600
unsafe extern "C" fn osif_dp_register_send_rx_pkt_over_nl(mut cb_obj: *mut wlan_dp_psoc_callbacks) {
    (*(cb_obj)).dp_send_rx_pkt_over_nl = (Option::<unsafe extern "C" fn(*mut net_device, *mut u8, *mut sk_buff, bool) -> bool>::None);
}

// source line 608
unsafe extern "C" fn osif_dp_register_rx_offld_flush_cb(mut cb_type: u32) {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"osif_dp_register_rx_offld_flush_cb\0".as_ptr()) as *const u8));
    if ((cb_type) == ((0 as u32))) {
        cdp_register_rx_offld_flush_cb(((soc) as *mut cdp_soc_t), Some(osif_dp_qdf_lro_flush));
    } else {
        if ((cb_type) == ((((1 as i32)) as u32))) {
            cdp_register_rx_offld_flush_cb(((soc) as *mut cdp_soc_t), Some(osif_dp_rxthread_napi_normal_gro_flush));
        } else {
            if ((cb_type) == ((((2 as i32)) as u32))) {
                cdp_register_rx_offld_flush_cb(((soc) as *mut cdp_soc_t), Some(osif_dp_hif_napi_gro_flush));
            }
        }
    }
}

// source line 628
unsafe extern "C" fn osif_dp_rx_pkt_to_nw(mut nbuf: *mut sk_buff, mut r#type: u32) -> u32 {
    let mut netif_status: i32 = 0 as i32;
    if ((r#type) == ((((2 as i32)) as u32))) {
        local_bh_disable();
        netif_status = netif_receive_skb(nbuf);
        local_bh_enable();
    } else {
        if ((r#type) == ((0 as u32))) {
            netif_status = netif_rx(nbuf);
        } else {
            if ((r#type) == ((((1 as i32)) as u32))) {
                netif_status = netif_receive_skb(nbuf);
            } else {
                netif_status = netif_rx(nbuf);
            }
        }
    }
    if core::hint::likely(((netif_status) == ((0 as i32)))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_dp_register_txrx_callbacks(mut cb_obj: *mut wlan_dp_psoc_callbacks) {
    (*(cb_obj)).dp_nbuf_push_pkt = Some(osif_dp_rx_pkt_to_nw);
    (*(cb_obj)).dp_rx_napi_gro_flush = Some(osif_dp_rx_napi_gro_flush);
    (*(cb_obj)).dp_rx_napi_gro_receive = Some(osif_dp_rx_napi_gro_receive);
    (*(cb_obj)).dp_rx_thread_napi_gro_flush = Some(osif_dp_rx_thread_napi_gro_flush);
    (*(cb_obj)).dp_lro_rx_cb = Some(osif_dp_lro_rx);
    (*(cb_obj)).dp_register_rx_offld_flush_cb = Some(osif_dp_register_rx_offld_flush_cb);
    (*(cb_obj)).dp_rx_check_qdisc_configured = Some(osif_dp_rx_check_qdisc_configured);
    osif_dp_register_arp_unsolicited_cbk(cb_obj);
    osif_dp_register_send_rx_pkt_over_nl(cb_obj);
}

