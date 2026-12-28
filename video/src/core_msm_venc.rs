// ===========================================================================
// LAYER 1: Module Core Logic — msm_venc
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_venc.c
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
    pub static msm_venc_input_set_prop: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (((50331905 as i32)) as u32);
__init[1] = (((50332024 as i32)) as u32);
__init[2] = (((50331909 as i32)) as u32);
__init[3] = (((50331908 as i32)) as u32);
__init[4] = (((50331989 as i32)) as u32);
__init } };
    pub static msm_venc_output_set_prop: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((50331907 as i32)) as u32);
__init[1] = (((50331909 as i32)) as u32);
__init } };
    pub static msm_venc_input_subscribe_for_properties: [u32; 1] = unsafe { { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((50332010 as i32)) as u32);
__init } };
    pub static msm_venc_output_subscribe_for_properties: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((50332002 as i32)) as u32);
__init[1] = (((50332012 as i32)) as u32);
__init[2] = (((50332020 as i32)) as u32);
__init } };
    pub static msm_venc_output_internal_buffer_type: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (((7 as i32)) as u32);
__init[1] = (((9 as i32)) as u32);
__init[2] = (((10 as i32)) as u32);
__init[3] = (((11 as i32)) as u32);
__init[4] = (((12 as i32)) as u32);
__init } };
    pub static msm_venc_input_internal_buffer_type: [u32; 1] = unsafe { { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((14 as i32)) as u32);
__init } };
}
use __globals::msm_venc_input_set_prop;
use __globals::msm_venc_output_set_prop;
use __globals::msm_venc_input_subscribe_for_properties;
use __globals::msm_venc_output_subscribe_for_properties;
use __globals::msm_venc_output_internal_buffer_type;
use __globals::msm_venc_input_internal_buffer_type;

// source line 61
unsafe extern "C" fn msm_venc_codec_change(mut inst: *mut msm_vidc_inst, mut v4l2_codec: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut session_init: bool = false;
    '__lbl_exit: {
        rc = (0 as i32);
        session_init = ((0 as i32)) != 0;
        if (!(((*(inst)).codec) != 0)) {
            session_init = ((1 as i32)) != 0;
        }
        if ((((*(inst)).codec) != 0) && (((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32)) == (v4l2_codec)))) {
            return (0 as i32);
        }
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: codec changed from %s to %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_codec_change\0".as_ptr()) as *const u8), v4l2_pixelfmt_name(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32)), v4l2_pixelfmt_name(inst, v4l2_codec)) };
            }
        }
        (*(inst)).codec = v4l2_codec_to_driver(inst, v4l2_codec, ((b"msm_venc_codec_change\0".as_ptr()) as *const u8));
        if (!(((*(inst)).codec) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid codec %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_codec_change\0".as_ptr()) as *const u8), v4l2_codec) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *mut u32, v4l2_codec);
        rc = msm_vidc_update_debug_str(inst);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = msm_vidc_get_inst_capability(inst);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = msm_vidc_ctrl_handler_init(inst, session_init);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = msm_vidc_update_buffer_count(inst, (0 as u32));
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = msm_vidc_update_buffer_count(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 109
unsafe extern "C" fn msm_venc_set_colorformat(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pixelformat: u32 = 0 as u32;
    let mut colorformat: u32 = 0 as u32;
    let mut hfi_colorformat: u32 = 0 as u32;
    if ((port) != ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_colorformat\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pixelformat = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32);
    colorformat = v4l2_colorformat_to_driver(inst, pixelformat, ((b"msm_venc_set_colorformat\0".as_ptr()) as *const u8));
    if (!((((((colorformat) as u64)) & (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).step_or_mask))) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid pixelformat %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_colorformat\0".as_ptr()) as *const u8), v4l2_pixelfmt_name(inst, pixelformat)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    hfi_colorformat = get_hfi_colorformat(inst, colorformat);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: hfi colorformat: %#x\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_colorformat\0".as_ptr()) as *const u8), hfi_colorformat) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331905 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((9 as i32)) as u32), (((((&raw mut (hfi_colorformat))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 145
unsafe extern "C" fn msm_venc_set_stride_scanline(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut color_format: u32 = 0 as u32;
    let mut stride_y: u32 = 0 as u32;
    let mut scanline_y: u32 = 0 as u32;
    let mut stride_uv: u32 = (0 as u32);
    let mut scanline_uv: u32 = (0 as u32);
    let mut payload: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut grid_size: u32 = 0 as u32;
    if ((port) != ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_stride_scanline\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    color_format = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).value) as u32);
    if (!(is_linear_colorformat(color_format))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: not a linear color fmt, property is not set\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_stride_scanline\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if is_image_session(inst) {
        grid_size = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32);
        stride_y = ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32)).wrapping_add(((grid_size).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((grid_size).wrapping_sub((((1 as i32)) as u32)))))));
        scanline_y = ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32)).wrapping_add(((grid_size).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((grid_size).wrapping_sub((((1 as i32)) as u32)))))));
    } else {
        if is_rgba_colorformat(color_format) {
            stride_y = video_rgb_stride_pix(color_format, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32));
            scanline_y = video_rgb_scanlines(color_format, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32));
        } else {
            stride_y = video_y_stride_pix(color_format, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32));
            scanline_y = video_y_scanlines(color_format, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32));
        }
    }
    if ((((((color_format) == ((2 as u32)))) || (((color_format) == ((16 as u32)))))) || (((color_format) == ((4 as u32))))) {
        stride_uv = stride_y;
        scanline_uv = { let __a: u32 = scanline_y; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((stride_y) << (((16 as i32)) as u32))) | (scanline_y));
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((stride_uv) << (((16 as i32)) as u32))) | (scanline_uv));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: stride_y: %d scanline_y: %d stride_uv: %d, scanline_uv: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_stride_scanline\0".as_ptr()) as *const u8), stride_y, scanline_y, stride_uv, scanline_uv) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331908 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((13 as i32)) as u32), (((((&raw mut (payload))) as *mut [u32; 2])) as *mut core::ffi::c_void), (((8u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 207
unsafe extern "C" fn msm_venc_set_raw_resolution(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut resolution: u32 = 0 as u32;
    if ((port) != ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_raw_resolution\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    resolution = ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).width)) as *const u32)) << (((16 as i32)) as u32))) | (core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).height)) as *const u32)));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: width: %d height: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_raw_resolution\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).height)) as *const u32)) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50332024 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((10 as i32)) as u32), (((((&raw mut (resolution))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 234
unsafe extern "C" fn msm_venc_set_bitstream_resolution(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut resolution: u32 = 0 as u32;
    if ((port) != ((((1 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_bitstream_resolution\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    resolution = ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).width)) as *const u32)) << (((16 as i32)) as u32))) | (core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).height)) as *const u32)));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: width: %d height: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_bitstream_resolution\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).height)) as *const u32)) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331907 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((10 as i32)) as u32), (((((&raw mut (resolution))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 262
unsafe extern "C" fn msm_venc_set_crop_offsets(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut left_offset: u32 = 0 as u32;
    let mut top_offset: u32 = 0 as u32;
    let mut right_offset: u32 = 0 as u32;
    let mut bottom_offset: u32 = 0 as u32;
    let mut crop: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    if ((((port) != ((((1 as i32)) as u32)))) && (((port) != ((0 as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_crop_offsets\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((port) == ((0 as u32))) {
        left_offset = ((*(inst)).crop).left;
        top_offset = ((*(inst)).crop).top;
        width = ((*(inst)).crop).width;
        height = ((*(inst)).crop).height;
    } else {
        left_offset = ((*(inst)).compose).left;
        top_offset = ((*(inst)).compose).top;
        width = ((*(inst)).compose).width;
        height = ((*(inst)).compose).height;
        if is_rotation_90_or_270(inst) {
            width = ((*(inst)).compose).height;
            height = ((*(inst)).compose).width;
        }
    }
    right_offset = ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).width)) as *const u32)).wrapping_sub(width));
    bottom_offset = ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).height)) as *const u32)).wrapping_sub(height));
    if is_image_session(inst) {
        right_offset = { let __v: u32 = (0 as u32); bottom_offset = __v; __v };
    }
    (*((((&raw mut (crop))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((left_offset) << (((16 as i32)) as u32))) | (top_offset));
    (*((((&raw mut (crop))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((right_offset) << (((16 as i32)) as u32))) | (bottom_offset));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: left_offset: %d top_offset: %d right_offset: %d bottom_offset: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_crop_offsets\0".as_ptr()) as *const u8), left_offset, top_offset, right_offset, bottom_offset) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331909 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((13 as i32)) as u32), (((((&raw mut (crop))) as *mut [u32; 2])) as *mut core::ffi::c_void), (((8u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 315
unsafe extern "C" fn msm_venc_set_colorspace(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut primaries: u32 = (0 as u32);
    let mut matrix_coeff: u32 = (((3 as i32)) as u32);
    let mut transfer_char: u32 = (0 as u32);
    let mut full_range: u32 = (0 as u32);
    let mut colour_description_present_flag: u32 = (0 as u32);
    let mut video_signal_type_present_flag: u32 = (0 as u32);
    let mut payload: u32 = (0 as u32);
    let mut video_format: u32 = (((5 as i32)) as u32);
    let mut input_fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut pix_fmt: u32 = 0 as u32;
    if ((port) != ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_colorspace\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((179 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: client configured colorspace via control\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_colorspace\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    input_fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    pix_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(input_fmt)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_venc_set_colorspace\0".as_ptr()) as *const u8));
    if ((((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).colorspace)) as *const u32)) != ((0 as u32)))) || (((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).ycbcr_enc)) as *const u8)) as i32)) != ((0 as i32)))))) || (((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).xfer_func)) as *const u8)) as i32)) != ((0 as i32))))) {
        colour_description_present_flag = (((1 as i32)) as u32);
        video_signal_type_present_flag = (((1 as i32)) as u32);
        primaries = v4l2_color_primaries_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).colorspace)) as *const u32), ((b"msm_venc_set_colorspace\0".as_ptr()) as *const u8));
        matrix_coeff = v4l2_matrix_coeff_to_driver(inst, ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).ycbcr_enc)) as *const u8)) as u32), ((b"msm_venc_set_colorspace\0".as_ptr()) as *const u8));
        transfer_char = v4l2_transfer_char_to_driver(inst, ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).xfer_func)) as *const u8)) as u32), ((b"msm_venc_set_colorspace\0".as_ptr()) as *const u8));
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
    if ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).quantization)) as *const u8)) as i32)) != ((0 as i32))) {
        video_signal_type_present_flag = (((1 as i32)) as u32);
        full_range = (((if ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).quantization)) as *const u8)) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u32);
    }
    payload = ((((((((((((((matrix_coeff) & ((((255 as i32)) as u32)))) | (((((transfer_char) << (((8 as i32)) as u32))) & ((((65280 as i32)) as u32)))))) | (((((primaries) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32)))))) | (((((colour_description_present_flag) << (((24 as i32)) as u32))) & ((((16777216 as i32)) as u32)))))) | (((((full_range) << (((25 as i32)) as u32))) & ((((33554432 as i32)) as u32)))))) | (((((video_format) << (((26 as i32)) as u32))) & ((((469762048 as i32)) as u32)))))) | (((((video_signal_type_present_flag) << (((29 as i32)) as u32))) & ((((536870912 as i32)) as u32)))));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: color info: %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_colorspace\0".as_ptr()) as *const u8), payload) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331989 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((10 as i32)) as u32), (((((&raw mut (payload))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 390
