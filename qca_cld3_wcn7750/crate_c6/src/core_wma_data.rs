// ===========================================================================
// LAYER 1: Module Core Logic — wma_data
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_data.c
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
    pub static mut ofdm_cck_rate_tbl: [wma_search_rate; 12] = unsafe { { let mut __init: [wma_search_rate; 12] = core::mem::zeroed();
__init[0].rate = (540 as i32);
__init[0].flag = (((4 as i32)) as u8);
__init[1].rate = (480 as i32);
__init[1].flag = (0 as u8);
__init[2].rate = (360 as i32);
__init[2].flag = (((5 as i32)) as u8);
__init[3].rate = (240 as i32);
__init[3].flag = (((1 as i32)) as u8);
__init[4].rate = (180 as i32);
__init[4].flag = (((6 as i32)) as u8);
__init[5].rate = (120 as i32);
__init[5].flag = (((2 as i32)) as u8);
__init[6].rate = (110 as i32);
__init[6].flag = (((128 as i32)) as u8);
__init[7].rate = (90 as i32);
__init[7].flag = (((7 as i32)) as u8);
__init[8].rate = (60 as i32);
__init[8].flag = (((3 as i32)) as u8);
__init[9].rate = (55 as i32);
__init[9].flag = (((129 as i32)) as u8);
__init[10].rate = (20 as i32);
__init[10].flag = (((130 as i32)) as u8);
__init[11].rate = (10 as i32);
__init[11].flag = (((131 as i32)) as u8);
__init } };
    pub static mut vht20_400ns_rate_tbl: [wma_search_rate; 9] = unsafe { { let mut __init: [wma_search_rate; 9] = core::mem::zeroed();
__init[0].rate = (867 as i32);
__init[0].flag = (((8 as i32)) as u8);
__init[1].rate = (722 as i32);
__init[1].flag = (((7 as i32)) as u8);
__init[2].rate = (650 as i32);
__init[2].flag = (((6 as i32)) as u8);
__init[3].rate = (578 as i32);
__init[3].flag = (((5 as i32)) as u8);
__init[4].rate = (433 as i32);
__init[4].flag = (((4 as i32)) as u8);
__init[5].rate = (289 as i32);
__init[5].flag = (((3 as i32)) as u8);
__init[6].rate = (217 as i32);
__init[6].flag = (((2 as i32)) as u8);
__init[7].rate = (144 as i32);
__init[7].flag = (((1 as i32)) as u8);
__init[8].rate = (72 as i32);
__init[8].flag = (0 as u8);
__init } };
    pub static mut vht20_800ns_rate_tbl: [wma_search_rate; 9] = unsafe { { let mut __init: [wma_search_rate; 9] = core::mem::zeroed();
__init[0].rate = (780 as i32);
__init[0].flag = (((8 as i32)) as u8);
__init[1].rate = (650 as i32);
__init[1].flag = (((7 as i32)) as u8);
__init[2].rate = (585 as i32);
__init[2].flag = (((6 as i32)) as u8);
__init[3].rate = (520 as i32);
__init[3].flag = (((5 as i32)) as u8);
__init[4].rate = (390 as i32);
__init[4].flag = (((4 as i32)) as u8);
__init[5].rate = (260 as i32);
__init[5].flag = (((3 as i32)) as u8);
__init[6].rate = (195 as i32);
__init[6].flag = (((2 as i32)) as u8);
__init[7].rate = (130 as i32);
__init[7].flag = (((1 as i32)) as u8);
__init[8].rate = (65 as i32);
__init[8].flag = (0 as u8);
__init } };
    pub static mut vht40_400ns_rate_tbl: [wma_search_rate; 10] = unsafe { { let mut __init: [wma_search_rate; 10] = core::mem::zeroed();
__init[0].rate = (2000 as i32);
__init[0].flag = (((9 as i32)) as u8);
__init[1].rate = (1800 as i32);
__init[1].flag = (((8 as i32)) as u8);
__init[2].rate = (1500 as i32);
__init[2].flag = (((7 as i32)) as u8);
__init[3].rate = (1350 as i32);
__init[3].flag = (((6 as i32)) as u8);
__init[4].rate = (1200 as i32);
__init[4].flag = (((5 as i32)) as u8);
__init[5].rate = (900 as i32);
__init[5].flag = (((4 as i32)) as u8);
__init[6].rate = (600 as i32);
__init[6].flag = (((3 as i32)) as u8);
__init[7].rate = (450 as i32);
__init[7].flag = (((2 as i32)) as u8);
__init[8].rate = (300 as i32);
__init[8].flag = (((1 as i32)) as u8);
__init[9].rate = (150 as i32);
__init[9].flag = (0 as u8);
__init } };
    pub static mut vht40_800ns_rate_tbl: [wma_search_rate; 10] = unsafe { { let mut __init: [wma_search_rate; 10] = core::mem::zeroed();
__init[0].rate = (1800 as i32);
__init[0].flag = (((9 as i32)) as u8);
__init[1].rate = (1620 as i32);
__init[1].flag = (((8 as i32)) as u8);
__init[2].rate = (1350 as i32);
__init[2].flag = (((7 as i32)) as u8);
__init[3].rate = (1215 as i32);
__init[3].flag = (((6 as i32)) as u8);
__init[4].rate = (1080 as i32);
__init[4].flag = (((5 as i32)) as u8);
__init[5].rate = (810 as i32);
__init[5].flag = (((4 as i32)) as u8);
__init[6].rate = (540 as i32);
__init[6].flag = (((3 as i32)) as u8);
__init[7].rate = (405 as i32);
__init[7].flag = (((2 as i32)) as u8);
__init[8].rate = (270 as i32);
__init[8].flag = (((1 as i32)) as u8);
__init[9].rate = (135 as i32);
__init[9].flag = (0 as u8);
__init } };
    pub static mut vht80_400ns_rate_tbl: [wma_search_rate; 10] = unsafe { { let mut __init: [wma_search_rate; 10] = core::mem::zeroed();
__init[0].rate = (4333 as i32);
__init[0].flag = (((9 as i32)) as u8);
__init[1].rate = (3900 as i32);
__init[1].flag = (((8 as i32)) as u8);
__init[2].rate = (3250 as i32);
__init[2].flag = (((7 as i32)) as u8);
__init[3].rate = (2925 as i32);
__init[3].flag = (((6 as i32)) as u8);
__init[4].rate = (2600 as i32);
__init[4].flag = (((5 as i32)) as u8);
__init[5].rate = (1950 as i32);
__init[5].flag = (((4 as i32)) as u8);
__init[6].rate = (1300 as i32);
__init[6].flag = (((3 as i32)) as u8);
__init[7].rate = (975 as i32);
__init[7].flag = (((2 as i32)) as u8);
__init[8].rate = (650 as i32);
__init[8].flag = (((1 as i32)) as u8);
__init[9].rate = (325 as i32);
__init[9].flag = (0 as u8);
__init } };
    pub static mut vht80_800ns_rate_tbl: [wma_search_rate; 10] = unsafe { { let mut __init: [wma_search_rate; 10] = core::mem::zeroed();
__init[0].rate = (3900 as i32);
__init[0].flag = (((9 as i32)) as u8);
__init[1].rate = (3510 as i32);
__init[1].flag = (((8 as i32)) as u8);
__init[2].rate = (2925 as i32);
__init[2].flag = (((7 as i32)) as u8);
__init[3].rate = (2633 as i32);
__init[3].flag = (((6 as i32)) as u8);
__init[4].rate = (2340 as i32);
__init[4].flag = (((5 as i32)) as u8);
__init[5].rate = (1755 as i32);
__init[5].flag = (((4 as i32)) as u8);
__init[6].rate = (1170 as i32);
__init[6].flag = (((3 as i32)) as u8);
__init[7].rate = (878 as i32);
__init[7].flag = (((2 as i32)) as u8);
__init[8].rate = (585 as i32);
__init[8].flag = (((1 as i32)) as u8);
__init[9].rate = (293 as i32);
__init[9].flag = (0 as u8);
__init } };
    pub static mut ht20_400ns_rate_tbl: [wma_search_rate; 8] = unsafe { { let mut __init: [wma_search_rate; 8] = core::mem::zeroed();
__init[0].rate = (722 as i32);
__init[0].flag = (((7 as i32)) as u8);
__init[1].rate = (650 as i32);
__init[1].flag = (((6 as i32)) as u8);
__init[2].rate = (578 as i32);
__init[2].flag = (((5 as i32)) as u8);
__init[3].rate = (433 as i32);
__init[3].flag = (((4 as i32)) as u8);
__init[4].rate = (289 as i32);
__init[4].flag = (((3 as i32)) as u8);
__init[5].rate = (217 as i32);
__init[5].flag = (((2 as i32)) as u8);
__init[6].rate = (144 as i32);
__init[6].flag = (((1 as i32)) as u8);
__init[7].rate = (72 as i32);
__init[7].flag = (0 as u8);
__init } };
    pub static mut ht20_800ns_rate_tbl: [wma_search_rate; 8] = unsafe { { let mut __init: [wma_search_rate; 8] = core::mem::zeroed();
__init[0].rate = (650 as i32);
__init[0].flag = (((7 as i32)) as u8);
__init[1].rate = (585 as i32);
__init[1].flag = (((6 as i32)) as u8);
__init[2].rate = (520 as i32);
__init[2].flag = (((5 as i32)) as u8);
__init[3].rate = (390 as i32);
__init[3].flag = (((4 as i32)) as u8);
__init[4].rate = (260 as i32);
__init[4].flag = (((3 as i32)) as u8);
__init[5].rate = (195 as i32);
__init[5].flag = (((2 as i32)) as u8);
__init[6].rate = (130 as i32);
__init[6].flag = (((1 as i32)) as u8);
__init[7].rate = (65 as i32);
__init[7].flag = (0 as u8);
__init } };
    pub static mut ht40_400ns_rate_tbl: [wma_search_rate; 8] = unsafe { { let mut __init: [wma_search_rate; 8] = core::mem::zeroed();
__init[0].rate = (1500 as i32);
__init[0].flag = (((7 as i32)) as u8);
__init[1].rate = (1350 as i32);
__init[1].flag = (((6 as i32)) as u8);
__init[2].rate = (1200 as i32);
__init[2].flag = (((5 as i32)) as u8);
__init[3].rate = (900 as i32);
__init[3].flag = (((4 as i32)) as u8);
__init[4].rate = (600 as i32);
__init[4].flag = (((3 as i32)) as u8);
__init[5].rate = (450 as i32);
__init[5].flag = (((2 as i32)) as u8);
__init[6].rate = (300 as i32);
__init[6].flag = (((1 as i32)) as u8);
__init[7].rate = (150 as i32);
__init[7].flag = (0 as u8);
__init } };
    pub static mut ht40_800ns_rate_tbl: [wma_search_rate; 8] = unsafe { { let mut __init: [wma_search_rate; 8] = core::mem::zeroed();
__init[0].rate = (1350 as i32);
__init[0].flag = (((7 as i32)) as u8);
__init[1].rate = (1215 as i32);
__init[1].flag = (((6 as i32)) as u8);
__init[2].rate = (1080 as i32);
__init[2].flag = (((5 as i32)) as u8);
__init[3].rate = (810 as i32);
__init[3].flag = (((4 as i32)) as u8);
__init[4].rate = (540 as i32);
__init[4].flag = (((3 as i32)) as u8);
__init[5].rate = (405 as i32);
__init[5].flag = (((2 as i32)) as u8);
__init[6].rate = (270 as i32);
__init[6].flag = (((1 as i32)) as u8);
__init[7].rate = (135 as i32);
__init[7].flag = (0 as u8);
__init } };
    pub static mut rate_pream: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((1 as i32)) as u32);
__init[2] = (((1 as i32)) as u32);
__init[3] = (((1 as i32)) as u32);
__init[4] = (0 as u32);
__init[5] = (0 as u32);
__init[6] = (0 as u32);
__init[7] = (0 as u32);
__init[8] = (0 as u32);
__init[9] = (0 as u32);
__init[10] = (0 as u32);
__init[11] = (0 as u32);
__init } };
    pub static mut rate_mcs: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((1 as i32)) as u32);
__init[2] = (((2 as i32)) as u32);
__init[3] = (((3 as i32)) as u32);
__init[4] = (((4 as i32)) as u32);
__init[5] = (((5 as i32)) as u32);
__init[6] = (((6 as i32)) as u32);
__init[7] = (((7 as i32)) as u32);
__init[8] = (((8 as i32)) as u32);
__init[9] = (((9 as i32)) as u32);
__init[10] = (((10 as i32)) as u32);
__init[11] = (((11 as i32)) as u32);
__init } };
}
use __globals::ofdm_cck_rate_tbl;
use __globals::vht20_400ns_rate_tbl;
use __globals::vht20_800ns_rate_tbl;
use __globals::vht40_400ns_rate_tbl;
use __globals::vht40_800ns_rate_tbl;
use __globals::vht80_400ns_rate_tbl;
use __globals::vht80_800ns_rate_tbl;
use __globals::ht20_400ns_rate_tbl;
use __globals::ht20_800ns_rate_tbl;
use __globals::ht40_400ns_rate_tbl;
use __globals::ht40_800ns_rate_tbl;
use __globals::rate_pream;
use __globals::rate_mcs;

// source line 251
unsafe extern "C" fn wma_bin_search_rate(mut tbl: *mut wma_search_rate, mut tbl_size: i32, mut mbpsx10_rate: *mut i32, mut ret_flag: *mut u8) {
    let mut upper: i32 = 0 as i32;
    let mut lower: i32 = 0 as i32;
    let mut mid: i32 = 0 as i32;
    upper = (0 as i32);
    lower = ((tbl_size).wrapping_sub((1 as i32)));
    if (((*(mbpsx10_rate))) >= (((*(tbl).wrapping_offset((upper) as isize))).rate)) {
        (*(mbpsx10_rate)) = ((*(tbl).wrapping_offset((upper) as isize))).rate;
        (*(ret_flag)) = ((*(tbl).wrapping_offset((upper) as isize))).flag;
        return;
    } else {
        if (((*(mbpsx10_rate))) <= (((*(tbl).wrapping_offset((lower) as isize))).rate)) {
            (*(mbpsx10_rate)) = ((*(tbl).wrapping_offset((lower) as isize))).rate;
            (*(ret_flag)) = ((*(tbl).wrapping_offset((lower) as isize))).flag;
            return;
        }
    }
    '__kf_loop_1: while ((((lower).wrapping_sub(upper))) > ((1 as i32))) {
        mid = ((((upper).wrapping_add(lower))) >> (((1 as i32)) as u32));
        if (((*(mbpsx10_rate))) == (((*(tbl).wrapping_offset((mid) as isize))).rate)) {
            (*(mbpsx10_rate)) = ((*(tbl).wrapping_offset((mid) as isize))).rate;
            (*(ret_flag)) = ((*(tbl).wrapping_offset((mid) as isize))).flag;
            return;
        }
        if (((*(mbpsx10_rate))) > (((*(tbl).wrapping_offset((mid) as isize))).rate)) {
            lower = mid;
        } else {
            upper = mid;
        }
    }
    (*(mbpsx10_rate)) = ((*(tbl).wrapping_offset((upper) as isize))).rate;
    (*(ret_flag)) = ((*(tbl).wrapping_offset((upper) as isize))).flag;
    return;
}

