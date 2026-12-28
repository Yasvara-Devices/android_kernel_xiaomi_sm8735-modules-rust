// ===========================================================================
// LAYER 1: Module Core Logic — msm_vdec
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vdec.c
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
    pub static msm_vdec_internal_buffer_type: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (((7 as i32)) as u32);
__init[1] = (((9 as i32)) as u32);
__init[2] = (((10 as i32)) as u32);
__init[3] = (((11 as i32)) as u32);
__init[4] = (((15 as i32)) as u32);
__init } };
    pub static msm_vdec_output_internal_buffer_type: [u32; 1] = unsafe { { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((12 as i32)) as u32);
__init } };
}
use __globals::msm_vdec_internal_buffer_type;
use __globals::msm_vdec_output_internal_buffer_type;

// source line 44
unsafe extern "C" fn msm_vdec_codec_change(mut inst: *mut msm_vidc_inst, mut v4l2_codec: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut session_init: bool = false;
    '__lbl_exit: {
        rc = (0 as i32);
        session_init = ((0 as i32)) != 0;
        if (!(((*(inst)).codec) != 0)) {
            session_init = ((1 as i32)) != 0;
        }
        if ((((*(inst)).codec) != 0) && (((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32)) == (v4l2_codec)))) {
            return (0 as i32);
        }
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: codec changed from %s to %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_codec_change\0".as_ptr()) as *const u8), v4l2_pixelfmt_name(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32)), v4l2_pixelfmt_name(inst, v4l2_codec)) };
            }
        }
        (*(inst)).codec = v4l2_codec_to_driver(inst, v4l2_codec, ((b"msm_vdec_codec_change\0".as_ptr()) as *const u8));
        if (!(((*(inst)).codec) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid codec %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_codec_change\0".as_ptr()) as *const u8), v4l2_codec) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *mut u32, v4l2_codec);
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

// source line 91
unsafe extern "C" fn msm_vdec_set_bitstream_resolution(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut resolution: u32 = ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32)) << (((16 as i32)) as u32))) | (core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32)));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: width: %d height: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_bitstream_resolution\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32)) };
        }
    }
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).bitstream_resolution = resolution;
    rc = venus_hfi_session_property(inst, (((50331907 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((1 as i32)) as u32), (((((&raw mut (resolution))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_bitstream_resolution\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 118
unsafe extern "C" fn msm_vdec_set_linear_stride_scanline(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut stride_y: u32 = 0 as u32;
    let mut scanline_y: u32 = 0 as u32;
    let mut stride_uv: u32 = 0 as u32;
    let mut scanline_uv: u32 = 0 as u32;
    let mut payload: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut colorformat: u32 = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vdec_set_linear_stride_scanline\0".as_ptr()) as *const u8));
    if (!(is_linear_yuv_colorformat(colorformat))) {
        return (0 as i32);
    }
    stride_y = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).width)) as *const u32);
    scanline_y = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).height)) as *const u32);
    stride_uv = stride_y;
    scanline_uv = { let __a: u32 = scanline_y; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((stride_y) << (((16 as i32)) as u32))) | (scanline_y));
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((stride_uv) << (((16 as i32)) as u32))) | (scanline_uv));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: stride_y: %d scanline_y: %d stride_uv: %d, scanline_uv: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_linear_stride_scanline\0".as_ptr()) as *const u8), stride_y, scanline_y, stride_uv, scanline_uv) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331908 as i32)) as u32), (0 as u32), get_hfi_port(inst, (((1 as i32)) as u32)), (((3 as i32)) as u32), (((((&raw mut (payload))) as *mut [u32; 2])) as *mut core::ffi::c_void), (((8u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_linear_stride_scanline\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 157
unsafe extern "C" fn msm_vdec_set_ubwc_stride_scanline(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut stride_y: u32 = 0 as u32;
    let mut scanline_y: u32 = 0 as u32;
    let mut stride_uv: u32 = 0 as u32;
    let mut scanline_uv: u32 = 0 as u32;
    let mut meta_stride_y: u32 = 0 as u32;
    let mut meta_scanline_y: u32 = 0 as u32;
    let mut meta_stride_uv: u32 = 0 as u32;
    let mut meta_scanline_uv: u32 = 0 as u32;
    let mut payload: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut pix_fmt: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut colorformat: u32 = 0 as u32;
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    pix_fmt = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    colorformat = v4l2_colorformat_to_driver(inst, pix_fmt, ((b"msm_vdec_set_ubwc_stride_scanline\0".as_ptr()) as *const u8));
    if (((((*(inst)).codec) != ((((16 as i32)) as u32)))) || ((!(is_ubwc_colorformat(colorformat))))) {
        return (0 as i32);
    }
    stride_y = video_y_stride_bytes(colorformat, width);
    scanline_y = video_y_scanlines(colorformat, height);
    stride_uv = video_uv_stride_bytes(colorformat, width);
    scanline_uv = video_uv_scanlines(colorformat, height);
    meta_stride_y = video_y_meta_stride(colorformat, width);
    meta_scanline_y = video_y_meta_scanlines(colorformat, height);
    meta_stride_uv = video_uv_meta_stride(colorformat, width);
    meta_scanline_uv = video_uv_meta_scanlines(colorformat, height);
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((stride_y) << (((16 as i32)) as u32))) | (scanline_y));
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((stride_uv) << (((16 as i32)) as u32))) | (scanline_uv));
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((((meta_stride_y) << (((16 as i32)) as u32))) | (meta_scanline_y));
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((((meta_stride_uv) << (((16 as i32)) as u32))) | (meta_scanline_uv));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: stride_y: %d scanline_y: %d stride_uv: %d scanline_uv: %d meta_stride_y: %d meta_scanline_y: %d meta_stride_uv: %d, meta_scanline_uv: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_ubwc_stride_scanline\0".as_ptr()) as *const u8), stride_y, scanline_y, stride_uv, scanline_uv, meta_stride_y, meta_scanline_y, meta_stride_uv, meta_scanline_uv) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50332048 as i32)) as u32), (0 as u32), get_hfi_port(inst, (((1 as i32)) as u32)), (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((16 as u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_ubwc_stride_scanline\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 215
unsafe extern "C" fn msm_vdec_set_crop_offsets(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut left_offset: u32 = 0 as u32;
    let mut top_offset: u32 = 0 as u32;
    let mut right_offset: u32 = 0 as u32;
    let mut bottom_offset: u32 = 0 as u32;
    let mut payload: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    left_offset = ((*(inst)).crop).left;
    top_offset = ((*(inst)).crop).top;
    right_offset = ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32)).wrapping_sub(((*(inst)).crop).width));
    bottom_offset = ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32)).wrapping_sub(((*(inst)).crop).height));
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((left_offset) << (((16 as i32)) as u32))) | (top_offset));
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((right_offset) << (((16 as i32)) as u32))) | (bottom_offset));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: left_offset: %d top_offset: %d right_offset: %d bottom_offset: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_crop_offsets\0".as_ptr()) as *const u8), left_offset, top_offset, right_offset, bottom_offset) };
        }
    }
    (*((((&raw mut ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).crop_offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).crop_offsets)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    rc = venus_hfi_session_property(inst, (((50331909 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((13 as i32)) as u32), (((((&raw mut (payload))) as *mut [u32; 2])) as *mut core::ffi::c_void), (((8u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_crop_offsets\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 251
unsafe extern "C" fn msm_vdec_set_bit_depth(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pix_fmt: u32 = 0 as u32;
    let mut bitdepth: u32 = (((524296 as i32)) as u32);
    let mut colorformat: u32 = 0 as u32;
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_bit_depth\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pix_fmt = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32);
    colorformat = v4l2_colorformat_to_driver(inst, pix_fmt, ((b"msm_vdec_set_bit_depth\0".as_ptr()) as *const u8));
    if is_10bit_colorformat(colorformat) {
        bitdepth = (((655370 as i32)) as u32);
    }
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).bit_depth = bitdepth;
    msm_vidc_update_cap_value(inst, (((156 as i32)) as u32), ((bitdepth) as i64), ((b"msm_vdec_set_bit_depth\0".as_ptr()) as *const u8));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: bit depth: %#x\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_bit_depth\0".as_ptr()) as *const u8), bitdepth) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331919 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((1 as i32)) as u32), (((((&raw mut (bitdepth))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_bit_depth\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 316
unsafe extern "C" fn msm_vdec_set_coded_frames(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut coded_frames: u32 = (0 as u32);
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_coded_frames\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) == ((0 as i64))) {
        coded_frames = (((1 as i32)) as u32);
    }
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).coded_frames = coded_frames;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: coded frames: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_coded_frames\0".as_ptr()) as *const u8), coded_frames) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331936 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((1 as i32)) as u32), (((((&raw mut (coded_frames))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_coded_frames\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 347
unsafe extern "C" fn msm_vdec_set_min_output_count(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut min_output: u32 = 0 as u32;
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_min_output_count\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    min_output = (((*(inst)).buffers).output).min_count;
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).fw_min_count = min_output;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: firmware min output count: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_min_output_count\0".as_ptr()) as *const u8), min_output) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331940 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((1 as i32)) as u32), (((((&raw mut (min_output))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_min_output_count\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 376
unsafe extern "C" fn msm_vdec_set_picture_order_count(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut poc: u32 = (0 as u32);
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_picture_order_count\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).pic_order_cnt = poc;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: picture order count: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_picture_order_count\0".as_ptr()) as *const u8), poc) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331944 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((1 as i32)) as u32), (((((&raw mut (poc))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_picture_order_count\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 404
unsafe extern "C" fn msm_vdec_set_max_num_reorder_frames(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut reorder_frames: u32 = (0 as u32);
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_max_num_reorder_frames\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    reorder_frames = ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).max_num_reorder_frames;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: max reorder frames count: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_max_num_reorder_frames\0".as_ptr()) as *const u8), reorder_frames) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331943 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((1 as i32)) as u32), (((((&raw mut (reorder_frames))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_max_num_reorder_frames\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 432
unsafe extern "C" fn msm_vdec_set_colorspace(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut primaries: u32 = (0 as u32);
    let mut matrix_coeff: u32 = (((3 as i32)) as u32);
    let mut transfer_char: u32 = (0 as u32);
    let mut full_range: u32 = (0 as u32);
    let mut colour_description_present_flag: u32 = (0 as u32);
    let mut video_signal_type_present_flag: u32 = (0 as u32);
    let mut color_info: u32 = (0 as u32);
    let mut video_format: u32 = (((5 as i32)) as u32);
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_colorspace\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
        return (0 as i32);
    }
    if ((((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).colorspace)) as *const u32)) != ((0 as u32)))) || (((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).ycbcr_enc)) as *const u8)) as i32)) != ((0 as i32)))))) || (((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).xfer_func)) as *const u8)) as i32)) != ((0 as i32))))) {
        colour_description_present_flag = (((1 as i32)) as u32);
        video_signal_type_present_flag = (((1 as i32)) as u32);
        primaries = v4l2_color_primaries_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).colorspace)) as *const u32), ((b"msm_vdec_set_colorspace\0".as_ptr()) as *const u8));
        matrix_coeff = v4l2_matrix_coeff_to_driver(inst, ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).ycbcr_enc)) as *const u8)) as u32), ((b"msm_vdec_set_colorspace\0".as_ptr()) as *const u8));
        transfer_char = v4l2_transfer_char_to_driver(inst, ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).xfer_func)) as *const u8)) as u32), ((b"msm_vdec_set_colorspace\0".as_ptr()) as *const u8));
    }
    if ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).quantization)) as *const u8)) as i32)) != ((0 as i32))) {
        video_signal_type_present_flag = (((1 as i32)) as u32);
        full_range = (((if ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).quantization)) as *const u8)) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u32);
    }
    color_info = ((((((((((((((matrix_coeff) & ((((255 as i32)) as u32)))) | (((((transfer_char) << (((8 as i32)) as u32))) & ((((65280 as i32)) as u32)))))) | (((((primaries) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32)))))) | (((((colour_description_present_flag) << (((24 as i32)) as u32))) & ((((16777216 as i32)) as u32)))))) | (((((full_range) << (((25 as i32)) as u32))) & ((((33554432 as i32)) as u32)))))) | (((((video_format) << (((26 as i32)) as u32))) & ((((469762048 as i32)) as u32)))))) | (((((video_signal_type_present_flag) << (((29 as i32)) as u32))) & ((((536870912 as i32)) as u32)))));
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).color_info = color_info;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: color info: %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_colorspace\0".as_ptr()) as *const u8), color_info) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331989 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((10 as i32)) as u32), (((((&raw mut (color_info))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_colorspace\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 498
unsafe extern "C" fn msm_vdec_set_profile(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut profile: u32 = 0 as u32;
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_profile\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    profile = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) as u32);
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).profile = profile;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: profile: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_profile\0".as_ptr()) as *const u8), profile) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331911 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((9 as i32)) as u32), (((((&raw mut (profile))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_profile\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 527
unsafe extern "C" fn msm_vdec_set_level(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut level: u32 = 0 as u32;
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_level\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    level = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((138 as i32)) as isize))).value) as u32);
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).level = level;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: level: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_level\0".as_ptr()) as *const u8), level) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331912 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((9 as i32)) as u32), (((((&raw mut (level))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_level\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 556
unsafe extern "C" fn msm_vdec_set_tier(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut tier: u32 = 0 as u32;
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_tier\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    tier = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((139 as i32)) as isize))).value) as u32);
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).tier = tier;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: tier: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_tier\0".as_ptr()) as *const u8), tier) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331913 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((9 as i32)) as u32), (((((&raw mut (tier))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_tier\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 585
unsafe extern "C" fn msm_vdec_set_av1_film_grain_present(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut fg_present: u32 = 0 as u32;
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_av1_film_grain_present\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).av1_film_grain_present = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((168 as i32)) as isize))).value) as u32);
    fg_present = ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).av1_film_grain_present;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: film grain present: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_av1_film_grain_present\0".as_ptr()) as *const u8), fg_present) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50332032 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((9 as i32)) as u32), (((((&raw mut (fg_present))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_av1_film_grain_present\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 615