unsafe extern "C" fn msm_venc_set_quality_mode(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    let mut mode: u32 = 0 as u32;
    rc = (if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).decide_quality_mode).is_some())) { (((*((*(core)).session_ops)).decide_quality_mode).unwrap_unchecked())(inst) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: decide_work_route failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_quality_mode\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((163 as i32)) as isize))).value) as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: quality_mode: %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_quality_mode\0".as_ptr()) as *const u8), mode) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331976 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (((9 as i32)) as u32), (((((&raw mut (mode))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 417
unsafe extern "C" fn msm_venc_set_ring_buffer_count(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cap: *mut msm_vidc_inst_cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((94 as i32)) as isize))) as *mut msm_vidc_inst_cap);
    if (!(((*(cap)).set).is_some())) {
        return (0 as i32);
    }
    rc = (((*(cap)).set).unwrap_unchecked())(((inst) as *mut core::ffi::c_void), (((94 as i32)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set cap failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_ring_buffer_count\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return (0 as i32);
}

// source line 436
unsafe extern "C" fn msm_venc_set_input_properties(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    static prop_type_handle_arr: [msm_venc_prop_type_handle; 5] = unsafe { { let mut __init: [msm_venc_prop_type_handle; 5] = core::mem::zeroed();
__init[0].r#type = (((50331905 as i32)) as u32);
__init[0].handle = Some(msm_venc_set_colorformat);
__init[1].r#type = (((50332024 as i32)) as u32);
__init[1].handle = Some(msm_venc_set_raw_resolution);
__init[2].r#type = (((50331909 as i32)) as u32);
__init[2].handle = Some(msm_venc_set_crop_offsets);
__init[3].r#type = (((50331908 as i32)) as u32);
__init[3].handle = Some(msm_venc_set_stride_scanline);
__init[4].r#type = (((50331989 as i32)) as u32);
__init[4].handle = Some(msm_venc_set_colorspace);
__init } };
    '__lbl_exit: {
        rc = (0 as i32);
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_input_properties\0".as_ptr()) as *const u8)) };
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u64)) < ((5 as u64)))) { break '__kf_loop_2; }
                        if ((((*((((&raw const (prop_type_handle_arr))) as *const msm_venc_prop_type_handle)).wrapping_offset((j) as isize))).r#type) == ((*((((&raw const (msm_venc_input_set_prop))) as *const u32)).wrapping_offset((i) as isize)))) {
                            rc = ((((*((((&raw const (prop_type_handle_arr))) as *const msm_venc_prop_type_handle)).wrapping_offset((j) as isize))).handle).unwrap_unchecked())(inst, (0 as u32));
                            if (rc) != 0 {
                                break '__lbl_exit;
                            }
                            break '__kf_loop_2;
                        }
                    }
                }
                if ((((j) as u64)) == ((5 as u64))) {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unknown property %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_input_properties\0".as_ptr()) as *const u8), (*((((&raw const (msm_venc_input_set_prop))) as *const u32)).wrapping_offset((i) as isize))) };
                    }
                }
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 469
unsafe extern "C" fn msm_venc_set_output_properties(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    static prop_type_handle_arr: [msm_venc_prop_type_handle; 2] = unsafe { { let mut __init: [msm_venc_prop_type_handle; 2] = core::mem::zeroed();
__init[0].r#type = (((50331907 as i32)) as u32);
__init[0].handle = Some(msm_venc_set_bitstream_resolution);
__init[1].r#type = (((50331909 as i32)) as u32);
__init[1].handle = Some(msm_venc_set_crop_offsets);
__init } };
    '__lbl_exit: {
        rc = (0 as i32);
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_output_properties\0".as_ptr()) as *const u8)) };
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u64)) < ((2 as u64)))) { break '__kf_loop_2; }
                        if ((((*((((&raw const (prop_type_handle_arr))) as *const msm_venc_prop_type_handle)).wrapping_offset((j) as isize))).r#type) == ((*((((&raw const (msm_venc_output_set_prop))) as *const u32)).wrapping_offset((i) as isize)))) {
                            rc = ((((*((((&raw const (prop_type_handle_arr))) as *const msm_venc_prop_type_handle)).wrapping_offset((j) as isize))).handle).unwrap_unchecked())(inst, (((1 as i32)) as u32));
                            if (rc) != 0 {
                                break '__lbl_exit;
                            }
                            break '__kf_loop_2;
                        }
                    }
                }
                if ((((j) as u64)) == ((2 as u64))) {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unknown property %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_output_properties\0".as_ptr()) as *const u8), (*((((&raw const (msm_venc_output_set_prop))) as *const u32)).wrapping_offset((i) as isize))) };
                    }
                }
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 499
unsafe extern "C" fn msm_venc_set_internal_properties(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_set_internal_properties\0".as_ptr()) as *const u8)) };
        }
    }
    rc = msm_venc_set_quality_mode(inst);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_venc_set_ring_buffer_count(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 516
unsafe extern "C" fn msm_venc_get_input_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_get_internal_buffers(inst, (*((((&raw const (msm_venc_input_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 530
unsafe extern "C" fn msm_venc_destroy_internal_buffers(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut internal_buf_type: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut i: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    if ((port) == ((0 as u32))) {
        internal_buf_type = (((&raw const (msm_venc_input_internal_buffer_type))) as *const u32);
        len = (((1 as u64)) as u32);
    } else {
        internal_buf_type = (((&raw const (msm_venc_output_internal_buffer_type))) as *const u32);
        len = (((5 as u64)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            buffers = msm_vidc_get_buffers(inst, (*(internal_buf_type).wrapping_offset((i) as isize)), ((b"msm_venc_destroy_internal_buffers\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            if (*(buffers)).reuse {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: reuse enabled for %s\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_destroy_internal_buffers\0".as_ptr()) as *const u8), buf_name((*(internal_buf_type).wrapping_offset((i) as isize)))) };
                    }
                }
                continue '__kf_loop_1;
            }
            {
                { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: destroying internal buffer: type %d idx %d fd %d addr %#llx size %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_destroy_internal_buffers\0".as_ptr()) as *const u8), (*(buf)).r#type, (*(buf)).index, (*(buf)).fd, (*(buf)).device_addr, (*(buf)).buffer_size) };
                        }
                    }
                    rc = msm_vidc_destroy_internal_buffer(inst, buf);
                    if (rc) != 0 {
                        return rc;
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 573
unsafe extern "C" fn msm_venc_create_input_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_create_internal_buffers(inst, (*((((&raw const (msm_venc_input_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 587
unsafe extern "C" fn msm_venc_queue_input_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_queue_internal_buffers(inst, (*((((&raw const (msm_venc_input_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 601
unsafe extern "C" fn msm_venc_get_output_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_get_internal_buffers(inst, (*((((&raw const (msm_venc_output_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 615
unsafe extern "C" fn msm_venc_create_output_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_create_internal_buffers(inst, (*((((&raw const (msm_venc_output_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 629
unsafe extern "C" fn msm_venc_queue_output_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_queue_internal_buffers(inst, (*((((&raw const (msm_venc_output_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 643
unsafe extern "C" fn msm_venc_property_subscription(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut payload: [u32; 32] = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: u32 = 0 as u32;
    let mut payload_size: u32 = (0 as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_property_subscription\0".as_ptr()) as *const u8)) };
        }
    }
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
    if ((port) == ((0 as u32))) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_1; }
                (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize)) = (*((((&raw const (msm_venc_input_subscribe_for_properties))) as *const u32)).wrapping_offset((i) as isize));
            }
        }
        payload_size = (((8 as u64)) as u32);
    } else {
        if ((port) == ((((1 as i32)) as u32))) {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_2; }
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize)) = (*((((&raw const (msm_venc_output_subscribe_for_properties))) as *const u32)).wrapping_offset((i) as isize));
                }
            }
            payload_size = (((16 as u64)) as u32);
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_property_subscription\0".as_ptr()) as *const u8), port) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = msm_vidc_session_command(inst, (((16777227 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), payload_size, ((b"msm_venc_property_subscription\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 682
unsafe extern "C" fn msm_venc_metadata_delivery(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut payload: [u32; 32] = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_metadata_delivery\0".as_ptr()) as *const u8)) };
        }
    }
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((4 as i32)) as u32);
    if ((port) == ((0 as u32))) {
        {
            i = (((1 as i32)) as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((182 as i32)) as u32)))) { break '__kf_loop_1; }
                if is_meta_tx_inp_enabled(inst, i) {
                    if ((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)) >= ((32 as u64))) {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: input metadatas (%d) exceeded limit (%lu)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_metadata_delivery\0".as_ptr()) as *const u8), count, (32 as u64)) };
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)) = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((i) as isize))).hfi_id;
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        }
    } else {
        if ((port) == ((((1 as i32)) as u32))) {
            {
                i = (((1 as i32)) as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((182 as i32)) as u32)))) { break '__kf_loop_2; }
                    if is_meta_tx_out_enabled(inst, i) {
                        if ((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)) >= ((32 as u64))) {
                            {
                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: input metadatas (%d) exceeded limit (%lu)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_metadata_delivery\0".as_ptr()) as *const u8), count, (32 as u64)) };
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)) = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((i) as isize))).hfi_id;
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_metadata_delivery\0".as_ptr()) as *const u8), port) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = msm_vidc_session_command(inst, (((16777226 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32), ((b"msm_venc_metadata_delivery\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 737
unsafe extern "C" fn msm_venc_dynamic_metadata_delivery(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut payload: [u32; 32] = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_dynamic_metadata_delivery\0".as_ptr()) as *const u8)) };
        }
    }
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as i32)) as u32);
    if ((port) != ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_dynamic_metadata_delivery\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (((1 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((182 as i32)) as u32)))) { break '__kf_loop_1; }
            if is_dyn_meta_tx_inp_enabled(inst, i) {
                if ((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)) >= ((32 as u64))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dynamic input metadatas (%d) exceeded limit (%lu)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_dynamic_metadata_delivery\0".as_ptr()) as *const u8), count, (32 as u64)) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)) = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((i) as isize))).hfi_id;
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    rc = msm_vidc_session_command(inst, (((16777226 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32), ((b"msm_venc_dynamic_metadata_delivery\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 779
unsafe extern "C" fn msm_venc_metadata_subscription(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut payload: [u32; 32] = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_metadata_subscription\0".as_ptr()) as *const u8)) };
        }
    }
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((4 as i32)) as u32);
    if ((port) == ((0 as u32))) {
        {
            i = (((1 as i32)) as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((182 as i32)) as u32)))) { break '__kf_loop_1; }
                if is_meta_rx_inp_enabled(inst, i) {
                    if ((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)) >= ((32 as u64))) {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: input metadatas (%d) exceeded limit (%lu)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_metadata_subscription\0".as_ptr()) as *const u8), count, (32 as u64)) };
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)) = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((i) as isize))).hfi_id;
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        }
    } else {
        if ((port) == ((((1 as i32)) as u32))) {
            {
                i = (((1 as i32)) as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((182 as i32)) as u32)))) { break '__kf_loop_2; }
                    if is_meta_rx_out_enabled(inst, i) {
                        if ((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)) >= ((32 as u64))) {
                            {
                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: output metadatas (%d) exceeded limit (%lu)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_metadata_subscription\0".as_ptr()) as *const u8), count, (32 as u64)) };
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)) = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((i) as isize))).hfi_id;
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_metadata_subscription\0".as_ptr()) as *const u8), port) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = msm_vidc_session_command(inst, (((16777227 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32), ((b"msm_venc_metadata_subscription\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_streamoff_input(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_session_streamoff(inst, (0 as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_streamon_input(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((((is_input_meta_enabled(inst)) as i32)) != 0) && ((!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Meta port must be streamed on before data port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_streamon_input\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = msm_vidc_check_session_supported(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vidc_check_scaling_supported(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_set_input_properties(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_get_input_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_destroy_internal_buffers(inst, (0 as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_create_input_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_queue_input_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_property_subscription(inst, (0 as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_metadata_delivery(inst, (0 as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_dynamic_metadata_delivery(inst, (0 as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vidc_process_streamon_input(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_streamon_input\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_qbuf(mut inst: *mut msm_vidc_inst, mut vb2: *mut vb2_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_queue_buffer_single(inst, vb2);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_stop_cmd(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: received cmd: drain\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8)) };
        }
    }
    rc = msm_vidc_process_drain(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_start_cmd(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: received cmd: resume\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8)) };
        }
    }
    vb2_clear_last_buffer_dequeued(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q);
    vb2_clear_last_buffer_dequeued(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q);
    msm_vidc_allow_dcvs(inst);
    msm_vidc_power_data_reset(inst);
    msm_vidc_print_buffer_info(inst);
    msm_vidc_print_memory_stats(inst);
    rc = msm_vidc_process_resume(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_streamoff_output(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).max = ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((20 as i32)) as isize))).value;
    rc = msm_vidc_session_streamoff(inst, (((1 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_streamon_output(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((((is_output_meta_enabled(inst)) as i32)) != 0) && ((!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Meta port must be streamed on before data port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_streamon_output\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = msm_venc_set_output_properties(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vidc_set_v4l2_properties(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_set_internal_properties(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_get_output_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_destroy_internal_buffers(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_create_output_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_queue_output_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_property_subscription(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_venc_metadata_subscription(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vidc_process_streamon_output(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_streamon_output\0".as_ptr()) as *const u8)) };
        }
    }
    msm_venc_streamoff_output(inst);
    return rc;
    0 as i32
}

// source line 1038
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_try_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pixmp: *mut v4l2_pix_format_mplane = (((&raw mut ((*(f)).fmt).pix_mp)) as *mut v4l2_pix_format_mplane);
    let mut pix_fmt: u32 = 0 as u32;
    memset((((((&raw mut (*(pixmp)).reserved)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (7u64));
    if (((*(f)).r#type) == ((((10 as i32)) as u32))) {
        pix_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_venc_try_fmt\0".as_ptr()) as *const u8));
        if (!((pix_fmt) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported format, set current params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_try_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32));
            pix_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_venc_try_fmt\0".as_ptr()) as *const u8));
        }
    } else {
        if (((*(f)).r#type) == ((((9 as i32)) as u32))) {
            pix_fmt = v4l2_codec_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_venc_try_fmt\0".as_ptr()) as *const u8));
            if (!((pix_fmt) != 0)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported codec, set current params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_try_fmt\0".as_ptr()) as *const u8)) };
                    }
                }
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).width)) as *const u32));
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).height)) as *const u32));
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32));
            }
        } else {
            if (((*(f)).r#type) == ((((14 as i32)) as u32))) {
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).dataformat)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((2 as i32)) as isize))).fmt).meta).dataformat)) as *const u32));
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).buffersize)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((2 as i32)) as isize))).fmt).meta).buffersize)) as *const u32));
            } else {
                if (((*(f)).r#type) == ((((13 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).dataformat)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((3 as i32)) as isize))).fmt).meta).dataformat)) as *const u32));
                    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).buffersize)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((3 as i32)) as isize))).fmt).meta).buffersize)) as *const u32));
                } else {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_try_fmt\0".as_ptr()) as *const u8), (*(f)).r#type) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    if ((core::ptr::read_unaligned(((&raw mut (*(pixmp)).field)) as *const u32)) == ((0 as u32))) {
        core::ptr::write_unaligned(((&raw mut (*(pixmp)).field)) as *mut u32, (((1 as i32)) as u32));
    }
    core::ptr::write_unaligned(((&raw mut (*(pixmp)).num_planes)) as *mut u8, (((1 as i32)) as u8));
    return rc;
}

// source line 1082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_s_fmt_output(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut codec_align: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut codec: u32 = 0 as u32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    msm_venc_try_fmt(inst, f);
    fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    if ((core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).pixelformat)) as *const u32)) != (core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32))) {
        rc = msm_venc_codec_change(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32));
        if (rc) != 0 {
            return rc;
        }
    }
    (*(fmt)).r#type = (((9 as i32)) as u32);
    codec = v4l2_codec_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_venc_s_fmt_output\0".as_ptr()) as *const u8));
    codec_align = (((if ((((codec) == ((((2 as i32)) as u32)))) || (((codec) == ((((8 as i32)) as u32))))) { (32 as i32) } else { (16 as i32) })) as u32);
    width = ((*(inst)).compose).width;
    height = ((*(inst)).compose).height;
    if is_rotation_90_or_270(inst) {
        width = ((*(inst)).compose).height;
        height = ((*(inst)).compose).width;
    }
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *mut u32, ((((width).wrapping_add(((codec_align).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((codec_align).wrapping_sub((((1 as i32)) as u32))))))));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *mut u32, ((((height).wrapping_add(((codec_align).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((codec_align).wrapping_sub((((1 as i32)) as u32))))))));
    if is_image_session(inst) {
        core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *mut u32, { let __v: u32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32); core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *mut u32, __v); __v });
    }
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).num_planes)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).bytesperline)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32));
    if ((((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).colorspace)) as *const u32)) != ((0 as u32)))) && (((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).colorspace)) as *const u32)) != ((((3 as i32)) as u32))))) {
        core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).colorspace)) as *mut u32, (0 as u32));
    }
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).colorspace)) as *mut u32, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).colorspace)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).xfer_func)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).xfer_func)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).ycbcr_enc)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).ycbcr_enc)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).quantization)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).quantization)) as *const u8));
    (((*(inst)).buffers).output).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).output).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
    if (((((*(inst)).buffers).output).actual_count) < ((((((*(inst)).buffers).output).min_count).wrapping_add((((*(inst)).buffers).output).extra_count)))) {
        (((*(inst)).buffers).output).actual_count = (((((*(inst)).buffers).output).min_count).wrapping_add((((*(inst)).buffers).output).extra_count));
    }
    (((*(inst)).buffers).output).size = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32);
    msm_vidc_update_meta_port_settings(inst);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: OUTPUT, codec %s width %d height %d size %u min_count %d extra_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_fmt_output\0".as_ptr()) as *const u8), v4l2_pixelfmt_name(inst, core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).pixelformat)) as *const u32)), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32), (((*(inst)).buffers).output).min_count, (((*(inst)).buffers).output).extra_count) };
        }
    }
    memcpy(((f) as *mut core::ffi::c_void), ((fmt) as *const core::ffi::c_void), (208u64));
    return rc;
}

