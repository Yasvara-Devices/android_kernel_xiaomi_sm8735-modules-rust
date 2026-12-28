// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_platform_ext
// Source: qcom/opensource/video-driver/driver/platform/common/src/msm_vidc_platform_ext.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 17
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_ir_period(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut all_intra: i64 = 0 as i64;
    let mut roi_enable: i64 = 0 as i64;
    let mut pix_fmts: i64 = 0 as i64;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    '__lbl_exit: {
        all_intra = (0 as i64);
        roi_enable = (0 as i64);
        pix_fmts = (0 as i64);
        inst = ((instance) as *mut msm_vidc_inst);
        adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((45 as i32)) as isize))).value })) as i32);
        if (((msm_vidc_get_parent_value(inst, (((45 as i32)) as u32), (((64 as i32)) as u32), (((&raw mut (all_intra))) as *mut i64), ((b"msm_vidc_adjust_ir_period\0".as_ptr()) as *const u8))) != 0) || ((msm_vidc_get_parent_value(inst, (((45 as i32)) as u32), (((23 as i32)) as u32), (((&raw mut (roi_enable))) as *mut i64), ((b"msm_vidc_adjust_ir_period\0".as_ptr()) as *const u8))) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        if (all_intra) != 0 {
            adjusted_value = (0 as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: intra refresh unsupported, all intra: %lld\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_ir_period\0".as_ptr()) as *const u8), all_intra) };
                }
            }
            break '__lbl_exit;
        }
        if (roi_enable) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: intra refresh unsupported with roi metadata\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_ir_period\0".as_ptr()) as *const u8)) };
                }
            }
            adjusted_value = (0 as i32);
            break '__lbl_exit;
        }
        if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
            if (msm_vidc_get_parent_value(inst, (((45 as i32)) as u32), (((76 as i32)) as u32), (((&raw mut (pix_fmts))) as *mut i64), ((b"msm_vidc_adjust_ir_period\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            if is_10bit_colorformat(((pix_fmts) as u32)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: intra refresh is supported only for 8 bit\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_adjust_ir_period\0".as_ptr()) as *const u8)) };
                    }
                }
                adjusted_value = (0 as i32);
                break '__lbl_exit;
            }
        }
        if (((((((is_parent_available(inst, (((45 as i32)) as u32), (((110 as i32)) as u32), ((b"msm_vidc_adjust_ir_period\0".as_ptr()) as *const u8))) as i32)) != 0) && ((((*(inst)).hfi_rc_type) != ((((1 as i32)) as u32)))))) && ((((*(inst)).hfi_rc_type) != ((((4 as i32)) as u32))))) {
            adjusted_value = (0 as i32);
        }
    } // label: exit
    msm_vidc_update_cap_value(inst, (((45 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_ir_period\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_dec_frame_rate(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut adjusted_value: u32 = (0 as u32);
    if is_encode_session(inst) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: adjust framerate invalid for enc\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_adjust_dec_frame_rate\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value })) as u32);
    msm_vidc_update_cap_value(inst, (((84 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_dec_frame_rate\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_dec_operating_rate(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut adjusted_value: u32 = (0 as u32);
    if is_encode_session(inst) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: adjust operating rate invalid for enc\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_adjust_dec_operating_rate\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((85 as i32)) as isize))).value })) as u32);
    msm_vidc_update_cap_value(inst, (((85 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_dec_operating_rate\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_delivery_mode(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut slice_mode: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    if is_decode_session(inst) {
        return (0 as i32);
    }
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((51 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((51 as i32)) as u32), (((69 as i32)) as u32), (((&raw mut (slice_mode))) as *mut i64), ((b"msm_vidc_adjust_delivery_mode\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((slice_mode) != ((((1 as i32)) as i64))) {
        adjusted_value = (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((51 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_delivery_mode\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_ir_period(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut ir_type: u32 = (0 as u32);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((120 as i32)) as isize))).value) == ((0 as i64))) {
        if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dynamic random intra refresh not allowed\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_ir_period\0".as_ptr()) as *const u8)) };
                }
            }
            return (0 as i32);
        }
        ir_type = (((50331953 as i32)) as u32);
    } else {
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((120 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
            ir_type = (((50332030 as i32)) as u32);
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid ir_type %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_ir_period\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((120 as i32)) as isize))).value) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = venus_hfi_set_ir_period(inst, ir_type, cap_id);
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to set ir period %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_ir_period\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((45 as i32)) as isize))).value) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_signal_color_info(mut instance: *mut core::ffi::c_void, mut cap_id: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    let mut color_info: u32 = 0 as u32;
    let mut matrix_coeff: u32 = 0 as u32;
    let mut transfer_char: u32 = 0 as u32;
    let mut primaries: u32 = 0 as u32;
    let mut range: u32 = 0 as u32;
    let mut full_range: u32 = (0 as u32);
    let mut colour_description_present_flag: u32 = (0 as u32);
    let mut video_signal_type_present_flag: u32 = (0 as u32);
    let mut hfi_value: u32 = (0 as u32);
    let mut input_fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut pix_fmt: u32 = 0 as u32;
    let mut video_format: u32 = (((5 as i32)) as u32);
    if (!((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((16 as i32)) as u32)))) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: colorspace not configured via control\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_signal_color_info\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    color_info = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).value) as u32);
    matrix_coeff = ((color_info) & ((((255 as i32)) as u32)));
    transfer_char = ((((color_info) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    primaries = ((((color_info) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32));
    range = ((((color_info) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
    input_fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    pix_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(input_fmt)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_set_signal_color_info\0".as_ptr()) as *const u8));
    if ((((((primaries) != ((0 as u32)))) || (((matrix_coeff) != ((0 as u32)))))) || (((transfer_char) != ((0 as u32))))) {
        colour_description_present_flag = (((1 as i32)) as u32);
        video_signal_type_present_flag = (((1 as i32)) as u32);
        primaries = v4l2_color_primaries_to_driver(inst, primaries, ((b"msm_vidc_set_signal_color_info\0".as_ptr()) as *const u8));
        matrix_coeff = v4l2_matrix_coeff_to_driver(inst, matrix_coeff, ((b"msm_vidc_set_signal_color_info\0".as_ptr()) as *const u8));
        transfer_char = v4l2_transfer_char_to_driver(inst, transfer_char, ((b"msm_vidc_set_signal_color_info\0".as_ptr()) as *const u8));
    } else {
        if is_rgba_colorformat(pix_fmt) {
            colour_description_present_flag = (((1 as i32)) as u32);
            video_signal_type_present_flag = (((1 as i32)) as u32);
            primaries = (((1 as i32)) as u32);
            matrix_coeff = (((1 as i32)) as u32);
            transfer_char = (((1 as i32)) as u32);
            full_range = (0 as u32);
        }
    }
    if ((range) != ((0 as u32))) {
        video_signal_type_present_flag = (((1 as i32)) as u32);
        full_range = (((if ((range) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    }
    hfi_value = ((((((((((((((matrix_coeff) & ((((255 as i32)) as u32)))) | (((((transfer_char) << (((8 as i32)) as u32))) & ((((65280 as i32)) as u32)))))) | (((((primaries) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32)))))) | (((((colour_description_present_flag) << (((24 as i32)) as u32))) & ((((16777216 as i32)) as u32)))))) | (((((full_range) << (((25 as i32)) as u32))) & ((((33554432 as i32)) as u32)))))) | (((((video_format) << (((26 as i32)) as u32))) & ((((469762048 as i32)) as u32)))))) | (((((video_signal_type_present_flag) << (((29 as i32)) as u32))) & ((((536870912 as i32)) as u32)))));
    rc = msm_vidc_packetize_control(inst, cap_id, (((10 as i32)) as u32), (((((&raw mut (hfi_value))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), ((b"msm_vidc_set_signal_color_info\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_csc(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut pix_fmt: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    if is_decode_session(inst) {
        return (0 as i32);
    }
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((115 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((115 as i32)) as u32), (((76 as i32)) as u32), (((&raw mut (pix_fmt))) as *mut i64), ((b"msm_vidc_adjust_csc\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if is_10bit_colorformat(((pix_fmt) as u32)) {
        adjusted_value = (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((115 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_csc\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_adjust_csc_custom_matrix(mut instance: *mut core::ffi::c_void, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut adjusted_value: i32 = 0 as i32;
    let mut cscVal: i64 = (0 as i64);
    let mut inst: *mut msm_vidc_inst = ((instance) as *mut msm_vidc_inst);
    if is_decode_session(inst) {
        return (0 as i32);
    }
    adjusted_value = (((if !(ctrl).is_null() { (((*(ctrl)).val) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((116 as i32)) as isize))).value })) as i32);
    if (msm_vidc_get_parent_value(inst, (((116 as i32)) as u32), (((115 as i32)) as u32), (((&raw mut (cscVal))) as *mut i64), ((b"msm_vidc_adjust_csc_custom_matrix\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((cscVal) != 0)) {
        adjusted_value = (0 as i32);
    }
    msm_vidc_update_cap_value(inst, (((116 as i32)) as u32), ((adjusted_value) as i64), ((b"msm_vidc_adjust_csc_custom_matrix\0".as_ptr()) as *const u8));
    return (0 as i32);
}

