// ===========================================================================
// LAYER 1: Module Core Logic — wma_he
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_he.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
unsafe extern "C" fn wma_he_ppet_merge(mut host_ppet: *mut u8, mut byte_idx_p: *mut i32, mut used_p: *mut i32, mut ppet: u8) {
    let mut byte_idx: i32 = (*(byte_idx_p));
    let mut used: i32 = (*(used_p));
    let mut lshift: i32 = 0 as i32;
    let mut rshift: i32 = 0 as i32;
    if ((used) <= ((5 as i32))) {
        lshift = used;
        { let __lp = (((host_ppet).wrapping_offset((byte_idx) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((ppet) as i32)) << ((lshift) as u32))) as u8))); *__lp = __nv; __nv };
        { let __old = used; let __nv = __old.wrapping_add((3 as i32)); used = __nv; __nv };
        if ((used) == ((8 as i32))) {
            used = (0 as i32);
            { let __old = byte_idx; let __nv = (__old).wrapping_add(1); byte_idx = __nv; __old };
        }
    } else {
        lshift = used;
        rshift = (((8 as i32)).wrapping_sub(used));
        { let __lp = (((host_ppet).wrapping_offset((byte_idx) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((ppet) as i32)) << ((lshift) as u32))) as u8))); *__lp = __nv; __nv };
        { let __old = byte_idx; let __nv = (__old).wrapping_add(1); byte_idx = __nv; __old };
        used = (0 as i32);
        { let __lp = (((host_ppet).wrapping_offset((byte_idx) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((ppet) as i32)) >> ((rshift) as u32))) as u8))); *__lp = __nv; __nv };
        { let __old = used; let __nv = __old.wrapping_add((((3 as i32)).wrapping_sub(rshift))); used = __nv; __nv };
    }
    (*(byte_idx_p)) = byte_idx;
    (*(used_p)) = used;
}

// source line 88
unsafe extern "C" fn wma_he_populate_ppet(mut ppet: *mut u32, mut nss: i32, mut ru: i32, mut host_ppet: *mut u8, mut req_byte: i32) {
    let mut byte_idx: i32 = (0 as i32);
    let mut used: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ppet16: u8 = 0 as u8;
    let mut ppet8: u8 = 0 as u8;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"nss: %d ru: %d req_byte: %d\0".as_ptr()) as *const u8), nss, ru, req_byte);
    used = (7 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (nss))) { break '__kf_loop_1; }
            {
                j = (1 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) <= (ru))) { break '__kf_loop_2; }
                    ppet16 = (((((((*(ppet).wrapping_offset((i) as isize))) >> ((((((((j).wrapping_sub((1 as i32)))) & ((3 as i32)))).wrapping_mul((6 as i32)))) as u32))) & ((((7 as i32)) as u32)))) as u8);
                    ppet8 = (((((((*(ppet).wrapping_offset((i) as isize))) >> ((((((((((j).wrapping_sub((1 as i32)))) & ((3 as i32)))).wrapping_mul((6 as i32)))).wrapping_add((3 as i32)))) as u32))) & ((((7 as i32)) as u32)))) as u8);
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"ppet16 (nss:%d ru:%d): %04x\0".as_ptr()) as *const u8), i, j, ((ppet16) as i32));
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"ppet8 (nss:%d ru:%d): %04x\0".as_ptr()) as *const u8), i, j, ((ppet8) as i32));
                    wma_he_ppet_merge(host_ppet, (((&raw mut (byte_idx))) as *mut i32), (((&raw mut (used))) as *mut i32), ppet16);
                    wma_he_ppet_merge(host_ppet, (((&raw mut (byte_idx))) as *mut i32), (((&raw mut (used))) as *mut i32), ppet8);
                }
            }
        }
    }
}

// source line 123
unsafe extern "C" fn wma_convert_he_ppet(mut he_ppet: *mut u8, mut ppet: *mut wmi_host_ppe_threshold) {
    let mut bits: i32 = 0 as i32;
    let mut req_byte: i32 = 0 as i32;
    let mut hdr: *mut ppet_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppet_hdr);
    let mut ru_count: u8 = 0 as u8;
    let mut mask: u8 = 0 as u8;
    let mut ppet_1: *mut ppe_threshold = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppe_threshold);
    if (!(!(ppet).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PPET is NULL\0".as_ptr()) as *const u8), ((b"wma_convert_he_ppet\0".as_ptr()) as *const u8));
        qdf_mem_zero(((he_ppet) as *mut core::ffi::c_void), (((25 as i32)) as u32));
        return;
    }
    hdr = ((he_ppet) as *mut ppet_hdr);
    ppet_hdr::__bf_set_nss(((hdr) as *mut ppet_hdr), (((*(ppet)).numss_m1) as u8));
    ppet_hdr::__bf_set_ru_idx_mask(((hdr) as *mut ppet_hdr), (((*(ppet)).ru_bit_mask) as u8));
    mask = ppet_hdr::__bf_get_ru_idx_mask(((hdr) as *const ppet_hdr));
    {
        ru_count = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mask; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); mask = __nv; __nv }; }
            if !((mask) != 0) { break '__kf_loop_1; }
            if (((((mask) as i32)) & ((1 as i32)))) != 0 {
                { let __old = ru_count; let __nv = (__old).wrapping_add(1); ru_count = __nv; __old };
            }
        }
    }
    bits = (((7 as i32)).wrapping_add(((((((((ppet_hdr::__bf_get_nss(((hdr) as *const ppet_hdr))) as i32)).wrapping_add((1 as i32)))).wrapping_mul(((ru_count) as i32)))).wrapping_mul((6 as i32)))));
    req_byte = (({ let __a: i32 = bits; let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)));
    wma_he_populate_ppet((((&raw mut (*(ppet)).ppet16_ppet8_ru3_ru0)) as *mut u32), ((((ppet_hdr::__bf_get_nss(((hdr) as *const ppet_hdr))) as i32)).wrapping_add((1 as i32))), ((ru_count) as i32), he_ppet, req_byte);
}

