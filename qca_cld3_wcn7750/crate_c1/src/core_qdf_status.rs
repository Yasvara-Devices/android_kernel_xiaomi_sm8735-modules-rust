// ===========================================================================
// LAYER 1: Module Core Logic — qdf_status
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_status.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_status_to_os_return: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_status_to_os_return ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_status_from_os_return: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_status_from_os_return ; .previous");

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_status_to_os_return(mut status: u32) -> i32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as i32);
        },
        1 => '__kf_sw_1: {
            return ((16 as i32)).wrapping_neg();
        },
        2 => '__kf_sw_1: {
            return ((12 as i32)).wrapping_neg();
        },
        3 => '__kf_sw_1: {
            return ((11 as i32)).wrapping_neg();
        },
        4 => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
        5 => '__kf_sw_1: {
            return ((14 as i32)).wrapping_neg();
        },
        6 => '__kf_sw_1: {
            return ((114 as i32)).wrapping_neg();
        },
        7 => '__kf_sw_1: {
            return ((74 as i32)).wrapping_neg();
        },
        8 => '__kf_sw_1: {
            return ((16 as i32)).wrapping_neg();
        },
        9 => '__kf_sw_1: {
            return ((125 as i32)).wrapping_neg();
        },
        10 => '__kf_sw_1: {
            return ((103 as i32)).wrapping_neg();
        },
        12 => '__kf_sw_1: {
            return ((1 as i32)).wrapping_neg();
        },
        14 => '__kf_sw_1: {
            return ((17 as i32)).wrapping_neg();
        },
        17 => '__kf_sw_1: {
            return ((2 as i32)).wrapping_neg();
        },
        18 => '__kf_sw_1: {
            return ((7 as i32)).wrapping_neg();
        },
        19 => '__kf_sw_1: {
            return ((28 as i32)).wrapping_neg();
        },
        20 => '__kf_sw_1: {
            return ((99 as i32)).wrapping_neg();
        },
        21 => '__kf_sw_1: {
            return ((6 as i32)).wrapping_neg();
        },
        22 => '__kf_sw_1: {
            return ((100 as i32)).wrapping_neg();
        },
        23 => '__kf_sw_1: {
            return ((5 as i32)).wrapping_neg();
        },
        25 => '__kf_sw_1: {
            return ((102 as i32)).wrapping_neg();
        },
        24 => '__kf_sw_1: {
            return ((115 as i32)).wrapping_neg();
        },
        15 => '__kf_sw_1: {
            return ((110 as i32)).wrapping_neg();
        },
        11 => '__kf_sw_1: {
            return ((95 as i32)).wrapping_neg();
        },
        _ => '__kf_sw_1: {
            return ((1 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_status_from_os_return(mut rc: i32) -> u32 {
    match ((rc) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        -12 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        -11 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        -22 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        -14 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        -114 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        -74 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        -16 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        -125 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        -103 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        -1 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        -17 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        -2 => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
        -7 => '__kf_sw_1: {
            return (((18 as i32)) as u32);
        },
        -28 => '__kf_sw_1: {
            return (((19 as i32)) as u32);
        },
        -99 => '__kf_sw_1: {
            return (((20 as i32)) as u32);
        },
        -6 => '__kf_sw_1: {
            return (((21 as i32)) as u32);
        },
        -100 => '__kf_sw_1: {
            return (((22 as i32)) as u32);
        },
        -5 => '__kf_sw_1: {
            return (((23 as i32)) as u32);
        },
        -102 => '__kf_sw_1: {
            return (((25 as i32)) as u32);
        },
        -115 => '__kf_sw_1: {
            return (((24 as i32)) as u32);
        },
        -110 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        -512 => '__kf_sw_1: {
            return (((48 as i32)) as u32);
        },
        -95 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
    }
    0 as u32
}

