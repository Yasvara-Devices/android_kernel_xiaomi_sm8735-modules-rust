// ===========================================================================
// LAYER 1: Module Core Logic — lpass_cdc_comp
// Source: qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-comp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_load_compander_coeff: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_load_compander_coeff ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_update_compander_setting: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_update_compander_setting ; .previous");

// source line 6
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_load_compander_coeff(mut component: *mut snd_soc_component, mut lsb_reg: u16, mut msb_reg: u16, mut comp_coeff_table: *mut comp_coeff_val, mut arr_size: u16) -> i32 {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((arr_size) as i32)))) { break '__kf_loop_1; }
            snd_soc_component_write(component, ((lsb_reg) as u32), ((((*(comp_coeff_table).wrapping_offset((i) as isize))).lsb) as u32));
            snd_soc_component_write(component, ((msb_reg) as u32), ((((*(comp_coeff_table).wrapping_offset((i) as isize))).msb) as u32));
        }
    }
    return (0 as i32);
}

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_update_compander_setting(mut component: *mut snd_soc_component, mut start_addr: u16, mut comp_setting: *mut lpass_cdc_comp_setting) -> i32 {
    let mut zone2_rms: i32 = 0 as i32;
    let mut zone3_rms: i32 = 0 as i32;
    let mut zone4_rms: i32 = 0 as i32;
    let mut zone5_rms: i32 = 0 as i32;
    let mut zone6_rms: i32 = 0 as i32;
    let mut path_gain: i32 = 0 as i32;
    let mut max_attn: i32 = 0 as i32;
    let mut zone1_rms: i32 = (6 as i32);
    let mut upper_gain_int: i32 = (*(comp_setting)).upper_gain_int;
    let mut lower_gain_int: i32 = (*(comp_setting)).lower_gain_int;
    let mut ana_addr_map: i32 = (*(comp_setting)).ana_addr_map;
    let mut upper_gain_dig_int: i32 = ((upper_gain_int).wrapping_sub(lower_gain_int));
    snd_soc_component_write(component, ((((((start_addr) as i32)).wrapping_add((8 as i32)))) as u32), ((zone1_rms) as u32));
    if ((upper_gain_dig_int) >= ((24 as i32))) {
        zone2_rms = (18 as i32);
    } else {
        if ((upper_gain_dig_int) >= ((18 as i32))) {
            zone2_rms = (12 as i32);
        } else {
            zone2_rms = upper_gain_dig_int;
        }
    }
    snd_soc_component_write(component, ((((((start_addr) as i32)).wrapping_add((12 as i32)))) as u32), ((zone2_rms) as u32));
    if ((upper_gain_dig_int) >= ((66 as i32))) {
        zone3_rms = (33 as i32);
    } else {
        if ((upper_gain_dig_int) >= ((36 as i32))) {
            zone3_rms = (30 as i32);
        } else {
            if ((upper_gain_dig_int) >= ((30 as i32))) {
                zone3_rms = (24 as i32);
            } else {
                zone3_rms = upper_gain_dig_int;
            }
        }
    }
    snd_soc_component_write(component, ((((((start_addr) as i32)).wrapping_add((16 as i32)))) as u32), ((zone3_rms) as u32));
    if ((upper_gain_dig_int) >= ((66 as i32))) {
        zone4_rms = (48 as i32);
    } else {
        if ((upper_gain_dig_int) >= ((48 as i32))) {
            zone4_rms = (42 as i32);
        } else {
            if ((upper_gain_dig_int) >= ((42 as i32))) {
                zone4_rms = (36 as i32);
            } else {
                zone4_rms = upper_gain_dig_int;
            }
        }
    }
    snd_soc_component_write(component, ((((((start_addr) as i32)).wrapping_add((20 as i32)))) as u32), ((zone4_rms) as u32));
    if ((upper_gain_dig_int) >= ((69 as i32))) {
        zone5_rms = (63 as i32);
    } else {
        if ((upper_gain_dig_int) >= ((66 as i32))) {
            zone5_rms = (60 as i32);
        } else {
            if ((upper_gain_dig_int) >= ((60 as i32))) {
                zone5_rms = (54 as i32);
            } else {
                if ((upper_gain_dig_int) >= ((54 as i32))) {
                    zone5_rms = (48 as i32);
                } else {
                    zone5_rms = upper_gain_dig_int;
                }
            }
        }
    }
    snd_soc_component_write(component, ((((((start_addr) as i32)).wrapping_add((24 as i32)))) as u32), ((zone5_rms) as u32));
    zone6_rms = upper_gain_dig_int;
    snd_soc_component_write(component, ((((((start_addr) as i32)).wrapping_add((28 as i32)))) as u32), ((zone6_rms) as u32));
    if ((lower_gain_int) < ((0 as i32))) {
        max_attn = (((256 as i32)).wrapping_add(lower_gain_int));
    } else {
        max_attn = lower_gain_int;
    }
    snd_soc_component_write(component, ((((((start_addr) as i32)).wrapping_add((32 as i32)))) as u32), ((max_attn) as u32));
    path_gain = ((zone6_rms).wrapping_sub({ let mut __x: i32 = lower_gain_int;
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }));
    snd_soc_component_write(component, ((((((start_addr) as i32)).wrapping_add((36 as i32)))) as u32), ((path_gain) as u32));
    snd_soc_component_write(component, ((((((start_addr) as i32)).wrapping_add((40 as i32)))) as u32), ((ana_addr_map) as u32));
    return (0 as i32);
}

