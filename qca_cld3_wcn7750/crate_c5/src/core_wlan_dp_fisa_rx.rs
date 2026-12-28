// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_fisa_rx
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fisa_rx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 104
unsafe extern "C" fn hex_dump_skb_data(mut nbuf: *mut sk_buff, mut dump: bool) {
}

// source line 108
unsafe extern "C" fn dump_tlvs(mut hal_soc_hdl: *mut hal_soc_handle, mut buf: *mut u8, mut dbg_level: u8) {
}

// source line 133
unsafe extern "C" fn dp_fisa_record_pkt(mut fisa_flow: *mut dp_fisa_rx_sw_ft, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut tlv_size: u16) {
}

// source line 141
#[inline(always)]
unsafe extern "C" fn dp_fisa_rx_get_dp_intf_for_vdev(mut vdev: *mut dp_vdev) -> *mut wlan_dp_intf {
    let mut dp_link: *mut wlan_dp_link = (((*(vdev)).osif_vdev) as *mut wlan_dp_link);
    return (*(dp_link)).dp_intf;
}

// source line 152
#[inline(always)]
unsafe extern "C" fn dp_rx_is_route_to_latency_sensitive_reo_enabled(mut vdev: *mut dp_vdev) -> bool {
    let mut dp_intf: *mut wlan_dp_intf = dp_fisa_rx_get_dp_intf_for_vdev(vdev);
    return (*(dp_intf)).route_to_latency_sensitive_reo;
}

// source line 162
#[inline(always)]
unsafe extern "C" fn dp_rx_override_latency_sensitive_reo(mut vdev: *mut dp_vdev, mut elem: *mut dp_fisa_rx_fst_update_elem) {
    if dp_rx_is_route_to_latency_sensitive_reo_enabled(vdev) {
        (*(elem)).reo_id = (((7 as i32)) as u8);
        (*(elem)).reo_dest_indication = (((10 as i32)) as u32);
    }
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_is_ring_latency_sensitive_reo(mut ring_id: u8) -> bool {
    return ((((ring_id) as i32)) == ((7 as i32)));
}

// source line 200
#[inline(always)]
unsafe extern "C" fn dp_fisa_update_flow_balance_stats(mut fisa_flow: *mut dp_fisa_rx_sw_ft, mut dp_ctx: *mut wlan_dp_psoc_context) {
    if (!(wlan_dp_fb_enabled(dp_ctx))) {
        return;
    }
    (*(fisa_flow)).last_pkt_rcvd_time = qdf_sched_clock();
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fisa_calc_flow_stats_avg(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut rx_fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut sw_ft_base: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut cur_time_ns: u64 = 0 as u64;
    let mut time_ns: u64 = 0 as u64;
    let mut flow_init_time_ns: u64 = 0 as u64;
    let mut last_pkt_rcvd_time_ns: u64 = 0 as u64;
    let mut pkts_per_sec: u64 = 0 as u64;
    let mut num_pkts: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    if (((!(wlan_dp_fb_enabled(dp_ctx)))) || ((!(!(rx_fst).is_null())))) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(rx_fst)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_calc_flow_stats_avg\0".as_ptr()) as *const u8));
    sw_ft_base = (((*(rx_fst)).base) as *mut dp_fisa_rx_sw_ft);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_fst)).max_entries) as i32)))) { break '__kf_loop_1; }
            sw_ft_entry = ((((sw_ft_base).wrapping_offset((i) as isize))) as *mut dp_fisa_rx_sw_ft);
            if (((!(((*(sw_ft_entry)).is_populated) != 0))) || ((((dp_rx_is_ring_latency_sensitive_reo((*(sw_ft_entry)).napi_id)) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            cur_time_ns = qdf_sched_clock();
            flow_init_time_ns = ((cur_time_ns).wrapping_sub((*(sw_ft_entry)).flow_init_ts));
            last_pkt_rcvd_time_ns = ((cur_time_ns).wrapping_sub((*(sw_ft_entry)).last_pkt_rcvd_time));
            if ((((flow_init_time_ns) < ((((1000000000 as i32)) as u64)))) || (((last_pkt_rcvd_time_ns) > ((((1000000000 as i32)) as u64))))) {
                (*(sw_ft_entry)).elig_for_balance = ((0 as i32)) != 0;
                (*(sw_ft_entry)).num_pkts = (*(sw_ft_entry)).num_pkts_prev;
                (*(sw_ft_entry)).last_avg_cal_time = cur_time_ns;
                continue '__kf_loop_1;
            }
            (*(sw_ft_entry)).elig_for_balance = ((1 as i32)) != 0;
            if (!(((*(sw_ft_entry)).num_pkts_prev) != 0)) {
                (*(sw_ft_entry)).num_pkts_prev = (*(sw_ft_entry)).num_pkts;
                (*(sw_ft_entry)).last_avg_cal_time = cur_time_ns;
                continue '__kf_loop_1;
            } else {
                num_pkts = (((*(sw_ft_entry)).num_pkts).wrapping_sub((*(sw_ft_entry)).num_pkts_prev));
                (*(sw_ft_entry)).num_pkts_prev = (*(sw_ft_entry)).num_pkts;
                time_ns = ((cur_time_ns).wrapping_sub((*(sw_ft_entry)).last_avg_cal_time));
                pkts_per_sec = { let __a: u64 = ((num_pkts).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = time_ns; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if (!(((*(sw_ft_entry)).avg_pkts_per_sec) != 0)) {
                    (*(sw_ft_entry)).avg_pkts_per_sec = ((pkts_per_sec) as u32);
                } else {
                    (*(sw_ft_entry)).avg_pkts_per_sec = (((((({ let __a: u32 = (((*(sw_ft_entry)).avg_pkts_per_sec).wrapping_mul((((25 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)).wrapping_add({ let __a: u64 = ((pkts_per_sec).wrapping_mul((((75 as i32)) as u64))); let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
                }
                (*(sw_ft_entry)).last_avg_cal_time = cur_time_ns;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(rx_fst)).dp_rx_fst_lock)) as *mut qdf_spinlock));
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fisa_flow_balance_build_flow_map_tbl(mut dp_ctx: *mut wlan_dp_psoc_context, mut map_tbl: *mut wlan_dp_rx_ring_fm_tbl, mut total_flow_avg_pkts: *mut u32, mut total_num_flows: *mut u32) {
    let mut rx_fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut sw_ft_base: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut ring: *mut wlan_dp_rx_ring_fm_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_rx_ring_fm_tbl);
    let mut flow: *mut wlan_dp_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_flow);
    let mut i: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (*(rx_fst)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_flow_balance_build_flow_map_tbl\0".as_ptr()) as *const u8));
    sw_ft_base = (((*(rx_fst)).base) as *mut dp_fisa_rx_sw_ft);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_fst)).max_entries) as i32)))) { break '__kf_loop_1; }
            sw_ft_entry = ((((sw_ft_base).wrapping_offset((i) as isize))) as *mut dp_fisa_rx_sw_ft);
            if (((!(((*(sw_ft_entry)).is_populated) != 0))) || ((!((*(sw_ft_entry)).elig_for_balance)))) {
                continue '__kf_loop_1;
            }
            if (((((*(sw_ft_entry)).napi_id) as i32)) >= ((8 as i32))) {
                continue '__kf_loop_1;
            }
            ring = ((((map_tbl).wrapping_offset(((*(sw_ft_entry)).napi_id) as isize))) as *mut wlan_dp_rx_ring_fm_tbl);
            flow = (((((*(ring)).flow_list).wrapping_offset(((*(ring)).num_flows) as isize))) as *mut wlan_dp_flow);
            (*(flow)).flow_id = (((*(sw_ft_entry)).flow_id) as u16);
            (*(flow)).avg_pkt_cnt = (*(sw_ft_entry)).avg_pkts_per_sec;
            { let __lp = ((&raw mut (*(ring)).total_avg_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sw_ft_entry)).avg_pkts_per_sec); *__lp = __nv; __nv };
            (*(ring)).ring_id = (*(sw_ft_entry)).napi_id;
            { let __lp = ((&raw mut (*(ring)).num_flows)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = (total_flow_avg_pkts) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sw_ft_entry)).avg_pkts_per_sec); *__lp = __nv; __nv };
            { let __lp = (total_num_flows) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(rx_fst)).dp_rx_fst_lock)) as *mut qdf_spinlock));
}

// source line 348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fisa_update_fst_table(mut dp_ctx: *mut wlan_dp_psoc_context, mut migrate_list: *mut wlan_dp_mig_flow, mut mig_flow_cnt: u32) {
    let mut rx_fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut sw_ft_base: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut flow_details: *mut wlan_dp_mig_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_mig_flow);
    let mut i: i32 = 0 as i32;
    let mut flow_index: u16 = 0 as u16;
    sw_ft_base = (((*(rx_fst)).base) as *mut dp_fisa_rx_sw_ft);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (mig_flow_cnt))) { break '__kf_loop_1; }
            flow_details = ((((migrate_list).wrapping_offset((i) as isize))) as *mut wlan_dp_mig_flow);
            flow_index = (*(flow_details)).flow_id;
            sw_ft_entry = ((((sw_ft_base).wrapping_offset((flow_index) as isize))) as *mut dp_fisa_rx_sw_ft);
            (*(sw_ft_entry)).is_mig = ((1 as i32)) != 0;
            (*(sw_ft_entry)).prev_napi_id = (*(sw_ft_entry)).napi_id;
            (*(sw_ft_entry)).napi_id = (*(flow_details)).napi_id;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: moving flow %d from napi_id%d to napi_id%d\0".as_ptr()) as *const u8), ((b"dp_fisa_update_fst_table\0".as_ptr()) as *const u8), (*(sw_ft_entry)).flow_id, (((*(sw_ft_entry)).prev_napi_id) as i32), (((*(sw_ft_entry)).napi_id) as i32));
            if (((((*(flow_details)).napi_id) as i32)) > ((3 as i32))) {
                (*(sw_ft_entry)).reo_dest_indication = (((((((16 as i32)).wrapping_add((((*(flow_details)).napi_id) as i32)))).wrapping_sub((1 as i32)))) as u32);
            } else {
                (*(sw_ft_entry)).reo_dest_indication = (((((16 as i32)).wrapping_add((((*(flow_details)).napi_id) as i32)))) as u32);
            }
            hal_rx_flow_cmem_update_reo_dst_ind((((*(dp_ctx)).hal_soc) as *mut hal_soc_handle), (*(rx_fst)).cmem_ba, ((flow_index) as u32), (((*(sw_ft_entry)).reo_dest_indication) as u8));
        }
    }
    if ((((((*(rx_fst)).fse_cache_flush_allow) as i32)) != 0) && (((qdf_atomic_inc_return((((&raw mut (*(rx_fst)).fse_cache_flush_posted)) as *mut atomic_t))) == ((1 as i32))))) {
        qdf_timer_start((((&raw mut (*(rx_fst)).fse_cache_flush_timer)) as *mut __qdf_timer_t), (5 as i32));
    }
}