// source line 306
unsafe extern "C" fn wma_fill_ofdm_cck_mcast_rate(mut mbpsx10_rate: i32, mut nss: u8, mut rate: *mut u8) -> u32 {
    let mut idx: u8 = (0 as u8);
    wma_bin_search_rate((((&raw mut (ofdm_cck_rate_tbl))) as *mut wma_search_rate), (12 as i32), (((&raw mut (mbpsx10_rate))) as *mut i32), (((&raw mut (idx))) as *mut u8));
    if (((((idx) as i32)) & ((128 as i32)))) != 0 {
        { let __lp = (rate) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((64 as i32)) | (((((idx) as i32)) & ((15 as i32)))))) as u8))); *__lp = __nv; __nv };
    } else {
        { let __lp = (rate) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((idx) as i32)) & ((15 as i32)))) as u8))); *__lp = __nv; __nv };
    }
    return (0 as u32);
}

// source line 336
unsafe extern "C" fn wma_set_ht_vht_mcast_rate(mut shortgi: u32, mut mbpsx10_rate: i32, mut sgi_idx: u8, mut sgi_rate: i32, mut lgi_idx: u8, mut lgi_rate: i32, mut premable: u8, mut rate: *mut u8, mut streaming_rate: *mut i32) {
    if ((shortgi) == ((0 as u32))) {
        { let __lp = (rate) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((((premable) as i32)) << (((6 as i32)) as u32))) | (((((lgi_idx) as i32)) & ((15 as i32)))))) as u8))); *__lp = __nv; __nv };
        (*(streaming_rate)) = lgi_rate;
    } else {
        { let __lp = (rate) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((((premable) as i32)) << (((6 as i32)) as u32))) | (((((sgi_idx) as i32)) & ((15 as i32)))))) as u8))); *__lp = __nv; __nv };
        (*(streaming_rate)) = sgi_rate;
    }
}

