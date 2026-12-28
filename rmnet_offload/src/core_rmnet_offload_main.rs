// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_offload_main
// Source: qcom/opensource/datarmnet-ext/offload/rmnet_offload_main.c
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
    pub static mut verinfo: [*mut u8; 7] = unsafe { { let mut __init: [*mut u8; 7] = core::mem::zeroed();
__init[0] = ((b"7972254c\0".as_ptr()) as *mut u8);
__init[1] = ((b"36f0d8b1\0".as_ptr()) as *mut u8);
__init[2] = ((b"58aa9bee\0".as_ptr()) as *mut u8);
__init[3] = ((b"c8acaf85\0".as_ptr()) as *mut u8);
__init[4] = ((b"e218f451\0".as_ptr()) as *mut u8);
__init[5] = ((b"2a44f6be\0".as_ptr()) as *mut u8);
__init[6] = ((b"7415921c\0".as_ptr()) as *mut u8);
__init } };
    pub static __param_arr_verinfo: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((7 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_charp))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (verinfo))) as *mut *mut u8)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_verinfo: [u8; 8] = [118u8, 101u8, 114u8, 105u8, 110u8, 102u8, 111u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_verinfo: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_verinfo))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_verinfo))) as *const kparam_array);
__init } };
    pub static mut rmnet_offload_main_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static rmnet_offload_main_hook: rmnet_module_hook_register_info = unsafe { { let mut __init: rmnet_module_hook_register_info = core::mem::zeroed();
__init.hooknum = (0 as i32);
__init.func = ((rmnet_offload_ingress as *const ()) as *mut core::ffi::c_void);
__init } };
}
use __globals::verinfo;
use __globals::__param_arr_verinfo;
use __globals::__param_str_verinfo;
use __globals::__param_verinfo;
use __globals::rmnet_offload_main_lock;
use __globals::rmnet_offload_main_hook;