// source line 1162
unsafe extern "C" fn msm_venc_s_fmt_output_meta(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((3 as i32)) as isize))) as *mut v4l2_format);
    (*(fmt)).r#type = (((13 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).dataformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_venc_s_fmt_output_meta\0".as_ptr()) as *const u8)));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((4 as i32)) as u32)) } else { (0 as i32) })) as u32));
    (((*(inst)).buffers).output_meta).min_count = (((*(inst)).buffers).output).min_count;
    (((*(inst)).buffers).output_meta).extra_count = (((*(inst)).buffers).output).extra_count;
    (((*(inst)).buffers).output_meta).actual_count = (((*(inst)).buffers).output).actual_count;
    (((*(inst)).buffers).output_meta).size = core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32);
    memcpy(((f) as *mut core::ffi::c_void), ((fmt) as *const core::ffi::c_void), (208u64));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: OUTPUT_META, size %u min_count %d extra_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_fmt_output_meta\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32), (((*(inst)).buffers).output_meta).min_count, (((*(inst)).buffers).output_meta).extra_count) };
        }
    }
    return rc;
}

// source line 1194
unsafe extern "C" fn msm_venc_s_fmt_input(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut output_fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut pix_fmt: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut bytesperline: u32 = 0 as u32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    msm_venc_try_fmt(inst, f);
    pix_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_venc_s_fmt_input\0".as_ptr()) as *const u8));
    msm_vidc_update_cap_value(inst, (((76 as i32)) as u32), ((pix_fmt) as i64), ((b"msm_venc_s_fmt_input\0".as_ptr()) as *const u8));
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    if is_image_session(inst) {
        bytesperline = ((((((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32)).wrapping_add(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((123 as i32)) as isize))).value) as u32)).wrapping_sub((((1 as i32)) as u32)))))))).wrapping_mul((((if (((is_10bit_colorformat(pix_fmt)) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u32)));
    } else {
        if is_rgba_colorformat(pix_fmt) {
            bytesperline = video_rgb_stride_bytes(pix_fmt, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32));
        } else {
            bytesperline = video_y_stride_bytes(pix_fmt, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32));
        }
    }
    fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    (*(fmt)).r#type = (((10 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *mut u32, width);
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *mut u32, height);
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).num_planes)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).pixelformat)) as *mut u32, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).bytesperline)) as *mut u32, bytesperline);
    size = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, size);
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).colorspace)) as *mut u32, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).colorspace)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).xfer_func)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).xfer_func)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).ycbcr_enc)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).ycbcr_enc)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).quantization)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).quantization)) as *const u8));
    output_fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    core::ptr::write_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).colorspace)) as *mut u32, core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).colorspace)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).xfer_func)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).xfer_func)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).ycbcr_enc)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).ycbcr_enc)) as *const u8));
    core::ptr::write_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).quantization)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).quantization)) as *const u8));
    (((*(inst)).buffers).input).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).input).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
    if (((((*(inst)).buffers).input).actual_count) < ((((((*(inst)).buffers).input).min_count).wrapping_add((((*(inst)).buffers).input).extra_count)))) {
        (((*(inst)).buffers).input).actual_count = (((((*(inst)).buffers).input).min_count).wrapping_add((((*(inst)).buffers).input).extra_count));
    }
    (((*(inst)).buffers).input).size = size;
    if ((((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32)) != (((*(inst)).crop).width))) || (((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32)) != (((*(inst)).crop).height)))) {
        ((*(inst)).crop).top = { let __lp = ((&raw mut ((*(inst)).crop).left)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
        ((*(inst)).crop).width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
        ((*(inst)).crop).height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
        ((*(inst)).compose).top = { let __lp = ((&raw mut ((*(inst)).compose).left)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
        ((*(inst)).compose).width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
        ((*(inst)).compose).height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
        rc = msm_venc_s_fmt_output(inst, output_fmt);
        if (rc) != 0 {
            return rc;
        }
    }
    msm_vidc_update_meta_port_settings(inst);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: INPUT, format %s width %d height %d size %u min_count %d extra_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_fmt_input\0".as_ptr()) as *const u8), v4l2_pixelfmt_name(inst, core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).pixelformat)) as *const u32)), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32), (((*(inst)).buffers).input).min_count, (((*(inst)).buffers).input).extra_count) };
        }
    }
    memcpy(((f) as *mut core::ffi::c_void), ((fmt) as *const core::ffi::c_void), (208u64));
    return rc;
}

// source line 1294
unsafe extern "C" fn msm_venc_s_fmt_input_meta(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((2 as i32)) as isize))) as *mut v4l2_format);
    (*(fmt)).r#type = (((14 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).dataformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_venc_s_fmt_input_meta\0".as_ptr()) as *const u8)));
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((3 as i32)) as u32)) } else { (0 as i32) })) as u32));
    (((*(inst)).buffers).input_meta).min_count = (((*(inst)).buffers).input).min_count;
    (((*(inst)).buffers).input_meta).extra_count = (((*(inst)).buffers).input).extra_count;
    (((*(inst)).buffers).input_meta).actual_count = (((*(inst)).buffers).input).actual_count;
    (((*(inst)).buffers).input_meta).size = core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32);
    memcpy(((f) as *mut core::ffi::c_void), ((fmt) as *const core::ffi::c_void), (208u64));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: INPUT_META, size %u min_count %d extra_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_fmt_input_meta\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32), (((*(inst)).buffers).input_meta).min_count, (((*(inst)).buffers).input_meta).extra_count) };
        }
    }
    return rc;
}

