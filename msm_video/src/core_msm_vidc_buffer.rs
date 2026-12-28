// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_buffer
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_buffer.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_input_min_count(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut input_min_count: u32 = (0 as u32);
    let mut hb_enh_layer: u32 = (0 as u32);
    if is_decode_session(inst) {
        input_min_count = (((4 as i32)) as u32);
    } else {
        if is_encode_session(inst) {
            input_min_count = (((4 as i32)) as u32);
            if is_hierb_type_requested(inst) {
                hb_enh_layer = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value) as u32);
                if (((((*(inst)).codec) == ((((1 as i32)) as u32)))) && ((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((131 as i32)) as isize))).value) != 0)))) {
                    hb_enh_layer = (0 as u32);
                }
                if (hb_enh_layer) != 0 {
                    input_min_count = (((((((1 as i32)) << ((hb_enh_layer) as u32))).wrapping_add((2 as i32)))) as u32);
                }
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid domain %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_min_count\0".as_ptr()) as *const u8), (*(inst)).domain) };
                }
            }
            return (0 as u32);
        }
    }
    if (((((is_thumbnail_session(inst)) as i32)) != 0) || ((((is_image_session(inst)) as i32)) != 0)) {
        input_min_count = (((1 as i32)) as u32);
    }
    return input_min_count;
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_output_min_count(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut output_min_count: u32 = 0 as u32;
    if (((!(is_decode_session(inst)))) && ((!(is_encode_session(inst))))) {
        return (0 as u32);
    }
    if is_thumbnail_session(inst) {
        return (((1 as i32)) as u32);
    }
    if is_encode_session(inst) {
        return (((4 as i32)) as u32);
    }
    if ((*(inst)).fw_min_count) != 0 {
        if (((((is_split_mode_enabled(inst)) as i32)) != 0) && ((((((*(inst)).codec) == ((((16 as i32)) as u32)))) || ((((*(inst)).codec) == ((((4 as i32)) as u32))))))) {
            return { let mut __UNIQUE_ID_x__690: u32 = (((4 as i32)) as u32);
let mut __UNIQUE_ID_y__691: u32 = (*(inst)).fw_min_count;
(if ((__UNIQUE_ID_x__690) < (__UNIQUE_ID_y__691)) { __UNIQUE_ID_x__690 } else { __UNIQUE_ID_y__691 }) };
        } else {
            return (*(inst)).fw_min_count;
        }
    }
    match (((*(inst)).codec) as i128) {
        1 | 2 => '__kf_sw_1: {
            output_min_count = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            output_min_count = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            output_min_count = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            output_min_count = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            output_min_count = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return output_min_count;
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_input_extra_count(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((((is_thumbnail_session(inst)) as i32)) != 0) || ((((is_image_session(inst)) as i32)) != 0)) {
        return (0 as u32);
    }
    if is_decode_session(inst) {
        if (((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((34 as i32)) as isize))).value) != 0) && ((((((*(inst)).decode_batch).enable) as i32)) != 0)) {
            if (((((*(inst)).buffers).input).min_count) < (((*(inst)).decode_batch).size)) {
                count = ((((*(inst)).decode_batch).size).wrapping_sub((((*(inst)).buffers).input).min_count));
            }
        }
    } else {
        if is_encode_session(inst) {
            if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((33 as i32)) as isize))).value) != 0 {
                count = (((4 as i32)) as u32);
            }
        }
    }
    return count;
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_output_extra_count(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((((is_thumbnail_session(inst)) as i32)) != 0) || ((((is_image_session(inst)) as i32)) != 0)) {
        return (0 as u32);
    }
    if is_decode_session(inst) {
        if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((33 as i32)) as isize))).value) != 0 {
            count = (((4 as i32)) as u32);
        }
        if (((((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((34 as i32)) as isize))).value) != 0) && ((((((*(inst)).decode_batch).enable) as i32)) != 0))) && (((count) < (((*(inst)).decode_batch).size)))) {
            count = ((*(inst)).decode_batch).size;
        }
    }
    return count;
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_internal_buffer_count(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> u32 {
    let mut count: u32 = (0 as u32);
    if is_encode_session(inst) {
        return (((1 as i32)) as u32);
    }
    if is_decode_session(inst) {
        if ((((((((buffer_type) == ((((7 as i32)) as u32)))) || (((buffer_type) == ((((11 as i32)) as u32)))))) || (((buffer_type) == ((((13 as i32)) as u32)))))) || (((buffer_type) == ((((15 as i32)) as u32))))) {
            count = (((1 as i32)) as u32);
        } else {
            if ((((buffer_type) == ((((9 as i32)) as u32)))) || (((buffer_type) == ((((10 as i32)) as u32))))) {
                if (((((((((*(inst)).codec) == ((((1 as i32)) as u32)))) || ((((*(inst)).codec) == ((((2 as i32)) as u32)))))) || ((((*(inst)).codec) == ((((8 as i32)) as u32)))))) || ((((*(inst)).codec) == ((((16 as i32)) as u32))))) {
                    count = (((1 as i32)) as u32);
                } else {
                    count = (0 as u32);
                }
            } else {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported buffer type %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_internal_buffer_count\0".as_ptr()) as *const u8), buf_name(buffer_type)) };
                    }
                }
                count = (0 as u32);
            }
        }
    }
    return count;
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_decoder_input_size(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut frame_size: u32 = 0 as u32;
    let mut num_mbs: u32 = 0 as u32;
    let mut div_factor: u32 = (((1 as i32)) as u32);
    let mut base_res_mbs: u32 = (((36864 as i32)) as u32);
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut bitstream_size_overwrite: u32 = (0 as u32);
    let mut codec: u32 = 0 as u32;
    bitstream_size_overwrite = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((158 as i32)) as isize))).value) as u32);
    if (bitstream_size_overwrite) != 0 {
        frame_size = bitstream_size_overwrite;
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: client configured bitstream buffer size %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), frame_size) };
            }
        }
        return frame_size;
    }
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    codec = v4l2_codec_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_decoder_input_size\0".as_ptr()) as *const u8));
    num_mbs = ((msm_vidc_get_mbs_per_frame(inst)) as u32);
    if ((num_mbs) > ((((36864 as i32)) as u32))) {
        div_factor = (((4 as i32)) as u32);
        base_res_mbs = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((79 as i32)) as isize))).value) as u32);
    } else {
        base_res_mbs = (((36864 as i32)) as u32);
        if ((codec) == ((((4 as i32)) as u32))) {
            div_factor = (((1 as i32)) as u32);
        } else {
            div_factor = (((2 as i32)) as u32);
        }
    }
    if is_secure_session(inst) {
        div_factor = ((div_factor) << (((1 as i32)) as u32));
    }
    if is_image_session(inst) {
        base_res_mbs = num_mbs;
        div_factor = (((1 as i32)) as u32);
    }
    frame_size = { let __a: u32 = { let __a: u32 = ((((base_res_mbs).wrapping_mul((((256 as i32)) as u32)))).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = div_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((((((((codec) == ((((4 as i32)) as u32)))) || (((codec) == ((((16 as i32)) as u32)))))) || (((codec) == ((((2 as i32)) as u32)))))) || (((codec) == ((((8 as i32)) as u32))))) {
        frame_size = ((frame_size).wrapping_add(((frame_size) >> (((2 as i32)) as u32))));
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: set input buffer size to %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), frame_size) };
        }
    }
    return ((((frame_size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_decoder_output_size(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut colorformat: u32 = 0 as u32;
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    colorformat = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_decoder_output_size\0".as_ptr()) as *const u8));
    size = video_buffer_size(colorformat, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32), (((1 as i32)) as u32));
    return size;
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_decoder_input_meta_size(mut inst: *mut msm_vidc_inst) -> u32 {
    return (((16384 as i32)) as u32);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_decoder_output_meta_size(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (((16384 as i32)) as u32);
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((26 as i32)) as isize))).value) != 0 {
        { let __old = size; let __nv = __old.wrapping_add((((41984 as i32)) as u32)); size = __nv; __nv };
    }
    return ((((size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_encoder_input_size(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut colorformat: u32 = 0 as u32;
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    colorformat = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_encoder_input_size\0".as_ptr()) as *const u8));
    if is_image_session(inst) {
        width = ((((width).wrapping_add(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))));
        height = ((((height).wrapping_add(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))));
    }
    size = video_buffer_size(colorformat, width, height, (((1 as i32)) as u32));
    return size;
}

// source line 309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_enc_delivery_mode_based_output_buf_size(mut inst: *mut msm_vidc_inst, mut frame_size: u32) -> u32 {
    let mut slice_size: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut width_in_lcus: u32 = 0 as u32;
    let mut height_in_lcus: u32 = 0 as u32;
    let mut lcu_size: u32 = 0 as u32;
    let mut total_mb_count: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    if ((((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32)) != ((1129727304 as u32)))) && (((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32)) != ((875967048 as u32))))) {
        return frame_size;
    }
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((69 as i32)) as isize))).value) != ((((1 as i32)) as i64))) {
        return frame_size;
    }
    if (!(is_enc_slice_delivery_mode(inst))) {
        return frame_size;
    }
    lcu_size = (((if ((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32)) == ((1129727304 as u32))) { (32 as i32) } else { (16 as i32) })) as u32);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    width_in_lcus = { let __a: u32 = ((((width).wrapping_add(lcu_size))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    height_in_lcus = { let __a: u32 = ((((height).wrapping_add(lcu_size))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    total_mb_count = ((width_in_lcus).wrapping_mul(height_in_lcus));
    slice_size = (({ let __a: i64 = ((((((((frame_size) as i64)).wrapping_mul(((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((149 as i32)) as isize))).value))).wrapping_add(((total_mb_count) as i64)))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = ((total_mb_count) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    slice_size = ((((slice_size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
    return slice_size;
}

// source line 344
#[inline(always)]
unsafe extern "C" fn ROI_METADATA_SIZE(mut width: u32, mut height: u32, mut lcu_size: u32) -> u32 {
    let mut lcu_width: u32 = (0 as u32);
    let mut lcu_height: u32 = (0 as u32);
    let mut n_shift: u32 = (0 as u32);
    '__kf_loop_1: while (((lcu_size) != 0) && ((!((((lcu_size) & ((((1 as i32)) as u32)))) != 0)))) {
        { let __old = n_shift; let __nv = (__old).wrapping_add(1); n_shift = __nv; __old };
        lcu_size = ((lcu_size) >> (((1 as i32)) as u32));
    }
    lcu_width = ((((width).wrapping_add(((lcu_size).wrapping_sub((((1 as i32)) as u32)))))) >> ((n_shift) as u32));
    lcu_height = ((((height).wrapping_add(((lcu_size).wrapping_sub((((1 as i32)) as u32)))))) >> ((n_shift) as u32));
    return ((((((((((lcu_width).wrapping_add((((7 as i32)) as u32)))) >> (((3 as i32)) as u32))) << (((3 as i32)) as u32))).wrapping_mul(lcu_height))).wrapping_mul((((2 as i32)) as u32)));
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_encoder_input_meta_size(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    let mut lcu_size: u32 = (0 as u32);
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    size = (((16384 as i32)) as u32);
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((23 as i32)) as isize))).value) != 0 {
        lcu_size = (((16 as i32)) as u32);
        f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        if ((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32)) == ((1129727304 as u32))) {
            lcu_size = (((32 as i32)) as u32);
        }
        f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
        width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
        height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
        if is_image_session(inst) {
            width = ((((width).wrapping_add(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))));
            height = ((((height).wrapping_add(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))));
        }
        { let __old = size; let __nv = __old.wrapping_add(ROI_METADATA_SIZE(width, height, lcu_size)); size = __nv; __nv };
        size = ((((size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
    }
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((26 as i32)) as isize))).value) != 0 {
        { let __old = size; let __nv = __old.wrapping_add((((41984 as i32)) as u32)); size = __nv; __nv };
        size = ((((size).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))));
    }
    return size;
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_encoder_output_meta_size(mut inst: *mut msm_vidc_inst) -> u32 {
    return (((16384 as i32)) as u32);
}