// source line 40
unsafe extern "C" fn rmnet_offload_compute_flow_hash(mut pkt_info: *mut rmnet_offload_info) -> u32 {
    let mut pkt_hdr: *mut rmnet_offload_header_info = (((&raw mut (*(pkt_info)).roi_hdrs)) as *mut rmnet_offload_header_info);
    let mut pkt_five_tuple: [u32; 11] = core::mem::zeroed::<[u32; 11]>();
    let mut flow_hash_key_len: u32 = 0 as u32;
    let mut sport: u16 = (0 as u16);
    let mut dport: u16 = (0 as u16);
    if (((((((*(pkt_hdr)).roh_trans_proto) as i32)) == ((17 as i32)))) || ((((((*(pkt_hdr)).roh_trans_proto) as i32)) == ((6 as i32))))) {
        sport = (*(pkt_hdr)).roh_sport;
        dport = (*(pkt_hdr)).roh_dport;
    }
    if (((((*(pkt_hdr)).roh_ip_proto) as i32)) == ((4 as i32))) {
        (*((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(pkt_hdr)).roh_daddr4;
        (*((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(pkt_hdr)).roh_saddr4;
        (*((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((*(pkt_hdr)).roh_trans_proto) as u32);
        (*((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((dport) as u32);
        (*((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = ((sport) as u32);
        flow_hash_key_len = (((5 as i32)) as u32);
    } else {
        memcpy((((((((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((rmnet_offload_header_info::__fld_ptr_roh_daddr6(((pkt_hdr) as *mut rmnet_offload_header_info))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (16u64));
        memcpy((((((((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((rmnet_offload_header_info::__fld_ptr_roh_saddr6(((pkt_hdr) as *mut rmnet_offload_header_info))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (16u64));
        (*((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = (((*(pkt_hdr)).roh_trans_proto) as u32);
        (*((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)) = ((dport) as u32);
        (*((((&raw mut (pkt_five_tuple))) as *mut u32)).wrapping_offset(((10 as i32)) as isize)) = ((sport) as u32);
        flow_hash_key_len = (((11 as i32)) as u32);
    }
    return jhash2((((((&raw mut (pkt_five_tuple))) as *mut u32)) as *const u32), flow_hash_key_len, (0 as u32));
}

// source line 74
unsafe extern "C" fn rmnet_offload_update_pkt_size_stats(mut pkt_len: u32) {
    let mut size_stat: u32 = 0 as u32;
    if ((pkt_len) > ((((50000 as i32)) as u32))) {
        size_stat = (((27 as i32)) as u32);
    } else {
        if ((pkt_len) > ((((30000 as i32)) as u32))) {
            size_stat = (((26 as i32)) as u32);
        } else {
            if ((pkt_len) > ((((23000 as i32)) as u32))) {
                size_stat = (((25 as i32)) as u32);
            } else {
                if ((pkt_len) > ((((14500 as i32)) as u32))) {
                    size_stat = (((24 as i32)) as u32);
                } else {
                    if ((pkt_len) > ((((7000 as i32)) as u32))) {
                        size_stat = (((23 as i32)) as u32);
                    } else {
                        if ((pkt_len) > ((((1400 as i32)) as u32))) {
                            size_stat = (((22 as i32)) as u32);
                        } else {
                            size_stat = (((21 as i32)) as u32);
                        }
                    }
                }
            }
        }
    }
    rmnet_offload_stats_update(size_stat);
}

// source line 96
unsafe extern "C" fn rmnet_offload_dissect_pkt(mut frag_desc: *mut rmnet_frag_descriptor, mut pkt_info: *mut rmnet_offload_info) -> bool {
    let mut pkt_hdr: *mut rmnet_offload_header_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_header_info);
    let mut payload: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pkt_len: u16 = 0 as u16;
    let mut ip_pkt_len: u16 = 0 as u16;
    let mut up: *mut rmnet_offload_udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_udphdr);
    let mut __up: rmnet_offload_udphdr = core::mem::zeroed::<rmnet_offload_udphdr>();
    let mut tp: *mut rmnet_offload_tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_tcphdr);
    let mut __tp: rmnet_offload_tcphdr = core::mem::zeroed::<rmnet_offload_tcphdr>();
    let mut iph: *mut rmnet_offload_iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_iphdr);
    let mut __iph: rmnet_offload_iphdr = core::mem::zeroed::<rmnet_offload_iphdr>();
    let mut ip6h: *mut rmnet_offload_ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_ipv6hdr);
    let mut __ip6h: rmnet_offload_ipv6hdr = core::mem::zeroed::<rmnet_offload_ipv6hdr>();
    let mut dummy_len: i32 = 0 as i32;
    let mut roi_frag_off: u16 = 0 as u16;
    let mut roi_frag: bool = false;
    let mut roi_proto: u8 = 0 as u8;
    let mut seq_no: u32 = 0 as u32;
    let mut iph__1: *mut rmnet_offload_iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_iphdr);
    let mut __iph__2: rmnet_offload_iphdr = core::mem::zeroed::<rmnet_offload_iphdr>();
    let mut ip6h__3: *mut rmnet_offload_ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_ipv6hdr);
    let mut __ip6h__4: rmnet_offload_ipv6hdr = core::mem::zeroed::<rmnet_offload_ipv6hdr>();
    let mut roi_v6_len: i32 = 0 as i32;
    let mut roi_frag_off__5: u16 = 0 as u16;
    let mut roi_frag__6: bool = false;
    let mut roi_v6_proto: u8 = 0 as u8;
    let mut tp__7: *mut rmnet_offload_tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_tcphdr);
    let mut __tp__8: rmnet_offload_tcphdr = core::mem::zeroed::<rmnet_offload_tcphdr>();
    let mut up__9: *mut rmnet_offload_udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_udphdr);
    let mut __up__10: rmnet_offload_udphdr = core::mem::zeroed::<rmnet_offload_udphdr>();
    '__lbl_done: {
        pkt_hdr = (((&raw mut (*(pkt_info)).roi_hdrs)) as *mut rmnet_offload_header_info);
        pkt_len = (((*(frag_desc)).len) as u16);
        (*(pkt_info)).roi_skip_hash = ((1 as i32)) != 0;
        if core::hint::unlikely((!(((((*((*(frag_desc)).dev)).features) & ((1099511627776 as u64)))) != 0))) {
            break '__lbl_done;
        }
        if (rmnet_frag_descriptor::__bf_get_hdrs_valid(((frag_desc) as *const rmnet_frag_descriptor))) != 0 {
            (*(pkt_hdr)).roh_ip_proto = (*(frag_desc)).ip_proto;
            (*(pkt_hdr)).roh_ip_len = (*(frag_desc)).ip_len;
            (*(pkt_hdr)).roh_trans_proto = (*(frag_desc)).trans_proto;
            (*(pkt_hdr)).roh_trans_len = (*(frag_desc)).trans_len;
            pkt_len = (((*(frag_desc)).len) as u16);
            if (((((*(pkt_hdr)).roh_ip_proto) as i32)) == ((4 as i32))) {
                iph = ((rmnet_frag_header_ptr(frag_desc, (0 as u32), (((20u64)) as u32), (((((&raw mut (__iph))) as *mut rmnet_offload_iphdr)) as *mut core::ffi::c_void))) as *mut rmnet_offload_iphdr);
                if (!(!(iph).is_null())) {
                    break '__lbl_done;
                }
                (*(pkt_hdr)).roh_saddr4 = (*(iph)).roip_saddr;
                (*(pkt_hdr)).roh_daddr4 = (*(iph)).roip_daddr;
                (*(pkt_hdr)).roh_ip_ttl = (*(iph)).roip_ttl;
                (*(pkt_hdr)).roh_ip_tos = (*(iph)).roip_tos;
                (*(pkt_hdr)).roh_ip_frag_off = (*(iph)).roip_frag_off;
            } else {
                ip6h = ((rmnet_frag_header_ptr(frag_desc, (0 as u32), (((40u64)) as u32), (((((&raw mut (__ip6h))) as *mut rmnet_offload_ipv6hdr)) as *mut core::ffi::c_void))) as *mut rmnet_offload_ipv6hdr);
                if (!(!(ip6h).is_null())) {
                    break '__lbl_done;
                }
                memcpy(((((((((rmnet_offload_header_info::__fld_ptr_roh_saddr6(((pkt_hdr) as *mut rmnet_offload_header_info))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ip6h)).roipv6_saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (16u64));
                memcpy(((((((((rmnet_offload_header_info::__fld_ptr_roh_daddr6(((pkt_hdr) as *mut rmnet_offload_header_info))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ip6h)).roipv6_daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (16u64));
                rmnet_offload_header_info::__fld_set_roh_flag_word(((pkt_hdr) as *mut rmnet_offload_header_info), (*(ip6h)).roipv6_flow_lbl);
                if (((((*(pkt_hdr)).roh_ip_len) as u64)) > ((40u64))) {
                    roi_proto = (*(ip6h)).roipv6_nexthdr;
                    dummy_len = rmnet_frag_ipv6_skip_exthdr(frag_desc, (((40u64)) as i32), (((&raw mut (roi_proto))) as *mut u8), (((&raw mut (roi_frag_off))) as *mut u16), (((&raw mut (roi_frag))) as *mut bool));
                    if ((((((dummy_len) < ((0 as i32)))) || ((((roi_frag_off) as i32)) != 0))) || ((((roi_frag) as i32)) != 0)) {
                        if ((((roi_proto) as i32)) == ((44 as i32))) {
                            { let __lp = ((&raw mut (*(pkt_hdr)).roh_ip_len)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((8 as i32)) as u16)); *__lp = __nv; __nv };
                        }
                        rmnet_offload_stats_update((((6 as i32)) as u32));
                        break '__lbl_done;
                    }
                }
            }
            up = ((rmnet_frag_header_ptr(frag_desc, (((*(pkt_hdr)).roh_ip_len) as u32), (((8u64)) as u32), (((((&raw mut (__up))) as *mut rmnet_offload_udphdr)) as *mut core::ffi::c_void))) as *mut rmnet_offload_udphdr);
            if (!(!(up).is_null())) {
                break '__lbl_done;
            }
            (*(pkt_hdr)).roh_sport = (*(up)).roudp_source;
            (*(pkt_hdr)).roh_dport = (*(up)).roudp_dest;
            if (((((*(pkt_hdr)).roh_trans_proto) as i32)) == ((6 as i32))) {
                tp = ((rmnet_frag_header_ptr(frag_desc, (((*(pkt_hdr)).roh_ip_len) as u32), (((20u64)) as u32), (((((&raw mut (__tp))) as *mut rmnet_offload_tcphdr)) as *mut core::ffi::c_void))) as *mut rmnet_offload_tcphdr);
                if (!(!(tp).is_null())) {
                    break '__lbl_done;
                }
                if (rmnet_frag_descriptor::__bf_get_tcp_seq_set(((frag_desc) as *const rmnet_frag_descriptor))) != 0 {
                    seq_no = (*(frag_desc)).tcp_seq;
                } else {
                    seq_no = (*(tp)).rotcp_seq;
                }
                (*(pkt_hdr)).roh_tcp_seq = __fswab32(seq_no);
            }
            (*(pkt_info)).roi_hash_key = rmnet_offload_compute_flow_hash(pkt_info);
            (*(pkt_info)).roi_payload_len = (((((((*(frag_desc)).len).wrapping_sub((((*(frag_desc)).ip_len) as u32)))).wrapping_sub((((*(frag_desc)).trans_len) as u32)))) as u16);
            (*(pkt_info)).roi_frag_desc = frag_desc;
            (*(pkt_info)).roi_skip_hash = ((0 as i32)) != 0;
            return ((0 as i32)) != 0;
        }
        payload = ((rmnet_frag_data_ptr(frag_desc)) as *mut u8);
        if core::hint::unlikely((!(!(payload).is_null()))) {
            return ((1 as i32)) != 0;
        }
        (*(pkt_hdr)).roh_ip_proto = (((((((((*(payload).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
        if (((((*(pkt_hdr)).roh_ip_proto) as i32)) == ((4 as i32))) {
            iph__1 = ((rmnet_frag_header_ptr(frag_desc, (0 as u32), (((20u64)) as u32), (((((&raw mut (__iph__2))) as *mut rmnet_offload_iphdr)) as *mut core::ffi::c_void))) as *mut rmnet_offload_iphdr);
            if (!(!(iph__1).is_null())) {
                break '__lbl_done;
            }
            (*(pkt_hdr)).roh_ip_len = ((((((rmnet_offload_iphdr::__bf_get_roip_ihl(((iph__1) as *const rmnet_offload_iphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
            (*(pkt_hdr)).roh_trans_proto = (*(iph__1)).roip_protocol;
            (*(pkt_hdr)).roh_saddr4 = (*(iph__1)).roip_saddr;
            (*(pkt_hdr)).roh_daddr4 = (*(iph__1)).roip_daddr;
            (*(pkt_hdr)).roh_ip_ttl = (*(iph__1)).roip_ttl;
            (*(pkt_hdr)).roh_ip_tos = (*(iph__1)).roip_tos;
            (*(pkt_hdr)).roh_ip_frag_off = (*(iph__1)).roip_frag_off;
            if ((((((*(iph__1)).roip_frag_off) as i32)) & ((((((((((65343 as i32)) as u16)) as i32)) as u16)) as i32)))) != 0 {
                rmnet_offload_stats_update((((6 as i32)) as u32));
                break '__lbl_done;
            }
            ip_pkt_len = ((((__fswab16((*(iph__1)).roip_tot_len)) as i32)) as u16);
            (*(pkt_info)).roi_len_mismatch = ((((ip_pkt_len) as i32)) != (((pkt_len) as i32)));
        } else {
            if (((((*(pkt_hdr)).roh_ip_proto) as i32)) == ((6 as i32))) {
                ip6h__3 = ((rmnet_frag_header_ptr(frag_desc, (0 as u32), (((40u64)) as u32), (((((&raw mut (__ip6h__4))) as *mut rmnet_offload_ipv6hdr)) as *mut core::ffi::c_void))) as *mut rmnet_offload_ipv6hdr);
                if (!(!(ip6h__3).is_null())) {
                    break '__lbl_done;
                }
                roi_v6_proto = (*(ip6h__3)).roipv6_nexthdr;
                roi_v6_len = rmnet_frag_ipv6_skip_exthdr(frag_desc, (((40u64)) as i32), (((&raw mut (roi_v6_proto))) as *mut u8), (((&raw mut (roi_frag_off__5))) as *mut u16), (((&raw mut (roi_frag__6))) as *mut bool));
                if ((roi_v6_len) < ((0 as i32))) {
                    break '__lbl_done;
                }
                (*(pkt_hdr)).roh_ip_len = ((roi_v6_len) as u16);
                (*(pkt_hdr)).roh_trans_proto = roi_v6_proto;
                memcpy(((((((((rmnet_offload_header_info::__fld_ptr_roh_saddr6(((pkt_hdr) as *mut rmnet_offload_header_info))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ip6h__3)).roipv6_saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (16u64));
                memcpy(((((((((rmnet_offload_header_info::__fld_ptr_roh_daddr6(((pkt_hdr) as *mut rmnet_offload_header_info))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ip6h__3)).roipv6_daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (16u64));
                rmnet_offload_header_info::__fld_set_roh_flag_word(((pkt_hdr) as *mut rmnet_offload_header_info), (*(ip6h__3)).roipv6_flow_lbl);
                if (((((roi_frag_off__5) as i32)) != 0) || ((((roi_frag__6) as i32)) != 0)) {
                    if (((((*(pkt_hdr)).roh_trans_proto) as i32)) == ((44 as i32))) {
                        { let __lp = ((&raw mut (*(pkt_hdr)).roh_ip_len)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((8 as i32)) as u16)); *__lp = __nv; __nv };
                    }
                    rmnet_offload_stats_update((((6 as i32)) as u32));
                    break '__lbl_done;
                }
                ip_pkt_len = ((((((((((__fswab16((*(ip6h__3)).roipv6_payload_len)) as i32)) as u16)) as u64)).wrapping_add((40u64)))) as u16);
                (*(pkt_info)).roi_len_mismatch = ((((ip_pkt_len) as i32)) != (((pkt_len) as i32)));
            } else {
                return ((1 as i32)) != 0;
            }
        }
        if (((((*(pkt_hdr)).roh_trans_proto) as i32)) == ((6 as i32))) {
            tp__7 = ((rmnet_frag_header_ptr(frag_desc, (((*(pkt_hdr)).roh_ip_len) as u32), (((20u64)) as u32), (((((&raw mut (__tp__8))) as *mut rmnet_offload_tcphdr)) as *mut core::ffi::c_void))) as *mut rmnet_offload_tcphdr);
            if (!(!(tp__7).is_null())) {
                break '__lbl_done;
            }
            (*(pkt_hdr)).roh_trans_len = ((((((rmnet_offload_tcphdr::__bf_get_rotcp_doff(((tp__7) as *const rmnet_offload_tcphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
            (*(pkt_hdr)).roh_sport = (*(tp__7)).rotcp_source;
            (*(pkt_hdr)).roh_dport = (*(tp__7)).rotcp_dest;
            (*(pkt_hdr)).roh_tcp_seq = __fswab32((*(tp__7)).rotcp_seq);
        } else {
            if (((((*(pkt_hdr)).roh_trans_proto) as i32)) == ((17 as i32))) {
                up__9 = ((rmnet_frag_header_ptr(frag_desc, (((*(pkt_hdr)).roh_ip_len) as u32), (((8u64)) as u32), (((((&raw mut (__up__10))) as *mut rmnet_offload_udphdr)) as *mut core::ffi::c_void))) as *mut rmnet_offload_udphdr);
                if (!(!(up__9).is_null())) {
                    break '__lbl_done;
                }
                (*(pkt_hdr)).roh_trans_len = (((8u64)) as u16);
                (*(pkt_hdr)).roh_sport = (*(up__9)).roudp_source;
                (*(pkt_hdr)).roh_dport = (*(up__9)).roudp_dest;
            } else {
                break '__lbl_done;
            }
        }
        (*(pkt_info)).roi_skip_hash = ((0 as i32)) != 0;
        (*(pkt_info)).roi_hash_key = rmnet_offload_compute_flow_hash(pkt_info);
        if (!((*(pkt_info)).roi_len_mismatch)) {
            (*(frag_desc)).ip_proto = (*(pkt_hdr)).roh_ip_proto;
            (*(frag_desc)).ip_len = (*(pkt_hdr)).roh_ip_len;
            (*(frag_desc)).trans_proto = (*(pkt_hdr)).roh_trans_proto;
            (*(frag_desc)).trans_len = (*(pkt_hdr)).roh_trans_len;
            rmnet_frag_descriptor::__bf_set_hdrs_valid(((frag_desc) as *mut rmnet_frag_descriptor), (((1 as i32)) as u8));
        }
    } // label: done
    (*(pkt_info)).roi_payload_len = ((((((((pkt_len) as i32)).wrapping_sub((((*(pkt_hdr)).roh_ip_len) as i32)))).wrapping_sub((((*(pkt_hdr)).roh_trans_len) as i32)))) as u16);
    if (*(pkt_info)).roi_len_mismatch {
        rmnet_offload_stats_update((((7 as i32)) as u32));
    }
    (*(pkt_info)).roi_frag_desc = frag_desc;
    return ((0 as i32)) != 0;
    false
}

// source line 381
unsafe extern "C" fn __rmnet_offload_ingress(mut frag_desc: *mut rmnet_frag_descriptor, mut port: *mut rmnet_port) {
    let mut rmnet_offload: *mut rmnet_offload_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_state);
    let mut pkt_info: rmnet_offload_info = core::mem::zeroed::<rmnet_offload_info>();
    let mut flush_list: list_head = core::mem::zeroed::<list_head>();
    '__lbl_out: {
        '__lbl_flush: {
            rmnet_offload = rmnet_offload_state_get();
            flush_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (flush_list))) as *mut list_head);
__init.prev = (((&raw mut (flush_list))) as *mut list_head);
__init };
            memset((((((&raw mut (pkt_info))) as *mut rmnet_offload_info)) as *mut core::ffi::c_void), (0 as i32), (72u64));
            rmnet_offload_lock();
            (*(rmnet_offload)).core_port = port;
            if rmnet_offload_dissect_pkt(frag_desc, (((&raw mut (pkt_info))) as *mut rmnet_offload_info)) {
                rmnet_offload_stats_update((((2 as i32)) as u32));
                rmnet_recycle_frag_descriptor(frag_desc, port);
                break '__lbl_out;
            }
            rmnet_offload_stats_update((0 as u32));
            if (pkt_info).roi_skip_hash {
                break '__lbl_flush;
            } else {
                if (pkt_info).roi_len_mismatch {
                    rmnet_offload_engine_flush_by_hash((pkt_info).roi_hash_key, (((&raw mut (flush_list))) as *mut list_head));
                    break '__lbl_flush;
                }
            }
            if (!((rmnet_frag_descriptor::__bf_get_csum_valid(((frag_desc) as *const rmnet_frag_descriptor))) != 0)) {
                break '__lbl_flush;
            }
            if (!(rmnet_offload_engine_ingress((((&raw mut (pkt_info))) as *mut rmnet_offload_info), (((&raw mut (flush_list))) as *mut list_head)))) {
                break '__lbl_flush;
            }
            break '__lbl_out;
        } // label: flush
        rmnet_offload_flush_current_pkt((((&raw mut (pkt_info))) as *mut rmnet_offload_info), (((&raw mut (flush_list))) as *mut list_head));
    } // label: out
    rmnet_offload_unlock();
    rmnet_offload_deliver_descs((((&raw mut (flush_list))) as *mut list_head));
}

// source line 445
unsafe extern "C" fn rmnet_offload_ingress(mut desc_list: *mut list_head, mut port: *mut rmnet_port) {
    let mut frag: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut tmp: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    {
        { { let __v: *mut rmnet_frag_descriptor = { {
}
((((((((*(desc_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; frag = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(frag)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_frag_descriptor = tmp; frag = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(frag)).list)) as *mut list_head)) as *const list_head), ((desc_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del_init((((&raw mut (*(frag)).list)) as *mut list_head));
            __rmnet_offload_ingress(frag, port);
        }
    }
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_lock() {
    spin_lock_bh((((&raw mut (rmnet_offload_main_lock))) as *mut spinlock));
}

// source line 461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_unlock() {
    spin_unlock_bh((((&raw mut (rmnet_offload_main_lock))) as *mut spinlock));
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_set_hooks() {
    rmnet_module_hook_register((((&raw const (rmnet_offload_main_hook))) as *const rmnet_module_hook_register_info), (1 as i32));
}

// source line 477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_unset_hooks() {
    rmnet_module_hook_unregister_no_sync((((&raw const (rmnet_offload_main_hook))) as *const rmnet_module_hook_register_info), (1 as i32));
}

// source line 483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_deliver_descs(mut desc_list: *mut list_head) {
    let mut rmnet_offload: *mut rmnet_offload_state = rmnet_offload_state_get();
    let mut frag_desc: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut tmp: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    {
        { { let __v: *mut rmnet_frag_descriptor = { {
}
((((((((*(desc_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; frag_desc = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(frag_desc)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_frag_descriptor = tmp; frag_desc = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(frag_desc)).list)) as *mut list_head)) as *const list_head), ((desc_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            rmnet_offload_update_pkt_size_stats((*(frag_desc)).len);
            rmnet_offload_stats_update((((1 as i32)) as u32));
            list_del_init((((&raw mut (*(frag_desc)).list)) as *mut list_head));
            rmnet_frag_deliver(frag_desc, (*(rmnet_offload)).core_port);
        }
    }
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_flush_current_pkt(mut pkt_info: *mut rmnet_offload_info, mut flush_list: *mut list_head) {
    let mut frag_desc: *mut rmnet_frag_descriptor = (*(pkt_info)).roi_frag_desc;
    let mut pkt_len: u32 = (((((((((*(pkt_info)).roi_payload_len) as i32)).wrapping_add(((((*(pkt_info)).roi_hdrs).roh_ip_len) as i32)))).wrapping_add(((((*(pkt_info)).roi_hdrs).roh_trans_len) as i32)))) as u32);
    if ((pkt_len) > ((((65536 as i32)) as u32))) {
        return;
    }
    if (!((*(pkt_info)).roi_skip_hash)) {
        (*(frag_desc)).hash = (*(pkt_info)).roi_hash_key;
    }
    list_add_tail((((&raw mut (*(frag_desc)).list)) as *mut list_head), flush_list);
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_handle_powersave_on(mut port: *mut core::ffi::c_void) {
}

// source line 529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_handle_powersave_off(mut port: *mut core::ffi::c_void) {
}

// source line 535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_handle_dl_header(mut dlhdr: *mut rmnet_map_dl_ind_hdr, mut cmd: *mut rmnet_map_control_command_header) {
    let mut rmnet_offload: *mut rmnet_offload_state = rmnet_offload_state_get();
    let mut flush_list: list_head = core::mem::zeroed::<list_head>();
    flush_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (flush_list))) as *mut list_head);
__init.prev = (((&raw mut (flush_list))) as *mut list_head);
__init };
    cmd;
    rmnet_offload_lock();
    if (((((((*(rmnet_offload)).dl_marker_state).dl_marker_start) as i32)) != 0) && ((rmnet_offload_engine_flush_all_flows((((&raw mut (flush_list))) as *mut list_head))) != 0)) {
        rmnet_offload_stats_update((((3 as i32)) as u32));
    }
    ((*(rmnet_offload)).dl_marker_state).dl_marker_start = ((1 as i32)) != 0;
    ((*(rmnet_offload)).dl_marker_state).dl_marker_seq = ((*(dlhdr)).le).seq;
    ((*(rmnet_offload)).dl_marker_state).dl_marker_pkts = ((*(dlhdr)).le).pkts;
    rmnet_offload_unlock();
    rmnet_offload_deliver_descs((((&raw mut (flush_list))) as *mut list_head));
}

// source line 560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_handle_dl_trailer(mut dltrl: *mut rmnet_map_dl_ind_trl, mut cmd: *mut rmnet_map_control_command_header) {
    let mut rmnet_offload: *mut rmnet_offload_state = rmnet_offload_state_get();
    let mut flush_list: list_head = core::mem::zeroed::<list_head>();
    flush_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (flush_list))) as *mut list_head);
__init.prev = (((&raw mut (flush_list))) as *mut list_head);
__init };
    cmd;
    rmnet_offload_lock();
    if ((((*(rmnet_offload)).dl_marker_state).dl_marker_seq) != ((*(dltrl)).seq_le)) {
        rmnet_offload_stats_update((((4 as i32)) as u32));
    }
    if (rmnet_offload_engine_flush_all_flows((((&raw mut (flush_list))) as *mut list_head))) != 0 {
        rmnet_offload_stats_update((((5 as i32)) as u32));
    }
    ((*(rmnet_offload)).dl_marker_state).dl_marker_start = ((0 as i32)) != 0;
    ((*(rmnet_offload)).dl_marker_state).dl_marker_seq = (0 as u32);
    ((*(rmnet_offload)).dl_marker_state).dl_marker_pkts = (0 as u32);
    rmnet_offload_unlock();
    rmnet_offload_deliver_descs((((&raw mut (flush_list))) as *mut list_head));
}