unsafe extern "C" fn msm_vdec_set_av1_superblock_enabled(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sb_enabled: u32 = 0 as u32;
    if ((((port) != ((0 as u32)))) && (((port) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_av1_superblock_enabled\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).av1_super_block_enabled = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((169 as i32)) as isize))).value) as u32);
    sb_enabled = ((*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize))).av1_super_block_enabled;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: super block enabled: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_av1_superblock_enabled\0".as_ptr()) as *const u8), sb_enabled) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50332033 as i32)) as u32), (0 as u32), get_hfi_port(inst, port), (((9 as i32)) as u32), (((((&raw mut (sb_enabled))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_av1_superblock_enabled\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 645
unsafe extern "C" fn msm_vdec_set_opb_enable(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut opb_enable: u32 = (0 as u32);
    if (((*(inst)).codec) != ((((16 as i32)) as u32))) {
        return (0 as i32);
    }
    if is_split_mode_enabled(inst) {
        opb_enable = (((1 as i32)) as u32);
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: OPB enable: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_opb_enable\0".as_ptr()) as *const u8), opb_enable) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50332036 as i32)) as u32), (0 as u32), get_hfi_port(inst, (((1 as i32)) as u32)), (((1 as i32)) as u32), (((((&raw mut (opb_enable))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_opb_enable\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 672
unsafe extern "C" fn msm_vdec_set_colorformat(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pixelformat: u32 = 0 as u32;
    let mut colorformat: u32 = 0 as u32;
    let mut hfi_colorformat: u32 = 0 as u32;
    pixelformat = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32);
    colorformat = v4l2_colorformat_to_driver(inst, pixelformat, ((b"msm_vdec_set_colorformat\0".as_ptr()) as *const u8));
    hfi_colorformat = get_hfi_colorformat(inst, colorformat);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: hfi colorformat: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_colorformat\0".as_ptr()) as *const u8), hfi_colorformat) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50331905 as i32)) as u32), (0 as u32), get_hfi_port(inst, (((1 as i32)) as u32)), (((1 as i32)) as u32), (((((&raw mut (hfi_colorformat))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_colorformat\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 699
unsafe extern "C" fn msm_vdec_set_output_properties(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vdec_set_opb_enable(inst);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vdec_set_colorformat(inst);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vdec_set_linear_stride_scanline(inst);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vdec_set_ubwc_stride_scanline(inst);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vidc_set_session_priority(((inst) as *mut core::ffi::c_void), (((164 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 726
unsafe extern "C" fn msm_vdec_check_outbuf_fence_allowed(mut inst: *mut msm_vidc_inst) -> bool {
    let mut reorder_count: u32 = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((154 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
    if (((((*(inst)).codec) == ((((4 as i32)) as u32)))) || ((((*(inst)).codec) == ((((16 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    if ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) == ((((1 as i32)) as i64)))) || ((((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((48 as i32)) as isize))).value) != 0))) && ((reorder_count) != 0)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: outbuf tx fence is unsupported for coded frames %lld or output order %lld and reorder frames %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_check_outbuf_fence_allowed\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value, ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((48 as i32)) as isize))).value, ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((154 as i32)) as isize))).value) >> (((16 as i32)) as u32))) };
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_get_input_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_get_internal_buffers(inst, (*((((&raw const (msm_vdec_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 761
unsafe extern "C" fn msm_vdec_get_output_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_get_internal_buffers(inst, (((12 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 772
unsafe extern "C" fn msm_vdec_destroy_internal_buffers(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut internal_buf_type: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut i: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    if ((port) == ((0 as u32))) {
        internal_buf_type = (((&raw const (msm_vdec_internal_buffer_type))) as *const u32);
        len = (((5 as u64)) as u32);
    } else {
        internal_buf_type = (((&raw const (msm_vdec_output_internal_buffer_type))) as *const u32);
        len = (((1 as u64)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            buffers = msm_vidc_get_buffers(inst, (*(internal_buf_type).wrapping_offset((i) as isize)), ((b"msm_vdec_destroy_internal_buffers\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            if (*(buffers)).reuse {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: reuse enabled for %s\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_destroy_internal_buffers\0".as_ptr()) as *const u8), buf_name((*(internal_buf_type).wrapping_offset((i) as isize)))) };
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
                    if ((((*(buf)).attr) & ((((8 as i32)) as u32)))) != 0 {
                        continue '__kf_loop_2;
                    }
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: destroying internal buffer: type %d idx %d fd %d addr %#llx size %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_destroy_internal_buffers\0".as_ptr()) as *const u8), (*(buf)).r#type, (*(buf)).index, (*(buf)).fd, (*(buf)).device_addr, (*(buf)).buffer_size) };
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

// source line 822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_create_input_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_create_internal_buffers(inst, (*((((&raw const (msm_vdec_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 836
unsafe extern "C" fn msm_vdec_create_output_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_create_internal_buffers(inst, (((12 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_queue_input_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_queue_internal_buffers(inst, (*((((&raw const (msm_vdec_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 861
unsafe extern "C" fn msm_vdec_queue_output_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_queue_internal_buffers(inst, (((12 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_release_input_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_release_input_internal_buffers\0".as_ptr()) as *const u8)) };
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            rc = msm_vidc_release_internal_buffers(inst, (*((((&raw const (msm_vdec_internal_buffer_type))) as *const u32)).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 888
unsafe extern "C" fn msm_vdec_subscribe_input_port_settings_change(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut payload: [u32; 32] = core::mem::zeroed::<[u32; 32]>();
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut subscribe_psc_size: u32 = 0 as u32;
    let mut psc: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    static prop_type_handle_arr: [msm_vdec_prop_type_handle; 13] = unsafe { { let mut __init: [msm_vdec_prop_type_handle; 13] = core::mem::zeroed();
__init[0].r#type = (((50331907 as i32)) as u32);
__init[0].handle = Some(msm_vdec_set_bitstream_resolution);
__init[1].r#type = (((50331909 as i32)) as u32);
__init[1].handle = Some(msm_vdec_set_crop_offsets);
__init[2].r#type = (((50331919 as i32)) as u32);
__init[2].handle = Some(msm_vdec_set_bit_depth);
__init[3].r#type = (((50331936 as i32)) as u32);
__init[3].handle = Some(msm_vdec_set_coded_frames);
__init[4].r#type = (((50331940 as i32)) as u32);
__init[4].handle = Some(msm_vdec_set_min_output_count);
__init[5].r#type = (((50331944 as i32)) as u32);
__init[5].handle = Some(msm_vdec_set_picture_order_count);
__init[6].r#type = (((50331943 as i32)) as u32);
__init[6].handle = Some(msm_vdec_set_max_num_reorder_frames);
__init[7].r#type = (((50331989 as i32)) as u32);
__init[7].handle = Some(msm_vdec_set_colorspace);
__init[8].r#type = (((50331911 as i32)) as u32);
__init[8].handle = Some(msm_vdec_set_profile);
__init[9].r#type = (((50331912 as i32)) as u32);
__init[9].handle = Some(msm_vdec_set_level);
__init[10].r#type = (((50331913 as i32)) as u32);
__init[10].handle = Some(msm_vdec_set_tier);
__init[11].r#type = (((50332032 as i32)) as u32);
__init[11].handle = Some(msm_vdec_set_av1_film_grain_present);
__init[12].r#type = (((50332033 as i32)) as u32);
__init[12].handle = Some(msm_vdec_set_av1_superblock_enabled);
__init } };
    '__lbl_exit: {
        rc = (0 as i32);
        payload = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_input_port_settings_change\0".as_ptr()) as *const u8)) };
            }
        }
        core = (((*(inst)).core) as *mut msm_vidc_core);
        (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
        if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
            subscribe_psc_size = ((*((*(core)).platform)).data).psc_avc_tbl_size;
            psc = ((*((*(core)).platform)).data).psc_avc_tbl;
        } else {
            if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
                subscribe_psc_size = ((*((*(core)).platform)).data).psc_hevc_tbl_size;
                psc = ((*((*(core)).platform)).data).psc_hevc_tbl;
            } else {
                if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
                    subscribe_psc_size = ((*((*(core)).platform)).data).psc_vp9_tbl_size;
                    psc = ((*((*(core)).platform)).data).psc_vp9_tbl;
                } else {
                    if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                        subscribe_psc_size = ((*((*(core)).platform)).data).psc_av1_tbl_size;
                        psc = ((*((*(core)).platform)).data).psc_av1_tbl;
                    } else {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported codec: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_input_port_settings_change\0".as_ptr()) as *const u8), (*(inst)).codec) };
                            }
                        }
                        psc = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
        if (((!(!(psc).is_null()))) || ((!((subscribe_psc_size) != 0)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_input_port_settings_change\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (subscribe_psc_size))) { break '__kf_loop_1; }
                (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize)) = (*(psc).wrapping_offset((i) as isize));
            }
        }
        rc = msm_vidc_session_command(inst, (((16777227 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((subscribe_psc_size).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32), ((b"msm_vdec_subscribe_input_port_settings_change\0".as_ptr()) as *const u8));
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (subscribe_psc_size))) { break '__kf_loop_2; }
                {
                    j = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u64)) < ((13 as u64)))) { break '__kf_loop_3; }
                        if ((((*((((&raw const (prop_type_handle_arr))) as *const msm_vdec_prop_type_handle)).wrapping_offset((j) as isize))).r#type) == ((*(psc).wrapping_offset((i) as isize)))) {
                            rc = ((((*((((&raw const (prop_type_handle_arr))) as *const msm_vdec_prop_type_handle)).wrapping_offset((j) as isize))).handle).unwrap_unchecked())(inst, port);
                            if (rc) != 0 {
                                break '__lbl_exit;
                            }
                            break '__kf_loop_3;
                        }
                    }
                }
                if ((((j) as u64)) == ((13 as u64))) {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unknown property %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_input_port_settings_change\0".as_ptr()) as *const u8), (*(psc).wrapping_offset((i) as isize))) };
                    }
                }
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 972
unsafe extern "C" fn msm_vdec_subscribe_property(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut payload: [u32; 32] = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut allow: bool = ((0 as i32)) != 0;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut subscribe_prop_size: u32 = 0 as u32;
    let mut subcribe_prop: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_property\0".as_ptr()) as *const u8)) };
        }
    }
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
    if ((port) == ((0 as u32))) {
        if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
            subscribe_prop_size = ((*((*(core)).platform)).data).dec_input_prop_size_avc;
            subcribe_prop = ((*((*(core)).platform)).data).dec_input_prop_avc;
        } else {
            if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
                subscribe_prop_size = ((*((*(core)).platform)).data).dec_input_prop_size_hevc;
                subcribe_prop = ((*((*(core)).platform)).data).dec_input_prop_hevc;
            } else {
                if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
                    subscribe_prop_size = ((*((*(core)).platform)).data).dec_input_prop_size_vp9;
                    subcribe_prop = ((*((*(core)).platform)).data).dec_input_prop_vp9;
                } else {
                    if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                        subscribe_prop_size = ((*((*(core)).platform)).data).dec_input_prop_size_av1;
                        subcribe_prop = ((*((*(core)).platform)).data).dec_input_prop_av1;
                    } else {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported codec: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_property\0".as_ptr()) as *const u8), (*(inst)).codec) };
                            }
                        }
                        subcribe_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (subscribe_prop_size))) { break '__kf_loop_1; }
                allow = msm_vidc_allow_property(inst, (*(subcribe_prop).wrapping_offset((i) as isize)));
                if allow {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)) = (*(subcribe_prop).wrapping_offset((i) as isize));
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
                if (((*(subcribe_prop).wrapping_offset((i) as isize))) == ((((50332026 as i32)) as u32))) {
                    (*(inst)).input_dpb_list_enabled = ((1 as i32)) != 0;
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: DPB_LIST suscribed on input port\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_property\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
        }
    } else {
        if ((port) == ((((1 as i32)) as u32))) {
            if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
                subscribe_prop_size = ((*((*(core)).platform)).data).dec_output_prop_size_avc;
                subcribe_prop = ((*((*(core)).platform)).data).dec_output_prop_avc;
            } else {
                if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
                    subscribe_prop_size = ((*((*(core)).platform)).data).dec_output_prop_size_hevc;
                    subcribe_prop = ((*((*(core)).platform)).data).dec_output_prop_hevc;
                } else {
                    if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
                        subscribe_prop_size = ((*((*(core)).platform)).data).dec_output_prop_size_vp9;
                        subcribe_prop = ((*((*(core)).platform)).data).dec_output_prop_vp9;
                    } else {
                        if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                            subscribe_prop_size = ((*((*(core)).platform)).data).dec_output_prop_size_av1;
                            subcribe_prop = ((*((*(core)).platform)).data).dec_output_prop_av1;
                        } else {
                            {
                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported codec: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_property\0".as_ptr()) as *const u8), (*(inst)).codec) };
                                }
                            }
                            subcribe_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (subscribe_prop_size))) { break '__kf_loop_2; }
                    allow = msm_vidc_allow_property(inst, (*(subcribe_prop).wrapping_offset((i) as isize)));
                    if allow {
                        (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)) = (*(subcribe_prop).wrapping_offset((i) as isize));
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                    if (((*(subcribe_prop).wrapping_offset((i) as isize))) == ((((50332026 as i32)) as u32))) {
                        (*(inst)).output_dpb_list_enabled = ((1 as i32)) != 0;
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: DPB_LIST suscribed on output port\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_property\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_property\0".as_ptr()) as *const u8), port) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = msm_vidc_session_command(inst, (((16777227 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32), ((b"msm_vdec_subscribe_property\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_subscribe_metadata(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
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
_printk(((b"\x016msm_vidc: %4s: %s: %s() port %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_metadata\0".as_ptr()) as *const u8), port) };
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
                if (((((is_meta_rx_inp_enabled(inst, i)) as i32)) != 0) && ((((msm_vidc_allow_metadata_subscription(inst, i, port)) as i32)) != 0)) {
                    if ((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)) >= ((32 as u64))) {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: input metadatas (%d) exceeded limit (%lu)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_metadata\0".as_ptr()) as *const u8), count, (32 as u64)) };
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
                    if (((((is_meta_rx_out_enabled(inst, i)) as i32)) != 0) && ((((msm_vidc_allow_metadata_subscription(inst, i, port)) as i32)) != 0)) {
                        if ((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)) >= ((32 as u64))) {
                            {
                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: input metadatas (%d) exceeded limit (%lu)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_metadata\0".as_ptr()) as *const u8), count, (32 as u64)) };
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
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_metadata\0".as_ptr()) as *const u8), port) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = msm_vidc_session_command(inst, (((16777227 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32), ((b"msm_vdec_subscribe_metadata\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1127
unsafe extern "C" fn msm_vdec_set_delivery_mode_metadata(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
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
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_delivery_mode_metadata\0".as_ptr()) as *const u8)) };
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
_printk(((b"\x016msm_vidc: %4s: %s: %s: input metadatas (%d) exceeded limit (%lu)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_delivery_mode_metadata\0".as_ptr()) as *const u8), count, (32 as u64)) };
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
                    if (((((is_meta_tx_out_enabled(inst, i)) as i32)) != 0) && ((((msm_vidc_allow_metadata_delivery(inst, i, port)) as i32)) != 0)) {
                        if ((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)) >= ((32 as u64))) {
                            {
                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: input metadatas (%d) exceeded limit (%lu)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_delivery_mode_metadata\0".as_ptr()) as *const u8), count, (32 as u64)) };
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
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_delivery_mode_metadata\0".as_ptr()) as *const u8), port) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = msm_vidc_session_command(inst, (((16777226 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32), ((b"msm_vdec_set_delivery_mode_metadata\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1184
unsafe extern "C" fn msm_vdec_set_delivery_mode_property(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut payload: [u32; 32] = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    static property_output_list: [u32; 1] = unsafe { { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((7 as i32)) as u32);
__init } };
    static property_input_list: [u32; 0] = unsafe { [0 as u32; 0] };
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s() port %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_delivery_mode_property\0".as_ptr()) as *const u8), port) };
        }
    }
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
    if ((port) == ((0 as u32))) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((0 as u64)))) { break '__kf_loop_1; }
                if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*((((&raw const (property_input_list))) as *const u32)).wrapping_offset((i) as isize))) as isize))).value) != 0 {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)) = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*((((&raw const (property_input_list))) as *const u32)).wrapping_offset((i) as isize))) as isize))).hfi_id;
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        }
    } else {
        if ((port) == ((((1 as i32)) as u32))) {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_2; }
                    if (((*((((&raw const (property_output_list))) as *const u32)).wrapping_offset((i) as isize))) == ((((7 as i32)) as u32))) {
                        if is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32)) {
                            (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __nv }) as isize)) = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*((((&raw const (property_output_list))) as *const u32)).wrapping_offset((i) as isize))) as isize))).hfi_id;
                        }
                        continue '__kf_loop_2;
                    }
                    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*((((&raw const (property_output_list))) as *const u32)).wrapping_offset((i) as isize))) as isize))).value) != 0 {
                        (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)) = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*((((&raw const (property_output_list))) as *const u32)).wrapping_offset((i) as isize))) as isize))).hfi_id;
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_delivery_mode_property\0".as_ptr()) as *const u8), port) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = msm_vidc_session_command(inst, (((16777226 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((count).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32), ((b"msm_vdec_set_delivery_mode_property\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_init_input_subcr_params(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut subsc_params: *mut msm_vidc_subscription_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_subscription_params);
    let mut left_offset: u32 = 0 as u32;
    let mut top_offset: u32 = 0 as u32;
    let mut right_offset: u32 = 0 as u32;
    let mut bottom_offset: u32 = 0 as u32;
    let mut primaries: u32 = 0 as u32;
    let mut matrix_coeff: u32 = 0 as u32;
    let mut transfer_char: u32 = 0 as u32;
    let mut full_range: u32 = (0 as u32);
    let mut video_format: u32 = (0 as u32);
    let mut colour_description_present_flag: u32 = (0 as u32);
    let mut video_signal_type_present_flag: u32 = (0 as u32);
    subsc_params = (((((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_subscription_params);
    (*(subsc_params)).bitstream_resolution = ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32)) << (((16 as i32)) as u32))) | (core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32)));
    left_offset = ((*(inst)).crop).left;
    top_offset = ((*(inst)).crop).top;
    right_offset = ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32)).wrapping_sub(((*(inst)).crop).width));
    bottom_offset = ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32)).wrapping_sub(((*(inst)).crop).height));
    (*((((&raw mut (*(subsc_params)).crop_offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((left_offset) << (((16 as i32)) as u32))) | (top_offset));
    (*((((&raw mut (*(subsc_params)).crop_offsets)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((right_offset) << (((16 as i32)) as u32))) | (bottom_offset));
    (*(subsc_params)).fw_min_count = (((*(inst)).buffers).output).min_count;
    primaries = v4l2_color_primaries_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).colorspace)) as *const u32), ((b"msm_vdec_init_input_subcr_params\0".as_ptr()) as *const u8));
    matrix_coeff = v4l2_matrix_coeff_to_driver(inst, ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).ycbcr_enc)) as *const u8)) as u32), ((b"msm_vdec_init_input_subcr_params\0".as_ptr()) as *const u8));
    transfer_char = v4l2_transfer_char_to_driver(inst, ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).xfer_func)) as *const u8)) as u32), ((b"msm_vdec_init_input_subcr_params\0".as_ptr()) as *const u8));
    full_range = (((if ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).quantization)) as *const u8)) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u32);
    (*(subsc_params)).color_info = ((((((((((((((matrix_coeff) & ((((255 as i32)) as u32)))) | (((((transfer_char) << (((8 as i32)) as u32))) & ((((65280 as i32)) as u32)))))) | (((((primaries) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32)))))) | (((((colour_description_present_flag) << (((24 as i32)) as u32))) & ((((16777216 as i32)) as u32)))))) | (((((full_range) << (((25 as i32)) as u32))) & ((((33554432 as i32)) as u32)))))) | (((((video_format) << (((26 as i32)) as u32))) & ((((469762048 as i32)) as u32)))))) | (((((video_signal_type_present_flag) << (((29 as i32)) as u32))) & ((((536870912 as i32)) as u32)))));
    (*(subsc_params)).profile = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) as u32);
    (*(subsc_params)).level = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((138 as i32)) as isize))).value) as u32);
    (*(subsc_params)).tier = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((139 as i32)) as isize))).value) as u32);
    (*(subsc_params)).pic_order_cnt = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((153 as i32)) as isize))).value) as u32);
    (*(subsc_params)).max_num_reorder_frames = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((154 as i32)) as isize))).value) as u32);
    (*(subsc_params)).bit_depth = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((156 as i32)) as isize))).value) as u32);
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) == ((0 as i64))) {
        (*(subsc_params)).coded_frames = (((1 as i32)) as u32);
    } else {
        (*(subsc_params)).coded_frames = (0 as u32);
    }
    return (0 as i32);
}

