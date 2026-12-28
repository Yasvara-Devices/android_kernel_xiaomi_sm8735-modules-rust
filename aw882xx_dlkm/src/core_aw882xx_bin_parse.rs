// ===========================================================================
// LAYER 1: Module Core Logic — aw882xx_bin_parse
// Source: qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx_bin_parse.c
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
    pub static mut profile_name: [*mut u8; 11] = unsafe { { let mut __init: [*mut u8; 11] = core::mem::zeroed();
__init[0] = ((b"Music\0".as_ptr()) as *mut u8);
__init[1] = ((b"Voice\0".as_ptr()) as *mut u8);
__init[2] = ((b"Voip\0".as_ptr()) as *mut u8);
__init[3] = ((b"Ringtone\0".as_ptr()) as *mut u8);
__init[4] = ((b"Ringtone_hs\0".as_ptr()) as *mut u8);
__init[5] = ((b"Lowpower\0".as_ptr()) as *mut u8);
__init[6] = ((b"Bypass\0".as_ptr()) as *mut u8);
__init[7] = ((b"Mmi\0".as_ptr()) as *mut u8);
__init[8] = ((b"Fm\0".as_ptr()) as *mut u8);
__init[9] = ((b"Notification\0".as_ptr()) as *mut u8);
__init[10] = ((b"Receiver\0".as_ptr()) as *mut u8);
__init } };
}
use __globals::profile_name;

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_check_sum(mut bin: *mut aw_bin, mut bin_num: i32) -> i32 {
    let mut i: u32 = (0 as u32);
    let mut sum_data: u32 = (0 as u32);
    let mut check_sum: u32 = (0 as u32);
    let mut p_check_sum: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
    }
    p_check_sum = (((((((&raw mut ((*(bin)).info).data)) as *mut u8)).wrapping_offset((((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr).wrapping_sub(((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).header_len))) as isize))) as *mut u8);
    {
    }
    check_sum = (((((((((((*((p_check_sum).wrapping_offset(((3 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*((p_check_sum).wrapping_offset(((2 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((p_check_sum).wrapping_offset(((1 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(p_check_sum))) as u32)));
    {
        i = (((4 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).bin_data_len).wrapping_add(((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).header_len))))) { break '__kf_loop_1; }
            { let __old = sum_data; let __nv = __old.wrapping_add((((*((p_check_sum).wrapping_offset((i) as isize)))) as u32)); sum_data = __nv; __nv };
        }
    }
    {
    }
    if ((sum_data) != (check_sum)) {
        p_check_sum = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        {
        }
        {
        }
        return ((22 as i32)).wrapping_neg();
    }
    p_check_sum = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    return (0 as i32);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_check_data_version(mut bin: *mut aw_bin, mut bin_num: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    {
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).bin_data_ver) == (((i) as u32))) {
                return (0 as i32);
            }
        }
    }
    {
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_check_register_num_v1(mut bin: *mut aw_bin, mut bin_num: i32) -> i32 {
    let mut check_register_num: u32 = (0 as u32);
    let mut parse_register_num: u32 = (0 as u32);
    let mut p_check_sum: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
    }
    p_check_sum = (((((((&raw mut ((*(bin)).info).data)) as *mut u8)).wrapping_offset((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr) as isize))) as *mut u8);
    {
    }
    parse_register_num = (((((((((((*((p_check_sum).wrapping_offset(((3 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*((p_check_sum).wrapping_offset(((2 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((p_check_sum).wrapping_offset(((1 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(p_check_sum))) as u32)));
    check_register_num = { let __a: u32 = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).bin_data_len).wrapping_sub((((4 as i32)) as u32))); let __b: u32 = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).reg_byte_len).wrapping_add(((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).data_byte_len)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    {
    }
    if ((parse_register_num) != (check_register_num)) {
        p_check_sum = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        {
        }
        {
        }
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).reg_num = parse_register_num;
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_len = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).bin_data_len).wrapping_sub((((4 as i32)) as u32)));
    p_check_sum = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr).wrapping_add((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_check_dsp_reg_num_v1(mut bin: *mut aw_bin, mut bin_num: i32) -> i32 {
    let mut check_dsp_reg_num: u32 = (0 as u32);
    let mut parse_dsp_reg_num: u32 = (0 as u32);
    let mut p_check_sum: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
    }
    p_check_sum = (((((((&raw mut ((*(bin)).info).data)) as *mut u8)).wrapping_offset((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr) as isize))) as *mut u8);
    {
    }
    parse_dsp_reg_num = (((((((((((*((p_check_sum).wrapping_offset(((7 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*((p_check_sum).wrapping_offset(((6 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((p_check_sum).wrapping_offset(((5 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*((p_check_sum).wrapping_offset(((4 as i32)) as isize)))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).reg_data_byte_len = (((((((((((*((p_check_sum).wrapping_offset(((11 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*((p_check_sum).wrapping_offset(((10 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((p_check_sum).wrapping_offset(((9 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*((p_check_sum).wrapping_offset(((8 as i32)) as isize)))) as u32)));
    check_dsp_reg_num = { let __a: u32 = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).bin_data_len).wrapping_sub((((12 as i32)) as u32))); let __b: u32 = ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).reg_data_byte_len; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    {
    }
    if ((parse_dsp_reg_num) != (check_dsp_reg_num)) {
        p_check_sum = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        {
        }
        {
        }
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).download_addr = (((((((((((*((p_check_sum).wrapping_offset(((3 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*((p_check_sum).wrapping_offset(((2 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((p_check_sum).wrapping_offset(((1 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(p_check_sum))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).reg_num = parse_dsp_reg_num;
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_len = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).bin_data_len).wrapping_sub((((12 as i32)) as u32)));
    p_check_sum = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr).wrapping_add((((12 as i32)) as u32)));
    return (0 as i32);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_check_soc_app_num_v1(mut bin: *mut aw_bin, mut bin_num: i32) -> i32 {
    let mut check_soc_app_num: u32 = (0 as u32);
    let mut parse_soc_app_num: u32 = (0 as u32);
    let mut p_check_sum: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
    }
    p_check_sum = (((((((&raw mut ((*(bin)).info).data)) as *mut u8)).wrapping_offset((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr) as isize))) as *mut u8);
    {
    }
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).app_version = (((((((((((*((p_check_sum).wrapping_offset(((3 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*((p_check_sum).wrapping_offset(((2 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((p_check_sum).wrapping_offset(((1 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(p_check_sum))) as u32)));
    parse_soc_app_num = (((((((((((*((p_check_sum).wrapping_offset(((11 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*((p_check_sum).wrapping_offset(((10 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((p_check_sum).wrapping_offset(((9 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*((p_check_sum).wrapping_offset(((8 as i32)) as isize)))) as u32)));
    check_soc_app_num = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).bin_data_len).wrapping_sub((((12 as i32)) as u32)));
    {
    }
    if ((parse_soc_app_num) != (check_soc_app_num)) {
        p_check_sum = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        {
        }
        {
        }
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).reg_num = parse_soc_app_num;
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).download_addr = (((((((((((*((p_check_sum).wrapping_offset(((7 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*((p_check_sum).wrapping_offset(((6 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((p_check_sum).wrapping_offset(((5 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*((p_check_sum).wrapping_offset(((4 as i32)) as isize)))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_len = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).bin_data_len).wrapping_sub((((12 as i32)) as u32)));
    p_check_sum = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr = ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((bin_num) as isize))).valid_data_addr).wrapping_add((((12 as i32)) as u32)));
    return (0 as i32);
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_get_single_bin_header_1_0_0(mut bin: *mut aw_bin) {
    let mut i: i32 = (0 as i32);
    {
    }
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).header_len = (((60 as i32)) as u32);
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).check_sum = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((3 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((2 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((1 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*((*(bin)).p_addr))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).header_ver = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((7 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((6 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((5 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((4 as i32)) as isize)))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).bin_data_type = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((11 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((10 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((9 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((8 as i32)) as isize)))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).bin_data_ver = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((15 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((14 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((13 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((12 as i32)) as isize)))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).bin_data_len = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((19 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((18 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((17 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((16 as i32)) as isize)))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).ui_ver = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((23 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((22 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((21 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((20 as i32)) as isize)))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).reg_byte_len = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((35 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((34 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((33 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((32 as i32)) as isize)))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).data_byte_len = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((39 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((38 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((37 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((36 as i32)) as isize)))) as u32)));
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).device_addr = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((43 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((42 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((41 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((40 as i32)) as isize)))) as u32)));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).chip_type)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((*(bin)).p_addr).wrapping_offset(((24 as i32)) as isize)).wrapping_offset((i) as isize)));
        }
    }
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).reg_num = (0 as u32);
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).reg_data_byte_len = (0 as u32);
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).download_addr = (0 as u32);
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).app_version = (0 as u32);
    ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).valid_data_len = (0 as u32);
    { let __lp = ((&raw mut (*(bin)).all_bin_parse_num)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_parse_each_of_multi_bins_1_0_0(mut bin_num: u32, mut bin_serial_num: i32, mut bin: *mut aw_bin) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut bin_start_addr: u32 = (0 as u32);
    let mut valid_data_len: u32 = (0 as u32);
    {
    }
    if (!((bin_serial_num) != 0)) {
        bin_start_addr = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((67 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((66 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((65 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((64 as i32)) as isize)))) as u32)));
        { let __lp = ((&raw mut (*(bin)).p_addr)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((((((60 as i32)) as u32)).wrapping_add(bin_start_addr))) as isize); *__lp = __nv; __nv };
        ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).valid_data_addr = ((((((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((((*(bin)).all_bin_parse_num).wrapping_sub((((1 as i32)) as u32)))) as isize))).valid_data_addr).wrapping_add((((4 as i32)) as u32)))).wrapping_add((((((8 as i32)) as u32)).wrapping_mul(bin_num))))).wrapping_add((((60 as i32)) as u32)));
    } else {
        valid_data_len = ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((((*(bin)).all_bin_parse_num).wrapping_sub((((1 as i32)) as u32)))) as isize))).bin_data_len;
        { let __lp = ((&raw mut (*(bin)).p_addr)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((((((60 as i32)) as u32)).wrapping_add(valid_data_len))) as isize); *__lp = __nv; __nv };
        ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).valid_data_addr = ((((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((((*(bin)).all_bin_parse_num).wrapping_sub((((1 as i32)) as u32)))) as isize))).valid_data_addr).wrapping_add(((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((((*(bin)).all_bin_parse_num).wrapping_sub((((1 as i32)) as u32)))) as isize))).bin_data_len))).wrapping_add((((60 as i32)) as u32)));
    }
    ret = aw_parse_bin_header_1_0_0(bin);
    return ret;
}

// source line 315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw_get_multi_bin_header_1_0_0(mut bin: *mut aw_bin) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut bin_num: u32 = (0 as u32);
    {
    }
    bin_num = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((63 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((62 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((61 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((60 as i32)) as isize)))) as u32)));
    if (((*(bin)).multi_bin_parse_num) == ((((1 as i32)) as u32))) {
        ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).valid_data_addr = (((60 as i32)) as u32);
    }
    aw_get_single_bin_header_1_0_0(bin);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (bin_num))) { break '__kf_loop_1; }
            {
            }
            ret = aw_parse_each_of_multi_bins_1_0_0(bin_num, i, bin);
            if ((ret) < ((0 as i32))) {
                return ret;
            }
        }
    }
    return (0 as i32);
}

// source line 349
unsafe extern "C" fn aw_parse_bin_header_1_0_0(mut bin: *mut aw_bin) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut bin_data_type: u32 = 0 as u32;
    {
    }
    bin_data_type = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((11 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((10 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((9 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((8 as i32)) as isize)))) as u32)));
    {
    }
    match ((bin_data_type) as i128) {
        0 | 16 | 33 => '__kf_sw_1: {
            {
            }
            { let __lp = ((&raw mut (*(bin)).single_bin_parse_num)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            {
            }
            if (!(((*(bin)).multi_bin_parse_num) != 0)) {
                ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((*(bin)).all_bin_parse_num) as isize))).valid_data_addr = (((60 as i32)) as u32);
            }
            aw_get_single_bin_header_1_0_0(bin);
            break '__kf_sw_1;
        },
        8192 => '__kf_sw_1: {
            {
            }
            { let __lp = ((&raw mut (*(bin)).multi_bin_parse_num)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            {
            }
            ret = aw_get_multi_bin_header_1_0_0(bin);
            if ((ret) < ((0 as i32))) {
                return ret;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 395
unsafe extern "C" fn aw_check_bin_header_version(mut bin: *mut aw_bin) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut header_version: u32 = (0 as u32);
    header_version = (((((((((((*(((*(bin)).p_addr).wrapping_offset(((7 as i32)) as isize)))) as u32)) << (((24 as i32)) as u32))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((6 as i32)) as isize)))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(((*(bin)).p_addr).wrapping_offset(((5 as i32)) as isize)))) as u32)) << (((8 as i32)) as u32))))) | ((((*(((*(bin)).p_addr).wrapping_offset(((4 as i32)) as isize)))) as u32)));
    {
    }
    match ((header_version) as i128) {
        16777216 => '__kf_sw_1: {
            ret = aw_parse_bin_header_1_0_0(bin);
            return ret;
        },
        _ => '__kf_sw_1: {
            {
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 418
unsafe extern "C" fn aw_parsing_bin_file(mut bin: *mut aw_bin) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    {
    }
    if (!(!(bin).is_null())) {
        {
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(bin)).p_addr = (((&raw mut ((*(bin)).info).data)) as *mut u8);
    (*(bin)).all_bin_parse_num = (0 as u32);
    (*(bin)).multi_bin_parse_num = (0 as u32);
    (*(bin)).single_bin_parse_num = (0 as u32);
    ret = aw_check_bin_header_version(bin);
    if ((ret) < ((0 as i32))) {
        {
        }
        return ret;
    }
    (*(bin)).p_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(bin)).all_bin_parse_num))) { break '__kf_loop_1; }
            ret = aw_check_sum(bin, i);
            if ((ret) < ((0 as i32))) {
                {
                }
                return ret;
            }
            ret = aw_check_data_version(bin, i);
            if ((ret) < ((0 as i32))) {
                {
                }
                return ret;
            }
            if ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((i) as isize))).bin_data_ver) == ((((1 as i32)) as u32))) {
                if ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((i) as isize))).bin_data_type) == ((0 as u32))) {
                    ret = aw_check_register_num_v1(bin, i);
                    if ((ret) < ((0 as i32))) {
                        {
                        }
                        return ret;
                    }
                } else {
                    if ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((i) as isize))).bin_data_type) == ((((16 as i32)) as u32))) {
                        ret = aw_check_dsp_reg_num_v1(bin, i);
                        if ((ret) < ((0 as i32))) {
                            {
                            }
                            return ret;
                        }
                    } else {
                        if ((((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((i) as isize))).bin_data_type) == ((((33 as i32)) as u32))) {
                            ret = aw_check_soc_app_num_v1(bin, i);
                            if ((ret) < ((0 as i32))) {
                                {
                                }
                                return ret;
                            }
                        } else {
                            ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((i) as isize))).valid_data_len = ((*((((&raw mut (*(bin)).header_info)) as *mut bin_header_info)).wrapping_offset((i) as isize))).bin_data_len;
                        }
                    }
                }
            }
        }
    }
    {
    }
    return (0 as i32);
}

// source line 493
unsafe extern "C" fn aw_dev_parse_crc8_check(mut data: *mut u8, mut data_size: u32) -> u8 {
    let mut crc_value: u8 = (0 as u8);
    let mut pdatabuf: u8 = (0 as u8);
    let mut i: i32 = 0 as i32;
    '__kf_loop_1: while ({ let __old = data_size; let __nv = (__old).wrapping_sub(1); data_size = __nv; __old }) != 0 {
        pdatabuf = (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old }));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                if (((((((crc_value) as i32)) ^ (((pdatabuf) as i32)))) & ((1 as i32)))) != 0 {
                    { let __old = crc_value; let __nv = (__old ^ ((((24 as i32)) as u8))); crc_value = __nv; __nv };
                    { let __old = crc_value; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); crc_value = __nv; __nv };
                    { let __old = crc_value; let __nv = (__old | ((((128 as i32)) as u8))); crc_value = __nv; __nv };
                } else {
                    { let __old = crc_value; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); crc_value = __nv; __nv };
                }
                { let __old = pdatabuf; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); pdatabuf = __nv; __nv };
            }
        }
    }
    return crc_value;
}

// source line 517
unsafe extern "C" fn aw_dev_parse_check_acf_by_hdr(mut aw_cfg: *mut aw_container) -> i32 {
    let mut cfg_hdr: *mut aw_cfg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_cfg_hdr);
    let mut cfg_dde: *mut aw_cfg_dde = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_cfg_dde);
    let mut end_data_offset: u32 = (0 as u32);
    let mut act_data: u32 = (0 as u32);
    let mut hdr_ddt_len: u32 = (0 as u32);
    let mut act_crc8: u8 = (0 as u8);
    let mut i: i32 = 0 as i32;
    cfg_hdr = (((((&raw mut (*(aw_cfg)).data)) as *mut u8)) as *mut aw_cfg_hdr);
    if (((*(cfg_hdr)).a_id) != ((((169212168 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: not acf type file\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    hdr_ddt_len = (((*(cfg_hdr)).a_hdr_offset).wrapping_add((*(cfg_hdr)).a_ddt_size));
    if ((hdr_ddt_len) > ((*(aw_cfg)).len)) {
        { {
}
_printk(((b"\x013[Awinic]%s: hdrlen with ddt_len [%d] overflow file size[%d]\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr\0".as_ptr()) as *const u8), (*(cfg_hdr)).a_hdr_offset, (*(aw_cfg)).len) };
        return ((22 as i32)).wrapping_neg();
    }
    cfg_dde = ((((((&raw mut (*(aw_cfg)).data)) as *mut u8)).wrapping_offset(((*(cfg_hdr)).a_hdr_offset) as isize)) as *mut aw_cfg_dde);
    { let __old = act_data; let __nv = __old.wrapping_add(hdr_ddt_len); act_data = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cfg_hdr)).a_ddt_num))) { break '__kf_loop_1; }
            { let __old = act_data; let __nv = __old.wrapping_add(((*(cfg_dde).wrapping_offset((i) as isize))).data_size); act_data = __nv; __nv };
        }
    }
    if ((act_data) != ((*(aw_cfg)).len)) {
        { {
}
_printk(((b"\x013[Awinic]%s: act_data[%d] not equal to file size[%d]!\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr\0".as_ptr()) as *const u8), act_data, (*(aw_cfg)).len) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cfg_hdr)).a_ddt_num))) { break '__kf_loop_2; }
            end_data_offset = ((((*(cfg_dde).wrapping_offset((i) as isize))).data_offset).wrapping_add(((*(cfg_dde).wrapping_offset((i) as isize))).data_size));
            if ((end_data_offset) > ((*(aw_cfg)).len)) {
                { {
}
_printk(((b"\x013[Awinic]%s: a_ddt_num[%d] end_data_offset[%d] overflow file size[%d]\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr\0".as_ptr()) as *const u8), i, end_data_offset, (*(aw_cfg)).len) };
                return ((22 as i32)).wrapping_neg();
            }
            act_crc8 = aw_dev_parse_crc8_check(((((&raw mut (*(aw_cfg)).data)) as *mut u8)).wrapping_offset((((*(cfg_dde).wrapping_offset((i) as isize))).data_offset) as isize), ((*(cfg_dde).wrapping_offset((i) as isize))).data_size);
            if ((((act_crc8) as u32)) != (((*(cfg_dde).wrapping_offset((i) as isize))).data_crc)) {
                { {
}
_printk(((b"\x013[Awinic]%s: a_ddt_num[%d] crc8 check failed, act_crc8:0x%x != data_crc 0x%x\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr\0".as_ptr()) as *const u8), i, ((act_crc8) as u32), ((*(cfg_dde).wrapping_offset((i) as isize))).data_crc) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    return (0 as i32);
}

// source line 587
unsafe extern "C" fn aw_dev_parse_check_acf_by_hdr_v_1_0_0_0(mut aw_cfg: *mut aw_container) -> i32 {
    let mut cfg_hdr: *mut aw_cfg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_cfg_hdr);
    let mut cfg_dde: *mut aw_cfg_dde_v_1_0_0_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_cfg_dde_v_1_0_0_0);
    let mut end_data_offset: u32 = (0 as u32);
    let mut act_data: u32 = (0 as u32);
    let mut hdr_ddt_len: u32 = (0 as u32);
    let mut act_crc8: u8 = (0 as u8);
    let mut i: i32 = 0 as i32;
    cfg_hdr = (((((&raw mut (*(aw_cfg)).data)) as *mut u8)) as *mut aw_cfg_hdr);
    if (((*(cfg_hdr)).a_id) != ((((169212168 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: not acf type file\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr_v_1_0_0_0\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    hdr_ddt_len = (((*(cfg_hdr)).a_hdr_offset).wrapping_add((*(cfg_hdr)).a_ddt_size));
    if ((hdr_ddt_len) > ((*(aw_cfg)).len)) {
        { {
}
_printk(((b"\x013[Awinic]%s: hdrlen with ddt_len [%d] overflow file size[%d]\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr_v_1_0_0_0\0".as_ptr()) as *const u8), (*(cfg_hdr)).a_hdr_offset, (*(aw_cfg)).len) };
        return ((22 as i32)).wrapping_neg();
    }
    cfg_dde = ((((((&raw mut (*(aw_cfg)).data)) as *mut u8)).wrapping_offset(((*(cfg_hdr)).a_hdr_offset) as isize)) as *mut aw_cfg_dde_v_1_0_0_0);
    { let __old = act_data; let __nv = __old.wrapping_add(hdr_ddt_len); act_data = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cfg_hdr)).a_ddt_num))) { break '__kf_loop_1; }
            { let __old = act_data; let __nv = __old.wrapping_add(((*(cfg_dde).wrapping_offset((i) as isize))).data_size); act_data = __nv; __nv };
        }
    }
    if ((act_data) != ((*(aw_cfg)).len)) {
        { {
}
_printk(((b"\x013[Awinic]%s: act_data[%d] not equal to file size[%d]!\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr_v_1_0_0_0\0".as_ptr()) as *const u8), act_data, (*(aw_cfg)).len) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cfg_hdr)).a_ddt_num))) { break '__kf_loop_2; }
            end_data_offset = ((((*(cfg_dde).wrapping_offset((i) as isize))).data_offset).wrapping_add(((*(cfg_dde).wrapping_offset((i) as isize))).data_size));
            if ((end_data_offset) > ((*(aw_cfg)).len)) {
                { {
}
_printk(((b"\x013[Awinic]%s: a_ddt_num[%d] end_data_offset[%d] overflow file size[%d]\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr_v_1_0_0_0\0".as_ptr()) as *const u8), i, end_data_offset, (*(aw_cfg)).len) };
                return ((22 as i32)).wrapping_neg();
            }
            act_crc8 = aw_dev_parse_crc8_check(((((&raw mut (*(aw_cfg)).data)) as *mut u8)).wrapping_offset((((*(cfg_dde).wrapping_offset((i) as isize))).data_offset) as isize), ((*(cfg_dde).wrapping_offset((i) as isize))).data_size);
            if ((((act_crc8) as u32)) != (((*(cfg_dde).wrapping_offset((i) as isize))).data_crc)) {
                { {
}
_printk(((b"\x013[Awinic]%s: a_ddt_num[%d] crc8 check failed, act_crc8:0x%x != data_crc 0x%x\n\0".as_ptr()) as *const u8), ((b"aw_dev_parse_check_acf_by_hdr_v_1_0_0_0\0".as_ptr()) as *const u8), i, ((act_crc8) as u32), ((*(cfg_dde).wrapping_offset((i) as isize))).data_crc) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    return (0 as i32);
}

// source line 657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_parse_check_acf(mut aw_cfg: *mut aw_container) -> i32 {
    let mut cfg_hdr: *mut aw_cfg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_cfg_hdr);
    if ((aw_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container))) {
        { {
}
_printk(((b"\x013[Awinic]%s: aw_prof is NULL\n\0".as_ptr()) as *const u8), ((b"aw882xx_dev_parse_check_acf\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    if (((((*(aw_cfg)).len) as u64)) < ((80u64))) {
        { {
}
_printk(((b"\x013[Awinic]%s: cfg hdr size[%d] overflow file size[%d]\n\0".as_ptr()) as *const u8), ((b"aw882xx_dev_parse_check_acf\0".as_ptr()) as *const u8), (*(aw_cfg)).len, (((80u64)) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cfg_hdr = (((((&raw mut (*(aw_cfg)).data)) as *mut u8)) as *mut aw_cfg_hdr);
    match (((*(cfg_hdr)).a_hdr_version) as i128) {
        1 => '__kf_sw_1: {
            return aw_dev_parse_check_acf_by_hdr(aw_cfg);
        },
        16777216 => '__kf_sw_1: {
            return aw_dev_parse_check_acf_by_hdr_v_1_0_0_0(aw_cfg);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic]%s: unsupported hdr_version [0x%x]\n\0".as_ptr()) as *const u8), ((b"aw882xx_dev_parse_check_acf\0".as_ptr()) as *const u8), (*(cfg_hdr)).a_hdr_version) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 687
unsafe extern "C" fn aw_dev_parse_raw_reg(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32, mut prof_desc: *mut aw_prof_desc) -> i32 {
    (0 as i32);
    if ({ let __a: u32 = data_len; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: bin data len get error!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_raw_reg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(prof_desc)).sec_desc)) as *mut aw_sec_data_desc)).wrapping_offset(((0 as i32)) as isize))).data = data;
    ((*((((&raw mut (*(prof_desc)).sec_desc)) as *mut aw_sec_data_desc)).wrapping_offset(((0 as i32)) as isize))).len = data_len;
    (*(prof_desc)).prof_st = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 706
unsafe extern "C" fn aw_dev_parse_raw_dsp(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32, mut prof_desc: *mut aw_prof_desc) -> i32 {
    (0 as i32);
    ((*((((&raw mut (*(prof_desc)).sec_desc)) as *mut aw_sec_data_desc)).wrapping_offset(((1 as i32)) as isize))).data = data;
    ((*((((&raw mut (*(prof_desc)).sec_desc)) as *mut aw_sec_data_desc)).wrapping_offset(((1 as i32)) as isize))).len = data_len;
    return (0 as i32);
}

// source line 718
unsafe extern "C" fn aw_dev_parse_reg_bin_with_hdr(mut aw_dev: *mut aw_device, mut data: *mut u8, mut data_len: u32, mut prof_desc: *mut aw_prof_desc) -> i32 {
    let mut aw_bin: *mut aw_bin = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_bin);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_parse_bin_failed: {
        aw_bin = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_bin);
        (0 as i32);
        aw_bin = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((data_len) as u64)).wrapping_add((7224u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((data_len) as u64)).wrapping_add((7224u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut aw_bin);
        if ((aw_bin) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_bin))) {
            return ((12 as i32)).wrapping_neg();
        }
        ((*(aw_bin)).info).len = data_len;
        memcpy((((((&raw mut ((*(aw_bin)).info).data)) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((data_len) as u64));
        ret = aw_parsing_bin_file(aw_bin);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: parse bin failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_reg_bin_with_hdr\0".as_ptr()) as *const u8)) };
            break '__lbl_parse_bin_failed;
        }
        if (((((*(aw_bin)).all_bin_parse_num) != ((((1 as i32)) as u32)))) || (((((*((((&raw mut (*(aw_bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((0 as i32)) as isize))).bin_data_type) != ((0 as u32))))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: bin num or type error\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_reg_bin_with_hdr\0".as_ptr()) as *const u8)) };
            break '__lbl_parse_bin_failed;
        }
        if ({ let __a: u32 = ((*((((&raw mut (*(aw_bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((0 as i32)) as isize))).valid_data_len; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: bin data len get error!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_reg_bin_with_hdr\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ((*((((&raw mut (*(prof_desc)).sec_desc)) as *mut aw_sec_data_desc)).wrapping_offset(((0 as i32)) as isize))).data = (data).wrapping_offset((((*((((&raw mut (*(aw_bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((0 as i32)) as isize))).valid_data_addr) as isize);
        ((*((((&raw mut (*(prof_desc)).sec_desc)) as *mut aw_sec_data_desc)).wrapping_offset(((0 as i32)) as isize))).len = ((*((((&raw mut (*(aw_bin)).header_info)) as *mut bin_header_info)).wrapping_offset(((0 as i32)) as isize))).valid_data_len;
        (*(prof_desc)).prof_st = (((1 as i32)) as u32);
        kfree(((aw_bin) as *const core::ffi::c_void));
        aw_bin = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_bin);
        return (0 as i32);
    } // label: parse_bin_failed
    kfree(((aw_bin) as *const core::ffi::c_void));
    aw_bin = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_bin);
    return ret;
    0 as i32
}

// source line 768
unsafe extern "C" fn aw_dev_parse_data_by_sec_type(mut aw_dev: *mut aw_device, mut cfg_hdr: *mut aw_cfg_hdr, mut prof_hdr: *mut aw_cfg_dde, mut scene_prof_desc: *mut aw_prof_desc) -> i32 {
    match (((*(prof_hdr)).data_type) as i128) {
        0 => '__kf_sw_1: {
            return aw_dev_parse_raw_reg(aw_dev, (((cfg_hdr) as *mut u8)).wrapping_offset(((*(prof_hdr)).data_offset) as isize), (*(prof_hdr)).data_size, scene_prof_desc);
        },
        4 => '__kf_sw_1: {
            return aw_dev_parse_reg_bin_with_hdr(aw_dev, (((cfg_hdr) as *mut u8)).wrapping_offset(((*(prof_hdr)).data_offset) as isize), (*(prof_hdr)).data_size, scene_prof_desc);
        },
        10 => '__kf_sw_1: {
            return aw882xx_monitor_parse_fw((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc), (((cfg_hdr) as *mut u8)).wrapping_offset(((*(prof_hdr)).data_offset) as isize), (*(prof_hdr)).data_size);
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 792
unsafe extern "C" fn aw_dev_parse_dev_type(mut aw_dev: *mut aw_device, mut prof_hdr: *mut aw_cfg_hdr, mut all_prof_info: *mut aw_all_prof_info) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut sec_num: i32 = (0 as i32);
    let mut cfg_dde: *mut aw_cfg_dde = (((((prof_hdr) as *mut u8)).wrapping_offset(((*(prof_hdr)).a_hdr_offset) as isize)) as *mut aw_cfg_dde);
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(prof_hdr)).a_ddt_num))) { break '__kf_loop_1; }
            if (((((((*((*((*(aw_dev)).i2c)).adapter)).nr) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_bus) as i32)))) && ((((((*((*(aw_dev)).i2c)).addr) as i32)) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_addr) as i32)))))) && (((((*(cfg_dde).wrapping_offset((i) as isize))).r#type) == ((0 as u32))))) {
                if ((((*(cfg_dde).wrapping_offset((i) as isize))).data_type) != ((((10 as i32)) as u32))) {
                    ret = aw_dev_parse_data_by_sec_type(aw_dev, prof_hdr, ((((cfg_dde).wrapping_offset((i) as isize))) as *mut aw_cfg_dde), (((((((&raw mut (*(all_prof_info)).prof_desc)) as *mut aw_prof_desc)).wrapping_offset((((*(cfg_dde).wrapping_offset((i) as isize))).dev_profile) as isize))) as *mut aw_prof_desc));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[Awinic][%s]%s: parse dev driver bin data failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_dev_type\0".as_ptr()) as *const u8)) };
                        return ret;
                    }
                    { let __old = sec_num; let __nv = (__old).wrapping_add(1); sec_num = __nv; __old };
                } else {
                    ret = aw_dev_parse_data_by_sec_type(aw_dev, prof_hdr, ((((cfg_dde).wrapping_offset((i) as isize))) as *mut aw_cfg_dde), (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[Awinic][%s]%s: parse monitor bin data failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_dev_type\0".as_ptr()) as *const u8)) };
                        return ret;
                    }
                    { let __old = sec_num; let __nv = (__old).wrapping_add(1); sec_num = __nv; __old };
                }
            }
        }
    }
    if ((sec_num) == ((0 as i32))) {
        (0 as i32);
        return (0 as i32);
    }
    return (1 as i32);
}

// source line 845
unsafe extern "C" fn aw_dev_parse_dev_default_type(mut aw_dev: *mut aw_device, mut prof_hdr: *mut aw_cfg_hdr, mut all_prof_info: *mut aw_all_prof_info) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut sec_num: i32 = (0 as i32);
    let mut cfg_dde: *mut aw_cfg_dde = (((((prof_hdr) as *mut u8)).wrapping_offset(((*(prof_hdr)).a_hdr_offset) as isize)) as *mut aw_cfg_dde);
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(prof_hdr)).a_ddt_num))) { break '__kf_loop_1; }
            if (((((*(aw_dev)).channel) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_index) as u32)))) && (((((*(cfg_dde).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32))))) {
                if ((((*(cfg_dde).wrapping_offset((i) as isize))).data_type) != ((((10 as i32)) as u32))) {
                    ret = aw_dev_parse_data_by_sec_type(aw_dev, prof_hdr, ((((cfg_dde).wrapping_offset((i) as isize))) as *mut aw_cfg_dde), (((((((&raw mut (*(all_prof_info)).prof_desc)) as *mut aw_prof_desc)).wrapping_offset((((*(cfg_dde).wrapping_offset((i) as isize))).dev_profile) as isize))) as *mut aw_prof_desc));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[Awinic][%s]%s: parse dev driver bin data failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_dev_default_type\0".as_ptr()) as *const u8)) };
                        return ret;
                    }
                } else {
                    ret = aw_dev_parse_data_by_sec_type(aw_dev, prof_hdr, ((((cfg_dde).wrapping_offset((i) as isize))) as *mut aw_cfg_dde), (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[Awinic][%s]%s: parse monitor bin data failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_dev_default_type\0".as_ptr()) as *const u8)) };
                        return ret;
                    }
                }
                { let __old = sec_num; let __nv = (__old).wrapping_add(1); sec_num = __nv; __old };
            }
        }
    }
    if ((sec_num) == ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get dev default type failed, get num[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_dev_default_type\0".as_ptr()) as *const u8), sec_num) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 895
unsafe extern "C" fn aw_dev_parse_skt_type(mut aw_dev: *mut aw_device, mut prof_hdr: *mut aw_cfg_hdr, mut all_prof_info: *mut aw_all_prof_info) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut sec_num: i32 = (0 as i32);
    let mut cfg_dde: *mut aw_cfg_dde = (((((prof_hdr) as *mut u8)).wrapping_offset(((*(prof_hdr)).a_hdr_offset) as isize)) as *mut aw_cfg_dde);
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(prof_hdr)).a_ddt_num))) { break '__kf_loop_1; }
            if (((((*(aw_dev)).channel) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_index) as u32)))) && (((((*(cfg_dde).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32))))) {
                if ((((*(cfg_dde).wrapping_offset((i) as isize))).data_type) == ((((1 as i32)) as u32))) {
                    ret = aw_dev_parse_raw_dsp(aw_dev, (((prof_hdr) as *mut u8)).wrapping_offset((((*(cfg_dde).wrapping_offset((i) as isize))).data_offset) as isize), ((*(cfg_dde).wrapping_offset((i) as isize))).data_size, (((((((&raw mut (*(all_prof_info)).prof_desc)) as *mut aw_prof_desc)).wrapping_offset((((*(cfg_dde).wrapping_offset((i) as isize))).dev_profile) as isize))) as *mut aw_prof_desc));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[Awinic][%s]%s: parse dsp bin data failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_skt_type\0".as_ptr()) as *const u8)) };
                        return ret;
                    }
                    { let __old = sec_num; let __nv = (__old).wrapping_add(1); sec_num = __nv; __old };
                }
            }
        }
    }
    (0 as i32);
    return (0 as i32);
}

// source line 933
unsafe extern "C" fn aw_dev_parse_get_vaild_prof(mut aw_dev: *mut aw_device, mut all_prof_info: aw_all_prof_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut num: i32 = (0 as i32);
    let mut prof_desc: *mut aw_prof_desc = (((&raw mut (all_prof_info).prof_desc)) as *mut aw_prof_desc);
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((11 as i32)))) { break '__kf_loop_1; }
            if ((((*(prof_desc).wrapping_offset((i) as isize))).prof_st) == ((((1 as i32)) as u32))) {
                { let __lp = ((&raw mut ((*(aw_dev)).prof_info).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    (0 as i32);
    if (!((((*(aw_dev)).prof_info).count) != 0)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: no profile data\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_get_vaild_prof\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    (*(prof_info)).prof_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((*(prof_info)).count) as u64)).wrapping_mul((48u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((*(prof_info)).count) as u64)).wrapping_mul((48u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut aw_prof_desc);
    if (((*(prof_info)).prof_desc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc))) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((11 as i32)))) { break '__kf_loop_2; }
            if ((((*(prof_desc).wrapping_offset((i) as isize))).prof_st) == ((((1 as i32)) as u32))) {
                if ((((num) as u32)) >= ((*(prof_info)).count)) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get scene num[%d] overflow count[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_get_vaild_prof\0".as_ptr()) as *const u8), num, (*(prof_info)).count) };
                    return ((12 as i32)).wrapping_neg();
                }
                (*((*(prof_info)).prof_desc).wrapping_offset((num) as isize)) = (*(prof_desc).wrapping_offset((i) as isize));
                ((*((*(prof_info)).prof_desc).wrapping_offset((num) as isize))).id = ((i) as u32);
                { let __old = num; let __nv = (__old).wrapping_add(1); num = __nv; __old };
            }
        }
    }
    return (0 as i32);
}

// source line 977
unsafe extern "C" fn aw_dev_parse_acf_by_hdr(mut aw_dev: *mut aw_device, mut prof_hdr: *mut aw_cfg_hdr) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut all_prof_info: aw_all_prof_info = core::mem::zeroed::<aw_all_prof_info>();
    memset((((((&raw mut (all_prof_info))) as *mut aw_all_prof_info)) as *mut core::ffi::c_void), (0 as i32), (528u64));
    ret = aw_dev_parse_dev_type(aw_dev, prof_hdr, (((&raw mut (all_prof_info))) as *mut aw_all_prof_info));
    if ((ret) < ((0 as i32))) {
        return ret;
    } else {
        if ((ret) == ((0 as i32))) {
            (0 as i32);
            ret = aw_dev_parse_dev_default_type(aw_dev, prof_hdr, (((&raw mut (all_prof_info))) as *mut aw_all_prof_info));
            if ((ret) < ((0 as i32))) {
                return ret;
            }
        }
    }
    ret = aw_dev_parse_skt_type(aw_dev, prof_hdr, (((&raw mut (all_prof_info))) as *mut aw_all_prof_info));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = aw_dev_parse_get_vaild_prof(aw_dev, all_prof_info);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ((*(aw_dev)).prof_info).prof_name_list = (((&raw mut (profile_name))) as *mut *mut u8);
    return (0 as i32);
}

// source line 1011
unsafe extern "C" fn aw_dev_parse_get_scene_count_v1_0_0_0(mut aw_dev: *mut aw_device, mut aw_cfg: *mut aw_container, mut count: *mut u32, mut is_default: *mut i32) -> i32 {
    let mut cfg_hdr: *mut aw_cfg_hdr = (((((&raw mut (*(aw_cfg)).data)) as *mut u8)) as *mut aw_cfg_hdr);
    let mut cfg_dde: *mut aw_cfg_dde_v_1_0_0_0 = ((((((&raw mut (*(aw_cfg)).data)) as *mut u8)).wrapping_offset(((*(cfg_hdr)).a_hdr_offset) as isize)) as *mut aw_cfg_dde_v_1_0_0_0);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(cfg_hdr)).a_ddt_num))) { break '__kf_loop_1; }
            if ((((((((((((*(cfg_dde).wrapping_offset((i) as isize))).data_type) == ((0 as u32)))) || (((((*(cfg_dde).wrapping_offset((i) as isize))).data_type) == ((((4 as i32)) as u32)))))) && (((((*(cfg_dde).wrapping_offset((i) as isize))).r#type) == ((0 as u32)))))) && ((((((*((*((*(aw_dev)).i2c)).adapter)).nr) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_bus) as i32)))) && ((((((*((*(aw_dev)).i2c)).addr) as i32)) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_addr) as i32)))))))) && ((((*(aw_dev)).chip_id) == (((*(cfg_dde).wrapping_offset((i) as isize))).chip_id)))) {
                { let __lp = (count) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(is_default)) = (0 as i32);
            }
        }
    }
    if (((*(count))) == ((0 as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((((i) as u32)) < ((*(cfg_hdr)).a_ddt_num))) { break '__kf_loop_2; }
                if ((((((((((((*(cfg_dde).wrapping_offset((i) as isize))).data_type) == ((0 as u32)))) || (((((*(cfg_dde).wrapping_offset((i) as isize))).data_type) == ((((4 as i32)) as u32)))))) && (((((*(cfg_dde).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32)))))) && ((((*(aw_dev)).channel) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_index) as u32)))))) && ((((*(aw_dev)).chip_id) == (((*(cfg_dde).wrapping_offset((i) as isize))).chip_id)))) {
                    { let __lp = (count) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    (*(is_default)) = (1 as i32);
                }
            }
        }
    }
    if (((*(count))) == ((0 as u32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: can't find scene\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_get_scene_count_v1_0_0_0\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    return (0 as i32);
}

// source line 1057
unsafe extern "C" fn aw_dev_parse_create_prof_name_list_v_1_0_0_0(mut aw_dev: *mut aw_device) -> i32 {
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    let mut prof_desc: *mut aw_prof_desc = (*(prof_info)).prof_desc;
    let mut i: i32 = 0 as i32;
    if ((prof_desc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: prof_desc is NULL\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_create_prof_name_list_v_1_0_0_0\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(prof_info)).prof_name_list = ((devm_kzalloc((*(aw_dev)).dev, (((((*(prof_info)).count).wrapping_mul((((32 as i32)) as u32)))) as u64), (3264 as u32))) as *mut *mut u8);
    if (((*(prof_info)).prof_name_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: prof_name_list devm_kzalloc failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_create_prof_name_list_v_1_0_0_0\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(prof_info)).count))) { break '__kf_loop_1; }
            ((*(prof_desc).wrapping_offset((i) as isize))).id = ((i) as u32);
            (*((*(prof_info)).prof_name_list).wrapping_offset((i) as isize)) = ((*(prof_desc).wrapping_offset((i) as isize))).prf_str;
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 1085
unsafe extern "C" fn aw_dev_parse_drv_type_v_1_0_0_0(mut aw_dev: *mut aw_device, mut prof_hdr: *mut aw_cfg_hdr, mut cfg_dde: *mut aw_cfg_dde_v_1_0_0_0, mut cur_scene_id: *mut i32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    match (((*(cfg_dde)).data_type) as i128) {
        0 => '__kf_sw_1: {
            ret = aw_dev_parse_raw_reg(aw_dev, (((prof_hdr) as *mut u8)).wrapping_offset(((*(cfg_dde)).data_offset) as isize), (*(cfg_dde)).data_size, (((((*(prof_info)).prof_desc).wrapping_offset(((*(cur_scene_id))) as isize))) as *mut aw_prof_desc));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: parse reg bin failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_drv_type_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                return ret;
            }
            ((*((*(prof_info)).prof_desc).wrapping_offset(((*(cur_scene_id))) as isize))).prf_str = (((&raw mut (*(cfg_dde)).dev_profile_str)) as *mut u8);
            ((*((*(prof_info)).prof_desc).wrapping_offset(((*(cur_scene_id))) as isize))).id = (((*(cfg_dde)).dev_profile) as u32);
            { let __lp = (cur_scene_id) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = aw_dev_parse_reg_bin_with_hdr(aw_dev, (((prof_hdr) as *mut u8)).wrapping_offset(((*(cfg_dde)).data_offset) as isize), (*(cfg_dde)).data_size, (((((*(prof_info)).prof_desc).wrapping_offset(((*(cur_scene_id))) as isize))) as *mut aw_prof_desc));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: parse reg bin with hdr failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_drv_type_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                return ret;
            }
            ((*((*(prof_info)).prof_desc).wrapping_offset(((*(cur_scene_id))) as isize))).prf_str = (((&raw mut (*(cfg_dde)).dev_profile_str)) as *mut u8);
            ((*((*(prof_info)).prof_desc).wrapping_offset(((*(cur_scene_id))) as isize))).id = (((*(cfg_dde)).dev_profile) as u32);
            { let __lp = (cur_scene_id) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            ret = aw882xx_monitor_parse_fw((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc), (((prof_hdr) as *mut u8)).wrapping_offset(((*(cfg_dde)).data_offset) as isize), (*(cfg_dde)).data_size);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: parse monitor bin failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_drv_type_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                return ret;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport bin type!\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_drv_type_v_1_0_0_0\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 1141
unsafe extern "C" fn aw_dev_parse_scene_v_1_0_0_0(mut aw_dev: *mut aw_device, mut prof_hdr: *mut aw_cfg_hdr, mut is_default: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut cur_scene_id: i32 = (0 as i32);
    let mut valid_ddt_count: u32 = (0 as u32);
    let mut valid_ddt_table: [u32; 32] = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut cfg_dde: *mut aw_cfg_dde_v_1_0_0_0 = (((((prof_hdr) as *mut u8)).wrapping_offset(((*(prof_hdr)).a_hdr_offset) as isize)) as *mut aw_cfg_dde_v_1_0_0_0);
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(prof_hdr)).a_ddt_num))) { break '__kf_loop_1; }
            if (((((((((is_default) != 0) && (((((*(cfg_dde).wrapping_offset((i) as isize))).r#type) == ((((2 as i32)) as u32)))))) && ((((*(aw_dev)).channel) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_index) as u32)))))) && ((((*(aw_dev)).chip_id) == (((*(cfg_dde).wrapping_offset((i) as isize))).chip_id))))) || ((((((((((!((is_default) != 0))) && (((((*(cfg_dde).wrapping_offset((i) as isize))).r#type) == ((0 as u32)))))) && ((((*((*((*(aw_dev)).i2c)).adapter)).nr) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_bus) as i32)))))) && ((((((*((*(aw_dev)).i2c)).addr) as i32)) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_addr) as i32)))))) && ((((*(aw_dev)).chip_id) == (((*(cfg_dde).wrapping_offset((i) as isize))).chip_id)))))) {
                let mut j: i32 = (0 as i32);
                let mut k: i32 = (0 as i32);
                if (!((valid_ddt_count) != 0)) {
                    (*((((&raw mut (valid_ddt_table))) as *mut u32)).wrapping_offset(({ let __old = valid_ddt_count; let __nv = (__old).wrapping_add(1); valid_ddt_count = __nv; __old }) as isize)) = ((i) as u32);
                    continue '__kf_loop_1;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (valid_ddt_count))) { break '__kf_loop_2; }
                        if ((((((*(cfg_dde).wrapping_offset((i) as isize))).dev_profile) as i32)) > (((((*(cfg_dde).wrapping_offset(((*((((&raw mut (valid_ddt_table))) as *mut u32)).wrapping_offset((j) as isize))) as isize))).dev_profile) as i32))) {
                            continue '__kf_loop_2;
                        }
                        { let __old = valid_ddt_count; let __nv = (__old).wrapping_add(1); valid_ddt_count = __nv; __old };
                        {
                            k = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                                if !(((((k) as u32)) < (((((valid_ddt_count).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(((j) as u32)))))) { break '__kf_loop_3; }
                                (*((((&raw mut (valid_ddt_table))) as *mut u32)).wrapping_offset((((((valid_ddt_count).wrapping_sub(((k) as u32)))).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (*((((&raw mut (valid_ddt_table))) as *mut u32)).wrapping_offset((((((valid_ddt_count).wrapping_sub(((k) as u32)))).wrapping_sub((((2 as i32)) as u32)))) as isize));
                            }
                        }
                        (*((((&raw mut (valid_ddt_table))) as *mut u32)).wrapping_offset((j) as isize)) = ((i) as u32);
                        break '__kf_loop_2;
                    }
                }
                if ((((j) as u32)) == (valid_ddt_count)) {
                    (*((((&raw mut (valid_ddt_table))) as *mut u32)).wrapping_offset(({ let __old = valid_ddt_count; let __nv = (__old).wrapping_add(1); valid_ddt_count = __nv; __old }) as isize)) = ((i) as u32);
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (valid_ddt_count))) { break '__kf_loop_4; }
            ret = aw_dev_parse_drv_type_v_1_0_0_0(aw_dev, prof_hdr, ((((cfg_dde).wrapping_offset(((*((((&raw mut (valid_ddt_table))) as *mut u32)).wrapping_offset((i) as isize))) as isize))) as *mut aw_cfg_dde_v_1_0_0_0), (((&raw mut (cur_scene_id))) as *mut i32));
            if ((ret) < ((0 as i32))) {
                return ret;
            }
        }
    }
    if ((cur_scene_id) == ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: no valid device scenario resolved\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_scene_v_1_0_0_0\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1208
unsafe extern "C" fn aw_dev_parse_get_scene_id_v_1_0_0_0(mut aw_dev: *mut aw_device, mut scene_str: *mut u8, mut scene_id: *mut i32) -> i32 {
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    let mut i: i32 = 0 as i32;
    if ((scene_str) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: scene_str is NULL\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_get_scene_id_v_1_0_0_0\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(prof_info)).count))) { break '__kf_loop_1; }
            if ((((*((*(prof_info)).prof_desc).wrapping_offset((i) as isize))).prf_str) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: porfile name is NULL\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_get_scene_id_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            if (!((strcmp(((((*((*(prof_info)).prof_desc).wrapping_offset((i) as isize))).prf_str) as *const u8), ((scene_str) as *const u8))) != 0)) {
                (*(scene_id)) = i;
                return (0 as i32);
            }
        }
    }
    { {
}
_printk(((b"\x013[Awinic][%s]%s: not found scene:%s\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_get_scene_id_v_1_0_0_0\0".as_ptr()) as *const u8), scene_str) };
    return ((22 as i32)).wrapping_neg();
}

// source line 1236
unsafe extern "C" fn aw_dev_parse_skt_type_v_1_0_0_0(mut aw_dev: *mut aw_device, mut prof_hdr: *mut aw_cfg_hdr) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut scene_id: i32 = (0 as i32);
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    let mut cfg_dde: *mut aw_cfg_dde_v_1_0_0_0 = (((((prof_hdr) as *mut u8)).wrapping_offset(((*(prof_hdr)).a_hdr_offset) as isize)) as *mut aw_cfg_dde_v_1_0_0_0);
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(prof_hdr)).a_ddt_num))) { break '__kf_loop_1; }
            if ((((((((((*(cfg_dde).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32)))) && (((((*(cfg_dde).wrapping_offset((i) as isize))).data_type) == ((((1 as i32)) as u32)))))) && ((((*(aw_dev)).channel) == (((((*(cfg_dde).wrapping_offset((i) as isize))).dev_index) as u32)))))) && ((((*(aw_dev)).chip_id) == (((*(cfg_dde).wrapping_offset((i) as isize))).chip_id)))) {
                ret = aw_dev_parse_get_scene_id_v_1_0_0_0(aw_dev, (((&raw mut ((*(cfg_dde).wrapping_offset((i) as isize))).dev_profile_str)) as *mut u8), (((&raw mut (scene_id))) as *mut i32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: get scene id failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_skt_type_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                    return ret;
                }
                ret = aw_dev_parse_raw_dsp(aw_dev, (((prof_hdr) as *mut u8)).wrapping_offset((((*(cfg_dde).wrapping_offset((i) as isize))).data_offset) as isize), ((*(cfg_dde).wrapping_offset((i) as isize))).data_size, (((((*(prof_info)).prof_desc).wrapping_offset((scene_id) as isize))) as *mut aw_prof_desc));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: parse dsp bin data failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_skt_type_v_1_0_0_0\0".as_ptr()) as *const u8)) };
                    return ret;
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1277
unsafe extern "C" fn aw_dev_parse_by_hdr_v_1_0_0_0(mut aw_dev: *mut aw_device, mut cfg_hdr: *mut aw_cfg_hdr, mut is_default: i32) -> i32 {
    let mut ret: i32 = aw_dev_parse_scene_v_1_0_0_0(aw_dev, cfg_hdr, is_default);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = aw_dev_parse_skt_type_v_1_0_0_0(aw_dev, cfg_hdr);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    return (0 as i32);
}

// source line 1294
unsafe extern "C" fn aw_dev_parse_acf_by_hdr_v_1_0_0_0(mut aw_dev: *mut aw_device, mut aw_cfg: *mut aw_container) -> i32 {
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    let mut cfg_hdr: *mut aw_cfg_hdr = (((((&raw mut (*(aw_cfg)).data)) as *mut u8)) as *mut aw_cfg_hdr);
    let mut ret: i32 = 0 as i32;
    let mut is_default: i32 = (0 as i32);
    ret = aw_dev_parse_get_scene_count_v1_0_0_0(aw_dev, aw_cfg, (((&raw mut (*(prof_info)).count)) as *mut u32), (((&raw mut (is_default))) as *mut i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get scene count failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_acf_by_hdr_v_1_0_0_0\0".as_ptr()) as *const u8)) };
        return ret;
    }
    (*(prof_info)).prof_desc = ((devm_kzalloc((*(aw_dev)).dev, (((((*(prof_info)).count) as u64)).wrapping_mul((48u64))), (3264 as u32))) as *mut aw_prof_desc);
    if (((*(prof_info)).prof_desc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: prof_desc devm_kzalloc failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_acf_by_hdr_v_1_0_0_0\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    ret = aw_dev_parse_by_hdr_v_1_0_0_0(aw_dev, cfg_hdr, is_default);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s:  failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_acf_by_hdr_v_1_0_0_0\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = aw_dev_parse_create_prof_name_list_v_1_0_0_0(aw_dev);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: create prof name list failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw_dev_parse_acf_by_hdr_v_1_0_0_0\0".as_ptr()) as *const u8)) };
        return ret;
    }
    return (0 as i32);
}

// source line 1332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_parse_acf(mut aw_dev: *mut aw_device, mut aw_cfg: *mut aw_container) -> i32 {
    let mut cfg_hdr: *mut aw_cfg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_cfg_hdr);
    let mut ret: i32 = 0 as i32;
    (0 as i32);
    cfg_hdr = (((((&raw mut (*(aw_cfg)).data)) as *mut u8)) as *mut aw_cfg_hdr);
    match (((*(cfg_hdr)).a_hdr_version) as i128) {
        1 => '__kf_sw_1: {
            ret = aw_dev_parse_acf_by_hdr(aw_dev, cfg_hdr);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: hdr_cersion[0x%x] parse failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_parse_acf\0".as_ptr()) as *const u8), (*(cfg_hdr)).a_hdr_version) };
                return ret;
            }
            break '__kf_sw_1;
        },
        16777216 => '__kf_sw_1: {
            ret = aw_dev_parse_acf_by_hdr_v_1_0_0_0(aw_dev, aw_cfg);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: hdr_cersion[0x%x] parse failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_parse_acf\0".as_ptr()) as *const u8), (*(cfg_hdr)).a_hdr_version) };
                return ret;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[Awinic]%s: unsupported hdr_version [0x%x]\n\0".as_ptr()) as *const u8), ((b"aw882xx_dev_parse_acf\0".as_ptr()) as *const u8), (*(cfg_hdr)).a_hdr_version) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    (0 as i32);
    return (0 as i32);
}

// source line 1369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_prof_name(mut aw_dev: *mut aw_device, mut index: i32) -> *mut u8 {
    let mut prof_desc: *mut aw_prof_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc);
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    if ((index) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: index[%d] error\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_get_prof_name\0".as_ptr()) as *const u8), index) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if ((((index) as u32)) >= ((*(prof_info)).count)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: index[%d] overflow count[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_get_prof_name\0".as_ptr()) as *const u8), index, ((*(aw_dev)).prof_info).count) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    prof_desc = (((((*(prof_info)).prof_desc).wrapping_offset((index) as isize))) as *mut aw_prof_desc);
    return (*((*(prof_info)).prof_name_list).wrapping_offset(((*(prof_desc)).id) as isize));
}

// source line 1390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw88xx_dev_get_profile_name(mut aw_dev: *mut aw_device, mut name: *mut u8, mut index: i32) -> i32 {
    let mut dev_profile_id: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    if ((index) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: index[%d] error\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw88xx_dev_get_profile_name\0".as_ptr()) as *const u8), index) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((index) as u32)) > ((*(prof_info)).count)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: index[%d] overflow dev prof num[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw88xx_dev_get_profile_name\0".as_ptr()) as *const u8), index, (*(prof_info)).count) };
        return ((22 as i32)).wrapping_neg();
    }
    dev_profile_id = ((((*((*(prof_info)).prof_desc).wrapping_offset((index) as isize))).id) as i32);
    ret = ((sized_strscpy(name, (((*((*(prof_info)).prof_name_list).wrapping_offset((dev_profile_id) as isize))) as *const u8), ((strlen((((*((*(prof_info)).prof_name_list).wrapping_offset((dev_profile_id) as isize))) as *const u8))).wrapping_add((((1 as i32)) as u64))))) as i32);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    return (0 as i32);
}

// source line 1417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_prof_data(mut aw_dev: *mut aw_device, mut index: i32, mut data_type: i32) -> *mut aw_sec_data_desc {
    let mut sec_data: *mut aw_sec_data_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_sec_data_desc);
    let mut prof_desc: *mut aw_prof_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_prof_desc);
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    if ((((index) as u32)) >= ((*(prof_info)).count)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: index[%d] overflow count[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_get_prof_data\0".as_ptr()) as *const u8), index, (*(prof_info)).count) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_sec_data_desc);
    }
    prof_desc = ((((((*(aw_dev)).prof_info).prof_desc).wrapping_offset((index) as isize))) as *mut aw_prof_desc);
    if ((data_type) >= ((2 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: unsupport data type id [%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_dev_get_prof_data\0".as_ptr()) as *const u8), data_type) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_sec_data_desc);
    }
    sec_data = (((((((&raw mut (*(prof_desc)).sec_desc)) as *mut aw_sec_data_desc)).wrapping_offset((data_type) as isize))) as *mut aw_sec_data_desc);
    (0 as i32);
    return sec_data;
}

// source line 1446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_set_profile_index(mut aw_dev: *mut aw_device, mut index: i32) -> i32 {
    let mut prof_info: *mut aw_prof_info = (((&raw mut (*(aw_dev)).prof_info)) as *mut aw_prof_info);
    if ((((((index) as u32)) >= ((*(prof_info)).count))) || (((index) < ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(aw_dev)).set_prof = ((index) as u8);
    (0 as i32);
    return (0 as i32);
}

// source line 1460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_profile_count(mut aw_dev: *mut aw_device) -> i32 {
    if ((aw_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device))) {
        { {
}
_printk(((b"\x013[Awinic]%s: aw_dev is NULL\n\0".as_ptr()) as *const u8), ((b"aw882xx_dev_get_profile_count\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    return ((((*(aw_dev)).prof_info).count) as i32);
}

// source line 1470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_check_profile_index(mut aw_dev: *mut aw_device, mut index: i32) -> i32 {
    if ((((((index) as u32)) >= (((*(aw_dev)).prof_info).count))) || (((index) < ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 1478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_dev_get_profile_index(mut aw_dev: *mut aw_device) -> i32 {
    return (((*(aw_dev)).set_prof) as i32);
}

