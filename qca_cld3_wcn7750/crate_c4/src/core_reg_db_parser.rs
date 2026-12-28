// ===========================================================================
// LAYER 1: Module Core Logic — reg_db_parser
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_db_parser.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 48
unsafe extern "C" fn reg_update_alpha2_from_domain(mut reg_info: *mut cur_regulatory_info) {
    let mut i: u16 = 0 as u16;
    let mut num_countries: i32 = 0 as i32;
    if reg_is_world_ctry_code((*(reg_info)).reg_dmn_pair) {
        qdf_mem_copy((((((&raw mut (*(reg_info)).alpha2)) as *mut u8)) as *mut core::ffi::c_void), ((b"00\0".as_ptr()) as *const core::ffi::c_void), (((3u64)) as u32));
        return;
    }
    reg_get_num_countries((((&raw mut (num_countries))) as *mut i32));
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((num_countries) as u16)) as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).reg_dmn_pair_id) as i32)) == ((((*(reg_info)).reg_dmn_pair) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) == (((((num_countries) as u16)) as i32))) {
        return;
    }
    qdf_mem_copy((((((&raw mut (*(reg_info)).alpha2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const ((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).alpha2)) as *const u8)) as *const core::ffi::c_void), (((3u64)) as u32));
    (*(reg_info)).ctry_code = ((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).country_code;
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_country_code_valid(mut alpha2: *mut u8) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut num_countries: i32 = 0 as i32;
    reg_get_num_countries((((&raw mut (num_countries))) as *mut i32));
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_countries))) { break '__kf_loop_1; }
            if (((((((*((((&raw const ((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).alpha2)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*(alpha2).wrapping_offset(((0 as i32)) as isize))) as i32)))) && ((((((*((((&raw const ((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).alpha2)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*(alpha2).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
                return (0 as u32);
            } else {
                continue '__kf_loop_1;
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_regrules_assign(mut dmn_id_2g: u8, mut dmn_id_5g: u8, mut ant_gain_2g: u8, mut ant_gain_5g: u8, mut reg_info: *mut cur_regulatory_info) -> u32 {
    let mut k: u8 = 0 as u8;
    let mut rule_index: u8 = 0 as u8;
    let mut r_r_2g: *mut cur_reg_rule = (*(reg_info)).reg_rules_2g_ptr;
    let mut r_r_5g: *mut cur_reg_rule = (*(reg_info)).reg_rules_5g_ptr;
    {
        k = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((((k) as u32)) < ((*(reg_info)).num_2g_reg_rules))) { break '__kf_loop_1; }
            rule_index = (*((((&raw const ((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).reg_rule_id)) as *const u8)).wrapping_offset((k) as isize));
            (*(r_r_2g)).start_freq = ((*((((&raw const (reg_rules_2g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).start_freq;
            (*(r_r_2g)).end_freq = ((*((((&raw const (reg_rules_2g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).end_freq;
            (*(r_r_2g)).max_bw = ((*((((&raw const (reg_rules_2g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).max_bw;
            (*(r_r_2g)).reg_power = ((*((((&raw const (reg_rules_2g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).reg_power;
            (*(r_r_2g)).flags = ((*((((&raw const (reg_rules_2g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).flags;
            (*(r_r_2g)).ant_gain = ant_gain_2g;
            { let __old = r_r_2g; let __nv = (__old).wrapping_offset(1); r_r_2g = __nv; __old };
        }
    }
    {
        k = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((((k) as u32)) < ((*(reg_info)).num_5g_reg_rules))) { break '__kf_loop_2; }
            rule_index = (*((((&raw const ((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).reg_rule_id)) as *const u8)).wrapping_offset((k) as isize));
            (*(r_r_5g)).start_freq = ((*((((&raw const (reg_rules_5g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).start_freq;
            (*(r_r_5g)).end_freq = ((*((((&raw const (reg_rules_5g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).end_freq;
            (*(r_r_5g)).max_bw = ((*((((&raw const (reg_rules_5g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).max_bw;
            (*(r_r_5g)).reg_power = ((*((((&raw const (reg_rules_5g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).reg_power;
            (*(r_r_5g)).flags = ((*((((&raw const (reg_rules_5g))) as *const regulatory_rule)).wrapping_offset((rule_index) as isize))).flags;
            (*(r_r_5g)).ant_gain = ant_gain_5g;
            { let __old = r_r_5g; let __nv = (__old).wrapping_offset(1); r_r_5g = __nv; __old };
        }
    }
    if ((((r_r_2g) == ((*(reg_info)).reg_rules_2g_ptr))) && (((r_r_5g) == ((*(reg_info)).reg_rules_5g_ptr)))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_rdpair_from_country_iso(mut alpha2: *mut u8, mut country_index: *mut u16, mut regdmn_pair: *mut u16) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut j: u16 = 0 as u16;
    let mut num_countries: i32 = 0 as i32;
    let mut num_reg_dmn: i32 = 0 as i32;
    reg_get_num_countries((((&raw mut (num_countries))) as *mut i32));
    reg_get_num_reg_dmn_pairs((((&raw mut (num_reg_dmn))) as *mut i32));
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_countries))) { break '__kf_loop_1; }
            if (((((((*((((&raw const ((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).alpha2)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*(alpha2).wrapping_offset(((0 as i32)) as isize))) as i32)))) && ((((((*((((&raw const ((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).alpha2)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*(alpha2).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) == (num_countries)) {
        (*(country_index)) = ((((1 as i32)).wrapping_neg()) as u16);
        return (((16 as i32)) as u32);
    }
    {
        j = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < (num_reg_dmn))) { break '__kf_loop_2; }
            if ((((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((j) as isize))).reg_dmn_pair_id) as i32)) == (((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).reg_dmn_pair_id) as i32))) {
                break '__kf_loop_2;
            }
        }
    }
    if ((((j) as i32)) == (num_reg_dmn)) {
        (*(regdmn_pair)) = ((((1 as i32)).wrapping_neg()) as u16);
        return (((16 as i32)) as u32);
    }
    (*(country_index)) = i;
    (*(regdmn_pair)) = j;
    return (0 as u32);
}

// source line 177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_rdpair_from_regdmn_id(mut reg_2g_5g_pair_id: u16, mut regdmn_pair: *mut u16) -> u32 {
    let mut j: u16 = 0 as u16;
    let mut num_reg_dmn: i32 = 0 as i32;
    reg_get_num_reg_dmn_pairs((((&raw mut (num_reg_dmn))) as *mut i32));
    {
        j = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < (num_reg_dmn))) { break '__kf_loop_1; }
            if ((((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((j) as isize))).reg_dmn_pair_id) as i32)) == (((reg_2g_5g_pair_id) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((j) as i32)) == (num_reg_dmn)) {
        (*(regdmn_pair)) = ((((1 as i32)).wrapping_neg()) as u16);
        return (((16 as i32)) as u32);
    }
    (*(regdmn_pair)) = j;
    return (0 as u32);
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_rdpair_from_country_code(mut cc: u16, mut country_index: *mut u16, mut regdmn_pair: *mut u16) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut j: u16 = 0 as u16;
    let mut num_countries: i32 = 0 as i32;
    let mut num_reg_dmn: i32 = 0 as i32;
    reg_get_num_countries((((&raw mut (num_countries))) as *mut i32));
    reg_get_num_reg_dmn_pairs((((&raw mut (num_reg_dmn))) as *mut i32));
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_countries))) { break '__kf_loop_1; }
            if ((((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).country_code) as i32)) == (((cc) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) == (num_countries)) {
        (*(country_index)) = ((((1 as i32)).wrapping_neg()) as u16);
        return (((16 as i32)) as u32);
    }
    {
        j = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < (num_reg_dmn))) { break '__kf_loop_2; }
            if ((((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((j) as isize))).reg_dmn_pair_id) as i32)) == (((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).reg_dmn_pair_id) as i32))) {
                break '__kf_loop_2;
            }
        }
    }
    if ((((j) as i32)) == (num_reg_dmn)) {
        (*(regdmn_pair)) = ((((1 as i32)).wrapping_neg()) as u16);
        return (((16 as i32)) as u32);
    }
    (*(country_index)) = i;
    (*(regdmn_pair)) = j;
    return (0 as u32);
}

// source line 238
#[inline(always)]
unsafe extern "C" fn reg_get_reginfo_from_country_code_and_regdmn_pair(mut reg_info: *mut cur_regulatory_info, mut country_index: u16, mut regdmn_pair: u16) -> u32 {
    let mut rule_size_2g: u8 = 0 as u8;
    let mut rule_size_5g: u8 = 0 as u8;
    let mut dmn_id_5g: u8 = 0 as u8;
    let mut dmn_id_2g: u8 = 0 as u8;
    let mut ant_gain_2g: u8 = 0 as u8;
    let mut ant_gain_5g: u8 = 0 as u8;
    let mut err: u32 = 0 as u32;
    dmn_id_5g = ((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((regdmn_pair) as isize))).dmn_id_5g;
    dmn_id_2g = ((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((regdmn_pair) as isize))).dmn_id_2g;
    rule_size_2g = (((10 as u64)) as u8);
    rule_size_5g = (((10 as u64)) as u8);
    if ((((((rule_size_2g) as i32)).wrapping_add(((rule_size_5g) as i32)))) >= (((((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).num_reg_rules) as i32)).wrapping_add(((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).num_reg_rules) as i32))))) {
        qdf_mem_copy((((((&raw mut (*(reg_info)).alpha2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const ((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((country_index) as isize))).alpha2)) as *const u8)) as *const core::ffi::c_void), (((3u64)) as u32));
        (*(reg_info)).ctry_code = ((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((country_index) as isize))).country_code;
        (*(reg_info)).reg_dmn_pair = ((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((regdmn_pair) as isize))).reg_dmn_pair_id;
        (*(reg_info)).dfs_region = ((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).dfs_region;
        (*(reg_info)).phybitmap = ((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((country_index) as isize))).phymode_bitmap) as u32);
        if ((((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((country_index) as isize))).max_bw_2g) as i32)) < (((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).max_bw) as i32))) {
            (*(reg_info)).max_bw_2g = ((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((country_index) as isize))).max_bw_2g) as u32);
        } else {
            (*(reg_info)).max_bw_2g = ((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).max_bw) as u32);
        }
        if ((((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((country_index) as isize))).max_bw_5g) as i32)) < (((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).max_bw) as i32))) {
            (*(reg_info)).max_bw_5g = ((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((country_index) as isize))).max_bw_5g) as u32);
        } else {
            (*(reg_info)).max_bw_5g = ((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).max_bw) as u32);
        }
        (*(reg_info)).min_bw_2g = ((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).min_bw) as u32);
        (*(reg_info)).min_bw_5g = ((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).min_bw) as u32);
        ant_gain_2g = ((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).ant_gain;
        ant_gain_5g = ((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).ant_gain;
        (*(reg_info)).num_2g_reg_rules = ((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).num_reg_rules) as u32);
        (*(reg_info)).num_5g_reg_rules = ((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).num_reg_rules) as u32);
        (*(reg_info)).reg_rules_2g_ptr = ((__qdf_mem_malloc((((((*(reg_info)).num_2g_reg_rules) as u64)).wrapping_mul((14u64))), ((b"reg_get_reginfo_from_country_code_and_regdmn_pair\0".as_ptr()) as *const u8), (((298 as i32)) as u32))) as *mut cur_reg_rule);
        (*(reg_info)).reg_rules_5g_ptr = ((__qdf_mem_malloc((((((*(reg_info)).num_5g_reg_rules) as u64)).wrapping_mul((14u64))), ((b"reg_get_reginfo_from_country_code_and_regdmn_pair\0".as_ptr()) as *const u8), (((301 as i32)) as u32))) as *mut cur_reg_rule);
        err = reg_regrules_assign(dmn_id_2g, dmn_id_5g, ant_gain_2g, ant_gain_5g, reg_info);
        if ((err) == ((((16 as i32)) as u32))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No rule for country index = %d regdmn_pair = %d\0".as_ptr()) as *const u8), ((b"reg_get_reginfo_from_country_code_and_regdmn_pair\0".as_ptr()) as *const u8), ((country_index) as i32), ((regdmn_pair) as i32));
            return (((16 as i32)) as u32);
        }
        return (0 as u32);
    } else {
        if (!(((((((rule_size_2g) as i32)).wrapping_add(((rule_size_5g) as i32)))) >= (((((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).num_reg_rules) as i32)).wrapping_add(((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).num_reg_rules) as i32))))))) {
            return (((2 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 321
#[inline(always)]
unsafe extern "C" fn reg_get_reginfo_from_regdmn_pair(mut reg_info: *mut cur_regulatory_info, mut regdmn_pair: u16) -> u32 {
    let mut rule_size_2g: u8 = 0 as u8;
    let mut rule_size_5g: u8 = 0 as u8;
    let mut dmn_id_5g: u8 = 0 as u8;
    let mut dmn_id_2g: u8 = 0 as u8;
    let mut ant_gain_2g: u8 = 0 as u8;
    let mut ant_gain_5g: u8 = 0 as u8;
    let mut err: u32 = 0 as u32;
    dmn_id_5g = ((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((regdmn_pair) as isize))).dmn_id_5g;
    dmn_id_2g = ((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((regdmn_pair) as isize))).dmn_id_2g;
    rule_size_2g = (((10 as u64)) as u8);
    rule_size_5g = (((10 as u64)) as u8);
    if ((((((rule_size_2g) as i32)).wrapping_add(((rule_size_5g) as i32)))) >= (((((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).num_reg_rules) as i32)).wrapping_add(((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).num_reg_rules) as i32))))) {
        qdf_mem_zero((((((&raw mut (*(reg_info)).alpha2)) as *mut u8)) as *mut core::ffi::c_void), (((3u64)) as u32));
        (*(reg_info)).reg_dmn_pair = ((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((regdmn_pair) as isize))).reg_dmn_pair_id;
        (*(reg_info)).ctry_code = (0 as u16);
        reg_update_alpha2_from_domain(reg_info);
        (*(reg_info)).dfs_region = ((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).dfs_region;
        (*(reg_info)).phybitmap = (0 as u32);
        (*(reg_info)).max_bw_2g = ((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).max_bw) as u32);
        (*(reg_info)).max_bw_5g = ((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).max_bw) as u32);
        (*(reg_info)).min_bw_2g = ((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).min_bw) as u32);
        (*(reg_info)).min_bw_5g = ((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).min_bw) as u32);
        ant_gain_2g = ((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).ant_gain;
        ant_gain_5g = ((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).ant_gain;
        (*(reg_info)).num_2g_reg_rules = ((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).num_reg_rules) as u32);
        (*(reg_info)).num_5g_reg_rules = ((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).num_reg_rules) as u32);
        (*(reg_info)).reg_rules_2g_ptr = ((__qdf_mem_malloc((((((*(reg_info)).num_2g_reg_rules) as u64)).wrapping_mul((14u64))), ((b"reg_get_reginfo_from_regdmn_pair\0".as_ptr()) as *const u8), (((367 as i32)) as u32))) as *mut cur_reg_rule);
        (*(reg_info)).reg_rules_5g_ptr = ((__qdf_mem_malloc((((((*(reg_info)).num_5g_reg_rules) as u64)).wrapping_mul((14u64))), ((b"reg_get_reginfo_from_regdmn_pair\0".as_ptr()) as *const u8), (((370 as i32)) as u32))) as *mut cur_reg_rule);
        err = reg_regrules_assign(dmn_id_2g, dmn_id_5g, ant_gain_2g, ant_gain_5g, reg_info);
        if ((err) == ((((16 as i32)) as u32))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No rule for regdmn_pair = %d\n\0".as_ptr()) as *const u8), ((b"reg_get_reginfo_from_regdmn_pair\0".as_ptr()) as *const u8), ((regdmn_pair) as i32));
            return (((16 as i32)) as u32);
        }
        return (0 as u32);
    } else {
        if (!(((((((rule_size_2g) as i32)).wrapping_add(((rule_size_5g) as i32)))) >= (((((((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((dmn_id_2g) as isize))).num_reg_rules) as i32)).wrapping_add(((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((dmn_id_5g) as isize))).num_reg_rules) as i32))))))) {
            return (((2 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_cur_reginfo(mut reg_info: *mut cur_regulatory_info, mut country_index: u16, mut regdmn_pair: u16) -> u32 {
    if ((((((country_index) as i32)) != (((((((1 as i32)).wrapping_neg()) as u16)) as i32)))) && (((((regdmn_pair) as i32)) != (((((((1 as i32)).wrapping_neg()) as u16)) as i32))))) {
        return reg_get_reginfo_from_country_code_and_regdmn_pair(reg_info, country_index, regdmn_pair);
    } else {
        if ((((regdmn_pair) as i32)) != (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
            return reg_get_reginfo_from_regdmn_pair(reg_info, regdmn_pair);
        } else {
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