// source line 410
#[inline(always)]
unsafe extern "C" fn wlan_dp_nbuf_skip_rx_pkt_tlv(mut dp_ctx: *mut wlan_dp_psoc_context, mut rx_fst: *mut dp_rx_fst, mut nbuf: *mut sk_buff) {
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut l2_hdr_offset: u32 = 0 as u32;
    rx_tlv_hdr = qdf_nbuf_data(nbuf);
    l2_hdr_offset = hal_rx_msdu_end_l3_hdr_padding_get((((*(dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr);
    qdf_nbuf_pull_head(nbuf, (((((((*(rx_fst)).rx_pkt_tlv_size) as u32)).wrapping_add(l2_hdr_offset))) as u64));
}

// source line 423
unsafe extern "C" fn dp_rx_fisa_should_bypass(mut flow_tuple_info: *mut cdp_rx_flow_tuple_info) -> bool {
    if (((((((*(flow_tuple_info)).dest_port) as i32)) == ((53 as i32)))) || ((((((*(flow_tuple_info)).src_port) as i32)) == ((53 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 433
unsafe extern "C" fn dp_fisa_is_ipsec_connection(mut flow_tuple_info: *mut cdp_rx_flow_tuple_info) -> bool {
    if (((((((((((*(flow_tuple_info)).dest_port) as i32)) == ((500 as i32)))) || ((((((*(flow_tuple_info)).dest_port) as i32)) == ((4500 as i32)))))) || ((((((*(flow_tuple_info)).src_port) as i32)) == ((500 as i32)))))) || ((((((*(flow_tuple_info)).src_port) as i32)) == ((4500 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 454
unsafe extern "C" fn wlan_dp_get_flow_tuple_from_nbuf(mut dp_ctx: *mut wlan_dp_psoc_context, mut flow_tuple_info: *mut cdp_rx_flow_tuple_info, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8) {
    let mut rx_fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut iph: *mut qdf_net_iphdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_net_iphdr_t);
    let mut tcph: *mut qdf_net_tcphdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_net_tcphdr_t);
    let mut ip_hdr_offset: u32 = 0 as u32;
    let mut tcp_hdr_offset: u32 = 0 as u32;
    let mut l2_hdr_offset: u32 = hal_rx_msdu_end_l3_hdr_padding_get((((*(dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr);
    hal_rx_get_l3_l4_offsets((((*(dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr, (((&raw mut (ip_hdr_offset))) as *mut u32), (((&raw mut (tcp_hdr_offset))) as *mut u32));
    (*(flow_tuple_info)).tuple_populated = (((1 as i32)) as u8);
    qdf_nbuf_pull_head(nbuf, (((((((*(rx_fst)).rx_pkt_tlv_size) as u32)).wrapping_add(l2_hdr_offset))) as u64));
    iph = (((qdf_nbuf_data(nbuf)).wrapping_offset((ip_hdr_offset) as isize)) as *mut qdf_net_iphdr_t);
    tcph = ((((qdf_nbuf_data(nbuf)).wrapping_offset((ip_hdr_offset) as isize)).wrapping_offset((tcp_hdr_offset) as isize)) as *mut qdf_net_tcphdr_t);
    (*(flow_tuple_info)).dest_ip_31_0 = __fswab32((*(iph)).ip_daddr);
    (*(flow_tuple_info)).dest_ip_63_32 = (0 as u32);
    (*(flow_tuple_info)).dest_ip_95_64 = (0 as u32);
    (*(flow_tuple_info)).dest_ip_127_96 = (0 as u32);
    (*(flow_tuple_info)).src_ip_31_0 = __fswab32((*(iph)).ip_saddr);
    (*(flow_tuple_info)).src_ip_63_32 = (0 as u32);
    (*(flow_tuple_info)).src_ip_95_64 = (0 as u32);
    (*(flow_tuple_info)).src_ip_127_96 = (0 as u32);
    (*(flow_tuple_info)).dest_port = ((((__fswab16((*(tcph)).dest)) as i32)) as u16);
    (*(flow_tuple_info)).src_port = ((((__fswab16((*(tcph)).source)) as i32)) as u16);
    if (((((dp_fisa_is_ipsec_connection(flow_tuple_info)) as i32)) != 0) || ((((__anon_rec_32cab81bb447::__bf_get_tcp_proto((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) != 0)) {
        (*(flow_tuple_info)).is_exception = (((1 as i32)) as u8);
    } else {
        (*(flow_tuple_info)).is_exception = (0 as u8);
    }
    (*(flow_tuple_info)).bypass_fisa = dp_rx_fisa_should_bypass(flow_tuple_info);
    (*(flow_tuple_info)).l4_protocol = (((*(iph)).ip_proto) as u16);
    qdf_nbuf_push_head(nbuf, (((((((*(rx_fst)).rx_pkt_tlv_size) as u32)).wrapping_add(l2_hdr_offset))) as u64));
}

// source line 520
unsafe extern "C" fn dp_rx_fisa_setup_hw_fse(mut fisa_hdl: *mut dp_rx_fst, mut hashed_flow_idx: u32, mut rx_flow_info: *mut cdp_rx_flow_tuple_info, mut flow_steer_info: u32) -> *mut core::ffi::c_void {
    let mut flow: hal_rx_flow = core::mem::zeroed::<hal_rx_flow>();
    let mut hw_fse: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (flow).reo_destination_indication = ((flow_steer_info) as u8);
    (flow).fse_metadata = (3735928559 as u32);
    ((flow).tuple_info).dest_ip_127_96 = (*(rx_flow_info)).dest_ip_127_96;
    ((flow).tuple_info).dest_ip_95_64 = (*(rx_flow_info)).dest_ip_95_64;
    ((flow).tuple_info).dest_ip_63_32 = (*(rx_flow_info)).dest_ip_63_32;
    ((flow).tuple_info).dest_ip_31_0 = (*(rx_flow_info)).dest_ip_31_0;
    ((flow).tuple_info).src_ip_127_96 = (*(rx_flow_info)).src_ip_127_96;
    ((flow).tuple_info).src_ip_95_64 = (*(rx_flow_info)).src_ip_95_64;
    ((flow).tuple_info).src_ip_63_32 = (*(rx_flow_info)).src_ip_63_32;
    ((flow).tuple_info).src_ip_31_0 = (*(rx_flow_info)).src_ip_31_0;
    ((flow).tuple_info).dest_port = (*(rx_flow_info)).dest_port;
    ((flow).tuple_info).src_port = (*(rx_flow_info)).src_port;
    ((flow).tuple_info).l4_protocol = (*(rx_flow_info)).l4_protocol;
    (flow).reo_destination_handler = (0 as u8);
    hw_fse = hal_rx_flow_setup_fse((((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle), (*(fisa_hdl)).hal_rx_fst, hashed_flow_idx, (((&raw mut (flow))) as *mut hal_rx_flow));
    return hw_fse;
}

// source line 635
#[inline(always)]
unsafe extern "C" fn dp_rx_fisa_acquire_ft_lock(mut fisa_hdl: *mut dp_rx_fst, mut reo_id: u8) {
    if (*(fisa_hdl)).flow_deletion_supported {
        qdf_spin_lock_bh((((((((&raw mut (*(fisa_hdl)).dp_rx_sw_ft_lock)) as *mut qdf_spinlock)).wrapping_offset((reo_id) as isize))) as *mut qdf_spinlock), ((b"dp_rx_fisa_acquire_ft_lock\0".as_ptr()) as *const u8));
    }
}

// source line 649
#[inline(always)]
unsafe extern "C" fn dp_rx_fisa_release_ft_lock(mut fisa_hdl: *mut dp_rx_fst, mut reo_id: u8) {
    if (*(fisa_hdl)).flow_deletion_supported {
        qdf_spin_unlock_bh((((((((&raw mut (*(fisa_hdl)).dp_rx_sw_ft_lock)) as *mut qdf_spinlock)).wrapping_offset((reo_id) as isize))) as *mut qdf_spinlock));
    }
}

// source line 666
unsafe extern "C" fn dp_rx_fisa_setup_cmem_fse(mut fisa_hdl: *mut dp_rx_fst, mut hashed_flow_idx: u32, mut rx_flow_info: *mut cdp_rx_flow_tuple_info, mut flow_steer_info: u32) -> u32 {
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut flow: hal_rx_flow = core::mem::zeroed::<hal_rx_flow>();
    sw_ft_entry = (((((((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft)).wrapping_offset((hashed_flow_idx) as isize))) as *mut dp_fisa_rx_sw_ft);
    (*(sw_ft_entry)).metadata = { let __lp = ((&raw mut (*(fisa_hdl)).meta_counter)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    (flow).reo_destination_indication = ((flow_steer_info) as u8);
    (flow).fse_metadata = (*(sw_ft_entry)).metadata;
    ((flow).tuple_info).dest_ip_127_96 = (*(rx_flow_info)).dest_ip_127_96;
    ((flow).tuple_info).dest_ip_95_64 = (*(rx_flow_info)).dest_ip_95_64;
    ((flow).tuple_info).dest_ip_63_32 = (*(rx_flow_info)).dest_ip_63_32;
    ((flow).tuple_info).dest_ip_31_0 = (*(rx_flow_info)).dest_ip_31_0;
    ((flow).tuple_info).src_ip_127_96 = (*(rx_flow_info)).src_ip_127_96;
    ((flow).tuple_info).src_ip_95_64 = (*(rx_flow_info)).src_ip_95_64;
    ((flow).tuple_info).src_ip_63_32 = (*(rx_flow_info)).src_ip_63_32;
    ((flow).tuple_info).src_ip_31_0 = (*(rx_flow_info)).src_ip_31_0;
    ((flow).tuple_info).dest_port = (*(rx_flow_info)).dest_port;
    ((flow).tuple_info).src_port = (*(rx_flow_info)).src_port;
    ((flow).tuple_info).l4_protocol = (*(rx_flow_info)).l4_protocol;
    (flow).reo_destination_handler = (0 as u8);
    return hal_rx_flow_setup_cmem_fse((((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle), (*(fisa_hdl)).cmem_ba, hashed_flow_idx, (((&raw mut (flow))) as *mut hal_rx_flow));
}

// source line 707
unsafe extern "C" fn dp_rx_fisa_update_sw_ft_entry(mut sw_ft_entry: *mut dp_fisa_rx_sw_ft, mut flow_hash: u32, mut vdev: *mut dp_vdev, mut dp_ctx: *mut wlan_dp_psoc_context, mut flow_id: u32) {
    (*(sw_ft_entry)).flow_hash = flow_hash;
    (*(sw_ft_entry)).flow_id = flow_id;
    (*(sw_ft_entry)).vdev_id = (*(vdev)).vdev_id;
    (*(sw_ft_entry)).vdev = vdev;
    (*(sw_ft_entry)).dp_intf = dp_fisa_rx_get_dp_intf_for_vdev(vdev);
    (*(sw_ft_entry)).dp_ctx = dp_ctx;
}

// source line 728
unsafe extern "C" fn is_same_flow(mut tuple1: *mut cdp_rx_flow_tuple_info, mut tuple2: *mut cdp_rx_flow_tuple_info) -> bool {
    if ((((((((((((((((((((((((((((*(tuple1)).src_port) as i32)) ^ ((((*(tuple2)).src_port) as i32)))) | ((((((*(tuple1)).dest_port) as i32)) ^ ((((*(tuple2)).dest_port) as i32)))))) as u32)) | ((((*(tuple1)).src_ip_31_0) ^ ((*(tuple2)).src_ip_31_0))))) | ((((*(tuple1)).src_ip_63_32) ^ ((*(tuple2)).src_ip_63_32))))) | ((((*(tuple1)).src_ip_95_64) ^ ((*(tuple2)).src_ip_95_64))))) | ((((*(tuple1)).src_ip_127_96) ^ ((*(tuple2)).src_ip_127_96))))) | ((((*(tuple1)).dest_ip_31_0) ^ ((*(tuple2)).dest_ip_31_0))))) | ((((*(tuple1)).dest_ip_63_32) ^ ((*(tuple2)).dest_ip_63_32))))) | ((((*(tuple1)).dest_ip_95_64) ^ ((*(tuple2)).dest_ip_95_64))))) | ((((*(tuple1)).dest_ip_127_96) ^ ((*(tuple2)).dest_ip_127_96))))) | ((((((((*(tuple1)).l4_protocol) as i32)) ^ ((((*(tuple2)).l4_protocol) as i32)))) as u32)))) != 0 {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 750
#[inline(always)]
unsafe extern "C" fn wlan_dp_fisa_get_flow_hash(mut dp_ctx: *mut wlan_dp_psoc_context, mut flow_tuple_info: *mut cdp_rx_flow_tuple_info) -> u64 {
    let mut flow_tuple: flow_info = { let mut __init: flow_info = core::mem::zeroed();
__init };
    wlan_dp_stc_populate_flow_tuple((((&raw mut (flow_tuple))) as *mut flow_info), flow_tuple_info);
    return wlan_dp_get_flow_hash(dp_ctx, (((&raw mut (flow_tuple))) as *mut flow_info));
}

// source line 780
unsafe extern "C" fn dp_rx_fisa_add_ft_entry(mut vdev: *mut dp_vdev, mut fisa_hdl: *mut dp_rx_fst, mut nbuf: *mut sk_buff, mut rx_tlv_hdr: *mut u8, mut flow_idx_hash: u32, mut reo_dest_indication: u32) -> *mut dp_fisa_rx_sw_ft {
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut flow_hash: u32 = 0 as u32;
    let mut hashed_flow_idx: u32 = 0 as u32;
    let mut skid_count: u32 = (0 as u32);
    let mut max_skid_length: u32 = 0 as u32;
    let mut rx_flow_tuple_info: cdp_rx_flow_tuple_info = core::mem::zeroed::<cdp_rx_flow_tuple_info>();
    let mut is_fst_updated: bool = ((0 as i32)) != 0;
    let mut reo_id: u32 = __anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447));
    let mut proto_params: hal_proto_params = core::mem::zeroed::<hal_proto_params>();
    if (hal_rx_get_proto_params((((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr, (((((&raw mut (proto_params))) as *mut hal_proto_params)) as *mut core::ffi::c_void))) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    }
    if ((((((proto_params).ipv6_proto) as i32)) != 0) || ((!(((((((proto_params).tcp_proto) as i32)) != 0) || (((((proto_params).udp_proto) as i32)) != 0)))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    }
    (rx_flow_tuple_info).tuple_populated = (0 as u8);
    flow_hash = flow_idx_hash;
    hashed_flow_idx = ((flow_hash) & ((*(fisa_hdl)).hash_mask));
    max_skid_length = (((*(fisa_hdl)).max_skid_length) as u32);
    qdf_spin_lock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_rx_fisa_add_ft_entry\0".as_ptr()) as *const u8));
    if (!(((rx_flow_tuple_info).tuple_populated) != 0)) {
        wlan_dp_get_flow_tuple_from_nbuf((*(fisa_hdl)).dp_ctx, (((&raw mut (rx_flow_tuple_info))) as *mut cdp_rx_flow_tuple_info), nbuf, rx_tlv_hdr);
        if (rx_flow_tuple_info).bypass_fisa {
            qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
        }
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            sw_ft_entry = (((((((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft)).wrapping_offset((hashed_flow_idx) as isize))) as *mut dp_fisa_rx_sw_ft);
            if (!(((*(sw_ft_entry)).is_populated) != 0)) {
                dp_rx_fisa_update_sw_ft_entry(sw_ft_entry, flow_hash, vdev, (*(fisa_hdl)).dp_ctx, hashed_flow_idx);
                (*(sw_ft_entry)).hw_fse = dp_rx_fisa_setup_hw_fse(fisa_hdl, hashed_flow_idx, (((&raw mut (rx_flow_tuple_info))) as *mut cdp_rx_flow_tuple_info), reo_dest_indication);
                (*(sw_ft_entry)).is_populated = (((1 as i32)) as u8);
                (*(sw_ft_entry)).napi_id = ((reo_id) as u8);
                (*(sw_ft_entry)).reo_dest_indication = reo_dest_indication;
                (*(sw_ft_entry)).flow_id_toeplitz = (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).flow_id;
                (*(sw_ft_entry)).flow_init_ts = qdf_sched_clock();
                qdf_mem_copy((((((&raw mut (*(sw_ft_entry)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info)) as *mut core::ffi::c_void), (((((&raw mut (rx_flow_tuple_info))) as *mut cdp_rx_flow_tuple_info)) as *const core::ffi::c_void), (((44u64)) as u32));
                (*(sw_ft_entry)).flow_tuple_hash = wlan_dp_fisa_get_flow_hash((*(fisa_hdl)).dp_ctx, (((&raw mut (*(sw_ft_entry)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info));
                (*(sw_ft_entry)).is_flow_tcp = (proto_params).tcp_proto;
                (*(sw_ft_entry)).is_flow_udp = (proto_params).udp_proto;
                (*(sw_ft_entry)).add_timestamp = qdf_get_log_timestamp();
                if (((((__anon_rec_32cab81bb447::__bf_get_tcp_proto((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) != 0) || ((((*(vdev)).opmode) == ((((1 as i32)) as u32))))) {
                    ((*(sw_ft_entry)).rx_flow_tuple_info).is_exception = (((1 as i32)) as u8);
                }
                is_fst_updated = ((1 as i32)) != 0;
                { let __lp = ((&raw mut (*(fisa_hdl)).add_flow_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
            if is_same_flow((((&raw mut (*(sw_ft_entry)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info), (((&raw mut (rx_flow_tuple_info))) as *mut cdp_rx_flow_tuple_info)) {
                (*(sw_ft_entry)).vdev = vdev;
                (*(sw_ft_entry)).vdev_id = (*(vdev)).vdev_id;
                (*(sw_ft_entry)).dp_intf = dp_fisa_rx_get_dp_intf_for_vdev(vdev);
                break '__kf_loop_1;
            }
            { let __lp = ((&raw mut (*(fisa_hdl)).hash_collision_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __old = skid_count; let __nv = (__old).wrapping_add(1); skid_count = __nv; __old };
            { let __old = hashed_flow_idx; let __nv = (__old).wrapping_add(1); hashed_flow_idx = __nv; __old };
            { let __old = hashed_flow_idx; let __nv = (__old & ((*(fisa_hdl)).hash_mask)); hashed_flow_idx = __nv; __nv };
        }
        if !(((skid_count) <= (max_skid_length))) { break '__kf_loop_1; }
    }
    qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
    if ((skid_count) > (max_skid_length)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    }
    if (((((((is_fst_updated) as i32)) != 0) && (((((*(fisa_hdl)).fse_cache_flush_allow) as i32)) != 0))) && (((qdf_atomic_inc_return((((&raw mut (*(fisa_hdl)).fse_cache_flush_posted)) as *mut atomic_t))) == ((1 as i32))))) {
        qdf_timer_start((((&raw mut (*(fisa_hdl)).fse_cache_flush_timer)) as *mut __qdf_timer_t), (5 as i32));
    }
    return sw_ft_entry;
}

// source line 938
unsafe extern "C" fn is_flow_idx_valid(mut flow_invalid: bool, mut flow_timeout: bool) -> bool {
    if (((!(flow_invalid))) && ((!(flow_timeout)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 978
#[inline(always)]
unsafe extern "C" fn dp_rx_fisa_save_pkt_hist(mut ft_entry: *mut dp_fisa_rx_sw_ft, mut pkt_hist: *mut fisa_pkt_hist) {
}

// source line 984
#[inline(always)]
unsafe extern "C" fn dp_rx_fisa_restore_pkt_hist(mut ft_entry: *mut dp_fisa_rx_sw_ft, mut pkt_hist: *mut fisa_pkt_hist) {
}

// source line 1000
unsafe extern "C" fn dp_fisa_rx_delete_flow(mut fisa_hdl: *mut dp_rx_fst, mut elem: *mut dp_fisa_rx_fst_update_elem, mut hashed_flow_idx: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(fisa_hdl)).dp_ctx;
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut pkt_hist: fisa_pkt_hist = core::mem::zeroed::<fisa_pkt_hist>();
    let mut reo_id: u8 = 0 as u8;
    sw_ft_entry = (((((((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft)).wrapping_offset((hashed_flow_idx) as isize))) as *mut dp_fisa_rx_sw_ft);
    reo_id = (*(sw_ft_entry)).napi_id;
    dp_rx_fisa_acquire_ft_lock(fisa_hdl, reo_id);
    dp_rx_fisa_flush_flow_wrap(sw_ft_entry);
    dp_rx_fisa_save_pkt_hist(sw_ft_entry, (((&raw mut (pkt_hist))) as *mut fisa_pkt_hist));
    wlan_dp_stc_rx_flow_retire_ind(dp_ctx, (*(sw_ft_entry)).classified, (((*(sw_ft_entry)).c_flow_id) as u8));
    qdf_mem_zero(((sw_ft_entry) as *mut core::ffi::c_void), (((328u64)) as u32));
    dp_rx_fisa_restore_pkt_hist(sw_ft_entry, (((&raw mut (pkt_hist))) as *mut fisa_pkt_hist));
    if (!(!(elem).is_null())) {
        hal_rx_flow_delete_cmem_fse((((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle), (*(fisa_hdl)).cmem_ba, hashed_flow_idx);
        { let __lp = ((&raw mut (*(fisa_hdl)).del_flow_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        dp_rx_fisa_release_ft_lock(fisa_hdl, reo_id);
        return;
    }
    dp_rx_fisa_update_sw_ft_entry(sw_ft_entry, (*(elem)).flow_idx, (*(elem)).vdev, (*(fisa_hdl)).dp_ctx, hashed_flow_idx);
    (*(sw_ft_entry)).cmem_offset = dp_rx_fisa_setup_cmem_fse(fisa_hdl, hashed_flow_idx, (((&raw mut (*(elem)).flow_tuple_info)) as *mut cdp_rx_flow_tuple_info), (*(elem)).reo_dest_indication);
    (*(sw_ft_entry)).is_populated = (((1 as i32)) as u8);
    (*(sw_ft_entry)).napi_id = (*(elem)).reo_id;
    (*(sw_ft_entry)).reo_dest_indication = (*(elem)).reo_dest_indication;
    qdf_mem_copy((((((&raw mut (*(sw_ft_entry)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info)) as *mut core::ffi::c_void), (((((&raw mut (*(elem)).flow_tuple_info)) as *mut cdp_rx_flow_tuple_info)) as *const core::ffi::c_void), (((44u64)) as u32));
    (*(sw_ft_entry)).flow_tuple_hash = wlan_dp_fisa_get_flow_hash((*(fisa_hdl)).dp_ctx, (((&raw mut (*(sw_ft_entry)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info));
    (*(sw_ft_entry)).is_flow_tcp = (((*(elem)).is_tcp_flow) as u8);
    (*(sw_ft_entry)).is_flow_udp = (((*(elem)).is_udp_flow) as u8);
    (*(sw_ft_entry)).peer_id = (*(elem)).peer_id;
    (*(sw_ft_entry)).add_timestamp = qdf_get_log_timestamp();
    (*(sw_ft_entry)).flow_init_ts = qdf_sched_clock();
    { let __lp = ((&raw mut (*(fisa_hdl)).add_flow_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut (*(fisa_hdl)).del_flow_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    wlan_dp_indicate_rx_flow_add((*(fisa_hdl)).dp_ctx);
    dp_rx_fisa_release_ft_lock(fisa_hdl, reo_id);
}

// source line 1074
unsafe extern "C" fn dp_fisa_rx_get_hw_ft_timestamp(mut fisa_hdl: *mut dp_rx_fst, mut hashed_flow_idx: u32) -> u32 {
    let mut hal_soc_hdl: *mut hal_soc_handle = (((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle);
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (((((((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft)).wrapping_offset((hashed_flow_idx) as isize))) as *mut dp_fisa_rx_sw_ft);
    if (*(fisa_hdl)).fst_in_cmem {
        return hal_rx_flow_get_cmem_fse_timestamp(hal_soc_hdl, (*(sw_ft_entry)).cmem_offset);
    }
    return rx_flow_search_entry::__bf_get_timestamp((((((*(sw_ft_entry)).hw_fse) as *mut rx_flow_search_entry)) as *const rx_flow_search_entry));
}

// source line 1090
unsafe extern "C" fn dp_fisa_rx_fst_del(mut fisa_hdl: *mut dp_rx_fst, mut elem: *mut dp_fisa_rx_fst_update_elem) {
    let mut flow_hash: u32 = 0 as u32;
    let mut hashed_flow_idx: u32 = 0 as u32;
    flow_hash = (*(elem)).flow_idx;
    hashed_flow_idx = ((flow_hash) & ((*(fisa_hdl)).hash_mask));
    qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
    dp_fisa_rx_delete_flow(fisa_hdl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_fst_update_elem), hashed_flow_idx);
    qdf_spin_lock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_rx_fst_del\0".as_ptr()) as *const u8));
    if ((((((*(fisa_hdl)).fse_cache_flush_allow) as i32)) != 0) && (((qdf_atomic_inc_return((((&raw mut (*(fisa_hdl)).fse_cache_flush_posted)) as *mut atomic_t))) == ((1 as i32))))) {
        qdf_timer_start((((&raw mut (*(fisa_hdl)).fse_cache_flush_timer)) as *mut __qdf_timer_t), (5 as i32));
    }
}

// source line 1122
unsafe extern "C" fn dp_fisa_rx_fst_update(mut fisa_hdl: *mut dp_rx_fst, mut elem: *mut dp_fisa_rx_fst_update_elem) {
    let mut rx_flow_tuple_info: *mut cdp_rx_flow_tuple_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_rx_flow_tuple_info);
    let mut skid_count: u32 = (0 as u32);
    let mut max_skid_length: u32 = 0 as u32;
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut dp_cfg: *mut wlan_dp_psoc_cfg = (((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg);
    let mut is_fst_updated: bool = ((0 as i32)) != 0;
    let mut hashed_flow_idx: u32 = 0 as u32;
    let mut flow_hash: u32 = 0 as u32;
    let mut lru_ft_entry_time: u32 = (4294967295 as u32);
    let mut lru_ft_entry_idx: u32 = (0 as u32);
    let mut timestamp: u32 = 0 as u32;
    let mut reo_dest_indication: u32 = 0 as u32;
    let mut sw_timestamp: u64 = 0 as u64;
    flow_hash = (*(elem)).flow_idx;
    hashed_flow_idx = ((flow_hash) & ((*(fisa_hdl)).hash_mask));
    max_skid_length = (((*(fisa_hdl)).max_skid_length) as u32);
    rx_flow_tuple_info = (((&raw mut (*(elem)).flow_tuple_info)) as *mut cdp_rx_flow_tuple_info);
    reo_dest_indication = (*(elem)).reo_dest_indication;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            sw_ft_entry = (((((((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft)).wrapping_offset((hashed_flow_idx) as isize))) as *mut dp_fisa_rx_sw_ft);
            if (!(((*(sw_ft_entry)).is_populated) != 0)) {
                qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
                dp_rx_fisa_acquire_ft_lock(fisa_hdl, (*(elem)).reo_id);
                dp_rx_fisa_update_sw_ft_entry(sw_ft_entry, flow_hash, (*(elem)).vdev, (*(fisa_hdl)).dp_ctx, hashed_flow_idx);
                (*(sw_ft_entry)).cmem_offset = dp_rx_fisa_setup_cmem_fse(fisa_hdl, hashed_flow_idx, rx_flow_tuple_info, reo_dest_indication);
                (*(sw_ft_entry)).is_populated = (((1 as i32)) as u8);
                (*(sw_ft_entry)).napi_id = (*(elem)).reo_id;
                (*(sw_ft_entry)).reo_dest_indication = reo_dest_indication;
                qdf_mem_copy((((((&raw mut (*(sw_ft_entry)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info)) as *mut core::ffi::c_void), ((rx_flow_tuple_info) as *const core::ffi::c_void), (((44u64)) as u32));
                (*(sw_ft_entry)).flow_tuple_hash = wlan_dp_fisa_get_flow_hash((*(fisa_hdl)).dp_ctx, (((&raw mut (*(sw_ft_entry)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info));
                (*(sw_ft_entry)).flow_init_ts = qdf_sched_clock();
                (*(sw_ft_entry)).is_flow_tcp = (((*(elem)).is_tcp_flow) as u8);
                (*(sw_ft_entry)).is_flow_udp = (((*(elem)).is_udp_flow) as u8);
                (*(sw_ft_entry)).peer_id = (*(elem)).peer_id;
                (*(sw_ft_entry)).add_timestamp = qdf_get_log_timestamp();
                is_fst_updated = ((1 as i32)) != 0;
                dp_rx_fisa_release_ft_lock(fisa_hdl, (*(elem)).reo_id);
                qdf_spin_lock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_rx_fst_update\0".as_ptr()) as *const u8));
                wlan_dp_indicate_rx_flow_add(dp_ctx);
                { let __lp = ((&raw mut (*(fisa_hdl)).add_flow_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
            { let __lp = ((&raw mut (*(fisa_hdl)).hash_collision_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            timestamp = dp_fisa_rx_get_hw_ft_timestamp(fisa_hdl, hashed_flow_idx);
            if ((timestamp) < (lru_ft_entry_time)) {
                lru_ft_entry_time = timestamp;
                lru_ft_entry_idx = hashed_flow_idx;
            }
            { let __old = skid_count; let __nv = (__old).wrapping_add(1); skid_count = __nv; __old };
            { let __old = hashed_flow_idx; let __nv = (__old).wrapping_add(1); hashed_flow_idx = __nv; __old };
            { let __old = hashed_flow_idx; let __nv = (__old & ((*(fisa_hdl)).hash_mask)); hashed_flow_idx = __nv; __nv };
        }
        if !(((skid_count) <= (max_skid_length))) { break '__kf_loop_1; }
    }
    if ((((skid_count) > (max_skid_length))) && ((((wlan_dp_cfg_is_rx_fisa_lru_del_enabled(dp_cfg)) as i32)) != 0)) {
        sw_ft_entry = (((((((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft)).wrapping_offset((lru_ft_entry_idx) as isize))) as *mut dp_fisa_rx_sw_ft);
        sw_timestamp = qdf_get_log_timestamp();
        if ((qdf_log_timestamp_to_usecs(((sw_timestamp).wrapping_sub((*(sw_ft_entry)).add_timestamp)))) > ((((1000000 as i32)) as u64))) {
            qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
            dp_fisa_rx_delete_flow(fisa_hdl, elem, lru_ft_entry_idx);
            qdf_spin_lock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_rx_fst_update\0".as_ptr()) as *const u8));
            is_fst_updated = ((1 as i32)) != 0;
        } else {
        }
    }
    if (((((((is_fst_updated) as i32)) != 0) && (((((*(fisa_hdl)).fse_cache_flush_allow) as i32)) != 0))) && (((qdf_atomic_inc_return((((&raw mut (*(fisa_hdl)).fse_cache_flush_posted)) as *mut atomic_t))) == ((1 as i32))))) {
        qdf_timer_start((((&raw mut (*(fisa_hdl)).fse_cache_flush_timer)) as *mut __qdf_timer_t), (5 as i32));
    }
}

// source line 1264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fisa_rx_fst_update_work(mut arg: *mut core::ffi::c_void) {
    let mut elem: *mut dp_fisa_rx_fst_update_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_fst_update_elem);
    let mut fisa_hdl: *mut dp_rx_fst = ((arg) as *mut dp_rx_fst);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut hal_soc_hdl: *mut hal_soc_handle = (((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    if (qdf_atomic_read((((&raw mut (*(fisa_hdl)).pm_suspended)) as *mut atomic_t))) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WQ triggered during suspend stage, deferred update\0".as_ptr()) as *const u8), ((b"dp_fisa_rx_fst_update_work\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        {
            if core::hint::likely(!(fisa_hdl).is_null()) {
                { let __lp = ((&raw mut ((*(fisa_hdl)).stats).update_deferred)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return;
    }
    if (hif_force_wake_request((*(((hal_soc_hdl) as *mut hal_soc))).hif_handle)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wake up request failed\0".as_ptr()) as *const u8), ((b"dp_fisa_rx_fst_update_work\0".as_ptr()) as *const u8));
        qdf_check_state_before_panic(((b"dp_fisa_rx_fst_update_work\0".as_ptr()) as *const u8), (((1280 as i32)) as u32));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_rx_fst_update_work\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((qdf_list_peek_front((((&raw mut (*(fisa_hdl)).fst_update_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head))) == ((0 as u32))) {
        elem = ((node) as *mut dp_fisa_rx_fst_update_elem);
        vdev = dp_vdev_get_ref_by_id((*(fisa_hdl)).soc_hdl, (*(elem)).vdev_id, (((2 as i32)) as u32));
        if !(vdev).is_null() {
            if ((vdev) == ((*(elem)).vdev)) {
                match (((*(elem)).action_code) as i128) {
                    0 => '__kf_sw_2: {
                        dp_fisa_rx_fst_update(fisa_hdl, elem);
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        dp_fisa_rx_fst_del(fisa_hdl, elem);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid action code:%u\0".as_ptr()) as *const u8), ((b"dp_fisa_rx_fst_update_work\0".as_ptr()) as *const u8), (*(elem)).action_code);
                    },
                }
            }
            dp_vdev_unref_delete((*(fisa_hdl)).soc_hdl, vdev, (((2 as i32)) as u32));
        }
        qdf_list_remove_front((((&raw mut (*(fisa_hdl)).fst_update_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
        __qdf_mem_free(((elem) as *mut core::ffi::c_void));
    }
    qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
    if (hif_force_wake_release((*(((hal_soc_hdl) as *mut hal_soc))).hif_handle)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wake up release failed\0".as_ptr()) as *const u8), ((b"dp_fisa_rx_fst_update_work\0".as_ptr()) as *const u8));
        qdf_check_state_before_panic(((b"dp_fisa_rx_fst_update_work\0".as_ptr()) as *const u8), (((1321 as i32)) as u32));
        return;
    }
}

// source line 1335
#[inline(always)]
unsafe extern "C" fn dp_fisa_rx_is_fst_work_queued(mut fisa_hdl: *mut dp_rx_fst, mut flow_idx: u32) -> bool {
    let mut elem: *mut dp_fisa_rx_fst_update_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_fst_update_elem);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = qdf_list_peek_front((((&raw mut (*(fisa_hdl)).fst_update_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    if ((status) == ((((13 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            elem = ((cur_node) as *mut dp_fisa_rx_fst_update_elem);
            if (((*(elem)).flow_idx) == (flow_idx)) {
                return ((1 as i32)) != 0;
            }
            status = qdf_list_peek_next((((&raw mut (*(fisa_hdl)).fst_update_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
            cur_node = next_node;
        }
        if !(((status) == ((0 as u32)))) { break '__kf_loop_1; }
    }
    return ((0 as i32)) != 0;
}

// source line 1358
unsafe extern "C" fn dp_fisa_rx_fst_del_queue(mut fisa_hdl: *mut dp_rx_fst, mut flow_idx: u32, mut vdev: *mut dp_vdev) {
    let mut elem: *mut dp_fisa_rx_fst_update_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_fst_update_elem);
    if (!((*(fisa_hdl)).fst_in_cmem)) {
        return;
    }
    if (!((*(fisa_hdl)).flow_deletion_supported)) {
        return;
    }
    elem = ((__qdf_mem_malloc((96u64), ((b"dp_fisa_rx_fst_del_queue\0".as_ptr()) as *const u8), (((1369 as i32)) as u32))) as *mut dp_fisa_rx_fst_update_elem);
    if (!(!(elem).is_null())) {
        return;
    }
    (*(elem)).flow_idx = flow_idx;
    (*(elem)).vdev = vdev;
    (*(elem)).vdev_id = (*(vdev)).vdev_id;
    (*(elem)).action_code = (((1 as i32)) as u32);
    qdf_spin_lock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_rx_fst_del_queue\0".as_ptr()) as *const u8));
    qdf_list_insert_back((((&raw mut (*(fisa_hdl)).fst_update_list)) as *mut qdf_list_s), (((&raw mut (*(elem)).node)) as *mut list_head));
    qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
    if (qdf_atomic_read((((&raw mut (*(fisa_hdl)).pm_suspended)) as *mut atomic_t))) != 0 {
        (*(fisa_hdl)).fst_wq_defer = ((1 as i32)) != 0;
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: defer fst update task in WoW\0".as_ptr()) as *const u8), ((b"dp_fisa_rx_fst_del_queue\0".as_ptr()) as *const u8));
    } else {
        qdf_queue_work((((*((*(fisa_hdl)).dp_ctx)).qdf_dev) as *mut core::ffi::c_void), (*(fisa_hdl)).fst_update_wq, (((&raw mut (*(fisa_hdl)).fst_update_work)) as *mut __qdf_work_t));
    }
}

// source line 1399
#[inline(always)]
unsafe extern "C" fn dp_fisa_rx_skip_fst_update(mut fisa_hdl: *mut dp_rx_fst) -> bool {
    let mut curr_time_ns: u64 = 0 as u64;
    qdf_spin_lock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_rx_skip_fst_update\0".as_ptr()) as *const u8));
    curr_time_ns = qdf_sched_clock();
    if ((((curr_time_ns).wrapping_sub((*(fisa_hdl)).last_update_time_ns))) > ((((1000000000 as i32)) as u64))) {
        (*(fisa_hdl)).last_update_time_ns = curr_time_ns;
        (*(fisa_hdl)).update_count = (0 as u32);
    }
    if (((((*(fisa_hdl)).update_count) >= ((((64 as i32)) as u32)))) || (((qdf_list_size((((&raw mut (*(fisa_hdl)).fst_update_list)) as *mut qdf_list_s))) >= ((((256 as i32)) as u32))))) {
        qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
        __qdf_trace_noop_ret((((69 as i32)) as u32), ((b"Skip fst update update_cnt:%d list_size:%d\0".as_ptr()) as *const u8), (*(fisa_hdl)).update_count, qdf_list_size((((&raw mut (*(fisa_hdl)).fst_update_list)) as *mut qdf_list_s)));
        return ((1 as i32)) != 0;
    }
    { let __lp = ((&raw mut (*(fisa_hdl)).update_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
    return ((0 as i32)) != 0;
}

// source line 1427
#[inline(always)]
unsafe extern "C" fn dp_fisa_find_flow_in_sw_ft(mut fisa_hdl: *mut dp_rx_fst, mut flow_hash: u32, mut flow_tuple_info: *mut cdp_rx_flow_tuple_info) -> *mut dp_fisa_rx_sw_ft {
    let mut hashed_flow_idx: u32 = ((flow_hash) & ((*(fisa_hdl)).hash_mask));
    let mut max_skid_length: u32 = (((*(fisa_hdl)).max_skid_length) as u32);
    let mut skid_count: u32 = (0 as u32);
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            sw_ft_entry = (((((((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft)).wrapping_offset((hashed_flow_idx) as isize))) as *mut dp_fisa_rx_sw_ft);
            if ((((((((*(sw_ft_entry)).is_populated) as i32)) != 0) && ((((*(sw_ft_entry)).flow_hash) == (flow_hash))))) && ((((is_same_flow((((&raw mut (*(sw_ft_entry)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info), flow_tuple_info)) as i32)) != 0)) {
                return sw_ft_entry;
            }
            { let __old = hashed_flow_idx; let __nv = (__old).wrapping_add(1); hashed_flow_idx = __nv; __old };
            { let __old = hashed_flow_idx; let __nv = (__old & ((*(fisa_hdl)).hash_mask)); hashed_flow_idx = __nv; __nv };
            { let __old = skid_count; let __nv = (__old).wrapping_add(1); skid_count = __nv; __old };
        }
        if !(((skid_count) <= (max_skid_length))) { break '__kf_loop_1; }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
}

// source line 1462
unsafe extern "C" fn dp_fisa_rx_queue_fst_update_work(mut fisa_hdl: *mut dp_rx_fst, mut flow_idx: u32, mut nbuf: *mut sk_buff, mut vdev: *mut dp_vdev) -> *mut core::ffi::c_void {
    let mut hal_soc_hdl: *mut hal_soc_handle = (((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle);
    let mut flow_tuple_info: cdp_rx_flow_tuple_info = core::mem::zeroed::<cdp_rx_flow_tuple_info>();
    let mut rx_tlv_hdr: *mut u8 = qdf_nbuf_data(nbuf);
    let mut elem: *mut dp_fisa_rx_fst_update_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_fst_update_elem);
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut reo_dest_indication: u32 = 0 as u32;
    let mut found: bool = false;
    let mut proto_params: hal_proto_params = core::mem::zeroed::<hal_proto_params>();
    if (hal_rx_get_proto_params((((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr, (((((&raw mut (proto_params))) as *mut hal_proto_params)) as *mut core::ffi::c_void))) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if ((((((proto_params).ipv6_proto) as i32)) != 0) || ((!(((((((proto_params).tcp_proto) as i32)) != 0) || (((((proto_params).udp_proto) as i32)) != 0)))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    hal_rx_msdu_get_reo_destination_indication(hal_soc_hdl, rx_tlv_hdr, (((&raw mut (reo_dest_indication))) as *mut u32));
    qdf_spin_lock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_rx_queue_fst_update_work\0".as_ptr()) as *const u8));
    found = dp_fisa_rx_is_fst_work_queued(fisa_hdl, flow_idx);
    qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
    if found {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    wlan_dp_get_flow_tuple_from_nbuf((*(fisa_hdl)).dp_ctx, (((&raw mut (flow_tuple_info))) as *mut cdp_rx_flow_tuple_info), nbuf, rx_tlv_hdr);
    if (flow_tuple_info).bypass_fisa {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    sw_ft_entry = dp_fisa_find_flow_in_sw_ft(fisa_hdl, flow_idx, (((&raw mut (flow_tuple_info))) as *mut cdp_rx_flow_tuple_info));
    if !(sw_ft_entry).is_null() {
        return ((sw_ft_entry) as *mut core::ffi::c_void);
    }
    if dp_fisa_rx_skip_fst_update(fisa_hdl) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    elem = ((__qdf_mem_malloc((96u64), ((b"dp_fisa_rx_queue_fst_update_work\0".as_ptr()) as *const u8), (((1505 as i32)) as u32))) as *mut dp_fisa_rx_fst_update_elem);
    if (!(!(elem).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    qdf_mem_copy((((((&raw mut (*(elem)).flow_tuple_info)) as *mut cdp_rx_flow_tuple_info)) as *mut core::ffi::c_void), (((((&raw mut (flow_tuple_info))) as *mut cdp_rx_flow_tuple_info)) as *const core::ffi::c_void), (((44u64)) as u32));
    (*(elem)).flow_idx = flow_idx;
    (*(elem)).is_tcp_flow = ((proto_params).tcp_proto) != 0;
    (*(elem)).is_udp_flow = ((proto_params).udp_proto) != 0;
    (*(elem)).reo_id = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
    (*(elem)).reo_dest_indication = reo_dest_indication;
    dp_rx_override_latency_sensitive_reo(vdev, elem);
    (*(elem)).vdev = vdev;
    (*(elem)).vdev_id = (*(vdev)).vdev_id;
    (*(elem)).peer_id = (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).peer_id;
    (*(elem)).action_code = (0 as u32);
    qdf_spin_lock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_fisa_rx_queue_fst_update_work\0".as_ptr()) as *const u8));
    qdf_list_insert_back((((&raw mut (*(fisa_hdl)).fst_update_list)) as *mut qdf_list_s), (((&raw mut (*(elem)).node)) as *mut list_head));
    qdf_spin_unlock_bh((((&raw mut (*(fisa_hdl)).dp_rx_fst_lock)) as *mut qdf_spinlock));
    if (qdf_atomic_read((((&raw mut (*(fisa_hdl)).pm_suspended)) as *mut atomic_t))) != 0 {
        (*(fisa_hdl)).fst_wq_defer = ((1 as i32)) != 0;
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: defer fst update task in WoW\0".as_ptr()) as *const u8), ((b"dp_fisa_rx_queue_fst_update_work\0".as_ptr()) as *const u8));
    } else {
        qdf_queue_work((((*((*(fisa_hdl)).dp_ctx)).qdf_dev) as *mut core::ffi::c_void), (*(fisa_hdl)).fst_update_wq, (((&raw mut (*(fisa_hdl)).fst_update_work)) as *mut __qdf_work_t));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 1550
#[inline(always)]
unsafe extern "C" fn dp_fisa_rx_get_sw_ft_entry(mut fisa_hdl: *mut dp_rx_fst, mut nbuf: *mut sk_buff, mut flow_idx: u32, mut vdev: *mut dp_vdev) -> *mut dp_fisa_rx_sw_ft {
    let mut hal_soc_hdl: *mut hal_soc_handle = (((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle);
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut sw_ft_base: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut fse_metadata: u32 = 0 as u32;
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    sw_ft_base = (((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft);
    rx_tlv_hdr = qdf_nbuf_data(nbuf);
    if core::hint::unlikely(((flow_idx) >= ((((*(fisa_hdl)).max_entries) as u32)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flow_idx is invalid 0x%x\0".as_ptr()) as *const u8), ((b"dp_fisa_rx_get_sw_ft_entry\0".as_ptr()) as *const u8), flow_idx);
        hal_rx_dump_pkt_tlvs(hal_soc_hdl, rx_tlv_hdr, (((5 as i32)) as u8));
        {
            if core::hint::likely(!(fisa_hdl).is_null()) {
                { let __lp = ((&raw mut ((*(fisa_hdl)).stats).invalid_flow_index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    }
    sw_ft_entry = ((((sw_ft_base).wrapping_offset((flow_idx) as isize))) as *mut dp_fisa_rx_sw_ft);
    if (!(((*(sw_ft_entry)).is_populated) != 0)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Pkt rx for non configured flow idx 0x%x\0".as_ptr()) as *const u8), ((b"dp_fisa_rx_get_sw_ft_entry\0".as_ptr()) as *const u8), flow_idx);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        {
            if core::hint::likely(!(fisa_hdl).is_null()) {
                { let __lp = ((&raw mut ((*(fisa_hdl)).stats).invalid_flow_index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    }
    if (!((*(fisa_hdl)).flow_deletion_supported)) {
        (*(sw_ft_entry)).vdev = vdev;
        (*(sw_ft_entry)).vdev_id = (*(vdev)).vdev_id;
        (*(sw_ft_entry)).dp_intf = dp_fisa_rx_get_dp_intf_for_vdev(vdev);
        return sw_ft_entry;
    }
    fse_metadata = hal_rx_msdu_fse_metadata_get(hal_soc_hdl, rx_tlv_hdr);
    if ((((*(fisa_hdl)).del_flow_count) != 0) && (((fse_metadata) != ((*(sw_ft_entry)).metadata)))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    }
    (*(sw_ft_entry)).vdev = vdev;
    (*(sw_ft_entry)).vdev_id = (*(vdev)).vdev_id;
    (*(sw_ft_entry)).dp_intf = dp_fisa_rx_get_dp_intf_for_vdev(vdev);
    return sw_ft_entry;
}

// source line 1601
#[inline(always)]
unsafe extern "C" fn dp_rx_is_routed_to_latency_sensitive_reo(mut tlv_reo_dest_ind: u32) -> bool {
    return ((tlv_reo_dest_ind) == ((((10 as i32)) as u32)));
}

// source line 1624
#[inline(always)]
unsafe extern "C" fn dp_rx_reo_dest_honor_check(mut fisa_hdl: *mut dp_rx_fst, mut nbuf: *mut sk_buff, mut tlv_reo_dest_ind: u32) -> u32 {
    let mut sw_exception: u8 = qdf_nbuf_get_rx_reo_dest_ind_or_sw_excpt(nbuf);
    if ((((((((*(fisa_hdl)).rx_hash_enabled) as i32)) != 0) && ((!(dp_rx_is_routed_to_latency_sensitive_reo(tlv_reo_dest_ind)))))) && (((tlv_reo_dest_ind) < ((((16 as i32)) as u32))))) {
        return (((16 as i32)) as u32);
    }
    return (((if (((sw_exception) as i32)) != 0 { (16 as i32) } else { (0 as i32) })) as u32);
}

// source line 1674
unsafe extern "C" fn dp_rx_get_fisa_flow(mut fisa_hdl: *mut dp_rx_fst, mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff) -> *mut dp_fisa_rx_sw_ft {
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut flow_idx_hash: u32 = 0 as u32;
    let mut tlv_reo_dest_ind: u32 = 0 as u32;
    let mut flow_invalid: bool = false;
    let mut flow_timeout: bool = false;
    let mut flow_idx_valid: bool = false;
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut hal_soc_hdl: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut status: u32 = 0 as u32;
    '__lbl_print_and_return: {
        sw_ft_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
        hal_soc_hdl = (((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle);
        if (((!((*(fisa_hdl)).add_tcp_flow_to_fst))) && ((((__anon_rec_32cab81bb447::__bf_get_tcp_proto((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) != 0)) {
            return sw_ft_entry;
        }
        rx_tlv_hdr = qdf_nbuf_data(nbuf);
        hal_rx_msdu_get_reo_destination_indication(hal_soc_hdl, rx_tlv_hdr, (((&raw mut (tlv_reo_dest_ind))) as *mut u32));
        status = dp_rx_reo_dest_honor_check(fisa_hdl, nbuf, tlv_reo_dest_ind);
        if (((0 as u32)) != (status)) {
            return sw_ft_entry;
        }
        hal_rx_msdu_get_flow_params(hal_soc_hdl, rx_tlv_hdr, (((&raw mut (flow_invalid))) as *mut bool), (((&raw mut (flow_timeout))) as *mut bool), (((&raw mut (flow_idx_hash))) as *mut u32));
        flow_idx_valid = is_flow_idx_valid(flow_invalid, flow_timeout);
        if flow_idx_valid {
            sw_ft_entry = dp_fisa_rx_get_sw_ft_entry(fisa_hdl, nbuf, flow_idx_hash, vdev);
            break '__lbl_print_and_return;
        }
        if (*(fisa_hdl)).fst_in_cmem {
            return ((dp_fisa_rx_queue_fst_update_work(fisa_hdl, flow_idx_hash, nbuf, vdev)) as *mut dp_fisa_rx_sw_ft);
        }
        sw_ft_entry = dp_rx_fisa_add_ft_entry(vdev, fisa_hdl, nbuf, rx_tlv_hdr, flow_idx_hash, tlv_reo_dest_ind);
    } // label: print_and_return
    return sw_ft_entry;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft)
}

// source line 1772
unsafe extern "C" fn dp_rx_fisa_aggr_tcp(mut fisa_hdl: *mut dp_rx_fst, mut fisa_flow: *mut dp_fisa_rx_sw_ft, mut nbuf: *mut sk_buff) -> u32 {
    return (0 as u32);
}

// source line 1787
#[inline(always)]
unsafe extern "C" fn get_transport_payload_offset(mut fisa_hdl: *mut dp_rx_fst, mut l3_hdr_offset: u32, mut l4_hdr_offset: u32) -> i32 {
    return ((((((((l3_hdr_offset).wrapping_add(l4_hdr_offset))) as u64)).wrapping_add((8u64)))) as i32);
}

// source line 1804
#[inline(always)]
unsafe extern "C" fn get_transport_header_offset(mut fisa_flow: *mut dp_fisa_rx_sw_ft, mut l3_hdr_offset: u32, mut l4_hdr_offset: u32) -> i32 {
    return ((((l3_hdr_offset).wrapping_add(l4_hdr_offset))) as i32);
}

// source line 1822
unsafe extern "C" fn dp_rx_fisa_aggr_udp(mut fisa_hdl: *mut dp_rx_fst, mut fisa_flow: *mut dp_fisa_rx_sw_ft, mut nbuf: *mut sk_buff) -> u32 {
    let mut head_skb: *mut sk_buff = (*(fisa_flow)).head_skb;
    let mut rx_tlv_hdr: *mut u8 = qdf_nbuf_data(nbuf);
    let mut l2_hdr_offset: u32 = hal_rx_msdu_end_l3_hdr_padding_get((((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr);
    let mut udp_hdr: *mut qdf_net_udphdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_net_udphdr_t);
    let mut udp_len: u32 = 0 as u32;
    let mut transport_payload_offset: u32 = 0 as u32;
    let mut l3_hdr_offset: u32 = 0 as u32;
    let mut l4_hdr_offset: u32 = 0 as u32;
    qdf_nbuf_pull_head(nbuf, (((((((*(fisa_hdl)).rx_pkt_tlv_size) as u32)).wrapping_add(l2_hdr_offset))) as u64));
    hal_rx_get_l3_l4_offsets((((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr, (((&raw mut (l3_hdr_offset))) as *mut u32), (((&raw mut (l4_hdr_offset))) as *mut u32));
    udp_hdr = (((qdf_nbuf_data(nbuf)).wrapping_offset((get_transport_header_offset(fisa_flow, l3_hdr_offset, l4_hdr_offset)) as isize)) as *mut qdf_net_udphdr_t);
    udp_len = ((((((__fswab16((*(udp_hdr)).udp_len)) as i32)) as u16)) as u32);
    if ((!(head_skb).is_null()) && (((udp_len) > (((((((__fswab16((*((*(fisa_flow)).head_skb_udp_hdr)).udp_len)) as i32)) as u16)) as u32))))) {
        { let __lp = ((&raw mut (*(fisa_flow)).adjusted_cumulative_ip_length)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub(((((((udp_len) as u64)).wrapping_sub((8u64)))) as u16)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(fisa_flow)).cur_aggr)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        dp_rx_fisa_flush_flow_wrap(fisa_flow);
        { let __lp = ((&raw mut (*(fisa_flow)).napi_flush_cumulative_ip_length)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub(((udp_len) as u16)); *__lp = __nv; __nv };
        head_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    if (!(!(head_skb).is_null())) {
        (*(fisa_flow)).head_skb = nbuf;
        (*(fisa_flow)).head_skb_udp_hdr = udp_hdr;
        (*(fisa_flow)).cur_aggr_gso_size = ((((((udp_len) as u64)).wrapping_sub((8u64)))) as u32);
        (*(fisa_flow)).adjusted_cumulative_ip_length = ((udp_len) as u16);
        (*(fisa_flow)).head_skb_ip_hdr_offset = l3_hdr_offset;
        (*(fisa_flow)).head_skb_l4_hdr_offset = l4_hdr_offset;
        (*(fisa_flow)).frags_cumulative_len = (0 as u16);
        return (0 as u32);
    }
    transport_payload_offset = ((get_transport_payload_offset(fisa_hdl, l3_hdr_offset, l4_hdr_offset)) as u32);
    hex_dump_skb_data(nbuf, ((0 as i32)) != 0);
    qdf_nbuf_pull_head(nbuf, ((transport_payload_offset) as u64));
    hex_dump_skb_data(nbuf, ((0 as i32)) != 0);
    { let __lp = ((&raw mut (*(fisa_flow)).bytes_aggregated)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_len(nbuf)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(fisa_flow)).frags_cumulative_len)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((((udp_len) as u64)).wrapping_sub((8u64)))) as u16)); *__lp = __nv; __nv };
    if !(qdf_nbuf_get_ext_list(head_skb)).is_null() {
        if core::hint::likely(!((*(fisa_flow)).last_skb).is_null()) {
            qdf_nbuf_set_next((*(fisa_flow)).last_skb, nbuf);
        } else {
            qdf_nbuf_free(nbuf);
            return (0 as u32);
        }
    } else {
        qdf_nbuf_append_ext_list(head_skb, nbuf, (0 as u64));
        qdf_nbuf_set_is_frag(nbuf, (((1 as i32)) as u8));
    }
    (*(fisa_flow)).last_skb = nbuf;
    { let __lp = ((&raw mut (*(fisa_flow)).aggr_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    hex_dump_skb_data((*(fisa_flow)).head_skb, ((0 as i32)) != 0);
    if ((udp_len) < (((((((__fswab16((*((*(fisa_flow)).head_skb_udp_hdr)).udp_len)) as i32)) as u16)) as u32))) {
        dp_rx_fisa_flush_flow_wrap(fisa_flow);
    }
    return (0 as u32);
}

// source line 1933
unsafe extern "C" fn dp_fisa_rx_linear_skb(mut vdev: *mut dp_vdev, mut head_skb: *mut sk_buff, mut size: u32) -> *mut sk_buff {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
}

// source line 1941
#[inline(always)]
unsafe extern "C" fn dp_fisa_rx_get_flow_flush_vdev_ref(mut cdp_soc: *mut cdp_soc_t, mut fisa_flow: *mut dp_fisa_rx_sw_ft) -> *mut dp_vdev {
    let mut fisa_flow_head_skb_vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut fisa_flow_vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                vdev_id = ((__anon_rec_32cab81bb447::__bf_get_vdev_id((((&raw mut ((*((((((&raw mut (*((*(fisa_flow)).head_skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: get_new_vdev_ref
            1 => {
                fisa_flow_head_skb_vdev = dp_vdev_get_ref_by_id(cdp_soc_t_to_dp_soc(cdp_soc), vdev_id, (((2 as i32)) as u32));
                if core::hint::unlikely((!(!(fisa_flow_head_skb_vdev).is_null()))) {
                    qdf_nbuf_free((*(fisa_flow)).head_skb);
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if core::hint::unlikely(((fisa_flow_head_skb_vdev) != ((*(fisa_flow)).vdev))) {
                    if core::hint::unlikely((((((*(fisa_flow_head_skb_vdev)).vdev_id) as i32)) == ((((*(fisa_flow)).vdev_id) as i32)))) {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    fisa_flow_vdev = dp_vdev_get_ref_by_id(cdp_soc_t_to_dp_soc(cdp_soc), (*(fisa_flow)).vdev_id, (((2 as i32)) as u32));
                    if core::hint::unlikely((!(!(fisa_flow_vdev).is_null()))) {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    if core::hint::unlikely(((fisa_flow_vdev) != ((*(fisa_flow)).vdev))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    if core::hint::unlikely(((qdf_mem_cmp((((((&raw mut ((*(fisa_flow_vdev)).mld_mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(fisa_flow_head_skb_vdev)).mld_mac_addr).raw)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != ((0 as i32)))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    } else {
                        { let __lp = ((&raw mut (*(fisa_flow)).same_mld_vdev_mismatch)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        dp_vdev_unref_delete(cdp_soc_t_to_dp_soc(cdp_soc), fisa_flow_head_skb_vdev, (((2 as i32)) as u32));
                        vdev_id = (*(fisa_flow_vdev)).vdev_id;
                        dp_vdev_unref_delete(cdp_soc_t_to_dp_soc(cdp_soc), fisa_flow_vdev, (((2 as i32)) as u32));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                } else {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: fisa_flow_vdev_mismatch
            2 => {
                dp_vdev_unref_delete(cdp_soc_t_to_dp_soc(cdp_soc), fisa_flow_vdev, (((2 as i32)) as u32));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: fisa_flow_vdev_fail
            3 => {
                qdf_nbuf_free((*(fisa_flow)).head_skb);
                dp_vdev_unref_delete(cdp_soc_t_to_dp_soc(cdp_soc), fisa_flow_head_skb_vdev, (((2 as i32)) as u32));
                fisa_flow_head_skb_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: out
            4 => {
                return fisa_flow_head_skb_vdev;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev)
}

// source line 2057
unsafe extern "C" fn dp_rx_fisa_flush_udp_flow(mut vdev: *mut dp_vdev, mut fisa_flow: *mut dp_fisa_rx_sw_ft) {
    let mut head_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut head_skb_iph: *mut qdf_net_iphdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_net_iphdr_t);
    let mut head_skb_udp_hdr: *mut qdf_net_udphdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_net_udphdr_t);
    let mut shinfo: *mut skb_shared_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_shared_info);
    let mut linear_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut fisa_flow_vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut cdp_soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut pseudo: u16 = 0 as u16;
    '__lbl_vdev_ref_get_fail: {
        '__lbl_out: {
            head_skb = (*(fisa_flow)).head_skb;
            cdp_soc = (*((*(fisa_flow)).dp_ctx)).cdp_soc;
            if (!(!(head_skb).is_null())) {
                return;
            }
            qdf_nbuf_set_hash(head_skb, (((*((((((&raw mut (*(head_skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).flow_id);
            sk_buff::__bf_set_sw_hash(((head_skb) as *mut sk_buff), (((1 as i32)) as u8));
            if !(qdf_nbuf_get_ext_list(head_skb)).is_null() {
                shinfo = qdf_nbuf_get_shinfo(head_skb);
                head_skb_iph = (((qdf_nbuf_data(head_skb)).wrapping_offset(((*(fisa_flow)).head_skb_ip_hdr_offset) as isize)) as *mut qdf_net_iphdr_t);
                head_skb_udp_hdr = (*(fisa_flow)).head_skb_udp_hdr;
                qdf_nbuf_set_data_len(head_skb, (((((((*(fisa_flow)).adjusted_cumulative_ip_length) as i32)).wrapping_sub(((((((__fswab16((*(head_skb_udp_hdr)).udp_len)) as i32)) as u16)) as i32)))) as u32));
                qdf_nbuf_set_len(head_skb, ((((qdf_nbuf_len(head_skb)).wrapping_add(qdf_nbuf_get_only_data_len(head_skb)))) as u32));
                (*(head_skb_iph)).ip_len = ((((__fswab16((((((((*(fisa_flow)).adjusted_cumulative_ip_length) as u32)).wrapping_add((*(fisa_flow)).head_skb_l4_hdr_offset))) as u16))) as i32)) as u16);
                pseudo = (((!(((qdf_csum_tcpudp_magic((*(head_skb_iph)).ip_saddr, (*(head_skb_iph)).ip_daddr, (*(fisa_flow)).adjusted_cumulative_ip_length, (*(head_skb_iph)).ip_proto, (0 as u32))) as i32)))) as u16);
                (*(head_skb_iph)).ip_check = (0 as u16);
                (*(head_skb_iph)).ip_check = qdf_ip_fast_csum(head_skb_iph, qdf_net_iphdr_t::__bf_get_ip_hl(((head_skb_iph) as *const qdf_net_iphdr_t)));
                (*(head_skb_udp_hdr)).udp_len = ((((__fswab16(((((((((((__fswab16((*(head_skb_iph)).ip_len)) as i32)) as u16)) as u32)).wrapping_sub((*(fisa_flow)).head_skb_l4_hdr_offset))) as u16))) as i32)) as u16);
                (*(head_skb_udp_hdr)).udp_cksum = pseudo;
                qdf_nbuf_set_csum_start(head_skb, ((((((((((head_skb_udp_hdr) as *mut u8)) as usize as isize).wrapping_sub((qdf_nbuf_head(head_skb)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16));
                qdf_nbuf_set_csum_offset(head_skb, (((6 as u64)) as u16));
                qdf_nbuf_set_gso_size(head_skb, (*(fisa_flow)).cur_aggr_gso_size);
                qdf_nbuf_set_gso_segs(head_skb, (*(fisa_flow)).cur_aggr);
                qdf_nbuf_set_gso_type_udp_l4(head_skb);
                qdf_nbuf_set_ip_summed_partial(head_skb);
            }
            qdf_nbuf_set_next((*(fisa_flow)).head_skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*((*(fisa_flow)).head_skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
            if !((*(fisa_flow)).last_skb).is_null() {
                qdf_nbuf_set_next((*(fisa_flow)).last_skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            }
            hex_dump_skb_data((*(fisa_flow)).head_skb, ((0 as i32)) != 0);
            fisa_flow_vdev = dp_fisa_rx_get_flow_flush_vdev_ref(cdp_soc, fisa_flow);
            if (!(!(fisa_flow_vdev).is_null())) {
                break '__lbl_vdev_ref_get_fail;
            }
            linear_skb = dp_fisa_rx_linear_skb(vdev, (*(fisa_flow)).head_skb, (((24000 as i32)) as u32));
            if !(linear_skb).is_null() {
                if (((!(((*(vdev)).osif_rx).is_some()))) || ((((0 as u32)) != ((((*(vdev)).osif_rx).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), linear_skb))))) {
                    qdf_nbuf_free(linear_skb);
                }
                qdf_nbuf_free((*(fisa_flow)).head_skb);
            } else {
                if core::hint::unlikely((((((*(fisa_flow)).frags_cumulative_len) as u64)) != (qdf_nbuf_get_only_data_len((*(fisa_flow)).head_skb)))) {
                    qdf_nbuf_free((*(fisa_flow)).head_skb);
                    break '__lbl_out;
                }
                if (((!(((*(vdev)).osif_rx).is_some()))) || ((((0 as u32)) != ((((*(vdev)).osif_rx).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), (*(fisa_flow)).head_skb))))) {
                    qdf_nbuf_free((*(fisa_flow)).head_skb);
                }
            }
        } // label: out
        if !(fisa_flow_vdev).is_null() {
            dp_vdev_unref_delete(cdp_soc_t_to_dp_soc(cdp_soc), fisa_flow_vdev, (((2 as i32)) as u32));
        }
    } // label: vdev_ref_get_fail
    (*(fisa_flow)).head_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (*(fisa_flow)).last_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    { let __lp = ((&raw mut (*(fisa_flow)).flush_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 2194
unsafe extern "C" fn dp_rx_fisa_flush_tcp_flow(mut vdev: *mut dp_vdev, mut fisa_flow: *mut dp_fisa_rx_sw_ft) {
    let mut head_skb: *mut sk_buff = (*(fisa_flow)).head_skb;
    let mut head_skb_iph: *mut qdf_net_iphdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_net_iphdr_t);
    let mut shinfo: *mut skb_shared_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_shared_info);
    if (!(!(head_skb).is_null())) {
        return;
    }
    shinfo = qdf_nbuf_get_shinfo(head_skb);
    (*(head_skb)).hash = (*(fisa_flow)).flow_hash;
    sk_buff::__bf_set_sw_hash(((head_skb) as *mut sk_buff), (((1 as i32)) as u8));
    (*(shinfo)).gso_type = (((131072 as i32)) as u32);
    head_skb_iph = (((qdf_nbuf_data(head_skb)).wrapping_offset(((*(fisa_flow)).head_skb_ip_hdr_offset) as isize)) as *mut qdf_net_iphdr_t);
    (*(head_skb_iph)).ip_len = (*(fisa_flow)).adjusted_cumulative_ip_length;
    (*(head_skb_iph)).ip_check = ip_fast_csum(((((head_skb_iph) as *mut u8)) as *const core::ffi::c_void), ((qdf_net_iphdr_t::__bf_get_ip_hl(((head_skb_iph) as *const qdf_net_iphdr_t))) as u32));
    qdf_nbuf_set_next((*(fisa_flow)).head_skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
    if !((*(fisa_flow)).last_skb).is_null() {
        qdf_nbuf_set_next((*(fisa_flow)).last_skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
    }
    (((*(vdev)).osif_rx).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), (*(fisa_flow)).head_skb);
    (*(fisa_flow)).head_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    { let __lp = ((&raw mut (*(fisa_flow)).flush_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 2237
unsafe extern "C" fn dp_rx_fisa_flush_flow(mut vdev: *mut dp_vdev, mut flow: *mut dp_fisa_rx_sw_ft) {
    if ((*(flow)).is_flow_udp) != 0 {
        dp_rx_fisa_flush_udp_flow(vdev, flow);
    } else {
        dp_rx_fisa_flush_tcp_flow(vdev, flow);
    }
}

// source line 2259
unsafe extern "C" fn dp_fisa_aggregation_should_stop(mut fisa_flow: *mut dp_fisa_rx_sw_ft, mut hal_aggr_count: u32, mut hal_cumulative_ip_len: u16, mut rx_tlv_hdr: *mut u8, mut nbuf: *mut sk_buff) -> bool {
    let mut msdu_len: u32 = hal_rx_msdu_start_msdu_len_get((((*((*(fisa_flow)).dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr);
    let mut l3_hdr_offset: u32 = 0 as u32;
    let mut l4_hdr_offset: u32 = 0 as u32;
    let mut l2_l3_hdr_len: u32 = 0 as u32;
    let mut cumulative_ip_len_delta: u32 = ((((((hal_cumulative_ip_len) as i32)).wrapping_sub((((*(fisa_flow)).hal_cumultive_ip_len) as i32)))) as u32);
    let mut ip_csum_err: u32 = (0 as u32);
    let mut tcp_udp_csum_err: u32 = (0 as u32);
    let mut ip_frag: u32 = 0 as u32;
    hal_rx_tlv_csum_err_get((((*((*(fisa_flow)).dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr, (((&raw mut (ip_csum_err))) as *mut u32), (((&raw mut (tcp_udp_csum_err))) as *mut u32), (((&raw mut (ip_frag))) as *mut u32));
    hal_rx_get_l3_l4_offsets((((*((*(fisa_flow)).dp_ctx)).hal_soc) as *mut hal_soc_handle), rx_tlv_hdr, (((&raw mut (l3_hdr_offset))) as *mut u32), (((&raw mut (l4_hdr_offset))) as *mut u32));
    l2_l3_hdr_len = ((l3_hdr_offset).wrapping_add(l4_hdr_offset));
    if ((((((((((((((((((*(fisa_flow)).do_not_aggregate) as i32)) != 0) || ((((ip_csum_err) != 0) || ((tcp_udp_csum_err) != 0))))) || (((msdu_len) < (((l2_l3_hdr_len).wrapping_add((((72 as i32)) as u32)))))))) || (((((hal_cumulative_ip_len) as i32)) <= ((((*(fisa_flow)).hal_cumultive_ip_len) as i32)))))) || (((cumulative_ip_len_delta) > ((((1478 as i32)) as u32)))))) || ((((((*(fisa_flow)).last_hal_aggr_count).wrapping_add((((1 as i32)) as u32)))) != (hal_aggr_count))))) || (((cumulative_ip_len_delta) != (((msdu_len).wrapping_sub(l2_l3_hdr_len))))))) || (((msdu_len) != ((((((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp).wifi3).msdu_len) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2323
unsafe extern "C" fn dp_add_nbuf_to_fisa_flow(mut fisa_hdl: *mut dp_rx_fst, mut vdev: *mut dp_vdev, mut nbuf: *mut sk_buff, mut fisa_flow: *mut dp_fisa_rx_sw_ft) -> i32 {
    let mut flow_aggr_cont: bool = false;
    let mut rx_tlv_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hal_cumulative_ip_len: u16 = 0 as u16;
    let mut hal_soc_hdl: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut hal_aggr_count: u32 = 0 as u32;
    let mut napi_id: u8 = 0 as u8;
    let mut fse_metadata: u32 = 0 as u32;
    let mut cce_match: bool = false;
    '__lbl_invalid_fisa_assist: {
        rx_tlv_hdr = qdf_nbuf_data(nbuf);
        hal_soc_hdl = (((*((*(fisa_hdl)).dp_ctx)).hal_soc) as *mut hal_soc_handle);
        napi_id = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
        dump_tlvs(hal_soc_hdl, rx_tlv_hdr, (((5 as i32)) as u8));
        if core::hint::unlikely((((((*(fisa_flow)).napi_id) as i32)) != (((napi_id) as i32)))) {
            if ((((((*(fisa_flow)).is_mig) as i32)) != 0) && ((((((*(fisa_flow)).prev_napi_id) as i32)) == (((napi_id) as i32))))) {
                {
                    if core::hint::likely(!(fisa_hdl).is_null()) {
                        { let __lp = ((&raw mut (((*(fisa_hdl)).stats).reo_mismatch).allow_mig_mismatch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                return (1 as i32);
            }
            fse_metadata = hal_rx_msdu_fse_metadata_get(hal_soc_hdl, rx_tlv_hdr);
            cce_match = hal_rx_msdu_cce_match_get(hal_soc_hdl, rx_tlv_hdr);
            if cce_match {
                {
                    if core::hint::likely(!(fisa_hdl).is_null()) {
                        { let __lp = ((&raw mut (((*(fisa_hdl)).stats).reo_mismatch).allow_cce_match)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                return (1 as i32);
            }
            if ((fse_metadata) != ((*(fisa_flow)).metadata)) {
                {
                    if core::hint::likely(!(fisa_hdl).is_null()) {
                        { let __lp = ((&raw mut (((*(fisa_hdl)).stats).reo_mismatch).allow_fse_metdata_mismatch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    }
                }
                return (1 as i32);
            }
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: REO id mismatch flow: %pK napi_id: %u nbuf: %pK reo_id: %u\0".as_ptr()) as *const u8), ((b"dp_add_nbuf_to_fisa_flow\0".as_ptr()) as *const u8), fisa_flow, (((*(fisa_flow)).napi_id) as i32), nbuf, ((napi_id) as i32));
            {
                if core::hint::likely(!(fisa_hdl).is_null()) {
                    { let __lp = ((&raw mut (((*(fisa_hdl)).stats).reo_mismatch).allow_non_aggr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            {
                {
                }
            }
            return (1 as i32);
        }
        hal_cumulative_ip_len = hal_rx_get_fisa_cumulative_ip_length(hal_soc_hdl, rx_tlv_hdr);
        flow_aggr_cont = hal_rx_get_fisa_flow_agg_continuation(hal_soc_hdl, rx_tlv_hdr);
        hal_aggr_count = ((hal_rx_get_fisa_flow_agg_count(hal_soc_hdl, rx_tlv_hdr)) as u32);
        if (!(flow_aggr_cont)) {
            dp_rx_fisa_flush_flow(vdev, fisa_flow);
            (*(fisa_flow)).napi_flush_cumulative_l4_checksum = (0 as u16);
            (*(fisa_flow)).napi_flush_cumulative_ip_length = (0 as u16);
            (*(fisa_flow)).cur_aggr = (0 as u16);
            (*(fisa_flow)).do_not_aggregate = (0 as u8);
            (*(fisa_flow)).hal_cumultive_ip_len = (0 as u16);
            (*(fisa_flow)).last_hal_aggr_count = (0 as u32);
            if core::hint::unlikely(dp_fisa_aggregation_should_stop(fisa_flow, hal_aggr_count, hal_cumulative_ip_len, rx_tlv_hdr, nbuf)) {
                (*(fisa_flow)).do_not_aggregate = (((1 as i32)) as u8);
                break '__lbl_invalid_fisa_assist;
            }
        } else {
            if core::hint::unlikely(dp_fisa_aggregation_should_stop(fisa_flow, hal_aggr_count, hal_cumulative_ip_len, rx_tlv_hdr, nbuf)) {
                dp_rx_fisa_flush_flow(vdev, fisa_flow);
                (*(fisa_flow)).do_not_aggregate = (((1 as i32)) as u8);
                (*(fisa_flow)).cur_aggr = (0 as u16);
                (*(fisa_flow)).napi_flush_cumulative_ip_length = (0 as u16);
                break '__lbl_invalid_fisa_assist;
            } else {
                { let __lp = ((&raw mut (*(fisa_flow)).cur_aggr)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        { let __lp = ((&raw mut (*(fisa_flow)).aggr_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(fisa_flow)).last_hal_aggr_count = hal_aggr_count;
        (*(fisa_flow)).hal_cumultive_ip_len = hal_cumulative_ip_len;
        if (!(!((*(fisa_flow)).head_skb).is_null())) {
            (*(fisa_flow)).napi_flush_cumulative_l4_checksum = (0 as u16);
            (*(fisa_flow)).cur_aggr = (0 as u16);
        }
        (*(fisa_flow)).adjusted_cumulative_ip_length = ((((((((hal_cumulative_ip_len) as u64)).wrapping_sub((((((*(fisa_flow)).cur_aggr) as u64)).wrapping_mul((8u64)))))).wrapping_sub((((*(fisa_flow)).napi_flush_cumulative_ip_length) as u64)))) as u16);
        if (((((*(fisa_flow)).cur_aggr) as i32)) > ((15 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HAL cumulative_ip_length %d\0".as_ptr()) as *const u8), ((b"dp_add_nbuf_to_fisa_flow\0".as_ptr()) as *const u8), ((hal_cumulative_ip_len) as i32));
        }
        if (((((*(fisa_flow)).adjusted_cumulative_ip_length) as i32)) > ((23648 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fisa_flow %pK nbuf %pK\0".as_ptr()) as *const u8), ((b"dp_add_nbuf_to_fisa_flow\0".as_ptr()) as *const u8), fisa_flow, nbuf);
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fisa_flow->adjusted_cumulative_ip_length %d\0".as_ptr()) as *const u8), ((b"dp_add_nbuf_to_fisa_flow\0".as_ptr()) as *const u8), (((*(fisa_flow)).adjusted_cumulative_ip_length) as i32));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HAL cumulative_ip_length %d\0".as_ptr()) as *const u8), ((b"dp_add_nbuf_to_fisa_flow\0".as_ptr()) as *const u8), ((hal_cumulative_ip_len) as i32));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: napi_flush_cumulative_ip_length %d\0".as_ptr()) as *const u8), ((b"dp_add_nbuf_to_fisa_flow\0".as_ptr()) as *const u8), (((*(fisa_flow)).napi_flush_cumulative_ip_length) as i32));
        }
        dp_fisa_record_pkt(fisa_flow, nbuf, rx_tlv_hdr, (*(fisa_hdl)).rx_pkt_tlv_size);
        if ((*(fisa_flow)).is_flow_udp) != 0 {
            dp_rx_fisa_aggr_udp(fisa_hdl, fisa_flow, nbuf);
        } else {
            if ((*(fisa_flow)).is_flow_tcp) != 0 {
                dp_rx_fisa_aggr_tcp(fisa_hdl, fisa_flow, nbuf);
            }
        }
        (*(fisa_flow)).last_accessed_ts = qdf_sched_clock();
        return (0 as i32);
    } // label: invalid_fisa_assist
    return (1 as i32);
    0 as i32
}

// source line 2513
unsafe extern "C" fn dp_is_nbuf_bypass_fisa(mut nbuf: *mut sk_buff, mut vdev: *mut dp_vdev, mut add_tcp_flow_to_fst: bool) -> bool {
    if (((((((((!(add_tcp_flow_to_fst))) && ((((((__anon_rec_32cab81bb447::__bf_get_tcp_proto((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) != 0) || ((((*(vdev)).opmode) == ((((1 as i32)) as u32)))))))) || ((((qdf_nbuf_is_exc_frame(nbuf)) as i32)) != 0))) || ((((qdf_nbuf_is_ipv4_dhcp_pkt(nbuf)) as i32)) != 0))) || ((qdf_nbuf_is_da_mcbc(nbuf)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2537
unsafe extern "C" fn dp_rx_fisa_flush_by_intf_ctx_id(mut dp_intf: *mut wlan_dp_intf, mut rx_ctx_id: u8) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut fisa_hdl: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft);
    let mut ft_size: i32 = (((*(fisa_hdl)).max_entries) as i32);
    let mut i: i32 = 0 as i32;
    dp_rx_fisa_acquire_ft_lock(fisa_hdl, rx_ctx_id);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (ft_size))) { break '__kf_loop_1; }
            if (((((((((*(sw_ft_entry).wrapping_offset((i) as isize))).is_populated) as i32)) != 0) && (((dp_intf) == (((*(sw_ft_entry).wrapping_offset((i) as isize))).dp_intf))))) && (((((((*(sw_ft_entry).wrapping_offset((i) as isize))).napi_id) as i32)) == (((rx_ctx_id) as i32))))) {
                dp_rx_fisa_flush_flow_wrap(((((sw_ft_entry).wrapping_offset((i) as isize))) as *mut dp_fisa_rx_sw_ft));
            }
        }
    }
    dp_rx_fisa_release_ft_lock(fisa_hdl, rx_ctx_id);
    return (0 as u32);
}

// source line 2570
unsafe extern "C" fn dp_fisa_disallowed_for_vdev(mut soc: *mut dp_soc, mut vdev: *mut dp_vdev, mut rx_ctx_id: u8) -> bool {
    let mut dp_intf: *mut wlan_dp_intf = dp_fisa_rx_get_dp_intf_for_vdev(vdev);
    if (!(((*((((&raw mut (*(dp_intf)).fisa_disallowed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) != 0)) {
        if ((*((((&raw mut (*(dp_intf)).fisa_force_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) != 0 {
            (*((((&raw mut (*(dp_intf)).fisa_force_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (0 as u8);
        }
        return ((0 as i32)) != 0;
    }
    if (!(((*((((&raw mut (*(dp_intf)).fisa_force_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) != 0)) {
        dp_rx_fisa_flush_by_intf_ctx_id(dp_intf, rx_ctx_id);
        (*((((&raw mut (*(dp_intf)).fisa_force_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (((1 as i32)) as u8);
    }
    return ((1 as i32)) != 0;
}

// source line 2592
#[inline(always)]
unsafe extern "C" fn wlan_dp_fisa_nbuf_mark_flow_info(mut fisa_flow: *mut dp_fisa_rx_sw_ft, mut nbuf: *mut sk_buff) {
    __anon_rec_3e1355ff3a5f::__bf_set_rx_flow_id((((&raw mut ((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp_ext).ext)) as *mut __anon_rec_3e1355ff3a5f), (*(fisa_flow)).flow_id);
    (((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp_ext).ext).rx_flow_mdata = (*(fisa_flow)).metadata;
    if ((*(fisa_flow)).track_flow_stats) != 0 {
        __anon_rec_3e1355ff3a5f::__bf_set_track_flow((((&raw mut ((((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m).dp_ext).ext)) as *mut __anon_rec_3e1355ff3a5f), (((1 as i32)) as u32));
    }
}

// source line 2601
unsafe extern "C" fn dp_runtime_fisa_aggr_disabled_for_vdev(mut vdev: *mut dp_vdev, mut rx_ctx_id: u8) -> bool {
    let mut dp_intf: *mut wlan_dp_intf = dp_fisa_rx_get_dp_intf_for_vdev(vdev);
    if (!((*(dp_intf)).runtime_disable_rx_fisa_aggr)) {
        if core::hint::unlikely(((*((((&raw mut (*(dp_intf)).fisa_force_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) != 0) {
            (*((((&raw mut (*(dp_intf)).fisa_force_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (0 as u8);
        }
        return ((0 as i32)) != 0;
    }
    dp_rx_fisa_release_ft_lock((*((*(dp_intf)).dp_ctx)).rx_fst, rx_ctx_id);
    if core::hint::unlikely((!(((*((((&raw mut (*(dp_intf)).fisa_force_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) != 0))) {
        dp_rx_fisa_flush_by_intf_ctx_id(dp_intf, rx_ctx_id);
        (*((((&raw mut (*(dp_intf)).fisa_force_flushed)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (((1 as i32)) as u8);
    }
    return ((1 as i32)) != 0;
}

// source line 2623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fisa_rx(mut dp_ctx: *mut wlan_dp_psoc_context, mut vdev: *mut dp_vdev, mut nbuf_list: *mut sk_buff) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut dp_fisa_rx_hdl: *mut dp_rx_fst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_fst);
    let mut head_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut fisa_flow: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut fisa_ret: i32 = 0 as i32;
    let mut rx_ctx_id: u8 = 0 as u8;
    let mut tlv_reo_dest_ind: u32 = 0 as u32;
    let mut reo_id: u8 = 0 as u8;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                soc = cdp_soc_t_to_dp_soc((*(dp_ctx)).cdp_soc);
                dp_fisa_rx_hdl = (*(dp_ctx)).rx_fst;
                rx_ctx_id = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf_list)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
                head_nbuf = nbuf_list;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(head_nbuf).is_null())) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                next_nbuf = (*(head_nbuf)).next;
                qdf_nbuf_set_next(head_nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                if dp_is_nbuf_bypass_fisa(head_nbuf, vdev, (*(dp_fisa_rx_hdl)).add_tcp_flow_to_fst) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if dp_fisa_disallowed_for_vdev(soc, vdev, rx_ctx_id) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (qdf_atomic_read((((&raw mut ((*(dp_ctx)).skip_fisa_param).skip_fisa)) as *mut atomic_t))) != 0 {
                    if (!(((*((((&raw mut ((*(dp_ctx)).skip_fisa_param).fisa_force_flush)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) != 0)) {
                        dp_rx_fisa_flush_by_ctx_id(soc, ((rx_ctx_id) as i32));
                        (*((((&raw mut ((*(dp_ctx)).skip_fisa_param).fisa_force_flush)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (((1 as i32)) as u8);
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                } else {
                    if ((*((((&raw mut ((*(dp_ctx)).skip_fisa_param).fisa_force_flush)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize))) != 0 {
                        (*((((&raw mut ((*(dp_ctx)).skip_fisa_param).fisa_force_flush)) as *mut u8)).wrapping_offset((rx_ctx_id) as isize)) = (0 as u8);
                    }
                }
                qdf_nbuf_push_head(head_nbuf, (((((((*(dp_fisa_rx_hdl)).rx_pkt_tlv_size) as i32)).wrapping_add(((__anon_rec_0514e34a0cc9::__bf_get_l3_hdr_pad((((&raw mut ((((*((((((&raw mut (*(head_nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx).dev).priv_cb_m)) as *const __anon_rec_0514e34a0cc9))) as i32)))) as u64));
                hal_rx_msdu_get_reo_destination_indication((((*(dp_ctx)).hal_soc) as *mut hal_soc_handle), qdf_nbuf_data(head_nbuf), (((&raw mut (tlv_reo_dest_ind))) as *mut u32));
                if core::hint::unlikely(((tlv_reo_dest_ind) == ((0 as u32)))) {
                    qdf_nbuf_free(head_nbuf);
                    head_nbuf = next_nbuf;
                    {
                        if core::hint::likely(!(dp_fisa_rx_hdl).is_null()) {
                            { let __lp = ((&raw mut ((*(dp_fisa_rx_hdl)).stats).incorrect_rdi)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                        }
                    }
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                reo_id = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(head_nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
                dp_rx_fisa_acquire_ft_lock(dp_fisa_rx_hdl, reo_id);
                fisa_flow = dp_rx_get_fisa_flow(dp_fisa_rx_hdl, vdev, head_nbuf);
                if !(fisa_flow).is_null() {
                    { let __lp = ((&raw mut (*(fisa_flow)).num_pkts)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    wlan_dp_fisa_nbuf_mark_flow_info(fisa_flow, head_nbuf);
                    dp_fisa_update_flow_balance_stats(fisa_flow, dp_ctx);
                }
                if ((!(fisa_flow).is_null()) && ((((((*(fisa_flow)).rx_flow_tuple_info).is_exception) as i32)) != 0)) {
                    (*(fisa_flow)).last_accessed_ts = qdf_sched_clock();
                    dp_rx_fisa_release_ft_lock(dp_fisa_rx_hdl, reo_id);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if dp_runtime_fisa_aggr_disabled_for_vdev(vdev, rx_ctx_id) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if core::hint::unlikely(!(qdf_nbuf_get_ext_list(head_nbuf)).is_null()) {
                    if !(fisa_flow).is_null() {
                        dp_rx_fisa_flush_flow(vdev, fisa_flow);
                    }
                    dp_rx_fisa_release_ft_lock(dp_fisa_rx_hdl, reo_id);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(!(fisa_flow).is_null())) {
                    dp_rx_fisa_release_ft_lock(dp_fisa_rx_hdl, reo_id);
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                fisa_ret = dp_add_nbuf_to_fisa_flow(dp_fisa_rx_hdl, vdev, head_nbuf, fisa_flow);
                dp_rx_fisa_release_ft_lock(dp_fisa_rx_hdl, reo_id);
                if ((fisa_ret) == ((0 as i32))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: pull_nbuf
            2 => {
                wlan_dp_nbuf_skip_rx_pkt_tlv(dp_ctx, dp_fisa_rx_hdl, head_nbuf);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: deliver_nbuf
            3 => {
                __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(head_nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
                qdf_nbuf_set_next(head_nbuf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                hex_dump_skb_data(head_nbuf, ((0 as i32)) != 0);
                if (((!(((*(vdev)).osif_rx).is_some()))) || ((((0 as u32)) != ((((*(vdev)).osif_rx).unwrap_unchecked())((((*(vdev)).osif_vdev) as *mut core::ffi::c_void), head_nbuf))))) {
                    qdf_nbuf_free(head_nbuf);
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: next_msdu
            4 => {
                head_nbuf = next_nbuf;
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            5 => {
                return (0 as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 2751
unsafe extern "C" fn dp_rx_fisa_flush_flow_wrap(mut sw_ft: *mut dp_fisa_rx_sw_ft) {
    (*(sw_ft)).napi_flush_cumulative_l4_checksum = (*(sw_ft)).cumulative_l4_checksum;
    (*(sw_ft)).napi_flush_cumulative_ip_length = (*(sw_ft)).hal_cumultive_ip_len;
    dp_rx_fisa_flush_flow((*(sw_ft)).vdev, sw_ft);
    (*(sw_ft)).cur_aggr = (0 as u16);
}

// source line 2768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fisa_flush_by_ctx_id(mut soc: *mut dp_soc, mut napi_id: i32) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut fisa_hdl: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft);
    let mut ft_size: i32 = (((*(fisa_hdl)).max_entries) as i32);
    let mut i: i32 = 0 as i32;
    dp_rx_fisa_acquire_ft_lock(fisa_hdl, ((napi_id) as u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (ft_size))) { break '__kf_loop_1; }
            if ((((((((*(sw_ft_entry).wrapping_offset((i) as isize))).napi_id) as i32)) == (napi_id))) && ((((((*(sw_ft_entry).wrapping_offset((i) as isize))).is_populated) as i32)) != 0)) {
                dp_rx_fisa_flush_flow_wrap(((((sw_ft_entry).wrapping_offset((i) as isize))) as *mut dp_fisa_rx_sw_ft));
            }
        }
    }
    dp_rx_fisa_release_ft_lock(fisa_hdl, ((napi_id) as u8));
    return (0 as u32);
}

// source line 2791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fisa_flush_by_vdev_id(mut soc: *mut dp_soc, mut vdev_id: u8) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut fisa_hdl: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (((*(fisa_hdl)).base) as *mut dp_fisa_rx_sw_ft);
    let mut ft_size: i32 = (((*(fisa_hdl)).max_entries) as i32);
    let mut i: i32 = 0 as i32;
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut reo_id: u8 = 0 as u8;
    vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((2 as i32)) as u32));
    if core::hint::unlikely((!(!(vdev).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev by vdev_id %d\0".as_ptr()) as *const u8), ((b"dp_rx_fisa_flush_by_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (ft_size))) { break '__kf_loop_1; }
            reo_id = ((*(sw_ft_entry).wrapping_offset((i) as isize))).napi_id;
            if ((((reo_id) as i32)) >= ((8 as i32))) {
                continue '__kf_loop_1;
            }
            dp_rx_fisa_acquire_ft_lock(fisa_hdl, reo_id);
            if ((vdev) == (((*(sw_ft_entry).wrapping_offset((i) as isize))).vdev)) {
                dp_rx_fisa_flush_flow_wrap(((((sw_ft_entry).wrapping_offset((i) as isize))) as *mut dp_fisa_rx_sw_ft));
                dp_fisa_rx_fst_del_queue(fisa_hdl, ((i) as u32), vdev);
            }
            dp_rx_fisa_release_ft_lock(fisa_hdl, reo_id);
        }
    }
    dp_vdev_unref_delete(soc, vdev, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 2827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_suspend_fse_cache_flush(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut dp_fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    if !(dp_fst).is_null() {
        if (qdf_atomic_read((((&raw mut (*(dp_fst)).fse_cache_flush_posted)) as *mut atomic_t))) != 0 {
            qdf_timer_sync_cancel((((&raw mut (*(dp_fst)).fse_cache_flush_timer)) as *mut __qdf_timer_t));
        }
        (*(dp_fst)).fse_cache_flush_allow = ((0 as i32)) != 0;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fse cache flush suspended\0".as_ptr()) as *const u8), ((b"dp_suspend_fse_cache_flush\0".as_ptr()) as *const u8));
}

// source line 2841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_resume_fse_cache_flush(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut dp_fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    if !(dp_fst).is_null() {
        qdf_atomic_set((((&raw mut (*(dp_fst)).fse_cache_flush_posted)) as *mut atomic_t), (0 as i32));
        (*(dp_fst)).fse_cache_flush_allow = ((1 as i32)) != 0;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fse cache flush resumed\0".as_ptr()) as *const u8), ((b"dp_resume_fse_cache_flush\0".as_ptr()) as *const u8));
}

// source line 2854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_fisa_dynamic_aggr_size_support(mut dynamic_aggr_size_support: bool) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    (*(dp_ctx)).fisa_dynamic_aggr_size_support = dynamic_aggr_size_support;
}