// source line 1326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_s_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (((*(f)).r#type) == ((((10 as i32)) as u32))) {
            rc = msm_venc_s_fmt_input(inst, f);
            if (rc) != 0 {
                break '__lbl_exit;
            }
        } else {
            if (((*(f)).r#type) == ((((14 as i32)) as u32))) {
                rc = msm_venc_s_fmt_input_meta(inst, f);
                if (rc) != 0 {
                    break '__lbl_exit;
                }
            } else {
                if (((*(f)).r#type) == ((((9 as i32)) as u32))) {
                    rc = msm_venc_s_fmt_output(inst, f);
                    if (rc) != 0 {
                        break '__lbl_exit;
                    }
                } else {
                    if (((*(f)).r#type) == ((((13 as i32)) as u32))) {
                        rc = msm_venc_s_fmt_output_meta(inst, f);
                        if (rc) != 0 {
                            break '__lbl_exit;
                        }
                    } else {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_fmt\0".as_ptr()) as *const u8), (*(f)).r#type) };
                            }
                        }
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                }
            }
        }
    } // label: exit
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_fmt\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 1359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_g_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut port: i32 = v4l2_type_to_driver_port(inst, (*(f)).r#type, ((b"msm_venc_g_fmt\0".as_ptr()) as *const u8));
    if ((port) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((f) as *mut core::ffi::c_void), (((((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))) as *mut v4l2_format)) as *const core::ffi::c_void), (208u64));
    return rc;
}

