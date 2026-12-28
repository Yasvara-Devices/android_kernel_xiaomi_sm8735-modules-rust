// ===========================================================================
// LAYER 1: Module Core Logic — dp_mon_filter
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon_filter.c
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
    pub static mut dp_mon_filter_mode_type_to_str: [*mut i8; 4] = unsafe { { let mut __init: [*mut i8; 4] = core::mem::zeroed();
__init[0] = ((b"DP_MON FILTER MONITOR MODE\0".as_ptr()) as *mut i8);
__init[1] = ((b"DP MON FILTER PKT LOG FULL MODE\0".as_ptr()) as *mut i8);
__init[2] = ((b"DP MON FILTER PKT LOG LITE MODE\0".as_ptr()) as *mut i8);
__init[3] = ((b"DP MON FILTER PKT LOG CBF MODE\0".as_ptr()) as *mut i8);
__init } };
}
pub use __globals::dp_mon_filter_mode_type_to_str;

// source line 63
#[inline(always)]
unsafe extern "C" fn dp_mon_filter_show_filter_1(mut tlv_filter: *mut htt_rx_ring_tlv_filter) {
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"rx_hdr_length: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_rx_hdr_length(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"mgmt_dma_length: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_mgmt_dma_length(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"ctrl_dma_length: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_ctrl_dma_length(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"data_dma_length: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_data_dma_length(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_show_filter(mut mon_pdev: *mut dp_mon_pdev, mut mode: u32, mut filter: *mut dp_mon_filter) {
    let mut tlv_filter: *mut htt_rx_ring_tlv_filter = (((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter);
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"[%s]: Valid: %d\0".as_ptr()) as *const u8), (*((((&raw mut (dp_mon_filter_mode_type_to_str))) as *mut *mut i8)).wrapping_offset((mode) as isize)), (((*(filter)).valid) as i32));
    dp_mon_filter_show_filter_1(tlv_filter);
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"mpdu_start: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_mpdu_start(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"msdu_start: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_msdu_start(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"packet: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_packet(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"msdu_end: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_msdu_end(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"mpdu_end: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_mpdu_end(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"packet_header: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_packet_header(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"attention: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_attention(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"ppdu_start: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_ppdu_start(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"ppdu_end: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_ppdu_end(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"ppdu_end_user_stats: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_ppdu_end_user_stats(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"ppdu_end_user_stats_ext: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_ppdu_end_user_stats_ext(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"ppdu_end_status_done: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_ppdu_end_status_done(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"ppdu_start_user_info: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_ppdu_start_user_info(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"header_per_msdu: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_header_per_msdu(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"enable_fp: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_enable_fp(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"enable_md: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_enable_md(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"enable_mo: %d\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_enable_mo(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"fp_mgmt_filter: 0x%x\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"mo_mgmt_filter: 0x%x\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"fp_ctrl_filter: 0x%x\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"mo_ctrl_filter: 0x%x\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"fp_data_filter: 0x%x\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_fp_data_filter(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"mo_data_filter: 0x%x\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_mo_data_filter(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"md_data_filter: 0x%x\0".as_ptr()) as *const u8), (((*(tlv_filter)).md_data_filter) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"md_mgmt_filter: 0x%x\0".as_ptr()) as *const u8), (((*(tlv_filter)).md_mgmt_filter) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"md_ctrl_filter: 0x%x\0".as_ptr()) as *const u8), (((*(tlv_filter)).md_ctrl_filter) as i32));
    qdf_trace_msg((((115 as i32)) as u32), (((8 as i32)) as u32), ((b"mon_mac_filter: %d\0".as_ptr()) as *const u8), (((*(tlv_filter)).enable_mon_mac_filter) as i32));
}

// source line 154
#[inline(always)]
unsafe extern "C" fn dp_mon_set_fp_phy_err_filter(mut tlv_filter: *mut htt_rx_ring_tlv_filter, mut mon_filter: *mut dp_mon_filter) {
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_h2t_setup(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut srng_type: u32, mut filter: *mut dp_mon_filter) {
    let mut current_mode: i32 = (0 as i32);
    let mut tlv_filter: *mut htt_rx_ring_tlv_filter = (((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    {
        current_mode = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = current_mode; let __nv = (__old).wrapping_add(1); current_mode = __nv; __old }; }
            if !(((current_mode) < ((4 as i32)))) { break '__kf_loop_1; }
            let mut mon_filter: *mut dp_mon_filter = (((((*((*(mon_pdev)).filter).wrapping_offset((current_mode) as isize))).wrapping_offset((srng_type) as isize))) as *mut dp_mon_filter);
            let mut src_filter: u32 = (0 as u32);
            let mut dst_filter: u32 = (0 as u32);
            if (!((*(mon_filter)).valid)) {
                continue '__kf_loop_1;
            }
            (*(filter)).valid = ((1 as i32)) != 0;
            src_filter = (((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)))) & ((4294967295 as u32)));
            dst_filter = (((*((((((tlv_filter) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32)))) & ((4294967295 as u32)));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294967295 as u32))))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (dst_filter)); *__lp = __nv; __nv };
            }
            src_filter = (((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            dst_filter = (((*((((((tlv_filter) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((65535 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (dst_filter)); *__lp = __nv; __nv };
            }
            src_filter = (((((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
            dst_filter = (((((*((((((tlv_filter) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294901760 as u32))))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((dst_filter) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            src_filter = (((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            dst_filter = (((*((((((tlv_filter) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((65535 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (dst_filter)); *__lp = __nv; __nv };
            }
            src_filter = (((((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
            dst_filter = (((((*((((((tlv_filter) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294901760 as u32))))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((dst_filter) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            src_filter = (((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            dst_filter = (((*((((((tlv_filter) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((65535 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (dst_filter)); *__lp = __nv; __nv };
            }
            src_filter = (((((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
            dst_filter = (((((*((((((tlv_filter) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((12 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294901760 as u32))))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((dst_filter) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            src_filter = (((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((16 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            dst_filter = (((*((((((tlv_filter) as *mut u8)).wrapping_offset(((16 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((16 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((65535 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (dst_filter)); *__lp = __nv; __nv };
            }
            src_filter = (((((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((16 as i32)) as isize)) as *mut u32)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
            dst_filter = (((((*((((((tlv_filter) as *mut u8)).wrapping_offset(((16 as i32)) as isize)) as *mut u32)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((16 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294901760 as u32))))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((dst_filter) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            src_filter = (((*(((((((((&raw mut (*(mon_filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter)) as *mut u8)).wrapping_offset(((20 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            dst_filter = (((*((((((tlv_filter) as *mut u8)).wrapping_offset(((20 as i32)) as isize)) as *mut u32)))) & ((((65535 as i32)) as u32)));
            { let __old = dst_filter; let __nv = (__old | (src_filter)); dst_filter = __nv; __nv };
            {
                let mut val: *mut u32 = (((((tlv_filter) as *mut u8)).wrapping_offset(((20 as i32)) as isize)) as *mut u32);
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((65535 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (dst_filter)); *__lp = __nv; __nv };
            }
            dp_mon_set_fp_phy_err_filter(tlv_filter, mon_filter);
            (*(tlv_filter)).enable_mon_mac_filter = ((*(mon_filter)).tlv_filter).enable_mon_mac_filter;
            {
                htt_rx_ring_tlv_filter::__bf_set_rx_hdr_length(((tlv_filter) as *mut htt_rx_ring_tlv_filter), htt_rx_ring_tlv_filter::__bf_get_rx_hdr_length((((&raw mut (*(mon_filter)).tlv_filter)) as *const htt_rx_ring_tlv_filter)));
            }
            {
                (*(tlv_filter)).rx_mpdu_start_wmask = ((*(mon_filter)).tlv_filter).rx_mpdu_start_wmask;
                (*(tlv_filter)).rx_msdu_end_wmask = ((*(mon_filter)).tlv_filter).rx_msdu_end_wmask;
            }
        }
    }
    dp_mon_filter_show_filter(mon_pdev, (0 as u32), filter);
}

// source line 300
unsafe extern "C" fn dp_update_num_mac_rings(mut soc: *mut dp_soc, mut mon_mac_rings: *mut i32) {
    if ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).is_some()) && ((((((*(((*(soc)).cdp_soc).ol_ops)).get_con_mode).unwrap_unchecked())()) == ((0 as u32)))))) && (((((((16 as i32)) as u32)) & ((*(soc)).mon_flags))) != 0)) {
        (*(mon_mac_rings)) = (1 as i32);
    } else {
        dp_update_num_mac_rings_for_dbs(soc, mon_mac_rings);
    }
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_ht2_rx_ring_cfg(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut srng_type: u32, mut tlv_filter: *mut htt_rx_ring_tlv_filter) -> u32 {
    let mut mac_id: i32 = 0 as i32;
    let mut max_mac_rings: i32 = wlan_cfg_get_num_mac_rings((*(pdev)).wlan_cfg_ctx);
    let mut status: u32 = (0 as u32);
    let mut target_type: u32 = hal_get_target_type((*(soc)).hal_soc);
    if ((((srng_type) == ((0 as u32)))) && ((((dp_mon_mode_local_pkt_capture(soc)) as i32)) != 0)) {
        qdf_trace_msg((((115 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: skip rxdma_buf filter cfg for lpc mode\0".as_ptr()) as *const u8), ((b"dp_mon_ht2_rx_ring_cfg\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if ((srng_type) == ((((1 as i32)) as u32))) {
        dp_update_num_mac_rings(soc, (((&raw mut (max_mac_rings))) as *mut i32));
    }
    qdf_trace_msg((((115 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: srng type %d Max_mac_rings %d \0".as_ptr()) as *const u8), ((b"dp_mon_ht2_rx_ring_cfg\0".as_ptr()) as *const u8), soc, srng_type, max_mac_rings);
    {
        mac_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < (max_mac_rings))) { break '__kf_loop_1; }
            let mut mac_for_pdev: i32 = dp_get_mac_id_for_pdev(((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
            let mut lmac_id: i32 = dp_get_lmac_id_for_pdev_id(soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
            let mut hal_ring_type: i32 = 0 as i32;
            let mut ring_buf_size: i32 = 0 as i32;
            let mut hal_ring_hdl: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
            match ((srng_type) as i128) {
                0 => '__kf_sw_2: {
                    if ((target_type) == ((((36 as i32)) as u32))) {
                        hal_ring_hdl = ((*((((&raw mut (*(soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).hal_srng;
                        ring_buf_size = (1664 as i32);
                    } else {
                        hal_ring_hdl = ((*((((&raw mut (*(pdev)).rx_mac_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).hal_srng;
                        ring_buf_size = (1664 as i32);
                    }
                    hal_ring_type = (14 as i32);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    if (mac_id) != 0 {
                        qdf_udelay((100 as i32));
                    }
                    hal_ring_hdl = ((*((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).hal_srng;
                    hal_ring_type = (17 as i32);
                    ring_buf_size = (((1472 as u64)) as i32);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    hal_ring_hdl = ((*((((&raw mut (*(soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).hal_srng;
                    hal_ring_type = (16 as i32);
                    ring_buf_size = (1664 as i32);
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    hal_ring_hdl = ((*((((&raw mut (*(soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))).hal_srng;
                    hal_ring_type = (18 as i32);
                    ring_buf_size = (1664 as i32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    return (((16 as i32)) as u32);
                },
            }
            if (!(!(hal_ring_hdl).is_null())) {
                continue '__kf_loop_1;
            }
            status = ((htt_h2t_rx_ring_cfg((*(soc)).htt_handle, mac_for_pdev, hal_ring_hdl, hal_ring_type, ring_buf_size, tlv_filter)) as u32);
            if ((status) != ((0 as u32))) {
                return status;
            }
        }
    }
    return status;
}

// source line 495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_set_reset_mon_mac_filter(mut pdev: *mut dp_pdev, mut val: bool) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_set_reset_mon_mac_filter).is_some())) {
        (((*(mon_ops)).mon_filter_set_reset_mon_mac_filter).unwrap_unchecked())(pdev, val);
    }
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_setup_mon_mode(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_setup_rx_mon_mode).is_some())) {
        (((*(mon_ops)).mon_filter_setup_rx_mon_mode).unwrap_unchecked())(pdev);
    }
}

// source line 533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_setup_tx_mon_mode(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_setup_tx_mon_mode).is_some())) {
        (((*(mon_ops)).mon_filter_setup_tx_mon_mode).unwrap_unchecked())(pdev);
    }
}

// source line 542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_tx_mon_mode(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_reset_tx_mon_mode).is_some())) {
        (((*(mon_ops)).mon_filter_reset_tx_mon_mode).unwrap_unchecked())(pdev);
    }
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_mon_mode(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_reset_rx_mon_mode).is_some())) {
        (((*(mon_ops)).mon_filter_reset_rx_mon_mode).unwrap_unchecked())(pdev);
    }
}

// source line 562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_hdr_length_set(mut msg_word: *mut u32, mut tlv_filter: *mut htt_rx_ring_tlv_filter) {
    if (((!(!(msg_word).is_null()))) || ((!(!(tlv_filter).is_null())))) {
        return;
    }
    {
        if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_rx_hdr_length(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((7 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon_filter.c\0".as_ptr()) as *mut u8), (569 as i32), ((b"!((tlv_filter->rx_hdr_length) & ~((HTT_RX_RING_SELECTION_CFG_RX_HDR_LEN_CHK_M) >> (HTT_RX_RING_SELECTION_CFG_RX_HDR_LEN_CHK_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((htt_rx_ring_tlv_filter::__bf_get_rx_hdr_length(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((25 as i32)) as u32))) & ((100663296 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((htt_rx_ring_tlv_filter::__bf_get_rx_hdr_length(((tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((26 as i32)) as u32))) & ((268435456 as i32)))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_setup_rx_pkt_log_full(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_setup_rx_pkt_log_full).is_some())) {
        (((*(mon_ops)).mon_filter_setup_rx_pkt_log_full).unwrap_unchecked())(pdev);
    }
}

// source line 588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_rx_pkt_log_full(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_reset_rx_pkt_log_full).is_some())) {
        (((*(mon_ops)).mon_filter_reset_rx_pkt_log_full).unwrap_unchecked())(pdev);
    }
}

// source line 597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_setup_rx_pkt_log_lite(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_setup_rx_pkt_log_lite).is_some())) {
        (((*(mon_ops)).mon_filter_setup_rx_pkt_log_lite).unwrap_unchecked())(pdev);
    }
}

// source line 606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_rx_pkt_log_lite(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_reset_rx_pkt_log_lite).is_some())) {
        (((*(mon_ops)).mon_filter_reset_rx_pkt_log_lite).unwrap_unchecked())(pdev);
    }
}

// source line 615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_setup_rx_pkt_log_cbf(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_setup_rx_pkt_log_cbf).is_some())) {
        (((*(mon_ops)).mon_filter_setup_rx_pkt_log_cbf).unwrap_unchecked())(pdev);
    }
}

// source line 624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_rx_pktlog_cbf(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).mon_filter_reset_rx_pkt_log_cbf).is_some())) {
        (((*(mon_ops)).mon_filter_reset_rx_pkt_log_cbf).unwrap_unchecked())(pdev);
    }
}

// source line 654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_update(mut pdev: *mut dp_pdev) -> u32 {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if (!(!(mon_ops).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rx mon filter update failed ops uninitialized\0".as_ptr()) as *const u8), ((b"dp_mon_filter_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).rx_mon_filter_update).is_some())) {
        (((*(mon_ops)).rx_mon_filter_update).unwrap_unchecked())(pdev);
    }
    return (0 as u32);
}

// source line 670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_tx_mon_filter_update(mut pdev: *mut dp_pdev) -> u32 {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if (!(!(mon_ops).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx mon filter update failed ops uninitialized\0".as_ptr()) as *const u8), ((b"dp_tx_mon_filter_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((!(mon_ops).is_null()) && (((*(mon_ops)).tx_mon_filter_update).is_some())) {
        (((*(mon_ops)).tx_mon_filter_update).unwrap_unchecked())(pdev);
    }
    return (0 as u32);
}

// source line 694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filters_reset(mut pdev: *mut dp_pdev) {
}

// source line 700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_reset_mon_srng(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut mon_srng_type: u32) {
    let mut tlv_filter: htt_rx_ring_tlv_filter = { let mut __init: htt_rx_ring_tlv_filter = core::mem::zeroed();
htt_rx_ring_tlv_filter::__bf_set_mpdu_start(&raw mut __init, (0 as u32));
__init };
    if ((dp_mon_ht2_rx_ring_cfg(soc, pdev, mon_srng_type, (((&raw mut (tlv_filter))) as *mut htt_rx_ring_tlv_filter))) != ((0 as u32))) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Monitor destination ring filter setting failed\0".as_ptr()) as *const u8), ((b"dp_mon_filter_reset_mon_srng\0".as_ptr()) as *const u8), soc);
    }
}

// source line 720
#[inline(always)]
unsafe extern "C" fn dp_mon_filter_adjust(mut pdev: *mut dp_pdev, mut filter: *mut dp_mon_filter) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    match ((hal_get_target_type((*(soc)).hal_soc)) as i128) {
        31 | 34 | 37 | 40 | 42 => '__kf_sw_1: {
            htt_rx_ring_tlv_filter::__bf_set_msdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
            htt_rx_ring_tlv_filter::__bf_set_mpdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
            htt_rx_ring_tlv_filter::__bf_set_packet_header((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
            htt_rx_ring_tlv_filter::__bf_set_attention((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
            dp_htt_rxdma_ring_wmask_cfg(soc, (((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_set_mon_cmn(mut pdev: *mut dp_pdev, mut filter: *mut dp_mon_filter) {
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    htt_rx_ring_tlv_filter::__bf_set_mpdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_packet((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_mpdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_packet_header((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_attention((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats_ext((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_status_done((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_header_per_msdu((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_fp((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((if ((((((*(mon_pdev)).mon_filter_mode) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_mo((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((if ((((((*(mon_pdev)).mon_filter_mode) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_mgmt_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((*(mon_pdev)).fp_mgmt_filter) as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_ctrl_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((*(mon_pdev)).fp_ctrl_filter) as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_data_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((*(mon_pdev)).fp_data_filter) as u32));
    htt_rx_ring_tlv_filter::__bf_set_mo_mgmt_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((*(mon_pdev)).mo_mgmt_filter) as u32));
    htt_rx_ring_tlv_filter::__bf_set_mo_ctrl_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((*(mon_pdev)).mo_ctrl_filter) as u32));
    htt_rx_ring_tlv_filter::__bf_set_mo_data_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((*(mon_pdev)).mo_data_filter) as u32));
    htt_rx_ring_tlv_filter::__bf_set_offset_valid((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    dp_mon_filter_adjust(pdev, filter);
}

// source line 774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_set_status_cmn(mut mon_pdev: *mut dp_mon_pdev, mut filter: *mut dp_mon_filter) {
    htt_rx_ring_tlv_filter::__bf_set_mpdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_packet((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_mpdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_attention((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats_ext((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_status_done((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_start_user_info((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_fp((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_md((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_mgmt_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((65535 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_ctrl_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((65535 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_data_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((65535 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_offset_valid((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    if ((((((*(mon_pdev)).mon_filter_mode) as i32)) & ((2 as i32)))) != 0 {
        htt_rx_ring_tlv_filter::__bf_set_enable_mo((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
        htt_rx_ring_tlv_filter::__bf_set_mo_mgmt_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((65535 as i32)) as u32));
        htt_rx_ring_tlv_filter::__bf_set_mo_ctrl_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((65535 as i32)) as u32));
        htt_rx_ring_tlv_filter::__bf_set_mo_data_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((65535 as i32)) as u32));
    } else {
        htt_rx_ring_tlv_filter::__bf_set_enable_mo((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    }
}

// source line 806
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_set_status_cbf(mut pdev: *mut dp_pdev, mut filter: *mut dp_mon_filter) {
    htt_rx_ring_tlv_filter::__bf_set_mpdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_packet((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_mpdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_attention((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats_ext((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_status_done((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_start_user_info((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_fp((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_md((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_mgmt_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((16384 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_ctrl_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_data_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_offset_valid((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_mo((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_set_cbf_cmn(mut pdev: *mut dp_pdev, mut filter: *mut dp_mon_filter) {
    htt_rx_ring_tlv_filter::__bf_set_mpdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_packet((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_msdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_mpdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_attention((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_start((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_user_stats_ext((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_end_status_done((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_ppdu_start_user_info((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_fp((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((1 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_md((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_fp_mgmt_filter((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (((16384 as i32)) as u32));
    htt_rx_ring_tlv_filter::__bf_set_offset_valid((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
    htt_rx_ring_tlv_filter::__bf_set_enable_mo((((&raw mut (*(filter)).tlv_filter)) as *mut htt_rx_ring_tlv_filter), (0 as u32));
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_dealloc(mut mon_pdev: *mut dp_mon_pdev) {
    let mut mode: u32 = 0 as u32;
    let mut mon_filter: *mut *mut dp_mon_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_mon_filter);
    if (!(!(mon_pdev).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Monitor pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_dealloc\0".as_ptr()) as *const u8));
        return;
    }
    mon_filter = (*(mon_pdev)).filter;
    if (!(!(mon_filter).is_null())) {
        qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Found NULL memory for the Monitor filter\0".as_ptr()) as *const u8), ((b"dp_mon_filter_dealloc\0".as_ptr()) as *const u8));
        return;
    }
    {
        mode = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mode; let __nv = (__old).wrapping_add(1); mode = __nv; __old }; }
            if !(((mode) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(!((*(mon_filter).wrapping_offset((mode) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            __qdf_mem_free((((*(mon_filter).wrapping_offset((mode) as isize))) as *mut core::ffi::c_void));
            (*(mon_filter).wrapping_offset((mode) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_filter);
        }
    }
    __qdf_mem_free(((mon_filter) as *mut core::ffi::c_void));
    (*(mon_pdev)).filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_mon_filter);
}

// source line 888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_filter_alloc(mut mon_pdev: *mut dp_mon_pdev) -> *mut *mut dp_mon_filter {
    let mut mon_filter: *mut *mut dp_mon_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_mon_filter);
    let mut mode: u32 = 0 as u32;
    '__lbl_fail: {
        mon_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_mon_filter);
        if (!(!(mon_pdev).is_null())) {
            qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev Context is null\0".as_ptr()) as *const u8), ((b"dp_mon_filter_alloc\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_mon_filter);
        }
        mon_filter = ((__qdf_mem_malloc((32 as u64), ((b"dp_mon_filter_alloc\0".as_ptr()) as *const u8), (((900 as i32)) as u32))) as *mut *mut dp_mon_filter);
        if (!(!(mon_filter).is_null())) {
            qdf_trace_msg((((115 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Monitor filter mem allocation failed\0".as_ptr()) as *const u8), ((b"dp_mon_filter_alloc\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_mon_filter);
        }
        qdf_mem_zero(((mon_filter) as *mut core::ffi::c_void), (((32 as u64)) as u32));
        {
            mode = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mode; let __nv = (__old).wrapping_add(1); mode = __nv; __old }; }
                if !(((mode) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                (*(mon_filter).wrapping_offset((mode) as isize)) = ((__qdf_mem_malloc((460 as u64), ((b"dp_mon_filter_alloc\0".as_ptr()) as *const u8), (((914 as i32)) as u32))) as *mut dp_mon_filter);
                if (!(!((*(mon_filter).wrapping_offset((mode) as isize))).is_null())) {
                    (*(mon_pdev)).filter = mon_filter;
                    break '__lbl_fail;
                }
            }
        }
        return mon_filter;
    } // label: fail
    dp_mon_filter_dealloc(mon_pdev);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_mon_filter);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_mon_filter)
}