// source line 1308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_set_num_comv(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut num_comv: u32 = (0 as u32);
    num_comv = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((178 as i32)) as isize))).value) as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: num COMV: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_num_comv\0".as_ptr()) as *const u8), num_comv) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50332051 as i32)) as u32), (0 as u32), get_hfi_port(inst, (0 as u32)), (((1 as i32)) as u32), (((((&raw mut (num_comv))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_set_num_comv\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 1330
unsafe extern "C" fn msm_vdec_read_input_subcr_params(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut subsc_params: msm_vidc_subscription_params = core::mem::zeroed::<msm_vidc_subscription_params>();
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut primaries: u32 = 0 as u32;
    let mut matrix_coeff: u32 = 0 as u32;
    let mut transfer_char: u32 = 0 as u32;
    let mut full_range: u32 = (0 as u32);
    let mut colour_description_present_flag: u32 = (0 as u32);
    let mut video_signal_type_present_flag: u32 = (0 as u32);
    let mut output_fmt: u32 = 0 as u32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    subsc_params = (*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset(((0 as i32)) as isize));
    width = (((((subsc_params).bitstream_resolution) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
    height = (((subsc_params).bitstream_resolution) & ((((65535 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *mut u32, width);
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *mut u32, height);
    output_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).width)) as *mut u32, video_y_stride_pix(output_fmt, width));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).height)) as *mut u32, video_y_scanlines(output_fmt, height));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).bytesperline)) as *mut u32, video_y_stride_bytes(output_fmt, width));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32));
    matrix_coeff = (((subsc_params).color_info) & ((((255 as i32)) as u32)));
    transfer_char = (((((subsc_params).color_info) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    primaries = (((((subsc_params).color_info) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32));
    colour_description_present_flag = (((((subsc_params).color_info) & ((((16777216 as i32)) as u32)))) >> (((24 as i32)) as u32));
    full_range = (((((subsc_params).color_info) & ((((33554432 as i32)) as u32)))) >> (((25 as i32)) as u32));
    video_signal_type_present_flag = (((((subsc_params).color_info) & ((((536870912 as i32)) as u32)))) >> (((29 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).colorspace)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).xfer_func)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).ycbcr_enc)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).quantization)) as *mut u8, (0 as u8));
    if (video_signal_type_present_flag) != 0 {
        core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).quantization)) as *mut u8, (((if (full_range) != 0 { (1 as i32) } else { (2 as i32) })) as u8));
        if (colour_description_present_flag) != 0 {
            core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).colorspace)) as *mut u32, v4l2_color_primaries_from_driver(inst, primaries, ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8)));
            core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).xfer_func)) as *mut u8, ((v4l2_transfer_char_from_driver(inst, transfer_char, ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8))) as u8));
            core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).ycbcr_enc)) as *mut u8, ((v4l2_matrix_coeff_from_driver(inst, matrix_coeff, ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8))) as u8));
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: color description flag is not present\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8)) };
                }
            }
        }
    } else {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: video_signal type is not present\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8)) };
            }
        }
    }
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).colorspace)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).colorspace)) as *const u32));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).xfer_func)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).xfer_func)) as *const u8));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).ycbcr_enc)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).ycbcr_enc)) as *const u8));
    core::ptr::write_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).quantization)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).quantization)) as *const u8));
    ((*(inst)).crop).top = (((*((((&raw mut (subsc_params).crop_offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)));
    ((*(inst)).crop).left = (((((*((((&raw mut (subsc_params).crop_offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
    ((*(inst)).crop).height = ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32)).wrapping_sub((((*((((&raw mut (subsc_params).crop_offsets)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((65535 as i32)) as u32)))))).wrapping_sub(((*(inst)).crop).top));
    ((*(inst)).crop).width = ((((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32)).wrapping_sub((((((*((((&raw mut (subsc_params).crop_offsets)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))))).wrapping_sub(((*(inst)).crop).left));
    msm_vidc_update_cap_value(inst, (((58 as i32)) as u32), (((subsc_params).profile) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    msm_vidc_update_cap_value(inst, (((138 as i32)) as u32), (((subsc_params).level) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    msm_vidc_update_cap_value(inst, (((139 as i32)) as u32), (((subsc_params).tier) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    msm_vidc_update_cap_value(inst, (((153 as i32)) as u32), (((subsc_params).pic_order_cnt) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    msm_vidc_update_cap_value(inst, (((154 as i32)) as u32), (((subsc_params).max_num_reorder_frames) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    if (((subsc_params).bit_depth) == ((((524296 as i32)) as u32))) {
        msm_vidc_update_cap_value(inst, (((156 as i32)) as u32), (((524296 as i32)) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    } else {
        msm_vidc_update_cap_value(inst, (((156 as i32)) as u32), (((655370 as i32)) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    }
    if ((((subsc_params).coded_frames) & ((((1 as i32)) as u32)))) != 0 {
        msm_vidc_update_cap_value(inst, (((155 as i32)) as u32), (0 as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    } else {
        msm_vidc_update_cap_value(inst, (((155 as i32)) as u32), (((1 as i32)) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    }
    if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
        msm_vidc_update_cap_value(inst, (((168 as i32)) as u32), (((subsc_params).av1_film_grain_present) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
        msm_vidc_update_cap_value(inst, (((169 as i32)) as u32), (((subsc_params).av1_super_block_enabled) as i64), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
    }
    (*(inst)).fw_min_count = (subsc_params).fw_min_count;
    (((*(inst)).buffers).output).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).output).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).output_meta).min_count = (((*(inst)).buffers).output).min_count;
    (((*(inst)).buffers).output_meta).extra_count = (((*(inst)).buffers).output).extra_count;
    if (((((is_thumbnail_session(inst)) as i32)) != 0) && ((((*(inst)).codec) != ((((4 as i32)) as u32))))) {
        if (((((*(inst)).buffers).output).min_count) != ((((1 as i32)) as u32))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid min count %d in thumbnail case\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8), (((*(inst)).buffers).output).min_count) };
                }
            }
            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vdec_read_input_subcr_params\0".as_ptr()) as *const u8));
        }
    }
    return (0 as i32);
}

// source line 1457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_input_port_settings_change(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: u32 = (0 as u32);
    let mut event: v4l2_event = { let mut __init: v4l2_event = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
    if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: input port not streaming\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_input_port_settings_change\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    rc = ((msm_vdec_read_input_subcr_params(inst)) as u32);
    if (rc) != 0 {
        return ((rc) as i32);
    }
    (event).r#type = (((5 as i32)) as u32);
    (((event).u).src_change).changes = (((1 as i32)) as u32);
    v4l2_event_queue_fh((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), (((((&raw mut (event))) as *mut v4l2_event)) as *const v4l2_event));
    return ((rc) as i32);
}

// source line 1479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_output_port_settings_change(mut inst: *mut msm_vidc_inst) -> i32 {
    return (0 as i32);
}

// source line 1484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_streamoff_input(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_session_streamoff(inst, (0 as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 1495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_streamon_input(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((((is_input_meta_enabled(inst)) as i32)) != 0) && ((!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Meta port must be streamed on before data port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_streamon_input\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = msm_vidc_check_session_supported(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vidc_set_v4l2_properties(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_get_input_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_destroy_internal_buffers(inst, (0 as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_create_input_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_queue_input_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        if (!((*(inst)).ipsc_properties_set)) {
            rc = msm_vdec_subscribe_input_port_settings_change(inst, (0 as u32));
            if (rc) != 0 {
                break '__lbl_error;
            }
            (*(inst)).ipsc_properties_set = ((1 as i32)) != 0;
        }
        rc = msm_vdec_subscribe_property(inst, (0 as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_subscribe_metadata(inst, (0 as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_subscribe_metadata(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_set_delivery_mode_metadata(inst, (0 as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vidc_process_streamon_input(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vidc_flush_ts(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vidc_ts_reorder_flush(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_streamon_input\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
    0 as i32
}

// source line 1588
unsafe extern "C" fn schedule_batch_work(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"schedule_batch_work\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    core = (((*(inst)).core) as *mut msm_vidc_core);
    mod_delayed_work((*(core)).batch_workq, (((&raw mut ((*(inst)).decode_batch).work)) as *mut delayed_work), msecs_to_jiffies(((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((35 as i32)) as isize))).value) as u32)));
    return (0 as i32);
}

// source line 1603
unsafe extern "C" fn cancel_batch_work(mut inst: *mut msm_vidc_inst) -> i32 {
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid arguments\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"cancel_batch_work\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    cancel_delayed_work((((&raw mut ((*(inst)).decode_batch).work)) as *mut delayed_work));
    return (0 as i32);
}

// source line 1614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_streamoff_output(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    cancel_batch_work(inst);
    rc = msm_vidc_session_streamoff(inst, (((1 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 1627
unsafe extern "C" fn msm_vdec_subscribe_output_port_settings_change(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut payload: [u32; 32] = { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut prop_type: u32 = 0 as u32;
    let mut payload_size: u32 = 0 as u32;
    let mut payload_type: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut subsc_params: msm_vidc_subscription_params = core::mem::zeroed::<msm_vidc_subscription_params>();
    let mut subscribe_psc_size: u32 = (0 as u32);
    let mut psc: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_output_port_settings_change\0".as_ptr()) as *const u8)) };
        }
    }
    core = (((*(inst)).core) as *mut msm_vidc_core);
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        subscribe_psc_size = ((*((*(core)).platform)).data).psc_avc_tbl_size;
        psc = ((*((*(core)).platform)).data).psc_avc_tbl;
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            subscribe_psc_size = ((*((*(core)).platform)).data).psc_hevc_tbl_size;
            psc = ((*((*(core)).platform)).data).psc_hevc_tbl;
        } else {
            if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
                subscribe_psc_size = ((*((*(core)).platform)).data).psc_vp9_tbl_size;
                psc = ((*((*(core)).platform)).data).psc_vp9_tbl;
            } else {
                if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                    subscribe_psc_size = ((*((*(core)).platform)).data).psc_av1_tbl_size;
                    psc = ((*((*(core)).platform)).data).psc_av1_tbl;
                } else {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported codec: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_output_port_settings_change\0".as_ptr()) as *const u8), (*(inst)).codec) };
                        }
                    }
                    psc = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    if (((!(!(psc).is_null()))) || ((!((subscribe_psc_size) != 0)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_output_port_settings_change\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (subscribe_psc_size))) { break '__kf_loop_1; }
            (*((((&raw mut (payload))) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize)) = (*(psc).wrapping_offset((i) as isize));
        }
    }
    rc = msm_vidc_session_command(inst, (((16777227 as i32)) as u32), port, (((11 as i32)) as u32), (((((((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((((subscribe_psc_size).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32), ((b"msm_vdec_subscribe_output_port_settings_change\0".as_ptr()) as *const u8));
    subsc_params = (*((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset((port) as isize));
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (subscribe_psc_size))) { break '__kf_loop_2; }
            (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
            (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
            payload_size = (0 as u32);
            payload_type = (0 as u32);
            prop_type = (*(psc).wrapping_offset((i) as isize));
            match ((prop_type) as i128) {
                50331907 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).bitstream_resolution;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331909 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (subsc_params).crop_offsets)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (subsc_params).crop_offsets)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                    payload_size = (((8u64)) as u32);
                    payload_type = (((13 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331919 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).bit_depth;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331936 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).coded_frames;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331940 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).fw_min_count;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331944 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).pic_order_cnt;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331989 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).color_info;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331911 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).profile;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331912 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).level;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331913 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).tier;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50332032 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).av1_film_grain_present;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50332033 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).av1_super_block_enabled;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                50331943 => '__kf_sw_3: {
                    (*((((&raw mut (payload))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (subsc_params).max_num_reorder_frames;
                    payload_size = (((4u64)) as u32);
                    payload_type = (((1 as i32)) as u32);
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unknown property %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_output_port_settings_change\0".as_ptr()) as *const u8), prop_type) };
                        }
                    }
                    prop_type = (0 as u32);
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_3;
                },
            }
            if (prop_type) != 0 {
                rc = venus_hfi_session_property(inst, prop_type, (0 as u32), get_hfi_port(inst, port), payload_type, (((((&raw mut (payload))) as *mut [u32; 32])) as *mut core::ffi::c_void), payload_size);
                if (rc) != 0 {
                    return rc;
                }
            }
        }
    }
    return rc;
}

// source line 1777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_streamon_output(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((((is_output_meta_enabled(inst)) as i32)) != 0) && ((!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Meta port must be streamed on before data port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_streamon_output\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) == ((((1 as i32)) as i64)))) && ((!(is_ubwc_colorformat(((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).value) as u32)))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: interlace with non-ubwc color format is unsupported\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_streamon_output\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        rc = msm_vidc_check_session_supported(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_set_output_properties(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        if is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32)) {
            if (!(msm_vdec_check_outbuf_fence_allowed(inst))) {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        if (!((*(inst)).opsc_properties_set)) {
            memcpy((((((((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset(((1 as i32)) as isize))) as *mut msm_vidc_subscription_params)) as *mut core::ffi::c_void), (((((((((&raw mut (*(inst)).subcr_params)) as *mut msm_vidc_subscription_params)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_subscription_params)) as *const core::ffi::c_void), (56u64));
            rc = msm_vdec_subscribe_output_port_settings_change(inst, (((1 as i32)) as u32));
            if (rc) != 0 {
                break '__lbl_error;
            }
            (*(inst)).opsc_properties_set = ((1 as i32)) != 0;
        }
        rc = msm_vdec_subscribe_property(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_subscribe_metadata(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_set_delivery_mode_property(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_set_delivery_mode_metadata(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_get_output_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_destroy_internal_buffers(inst, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_create_output_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vidc_process_streamon_output(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        rc = msm_vdec_queue_output_internal_buffers(inst);
        if (rc) != 0 {
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_streamon_output\0".as_ptr()) as *const u8)) };
        }
    }
    msm_vdec_streamoff_output(inst);
    return rc;
    0 as i32
}

// source line 1866
#[inline(always)]
unsafe extern "C" fn msm_vdec_allow_queue_deferred_buffers(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut count: i32 = 0 as i32;
    if ((((*(inst)).power).buffer_counter) <= ((((100 as i32)) as u32))) {
        return (((1 as i32)) as u32);
    }
    count = msm_vidc_num_buffers(inst, (((2 as i32)) as u32), (((1 as i32)) as u32));
    if ((((count) as u32)) < (((*(inst)).decode_batch).size)) {
        return (((2 as i32)) as u32);
    }
    return (((1 as i32)) as u32);
}

// source line 1883
unsafe extern "C" fn msm_vdec_qbuf_batch(mut inst: *mut msm_vidc_inst, mut vb2: *mut vb2_buffer) -> i32 {
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut allow: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if (!((((*(inst)).decode_batch).size) != 0)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vdec_qbuf_batch\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    buf = msm_vidc_get_driver_buf(inst, vb2);
    if (!(!(buf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((is_state(inst, (0 as u32))) as i32)) != 0) || ((((is_state(inst, (((1 as i32)) as u32))) as i32)) != 0)) {
        print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"qbuf deferred\0".as_ptr()) as *const u8), inst, buf);
        return (0 as i32);
    }
    allow = msm_vdec_allow_queue_deferred_buffers(inst);
    if ((allow) == ((0 as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: queue deferred buffers not allowed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_qbuf_batch\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((allow) == ((((2 as i32)) as u32))) {
            print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"batch-qbuf deferred\0".as_ptr()) as *const u8), inst, buf);
            schedule_batch_work(inst);
            return (0 as i32);
        }
    }
    cancel_batch_work(inst);
    rc = msm_vidc_queue_deferred_buffers(inst, (((2 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1923
unsafe extern "C" fn msm_vdec_release_eligible_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    {
        ro_buf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(ro_buf)).attr) & ((((64 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((*(ro_buf)).attr) & ((((4 as i32)) as u32)))) != 0 {
                continue '__kf_loop_1;
            }
            rc = venus_hfi_release_buffer(inst, ro_buf);
            if (rc) != 0 {
                return rc;
            }
            { let __lp = ((&raw mut (*(ro_buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(ro_buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((64 as i32)))) as u32))); *__lp = __nv; __nv };
            print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"release buf\0".as_ptr()) as *const u8), inst, ro_buf);
        }
    }
    return rc;
}

// source line 1946
unsafe extern "C" fn msm_vdec_release_nonref_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut fw_ro_count: u32 = (0 as u32);
    let mut nonref_ro_count: u32 = (0 as u32);
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut i: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    {
        ro_buf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(ro_buf)).attr) & ((((2 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((*(ro_buf)).attr) & ((((4 as i32)) as u32)))) != 0 {
                continue '__kf_loop_1;
            }
            { let __old = fw_ro_count; let __nv = (__old).wrapping_add(1); fw_ro_count = __nv; __old };
        }
    }
    if ((fw_ro_count) <= ((((32 as i32)) as u32))) {
        return (0 as i32);
    }
    {
        ro_buf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            found = ((0 as i32)) != 0;
            if (!(((((*(ro_buf)).attr) & ((((2 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_2;
            }
            if ((((*(ro_buf)).attr) & ((((4 as i32)) as u32)))) != 0 {
                continue '__kf_loop_2;
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: i32 = ((i).wrapping_add((4 as i32))); i = __v; __v }; }
                    if !(((((i).wrapping_add((3 as i32)))) < ((64 as i32)))) { break '__kf_loop_3; }
                    if (((((*(ro_buf)).device_addr) == ((((*((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)).wrapping_offset((i) as isize))) as u64)))) && ((((*(ro_buf)).data_offset) == ((*((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)).wrapping_offset((((i).wrapping_add((3 as i32)))) as isize)))))) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_3;
                    }
                }
            }
            if (!(found)) {
                { let __old = nonref_ro_count; let __nv = (__old).wrapping_add(1); nonref_ro_count = __nv; __old };
            }
        }
    }
    if ((nonref_ro_count) <= ((((*(inst)).buffers).output).min_count)) {
        return (0 as i32);
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fw ro buf count %d, non-ref ro count %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_release_nonref_buffers\0".as_ptr()) as *const u8), fw_ro_count, nonref_ro_count) };
        }
    }
    {
        ro_buf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
            found = ((0 as i32)) != 0;
            if (!(((((*(ro_buf)).attr) & ((((2 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_4;
            }
            if ((((*(ro_buf)).attr) & ((((4 as i32)) as u32)))) != 0 {
                continue '__kf_loop_4;
            }
            {
                i = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __v: i32 = ((i).wrapping_add((4 as i32))); i = __v; __v }; }
                    if !(((((i).wrapping_add((3 as i32)))) < ((64 as i32)))) { break '__kf_loop_5; }
                    if (((((*(ro_buf)).device_addr) == ((((*((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)).wrapping_offset((i) as isize))) as u64)))) && ((((*(ro_buf)).data_offset) == ((*((((&raw mut (*(inst)).dpb_list_payload)) as *mut u32)).wrapping_offset((((i).wrapping_add((3 as i32)))) as isize)))))) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_5;
                    }
                }
            }
            if (!(found)) {
                { let __lp = ((&raw mut (*(ro_buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
                print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"release buf\0".as_ptr()) as *const u8), inst, ro_buf);
                rc = venus_hfi_release_buffer(inst, ro_buf);
                if (rc) != 0 {
                    return rc;
                }
            }
        }
    }
    return rc;
}

// source line 2025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_qbuf(mut inst: *mut msm_vidc_inst, mut vb2: *mut vb2_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((*(inst)).adjust_priority) != 0 {
        let mut priority: i32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((164 as i32)) as isize))).value) as i32);
        { let __old = priority; let __nv = __old.wrapping_add((((*(inst)).adjust_priority) as i32)); priority = __nv; __nv };
        (*(inst)).adjust_priority = (0 as u32);
        msm_vidc_update_cap_value(inst, (((164 as i32)) as u32), ((priority) as i64), ((b"msm_vdec_qbuf\0".as_ptr()) as *const u8));
        msm_vidc_set_session_priority(((inst) as *mut core::ffi::c_void), (((164 as i32)) as u32));
    }
    if (((((((*(inst)).decode_batch).enable) as i32)) != 0) && ((((*(vb2)).r#type) == ((((9 as i32)) as u32))))) {
        rc = msm_vdec_qbuf_batch(inst, vb2);
    } else {
        rc = msm_vidc_queue_buffer_single(inst, vb2);
    }
    if (rc) != 0 {
        return rc;
    }
    if (((*(vb2)).r#type) == ((((9 as i32)) as u32))) {
        if (*(inst)).input_dpb_list_enabled {
            rc = msm_vdec_release_eligible_buffers(inst);
        } else {
            if (*(inst)).output_dpb_list_enabled {
                rc = msm_vdec_release_nonref_buffers(inst);
            }
        }
        if (rc) != 0 {
            return rc;
        }
    }
    return rc;
}

// source line 2064
unsafe extern "C" fn msm_vdec_alloc_and_queue_additional_dpb_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buffer: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut i: i32 = 0 as i32;
    let mut cur_min_count: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    rc = msm_vidc_get_internal_buffers(inst, (((12 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    buffers = msm_vidc_get_buffers(inst, (((12 as i32)) as u32), ((b"msm_vdec_alloc_and_queue_additional_dpb_buffers\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buffer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buffer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buffer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = cur_min_count; let __nv = (__old).wrapping_add(1); cur_min_count = __nv; __old };
        }
    }
    if ((((cur_min_count) as u32)) >= ((*(buffers)).min_count)) {
        return (0 as i32);
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dpb buffer count increased from %u -> %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_alloc_and_queue_additional_dpb_buffers\0".as_ptr()) as *const u8), cur_min_count, (*(buffers)).min_count) };
        }
    }
    {
        i = cur_min_count;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(buffers)).min_count))) { break '__kf_loop_2; }
            rc = msm_vidc_create_internal_buffer(inst, (((12 as i32)) as u32), ((i) as u32));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    rc = msm_vidc_queue_internal_buffers(inst, (((12 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 2105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_stop_cmd(mut inst: *mut msm_vidc_inst) -> i32 {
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

// source line 2117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_start_cmd(mut inst: *mut msm_vidc_inst) -> i32 {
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
    if ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) == ((((1 as i32)) as i64)))) && ((!(is_ubwc_colorformat(((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).value) as u32)))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: interlace with non-ubwc color format is unsupported\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_start_cmd\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ((*(inst)).decode_batch).enable = msm_vidc_allow_decode_batch(inst);
    msm_vidc_allow_dcvs(inst);
    msm_vidc_power_data_reset(inst);
    if (((((((is_sub_state(inst, (((2 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((8 as i32)) as u32))) as i32)) != 0))) && ((((is_sub_state(inst, (((16 as i32)) as u32))) as i32)) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: alloc and queue input internal buffers\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_start_cmd\0".as_ptr()) as *const u8)) };
            }
        }
        rc = msm_vidc_alloc_and_queue_input_internal_buffers(inst);
        if (rc) != 0 {
            return rc;
        }
        rc = msm_vidc_set_stage(((inst) as *mut core::ffi::c_void), (((43 as i32)) as u32));
        if (rc) != 0 {
            return rc;
        }
        rc = msm_vidc_set_pipe(((inst) as *mut core::ffi::c_void), (((152 as i32)) as u32));
        if (rc) != 0 {
            return rc;
        }
    }
    rc = msm_vdec_alloc_and_queue_additional_dpb_buffers(inst);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vidc_queue_deferred_buffers(inst, (((2 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    msm_vidc_print_buffer_info(inst);
    msm_vidc_print_memory_stats(inst);
    rc = msm_vidc_process_resume(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 2184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_try_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pixmp: *mut v4l2_pix_format_mplane = (((&raw mut ((*(f)).fmt).pix_mp)) as *mut v4l2_pix_format_mplane);
    let mut pix_fmt: u32 = 0 as u32;
    memset((((((&raw mut (*(pixmp)).reserved)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (7u64));
    if (((*(f)).r#type) == ((((10 as i32)) as u32))) {
        pix_fmt = v4l2_codec_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vdec_try_fmt\0".as_ptr()) as *const u8));
        if (!((pix_fmt) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported codec, set current params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_try_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32));
            pix_fmt = v4l2_codec_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vdec_try_fmt\0".as_ptr()) as *const u8));
        }
    } else {
        if (((*(f)).r#type) == ((((9 as i32)) as u32))) {
            pix_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vdec_try_fmt\0".as_ptr()) as *const u8));
            if (!((pix_fmt) != 0)) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported format, set current params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_try_fmt\0".as_ptr()) as *const u8)) };
                    }
                }
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32));
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).width)) as *const u32));
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).height)) as *const u32));
            }
            if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32));
                core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32));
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
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_try_fmt\0".as_ptr()) as *const u8), (*(f)).r#type) };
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

// source line 2230
unsafe extern "C" fn msm_vidc_check_max_sessions_vp9d(mut core: *mut msm_vidc_core) -> bool {
    let mut vp9d_instance_count: u32 = (0 as u32);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    core_lock(core, ((b"msm_vidc_check_max_sessions_vp9d\0".as_ptr()) as *const u8));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((is_decode_session(inst)) as i32)) != 0) && (((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32)) == ((809062486 as u32))))) {
                { let __old = vp9d_instance_count; let __nv = (__old).wrapping_add(1); vp9d_instance_count = __nv; __old };
            }
        }
    }
    core_unlock(core, ((b"msm_vidc_check_max_sessions_vp9d\0".as_ptr()) as *const u8));
    if ((vp9d_instance_count) > ((((6 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_s_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut output_fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut codec_align: u32 = 0 as u32;
    let mut colorformat: u32 = 0 as u32;
    '__lbl_err_invalid_fmt: {
        rc = (0 as i32);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        msm_vdec_try_fmt(inst, f);
        if (((*(f)).r#type) == ((((10 as i32)) as u32))) {
            if ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32)) != (core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32))) {
                rc = msm_vdec_codec_change(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32));
                if (rc) != 0 {
                    break '__lbl_err_invalid_fmt;
                }
            }
            if ((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32)) == ((809062486 as u32))) {
                if msm_vidc_check_max_sessions_vp9d((((*(inst)).core) as *mut msm_vidc_core)) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vp9d sessions exceeded max limit %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8), (6 as i32)) };
                        }
                    }
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_invalid_fmt;
                }
            }
            fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
            (*(fmt)).r#type = (((10 as i32)) as u32);
            codec_align = (((if ((core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32)) == ((1129727304 as u32))) { (32 as i32) } else { (16 as i32) })) as u32);
            core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *mut u32, ((((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32)).wrapping_add(((codec_align).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((codec_align).wrapping_sub((((1 as i32)) as u32))))))));
            core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *mut u32, ((((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32)).wrapping_add(((codec_align).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((codec_align).wrapping_sub((((1 as i32)) as u32))))))));
            core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).num_planes)) as *mut u8, (((1 as i32)) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).bytesperline)) as *mut u32, (0 as u32));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32));
            (((*(inst)).buffers).input).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
            (((*(inst)).buffers).input).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
            if (((((*(inst)).buffers).input).actual_count) < ((((((*(inst)).buffers).input).min_count).wrapping_add((((*(inst)).buffers).input).extra_count)))) {
                (((*(inst)).buffers).input).actual_count = (((((*(inst)).buffers).input).min_count).wrapping_add((((*(inst)).buffers).input).extra_count));
            }
            (((*(inst)).buffers).input).size = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32);
            core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).colorspace)) as *mut u32, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).colorspace)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).xfer_func)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).xfer_func)) as *const u8));
            core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).ycbcr_enc)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).ycbcr_enc)) as *const u8));
            core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).quantization)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).quantization)) as *const u8));
            output_fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
            core::ptr::write_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).colorspace)) as *mut u32, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).colorspace)) as *const u32));
            core::ptr::write_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).xfer_func)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).xfer_func)) as *const u8));
            core::ptr::write_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).ycbcr_enc)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).ycbcr_enc)) as *const u8));
            core::ptr::write_unaligned(((&raw mut (((*(output_fmt)).fmt).pix_mp).quantization)) as *mut u8, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).quantization)) as *const u8));
            ((*(inst)).crop).left = { let __lp = ((&raw mut ((*(inst)).crop).top)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
            ((*(inst)).crop).width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
            ((*(inst)).crop).height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: INPUT, codec %s width %d height %d size %u min_count %d extra_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8), v4l2_pixelfmt_name(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32)), core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32), (((*(inst)).buffers).input).min_count, (((*(inst)).buffers).input).extra_count) };
                }
            }
        } else {
            if (((*(f)).r#type) == ((((14 as i32)) as u32))) {
                fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((2 as i32)) as isize))) as *mut v4l2_format);
                (*(fmt)).r#type = (((14 as i32)) as u32);
                core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).dataformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8)));
                core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((3 as i32)) as u32)) } else { (0 as i32) })) as u32));
                (((*(inst)).buffers).input_meta).min_count = (((*(inst)).buffers).input).min_count;
                (((*(inst)).buffers).input_meta).extra_count = (((*(inst)).buffers).input).extra_count;
                (((*(inst)).buffers).input_meta).actual_count = (((*(inst)).buffers).input).actual_count;
                (((*(inst)).buffers).input_meta).size = core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32);
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: INPUT_META, size %u min_count %d extra_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32), (((*(inst)).buffers).input_meta).min_count, (((*(inst)).buffers).input_meta).extra_count) };
                    }
                }
            } else {
                if (((*(f)).r#type) == ((((9 as i32)) as u32))) {
                    fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
                    (*(fmt)).r#type = (((9 as i32)) as u32);
                    if (vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0 {
                        core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32));
                        core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32));
                    }
                    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).pixelformat)) as *mut u32, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32));
                    colorformat = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8));
                    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *mut u32, video_y_stride_pix(colorformat, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32)));
                    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *mut u32, video_y_scanlines(colorformat, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32)));
                    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).num_planes)) as *mut u8, (((1 as i32)) as u8));
                    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).bytesperline)) as *mut u32, video_y_stride_bytes(colorformat, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32)));
                    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32));
                    if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
                        (((*(inst)).buffers).output).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
                    }
                    (((*(inst)).buffers).output).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
                    if (((((*(inst)).buffers).output).actual_count) < ((((((*(inst)).buffers).output).min_count).wrapping_add((((*(inst)).buffers).output).extra_count)))) {
                        (((*(inst)).buffers).output).actual_count = (((((*(inst)).buffers).output).min_count).wrapping_add((((*(inst)).buffers).output).extra_count));
                    }
                    (((*(inst)).buffers).output).size = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32);
                    msm_vidc_update_cap_value(inst, (((76 as i32)) as u32), ((colorformat) as i64), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8));
                    if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
                        ((*(inst)).crop).top = (0 as u32);
                        ((*(inst)).crop).left = (0 as u32);
                        ((*(inst)).crop).width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
                        ((*(inst)).crop).height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
                    }
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: OUTPUT, format %s width %d height %d size %u min_count %d extra_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8), v4l2_pixelfmt_name(inst, core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).pixelformat)) as *const u32)), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32), (((*(inst)).buffers).output).min_count, (((*(inst)).buffers).output).extra_count) };
                        }
                    }
                } else {
                    if (((*(f)).r#type) == ((((13 as i32)) as u32))) {
                        fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((3 as i32)) as isize))) as *mut v4l2_format);
                        (*(fmt)).r#type = (((13 as i32)) as u32);
                        core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).dataformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8)));
                        core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((4 as i32)) as u32)) } else { (0 as i32) })) as u32));
                        (((*(inst)).buffers).output_meta).min_count = (((*(inst)).buffers).output).min_count;
                        (((*(inst)).buffers).output_meta).extra_count = (((*(inst)).buffers).output).extra_count;
                        (((*(inst)).buffers).output_meta).actual_count = (((*(inst)).buffers).output).actual_count;
                        (((*(inst)).buffers).output_meta).size = core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32);
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: OUTPUT_META, size %u min_count %d extra_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32), (((*(inst)).buffers).output_meta).min_count, (((*(inst)).buffers).output_meta).extra_count) };
                            }
                        }
                    } else {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_s_fmt\0".as_ptr()) as *const u8), (*(f)).r#type) };
                            }
                        }
                        break '__lbl_err_invalid_fmt;
                    }
                }
            }
        }
        memcpy(((f) as *mut core::ffi::c_void), ((fmt) as *const core::ffi::c_void), (208u64));
    } // label: err_invalid_fmt
    return rc;
    0 as i32
}