// source line 1373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_s_selection(mut inst: *mut msm_vidc_inst, mut s: *mut v4l2_selection) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut output_fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    if (((((*(s)).r#type) != ((((10 as i32)) as u32)))) && ((((*(s)).r#type) != ((((2 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), (*(s)).r#type) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(s)).target) as i128) {
        0 => '__kf_sw_1: {
            if (((((*(s)).r).left) != 0) || ((((*(s)).r).top) != 0)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported top %d or left %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), ((*(s)).r).left, ((*(s)).r).top) };
                    }
                }
                ((*(s)).r).left = { let __lp = ((&raw mut ((*(s)).r).top)) as *mut i32; let __v: i32 = (0 as i32); *__lp = __v; __v };
            }
            if ((((*(s)).r).width) > (core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported width %d, fmt width %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), ((*(s)).r).width, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32)) };
                    }
                }
                ((*(s)).r).width = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32);
            }
            if ((((*(s)).r).height) > (core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported height %d, fmt height %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), ((*(s)).r).height, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32)) };
                    }
                }
                ((*(s)).r).height = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32);
            }
            ((*(inst)).crop).left = ((((*(s)).r).left) as u32);
            ((*(inst)).crop).top = ((((*(s)).r).top) as u32);
            ((*(inst)).crop).width = ((*(s)).r).width;
            ((*(inst)).crop).height = ((*(s)).r).height;
            ((*(inst)).compose).left = ((*(inst)).crop).left;
            ((*(inst)).compose).top = ((*(inst)).crop).top;
            ((*(inst)).compose).width = ((*(inst)).crop).width;
            ((*(inst)).compose).height = ((*(inst)).crop).height;
            output_fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
            rc = msm_venc_s_fmt_output(inst, output_fmt);
            if (rc) != 0 {
                return rc;
            }
            break '__kf_sw_1;
        },
        256 => '__kf_sw_1: {
            if ((((((*(s)).r).left) as u32)) < (((*(inst)).crop).left)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: compose left (%d) less than crop left (%d)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), ((*(s)).r).left, ((*(inst)).crop).left) };
                    }
                }
                ((*(s)).r).left = ((((*(inst)).crop).left) as i32);
            }
            if ((((((*(s)).r).top) as u32)) < (((*(inst)).crop).top)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: compose top (%d) less than crop top (%d)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), ((*(s)).r).top, ((*(inst)).crop).top) };
                    }
                }
                ((*(s)).r).top = ((((*(inst)).crop).top) as i32);
            }
            if ((((*(s)).r).width) > (((*(inst)).crop).width)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: compose width (%d) greate than crop width (%d)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), ((*(s)).r).width, ((*(inst)).crop).width) };
                    }
                }
                ((*(s)).r).width = ((*(inst)).crop).width;
            }
            if ((((*(s)).r).height) > (((*(inst)).crop).height)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: compose height (%d) greate than crop height (%d)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), ((*(s)).r).height, ((*(inst)).crop).height) };
                    }
                }
                ((*(s)).r).height = ((*(inst)).crop).height;
            }
            ((*(inst)).compose).left = ((((*(s)).r).left) as u32);
            ((*(inst)).compose).top = ((((*(s)).r).top) as u32);
            ((*(inst)).compose).width = ((*(s)).r).width;
            ((*(inst)).compose).height = ((*(s)).r).height;
            if is_scaling_enabled(inst) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: scaling enabled, crop: l %d t %d w %d h %d compose: l %d t %d w %d h %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), ((*(inst)).crop).left, ((*(inst)).crop).top, ((*(inst)).crop).width, ((*(inst)).crop).height, ((*(inst)).compose).left, ((*(inst)).compose).top, ((*(inst)).compose).width, ((*(inst)).compose).height) };
                    }
                }
            }
            output_fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
            rc = msm_venc_s_fmt_output(inst, output_fmt);
            if (rc) != 0 {
                return rc;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid target %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), (*(s)).target) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (!((rc) != 0)) {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: target %d, r [%d, %d, %d, %d]\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_selection\0".as_ptr()) as *const u8), (*(s)).target, ((*(s)).r).top, ((*(s)).r).left, ((*(s)).r).width, ((*(s)).r).height) };
        }
    }
    return rc;
}

