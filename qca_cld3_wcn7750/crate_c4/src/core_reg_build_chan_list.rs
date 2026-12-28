// ===========================================================================
// LAYER 1: Module Core Logic — reg_build_chan_list
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_build_chan_list.c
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
    pub static mut center_5g: [chan_5g_center_freq; 28] = unsafe { { let mut __init: [chan_5g_center_freq; 28] = core::mem::zeroed();
__init[0].center_freq_20 = (((5180 as i32)) as u32);
__init[0].center_freq_40 = (((5190 as i32)) as u32);
__init[0].center_freq_80 = (((5210 as i32)) as u32);
__init[0].center_freq_160 = (((5250 as i32)) as u32);
__init[1].center_freq_20 = (((5200 as i32)) as u32);
__init[1].center_freq_40 = (((5190 as i32)) as u32);
__init[1].center_freq_80 = (((5210 as i32)) as u32);
__init[1].center_freq_160 = (((5250 as i32)) as u32);
__init[2].center_freq_20 = (((5220 as i32)) as u32);
__init[2].center_freq_40 = (((5230 as i32)) as u32);
__init[2].center_freq_80 = (((5210 as i32)) as u32);
__init[2].center_freq_160 = (((5250 as i32)) as u32);
__init[3].center_freq_20 = (((5240 as i32)) as u32);
__init[3].center_freq_40 = (((5230 as i32)) as u32);
__init[3].center_freq_80 = (((5210 as i32)) as u32);
__init[3].center_freq_160 = (((5250 as i32)) as u32);
__init[4].center_freq_20 = (((5260 as i32)) as u32);
__init[4].center_freq_40 = (((5270 as i32)) as u32);
__init[4].center_freq_80 = (((5290 as i32)) as u32);
__init[4].center_freq_160 = (((5250 as i32)) as u32);
__init[5].center_freq_20 = (((5280 as i32)) as u32);
__init[5].center_freq_40 = (((5270 as i32)) as u32);
__init[5].center_freq_80 = (((5290 as i32)) as u32);
__init[5].center_freq_160 = (((5250 as i32)) as u32);
__init[6].center_freq_20 = (((5300 as i32)) as u32);
__init[6].center_freq_40 = (((5310 as i32)) as u32);
__init[6].center_freq_80 = (((5290 as i32)) as u32);
__init[6].center_freq_160 = (((5250 as i32)) as u32);
__init[7].center_freq_20 = (((5320 as i32)) as u32);
__init[7].center_freq_40 = (((5310 as i32)) as u32);
__init[7].center_freq_80 = (((5290 as i32)) as u32);
__init[7].center_freq_160 = (((5250 as i32)) as u32);
__init[8].center_freq_20 = (((5500 as i32)) as u32);
__init[8].center_freq_40 = (((5510 as i32)) as u32);
__init[8].center_freq_80 = (((5530 as i32)) as u32);
__init[8].center_freq_160 = (((5570 as i32)) as u32);
__init[9].center_freq_20 = (((5520 as i32)) as u32);
__init[9].center_freq_40 = (((5510 as i32)) as u32);
__init[9].center_freq_80 = (((5530 as i32)) as u32);
__init[9].center_freq_160 = (((5570 as i32)) as u32);
__init[10].center_freq_20 = (((5540 as i32)) as u32);
__init[10].center_freq_40 = (((5550 as i32)) as u32);
__init[10].center_freq_80 = (((5530 as i32)) as u32);
__init[10].center_freq_160 = (((5570 as i32)) as u32);
__init[11].center_freq_20 = (((5560 as i32)) as u32);
__init[11].center_freq_40 = (((5550 as i32)) as u32);
__init[11].center_freq_80 = (((5530 as i32)) as u32);
__init[11].center_freq_160 = (((5570 as i32)) as u32);
__init[12].center_freq_20 = (((5580 as i32)) as u32);
__init[12].center_freq_40 = (((5590 as i32)) as u32);
__init[12].center_freq_80 = (((5610 as i32)) as u32);
__init[12].center_freq_160 = (((5570 as i32)) as u32);
__init[13].center_freq_20 = (((5600 as i32)) as u32);
__init[13].center_freq_40 = (((5590 as i32)) as u32);
__init[13].center_freq_80 = (((5610 as i32)) as u32);
__init[13].center_freq_160 = (((5570 as i32)) as u32);
__init[14].center_freq_20 = (((5620 as i32)) as u32);
__init[14].center_freq_40 = (((5630 as i32)) as u32);
__init[14].center_freq_80 = (((5610 as i32)) as u32);
__init[14].center_freq_160 = (((5570 as i32)) as u32);
__init[15].center_freq_20 = (((5640 as i32)) as u32);
__init[15].center_freq_40 = (((5630 as i32)) as u32);
__init[15].center_freq_80 = (((5610 as i32)) as u32);
__init[15].center_freq_160 = (((5570 as i32)) as u32);
__init[16].center_freq_20 = (((5660 as i32)) as u32);
__init[16].center_freq_40 = (((5670 as i32)) as u32);
__init[16].center_freq_80 = (((5690 as i32)) as u32);
__init[16].center_freq_160 = (0 as u32);
__init[17].center_freq_20 = (((5680 as i32)) as u32);
__init[17].center_freq_40 = (((5670 as i32)) as u32);
__init[17].center_freq_80 = (((5690 as i32)) as u32);
__init[17].center_freq_160 = (0 as u32);
__init[18].center_freq_20 = (((5700 as i32)) as u32);
__init[18].center_freq_40 = (((5710 as i32)) as u32);
__init[18].center_freq_80 = (((5690 as i32)) as u32);
__init[18].center_freq_160 = (0 as u32);
__init[19].center_freq_20 = (((5720 as i32)) as u32);
__init[19].center_freq_40 = (((5710 as i32)) as u32);
__init[19].center_freq_80 = (((5690 as i32)) as u32);
__init[19].center_freq_160 = (0 as u32);
__init[20].center_freq_20 = (((5745 as i32)) as u32);
__init[20].center_freq_40 = (((5755 as i32)) as u32);
__init[20].center_freq_80 = (((5775 as i32)) as u32);
__init[20].center_freq_160 = (((5815 as i32)) as u32);
__init[21].center_freq_20 = (((5765 as i32)) as u32);
__init[21].center_freq_40 = (((5755 as i32)) as u32);
__init[21].center_freq_80 = (((5775 as i32)) as u32);
__init[21].center_freq_160 = (((5815 as i32)) as u32);
__init[22].center_freq_20 = (((5785 as i32)) as u32);
__init[22].center_freq_40 = (((5795 as i32)) as u32);
__init[22].center_freq_80 = (((5775 as i32)) as u32);
__init[22].center_freq_160 = (((5815 as i32)) as u32);
__init[23].center_freq_20 = (((5805 as i32)) as u32);
__init[23].center_freq_40 = (((5795 as i32)) as u32);
__init[23].center_freq_80 = (((5775 as i32)) as u32);
__init[23].center_freq_160 = (((5815 as i32)) as u32);
__init[24].center_freq_20 = (((5825 as i32)) as u32);
__init[24].center_freq_40 = (((5835 as i32)) as u32);
__init[24].center_freq_80 = (((5855 as i32)) as u32);
__init[24].center_freq_160 = (((5815 as i32)) as u32);
__init[25].center_freq_20 = (((5845 as i32)) as u32);
__init[25].center_freq_40 = (((5835 as i32)) as u32);
__init[25].center_freq_80 = (((5855 as i32)) as u32);
__init[25].center_freq_160 = (((5815 as i32)) as u32);
__init[26].center_freq_20 = (((5865 as i32)) as u32);
__init[26].center_freq_40 = (((5875 as i32)) as u32);
__init[26].center_freq_80 = (((5855 as i32)) as u32);
__init[26].center_freq_160 = (((5815 as i32)) as u32);
__init[27].center_freq_20 = (((5885 as i32)) as u32);
__init[27].center_freq_40 = (((5875 as i32)) as u32);
__init[27].center_freq_80 = (((5855 as i32)) as u32);
__init[27].center_freq_160 = (((5815 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static reg_pwr_enum_2_ap_cli_pwrmode: [ap_cli_pwr_mode_info; 13] = unsafe { { let mut __init: [ap_cli_pwr_mode_info; 13] = core::mem::zeroed();
__init[1].is_mode_ap = ((1 as i32)) != 0;
__init[1].cli_type = (((2 as i32)) as u32);
__init[1].ap_pwr_mode = (0 as u32);
__init[2].is_mode_ap = ((1 as i32)) != 0;
__init[2].cli_type = (((2 as i32)) as u32);
__init[2].ap_pwr_mode = (((1 as i32)) as u32);
__init[3].is_mode_ap = ((1 as i32)) != 0;
__init[3].cli_type = (((2 as i32)) as u32);
__init[3].ap_pwr_mode = (((2 as i32)) as u32);
__init[4].is_mode_ap = ((0 as i32)) != 0;
__init[4].cli_type = (0 as u32);
__init[4].ap_pwr_mode = (0 as u32);
__init[5].is_mode_ap = ((0 as i32)) != 0;
__init[5].cli_type = (0 as u32);
__init[5].ap_pwr_mode = (((1 as i32)) as u32);
__init[6].is_mode_ap = ((0 as i32)) != 0;
__init[6].cli_type = (0 as u32);
__init[6].ap_pwr_mode = (((2 as i32)) as u32);
__init[7].is_mode_ap = ((0 as i32)) != 0;
__init[7].cli_type = (((1 as i32)) as u32);
__init[7].ap_pwr_mode = (0 as u32);
__init[8].is_mode_ap = ((0 as i32)) != 0;
__init[8].cli_type = (((1 as i32)) as u32);
__init[8].ap_pwr_mode = (((1 as i32)) as u32);
__init[9].is_mode_ap = ((0 as i32)) != 0;
__init[9].cli_type = (((1 as i32)) as u32);
__init[9].ap_pwr_mode = (((2 as i32)) as u32);
__init[10].is_mode_ap = ((1 as i32)) != 0;
__init[10].cli_type = (((2 as i32)) as u32);
__init[10].ap_pwr_mode = (((3 as i32)) as u32);
__init[11].is_mode_ap = ((0 as i32)) != 0;
__init[11].cli_type = (0 as u32);
__init[11].ap_pwr_mode = (((3 as i32)) as u32);
__init[12].is_mode_ap = ((0 as i32)) != 0;
__init[12].cli_type = (((1 as i32)) as u32);
__init[12].ap_pwr_mode = (((3 as i32)) as u32);
__init } };
    pub static bw_to_10log10_map: [bw_10log10_pair; 11] = unsafe { { let mut __init: [bw_10log10_pair; 11] = core::mem::zeroed();
__init[0].bw = (((20 as i32)) as u16);
__init[0].ten_l_ten = (((13 as i32)) as i16);
__init[1].bw = (((40 as i32)) as u16);
__init[1].ten_l_ten = (((16 as i32)) as i16);
__init[2].bw = (((80 as i32)) as u16);
__init[2].ten_l_ten = (((19 as i32)) as i16);
__init[3].bw = (((160 as i32)) as u16);
__init[3].ten_l_ten = (((22 as i32)) as i16);
__init[4].bw = (((320 as i32)) as u16);
__init[4].ten_l_ten = (((25 as i32)) as i16);
__init[5].bw = (((60 as i32)) as u16);
__init[5].ten_l_ten = (((18 as i32)) as i16);
__init[6].bw = (((140 as i32)) as u16);
__init[6].ten_l_ten = (((21 as i32)) as i16);
__init[7].bw = (((120 as i32)) as u16);
__init[7].ten_l_ten = (((21 as i32)) as i16);
__init[8].bw = (((200 as i32)) as u16);
__init[8].ten_l_ten = (((23 as i32)) as i16);
__init[9].bw = (((240 as i32)) as u16);
__init[9].ten_l_ten = (((24 as i32)) as i16);
__init[10].bw = (((280 as i32)) as u16);
__init[10].ten_l_ten = (((24 as i32)) as i16);
__init } };
}
pub use __globals::center_5g;
pub use __globals::reg_pwr_enum_2_ap_cli_pwrmode;
use __globals::bw_to_10log10_map;

// source line 57
unsafe extern "C" fn reg_init_chan(mut dst_list: *mut regulatory_channel, mut beg_enum: u32, mut end_enum: u32, mut dst_idx_adj: u8, mut soc_reg: *mut wlan_regulatory_psoc_priv_obj) {
    let mut chan_enum: u32 = 0 as u32;
    let mut dst_idx: u8 = 0 as u8;
    {
        chan_enum = beg_enum;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) <= (end_enum))) { break '__kf_loop_1; }
            dst_idx = ((((chan_enum).wrapping_sub(((dst_idx_adj) as u32)))) as u8);
            ((*(dst_list).wrapping_offset((dst_idx) as isize))).chan_num = ((*(channel_map).wrapping_offset((chan_enum) as isize))).chan_num;
            ((*(dst_list).wrapping_offset((dst_idx) as isize))).center_freq = ((*(channel_map).wrapping_offset((chan_enum) as isize))).center_freq;
            ((*(dst_list).wrapping_offset((dst_idx) as isize))).chan_flags = (((1 as u64)) as u32);
            ((*(dst_list).wrapping_offset((dst_idx) as isize))).state = (0 as u32);
            if (!((*(soc_reg)).retain_nol_across_regdmn_update)) {
                ((*(dst_list).wrapping_offset((dst_idx) as isize))).nol_chan = ((0 as i32)) != 0;
            }
        }
    }
}

// source line 79
#[inline(always)]
unsafe extern "C" fn reg_nol_and_history_not_set(mut chan: *mut regulatory_channel) -> bool {
    return (((!((*(chan)).nol_chan))) && ((!((*(chan)).nol_history))));
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_chan_disabled_and_not_nol(mut chan: *mut regulatory_channel) -> bool {
    return (((((!(reg_is_state_allowed((*(chan)).state)))) && (((((((*(chan)).chan_flags) as u64)) & ((1 as u64)))) != 0))) && ((((reg_nol_and_history_not_set(chan)) as i32)) != 0));
}

// source line 91
unsafe extern "C" fn reg_fill_psd_info(mut chan_enum: u32, mut reg_rule: *mut cur_reg_rule, mut master_list: *mut regulatory_channel) {
    ((*(master_list).wrapping_offset((chan_enum) as isize))).psd_flag = (*(reg_rule)).psd_flag;
    ((*(master_list).wrapping_offset((chan_enum) as isize))).psd_eirp = (*(reg_rule)).psd_eirp;
}

// source line 108
unsafe extern "C" fn reg_init_6ghz_master_chan(mut dst_list: *mut regulatory_channel, mut soc_reg: *mut wlan_regulatory_psoc_priv_obj) {
    reg_init_chan(dst_list, (((42 as i32)) as u32), (((101 as i32)) as u32), (((42 as i32)) as u8), soc_reg);
}

// source line 136
unsafe extern "C" fn reg_fill_channel_info(mut chan_enum: u32, mut reg_rule: *mut cur_reg_rule, mut master_list: *mut regulatory_channel, mut min_bw: u16) {
    { let __lp = ((&raw mut ((*(master_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as u64)))) as u32))); *__lp = __nv; __nv };
    reg_fill_psd_info(chan_enum, reg_rule, master_list);
    ((*(master_list).wrapping_offset((chan_enum) as isize))).tx_power = (((*(reg_rule)).reg_power) as i32);
    ((*(master_list).wrapping_offset((chan_enum) as isize))).ant_gain = (*(reg_rule)).ant_gain;
    ((*(master_list).wrapping_offset((chan_enum) as isize))).state = (((3 as i32)) as u32);
    if ((((((*(reg_rule)).flags) as u64)) & ((2 as u64)))) != 0 {
        { let __lp = ((&raw mut ((*(master_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
        ((*(master_list).wrapping_offset((chan_enum) as isize))).state = (((2 as i32)) as u32);
    }
    if ((((((*(reg_rule)).flags) as u64)) & ((8 as u64)))) != 0 {
        { let __lp = ((&raw mut ((*(master_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
        ((*(master_list).wrapping_offset((chan_enum) as isize))).state = (((2 as i32)) as u32);
    }
    if ((((((*(reg_rule)).flags) as u64)) & ((512 as u64)))) != 0 {
        { let __lp = ((&raw mut ((*(master_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as u64)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(reg_rule)).flags) as u64)) & ((64 as u64)))) != 0 {
        { let __lp = ((&raw mut ((*(master_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u32))); *__lp = __nv; __nv };
    }
    ((*(master_list).wrapping_offset((chan_enum) as isize))).min_bw = min_bw;
    if ((((((*(master_list).wrapping_offset((chan_enum) as isize))).max_bw) as i32)) == ((20 as i32))) {
        ((*(master_list).wrapping_offset((chan_enum) as isize))).max_bw = (*(reg_rule)).max_bw;
    }
}

// source line 179
unsafe extern "C" fn reg_dis_chan_state_and_flags(mut state: *mut u32, mut chan_flags: *mut u32) {
    (*(state)) = (0 as u32);
    { let __lp = (chan_flags) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
}

// source line 198
unsafe extern "C" fn reg_populate_band_channels_ext_for_6g(mut start_idx: u16, mut end_idx: u16, mut rule_start_ptr: *mut cur_reg_rule, mut num_reg_rules: u32, mut min_reg_bw: u16, mut mas_chan_list: *mut regulatory_channel) {
    let mut found_rule_ptr: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    let mut cur_rule_ptr: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    {
    }
    let mut rule_num: u32 = 0 as u32;
    let mut bw: u32 = 0 as u32;
    let mut i: u16 = 0 as u16;
    let mut min_bw: u16 = 0 as u16;
    let mut max_bw: u16 = 0 as u16;
    {
        i = start_idx;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) <= (((end_idx) as i32)))) { break '__kf_loop_1; }
            found_rule_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
            max_bw = (((if (((((((20 as i32)) as u16)) as i32)) < (((((*(channel_map).wrapping_offset(((((42 as i32)).wrapping_add(((i) as i32)))) as isize))).max_bw) as i32))) { (((((20 as i32)) as u16)) as i32) } else { ((((*(channel_map).wrapping_offset(((((42 as i32)).wrapping_add(((i) as i32)))) as isize))).max_bw) as i32) })) as u16);
            min_bw = (((if ((((min_reg_bw) as i32)) > (((((*(channel_map).wrapping_offset(((((42 as i32)).wrapping_add(((i) as i32)))) as isize))).min_bw) as i32))) { ((min_reg_bw) as i32) } else { ((((*(channel_map).wrapping_offset(((((42 as i32)).wrapping_add(((i) as i32)))) as isize))).min_bw) as i32) })) as u16);
            if ((((((*(channel_map).wrapping_offset(((((42 as i32)).wrapping_add(((i) as i32)))) as isize))).chan_num) as i32)) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            {
                bw = ((max_bw) as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: u32 = { let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; bw = __v; __v }; }
                    if !(((bw) >= (((min_bw) as u32)))) { break '__kf_loop_2; }
                    {
                        { { let __v: u32 = (0 as u32); rule_num = __v; __v }; { let __v: *mut cur_reg_rule = rule_start_ptr; cur_rule_ptr = __v; __v } };
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = cur_rule_ptr; let __nv = (__old).wrapping_offset(1); cur_rule_ptr = __nv; __old }; { let __old = rule_num; let __nv = (__old).wrapping_add(1); rule_num = __nv; __old } }; }
                            if !(((rule_num) < (num_reg_rules))) { break '__kf_loop_3; }
                            if (((((((((*(cur_rule_ptr)).start_freq) as u32)) <= (((((*(mas_chan_list).wrapping_offset((i) as isize))).center_freq).wrapping_sub({ let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))) && ((((((*(cur_rule_ptr)).end_freq) as u32)) >= (((((*(mas_chan_list).wrapping_offset((i) as isize))).center_freq).wrapping_add({ let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))))) && (((((min_bw) as u32)) <= (bw)))) {
                                found_rule_ptr = cur_rule_ptr;
                                break '__kf_loop_3;
                            }
                        }
                    }
                    if !(found_rule_ptr).is_null() {
                        break '__kf_loop_2;
                    }
                }
            }
            if !(found_rule_ptr).is_null() {
                ((*(mas_chan_list).wrapping_offset((i) as isize))).max_bw = ((bw) as u16);
                reg_fill_channel_info(((i) as u32), found_rule_ptr, mas_chan_list, min_bw);
            }
        }
    }
}

// source line 272
unsafe extern "C" fn reg_populate_band_channels(mut start_chan: u32, mut end_chan: u32, mut rule_start_ptr: *mut cur_reg_rule, mut num_reg_rules: u32, mut min_reg_bw: u16, mut mas_chan_list: *mut regulatory_channel) {
    let mut found_rule_ptr: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    let mut cur_rule_ptr: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    {
    }
    let mut chan_enum: u32 = 0 as u32;
    let mut rule_num: u32 = 0 as u32;
    let mut bw: u32 = 0 as u32;
    let mut max_bw: u16 = 0 as u16;
    let mut min_bw: u16 = 0 as u16;
    {
        chan_enum = start_chan;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) <= (end_chan))) { break '__kf_loop_1; }
            found_rule_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
            max_bw = (((if (((((((20 as i32)) as u16)) as i32)) < (((((*(channel_map).wrapping_offset((chan_enum) as isize))).max_bw) as i32))) { (((((20 as i32)) as u16)) as i32) } else { ((((*(channel_map).wrapping_offset((chan_enum) as isize))).max_bw) as i32) })) as u16);
            min_bw = (((if ((((min_reg_bw) as i32)) > (((((*(channel_map).wrapping_offset((chan_enum) as isize))).min_bw) as i32))) { ((min_reg_bw) as i32) } else { ((((*(channel_map).wrapping_offset((chan_enum) as isize))).min_bw) as i32) })) as u16);
            if ((((((*(channel_map).wrapping_offset((chan_enum) as isize))).chan_num) as i32)) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            {
                bw = ((max_bw) as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: u32 = { let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; bw = __v; __v }; }
                    if !(((bw) >= (((min_bw) as u32)))) { break '__kf_loop_2; }
                    {
                        { { let __v: u32 = (0 as u32); rule_num = __v; __v }; { let __v: *mut cur_reg_rule = rule_start_ptr; cur_rule_ptr = __v; __v } };
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = cur_rule_ptr; let __nv = (__old).wrapping_offset(1); cur_rule_ptr = __nv; __old }; { let __old = rule_num; let __nv = (__old).wrapping_add(1); rule_num = __nv; __old } }; }
                            if !(((rule_num) < (num_reg_rules))) { break '__kf_loop_3; }
                            if (((((((((*(cur_rule_ptr)).start_freq) as u32)) <= (((((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).center_freq).wrapping_sub({ let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))) && ((((((*(cur_rule_ptr)).end_freq) as u32)) >= (((((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).center_freq).wrapping_add({ let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))))) && (((((min_bw) as u32)) <= (bw)))) {
                                found_rule_ptr = cur_rule_ptr;
                                break '__kf_loop_3;
                            }
                        }
                    }
                    if !(found_rule_ptr).is_null() {
                        break '__kf_loop_2;
                    }
                }
            }
            if !(found_rule_ptr).is_null() {
                ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).max_bw = ((bw) as u16);
                reg_fill_channel_info(chan_enum, found_rule_ptr, mas_chan_list, min_bw);
                if ((((start_chan) == ((0 as u32)))) && (((((((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).max_bw) as i32)) < ((20 as i32))))) {
                    { let __lp = ((&raw mut ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                    ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
                }
            }
        }
    }
}

// source line 338
unsafe extern "C" fn reg_update_max_bw_per_rule(mut num_reg_rules: u32, mut reg_rule_start: *mut cur_reg_rule, mut max_bw: u16, mut country_max_allowed_bw: *mut u32) {
    let mut count: u32 = 0 as u32;
    {
        count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < (num_reg_rules))) { break '__kf_loop_1; }
            ((*(reg_rule_start).wrapping_offset((count) as isize))).max_bw = (({ let mut __UNIQUE_ID_x__1166: u16 = ((*(reg_rule_start).wrapping_offset((count) as isize))).max_bw;
let mut __UNIQUE_ID_y__1167: u16 = max_bw;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__1166) as i32)) < (((__UNIQUE_ID_y__1167) as i32))) { ((__UNIQUE_ID_x__1166) as i32) } else { ((__UNIQUE_ID_y__1167) as i32) }) }) as u16);
            if ((((((*(reg_rule_start).wrapping_offset((count) as isize))).max_bw) as u32)) > ((*(country_max_allowed_bw)))) {
                (*(country_max_allowed_bw)) = ((((*(reg_rule_start).wrapping_offset((count) as isize))).max_bw) as u32);
            }
        }
    }
}

// source line 362
unsafe extern "C" fn reg_bw_floor(mut in_bw: u16) -> u16 {
    static chwidth_array: [u16; 7] = unsafe { { let mut __init: [u16; 7] = core::mem::zeroed();
__init[0] = (((5 as i32)) as u16);
__init[1] = (((10 as i32)) as u16);
__init[2] = (((20 as i32)) as u16);
__init[3] = (((40 as i32)) as u16);
__init[4] = (((80 as i32)) as u16);
__init[5] = (((160 as i32)) as u16);
__init[6] = (((320 as i32)) as u16);
__init } };
    let mut i: i16 = 0 as i16;
    {
        i = (((6 as u64)) as i16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((((i) as i32)) >= ((0 as i32)))) { break '__kf_loop_1; }
            if ((((in_bw) as i32)) >= ((((*((((&raw const (chwidth_array))) as *const u16)).wrapping_offset((i) as isize))) as i32))) {
                return (*((((&raw const (chwidth_array))) as *const u16)).wrapping_offset((i) as isize));
            }
        }
    }
    return (0 as u16);
}

// source line 385
unsafe extern "C" fn reg_find_enhanced_bw(mut reg_rule_ptr: *mut cur_reg_rule, mut cur_idx: u32, mut max_reg_bw: u16) -> u16 {
    let mut cur_rule_diff_freq: u16 = 0 as u16;
    let mut next_rule_diff_freq: u16 = 0 as u16;
    let mut new_bw: u16 = 0 as u16;
    let mut enhanced_bw: u16 = 0 as u16;
    cur_rule_diff_freq = ((((((((*(reg_rule_ptr).wrapping_offset((cur_idx) as isize))).end_freq) as i32)).wrapping_sub(((((*(reg_rule_ptr).wrapping_offset((cur_idx) as isize))).start_freq) as i32)))) as u16);
    next_rule_diff_freq = ((((((((*(reg_rule_ptr).wrapping_offset((((cur_idx).wrapping_add((((1 as i32)) as u32)))) as isize))).end_freq) as i32)).wrapping_sub(((((*(reg_rule_ptr).wrapping_offset((((cur_idx).wrapping_add((((1 as i32)) as u32)))) as isize))).start_freq) as i32)))) as u16);
    new_bw = (((if ((((max_reg_bw) as i32)) < (((((cur_rule_diff_freq) as i32)).wrapping_add(((next_rule_diff_freq) as i32))))) { ((max_reg_bw) as i32) } else { ((((cur_rule_diff_freq) as i32)).wrapping_add(((next_rule_diff_freq) as i32))) })) as u16);
    enhanced_bw = reg_bw_floor(new_bw);
    return enhanced_bw;
}

// source line 412
unsafe extern "C" fn reg_do_auto_bw_correction(mut num_reg_rules: u32, mut reg_rule_ptr: *mut cur_reg_rule, mut max_bw: u16) {
    let mut count: u32 = 0 as u32;
    let mut enhanced_bw: u16 = 0 as u16;
    {
        count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < (((num_reg_rules).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
            if ((((((*(reg_rule_ptr).wrapping_offset((count) as isize))).end_freq) as i32)) == (((((*(reg_rule_ptr).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize))).start_freq) as i32))) {
                enhanced_bw = reg_find_enhanced_bw(reg_rule_ptr, count, max_bw);
                ((*(reg_rule_ptr).wrapping_offset((count) as isize))).max_bw = enhanced_bw;
                ((*(reg_rule_ptr).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize))).max_bw = enhanced_bw;
            }
        }
    }
}

// source line 437
unsafe extern "C" fn reg_modify_chan_list_for_dfs_channels(mut chan_list: *mut regulatory_channel, mut dfs_enabled: bool) {
    let mut chan_enum: u32 = 0 as u32;
    if dfs_enabled {
        return;
    }
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)) & ((8 as u64)))) != 0 {
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 469
unsafe extern "C" fn reg_get_connected_chan_for_mode(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut device_mode: u32, mut start_freq: u16, mut end_freq: u16) -> *mut wlan_channel {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut callback: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32) -> *mut wlan_channel> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32) -> *mut wlan_channel>::None);
    pdev = (*(pdev_priv_obj)).pdev_ptr;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"reg_get_connected_chan_for_mode\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_connected_chan_for_mode\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"reg_get_connected_chan_for_mode\0".as_ptr()) as *const u8));
    if (((*(psoc_priv_obj)).conn_chan_cb).cbk).is_some() {
        callback = ((*(psoc_priv_obj)).conn_chan_cb).cbk;
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
    if (callback).is_some() {
        return ((callback).unwrap_unchecked())(psoc, device_mode, ((start_freq) as u32), ((end_freq) as u32));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
}

// source line 512
unsafe extern "C" fn reg_get_active_6ghz_freq_range_with_fcc_set(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut bonded_chan: *mut bonded_channel_freq) {
    let mut conn_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut conn_chan_sta: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut conn_chan_cli: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut max_width: u32 = (((8 as i32)) as u32);
    let mut start_freq_6g: u16 = 0 as u16;
    let mut end_freq_6g: u16 = 0 as u16;
    let mut conn_freq: u16 = (0 as u16);
    let mut cur_bonded_chans: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    start_freq_6g = ((((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset(((42 as i32)) as isize))).center_freq) as u16);
    end_freq_6g = ((((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset(((101 as i32)) as isize))).center_freq) as u16);
    conn_chan_sta = reg_get_connected_chan_for_mode(pdev_priv_obj, (0 as u32), start_freq_6g, end_freq_6g);
    conn_chan_cli = reg_get_connected_chan_for_mode(pdev_priv_obj, (((2 as i32)) as u32), start_freq_6g, end_freq_6g);
    if ((!(conn_chan_sta).is_null()) && (!(conn_chan_cli).is_null())) {
        max_width = (if (((*(conn_chan_sta)).ch_width) > ((*(conn_chan_cli)).ch_width)) { (*(conn_chan_sta)).ch_width } else { (*(conn_chan_cli)).ch_width });
    } else {
        if !(conn_chan_sta).is_null() {
            max_width = (*(conn_chan_sta)).ch_width;
        } else {
            if !(conn_chan_cli).is_null() {
                max_width = (*(conn_chan_cli)).ch_width;
            }
        }
    }
    if ((max_width) < ((((8 as i32)) as u32))) {
        conn_chan = reg_get_connected_chan_for_mode(pdev_priv_obj, (((1 as i32)) as u32), start_freq_6g, end_freq_6g);
        if ((!(conn_chan).is_null()) && (((max_width) < ((*(conn_chan)).ch_width)))) {
            max_width = (*(conn_chan)).ch_width;
        }
        conn_chan = reg_get_connected_chan_for_mode(pdev_priv_obj, (((3 as i32)) as u32), start_freq_6g, end_freq_6g);
        if ((!(conn_chan).is_null()) && (((max_width) < ((*(conn_chan)).ch_width)))) {
            max_width = (*(conn_chan)).ch_width;
        }
        if !(conn_chan_sta).is_null() {
            conn_freq = (*(conn_chan_sta)).ch_freq;
        } else {
            if !(conn_chan_cli).is_null() {
                conn_freq = (*(conn_chan_cli)).ch_freq;
            }
        }
        if ((max_width) == ((0 as u32))) {
            (*(bonded_chan)).start_freq = conn_freq;
            (*(bonded_chan)).end_freq = conn_freq;
        } else {
            cur_bonded_chans = reg_get_bonded_chan_entry(((conn_freq) as u32), max_width, (0 as u32));
            if !(cur_bonded_chans).is_null() {
                qdf_mem_copy(((bonded_chan) as *mut core::ffi::c_void), ((cur_bonded_chans) as *const core::ffi::c_void), (((4u64)) as u32));
            }
        }
    }
}

// source line 599
unsafe extern "C" fn reg_is_lpi_cli_supp_pwr_mode(mut supp_pwr_mode: i32) -> bool {
    return ((((supp_pwr_mode) == ((4 as i32)))) || (((supp_pwr_mode) == ((7 as i32)))));
}

// source line 616
unsafe extern "C" fn reg_modify_super_chan_list_for_indoor_channels(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut chn_idx: u16, mut pwr_mode: i32) {
    let mut super_chan_list: *mut super_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut super_chan_info);
    if (!(reg_is_lpi_cli_supp_pwr_mode(pwr_mode))) {
        return;
    }
    super_chan_list = (((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info);
    if (!((*(pdev_priv_obj)).indoor_chan_enabled)) {
        if (!(reg_is_chan_disabled((*((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize)), (*((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).state_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize))))) {
            { let __lp = ((((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
            (*((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).state_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize)) = (((2 as i32)) as u32);
        }
    }
    if ((((((*(pdev_priv_obj)).force_ssc_disable_indoor_channel) as i32)) != 0) && (((((*(pdev_priv_obj)).sap_state) as i32)) != 0)) {
        if (!(reg_is_chan_disabled((*((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize)), (*((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).state_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize))))) {
            { let __lp = ((((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
            (*((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).state_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize)) = (0 as u32);
        }
    }
}

// source line 660
unsafe extern "C" fn reg_get_6g_chan_idx_for_freq(mut freq: u32) -> u16 {
    let mut freq_idx: u32 = reg_get_chan_enum_for_freq(freq);
    return reg_convert_enum_to_6g_idx(freq_idx);
}

// source line 669
unsafe extern "C" fn reg_dis_6g_chan_in_super_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut chan_info: *mut super_chan_info, mut pwr_type: i32, mut chn_idx: u16) {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut bonded_chan: *mut bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bonded_channel_freq);
    let mut active_6g_start: u32 = (((102 as i32)) as u32);
    let mut active_6g_end: u32 = (((102 as i32)) as u32);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"pdev is NULL\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(chan_info).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"chan_info is NULL\0".as_ptr()) as *const u8));
        return;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    bonded_chan = ((__qdf_mem_malloc((4u64), ((b"reg_dis_6g_chan_in_super_chan_list\0".as_ptr()) as *const u8), (((691 as i32)) as u32))) as *mut bonded_channel_freq);
    if (!(!(bonded_chan).is_null())) {
        return;
    }
    qdf_mem_zero(((bonded_chan) as *mut core::ffi::c_void), (((4u64)) as u32));
    if reg_get_keep_6ghz_sta_cli_connection(pdev) {
        reg_get_active_6ghz_freq_range_with_fcc_set(pdev_priv_obj, bonded_chan);
    }
    if ((((((*(bonded_chan)).start_freq) as i32)) != 0) && (((((*(bonded_chan)).end_freq) as i32)) != 0)) {
        active_6g_start = ((reg_get_6g_chan_idx_for_freq((((*(bonded_chan)).start_freq) as u32))) as u32);
        active_6g_end = ((reg_get_6g_chan_idx_for_freq((((*(bonded_chan)).end_freq) as u32))) as u32);
    }
    __qdf_mem_free(((bonded_chan) as *mut core::ffi::c_void));
    if (!(reg_is_6ghz_band_set(pdev))) {
        if (((((((reg_is_chan_enum_invalid(active_6g_start)) as i32)) != 0) || ((((reg_is_chan_enum_invalid(active_6g_end)) as i32)) != 0))) || ((!(((((((chn_idx) as u32)) >= (active_6g_start))) && (((((chn_idx) as u32)) <= (active_6g_end)))))))) {
            reg_dis_chan_state_and_flags((((((((&raw mut (*(chan_info)).state_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize))) as *mut u32), (((((((&raw mut (*(chan_info)).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize))) as *mut u32));
        }
    }
}

// source line 748
unsafe extern "C" fn reg_modify_chan_list_for_indoor_channels(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut chan_enum: u32 = 0 as u32;
    let mut chan_list: *mut regulatory_channel = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    if (!((*(pdev_priv_obj)).indoor_chan_enabled)) {
        {
            chan_enum = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
                if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
                if (((((!(((((1 as u64)) & (((((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)))) != 0))) && (((((512 as u64)) & (((((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)))) != 0))) && ((!(((((((*(pdev_priv_obj)).p2p_indoor_ch_support) as i32)) != 0) && ((((reg_is_5ghz_ch_freq(((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq)) as i32)) != 0)))))) {
                    ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (((2 as i32)) as u32);
                    { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
                }
            }
        }
    }
    if ((((((*(pdev_priv_obj)).force_ssc_disable_indoor_channel) as i32)) != 0) && (((((*(pdev_priv_obj)).sap_state) as i32)) != 0)) {
        {
            chan_enum = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
                if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_2; }
                if (((!(((((1 as u64)) & (((((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)))) != 0))) && (((((512 as u64)) & (((((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)))) != 0)) {
                    ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
                    { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                }
            }
        }
    }
}

// source line 793
unsafe extern "C" fn reg_modify_chan_list_for_indoor_concurrency(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut indoor_list: *mut indoor_concurrency_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut indoor_concurrency_list);
    let mut chan_list: *mut regulatory_channel = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    let mut chan: u32 = 0 as u32;
    let mut min_enum: u32 = 0 as u32;
    let mut max_enum: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    if ((((((((*(pdev_priv_obj)).indoor_chan_enabled) as i32)) != 0) || (((((*(pdev_priv_obj)).p2p_indoor_ch_support) as i32)) != 0))) || ((!((*(pdev_priv_obj)).sta_sap_scc_on_indoor_channel)))) {
        return;
    }
    indoor_list = (((&raw mut (*(pdev_priv_obj)).indoor_list)) as *mut indoor_concurrency_list);
    if (!(!(indoor_list).is_null())) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = indoor_list; let __nv = (__old).wrapping_offset(1); indoor_list = __nv; __old } }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((((*(indoor_list)).freq) == ((0 as u32)))) && ((((((*(indoor_list)).vdev_id) as i32)) == ((255 as i32))))) {
                continue '__kf_loop_1;
            }
            if (!(!((*(indoor_list)).chan_range).is_null())) {
                min_enum = reg_get_chan_enum_for_freq((*(indoor_list)).freq);
                max_enum = min_enum;
            } else {
                min_enum = reg_get_chan_enum_for_freq((((*((*(indoor_list)).chan_range)).start_freq) as u32));
                max_enum = reg_get_chan_enum_for_freq((((*((*(indoor_list)).chan_range)).end_freq) as u32));
            }
            if ((((min_enum) == ((((102 as i32)) as u32)))) || (((max_enum) == ((((102 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            {
                chan = min_enum;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chan; let __nv = (__old).wrapping_add(1); chan = __nv; __old }; }
                    if !(((chan) <= (max_enum))) { break '__kf_loop_2; }
                    if (((((((((*(chan_list).wrapping_offset((chan) as isize))).chan_flags) as u64)) & ((512 as u64)))) != 0) && ((!((((((((*(chan_list).wrapping_offset((chan) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)))) {
                        { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
}

// source line 867
unsafe extern "C" fn reg_modify_inactive_6g_channels(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut chan_list: *mut regulatory_channel) {
    let mut chan_enum: u32 = 0 as u32;
    let mut bonded_chans: *mut bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bonded_channel_freq);
    let mut active_6g_start: u32 = (((102 as i32)) as u32);
    let mut active_6g_end: u32 = (((102 as i32)) as u32);
    bonded_chans = ((__qdf_mem_malloc((4u64), ((b"reg_modify_inactive_6g_channels\0".as_ptr()) as *const u8), (((876 as i32)) as u32))) as *mut bonded_channel_freq);
    if (!(!(bonded_chans).is_null())) {
        return;
    }
    qdf_mem_zero(((bonded_chans) as *mut core::ffi::c_void), (((4u64)) as u32));
    reg_get_active_6ghz_freq_range_with_fcc_set(pdev_priv_obj, bonded_chans);
    if ((((((*(bonded_chans)).start_freq) as i32)) != 0) && (((((*(bonded_chans)).end_freq) as i32)) != 0)) {
        active_6g_start = reg_get_chan_enum_for_freq((((*(bonded_chans)).start_freq) as u32));
        active_6g_end = reg_get_chan_enum_for_freq((((*(bonded_chans)).end_freq) as u32));
    }
    __qdf_mem_free(((bonded_chans) as *mut core::ffi::c_void));
    __qdf_trace_noop((((81 as i32)) as u32), ((b"disabling 6G\0".as_ptr()) as *const u8));
    {
        chan_enum = (((42 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) <= ((((101 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((!(reg_is_chan_enum_invalid(active_6g_start)))) && ((!(reg_is_chan_enum_invalid(active_6g_end)))))) && (((((chan_enum) >= (active_6g_start))) && (((chan_enum) <= (active_6g_end)))))) {
                continue '__kf_loop_1;
            }
            { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
            ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
        }
    }
}

// source line 921
unsafe extern "C" fn reg_modify_chan_list_for_band_6G(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut chan_list: *mut regulatory_channel) {
    let mut chan_enum: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (*(pdev_priv_obj)).pdev_ptr;
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"pdev is NULL\0".as_ptr()) as *const u8));
        return;
    }
    if reg_get_keep_6ghz_sta_cli_connection(pdev) {
        reg_modify_inactive_6g_channels(pdev_priv_obj, chan_list);
    } else {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"disabling 6G\0".as_ptr()) as *const u8));
        {
            chan_enum = (((42 as i32)) as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
                if !(((chan_enum) <= ((((101 as i32)) as u32)))) { break '__kf_loop_1; }
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
            }
        }
    }
}

// source line 956
unsafe extern "C" fn reg_modify_secondary_cur_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut band_bitmap: u32 = (*(pdev_priv_obj)).band_capability;
    if (!((band_bitmap) != 0)) {
        return;
    }
    if (!((((((band_bitmap) as u64)) & ((4 as u64)))) != 0)) {
        reg_modify_chan_list_for_band_6G(pdev_priv_obj, (((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel));
    }
}

// source line 985
unsafe extern "C" fn reg_modify_chan_list_for_band(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut chan_enum: u32 = 0 as u32;
    let mut chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut band_bitmap: u32 = (*(pdev_priv_obj)).band_capability;
    if (!((band_bitmap) != 0)) {
        return;
    }
    chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    if (!((((((band_bitmap) as u64)) & ((2 as u64)))) != 0)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"disabling 5G\0".as_ptr()) as *const u8));
        {
            chan_enum = (((14 as i32)) as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
                if !(((chan_enum) <= ((((41 as i32)) as u32)))) { break '__kf_loop_1; }
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
            }
        }
    }
    if (!((((((band_bitmap) as u64)) & ((1 as u64)))) != 0)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"disabling 2G\0".as_ptr()) as *const u8));
        {
            chan_enum = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
                if !(((chan_enum) <= ((((13 as i32)) as u32)))) { break '__kf_loop_2; }
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
            }
        }
    }
    if (!((((((band_bitmap) as u64)) & ((4 as u64)))) != 0)) {
        reg_modify_chan_list_for_band_6G(pdev_priv_obj, chan_list);
    }
}

// source line 1031
unsafe extern "C" fn reg_get_tx_power_for_fcc_channel(mut chan_list: *mut regulatory_channel, mut fcc_rule: *mut cur_fcc_rule) -> bool {
    let mut index: i32 = (0 as i32);
    if (((!(!(chan_list).is_null()))) || ((!(!(fcc_rule).is_null())))) {
        return ((0 as i32)) != 0;
    }
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((*(chan_list)).center_freq) == (((((*(fcc_rule).wrapping_offset((index) as isize))).center_freq) as u32))) {
                (*(chan_list)).tx_power = ((((*(fcc_rule).wrapping_offset((index) as isize))).tx_power) as i32);
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1055
unsafe extern "C" fn reg_modify_chan_list_for_fcc_channel(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut chan_list: *mut regulatory_channel = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    let mut fcc_rules: *mut cur_fcc_rule = (((&raw mut (*(pdev_priv_obj)).fcc_rules_ptr)) as *mut cur_fcc_rule);
    if (!((*(pdev_priv_obj)).set_fcc_channel)) {
        return;
    }
    if (((!(!(chan_list).is_null()))) || ((!(!(fcc_rules).is_null())))) {
        return;
    }
    if (!(reg_get_tx_power_for_fcc_channel(((((chan_list).wrapping_offset(((11 as i32)) as isize))) as *mut regulatory_channel), fcc_rules))) {
        ((*(chan_list).wrapping_offset(((11 as i32)) as isize))).tx_power = (8 as i32);
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Channel 12 not found from BDF\0".as_ptr()) as *const u8));
    }
    if (!(reg_get_tx_power_for_fcc_channel(((((chan_list).wrapping_offset(((12 as i32)) as isize))) as *mut regulatory_channel), fcc_rules))) {
        ((*(chan_list).wrapping_offset(((12 as i32)) as isize))).tx_power = (2 as i32);
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Channel 13 not found from BDF\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"Channel 12 tx_power = %d, 13 tx_power = %d\0".as_ptr()) as *const u8), ((*(chan_list).wrapping_offset(((11 as i32)) as isize))).tx_power, ((*(chan_list).wrapping_offset(((12 as i32)) as isize))).tx_power);
}

// source line 1094
unsafe extern "C" fn reg_modify_chan_list_for_chan_144(mut chan_list: *mut regulatory_channel, mut en_chan_144: bool) {
    let mut chan_enum: u32 = 0 as u32;
    if en_chan_144 {
        return;
    }
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq) == ((((5720 as i32)) as u32))) {
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
            }
        }
    }
}

// source line 1116
unsafe extern "C" fn reg_modify_chan_list_for_nol_list(mut chan_list: *mut regulatory_channel) {
    let mut chan_enum: u32 = 0 as u32;
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((*(chan_list).wrapping_offset((chan_enum) as isize))).nol_chan {
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 1137
unsafe extern "C" fn reg_modify_chan_list_for_static_puncture(mut chan_list: *mut regulatory_channel) {
    let mut chan_enum: u32 = 0 as u32;
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*(chan_list).wrapping_offset((chan_enum) as isize))).is_static_punctured) != 0 {
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 1164
unsafe extern "C" fn reg_find_low_limit_chan_enum(mut chan_list: *mut regulatory_channel, mut low_freq: u32, mut low_limit: *mut u32) {
    let mut chan_enum: u32 = 0 as u32;
    let mut min_bw: u16 = 0 as u16;
    let mut max_bw: u16 = 0 as u16;
    let mut center_freq: u32 = 0 as u32;
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            min_bw = ((*(chan_list).wrapping_offset((chan_enum) as isize))).min_bw;
            max_bw = ((*(chan_list).wrapping_offset((chan_enum) as isize))).max_bw;
            center_freq = ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq;
            if ((((center_freq).wrapping_sub((({ let __a: i32 = ((min_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))) >= (low_freq)) {
                if ((((center_freq).wrapping_sub((({ let __a: i32 = ((max_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))) < (low_freq)) {
                    if ((((max_bw) as i32)) <= ((20 as i32))) {
                        max_bw = ((((((center_freq).wrapping_sub(low_freq))).wrapping_mul((((2 as i32)) as u32)))) as u16);
                    }
                    if ((((max_bw) as i32)) < (((min_bw) as i32))) {
                        max_bw = min_bw;
                    }
                    ((*(chan_list).wrapping_offset((chan_enum) as isize))).max_bw = max_bw;
                }
                (*(low_limit)) = chan_enum;
                break '__kf_loop_1;
            }
        }
    }
}

// source line 1200
unsafe extern "C" fn reg_find_high_limit_chan_enum(mut chan_list: *mut regulatory_channel, mut high_freq: u32, mut high_limit: *mut u32) {
    let mut chan_enum: u32 = 0 as u32;
    let mut min_bw: u16 = 0 as u16;
    let mut max_bw: u16 = 0 as u16;
    let mut center_freq: u32 = 0 as u32;
    {
        chan_enum = (((101 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_sub(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) >= ((0 as u32)))) { break '__kf_loop_1; }
            min_bw = ((*(chan_list).wrapping_offset((chan_enum) as isize))).min_bw;
            max_bw = ((*(chan_list).wrapping_offset((chan_enum) as isize))).max_bw;
            center_freq = ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq;
            if ((((center_freq).wrapping_add((({ let __a: i32 = ((min_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))) <= (high_freq)) {
                if ((((center_freq).wrapping_add((({ let __a: i32 = ((max_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))) > (high_freq)) {
                    if ((((max_bw) as i32)) <= ((20 as i32))) {
                        max_bw = ((((((high_freq).wrapping_sub(center_freq))).wrapping_mul((((2 as i32)) as u32)))) as u16);
                    }
                    if ((((max_bw) as i32)) < (((min_bw) as i32))) {
                        max_bw = min_bw;
                    }
                    ((*(chan_list).wrapping_offset((chan_enum) as isize))).max_bw = max_bw;
                }
                (*(high_limit)) = chan_enum;
                break '__kf_loop_1;
            }
            if ((chan_enum) == ((0 as u32))) {
                break '__kf_loop_1;
            }
        }
    }
}

// source line 1286
#[inline(always)]
unsafe extern "C" fn reg_modify_chan_list_for_outdoor(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
}

// source line 1303
unsafe extern "C" fn reg_modify_chan_list_for_freq_range(mut chan_list: *mut regulatory_channel, mut low_freq_2g: u32, mut high_freq_2g: u32, mut low_freq_5g: u32, mut high_freq_5g: u32) {
    let mut low_limit_2g: u32 = (((102 as i32)) as u32);
    let mut high_limit_2g: u32 = (((102 as i32)) as u32);
    let mut low_limit_5g: u32 = (((102 as i32)) as u32);
    let mut high_limit_5g: u32 = (((102 as i32)) as u32);
    let mut chan_enum: u32 = 0 as u32;
    let mut chan_in_range: bool = false;
    reg_find_low_limit_chan_enum(chan_list, low_freq_2g, (((&raw mut (low_limit_2g))) as *mut u32));
    reg_find_low_limit_chan_enum(chan_list, low_freq_5g, (((&raw mut (low_limit_5g))) as *mut u32));
    reg_find_high_limit_chan_enum(chan_list, high_freq_2g, (((&raw mut (high_limit_2g))) as *mut u32));
    reg_find_high_limit_chan_enum(chan_list, high_freq_5g, (((&raw mut (high_limit_5g))) as *mut u32));
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            chan_in_range = ((0 as i32)) != 0;
            if ((((((((low_limit_2g) <= (chan_enum))) && (((high_limit_2g) >= (chan_enum))))) && (((low_limit_2g) != ((((102 as i32)) as u32)))))) && (((high_limit_2g) != ((((102 as i32)) as u32))))) {
                chan_in_range = ((1 as i32)) != 0;
            }
            if ((((((((low_limit_5g) <= (chan_enum))) && (((high_limit_5g) >= (chan_enum))))) && (((low_limit_5g) != ((((102 as i32)) as u32)))))) && (((high_limit_5g) != ((((102 as i32)) as u32))))) {
                chan_in_range = ((1 as i32)) != 0;
            }
            if (!(chan_in_range)) {
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
            }
        }
    }
}

// source line 1351
unsafe extern "C" fn reg_propagate_6g_mas_channel_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut mas_chan_params: *mut mas_chan_params) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut src_6g_chan: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut dst_6g_chan: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut size_of_6g_chan_list: u32 = (((2160 as u64)) as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            qdf_mem_copy((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_ap)) as *mut [regulatory_channel; 60])).wrapping_offset((i) as isize))) as *mut regulatory_channel)) as *mut core::ffi::c_void), (((((((((&raw mut (*(mas_chan_params)).mas_chan_list_6g_ap)) as *mut [regulatory_channel; 60])).wrapping_offset((i) as isize))) as *mut regulatory_channel)) as *const core::ffi::c_void), size_of_6g_chan_list);
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                    dst_6g_chan = (((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset((i) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset((j) as isize))) as *mut regulatory_channel);
                    src_6g_chan = (((((((((((&raw mut (*(mas_chan_params)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset((i) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset((j) as isize))) as *mut regulatory_channel);
                    qdf_mem_copy(((dst_6g_chan) as *mut core::ffi::c_void), ((src_6g_chan) as *const core::ffi::c_void), size_of_6g_chan_list);
                }
            }
        }
    }
    (*(pdev_priv_obj)).reg_cur_6g_client_mobility_type = (*(mas_chan_params)).client_type;
    (*(pdev_priv_obj)).reg_target_client_type = (*(mas_chan_params)).client_type;
    (*(pdev_priv_obj)).reg_rnr_tpe_usable = (*(mas_chan_params)).rnr_tpe_usable;
    (*(pdev_priv_obj)).reg_unspecified_ap_usable = (*(mas_chan_params)).unspecified_ap_usable;
    (*(pdev_priv_obj)).is_6g_channel_list_populated = (*(mas_chan_params)).is_6g_channel_list_populated;
    reg_set_afc_power_event_received((*(pdev_priv_obj)).pdev_ptr, ((0 as i32)) != 0);
    (*(pdev_priv_obj)).reg_6g_superid = (*(mas_chan_params)).reg_6g_superid;
    (*(pdev_priv_obj)).reg_6g_thresh_priority_freq = (*(mas_chan_params)).reg_6g_thresh_priority_freq;
}

// source line 1443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_ap_pwr_type(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut ap_pwr_type: u32 = (((4 as i32)) as u32);
    let mut num_rules: *mut u8 = (((&raw mut ((*(pdev_priv_obj)).reg_rules).num_of_6g_ap_reg_rules)) as *mut u8);
    if (((((wlan_reg_is_afc_power_event_received((*(pdev_priv_obj)).pdev_ptr)) as i32)) != 0) && (((((*(num_rules).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0)) {
        ap_pwr_type = (((1 as i32)) as u32);
    } else {
        if (*(pdev_priv_obj)).indoor_chan_enabled {
            if ((*(num_rules).wrapping_offset(((0 as i32)) as isize))) != 0 {
                ap_pwr_type = (0 as u32);
            } else {
                if ((*(num_rules).wrapping_offset(((2 as i32)) as isize))) != 0 {
                    ap_pwr_type = (((2 as i32)) as u32);
                }
            }
        } else {
            if ((*(num_rules).wrapping_offset(((2 as i32)) as isize))) != 0 {
                ap_pwr_type = (((2 as i32)) as u32);
            }
        }
    }
    (*(pdev_priv_obj)).reg_cur_6g_ap_pwr_type = ap_pwr_type;
    __qdf_trace_noop((((81 as i32)) as u32), ((b"indoor_chan_enabled %d ap_pwr_type %d\0".as_ptr()) as *const u8), (((*(pdev_priv_obj)).indoor_chan_enabled) as i32), ap_pwr_type);
}

// source line 1485
unsafe extern "C" fn reg_fill_c2c_supp_in_pdev_mas_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut mas_chan_params: *mut mas_chan_params) {
    (*(pdev_priv_obj)).is_c2c_supp = (*(mas_chan_params)).is_c2c_supp;
}

// source line 1499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_init_pdev_mas_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut mas_chan_params: *mut mas_chan_params) {
    qdf_mem_copy((((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)) as *mut core::ffi::c_void), (((((&raw mut (*(mas_chan_params)).mas_chan_list)) as *mut regulatory_channel)) as *const core::ffi::c_void), (((3672 as u64)) as u32));
    reg_propagate_6g_mas_channel_list(pdev_priv_obj, mas_chan_params);
    (*(pdev_priv_obj)).dfs_region = (*(mas_chan_params)).dfs_region;
    (*(pdev_priv_obj)).phybitmap = (*(mas_chan_params)).phybitmap;
    (*(pdev_priv_obj)).reg_dmn_pair = (((*(mas_chan_params)).reg_dmn_pair) as u16);
    (*(pdev_priv_obj)).ctry_code = (*(mas_chan_params)).ctry_code;
    (*(pdev_priv_obj)).def_region_domain = (((*(mas_chan_params)).reg_dmn_pair) as u16);
    (*(pdev_priv_obj)).def_country_code = (*(mas_chan_params)).ctry_code;
    qdf_mem_copy((((((&raw mut (*(pdev_priv_obj)).default_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(mas_chan_params)).default_country)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(pdev_priv_obj)).current_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(mas_chan_params)).current_country)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    reg_fill_c2c_supp_in_pdev_mas_chan_list(pdev_priv_obj, mas_chan_params);
}

// source line 1535
unsafe extern "C" fn reg_modify_chan_list_for_cached_channels(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut num_cache_channels: u32 = (*(pdev_priv_obj)).num_cache_channels;
    let mut cur_chan_list: *mut regulatory_channel = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    let mut sec_chan_list: *mut regulatory_channel = (((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel);
    let mut cache_chan_list: *mut regulatory_channel = (((&raw mut (*(pdev_priv_obj)).cache_disable_chan_list)) as *mut regulatory_channel);
    if (!((num_cache_channels) != 0)) {
        return;
    }
    if (*(pdev_priv_obj)).disable_cached_channels {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_cache_channels))) { break '__kf_loop_1; }
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((102 as i32)) as u32)))) { break '__kf_loop_2; }
                        if ((((*(cache_chan_list).wrapping_offset((i) as isize))).center_freq) == (((*(cur_chan_list).wrapping_offset((j) as isize))).center_freq)) {
                            ((*(cur_chan_list).wrapping_offset((j) as isize))).state = (0 as u32);
                            { let __lp = ((&raw mut ((*(cur_chan_list).wrapping_offset((j) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                        }
                        if ((((*(cache_chan_list).wrapping_offset((i) as isize))).center_freq) == (((*(sec_chan_list).wrapping_offset((j) as isize))).center_freq)) {
                            ((*(sec_chan_list).wrapping_offset((j) as isize))).state = (0 as u32);
                            { let __lp = ((&raw mut ((*(sec_chan_list).wrapping_offset((j) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        }
    }
}

// source line 1587
unsafe extern "C" fn reg_modify_chan_list_for_srd_channels(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel) {
    let mut chan_enum: u32 = 0 as u32;
    if (!(reg_is_etsi_regdmn(pdev))) {
        return;
    }
    if reg_is_etsi_srd_chan_allowed_master_mode(pdev) {
        return;
    }
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0 {
                continue '__kf_loop_1;
            }
            if reg_is_etsi_srd_chan_for_freq(pdev, ((((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq) as u16)) {
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (((2 as i32)) as u32);
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 1632
#[inline(always)]
unsafe extern "C" fn reg_is_disabling_5dot9_needed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (((!(reg_is_5dot9_ghz_supported(psoc)))) || ((!(reg_is_regdb_offloaded(psoc)))));
}

// source line 1658
unsafe extern "C" fn reg_modify_chan_list_for_5dot9_ghz_channels(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel) {
    let mut chan_enum: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(reg_is_fcc_regdmn(pdev))) {
        return;
    }
    if reg_is_disabling_5dot9_needed(psoc) {
        {
            chan_enum = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
                if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
                if reg_is_5dot9_ghz_freq(pdev, ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq) {
                    ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
                    ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags = (((1 as u64)) as u32);
                }
            }
        }
        return;
    }
    if reg_is_5dot9_ghz_chan_allowed_master_mode(pdev) {
        return;
    }
    {
        chan_enum = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_2; }
            if (((((((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0 {
                continue '__kf_loop_2;
            }
            if reg_is_5dot9_ghz_freq(pdev, ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq) {
                ((*(chan_list).wrapping_offset((chan_enum) as isize))).state = (((2 as i32)) as u32);
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 1715
unsafe extern "C" fn reg_modify_chan_list_for_6g_edge_channels(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(reg_is_lower_6g_edge_ch_supp(psoc))) {
        ((*(chan_list).wrapping_offset(((42 as i32)) as isize))).state = (0 as u32);
        { let __lp = ((&raw mut ((*(chan_list).wrapping_offset(((42 as i32)) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    }
    if reg_is_upper_6g_edge_ch_disabled(psoc) {
        ((*(chan_list).wrapping_offset(((101 as i32)) as isize))).state = (0 as u32);
        { let __lp = ((&raw mut ((*(chan_list).wrapping_offset(((101 as i32)) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 1866
#[inline(always)]
unsafe extern "C" fn reg_modify_disable_chan_list_for_unii1_and_unii2a(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
}

// source line 1904
unsafe extern "C" fn reg_append_mas_chan_list_for_6g_sp(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut master_chan_list_6g_client_sp: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    if (!(((*((((&raw mut ((*(pdev_priv_obj)).reg_rules).num_of_6g_client_reg_rules)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) != 0)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"No SP reg rules\0".as_ptr()) as *const u8));
        return;
    }
    master_chan_list_6g_client_sp = (((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset(((*(pdev_priv_obj)).reg_cur_6g_client_mobility_type) as isize))) as *mut regulatory_channel);
    {
        { { let __v: u8 = (((42 as i32)) as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old } }; }
            if !(((((((i) as i32)) <= ((101 as i32)))) && (((((j) as i32)) < ((60 as i32)))))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).state) == ((0 as u32)))) || ((((((((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)) {
                qdf_mem_copy((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))) as *mut regulatory_channel)) as *mut core::ffi::c_void), ((((((master_chan_list_6g_client_sp).wrapping_offset((j) as isize))) as *mut regulatory_channel)) as *const core::ffi::c_void), (((36u64)) as u32));
                ((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).power_type = (((1 as i32)) as u32);
            }
        }
    }
}

// source line 1945
unsafe extern "C" fn reg_append_mas_chan_list_for_6g_lpi(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut master_chan_list_6g_client_lpi: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    if (!(((*((((&raw mut ((*(pdev_priv_obj)).reg_rules).num_of_6g_client_reg_rules)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"No LPI reg rules\0".as_ptr()) as *const u8));
        return;
    }
    master_chan_list_6g_client_lpi = (((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset(((*(pdev_priv_obj)).reg_cur_6g_client_mobility_type) as isize))) as *mut regulatory_channel);
    {
        { { let __v: u8 = (((42 as i32)) as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old } }; }
            if !(((((((i) as i32)) <= ((101 as i32)))) && (((((j) as i32)) < ((60 as i32)))))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).state) == ((0 as u32)))) || ((((((((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)) {
                qdf_mem_copy((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))) as *mut regulatory_channel)) as *mut core::ffi::c_void), ((((((master_chan_list_6g_client_lpi).wrapping_offset((j) as isize))) as *mut regulatory_channel)) as *const core::ffi::c_void), (((36u64)) as u32));
                ((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).power_type = (0 as u32);
            }
        }
    }
}

// source line 1985
unsafe extern "C" fn reg_append_mas_chan_list_for_6g_vlp(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut master_chan_list_6g_client_vlp: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    if (!(((*((((&raw mut ((*(pdev_priv_obj)).reg_rules).num_of_6g_client_reg_rules)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) != 0)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"No VLP reg rules\0".as_ptr()) as *const u8));
        return;
    }
    master_chan_list_6g_client_vlp = (((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset(((*(pdev_priv_obj)).reg_cur_6g_client_mobility_type) as isize))) as *mut regulatory_channel);
    {
        { { let __v: u8 = (((42 as i32)) as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old } }; }
            if !(((((((i) as i32)) <= ((101 as i32)))) && (((((j) as i32)) < ((60 as i32)))))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).state) == ((0 as u32)))) || ((((((((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)) {
                qdf_mem_copy((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))) as *mut regulatory_channel)) as *mut core::ffi::c_void), ((((((master_chan_list_6g_client_vlp).wrapping_offset((j) as isize))) as *mut regulatory_channel)) as *const core::ffi::c_void), (((36u64)) as u32));
                ((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).power_type = (((2 as i32)) as u32);
            }
        }
    }
}

// source line 2016
unsafe extern "C" fn reg_append_mas_chan_list_for_6g(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut pdev: *mut wlan_objmgr_pdev = (*(pdev_priv_obj)).pdev_ptr;
    if (((*(pdev_priv_obj)).reg_cur_6g_client_mobility_type) >= ((((2 as i32)) as u32))) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"invalid 6G AP or client power type\0".as_ptr()) as *const u8));
        return;
    }
    if wlan_reg_is_afc_power_event_received(pdev) {
        reg_append_mas_chan_list_for_6g_sp(pdev_priv_obj);
    }
    if (*(pdev_priv_obj)).indoor_chan_enabled {
        reg_append_mas_chan_list_for_6g_lpi(pdev_priv_obj);
        reg_append_mas_chan_list_for_6g_vlp(pdev_priv_obj);
    } else {
        reg_append_mas_chan_list_for_6g_vlp(pdev_priv_obj);
        reg_append_mas_chan_list_for_6g_lpi(pdev_priv_obj);
    }
    if (!(wlan_reg_is_afc_power_event_received(pdev))) {
        reg_append_mas_chan_list_for_6g_sp(pdev_priv_obj);
    }
}

// source line 2056
unsafe extern "C" fn reg_dump_valid_6ghz_channel_list(mut chan: *mut regulatory_channel) {
    let mut buf_size: u32 = (((433 as i32)) as u32);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut len: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    buf = ((__qdf_mem_malloc(((buf_size) as u64), ((b"reg_dump_valid_6ghz_channel_list\0".as_ptr()) as *const u8), (((2063 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return;
    }
    {
        i = (((42 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = chan; let __nv = (__old).wrapping_offset(1); chan = __nv; __old } }; }
            if !(((i) <= ((((101 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*(chan)).state) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((((buf_size).wrapping_sub(len))) as u64), ((b"%d:%d:%d:%d:%d:%x \0".as_ptr()) as *const u8), (*(chan)).center_freq, (*(chan)).state, (((*(chan)).psd_flag) as i32), (*(chan)).tx_power, (((((*(chan)).psd_eirp) as i16)) as i32), (*(chan)).chan_flags)) as u32)); len = __nv; __nv };
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            if ((count) >= ((((18 as i32)) as u32))) {
                __qdf_trace_noop((((81 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), buf);
                count = (0 as u32);
                len = (0 as u32);
            }
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), buf);
    }
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
}

// source line 2098
unsafe extern "C" fn reg_dump_valid_6ghz_cur_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    __qdf_trace_noop((((81 as i32)) as u32), ((b"sta freq:state:ispsd:pwr:psd:flags(hex):\0".as_ptr()) as *const u8));
    reg_dump_valid_6ghz_channel_list((((((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset(((42 as i32)) as isize))) as *mut regulatory_channel));
    __qdf_trace_noop((((81 as i32)) as u32), ((b"sap freq:state:ispsd:pwr:psd:flags(hex):\0".as_ptr()) as *const u8));
    reg_dump_valid_6ghz_channel_list((((((((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel)).wrapping_offset(((42 as i32)) as isize))) as *mut regulatory_channel));
}

// source line 2146
#[inline(always)]
unsafe extern "C" fn reg_populate_afc_secondary_cur_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut chan_list: *mut regulatory_channel) {
}

// source line 2154
unsafe extern "C" fn reg_populate_secondary_cur_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut soc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut len_6ghz: u32 = 0 as u32;
    let mut cur_ap_power_type: u32 = (((4 as i32)) as u32);
    psoc = wlan_pdev_get_psoc((*(pdev_priv_obj)).pdev_ptr);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_populate_secondary_cur_chan_list\0".as_ptr()) as *const u8));
        return;
    }
    soc_reg = reg_get_psoc_obj(psoc);
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_populate_secondary_cur_chan_list\0".as_ptr()) as *const u8));
        return;
    }
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if (!(!(reg_tx_ops).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_tx_ops null\0".as_ptr()) as *const u8), ((b"reg_populate_secondary_cur_chan_list\0".as_ptr()) as *const u8));
        return;
    }
    if (((!(((*(reg_tx_ops)).register_master_ext_handler).is_some()))) || ((!((wlan_psoc_nif_fw_ext_cap_get(psoc, (((268435456 as i32)) as u32))) != 0)))) {
        qdf_mem_copy((((((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel)) as *mut core::ffi::c_void), (((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)) as *const core::ffi::c_void), (((3672 as u64)) as u32));
        return;
    }
    len_6ghz = (((2160 as u64)) as u32);
    chan_list = ((__qdf_mem_malloc(((len_6ghz) as u64), ((b"reg_populate_secondary_cur_chan_list\0".as_ptr()) as *const u8), (((2192 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(chan_list).is_null())) {
        return;
    }
    reg_get_cur_6g_ap_pwr_type((*(pdev_priv_obj)).pdev_ptr, (((&raw mut (cur_ap_power_type))) as *mut u32));
    if ((cur_ap_power_type) == ((0 as u32))) {
        qdf_mem_copy(((chan_list) as *mut core::ffi::c_void), (((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_ap)) as *mut [regulatory_channel; 60])).wrapping_offset(((0 as i32)) as isize))) as *mut regulatory_channel)) as *const core::ffi::c_void), len_6ghz);
    } else {
        if ((cur_ap_power_type) == ((((2 as i32)) as u32))) {
            qdf_mem_copy(((chan_list) as *mut core::ffi::c_void), (((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_ap)) as *mut [regulatory_channel; 60])).wrapping_offset(((2 as i32)) as isize))) as *mut regulatory_channel)) as *const core::ffi::c_void), len_6ghz);
        } else {
            reg_init_6ghz_master_chan(chan_list, soc_reg);
        }
    }
    reg_populate_afc_secondary_cur_chan_list(pdev_priv_obj, chan_list);
    qdf_mem_copy((((((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel)) as *mut core::ffi::c_void), (((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)) as *const core::ffi::c_void), (((1512 as u64)) as u32));
    qdf_mem_copy((((((((((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel)).wrapping_offset(((42 as i32)) as isize))) as *mut regulatory_channel)) as *mut core::ffi::c_void), ((chan_list) as *const core::ffi::c_void), len_6ghz);
    __qdf_mem_free(((chan_list) as *mut core::ffi::c_void));
    reg_modify_secondary_cur_chan_list(pdev_priv_obj);
    reg_dump_valid_6ghz_cur_chan_list(pdev_priv_obj);
}

// source line 2361
#[inline(always)]
unsafe extern "C" fn reg_modify_6g_afc_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
}

// source line 2366
unsafe extern "C" fn reg_copy_6g_cur_mas_chan_list_to_cmn(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    if (*(pdev_priv_obj)).is_6g_channel_list_populated {
        reg_append_mas_chan_list_for_6g(pdev_priv_obj);
    }
}

// source line 2421
unsafe extern "C" fn reg_modify_sec_chan_list_for_6g_edge_chan(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    reg_modify_chan_list_for_6g_edge_channels((*(pdev_priv_obj)).pdev_ptr, (((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel));
}

// source line 2517
unsafe extern "C" fn reg_modify_5g_maxbw(mut chan: *mut regulatory_channel, mut avoid_freq: *mut ch_avoid_freq_type) {
    let mut i: i32 = 0 as i32;
    let mut start: u32 = (0 as u32);
    let mut end: u32 = (0 as u32);
    let mut cur: u32 = 0 as u32;
    let mut found: bool = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((28 as i32)))) { break '__kf_loop_1; }
            cur = ((*((((&raw mut (center_5g))) as *mut chan_5g_center_freq)).wrapping_offset((i) as isize))).center_freq_20;
            if (((*(chan)).center_freq) == (cur)) {
                '__kf_loop_2: while (!(found)) {
                    let mut h_bw: u16 = 0 as u16;
                    if (((((((*(chan)).max_bw) as i32)) < ((20 as i32)))) || ((((((*(chan)).max_bw) as i32)) > ((160 as i32))))) {
                        break '__kf_loop_2;
                    }
                    match (((((*(chan)).max_bw) as i32)) as i128) {
                        160 => '__kf_sw_3: {
                            cur = ((*((((&raw mut (center_5g))) as *mut chan_5g_center_freq)).wrapping_offset((i) as isize))).center_freq_160;
                            if (!((cur) != 0)) {
                                (*(chan)).max_bw = (({ let __a: i32 = (((*(chan)).max_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
                                break '__kf_sw_3;
                            }
                            start = ((cur).wrapping_sub((((80 as i32)) as u32)));
                            end = ((cur).wrapping_add((((80 as i32)) as u32)));
                            break '__kf_sw_3;
                        },
                        80 => '__kf_sw_3: {
                            cur = ((*((((&raw mut (center_5g))) as *mut chan_5g_center_freq)).wrapping_offset((i) as isize))).center_freq_80;
                            start = ((cur).wrapping_sub((((40 as i32)) as u32)));
                            end = ((cur).wrapping_add((((40 as i32)) as u32)));
                            break '__kf_sw_3;
                        },
                        40 => '__kf_sw_3: {
                            cur = ((*((((&raw mut (center_5g))) as *mut chan_5g_center_freq)).wrapping_offset((i) as isize))).center_freq_40;
                            start = ((cur).wrapping_sub((((20 as i32)) as u32)));
                            end = ((cur).wrapping_add((((20 as i32)) as u32)));
                            break '__kf_sw_3;
                        },
                        20 => '__kf_sw_3: {
                            cur = ((*((((&raw mut (center_5g))) as *mut chan_5g_center_freq)).wrapping_offset((i) as isize))).center_freq_20;
                            start = ((cur).wrapping_sub((((10 as i32)) as u32)));
                            end = ((cur).wrapping_add((((10 as i32)) as u32)));
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            break '__kf_sw_3;
                        },
                    }
                    if (((((*(avoid_freq)).end_freq) <= (end))) && ((((*(avoid_freq)).start_freq) >= (start)))) {
                        h_bw = (({ let __a: i32 = (((*(chan)).max_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
                        (*(chan)).max_bw = (({ let mut __UNIQUE_ID_x__1169: u16 = (*(chan)).max_bw;
let mut __UNIQUE_ID_y__1170: u16 = h_bw;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__1169) as i32)) < (((__UNIQUE_ID_y__1170) as i32))) { ((__UNIQUE_ID_x__1169) as i32) } else { ((__UNIQUE_ID_y__1170) as i32) }) }) as u16);
                        continue '__kf_loop_2;
                    } else {
                        if (((((((*(avoid_freq)).start_freq) > (start))) && ((((*(avoid_freq)).start_freq) < (end))))) || ((((((*(avoid_freq)).end_freq) > (start))) && ((((*(avoid_freq)).end_freq) < (end)))))) {
                            h_bw = (({ let __a: i32 = (((*(chan)).max_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
                            (*(chan)).max_bw = (({ let mut __UNIQUE_ID_x__1172: u16 = (*(chan)).max_bw;
let mut __UNIQUE_ID_y__1173: u16 = h_bw;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__1172) as i32)) < (((__UNIQUE_ID_y__1173) as i32))) { ((__UNIQUE_ID_x__1172) as i32) } else { ((__UNIQUE_ID_y__1173) as i32) }) }) as u16);
                            continue '__kf_loop_2;
                        } else {
                            if (((((*(avoid_freq)).start_freq) >= (end))) || ((((*(avoid_freq)).end_freq) <= (start)))) {
                                found = ((1 as i32)) != 0;
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 2607
unsafe extern "C" fn reg_modify_chan_list_for_avoid_chan_ext(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut num_avoid_channels: u32 = 0 as u32;
    let mut chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut sec_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut avoid_chan_ext_list: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut num_avoid_freq: u32 = 0 as u32;
    let mut avoid_freq_ext: *mut ch_avoid_freq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_avoid_freq_type);
    let mut avoid_freq_ext_t: *mut ch_avoid_freq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_avoid_freq_type);
    let mut c_freq: u32 = 0 as u32;
    let mut avoid_tmp: u32 = 0 as u32;
    let mut s_freq: u32 = 0 as u32;
    let mut e_freq: u32 = 0 as u32;
    let mut s_freq__1: u32 = 0 as u32;
    let mut e_freq__2: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
                sec_chan_list = (((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel);
                avoid_chan_ext_list = (((&raw mut ((*(pdev_priv_obj)).avoid_chan_ext_list).chan_freq_list)) as *mut u16);
                num_avoid_channels = ((((*(pdev_priv_obj)).avoid_chan_ext_list).chan_cnt) as u32);
                psoc = wlan_pdev_get_psoc((*(pdev_priv_obj)).pdev_ptr);
                if (!(!(psoc).is_null())) {
                    return;
                }
                if (!(reg_check_coex_unsafe_chan_reg_disable(psoc))) {
                    __qdf_trace_noop((((81 as i32)) as u32), ((b"Don't disable reg channels for Coex unsafe channels\0".as_ptr()) as *const u8));
                    return;
                }
                psoc_priv_obj = reg_get_psoc_obj(psoc);
                if (!(!(psoc_priv_obj).is_null())) {
                    return;
                }
                if (((!((num_avoid_channels) != 0))) || ((!((*(psoc_priv_obj)).ch_avoid_ext_ind)))) {
                    return;
                }
                num_avoid_freq = ((*(psoc_priv_obj)).avoid_freq_ext_list).ch_avoid_range_cnt;
                avoid_freq_ext = (((&raw mut ((*(psoc_priv_obj)).avoid_freq_ext_list).avoid_freq_range)) as *mut ch_avoid_freq_type);
                i = (0 as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < (num_avoid_channels)))) {
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                j = (0 as u32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_1
            2 => {
                if (!(((j) < ((((102 as i32)) as u32))))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                avoid_tmp = (((*(avoid_chan_ext_list).wrapping_offset((i) as isize))) as u32);
                if ((((*(chan_list).wrapping_offset((j) as isize))).state) == ((0 as u32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                c_freq = ((*(chan_list).wrapping_offset((j) as isize))).center_freq;
                if ((avoid_tmp) == (c_freq)) {
                    ((*(chan_list).wrapping_offset((j) as isize))).state = (0 as u32);
                    { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((j) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                } else {
                    if reg_is_5ghz_ch_freq(c_freq) {
                        {
                            k = (0 as u32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                                if !(((k) < (num_avoid_freq))) { break '__kf_loop_1; }
                                avoid_freq_ext_t = ((((avoid_freq_ext).wrapping_offset((k) as isize))) as *mut ch_avoid_freq_type);
                                s_freq = (*(avoid_freq_ext_t)).start_freq;
                                e_freq = (*(avoid_freq_ext_t)).end_freq;
                                if (((((!(reg_is_5ghz_ch_freq(s_freq)))) && (((((s_freq).wrapping_add((((10 as i32)) as u32)))) < (reg_min_5ghz_chan_freq()))))) || ((((!(reg_is_5ghz_ch_freq(e_freq)))) && (((((e_freq).wrapping_sub((((10 as i32)) as u32)))) > (reg_max_5ghz_chan_freq())))))) {
                                    continue '__kf_loop_1;
                                }
                                if ((((c_freq) > (s_freq))) && (((c_freq) < (e_freq)))) {
                                    continue '__kf_loop_1;
                                }
                                reg_modify_5g_maxbw(((((chan_list).wrapping_offset((j) as isize))) as *mut regulatory_channel), avoid_freq_ext_t);
                                if ((((((*(chan_list).wrapping_offset((j) as isize))).max_bw) as i32)) < ((20 as i32))) {
                                    ((*(chan_list).wrapping_offset((j) as isize))).state = (0 as u32);
                                    { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((j) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                                    break '__kf_loop_1;
                                }
                            }
                        }
                    }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: second_chan_handle
            3 => {
                if ((((*(sec_chan_list).wrapping_offset((j) as isize))).state) == ((0 as u32))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                c_freq = ((*(sec_chan_list).wrapping_offset((j) as isize))).center_freq;
                if ((avoid_tmp) == (c_freq)) {
                    ((*(sec_chan_list).wrapping_offset((j) as isize))).state = (0 as u32);
                    { let __lp = ((&raw mut ((*(sec_chan_list).wrapping_offset((j) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                } else {
                    if reg_is_5ghz_ch_freq(c_freq) {
                        {
                            k = (0 as u32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                                if !(((k) < (num_avoid_freq))) { break '__kf_loop_2; }
                                avoid_freq_ext_t = ((((avoid_freq_ext).wrapping_offset((k) as isize))) as *mut ch_avoid_freq_type);
                                s_freq__1 = (*(avoid_freq_ext_t)).start_freq;
                                e_freq__2 = (*(avoid_freq_ext_t)).end_freq;
                                if (((((!(reg_is_5ghz_ch_freq(s_freq__1)))) && (((((s_freq__1).wrapping_add((((10 as i32)) as u32)))) < (reg_min_5ghz_chan_freq()))))) || ((((!(reg_is_5ghz_ch_freq(e_freq__2)))) && (((((e_freq__2).wrapping_sub((((10 as i32)) as u32)))) > (reg_max_5ghz_chan_freq())))))) {
                                    continue '__kf_loop_2;
                                }
                                if ((((c_freq) > (s_freq__1))) && (((c_freq) < (e_freq__2)))) {
                                    continue '__kf_loop_2;
                                }
                                reg_modify_5g_maxbw(((((sec_chan_list).wrapping_offset((j) as isize))) as *mut regulatory_channel), avoid_freq_ext_t);
                                if ((((((*(sec_chan_list).wrapping_offset((j) as isize))).max_bw) as i32)) < ((20 as i32))) {
                                    ((*(sec_chan_list).wrapping_offset((j) as isize))).state = (0 as u32);
                                    { let __lp = ((&raw mut ((*(sec_chan_list).wrapping_offset((j) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                                    break '__kf_loop_2;
                                }
                            }
                        }
                    }
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_1
            4 => {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_1
            5 => {
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            6 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            7 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2777
unsafe extern "C" fn reg_init_super_chan_entry(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut chan_idx: u8) {
    let mut pwr_type: i32 = 0 as i32;
    let mut chan_info: *mut super_chan_info = (((((((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info)).wrapping_offset((chan_idx) as isize))) as *mut super_chan_info);
    {
        pwr_type = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pwr_type; let __nv = (__old).wrapping_add(1); pwr_type = __nv; __old }; }
            if !(((pwr_type) < ((13 as i32)))) { break '__kf_loop_1; }
            reg_dis_chan_state_and_flags((((((((&raw mut (*(chan_info)).state_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize))) as *mut u32), (((((((&raw mut (*(chan_info)).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize))) as *mut u32));
        }
    }
}

// source line 2799
unsafe extern "C" fn reg_init_pdev_super_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut i: u8 = 0 as u8;
    qdf_mem_zero((((((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info)) as *mut core::ffi::c_void), (((16080 as u64)) as u32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((60 as i32)))) { break '__kf_loop_1; }
            reg_init_super_chan_entry(pdev_priv_obj, i);
        }
    }
}

// source line 2818
unsafe extern "C" fn reg_is_edge_chan_disable_needed(mut psoc: *mut wlan_objmgr_psoc, mut chan_idx: u16) -> bool {
    let mut is_lower_edge_disable: bool = ((((((chan_idx) as i32)) == ((0 as i32)))) && ((!(reg_is_lower_6g_edge_ch_supp(psoc)))));
    let mut is_upper_edge_disable: bool = ((((((chan_idx) as i32)) == ((59 as i32)))) && ((((reg_is_upper_6g_edge_ch_disabled(psoc)) as i32)) != 0));
    return (((((is_lower_edge_disable) as i32)) != 0) || ((((is_upper_edge_disable) as i32)) != 0));
}

// source line 2866
unsafe extern "C" fn reg_dis_6g_edge_chan_in_enh_chan(mut pdev: *mut wlan_objmgr_pdev, mut chan_info: *mut super_chan_info, mut chan_idx: u16, mut pwr_type: i32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"pdev is NULL\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(chan_info).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"chan_info is NULL\0".as_ptr()) as *const u8));
        return;
    }
    if reg_is_supp_pwr_mode_invalid(pwr_type) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"pwr_type invalid\0".as_ptr()) as *const u8));
        return;
    }
    if ((((chan_idx) as i32)) >= ((60 as i32))) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"chan_idx is out bounds\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"psoc is NULL\0".as_ptr()) as *const u8));
        return;
    }
    if reg_is_edge_chan_disable_needed(psoc, chan_idx) {
        reg_dis_chan_state_and_flags((((((((&raw mut (*(chan_info)).state_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize))) as *mut u32), (((((((&raw mut (*(chan_info)).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize))) as *mut u32));
    }
}

// source line 2915
unsafe extern "C" fn copy_enh_chan_info_from_reg_chan(mut chan_info: *mut super_chan_info, mut pwr_type: i32, mut reg_chan: *mut regulatory_channel) {
    if (!(!(chan_info).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"chan_info is NULL\0".as_ptr()) as *const u8));
        return;
    }
    if reg_is_supp_pwr_mode_invalid(pwr_type) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"pwr_type invalid\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(reg_chan).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"reg_chan is NULL\0".as_ptr()) as *const u8));
        return;
    }
    ((*((((&raw mut (*(chan_info)).reg_chan_pwr)) as *mut psd_val)).wrapping_offset((pwr_type) as isize))).psd_flag = (*(reg_chan)).psd_flag;
    ((*((((&raw mut (*(chan_info)).reg_chan_pwr)) as *mut psd_val)).wrapping_offset((pwr_type) as isize))).psd_eirp = (*(reg_chan)).psd_eirp;
    ((*((((&raw mut (*(chan_info)).reg_chan_pwr)) as *mut psd_val)).wrapping_offset((pwr_type) as isize))).tx_power = (((*(reg_chan)).tx_power) as u32);
    (*((((&raw mut (*(chan_info)).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize)) = (*(reg_chan)).chan_flags;
    (*((((&raw mut (*(chan_info)).state_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize)) = (*(reg_chan)).state;
    (*((((&raw mut (*(chan_info)).min_bw)) as *mut u16)).wrapping_offset((pwr_type) as isize)) = (*(reg_chan)).min_bw;
    (*((((&raw mut (*(chan_info)).max_bw)) as *mut u16)).wrapping_offset((pwr_type) as isize)) = (*(reg_chan)).max_bw;
}

// source line 2968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_convert_supported_6g_pwr_type_to_ap_pwr_type(mut in_6g_pwr_type: i32) -> u32 {
    if reg_is_supp_pwr_mode_invalid(in_6g_pwr_type) {
        return (((9 as i32)) as u32);
    }
    return ((*((((&raw const (reg_pwr_enum_2_ap_cli_pwrmode))) as *const ap_cli_pwr_mode_info)).wrapping_offset((in_6g_pwr_type) as isize))).ap_pwr_mode;
}

// source line 2977
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_reg_maschan_lst_frm_6g_pwr_mode(mut supp_pwr_mode: i32, mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut chan_idx: u16) -> *mut regulatory_channel {
    let mut mas_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut is_ap_chan_lst: bool = false;
    let mut ap_pwr_mode: u32 = 0 as u32;
    if reg_is_supp_pwr_mode_invalid(supp_pwr_mode) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Unsupported 6G AP power type: %d\0".as_ptr()) as *const u8), supp_pwr_mode);
        return mas_chan_list;
    }
    is_ap_chan_lst = ((*((((&raw const (reg_pwr_enum_2_ap_cli_pwrmode))) as *const ap_cli_pwr_mode_info)).wrapping_offset((supp_pwr_mode) as isize))).is_mode_ap;
    ap_pwr_mode = ((*((((&raw const (reg_pwr_enum_2_ap_cli_pwrmode))) as *const ap_cli_pwr_mode_info)).wrapping_offset((supp_pwr_mode) as isize))).ap_pwr_mode;
    if ((ap_pwr_mode) > ((((3 as i32)) as u32))) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Unsupported 6G AP power type: %d\0".as_ptr()) as *const u8), ap_pwr_mode);
        return mas_chan_list;
    }
    if is_ap_chan_lst {
        mas_chan_list = (((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_ap)) as *mut [regulatory_channel; 60])).wrapping_offset((ap_pwr_mode) as isize))) as *mut regulatory_channel)).wrapping_offset((chan_idx) as isize))) as *mut regulatory_channel);
    } else {
        let mut cli_type: u32 = ((*((((&raw const (reg_pwr_enum_2_ap_cli_pwrmode))) as *const ap_cli_pwr_mode_info)).wrapping_offset((supp_pwr_mode) as isize))).cli_type;
        if ((cli_type) >= ((((2 as i32)) as u32))) {
            __qdf_trace_noop((((81 as i32)) as u32), ((b"Unsupported 6G client power type: %d\0".as_ptr()) as *const u8), ap_pwr_mode);
            return mas_chan_list;
        }
        mas_chan_list = (((((((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset((ap_pwr_mode) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset((cli_type) as isize))) as *mut regulatory_channel)).wrapping_offset((chan_idx) as isize))) as *mut regulatory_channel);
    }
    return mas_chan_list;
}

// source line 3030
unsafe extern "C" fn reg_is_chan_out_of_chip_range(mut reg_chan: *mut regulatory_channel, mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) -> bool {
    return (((((*(reg_chan)).center_freq) < ((*(pdev_priv_obj)).range_5g_low))) || ((((*(reg_chan)).center_freq) > ((*(pdev_priv_obj)).range_5g_high))));
}

// source line 3047
unsafe extern "C" fn reg_accumulate_pwr_type(mut supp_pwr_mode: i32, mut super_chan_list: *mut super_chan_info, mut chn_idx: u16) {
    if reg_is_supp_pwr_mode_invalid(supp_pwr_mode) {
        return;
    }
    { let __lp = ((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).power_types)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((supp_pwr_mode) as u32))) as u16))); *__lp = __nv; __nv };
}

// source line 3067
unsafe extern "C" fn reg_is_ap_sp_supp_pwr_mode(mut supp_pwr_mode: i32) -> bool {
    return ((supp_pwr_mode) == ((2 as i32)));
}

// source line 3080
unsafe extern "C" fn reg_is_sp_pwr_mode_allowed_in_supchan(mut supp_pwr_mode: i32) -> bool {
    return reg_is_ap_sp_supp_pwr_mode(supp_pwr_mode);
}

// source line 3120
unsafe extern "C" fn reg_fill_best_pwr_mode(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut super_chan_list: *mut super_chan_info, mut chn_idx: u8, mut supp_pwr_mode: i32, mut mas_chan_list_power: u8, mut max_eirp_pwr: *mut u8) {
    let mut curr_6g_client_type: u32 = 0 as u32;
    let mut client_type: u32 = ((*((((&raw const (reg_pwr_enum_2_ap_cli_pwrmode))) as *const ap_cli_pwr_mode_info)).wrapping_offset((supp_pwr_mode) as isize))).cli_type;
    reg_get_cur_6g_client_type((*(pdev_priv_obj)).pdev_ptr, (((&raw mut (curr_6g_client_type))) as *mut u32));
    if ((client_type) != (curr_6g_client_type)) {
        return;
    }
    if (((((reg_is_sp_pwr_mode_allowed_in_supchan(supp_pwr_mode)) as i32)) != 0) && ((!(wlan_reg_is_afc_power_event_received((*(pdev_priv_obj)).pdev_ptr))))) {
        return;
    }
    if (((((*(max_eirp_pwr))) as i32)) == ((0 as i32))) {
        (*(max_eirp_pwr)) = mas_chan_list_power;
        ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).best_power_mode = supp_pwr_mode;
        return;
    } else {
        if ((((((*(pdev_priv_obj)).indoor_chan_enabled) as i32)) != 0) && (((((mas_chan_list_power) as i32)) > ((((*(max_eirp_pwr))) as i32))))) {
            (*(max_eirp_pwr)) = mas_chan_list_power;
            ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).best_power_mode = supp_pwr_mode;
            return;
        }
    }
    if (((((reg_is_lpi_cli_supp_pwr_mode(((*(super_chan_list).wrapping_offset((chn_idx) as isize))).best_power_mode)) as i32)) != 0) && ((!(reg_is_lpi_cli_supp_pwr_mode(supp_pwr_mode))))) {
        (*(max_eirp_pwr)) = mas_chan_list_power;
        ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).best_power_mode = supp_pwr_mode;
        return;
    } else {
        if (((!(reg_is_lpi_cli_supp_pwr_mode(((*(super_chan_list).wrapping_offset((chn_idx) as isize))).best_power_mode)))) && ((((reg_is_lpi_cli_supp_pwr_mode(supp_pwr_mode)) as i32)) != 0)) {
            return;
        } else {
            if ((((mas_chan_list_power) as i32)) > ((((*(max_eirp_pwr))) as i32))) {
                (*(max_eirp_pwr)) = mas_chan_list_power;
                ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).best_power_mode = supp_pwr_mode;
            }
        }
    }
}

// source line 3215
#[inline(always)]
unsafe extern "C" fn reg_assign_afc_chan_entry_to_mas_chan(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut mas_chan: *mut *mut regulatory_channel, mut chn_idx: u8) {
}

// source line 3223
#[inline(always)]
unsafe extern "C" fn reg_is_deployment_outdoor(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) -> bool {
    return ((0 as i32)) != 0;
}

// source line 3241
unsafe extern "C" fn reg_modify_super_chan_list_for_c2c_channels(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut chn_idx: u16, mut pwr_mode: i32) {
    let mut super_chan_list: *mut super_chan_info = (((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info);
    if ((((((pwr_mode) == ((10 as i32)))) || (((pwr_mode) == ((11 as i32)))))) || (((pwr_mode) == ((12 as i32))))) {
        { let __lp = ((((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut ((*(super_chan_list).wrapping_offset((chn_idx) as isize))).state_arr)) as *mut u32)).wrapping_offset((pwr_mode) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    }
}

// source line 3277
unsafe extern "C" fn reg_update_sup_ch_entry_for_mode(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut supp_pwr_mode: i32, mut chn_idx: u16, mut max_eirp_pwr: *mut u8) {
    let mut super_chan_list: *mut super_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut super_chan_info);
    let mut pdev: *mut wlan_objmgr_pdev = (*(pdev_priv_obj)).pdev_ptr;
    let mut mas_chan: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut temp_reg_chan: regulatory_channel = core::mem::zeroed::<regulatory_channel>();
    mas_chan = reg_get_reg_maschan_lst_frm_6g_pwr_mode(supp_pwr_mode, pdev_priv_obj, chn_idx);
    if (!(!(mas_chan).is_null())) {
        return;
    }
    if reg_is_sp_pwr_mode_allowed_in_supchan(supp_pwr_mode) {
        if wlan_reg_is_afc_power_event_received(pdev) {
            reg_assign_afc_chan_entry_to_mas_chan(pdev_priv_obj, (((&raw mut (mas_chan))) as *mut *mut regulatory_channel), ((chn_idx) as u8));
        } else {
            if (!(reg_is_deployment_outdoor(pdev_priv_obj))) {
                return;
            }
        }
    }
    if (!(!(mas_chan).is_null())) {
        return;
    }
    qdf_mem_copy((((((&raw mut (temp_reg_chan))) as *mut regulatory_channel)) as *mut core::ffi::c_void), ((mas_chan) as *const core::ffi::c_void), (((36u64)) as u32));
    if reg_is_chan_out_of_chip_range((((&raw mut (temp_reg_chan))) as *mut regulatory_channel), pdev_priv_obj) {
        reg_dis_chan_state_and_flags((((&raw mut (temp_reg_chan).state)) as *mut u32), (((&raw mut (temp_reg_chan).chan_flags)) as *mut u32));
    }
    super_chan_list = (((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info);
    copy_enh_chan_info_from_reg_chan(((((super_chan_list).wrapping_offset((chn_idx) as isize))) as *mut super_chan_info), supp_pwr_mode, (((&raw mut (temp_reg_chan))) as *mut regulatory_channel));
    if reg_is_chan_disabled_and_not_nol((((&raw mut (temp_reg_chan))) as *mut regulatory_channel)) {
        return;
    }
    reg_modify_super_chan_list_for_indoor_channels(pdev_priv_obj, chn_idx, supp_pwr_mode);
    reg_modify_super_chan_list_for_c2c_channels(pdev_priv_obj, chn_idx, supp_pwr_mode);
    reg_dis_6g_chan_in_super_chan_list(pdev, ((((super_chan_list).wrapping_offset((chn_idx) as isize))) as *mut super_chan_info), supp_pwr_mode, chn_idx);
    reg_dis_6g_edge_chan_in_enh_chan(pdev, ((((super_chan_list).wrapping_offset((chn_idx) as isize))) as *mut super_chan_info), chn_idx, supp_pwr_mode);
    reg_fill_best_pwr_mode(pdev_priv_obj, super_chan_list, ((chn_idx) as u8), supp_pwr_mode, (((temp_reg_chan).tx_power) as u8), max_eirp_pwr);
    reg_accumulate_pwr_type(supp_pwr_mode, super_chan_list, chn_idx);
}

// source line 3359
unsafe extern "C" fn reg_update_super_chan_entry(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut chn_idx: u16) {
    let mut supp_pwr_mode: i32 = 0 as i32;
    let mut max_eirp_pwr: u8 = (0 as u8);
    {
        supp_pwr_mode = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = supp_pwr_mode; let __nv = (__old).wrapping_add(1); supp_pwr_mode = __nv; __old }; }
            if !(((supp_pwr_mode) < ((13 as i32)))) { break '__kf_loop_1; }
            reg_update_sup_ch_entry_for_mode(pdev_priv_obj, supp_pwr_mode, chn_idx, (((&raw mut (max_eirp_pwr))) as *mut u8));
        }
    }
}

// source line 3379
unsafe extern "C" fn reg_compute_super_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut i: u8 = 0 as u8;
    if (!((*(pdev_priv_obj)).is_6g_channel_list_populated)) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((60 as i32)))) { break '__kf_loop_1; }
            reg_update_super_chan_entry(pdev_priv_obj, ((i) as u16));
        }
    }
}

// source line 3425
unsafe extern "C" fn reg_disable_enable_opclass_channels(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
}

// source line 3439
unsafe extern "C" fn reg_modify_sp_channels(mut chan_list: *mut regulatory_channel) {
    let mut i: i32 = 0 as i32;
    {
        i = (42 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((101 as i32)))) { break '__kf_loop_1; }
            if ((((((*(chan_list).wrapping_offset((i) as isize))).power_type) == ((((1 as i32)) as u32)))) && (((((*(chan_list).wrapping_offset((i) as isize))).state) != ((0 as u32))))) {
                ((*(chan_list).wrapping_offset((i) as isize))).state = (((2 as i32)) as u32);
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((i) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 3458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_compute_pdev_current_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    reg_modify_6g_afc_chan_list(pdev_priv_obj);
    reg_copy_6g_cur_mas_chan_list_to_cmn(pdev_priv_obj);
    reg_compute_super_chan_list(pdev_priv_obj);
    qdf_mem_copy((((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)) as *mut core::ffi::c_void), (((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)) as *const core::ffi::c_void), (((3672 as u64)) as u32));
    reg_modify_sp_channels((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    reg_modify_chan_list_for_freq_range((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel), (*(pdev_priv_obj)).range_2g_low, (*(pdev_priv_obj)).range_2g_high, (*(pdev_priv_obj)).range_5g_low, (*(pdev_priv_obj)).range_5g_high);
    reg_modify_chan_list_for_band(pdev_priv_obj);
    reg_modify_disable_chan_list_for_unii1_and_unii2a(pdev_priv_obj);
    reg_modify_chan_list_for_dfs_channels((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel), (*(pdev_priv_obj)).dfs_enabled);
    reg_modify_chan_list_for_nol_list((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    reg_modify_chan_list_for_static_puncture((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    reg_modify_chan_list_for_indoor_channels(pdev_priv_obj);
    reg_modify_chan_list_for_indoor_concurrency(pdev_priv_obj);
    reg_modify_chan_list_for_fcc_channel(pdev_priv_obj);
    reg_modify_chan_list_for_chan_144((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel), (*(pdev_priv_obj)).en_chan_144);
    reg_modify_chan_list_for_srd_channels((*(pdev_priv_obj)).pdev_ptr, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    reg_modify_chan_list_for_5dot9_ghz_channels((*(pdev_priv_obj)).pdev_ptr, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    reg_modify_chan_list_for_max_chwidth_for_pwrmode((*(pdev_priv_obj)).pdev_ptr, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel), (0 as i32));
    reg_modify_chan_list_for_6g_edge_channels((*(pdev_priv_obj)).pdev_ptr, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    reg_update_max_bw_6ghz_chan((*(pdev_priv_obj)).pdev_ptr, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    reg_populate_secondary_cur_chan_list(pdev_priv_obj);
    reg_modify_chan_list_for_cached_channels(pdev_priv_obj);
    reg_modify_chan_list_for_avoid_chan_ext(pdev_priv_obj);
    reg_modify_sec_chan_list_for_6g_edge_chan(pdev_priv_obj);
    reg_disable_enable_opclass_channels(pdev_priv_obj);
}

// source line 3526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_reset_reg_rules(mut reg_rules: *mut reg_rule_info) {
    qdf_mem_zero(((reg_rules) as *mut core::ffi::c_void), (((720u64)) as u32));
}

// source line 3539
unsafe extern "C" fn reg_get_num_reg_rules(mut psoc_reg_rules: *mut reg_rule_info, mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) -> i32 {
    let mut pdev_reg_rules: *mut reg_rule_info = (((&raw mut (*(pdev_priv_obj)).reg_rules)) as *mut reg_rule_info);
    return (((*(pdev_reg_rules)).num_of_reg_rules) as i32);
}

// source line 3585
unsafe extern "C" fn reg_append_6g_reg_rules_in_pdev(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut pdev_reg_rules: *mut reg_rule_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_rule_info);
    let mut cur_pwr_type: u32 = 0 as u32;
    let mut num_reg_rules: u8 = 0 as u8;
    let mut num_6ghz_reg_rules: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pdev_reg_rules = (((&raw mut (*(pdev_priv_obj)).reg_rules)) as *mut reg_rule_info);
    num_reg_rules = (*(pdev_reg_rules)).num_of_reg_rules;
    num_6ghz_reg_rules = (((&raw mut (*(pdev_reg_rules)).num_of_6g_client_reg_rules)) as *mut u8);
    if ((*(num_6ghz_reg_rules).wrapping_offset(((0 as i32)) as isize))) != 0 {
        cur_pwr_type = (0 as u32);
    } else {
        if ((*(num_6ghz_reg_rules).wrapping_offset(((2 as i32)) as isize))) != 0 {
            cur_pwr_type = (((2 as i32)) as u32);
        } else {
            if ((*(num_6ghz_reg_rules).wrapping_offset(((1 as i32)) as isize))) != 0 {
                cur_pwr_type = (((1 as i32)) as u32);
            } else {
                return;
            }
        }
    }
    { let __lp = ((&raw mut (*(pdev_reg_rules)).num_of_reg_rules)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((((*((((&raw mut (*(pdev_reg_rules)).num_of_6g_client_reg_rules)) as *mut u8)).wrapping_offset((cur_pwr_type) as isize))) as i32)) as u8)); *__lp = __nv; __nv };
    qdf_mem_copy((((((((((&raw mut (*(pdev_reg_rules)).reg_rules)) as *mut cur_reg_rule)).wrapping_offset((num_reg_rules) as isize))) as *mut cur_reg_rule)) as *mut core::ffi::c_void), (((((((((&raw mut (*(pdev_reg_rules)).reg_rules_6g_client)) as *mut [cur_reg_rule; 5])).wrapping_offset((cur_pwr_type) as isize))) as *mut cur_reg_rule)) as *const core::ffi::c_void), (((((((*(num_6ghz_reg_rules).wrapping_offset((cur_pwr_type) as isize))) as u64)).wrapping_mul((14u64)))) as u32));
}

// source line 3658
unsafe extern "C" fn reg_copy_6g_reg_rules(mut pdev_reg_rules: *mut reg_rule_info, mut psoc_reg_rules: *mut reg_rule_info) {
    let mut reg_rule_len_6g_ap: u32 = 0 as u32;
    let mut reg_rule_len_6g_client: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(pdev_reg_rules)).num_of_6g_ap_reg_rules)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(psoc_reg_rules)).num_of_6g_ap_reg_rules)) as *mut u8)).wrapping_offset((i) as isize));
            reg_rule_len_6g_ap = (((((((*((((&raw mut (*(psoc_reg_rules)).num_of_6g_ap_reg_rules)) as *mut u8)).wrapping_offset((i) as isize))) as u64)).wrapping_mul((14u64)))) as u32);
            qdf_mem_copy((((((((((&raw mut (*(pdev_reg_rules)).reg_rules_6g_ap)) as *mut [cur_reg_rule; 5])).wrapping_offset((i) as isize))) as *mut cur_reg_rule)) as *mut core::ffi::c_void), (((((((((&raw mut (*(psoc_reg_rules)).reg_rules_6g_ap)) as *mut [cur_reg_rule; 5])).wrapping_offset((i) as isize))) as *mut cur_reg_rule)) as *const core::ffi::c_void), reg_rule_len_6g_ap);
            (*((((&raw mut (*(pdev_reg_rules)).num_of_6g_client_reg_rules)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(psoc_reg_rules)).num_of_6g_client_reg_rules)) as *mut u8)).wrapping_offset((i) as isize));
            reg_rule_len_6g_client = (((((((*((((&raw mut (*(psoc_reg_rules)).num_of_6g_client_reg_rules)) as *mut u8)).wrapping_offset((i) as isize))) as u64)).wrapping_mul((14u64)))) as u32);
            qdf_mem_copy((((((((((&raw mut (*(pdev_reg_rules)).reg_rules_6g_client)) as *mut [cur_reg_rule; 5])).wrapping_offset((i) as isize))) as *mut cur_reg_rule)) as *mut core::ffi::c_void), (((((((((&raw mut (*(psoc_reg_rules)).reg_rules_6g_client)) as *mut [cur_reg_rule; 5])).wrapping_offset((i) as isize))) as *mut cur_reg_rule)) as *const core::ffi::c_void), reg_rule_len_6g_client);
        }
    }
}

// source line 3696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_save_reg_rules_to_pdev(mut psoc_reg_rules: *mut reg_rule_info, mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    let mut reg_rule_len: u32 = 0 as u32;
    let mut pdev_reg_rules: *mut reg_rule_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_rule_info);
    qdf_spin_lock_bh((((&raw mut (*(pdev_priv_obj)).reg_rules_lock)) as *mut qdf_spinlock), ((b"reg_save_reg_rules_to_pdev\0".as_ptr()) as *const u8));
    pdev_reg_rules = (((&raw mut (*(pdev_priv_obj)).reg_rules)) as *mut reg_rule_info);
    reg_reset_reg_rules(pdev_reg_rules);
    (*(pdev_reg_rules)).num_of_reg_rules = (*(psoc_reg_rules)).num_of_reg_rules;
    if (!((reg_get_num_reg_rules(psoc_reg_rules, pdev_priv_obj)) != 0)) {
        qdf_spin_unlock_bh((((&raw mut (*(pdev_priv_obj)).reg_rules_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no reg rules in psoc\0".as_ptr()) as *const u8), ((b"reg_save_reg_rules_to_pdev\0".as_ptr()) as *const u8));
        return;
    }
    reg_rule_len = (((((((*(pdev_reg_rules)).num_of_reg_rules) as u64)).wrapping_mul((14u64)))) as u32);
    qdf_mem_copy((((((&raw mut (*(pdev_reg_rules)).reg_rules)) as *mut cur_reg_rule)) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_reg_rules)).reg_rules)) as *mut cur_reg_rule)) as *const core::ffi::c_void), reg_rule_len);
    reg_copy_6g_reg_rules(pdev_reg_rules, psoc_reg_rules);
    reg_append_6g_reg_rules_in_pdev(pdev_priv_obj);
    qdf_mem_copy((((((&raw mut (*(pdev_reg_rules)).alpha2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pdev_priv_obj)).current_country)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    (*(pdev_reg_rules)).dfs_region = (*(pdev_priv_obj)).dfs_region;
    qdf_spin_unlock_bh((((&raw mut (*(pdev_priv_obj)).reg_rules_lock)) as *mut qdf_spinlock));
}

// source line 3738
unsafe extern "C" fn reg_set_pdev_fcc_rules(mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj, mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_set_pdev_fcc_rules\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_set_pdev_fcc_rules\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(pdev_priv_obj)).fcc_rules_ptr)) as *mut cur_fcc_rule)) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_priv_obj)).fcc_rules_ptr)) as *mut cur_fcc_rule)) as *const core::ffi::c_void), (((8 as u64)) as u32));
}

// source line 3764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_propagate_mas_chan_list_to_pdev(mut psoc: *mut wlan_objmgr_psoc, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = ((object) as *mut wlan_objmgr_pdev);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut dir: *mut u32 = ((arg) as *mut u32);
    let mut pdev_id: u8 = 0 as u8;
    let mut phy_id: u8 = 0 as u8;
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut psoc_reg_rules: *mut reg_rule_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_rule_info);
    psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((13 as i32)) as u32))) as *mut wlan_regulatory_psoc_priv_obj);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_propagate_mas_chan_list_to_pdev\0".as_ptr()) as *const u8));
        return;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_propagate_mas_chan_list_to_pdev\0".as_ptr()) as *const u8));
        return;
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(reg_tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(reg_tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = pdev_id;
    }
    reg_set_pdev_fcc_rules(psoc_priv_obj, pdev_priv_obj);
    reg_init_pdev_mas_chan_list(pdev_priv_obj, (((((((&raw mut (*(psoc_priv_obj)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))) as *mut mas_chan_params));
    psoc_reg_rules = (((&raw mut ((*((((&raw mut (*(psoc_priv_obj)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).reg_rules)) as *mut reg_rule_info);
    reg_save_reg_rules_to_pdev(psoc_reg_rules, pdev_priv_obj);
    reg_set_ap_pwr_type(pdev_priv_obj);
    reg_init_pdev_super_chan_list(pdev_priv_obj);
    (*(pdev_priv_obj)).chan_list_recvd = (*((((&raw mut (*(psoc_priv_obj)).chan_list_recvd)) as *mut bool)).wrapping_offset((phy_id) as isize));
    reg_init_indoor_channel_list(pdev);
    reg_compute_indoor_list_on_cc_change(psoc, pdev);
    reg_update_max_phymode_chwidth_for_pdev(pdev);
    reg_update_channel_ranges(pdev);
    reg_modify_chan_list_for_outdoor(pdev_priv_obj);
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    if ((*(reg_tx_ops)).init_dfs_nol).is_some() {
        (((*(reg_tx_ops)).init_dfs_nol).unwrap_unchecked())(pdev);
    }
    if (((*(dir))) == ((0 as u32))) {
        reg_send_scheduler_msg_nb(psoc, pdev);
    } else {
        reg_send_scheduler_msg_sb(psoc, pdev);
    }
}

// source line 3854
unsafe extern "C" fn reg_populate_49g_band_channels(mut reg_rule_5g: *mut cur_reg_rule, mut num_5g_reg_rules: u32, mut min_bw_5g: u16, mut mas_chan_list: *mut regulatory_channel) {
}

// source line 3874
unsafe extern "C" fn reg_populate_6g_band_channels(mut reg_rule_5g: *mut cur_reg_rule, mut num_5g_reg_rules: u32, mut min_bw_5g: u16, mut mas_chan_list: *mut regulatory_channel) {
    reg_populate_band_channels((((42 as i32)) as u32), (((101 as i32)) as u32), reg_rule_5g, num_5g_reg_rules, min_bw_5g, mas_chan_list);
}

// source line 3888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_copy_from_super_chan_info_to_reg_channel(mut chan: *mut regulatory_channel, mut sc_entry: super_chan_info, mut in_6g_pwr_mode: i32) {
    if ((in_6g_pwr_mode) == (((-1i128) as i32))) {
        in_6g_pwr_mode = (sc_entry).best_power_mode;
    }
    if reg_is_supp_pwr_mode_invalid(in_6g_pwr_mode) {
        return;
    }
    (*(chan)).state = (*((((&raw mut (sc_entry).state_arr)) as *const u32)).wrapping_offset((in_6g_pwr_mode) as isize));
    (*(chan)).chan_flags = (*((((&raw mut (sc_entry).chan_flags_arr)) as *const u32)).wrapping_offset((in_6g_pwr_mode) as isize));
    (*(chan)).tx_power = ((((*((((&raw mut (sc_entry).reg_chan_pwr)) as *const psd_val)).wrapping_offset((in_6g_pwr_mode) as isize))).tx_power) as i32);
    (*(chan)).min_bw = (*((((&raw mut (sc_entry).min_bw)) as *const u16)).wrapping_offset((in_6g_pwr_mode) as isize));
    (*(chan)).max_bw = (*((((&raw mut (sc_entry).max_bw)) as *const u16)).wrapping_offset((in_6g_pwr_mode) as isize));
    (*(chan)).psd_flag = ((*((((&raw mut (sc_entry).reg_chan_pwr)) as *const psd_val)).wrapping_offset((in_6g_pwr_mode) as isize))).psd_flag;
    (*(chan)).psd_eirp = ((*((((&raw mut (sc_entry).reg_chan_pwr)) as *const psd_val)).wrapping_offset((in_6g_pwr_mode) as isize))).psd_eirp;
}

// source line 3909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_6g_pwrmode_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut chan_list: *mut regulatory_channel, mut in_6g_pwr_mode: i32) -> u32 {
    let mut i: u8 = 0 as u8;
    if (!((*(pdev_priv_obj)).is_6g_channel_list_populated)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"6G channel list is empty\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((60 as i32)))) { break '__kf_loop_1; }
            reg_copy_from_super_chan_info_to_reg_channel(((((chan_list).wrapping_offset((((((i) as i32)).wrapping_add((42 as i32)))) as isize))) as *mut regulatory_channel), (*((((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info)).wrapping_offset((i) as isize)), in_6g_pwr_mode);
        }
    }
    return (0 as u32);
}

// source line 3944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_pwrmode_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel, mut in_6g_pwr_mode: i32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    if (!(!(pdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"reg_get_pwrmode_chan_list\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if (!(!(chan_list).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid chanlist\0".as_ptr()) as *const u8), ((b"reg_get_pwrmode_chan_list\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_pwrmode_chan_list\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy(((chan_list) as *mut core::ffi::c_void), (((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)) as *const core::ffi::c_void), (((3672 as u64)) as u32));
    if ((in_6g_pwr_mode) == ((0 as i32))) {
        return (0 as u32);
    }
    return reg_get_6g_pwrmode_chan_list(pdev_priv_obj, chan_list, in_6g_pwr_mode);
}

// source line 3988
unsafe extern "C" fn reg_send_ctl_info(mut soc_reg: *mut wlan_regulatory_psoc_priv_obj, mut regulatory_info: *mut cur_regulatory_info, mut tx_ops: *mut wlan_lmac_if_reg_tx_ops) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (*(regulatory_info)).psoc;
    let mut params: reg_ctl_params = { let mut __init: reg_ctl_params = core::mem::zeroed();
__init.regd = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    let mut regd_index: u16 = 0 as u16;
    let mut index_2g: u32 = 0 as u32;
    let mut index_5g: u32 = 0 as u32;
    if (*(soc_reg)).offload_enabled {
        return (0 as u32);
    }
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).send_ctl_info).is_some())))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No regulatory tx_ops\0".as_ptr()) as *const u8), ((b"reg_send_ctl_info\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    status = reg_get_rdpair_from_regdmn_id((*(regulatory_info)).reg_dmn_pair, (((&raw mut (regd_index))) as *mut u16));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get regdomain index for regdomain pair: %x\0".as_ptr()) as *const u8), ((b"reg_send_ctl_info\0".as_ptr()) as *const u8), (((*(regulatory_info)).reg_dmn_pair) as i32));
        return status;
    }
    index_2g = ((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((regd_index) as isize))).dmn_id_2g) as u32);
    index_5g = ((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((regd_index) as isize))).dmn_id_5g) as u32);
    (params).ctl_2g = ((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset((index_2g) as isize))).ctl_val;
    (params).ctl_5g = ((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((index_5g) as isize))).ctl_val;
    (params).regd_2g = (((*((((&raw const (reg_2g_sub_dmn_code))) as *const u32)).wrapping_offset((index_2g) as isize))) as u16);
    (params).regd_5g = (((*((((&raw const (reg_5g_sub_dmn_code))) as *const u32)).wrapping_offset((index_5g) as isize))) as u16);
    if reg_is_world_ctry_code((*(regulatory_info)).reg_dmn_pair) {
        (params).regd = (((*(regulatory_info)).reg_dmn_pair) as u32);
    } else {
        (params).regd = (((((((*(regulatory_info)).ctry_code) as i32)) | ((32768 as i32)))) as u32);
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"regdomain pair = %u, regdomain index = %u\0".as_ptr()) as *const u8), (((*(regulatory_info)).reg_dmn_pair) as i32), ((regd_index) as i32));
    __qdf_trace_noop((((81 as i32)) as u32), ((b"index_2g = %u, index_5g = %u, ctl_2g = %x, ctl_5g = %x\0".as_ptr()) as *const u8), index_2g, index_5g, (((params).ctl_2g) as i32), (((params).ctl_5g) as i32));
    __qdf_trace_noop((((81 as i32)) as u32), ((b"regd_2g = %x, regd_5g = %x, regd = %x\0".as_ptr()) as *const u8), (((params).regd_2g) as i32), (((params).regd_5g) as i32), (params).regd);
    status = (((*(tx_ops)).send_ctl_info).unwrap_unchecked())(psoc, (((&raw mut (params))) as *mut reg_ctl_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send CTL info to firmware\0".as_ptr()) as *const u8), ((b"reg_send_ctl_info\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 4059
unsafe extern "C" fn reg_soc_vars_reset_on_failure(mut status_code: u32, mut soc_reg: *mut wlan_regulatory_psoc_priv_obj, mut phy_id: u8) -> u32 {
    if ((status_code) != ((0 as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set country code failed, status code %d\0".as_ptr()) as *const u8), ((b"reg_soc_vars_reset_on_failure\0".as_ptr()) as *const u8), status_code);
        if ((status_code) != ((((1 as i32)) as u32))) {
            return (((16 as i32)) as u32);
        }
        (*((((&raw mut (*(soc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
        (*((((&raw mut (*(soc_reg)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
        (*((((&raw mut (*(soc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((1 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 4078
unsafe extern "C" fn reg_init_legacy_master_chan(mut dst_list: *mut regulatory_channel, mut soc_reg: *mut wlan_regulatory_psoc_priv_obj) {
    reg_init_chan(dst_list, (0 as u32), (((101 as i32)) as u32), (0 as u8), soc_reg);
}

// source line 4092
unsafe extern "C" fn reg_set_psoc_fcc_rules(mut soc_reg: *mut wlan_regulatory_psoc_priv_obj, mut regulat_info: *mut cur_regulatory_info) -> u32 {
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_psoc_fcc_rules\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(regulat_info)).num_fcc_rules) != 0 {
        qdf_mem_copy((((((&raw mut (*(soc_reg)).fcc_rules_ptr)) as *mut cur_fcc_rule)) as *mut core::ffi::c_void), (((*(regulat_info)).fcc_rules_ptr) as *const core::ffi::c_void), (((((4u64)).wrapping_mul((((*(regulat_info)).num_fcc_rules) as u64)))) as u32));
    }
    return (0 as u32);
}

// source line 4119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_pdev_from_phy_id(mut psoc: *mut wlan_objmgr_psoc, mut phy_id: u8, mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops, mut is_reg_offload: bool, mut dbg_id: *mut u32) -> *mut wlan_objmgr_pdev {
    let mut pdev_id: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut dir: u32 = 0 as u32;
    if ((*(reg_tx_ops)).get_pdev_id_from_phy_id).is_some() {
        (((*(reg_tx_ops)).get_pdev_id_from_phy_id).unwrap_unchecked())(psoc, phy_id, (((&raw mut (pdev_id))) as *mut u8));
    } else {
        pdev_id = phy_id;
    }
    if is_reg_offload {
        (*(dbg_id)) = (((22 as i32)) as u32);
        dir = (0 as u32);
    } else {
        (*(dbg_id)) = (((21 as i32)) as u32);
        dir = (((1 as i32)) as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, (*(dbg_id)));
    return pdev;
}

// source line 4147
unsafe extern "C" fn reg_propagate_mas_chan_list_and_fill_legacy_list(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut dir: u32, mut dbg_id: u32) -> u32 {
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_propagate_mas_chan_list_and_fill_legacy_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    reg_propagate_mas_chan_list_to_pdev(psoc, ((pdev) as *mut core::ffi::c_void), (((((&raw mut (dir))) as *mut u32)) as *mut core::ffi::c_void));
    if ((*(reg_tx_ops)).fill_umac_legacy_chanlist).is_some() {
        (((*(reg_tx_ops)).fill_umac_legacy_chanlist).unwrap_unchecked())(pdev, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    }
    return (0 as u32);
}

// source line 4171
unsafe extern "C" fn reg_init_2g_5g_master_chan(mut dst_list: *mut regulatory_channel, mut soc_reg: *mut wlan_regulatory_psoc_priv_obj) {
    reg_init_chan(dst_list, (0 as u32), (((41 as i32)) as u32), (0 as u8), soc_reg);
}

// source line 4187
unsafe extern "C" fn reg_fill_c2c_supp_in_socpriv(mut soc_reg: *mut wlan_regulatory_psoc_priv_obj, mut regulat_info: *mut cur_regulatory_info, mut phy_id: u8) {
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).is_c2c_supp = (*(regulat_info)).is_c2c_supp;
}

// source line 4213
unsafe extern "C" fn reg_store_regulatory_ext_info_to_socpriv(mut soc_reg: *mut wlan_regulatory_psoc_priv_obj, mut regulat_info: *mut cur_regulatory_info, mut phy_id: u8) {
    let mut i: u32 = 0 as u32;
    (*(soc_reg)).num_phy = (*(regulat_info)).num_phy;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).phybitmap = (*(regulat_info)).phybitmap;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).dfs_region = (*(regulat_info)).dfs_region;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).ctry_code = (*(regulat_info)).ctry_code;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).reg_dmn_pair = (((*(regulat_info)).reg_dmn_pair) as u32);
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).reg_6g_superid = (((*(regulat_info)).domain_code_6g_super_id) as u16);
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).max_bw_5g = (((*(regulat_info)).max_bw_5g) as u16);
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).current_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(soc_reg)).cur_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    __qdf_trace_noop((((81 as i32)) as u32), ((b"set cur_country %.2s\0".as_ptr()) as *const u8), (((&raw mut (*(soc_reg)).cur_country)) as *mut u8));
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).ap_pwr_type = (0 as u32);
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).client_type = (*(regulat_info)).client_type;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).rnr_tpe_usable = (*(regulat_info)).rnr_tpe_usable;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).unspecified_ap_usable = (*(regulat_info)).unspecified_ap_usable;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).reg_6g_thresh_priority_freq = (*(regulat_info)).reg_6g_thresh_priority_freq;
    reg_fill_c2c_supp_in_socpriv(soc_reg, regulat_info, phy_id);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(soc_reg)).domain_code_6g_ap)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(regulat_info)).domain_code_6g_ap)) as *mut u8)).wrapping_offset((i) as isize));
            ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).is_6g_channel_list_populated = ((1 as i32)) != 0;
            qdf_mem_copy((((((((((&raw mut (*(soc_reg)).domain_code_6g_client)) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (*(regulat_info)).domain_code_6g_client)) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)) as *const core::ffi::c_void), (((2 as u64)) as u32));
        }
    }
}

// source line 4263
unsafe extern "C" fn reg_is_bonded_ch_subset_of_regrule(mut cur_rule_ptr: *mut cur_reg_rule, mut bonded_ch_ptr: *const bonded_channel_freq) -> bool {
    if (((((((*(bonded_ch_ptr)).start_freq) as i32)) >= ((((*(cur_rule_ptr)).start_freq) as i32)))) && ((((((*(bonded_ch_ptr)).end_freq) as i32)) <= ((((*(cur_rule_ptr)).end_freq) as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4285
unsafe extern "C" fn reg_is_5g_240chan_in_rule(mut cur_rule_ptr: *mut cur_reg_rule, mut bonded_ch_ptr: *const bonded_channel_freq) -> bool {
    if (!(!(bonded_ch_ptr).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((((reg_is_bonded_ch_subset_of_regrule(cur_rule_ptr, bonded_ch_ptr)) as i32)) != 0) && ((((((*(cur_rule_ptr)).max_bw) as i32)) > ((160 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4310
unsafe extern "C" fn reg_is_chip_cc_11be_cap(mut psoc: *mut wlan_objmgr_psoc, mut phy_id: u16, mut max_cc_bw: u16) -> bool {
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((((((max_cc_bw) as i32)) > ((160 as i32)))) && (((((((*(tx_ops)).is_chip_11be).unwrap_unchecked())(psoc, phy_id)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4344
unsafe extern "C" fn reg_modify_max_bw_for_240mhz_5g_chans(mut regulat_info: *mut cur_regulatory_info, mut reg_rule_5g: *mut cur_reg_rule) {
    let mut num_5g_reg_rules: u16 = (((*(regulat_info)).num_5g_reg_rules) as u16);
    let mut rule_num: u16 = 0 as u16;
    let mut cur_rule_ptr: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    let mut bonded_ch_ptr: *const bonded_channel_freq = reg_get_bonded_chan_entry((((5500 as i32)) as u32), (((7 as i32)) as u32), (0 as u32));
    if (!(reg_is_chip_cc_11be_cap((*(regulat_info)).psoc, (((*(regulat_info)).phy_id) as u16), (((*(regulat_info)).max_bw_5g) as u16)))) {
        return;
    }
    {
        { { let __v: u16 = (0 as u16); rule_num = __v; __v }; { let __v: *mut cur_reg_rule = reg_rule_5g; cur_rule_ptr = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = cur_rule_ptr; let __nv = (__old).wrapping_offset(1); cur_rule_ptr = __nv; __old }; { let __old = rule_num; let __nv = (__old).wrapping_add(1); rule_num = __nv; __old } }; }
            if !(((((rule_num) as i32)) < (((num_5g_reg_rules) as i32)))) { break '__kf_loop_1; }
            if reg_is_5g_240chan_in_rule(cur_rule_ptr, bonded_ch_ptr) {
                (*(cur_rule_ptr)).max_bw = (((320 as i32)) as u16);
                break '__kf_loop_1;
            }
        }
    }
}

// source line 4398
unsafe extern "C" fn reg_is_pwrmode_not_required(mut soc_reg: *mut wlan_regulatory_psoc_priv_obj, mut pwr_mode: u32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 4420
unsafe extern "C" fn reg_fill_master_channels(mut regulat_info: *mut cur_regulatory_info, mut reg_rules: *mut reg_rule_info, mut client_mobility_type: u32, mut mas_chan_list_2g_5g: *mut regulatory_channel, mut mas_chan_list_6g_ap: *mut *mut regulatory_channel, mut mas_chan_list_6g_client: *mut [*mut regulatory_channel; 2], mut soc_reg: *mut wlan_regulatory_psoc_priv_obj) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut curr_reg_rule_location: u32 = 0 as u32;
    let mut country_max_allowed_bw: u32 = (0 as u32);
    let mut num_2g_reg_rules: u32 = 0 as u32;
    let mut num_5g_reg_rules: u32 = 0 as u32;
    let mut num_6g_reg_rules_ap: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut num_6g_reg_rules_client: [*mut u32; 4] = core::mem::zeroed::<[*mut u32; 4]>();
    let mut reg_rule_2g: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    let mut reg_rule_5g: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    let mut reg_rule_6g_ap: [*mut cur_reg_rule; 4] = core::mem::zeroed::<[*mut cur_reg_rule; 4]>();
    let mut reg_rule_6g_client: [*mut *mut cur_reg_rule; 4] = core::mem::zeroed::<[*mut *mut cur_reg_rule; 4]>();
    let mut min_bw_2g: u32 = 0 as u32;
    let mut max_bw_2g: u32 = 0 as u32;
    let mut min_bw_5g: u32 = 0 as u32;
    let mut max_bw_5g: u32 = 0 as u32;
    let mut min_bw_6g_ap: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut max_bw_6g_ap: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut min_bw_6g_client: [*mut u32; 4] = core::mem::zeroed::<[*mut u32; 4]>();
    let mut max_bw_6g_client: [*mut u32; 4] = core::mem::zeroed::<[*mut u32; 4]>();
    min_bw_2g = (*(regulat_info)).min_bw_2g;
    max_bw_2g = (*(regulat_info)).max_bw_2g;
    reg_rule_2g = (*(regulat_info)).reg_rules_2g_ptr;
    num_2g_reg_rules = (*(regulat_info)).num_2g_reg_rules;
    reg_update_max_bw_per_rule(num_2g_reg_rules, reg_rule_2g, ((max_bw_2g) as u16), (((&raw mut (country_max_allowed_bw))) as *mut u32));
    min_bw_5g = (*(regulat_info)).min_bw_5g;
    max_bw_5g = (*(regulat_info)).max_bw_5g;
    reg_rule_5g = (*(regulat_info)).reg_rules_5g_ptr;
    num_5g_reg_rules = (*(regulat_info)).num_5g_reg_rules;
    reg_update_max_bw_per_rule(num_5g_reg_rules, reg_rule_5g, ((max_bw_5g) as u16), (((&raw mut (country_max_allowed_bw))) as *mut u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (min_bw_6g_ap))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(regulat_info)).min_bw_6g_ap)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (max_bw_6g_ap))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(regulat_info)).max_bw_6g_ap)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (reg_rule_6g_ap))) as *mut *mut cur_reg_rule)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(regulat_info)).reg_rules_6g_ap_ptr)) as *mut *mut cur_reg_rule)).wrapping_offset((i) as isize));
            (*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(regulat_info)).num_6g_reg_rules_ap)) as *mut u32)).wrapping_offset((i) as isize));
            reg_update_max_bw_per_rule((*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (reg_rule_6g_ap))) as *mut *mut cur_reg_rule)).wrapping_offset((i) as isize)), (((*((((&raw mut (max_bw_6g_ap))) as *mut u32)).wrapping_offset((i) as isize))) as u16), (((&raw mut (country_max_allowed_bw))) as *mut u32));
        }
    }
    {
        j = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
            (*((((&raw mut (min_bw_6g_client))) as *mut *mut u32)).wrapping_offset((j) as isize)) = (((((((&raw mut (*(regulat_info)).min_bw_6g_client)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32);
            (*((((&raw mut (max_bw_6g_client))) as *mut *mut u32)).wrapping_offset((j) as isize)) = (((((((&raw mut (*(regulat_info)).max_bw_6g_client)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32);
            (*((((&raw mut (reg_rule_6g_client))) as *mut *mut *mut cur_reg_rule)).wrapping_offset((j) as isize)) = (((((((&raw mut (*(regulat_info)).reg_rules_6g_client_ptr)) as *mut [*mut cur_reg_rule; 2])).wrapping_offset((j) as isize))) as *mut *mut cur_reg_rule);
            (*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((j) as isize)) = (((((((&raw mut (*(regulat_info)).num_6g_reg_rules_client)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32);
            {
                k = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((k) < ((((2 as i32)) as u32)))) { break '__kf_loop_3; }
                    reg_update_max_bw_per_rule((*((*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((j) as isize))).wrapping_offset((k) as isize)), (*((*((((&raw mut (reg_rule_6g_client))) as *mut *mut *mut cur_reg_rule)).wrapping_offset((j) as isize))).wrapping_offset((k) as isize)), (((*((*((((&raw mut (max_bw_6g_client))) as *mut *mut u32)).wrapping_offset((j) as isize))).wrapping_offset((k) as isize))) as u16), (((&raw mut (country_max_allowed_bw))) as *mut u32));
                }
            }
        }
    }
    (*(soc_reg)).country_max_allowed_bw = country_max_allowed_bw;
    __qdf_trace_noop((((81 as i32)) as u32), ((b"max_allowed_bw as per current reg rules: %d\0".as_ptr()) as *const u8), country_max_allowed_bw);
    reg_reset_reg_rules(reg_rules);
    (*(reg_rules)).num_of_reg_rules = ((((num_5g_reg_rules).wrapping_add(num_2g_reg_rules))) as u8);
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_4; }
            (*((((&raw mut (*(reg_rules)).num_of_6g_ap_reg_rules)) as *mut u8)).wrapping_offset((i) as isize)) = (((*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((i) as isize))) as u8);
            if (((*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((i) as isize))) > ((((5 as i32)) as u32))) {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: number of reg rules for 6g ap exceeds limit\0".as_ptr()) as *const u8), ((b"reg_fill_master_channels\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            (*((((&raw mut (*(reg_rules)).num_of_6g_client_reg_rules)) as *mut u8)).wrapping_offset((i) as isize)) = (((*((*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((client_mobility_type) as isize))) as u8);
            {
                j = (0 as u32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_5; }
                    if (((*((*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) > ((((5 as i32)) as u32))) {
                        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: number of reg rules for 6g client exceeds limit\0".as_ptr()) as *const u8), ((b"reg_fill_master_channels\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                }
            }
        }
    }
    if (((((*(reg_rules)).num_of_reg_rules) as i32)) > ((10 as i32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: number of reg rules exceeds limit\0".as_ptr()) as *const u8), ((b"reg_fill_master_channels\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(reg_rules)).num_of_reg_rules) != 0 {
        if (num_2g_reg_rules) != 0 {
            qdf_mem_copy((((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)) as *mut core::ffi::c_void), ((reg_rule_2g) as *const core::ffi::c_void), ((((((num_2g_reg_rules) as u64)).wrapping_mul((14u64)))) as u32));
        }
        curr_reg_rule_location = num_2g_reg_rules;
        if (num_5g_reg_rules) != 0 {
            qdf_mem_copy(((((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)).wrapping_offset((curr_reg_rule_location) as isize)) as *mut core::ffi::c_void), ((reg_rule_5g) as *const core::ffi::c_void), ((((((num_5g_reg_rules) as u64)).wrapping_mul((14u64)))) as u32));
            reg_modify_max_bw_for_240mhz_5g_chans(regulat_info, reg_rule_5g);
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_6; }
            if ((*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                qdf_mem_copy((((((((((&raw mut (*(reg_rules)).reg_rules_6g_ap)) as *mut [cur_reg_rule; 5])).wrapping_offset((i) as isize))) as *mut cur_reg_rule)) as *mut core::ffi::c_void), (((*((((&raw mut (reg_rule_6g_ap))) as *mut *mut cur_reg_rule)).wrapping_offset((i) as isize))) as *const core::ffi::c_void), (((((((*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((i) as isize))) as u64)).wrapping_mul((14u64)))) as u32));
            }
            if ((*((*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((client_mobility_type) as isize))) != 0 {
                qdf_mem_copy((((((((((&raw mut (*(reg_rules)).reg_rules_6g_client)) as *mut [cur_reg_rule; 5])).wrapping_offset((i) as isize))) as *mut cur_reg_rule)) as *mut core::ffi::c_void), (((*((*((((&raw mut (reg_rule_6g_client))) as *mut *mut *mut cur_reg_rule)).wrapping_offset((i) as isize))).wrapping_offset((client_mobility_type) as isize))) as *const core::ffi::c_void), (((((((*((*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((client_mobility_type) as isize))) as u64)).wrapping_mul((14u64)))) as u32));
            }
        }
    }
    if (num_5g_reg_rules) != 0 {
        reg_do_auto_bw_correction(num_5g_reg_rules, reg_rule_5g, ((max_bw_5g) as u16));
    }
    if (num_2g_reg_rules) != 0 {
        reg_populate_band_channels((0 as u32), (((13 as i32)) as u32), reg_rule_2g, num_2g_reg_rules, ((min_bw_2g) as u16), mas_chan_list_2g_5g);
    }
    if (num_5g_reg_rules) != 0 {
        reg_populate_band_channels((((14 as i32)) as u32), (((41 as i32)) as u32), reg_rule_5g, num_5g_reg_rules, ((min_bw_5g) as u16), mas_chan_list_2g_5g);
        reg_populate_49g_band_channels(reg_rule_5g, num_5g_reg_rules, ((min_bw_5g) as u16), mas_chan_list_2g_5g);
    }
    {
        i = (0 as u32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_7; }
            if reg_is_pwrmode_not_required(soc_reg, i) {
                continue '__kf_loop_7;
            }
            if ((*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                reg_populate_band_channels_ext_for_6g((0 as u16), (((59 as i32)) as u16), (*((((&raw mut (reg_rule_6g_ap))) as *mut *mut cur_reg_rule)).wrapping_offset((i) as isize)), (*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((i) as isize)), (((*((((&raw mut (min_bw_6g_ap))) as *mut u32)).wrapping_offset((i) as isize))) as u16), (*(mas_chan_list_6g_ap).wrapping_offset((i) as isize)));
            }
            {
                j = (0 as u32);
                let mut __kf_first_8: bool = true;
                '__kf_loop_8: loop {
                    if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_8; }
                    if ((*((*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) != 0 {
                        reg_populate_band_channels_ext_for_6g((0 as u16), (((59 as i32)) as u16), (*((*((((&raw mut (reg_rule_6g_client))) as *mut *mut *mut cur_reg_rule)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize)), (*((*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize)), (((*((*((((&raw mut (min_bw_6g_client))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as u16), (*(((((mas_chan_list_6g_client).wrapping_offset((i) as isize))) as *mut *mut regulatory_channel)).wrapping_offset((j) as isize)));
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 4599
unsafe extern "C" fn reg_set_socpriv_vars(mut soc_reg: *mut wlan_regulatory_psoc_priv_obj, mut regulat_info: *mut cur_regulatory_info, mut psoc: *mut wlan_objmgr_psoc, mut phy_id: u8) {
    (*((((&raw mut (*(soc_reg)).chan_list_recvd)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((1 as i32)) != 0;
    if (*((((&raw mut (*(soc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) {
        (*((((&raw mut (*(soc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
        (*(soc_reg)).cc_src = (((4 as i32)) as u32);
        (*(soc_reg)).user_ctry_set = ((1 as i32)) != 0;
        __qdf_trace_noop((((81 as i32)) as u32), ((b"new user country is set\0".as_ptr()) as *const u8));
        reg_run_11d_state_machine(psoc);
    } else {
        if (*((((&raw mut (*(soc_reg)).new_init_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) {
            (*((((&raw mut (*(soc_reg)).new_init_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
            (*(soc_reg)).cc_src = (((4 as i32)) as u32);
            __qdf_trace_noop((((81 as i32)) as u32), ((b"new init country is set\0".as_ptr()) as *const u8));
        } else {
            if (*((((&raw mut (*(soc_reg)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) {
                (*((((&raw mut (*(soc_reg)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
                (*(soc_reg)).cc_src = (((5 as i32)) as u32);
                (*(soc_reg)).user_ctry_set = ((0 as i32)) != 0;
                reg_run_11d_state_machine(psoc);
            } else {
                if (*((((&raw mut (*(soc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) {
                    (*((((&raw mut (*(soc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
                    (*(soc_reg)).cc_src = (((2 as i32)) as u32);
                    (*(soc_reg)).user_ctry_set = ((0 as i32)) != 0;
                    reg_run_11d_state_machine(psoc);
                } else {
                    if (((((*(soc_reg)).cc_src) == ((0 as u32)))) && ((((((*(soc_reg)).num_phy) as i32)) == (((((phy_id) as i32)).wrapping_add((1 as i32))))))) {
                        (*(soc_reg)).cc_src = (((3 as i32)) as u32);
                    }
                    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).default_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
                    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).def_country_code = (*(regulat_info)).ctry_code;
                    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).def_region_domain = (*(regulat_info)).reg_dmn_pair;
                    if (((*(soc_reg)).cc_src) == ((((3 as i32)) as u32))) {
                        qdf_mem_copy((((((&raw mut (*(soc_reg)).def_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
                        (*(soc_reg)).def_country_code = (*(regulat_info)).ctry_code;
                        (*(soc_reg)).def_region_domain = (*(regulat_info)).reg_dmn_pair;
                        if reg_is_world_alpha2((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) {
                            (*(soc_reg)).cc_src = (((2 as i32)) as u32);
                            reg_run_11d_state_machine(psoc);
                        }
                    }
                }
            }
        }
    }
}

// source line 4670
unsafe extern "C" fn reg_validate_reg_rules(mut num_reg_rules: u32, mut reg_rule: *mut cur_reg_rule, mut max_bw: u16) -> u32 {
    let mut itr: u32 = 0 as u32;
    let mut cur_max_bw: u32 = 0 as u32;
    {
        itr = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = itr; let __nv = (__old).wrapping_add(1); itr = __nv; __old }; }
            if !(((itr) < (num_reg_rules))) { break '__kf_loop_1; }
            cur_max_bw = (((if ((((((*(reg_rule).wrapping_offset((itr) as isize))).max_bw) as i32)) < (((max_bw) as i32))) { ((((*(reg_rule).wrapping_offset((itr) as isize))).max_bw) as i32) } else { ((max_bw) as i32) })) as u32);
            if ((((((((*(reg_rule).wrapping_offset((itr) as isize))).end_freq) as u32)).wrapping_sub(cur_max_bw))) < (((((*(reg_rule).wrapping_offset((itr) as isize))).start_freq) as u32))) {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: start freq = %u, end_freq = %u, max_bw = %u\0".as_ptr()) as *const u8), ((b"reg_validate_reg_rules\0".as_ptr()) as *const u8), ((((*(reg_rule).wrapping_offset((itr) as isize))).start_freq) as i32), ((((*(reg_rule).wrapping_offset((itr) as isize))).end_freq) as i32), cur_max_bw);
                return (((4 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 4700
unsafe extern "C" fn reg_validate_master_chan_list_ext(mut regulat_info: *mut cur_regulatory_info) -> u32 {
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut num_2g_reg_rules: u32 = 0 as u32;
    let mut num_5g_reg_rules: u32 = 0 as u32;
    let mut num_6g_reg_rules_ap: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut num_6g_reg_rules_client: [*mut u32; 4] = core::mem::zeroed::<[*mut u32; 4]>();
    let mut reg_rule_2g: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    let mut reg_rule_5g: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    let mut reg_rule_6g_ap: [*mut cur_reg_rule; 4] = core::mem::zeroed::<[*mut cur_reg_rule; 4]>();
    let mut reg_rule_6g_client: [*mut *mut cur_reg_rule; 4] = core::mem::zeroed::<[*mut *mut cur_reg_rule; 4]>();
    let mut max_bw_2g: u32 = 0 as u32;
    let mut max_bw_5g: u32 = 0 as u32;
    let mut max_bw_6g_ap: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut max_bw_6g_client: [*mut u32; 4] = core::mem::zeroed::<[*mut u32; 4]>();
    max_bw_2g = (*(regulat_info)).max_bw_2g;
    reg_rule_2g = (*(regulat_info)).reg_rules_2g_ptr;
    num_2g_reg_rules = (*(regulat_info)).num_2g_reg_rules;
    if (((0 as u32)) != (reg_validate_reg_rules(num_2g_reg_rules, reg_rule_2g, ((max_bw_2g) as u16)))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid 2GHz reg rules received from fw\0".as_ptr()) as *const u8), ((b"reg_validate_master_chan_list_ext\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    max_bw_5g = (*(regulat_info)).max_bw_5g;
    reg_rule_5g = (*(regulat_info)).reg_rules_5g_ptr;
    num_5g_reg_rules = (*(regulat_info)).num_5g_reg_rules;
    if (((0 as u32)) != (reg_validate_reg_rules(num_5g_reg_rules, reg_rule_5g, ((max_bw_5g) as u16)))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid 5GHz reg rules received from fw\0".as_ptr()) as *const u8), ((b"reg_validate_master_chan_list_ext\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        j = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (max_bw_6g_ap))) as *mut u32)).wrapping_offset((j) as isize)) = (*((((&raw mut (*(regulat_info)).max_bw_6g_ap)) as *mut u32)).wrapping_offset((j) as isize));
            (*((((&raw mut (reg_rule_6g_ap))) as *mut *mut cur_reg_rule)).wrapping_offset((j) as isize)) = (*((((&raw mut (*(regulat_info)).reg_rules_6g_ap_ptr)) as *mut *mut cur_reg_rule)).wrapping_offset((j) as isize));
            (*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((j) as isize)) = (*((((&raw mut (*(regulat_info)).num_6g_reg_rules_ap)) as *mut u32)).wrapping_offset((j) as isize));
            if (((0 as u32)) != (reg_validate_reg_rules((*((((&raw mut (num_6g_reg_rules_ap))) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (reg_rule_6g_ap))) as *mut *mut cur_reg_rule)).wrapping_offset((j) as isize)), (((*((((&raw mut (max_bw_6g_ap))) as *mut u32)).wrapping_offset((j) as isize))) as u16)))) {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid 6GHz AP reg rules received from fw\0".as_ptr()) as *const u8), ((b"reg_validate_master_chan_list_ext\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            (*((((&raw mut (max_bw_6g_client))) as *mut *mut u32)).wrapping_offset((j) as isize)) = (((((((&raw mut (*(regulat_info)).max_bw_6g_client)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32);
            (*((((&raw mut (reg_rule_6g_client))) as *mut *mut *mut cur_reg_rule)).wrapping_offset((j) as isize)) = (((((((&raw mut (*(regulat_info)).reg_rules_6g_client_ptr)) as *mut [*mut cur_reg_rule; 2])).wrapping_offset((j) as isize))) as *mut *mut cur_reg_rule);
            (*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((j) as isize)) = (((((((&raw mut (*(regulat_info)).num_6g_reg_rules_client)) as *mut [u32; 2])).wrapping_offset((j) as isize))) as *mut u32);
            {
                k = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((k) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (((0 as u32)) != (reg_validate_reg_rules((*((*((((&raw mut (num_6g_reg_rules_client))) as *mut *mut u32)).wrapping_offset((j) as isize))).wrapping_offset((k) as isize)), (*((*((((&raw mut (reg_rule_6g_client))) as *mut *mut *mut cur_reg_rule)).wrapping_offset((j) as isize))).wrapping_offset((k) as isize)), (((*((*((((&raw mut (max_bw_6g_client))) as *mut *mut u32)).wrapping_offset((j) as isize))).wrapping_offset((k) as isize))) as u16)))) {
                        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid 6GHz AP reg rules received from fw\0".as_ptr()) as *const u8), ((b"reg_validate_master_chan_list_ext\0".as_ptr()) as *const u8));
                        return (((4 as i32)) as u32);
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 4765
unsafe extern "C" fn __reg_process_master_chan_list_ext(mut regulat_info: *mut cur_regulatory_info) -> u32 {
    let mut soc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut mas_chan_list_2g_5g: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut mas_chan_list_6g_ap: [*mut regulatory_channel; 4] = core::mem::zeroed::<[*mut regulatory_channel; 4]>();
    let mut mas_chan_list_6g_client: [[*mut regulatory_channel; 2]; 4] = core::mem::zeroed::<[[*mut regulatory_channel; 2]; 4]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbg_id: u32 = 0 as u32;
    let mut dir: u32 = 0 as u32;
    let mut phy_id: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut status: u32 = 0 as u32;
    let mut this_mchan_params: *mut mas_chan_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mas_chan_params);
    psoc = (*(regulat_info)).psoc;
    soc_reg = reg_get_psoc_obj(psoc);
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"__reg_process_master_chan_list_ext\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tx_ops = reg_get_psoc_tx_ops(psoc);
    phy_id = (*(regulat_info)).phy_id;
    if ((*(tx_ops)).get_pdev_id_from_phy_id).is_some() {
        (((*(tx_ops)).get_pdev_id_from_phy_id).unwrap_unchecked())(psoc, phy_id, (((&raw mut (pdev_id))) as *mut u8));
    } else {
        pdev_id = phy_id;
    }
    status = reg_validate_master_chan_list_ext(regulat_info);
    if (((0 as u32)) != (status)) {
        return status;
    }
    if reg_ignore_default_country(soc_reg, regulat_info) {
        status = reg_set_curr_country(soc_reg, regulat_info, tx_ops);
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((81 as i32)) as u32), ((b"WLAN restart - Ignore default CC for phy_id: %u\0".as_ptr()) as *const u8), ((phy_id) as i32));
            return (0 as u32);
        }
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"process reg master chan extended list\0".as_ptr()) as *const u8));
    if (*(soc_reg)).offload_enabled {
        dbg_id = (((22 as i32)) as u32);
        dir = (0 as u32);
    } else {
        dbg_id = (((21 as i32)) as u32);
        dir = (((1 as i32)) as u32);
    }
    status = reg_soc_vars_reset_on_failure((*(regulat_info)).status_code, soc_reg, phy_id);
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    this_mchan_params = (((((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))) as *mut mas_chan_params);
    mas_chan_list_2g_5g = (((&raw mut (*(this_mchan_params)).mas_chan_list)) as *mut regulatory_channel);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (mas_chan_list_6g_ap))) as *mut *mut regulatory_channel)).wrapping_offset((i) as isize)) = (((((((&raw mut (*(this_mchan_params)).mas_chan_list_6g_ap)) as *mut [regulatory_channel; 60])).wrapping_offset((i) as isize))) as *mut regulatory_channel);
            qdf_mem_zero((((*((((&raw mut (mas_chan_list_6g_ap))) as *mut *mut regulatory_channel)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void), (((2160 as u64)) as u32));
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    (*((((((((&raw mut (mas_chan_list_6g_client))) as *mut [*mut regulatory_channel; 2])).wrapping_offset((i) as isize))) as *mut *mut regulatory_channel)).wrapping_offset((j) as isize)) = (((((((((((&raw mut (*(this_mchan_params)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset((i) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset((j) as isize))) as *mut regulatory_channel);
                    qdf_mem_zero((((*((((((((&raw mut (mas_chan_list_6g_client))) as *mut [*mut regulatory_channel; 2])).wrapping_offset((i) as isize))) as *mut *mut regulatory_channel)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((2160 as u64)) as u32));
                }
            }
        }
    }
    reg_init_channel_map((*(regulat_info)).dfs_region);
    reg_init_2g_5g_master_chan(mas_chan_list_2g_5g, soc_reg);
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_3; }
            reg_init_6ghz_master_chan((*((((&raw mut (mas_chan_list_6g_ap))) as *mut *mut regulatory_channel)).wrapping_offset((i) as isize)), soc_reg);
            {
                j = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_4; }
                    reg_init_6ghz_master_chan((*((((((((&raw mut (mas_chan_list_6g_client))) as *mut [*mut regulatory_channel; 2])).wrapping_offset((i) as isize))) as *mut *mut regulatory_channel)).wrapping_offset((j) as isize)), soc_reg);
                }
            }
        }
    }
    reg_store_regulatory_ext_info_to_socpriv(soc_reg, regulat_info, phy_id);
    if (((*(this_mchan_params)).client_type) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 6 GHz reg client type invalid\0".as_ptr()) as *const u8), ((b"__reg_process_master_chan_list_ext\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = reg_fill_master_channels(regulat_info, (((&raw mut (*(this_mchan_params)).reg_rules)) as *mut reg_rule_info), (*(this_mchan_params)).client_type, mas_chan_list_2g_5g, (((&raw mut (mas_chan_list_6g_ap))) as *mut *mut regulatory_channel), (((&raw mut (mas_chan_list_6g_client))) as *mut [*mut regulatory_channel; 2]), soc_reg);
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    status = reg_send_ctl_info(soc_reg, regulat_info, tx_ops);
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    reg_set_socpriv_vars(soc_reg, regulat_info, psoc, phy_id);
    status = reg_set_psoc_fcc_rules(soc_reg, regulat_info);
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, dbg_id);
    if !(pdev).is_null() {
        status = reg_propagate_mas_chan_list_and_fill_legacy_list(psoc, pdev, dir, dbg_id);
        wlan_objmgr_pdev_release_ref(pdev, dbg_id);
        return status;
    }
    return (0 as u32);
}

// source line 4897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_process_master_chan_list_ext(mut regulat_info: *mut cur_regulatory_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut dbg_id: u32 = 0 as u32;
    status = __reg_process_master_chan_list_ext(regulat_info);
    psoc = (*(regulat_info)).psoc;
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if (!(((*(reg_tx_ops)).set_wait_for_init_cc_response_event).is_some())) {
        return status;
    }
    pdev = reg_get_pdev_from_phy_id(psoc, (*(regulat_info)).phy_id, reg_tx_ops, (*(regulat_info)).offload_enabled, (((&raw mut (dbg_id))) as *mut u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev obj is NULL\0".as_ptr()) as *const u8), ((b"reg_process_master_chan_list_ext\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (((*(reg_tx_ops)).set_wait_for_init_cc_response_event).unwrap_unchecked())(pdev, status);
    wlan_objmgr_pdev_release_ref(pdev, dbg_id);
    return status;
}

// source line 4925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_6g_ap_master_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut ap_pwr_type: u32, mut chan_list: *mut regulatory_channel) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut master_chan_list_6g: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_6g_ap_master_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((ap_pwr_type) >= ((((4 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    master_chan_list_6g = (((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_ap)) as *mut [regulatory_channel; 60])).wrapping_offset((ap_pwr_type) as isize))) as *mut regulatory_channel);
    qdf_mem_copy(((chan_list) as *mut core::ffi::c_void), ((master_chan_list_6g) as *const core::ffi::c_void), (((2160 as u64)) as u32));
    return (0 as u32);
}

// source line 5950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_power_string(mut power_type: u32) -> *const u8 {
    match ((power_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"LP\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"SP\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"VLP\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"C2C\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 5969
unsafe extern "C" fn __reg_process_master_chan_list(mut regulat_info: *mut cur_regulatory_info) -> u32 {
    let mut soc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut num_2g_reg_rules: u32 = 0 as u32;
    let mut num_5g_reg_rules: u32 = 0 as u32;
    let mut country_max_allowed_bw: u32 = (0 as u32);
    let mut reg_rule_2g: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    let mut reg_rule_5g: *mut cur_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_reg_rule);
    let mut min_bw_2g: u16 = 0 as u16;
    let mut max_bw_2g: u16 = 0 as u16;
    let mut min_bw_5g: u16 = 0 as u16;
    let mut max_bw_5g: u16 = 0 as u16;
    let mut mas_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbg_id: u32 = 0 as u32;
    let mut dir: u32 = 0 as u32;
    let mut phy_id: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut reg_rules: *mut reg_rule_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_rule_info);
    let mut status: u32 = 0 as u32;
    psoc = (*(regulat_info)).psoc;
    soc_reg = reg_get_psoc_obj(psoc);
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"__reg_process_master_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tx_ops = reg_get_psoc_tx_ops(psoc);
    phy_id = (*(regulat_info)).phy_id;
    if ((*(tx_ops)).get_pdev_id_from_phy_id).is_some() {
        (((*(tx_ops)).get_pdev_id_from_phy_id).unwrap_unchecked())(psoc, phy_id, (((&raw mut (pdev_id))) as *mut u8));
    } else {
        pdev_id = phy_id;
    }
    if reg_ignore_default_country(soc_reg, regulat_info) {
        status = reg_set_curr_country(soc_reg, regulat_info, tx_ops);
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((81 as i32)) as u32), ((b"WLAN restart - Ignore default CC for phy_id: %u\0".as_ptr()) as *const u8), ((phy_id) as i32));
            return (0 as u32);
        }
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"process reg master chan list\0".as_ptr()) as *const u8));
    if (*(soc_reg)).offload_enabled {
        dbg_id = (((22 as i32)) as u32);
        dir = (0 as u32);
    } else {
        dbg_id = (((21 as i32)) as u32);
        dir = (((1 as i32)) as u32);
    }
    status = reg_soc_vars_reset_on_failure((*(regulat_info)).status_code, soc_reg, phy_id);
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    mas_chan_list = (((&raw mut ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).mas_chan_list)) as *mut regulatory_channel);
    reg_init_channel_map((*(regulat_info)).dfs_region);
    reg_init_legacy_master_chan(mas_chan_list, soc_reg);
    (*(soc_reg)).num_phy = (*(regulat_info)).num_phy;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).phybitmap = (*(regulat_info)).phybitmap;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).dfs_region = (*(regulat_info)).dfs_region;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).ctry_code = (*(regulat_info)).ctry_code;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).reg_dmn_pair = (((*(regulat_info)).reg_dmn_pair) as u32);
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).current_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(soc_reg)).cur_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    __qdf_trace_noop((((81 as i32)) as u32), ((b"set cur_country %.2s\0".as_ptr()) as *const u8), (((&raw mut (*(soc_reg)).cur_country)) as *mut u8));
    min_bw_2g = (((*(regulat_info)).min_bw_2g) as u16);
    max_bw_2g = (((*(regulat_info)).max_bw_2g) as u16);
    reg_rule_2g = (*(regulat_info)).reg_rules_2g_ptr;
    num_2g_reg_rules = (*(regulat_info)).num_2g_reg_rules;
    reg_update_max_bw_per_rule(num_2g_reg_rules, reg_rule_2g, max_bw_2g, (((&raw mut (country_max_allowed_bw))) as *mut u32));
    min_bw_5g = (((*(regulat_info)).min_bw_5g) as u16);
    max_bw_5g = (((*(regulat_info)).max_bw_5g) as u16);
    reg_rule_5g = (*(regulat_info)).reg_rules_5g_ptr;
    num_5g_reg_rules = (*(regulat_info)).num_5g_reg_rules;
    reg_update_max_bw_per_rule(num_5g_reg_rules, reg_rule_5g, max_bw_5g, (((&raw mut (country_max_allowed_bw))) as *mut u32));
    (*(soc_reg)).country_max_allowed_bw = country_max_allowed_bw;
    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).max_bw_5g = (((*(regulat_info)).max_bw_5g) as u16);
    reg_rules = (((&raw mut ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).reg_rules)) as *mut reg_rule_info);
    reg_reset_reg_rules(reg_rules);
    (*(reg_rules)).num_of_reg_rules = ((((num_5g_reg_rules).wrapping_add(num_2g_reg_rules))) as u8);
    if (((((*(reg_rules)).num_of_reg_rules) as i32)) > ((10 as i32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: number of reg rules exceeds limit\0".as_ptr()) as *const u8), ((b"__reg_process_master_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(reg_rules)).num_of_reg_rules) != 0 {
        if (num_2g_reg_rules) != 0 {
            qdf_mem_copy((((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)) as *mut core::ffi::c_void), ((reg_rule_2g) as *const core::ffi::c_void), ((((((num_2g_reg_rules) as u64)).wrapping_mul((14u64)))) as u32));
        }
        if (num_5g_reg_rules) != 0 {
            qdf_mem_copy(((((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)).wrapping_offset((num_2g_reg_rules) as isize)) as *mut core::ffi::c_void), ((reg_rule_5g) as *const core::ffi::c_void), ((((((num_5g_reg_rules) as u64)).wrapping_mul((14u64)))) as u32));
        }
    }
    if ((num_5g_reg_rules) != ((0 as u32))) {
        reg_do_auto_bw_correction(num_5g_reg_rules, reg_rule_5g, max_bw_5g);
    }
    if ((num_2g_reg_rules) != ((0 as u32))) {
        reg_populate_band_channels((0 as u32), (((13 as i32)) as u32), reg_rule_2g, num_2g_reg_rules, min_bw_2g, mas_chan_list);
    }
    if ((num_5g_reg_rules) != ((0 as u32))) {
        reg_populate_band_channels((((14 as i32)) as u32), (((41 as i32)) as u32), reg_rule_5g, num_5g_reg_rules, min_bw_5g, mas_chan_list);
        reg_populate_49g_band_channels(reg_rule_5g, num_5g_reg_rules, min_bw_5g, mas_chan_list);
        reg_populate_6g_band_channels(reg_rule_5g, num_5g_reg_rules, min_bw_5g, mas_chan_list);
    }
    (*((((&raw mut (*(soc_reg)).chan_list_recvd)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((1 as i32)) != 0;
    status = reg_send_ctl_info(soc_reg, regulat_info, tx_ops);
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    if (*((((&raw mut (*(soc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) {
        (*((((&raw mut (*(soc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
        (*(soc_reg)).cc_src = (((4 as i32)) as u32);
        (*(soc_reg)).user_ctry_set = ((1 as i32)) != 0;
        __qdf_trace_noop((((81 as i32)) as u32), ((b"new user country is set\0".as_ptr()) as *const u8));
        reg_run_11d_state_machine(psoc);
    } else {
        if (*((((&raw mut (*(soc_reg)).new_init_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) {
            (*((((&raw mut (*(soc_reg)).new_init_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
            (*(soc_reg)).cc_src = (((4 as i32)) as u32);
            __qdf_trace_noop((((81 as i32)) as u32), ((b"new init country is set\0".as_ptr()) as *const u8));
        } else {
            if (*((((&raw mut (*(soc_reg)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) {
                (*((((&raw mut (*(soc_reg)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
                (*(soc_reg)).cc_src = (((5 as i32)) as u32);
                (*(soc_reg)).user_ctry_set = ((0 as i32)) != 0;
                reg_run_11d_state_machine(psoc);
            } else {
                if (*((((&raw mut (*(soc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) {
                    (*((((&raw mut (*(soc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
                    (*(soc_reg)).cc_src = (((2 as i32)) as u32);
                    (*(soc_reg)).user_ctry_set = ((0 as i32)) != 0;
                    reg_run_11d_state_machine(psoc);
                } else {
                    if (((((*(soc_reg)).cc_src) == ((0 as u32)))) && ((((((*(soc_reg)).num_phy) as i32)) == (((((phy_id) as i32)).wrapping_add((1 as i32))))))) {
                        (*(soc_reg)).cc_src = (((3 as i32)) as u32);
                    }
                    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).default_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
                    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).def_country_code = (*(regulat_info)).ctry_code;
                    ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).def_region_domain = (*(regulat_info)).reg_dmn_pair;
                    if (((*(soc_reg)).cc_src) == ((((3 as i32)) as u32))) {
                        qdf_mem_copy((((((&raw mut (*(soc_reg)).def_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
                        (*(soc_reg)).def_country_code = (*(regulat_info)).ctry_code;
                        (*(soc_reg)).def_region_domain = (*(regulat_info)).reg_dmn_pair;
                        if reg_is_world_alpha2((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) {
                            (*(soc_reg)).cc_src = (((2 as i32)) as u32);
                            reg_run_11d_state_machine(psoc);
                        }
                    }
                }
            }
        }
    }
    status = reg_set_psoc_fcc_rules(soc_reg, regulat_info);
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, dbg_id);
    if !(pdev).is_null() {
        status = reg_propagate_mas_chan_list_and_fill_legacy_list(psoc, pdev, dir, dbg_id);
        wlan_objmgr_pdev_release_ref(pdev, dbg_id);
        return status;
    }
    return (0 as u32);
}

// source line 6184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_process_master_chan_list(mut regulat_info: *mut cur_regulatory_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut dbg_id: u32 = 0 as u32;
    status = __reg_process_master_chan_list(regulat_info);
    psoc = (*(regulat_info)).psoc;
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if (!(((*(reg_tx_ops)).set_wait_for_init_cc_response_event).is_some())) {
        return status;
    }
    pdev = reg_get_pdev_from_phy_id(psoc, (*(regulat_info)).phy_id, reg_tx_ops, (*(regulat_info)).offload_enabled, (((&raw mut (dbg_id))) as *mut u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev obj is NULL\0".as_ptr()) as *const u8), ((b"reg_process_master_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (((*(reg_tx_ops)).set_wait_for_init_cc_response_event).unwrap_unchecked())(pdev, status);
    wlan_objmgr_pdev_release_ref(pdev, dbg_id);
    return status;
}

// source line 6213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_current_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_current_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy(((chan_list) as *mut core::ffi::c_void), (((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)) as *const core::ffi::c_void), (((3672 as u64)) as u32));
    return (0 as u32);
}

// source line 6233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_secondary_current_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_secondary_current_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy(((chan_list) as *mut core::ffi::c_void), (((((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel)) as *const core::ffi::c_void), (((3672 as u64)) as u32));
    return (0 as u32);
}

// source line 6323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_psd_2_eirp(mut pdev: *mut wlan_objmgr_pdev, mut psd: i16, mut ch_bw: u16, mut eirp: *mut i16) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut ten_log10_bw: i16 = 0 as i16;
    let mut i: u8 = 0 as u8;
    let mut num_bws: u8 = 0 as u8;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_psd_2_eirp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    num_bws = (((11 as u64)) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_bws) as i32)))) { break '__kf_loop_1; }
            if ((((ch_bw) as i32)) == (((((*((((&raw const (bw_to_10log10_map))) as *const bw_10log10_pair)).wrapping_offset((i) as isize))).bw) as i32))) {
                ten_log10_bw = ((*((((&raw const (bw_to_10log10_map))) as *const bw_10log10_pair)).wrapping_offset((i) as isize))).ten_l_ten;
                (*(eirp)) = ((((((psd) as i32)).wrapping_add(((ten_log10_bw) as i32)))) as i16);
                return (0 as u32);
            }
        }
    }
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input bandwidth %hd\0".as_ptr()) as *const u8), ((b"reg_psd_2_eirp\0".as_ptr()) as *const u8), ((ch_bw) as i32));
    return (((16 as i32)) as u32);
}

// source line 6353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_eirp_2_psd(mut pdev: *mut wlan_objmgr_pdev, mut ch_bw: u16, mut eirp: i16, mut psd: *mut i16) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut ten_log10_bw: i16 = 0 as i16;
    let mut i: u8 = 0 as u8;
    let mut num_bws: u8 = 0 as u8;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_eirp_2_psd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    num_bws = (((11 as u64)) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_bws) as i32)))) { break '__kf_loop_1; }
            if ((((ch_bw) as i32)) == (((((*((((&raw const (bw_to_10log10_map))) as *const bw_10log10_pair)).wrapping_offset((i) as isize))).bw) as i32))) {
                ten_log10_bw = ((*((((&raw const (bw_to_10log10_map))) as *const bw_10log10_pair)).wrapping_offset((i) as isize))).ten_l_ten;
                (*(psd)) = ((((((eirp) as i32)).wrapping_sub(((ten_log10_bw) as i32)))) as i16);
                return (0 as u32);
            }
        }
    }
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input bandwidth %hd\0".as_ptr()) as *const u8), ((b"reg_eirp_2_psd\0".as_ptr()) as *const u8), ((ch_bw) as i32));
    return (((16 as i32)) as u32);
}