// source line 2424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_g_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut port: i32 = v4l2_type_to_driver_port(inst, (*(f)).r#type, ((b"msm_vdec_g_fmt\0".as_ptr()) as *const u8));
    if ((port) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((f) as *mut core::ffi::c_void), (((((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))) as *mut v4l2_format)) as *const core::ffi::c_void), (208u64));
    return rc;
}

// source line 2438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_s_selection(mut inst: *mut msm_vidc_inst, mut s: *mut v4l2_selection) -> i32 {
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_s_selection\0".as_ptr()) as *const u8)) };
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 2444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_g_selection(mut inst: *mut msm_vidc_inst, mut s: *mut v4l2_selection) -> i32 {
    if (((((*(s)).r#type) != ((((9 as i32)) as u32)))) && ((((*(s)).r#type) != ((((1 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_g_selection\0".as_ptr()) as *const u8), (*(s)).r#type) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(s)).target) as i128) {
        2 | 1 | 0 | 258 | 259 | 257 | 256 => '__kf_sw_1: {
            ((*(s)).r).left = ((((*(inst)).crop).left) as i32);
            ((*(s)).r).top = ((((*(inst)).crop).top) as i32);
            ((*(s)).r).width = ((*(inst)).crop).width;
            ((*(s)).r).height = ((*(inst)).crop).height;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid target %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_g_selection\0".as_ptr()) as *const u8), (*(s)).target) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: target %d, r [%d, %d, %d, %d]\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_g_selection\0".as_ptr()) as *const u8), (*(s)).target, ((*(s)).r).top, ((*(s)).r).left, ((*(s)).r).width, ((*(s)).r).height) };
        }
    }
    return (0 as i32);
}