// source line 1476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_g_selection(mut inst: *mut msm_vidc_inst, mut s: *mut v4l2_selection) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((*(s)).r#type) != ((((10 as i32)) as u32)))) && ((((*(s)).r#type) != ((((2 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_g_selection\0".as_ptr()) as *const u8), (*(s)).r#type) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(s)).target) as i128) {
        2 | 1 | 0 => '__kf_sw_1: {
            ((*(s)).r).left = ((((*(inst)).crop).left) as i32);
            ((*(s)).r).top = ((((*(inst)).crop).top) as i32);
            ((*(s)).r).width = ((*(inst)).crop).width;
            ((*(s)).r).height = ((*(inst)).crop).height;
            break '__kf_sw_1;
        },
        258 | 259 | 257 | 256 => '__kf_sw_1: {
            ((*(s)).r).left = ((((*(inst)).compose).left) as i32);
            ((*(s)).r).top = ((((*(inst)).compose).top) as i32);
            ((*(s)).r).width = ((*(inst)).compose).width;
            ((*(s)).r).height = ((*(inst)).compose).height;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid target %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_g_selection\0".as_ptr()) as *const u8), (*(s)).target) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (!((rc) != 0)) {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: target %d, r [%d, %d, %d, %d]\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_g_selection\0".as_ptr()) as *const u8), (*(s)).target, ((*(s)).r).top, ((*(s)).r).left, ((*(s)).r).width, ((*(s)).r).height) };
        }
    }
    return rc;
}