// source line 174
unsafe extern "C" fn wma_convert_he_cap(mut he_cap: *mut sDot11fIEhe_cap, mut mac_cap: *mut u32, mut phy_cap: *mut u32, mut supp_mcs: u32, mut tx_chain_mask: u32, mut rx_chain_mask: u32, mut mcs_12_13_supp: *mut u16) {
    let mut nss: u8 = 0 as u8;
    let mut chan_width: u8 = 0 as u8;
    let mut rx_mcs_le_80: u16 = 0 as u16;
    let mut tx_mcs_le_80: u16 = 0 as u16;
    let mut rx_mcs_160: u16 = 0 as u16;
    let mut tx_mcs_160: u16 = 0 as u16;
    nss = (((if ((wma_get_num_of_setbits_from_bitmask(tx_chain_mask)) > (wma_get_num_of_setbits_from_bitmask(rx_chain_mask))) { wma_get_num_of_setbits_from_bitmask(tx_chain_mask) } else { wma_get_num_of_setbits_from_bitmask(rx_chain_mask) })) as u8);
    (*(he_cap)).present = (((1 as i32)) as u8);
    sDot11fIEhe_cap::__bf_set_htc_he(((he_cap) as *mut sDot11fIEhe_cap), (((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_twt_request(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_twt_responder(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_fragmentation(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((3 as u32))));
    sDot11fIEhe_cap::__bf_set_max_num_frag_msdu_amsdu_exp(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEhe_cap::__bf_set_min_frag_size(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((3 as u32))));
    sDot11fIEhe_cap::__bf_set_trigger_frm_mac_pad(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((10 as i32)) as u32))) & ((3 as u32))));
    sDot11fIEhe_cap::__bf_set_multi_tid_aggr_rx_supp(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((23 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_he_link_adaptation(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((15 as i32)) as u32))) & ((3 as u32))));
    sDot11fIEhe_cap::__bf_set_all_ack(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((17 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_trigd_rsp_sched(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((18 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_a_bsr(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((19 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_broadcast_twt(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((20 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_ba_32bit_bitmap(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((21 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_mu_cascade(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((22 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_ack_enabled_multitid(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((23 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_omi_a_ctrl(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((25 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_ofdma_ra(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((26 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_max_ampdu_len_exp_ext(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((27 as i32)) as u32))) & ((3 as u32))));
    sDot11fIEhe_cap::__bf_set_amsdu_frag(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((29 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_flex_twt_sched(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_rx_ctrl_frame(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_bsrp_ampdu_aggr(((he_cap) as *mut sDot11fIEhe_cap), (((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_qtp(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_a_bqr(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_spatial_reuse_param_rspder(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_ndp_feedback_supp(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_ops_supp(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_amsdu_in_ampdu(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((6 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_multi_tid_aggr_tx_supp(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((7 as i32)) as u32))) & ((7 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_he_sub_ch_sel_tx_supp(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((10 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_ul_2x996_tone_ru_supp(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((11 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_om_ctrl_ul_mu_data_dis_rx(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((12 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_he_dynamic_smps(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((13 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_punctured_sounding_supp(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((14 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_ht_vht_trg_frm_rx_supp(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((15 as i32)) as u32))) & ((1 as u32)))) as u16));
    (*(mcs_12_13_supp)) = (((((((*(mac_cap).wrapping_offset(((1 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((65535 as u32)))) as u16);
    chan_width = (((((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((127 as u32)))) as u8);
    sDot11fIEhe_cap::__bf_set_chan_width_0(((he_cap) as *mut sDot11fIEhe_cap), ((((((chan_width) as i32)) & ((1 as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_1(((he_cap) as *mut sDot11fIEhe_cap), ((((((((chan_width) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_2(((he_cap) as *mut sDot11fIEhe_cap), ((((((((chan_width) as i32)) >> (((2 as i32)) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_3(((he_cap) as *mut sDot11fIEhe_cap), ((((((((chan_width) as i32)) >> (((3 as i32)) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_4(((he_cap) as *mut sDot11fIEhe_cap), ((((((((chan_width) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_5(((he_cap) as *mut sDot11fIEhe_cap), ((((((((chan_width) as i32)) >> (((5 as i32)) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_6(((he_cap) as *mut sDot11fIEhe_cap), ((((((((chan_width) as i32)) >> (((6 as i32)) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_rx_pream_puncturing(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((15 as u32))));
    sDot11fIEhe_cap::__bf_set_device_class(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((12 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_ldpc_coding(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((13 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_he_1x_ltf_800_gi_ppdu(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((14 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_midamble_tx_rx_max_nsts(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((15 as i32)) as u32))) & ((3 as u32))));
    sDot11fIEhe_cap::__bf_set_he_4x_ltf_3200_gi_ndp(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((17 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_rx_stbc_lt_80mhz(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((19 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_lt_80mhz(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((18 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_rx_stbc_gt_80mhz(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_gt_80mhz(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_doppler(((he_cap) as *mut sDot11fIEhe_cap), (((((((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((21 as i32)) as u32))) & ((1 as u32)))) << (((1 as i32)) as u32))) | ((((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((20 as i32)) as u32))) & ((1 as u32))))));
    sDot11fIEhe_cap::__bf_set_ul_mu(((he_cap) as *mut sDot11fIEhe_cap), (((((((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((23 as i32)) as u32))) & ((1 as u32)))) << (((1 as i32)) as u32))) | ((((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((22 as i32)) as u32))) & ((1 as u32))))));
    sDot11fIEhe_cap::__bf_set_dcm_enc_tx(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((24 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEhe_cap::__bf_set_dcm_enc_rx(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((27 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEhe_cap::__bf_set_ul_he_mu(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_su_beamformer(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_su_beamformee(((he_cap) as *mut sDot11fIEhe_cap), (((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_mu_beamformer(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_bfee_sts_lt_80(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEhe_cap::__bf_set_bfee_sts_gt_80(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEhe_cap::__bf_set_num_sounding_lt_80(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEhe_cap::__bf_set_num_sounding_gt_80(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((11 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEhe_cap::__bf_set_su_feedback_tone16(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((14 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_mu_feedback_tone16(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((15 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_codebook_su(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_codebook_mu(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((17 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_beamforming_feedback(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((18 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEhe_cap::__bf_set_he_er_su_ppdu(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((21 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_dl_mu_mimo_part_bw(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((22 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_ppet_present(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((23 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_srp(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((24 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_power_boost(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((25 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_he_ltf_800_gi_4x(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((26 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_max_nc(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((27 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_gt_80mhz(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_rx_stbc_gt_80mhz(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEhe_cap::__bf_set_er_he_ltf_800_gi_4x(((he_cap) as *mut sDot11fIEhe_cap), (((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_40Mhz_2G(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_160_80p80Mhz(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_he_ppdu_80_in_160_80p80Mhz(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_er_1x_he_ltf_gi(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_midamble_tx_rx_1x_he_ltf(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_dcm_max_bw(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((6 as i32)) as u32))) & ((3 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_longer_than_16_he_sigb_ofdm_sym(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_non_trig_cqi_feedback(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((9 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_tx_1024_qam_lt_242_tone_ru(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((10 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_rx_1024_qam_lt_242_tone_ru(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((11 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_rx_full_bw_su_he_mu_compress_sigb(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((12 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEhe_cap::__bf_set_rx_full_bw_su_he_mu_non_cmpr_sigb(((he_cap) as *mut sDot11fIEhe_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((13 as i32)) as u32))) & ((1 as u32)))) as u16));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"supported_mcs: 0x%08x\0".as_ptr()) as *const u8), supp_mcs);
    rx_mcs_le_80 = ((((supp_mcs) & ((((65535 as i32)) as u32)))) as u16);
    tx_mcs_le_80 = ((((supp_mcs) & ((((65535 as i32)) as u32)))) as u16);
    rx_mcs_160 = ((((((supp_mcs) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
    tx_mcs_160 = ((((((supp_mcs) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
    if ((((nss) as i32)) == ((1 as i32))) {
        { let __old = rx_mcs_le_80; let __nv = (__old | ((((!((3 as i32)))) as u16))); rx_mcs_le_80 = __nv; __nv };
        { let __old = tx_mcs_le_80; let __nv = (__old | ((((!((3 as i32)))) as u16))); tx_mcs_le_80 = __nv; __nv };
        { let __old = rx_mcs_160; let __nv = (__old | ((((!((3 as i32)))) as u16))); rx_mcs_160 = __nv; __nv };
        { let __old = tx_mcs_160; let __nv = (__old | ((((!((3 as i32)))) as u16))); tx_mcs_160 = __nv; __nv };
    }
    (*(he_cap)).rx_he_mcs_map_lt_80 = rx_mcs_le_80;
    (*(he_cap)).tx_he_mcs_map_lt_80 = tx_mcs_le_80;
    (*((((((&raw mut (*(he_cap)).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))) = rx_mcs_160;
    (*((((((&raw mut (*(he_cap)).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))) = tx_mcs_160;
    (*((((((&raw mut (*(he_cap)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))) = rx_mcs_160;
    (*((((((&raw mut (*(he_cap)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))) = tx_mcs_160;
}

// source line 352
unsafe extern "C" fn wma_derive_ext_he_cap(mut he_cap: *mut sDot11fIEhe_cap, mut new_cap: *mut sDot11fIEhe_cap, mut is_5g_cap: bool) {
    let mut mcs_1: u16 = 0 as u16;
    let mut mcs_2: u16 = 0 as u16;
    if (!(((*(he_cap)).present) != 0)) {
        qdf_mem_copy(((he_cap) as *mut core::ffi::c_void), ((new_cap) as *const core::ffi::c_void), (((60u64)) as u32));
        (*(he_cap)).present = (((1 as i32)) as u8);
        return;
    }
    sDot11fIEhe_cap::__bf_set_htc_he(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_htc_he(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_htc_he(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_htc_he(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_htc_he(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_twt_request(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_twt_request(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_twt_request(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_twt_request(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_twt_request(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_twt_responder(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_twt_responder(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_twt_responder(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_twt_responder(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_twt_responder(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_fragmentation(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_fragmentation(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_fragmentation(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_fragmentation(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_fragmentation(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_max_num_frag_msdu_amsdu_exp(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_max_num_frag_msdu_amsdu_exp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_max_num_frag_msdu_amsdu_exp(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_max_num_frag_msdu_amsdu_exp(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_max_num_frag_msdu_amsdu_exp(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_min_frag_size(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_min_frag_size(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_min_frag_size(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_min_frag_size(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_min_frag_size(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_trigger_frm_mac_pad(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_multi_tid_aggr_rx_supp(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_rx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_rx_supp(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_rx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_rx_supp(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_he_link_adaptation(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_he_link_adaptation(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_he_link_adaptation(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_he_link_adaptation(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_he_link_adaptation(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_all_ack(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_all_ack(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_all_ack(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_all_ack(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_all_ack(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_trigd_rsp_sched(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_trigd_rsp_sched(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_trigd_rsp_sched(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_trigd_rsp_sched(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_trigd_rsp_sched(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_a_bsr(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_a_bsr(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_a_bsr(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_a_bsr(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_a_bsr(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_broadcast_twt(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_broadcast_twt(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_broadcast_twt(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_broadcast_twt(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_broadcast_twt(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_ba_32bit_bitmap(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_ba_32bit_bitmap(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_ba_32bit_bitmap(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_ba_32bit_bitmap(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_ba_32bit_bitmap(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_mu_cascade(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_mu_cascade(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_mu_cascade(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_mu_cascade(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_mu_cascade(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_ack_enabled_multitid(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_ack_enabled_multitid(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_ack_enabled_multitid(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_ack_enabled_multitid(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_ack_enabled_multitid(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_omi_a_ctrl(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_omi_a_ctrl(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_omi_a_ctrl(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_omi_a_ctrl(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_omi_a_ctrl(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_ofdma_ra(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_ofdma_ra(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_ofdma_ra(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_ofdma_ra(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_ofdma_ra(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_max_ampdu_len_exp_ext(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_max_ampdu_len_exp_ext(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_max_ampdu_len_exp_ext(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_max_ampdu_len_exp_ext(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_max_ampdu_len_exp_ext(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_amsdu_frag(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_amsdu_frag(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_amsdu_frag(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_amsdu_frag(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_amsdu_frag(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_flex_twt_sched(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_flex_twt_sched(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_flex_twt_sched(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_flex_twt_sched(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_flex_twt_sched(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_rx_ctrl_frame(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_rx_ctrl_frame(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_rx_ctrl_frame(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_rx_ctrl_frame(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_rx_ctrl_frame(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_bsrp_ampdu_aggr(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_bsrp_ampdu_aggr(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_bsrp_ampdu_aggr(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_bsrp_ampdu_aggr(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_bsrp_ampdu_aggr(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_qtp(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_qtp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_qtp(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_qtp(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_qtp(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_a_bqr(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_a_bqr(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_a_bqr(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_a_bqr(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_a_bqr(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_spatial_reuse_param_rspder(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_spatial_reuse_param_rspder(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_spatial_reuse_param_rspder(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_spatial_reuse_param_rspder(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_spatial_reuse_param_rspder(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_ndp_feedback_supp(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_ndp_feedback_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_ndp_feedback_supp(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_ndp_feedback_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_ndp_feedback_supp(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_ops_supp(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_ops_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_ops_supp(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_ops_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_ops_supp(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_amsdu_in_ampdu(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_amsdu_in_ampdu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_amsdu_in_ampdu(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_amsdu_in_ampdu(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_amsdu_in_ampdu(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_chan_width_0(((he_cap) as *mut sDot11fIEhe_cap), ((((((sDot11fIEhe_cap::__bf_get_chan_width_0(((he_cap) as *const sDot11fIEhe_cap))) as i32)) | (((sDot11fIEhe_cap::__bf_get_chan_width_0(((new_cap) as *const sDot11fIEhe_cap))) as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_1(((he_cap) as *mut sDot11fIEhe_cap), ((((((sDot11fIEhe_cap::__bf_get_chan_width_1(((he_cap) as *const sDot11fIEhe_cap))) as i32)) | (((sDot11fIEhe_cap::__bf_get_chan_width_1(((new_cap) as *const sDot11fIEhe_cap))) as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_2(((he_cap) as *mut sDot11fIEhe_cap), ((((((sDot11fIEhe_cap::__bf_get_chan_width_2(((he_cap) as *const sDot11fIEhe_cap))) as i32)) | (((sDot11fIEhe_cap::__bf_get_chan_width_2(((new_cap) as *const sDot11fIEhe_cap))) as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_3(((he_cap) as *mut sDot11fIEhe_cap), ((((((sDot11fIEhe_cap::__bf_get_chan_width_3(((he_cap) as *const sDot11fIEhe_cap))) as i32)) | (((sDot11fIEhe_cap::__bf_get_chan_width_3(((new_cap) as *const sDot11fIEhe_cap))) as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_4(((he_cap) as *mut sDot11fIEhe_cap), ((((((sDot11fIEhe_cap::__bf_get_chan_width_4(((he_cap) as *const sDot11fIEhe_cap))) as i32)) | (((sDot11fIEhe_cap::__bf_get_chan_width_4(((new_cap) as *const sDot11fIEhe_cap))) as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_5(((he_cap) as *mut sDot11fIEhe_cap), ((((((sDot11fIEhe_cap::__bf_get_chan_width_5(((he_cap) as *const sDot11fIEhe_cap))) as i32)) | (((sDot11fIEhe_cap::__bf_get_chan_width_5(((new_cap) as *const sDot11fIEhe_cap))) as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_chan_width_6(((he_cap) as *mut sDot11fIEhe_cap), ((((((sDot11fIEhe_cap::__bf_get_chan_width_6(((he_cap) as *const sDot11fIEhe_cap))) as i32)) | (((sDot11fIEhe_cap::__bf_get_chan_width_6(((new_cap) as *const sDot11fIEhe_cap))) as i32)))) as u32));
    sDot11fIEhe_cap::__bf_set_device_class(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_device_class(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_device_class(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_device_class(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_device_class(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_ldpc_coding(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_ldpc_coding(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_ldpc_coding(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_ldpc_coding(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_ldpc_coding(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_he_1x_ltf_800_gi_ppdu(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_he_1x_ltf_800_gi_ppdu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_he_1x_ltf_800_gi_ppdu(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_he_1x_ltf_800_gi_ppdu(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_he_1x_ltf_800_gi_ppdu(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_midamble_tx_rx_max_nsts(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_max_nsts(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_max_nsts(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_max_nsts(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_max_nsts(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_he_4x_ltf_3200_gi_ndp(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_he_4x_ltf_3200_gi_ndp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_he_4x_ltf_3200_gi_ndp(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_he_4x_ltf_3200_gi_ndp(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_he_4x_ltf_3200_gi_ndp(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_lt_80mhz(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_lt_80mhz(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_lt_80mhz(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_rx_stbc_lt_80mhz(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_rx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_rx_stbc_lt_80mhz(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_rx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_rx_stbc_lt_80mhz(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_doppler(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_doppler(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_doppler(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_doppler(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_doppler(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_ul_mu(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_ul_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_ul_mu(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_ul_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_ul_mu(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_dcm_enc_tx(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_dcm_enc_tx(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_dcm_enc_tx(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_dcm_enc_tx(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_dcm_enc_tx(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_dcm_enc_rx(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_dcm_enc_rx(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_dcm_enc_rx(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_dcm_enc_rx(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_dcm_enc_rx(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_ul_he_mu(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_ul_he_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_ul_he_mu(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_ul_he_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_ul_he_mu(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_su_beamformer(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_su_beamformer(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_su_beamformer(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_su_beamformer(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_su_beamformer(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_su_beamformee(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_su_beamformee(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_su_beamformee(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_su_beamformee(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_su_beamformee(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_mu_beamformer(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_mu_beamformer(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_mu_beamformer(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_mu_beamformer(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_mu_beamformer(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_bfee_sts_lt_80(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_bfee_sts_gt_80(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_num_sounding_lt_80(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_num_sounding_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_num_sounding_lt_80(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_num_sounding_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_num_sounding_lt_80(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_num_sounding_gt_80(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_num_sounding_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_num_sounding_gt_80(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_num_sounding_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_num_sounding_gt_80(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_su_feedback_tone16(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_su_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_su_feedback_tone16(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_su_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_su_feedback_tone16(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_mu_feedback_tone16(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_mu_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_mu_feedback_tone16(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_mu_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_mu_feedback_tone16(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_codebook_su(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_codebook_su(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_codebook_su(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_codebook_su(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_codebook_su(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_codebook_mu(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_codebook_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_codebook_mu(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_codebook_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_codebook_mu(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_beamforming_feedback(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_beamforming_feedback(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_beamforming_feedback(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_beamforming_feedback(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_beamforming_feedback(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_he_er_su_ppdu(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_he_er_su_ppdu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_he_er_su_ppdu(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_he_er_su_ppdu(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_he_er_su_ppdu(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_dl_mu_mimo_part_bw(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_dl_mu_mimo_part_bw(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_dl_mu_mimo_part_bw(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_dl_mu_mimo_part_bw(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_dl_mu_mimo_part_bw(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_ppet_present(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_ppet_present(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_ppet_present(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_ppet_present(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_ppet_present(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_srp(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_srp(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_srp(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_srp(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_srp(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_power_boost(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_power_boost(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_power_boost(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_power_boost(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_power_boost(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_he_ltf_800_gi_4x(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_he_ltf_800_gi_4x(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_he_ltf_800_gi_4x(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    sDot11fIEhe_cap::__bf_set_er_he_ltf_800_gi_4x(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_er_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_er_he_ltf_800_gi_4x(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_er_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_er_he_ltf_800_gi_4x(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_40Mhz_2G(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_40Mhz_2G(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_40Mhz_2G(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_40Mhz_2G(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_40Mhz_2G(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_160_80p80Mhz(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_160_80p80Mhz(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_160_80p80Mhz(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_he_ppdu_80_in_160_80p80Mhz(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_he_ppdu_80_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_he_ppdu_80_in_160_80p80Mhz(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_he_ppdu_80_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_he_ppdu_80_in_160_80p80Mhz(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_er_1x_he_ltf_gi(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_er_1x_he_ltf_gi(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_er_1x_he_ltf_gi(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_er_1x_he_ltf_gi(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_er_1x_he_ltf_gi(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_midamble_tx_rx_1x_he_ltf(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_1x_he_ltf(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_1x_he_ltf(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_1x_he_ltf(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_1x_he_ltf(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u16));
    sDot11fIEhe_cap::__bf_set_reserved2(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_reserved2(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_reserved2(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_reserved2(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_reserved2(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
    mcs_1 = (*(he_cap)).rx_he_mcs_map_lt_80;
    mcs_2 = (*(new_cap)).rx_he_mcs_map_lt_80;
    (*(he_cap)).rx_he_mcs_map_lt_80 = ((((((((((((((((((((((((((((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((2 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((4 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((6 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((8 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((10 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((12 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((14 as i32)) as u32))))) as u16);
    mcs_1 = (*(he_cap)).tx_he_mcs_map_lt_80;
    mcs_2 = (*(new_cap)).tx_he_mcs_map_lt_80;
    (*(he_cap)).tx_he_mcs_map_lt_80 = ((((((((((((((((((((((((((((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((mcs_1) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((mcs_1) as i32)) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((mcs_2) as i32)) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((mcs_2) as i32)) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((2 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((4 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((4 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((6 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((8 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((10 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((10 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((12 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((12 as i32)) as u32))))) | (((((((((((((((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | ((((((!(((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | ((((((!(((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) & (((((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) ^ (((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) | (((((((((((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))) | (((((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) | (((((((((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))) & ((!(((((((((mcs_1) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))) & (((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) >> (((1 as i32)) as u32))))) & ((!(((((((((mcs_2) as i32)) >> (((14 as i32)) as u32))) & ((3 as i32)))) & ((1 as i32)))))))))) << (((1 as i32)) as u32))))) << (((14 as i32)) as u32))))) as u16);
    if is_5g_cap {
        sDot11fIEhe_cap::__bf_set_rx_pream_puncturing(((he_cap) as *mut sDot11fIEhe_cap), (((if ((((sDot11fIEhe_cap::__bf_get_rx_pream_puncturing(((he_cap) as *const sDot11fIEhe_cap))) as i32)) < (((sDot11fIEhe_cap::__bf_get_rx_pream_puncturing(((new_cap) as *const sDot11fIEhe_cap))) as i32))) { ((sDot11fIEhe_cap::__bf_get_rx_pream_puncturing(((he_cap) as *const sDot11fIEhe_cap))) as i32) } else { ((sDot11fIEhe_cap::__bf_get_rx_pream_puncturing(((new_cap) as *const sDot11fIEhe_cap))) as i32) })) as u32));
        (*((((((&raw mut (*(he_cap)).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))) = (*((((((&raw mut (*(new_cap)).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16)));
        (*((((((&raw mut (*(he_cap)).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))) = (*((((((&raw mut (*(new_cap)).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16)));
        (*((((((&raw mut (*(he_cap)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))) = (*((((((&raw mut (*(new_cap)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)));
        (*((((((&raw mut (*(he_cap)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))) = (*((((((&raw mut (*(new_cap)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)));
    }
}

// source line 536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_he_cap(mut he_cap: *mut sDot11fIEhe_cap) {
    let mut chan_width: u8 = 0 as u8;
    let mut hdr: *mut ppet_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppet_hdr);
    if (!(((*(he_cap)).present) != 0)) {
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"HE Cap: HTC-HE 0x%01x, TWT: Reqstor 0x%01x Respder 0x%01x, Frag 0x%02x, Max MSDUs 0x%03x, Min frag 0x%02x, Trigg MAC pad duration 0x%02x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_htc_he(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_twt_request(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_twt_responder(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_fragmentation(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_max_num_frag_msdu_amsdu_exp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_min_frag_size(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Multi-TID aggr RX 0x%03x, Link adapt 0x%02x, All ACK 0x%01x, Trigg resp sched 0x%01x, A-Buff status rpt 0x%01x, BC TWT 0x%01x, 32bit BA 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_rx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_he_link_adaptation(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_all_ack(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_trigd_rsp_sched(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_a_bsr(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_broadcast_twt(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ba_32bit_bitmap(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" MU Cascading 0x%01x, ACK enabled Multi-TID 0x%01x, OMI A-Cntrl 0x%01x, OFDMA RA 0x%01x, Max A-MPDU 0x%02x, A-MSDU Frag 0x%01x, Flex TWT sched 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_mu_cascade(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ack_enabled_multitid(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_omi_a_ctrl(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ofdma_ra(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_max_ampdu_len_exp_ext(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_amsdu_frag(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_flex_twt_sched(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Rx Ctrl frame MBSS 0x%01x, BSRP A-MPDU Aggr 0x%01x, Quite Time Period 0x%01x, A-BQR 0x%01x, SR Respder 0x%01x, ndp FB 0x%01x, ops supp 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_rx_ctrl_frame(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_bsrp_ampdu_aggr(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_qtp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_a_bqr(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_spatial_reuse_param_rspder(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ndp_feedback_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ops_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Amsdu in ampdu 0x%01x, Multi-TID aggr 0x%03x, sub ch sel tx 0x%01x, UL 2x996tone RU 0x%01x, OM ctrl ULMU dis rx 0x%01x, DSMPS 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_amsdu_in_ampdu(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_tx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_he_sub_ch_sel_tx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ul_2x996_tone_ru_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_om_ctrl_ul_mu_data_dis_rx(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_he_dynamic_smps(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    chan_width = ((((((((((((((((((sDot11fIEhe_cap::__bf_get_chan_width_0(((he_cap) as *const sDot11fIEhe_cap))) as u8)) as i32)) | (((((sDot11fIEhe_cap::__bf_get_chan_width_1(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((1 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_2(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((2 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_3(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((3 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_4(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((4 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_5(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((5 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_6(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((6 as i32)) as u32))))) as u8);
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Punctured sounding 0x%01x, HTVHT Trigg frame Rx 0x%01x, Chan width 0x%07x, Preamble punct Rx 0x%04x, device class 0x%01x, LDPC 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_punctured_sounding_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ht_vht_trg_frm_rx_supp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((chan_width) as i32), ((sDot11fIEhe_cap::__bf_get_rx_pream_puncturing(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_device_class(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ldpc_coding(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" LTF and GI for HE PPDUs 0x%02x, Midamble Tx Rx MAX NSTS 0x%02x, LTF and GI for NDP 0x%02x, TB PPDU STBC Tx support LE 80MHz 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_he_1x_ltf_800_gi_ppdu(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_max_nsts(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_he_4x_ltf_3200_gi_ndp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" STBC Rx support LE 80Mhz 0x%01x, Doppler 0x%02x, UL MU: 0x%02x, DCM encoding: Tx 0x%03x Rx 0x%03x, HE MU PPDU payload 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_rx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_doppler(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ul_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_dcm_enc_tx(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_dcm_enc_rx(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ul_he_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" SU: Bfer 0x%01x Bfee 0x%01x, MU Bfer 0x%01x, Bfee STS:  LE 80Mhz 0x%03x GT 80Mhz 0x%03x, No. of sounding dim: LE 80Mhz 0x%03x GT 80Mhz 0x%03x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_su_beamformer(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_su_beamformee(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_mu_beamformer(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_num_sounding_lt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_num_sounding_gt_80(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Ng=16 FB: SU 0x%01x MU 0x%01x, Codebook size: SU 0x%01x MU 0x%01x, Bfing trigger w/ Trigger 0x%01x, ER SU PPDU payload 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_su_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_mu_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_codebook_su(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_codebook_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_beamforming_feedback(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_he_er_su_ppdu(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" DL MUMIMO on partial BW: 0x%01x, PPET 0x%01x, SRP 0x%01x, Power boost 0x%01x, 4x HE LTF 0x%01x, Max NC 0x%01x, TB PPDU stbc Tx GT 80Mhz 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_dl_mu_mimo_part_bw(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_ppet_present(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_srp(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_power_boost(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_max_nc(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_gt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" STBC Rx GT 80Mhz 0x%01x, er ltf 800 gt 4x 0x%01x, ppdu 20: 40Mhz 2G 0x%01x 160_80p80Mhz 0x%01x, ppdu 80 160_80p80Mhz 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_rx_stbc_gt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_er_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_40Mhz_2G(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_he_ppdu_80_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" ER 1X LTF GI 0x%01x, midamble tx/rx 1x LTF 0x%01x, DCM max BW 0x%02x, LT 16 sigb ofdm sym 0x%01x, non-trig cqi fb 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_er_1x_he_ltf_gi(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_1x_he_ltf(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_dcm_max_bw(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_longer_than_16_he_sigb_ofdm_sym(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_non_trig_cqi_feedback(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" 1024 QAM LT 242 tone ru: Tx 0x%01x RX 0x%01x, RX full BW SU MU SIGB: Compress 0x%01x non compress 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEhe_cap::__bf_get_tx_1024_qam_lt_242_tone_ru(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_rx_1024_qam_lt_242_tone_ru(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_rx_full_bw_su_he_mu_compress_sigb(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_rx_full_bw_su_he_mu_non_cmpr_sigb(((he_cap) as *const sDot11fIEhe_cap))) as i32));
    hdr = (((((((((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut ppet_hdr);
    __qdf_trace_noop((((54 as i32)) as u32), ((b" RX MCS: LE 80MHz 0x%x 160MHz 0x%x 80+80MHz 0x%x, TX MCS: LE 80MHz 0x%x 160MHz 0x%x 80+80MHz 0x%x, NSS %d, RU index 0x%04x, num ppet %d\0".as_ptr()) as *const u8), (((*(he_cap)).rx_he_mcs_map_lt_80) as i32), (((*((((((&raw mut (*(he_cap)).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16)))) as i32), (((*((((((&raw mut (*(he_cap)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)))) as i32), (((*(he_cap)).tx_he_mcs_map_lt_80) as i32), (((*((((((&raw mut (*(he_cap)).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16)))) as i32), (((*((((((&raw mut (*(he_cap)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)))) as i32), ((((ppet_hdr::__bf_get_nss(((hdr) as *const ppet_hdr))) as i32)).wrapping_add((1 as i32))), ((ppet_hdr::__bf_get_ru_idx_mask(((hdr) as *const ppet_hdr))) as i32), (((((*(he_cap)).ppet).ppe_threshold).num_ppe_th) as i32));
    qdf_trace_hex_dump((((54 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8)) as *mut core::ffi::c_void), (((((*(he_cap)).ppet).ppe_threshold).num_ppe_th) as i32));
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_he_ppet(mut he_ppet: *mut core::ffi::c_void) {
    let mut numss: i32 = 0 as i32;
    let mut ru_count: i32 = 0 as i32;
    let mut ru_bit_mask: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ppet: *mut wmi_host_ppe_threshold = ((he_ppet) as *mut wmi_host_ppe_threshold);
    if (!(!(ppet).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PPET is NULL\0".as_ptr()) as *const u8), ((b"wma_print_he_ppet\0".as_ptr()) as *const u8));
        return;
    }
    numss = (((((*(ppet)).numss_m1).wrapping_add((((1 as i32)) as u32)))) as i32);
    ru_bit_mask = (((*(ppet)).ru_bit_mask) as i32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"HE PPET: ru_idx_mask: %04x\0".as_ptr()) as *const u8), ru_bit_mask);
    {
        ru_count = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ru_bit_mask; let __nv = (__old >> (((1 as i32)) as u32)); ru_bit_mask = __nv; __nv }; }
            if !((ru_bit_mask) != 0) { break '__kf_loop_1; }
            if (((ru_bit_mask) & ((1 as i32)))) != 0 {
                { let __old = ru_count; let __nv = (__old).wrapping_add(1); ru_count = __nv; __old };
            }
        }
    }
    if ((numss) > ((8 as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid numss_m1 %d\0".as_ptr()) as *const u8), ((b"wma_print_he_ppet\0".as_ptr()) as *const u8), (*(ppet)).numss_m1);
        return;
    }
    if ((ru_count) > ((4 as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ru_count 0x%08x\0".as_ptr()) as *const u8), ((b"wma_print_he_ppet\0".as_ptr()) as *const u8), (*(ppet)).ru_bit_mask);
        return;
    }
    if ((ru_count) > ((0 as i32))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"PPET has following RU INDEX,\0".as_ptr()) as *const u8));
        if ((((*(ppet)).ru_bit_mask) & ((((1 as i32)) as u32)))) != 0 {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"\tRU ALLOCATION INDEX 0\0".as_ptr()) as *const u8));
        }
        if ((((*(ppet)).ru_bit_mask) & ((((2 as i32)) as u32)))) != 0 {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"\tRU ALLOCATION INDEX 1\0".as_ptr()) as *const u8));
        }
        if ((((*(ppet)).ru_bit_mask) & ((((4 as i32)) as u32)))) != 0 {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"\tRU ALLOCATION INDEX 2\0".as_ptr()) as *const u8));
        }
        if ((((*(ppet)).ru_bit_mask) & ((((8 as i32)) as u32)))) != 0 {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"\tRU ALLOCATION INDEX 3\0".as_ptr()) as *const u8));
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"HE PPET: nss: %d, ru_count: %d\0".as_ptr()) as *const u8), numss, ru_count);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (numss))) { break '__kf_loop_2; }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"PPET for NSS[%d]\0".as_ptr()) as *const u8), i);
            {
                j = (1 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) <= (ru_count))) { break '__kf_loop_3; }
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"\tNSS[%d],RU[%d]: PPET16: %02x PPET8: %02x\0".as_ptr()) as *const u8), i, j, (((((*((((&raw mut (*(ppet)).ppet16_ppet8_ru3_ru0)) as *mut u32)).wrapping_offset((i) as isize))) >> ((((((((j).wrapping_sub((1 as i32)))) & ((3 as i32)))).wrapping_mul((6 as i32)))) as u32))) & ((((7 as i32)) as u32))), (((((*((((&raw mut (*(ppet)).ppet16_ppet8_ru3_ru0)) as *mut u32)).wrapping_offset((i) as isize))) >> ((((((((((j).wrapping_sub((1 as i32)))) & ((3 as i32)))).wrapping_mul((6 as i32)))).wrapping_add((3 as i32)))) as u32))) & ((((7 as i32)) as u32))));
                }
            }
        }
    }
}

// source line 702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_he_phy_cap(mut phy_cap: *mut u32) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"HE PHY Caps: Chan width 0x%07x, Preamble punct Rx 0x%04x, dev class 0x%01x, LDPC 0x%01x, LTF and GI: HE PPDUs 0x%02x NDP 0x%02x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((127 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((15 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((12 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((13 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((14 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((17 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" STBC Tx & Rx support LE 80Mhz 0x%02x, Doppler 0x%02x, UL MU: Full BW 0x%01x Partial BW 0x%01x, DCM encoding: TX 0x%03x RX 0x%03x\0".as_ptr()) as *const u8), (((((((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((19 as i32)) as u32))) & ((1 as u32)))) << (((1 as i32)) as u32))) | ((((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((18 as i32)) as u32))) & ((1 as u32))))), (((((((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((21 as i32)) as u32))) & ((1 as u32)))) << (((1 as i32)) as u32))) | ((((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((20 as i32)) as u32))) & ((1 as u32))))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((22 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((23 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((24 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((27 as i32)) as u32))) & ((7 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" HE MU PPDU payload 0x%01x, SU: Bfer 0x%01x Bfee 0x%01x, MU Bfer 0x%01x, Bfee STS: LE 80Mhz 0x%03x GT 80Mhz 0x%03x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32))), (((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((7 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" NSTS: LE 80Mhz 0x%03x GT 80Mhz 0x%03x, No of Sounding dim: LE 80Mhz 0x%03x GT 80Mhz 0x%03x, Ng=16 FB: SU 0x%01x MU 0x%01x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((11 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((14 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((15 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Codebook size: SU 0x%01x MU 0x%01x, Beamforming trigger w/ Trigger 0x%01x, HE ER SU PPDU 0x%01x, DL MUMIMO on partial BW 0x%01x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((17 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((18 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((21 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((22 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" PPET 0x%01x, SRP based SR 0x%01x, Power boost 0x%01x, 4x HE LTF 0x%01x, Max Nc 0x%03x, STBC Tx/Rx GT 80Mhz 0x%02x, ER 4x HE LTF 0x%01x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((23 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((24 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((25 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((26 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((27 as i32)) as u32))) & ((7 as u32))), (((((((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32)))) << (((1 as i32)) as u32))) | ((((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))))), (((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) & ((1 as u32))));
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_he_mac_cap_w1(mut mac_cap: u32) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"HE MAC Caps: HTC-HE control 0x%01x, TWT Requestor 0x%01x, TWT Responder 0x%01x, Fragmentation 0x%02x, Max no.of MSDUs 0x%03x, Min. frag 0x%02x\0".as_ptr()) as *const u8), ((mac_cap) & ((1 as u32))), ((((mac_cap) >> (((1 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((2 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((3 as i32)) as u32))) & ((3 as u32))), ((((mac_cap) >> (((5 as i32)) as u32))) & ((7 as u32))), ((((mac_cap) >> (((8 as i32)) as u32))) & ((3 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Trigger MAC pad dur 0x%02x, Multi-TID aggr Rx 0x%03x, Link adaptation 0x%02x, All ACK 0x%01x, UL MU resp sched 0x%01x, A-Buff status 0x%01x\0".as_ptr()) as *const u8), ((((mac_cap) >> (((10 as i32)) as u32))) & ((3 as u32))), ((((mac_cap) >> (((12 as i32)) as u32))) & ((7 as u32))), ((((mac_cap) >> (((15 as i32)) as u32))) & ((3 as u32))), ((((mac_cap) >> (((17 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((18 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((19 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" BC TWT 0x%01x, 32bit BA 0x%01x, MU Cascading 0x%01x, ACK enabled Multi-TID 0x%01x, OMI A-Control 0x%01x, OFDMA RA 0x%01x, Max A-MPDU 0x%02x\0".as_ptr()) as *const u8), ((((mac_cap) >> (((20 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((21 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((22 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((23 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((25 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((26 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((27 as i32)) as u32))) & ((3 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" A-MSDU Fragmentation: 0x%01x, Flex. TWT sched 0x%01x, Rx Ctrl frame to MBSS: 0x%01x\0".as_ptr()) as *const u8), ((((mac_cap) >> (((29 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((30 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((31 as i32)) as u32))) & ((1 as u32))));
}

// source line 786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_he_mac_cap_w2(mut mac_cap: u32) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b" BSRP A-MPDU Aggregation 0x%01x, Quite Time Period 0x%01x, A-BQR 0x%01x, SR Responder 0x%01x, NDP Feedback 0x%01x, OPS 0x%01x\0".as_ptr()) as *const u8), ((mac_cap) & ((1 as u32))), ((((mac_cap) >> (((1 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((2 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((3 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((4 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((5 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Multi-TID aggr Tx 0x%03x, Sub Ch selective Tx 0x%01x, UL 2x996 tone RU 0x%01x, OM ctrl UL MU data disable Rx: 0x%01x\0".as_ptr()) as *const u8), ((((mac_cap) >> (((7 as i32)) as u32))) & ((7 as u32))), ((((mac_cap) >> (((10 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((11 as i32)) as u32))) & ((1 as u32))), ((((mac_cap) >> (((12 as i32)) as u32))) & ((1 as u32))));
}

// source line 802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_target_ext_he_cap(mut tgt_hdl: *mut target_psoc_info, mut tgt_cfg: *mut wma_tgt_cfg) {
    let mut he_cap: *mut sDot11fIEhe_cap = (((&raw mut (*(tgt_cfg)).he_cap)) as *mut sDot11fIEhe_cap);
    let mut i: i32 = 0 as i32;
    let mut num_hw_modes: i32 = 0 as i32;
    let mut total_mac_phy_cnt: i32 = 0 as i32;
    let mut mac_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut he_cap_mac: sDot11fIEhe_cap = core::mem::zeroed::<sDot11fIEhe_cap>();
    let mut tmp_he_cap: sDot11fIEhe_cap = { let mut __init: sDot11fIEhe_cap = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut is_5g_cap: bool = false;
    qdf_mem_zero((((((&raw mut (*(tgt_cfg)).he_cap_2g)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((60u64)) as u32));
    qdf_mem_zero((((((&raw mut (*(tgt_cfg)).he_cap_5g)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((60u64)) as u32));
    num_hw_modes = target_psoc_get_num_hw_modes(tgt_hdl);
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    total_mac_phy_cnt = ((target_psoc_get_total_mac_phy_cnt(tgt_hdl)) as i32);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_update_target_ext_he_cap\0".as_ptr()) as *const u8));
        (*(he_cap)).present = (0 as u8);
        return;
    }
    if (!((num_hw_modes) != 0)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No extended HE cap for current SOC\0".as_ptr()) as *const u8), ((b"wma_update_target_ext_he_cap\0".as_ptr()) as *const u8));
        (*(he_cap)).present = (0 as u8);
        return;
    }
    if (!(((*(tgt_cfg)).services).en_11ax)) {
        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Target does not support 11AX\0".as_ptr()) as *const u8), ((b"wma_update_target_ext_he_cap\0".as_ptr()) as *const u8));
        (*(he_cap)).present = (0 as u8);
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (total_mac_phy_cnt))) { break '__kf_loop_1; }
            qdf_mem_zero((((((&raw mut (he_cap_mac))) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((60u64)) as u32));
            mac_cap = ((((mac_phy_cap).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
            is_5g_cap = ((0 as i32)) != 0;
            if ((((*(mac_cap)).supported_bands) & ((((1 as i32)) as u32)))) != 0 {
                wma_convert_he_cap((((&raw mut (he_cap_mac))) as *mut sDot11fIEhe_cap), (((&raw mut (*(mac_cap)).he_cap_info_2G)) as *mut u32), (((&raw mut (*(mac_cap)).he_cap_phy_info_2G)) as *mut u32), (*(mac_cap)).he_supp_mcs_2G, (*(mac_cap)).tx_chain_mask_2G, (*(mac_cap)).rx_chain_mask_2G, (((&raw mut (*(tgt_cfg)).he_mcs_12_13_supp_2g)) as *mut u16));
                __qdf_trace_noop((((54 as i32)) as u32), ((b"2g phy: nss: %d, ru_idx_msk: %d\0".as_ptr()) as *const u8), ((*(mac_cap)).he_ppet2G).numss_m1, ((*(mac_cap)).he_ppet2G).ru_bit_mask);
                wma_convert_he_ppet((((&raw mut (*(tgt_cfg)).ppet_2g)) as *mut u8), (((((&raw mut (*(mac_cap)).he_ppet2G)) as *mut wlan_psoc_host_ppe_threshold)) as *mut wmi_host_ppe_threshold));
            }
            if ((he_cap_mac).present) != 0 {
                wma_derive_ext_he_cap((((&raw mut (tmp_he_cap))) as *mut sDot11fIEhe_cap), (((&raw mut (he_cap_mac))) as *mut sDot11fIEhe_cap), is_5g_cap);
                wma_derive_ext_he_cap((((&raw mut (*(tgt_cfg)).he_cap_2g)) as *mut sDot11fIEhe_cap), (((&raw mut (he_cap_mac))) as *mut sDot11fIEhe_cap), is_5g_cap);
            }
            qdf_mem_zero((((((&raw mut (he_cap_mac))) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((60u64)) as u32));
            if ((((*(mac_cap)).supported_bands) & ((((2 as i32)) as u32)))) != 0 {
                wma_convert_he_cap((((&raw mut (he_cap_mac))) as *mut sDot11fIEhe_cap), (((&raw mut (*(mac_cap)).he_cap_info_5G)) as *mut u32), (((&raw mut (*(mac_cap)).he_cap_phy_info_5G)) as *mut u32), (*(mac_cap)).he_supp_mcs_5G, (*(mac_cap)).tx_chain_mask_5G, (*(mac_cap)).rx_chain_mask_5G, (((&raw mut (*(tgt_cfg)).he_mcs_12_13_supp_5g)) as *mut u16));
                __qdf_trace_noop((((54 as i32)) as u32), ((b"5g phy: nss: %d, ru_idx_msk: %d\0".as_ptr()) as *const u8), ((*(mac_cap)).he_ppet5G).numss_m1, ((*(mac_cap)).he_ppet5G).ru_bit_mask);
                wma_convert_he_ppet((((&raw mut (*(tgt_cfg)).ppet_5g)) as *mut u8), (((((&raw mut (*(mac_cap)).he_ppet5G)) as *mut wlan_psoc_host_ppe_threshold)) as *mut wmi_host_ppe_threshold));
                is_5g_cap = ((1 as i32)) != 0;
            }
            if ((he_cap_mac).present) != 0 {
                wma_derive_ext_he_cap((((&raw mut (tmp_he_cap))) as *mut sDot11fIEhe_cap), (((&raw mut (he_cap_mac))) as *mut sDot11fIEhe_cap), is_5g_cap);
                wma_derive_ext_he_cap((((&raw mut (*(tgt_cfg)).he_cap_5g)) as *mut sDot11fIEhe_cap), (((&raw mut (he_cap_mac))) as *mut sDot11fIEhe_cap), is_5g_cap);
            }
        }
    }
    qdf_mem_copy(((he_cap) as *mut core::ffi::c_void), (((((&raw mut (tmp_he_cap))) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
    wma_print_he_cap(he_cap);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"5 GHz HE caps:\0".as_ptr()) as *const u8));
    wma_print_he_cap((((&raw mut (*(tgt_cfg)).he_cap_5g)) as *mut sDot11fIEhe_cap));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"2.4 GHz HE caps:\0".as_ptr()) as *const u8));
    wma_print_he_cap((((&raw mut (*(tgt_cfg)).he_cap_2g)) as *mut sDot11fIEhe_cap));
}

// source line 902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_he_update_tgt_services(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    if wmi_service_enabled(wmi_handle, (((114 as i32)) as u32)) {
        (*(cfg)).en_11ax = ((1 as i32)) != 0;
        wma_set_fw_wlan_feat_caps((((13 as i32)) as u32));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"11ax is enabled\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"11ax is not enabled\0".as_ptr()) as *const u8));
    }
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_he_op(mut he_ops: *mut sDot11fIEhe_op) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"bss_color %0x def_pe_dur %0x twt_req %0x txop_rts_thre %0x vht_oper %0x part_bss_color %0x, MBSSID AP %0x BSS color dis %0x\0".as_ptr()) as *const u8), ((sDot11fIEhe_op::__bf_get_bss_color(((he_ops) as *const sDot11fIEhe_op))) as i32), ((sDot11fIEhe_op::__bf_get_default_pe(((he_ops) as *const sDot11fIEhe_op))) as i32), ((sDot11fIEhe_op::__bf_get_twt_required(((he_ops) as *const sDot11fIEhe_op))) as i32), ((sDot11fIEhe_op::__bf_get_txop_rts_threshold(((he_ops) as *const sDot11fIEhe_op))) as i32), ((sDot11fIEhe_op::__bf_get_vht_oper_present(((he_ops) as *const sDot11fIEhe_op))) as i32), ((sDot11fIEhe_op::__bf_get_partial_bss_col(((he_ops) as *const sDot11fIEhe_op))) as i32), ((sDot11fIEhe_op::__bf_get_co_located_bss(((he_ops) as *const sDot11fIEhe_op))) as i32), ((sDot11fIEhe_op::__bf_get_bss_col_disabled(((he_ops) as *const sDot11fIEhe_op))) as i32));
}

// source line 935
unsafe extern "C" fn wma_parse_he_ppet(mut rcvd_ppet: *mut i8, mut peer_ppet: *mut wmi_host_ppe_threshold) {
    let mut hdr: *mut ppet_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppet_hdr);
    let mut num_ppet: u8 = 0 as u8;
    let mut mask: u8 = 0 as u8;
    let mut mask1: u8 = 0 as u8;
    let mut mask2: u8 = 0 as u8;
    let mut ppet1: u32 = 0 as u32;
    let mut ppet2: u32 = 0 as u32;
    let mut ppet: u32 = 0 as u32;
    let mut bits: u8 = 0 as u8;
    let mut pad: u8 = 0 as u8;
    let mut pad_bits: u8 = 0 as u8;
    let mut req_byte: u8 = 0 as u8;
    let mut byte_idx: u8 = 0 as u8;
    let mut start: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut parsed: u8 = 0 as u8;
    let mut ppet_r: *mut u32 = (((&raw mut (*(peer_ppet)).ppet16_ppet8_ru3_ru0)) as *mut u32);
    let mut nss: u8 = 0 as u8;
    let mut ru: u8 = 0 as u8;
    hdr = ((rcvd_ppet) as *mut ppet_hdr);
    nss = ((((((ppet_hdr::__bf_get_nss(((hdr) as *const ppet_hdr))) as i32)).wrapping_add((1 as i32)))) as u8);
    mask = ppet_hdr::__bf_get_ru_idx_mask(((hdr) as *const ppet_hdr));
    (*(peer_ppet)).numss_m1 = ((((((nss) as i32)).wrapping_sub((1 as i32)))) as u32);
    (*(peer_ppet)).ru_bit_mask = ((mask) as u32);
    {
        ru = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mask; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); mask = __nv; __nv }; }
            if !((mask) != 0) { break '__kf_loop_1; }
            if (((((mask) as i32)) & ((1 as i32)))) != 0 {
                { let __old = ru; let __nv = (__old).wrapping_add(1); ru = __nv; __old };
            }
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Rcvd nss=%d ru_idx_mask: %0x ru_count=%d\0".as_ptr()) as *const u8), ((nss) as i32), ((ppet_hdr::__bf_get_ru_idx_mask(((hdr) as *const ppet_hdr))) as i32), ((ru) as i32));
    bits = (((((7 as i32)).wrapping_add(((((((nss) as i32)).wrapping_add(((ru) as i32)))).wrapping_mul((6 as i32)))))) as u8);
    pad = (({ let __a: i32 = ((bits) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    pad_bits = (((((8 as i32)).wrapping_sub(((pad) as i32)))) as u8);
    req_byte = (({ let __a: i32 = ((((bits) as i32)).wrapping_add(((pad_bits) as i32))); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    parsed = (((7 as i32)) as u8);
    num_ppet = ((((((ru) as i32)).wrapping_mul((2 as i32)))) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((nss) as i32)))) { break '__kf_loop_2; }
            {
                j = (((1 as i32)) as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) <= (((num_ppet) as i32)))) { break '__kf_loop_3; }
                    start = ((((((((parsed) as i32)).wrapping_add(((((i) as i32)).wrapping_mul(((((num_ppet) as i32)).wrapping_mul((3 as i32)))))))).wrapping_add(((((((j) as i32)).wrapping_sub((1 as i32)))).wrapping_mul((3 as i32)))))) as u8);
                    byte_idx = (({ let __a: i32 = ((start) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
                    start = (({ let __a: i32 = ((start) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
                    if ((((start) as i32)) <= ((5 as i32))) {
                        mask = (((((7 as i32)) << ((((start) as i32)) as u32))) as u8);
                        ppet = (((((((((*(rcvd_ppet).wrapping_offset((byte_idx) as isize))) as i32)) & (((mask) as i32)))) >> ((((start) as i32)) as u32))) as u32);
                        { let __lp = (((ppet_r).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((ppet) << ((((((((j) as i32)).wrapping_sub((1 as i32)))).wrapping_mul((3 as i32)))) as u32)))); *__lp = __nv; __nv };
                    } else {
                        mask1 = (((((7 as i32)) << ((((start) as i32)) as u32))) as u8);
                        ppet1 = (((((((((*(rcvd_ppet).wrapping_offset((byte_idx) as isize))) as i32)) & (((mask1) as i32)))) >> ((((start) as i32)) as u32))) as u32);
                        mask2 = (((((7 as i32)) >> (((((8 as i32)).wrapping_sub(((start) as i32)))) as u32))) as u8);
                        ppet2 = (((((((((*(rcvd_ppet).wrapping_offset((((((byte_idx) as i32)).wrapping_add((1 as i32)))) as isize))) as i32)) & (((mask2) as i32)))) << (((((8 as i32)).wrapping_sub(((start) as i32)))) as u32))) as u32);
                        ppet = ((ppet1) | (ppet2));
                        { let __lp = (((ppet_r).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((ppet) << ((((((((j) as i32)).wrapping_sub((1 as i32)))).wrapping_mul((3 as i32)))) as u32)))); *__lp = __nv; __nv };
                    }
                    __qdf_trace_noop((((54 as i32)) as u32), ((b" nss:%d ru:%d ppet_r:%0x\0".as_ptr()) as *const u8), ((i) as i32), { let __a: i32 = ((j) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (*(ppet_r).wrapping_offset((i) as isize)));
                }
            }
        }
    }
}

// source line 1017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_populate_peer_he_cap(mut peer: *mut peer_assoc_params, mut params: *mut tAddStaParams, mut pdev: *mut wlan_objmgr_pdev) {
    let mut he_cap: *mut sDot11fIEhe_cap = (((&raw mut (*(params)).he_config)) as *mut sDot11fIEhe_cap);
    let mut he_op: *mut sDot11fIEhe_op = (((&raw mut (*(params)).he_op)) as *mut sDot11fIEhe_op);
    let mut phy_cap: *mut u32 = (((&raw mut (*(peer)).peer_he_cap_phyinfo)) as *mut u32);
    let mut mac_cap: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut he_ops: u32 = (0 as u32);
    let mut temp: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut chan_width: u8 = 0 as u8;
    let mut max_ch_width: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    if (!((*(params)).he_capable)) {
        return;
    }
    (*(peer)).he_flag = ((1 as i32)) != 0;
    peer_assoc_params::__bf_set_qos_flag(((peer) as *mut peer_assoc_params), (((1 as i32)) as u32));
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((sDot11fIEhe_cap::__bf_get_htc_he(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_twt_request(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_twt_responder(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((24 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_fragmentation(((he_cap) as *const sDot11fIEhe_cap))) & ((3 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((224 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_max_num_frag_msdu_amsdu_exp(((he_cap) as *const sDot11fIEhe_cap))) & ((7 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((768 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_min_frag_size(((he_cap) as *const sDot11fIEhe_cap))) & ((3 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((3072 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_trigger_frm_mac_pad(((he_cap) as *const sDot11fIEhe_cap))) & ((3 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8388608 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_rx_supp(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((23 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((131072 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_all_ack(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((17 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((262144 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_trigd_rsp_sched(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((18 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((524288 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_a_bsr(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((19 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1048576 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_broadcast_twt(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((20 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2097152 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_ba_32bit_bitmap(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((21 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4194304 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_mu_cascade(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((22 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8388608 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_ack_enabled_multitid(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((23 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((33554432 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_omi_a_ctrl(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((25 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((67108864 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_ofdma_ra(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((26 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((402653184 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_max_ampdu_len_exp_ext(((he_cap) as *const sDot11fIEhe_cap))) & ((3 as u32)))) << (((27 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((536870912 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_amsdu_frag(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((29 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_flex_twt_sched(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_rx_ctrl_frame(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_bsrp_ampdu_aggr(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_qtp(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_a_bqr(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_spatial_reuse_param_rspder(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_ops_supp(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_ndp_feedback_supp(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((64 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_amsdu_in_ampdu(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((6 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((896 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_multi_tid_aggr_tx_supp(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((7 as u32)))) << (((7 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1024 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_he_sub_ch_sel_tx_supp(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2048 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_ul_2x996_tone_ru_supp(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((11 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4096 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_om_ctrl_ul_mu_data_dis_rx(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((12 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8192 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_he_dynamic_smps(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((13 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16384 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_punctured_sounding_supp(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((14 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32768 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_ht_vht_trg_frm_rx_supp(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((15 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    qdf_mem_copy((((((&raw mut (*(peer)).peer_he_cap_macinfo)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (mac_cap))) as *mut u32)) as *const core::ffi::c_void), (((8u64)) as u32));
    chan_width = ((((((((((((((((((sDot11fIEhe_cap::__bf_get_chan_width_0(((he_cap) as *const sDot11fIEhe_cap))) as u8)) as i32)) | (((((sDot11fIEhe_cap::__bf_get_chan_width_1(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((1 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_2(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((2 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_3(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((3 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_4(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((4 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_5(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((5 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_chan_width_6(((he_cap) as *const sDot11fIEhe_cap))) as i32)) << (((6 as i32)) as u32))))) as u8);
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((254 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((chan_width) as u32)) & ((127 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((3840 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_rx_pream_puncturing(((he_cap) as *const sDot11fIEhe_cap))) & ((15 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4096 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_device_class(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((12 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8192 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_ldpc_coding(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((13 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16384 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_he_1x_ltf_800_gi_ppdu(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((14 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((98304 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_max_nsts(((he_cap) as *const sDot11fIEhe_cap))) & ((3 as u32)))) << (((15 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((131072 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_he_4x_ltf_3200_gi_ndp(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((17 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((524288 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_rx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((19 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((262144 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_lt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((18 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    temp = ((((((sDot11fIEhe_cap::__bf_get_doppler(((he_cap) as *const sDot11fIEhe_cap))) as i32)) & ((1 as i32)))) as u8);
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2097152 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((temp) as u32)) & ((1 as u32)))) << (((21 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    temp = ((((((sDot11fIEhe_cap::__bf_get_doppler(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >> (((1 as i32)) as u32))) as u8);
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1048576 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((temp) as u32)) & ((1 as u32)))) << (((20 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    temp = ((((((sDot11fIEhe_cap::__bf_get_ul_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) & ((1 as i32)))) as u8);
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4194304 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((temp) as u32)) & ((1 as u32)))) << (((22 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    temp = ((((((sDot11fIEhe_cap::__bf_get_ul_mu(((he_cap) as *const sDot11fIEhe_cap))) as i32)) >> (((1 as i32)) as u32))) as u8);
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8388608 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((temp) as u32)) & ((1 as u32)))) << (((23 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((117440512 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_dcm_enc_tx(((he_cap) as *const sDot11fIEhe_cap))) & ((7 as u32)))) << (((24 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((939524096 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_dcm_enc_rx(((he_cap) as *const sDot11fIEhe_cap))) & ((7 as u32)))) << (((27 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_ul_he_mu(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_su_beamformer(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((sDot11fIEhe_cap::__bf_get_su_beamformee(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_mu_beamformer(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((28 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_bfee_sts_lt_80(((he_cap) as *const sDot11fIEhe_cap))) & ((7 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((224 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_bfee_sts_gt_80(((he_cap) as *const sDot11fIEhe_cap))) & ((7 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1792 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_num_sounding_lt_80(((he_cap) as *const sDot11fIEhe_cap))) & ((7 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((14336 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_num_sounding_gt_80(((he_cap) as *const sDot11fIEhe_cap))) & ((7 as u32)))) << (((11 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16384 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_su_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((14 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32768 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_mu_feedback_tone16(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((15 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65536 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_codebook_su(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((131072 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_codebook_mu(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((17 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1835008 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_beamforming_feedback(((he_cap) as *const sDot11fIEhe_cap))) & ((7 as u32)))) << (((18 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2097152 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_he_er_su_ppdu(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((21 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4194304 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_dl_mu_mimo_part_bw(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((22 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8388608 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_ppet_present(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((23 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16777216 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_srp(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((24 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((33554432 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_power_boost(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((25 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((67108864 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((26 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((939524096 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_max_nc(((he_cap) as *const sDot11fIEhe_cap))) & ((7 as u32)))) << (((27 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_rx_stbc_gt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_tb_ppdu_tx_stbc_gt_80mhz(((he_cap) as *const sDot11fIEhe_cap))) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_cap::__bf_get_er_he_ltf_800_gi_4x(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_40Mhz_2G(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_he_ppdu_20_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_he_ppdu_80_in_160_80p80Mhz(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_er_1x_he_ltf_gi(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_midamble_tx_rx_1x_he_ltf(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((192 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_dcm_max_bw(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((3 as u32)))) << (((6 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((256 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_longer_than_16_he_sigb_ofdm_sym(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((512 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_non_trig_cqi_feedback(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((9 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1024 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_tx_1024_qam_lt_242_tone_ru(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2048 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_rx_1024_qam_lt_242_tone_ru(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((11 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4096 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_rx_full_bw_su_he_mu_compress_sigb(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((12 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8192 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_cap::__bf_get_rx_full_bw_su_he_mu_non_cmpr_sigb(((he_cap) as *const sDot11fIEhe_cap))) as u32)) & ((1 as u32)))) << (((13 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    (*(peer)).peer_he_mcs_count = (((1 as i32)) as u32);
    (*((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((*(params)).supportedRates).rx_he_mcs_map_lt_80) as u32);
    (*((((&raw mut (*(peer)).peer_he_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((*(params)).supportedRates).tx_he_mcs_map_lt_80) as u32);
    if ((*(params)).he_mcs_12_13_map) != 0 {
        { let __lp = ((((((&raw mut (*(peer)).peer_he_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(params)).he_mcs_12_13_map) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(params)).he_mcs_12_13_map) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    freq = wlan_get_operation_chan_freq_vdev_id(pdev, (((*(peer)).vdev_id) as u8));
    max_ch_width = wlan_mlme_get_max_curr_bw(pdev, freq, (*(params)).ch_width);
    if (((((((*(params)).ch_width) > ((((2 as i32)) as u32)))) || ((((((*(params)).staType) as i32)) == ((4 as i32)))))) || ((((((*(params)).ch_width) == ((((2 as i32)) as u32)))) && (((max_ch_width) >= ((((3 as i32)) as u32))))))) {
        (*(peer)).peer_he_mcs_count = (((3 as i32)) as u32);
        { let __lp = ((((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(params)).supportedRates).rx_he_mcs_map_160) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(peer)).peer_he_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(params)).supportedRates).tx_he_mcs_map_160) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(params)).supportedRates).rx_he_mcs_map_80_80) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(peer)).peer_he_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(params)).supportedRates).tx_he_mcs_map_80_80) as u32))); *__lp = __nv; __nv };
        if ((*(params)).he_mcs_12_13_map) != 0 {
            { let __lp = ((((((&raw mut (*(peer)).peer_he_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(params)).he_mcs_12_13_map) as i32)) << (((8 as i32)) as u32))) & ((16711680 as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(peer)).peer_he_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(params)).he_mcs_12_13_map) as i32)) << (((8 as i32)) as u32))) & ((16711680 as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(params)).he_mcs_12_13_map) as i32)) << (((8 as i32)) as u32))) & ((16711680 as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(params)).he_mcs_12_13_map) as i32)) << (((8 as i32)) as u32))) & ((16711680 as i32)))) as u32))); *__lp = __nv; __nv };
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending TX/RX MCS set to FW: <=80: %x, 160: %x, 80+80: %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
    (*(peer)).peer_nss = (((if ((((((((*(params)).supportedRates).rx_he_mcs_map_lt_80) as i32)) & ((12 as i32)))) == ((12 as i32))) { (1 as i32) } else { (2 as i32) })) as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(peer)).peer_he_mcs_count))) { break '__kf_loop_1; }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"[HE - MCS Map: %d] rx_mcs: 0x%x, tx_mcs: 0x%x\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (*(peer)).peer_he_rx_mcs_set)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (*(peer)).peer_he_tx_mcs_set)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    {
        { let __old = he_ops; let __nv = (__old & ((!((1056964608 as u32))))); he_ops = __nv; __nv };
        { let __old = he_ops; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_bss_color(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((63 as u32)))) << (((24 as i32)) as u32)))); he_ops = __nv; __nv };
    }
    {
        { let __old = he_ops; let __nv = (__old & ((!((7 as u32))))); he_ops = __nv; __nv };
        { let __old = he_ops; let __nv = (__old | (((((sDot11fIEhe_op::__bf_get_default_pe(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((7 as u32))))); he_ops = __nv; __nv };
    }
    {
        { let __old = he_ops; let __nv = (__old & ((!((8 as u32))))); he_ops = __nv; __nv };
        { let __old = he_ops; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_twt_required(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); he_ops = __nv; __nv };
    }
    {
        { let __old = he_ops; let __nv = (__old & ((!((16368 as u32))))); he_ops = __nv; __nv };
        { let __old = he_ops; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_txop_rts_threshold(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1023 as u32)))) << (((4 as i32)) as u32)))); he_ops = __nv; __nv };
    }
    {
        { let __old = he_ops; let __nv = (__old & ((!((65536 as u32))))); he_ops = __nv; __nv };
        { let __old = he_ops; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_er_su_disable(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((16 as i32)) as u32)))); he_ops = __nv; __nv };
    }
    {
        { let __old = he_ops; let __nv = (__old & ((!((1073741824 as u32))))); he_ops = __nv; __nv };
        { let __old = he_ops; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_partial_bss_col(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((30 as i32)) as u32)))); he_ops = __nv; __nv };
    }
    {
        { let __old = he_ops; let __nv = (__old & ((!((2147483648 as u32))))); he_ops = __nv; __nv };
        { let __old = he_ops; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_bss_col_disabled(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((31 as i32)) as u32)))); he_ops = __nv; __nv };
    }
    (*(peer)).peer_he_ops = he_ops;
    wma_parse_he_ppet((((((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8)) as *mut i8), (((&raw mut (*(peer)).peer_ppet)) as *mut wmi_host_ppe_threshold));
    wma_print_he_cap(he_cap);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer HE Caps:\0".as_ptr()) as *const u8));
    wma_print_he_phy_cap(phy_cap);
    wma_print_he_mac_cap_w1((*((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    wma_print_he_mac_cap_w2((*((((&raw mut (mac_cap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    wma_print_he_ppet((((((&raw mut (*(peer)).peer_ppet)) as *mut wmi_host_ppe_threshold)) as *mut core::ffi::c_void));
    if (((*(params)).he_6ghz_band_caps).present) != 0 {
        (*(peer)).peer_he_caps_6ghz = ((((((((((((((((sDot11fIEhe_6ghz_band_cap::__bf_get_min_mpdu_start_spacing((((&raw mut (*(params)).he_6ghz_band_caps)) as *const sDot11fIEhe_6ghz_band_cap))) as i32)) | (((((sDot11fIEhe_6ghz_band_cap::__bf_get_max_ampdu_len_exp((((&raw mut (*(params)).he_6ghz_band_caps)) as *const sDot11fIEhe_6ghz_band_cap))) as i32)) << (((3 as i32)) as u32))))) | (((((sDot11fIEhe_6ghz_band_cap::__bf_get_max_mpdu_len((((&raw mut (*(params)).he_6ghz_band_caps)) as *const sDot11fIEhe_6ghz_band_cap))) as i32)) << (((6 as i32)) as u32))))) | (((((sDot11fIEhe_6ghz_band_cap::__bf_get_sm_pow_save((((&raw mut (*(params)).he_6ghz_band_caps)) as *const sDot11fIEhe_6ghz_band_cap))) as i32)) << (((9 as i32)) as u32))))) | (((((sDot11fIEhe_6ghz_band_cap::__bf_get_rd_responder((((&raw mut (*(params)).he_6ghz_band_caps)) as *const sDot11fIEhe_6ghz_band_cap))) as i32)) << (((11 as i32)) as u32))))) | (((((sDot11fIEhe_6ghz_band_cap::__bf_get_rx_ant_pattern_consistency((((&raw mut (*(params)).he_6ghz_band_caps)) as *const sDot11fIEhe_6ghz_band_cap))) as i32)) << (((12 as i32)) as u32))))) | (((((sDot11fIEhe_6ghz_band_cap::__bf_get_tx_ant_pattern_consistency((((&raw mut (*(params)).he_6ghz_band_caps)) as *const sDot11fIEhe_6ghz_band_cap))) as i32)) << (((13 as i32)) as u32))))) as u32);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"HE 6GHz band caps: %0x\0".as_ptr()) as *const u8), (*(peer)).peer_he_caps_6ghz);
    } else {
        (*(peer)).peer_he_caps_6ghz = (0 as u32);
    }
}

// source line 1272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_vdev_he_ops(mut he_ops: *mut u32, mut he_op: *mut sDot11fIEhe_op) {
    {
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1056964608 as u32))))); *__lp = __nv; __nv };
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_bss_color(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((63 as u32)))) << (((24 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((7 as u32))))); *__lp = __nv; __nv };
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEhe_op::__bf_get_default_pe(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((7 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_twt_required(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16368 as u32))))); *__lp = __nv; __nv };
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_txop_rts_threshold(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1023 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_partial_bss_col(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
        { let __lp = (he_ops) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_bss_col_disabled(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
    }
}

// source line 1282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_set_he_bss_params(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut he_info: *mut vdev_mlme_he_ops_info) {
    let mut ret: u32 = 0 as u32;
    if (!(((*(he_info)).he_ops) != 0)) {
        return;
    }
    ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((32771 as i32)) as u32), (*(he_info)).he_ops);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set HE OPs\0".as_ptr()) as *const u8), ((b"wma_vdev_set_he_bss_params\0".as_ptr()) as *const u8));
    }
}

// source line 1296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_set_he_config(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut add_bss: *mut bss_params) {
    let mut ret: u32 = 0 as u32;
    let mut pd_min: i8 = 0 as i8;
    let mut pd_max: i8 = 0 as i8;
    let mut sec_ch_ed: i8 = 0 as i8;
    let mut tx_pwr: i8 = 0 as i8;
    ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((32772 as i32)) as u32), (*(add_bss)).he_sta_obsspd);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set HE Config\0".as_ptr()) as *const u8), ((b"wma_vdev_set_he_config\0".as_ptr()) as *const u8));
    }
    { { { { let __v: i8 = (((((*(add_bss)).he_sta_obsspd) & ((((255 as i32)) as u32)))) as i8); pd_min = __v; __v }; { let __v: i8 = (((((((*(add_bss)).he_sta_obsspd) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as i8); pd_max = __v; __v } }; { let __v: i8 = (((((((*(add_bss)).he_sta_obsspd) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as i8); sec_ch_ed = __v; __v } }; { let __v: i8 = (((((((*(add_bss)).he_sta_obsspd) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as i8); tx_pwr = __v; __v } };
    __qdf_trace_noop((((54 as i32)) as u32), ((b"HE_STA_OBSSPD: PD_MIN: %d PD_MAX: %d SEC_CH_ED: %d TX_PWR: %d\0".as_ptr()) as *const u8), ((pd_min) as i32), ((pd_max) as i32), ((sec_ch_ed) as i32), ((tx_pwr) as i32));
}

// source line 1314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_he_ops_ie(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut he_op: *mut sDot11fIEhe_op) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut dword_he_op: u32 = (0 as u32);
    if (__wma_validate_handle(wma, ((b"wma_update_he_ops_ie\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    {
        { let __old = dword_he_op; let __nv = (__old & ((!((1056964608 as u32))))); dword_he_op = __nv; __nv };
        { let __old = dword_he_op; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_bss_color(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((63 as u32)))) << (((24 as i32)) as u32)))); dword_he_op = __nv; __nv };
    }
    {
        { let __old = dword_he_op; let __nv = (__old & ((!((7 as u32))))); dword_he_op = __nv; __nv };
        { let __old = dword_he_op; let __nv = (__old | (((((sDot11fIEhe_op::__bf_get_default_pe(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((7 as u32))))); dword_he_op = __nv; __nv };
    }
    {
        { let __old = dword_he_op; let __nv = (__old & ((!((8 as u32))))); dword_he_op = __nv; __nv };
        { let __old = dword_he_op; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_twt_required(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); dword_he_op = __nv; __nv };
    }
    {
        { let __old = dword_he_op; let __nv = (__old & ((!((16368 as u32))))); dword_he_op = __nv; __nv };
        { let __old = dword_he_op; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_txop_rts_threshold(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1023 as u32)))) << (((4 as i32)) as u32)))); dword_he_op = __nv; __nv };
    }
    {
        { let __old = dword_he_op; let __nv = (__old & ((!((1073741824 as u32))))); dword_he_op = __nv; __nv };
        { let __old = dword_he_op; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_partial_bss_col(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((30 as i32)) as u32)))); dword_he_op = __nv; __nv };
    }
    {
        { let __old = dword_he_op; let __nv = (__old & ((!((2147483648 as u32))))); dword_he_op = __nv; __nv };
        { let __old = dword_he_op; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_bss_col_disabled(((he_op) as *const sDot11fIEhe_op))) as u32)) & ((1 as u32)))) << (((31 as i32)) as u32)))); dword_he_op = __nv; __nv };
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id: %d HE_OPs: 0x%x\0".as_ptr()) as *const u8), ((vdev_id) as i32), dword_he_op);
    ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((32771 as i32)) as u32), dword_he_op);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set HE OPs\0".as_ptr()) as *const u8), ((b"wma_update_he_ops_ie\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 1340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_he_txbf_cfg(mut mac: *mut mac_context, mut vdev_id: u8) {
    wma_set_he_txbf_params(vdev_id, (sDot11fIEhe_cap::__bf_get_su_beamformer((((&raw mut ((*((*(mac)).mlme_cfg)).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) != 0, (sDot11fIEhe_cap::__bf_get_su_beamformee((((&raw mut ((*((*(mac)).mlme_cfg)).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) != 0, (sDot11fIEhe_cap::__bf_get_mu_beamformer((((&raw mut ((*((*(mac)).mlme_cfg)).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) != 0);
}

// source line 1348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_he_txbf_params(mut vdev_id: u8, mut su_bfer: bool, mut su_bfee: bool, mut mu_bfer: bool) {
    let mut hemu_mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_he_txbf_params\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    hemu_mode = (((48 as i32)) as u32);
    { let __old = hemu_mode; let __nv = (__old | (((((((((((((su_bfer) as i32)) << (((1 as i32)) as u32))) | (((su_bfee) as i32)))) | (((((mu_bfer) as i32)) << (((3 as i32)) as u32))))) | (((((su_bfee) as i32)) << (((2 as i32)) as u32))))) as u32))); hemu_mode = __nv; __nv };
    status = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((32770 as i32)) as u32), hemu_mode);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"set HEMU_MODE (hemu_mode = 0x%x)\0".as_ptr()) as *const u8), hemu_mode);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set HEMU_MODE(status = %d)\0".as_ptr()) as *const u8), ((b"wma_set_he_txbf_params\0".as_ptr()) as *const u8), status);
    }
}

// source line 1385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_he_capabilities(mut he_cap: *mut he_capability) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_he_capabilities\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(he_cap)).phy_cap)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(wma_handle)).he_cap).phy_cap)) as *mut [u32; 3])) as *const core::ffi::c_void), (((3 as i32)) as u32));
    (*(he_cap)).mac_cap = ((*(wma_handle)).he_cap).mac_cap;
    (*(he_cap)).mcs = ((*(wma_handle)).he_cap).mcs;
    ((*(he_cap)).ppet).numss_m1 = (((*(wma_handle)).he_cap).ppet).numss_m1;
    ((*(he_cap)).ppet).ru_bit_mask = (((*(wma_handle)).he_cap).ppet).ru_bit_mask;
    qdf_mem_copy((((((&raw mut ((*(he_cap)).ppet).ppet16_ppet8_ru3_ru0)) as *mut [u32; 8])) as *mut core::ffi::c_void), (((((&raw mut (((*(wma_handle)).he_cap).ppet).ppet16_ppet8_ru3_ru0)) as *mut [u32; 8])) as *const core::ffi::c_void), (((8 as i32)) as u32));
    return (0 as u32);
}

// source line 1408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_he_vdev_param(mut intr: *mut wma_txrx_node, mut param_id: u32, mut value: u32) {
    match ((param_id) as i128) {
        106 => '__kf_sw_1: {
            ((*(intr)).config).dcm = ((value) as u8);
            break '__kf_sw_1;
        },
        107 => '__kf_sw_1: {
            ((*(intr)).config).range_ext = ((value) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unhandled HE vdev param: %0x\0".as_ptr()) as *const u8), ((b"wma_set_he_vdev_param\0".as_ptr()) as *const u8), param_id);
            break '__kf_sw_1;
        },
    }
}

// source line 1425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_he_vdev_param(mut intr: *mut wma_txrx_node, mut param_id: u32) -> u32 {
    match ((param_id) as i128) {
        106 => '__kf_sw_1: {
            return ((((*(intr)).config).dcm) as u32);
        },
        107 => '__kf_sw_1: {
            return ((((*(intr)).config).range_ext) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unhandled HE vdev param: %0x\0".as_ptr()) as *const u8), ((b"wma_get_he_vdev_param\0".as_ptr()) as *const u8), param_id);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_hemu_mode(mut hemumode: *mut u32, mut mac: *mut mac_context) -> u32 {
    if (((!(!(hemumode).is_null()))) || ((!(!(mac).is_null())))) {
        return (((16 as i32)) as u32);
    }
    (*(hemumode)) = (((48 as i32)) as u32);
    { let __lp = (hemumode) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((((sDot11fIEhe_cap::__bf_get_su_beamformer((((&raw mut ((*((*(mac)).mlme_cfg)).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32)) << (((1 as i32)) as u32))) | (((sDot11fIEhe_cap::__bf_get_su_beamformee((((&raw mut ((*((*(mac)).mlme_cfg)).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32)))) | (((((sDot11fIEhe_cap::__bf_get_mu_beamformer((((&raw mut ((*((*(mac)).mlme_cfg)).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32)) << (((3 as i32)) as u32))))) | (((((sDot11fIEhe_cap::__bf_get_su_beamformee((((&raw mut ((*((*(mac)).mlme_cfg)).he_caps).dot11_he_cap)) as *const sDot11fIEhe_cap))) as i32)) << (((2 as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 1469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_prevent_suspend_on_obss_color_collision(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    qdf_wake_lock_timeout_acquire((((&raw mut (*(mlme_priv)).bss_color_change_wakelock)) as *mut qdf_wake_lock), (((2000 as i32)) as u32));
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(mlme_priv)).bss_color_change_runtime_lock)) as *mut qdf_runtime_lock));
}

// source line 1483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_allow_suspend_after_obss_color_change(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    qdf_runtime_pm_allow_suspend((((&raw mut (*(mlme_priv)).bss_color_change_runtime_lock)) as *mut qdf_runtime_lock));
    qdf_wake_lock_release((((&raw mut (*(mlme_priv)).bss_color_change_wakelock)) as *mut qdf_wake_lock), (0 as u32));
}