// source line 2475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_subscribe_event(mut inst: *mut msm_vidc_inst, mut sub: *const v4l2_event_subscription) -> i32 {
    let mut rc: i32 = (0 as i32);
    match (((*(sub)).r#type) as i128) {
        2 => '__kf_sw_1: {
            rc = v4l2_event_subscribe((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), sub, (((30 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const v4l2_subscribed_event_ops));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            rc = v4l2_src_change_event_subscribe((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), sub);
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
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_event\0".as_ptr()) as *const u8), (*(sub)).r#type, (*(sub)).id) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed, type %d id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_subscribe_event\0".as_ptr()) as *const u8), (*(sub)).r#type, (*(sub)).id) };
        }
    }
    return rc;
}

// source line 2501
unsafe extern "C" fn msm_vdec_check_colorformat_supported(mut inst: *mut msm_vidc_inst, mut colorformat: u32) -> i32 {
    let mut supported: bool = ((1 as i32)) != 0;
    if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
        return (1 as i32);
    }
    if ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((156 as i32)) as isize))).value) == ((((524296 as i32)) as i64)))) && ((!(is_8bit_colorformat(colorformat))))) {
        supported = ((0 as i32)) != 0;
    }
    if ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((156 as i32)) as isize))).value) == ((((655370 as i32)) as i64)))) && ((!(is_10bit_colorformat(colorformat))))) {
        supported = ((0 as i32)) != 0;
    }
    if ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) == ((((1 as i32)) as i64)))) && ((!(is_ubwc_colorformat(colorformat))))) {
        supported = ((0 as i32)) != 0;
    }
    return ((supported) as i32);
}