// source line 1516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_s_param(mut inst: *mut msm_vidc_inst, mut s_parm: *mut v4l2_streamparm) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut timeperframe: *mut v4l2_fract = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_fract);
    let mut input_rate_q16: u32 = 0 as u32;
    let mut max_rate_q16: u32 = 0 as u32;
    let mut min_rate_q16: u32 = 0 as u32;
    let mut input_rate: u32 = 0 as u32;
    let mut default_rate: u32 = 0 as u32;
    let mut is_frame_rate: bool = false;
    '__lbl_exit: {
        '__lbl_reset_rate: {
            rc = (0 as i32);
            timeperframe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_fract);
            is_frame_rate = ((0 as i32)) != 0;
            if (((*(s_parm)).r#type) == ((((10 as i32)) as u32))) {
                timeperframe = (((&raw mut (((*(s_parm)).parm).output).timeperframe)) as *mut v4l2_fract);
                max_rate_q16 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((85 as i32)) as isize))).max) as u32);
                min_rate_q16 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((85 as i32)) as isize))).min) as u32);
                default_rate = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((85 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
                (((*(s_parm)).parm).output).capability = (((4096 as i32)) as u32);
            } else {
                timeperframe = (((&raw mut (((*(s_parm)).parm).capture).timeperframe)) as *mut v4l2_fract);
                is_frame_rate = ((1 as i32)) != 0;
                max_rate_q16 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).max) as u32);
                min_rate_q16 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).min) as u32);
                default_rate = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
                (((*(s_parm)).parm).capture).capability = (((4096 as i32)) as u32);
            }
            if (((!(((*(timeperframe)).denominator) != 0))) || ((!(((*(timeperframe)).numerator) != 0)))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %s, invalid rate, update with default\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_param\0".as_ptr()) as *const u8), v4l2_type_name((*(s_parm)).r#type)) };
                    }
                }
                if (!(((*(timeperframe)).numerator) != 0)) {
                    (*(timeperframe)).numerator = (((1 as i32)) as u32);
                }
                if (!(((*(timeperframe)).denominator) != 0)) {
                    (*(timeperframe)).denominator = default_rate;
                }
            }
            input_rate = { let __a: u32 = (*(timeperframe)).denominator; let __b: u32 = (*(timeperframe)).numerator; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if ((input_rate) > (((max_rate_q16) >> (((16 as i32)) as u32)))) {
                input_rate_q16 = max_rate_q16;
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %s, %s value %u limited to %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_param\0".as_ptr()) as *const u8), v4l2_type_name((*(s_parm)).r#type), (if (((is_frame_rate) as i32)) != 0 { ((b"frame rate\0".as_ptr()) as *mut u8) } else { ((b"operating rate\0".as_ptr()) as *mut u8) }), ((input_rate) << (((16 as i32)) as u32)), max_rate_q16) };
                    }
                }
            } else {
                if ((input_rate) < (((min_rate_q16) >> (((16 as i32)) as u32)))) {
                    input_rate_q16 = min_rate_q16;
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %s, %s value %u limited to %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_param\0".as_ptr()) as *const u8), v4l2_type_name((*(s_parm)).r#type), (if (((is_frame_rate) as i32)) != 0 { ((b"frame rate\0".as_ptr()) as *mut u8) } else { ((b"operating rate\0".as_ptr()) as *mut u8) }), ((input_rate) << (((16 as i32)) as u32)), min_rate_q16) };
                        }
                    }
                } else {
                    input_rate_q16 = ((input_rate) << (((16 as i32)) as u32));
                    { let __old = input_rate_q16; let __nv = (__old | ({ let __a: u32 = (*(timeperframe)).denominator; let __b: u32 = (*(timeperframe)).numerator; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })); input_rate_q16 = __nv; __nv };
                }
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %s, %s value %u.%u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_param\0".as_ptr()) as *const u8), v4l2_type_name((*(s_parm)).r#type), (if (((is_frame_rate) as i32)) != 0 { ((b"frame rate\0".as_ptr()) as *mut u8) } else { ((b"operating rate\0".as_ptr()) as *mut u8) }), ((input_rate_q16) >> (((16 as i32)) as u32)), ((input_rate_q16) & ((((65535 as i32)) as u32)))) };
                }
            }
            msm_vidc_update_cap_value(inst, (((if (((is_frame_rate) as i32)) != 0 { (84 as i32) } else { (85 as i32) })) as u32), ((input_rate_q16) as i64), ((b"msm_venc_s_param\0".as_ptr()) as *const u8));
            if (((((is_realtime_session(inst)) as i32)) != 0) && ((((((((*(s_parm)).r#type) == ((((10 as i32)) as u32)))) && ((((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) as i32)) != 0))) || ((((((*(s_parm)).r#type) == ((((9 as i32)) as u32)))) && ((((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) as i32)) != 0)))))) {
                rc = msm_vidc_check_core_mbps(inst);
                if (rc) != 0 {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported load\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_param\0".as_ptr()) as *const u8)) };
                        }
                    }
                    break '__lbl_reset_rate;
                }
            }
            if is_frame_rate {
                { let __lp = ((&raw mut ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((85 as i32)) as isize))).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
            }
            if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
                rc = venus_hfi_session_property(inst, (((50331916 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (input_rate_q16))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
                if (rc) != 0 {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to set frame rate to fw\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_param\0".as_ptr()) as *const u8)) };
                        }
                    }
                    break '__lbl_exit;
                }
                (*(inst)).auto_framerate = input_rate_q16;
            }
            return (0 as i32);
        } // label: reset_rate
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: setting rate %u failed, reset to %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_s_param\0".as_ptr()) as *const u8), ((input_rate_q16) >> (((16 as i32)) as u32)), default_rate) };
                }
            }
            msm_vidc_update_cap_value(inst, (((if (((is_frame_rate) as i32)) != 0 { (84 as i32) } else { (85 as i32) })) as u32), ((((default_rate) << (((16 as i32)) as u32))) as i64), ((b"msm_venc_s_param\0".as_ptr()) as *const u8));
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 1626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_g_param(mut inst: *mut msm_vidc_inst, mut s_parm: *mut v4l2_streamparm) -> i32 {
    let mut timeperframe: *mut v4l2_fract = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_fract);
    if (((*(s_parm)).r#type) == ((((10 as i32)) as u32))) {
        timeperframe = (((&raw mut (((*(s_parm)).parm).output).timeperframe)) as *mut v4l2_fract);
        (*(timeperframe)).numerator = (((1 as i32)) as u32);
        (*(timeperframe)).denominator = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((85 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
        (((*(s_parm)).parm).output).capability = (((4096 as i32)) as u32);
    } else {
        timeperframe = (((&raw mut (((*(s_parm)).parm).capture).timeperframe)) as *mut v4l2_fract);
        (*(timeperframe)).numerator = (((1 as i32)) as u32);
        (*(timeperframe)).denominator = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
        (((*(s_parm)).parm).capture).capability = (((4096 as i32)) as u32);
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %s, num %u denom %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_g_param\0".as_ptr()) as *const u8), v4l2_type_name((*(s_parm)).r#type), (*(timeperframe)).numerator, (*(timeperframe)).denominator) };
        }
    }
    return (0 as i32);
}

// source line 1651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_subscribe_event(mut inst: *mut msm_vidc_inst, mut sub: *const v4l2_event_subscription) -> i32 {
    let mut rc: i32 = (0 as i32);
    match (((*(sub)).r#type) as i128) {
        2 => '__kf_sw_1: {
            rc = v4l2_event_subscribe((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), sub, (((30 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const v4l2_subscribed_event_ops));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = v4l2_ctrl_subscribe_event((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), sub);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_subscribe_event\0".as_ptr()) as *const u8), (*(sub)).r#type, (*(sub)).id) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed, type %d id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_subscribe_event\0".as_ptr()) as *const u8), (*(sub)).r#type, (*(sub)).id) };
        }
    }
    return rc;
}

// source line 1674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_enum_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_fmtdesc) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut array: [u32; 32] = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: u32 = (0 as u32);
    if (((((*(f)).index) as u64)) >= ((32 as u64))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_venc_enum_fmt\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((*(f)).r#type) == ((((9 as i32)) as u32))) {
        let mut codecs: u32 = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((1 as i32)) as isize))).value) as u32);
        let mut idx: u32 = (0 as u32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= ((((31 as i32)) as u32)))) { break '__kf_loop_1; }
                if (((((codecs) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                    if ((((idx) as u64)) >= ((32 as u64))) {
                        break '__kf_loop_1;
                    }
                    if ((((((codecs) as u64)) & ((((1 as u64)) << ((i) as u32))))) == ((((8 as i32)) as u64))) {
                        continue '__kf_loop_1;
                    }
                    (*((((&raw mut (array))) as *mut u32)).wrapping_offset((idx) as isize)) = ((((((codecs) as u64)) & ((((1 as u64)) << ((i) as u32))))) as u32);
                    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                }
            }
        }
        if (!(((*((((&raw mut (array))) as *mut u32)).wrapping_offset(((*(f)).index) as isize))) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(f)).pixelformat = v4l2_codec_from_driver(inst, (*((((&raw mut (array))) as *mut u32)).wrapping_offset(((*(f)).index) as isize)), ((b"msm_venc_enum_fmt\0".as_ptr()) as *const u8));
        if (!(((*(f)).pixelformat) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(f)).flags = (((1 as i32)) as u32);
        sized_strscpy((((&raw mut (*(f)).description)) as *mut u8), ((b"codec\0".as_ptr()) as *const u8), (32 as u64));
    } else {
        if (((*(f)).r#type) == ((((10 as i32)) as u32))) {
            let mut formats: u32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).step_or_mask) as u32);
            let mut idx: u32 = (0 as u32);
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) <= ((((31 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (((((formats) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                        if ((((idx) as u64)) >= ((32 as u64))) {
                            break '__kf_loop_2;
                        }
                        (*((((&raw mut (array))) as *mut u32)).wrapping_offset((idx) as isize)) = ((((((formats) as u64)) & ((((1 as u64)) << ((i) as u32))))) as u32);
                        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                    }
                }
            }
            if (!(((*((((&raw mut (array))) as *mut u32)).wrapping_offset(((*(f)).index) as isize))) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(f)).pixelformat = v4l2_colorformat_from_driver(inst, (*((((&raw mut (array))) as *mut u32)).wrapping_offset(((*(f)).index) as isize)), ((b"msm_venc_enum_fmt\0".as_ptr()) as *const u8));
            if (!(((*(f)).pixelformat) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            sized_strscpy((((&raw mut (*(f)).description)) as *mut u8), ((b"colorformat\0".as_ptr()) as *const u8), (32 as u64));
        } else {
            if (((((*(f)).r#type) == ((((14 as i32)) as u32)))) || ((((*(f)).r#type) == ((((13 as i32)) as u32))))) {
                if (!(((*(f)).index) != 0)) {
                    (*(f)).pixelformat = v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_venc_enum_fmt\0".as_ptr()) as *const u8));
                    sized_strscpy((((&raw mut (*(f)).description)) as *mut u8), ((b"metadata\0".as_ptr()) as *const u8), (32 as u64));
                } else {
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    memset((((((&raw mut (*(f)).reserved)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (12u64));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: index %d, %s: %s, flags %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_enum_fmt\0".as_ptr()) as *const u8), (*(f)).index, (((&raw mut (*(f)).description)) as *mut u8), v4l2_pixelfmt_name(inst, (*(f)).pixelformat), (*(f)).flags) };
        }
    }
    return rc;
}

// source line 1746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_inst_init(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut colorformat: u32 = 0 as u32;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_venc_inst_init\0".as_ptr()) as *const u8)) };
        }
    }
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((33 as i32)) as isize))).value) != 0 {
        ((*(inst)).power).dcvs_mode = ((1 as i32)) != 0;
    }
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    (*(f)).r#type = (((9 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, (((320 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, (((240 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *mut u32, (875967048 as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).num_planes)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).bytesperline)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).field)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).colorspace)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).xfer_func)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).ycbcr_enc)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).quantization)) as *mut u8, (0 as u8));
    (((*(inst)).buffers).output).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).output).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).output).actual_count = (((((*(inst)).buffers).output).min_count).wrapping_add((((*(inst)).buffers).output).extra_count));
    (((*(inst)).buffers).output).size = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32);
    ((*(inst)).crop).left = { let __lp = ((&raw mut ((*(inst)).crop).top)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
    ((*(inst)).crop).width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    ((*(inst)).crop).height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    ((*(inst)).compose).left = { let __lp = ((&raw mut ((*(inst)).compose).top)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
    ((*(inst)).compose).width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    ((*(inst)).compose).height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((3 as i32)) as isize))) as *mut v4l2_format);
    (*(f)).r#type = (((13 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).dataformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_venc_inst_init\0".as_ptr()) as *const u8)));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).buffersize)) as *mut u32, (((16384 as i32)) as u32));
    (((*(inst)).buffers).output_meta).min_count = (0 as u32);
    (((*(inst)).buffers).output_meta).extra_count = (0 as u32);
    (((*(inst)).buffers).output_meta).actual_count = (0 as u32);
    (((*(inst)).buffers).output_meta).size = (0 as u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    (*(f)).r#type = (((10 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (1 as u32), ((b"msm_venc_inst_init\0".as_ptr()) as *const u8)));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, (((320 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, (((240 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).num_planes)) as *mut u8, (((1 as i32)) as u8));
    colorformat = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_venc_inst_init\0".as_ptr()) as *const u8));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).bytesperline)) as *mut u32, video_y_stride_bytes(colorformat, (((320 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).field)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).colorspace)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).xfer_func)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).ycbcr_enc)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).quantization)) as *mut u8, (0 as u8));
    (((*(inst)).buffers).input).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).input).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).input).actual_count = (((((*(inst)).buffers).input).min_count).wrapping_add((((*(inst)).buffers).input).extra_count));
    (((*(inst)).buffers).input).size = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((2 as i32)) as isize))) as *mut v4l2_format);
    (*(f)).r#type = (((14 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).dataformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_venc_inst_init\0".as_ptr()) as *const u8)));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).buffersize)) as *mut u32, (((16384 as i32)) as u32));
    (((*(inst)).buffers).input_meta).min_count = (0 as u32);
    (((*(inst)).buffers).input_meta).extra_count = (0 as u32);
    (((*(inst)).buffers).input_meta).actual_count = (0 as u32);
    (((*(inst)).buffers).input_meta).size = (0 as u32);
    (*(inst)).hfi_rc_type = (0 as u32);
    (*(inst)).hfi_layer_type = (((1 as i32)) as u32);
    rc = msm_venc_codec_change(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_venc_inst_deinit(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_ctrl_handler_deinit(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

