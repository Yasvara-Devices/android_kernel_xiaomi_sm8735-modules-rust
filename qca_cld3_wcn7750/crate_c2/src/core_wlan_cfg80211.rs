// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_get_nl80211_chwidth(mut phy_chwidth: u32) -> u32 {
    match ((phy_chwidth) as i128) {
        5 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid channel width %u\0".as_ptr()) as *const u8), phy_chwidth);
            return (((1 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_get_phy_ch_width(mut nl_chwidth: u32) -> u32 {
    match ((nl_chwidth) as i128) {
        6 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (0 as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid channel width %u\0".as_ptr()) as *const u8), nl_chwidth);
            return (((8 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_set_feature(mut feature_flags: *mut u8, mut feature: u8) {
    let mut index: u32 = 0 as u32;
    let mut bit_mask: u8 = 0 as u8;
    index = (({ let __a: i32 = ((feature) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    bit_mask = (((((1 as i32)) << (({ let __a: i32 = ((feature) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u8);
    { let __lp = (((feature_flags).wrapping_offset((index) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((bit_mask) as i32)) as u8))); *__lp = __nv; __nv };
}