// source line 2529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_enum_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_fmtdesc) -> i32 {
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
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vdec_enum_fmt\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((*(f)).r#type) == ((((10 as i32)) as u32))) {
        let mut codecs: u32 = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((2 as i32)) as isize))).value) as u32);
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
                    (*((((&raw mut (array))) as *mut u32)).wrapping_offset((idx) as isize)) = ((((((codecs) as u64)) & ((((1 as u64)) << ((i) as u32))))) as u32);
                    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                }
            }
        }
        if (!(((*((((&raw mut (array))) as *mut u32)).wrapping_offset(((*(f)).index) as isize))) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(f)).pixelformat = v4l2_codec_from_driver(inst, (*((((&raw mut (array))) as *mut u32)).wrapping_offset(((*(f)).index) as isize)), ((b"msm_vdec_enum_fmt\0".as_ptr()) as *const u8));
        if (!(((*(f)).pixelformat) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(f)).flags = (((1 as i32)) as u32);
        sized_strscpy((((&raw mut (*(f)).description)) as *mut u8), ((b"codec\0".as_ptr()) as *const u8), (32 as u64));
    } else {
        if (((*(f)).r#type) == ((((9 as i32)) as u32))) {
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
                        if (msm_vdec_check_colorformat_supported(inst, ((((((formats) as u64)) & ((((1 as u64)) << ((i) as u32))))) as u32))) != 0 {
                            (*((((&raw mut (array))) as *mut u32)).wrapping_offset((idx) as isize)) = ((((((formats) as u64)) & ((((1 as u64)) << ((i) as u32))))) as u32);
                            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                        }
                    }
                }
            }
            if (!(((*((((&raw mut (array))) as *mut u32)).wrapping_offset(((*(f)).index) as isize))) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(f)).pixelformat = v4l2_colorformat_from_driver(inst, (*((((&raw mut (array))) as *mut u32)).wrapping_offset(((*(f)).index) as isize)), ((b"msm_vdec_enum_fmt\0".as_ptr()) as *const u8));
            if (!(((*(f)).pixelformat) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            sized_strscpy((((&raw mut (*(f)).description)) as *mut u8), ((b"colorformat\0".as_ptr()) as *const u8), (32 as u64));
        } else {
            if (((((*(f)).r#type) == ((((14 as i32)) as u32)))) || ((((*(f)).r#type) == ((((13 as i32)) as u32))))) {
                if (!(((*(f)).index) != 0)) {
                    (*(f)).pixelformat = v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_vdec_enum_fmt\0".as_ptr()) as *const u8));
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
_printk(((b"\x016msm_vidc: %4s: %s: %s: index %d, %s: %s, flags %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vdec_enum_fmt\0".as_ptr()) as *const u8), (*(f)).index, (((&raw mut (*(f)).description)) as *mut u8), v4l2_pixelfmt_name(inst, (*(f)).pixelformat), (*(f)).flags) };
        }
    }
    return rc;
}

// source line 2601
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_inst_init(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut colorformat: u32 = 0 as u32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut ((*(inst)).decode_batch).work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut ((*(inst)).decode_batch).work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut ((*(inst)).decode_batch).work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut ((*(inst)).decode_batch).work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(msm_vidc_batch_handler);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut ((*(inst)).decode_batch).work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((34 as i32)) as isize))).value) != 0 {
        ((*(inst)).decode_batch).enable = ((1 as i32)) != 0;
        ((*(inst)).decode_batch).size = (((6 as i32)) as u32);
    }
    if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((33 as i32)) as isize))).value) != 0 {
        ((*(inst)).power).dcvs_mode = ((1 as i32)) != 0;
    }
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    (*(f)).r#type = (((10 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, (((320 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, (((240 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *mut u32, (875967048 as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).num_planes)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).bytesperline)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).field)) as *mut u32, (((1 as i32)) as u32));
    (((*(inst)).buffers).input).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).input).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
    (((*(inst)).buffers).input).actual_count = (((((*(inst)).buffers).input).min_count).wrapping_add((((*(inst)).buffers).input).extra_count));
    (((*(inst)).buffers).input).size = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32);
    ((*(inst)).crop).left = { let __lp = ((&raw mut ((*(inst)).crop).top)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
    ((*(inst)).crop).width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    ((*(inst)).crop).height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((2 as i32)) as isize))) as *mut v4l2_format);
    (*(f)).r#type = (((14 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).dataformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_vdec_inst_init\0".as_ptr()) as *const u8)));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).buffersize)) as *mut u32, (((16384 as i32)) as u32));
    (((*(inst)).buffers).input_meta).min_count = (0 as u32);
    (((*(inst)).buffers).input_meta).extra_count = (0 as u32);
    (((*(inst)).buffers).input_meta).actual_count = (0 as u32);
    (((*(inst)).buffers).input_meta).size = (0 as u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    (*(f)).r#type = (((9 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (1 as u32), ((b"msm_vdec_inst_init\0".as_ptr()) as *const u8)));
    colorformat = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vdec_inst_init\0".as_ptr()) as *const u8));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *mut u32, video_y_stride_pix(colorformat, (((320 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *mut u32, video_y_scanlines(colorformat, (((240 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).pix_mp).num_planes)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).bytesperline)) as *mut u32, video_y_stride_bytes(colorformat, (((320 as i32)) as u32)));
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
    (*(inst)).fw_min_count = (0 as u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((3 as i32)) as isize))) as *mut v4l2_format);
    (*(f)).r#type = (((13 as i32)) as u32);
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).dataformat)) as *mut u32, v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_vdec_inst_init\0".as_ptr()) as *const u8)));
    core::ptr::write_unaligned(((&raw mut (((*(f)).fmt).meta).buffersize)) as *mut u32, (((16384 as i32)) as u32));
    (((*(inst)).buffers).output_meta).min_count = (0 as u32);
    (((*(inst)).buffers).output_meta).extra_count = (0 as u32);
    (((*(inst)).buffers).output_meta).actual_count = (0 as u32);
    (((*(inst)).buffers).output_meta).size = (0 as u32);
    (*(inst)).input_dpb_list_enabled = ((0 as i32)) != 0;
    (*(inst)).output_dpb_list_enabled = ((0 as i32)) != 0;
    rc = msm_vdec_codec_change(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 2699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vdec_inst_deinit(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    cancel_batch_work(inst);
    rc = msm_vidc_ctrl_handler_deinit(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