// source line 361
unsafe extern "C" fn wma_fill_ht20_mcast_rate(mut shortgi: u32, mut mbpsx10_rate: i32, mut nss: u8, mut rate: *mut u8, mut streaming_rate: *mut i32) -> u32 {
    let mut sgi_idx: u8 = (0 as u8);
    let mut lgi_idx: u8 = (0 as u8);
    let mut sgi_rate: i32 = 0 as i32;
    let mut lgi_rate: i32 = 0 as i32;
    if ((((nss) as i32)) == ((1 as i32))) {
        mbpsx10_rate = ((mbpsx10_rate) >> (((1 as i32)) as u32));
    }
    sgi_rate = mbpsx10_rate;
    lgi_rate = mbpsx10_rate;
    if (shortgi) != 0 {
        wma_bin_search_rate((((&raw mut (ht20_400ns_rate_tbl))) as *mut wma_search_rate), (8 as i32), (((&raw mut (sgi_rate))) as *mut i32), (((&raw mut (sgi_idx))) as *mut u8));
    } else {
        wma_bin_search_rate((((&raw mut (ht20_800ns_rate_tbl))) as *mut wma_search_rate), (8 as i32), (((&raw mut (lgi_rate))) as *mut i32), (((&raw mut (lgi_idx))) as *mut u8));
    }
    wma_set_ht_vht_mcast_rate(shortgi, mbpsx10_rate, sgi_idx, sgi_rate, lgi_idx, lgi_rate, (((2 as i32)) as u8), rate, streaming_rate);
    if ((((nss) as i32)) == ((1 as i32))) {
        (*(streaming_rate)) = (((*(streaming_rate))) << (((1 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 400
unsafe extern "C" fn wma_fill_ht40_mcast_rate(mut shortgi: u32, mut mbpsx10_rate: i32, mut nss: u8, mut rate: *mut u8, mut streaming_rate: *mut i32) -> u32 {
    let mut sgi_idx: u8 = (0 as u8);
    let mut lgi_idx: u8 = (0 as u8);
    let mut sgi_rate: i32 = 0 as i32;
    let mut lgi_rate: i32 = 0 as i32;
    if ((((nss) as i32)) == ((1 as i32))) {
        mbpsx10_rate = ((mbpsx10_rate) >> (((1 as i32)) as u32));
    }
    sgi_rate = mbpsx10_rate;
    lgi_rate = mbpsx10_rate;
    if (shortgi) != 0 {
        wma_bin_search_rate((((&raw mut (ht40_400ns_rate_tbl))) as *mut wma_search_rate), (8 as i32), (((&raw mut (sgi_rate))) as *mut i32), (((&raw mut (sgi_idx))) as *mut u8));
    } else {
        wma_bin_search_rate((((&raw mut (ht40_800ns_rate_tbl))) as *mut wma_search_rate), (8 as i32), (((&raw mut (lgi_rate))) as *mut i32), (((&raw mut (lgi_idx))) as *mut u8));
    }
    wma_set_ht_vht_mcast_rate(shortgi, mbpsx10_rate, sgi_idx, sgi_rate, lgi_idx, lgi_rate, (((2 as i32)) as u8), rate, streaming_rate);
    return (0 as u32);
}

// source line 439
unsafe extern "C" fn wma_fill_vht20_mcast_rate(mut shortgi: u32, mut mbpsx10_rate: i32, mut nss: u8, mut rate: *mut u8, mut streaming_rate: *mut i32) -> u32 {
    let mut sgi_idx: u8 = (0 as u8);
    let mut lgi_idx: u8 = (0 as u8);
    let mut sgi_rate: i32 = 0 as i32;
    let mut lgi_rate: i32 = 0 as i32;
    if ((((nss) as i32)) == ((1 as i32))) {
        mbpsx10_rate = ((mbpsx10_rate) >> (((1 as i32)) as u32));
    }
    sgi_rate = mbpsx10_rate;
    lgi_rate = mbpsx10_rate;
    if (shortgi) != 0 {
        wma_bin_search_rate((((&raw mut (vht20_400ns_rate_tbl))) as *mut wma_search_rate), (9 as i32), (((&raw mut (sgi_rate))) as *mut i32), (((&raw mut (sgi_idx))) as *mut u8));
    } else {
        wma_bin_search_rate((((&raw mut (vht20_800ns_rate_tbl))) as *mut wma_search_rate), (9 as i32), (((&raw mut (lgi_rate))) as *mut i32), (((&raw mut (lgi_idx))) as *mut u8));
    }
    wma_set_ht_vht_mcast_rate(shortgi, mbpsx10_rate, sgi_idx, sgi_rate, lgi_idx, lgi_rate, (((3 as i32)) as u8), rate, streaming_rate);
    if ((((nss) as i32)) == ((1 as i32))) {
        (*(streaming_rate)) = (((*(streaming_rate))) << (((1 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 479
unsafe extern "C" fn wma_fill_vht40_mcast_rate(mut shortgi: u32, mut mbpsx10_rate: i32, mut nss: u8, mut rate: *mut u8, mut streaming_rate: *mut i32) -> u32 {
    let mut sgi_idx: u8 = (0 as u8);
    let mut lgi_idx: u8 = (0 as u8);
    let mut sgi_rate: i32 = 0 as i32;
    let mut lgi_rate: i32 = 0 as i32;
    if ((((nss) as i32)) == ((1 as i32))) {
        mbpsx10_rate = ((mbpsx10_rate) >> (((1 as i32)) as u32));
    }
    sgi_rate = mbpsx10_rate;
    lgi_rate = mbpsx10_rate;
    if (shortgi) != 0 {
        wma_bin_search_rate((((&raw mut (vht40_400ns_rate_tbl))) as *mut wma_search_rate), (10 as i32), (((&raw mut (sgi_rate))) as *mut i32), (((&raw mut (sgi_idx))) as *mut u8));
    } else {
        wma_bin_search_rate((((&raw mut (vht40_800ns_rate_tbl))) as *mut wma_search_rate), (10 as i32), (((&raw mut (lgi_rate))) as *mut i32), (((&raw mut (lgi_idx))) as *mut u8));
    }
    wma_set_ht_vht_mcast_rate(shortgi, mbpsx10_rate, sgi_idx, sgi_rate, lgi_idx, lgi_rate, (((3 as i32)) as u8), rate, streaming_rate);
    if ((((nss) as i32)) == ((1 as i32))) {
        (*(streaming_rate)) = (((*(streaming_rate))) << (((1 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 520
unsafe extern "C" fn wma_fill_vht80_mcast_rate(mut shortgi: u32, mut mbpsx10_rate: i32, mut nss: u8, mut rate: *mut u8, mut streaming_rate: *mut i32) -> u32 {
    let mut sgi_idx: u8 = (0 as u8);
    let mut lgi_idx: u8 = (0 as u8);
    let mut sgi_rate: i32 = 0 as i32;
    let mut lgi_rate: i32 = 0 as i32;
    if ((((nss) as i32)) == ((1 as i32))) {
        mbpsx10_rate = ((mbpsx10_rate) >> (((1 as i32)) as u32));
    }
    sgi_rate = mbpsx10_rate;
    lgi_rate = mbpsx10_rate;
    if (shortgi) != 0 {
        wma_bin_search_rate((((&raw mut (vht80_400ns_rate_tbl))) as *mut wma_search_rate), (10 as i32), (((&raw mut (sgi_rate))) as *mut i32), (((&raw mut (sgi_idx))) as *mut u8));
    } else {
        wma_bin_search_rate((((&raw mut (vht80_800ns_rate_tbl))) as *mut wma_search_rate), (10 as i32), (((&raw mut (lgi_rate))) as *mut i32), (((&raw mut (lgi_idx))) as *mut u8));
    }
    wma_set_ht_vht_mcast_rate(shortgi, mbpsx10_rate, sgi_idx, sgi_rate, lgi_idx, lgi_rate, (((3 as i32)) as u8), rate, streaming_rate);
    if ((((nss) as i32)) == ((1 as i32))) {
        (*(streaming_rate)) = (((*(streaming_rate))) << (((1 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 563
unsafe extern "C" fn wma_fill_ht_mcast_rate(mut shortgi: u32, mut chwidth: u32, mut mbpsx10_rate: i32, mut nss: u8, mut rate: *mut u8, mut streaming_rate: *mut i32) -> u32 {
    let mut ret: i32 = (0 as i32);
    (*(streaming_rate)) = (0 as i32);
    if ((chwidth) == ((0 as u32))) {
        ret = ((wma_fill_ht20_mcast_rate(shortgi, mbpsx10_rate, nss, rate, streaming_rate)) as i32);
    } else {
        if ((chwidth) == ((((1 as i32)) as u32))) {
            ret = ((wma_fill_ht40_mcast_rate(shortgi, mbpsx10_rate, nss, rate, streaming_rate)) as i32);
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error, Invalid chwidth enum %d\0".as_ptr()) as *const u8), ((b"wma_fill_ht_mcast_rate\0".as_ptr()) as *const u8), chwidth);
        }
    }
    return (((if (((*(streaming_rate))) != ((0 as i32))) { (0 as i32) } else { (4 as i32) })) as u32);
}

// source line 595
unsafe extern "C" fn wma_fill_vht_mcast_rate(mut shortgi: u32, mut chwidth: u32, mut mbpsx10_rate: i32, mut nss: u8, mut rate: *mut u8, mut streaming_rate: *mut i32) -> u32 {
    let mut ret: i32 = (0 as i32);
    (*(streaming_rate)) = (0 as i32);
    if ((chwidth) == ((0 as u32))) {
        ret = ((wma_fill_vht20_mcast_rate(shortgi, mbpsx10_rate, nss, rate, streaming_rate)) as i32);
    } else {
        if ((chwidth) == ((((1 as i32)) as u32))) {
            ret = ((wma_fill_vht40_mcast_rate(shortgi, mbpsx10_rate, nss, rate, streaming_rate)) as i32);
        } else {
            if ((chwidth) == ((((2 as i32)) as u32))) {
                ret = ((wma_fill_vht80_mcast_rate(shortgi, mbpsx10_rate, nss, rate, streaming_rate)) as i32);
            } else {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chwidth enum %d not supported\0".as_ptr()) as *const u8), ((b"wma_fill_vht_mcast_rate\0".as_ptr()) as *const u8), chwidth);
            }
        }
    }
    return (((if (((*(streaming_rate))) != ((0 as i32))) { (0 as i32) } else { (4 as i32) })) as u32);
}

// source line 631
unsafe extern "C" fn wma_encode_mc_rate(mut shortgi: u32, mut chwidth: u32, mut mhz: u32, mut mbpsx10_rate: i32, mut nss: u8, mut rate: *mut u8) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut user_nss: u8 = 0 as u8;
    let mut rate_ht: u8 = 0 as u8;
    let mut rate_vht: u8 = 0 as u8;
    let mut stream_rate_ht: i32 = 0 as i32;
    let mut stream_rate_vht: i32 = 0 as i32;
    let mut stream_rate: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Input: nss = %d, mbpsx10 = 0x%x, chwidth = %d, shortgi = %d\0".as_ptr()) as *const u8), ((nss) as i32), mbpsx10_rate, chwidth, shortgi);
                if (((((mbpsx10_rate) & ((1073741824 as i32)))) != 0) && (((((nss) as i32)) > ((0 as i32))))) {
                    user_nss = ((((((mbpsx10_rate) & ((805306368 as i32)))) >> (((28 as i32)) as u32))) as u8);
                    nss = (((if ((((user_nss) as i32)) < (((nss) as i32))) { ((user_nss) as i32) } else { ((nss) as i32) })) as u8);
                    { let __old = mbpsx10_rate; let __nv = (__old & ((!((1879048192 as i32))))); mbpsx10_rate = __nv; __nv };
                } else {
                    if ((mbpsx10_rate) <= ((2000 as i32))) {
                        nss = (0 as u8);
                    }
                }
                (*(rate)) = ((((((((nss) as i32)) & ((3 as i32)))) << (((4 as i32)) as u32))) as u8);
                if (!((((540 as i32)) < (mbpsx10_rate)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                rate_ht = (*(rate));
                rate_vht = (*(rate));
                stream_rate_ht = (0 as i32);
                stream_rate_vht = (0 as i32);
                stream_rate = (0 as i32);
                ret = ((wma_fill_ht_mcast_rate(shortgi, chwidth, mbpsx10_rate, nss, (((&raw mut (rate_ht))) as *mut u8), (((&raw mut (stream_rate_ht))) as *mut i32))) as i32);
                if ((ret) != ((0 as i32))) {
                    stream_rate_ht = (0 as i32);
                }
                if ((mhz) < ((((3000 as i32)) as u32))) {
                    (*(rate)) = rate_ht;
                    stream_rate = stream_rate_ht;
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                ret = ((wma_fill_vht_mcast_rate(shortgi, chwidth, mbpsx10_rate, nss, (((&raw mut (rate_vht))) as *mut u8), (((&raw mut (stream_rate_vht))) as *mut i32))) as i32);
                if ((ret) != ((0 as i32))) {
                    if ((stream_rate_ht) != ((0 as i32))) {
                        ret = (0 as i32);
                    }
                    (*(rate)) = rate_ht;
                    stream_rate = stream_rate_ht;
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if ((stream_rate_ht) == ((0 as i32))) {
                    (*(rate)) = rate_vht;
                    stream_rate = stream_rate_vht;
                } else {
                    (*(rate)) = rate_ht;
                    stream_rate = stream_rate_ht;
                    if ((stream_rate) < (mbpsx10_rate)) {
                        if ((((mbpsx10_rate) <= (stream_rate_vht))) || (((stream_rate) < (stream_rate_vht)))) {
                            (*(rate)) = rate_vht;
                            stream_rate = stream_rate_vht;
                        }
                    } else {
                        if ((((stream_rate_vht) >= (mbpsx10_rate))) && (((stream_rate_vht) < (stream_rate)))) {
                            (*(rate)) = rate_vht;
                            stream_rate = stream_rate_vht;
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: ht_vht_done
            1 => {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"NSS = %d, freq = %d\0".as_ptr()) as *const u8), ((nss) as i32), mhz);
                __qdf_trace_noop((((54 as i32)) as u32), ((b"input_rate = %d, chwidth = %d rate = 0x%x, streaming_rate = %d\0".as_ptr()) as *const u8), mbpsx10_rate, chwidth, (((*(rate))) as i32), stream_rate);
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                {
                    if ((mbpsx10_rate) > ((0 as i32))) {
                        ret = ((wma_fill_ofdm_cck_mcast_rate(mbpsx10_rate, nss, rate)) as i32);
                    } else {
                        (*(rate)) = (((255 as i32)) as u8);
                    }
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"NSS = %d, input_rate = %d, rate = 0x%x\0".as_ptr()) as *const u8), ((nss) as i32), mbpsx10_rate, (((*(rate))) as i32));
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                return ((ret) as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 742
unsafe extern "C" fn wma_cp_stats_set_rate_flag(mut wma: *mut t_wma_handle, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma)).psoc;
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    let mut rate_flag: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((8 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev not found for id: %d\0".as_ptr()) as *const u8), ((b"wma_cp_stats_set_rate_flag\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    status = wma_get_vdev_rate_flag((*(iface)).vdev, (((&raw mut (rate_flag))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev not found for id: %d\0".as_ptr()) as *const u8), ((b"wma_cp_stats_set_rate_flag\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
        return;
    }
    ucfg_mc_cp_stats_set_rate_flags(vdev, rate_flag);
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
}

// source line 775
unsafe extern "C" fn wma_set_bss_rate_flags_he(mut rate_flags: *mut u32, mut add_bss: *mut bss_params) -> u32 {
    if (!((*(add_bss)).he_capable)) {
        return (((11 as i32)) as u32);
    }
    { let __lp = (rate_flags) as *mut u32; let __old = *__lp; let __nv = (__old | (wma_get_he_rate_flags((*(add_bss)).ch_width))); *__lp = __nv; __nv };
    __qdf_trace_noop((((54 as i32)) as u32), ((b"he_capable %d rate_flags 0x%x\0".as_ptr()) as *const u8), (((*(add_bss)).he_capable) as i32), (*(rate_flags)));
    return (0 as u32);
}

// source line 788
unsafe extern "C" fn wma_get_bss_he_capable(mut add_bss: *mut bss_params) -> bool {
    return (*(add_bss)).he_capable;
}

// source line 805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_vht_rate_flags(mut ch_width: u32) -> u32 {
    let mut rate_flags: u32 = (0 as u32);
    if ((ch_width) == ((((4 as i32)) as u32))) {
        { let __old = rate_flags; let __nv = (__old | ((((4320 as i32)) as u32))); rate_flags = __nv; __nv };
    }
    if ((ch_width) == ((((3 as i32)) as u32))) {
        { let __old = rate_flags; let __nv = (__old | ((((4320 as i32)) as u32))); rate_flags = __nv; __nv };
    }
    if ((ch_width) == ((((2 as i32)) as u32))) {
        { let __old = rate_flags; let __nv = (__old | ((((224 as i32)) as u32))); rate_flags = __nv; __nv };
    } else {
        if (ch_width) != 0 {
            { let __old = rate_flags; let __nv = (__old | ((((96 as i32)) as u32))); rate_flags = __nv; __nv };
        } else {
            { let __old = rate_flags; let __nv = (__old | ((((32 as i32)) as u32))); rate_flags = __nv; __nv };
        }
    }
    return rate_flags;
}

// source line 824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_ht_rate_flags(mut ch_width: u32) -> u32 {
    let mut rate_flags: u32 = (0 as u32);
    if (ch_width) != 0 {
        { let __old = rate_flags; let __nv = (__old | ((((6 as i32)) as u32))); rate_flags = __nv; __nv };
    } else {
        { let __old = rate_flags; let __nv = (__old | ((((2 as i32)) as u32))); rate_flags = __nv; __nv };
    }
    return rate_flags;
}

// source line 836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_he_rate_flags(mut ch_width: u32) -> u32 {
    let mut rate_flags: u32 = (0 as u32);
    if ((((ch_width) == ((((3 as i32)) as u32)))) || (((ch_width) == ((((4 as i32)) as u32))))) {
        { let __old = rate_flags; let __nv = (__old | ((((3840 as i32)) as u32))); rate_flags = __nv; __nv };
    } else {
        if ((ch_width) == ((((2 as i32)) as u32))) {
            { let __old = rate_flags; let __nv = (__old | ((((1792 as i32)) as u32))); rate_flags = __nv; __nv };
        } else {
            if (ch_width) != 0 {
                { let __old = rate_flags; let __nv = (__old | ((((768 as i32)) as u32))); rate_flags = __nv; __nv };
            } else {
                { let __old = rate_flags; let __nv = (__old | ((((256 as i32)) as u32))); rate_flags = __nv; __nv };
            }
        }
    }
    return rate_flags;
}

// source line 854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_bss_rate_flags(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut add_bss: *mut bss_params) {
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut rate_flags: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut qdf_status: u32 = 0 as u32;
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj((*(iface)).vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mlme obj for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_set_bss_rate_flags\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    rate_flags = (((&raw mut (((*(vdev_mlme)).mgmt).rate_info).rate_flags)) as *mut u32);
    (*(rate_flags)) = (0 as u32);
    qdf_status = wma_set_bss_rate_flags_eht(rate_flags, add_bss);
    if (((0 as u32)) != (qdf_status)) {
        if (((0 as u32)) != (wma_set_bss_rate_flags_he(rate_flags, add_bss))) {
            if ((*(add_bss)).vhtCapable) != 0 {
                (*(rate_flags)) = wma_get_vht_rate_flags((*(add_bss)).ch_width);
            } else {
                if ((*(add_bss)).htCapable) != 0 {
                    { let __lp = (rate_flags) as *mut u32; let __old = *__lp; let __nv = (__old | (wma_get_ht_rate_flags((*(add_bss)).ch_width))); *__lp = __nv; __nv };
                }
            }
        }
    }
    if (((((((*(add_bss)).staContext).fShortGI20Mhz) as i32)) != 0) || ((((((*(add_bss)).staContext).fShortGI40Mhz) as i32)) != 0)) {
        { let __lp = (rate_flags) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((((!(((*(add_bss)).htCapable) != 0))) && ((!(((*(add_bss)).vhtCapable) != 0))))) && ((!(wma_get_bss_he_capable(add_bss)))))) && ((!(wma_get_bss_eht_capable(add_bss))))) {
        (*(rate_flags)) = (((1 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"capable: vht %u, ht %u, rate_flags %x, ch_width %d\0".as_ptr()) as *const u8), (((*(add_bss)).vhtCapable) as i32), (((*(add_bss)).htCapable) as i32), (*(rate_flags)), (*(add_bss)).ch_width);
    wma_cp_stats_set_rate_flag(wma, vdev_id);
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_vht_txbf_cfg(mut mac: *mut mac_context, mut vdev_id: u8) {
    let mut txbf_en: wmi_vdev_txbf_en = { let mut __init: wmi_vdev_txbf_en = core::mem::zeroed();
wmi_vdev_txbf_en::__bf_set_sutxbfee(&raw mut __init, (0 as u8));
__init };
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_vht_txbf_cfg\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    wmi_vdev_txbf_en::__bf_set_sutxbfee((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), (((((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info).su_bformee) as u8));
    wmi_vdev_txbf_en::__bf_set_mutxbfee((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), (((((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info).enable_mu_bformee) as u8));
    wmi_vdev_txbf_en::__bf_set_sutxbfer((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), (((((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info).su_bformer) as u8));
    status = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((45 as i32)) as u32), (((*((((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en)) as *mut u8)))) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set VHT TXBF(status = %d)\0".as_ptr()) as *const u8), ((b"wma_set_vht_txbf_cfg\0".as_ptr()) as *const u8), status);
    }
}

// source line 926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_send_txbf(mut wma: *mut t_wma_handle, mut params: *mut tAddStaParams) -> i32 {
    let mut txbf_en: wmi_vdev_txbf_en = { let mut __init: wmi_vdev_txbf_en = core::mem::zeroed();
wmi_vdev_txbf_en::__bf_set_sutxbfee(&raw mut __init, (0 as u8));
__init };
    wmi_vdev_txbf_en::__bf_set_sutxbfee((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), (*(params)).vhtTxBFCapable);
    wmi_vdev_txbf_en::__bf_set_mutxbfee((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), (*(params)).vhtTxMUBformeeCapable);
    wmi_vdev_txbf_en::__bf_set_sutxbfer((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), (*(params)).enable_su_tx_bformer);
    if (wmi_vdev_txbf_en::__bf_get_mutxbfee((((&raw mut (txbf_en))) as *const wmi_vdev_txbf_en))) != 0 {
        wmi_vdev_txbf_en::__bf_set_sutxbfee((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), wmi_vdev_txbf_en::__bf_get_mutxbfee((((&raw mut (txbf_en))) as *const wmi_vdev_txbf_en)));
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"txbf_en.sutxbfee %d txbf_en.mutxbfee %d, sutxbfer %d\0".as_ptr()) as *const u8), ((wmi_vdev_txbf_en::__bf_get_sutxbfee((((&raw mut (txbf_en))) as *const wmi_vdev_txbf_en))) as i32), ((wmi_vdev_txbf_en::__bf_get_mutxbfee((((&raw mut (txbf_en))) as *const wmi_vdev_txbf_en))) as i32), ((wmi_vdev_txbf_en::__bf_get_sutxbfer((((&raw mut (txbf_en))) as *const wmi_vdev_txbf_en))) as i32));
    return ((wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), (((*(params)).smesessionId) as u32), (((45 as i32)) as u32), (((*((((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en)) as *mut u8)))) as u32))) as i32);
}

// source line 956
unsafe extern "C" fn wma_data_tx_ack_work_handler(mut ack_work: *mut core::ffi::c_void) {
    let mut work: *mut wma_tx_ack_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_tx_ack_work_ctx);
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut ack_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>::None);
    '__lbl_end: {
        '__lbl_free_frame: {
            work = ((ack_work) as *mut wma_tx_ack_work_ctx);
            wma_handle = (*(work)).wma_handle;
            if (((!(!(wma_handle).is_null()))) || ((((cds_is_load_or_unload_in_progress()) as i32)) != 0)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Driver load/unload in progress\0".as_ptr()) as *const u8), ((b"wma_data_tx_ack_work_handler\0".as_ptr()) as *const u8));
                break '__lbl_free_frame;
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Data Tx Ack Cb Status %d\0".as_ptr()) as *const u8), (*(work)).status);
            ack_cb = (*(wma_handle)).umac_data_ota_ack_cb;
            if (!((ack_cb).is_some())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data Tx Ack Cb is NULL\0".as_ptr()) as *const u8), ((b"wma_data_tx_ack_work_handler\0".as_ptr()) as *const u8));
                break '__lbl_free_frame;
            }
            ((ack_cb).unwrap_unchecked())((((*(wma_handle)).mac_context) as *mut core::ffi::c_void), (*(work)).frame, (((*(work)).status) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            break '__lbl_end;
        } // label: free_frame
        if !((*(work)).frame).is_null() {
            qdf_nbuf_free((*(work)).frame);
        }
    } // label: end
    __qdf_mem_free(((work) as *mut core::ffi::c_void));
    if !(wma_handle).is_null() {
        (*(wma_handle)).umac_data_ota_ack_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>::None);
        (*(wma_handle)).last_umac_data_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        (*(wma_handle)).ack_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_tx_ack_work_ctx);
    }
}

// source line 1007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_data_tx_ack_comp_hdlr(mut wma_context: *mut core::ffi::c_void, mut netbuf: *mut sk_buff, mut status: i32) {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut ack_work: *mut wma_tx_ack_work_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_tx_ack_work_ctx);
    let mut qdf_status: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_free_nbuf: {
        wma_handle = ((wma_context) as *mut t_wma_handle);
        if (__wma_validate_handle(wma_handle, ((b"wma_data_tx_ack_comp_hdlr\0".as_ptr()) as *const u8))) != 0 {
            return;
        }
        if (!(!(netbuf).is_null())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"netbuf is NULL\0".as_ptr()) as *const u8));
            return;
        }
        if (((*(wma_handle)).last_umac_data_nbuf) != (netbuf)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbuf does not match but umac_data_ota_ack_cb is %s null\0".as_ptr()) as *const u8), ((b"wma_data_tx_ack_comp_hdlr\0".as_ptr()) as *const u8), (if ((*(wma_handle)).umac_data_ota_ack_cb).is_some() { ((b"not\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
            break '__lbl_free_nbuf;
        }
        if (!(((*(wma_handle)).umac_data_ota_ack_cb).is_some())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ota_ack cb not registered\0".as_ptr()) as *const u8), ((b"wma_data_tx_ack_comp_hdlr\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            break '__lbl_free_nbuf;
        }
        ack_work = ((__qdf_mem_malloc((72u64), ((b"wma_data_tx_ack_comp_hdlr\0".as_ptr()) as *const u8), (((1036 as i32)) as u32))) as *mut wma_tx_ack_work_ctx);
        if !(ack_work).is_null() {
            (*(wma_handle)).ack_work_ctx = ack_work;
            (*(ack_work)).wma_handle = wma_handle;
            (*(ack_work)).sub_type = (0 as u16);
            (*(ack_work)).status = status;
            (*(ack_work)).frame = netbuf;
            qdf_nbuf_unmap_single((*(wma_handle)).qdf_dev, netbuf, (((1 as i32)) as u32));
            qdf_status = qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(ack_work)).ack_cmp_work)) as *mut __qdf_work_t), Some(wma_data_tx_ack_work_handler), ((ack_work) as *mut core::ffi::c_void));
            if (((0 as u32)) != (qdf_status)) {
                qdf_nbuf_free(netbuf);
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create TX ack work\0".as_ptr()) as *const u8), ((b"wma_data_tx_ack_comp_hdlr\0".as_ptr()) as *const u8));
                return;
            }
            qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(ack_work)).ack_cmp_work)) as *mut __qdf_work_t));
            return;
        }
    } // label: free_nbuf
    qdf_nbuf_unmap_single((*(wma_handle)).qdf_dev, netbuf, (((1 as i32)) as u32));
    qdf_nbuf_free(netbuf);
}

// source line 1078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_check_txrx_chainmask(mut num_rf_chains: i32, mut cmd_value: i32) -> u32 {
    if ((((cmd_value) > ((((((1 as i32)) << ((num_rf_chains) as u32))).wrapping_sub((1 as i32)))))) || (((cmd_value) < ((1 as i32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Requested value %d over the range\0".as_ptr()) as *const u8), ((b"wma_check_txrx_chainmask\0".as_ptr()) as *const u8), cmd_value);
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_enable_disable_mcc_adaptive_scheduler(mut mcc_adaptive_scheduler: u32) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut pdev_id: u32 = 0 as u32;
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_enable_disable_mcc_adaptive_scheduler\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((5 as i32)) as u32);
    }
    pdev_id = (0 as u32);
    return wmi_unified_set_enable_disable_mcc_adaptive_scheduler_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), mcc_adaptive_scheduler, pdev_id);
}

// source line 1134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_mcc_channel_time_latency(mut wma: *mut t_wma_handle, mut mcc_channel: u32, mut mcc_channel_time_latency: u32) -> u32 {
    let mut mcc_adapt_sch: bool = ((0 as i32)) != 0;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut channel1: u32 = mcc_channel;
    let mut chan1_freq: u32 = cds_chan_to_freq(((channel1) as u8));
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL wma ptr. Exiting\0".as_ptr()) as *const u8), ((b"wma_set_mcc_channel_time_latency\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_set_mcc_channel_time_latency\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    if (!((lim_is_in_mcc(mac)) != 0)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MCC is not active. Exiting\0".as_ptr()) as *const u8), ((b"wma_set_mcc_channel_time_latency\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    if ((policy_mgr_get_dynamic_mcc_adaptive_sch((*(mac)).psoc, (((&raw mut (mcc_adapt_sch))) as *mut bool))) == ((0 as u32))) {
        if mcc_adapt_sch {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Can't set channel latency while MCC ADAPTIVE SCHED is enabled. Exit\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get value for MCC_ADAPTIVE_SCHED, Exit w/o setting latency\0".as_ptr()) as *const u8), ((b"wma_set_mcc_channel_time_latency\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    return wmi_unified_set_mcc_channel_time_latency_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), chan1_freq, mcc_channel_time_latency);
}

// source line 1197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_mcc_channel_time_quota(mut wma: *mut t_wma_handle, mut adapter_1_chan_number: u32, mut adapter_1_quota: u32, mut adapter_2_chan_number: u32, mut band_1: u8, mut band_2: u8) -> u32 {
    let mut mcc_adapt_sch: bool = ((0 as i32)) != 0;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut chan1_freq: u32 = 0 as u32;
    let mut chan2_freq: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL wma ptr. Exiting\0".as_ptr()) as *const u8), ((b"wma_set_mcc_channel_time_quota\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_set_mcc_channel_time_quota\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    if (!((lim_is_in_mcc(mac)) != 0)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"MCC is not active. Exiting\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    chan1_freq = wlan_reg_chan_band_to_freq((*(wma)).pdev, ((adapter_1_chan_number) as u8), (((((1 as u64)) << ((((band_1) as i32)) as u32))) as u8));
    chan2_freq = wlan_reg_chan_band_to_freq((*(wma)).pdev, ((adapter_2_chan_number) as u8), (((((1 as u64)) << ((((band_2) as i32)) as u32))) as u8));
    if ((policy_mgr_get_dynamic_mcc_adaptive_sch((*(mac)).psoc, (((&raw mut (mcc_adapt_sch))) as *mut bool))) == ((0 as u32))) {
        if mcc_adapt_sch {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Can't set channel quota while MCC_ADAPTIVE_SCHED is enabled. Exit\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve WNI_CFG_ENABLE_MCC_ADAPTIVE_SCHED. Exit\0".as_ptr()) as *const u8), ((b"wma_set_mcc_channel_time_quota\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    return wmi_unified_set_mcc_channel_time_quota_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), chan1_freq, adapter_1_quota, chan2_freq);
}

// source line 1256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_rate_update_indicate(mut wma: *mut t_wma_handle, mut pRateUpdateParams: *mut sSirRateUpdateInd) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut vdev_id: u8 = 0 as u8;
    let mut mbpsx10_rate: i32 = 0 as i32;
    let mut paramid: u32 = 0 as u32;
    let mut rate: u8 = 0 as u8;
    let mut short_gi: u32 = 0 as u32;
    let mut rate_flag: u32 = 0 as u32;
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut status: u32 = 0 as u32;
    let mut setparam: [dev_set_param; 2] = core::mem::zeroed::<[dev_set_param; 2]>();
    let mut index: u8 = 0 as u8;
    '__lbl_error: {
        ret = (0 as i32);
        vdev_id = (0 as u8);
        mbpsx10_rate = ((1 as i32)).wrapping_neg();
        rate = (0 as u8);
        intr = (*(wma)).interfaces;
        setparam = core::mem::zeroed::<[dev_set_param; 2]>();
        index = (0 as u8);
        if (wma_find_vdev_id_by_addr(wma, (((&raw mut ((*(pRateUpdateParams)).bssid).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev handle is invalid for %pM\0".as_ptr()) as *const u8), ((b"wma_process_rate_update_indicate\0".as_ptr()) as *const u8), (((&raw mut ((*(pRateUpdateParams)).bssid).bytes)) as *mut u8));
            __qdf_mem_free(((pRateUpdateParams) as *mut core::ffi::c_void));
            return (((4 as i32)) as u32);
        }
        short_gi = (((*(intr).wrapping_offset((vdev_id) as isize))).config).shortgi;
        status = wma_get_vdev_rate_flag(((*(intr).wrapping_offset((vdev_id) as isize))).vdev, (((&raw mut (rate_flag))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get rate_flag for VDEV_%d\0".as_ptr()) as *const u8), ((b"wma_process_rate_update_indicate\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            __qdf_mem_free(((pRateUpdateParams) as *mut core::ffi::c_void));
            return (((4 as i32)) as u32);
        }
        if ((short_gi) == ((0 as u32))) {
            short_gi = (((if (((rate_flag) & ((((8 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
        }
        if (((*(pRateUpdateParams)).reliableMcastDataRateTxFlag) > ((0 as u32))) {
            mbpsx10_rate = (*(pRateUpdateParams)).reliableMcastDataRate;
            paramid = (((36 as i32)) as u32);
            if ((((*(pRateUpdateParams)).reliableMcastDataRateTxFlag) & ((((8 as i32)) as u32)))) != 0 {
                short_gi = (((1 as i32)) as u32);
            }
        } else {
            if (((*(pRateUpdateParams)).bcastDataRate) > (((1 as i32)).wrapping_neg())) {
                mbpsx10_rate = (*(pRateUpdateParams)).bcastDataRate;
                paramid = (((35 as i32)) as u32);
            } else {
                mbpsx10_rate = (((*(pRateUpdateParams)).mcastDataRate24GHz) as i32);
                paramid = (((36 as i32)) as u32);
                if ((((*(pRateUpdateParams)).mcastDataRate24GHzTxFlag) & ((((8 as i32)) as u32)))) != 0 {
                    short_gi = (((1 as i32)) as u32);
                }
            }
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"dev_id = %d, dev_type = %d, dev_mode = %d,\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((*(intr).wrapping_offset((vdev_id) as isize))).r#type, (*(pRateUpdateParams)).dev_mode);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"mac = %pM, config.shortgi = %d, rate_flags = 0x%x\0".as_ptr()) as *const u8), (((&raw mut ((*(pRateUpdateParams)).bssid).bytes)) as *mut u8), (((*(intr).wrapping_offset((vdev_id) as isize))).config).shortgi, rate_flag);
        ret = ((wma_encode_mc_rate(short_gi, (((*(intr).wrapping_offset((vdev_id) as isize))).config).chwidth, ((*(intr).wrapping_offset((vdev_id) as isize))).ch_freq, mbpsx10_rate, (*(pRateUpdateParams)).nss, (((&raw mut (rate))) as *mut u8))) as i32);
        if ((ret) != ((0 as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error, Invalid input rate value\0".as_ptr()) as *const u8), ((b"wma_process_rate_update_indicate\0".as_ptr()) as *const u8));
            __qdf_mem_free(((pRateUpdateParams) as *mut core::ffi::c_void));
            return ((ret) as u32);
        }
        ret = ((mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((28 as i32)) as u32), short_gi, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8))) as i32);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed at wmi_vdev_param_sgi\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ret = ((mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), paramid, ((rate) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8))) as i32);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed at paramid:%d\0".as_ptr()) as *const u8), paramid);
            break '__lbl_error;
        }
        ret = ((wma_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), vdev_id, (((&raw mut (setparam))) as *mut dev_set_param), index)) as i32);
        if (((0 as i32)) != (ret)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send vdev set params\0".as_ptr()) as *const u8));
        }
    } // label: error
    __qdf_mem_free(((pRateUpdateParams) as *mut core::ffi::c_void));
    return ((ret) as u32);
    0 as u32
}

// source line 1359
unsafe extern "C" fn wma_mgmt_tx_ack_comp_hdlr(mut wma_context: *mut core::ffi::c_void, mut netbuf: *mut sk_buff, mut status: i32) {
    let mut wma_handle: *mut t_wma_handle = ((wma_context) as *mut t_wma_handle);
    let mut pdev: *mut wlan_objmgr_pdev = (*(wma_handle)).pdev;
    let mut mgmt_params: wmi_mgmt_params = core::mem::zeroed::<wmi_mgmt_params>();
    let mut desc_id: u16 = 0 as u16;
    let mut vdev_id: u8 = 0 as u8;
    desc_id = (((((*((((((&raw mut (*(netbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m).mgmt_desc_id;
    vdev_id = mgmt_txrx_get_vdev_id(pdev, ((desc_id) as u32));
    (mgmt_params).vdev_id = vdev_id;
    mgmt_txrx_tx_completion_handler(pdev, ((desc_id) as u32), ((status) as u32), (((((&raw mut (mgmt_params))) as *mut wmi_mgmt_params)) as *mut core::ffi::c_void));
}

// source line 1386
unsafe extern "C" fn wma_mgmt_tx_dload_comp_hldr(mut wma_context: *mut core::ffi::c_void, mut netbuf: *mut sk_buff, mut status: i32) {
    let mut qdf_status: u32 = (0 as u32);
    let mut wma_handle: *mut t_wma_handle = ((wma_context) as *mut t_wma_handle);
    let mut mac_context: *mut core::ffi::c_void = (((*(wma_handle)).mac_context) as *mut core::ffi::c_void);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Tx Complete Status %d\0".as_ptr()) as *const u8), status);
    if (!(((*(wma_handle)).tx_frm_download_comp_cb).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tx Complete Cb not registered by umac\0".as_ptr()) as *const u8), ((b"wma_mgmt_tx_dload_comp_hldr\0".as_ptr()) as *const u8));
        return;
    }
    (((*(wma_handle)).tx_frm_download_comp_cb).unwrap_unchecked())(mac_context, netbuf, ((0 as i32)) != 0);
    (*(wma_handle)).tx_frm_download_comp_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>::None);
    qdf_status = qdf_event_set((((&raw mut (*(wma_handle)).tx_frm_download_comp_event)) as *mut qdf_evt));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Event Set failed - tx_frm_comp_event\0".as_ptr()) as *const u8), ((b"wma_mgmt_tx_dload_comp_hldr\0".as_ptr()) as *const u8));
    }
}

// source line 1421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_tx_attach(mut wma_handle: *mut t_wma_handle) -> u32 {
    let mut cds_handle: *mut cds_context = (((*(wma_handle)).cds_context) as *mut cds_context);
    let mut pdev_id: u8 = (0 as u8);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_tx_attach\0".as_ptr()) as *const u8));
    cdp_mgmt_tx_cb_set(((soc) as *mut cdp_soc_t), pdev_id, (0 as u8), Some(wma_mgmt_tx_dload_comp_hldr), Some(wma_mgmt_tx_ack_comp_hdlr), ((wma_handle) as *mut core::ffi::c_void));
    if cdp_cfg_get_peer_unmap_conf_support(((soc) as *mut cdp_soc_t)) {
        cdp_peer_unmap_sync_cb_set(((soc) as *mut cdp_soc_t), pdev_id, Some(wma_peer_unmap_conf_cb));
    }
    (*(wma_handle)).mac_context = (((*(cds_handle)).mac_context) as *mut mac_context);
    return (0 as u32);
}

// source line 1455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_tx_detach(mut wma_handle: *mut t_wma_handle) -> u32 {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_tx_detach\0".as_ptr()) as *const u8));
    let mut pdev_id: u8 = (0 as u8);
    if (!(!(soc).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((((pdev_id) as i32)) != ((255 as i32))) {
        cdp_mgmt_tx_cb_set(((soc) as *mut cdp_soc_t), pdev_id, (0 as u8), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, i32)>::None), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, i32)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    (*(wma_handle)).tx_frm_download_comp_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>::None);
    (*(wma_handle)).umac_data_ota_ack_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>::None);
    (*(wma_handle)).last_umac_data_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    return (0 as u32);
}

// source line 1484
unsafe extern "C" fn wma_process_vdev_tx_pause_evt(mut soc: *mut core::ffi::c_void, mut wma: *mut t_wma_handle, mut event: *mut wmi_tx_pause_event_fixed_param, mut vdev_id: u8) {
    if (((*(event)).action) == ((0 as u32))) {
        if (((*(event)).pause_type) == ((((9 as i32)) as u32))) {
            cdp_fc_vdev_pause(((soc) as *mut cdp_soc_t), vdev_id, (((1 as i32)) as u32), (*(event)).pause_type);
        } else {
            if (!((wma_vdev_get_pause_bitmap(vdev_id)) != 0)) {
                cdp_fc_vdev_pause(((soc) as *mut cdp_soc_t), vdev_id, (((1 as i32)) as u32), (*(event)).pause_type);
            }
            wma_vdev_set_pause_bit(vdev_id, (*(event)).pause_type);
        }
    } else {
        if (((*(event)).action) == ((((1 as i32)) as u32))) {
            if (((*(event)).pause_type) == ((((9 as i32)) as u32))) {
                cdp_fc_vdev_unpause(((soc) as *mut cdp_soc_t), vdev_id, (((1 as i32)) as u32), (*(event)).pause_type);
            } else {
                if (wma_vdev_get_pause_bitmap(vdev_id)) != 0 {
                    wma_vdev_clear_pause_bit(vdev_id, (*(event)).pause_type);
                    if (((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).pause_bitmap) != 0 {
                        return;
                    }
                    cdp_fc_vdev_unpause(((soc) as *mut cdp_soc_t), vdev_id, (((1 as i32)) as u32), (*(event)).pause_type);
                }
            }
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not Valid Action Type %d\0".as_ptr()) as *const u8), ((b"wma_process_vdev_tx_pause_evt\0".as_ptr()) as *const u8), (*(event)).action);
        }
    }
}

// source line 1539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mcc_vdev_tx_pause_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_TX_PAUSE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TX_PAUSE_EVENTID_param_tlvs);
    let mut wmi_event: *mut wmi_tx_pause_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tx_pause_event_fixed_param);
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev_map: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_mcc_vdev_tx_pause_evt_handler\0".as_ptr()) as *const u8));
    param_buf = ((event) as *mut WMI_TX_PAUSE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam event buffer\0".as_ptr()) as *const u8), ((b"wma_mcc_vdev_tx_pause_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ucfg_pmo_get_wow_bus_suspend((*(wma)).psoc) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Suspend is in progress: Pause/Unpause Tx is NoOp\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (!(!(soc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wmi_event = (*(param_buf)).fixed_param;
    vdev_map = (*(wmi_event)).vdev_map;
    {
        vdev_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_map) != ((0 as u32)))) && (((((vdev_id) as i32)) < ((((*(wma)).max_bssid) as i32)))))) { break '__kf_loop_1; }
            if (!((((vdev_map) & ((((1 as i32)) as u32)))) != 0)) {
            } else {
                if (!(!(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev).is_null())) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for %d\0".as_ptr()) as *const u8), ((b"wma_mcc_vdev_tx_pause_evt_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                    { let __old = vdev_map; let __nv = (__old >> (((1 as i32)) as u32)); vdev_map = __nv; __nv };
                    continue '__kf_loop_1;
                }
                wma_process_vdev_tx_pause_evt(soc, wma, wmi_event, vdev_id);
                __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id %d, pause_map 0x%x, pause type %d, action %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wma_vdev_get_pause_bitmap(vdev_id)) as i32), (*(wmi_event)).pause_type, (*(wmi_event)).action);
            }
            { let __old = vdev_map; let __nv = (__old >> (((1 as i32)) as u32)); vdev_map = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 1609
unsafe extern "C" fn wma_update_thermal_mitigation_to_fw(mut wma: *mut t_wma_handle, mut thermal_level: u8) -> u32 {
    let mut therm_data: thermal_mitigation_params = { let mut __init: thermal_mitigation_params = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    (therm_data).dc = (((100 as i32)) as u32);
    (therm_data).enable = (((1 as i32)) as u32);
    ((*((((&raw mut (therm_data).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).dcoffpercent = (((*((((&raw mut ((*(wma)).thermal_mgmt_info).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset((thermal_level) as isize))) as u32);
    ((*((((&raw mut (therm_data).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).priority = (0 as u32);
    (therm_data).num_thermal_conf = (((1 as i32)) as u8);
    return wmi_unified_thermal_mitigation_param_cmd_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (therm_data))) as *mut thermal_mitigation_params));
}

// source line 1650
unsafe extern "C" fn wma_update_thermal_cfg_to_fw(mut wma: *mut t_wma_handle) -> u32 {
    let mut thermal_params: t_thermal_cmd_params = { let mut __init: t_thermal_cmd_params = core::mem::zeroed();
__init.minTemp = (0 as u16);
__init };
    (thermal_params).minTemp = ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((0 as i32)) as isize))).minTempThreshold;
    (thermal_params).maxTemp = ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((0 as i32)) as isize))).maxTempThreshold;
    (thermal_params).thermalEnable = ((*(wma)).thermal_mgmt_info).thermalMgmtEnabled;
    (thermal_params).thermal_action = ((*(wma)).thermal_mgmt_info).thermal_action;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"TM sending to fw: min_temp %d max_temp %d enable %d act %d\0".as_ptr()) as *const u8), (((thermal_params).minTemp) as i32), (((thermal_params).maxTemp) as i32), (((thermal_params).thermalEnable) as i32), (thermal_params).thermal_action);
    return wma_set_thermal_mgmt(wma, thermal_params);
}

// source line 1683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_init_thermal_info(mut wma: *mut t_wma_handle, mut pThermalParams: *mut t_thermal_mgmt) -> u32 {
    let mut qdf_status: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    if (((!(!(wma).is_null()))) || ((!(!(pThermalParams).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TM Invalid input\0".as_ptr()) as *const u8), ((b"wma_process_init_thermal_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"TM enable %d period %d action %d\0".as_ptr()) as *const u8), (((*(pThermalParams)).thermalMgmtEnabled) as i32), (*(pThermalParams)).throttlePeriod, (*(pThermalParams)).thermal_action);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Throttle Duty Cycle Level in percentage:\n0 %d\n1 %d\n2 %d\n3 %d\n4 %d\n5 %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(pThermalParams)).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(pThermalParams)).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(pThermalParams)).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(pThermalParams)).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(pThermalParams)).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(pThermalParams)).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
    ((*(wma)).thermal_mgmt_info).thermalMgmtEnabled = (*(pThermalParams)).thermalMgmtEnabled;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((0 as i32)) as isize))).minTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((0 as i32)) as isize))).minTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((0 as i32)) as isize))).maxTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((0 as i32)) as isize))).maxTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((1 as i32)) as isize))).minTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((1 as i32)) as isize))).minTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((1 as i32)) as isize))).maxTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((1 as i32)) as isize))).maxTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((2 as i32)) as isize))).minTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((2 as i32)) as isize))).minTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((2 as i32)) as isize))).maxTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((2 as i32)) as isize))).maxTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((3 as i32)) as isize))).minTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((3 as i32)) as isize))).minTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((3 as i32)) as isize))).maxTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((3 as i32)) as isize))).maxTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((4 as i32)) as isize))).minTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((4 as i32)) as isize))).minTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((4 as i32)) as isize))).maxTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((4 as i32)) as isize))).maxTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((5 as i32)) as isize))).minTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((5 as i32)) as isize))).minTempThreshold;
    ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((5 as i32)) as isize))).maxTempThreshold = ((*((((&raw mut (*(pThermalParams)).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((5 as i32)) as isize))).maxTempThreshold;
    ((*(wma)).thermal_mgmt_info).thermalCurrLevel = (0 as u8);
    ((*(wma)).thermal_mgmt_info).thermal_action = (*(pThermalParams)).thermal_action;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"TM level min max:\n0 %d   %d\n1 %d   %d\n2 %d   %d\n3 %d   %d\n4 %d   %d\n5 %d   %d\0".as_ptr()) as *const u8), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((0 as i32)) as isize))).minTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((0 as i32)) as isize))).maxTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((1 as i32)) as isize))).minTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((1 as i32)) as isize))).maxTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((2 as i32)) as isize))).minTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((2 as i32)) as isize))).maxTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((3 as i32)) as isize))).minTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((3 as i32)) as isize))).maxTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((4 as i32)) as isize))).minTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((4 as i32)) as isize))).maxTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((5 as i32)) as isize))).minTempThreshold) as i32), ((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset(((5 as i32)) as isize))).maxTempThreshold) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(wma)).thermal_mgmt_info).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(pThermalParams)).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
    if (((*(wma)).thermal_mgmt_info).thermalMgmtEnabled) != 0 {
        if (!((*(wma)).fw_therm_throt_support)) {
            cdp_throttle_init_period(((__cds_get_context((((71 as i32)) as u32), ((b"wma_process_init_thermal_info\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8), (((*(pThermalParams)).throttlePeriod) as i32), (((((((&raw mut (*(pThermalParams)).throttle_duty_cycle_tbl)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        } else {
            qdf_status = wma_update_thermal_mitigation_to_fw(wma, (0 as u8));
            if (((0 as u32)) != (qdf_status)) {
                return qdf_status;
            }
        }
        qdf_status = wma_update_thermal_cfg_to_fw(wma);
    }
    return qdf_status;
}

// source line 1794
unsafe extern "C" fn wma_set_thermal_level_ind(mut level: u8) {
    let mut qdf_status: u32 = (0 as u32);
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Thermal level: %d\0".as_ptr()) as *const u8), ((b"wma_set_thermal_level_ind\0".as_ptr()) as *const u8), ((level) as i32));
    (sme_msg).r#type = (((5237 as i32)) as u16);
    (sme_msg).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (sme_msg).bodyval = ((level) as u32);
    qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (1807 as i32), ((b"wma_set_thermal_level_ind\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to post set thermal level ind msg\0".as_ptr()) as *const u8), ((b"wma_set_thermal_level_ind\0".as_ptr()) as *const u8));
    }
}

// source line 1823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_set_thermal_level(mut wma: *mut t_wma_handle, mut thermal_level: u8) -> u32 {
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TM Invalid input\0".as_ptr()) as *const u8), ((b"wma_process_set_thermal_level\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"TM set level %d\0".as_ptr()) as *const u8), ((thermal_level) as i32));
    if (!((((*(wma)).thermal_mgmt_info).thermalMgmtEnabled) != 0)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Thermal mgmt is not enabled, ignoring set level command\0".as_ptr()) as *const u8), ((b"wma_process_set_thermal_level\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((thermal_level) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid thermal level set %d\0".as_ptr()) as *const u8), ((b"wma_process_set_thermal_level\0".as_ptr()) as *const u8), ((thermal_level) as i32));
        return (((16 as i32)) as u32);
    }
    if ((((thermal_level) as i32)) == (((((*(wma)).thermal_mgmt_info).thermalCurrLevel) as i32))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Current level %d is same as the set level, ignoring\0".as_ptr()) as *const u8), ((((*(wma)).thermal_mgmt_info).thermalCurrLevel) as i32));
        return (0 as u32);
    }
    ((*(wma)).thermal_mgmt_info).thermalCurrLevel = thermal_level;
    cdp_throttle_set_level(((__cds_get_context((((71 as i32)) as u32), ((b"wma_process_set_thermal_level\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8), ((thermal_level) as i32));
    wma_set_thermal_level_ind(thermal_level);
    return (0 as u32);
}

// source line 1872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_thermal_mgmt(mut wma_handle: *mut t_wma_handle, mut thermal_info: t_thermal_cmd_params) -> u32 {
    let mut mgmt_thermal_info: thermal_cmd_params = { let mut __init: thermal_cmd_params = core::mem::zeroed();
__init.min_temp = (0 as u16);
__init };
    if (!(!(wma_handle).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"wma_set_thermal_mgmt\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    (mgmt_thermal_info).min_temp = (thermal_info).minTemp;
    (mgmt_thermal_info).max_temp = (thermal_info).maxTemp;
    (mgmt_thermal_info).thermal_enable = (thermal_info).thermalEnable;
    (mgmt_thermal_info).thermal_action = (thermal_info).thermal_action;
    return wmi_unified_set_thermal_mgmt_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((&raw mut (mgmt_thermal_info))) as *mut thermal_cmd_params));
}

// source line 1902
unsafe extern "C" fn wma_thermal_mgmt_get_level(mut handle: *mut core::ffi::c_void, mut temp: u32) -> u8 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut i: i32 = 0 as i32;
    let mut level: u8 = (({ let __v: i32 = ((((*(wma)).thermal_mgmt_info).thermalCurrLevel) as i32); i = __v; __v }) as u8);
    '__kf_loop_1: while ((((temp) < (((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset((i) as isize))).minTempThreshold) as u32)))) && (((i) > ((0 as i32))))) {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        level = ((i) as u8);
    }
    i = ((((*(wma)).thermal_mgmt_info).thermalCurrLevel) as i32);
    '__kf_loop_2: while ((((temp) > (((((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset((i) as isize))).maxTempThreshold) as u32)))) && (((i) < ((5 as i32))))) {
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        level = ((i) as u8);
    }
    qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Change thermal level from %d -> %d\0".as_ptr()) as *const u8), ((b"wma_thermal_mgmt_get_level\0".as_ptr()) as *const u8), ((((*(wma)).thermal_mgmt_info).thermalCurrLevel) as i32), ((level) as i32));
    return level;
}

// source line 1935
unsafe extern "C" fn wma_thermal_level_to_host(mut level: u8) -> u32 {
    match ((((level) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 | 2 | 3 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_thermal_mgmt_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut tm_event: *mut wmi_thermal_mgmt_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_thermal_mgmt_event_fixed_param);
    let mut thermal_level: u8 = 0 as u8;
    let mut thermal_params: t_thermal_cmd_params = { let mut __init: t_thermal_cmd_params = core::mem::zeroed();
__init.minTemp = (0 as u16);
__init };
    let mut param_buf: *mut WMI_THERMAL_MGMT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_THERMAL_MGMT_EVENTID_param_tlvs);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut info: thermal_throttle_info = { let mut __init: thermal_throttle_info = core::mem::zeroed();
__init.temperature = (0 as u32);
__init };
    if (((!(!(event).is_null()))) || ((!(!(handle).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid thermal mitigation event buffer\0".as_ptr()) as *const u8), ((b"wma_thermal_mgmt_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wma = ((handle) as *mut t_wma_handle);
    if (__wma_validate_handle(wma, ((b"wma_thermal_mgmt_evt_handler\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    psoc = (*(wma)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"wma_thermal_mgmt_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((event) as *mut WMI_THERMAL_MGMT_EVENTID_param_tlvs);
    if (!((((*(wma)).thermal_mgmt_info).thermalMgmtEnabled) != 0)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Thermal mgmt is not enabled, ignoring event\0".as_ptr()) as *const u8), ((b"wma_thermal_mgmt_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    tm_event = (*(param_buf)).fixed_param;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Thermal mgmt event received with temperature %d\0".as_ptr()) as *const u8), (*(tm_event)).temperature_degreeC);
    thermal_level = wma_thermal_mgmt_get_level(handle, (*(tm_event)).temperature_degreeC);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Thermal mgmt level  %d\0".as_ptr()) as *const u8), ((thermal_level) as i32));
    if ((((thermal_level) as i32)) == (((((*(wma)).thermal_mgmt_info).thermalCurrLevel) as i32))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Current level %d is same as the set level, ignoring\0".as_ptr()) as *const u8), ((((*(wma)).thermal_mgmt_info).thermalCurrLevel) as i32));
        return (0 as i32);
    }
    ((*(wma)).thermal_mgmt_info).thermalCurrLevel = thermal_level;
    (info).level = wma_thermal_level_to_host(thermal_level);
    target_if_fwol_notify_thermal_throttle(psoc, (((&raw mut (info))) as *mut thermal_throttle_info));
    if (!((*(wma)).fw_therm_throt_support)) {
        cdp_throttle_set_level(((__cds_get_context((((71 as i32)) as u32), ((b"wma_thermal_mgmt_evt_handler\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8), ((thermal_level) as i32));
    }
    wma_set_thermal_level_ind(thermal_level);
    if (*(wma)).fw_therm_throt_support {
        if (((0 as u32)) != (wma_update_thermal_mitigation_to_fw(wma, thermal_level))) {
            return (16 as i32);
        }
    }
    (thermal_params).minTemp = ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset((thermal_level) as isize))).minTempThreshold;
    (thermal_params).maxTemp = ((*((((&raw mut ((*(wma)).thermal_mgmt_info).thermalLevels)) as *mut t_thermal_level_info)).wrapping_offset((thermal_level) as isize))).maxTempThreshold;
    (thermal_params).thermalEnable = ((*(wma)).thermal_mgmt_info).thermalMgmtEnabled;
    (thermal_params).thermal_action = ((*(wma)).thermal_mgmt_info).thermal_action;
    if (((0 as u32)) != (wma_set_thermal_mgmt(wma, thermal_params))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not send thermal mgmt command to the firmware!\0".as_ptr()) as *const u8), ((b"wma_thermal_mgmt_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2058
unsafe extern "C" fn wma_decap_to_8023(mut msdu: *mut sk_buff, mut info: *mut wma_decap_info_t) {
    let mut llc_hdr: *mut llc_snap_hdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llc_snap_hdr_t);
    let mut ether_type: u16 = 0 as u16;
    let mut l2_hdr_space: u16 = 0 as u16;
    let mut wh: *mut ieee80211_qosframe_addr4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_qosframe_addr4);
    let mut local_buf: [u8; 14] = core::mem::zeroed::<[u8; 14]>();
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ethr_hdr: *mut ethernet_hdr_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ethernet_hdr_t);
    buf = qdf_nbuf_data(msdu);
    llc_hdr = ((buf) as *mut llc_snap_hdr_t);
    ether_type = (((((((((*((((&raw mut (*(llc_hdr)).ethertype)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (*(llc_hdr)).ethertype)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16);
    l2_hdr_space = (0 as u16);
    if (((((((((*(llc_hdr)).dsap) as i32)) == ((170 as i32)))) && ((((((*(llc_hdr)).ssap) as i32)) == ((170 as i32)))))) && ((((((*(llc_hdr)).cntl) as i32)) == ((3 as i32))))) {
        if (((((((((*((((&raw mut (*(llc_hdr)).org_code)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32)))) && ((((((*((((&raw mut (*(llc_hdr)).org_code)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32)))))) && ((((((*((((&raw mut (*(llc_hdr)).org_code)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((248 as i32))))) {
            { let __old = l2_hdr_space; let __nv = __old.wrapping_add((((8u64)) as u16)); l2_hdr_space = __nv; __nv };
            llc_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llc_snap_hdr_t);
        } else {
            if (((((((((*((((&raw mut (*(llc_hdr)).org_code)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32)))) && ((((((*((((&raw mut (*(llc_hdr)).org_code)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32)))))) && ((((((*((((&raw mut (*(llc_hdr)).org_code)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))))) {
                if (!(((((((ether_type) as i32)) == ((33011 as i32)))) || (((((ether_type) as i32)) == ((33079 as i32))))))) {
                    { let __old = l2_hdr_space; let __nv = __old.wrapping_add((((8u64)) as u16)); l2_hdr_space = __nv; __nv };
                    llc_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llc_snap_hdr_t);
                }
            }
        }
    }
    if ((((l2_hdr_space) as u64)) > ((14u64))) {
        buf = qdf_nbuf_pull_head(msdu, ((((l2_hdr_space) as u64)).wrapping_sub((14u64))));
    } else {
        if ((((l2_hdr_space) as u64)) < ((14u64))) {
            buf = qdf_nbuf_push_head(msdu, (((14u64)).wrapping_sub(((l2_hdr_space) as u64))));
        }
    }
    wh = (((((&raw mut (*(info)).hdr)) as *mut u8)) as *mut ieee80211_qosframe_addr4);
    ethr_hdr = (((((&raw mut (local_buf))) as *mut u8)) as *mut ethernet_hdr_t);
    match (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))) as i128) {
        0 => '__kf_sw_1: {
            qdf_mem_copy((((((&raw mut (*(ethr_hdr)).dest_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(ethr_hdr)).src_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            qdf_mem_copy((((((&raw mut (*(ethr_hdr)).dest_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr3)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(ethr_hdr)).src_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_mem_copy((((((&raw mut (*(ethr_hdr)).dest_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(ethr_hdr)).src_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr3)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_mem_copy((((((&raw mut (*(ethr_hdr)).dest_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr3)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(ethr_hdr)).src_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr4)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    if (!(!(llc_hdr).is_null())) {
        (*((((&raw mut (*(ethr_hdr)).ethertype)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((((ether_type) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
        (*((((&raw mut (*(ethr_hdr)).ethertype)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((ether_type) as i32)) & ((255 as i32)))) as u8);
    } else {
        let mut pktlen: u32 = ((((qdf_nbuf_len(msdu)).wrapping_sub((2u64)))) as u32);
        ether_type = ((pktlen) as u16);
        ether_type = ((((qdf_nbuf_len(msdu)).wrapping_sub((14u64)))) as u16);
        (*((((&raw mut (*(ethr_hdr)).ethertype)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((((ether_type) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
        (*((((&raw mut (*(ethr_hdr)).ethertype)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((ether_type) as i32)) & ((255 as i32)))) as u8);
    }
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), ((ethr_hdr) as *const core::ffi::c_void), (((14u64)) as u32));
}

// source line 2144
unsafe extern "C" fn wma_ieee80211_hdrsize(mut data: *const core::ffi::c_void) -> i32 {
    let mut wh: *const ieee80211_frame = ((data) as *const ieee80211_frame);
    let mut size: i32 = (((24u64)) as i32);
    if (((((((*((((&raw const (*(wh)).i_fc)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))) == ((3 as i32))) {
        { let __old = size; let __nv = __old.wrapping_add((6 as i32)); size = __nv; __nv };
    }
    if (((((((*((((&raw const (*(wh)).i_fc)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((140 as i32)))) == ((136 as i32))) {
        { let __old = size; let __nv = __old.wrapping_add((((2u64)) as i32)); size = __nv; __nv };
    }
    return size;
}

// source line 2190
unsafe extern "C" fn wma_update_tx_send_params(mut tx_param: *mut tx_send_params, mut rid: u32) {
    let mut preamble: u8 = (0 as u8);
    let mut nss: u8 = (0 as u8);
    let mut rix: u8 = (0 as u8);
    preamble = (((*((((&raw mut (rate_pream))) as *mut u32)).wrapping_offset((rid) as isize))) as u8);
    rix = (((*((((&raw mut (rate_mcs))) as *mut u32)).wrapping_offset((rid) as isize))) as u8);
    tx_send_params::__bf_set_mcs_mask(((tx_param) as *mut tx_send_params), (((((1 as i32)) << ((((rix) as i32)) as u32))) as u32));
    tx_send_params::__bf_set_nss_mask(((tx_param) as *mut tx_send_params), (((((1 as i32)) << ((((nss) as i32)) as u32))) as u32));
    tx_send_params::__bf_set_preamble_type(((tx_param) as *mut tx_send_params), (((((1 as i32)) << ((((preamble) as i32)) as u32))) as u32));
    tx_send_params::__bf_set_frame_type(((tx_param) as *mut tx_send_params), (0 as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"rate_id: %d, mcs: %0x, nss: %0x, preamble: %0x\0".as_ptr()) as *const u8), rid, ((tx_send_params::__bf_get_mcs_mask(((tx_param) as *const tx_send_params))) as i32), ((tx_send_params::__bf_get_nss_mask(((tx_param) as *const tx_send_params))) as i32), ((tx_send_params::__bf_get_preamble_type(((tx_param) as *const tx_send_params))) as i32));
}

// source line 2221
unsafe extern "C" fn wma_is_mlo_link_agnostic(mut vdev: *mut wlan_objmgr_vdev, mut dest_addr: *mut u8, mut frmType: u32, mut subType: u8, mut action: u16) -> bool {
    let mut mlo_link_agnostic: bool = false;
    '__lbl_end: {
        mlo_link_agnostic = ((0 as i32)) != 0;
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            break '__lbl_end;
        }
        if ((wlan_vdev_mlme_is_active(vdev)) != ((0 as u32))) {
            break '__lbl_end;
        }
        if ((((((((((((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) && ((((wlan_get_mlo_link_agnostic_flag(vdev, dest_addr)) as i32)) != 0))) && (((frmType) == ((((3 as i32)) as u32)))))) && (((((subType) as i32)) != ((4 as i32)))))) && (((((subType) as i32)) != ((11 as i32)))))) && (((((action) as i32)) != ((1038 as i32)))))) && (((((action) as i32)) != ((769 as i32))))) {
            mlo_link_agnostic = ((1 as i32)) != 0;
        }
        if ((((((((((((((((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))) && ((((wlan_get_mlo_link_agnostic_flag(vdev, dest_addr)) as i32)) != 0))) && (((frmType) == ((((3 as i32)) as u32)))))) && (((((subType) as i32)) != ((5 as i32)))))) && (((((subType) as i32)) != ((11 as i32)))))) && (((((subType) as i32)) != ((1 as i32)))))) && (((((subType) as i32)) != ((3 as i32)))))) && (((((action) as i32)) != ((769 as i32))))) {
            mlo_link_agnostic = ((1 as i32)) != 0;
        }
    } // label: end
    return mlo_link_agnostic;
    false
}

// source line 2257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_tx_packet(mut wma_context: *mut core::ffi::c_void, mut tx_frame: *mut core::ffi::c_void, mut frmLen: u16, mut frmType: u32, mut txDir: u32, mut tid: u8, mut tx_frm_download_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>, mut pData: *mut core::ffi::c_void, mut tx_frm_ota_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>, mut tx_flag: u8, mut vdev_id: u8, mut tdls_flag: bool, mut channel_freq: u16, mut rid: u32, mut peer_rssi: i8, mut action: u16) -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut status: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut is_high_latency: i32 = 0 as i32;
    let mut is_wmi_mgmt_tx: bool = false;
    let mut tx_frm_index: u32 = 0 as u32;
    let mut pFc: *mut sSirMacFrameCtl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacFrameCtl);
    let mut use_6mbps: u8 = 0 as u8;
    let mut downld_comp_required: u8 = 0 as u8;
    let mut chanfreq: u16 = 0 as u16;
    let mut pFrame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pPacket: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut newFrmLen: u16 = 0 as u16;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut mHdr: *mut sSirMacMgmtHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacMgmtHdr);
    let mut mgmt_param: wmi_mgmt_params = core::mem::zeroed::<wmi_mgmt_params>();
    let mut ctrl_pdev: *mut cdp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_cfg);
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mac_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut mld_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_5g: bool = false;
    let mut pdev_id: u8 = 0 as u8;
    let mut wh__1: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut mic_len: u8 = 0 as u8;
    let mut hdr_len: u8 = 0 as u8;
    let mut pdev_id__2: u8 = 0 as u8;
    let mut mmie_size: u16 = 0 as u16;
    let mut mgmtcipherset: i32 = 0 as i32;
    let mut adjusted_tsf_le: u64 = 0 as u64;
    let mut wh__3: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut ret: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut decap_info: wma_decap_info_t = core::mem::zeroed::<wma_decap_info_t>();
    let mut wh__4: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut curr_timestamp: u64 = 0 as u64;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut rem: u32 = 0 as u32;
    '__lbl_error: {
        wma_handle = ((wma_context) as *mut t_wma_handle);
        qdf_status = (0 as u32);
        is_wmi_mgmt_tx = ((0 as i32)) != 0;
        tx_frm_index = (0 as u32);
        pFc = ((qdf_nbuf_data(((tx_frame) as *mut sk_buff))) as *mut sSirMacFrameCtl);
        use_6mbps = (0 as u8);
        downld_comp_required = (0 as u8);
        pFrame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        pPacket = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        newFrmLen = (0 as u16);
        mgmt_param = { let mut __init: wmi_mgmt_params = core::mem::zeroed();
__init.tx_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        mld_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        is_5g = ((0 as i32)) != 0;
        if (__wma_validate_handle(wma_handle, ((b"wma_tx_packet\0".as_ptr()) as *const u8))) != 0 {
            cds_packet_free(tx_frame);
            return (((16 as i32)) as u32);
        }
        if ((((vdev_id) as i32)) >= ((((*(wma_handle)).max_bssid) as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx packet with invalid vdev_id :%d\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
        iface = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
        if (!(!(soc).is_null())) {
            cds_packet_free(tx_frame);
            return (((16 as i32)) as u32);
        }
        cdp_hl_tdls_flag_reset(((soc) as *mut cdp_soc_t), vdev_id, ((0 as i32)) != 0);
        if ((frmType) >= ((((7 as i32)) as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Frame Type Fail to send Frame\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
            cds_packet_free(tx_frame);
            return (((16 as i32)) as u32);
        }
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_tx_packet\0".as_ptr()) as *const u8))) as *mut mac_context);
        if (!(!(mac).is_null())) {
            cds_packet_free(tx_frame);
            return (((16 as i32)) as u32);
        }
        if (!(((((frmType) == ((((3 as i32)) as u32)))) || (((frmType) == ((((5 as i32)) as u32))))))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Support to send other frames except 802.11 Mgmt/Data\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
            cds_packet_free(tx_frame);
            return (((16 as i32)) as u32);
        }
        if ((((((((((*(iface)).rmfEnabled) as i32)) != 0) || ((((((tx_flag) as i32)) & ((32 as i32)))) != 0))) && (((frmType) == ((((3 as i32)) as u32)))))) && (((((((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((10 as i32)))) || (((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((12 as i32)))))) || (((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((13 as i32))))))) {
            wh__1 = ((qdf_nbuf_data(((tx_frame) as *mut sk_buff))) as *mut ieee80211_frame);
            if (((!((((((((((((((((*((((&raw mut (*(wh__1)).i_addr1)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(wh__1)).i_addr1)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh__1)).i_addr1)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh__1)).i_addr1)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh__1)).i_addr1)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh__1)).i_addr1)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))))) && ((!(((((((*((((&raw mut (*(wh__1)).i_addr1)) as *mut u8)))) as i32)) & ((1 as i32)))) != 0)))) {
                if (sSirMacFrameCtl::__bf_get_wep(((pFc) as *const sSirMacFrameCtl))) != 0 {
                    if (((((*(iface)).r#type) == ((((7 as i32)) as u32)))) && ((((((tx_flag) as i32)) & ((32 as i32)))) != 0)) {
                        hdr_len = (((8 as i32)) as u8);
                        mic_len = (((8 as i32)) as u8);
                    } else {
                        pdev_id__2 = wlan_objmgr_pdev_get_pdev_id((*(wma_handle)).pdev);
                        qdf_status = mlme_get_peer_mic_len((*(wma_handle)).psoc, pdev_id__2, (((&raw mut (*(wh__1)).i_addr1)) as *mut u8), (((&raw mut (mic_len))) as *mut u8), (((&raw mut (hdr_len))) as *mut u8));
                        if (((0 as u32)) != (qdf_status)) {
                            cds_packet_free(tx_frame);
                            break '__lbl_error;
                        }
                    }
                    newFrmLen = ((((((((frmLen) as i32)).wrapping_add(((hdr_len) as i32)))).wrapping_add(((mic_len) as i32)))) as u16);
                    qdf_status = cds_packet_alloc(newFrmLen, (((((&raw mut (pFrame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (pPacket))) as *mut *mut core::ffi::c_void));
                    if (!((((0 as u32)) == (qdf_status)))) {
                        qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to allocate %d bytes for RMF status code (%x)\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8), ((newFrmLen) as i32), qdf_status);
                        cds_packet_free(tx_frame);
                        break '__lbl_error;
                    }
                    qdf_mem_zero(((pFrame) as *mut core::ffi::c_void), ((newFrmLen) as u32));
                    qdf_mem_copy(((pFrame) as *mut core::ffi::c_void), ((wh__1) as *const core::ffi::c_void), (((24u64)) as u32));
                    qdf_mem_copy(((((pFrame).wrapping_offset(((24u64)) as isize)).wrapping_offset((((hdr_len) as i32)) as isize)) as *mut core::ffi::c_void), (((((pData) as *mut u8).wrapping_offset(((24u64)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((((frmLen) as u64)).wrapping_sub((24u64)))) as u32));
                    cds_packet_free(tx_frame);
                    tx_frame = pPacket;
                    pData = ((pFrame) as *mut core::ffi::c_void);
                    frmLen = newFrmLen;
                    pFc = ((qdf_nbuf_data(((tx_frame) as *mut sk_buff))) as *mut sSirMacFrameCtl);
                }
            } else {
                mgmtcipherset = wlan_crypto_get_param((*(iface)).vdev, (((3 as i32)) as u32));
                if ((mgmtcipherset) <= ((0 as i32))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key cipher %d\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8), mgmtcipherset);
                    cds_packet_free(tx_frame);
                    return ((((22 as i32)).wrapping_neg()) as u32);
                }
                if (((mgmtcipherset) & ((64 as i32)))) != 0 {
                    mmie_size = ((cds_get_mmie_size()) as u16);
                } else {
                    mmie_size = ((cds_get_gmac_mmie_size()) as u16);
                }
                newFrmLen = ((((((frmLen) as i32)).wrapping_add(((mmie_size) as i32)))) as u16);
                qdf_status = cds_packet_alloc(newFrmLen, (((((&raw mut (pFrame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (pPacket))) as *mut *mut core::ffi::c_void));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to allocate %d bytes for RMF status code (%x)\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8), ((newFrmLen) as i32), qdf_status);
                    cds_packet_free(tx_frame);
                    break '__lbl_error;
                }
                qdf_mem_zero(((pFrame) as *mut core::ffi::c_void), ((newFrmLen) as u32));
                qdf_mem_copy(((pFrame) as *mut core::ffi::c_void), ((wh__1) as *const core::ffi::c_void), (((24u64)) as u32));
                qdf_mem_copy((((pFrame).wrapping_offset(((24u64)) as isize)) as *mut core::ffi::c_void), (((((pData) as *mut u8).wrapping_offset(((24u64)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((((((frmLen) as u64)).wrapping_sub((24u64)))) as u32));
                if (!(!(wlan_crypto_add_mmie((*(iface)).vdev, pFrame, ((frmLen) as u32))).is_null())) {
                    qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to attach MMIE\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
                    cds_packet_free(tx_frame);
                    cds_packet_free(pPacket);
                    break '__lbl_error;
                }
                cds_packet_free(tx_frame);
                tx_frame = pPacket;
                pData = ((pFrame) as *mut core::ffi::c_void);
                frmLen = newFrmLen;
                pFc = ((qdf_nbuf_data(((tx_frame) as *mut sk_buff))) as *mut sSirMacFrameCtl);
            }
            __anon_rec_45135910445a::__bf_set_bi_map((((&raw mut (((((*((((((&raw mut (*(((tx_frame) as *mut sk_buff))).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m).dma_option)) as *mut __anon_rec_45135910445a), (((1 as i32)) as u8));
        }
        mHdr = ((qdf_nbuf_data(((tx_frame) as *mut sk_buff))) as *mut sSirMacMgmtHdr);
        if ((((frmType) == ((((3 as i32)) as u32)))) && (((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((5 as i32))))) {
            wh__3 = ((qdf_nbuf_data(((tx_frame) as *mut sk_buff))) as *mut ieee80211_frame);
            adjusted_tsf_le = (((0 as u64)).wrapping_sub(((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).tsfadjust));
            memcpy(((((((((wh__3).wrapping_offset(((1 as i32)) as isize))) as *mut ieee80211_frame)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (adjusted_tsf_le))) as *mut u64)) as *const core::ffi::c_void), (8u64));
        }
        if ((frmType) == ((((5 as i32)) as u32))) {
            skb = ((tx_frame) as *mut sk_buff);
            wh__4 = ((qdf_nbuf_data(skb)) as *mut ieee80211_frame);
            curr_timestamp = qdf_mc_timer_get_system_ticks();
            if (tx_frm_ota_comp_cb).is_some() {
                if ((*(wma_handle)).umac_data_ota_ack_cb).is_some() {
                    if ((curr_timestamp) >= ((((*(wma_handle)).last_umac_data_ota_timestamp).wrapping_add((((200 as i32)) as u64))))) {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Tx Ack for last data frame for more than 2 secs, allow Tx of current data frame\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
                    } else {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Already one Data pending for Ack, reject Tx of data frame\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
                        cds_packet_free(tx_frame);
                        return (((16 as i32)) as u32);
                    }
                }
            } else {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Ack Complete Cb. Don't Allow\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
                cds_packet_free(tx_frame);
                return (((16 as i32)) as u32);
            }
            (decap_info).hdr_len = wma_ieee80211_hdrsize(((wh__4) as *const core::ffi::c_void));
            qdf_mem_copy((((((&raw mut (decap_info).hdr)) as *mut u8)) as *mut core::ffi::c_void), ((wh__4) as *const core::ffi::c_void), (((decap_info).hdr_len) as u32));
            qdf_nbuf_pull_head(skb, (((decap_info).hdr_len) as u64));
            wma_decap_to_8023(skb, (((&raw mut (decap_info))) as *mut wma_decap_info_t));
            qdf_mem_zero((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut core::ffi::c_void), (((48u64)) as u32));
            (*(skb)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            (*(wma_handle)).umac_data_ota_ack_cb = tx_frm_ota_comp_cb;
            (*(wma_handle)).last_umac_data_ota_timestamp = curr_timestamp;
            (*(wma_handle)).last_umac_data_nbuf = skb;
            cdp_hl_tdls_flag_reset(((soc) as *mut cdp_soc_t), vdev_id, tdls_flag);
            ret = cdp_tx_non_std(((soc) as *mut cdp_soc_t), vdev_id, (((32 as i32)) as u32), skb);
            cdp_hl_tdls_flag_reset(((soc) as *mut cdp_soc_t), vdev_id, ((0 as i32)) != 0);
            if !(ret).is_null() {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TxRx Rejected. Fail to do Tx\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
                if (tx_frm_download_comp_cb).is_some() {
                    ((tx_frm_download_comp_cb).unwrap_unchecked())((((*(wma_handle)).mac_context) as *mut core::ffi::c_void), ((tx_frame) as *mut sk_buff), ((1 as i32)) != 0);
                }
                (*(wma_handle)).umac_data_ota_ack_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>::None);
                (*(wma_handle)).last_umac_data_nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                return (((16 as i32)) as u32);
            }
            if (tx_frm_download_comp_cb).is_some() {
                ((tx_frm_download_comp_cb).unwrap_unchecked())((((*(wma_handle)).mac_context) as *mut core::ffi::c_void), ((tx_frame) as *mut sk_buff), ((0 as i32)) != 0);
            }
            return (0 as u32);
        }
        ctrl_pdev = cdp_get_ctrl_pdev_from_vdev(((soc) as *mut cdp_soc_t), vdev_id);
        if (!(!(ctrl_pdev).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ol_pdev_handle is NULL\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
            cds_packet_free(tx_frame);
            return (((16 as i32)) as u32);
        }
        is_high_latency = cdp_cfg_is_high_latency(((soc) as *mut cdp_soc_t), ctrl_pdev);
        is_wmi_mgmt_tx = wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((91 as i32)) as u32));
        downld_comp_required = (((((((((tx_frm_download_comp_cb).is_some()) && ((is_high_latency) != 0))) && ((!(is_wmi_mgmt_tx))))) && ((tx_frm_ota_comp_cb).is_some()))) as u8);
        if ((((sSirMacFrameCtl::__bf_get_type(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((0 as i32))) {
            if (tx_frm_ota_comp_cb).is_some() {
                if (downld_comp_required) != 0 {
                    tx_frm_index = (((2 as i32)) as u32);
                } else {
                    tx_frm_index = (((3 as i32)) as u32);
                }
            } else {
                tx_frm_index = (0 as u32);
            }
        }
        if (downld_comp_required) != 0 {
            (*(wma_handle)).tx_frm_download_comp_cb = tx_frm_download_comp_cb;
            qdf_status = qdf_event_reset((((&raw mut (*(wma_handle)).tx_frm_download_comp_event)) as *mut qdf_evt));
            if (!((((0 as u32)) == (qdf_status)))) {
                qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Event Reset failed tx comp event %x\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8), qdf_status);
                cds_packet_free(tx_frame);
                break '__lbl_error;
            }
        }
        if (((((tx_flag) as i32)) & ((64 as i32)))) != 0 {
            use_6mbps = (((1 as i32)) as u8);
        }
        if ((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((5 as i32))) {
            if (((((wma_is_vdev_in_ap_mode(wma_handle, vdev_id)) as i32)) != 0) && ((((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).ch_freq) != 0)) {
                chanfreq = ((((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).ch_freq) as u16);
            } else {
                chanfreq = channel_freq;
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Probe response frame on channel %d vdev:%d\0".as_ptr()) as *const u8), ((chanfreq) as i32), ((vdev_id) as i32));
            if (((((wma_is_vdev_in_ap_mode(wma_handle, vdev_id)) as i32)) != 0) && ((!((chanfreq) != 0)))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AP oper chan is zero\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
            }
        } else {
            if ((((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((13 as i32)))) || (((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((11 as i32))))) {
                chanfreq = channel_freq;
            } else {
                chanfreq = (0 as u16);
            }
        }
        if ((((sSirMacFrameCtl::__bf_get_type(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((0 as i32))) {
            if (((((((((((((((*((*(mac)).mlme_cfg)).gen).debug_packet_log) as i32)) & ((1 as i32)))) != 0) && (((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) != ((4 as i32)))))) && (((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) != ((5 as i32)))))) && (((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) != ((13 as i32)))))) || ((((((((((*((*(mac)).mlme_cfg)).gen).debug_packet_log) as i32)) & ((8 as i32)))) != 0) && (((((sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl))) as i32)) == ((13 as i32))))))) {
                mgmt_txrx_frame_hex_dump(pData, ((frmLen) as i32), ((1 as i32)) != 0);
            }
        }
        if wlan_reg_is_5ghz_ch_freq(((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).ch_freq) {
            is_5g = ((1 as i32)) != 0;
        }
        wh = ((qdf_nbuf_data(((tx_frame) as *mut sk_buff))) as *mut ieee80211_frame);
        (mgmt_param).tx_frame = tx_frame;
        (mgmt_param).frm_len = frmLen;
        (mgmt_param).vdev_id = vdev_id;
        (mgmt_param).pdata = pData;
        (mgmt_param).chanfreq = chanfreq;
        (mgmt_param).qdf_ctx = __cds_get_context((((64 as i32)) as u32), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
        (mgmt_param).use_6mbps = use_6mbps;
        (mgmt_param).tx_type = ((tx_frm_index) as u8);
        (mgmt_param).peer_rssi = peer_rssi;
        (mgmt_param).mlo_link_agnostic = ((wma_is_mlo_link_agnostic((*(iface)).vdev, (((&raw mut (*(wh)).i_addr1)) as *mut u8), frmType, sSirMacFrameCtl::__bf_get_subType(((pFc) as *const sSirMacFrameCtl)), action)) as u8);
        if (((((tx_flag) as i32)) & ((16 as i32)))) != 0 {
            { let __lp = ((&raw mut (mgmt_param).tx_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
        }
        if ((((rid) < ((((12 as i32)) as u32)))) && (((((rid) != ((0 as u32)))) && ((!(((((rid) == ((((4 as i32)) as u32)))) && ((((is_5g) as i32)) != 0)))))))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"using rate id: %d for Tx\0".as_ptr()) as *const u8), rid);
            (mgmt_param).tx_params_valid = ((1 as i32)) != 0;
            wma_update_tx_send_params((((&raw mut (mgmt_param).tx_param)) as *mut tx_send_params), rid);
        }
        psoc = (*(wma_handle)).psoc;
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ctx is NULL\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
            cds_packet_free(tx_frame);
            break '__lbl_error;
        }
        if (!(!((*(wma_handle)).pdev).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev ctx is NULL\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
            cds_packet_free(tx_frame);
            break '__lbl_error;
        }
        pdev_id = wlan_objmgr_pdev_get_pdev_id((*(wma_handle)).pdev);
        mac_addr = (((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *mut core::ffi::c_void);
        peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((4 as i32)) as u32));
        if (!(!(peer).is_null())) {
            mac_addr = (((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *mut core::ffi::c_void);
            peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((4 as i32)) as u32));
            if (!(!(peer).is_null())) {
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((4 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
                    cds_packet_free(tx_frame);
                    break '__lbl_error;
                }
                mld_addr = wlan_vdev_mlme_get_mldaddr(vdev);
                wlan_objmgr_vdev_release_ref(vdev, (((4 as i32)) as u32));
                if (!(!(mld_addr).is_null())) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mld addr is null\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
                    cds_packet_free(tx_frame);
                    break '__lbl_error;
                }
                __qdf_trace_noop((((54 as i32)) as u32), ((b"mld mac addr %pM\0".as_ptr()) as *const u8), mld_addr);
                peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mld_addr) as *const u8), (((4 as i32)) as u32));
                if (!(!(peer).is_null())) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
                    cds_packet_free(tx_frame);
                    break '__lbl_error;
                }
            }
        }
        if (((ucfg_pkt_capture_get_pktcap_mode(psoc)) & ((((1 as i32)) as u32)))) != 0 {
            ucfg_pkt_capture_mgmt_tx((*(wma_handle)).pdev, ((tx_frame) as *mut sk_buff), ((((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).ch_freq) as u16), ((tx_send_params::__bf_get_preamble_type((((&raw mut (mgmt_param).tx_param)) as *const tx_send_params))) as u8));
        }
        status = ((wlan_mgmt_txrx_mgmt_frame_tx(peer, (((*(wma_handle)).mac_context) as *mut core::ffi::c_void), ((tx_frame) as *mut sk_buff), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>::None), tx_frm_ota_comp_cb, (0 as u32), (((((&raw mut (mgmt_param))) as *mut wmi_mgmt_params)) as *mut core::ffi::c_void))) as i32);
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        if ((status) != ((0 as i32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt tx failed\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            qdf_nbuf_free(((tx_frame) as *mut sk_buff));
            break '__lbl_error;
        }
        if (status) != 0 {
            if (tx_frm_download_comp_cb).is_some() {
                ((tx_frm_download_comp_cb).unwrap_unchecked())((((*(wma_handle)).mac_context) as *mut core::ffi::c_void), ((tx_frame) as *mut sk_buff), ((1 as i32)) != 0);
            }
            rem = ((qdf_do_div_rem((*(wma_handle)).tx_fail_cnt, (((50 as i32)) as u32))) as u32);
            if (!((rem) != 0)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send Mgmt Frame\0".as_ptr()) as *const u8), ((b"wma_tx_packet\0".as_ptr()) as *const u8));
            } else {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed to send Mgmt Frame\0".as_ptr()) as *const u8));
            }
            { let __lp = ((&raw mut (*(wma_handle)).tx_fail_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__lbl_error;
        }
        if (!((tx_frm_download_comp_cb).is_some())) {
            return (0 as u32);
        }
        if (downld_comp_required) != 0 {
            qdf_status = qdf_wait_for_event_completion((((&raw mut (*(wma_handle)).tx_frm_download_comp_event)) as *mut qdf_evt), (((1000 as i32)) as u32));
            if (!((((0 as u32)) == (qdf_status)))) {
                qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"Wait Event failed txfrm_comp_event\0".as_ptr()) as *const u8));
                return cdp_display_stats(((soc) as *mut cdp_soc_t), (((21 as i32)) as u16), (((1 as i32)) as u32));
            }
        }
        return (0 as u32);
    } // label: error
    (*(wma_handle)).tx_frm_download_comp_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>::None);
    (*(wma_handle)).umac_data_ota_ack_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>::None);
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 2820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_ds_peek_rx_packet_info(mut pkt: *mut cds_pkt_t, mut pkt_meta: *mut *mut core::ffi::c_void) -> u32 {
    if (!(!(pkt).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma:Invalid parameter sent on wma_peek_rx_pkt_info\0".as_ptr()) as *const u8), ((b"wma_ds_peek_rx_packet_info\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(pkt_meta)) = (((((&raw mut (*(pkt)).pkt_meta)) as *mut packetmeta)) as *mut core::ffi::c_void);
    return (0 as u32);
}

// source line 2887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ol_rx_err(mut pdev: *mut core::ffi::c_void, mut vdev_id: u8, mut peer_mac_addr: *mut u8, mut tid: i32, mut tsf32: u32, mut err_type: u32, mut rx_frame: *mut sk_buff, mut pn: *mut u64, mut key_id: u8) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"ol_rx_err\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut mic_err_ind: *mut mic_failure_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mic_failure_ind);
    let mut eth_hdr: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cds_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    if (!(!(wma).is_null())) {
        return;
    }
    if ((err_type) != ((((4 as i32)) as u32))) {
        return;
    }
    if ((qdf_nbuf_len(rx_frame)) < ((14u64))) {
        return;
    }
    eth_hdr = ((qdf_nbuf_data(rx_frame)) as *mut qdf_ether_header_t);
    mic_err_ind = ((__qdf_mem_malloc((44u64), ((b"ol_rx_err\0".as_ptr()) as *const u8), (((2907 as i32)) as u32))) as *mut mic_failure_ind);
    if (!(!(mic_err_ind).is_null())) {
        return;
    }
    (*(mic_err_ind)).messageType = (((5147 as i32)) as u16);
    (*(mic_err_ind)).length = (((44u64)) as u16);
    (*(mic_err_ind)).sessionId = vdev_id;
    bssid = wma_get_vdev_bssid(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev);
    if (!(!(bssid).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid for vdev_%d\0".as_ptr()) as *const u8), ((b"ol_rx_err\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        __qdf_mem_free(((mic_err_ind) as *mut core::ffi::c_void));
        return;
    }
    qdf_copy_macaddr((((&raw mut (*(mic_err_ind)).bssId)) as *mut qdf_mac_addr), ((((bssid) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_mem_copy((((((&raw mut ((*(mic_err_ind)).info).taMacAddr)) as *mut u8)) as *mut core::ffi::c_void), ((((peer_mac_addr) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
    qdf_mem_copy((((((&raw mut ((*(mic_err_ind)).info).srcMacAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(eth_hdr)).ether_shost)) as *mut u8)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
    qdf_mem_copy((((((&raw mut ((*(mic_err_ind)).info).dstMacAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(eth_hdr)).ether_dhost)) as *mut u8)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
    ((*(mic_err_ind)).info).keyId = key_id;
    ((*(mic_err_ind)).info).multicast = ((((((*((((&raw mut (*(eth_hdr)).ether_dhost)) as *mut u8)))) as i32)) & ((1 as i32)))) != 0;
    qdf_mem_copy((((((&raw mut ((*(mic_err_ind)).info).TSC)) as *mut u8)) as *mut core::ffi::c_void), ((pn) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_zero((((((&raw mut (cds_msg))) as *mut scheduler_msg)) as *mut core::ffi::c_void), (((48u64)) as u32));
    (cds_msg).r#type = (((5147 as i32)) as u16);
    (cds_msg).bodyptr = ((mic_err_ind) as *mut core::ffi::c_void);
    if (((0 as u32)) != (scheduler_post_message_debug((((63 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (cds_msg))) as *mut scheduler_msg), (2944 as i32), ((b"ol_rx_err\0".as_ptr()) as *const u8)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not post mic failure indication to SME\0".as_ptr()) as *const u8), ((b"ol_rx_err\0".as_ptr()) as *const u8));
        __qdf_mem_free(((mic_err_ind) as *mut core::ffi::c_void));
    }
}

// source line 2950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_tx_abort(mut vdev_id: u8) {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut peer_tid_bitmap: u32 = (4294967295 as u32);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut param: peer_flush_params = { let mut __init: peer_flush_params = core::mem::zeroed();
__init.peer_tid_bitmap = (0 as u32);
__init };
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_tx_abort\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if (!(!((*(iface)).vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: iface->vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_tx_abort\0".as_ptr()) as *const u8));
        return;
    }
    bssid = wma_get_vdev_bssid((*(iface)).vdev);
    if (!(!(bssid).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_tx_abort\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdevid %d bssid %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), bssid);
    wma_vdev_set_pause_bit(vdev_id, (((21 as i32)) as u32));
    cdp_fc_vdev_pause(((__cds_get_context((((71 as i32)) as u32), ((b"wma_tx_abort\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), vdev_id, (((4 as i32)) as u32), (0 as u32));
    { let __old = peer_tid_bitmap; let __nv = (__old & ((((!((131072 as i32)))) as u32))); peer_tid_bitmap = __nv; __nv };
    (param).peer_tid_bitmap = peer_tid_bitmap;
    (param).vdev_id = vdev_id;
    wmi_unified_peer_flush_tids_send((((*(wma)).wmi_handle) as *mut wmi_unified), bssid, (((&raw mut (param))) as *mut peer_flush_params));
}

// source line 2989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_delete_invalid_peer_entries(mut vdev_id: u8, mut peer_mac_addr: *mut u8) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_delete_invalid_peer_entries\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut i: u8 = 0 as u8;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    if (!(!(wma).is_null())) {
        return;
    }
    iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if !(peer_mac_addr).is_null() {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
                if ((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(iface)).invalid_peers)) as *mut wma_invalid_peer_params)).wrapping_offset((i) as isize))).rx_macaddr)) as *mut u8)) as *const core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
                    qdf_mem_zero((((((&raw mut ((*((((&raw mut (*(iface)).invalid_peers)) as *mut wma_invalid_peer_params)).wrapping_offset((i) as isize))).rx_macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((4u64)) as u32));
                    break '__kf_loop_1;
                }
            }
        }
        if ((((i) as i32)) == ((5 as i32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"peer_mac_addr %pM is not found\0".as_ptr()) as *const u8), peer_mac_addr);
        }
    } else {
        qdf_mem_zero((((((&raw mut (*(iface)).invalid_peers)) as *mut wma_invalid_peer_params)) as *mut core::ffi::c_void), (((30u64)) as u32));
    }
}

// source line 3020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_rx_invalid_peer_ind(mut vdev_id: u8, mut wh: *mut core::ffi::c_void) -> u8 {
    let mut rx_inv_msg: *mut ol_rx_inv_peer_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_rx_inv_peer_params);
    let mut wh_l: *mut ieee80211_frame = ((wh) as *mut ieee80211_frame);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_rx_invalid_peer_ind\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut i: u8 = 0 as u8;
    let mut index: u8 = 0 as u8;
    let mut invalid_peer_found: bool = ((0 as i32)) != 0;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    if (!(!(wma).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as u8);
    }
    iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    rx_inv_msg = ((__qdf_mem_malloc((13u64), ((b"wma_rx_invalid_peer_ind\0".as_ptr()) as *const u8), (((3033 as i32)) as u32))) as *mut ol_rx_inv_peer_params);
    if (!(!(rx_inv_msg).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as u8);
    }
    index = (*(iface)).invalid_peer_idx;
    (*(rx_inv_msg)).vdev_id = vdev_id;
    qdf_mem_copy((((((&raw mut (*(rx_inv_msg)).ra)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh_l)).i_addr1)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(rx_inv_msg)).ta)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh_l)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if ((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(iface)).invalid_peers)) as *mut wma_invalid_peer_params)).wrapping_offset((i) as isize))).rx_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(rx_inv_msg)).ta)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
                invalid_peer_found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(invalid_peer_found)) {
        qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(iface)).invalid_peers)) as *mut wma_invalid_peer_params)).wrapping_offset((index) as isize))).rx_macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rx_inv_msg)).ta)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (*(iface)).invalid_peer_idx = (({ let __a: i32 = ((((index) as i32)).wrapping_add((1 as i32))); let __b: i32 = (5 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id: %d RA: %pM TA: %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((&raw mut (*(rx_inv_msg)).ra)) as *mut u8), (((&raw mut (*(rx_inv_msg)).ta)) as *mut u8));
        wma_send_msg(wma, (((5061 as i32)) as u16), ((rx_inv_msg) as *mut core::ffi::c_void), (0 as u32));
    } else {
        __qdf_trace_noop_ret((((54 as i32)) as u32), ((b"Ignore invalid peer indication as received more than once %pM\0".as_ptr()) as *const u8), (((&raw mut (*(rx_inv_msg)).ta)) as *mut u8));
        __qdf_mem_free(((rx_inv_msg) as *mut core::ffi::c_void));
    }
    return (0 as u8);
}

// source line 3081
unsafe extern "C" fn wma_drop_delba(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut cdp_reason_code: u32) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut last_ts: u64 = 0 as u64;
    let mut ts: u64 = qdf_mc_timer_get_system_time();
    let mut drop: bool = ((0 as i32)) != 0;
    let mut interval: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_drop_delba\0".as_ptr()) as *const u8));
        return drop;
    }
    if wlan_mlme_is_ba_2k_jump_iot_ap(vdev) {
        interval = (((3000 as i32)) as u32);
    } else {
        interval = (((300 as i32)) as u32);
    }
    last_ts = wlan_mlme_get_last_delba_sent_time(vdev);
    if (((((last_ts) != 0) && (((cdp_reason_code) == ((((1 as i32)) as u32)))))) && (((((ts).wrapping_sub(last_ts))) < (((interval) as u64))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Drop DELBA, last sent ts: %lu current ts: %lu\0".as_ptr()) as *const u8), last_ts, ts);
        drop = ((1 as i32)) != 0;
    }
    wlan_mlme_set_last_delba_sent_time(vdev, ts);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return drop;
}

// source line 3115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_dp_send_delba_ind(mut vdev_id: u8, mut peer_macaddr: *mut u8, mut tid: u8, mut reason_code: u8, mut cdp_reason_code: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_dp_send_delba_ind\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut req: *mut lim_delba_req_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lim_delba_req_info);
    if (((!(!(wma).is_null()))) || ((!(!(peer_macaddr).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma handle or mac addr is NULL\0".as_ptr()) as *const u8), ((b"wma_dp_send_delba_ind\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if wma_drop_delba(wma, vdev_id, cdp_reason_code) {
        return (0 as i32);
    }
    req = ((__qdf_mem_malloc((9u64), ((b"wma_dp_send_delba_ind\0".as_ptr()) as *const u8), (((3130 as i32)) as u32))) as *mut lim_delba_req_info);
    if (!(!(req).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(req)).vdev_id = vdev_id;
    qdf_mem_copy((((((&raw mut (*(req)).peer_macaddr)) as *mut u8)) as *mut core::ffi::c_void), ((peer_macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (*(req)).tid = tid;
    (*(req)).reason_code = reason_code;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"req delba_ind vdev %d %pM tid %d reason %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), peer_macaddr, ((tid) as i32), ((reason_code) as i32));
    wma_send_msg_high_priority(wma, (((4543 as i32)) as u16), ((req) as *mut core::ffi::c_void), (0 as u32));
    return (0 as i32);
}

// source line 3145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_is_roam_in_progress(mut vdev_id: u32) -> bool {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_is_roam_in_progress\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut opmode: u32 = 0 as u32;
    if (!(wma_is_vdev_valid(vdev_id))) {
        return ((0 as i32)) != 0;
    }
    if (((!(!(wma).is_null()))) || ((!(!(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev).is_null())))) {
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev);
    if ((((opmode) != ((0 as u32)))) && (((opmode) != ((((2 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    return wlan_cm_is_vdev_roam_started(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev);
}

