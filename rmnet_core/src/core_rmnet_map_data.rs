// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_map_data
// Source: qcom/opensource/datarmnet/core/rmnet_map_data.c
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
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut rmnet_agg_time_limit: i64 = (1000000 as i64);
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut rmnet_agg_bypass_time: i64 = (10000000 as i64);
}
pub use __globals::rmnet_agg_time_limit;
pub use __globals::rmnet_agg_bypass_time;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_map_checksum_downlink_packet: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_map_checksum_downlink_packet ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_map_tx_qmap_cmd: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_map_tx_qmap_cmd ; .previous");

// source line 46
unsafe extern "C" fn rmnet_map_get_csum_field(mut protocol: u8, mut txporthdr: *const core::ffi::c_void) -> *mut u16 {
    let mut check: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    match ((((protocol) as i32)) as i128) {
        6 => '__kf_sw_1: {
            check = (((&raw mut (*(((txporthdr) as *mut tcphdr))).check)) as *mut u16);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            check = (((&raw mut (*(((txporthdr) as *mut udphdr))).check)) as *mut u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            check = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            break '__kf_sw_1;
        },
    }
    return check;
}

// source line 69
unsafe extern "C" fn rmnet_map_ipv4_dl_csum_trailer(mut skb: *mut sk_buff, mut csum_trailer: *mut rmnet_map_dl_csum_trailer, mut r#priv: *mut rmnet_priv) -> i32 {
    let mut csum_field: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut csum_temp: u16 = 0 as u16;
    let mut pseudo_csum: u16 = 0 as u16;
    let mut hdr_csum: u16 = 0 as u16;
    let mut ip_payload_csum: u16 = 0 as u16;
    let mut csum_value: u16 = 0 as u16;
    let mut csum_value_final: u16 = 0 as u16;
    let mut ip4h: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut txporthdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut addend: u16 = 0 as u16;
    ip4h = ((rmnet_map_data_ptr(skb)) as *mut iphdr);
    if (((((((((((__fswab16((*(ip4h)).frag_off)) as i32)) as u16)) as i32)) & ((8192 as i32)))) != 0) || (((((((((((__fswab16((*(ip4h)).frag_off)) as i32)) as u16)) as i32)) & ((8191 as i32)))) > ((0 as i32))))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_fragmented_pkt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((95 as i32)).wrapping_neg();
    }
    txporthdr = (((rmnet_map_data_ptr(skb)).wrapping_offset((((((iphdr::__bf_get_ihl(((ip4h) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as isize)) as *mut core::ffi::c_void);
    csum_field = rmnet_map_get_csum_field((*(ip4h)).protocol, ((txporthdr) as *const core::ffi::c_void));
    if (!(!(csum_field).is_null())) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_err_invalid_transport)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((93 as i32)).wrapping_neg();
    }
    if (((((((*(csum_field))) as i32)) == ((0 as i32)))) && ((((((*(ip4h)).protocol) as i32)) == ((17 as i32))))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_skipped)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    csum_value = (((!(((((((__fswab16((*(csum_trailer)).csum_value)) as i32)) as u16)) as i32)))) as u16);
    hdr_csum = (((!(((ip_fast_csum(((ip4h) as *const core::ffi::c_void), ((((iphdr::__bf_get_ihl(((ip4h) as *const iphdr))) as i32)) as u32))) as i32)))) as u16);
    ip_payload_csum = csum16_sub(csum_value, hdr_csum);
    pseudo_csum = (((!(((csum_tcpudp_magic((*(ip4h)).saddr, (*(ip4h)).daddr, ((((((((((__fswab16((*(ip4h)).tot_len)) as i32)) as u16)) as i32)).wrapping_sub(((((iphdr::__bf_get_ihl(((ip4h) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))))) as u32), (*(ip4h)).protocol, (0 as u32))) as i32)))) as u16);
    addend = ((((__fswab16(pseudo_csum)) as i32)) as u16);
    pseudo_csum = csum16_add(ip_payload_csum, addend);
    addend = ((((__fswab16((*(csum_field)))) as i32)) as u16);
    csum_temp = (((!(((csum16_sub(pseudo_csum, addend)) as i32)))) as u16);
    csum_value_final = csum_temp;
    if core::hint::unlikely(((((csum_value_final) as i32)) == ((0 as i32)))) {
        match (((((*(ip4h)).protocol) as i32)) as i128) {
            17 => '__kf_sw_1: {
                csum_value_final = (((!(((csum_value_final) as i32)))) as u16);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (((((*(csum_field))) as i32)) == ((((((65535 as i32)) as u16)) as i32))) {
                    csum_value_final = (((!(((csum_value_final) as i32)))) as u16);
                }
                break '__kf_sw_1;
            },
            _ => {}
        }
    }
    if ((((csum_value_final) as i32)) == (((((((__fswab16((*(csum_field)))) as i32)) as u16)) as i32))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_ok)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    } else {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_validation_failed)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((22 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 142
unsafe extern "C" fn rmnet_map_ipv6_dl_csum_trailer(mut skb: *mut sk_buff, mut csum_trailer: *mut rmnet_map_dl_csum_trailer, mut r#priv: *mut rmnet_priv) -> i32 {
    let mut csum_field: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut ip6_payload_csum: u16 = 0 as u16;
    let mut pseudo_csum: u16 = 0 as u16;
    let mut csum_temp: u16 = 0 as u16;
    let mut csum_value: u16 = 0 as u16;
    let mut csum_value_final: u16 = 0 as u16;
    let mut ip6_hdr_csum: u16 = 0 as u16;
    let mut addend: u16 = 0 as u16;
    let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut txporthdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut data: *mut core::ffi::c_void = ((rmnet_map_data_ptr(skb)) as *mut core::ffi::c_void);
    let mut length: u32 = 0 as u32;
    ip6h = ((data) as *mut ipv6hdr);
    txporthdr = (((data) as *mut u8).wrapping_offset(((40u64)) as isize) as *mut core::ffi::c_void);
    csum_field = rmnet_map_get_csum_field((*(ip6h)).nexthdr, ((txporthdr) as *const core::ffi::c_void));
    if (!(!(csum_field).is_null())) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_err_invalid_transport)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((93 as i32)).wrapping_neg();
    }
    csum_value = (((!(((((((__fswab16((*(csum_trailer)).csum_value)) as i32)) as u16)) as i32)))) as u16);
    ip6_hdr_csum = (((!(((((((__fswab16(ip_compute_csum(((ip6h) as *const core::ffi::c_void), (((((((txporthdr) as usize as isize).wrapping_sub((data) as usize as isize))) as i64)) as i32)))) as i32)) as u16)) as i32)))) as u16);
    ip6_payload_csum = csum16_sub(csum_value, ip6_hdr_csum);
    length = (((if (((((*(ip6h)).nexthdr) as i32)) == ((17 as i32))) { ((((((__fswab16((*(((txporthdr) as *mut udphdr))).len)) as i32)) as u16)) as i32) } else { ((((((__fswab16((*(ip6h)).payload_len)) as i32)) as u16)) as i32) })) as u32);
    pseudo_csum = (((!(((csum_ipv6_magic((((((&raw mut (*(ip6h)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(ip6h)).daddr)) as *mut in6_addr)) as *const in6_addr), length, (*(ip6h)).nexthdr, (0 as u32))) as i32)))) as u16);
    addend = ((((__fswab16(pseudo_csum)) as i32)) as u16);
    pseudo_csum = csum16_add(ip6_payload_csum, addend);
    addend = ((((__fswab16((*(csum_field)))) as i32)) as u16);
    csum_temp = (((!(((csum16_sub(pseudo_csum, addend)) as i32)))) as u16);
    csum_value_final = csum_temp;
    if core::hint::unlikely(((((csum_value_final) as i32)) == ((0 as i32)))) {
        match (((((*(ip6h)).nexthdr) as i32)) as i128) {
            17 => '__kf_sw_1: {
                csum_value_final = (((!(((csum_value_final) as i32)))) as u16);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (((((*(csum_field))) as i32)) == ((((((65535 as i32)) as u16)) as i32))) {
                    csum_value_final = (((!(((csum_value_final) as i32)))) as u16);
                }
                break '__kf_sw_1;
            },
            _ => {}
        }
    }
    if ((((csum_value_final) as i32)) == (((((((__fswab16((*(csum_field)))) as i32)) as u16)) as i32))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_ok)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    } else {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_validation_failed)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((22 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 209
unsafe extern "C" fn rmnet_map_complement_ipv4_txporthdr_csum_field(mut iphdr: *mut core::ffi::c_void) {
    let mut ip4h: *mut iphdr = ((iphdr) as *mut iphdr);
    let mut txphdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut csum: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    txphdr = (((iphdr) as *mut u8).wrapping_offset((((((iphdr::__bf_get_ihl(((ip4h) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void);
    if (((((((*(ip4h)).protocol) as i32)) == ((6 as i32)))) || ((((((*(ip4h)).protocol) as i32)) == ((17 as i32))))) {
        csum = rmnet_map_get_csum_field((*(ip4h)).protocol, ((txphdr) as *const core::ffi::c_void));
        (*(csum)) = (((!((((*(csum))) as i32)))) as u16);
    }
}

// source line 224
unsafe extern "C" fn rmnet_map_ipv4_ul_csum_header(mut iphdr: *mut core::ffi::c_void, mut ul_header: *mut rmnet_map_ul_csum_header, mut skb: *mut sk_buff) {
    let mut ip4h: *mut iphdr = ((iphdr) as *mut iphdr);
    let mut hdr: *mut u16 = ((ul_header) as *mut u16);
    let mut offset: u16 = 0 as u16;
    offset = ((((__fswab16(((((((((skb_transport_header(((skb) as *const sk_buff))) as usize as isize).wrapping_sub((((iphdr) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16))) as i32)) as u16);
    (*(ul_header)).csum_start_offset = offset;
    rmnet_map_ul_csum_header::__bf_set_csum_insert_offset(((ul_header) as *mut rmnet_map_ul_csum_header), (*(skb)).csum_offset);
    rmnet_map_ul_csum_header::__bf_set_csum_enabled(((ul_header) as *mut rmnet_map_ul_csum_header), (((1 as i32)) as u16));
    if (((((*(ip4h)).protocol) as i32)) == ((17 as i32))) {
        rmnet_map_ul_csum_header::__bf_set_udp_ind(((ul_header) as *mut rmnet_map_ul_csum_header), (((1 as i32)) as u16));
    } else {
        rmnet_map_ul_csum_header::__bf_set_udp_ind(((ul_header) as *mut rmnet_map_ul_csum_header), (0 as u16));
    }
    { let __old = hdr; let __nv = (__old).wrapping_offset(1); hdr = __nv; __old };
    (*(hdr)) = ((((__fswab16((*(hdr)))) as i32)) as u16);
    sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (0 as u8));
    rmnet_map_complement_ipv4_txporthdr_csum_field(iphdr);
}

// source line 251
unsafe extern "C" fn rmnet_map_complement_ipv6_txporthdr_csum_field(mut ip6hdr: *mut core::ffi::c_void) {
    let mut ip6h: *mut ipv6hdr = ((ip6hdr) as *mut ipv6hdr);
    let mut txphdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut csum: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    txphdr = (((ip6hdr) as *mut u8).wrapping_offset(((40u64)) as isize) as *mut core::ffi::c_void);
    if (((((((*(ip6h)).nexthdr) as i32)) == ((6 as i32)))) || ((((((*(ip6h)).nexthdr) as i32)) == ((17 as i32))))) {
        csum = rmnet_map_get_csum_field((*(ip6h)).nexthdr, ((txphdr) as *const core::ffi::c_void));
        (*(csum)) = (((!((((*(csum))) as i32)))) as u16);
    }
}

// source line 266
unsafe extern "C" fn rmnet_map_ipv6_ul_csum_header(mut ip6hdr: *mut core::ffi::c_void, mut ul_header: *mut rmnet_map_ul_csum_header, mut skb: *mut sk_buff) {
    let mut ip6h: *mut ipv6hdr = ((ip6hdr) as *mut ipv6hdr);
    let mut hdr: *mut u16 = ((ul_header) as *mut u16);
    let mut offset: u16 = 0 as u16;
    offset = ((((__fswab16(((((((((skb_transport_header(((skb) as *const sk_buff))) as usize as isize).wrapping_sub((((ip6hdr) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16))) as i32)) as u16);
    (*(ul_header)).csum_start_offset = offset;
    rmnet_map_ul_csum_header::__bf_set_csum_insert_offset(((ul_header) as *mut rmnet_map_ul_csum_header), (*(skb)).csum_offset);
    rmnet_map_ul_csum_header::__bf_set_csum_enabled(((ul_header) as *mut rmnet_map_ul_csum_header), (((1 as i32)) as u16));
    if (((((*(ip6h)).nexthdr) as i32)) == ((17 as i32))) {
        rmnet_map_ul_csum_header::__bf_set_udp_ind(((ul_header) as *mut rmnet_map_ul_csum_header), (((1 as i32)) as u16));
    } else {
        rmnet_map_ul_csum_header::__bf_set_udp_ind(((ul_header) as *mut rmnet_map_ul_csum_header), (0 as u16));
    }
    { let __old = hdr; let __nv = (__old).wrapping_offset(1); hdr = __nv; __old };
    (*(hdr)) = ((((__fswab16((*(hdr)))) as i32)) as u16);
    sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (0 as u8));
    rmnet_map_complement_ipv6_txporthdr_csum_field(ip6hdr);
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_add_map_header(mut skb: *mut sk_buff, mut hdrlen: i32, mut pad: i32, mut port: *mut rmnet_port) -> *mut rmnet_map_header {
    let mut map_header: *mut rmnet_map_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header);
    let mut padding: u32 = 0 as u32;
    let mut map_datalen: u32 = 0 as u32;
    let mut padbytes: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_done: {
        map_datalen = (((*(skb)).len).wrapping_sub(((hdrlen) as u32)));
        map_header = ((skb_push(skb, (((4u64)) as u32))) as *mut rmnet_map_header);
        memset(((map_header) as *mut core::ffi::c_void), (0 as i32), (4u64));
        if ((((((*(port)).data_format) as u64)) & ((64 as u64)))) != 0 {
            rmnet_map_header::__bf_set_next_hdr(((map_header) as *mut rmnet_map_header), (((1 as i32)) as u8));
        }
        if ((pad) == ((0 as i32))) {
            (*(map_header)).pkt_len = ((((__fswab16(((map_datalen) as u16))) as i32)) as u16);
            return map_header;
        }
        padding = ((((((map_datalen).wrapping_add((3 as u32)))) & ((!((3 as u32)))))).wrapping_sub(map_datalen));
        if ((padding) == ((0 as u32))) {
            break '__lbl_done;
        }
        if ((((skb_tailroom(((skb) as *const sk_buff))) as u32)) < (padding)) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header);
        }
        padbytes = ((skb_put(skb, padding)) as *mut u8);
        memset(((padbytes) as *mut core::ffi::c_void), (0 as i32), ((padding) as u64));
    } // label: done
    (*(map_header)).pkt_len = ((((__fswab16(((((map_datalen).wrapping_add(padding))) as u16))) as i32)) as u16);
    rmnet_map_header::__bf_set_pad_len(((map_header) as *mut rmnet_map_header), ((((padding) & ((((63 as i32)) as u32)))) as u8));
    return map_header;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header)
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_deaggregate(mut skb: *mut sk_buff, mut port: *mut rmnet_port) -> *mut sk_buff {
    let mut maph: *mut rmnet_map_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header);
    let mut skbn: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut data: *mut u8 = rmnet_map_data_ptr(skb);
    let mut next_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut packet_len: u32 = 0 as u32;
    if (((*(skb)).len) == ((0 as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    maph = ((data) as *mut rmnet_map_header);
    packet_len = ((((((((((__fswab16((*(maph)).pkt_len)) as i32)) as u16)) as u64)).wrapping_add((4u64)))) as u32);
    if ((((*(port)).data_format) & ((4 as u32)))) != 0 {
        { let __old = packet_len; let __nv = __old.wrapping_add((((8u64)) as u32)); packet_len = __nv; __nv };
    } else {
        if ((((((*(port)).data_format) as u64)) & ((32 as u64)))) != 0 {
            if (!((rmnet_map_header::__bf_get_cd_bit(((maph) as *const rmnet_map_header))) != 0)) {
                { let __old = packet_len; let __nv = __old.wrapping_add((((4u64)) as u32)); packet_len = __nv; __nv };
                next_hdr = (data).wrapping_offset(((4u64)) as isize);
            }
        }
    }
    if (((((((*(skb)).len) as i32)).wrapping_sub(((packet_len) as i32)))) < ((0 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    if ((((((((__fswab16((*(maph)).pkt_len)) as i32)) as u16)) as i32)) == ((0 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    if ((!(next_hdr).is_null()) && (((((rmnet_map_v5_coal_header::__bf_get_header_type(((((next_hdr) as *mut rmnet_map_v5_coal_header)) as *const rmnet_map_v5_coal_header))) as i32)) == ((1 as i32))))) {
        return skb;
    }
    if skb_is_nonlinear(((skb) as *const sk_buff)) {
        let mut frag0: *mut skb_frag = (((&raw mut (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag);
        let mut page: *mut page = skb_frag_page(((frag0) as *const skb_frag));
        skbn = alloc_skb((((32 as i32)) as u32), (2080 as u32));
        if (!(!(skbn).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        skb_append_pagefrags(skbn, page, (((*(frag0)).offset) as i32), ((packet_len) as u64), (((17 as i32)) as u64));
        { let __lp = ((&raw mut (*(skbn)).data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(packet_len); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(skbn)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(packet_len); *__lp = __nv; __nv };
    } else {
        skbn = alloc_skb(((packet_len).wrapping_add((((64 as i32)) as u32))), (2080 as u32));
        if (!(!(skbn).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        skb_reserve(skbn, (32 as i32));
        skb_put(skbn, packet_len);
        memcpy((((*(skbn)).data) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((packet_len) as u64));
    }
    (*(skbn)).priority = (*(skb)).priority;
    pskb_pull(skb, packet_len);
    return skbn;
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_checksum_downlink_packet(mut skb: *mut sk_buff, mut len: u16) -> i32 {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(skb)).dev) as *const net_device))) as *mut rmnet_priv);
    let mut csum_trailer: *mut rmnet_map_dl_csum_trailer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_csum_trailer);
    if core::hint::unlikely((!(((((*((*(skb)).dev)).features) & ((1099511627776 as u64)))) != 0))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_sw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((95 as i32)).wrapping_neg();
    }
    csum_trailer = (((rmnet_map_data_ptr(skb)).wrapping_offset((((len) as i32)) as isize)) as *mut rmnet_map_dl_csum_trailer);
    if (!((rmnet_map_dl_csum_trailer::__bf_get_valid(((csum_trailer) as *const rmnet_map_dl_csum_trailer))) != 0)) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).csum_valid_unset)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(skb)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        return rmnet_map_ipv4_dl_csum_trailer(skb, csum_trailer, r#priv);
    } else {
        if (((((*(skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            return rmnet_map_ipv6_dl_csum_trailer(skb, csum_trailer, r#priv);
        } else {
            { let __lp = ((&raw mut ((*(r#priv)).stats).csum_err_invalid_ip_version)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return ((93 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_v4_checksum_uplink_packet(mut skb: *mut sk_buff, mut orig_dev: *mut net_device) {
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut ul_header: *mut rmnet_map_ul_csum_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_ul_csum_header);
    let mut iphdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_sw_csum: {
        r#priv = ((netdev_priv(((orig_dev) as *const net_device))) as *mut rmnet_priv);
        ul_header = ((skb_push(skb, (((4u64)) as u32))) as *mut rmnet_map_ul_csum_header);
        if core::hint::unlikely((!(((((*(orig_dev)).features) & ((18 as u64)))) != 0))) {
            break '__lbl_sw_csum;
        }
        if ((((sk_buff::__bf_get_ip_summed(((skb) as *const sk_buff))) as i32)) == ((3 as i32))) {
            iphdr = (((((ul_header) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *mut core::ffi::c_void);
            if (((((*(skb)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                rmnet_map_ipv4_ul_csum_header(iphdr, ul_header, skb);
                { let __lp = ((&raw mut ((*(r#priv)).stats).csum_hw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            } else {
                if (((((*(skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                    rmnet_map_ipv6_ul_csum_header(iphdr, ul_header, skb);
                    { let __lp = ((&raw mut ((*(r#priv)).stats).csum_hw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    return;
                } else {
                    { let __lp = ((&raw mut ((*(r#priv)).stats).csum_err_invalid_ip_version)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
    } // label: sw_csum
    (*(ul_header)).csum_start_offset = (0 as u16);
    rmnet_map_ul_csum_header::__bf_set_csum_insert_offset(((ul_header) as *mut rmnet_map_ul_csum_header), (0 as u16));
    rmnet_map_ul_csum_header::__bf_set_csum_enabled(((ul_header) as *mut rmnet_map_ul_csum_header), (0 as u16));
    rmnet_map_ul_csum_header::__bf_set_udp_ind(((ul_header) as *mut rmnet_map_ul_csum_header), (0 as u16));
    { let __lp = ((&raw mut ((*(r#priv)).stats).csum_sw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 505
unsafe extern "C" fn rmnet_map_v5_check_priority(mut skb: *mut sk_buff, mut orig_dev: *mut net_device, mut hdr: *mut rmnet_map_v5_csum_header, mut tso: bool) {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv(((orig_dev) as *const net_device))) as *mut rmnet_priv);
    if (((*(skb)).priority) == ((((14286874 as i32)) as u32))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).ul_prio)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        rmnet_map_v5_csum_header::__bf_set_priority(((hdr) as *mut rmnet_map_v5_csum_header), (((1 as i32)) as u8));
    }
    if (((!(tso))) && ((((((((*(skb)).priority) >> (((16 as i32)) as u32))) == ((((39789 as i32)) as u32)))) && (((((*(skb)).priority) & ((((512 as i32)) as u32)))) != 0)))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).aps_prio)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        rmnet_map_v5_csum_header::__bf_set_aps_prio(((hdr) as *mut rmnet_map_v5_csum_header), (((1 as i32)) as u8));
    }
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_v5_checksum_uplink_packet(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut orig_dev: *mut net_device) {
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut ul_header: *mut rmnet_map_v5_csum_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_v5_csum_header);
    let mut iph: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut trans: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut check: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut proto: u8 = 0 as u8;
    let mut ip_len: u16 = 0 as u16;
    let mut ip_len__1: u16 = 0 as u16;
    '__lbl_sw_csum: {
        r#priv = ((netdev_priv(((orig_dev) as *const net_device))) as *mut rmnet_priv);
        ul_header = ((skb_push(skb, (((4u64)) as u32))) as *mut rmnet_map_v5_csum_header);
        memset(((ul_header) as *mut core::ffi::c_void), (0 as i32), (4u64));
        rmnet_map_v5_csum_header::__bf_set_header_type(((ul_header) as *mut rmnet_map_v5_csum_header), (((2 as i32)) as u8));
        if ((((((*(port)).data_format) as u64)) & ((268435456 as u64)))) != 0 {
            rmnet_map_v5_check_priority(skb, orig_dev, ul_header, ((0 as i32)) != 0);
        }
        if (!(((((((*(port)).data_format) as u64)) & ((64 as u64)))) != 0)) {
            return;
        }
        if ((((sk_buff::__bf_get_ip_summed(((skb) as *const sk_buff))) as i32)) == ((3 as i32))) {
            iph = (((((ul_header) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *mut core::ffi::c_void);
            if (((((*(skb)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                ip_len = ((((((iphdr::__bf_get_ihl(((((iph) as *mut iphdr)) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
                proto = (*(((iph) as *mut iphdr))).protocol;
                trans = (((iph) as *mut u8).wrapping_offset((((ip_len) as i32)) as isize) as *mut core::ffi::c_void);
            } else {
                if (((((*(skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                    ip_len__1 = (((40u64)) as u16);
                    proto = (*(((iph) as *mut ipv6hdr))).nexthdr;
                    trans = (((iph) as *mut u8).wrapping_offset((((ip_len__1) as i32)) as isize) as *mut core::ffi::c_void);
                } else {
                    { let __lp = ((&raw mut ((*(r#priv)).stats).csum_err_invalid_ip_version)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__lbl_sw_csum;
                }
            }
            check = rmnet_map_get_csum_field(proto, ((trans) as *const core::ffi::c_void));
            if !(check).is_null() {
                sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (0 as u8));
                rmnet_map_v5_csum_header::__bf_set_csum_valid_required(((ul_header) as *mut rmnet_map_v5_csum_header), (((1 as i32)) as u8));
                { let __lp = ((&raw mut ((*(r#priv)).stats).csum_hw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
        }
    } // label: sw_csum
    { let __lp = ((&raw mut ((*(r#priv)).stats).csum_sw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_checksum_uplink_packet(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut orig_dev: *mut net_device, mut csum_type: i32) {
    match ((csum_type) as i128) {
        8 => '__kf_sw_1: {
            rmnet_map_v4_checksum_uplink_packet(skb, orig_dev);
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            rmnet_map_v5_checksum_uplink_packet(skb, port, orig_dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_v5_csum_buggy(mut coal_hdr: *mut rmnet_map_v5_coal_header) -> bool {
    if ((((((rmnet_map_v5_coal_header::__bf_get_num_nlos(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) != ((1 as i32)))) || (((((((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset(((0 as i32)) as isize))).num_packets) as i32)) != ((1 as i32))))) {
        return ((0 as i32)) != 0;
    }
    if ((((rmnet_map_v5_coal_header::__bf_get_close_type(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) == ((4 as i32))) {
        return ((1 as i32)) != 0;
    }
    if ((((rmnet_map_v5_coal_header::__bf_get_close_type(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) == ((3 as i32))) {
        match ((((rmnet_map_v5_coal_header::__bf_get_close_value(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) as i128) {
            1 | 2 | 3 => '__kf_sw_1: {
                return ((1 as i32)) != 0;
            },
            _ => {}
        }
    }
    return ((0 as i32)) != 0;
}

// source line 621
unsafe extern "C" fn rmnet_map_move_headers(mut skb: *mut sk_buff) {
    let mut iph: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut ip_len: u16 = 0 as u16;
    let mut trans_len: u16 = 0 as u16;
    let mut proto: u8 = 0 as u8;
    let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut frag_off: u16 = 0 as u16;
    let mut nexthdr: u8 = 0 as u8;
    let mut tp: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    '__lbl_pull: {
        trans_len = (0 as u16);
        if (!(skb_is_nonlinear(((skb) as *const sk_buff)))) {
            return;
        }
        iph = ((rmnet_map_data_ptr(skb)) as *mut iphdr);
        if ((((iphdr::__bf_get_version(((iph) as *const iphdr))) as i32)) == ((4 as i32))) {
            ip_len = ((((((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
            proto = (*(iph)).protocol;
            if ((((((*(iph)).frag_off) as i32)) & ((((((((((65311 as i32)) as u16)) as i32)) as u16)) as i32)))) != 0 {
                break '__lbl_pull;
            }
        } else {
            if ((((iphdr::__bf_get_version(((iph) as *const iphdr))) as i32)) == ((6 as i32))) {
                ip6h = ((iph) as *mut ipv6hdr);
                nexthdr = (*(ip6h)).nexthdr;
                ip_len = ((ipv6_skip_exthdr(((skb) as *const sk_buff), (((40u64)) as i32), (((&raw mut (nexthdr))) as *mut u8), (((&raw mut (frag_off))) as *mut u16))) as u16);
                if ((((ip_len) as i32)) < ((0 as i32))) {
                    return;
                }
                proto = nexthdr;
            } else {
                return;
            }
        }
        if ((((proto) as i32)) == ((6 as i32))) {
            tp = (((((iph) as *mut u8)).wrapping_offset((((ip_len) as i32)) as isize)) as *mut tcphdr);
            trans_len = ((((((tcphdr::__bf_get_doff(((tp) as *const tcphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
        } else {
            if ((((proto) as i32)) == ((17 as i32))) {
                trans_len = (((8u64)) as u16);
            } else {
                if ((((proto) as i32)) == ((44 as i32))) {
                    { let __old = ip_len; let __nv = __old.wrapping_add((((8u64)) as u16)); ip_len = __nv; __nv };
                }
            }
        }
    } // label: pull
    __pskb_pull_tail(skb, ((((ip_len) as i32)).wrapping_add(((trans_len) as i32))));
    skb_reset_network_header(skb);
    if (trans_len) != 0 {
        skb_set_transport_header(skb, ((ip_len) as i32));
    }
}

// source line 675
unsafe extern "C" fn rmnet_map_nonlinear_copy(mut coal_skb: *mut sk_buff, mut coal_meta: *mut rmnet_map_coal_metadata, mut dest: *mut sk_buff) {
    let mut data_start: *mut u8 = ((rmnet_map_data_ptr(coal_skb)).wrapping_offset(((((*(coal_meta)).ip_len) as i32)) as isize)).wrapping_offset(((((*(coal_meta)).trans_len) as i32)) as isize);
    let mut copy_len: u32 = (((((((*(coal_meta)).data_len) as i32)).wrapping_mul((((*(coal_meta)).pkt_count) as i32)))) as u32);
    if skb_is_nonlinear(((coal_skb) as *const sk_buff)) {
        let mut frag0: *mut skb_frag = (((&raw mut (*(((skb_end_pointer(((coal_skb) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag);
        let mut page: *mut page = skb_frag_page(((frag0) as *const skb_frag));
        skb_append_pagefrags(dest, page, (((((((((*(frag0)).offset).wrapping_add((((*(coal_meta)).ip_len) as u32)))).wrapping_add((((*(coal_meta)).trans_len) as u32)))).wrapping_add((((*(coal_meta)).data_offset) as u32)))) as i32), ((copy_len) as u64), (((17 as i32)) as u64));
        { let __lp = ((&raw mut (*(dest)).data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(copy_len); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(dest)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(copy_len); *__lp = __nv; __nv };
    } else {
        skb_put_data(dest, (((data_start).wrapping_offset(((((*(coal_meta)).data_offset) as i32)) as isize)) as *const core::ffi::c_void), copy_len);
    }
}

// source line 718
unsafe extern "C" fn rmnet_map_gso_stamp(mut skb: *mut sk_buff, mut coal_meta: *mut rmnet_map_coal_metadata) {
    let mut shinfo: *mut skb_shared_info = ((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info);
    if (((((*(coal_meta)).trans_proto) as i32)) == ((6 as i32))) {
        (*(shinfo)).gso_type = (((if (((((*(coal_meta)).ip_proto) as i32)) == ((4 as i32))) { (1 as i32) } else { (16 as i32) })) as u32);
    } else {
        (*(shinfo)).gso_type = (((131072 as i32)) as u32);
    }
    (*(shinfo)).gso_size = (*(coal_meta)).data_len;
    (*(shinfo)).gso_segs = (((*(coal_meta)).pkt_count) as u16);
}

// source line 736
unsafe extern "C" fn rmnet_map_partial_csum(mut skb: *mut sk_buff, mut coal_meta: *mut rmnet_map_coal_metadata) {
    let mut data: *mut u8 = (*(skb)).data;
    let mut pseudo: u16 = 0 as u16;
    let mut pkt_len: u16 = (((((*(skb)).len).wrapping_sub((((*(coal_meta)).ip_len) as u32)))) as u16);
    if (((((*(coal_meta)).ip_proto) as i32)) == ((4 as i32))) {
        let mut iph: *mut iphdr = ((data) as *mut iphdr);
        pseudo = (((!(((csum_tcpudp_magic((*(iph)).saddr, (*(iph)).daddr, ((pkt_len) as u32), (*(coal_meta)).trans_proto, (0 as u32))) as i32)))) as u16);
    } else {
        let mut ip6h: *mut ipv6hdr = ((data) as *mut ipv6hdr);
        pseudo = (((!(((csum_ipv6_magic((((((&raw mut (*(ip6h)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(ip6h)).daddr)) as *mut in6_addr)) as *const in6_addr), ((pkt_len) as u32), (*(coal_meta)).trans_proto, (0 as u32))) as i32)))) as u16);
    }
    if (((((*(coal_meta)).trans_proto) as i32)) == ((6 as i32))) {
        let mut tp: *mut tcphdr = (((data).wrapping_offset(((((*(coal_meta)).ip_len) as i32)) as isize)) as *mut tcphdr);
        (*(tp)).check = pseudo;
        (*(skb)).csum_offset = (((16 as u64)) as u16);
    } else {
        let mut up: *mut udphdr = (((data).wrapping_offset(((((*(coal_meta)).ip_len) as i32)) as isize)) as *mut udphdr);
        (*(up)).check = pseudo;
        (*(skb)).csum_offset = (((6 as u64)) as u16);
    }
    sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (((3 as i32)) as u8));
    (*(skb)).csum_start = ((((((((((*(skb)).data).wrapping_offset(((((*(coal_meta)).ip_len) as i32)) as isize)) as usize as isize).wrapping_sub(((*(skb)).head) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
}

// source line 773
unsafe extern "C" fn __rmnet_map_segment_coal_skb(mut coal_skb: *mut sk_buff, mut coal_meta: *mut rmnet_map_coal_metadata, mut list: *mut sk_buff_head, mut pkt_id: u8, mut csum_valid: bool) {
    let mut skbn: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(coal_skb)).dev) as *const net_device))) as *mut rmnet_priv);
    let mut check: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut alloc_len: u32 = 0 as u32;
    let mut dlen: u32 = (((((((*(coal_meta)).data_len) as i32)).wrapping_mul((((*(coal_meta)).pkt_count) as i32)))) as u32);
    let mut hlen: u32 = (((((((*(coal_meta)).ip_len) as i32)).wrapping_add((((*(coal_meta)).trans_len) as i32)))) as u32);
    let mut zero_csum: bool = ((0 as i32)) != 0;
    if skb_is_nonlinear(((coal_skb) as *const sk_buff)) {
        alloc_len = hlen;
    } else {
        alloc_len = ((hlen).wrapping_add(dlen));
    }
    skbn = alloc_skb(alloc_len, (2080 as u32));
    if (!(!(skbn).is_null())) {
        return;
    }
    skb_reserve(skbn, ((hlen) as i32));
    rmnet_map_nonlinear_copy(coal_skb, coal_meta, skbn);
    skb_push(skbn, (((*(coal_meta)).trans_len) as u32));
    memcpy((((*(skbn)).data) as *mut core::ffi::c_void), (((*(coal_meta)).trans_header) as *const core::ffi::c_void), (((*(coal_meta)).trans_len) as u64));
    skb_reset_transport_header(skbn);
    if (((((*(coal_meta)).trans_proto) as i32)) == ((6 as i32))) {
        let mut th: *mut tcphdr = tcp_hdr(((skbn) as *const sk_buff));
        (*(th)).seq = __fswab32(((__fswab32((*(th)).seq)).wrapping_add((((*(coal_meta)).data_offset) as u32))));
        check = (((&raw mut (*(th)).check)) as *mut u16);
        if (((((tcphdr::__bf_get_fin(((th) as *const tcphdr))) as i32)) != 0) || ((((tcphdr::__bf_get_psh(((th) as *const tcphdr))) as i32)) != 0)) {
            if ((((((hlen).wrapping_add((((*(coal_meta)).data_offset) as u32)))).wrapping_add(dlen))) < ((*(coal_skb)).len)) {
                tcphdr::__bf_set_fin(((th) as *mut tcphdr), (0 as u16));
                tcphdr::__bf_set_psh(((th) as *mut tcphdr), (0 as u16));
            }
        }
    } else {
        if (((((*(coal_meta)).trans_proto) as i32)) == ((17 as i32))) {
            let mut uh: *mut udphdr = udp_hdr(((skbn) as *const sk_buff));
            (*(uh)).len = ((((__fswab16((((*(skbn)).len) as u16))) as i32)) as u16);
            check = (((&raw mut (*(uh)).check)) as *mut u16);
            if (((((((*(coal_meta)).ip_proto) as i32)) == ((4 as i32)))) && ((!(((*(uh)).check) != 0)))) {
                zero_csum = ((1 as i32)) != 0;
            }
        }
    }
    skb_push(skbn, (((*(coal_meta)).ip_len) as u32));
    memcpy((((*(skbn)).data) as *mut core::ffi::c_void), (((*(coal_meta)).ip_header) as *const core::ffi::c_void), (((*(coal_meta)).ip_len) as u64));
    skb_reset_network_header(skbn);
    if (((((*(coal_meta)).ip_proto) as i32)) == ((4 as i32))) {
        let mut iph: *mut iphdr = ip_hdr(((skbn) as *const sk_buff));
        (*(iph)).id = ((((__fswab16(((((((((((__fswab16((*(iph)).id)) as i32)) as u16)) as i32)).wrapping_add((((*(coal_meta)).pkt_id) as i32)))) as u16))) as i32)) as u16);
        (*(iph)).tot_len = ((((__fswab16((((*(skbn)).len) as u16))) as i32)) as u16);
        (*(iph)).check = (0 as u16);
        (*(iph)).check = ip_fast_csum(((iph) as *const core::ffi::c_void), ((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as u32));
    } else {
        (*(ipv6_hdr(((skbn) as *const sk_buff)))).payload_len = ((((__fswab16((((((((*(skbn)).len) as u64)).wrapping_sub((40u64)))) as u16))) as i32)) as u16);
    }
    if ((core::hint::likely(csum_valid)) || ((((zero_csum) as i32)) != 0)) {
        rmnet_map_partial_csum(skbn, coal_meta);
    } else {
        if !(check).is_null() {
            let mut csum: u32 = 0 as u32;
            let mut offset: u32 = ((skb_transport_offset(((skbn) as *const sk_buff))) as u32);
            let mut pseudo: u16 = 0 as u16;
            if (((((*(coal_meta)).ip_proto) as i32)) == ((4 as i32))) {
                let mut iph: *mut iphdr = ip_hdr(((skbn) as *const sk_buff));
                pseudo = (((!(((csum_tcpudp_magic((*(iph)).saddr, (*(iph)).daddr, (((*(skbn)).len).wrapping_sub((((*(coal_meta)).ip_len) as u32))), (*(coal_meta)).trans_proto, (0 as u32))) as i32)))) as u16);
            } else {
                let mut ip6h: *mut ipv6hdr = ipv6_hdr(((skbn) as *const sk_buff));
                pseudo = (((!(((csum_ipv6_magic((((((&raw mut (*(ip6h)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(ip6h)).daddr)) as *mut in6_addr)) as *const in6_addr), (((*(skbn)).len).wrapping_sub((((*(coal_meta)).ip_len) as u32))), (*(coal_meta)).trans_proto, (0 as u32))) as i32)))) as u16);
            }
            (*(check)) = pseudo;
            csum = skb_checksum(((skbn) as *const sk_buff), ((offset) as i32), (((((*(skbn)).len).wrapping_sub(offset))) as i32), (0 as u32));
            (*(check)) = csum16_add(csum_fold(csum), (((((((256 as i32)) as u16)) as i32)) as u16));
            sk_buff::__bf_set_ip_summed(((skbn) as *mut sk_buff), (0 as u8));
        }
    }
    (*(skbn)).dev = (*(coal_skb)).dev;
    { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_reconstruct)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(coal_meta)).pkt_count) as i32)) > ((1 as i32))) {
        rmnet_map_gso_stamp(skbn, coal_meta);
    }
    (*(skbn)).priority = (*(coal_skb)).priority;
    __skb_queue_tail(list, skbn);
    { let __lp = ((&raw mut (*(coal_meta)).data_offset)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((dlen) as u16)); *__lp = __nv; __nv };
    (*(coal_meta)).pkt_id = ((((((pkt_id) as i32)).wrapping_add((1 as i32)))) as u8);
    (*(coal_meta)).pkt_count = (0 as u8);
}

// source line 904
unsafe extern "C" fn rmnet_map_validate_csum(mut skb: *mut sk_buff, mut meta: *mut rmnet_map_coal_metadata) -> bool {
    let mut data: *mut u8 = rmnet_map_data_ptr(skb);
    let mut datagram_len: u32 = 0 as u32;
    let mut csum: u32 = 0 as u32;
    let mut pseudo: u16 = 0 as u16;
    datagram_len = (((*(skb)).len).wrapping_sub((((*(meta)).ip_len) as u32)));
    if (((((*(meta)).ip_proto) as i32)) == ((4 as i32))) {
        let mut iph: *mut iphdr = ((data) as *mut iphdr);
        pseudo = (((!(((csum_tcpudp_magic((*(iph)).saddr, (*(iph)).daddr, datagram_len, (*(meta)).trans_proto, (0 as u32))) as i32)))) as u16);
    } else {
        let mut ip6h: *mut ipv6hdr = ((data) as *mut ipv6hdr);
        pseudo = (((!(((csum_ipv6_magic((((((&raw mut (*(ip6h)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(ip6h)).daddr)) as *mut in6_addr)) as *const in6_addr), datagram_len, (*(meta)).trans_proto, (0 as u32))) as i32)))) as u16);
    }
    csum = skb_checksum(((skb) as *const sk_buff), (((*(meta)).ip_len) as i32), ((datagram_len) as i32), csum_unfold(pseudo));
    return (!((csum_fold(csum)) != 0));
}

// source line 937
unsafe extern "C" fn rmnet_map_segment_coal_skb(mut coal_skb: *mut sk_buff, mut nlo_err_mask: u64, mut list: *mut sk_buff_head) {
    let mut iph: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(coal_skb)).dev) as *const net_device))) as *mut rmnet_priv);
    let mut coal_hdr: *mut rmnet_map_v5_coal_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_v5_coal_header);
    let mut coal_meta: rmnet_map_coal_metadata = core::mem::zeroed::<rmnet_map_coal_metadata>();
    let mut pkt_len: u16 = 0 as u16;
    let mut pkt: u8 = 0 as u8;
    let mut total_pkt: u8 = (0 as u8);
    let mut nlo: u8 = 0 as u8;
    let mut total_data_len: u32 = (0 as u32);
    let mut hlen: u32 = 0 as u32;
    let mut gro: bool = ((((*((*(coal_skb)).dev)).features) & ((36028797018963968 as u64)))) != 0;
    let mut zero_csum: bool = ((0 as i32)) != 0;
    memset((((((&raw mut (coal_meta))) as *mut rmnet_map_coal_metadata)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    pskb_pull(coal_skb, (((4u64)) as u32));
    coal_hdr = ((rmnet_map_data_ptr(coal_skb)) as *mut rmnet_map_v5_coal_header);
    pskb_pull(coal_skb, (((28u64)) as u32));
    if (!(((*(coal_skb)).len) != 0)) {
        return;
    }
    iph = ((rmnet_map_data_ptr(coal_skb)) as *mut iphdr);
    if ((((iphdr::__bf_get_version(((iph) as *const iphdr))) as i32)) == ((4 as i32))) {
        if (((((*(coal_skb)).len) as u64)) < ((20u64))) {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
        (coal_meta).ip_proto = (((4 as i32)) as u8);
        (coal_meta).ip_len = ((((((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
        (coal_meta).trans_proto = (*(iph)).protocol;
        (coal_meta).ip_header = ((iph) as *mut core::ffi::c_void);
        if (((((((coal_meta).ip_len) as u64)) < ((20u64)))) || ((((*(coal_skb)).len) < ((((coal_meta).ip_len) as u32))))) {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
        if ((((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as i32)) != ((5 as i32))) {
            gro = ((0 as i32)) != 0;
        }
    } else {
        if ((((iphdr::__bf_get_version(((iph) as *const iphdr))) as i32)) == ((6 as i32))) {
            let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
            let mut frag_off: u16 = 0 as u16;
            let mut protocol: u8 = 0 as u8;
            if (((((*(coal_skb)).len) as u64)) < ((40u64))) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
            ip6h = ((iph) as *mut ipv6hdr);
            protocol = (*(ip6h)).nexthdr;
            (coal_meta).ip_proto = (((6 as i32)) as u8);
            (coal_meta).ip_len = ((ipv6_skip_exthdr(((coal_skb) as *const sk_buff), (((40u64)) as i32), (((&raw mut (protocol))) as *mut u8), (((&raw mut (frag_off))) as *mut u16))) as u16);
            (coal_meta).trans_proto = protocol;
            (coal_meta).ip_header = ((ip6h) as *mut core::ffi::c_void);
            if (((((((((coal_meta).ip_len) as i32)) < ((0 as i32)))) || ((((frag_off) as i32)) != 0))) || ((((*(coal_skb)).len) < ((((coal_meta).ip_len) as u32))))) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            } else {
                if (((((coal_meta).ip_len) as u64)) > ((40u64))) {
                    gro = ((0 as i32)) != 0;
                }
            }
        } else {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_ip_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
    }
    if (((((coal_meta).trans_proto) as i32)) == ((6 as i32))) {
        let mut th: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
        if (((((*(coal_skb)).len) as u64)) < ((((((coal_meta).ip_len) as u64)).wrapping_add((20u64))))) {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_trans_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
        th = (((((iph) as *mut u8)).wrapping_offset(((((coal_meta).ip_len) as i32)) as isize)) as *mut tcphdr);
        (coal_meta).trans_len = ((((((tcphdr::__bf_get_doff(((th) as *const tcphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
        (coal_meta).trans_header = ((th) as *mut core::ffi::c_void);
        if (((((((coal_meta).trans_len) as u64)) < ((20u64)))) || ((((*(coal_skb)).len) < ((((((((coal_meta).ip_len) as i32)).wrapping_add((((coal_meta).trans_len) as i32)))) as u32))))) {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_trans_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
    } else {
        if (((((coal_meta).trans_proto) as i32)) == ((17 as i32))) {
            let mut uh: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
            if (((((*(coal_skb)).len) as u64)) < ((((((coal_meta).ip_len) as u64)).wrapping_add((8u64))))) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_trans_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
            uh = (((((iph) as *mut u8)).wrapping_offset(((((coal_meta).ip_len) as i32)) as isize)) as *mut udphdr);
            (coal_meta).trans_len = (((8u64)) as u16);
            (coal_meta).trans_header = ((uh) as *mut core::ffi::c_void);
            if (((((((coal_meta).ip_proto) as i32)) == ((4 as i32)))) && ((!(((*(uh)).check) != 0)))) {
                zero_csum = ((1 as i32)) != 0;
            }
        } else {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_trans_invalid)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return;
        }
    }
    if (((((rmnet_map_v5_csum_buggy(coal_hdr)) as i32)) != 0) && ((!(zero_csum)))) {
        rmnet_map_move_headers(coal_skb);
        if rmnet_map_validate_csum(coal_skb, (((&raw mut (coal_meta))) as *mut rmnet_map_coal_metadata)) {
            sk_buff::__bf_set_ip_summed(((coal_skb) as *mut sk_buff), (((1 as i32)) as u8));
        }
        __skb_queue_tail(list, coal_skb);
        return;
    }
    hlen = (((((((coal_meta).ip_len) as i32)).wrapping_add((((coal_meta).trans_len) as i32)))) as u32);
    {
        nlo = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = nlo; let __nv = (__old).wrapping_add(1); nlo = __nv; __old }; }
            if !(((((nlo) as i32)) < (((rmnet_map_v5_coal_header::__bf_get_num_nlos(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)))) { break '__kf_loop_1; }
            let mut num_packets: u8 = ((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((nlo) as isize))).num_packets;
            if (!((num_packets) != 0)) {
                continue '__kf_loop_1;
            }
            pkt_len = ((((__fswab16(((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((nlo) as isize))).pkt_len)) as i32)) as u16);
            if ((((pkt_len) as u32)) <= (hlen)) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_pkt_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
            { let __old = pkt_len; let __nv = __old.wrapping_sub(((hlen) as u16)); pkt_len = __nv; __nv };
            { let __old = total_data_len; let __nv = __old.wrapping_add(((((pkt_len) as u32)).wrapping_mul(((num_packets) as u32)))); total_data_len = __nv; __nv };
            if ((((hlen).wrapping_add(total_data_len))) > ((*(coal_skb)).len)) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_pkt_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
        }
    }
    if (((((((((gro) as i32)) != 0) && (((((rmnet_map_v5_coal_header::__bf_get_num_nlos(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) == ((1 as i32)))))) && ((((rmnet_map_v5_coal_header::__bf_get_csum_valid(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) != 0))) && ((((((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset(((0 as i32)) as isize))).num_packets) as i32)) != 0)) {
        let mut gro_pkt_len: u16 = ((((__fswab16(((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset(((0 as i32)) as isize))).pkt_len)) as i32)) as u16);
        let mut gro_pkt_count: u8 = ((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset(((0 as i32)) as isize))).num_packets;
        rmnet_map_move_headers(coal_skb);
        sk_buff::__bf_set_ip_summed(((coal_skb) as *mut sk_buff), (((1 as i32)) as u8));
        (coal_meta).data_len = ((((((gro_pkt_len) as u32)).wrapping_sub(hlen))) as u16);
        (coal_meta).pkt_count = gro_pkt_count;
        if (((((coal_meta).pkt_count) as i32)) > ((1 as i32))) {
            rmnet_map_partial_csum(coal_skb, (((&raw mut (coal_meta))) as *mut rmnet_map_coal_metadata));
            rmnet_map_gso_stamp(coal_skb, (((&raw mut (coal_meta))) as *mut rmnet_map_coal_metadata));
        }
        __skb_queue_tail(list, coal_skb);
        return;
    }
    {
        nlo = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = nlo; let __nv = (__old).wrapping_add(1); nlo = __nv; __old }; }
            if !(((((nlo) as i32)) < (((rmnet_map_v5_coal_header::__bf_get_num_nlos(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)))) { break '__kf_loop_2; }
            pkt_len = ((((((((((__fswab16(((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((nlo) as isize))).pkt_len)) as i32)) as u16)) as u32)).wrapping_sub(hlen))) as u16);
            (coal_meta).data_len = pkt_len;
            {
                pkt = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { { { let __old = pkt; let __nv = (__old).wrapping_add(1); pkt = __nv; __old }; { let __old = total_pkt; let __nv = (__old).wrapping_add(1); total_pkt = __nv; __old } }; { let __old = nlo_err_mask; let __nv = (__old >> (((1 as i32)) as u32)); nlo_err_mask = __nv; __nv } }; }
                    if !(((((pkt) as i32)) < (((((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((nlo) as isize))).num_packets) as i32)))) { break '__kf_loop_3; }
                    let mut csum_err: bool = (((nlo_err_mask) & ((((1 as i32)) as u64)))) != 0;
                    if (!(gro)) {
                        (coal_meta).pkt_count = (((1 as i32)) as u8);
                        if csum_err {
                            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_csum_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                        __rmnet_map_segment_coal_skb(coal_skb, (((&raw mut (coal_meta))) as *mut rmnet_map_coal_metadata), list, total_pkt, (!(csum_err)));
                        continue '__kf_loop_3;
                    }
                    if csum_err {
                        { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_csum_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        if (((((gro) as i32)) != 0) && (((((coal_meta).pkt_count) as i32)) != 0)) {
                            __rmnet_map_segment_coal_skb(coal_skb, (((&raw mut (coal_meta))) as *mut rmnet_map_coal_metadata), list, total_pkt, ((1 as i32)) != 0);
                        }
                        (coal_meta).pkt_count = (((1 as i32)) as u8);
                        __rmnet_map_segment_coal_skb(coal_skb, (((&raw mut (coal_meta))) as *mut rmnet_map_coal_metadata), list, total_pkt, ((0 as i32)) != 0);
                    } else {
                        { let __lp = ((&raw mut (coal_meta).pkt_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
            if ((coal_meta).pkt_count) != 0 {
                __rmnet_map_segment_coal_skb(coal_skb, (((&raw mut (coal_meta))) as *mut rmnet_map_coal_metadata), list, total_pkt, ((1 as i32)) != 0);
            }
        }
    }
}

// source line 1195
unsafe extern "C" fn rmnet_map_data_log_close_stats(mut r#priv: *mut rmnet_priv, mut r#type: u8, mut code: u8) {
    let mut stats: *mut rmnet_coal_close_stats = (((&raw mut (((*(r#priv)).stats).coal).close)) as *mut rmnet_coal_close_stats);
    match ((((r#type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).non_coal)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).ip_miss)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).trans_miss)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            match ((((code) as i32)) as i128) {
                0 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_nl)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_pkt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_byte)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_time)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(stats)).hw_evict)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).coal)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1243
unsafe extern "C" fn rmnet_map_data_check_coal_header(mut skb: *mut sk_buff, mut nlo_err_mask: *mut u64) -> i32 {
    let mut coal_hdr: *mut rmnet_map_v5_coal_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_v5_coal_header);
    let mut data: *mut u8 = rmnet_map_data_ptr(skb);
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(skb)).dev) as *const net_device))) as *mut rmnet_priv);
    let mut available: u32 = 0 as u32;
    let mut mask: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    let mut veid: u8 = 0 as u8;
    let mut pkts: u8 = (0 as u8);
    coal_hdr = (((data).wrapping_offset(((4u64)) as isize)) as *mut rmnet_map_v5_coal_header);
    veid = rmnet_map_v5_coal_header::__bf_get_virtual_channel_id(((coal_hdr) as *const rmnet_map_v5_coal_header));
    if ((((((rmnet_map_v5_coal_header::__bf_get_num_nlos(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) == ((0 as i32)))) || (((((rmnet_map_v5_coal_header::__bf_get_num_nlos(((coal_hdr) as *const rmnet_map_v5_coal_header))) as i32)) > ((6 as i32))))) {
        { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_nlo_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((22 as i32)).wrapping_neg();
    }
    available = ((((((__fswab16((*(((data) as *mut rmnet_map_header))).pkt_len)) as i32)) as u16)) as u32);
    if ((((available) as u64)) < ((28u64))) {
        { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_nlo_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            let mut err: u8 = ((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((i) as isize))).csum_error_bitmap;
            let mut pkt: u8 = ((*((((&raw mut (*(coal_hdr)).nl_pairs)) as *mut rmnet_map_v5_nl_pair)).wrapping_offset((i) as isize))).num_packets;
            { let __old = mask; let __nv = (__old | (((((err) as u64)) << (((((8 as i32)).wrapping_mul(i))) as u32)))); mask = __nv; __nv };
            { let __old = pkts; let __nv = __old.wrapping_add(((((pkt) as i32)) as u8)); pkts = __nv; __nv };
            if ((((pkts) as i32)) > ((48 as i32))) {
                { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_hdr_pkt_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_pkts)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((pkts) as u64)); *__lp = __nv; __nv };
    rmnet_map_data_log_close_stats(r#priv, rmnet_map_v5_coal_header::__bf_get_close_type(((coal_hdr) as *const rmnet_map_v5_coal_header)), rmnet_map_v5_coal_header::__bf_get_close_value(((coal_hdr) as *const rmnet_map_v5_coal_header)));
    if ((((veid) as i32)) < ((16 as i32))) {
        { let __lp = ((((((&raw mut (((*(r#priv)).stats).coal).coal_veid)) as *mut u64)).wrapping_offset((veid) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*(nlo_err_mask)) = mask;
    return (0 as i32);
}

// source line 1307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_process_next_hdr_packet(mut skb: *mut sk_buff, mut list: *mut sk_buff_head, mut len: u16) -> i32 {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv((((*(skb)).dev) as *const net_device))) as *mut rmnet_priv);
    let mut nlo_err_mask: u64 = 0 as u64;
    let mut rc: i32 = (0 as i32);
    match ((((rmnet_map_get_next_hdr_type(skb)) as i32)) as i128) {
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (((*(r#priv)).stats).coal).coal_rx)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            rc = rmnet_map_data_check_coal_header(skb, (((&raw mut (nlo_err_mask))) as *mut u64));
            if (rc) != 0 {
                return rc;
            }
            rmnet_map_segment_coal_skb(skb, nlo_err_mask, list);
            if ((skb_peek(((list) as *const sk_buff_head))) != (skb)) {
                consume_skb(skb);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if core::hint::unlikely((!(((((*((*(skb)).dev)).features) & ((1099511627776 as u64)))) != 0))) {
                { let __lp = ((&raw mut ((*(r#priv)).stats).csum_sw)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                if rmnet_map_get_csum_valid(skb) {
                    { let __lp = ((&raw mut ((*(r#priv)).stats).csum_ok)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                } else {
                    { let __lp = ((&raw mut ((*(r#priv)).stats).csum_valid_unset)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
            pskb_pull(skb, (((8 as u64)) as u32));
            rmnet_map_move_headers(skb);
            pskb_trim(skb, ((len) as u32));
            __skb_queue_tail(list, skb);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_tx_agg_skip(mut skb: *mut sk_buff, mut offset: i32) -> i32 {
    let mut packet_start: *mut u8 = ((*(skb)).data).wrapping_offset((offset) as isize);
    let mut is_icmp: i32 = (0 as i32);
    if (((((*(skb)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut ip4h: *mut iphdr = ((packet_start) as *mut iphdr);
        if (((((*(ip4h)).protocol) as i32)) == ((1 as i32))) {
            is_icmp = (1 as i32);
        }
    } else {
        if (((((*(skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            let mut ip6h: *mut ipv6hdr = ((packet_start) as *mut ipv6hdr);
            if (((((*(ip6h)).nexthdr) as i32)) == ((58 as i32))) {
                is_icmp = (1 as i32);
            } else {
                if (((((*(ip6h)).nexthdr) as i32)) == ((44 as i32))) {
                    let mut frag: *mut frag_hdr = (((packet_start).wrapping_offset(((40u64)) as isize)) as *mut frag_hdr);
                    if (((((*(frag)).nexthdr) as i32)) == ((58 as i32))) {
                        is_icmp = (1 as i32);
                    }
                }
            }
        }
    }
    return is_icmp;
}

// source line 1389
unsafe extern "C" fn rmnet_map_flush_tx_packet_work(mut work: *mut work_struct) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut state: *mut rmnet_aggregation_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_aggregation_state);
    state = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_aggregation_state) };
    spin_lock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
    if core::hint::likely((((*(state)).agg_state) == (((115 as i32)).wrapping_neg()))) {
        if core::hint::likely(!((*(state)).agg_skb).is_null()) {
            skb = (*(state)).agg_skb;
            (*(state)).agg_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            (*(state)).agg_count = (0 as u8);
            memset((((((&raw mut (*(state)).agg_time)) as *mut timespec64)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        }
        (*(state)).agg_state = (0 as i32);
    }
    if !(skb).is_null() {
        (((*(state)).send_agg_skb).unwrap_unchecked())(skb);
    }
    spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
}

// source line 1413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_flush_tx_packet_queue(mut t: *mut hrtimer) -> u32 {
    let mut state: *mut rmnet_aggregation_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_aggregation_state);
    state = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_aggregation_state) };
    schedule_work((((&raw mut (*(state)).agg_wq)) as *mut work_struct));
    return (0 as u32);
}

// source line 1423
unsafe extern "C" fn rmnet_map_linearize_copy(mut dst: *mut sk_buff, mut src: *mut sk_buff) {
    let mut linear: u32 = (((*(src)).len).wrapping_sub((*(src)).data_len));
    let mut target: u32 = (*(src)).len;
    let mut src_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    src_buf = (*(src)).data;
    skb_put_data(dst, ((src_buf) as *const core::ffi::c_void), linear);
    { let __old = target; let __nv = __old.wrapping_sub(linear); target = __nv; __nv };
    skb = src;
    '__kf_loop_1: while (target) != 0 {
        let mut i: u32 = (0 as u32);
        let mut non_linear: u32 = (0 as u32);
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags) as u32)))) { break '__kf_loop_2; }
                non_linear = skb_frag_size((((((((((&raw mut (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag)).wrapping_offset((i) as isize))) as *mut skb_frag)) as *const skb_frag));
                src_buf = ((skb_frag_address((((((((((&raw mut (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag)).wrapping_offset((i) as isize))) as *mut skb_frag)) as *const skb_frag))) as *mut u8);
                skb_put_data(dst, ((src_buf) as *const core::ffi::c_void), non_linear);
                { let __old = target; let __nv = __old.wrapping_sub(non_linear); target = __nv; __nv };
            }
        }
        if !((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list).is_null() {
            skb = (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frag_list;
            continue '__kf_loop_1;
        }
        if !((*(skb)).next).is_null() {
            skb = (*(skb)).next;
        }
    }
}

// source line 1456
unsafe extern "C" fn rmnet_free_agg_pages(mut state: *mut rmnet_aggregation_state) {
    let mut agg_page: *mut rmnet_agg_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_agg_page);
    let mut idx: *mut rmnet_agg_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_agg_page);
    {
        { { let __v: *mut rmnet_agg_page = { {
}
((((((((*((((&raw mut (*(state)).agg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_agg_page) }; agg_page = __v; __v }; { let __v: *mut rmnet_agg_page = { {
}
(((((((((*(agg_page)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_agg_page) }; idx = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_agg_page = idx; agg_page = __v; __v }; { let __v: *mut rmnet_agg_page = { {
}
(((((((((*(idx)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_agg_page) }; idx = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(agg_page)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(state)).agg_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(agg_page)).list)) as *mut list_head));
            rmnet_mem_put_page_entry((*(agg_page)).page);
            kfree(((agg_page) as *const core::ffi::c_void));
        }
    }
    (*(state)).agg_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_agg_page);
}

// source line 1469
unsafe extern "C" fn rmnet_get_agg_pages(mut state: *mut rmnet_aggregation_state) -> *mut page {
    let mut agg_page: *mut rmnet_agg_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_agg_page);
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut pageorder: i32 = 0 as i32;
    '__lbl_alloc: {
        page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
        i = (0 as i32);
        pageorder = (2 as i32);
        if (!((((((((*(state)).params).agg_features) as u64)) & ((1 as u64)))) != 0)) {
            break '__lbl_alloc;
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                agg_page = (*(state)).agg_head;
                if core::hint::unlikely((!(!(agg_page).is_null()))) {
                    break '__kf_loop_1;
                }
                if ((page_ref_count((((*(agg_page)).page) as *const page))) == ((1 as i32))) {
                    page = (*(agg_page)).page;
                    page_ref_inc((*(agg_page)).page);
                    { let __lp = ((&raw mut (*((*(state)).stats)).ul_agg_reuse)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    (*(state)).agg_head = { {
}
(((((((((*(agg_page)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_agg_page) };
                    break '__kf_loop_1;
                }
                (*(state)).agg_head = { {
}
(((((((((*(agg_page)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_agg_page) };
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
            if !(((i) <= ((5 as i32)))) { break '__kf_loop_1; }
        }
    } // label: alloc
    if (!(!(page).is_null())) {
        page = rmnet_mem_get_pages_entry((2080 as u32), (((*(state)).agg_size_order) as u32), (((&raw mut (rc))) as *mut i32), (((&raw mut (pageorder))) as *mut i32), (((2 as i32)) as u32));
        { let __lp = ((&raw mut (*((*(state)).stats)).ul_agg_alloc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return page;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut page)
}

// source line 1510
unsafe extern "C" fn __rmnet_alloc_agg_pages(mut state: *mut rmnet_aggregation_state) -> *mut rmnet_agg_page {
    let mut agg_page: *mut rmnet_agg_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_agg_page);
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut rc: i32 = 0 as i32;
    let mut pageorder: i32 = (2 as i32);
    agg_page = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_agg_page);
    if (!(!(agg_page).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_agg_page);
    }
    page = rmnet_mem_get_pages_entry((2080 as u32), (((*(state)).agg_size_order) as u32), (((&raw mut (rc))) as *mut i32), (((&raw mut (pageorder))) as *mut i32), (((2 as i32)) as u32));
    if (!(!(page).is_null())) {
        kfree(((agg_page) as *const core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_agg_page);
    }
    (*(agg_page)).page = page;
    INIT_LIST_HEAD((((&raw mut (*(agg_page)).list)) as *mut list_head));
    return agg_page;
}

// source line 1535
unsafe extern "C" fn rmnet_alloc_agg_pages(mut state: *mut rmnet_aggregation_state) {
    let mut agg_page: *mut rmnet_agg_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_agg_page);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((384 as i32)))) { break '__kf_loop_1; }
            agg_page = __rmnet_alloc_agg_pages(state);
            if !(agg_page).is_null() {
                list_add_tail((((&raw mut (*(agg_page)).list)) as *mut list_head), (((&raw mut (*(state)).agg_list)) as *mut list_head));
            }
        }
    }
    (*(state)).agg_head = { let mut head__: *mut list_head = (((&raw mut (*(state)).agg_list)) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_agg_page) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_agg_page) }) };
}

// source line 1552
unsafe extern "C" fn rmnet_map_build_skb(mut state: *mut rmnet_aggregation_state) -> *mut sk_buff {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut size: u32 = 0 as u32;
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    page = rmnet_get_agg_pages(state);
    if (!(!(page).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    vaddr = lowmem_page_address(((page) as *const page));
    size = (((((4096 as u64)) << (((((*(state)).agg_size_order) as i32)) as u32))) as u32);
    skb = build_skb(vaddr, size);
    if (!(!(skb).is_null())) {
        put_page(page);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    return skb;
}

// source line 1575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_send_agg_skb(mut state: *mut rmnet_aggregation_state) {
    let mut agg_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (!(!((*(state)).agg_skb).is_null())) {
        spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
        return;
    }
    agg_skb = (*(state)).agg_skb;
    (*(state)).agg_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (*(state)).agg_count = (0 as u8);
    memset((((((&raw mut (*(state)).agg_time)) as *mut timespec64)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (*(state)).agg_state = (0 as i32);
    (((*(state)).send_agg_skb).unwrap_unchecked())(agg_skb);
    spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
    hrtimer_cancel((((&raw mut (*(state)).hrtimer)) as *mut hrtimer));
}

// source line 1595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_tx_aggregate(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut low_latency: bool) {
    let mut state: *mut rmnet_aggregation_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_aggregation_state);
    let mut diff: timespec64 = core::mem::zeroed::<timespec64>();
    let mut last: timespec64 = core::mem::zeroed::<timespec64>();
    let mut size: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                state = (((((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset(((if (((low_latency) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as isize))) as *mut rmnet_aggregation_state);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: new_packet
            1 => {
                spin_lock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
                memcpy((((((&raw mut (last))) as *mut timespec64)) as *mut core::ffi::c_void), (((((&raw mut (*(state)).agg_last)) as *mut timespec64)) as *const core::ffi::c_void), (16u64));
                ktime_get_real_ts64((((&raw mut (*(state)).agg_last)) as *mut timespec64));
                if ((((((((*(port)).data_format) as u64)) & ((268435456 as u64)))) != 0) && ((((((*(skb)).priority) == ((((14286874 as i32)) as u32)))) || ((((((((*(skb)).priority) >> (((16 as i32)) as u32))) == ((((39789 as i32)) as u32)))) && (((((*(skb)).priority) & ((((512 as i32)) as u32)))) != 0)))))) {
                    rmnet_map_send_agg_skb(state);
                    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
                    (((*(state)).send_agg_skb).unwrap_unchecked())(skb);
                    return;
                }
                if (!(!((*(state)).agg_skb).is_null())) {
                    diff = timespec64_sub((*(state)).agg_last, last);
                    size = ((((((((*(state)).params).agg_size) as u32)).wrapping_sub((*(skb)).len))) as i32);
                    if (((((((diff).tv_sec) > ((0 as i64)))) || ((((diff).tv_nsec) > (rmnet_agg_bypass_time))))) || (((size) <= ((0 as i32))))) {
                        (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
                        (((*(state)).send_agg_skb).unwrap_unchecked())(skb);
                        spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
                        return;
                    }
                    (*(state)).agg_skb = rmnet_map_build_skb(state);
                    if (!(!((*(state)).agg_skb).is_null())) {
                        (*(state)).agg_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                        (*(state)).agg_count = (0 as u8);
                        memset((((((&raw mut (*(state)).agg_time)) as *mut timespec64)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                        (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
                        (((*(state)).send_agg_skb).unwrap_unchecked())(skb);
                        spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
                        return;
                    }
                    rmnet_map_linearize_copy((*(state)).agg_skb, skb);
                    (*((*(state)).agg_skb)).dev = (*(skb)).dev;
                    (*((*(state)).agg_skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
                    (*(state)).agg_count = (((1 as i32)) as u8);
                    ktime_get_real_ts64((((&raw mut (*(state)).agg_time)) as *mut timespec64));
                    dev_consume_skb_any(skb);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                diff = timespec64_sub((*(state)).agg_last, (*(state)).agg_time);
                size = skb_tailroom((((*(state)).agg_skb) as *const sk_buff));
                if (((((((((*(skb)).len) > (((size) as u32)))) || ((((((*(state)).agg_count) as i32)) >= (((((*(state)).params).agg_count) as i32)))))) || ((((diff).tv_sec) > ((0 as i64)))))) || ((((diff).tv_nsec) > (rmnet_agg_time_limit)))) {
                    rmnet_map_send_agg_skb(state);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                rmnet_map_linearize_copy((*(state)).agg_skb, skb);
                { let __lp = ((&raw mut (*(state)).agg_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                dev_consume_skb_any(skb);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: schedule
            2 => {
                if (((*(state)).agg_state) != (((115 as i32)).wrapping_neg())) {
                    (*(state)).agg_state = ((115 as i32)).wrapping_neg();
                    hrtimer_start((((&raw mut (*(state)).hrtimer)) as *mut hrtimer), ns_to_ktime(((((*(state)).params).agg_time) as u64)), (((1 as i32)) as u32));
                }
                spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_update_ul_agg_config(mut state: *mut rmnet_aggregation_state, mut size: u16, mut count: u8, mut features: u8, mut time: u32) {
    '__lbl_done: {
        spin_lock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
        ((*(state)).params).agg_count = count;
        ((*(state)).params).agg_time = time;
        ((*(state)).params).agg_size = size;
        ((*(state)).params).agg_features = features;
        rmnet_free_agg_pages(state);
        if ((((size) as u64)) < ((4096 as u64))) {
            break '__lbl_done;
        }
        (*(state)).agg_size_order = ((get_order(((size) as u64))) as u8);
        size = (((((4096 as u64)) << (((((*(state)).agg_size_order) as i32)) as u32))) as u16);
        { let __old = size; let __nv = __old.wrapping_sub((((320 as u64)) as u16)); size = __nv; __nv };
        ((*(state)).params).agg_size = size;
        if ((((((*(state)).params).agg_features) as u64)) == ((1 as u64))) {
            rmnet_alloc_agg_pages(state);
        }
    } // label: done
    spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
}

// source line 1708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_tx_aggregate_init(mut port: *mut rmnet_port) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut state: *mut rmnet_aggregation_state = (((((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset((i) as isize))) as *mut rmnet_aggregation_state);
            {
                spinlock_check((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
                (*((((&raw mut (*(state)).agg_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            INIT_LIST_HEAD((((&raw mut (*(state)).agg_list)) as *mut list_head));
            hrtimer_setup((((&raw mut (*(state)).hrtimer)) as *mut hrtimer), Some(rmnet_map_flush_tx_packet_queue), (1 as i32), (((1 as i32)) as u32));
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                {
                    __init_work((((&raw mut (*(state)).agg_wq)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(state)).agg_wq)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(state)).agg_wq)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(state)).agg_wq)) as *mut work_struct))).func = Some(rmnet_map_flush_tx_packet_work);
                }
            }
            (*(state)).stats = (((&raw mut ((*(port)).stats).agg)) as *mut rmnet_agg_stats);
            rmnet_map_update_ul_agg_config(state, (((4095 as u64)) as u16), (((20 as i32)) as u8), (0 as u8), (((3000000 as i32)) as u32));
        }
    }
    ((*((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset(((0 as i32)) as isize))).send_agg_skb = Some(dev_queue_xmit);
    ((*((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset(((1 as i32)) as isize))).send_agg_skb = Some(rmnet_ll_send_skb);
}

// source line 1737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_tx_aggregate_exit(mut port: *mut rmnet_port) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut state: *mut rmnet_aggregation_state = (((((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset((i) as isize))) as *mut rmnet_aggregation_state);
            hrtimer_cancel((((&raw mut (*(state)).hrtimer)) as *mut hrtimer));
            cancel_work_sync((((&raw mut (*(state)).agg_wq)) as *mut work_struct));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
            let mut state: *mut rmnet_aggregation_state = (((((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset((i) as isize))) as *mut rmnet_aggregation_state);
            spin_lock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
            if (((*(state)).agg_state) == (((115 as i32)).wrapping_neg())) {
                if !((*(state)).agg_skb).is_null() {
                    kfree_skb((*(state)).agg_skb);
                    (*(state)).agg_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    (*(state)).agg_count = (0 as u8);
                    memset((((((&raw mut (*(state)).agg_time)) as *mut timespec64)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                }
                (*(state)).agg_state = (0 as i32);
            }
            rmnet_free_agg_pages(state);
            spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
        }
    }
}

// source line 1769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_tx_qmap_cmd(mut qmap_skb: *mut sk_buff, mut ch: u8, mut flush: bool) {
    let mut state: *mut rmnet_aggregation_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_aggregation_state);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut agg_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__lbl_send: {
        if core::hint::unlikely(((((ch) as i32)) >= ((2 as i32)))) {
            ch = (0 as u8);
        }
        port = rmnet_get_port((*(qmap_skb)).dev);
        if (!(!(port).is_null())) {
            kfree_skb(qmap_skb);
            return;
        }
        state = (((((((&raw mut (*(port)).agg_state)) as *mut rmnet_aggregation_state)).wrapping_offset((ch) as isize))) as *mut rmnet_aggregation_state);
        if (!(flush)) {
            break '__lbl_send;
        }
        if (!(((((((*(port)).data_format) as u64)) & ((2147483648 as u64)))) != 0)) {
            break '__lbl_send;
        }
        spin_lock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
        if !((*(state)).agg_skb).is_null() {
            agg_skb = (*(state)).agg_skb;
            (*(state)).agg_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            (*(state)).agg_count = (0 as u8);
            memset((((((&raw mut (*(state)).agg_time)) as *mut timespec64)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (*(state)).agg_state = (0 as i32);
            (((*(state)).send_agg_skb).unwrap_unchecked())(agg_skb);
            spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
            hrtimer_cancel((((&raw mut (*(state)).hrtimer)) as *mut hrtimer));
        } else {
            spin_unlock_bh((((&raw mut (*(state)).agg_lock)) as *mut spinlock));
        }
    } // label: send
    (((*(state)).send_agg_skb).unwrap_unchecked())(qmap_skb);
}

// source line 1810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_map_add_tso_header(mut skb: *mut sk_buff, mut port: *mut rmnet_port, mut orig_dev: *mut net_device) -> i32 {
    let mut r#priv: *mut rmnet_priv = ((netdev_priv(((orig_dev) as *const net_device))) as *mut rmnet_priv);
    let mut ul_header: *mut rmnet_map_v5_tso_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_v5_tso_header);
    if (!(((((*(orig_dev)).features) & ((8591835136 as u64)))) != 0)) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).tso_arriv_errs)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((22 as i32)).wrapping_neg();
    }
    ul_header = ((skb_push(skb, (((4u64)) as u32))) as *mut rmnet_map_v5_tso_header);
    memset(((ul_header) as *mut core::ffi::c_void), (0 as i32), (4u64));
    rmnet_map_v5_tso_header::__bf_set_header_type(((ul_header) as *mut rmnet_map_v5_tso_header), (((3 as i32)) as u8));
    if ((((((*(port)).data_format) as u64)) & ((268435456 as u64)))) != 0 {
        rmnet_map_v5_check_priority(skb, orig_dev, ((ul_header) as *mut rmnet_map_v5_csum_header), ((1 as i32)) != 0);
    }
    (*(ul_header)).segment_size = ((((__fswab16((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size)) as i32)) as u16);
    if ((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_type) & ((((1073741824 as i32)) as u32)))) != 0 {
        rmnet_map_v5_tso_header::__bf_set_ip_id_cfg(((ul_header) as *mut rmnet_map_v5_tso_header), (((1 as i32)) as u8));
    }
    sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (0 as u8));
    (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size = (0 as u16);
    (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_segs = (0 as u16);
    (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_type = (0 as u32);
    { let __lp = ((&raw mut ((*(r#priv)).stats).tso_pkts)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

