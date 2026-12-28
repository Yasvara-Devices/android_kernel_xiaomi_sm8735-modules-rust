// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_buffer_iris35
// Source: qcom/opensource/video-driver/driver/variant/iris35/src/msm_vidc_buffer_iris35.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 18
unsafe extern "C" fn msm_vidc_decoder_bin_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut num_vpp_pipes: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut is_interlaced: bool = false;
    let mut vpp_delay: u32 = 0 as u32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    num_vpp_pipes = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((21 as i32)) as isize))).value) as u32);
    if ((*(inst)).decode_vpp_delay).enable {
        vpp_delay = ((*(inst)).decode_vpp_delay).size;
    } else {
        vpp_delay = (((2 as i32)) as u32);
    }
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) == ((0 as i64))) {
        is_interlaced = ((0 as i32)) != 0;
    } else {
        is_interlaced = ((1 as i32)) != 0;
    }
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        let mut n_aligned_w: u32 = ((((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
        let mut n_aligned_h: u32 = ((((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
        if (!(is_interlaced)) {
            {
                let mut size_yuv: u32 = 0 as u32;
                let mut size_bin_hdr: u32 = 0 as u32;
                let mut size_bin_res: u32 = 0 as u32;
                size_yuv = (if ((((n_aligned_w).wrapping_mul(n_aligned_h))) <= ((((942080 as i32)) as u32))) { (((1413120 as i32)) as u32) } else { ((((((n_aligned_w).wrapping_mul(n_aligned_h))).wrapping_mul((((3 as i32)) as u32)))) >> (((1 as i32)) as u32)) });
                size_bin_hdr = size_yuv;
                size_bin_res = ((size_yuv).wrapping_mul((((3 as i32)) as u32)));
                size_bin_hdr = { let __a: u32 = ((size_bin_hdr).wrapping_mul((({ let __a: u32 = ((vpp_delay) & ((((31 as i32)) as u32))); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((2 as i32)) as u32))))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                size_bin_res = { let __a: u32 = ((size_bin_res).wrapping_mul((({ let __a: u32 = ((vpp_delay) & ((((31 as i32)) as u32))); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((2 as i32)) as u32))))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                size_bin_hdr = (((((((({ let __a: u32 = size_bin_hdr; let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                size_bin_res = (((((((({ let __a: u32 = size_bin_res; let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                size = ((size_bin_hdr).wrapping_add(size_bin_res));
            }
        } else {
            size = (0 as u32);
        }
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            let mut n_aligned_w: u32 = ((((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
            let mut n_aligned_h: u32 = ((((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
            {
                {
                    let mut size_yuv: u32 = 0 as u32;
                    let mut size_bin_hdr: u32 = 0 as u32;
                    let mut size_bin_res: u32 = 0 as u32;
                    size_yuv = (if ((((n_aligned_w).wrapping_mul(n_aligned_h))) <= ((((942080 as i32)) as u32))) { (((1413120 as i32)) as u32) } else { ((((((n_aligned_w).wrapping_mul(n_aligned_h))).wrapping_mul((((3 as i32)) as u32)))) >> (((1 as i32)) as u32)) });
                    size_bin_hdr = ((size_yuv).wrapping_mul((((2 as i32)) as u32)));
                    size_bin_res = ((size_yuv).wrapping_mul((((2 as i32)) as u32)));
                    size_bin_hdr = { let __a: u32 = ((size_bin_hdr).wrapping_mul((({ let __a: u32 = ((vpp_delay) & ((((31 as i32)) as u32))); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((2 as i32)) as u32))))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    size_bin_res = { let __a: u32 = ((size_bin_res).wrapping_mul((({ let __a: u32 = ((vpp_delay) & ((((31 as i32)) as u32))); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((2 as i32)) as u32))))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    size_bin_hdr = (((((((({ let __a: u32 = size_bin_hdr; let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                    size_bin_res = (((((((({ let __a: u32 = size_bin_res; let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                    size = ((size_bin_hdr).wrapping_add(size_bin_res));
                }
            }
        } else {
            if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
                let mut _size_yuv: u32 = { let __a: u32 = ((((((((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)))).wrapping_mul(((((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)))))).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                {
                    size = (((((((({ let __a: u32 = (({ let __a: u32 = (if ((_size_yuv) > ((((1413120 as i32)) as u32))) { _size_yuv } else { (((1413120 as i32)) as u32) }); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32))); let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((((({ let __a: u32 = (({ let __a: u32 = (((if ((_size_yuv) > ((((1413120 as i32)) as u32))) { _size_yuv } else { (((1413120 as i32)) as u32) })).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32))); let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))));
                    size = ((size).wrapping_mul(num_vpp_pipes));
                }
            } else {
                if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                    let mut nAlignedW: u32 = ((((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                    let mut nAlignedH: u32 = ((((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                    if (!(is_interlaced)) {
                        {
                            let mut size_yuv: u32 = 0 as u32;
                            let mut size_bin_hdr: u32 = 0 as u32;
                            let mut size_bin_res: u32 = 0 as u32;
                            size_yuv = (if ((((nAlignedW).wrapping_mul(nAlignedH))) <= ((((942080 as i32)) as u32))) { (((1413120 as i32)) as u32) } else { ((((((nAlignedW).wrapping_mul(nAlignedH))).wrapping_mul((((3 as i32)) as u32)))) >> (((1 as i32)) as u32)) });
                            size_bin_hdr = ((size_yuv).wrapping_mul((((2 as i32)) as u32)));
                            size_bin_res = ((size_yuv).wrapping_mul((((2 as i32)) as u32)));
                            size_bin_hdr = { let __a: u32 = ((size_bin_hdr).wrapping_mul((2 as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                            size_bin_res = { let __a: u32 = ((size_bin_res).wrapping_mul((2 as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                            size_bin_hdr = (((((((({ let __a: u32 = size_bin_hdr; let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                            size_bin_res = (((((((({ let __a: u32 = size_bin_res; let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                            size = ((size_bin_hdr).wrapping_add(size_bin_res));
                        }
                    } else {
                        size = (0 as u32);
                    }
                }
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_decoder_bin_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 59
unsafe extern "C" fn msm_vidc_decoder_comv_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut num_comv: u32 = 0 as u32;
    let mut vpp_delay: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
        if res_is_greater_than(width, height, (((4096 as i32)) as u32), (((2176 as i32)) as u32)) {
            num_comv = (if ((*(inst)).fw_min_count) != 0 { (((*(inst)).fw_min_count).wrapping_add((((3 as i32)) as u32))) } else { (((((*(inst)).buffers).output).min_count).wrapping_add((((3 as i32)) as u32))) });
        } else {
            num_comv = (if ((*(inst)).fw_min_count) != 0 { (((*(inst)).fw_min_count).wrapping_add((((7 as i32)) as u32))) } else { (((((*(inst)).buffers).output).min_count).wrapping_add((((7 as i32)) as u32))) });
        }
    } else {
        num_comv = (((*(inst)).buffers).output).min_count;
    }
    msm_vidc_update_cap_value(inst, (((178 as i32)) as u32), ((num_comv) as i64), ((b"msm_vidc_decoder_comv_size_iris35\0".as_ptr()) as *const u8));
    if ((*(inst)).decode_vpp_delay).enable {
        vpp_delay = ((*(inst)).decode_vpp_delay).size;
    } else {
        vpp_delay = (((2 as i32)) as u32);
    }
    num_comv = { let mut __UNIQUE_ID_x__690: u32 = ((vpp_delay).wrapping_add((((1 as i32)) as u32)));
let mut __UNIQUE_ID_y__691: u32 = num_comv;
{
    {
    }
}
(if ((__UNIQUE_ID_x__690) > (__UNIQUE_ID_y__691)) { __UNIQUE_ID_x__690 } else { __UNIQUE_ID_y__691 }) };
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        {
            let mut frame_width_in_mbs: u32 = ((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32));
            let mut frame_height_in_mbs: u32 = ((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32));
            let mut col_mv_aligned_width: u32 = ((frame_width_in_mbs) << (((7 as i32)) as u32));
            let mut col_zero_aligned_width: u32 = ((frame_width_in_mbs) << (((2 as i32)) as u32));
            let mut col_zero_size: u32 = (0 as u32);
            let mut size_colloc: u32 = (0 as u32);
            col_mv_aligned_width = ((((((col_mv_aligned_width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
            col_zero_aligned_width = ((((((col_zero_aligned_width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
            col_zero_size = ((col_zero_aligned_width).wrapping_mul(((((frame_height_in_mbs).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))));
            col_zero_size = ((((((col_zero_size).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)));
            { let __old = col_zero_size; let __nv = (__old << (((1 as i32)) as u32)); col_zero_size = __nv; __nv };
            col_zero_size = ((((((col_zero_size).wrapping_add((((512 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((511 as i32)))) as u32)));
            size_colloc = ((col_mv_aligned_width).wrapping_mul(((((frame_height_in_mbs).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))));
            size_colloc = ((((((size_colloc).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)));
            { let __old = size_colloc; let __nv = (__old << (((1 as i32)) as u32)); size_colloc = __nv; __nv };
            size_colloc = ((((((size_colloc).wrapping_add((((512 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((511 as i32)))) as u32)));
            { let __old = size_colloc; let __nv = __old.wrapping_add(((col_zero_size).wrapping_add((((512 as i32)) as u32)))); size_colloc = __nv; __nv };
            size = ((size_colloc).wrapping_mul(num_comv));
            { let __old = size; let __nv = __old.wrapping_add((((512 as i32)) as u32)); size = __nv; __nv };
        }
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            {
                size = ((((((((((((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul(((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))))) << (((8 as i32)) as u32))).wrapping_add((((512 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((511 as i32)))) as u32)));
                { let __old = size; let __nv = __old.wrapping_mul(num_comv); size = __nv; __nv };
                { let __old = size; let __nv = __old.wrapping_add((((512 as i32)) as u32)); size = __nv; __nv };
            }
        } else {
            if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((170 as i32)) as isize))).value) != 0 {
                    size = (0 as u32);
                } else {
                    size = (((((2 as i32)) as u32)).wrapping_mul((((((((if (((((({ let __a: u32 = ((width).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((height).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((512 as i32)) as u32)))) > ((((({ let __a: u32 = ((width).wrapping_add((((127 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((height).wrapping_add((((127 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((2816 as i32)) as u32))))) { (((({ let __a: u32 = ((width).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((height).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((512 as i32)) as u32))) } else { (((({ let __a: u32 = ((width).wrapping_add((((127 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((height).wrapping_add((((127 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((2816 as i32)) as u32))) })).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))));
                    { let __old = size; let __nv = __old.wrapping_mul(num_comv); size = __nv; __nv };
                }
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_decoder_comv_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 113
unsafe extern "C" fn msm_vidc_decoder_non_comv_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut num_vpp_pipes: u32 = 0 as u32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    num_vpp_pipes = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((21 as i32)) as isize))).value) as u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        let mut _size_bse: u32 = 0 as u32;
        let mut _size_vpp: u32 = 0 as u32;
        {
            let mut _height: u32 = ((((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
            _size_bse = (((if ((((((((_height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul((((48 as i32)) as u32)))) < ((((1800 as i32)) as u32))) { ((((((_height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul((((48 as i32)) as u32))) } else { (((1800 as i32)) as u32) })).wrapping_mul((((128 as i32)) as u32)));
        }
        {
            let mut _height: u32 = ((((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
            _size_vpp = (((if ((((((((_height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul((((48 as i32)) as u32)))) < ((((1800 as i32)) as u32))) { ((((((_height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul((((48 as i32)) as u32))) } else { (((1800 as i32)) as u32) })).wrapping_mul((((512 as i32)) as u32)));
            if ((_size_vpp) > ((((1048576 as i32)) as u32))) {
                _size_vpp = (((1048576 as i32)) as u32);
            }
        }
        size = ((((((((((_size_bse).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add(((((((_size_vpp).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((65536 as i32)) as u32)));
        size = ((((((size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            let mut _size_bse: u32 = 0 as u32;
            let mut _size_vpp: u32 = 0 as u32;
            {
                _size_bse = (((((((((({ let __a: u32 = ((((((width).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((((height).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((32 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                _size_bse = (if ((_size_bse) < ((((1201 as i32)) as u32))) { _size_bse } else { (((1201 as i32)) as u32) });
                _size_bse = (((((((((((2 as i32)) as u32)).wrapping_mul(_size_bse))) as u64)).wrapping_mul((64 as u64)))) as u32);
            }
            {
                _size_vpp = (((((((((({ let __a: u32 = ((((((width).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((((height).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((32 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                _size_vpp = (if ((_size_vpp) < ((((1201 as i32)) as u32))) { _size_vpp } else { (((1201 as i32)) as u32) });
                _size_vpp = ((((((_size_vpp).wrapping_add((((4 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((3 as i32)))) as u32)));
                _size_vpp = (((((((2 as i32)) as u32)).wrapping_mul(_size_vpp))).wrapping_mul((((256 as i32)) as u32)));
                if ((_size_vpp) > ((((1048576 as i32)) as u32))) {
                    _size_vpp = (((1048576 as i32)) as u32);
                }
            }
            size = ((((((((((((((((((((_size_bse).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add(((((((_size_vpp).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((56320 as i32)) as u32)))) as u64)).wrapping_add((((((((((((4 as u64)).wrapping_mul((({ let __a: u32 = ((((((width).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)))).wrapping_mul((({ let __a: u32 = ((((((height).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)))).wrapping_add((((256 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) & ((((!((255 as i32)))) as u64)))))).wrapping_add((((65536 as i32)) as u64)))).wrapping_add((((4096 as i32)) as u64)))) as u32);
            size = ((((((size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_decoder_non_comv_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 137
unsafe extern "C" fn msm_vidc_decoder_line_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut out_min_count: u32 = 0 as u32;
    let mut num_vpp_pipes: u32 = 0 as u32;
    let mut vpp_delay: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut is_opb: bool = false;
    let mut color_fmt: u32 = 0 as u32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    num_vpp_pipes = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((21 as i32)) as isize))).value) as u32);
    color_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_decoder_line_size_iris35\0".as_ptr()) as *const u8));
    if is_linear_colorformat(color_fmt) {
        is_opb = ((1 as i32)) != 0;
    } else {
        is_opb = ((0 as i32)) != 0;
    }
    is_opb = ((1 as i32)) != 0;
    if ((*(inst)).decode_vpp_delay).enable {
        vpp_delay = ((*(inst)).decode_vpp_delay).size;
    } else {
        vpp_delay = (((2 as i32)) as u32);
    }
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    out_min_count = (((*(inst)).buffers).output).min_count;
    out_min_count = { let mut __UNIQUE_ID_x__693: u32 = ((vpp_delay).wrapping_add((((1 as i32)) as u32)));
let mut __UNIQUE_ID_y__694: u32 = out_min_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__693) > (__UNIQUE_ID_y__694)) { __UNIQUE_ID_x__693 } else { __UNIQUE_ID_y__694 }) };
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        let mut vpss_lb_size: u32 = (0 as u32);
        size = (((((((((((((((((((((((((((((640 as i32)) as u32)).wrapping_mul(((((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)))))).wrapping_mul((((3 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((((((((((64 as i32)) as u32)).wrapping_mul(((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((((((64 as i32)) as u32)).wrapping_mul(((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add((((((((((((16 as i32)) as u32)).wrapping_mul(((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((((((16 as i32)) as u32)).wrapping_mul(((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add((((((((((((384 as i32)) as u32)).wrapping_mul(((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(((((((((((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))) << (((7 as i32)) as u32))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(((((((((((((((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)))).wrapping_mul((((32 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((2 as i32)) as u32)))))).wrapping_add(((((((((((((((width).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul(((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))))).wrapping_mul((((128 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))));
        size = ((((((size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
        if is_opb {
            {
                let mut vpss_4tap_top_buffer_size: u32 = 0 as u32;
                let mut vpss_div2_top_buffer_size: u32 = 0 as u32;
                let mut vpss_4tap_left_buffer_size: u32 = 0 as u32;
                let mut vpss_div2_left_buffer_size: u32 = 0 as u32;
                let mut opb_wr_top_line_luma_buffer_size: u32 = 0 as u32;
                let mut opb_wr_top_line_chroma_buffer_size: u32 = 0 as u32;
                let mut opb_lb_wr_llb_y_buffer_size: u32 = 0 as u32;
                let mut opb_lb_wr_llb_uv_buffer_size: u32 = 0 as u32;
                let mut macrotiling_size: u32 = 0 as u32;
                vpss_4tap_top_buffer_size = { let __v: u32 = { let __v: u32 = { let __v: u32 = (0 as u32); vpss_div2_left_buffer_size = __v; __v }; vpss_4tap_left_buffer_size = __v; __v }; vpss_div2_top_buffer_size = __v; __v };
                macrotiling_size = (((32 as i32)) as u32);
                opb_wr_top_line_luma_buffer_size = (({ let __a: u32 = (if (((macrotiling_size) & (((macrotiling_size).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(macrotiling_size))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = macrotiling_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(macrotiling_size)) } else { ((((((width).wrapping_add(macrotiling_size))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((macrotiling_size).wrapping_sub((((1 as i32)) as u32))))))) }); let __b: u32 = macrotiling_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((256 as i32)) as u32)));
                opb_wr_top_line_luma_buffer_size = ((((((((opb_wr_top_line_luma_buffer_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((7936 as i32)) as u32)));
                opb_wr_top_line_luma_buffer_size = (if ((opb_wr_top_line_luma_buffer_size) > ((((((32 as i32)) as u32)).wrapping_mul(((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))))))) { opb_wr_top_line_luma_buffer_size } else { (((((32 as i32)) as u32)).wrapping_mul(((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))))) });
                opb_wr_top_line_chroma_buffer_size = opb_wr_top_line_luma_buffer_size;
                opb_lb_wr_llb_uv_buffer_size = { let __v: u32 = (((((((({ let __a: u32 = ((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((64 as i32)) as u32)))).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32))); opb_lb_wr_llb_y_buffer_size = __v; __v };
                vpss_lb_size = ((((((((((((((num_vpp_pipes).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul(((vpss_4tap_top_buffer_size).wrapping_add(vpss_div2_top_buffer_size))))).wrapping_add((((((2 as i32)) as u32)).wrapping_mul(((vpss_4tap_left_buffer_size).wrapping_add(vpss_div2_left_buffer_size))))))).wrapping_add(opb_wr_top_line_luma_buffer_size))).wrapping_add(opb_wr_top_line_chroma_buffer_size))).wrapping_add(opb_lb_wr_llb_uv_buffer_size))).wrapping_add(opb_lb_wr_llb_y_buffer_size));
            }
        }
        size = ((((((((size).wrapping_add(vpss_lb_size))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            let mut vpss_lb_size: u32 = (0 as u32);
            size = (((((((((((((((((((((((((((((((640 as i32)) as u32)).wrapping_mul(((((((((width).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)))).wrapping_add((((8 as i32)) as u32)))))).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((((((((((64 as i32)) as u32)).wrapping_mul({ let __a: u32 = ((((((width).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((((((64 as i32)) as u32)).wrapping_mul({ let __a: u32 = ((((((height).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add((((((((((if (((({ let __a: u32 = ((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))) > ((if (((({ let __a: u32 = ((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))) > ((({ let __a: u32 = ((((height).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))))) { (({ let __a: u32 = ((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) } else { (({ let __a: u32 = ((((height).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) }))) { (({ let __a: u32 = ((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) } else { (if (((({ let __a: u32 = ((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))) > ((({ let __a: u32 = ((((height).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))))) { (({ let __a: u32 = ((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) } else { (({ let __a: u32 = ((((height).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) }) })).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add((((((((((((128 as i32)) as u32)).wrapping_mul(((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((((384 as i32)) as u32)).wrapping_mul({ let __a: u32 = ((((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(((((((((((((width).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((128 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(((((((((((((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((128 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add(((((((((((((((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)))).wrapping_mul((((32 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((4 as i32)) as u32)))))).wrapping_add(((((((((((((((width).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul(((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))))).wrapping_mul((((128 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))));
            if is_opb {
                {
                    let mut vpss_4tap_top_buffer_size: u32 = 0 as u32;
                    let mut vpss_div2_top_buffer_size: u32 = 0 as u32;
                    let mut vpss_4tap_left_buffer_size: u32 = 0 as u32;
                    let mut vpss_div2_left_buffer_size: u32 = 0 as u32;
                    let mut opb_wr_top_line_luma_buffer_size: u32 = 0 as u32;
                    let mut opb_wr_top_line_chroma_buffer_size: u32 = 0 as u32;
                    let mut opb_lb_wr_llb_y_buffer_size: u32 = 0 as u32;
                    let mut opb_lb_wr_llb_uv_buffer_size: u32 = 0 as u32;
                    let mut macrotiling_size: u32 = 0 as u32;
                    vpss_4tap_top_buffer_size = { let __v: u32 = { let __v: u32 = { let __v: u32 = (0 as u32); vpss_div2_left_buffer_size = __v; __v }; vpss_4tap_left_buffer_size = __v; __v }; vpss_div2_top_buffer_size = __v; __v };
                    macrotiling_size = (((32 as i32)) as u32);
                    opb_wr_top_line_luma_buffer_size = (({ let __a: u32 = (if (((macrotiling_size) & (((macrotiling_size).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(macrotiling_size))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = macrotiling_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(macrotiling_size)) } else { ((((((width).wrapping_add(macrotiling_size))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((macrotiling_size).wrapping_sub((((1 as i32)) as u32))))))) }); let __b: u32 = macrotiling_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((256 as i32)) as u32)));
                    opb_wr_top_line_luma_buffer_size = ((((((((opb_wr_top_line_luma_buffer_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((7936 as i32)) as u32)));
                    opb_wr_top_line_luma_buffer_size = (if ((opb_wr_top_line_luma_buffer_size) > ((((((32 as i32)) as u32)).wrapping_mul(((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))))))) { opb_wr_top_line_luma_buffer_size } else { (((((32 as i32)) as u32)).wrapping_mul(((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))))) });
                    opb_wr_top_line_chroma_buffer_size = opb_wr_top_line_luma_buffer_size;
                    opb_lb_wr_llb_uv_buffer_size = { let __v: u32 = (((((((({ let __a: u32 = ((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((64 as i32)) as u32)))).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32))); opb_lb_wr_llb_y_buffer_size = __v; __v };
                    vpss_lb_size = ((((((((((((((num_vpp_pipes).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul(((vpss_4tap_top_buffer_size).wrapping_add(vpss_div2_top_buffer_size))))).wrapping_add((((((2 as i32)) as u32)).wrapping_mul(((vpss_4tap_left_buffer_size).wrapping_add(vpss_div2_left_buffer_size))))))).wrapping_add(opb_wr_top_line_luma_buffer_size))).wrapping_add(opb_wr_top_line_chroma_buffer_size))).wrapping_add(opb_lb_wr_llb_uv_buffer_size))).wrapping_add(opb_lb_wr_llb_y_buffer_size));
                }
            }
            size = ((((((((size).wrapping_add(vpss_lb_size))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
        } else {
            if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
                let mut _lb_size: u32 = (0 as u32);
                let mut vpss_lb_size: u32 = (0 as u32);
                {
                    _lb_size = (((((((((((((((((((((((((if ((((((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32)))) > ((if ((((((((height).wrapping_add((((31 as i32)) as u32)))) >> (((5 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32)))) > (((((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32))))) { ((((((height).wrapping_add((((31 as i32)) as u32)))) >> (((5 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32))) } else { ((((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32))) }))) { ((((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32))) } else { (if ((((((((height).wrapping_add((((31 as i32)) as u32)))) >> (((5 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32)))) > (((((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32))))) { ((((((height).wrapping_add((((31 as i32)) as u32)))) >> (((5 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32))) } else { ((((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32))) }) })).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))).wrapping_add((((((((((if ((((((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32)))) > ((if ((((((((height).wrapping_add((((31 as i32)) as u32)))) >> (((5 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32)))) > (((((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32))))) { ((((((height).wrapping_add((((31 as i32)) as u32)))) >> (((5 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32))) } else { ((((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32))) }))) { ((((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32))) } else { (if ((((((((height).wrapping_add((((31 as i32)) as u32)))) >> (((5 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32)))) > (((((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32))))) { ((((((height).wrapping_add((((31 as i32)) as u32)))) >> (((5 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32))) } else { ((((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32))) }) })).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add(((((((((((((((((((((((((((width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32)))).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(((((((((((((((((((width).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)))).wrapping_add((((8 as i32)) as u32)))).wrapping_mul((((10 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((2 as i32)) as u32)).wrapping_mul((((((((((((((({ let __a: u32 = ((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((64 as i32)) as u32)))).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))))).wrapping_add(((((((((((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32))).wrapping_mul((((64 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(((((((((((((((((((((((width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32)))).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul((((176 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(((((((((((((((((((((((((width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32)))).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)))).wrapping_add((((8 as i32)) as u32)))).wrapping_mul((((10 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(((((((((((((((width).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul(((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))))).wrapping_mul((((128 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))));
                }
                if is_opb {
                    {
                        let mut vpss_4tap_top_buffer_size: u32 = 0 as u32;
                        let mut vpss_div2_top_buffer_size: u32 = 0 as u32;
                        let mut vpss_4tap_left_buffer_size: u32 = 0 as u32;
                        let mut vpss_div2_left_buffer_size: u32 = 0 as u32;
                        let mut opb_wr_top_line_luma_buffer_size: u32 = 0 as u32;
                        let mut opb_wr_top_line_chroma_buffer_size: u32 = 0 as u32;
                        let mut opb_lb_wr_llb_y_buffer_size: u32 = 0 as u32;
                        let mut opb_lb_wr_llb_uv_buffer_size: u32 = 0 as u32;
                        let mut macrotiling_size: u32 = 0 as u32;
                        vpss_4tap_top_buffer_size = { let __v: u32 = { let __v: u32 = { let __v: u32 = (0 as u32); vpss_div2_left_buffer_size = __v; __v }; vpss_4tap_left_buffer_size = __v; __v }; vpss_div2_top_buffer_size = __v; __v };
                        macrotiling_size = (((32 as i32)) as u32);
                        opb_wr_top_line_luma_buffer_size = (({ let __a: u32 = (if (((macrotiling_size) & (((macrotiling_size).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(macrotiling_size))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = macrotiling_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(macrotiling_size)) } else { ((((((width).wrapping_add(macrotiling_size))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((macrotiling_size).wrapping_sub((((1 as i32)) as u32))))))) }); let __b: u32 = macrotiling_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((256 as i32)) as u32)));
                        opb_wr_top_line_luma_buffer_size = ((((((((opb_wr_top_line_luma_buffer_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((7936 as i32)) as u32)));
                        opb_wr_top_line_luma_buffer_size = (if ((opb_wr_top_line_luma_buffer_size) > ((((((32 as i32)) as u32)).wrapping_mul(((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))))))) { opb_wr_top_line_luma_buffer_size } else { (((((32 as i32)) as u32)).wrapping_mul(((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))))) });
                        opb_wr_top_line_chroma_buffer_size = opb_wr_top_line_luma_buffer_size;
                        opb_lb_wr_llb_uv_buffer_size = { let __v: u32 = (((((((({ let __a: u32 = ((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((64 as i32)) as u32)))).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32))); opb_lb_wr_llb_y_buffer_size = __v; __v };
                        vpss_lb_size = ((((((((((((((num_vpp_pipes).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul(((vpss_4tap_top_buffer_size).wrapping_add(vpss_div2_top_buffer_size))))).wrapping_add((((((2 as i32)) as u32)).wrapping_mul(((vpss_4tap_left_buffer_size).wrapping_add(vpss_div2_left_buffer_size))))))).wrapping_add(opb_wr_top_line_luma_buffer_size))).wrapping_add(opb_wr_top_line_chroma_buffer_size))).wrapping_add(opb_lb_wr_llb_uv_buffer_size))).wrapping_add(opb_lb_wr_llb_y_buffer_size));
                    }
                }
                size = ((_lb_size).wrapping_add(vpss_lb_size));
            } else {
                if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                    let mut vpssLBSize: u32 = 0 as u32;
                    let mut opbwr1BufSize: u32 = 0 as u32;
                    let mut opbwr8: u32 = 0 as u32;
                    let mut opbwr10: u32 = 0 as u32;
                    size = ((((((((((((((((((((((((((((((((((width).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)))).wrapping_mul((((20 as i32)) as u32)))).wrapping_add((((({ let __a: u32 = ((((((width).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((12 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((((({ let __a: u32 = (((((((10 as i32)) as u32)).wrapping_mul({ let __a: u32 = ((((width).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((128 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((((((((((((((((((32 as i32)) as u32)).wrapping_mul(((((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)))).wrapping_add((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))))))).wrapping_add((((((((16 as i32)) as u32)).wrapping_mul((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)))))))).wrapping_mul((((2 as i32)) as u32)))))).wrapping_add((((((24 as i32)) as u32)).wrapping_mul(((((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)))).wrapping_add((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))))))))).wrapping_add((((((((24 as i32)) as u32)).wrapping_mul((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((12 as i32)) as u32)))))))).wrapping_mul((((2 as i32)) as u32)))))).wrapping_add((((((24 as i32)) as u32)).wrapping_mul(((((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)))).wrapping_add((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))))))))).wrapping_add((((((16 as i32)) as u32)).wrapping_mul(((((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)))).wrapping_add((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))))))))).wrapping_add((((((((16 as i32)) as u32)).wrapping_mul((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((12 as i32)) as u32)))))))).wrapping_mul((((2 as i32)) as u32)))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add((((((((((((((((16 as i32)) as u32)).wrapping_mul((({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))).wrapping_add((((((48 as i32)) as u32)).wrapping_mul({ let __a: u32 = ((((((height).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add((((((((((if (((({ let __a: u32 = ((height).wrapping_add((((15 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))) > ((if (((({ let __a: u32 = ((height).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))) > ((({ let __a: u32 = ((height).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))))) { (({ let __a: u32 = ((height).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) } else { (({ let __a: u32 = ((height).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) }))) { (({ let __a: u32 = ((height).wrapping_add((((15 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) } else { (if (((({ let __a: u32 = ((height).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))) > ((({ let __a: u32 = ((height).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))))) { (({ let __a: u32 = ((height).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) } else { (({ let __a: u32 = ((height).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))) }) })).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add((((((((({ let __a: u32 = ((width).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((if (((({ let __a: u32 = ((width).wrapping_add((((15 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((96 as i32)) as u32)))) > ((if (((({ let __a: u32 = ((width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((192 as i32)) as u32)))) > ((({ let __a: u32 = ((width).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((384 as i32)) as u32))))) { (({ let __a: u32 = ((width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((192 as i32)) as u32))) } else { (({ let __a: u32 = ((width).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((384 as i32)) as u32))) }))) { (({ let __a: u32 = ((width).wrapping_add((((15 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((96 as i32)) as u32))) } else { (if (((({ let __a: u32 = ((width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((192 as i32)) as u32)))) > ((({ let __a: u32 = ((width).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((384 as i32)) as u32))))) { (({ let __a: u32 = ((width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((192 as i32)) as u32))) } else { (({ let __a: u32 = ((width).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((384 as i32)) as u32))) }) })).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((if (((({ let __a: u32 = ((width).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1280 as i32)) as u32)))) > ((({ let __a: u32 = ((width).wrapping_add((((127 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2304 as i32)) as u32))))) { (({ let __a: u32 = ((width).wrapping_add((((63 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1280 as i32)) as u32))) } else { (({ let __a: u32 = ((width).wrapping_add((((127 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2304 as i32)) as u32))) })).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((({ let __a: u32 = ((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((64 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((2 as i32)) as u32)))))).wrapping_add(((((((((((((((width).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))).wrapping_mul(((((height).wrapping_add((((63 as i32)) as u32)))) >> (((6 as i32)) as u32))))).wrapping_mul((((128 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))));
                    {
                        let mut y_width: u32 = 0 as u32;
                        let mut y_width_a: u32 = (((128 as i32)) as u32);
                        y_width = (if (((y_width_a) & (((y_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(y_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_width_a)) } else { ((((((width).wrapping_add(y_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
                        opbwr8 = (((((256 as i32)) as u32)).wrapping_mul((({ let __a: u32 = ((y_width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((63 as i32)) as u32)))));
                    }
                    {
                        let mut y_width: u32 = 0 as u32;
                        let mut y_width_a: u32 = (((256 as i32)) as u32);
                        {
                            y_width = (({ let __a: u32 = ((((width).wrapping_add((((192 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((192 as i32)) as u32)));
                            y_width = (if (((y_width_a) & (((y_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((y_width).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_width_a)) } else { (((((({ let __a: u32 = ((y_width).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
                        }
                        opbwr10 = (((((256 as i32)) as u32)).wrapping_mul((({ let __a: u32 = ((y_width).wrapping_add((((47 as i32)) as u32))); let __b: u32 = (((48 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((63 as i32)) as u32)))));
                    }
                    opbwr1BufSize = (if ((opbwr8) > (opbwr10)) { opbwr8 } else { opbwr10 });
                    size = ((((((((size).wrapping_add(opbwr1BufSize))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                    if is_opb {
                        {
                            let mut vpss_4tap_top_buffer_size: u32 = 0 as u32;
                            let mut vpss_div2_top_buffer_size: u32 = 0 as u32;
                            let mut vpss_4tap_left_buffer_size: u32 = 0 as u32;
                            let mut vpss_div2_left_buffer_size: u32 = 0 as u32;
                            let mut opb_wr_top_line_luma_buffer_size: u32 = 0 as u32;
                            let mut opb_wr_top_line_chroma_buffer_size: u32 = 0 as u32;
                            let mut opb_lb_wr_llb_y_buffer_size: u32 = 0 as u32;
                            let mut opb_lb_wr_llb_uv_buffer_size: u32 = 0 as u32;
                            let mut macrotiling_size: u32 = 0 as u32;
                            vpss_4tap_top_buffer_size = { let __v: u32 = { let __v: u32 = { let __v: u32 = (0 as u32); vpss_div2_left_buffer_size = __v; __v }; vpss_4tap_left_buffer_size = __v; __v }; vpss_div2_top_buffer_size = __v; __v };
                            macrotiling_size = (((32 as i32)) as u32);
                            opb_wr_top_line_luma_buffer_size = (({ let __a: u32 = (if (((macrotiling_size) & (((macrotiling_size).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(macrotiling_size))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = macrotiling_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(macrotiling_size)) } else { ((((((width).wrapping_add(macrotiling_size))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((macrotiling_size).wrapping_sub((((1 as i32)) as u32))))))) }); let __b: u32 = macrotiling_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((256 as i32)) as u32)));
                            opb_wr_top_line_luma_buffer_size = ((((((((opb_wr_top_line_luma_buffer_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((7936 as i32)) as u32)));
                            opb_wr_top_line_luma_buffer_size = (if ((opb_wr_top_line_luma_buffer_size) > ((((((32 as i32)) as u32)).wrapping_mul(((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))))))) { opb_wr_top_line_luma_buffer_size } else { (((((32 as i32)) as u32)).wrapping_mul(((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))))) });
                            opb_wr_top_line_chroma_buffer_size = opb_wr_top_line_luma_buffer_size;
                            opb_lb_wr_llb_uv_buffer_size = { let __v: u32 = (((((((({ let __a: u32 = ((((((height).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((7 as i32)))) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((64 as i32)) as u32)))).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32))); opb_lb_wr_llb_y_buffer_size = __v; __v };
                            vpssLBSize = ((((((((((((((num_vpp_pipes).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul(((vpss_4tap_top_buffer_size).wrapping_add(vpss_div2_top_buffer_size))))).wrapping_add((((((2 as i32)) as u32)).wrapping_mul(((vpss_4tap_left_buffer_size).wrapping_add(vpss_div2_left_buffer_size))))))).wrapping_add(opb_wr_top_line_luma_buffer_size))).wrapping_add(opb_wr_top_line_chroma_buffer_size))).wrapping_add(opb_lb_wr_llb_uv_buffer_size))).wrapping_add(opb_lb_wr_llb_y_buffer_size));
                        }
                        size = ((((((((size).wrapping_add(vpssLBSize))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                    }
                }
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_decoder_line_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 187
unsafe extern "C" fn msm_vidc_decoder_partial_data_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
        let mut ibc8: u32 = 0 as u32;
        let mut ibc10: u32 = 0 as u32;
        {
            let mut y_width_a: u32 = (((128 as i32)) as u32);
            let mut y_height_a: u32 = (((32 as i32)) as u32);
            let mut uv_width_a: u32 = (((128 as i32)) as u32);
            let mut uv_height_a: u32 = (((32 as i32)) as u32);
            let mut yBufSize: u32 = 0 as u32;
            let mut uvBufSize: u32 = 0 as u32;
            let mut y_width: u32 = 0 as u32;
            let mut y_height: u32 = 0 as u32;
            let mut uv_width: u32 = 0 as u32;
            let mut uv_height: u32 = 0 as u32;
            let mut y_meta_width_a: u32 = (((64 as i32)) as u32);
            let mut y_meta_height_a: u32 = (((16 as i32)) as u32);
            let mut uv_meta_width_a: u32 = (((64 as i32)) as u32);
            let mut uv_meta_height_a: u32 = (((16 as i32)) as u32);
            let mut meta_height: u32 = 0 as u32;
            let mut meta_stride: u32 = 0 as u32;
            let mut meta_size: u32 = 0 as u32;
            let mut tile_width_y: u32 = (((32 as i32)) as u32);
            let mut tile_height_y: u32 = (((8 as i32)) as u32);
            let mut tile_width_uv: u32 = (((16 as i32)) as u32);
            let mut tile_height_uv: u32 = (((8 as i32)) as u32);
            y_width = (if (((y_width_a) & (((y_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(y_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_width_a)) } else { ((((((width).wrapping_add(y_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
            y_height = (if (((y_height_a) & (((y_height_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((height).wrapping_add(y_height_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_height_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_height_a)) } else { ((((((height).wrapping_add(y_height_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_height_a).wrapping_sub((((1 as i32)) as u32))))))) });
            uv_width = (if (((uv_width_a) & (((uv_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(uv_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = uv_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(uv_width_a)) } else { ((((((width).wrapping_add(uv_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((uv_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
            uv_height = (if (((uv_height_a) & (((uv_height_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(uv_height_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = uv_height_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(uv_height_a)) } else { ((((((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(uv_height_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((uv_height_a).wrapping_sub((((1 as i32)) as u32))))))) });
            yBufSize = ((((((((y_width).wrapping_mul(y_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            uvBufSize = ((((((((uv_width).wrapping_mul(uv_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            ibc8 = ((yBufSize).wrapping_add(uvBufSize));
            meta_stride = (if (((y_meta_width_a) & (((y_meta_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((width).wrapping_add(((tile_width_y).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_width_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_meta_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_meta_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_meta_width_a)) } else { (((((({ let __a: u32 = ((width).wrapping_add(((tile_width_y).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_width_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_meta_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_meta_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
            meta_height = (if (((y_meta_height_a) & (((y_meta_height_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((height).wrapping_add(((tile_height_y).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_height_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_meta_height_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_meta_height_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_meta_height_a)) } else { (((((({ let __a: u32 = ((height).wrapping_add(((tile_height_y).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_height_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_meta_height_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_meta_height_a).wrapping_sub((((1 as i32)) as u32))))))) });
            meta_size = ((((((((meta_stride).wrapping_mul(meta_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            { let __old = ibc8; let __nv = __old.wrapping_add(meta_size); ibc8 = __nv; __nv };
            meta_stride = (if (((uv_meta_width_a) & (((uv_meta_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((((((width).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(((tile_width_uv).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_width_uv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_meta_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = uv_meta_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(uv_meta_width_a)) } else { (((((({ let __a: u32 = ((((((width).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(((tile_width_uv).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_width_uv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_meta_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((uv_meta_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
            meta_height = (if (((uv_meta_height_a) & (((uv_meta_height_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(((tile_height_uv).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_height_uv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_meta_height_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = uv_meta_height_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(uv_meta_height_a)) } else { (((((({ let __a: u32 = ((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(((tile_height_uv).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_height_uv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_meta_height_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((uv_meta_height_a).wrapping_sub((((1 as i32)) as u32))))))) });
            meta_size = ((((((((meta_stride).wrapping_mul(meta_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            { let __old = ibc8; let __nv = __old.wrapping_add(meta_size); ibc8 = __nv; __nv };
        }
        {
            let mut y_width_a: u32 = (((256 as i32)) as u32);
            let mut y_height_a: u32 = (((16 as i32)) as u32);
            let mut uv_width_a: u32 = (((256 as i32)) as u32);
            let mut uv_height_a: u32 = (((16 as i32)) as u32);
            let mut yBufSize: u32 = 0 as u32;
            let mut uvBufSize: u32 = 0 as u32;
            let mut y_width: u32 = 0 as u32;
            let mut y_height: u32 = 0 as u32;
            let mut uv_width: u32 = 0 as u32;
            let mut uv_height: u32 = 0 as u32;
            let mut y_meta_width_a: u32 = (((64 as i32)) as u32);
            let mut y_meta_height_a: u32 = (((16 as i32)) as u32);
            let mut uv_meta_width_a: u32 = (((64 as i32)) as u32);
            let mut uv_meta_height_a: u32 = (((16 as i32)) as u32);
            let mut meta_height: u32 = 0 as u32;
            let mut meta_stride: u32 = 0 as u32;
            let mut meta_size: u32 = 0 as u32;
            let mut tile_width_y: u32 = (((48 as i32)) as u32);
            let mut tile_height_y: u32 = (((4 as i32)) as u32);
            let mut tile_width_uv: u32 = (((24 as i32)) as u32);
            let mut tile_height_uv: u32 = (((4 as i32)) as u32);
            {
                y_width = (({ let __a: u32 = ((((width).wrapping_add((((192 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((192 as i32)) as u32)));
                y_width = (if (((y_width_a) & (((y_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((y_width).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_width_a)) } else { (((((({ let __a: u32 = ((y_width).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
            }
            y_height = (if (((y_height_a) & (((y_height_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((height).wrapping_add(y_height_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_height_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_height_a)) } else { ((((((height).wrapping_add(y_height_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_height_a).wrapping_sub((((1 as i32)) as u32))))))) });
            {
                uv_width = (({ let __a: u32 = ((((width).wrapping_add((((192 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((192 as i32)) as u32)));
                uv_width = (if (((uv_width_a) & (((uv_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((uv_width).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = uv_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(uv_width_a)) } else { (((((({ let __a: u32 = ((uv_width).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((uv_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
            }
            uv_height = (if (((uv_height_a) & (((uv_height_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(uv_height_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = uv_height_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(uv_height_a)) } else { ((((((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(uv_height_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((uv_height_a).wrapping_sub((((1 as i32)) as u32))))))) });
            yBufSize = ((((((((y_width).wrapping_mul(y_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            uvBufSize = ((((((((uv_width).wrapping_mul(uv_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            ibc10 = ((yBufSize).wrapping_add(uvBufSize));
            meta_stride = (if (((y_meta_width_a) & (((y_meta_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((width).wrapping_add(((tile_width_y).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_width_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_meta_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_meta_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_meta_width_a)) } else { (((((({ let __a: u32 = ((width).wrapping_add(((tile_width_y).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_width_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_meta_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_meta_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
            meta_height = (if (((y_meta_height_a) & (((y_meta_height_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((height).wrapping_add(((tile_height_y).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_height_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_meta_height_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = y_meta_height_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(y_meta_height_a)) } else { (((((({ let __a: u32 = ((height).wrapping_add(((tile_height_y).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_height_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(y_meta_height_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((y_meta_height_a).wrapping_sub((((1 as i32)) as u32))))))) });
            meta_size = ((((((((meta_stride).wrapping_mul(meta_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            { let __old = ibc10; let __nv = __old.wrapping_add(meta_size); ibc10 = __nv; __nv };
            meta_stride = (if (((uv_meta_width_a) & (((uv_meta_width_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((((((width).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(((tile_width_uv).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_width_uv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_meta_width_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = uv_meta_width_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(uv_meta_width_a)) } else { (((((({ let __a: u32 = ((((((width).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(((tile_width_uv).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_width_uv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_meta_width_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((uv_meta_width_a).wrapping_sub((((1 as i32)) as u32))))))) });
            meta_height = (if (((uv_meta_height_a) & (((uv_meta_height_a).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(((tile_height_uv).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_height_uv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_meta_height_a))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = uv_meta_height_a; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(uv_meta_height_a)) } else { (((((({ let __a: u32 = ((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(((tile_height_uv).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = tile_height_uv; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(uv_meta_height_a))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((uv_meta_height_a).wrapping_sub((((1 as i32)) as u32))))))) });
            meta_size = ((((((((meta_stride).wrapping_mul(meta_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            { let __old = ibc10; let __nv = __old.wrapping_add(meta_size); ibc10 = __nv; __nv };
        }
        size = (((((((if ((ibc8) > (ibc10)) { ibc8 } else { ibc10 })).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_decoder_partial_data_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 204
unsafe extern "C" fn msm_vidc_decoder_persist_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    let mut rpu_enabled: u32 = (0 as u32);
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((26 as i32)) as isize))).value) != 0 {
        rpu_enabled = (((1 as i32)) as u32);
    }
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        size = (((((((((((809472 as i32)) as u32)).wrapping_add(((((rpu_enabled).wrapping_mul((((32 as i32)) as u32)))).wrapping_mul((((41984 as i32)) as u32)))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            size = (((((((((((733188 as u64)).wrapping_add(((((((rpu_enabled).wrapping_mul((((32 as i32)) as u32)))).wrapping_mul((((41984 as i32)) as u32)))) as u64)))).wrapping_add((((256 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) & ((((!((255 as i32)))) as u64)))) as u32);
        } else {
            if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
                size = (((9268992 as i32)) as u32);
            } else {
                if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((170 as i32)) as isize))).value) != 0 {
                        let mut comv_size: u32 = 0 as u32;
                        {
                            comv_size = (((((((2 as i32)) as i64)).wrapping_mul((((((((if (((((({ let __a: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((70 as i32)) as isize))).max).wrapping_add((((63 as i32)) as i64))); let __b: i64 = (((64 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((73 as i32)) as isize))).max).wrapping_add((((63 as i32)) as i64))); let __b: i64 = (((64 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((512 as i32)) as i64)))) > ((((({ let __a: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((70 as i32)) as isize))).max).wrapping_add((((127 as i32)) as i64))); let __b: i64 = (((128 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((73 as i32)) as isize))).max).wrapping_add((((127 as i32)) as i64))); let __b: i64 = (((128 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((2816 as i32)) as i64))))) { (((({ let __a: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((70 as i32)) as isize))).max).wrapping_add((((63 as i32)) as i64))); let __b: i64 = (((64 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((73 as i32)) as isize))).max).wrapping_add((((63 as i32)) as i64))); let __b: i64 = (((64 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((512 as i32)) as i64))) } else { (((({ let __a: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((70 as i32)) as isize))).max).wrapping_add((((127 as i32)) as i64))); let __b: i64 = (((128 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: i64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((73 as i32)) as isize))).max).wrapping_add((((127 as i32)) as i64))); let __b: i64 = (((128 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul((((2816 as i32)) as i64))) })).wrapping_add((((256 as i32)) as i64)))).wrapping_sub((((1 as i32)) as i64)))) & ((((!((255 as i32)))) as i64)))))) as u32);
                            { let __old = comv_size; let __nv = __old.wrapping_mul((((16 as i32)) as u32)); comv_size = __nv; __nv };
                        }
                        size = (((((((((((((((2009088 as i32)) as u32)).wrapping_add(comv_size))).wrapping_add((((4096 as i32)) as u32)))).wrapping_add((((8192 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                    } else {
                        let mut comv_size: u32 = 0 as u32;
                        {
                            comv_size = (0 as u32);
                            { let __old = comv_size; let __nv = __old.wrapping_mul((0 as u32)); comv_size = __nv; __nv };
                        }
                        size = (((((((((((((((2009088 as i32)) as u32)).wrapping_add(comv_size))).wrapping_add((((4096 as i32)) as u32)))).wrapping_add((((8192 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                    }
                }
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_decoder_persist_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 238
unsafe extern "C" fn msm_vidc_decoder_dpb_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    let mut color_fmt: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut interlace: u32 = (0 as u32);
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    color_fmt = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).value) as u32);
    if (!(is_linear_colorformat(color_fmt))) {
        if (((*(inst)).codec) != ((((16 as i32)) as u32))) {
            return size;
        }
        if (((((*(inst)).codec) == ((((16 as i32)) as u32)))) && ((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((168 as i32)) as isize))).value) != 0)))) {
            return size;
        }
    }
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    if (((((*(inst)).codec) == ((((1 as i32)) as u32)))) && ((((res_is_less_than_or_equal_to(width, height, (((1920 as i32)) as u32), (((1088 as i32)) as u32))) as i32)) != 0)) {
        interlace = (((1 as i32)) as u32);
    }
    if ((((color_fmt) == ((2 as u32)))) || (((color_fmt) == ((1 as u32))))) {
        color_fmt = (1 as u32);
        {
            let mut y_buf_size: u32 = 0 as u32;
            let mut uv_buf_size: u32 = 0 as u32;
            let mut y_meta_size: u32 = 0 as u32;
            let mut uv_meta_size: u32 = 0 as u32;
            let mut stride: u32 = 0 as u32;
            let mut _height: u32 = 0 as u32;
            let mut half_height: u32 = ((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32));
            stride = (if (((video_y_stride_bytes(color_fmt, width)) & (((video_y_stride_bytes(color_fmt, width)).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(video_y_stride_bytes(color_fmt, width)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = video_y_stride_bytes(color_fmt, width); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(video_y_stride_bytes(color_fmt, width))) } else { ((((((width).wrapping_add(video_y_stride_bytes(color_fmt, width)))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((video_y_stride_bytes(color_fmt, width)).wrapping_sub((((1 as i32)) as u32))))))) });
            _height = (if (((video_y_scanlines(color_fmt, height)) & (((video_y_scanlines(color_fmt, height)).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((half_height).wrapping_add(video_y_scanlines(color_fmt, height)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = video_y_scanlines(color_fmt, height); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(video_y_scanlines(color_fmt, height))) } else { ((((((half_height).wrapping_add(video_y_scanlines(color_fmt, height)))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((video_y_scanlines(color_fmt, height)).wrapping_sub((((1 as i32)) as u32))))))) });
            y_buf_size = ((((((((stride).wrapping_mul(_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            stride = (if (((video_uv_stride_bytes(color_fmt, width)) & (((video_uv_stride_bytes(color_fmt, width)).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(video_uv_stride_bytes(color_fmt, width)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = video_uv_stride_bytes(color_fmt, width); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(video_uv_stride_bytes(color_fmt, width))) } else { ((((((width).wrapping_add(video_uv_stride_bytes(color_fmt, width)))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((video_uv_stride_bytes(color_fmt, width)).wrapping_sub((((1 as i32)) as u32))))))) });
            _height = (if (((video_uv_scanlines(color_fmt, height)) & (((video_uv_scanlines(color_fmt, height)).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((((((half_height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(video_uv_scanlines(color_fmt, height)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = video_uv_scanlines(color_fmt, height); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(video_uv_scanlines(color_fmt, height))) } else { ((((((((((half_height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add(video_uv_scanlines(color_fmt, height)))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((video_uv_scanlines(color_fmt, height)).wrapping_sub((((1 as i32)) as u32))))))) });
            uv_buf_size = ((((((((stride).wrapping_mul(_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            stride = (if (((video_y_meta_stride(color_fmt, width)) & (((video_y_meta_stride(color_fmt, width)).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(video_y_meta_stride(color_fmt, width)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = video_y_meta_stride(color_fmt, width); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(video_y_meta_stride(color_fmt, width))) } else { (((((({ let __a: u32 = ((width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(video_y_meta_stride(color_fmt, width)))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((video_y_meta_stride(color_fmt, width)).wrapping_sub((((1 as i32)) as u32))))))) });
            _height = (if (((video_y_meta_scanlines(color_fmt, height)) & (((video_y_meta_scanlines(color_fmt, height)).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((half_height).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(video_y_meta_scanlines(color_fmt, height)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = video_y_meta_scanlines(color_fmt, height); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(video_y_meta_scanlines(color_fmt, height))) } else { (((((({ let __a: u32 = ((half_height).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(video_y_meta_scanlines(color_fmt, height)))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((video_y_meta_scanlines(color_fmt, height)).wrapping_sub((((1 as i32)) as u32))))))) });
            y_meta_size = ((((((((stride).wrapping_mul(_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            stride = (if (((video_uv_meta_stride(color_fmt, width)) & (((video_uv_meta_stride(color_fmt, width)).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((((((width).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add((((15 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(video_uv_meta_stride(color_fmt, width)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = video_uv_meta_stride(color_fmt, width); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(video_uv_meta_stride(color_fmt, width))) } else { (((((({ let __a: u32 = ((((((width).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add((((15 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(video_uv_meta_stride(color_fmt, width)))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((video_uv_meta_stride(color_fmt, width)).wrapping_sub((((1 as i32)) as u32))))))) });
            _height = (if (((video_uv_meta_scanlines(color_fmt, height)) & (((video_uv_meta_scanlines(color_fmt, height)).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = (((({ let __a: u32 = ((((((half_height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(video_uv_meta_scanlines(color_fmt, height)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = video_uv_meta_scanlines(color_fmt, height); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(video_uv_meta_scanlines(color_fmt, height))) } else { (((((({ let __a: u32 = ((((((half_height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(video_uv_meta_scanlines(color_fmt, height)))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((video_uv_meta_scanlines(color_fmt, height)).wrapping_sub((((1 as i32)) as u32))))))) });
            uv_meta_size = ((((((((stride).wrapping_mul(_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
            size = ((((((((y_buf_size).wrapping_add(uv_buf_size))).wrapping_add(y_meta_size))).wrapping_add(uv_meta_size))) << ((interlace) as u32));
        }
    } else {
        if ((((color_fmt) == ((16 as u32)))) || (((color_fmt) == ((8 as u32))))) {
            color_fmt = (8 as u32);
            {
                let mut y_data_size: u32 = 0 as u32;
                let mut uv_data_size: u32 = 0 as u32;
                let mut y_md_size: u32 = 0 as u32;
                let mut uv_md_size: u32 = 0 as u32;
                y_data_size = ((((((((video_y_stride_bytes(color_fmt, width)).wrapping_mul(video_y_scanlines(color_fmt, height)))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                uv_data_size = ((((((((video_uv_stride_bytes(color_fmt, width)).wrapping_mul(video_uv_scanlines(color_fmt, height)))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                y_md_size = ((((((((video_y_meta_stride(color_fmt, width)).wrapping_mul(video_y_meta_scanlines(color_fmt, height)))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                uv_md_size = ((((((((video_uv_meta_stride(color_fmt, width)).wrapping_mul(video_uv_meta_scanlines(color_fmt, height)))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                size = ((((((y_data_size).wrapping_add(uv_data_size))).wrapping_add(y_md_size))).wrapping_add(uv_md_size));
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_decoder_dpb_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 303
unsafe extern "C" fn msm_vidc_encoder_bin_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut num_vpp_pipes: u32 = 0 as u32;
    let mut stage: u32 = 0 as u32;
    let mut profile: u32 = 0 as u32;
    let mut ring_buf_count: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    num_vpp_pipes = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((21 as i32)) as isize))).value) as u32);
    stage = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) as u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    profile = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) as u32);
    ring_buf_count = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((94 as i32)) as isize))).value) as u32);
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        {
            let mut bitstream_size: u32 = (0 as u32);
            let mut total_bitbin_buffers: u32 = (0 as u32);
            let mut size_single_pipe: u32 = (0 as u32);
            let mut bitbin_size: u32 = (0 as u32);
            {
                let mut size_aligned_width: u32 = (0 as u32);
                let mut size_aligned_height: u32 = (0 as u32);
                let mut bitstream_size_eval: u32 = (0 as u32);
                size_aligned_width = ((((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                size_aligned_height = ((((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                if ((stage) == ((((2 as i32)) as u32))) {
                    if (((((*(inst)).hfi_rc_type) == ((((2 as i32)) as u32)))) || ((((*(inst)).hfi_rc_type) == ((((3 as i32)) as u32))))) {
                        bitstream_size_eval = ((((((size_aligned_width).wrapping_mul(size_aligned_height))).wrapping_mul((((3 as i32)) as u32)))) >> (((1 as i32)) as u32));
                    } else {
                        bitstream_size_eval = ((((size_aligned_width).wrapping_mul(size_aligned_height))).wrapping_mul((((3 as i32)) as u32)));
                        if (((*(inst)).hfi_rc_type) == ((((5 as i32)) as u32))) {
                            bitstream_size_eval = ((((bitstream_size_eval).wrapping_mul((((3 as i32)) as u32)))) >> (((2 as i32)) as u32));
                        } else {
                            if ((((size_aligned_width).wrapping_mul(size_aligned_height))) > ((((8912896 as i32)) as u32))) {
                                { let __old = bitstream_size_eval; let __nv = (__old >> (((3 as i32)) as u32)); bitstream_size_eval = __nv; __nv };
                            } else {
                                if ((((size_aligned_width).wrapping_mul(size_aligned_height))) > ((((153600 as i32)) as u32))) {
                                    { let __old = bitstream_size_eval; let __nv = (__old >> (((2 as i32)) as u32)); bitstream_size_eval = __nv; __nv };
                                }
                            }
                        }
                        if ((((profile) == ((((2 as i32)) as u32)))) || (((profile) == ((((3 as i32)) as u32))))) {
                            bitstream_size_eval = ((((bitstream_size_eval).wrapping_mul((((5 as i32)) as u32)))) >> (((2 as i32)) as u32));
                        }
                    }
                } else {
                    bitstream_size_eval = ((((size_aligned_width).wrapping_mul(size_aligned_height))).wrapping_mul((((3 as i32)) as u32)));
                }
                bitstream_size = ((((((bitstream_size_eval).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
            }
            if ((stage) == ((((2 as i32)) as u32))) {
                total_bitbin_buffers = (if ((ring_buf_count) > ((((3 as i32)) as u32))) { ring_buf_count } else { (((3 as i32)) as u32) });
                bitbin_size = { let __a: u32 = ((bitstream_size).wrapping_mul((((17 as i32)) as u32))); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                bitbin_size = ((((((bitbin_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
            } else {
                total_bitbin_buffers = (((1 as i32)) as u32);
                bitbin_size = bitstream_size;
            }
            if ((total_bitbin_buffers) > ((0 as u32))) {
                {
                    let mut size_single_pipe_eval: u32 = (0 as u32);
                    let mut sao_bin_buffer_size: u32 = (0 as u32);
                    let mut _padded_bin_sz: u32 = (0 as u32);
                    let mut size_aligned_width: u32 = (0 as u32);
                    let mut size_aligned_height: u32 = (0 as u32);
                    size_aligned_width = ((((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                    size_aligned_height = ((((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                    if ((((size_aligned_width).wrapping_mul(size_aligned_height))) > ((((8294400 as i32)) as u32))) {
                        size_single_pipe_eval = { let __a: u32 = bitbin_size; let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    } else {
                        if ((num_vpp_pipes) > ((((2 as i32)) as u32))) {
                            size_single_pipe_eval = { let __a: u32 = bitbin_size; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                        } else {
                            size_single_pipe_eval = bitbin_size;
                        }
                    }
                    if (((*(inst)).hfi_rc_type) == ((((5 as i32)) as u32))) {
                        size_single_pipe_eval = ((size_single_pipe_eval) << (((1 as i32)) as u32));
                    }
                    sao_bin_buffer_size = (((((((64 as i32)) as u32)).wrapping_mul(((((((width).wrapping_add((((32 as i32)) as u32)))).wrapping_mul(((height).wrapping_add((((32 as i32)) as u32)))))) >> (((10 as i32)) as u32))))).wrapping_add((((384 as i32)) as u32)));
                    _padded_bin_sz = ((((((size_single_pipe_eval).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                    size_single_pipe_eval = ((sao_bin_buffer_size).wrapping_add(_padded_bin_sz));
                    size_single_pipe_eval = ((((((size_single_pipe_eval).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                    size_single_pipe = size_single_pipe_eval;
                }
                bitbin_size = ((size_single_pipe).wrapping_mul(num_vpp_pipes));
                size = ((((((((((bitbin_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(total_bitbin_buffers))).wrapping_add((((512 as i32)) as u32)));
            } else {
                size = (0 as u32);
            }
        }
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            {
                let mut bitstream_size: u32 = (0 as u32);
                let mut total_bitbin_buffers: u32 = (0 as u32);
                let mut size_single_pipe: u32 = (0 as u32);
                let mut bitbin_size: u32 = (0 as u32);
                {
                    let mut size_aligned_width: u32 = (0 as u32);
                    let mut size_aligned_height: u32 = (0 as u32);
                    let mut bitstream_size_eval: u32 = (0 as u32);
                    size_aligned_width = ((((((width).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                    size_aligned_height = ((((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                    if ((stage) == ((((2 as i32)) as u32))) {
                        if (((((*(inst)).hfi_rc_type) == ((((2 as i32)) as u32)))) || ((((*(inst)).hfi_rc_type) == ((((3 as i32)) as u32))))) {
                            bitstream_size_eval = ((((((size_aligned_width).wrapping_mul(size_aligned_height))).wrapping_mul((((3 as i32)) as u32)))) >> (((1 as i32)) as u32));
                        } else {
                            bitstream_size_eval = ((((size_aligned_width).wrapping_mul(size_aligned_height))).wrapping_mul((((3 as i32)) as u32)));
                            if (((*(inst)).hfi_rc_type) == ((((5 as i32)) as u32))) {
                                bitstream_size_eval = ((((bitstream_size_eval).wrapping_mul((((3 as i32)) as u32)))) >> (((2 as i32)) as u32));
                            } else {
                                if ((((size_aligned_width).wrapping_mul(size_aligned_height))) > ((((8912896 as i32)) as u32))) {
                                    { let __old = bitstream_size_eval; let __nv = (__old >> (((3 as i32)) as u32)); bitstream_size_eval = __nv; __nv };
                                } else {
                                    if ((((size_aligned_width).wrapping_mul(size_aligned_height))) > ((((153600 as i32)) as u32))) {
                                        { let __old = bitstream_size_eval; let __nv = (__old >> (((2 as i32)) as u32)); bitstream_size_eval = __nv; __nv };
                                    }
                                }
                            }
                            if ((((profile) == ((((2 as i32)) as u32)))) || (((profile) == ((((3 as i32)) as u32))))) {
                                bitstream_size_eval = ((((bitstream_size_eval).wrapping_mul((((5 as i32)) as u32)))) >> (((2 as i32)) as u32));
                            }
                        }
                    } else {
                        bitstream_size_eval = ((((size_aligned_width).wrapping_mul(size_aligned_height))).wrapping_mul((((3 as i32)) as u32)));
                    }
                    bitstream_size = ((((((bitstream_size_eval).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                }
                if ((stage) == ((((2 as i32)) as u32))) {
                    total_bitbin_buffers = (if ((ring_buf_count) > ((((3 as i32)) as u32))) { ring_buf_count } else { (((3 as i32)) as u32) });
                    bitbin_size = { let __a: u32 = ((bitstream_size).wrapping_mul((((17 as i32)) as u32))); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    bitbin_size = ((((((bitbin_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                } else {
                    if ((false) || (((num_vpp_pipes) > ((((1 as i32)) as u32))))) {
                        total_bitbin_buffers = (((1 as i32)) as u32);
                        bitbin_size = bitstream_size;
                    }
                }
                if ((total_bitbin_buffers) > ((0 as u32))) {
                    {
                        let mut size_single_pipe_eval: u32 = (0 as u32);
                        let mut sao_bin_buffer_size: u32 = (0 as u32);
                        let mut _padded_bin_sz: u32 = (0 as u32);
                        let mut size_aligned_width: u32 = (0 as u32);
                        let mut size_aligned_height: u32 = (0 as u32);
                        size_aligned_width = ((((((width).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        size_aligned_height = ((((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        if ((((size_aligned_width).wrapping_mul(size_aligned_height))) > ((((8294400 as i32)) as u32))) {
                            size_single_pipe_eval = { let __a: u32 = bitbin_size; let __b: u32 = num_vpp_pipes; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                        } else {
                            if ((num_vpp_pipes) > ((((2 as i32)) as u32))) {
                                size_single_pipe_eval = { let __a: u32 = bitbin_size; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                            } else {
                                size_single_pipe_eval = bitbin_size;
                            }
                        }
                        if (((*(inst)).hfi_rc_type) == ((((5 as i32)) as u32))) {
                            size_single_pipe_eval = ((size_single_pipe_eval) << (((1 as i32)) as u32));
                        }
                        sao_bin_buffer_size = (((((((64 as i32)) as u32)).wrapping_mul(((((((width).wrapping_add((((32 as i32)) as u32)))).wrapping_mul(((height).wrapping_add((((32 as i32)) as u32)))))) >> (((10 as i32)) as u32))))).wrapping_add((((384 as i32)) as u32)));
                        _padded_bin_sz = ((((((size_single_pipe_eval).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                        size_single_pipe_eval = ((sao_bin_buffer_size).wrapping_add(_padded_bin_sz));
                        size_single_pipe_eval = ((((((size_single_pipe_eval).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                        size_single_pipe = size_single_pipe_eval;
                    }
                    bitbin_size = ((size_single_pipe).wrapping_mul(num_vpp_pipes));
                    size = ((((((((((bitbin_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(total_bitbin_buffers))).wrapping_add((((512 as i32)) as u32)));
                } else {
                    size = (0 as u32);
                }
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_encoder_bin_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 331
unsafe extern "C" fn msm_vidc_get_recon_buf_count(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut num_buf_recon: u32 = (0 as u32);
    let mut profile: u32 = 0 as u32;
    let mut n_bframe: i32 = 0 as i32;
    let mut ltr_count: i32 = 0 as i32;
    let mut hp_layers: i32 = (0 as i32);
    let mut hb_layers: i32 = (0 as i32);
    let mut is_hybrid_hp: bool = ((0 as i32)) != 0;
    let mut hfi_codec: u32 = (0 as u32);
    n_bframe = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((63 as i32)) as isize))).value) as i32);
    ltr_count = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((44 as i32)) as isize))).value) as i32);
    if (((*(inst)).hfi_layer_type) == ((((3 as i32)) as u32))) {
        hb_layers = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value).wrapping_add((((1 as i32)) as i64)))) as i32);
    } else {
        hp_layers = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value).wrapping_add((((1 as i32)) as i64)))) as i32);
        if (((*(inst)).hfi_layer_type) == ((((2 as i32)) as u32))) {
            is_hybrid_hp = ((1 as i32)) != 0;
        }
    }
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        hfi_codec = (((2 as i32)) as u32);
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            hfi_codec = (((4 as i32)) as u32);
        }
    }
    profile = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) as u32);
    {
        let mut num_ref: u32 = (((1 as i32)) as u32);
        if (n_bframe) != 0 {
            num_ref = (((2 as i32)) as u32);
        }
        if ((hp_layers) > ((1 as i32))) {
            if is_hybrid_hp {
                num_ref = ((((((hp_layers).wrapping_add((1 as i32)))) >> (((1 as i32)) as u32))) as u32);
            } else {
                if ((hfi_codec) == ((((4 as i32)) as u32))) {
                    num_ref = ((((((hp_layers).wrapping_add((1 as i32)))) >> (((1 as i32)) as u32))) as u32);
                } else {
                    if ((((hfi_codec) == ((((2 as i32)) as u32)))) && (((hp_layers) < ((4 as i32))))) {
                        num_ref = ((((hp_layers).wrapping_sub((1 as i32)))) as u32);
                    } else {
                        num_ref = ((hp_layers) as u32);
                    }
                }
            }
        }
        if (ltr_count) != 0 {
            num_ref = ((num_ref).wrapping_add(((ltr_count) as u32)));
        }
        if ((((hfi_codec) == ((((4 as i32)) as u32)))) && (((((profile) == ((((4 as i32)) as u32)))) || (((profile) == ((((5 as i32)) as u32))))))) {
            num_ref = (((3 as i32)) as u32);
        }
        if ((hb_layers) > ((1 as i32))) {
            num_ref = ((hb_layers) as u32);
            if ((((hfi_codec) == ((((4 as i32)) as u32)))) && (((((profile) == ((((4 as i32)) as u32)))) || (((profile) == ((((5 as i32)) as u32))))))) {
                num_ref = ((num_ref).wrapping_mul((((2 as i32)) as u32)));
            }
        }
        num_buf_recon = ((num_ref).wrapping_add((((1 as i32)) as u32)));
    }
    return num_buf_recon;
}

// source line 362
unsafe extern "C" fn msm_vidc_encoder_comv_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut num_recon: u32 = (0 as u32);
    let mut profile: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    profile = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) as u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    num_recon = msm_vidc_get_recon_buf_count(inst);
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        let mut size_colloc_mv: u32 = (0 as u32);
        let mut size_colloc_rc: u32 = (0 as u32);
        let mut mb_width: u32 = ((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32));
        let mut mb_height: u32 = ((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32));
        let mut width_in_lcus: u32 = { let __a: u32 = ((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        let mut height_in_lcus: u32 = { let __a: u32 = ((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        let mut num_lcu_in_frame: u32 = ((width_in_lcus).wrapping_mul(height_in_lcus));
        size_colloc_mv = (((((48 as i32)) as u32)).wrapping_mul(((((width_in_lcus).wrapping_mul(height_in_lcus))).wrapping_add((((32 as i32)) as u32)))));
        size_colloc_mv = ((((((((size_colloc_mv).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_recon));
        size_colloc_rc = ((((((((((mb_width).wrapping_add((((7 as i32)) as u32)))) >> (((3 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul(mb_height));
        {
            size_colloc_rc = ((((((((size_colloc_rc).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((6 as i32)) as u32)));
        }
        size = ((size_colloc_mv).wrapping_add(size_colloc_rc));
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            let mut size_colloc_mv: u32 = (0 as u32);
            let mut size_colloc_rc: u32 = (0 as u32);
            let mut mb_width: u32 = ((((width).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32));
            let mut mb_height: u32 = ((((height).wrapping_add((((15 as i32)) as u32)))) >> (((4 as i32)) as u32));
            let mut width_in_lcus: u32 = { let __a: u32 = ((((width).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            let mut height_in_lcus: u32 = { let __a: u32 = ((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            let mut num_lcu_in_frame: u32 = ((width_in_lcus).wrapping_mul(height_in_lcus));
            size_colloc_mv = (((((16 as i32)) as u32)).wrapping_mul(((((num_lcu_in_frame) << (((2 as i32)) as u32))).wrapping_add((((32 as i32)) as u32)))));
            size_colloc_mv = ((((((((size_colloc_mv).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_recon));
            size_colloc_rc = ((((((((((mb_width).wrapping_add((((7 as i32)) as u32)))) >> (((3 as i32)) as u32))).wrapping_mul((((16 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))).wrapping_mul(mb_height));
            if ((true) && (((((profile) == ((((4 as i32)) as u32)))) || (((profile) == ((((5 as i32)) as u32))))))) {
                size_colloc_rc = ((((((((size_colloc_rc).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((10 as i32)) as u32)));
            } else {
                size_colloc_rc = ((((((((size_colloc_rc).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((6 as i32)) as u32)));
            }
            size = ((size_colloc_mv).wrapping_add(size_colloc_rc));
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_encoder_comv_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 383
unsafe extern "C" fn msm_vidc_encoder_non_comv_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut num_vpp_pipes: u32 = 0 as u32;
    let mut profile: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    num_vpp_pipes = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((21 as i32)) as isize))).value) as u32);
    profile = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) as u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        {
            let mut width_in_lcus: u32 = (0 as u32);
            let mut height_in_lcus: u32 = (0 as u32);
            let mut frame_width_coded: u32 = (0 as u32);
            let mut frame_height_coded: u32 = (0 as u32);
            let mut num_lcu_in_frame: u32 = (0 as u32);
            let mut num_lcumb: u32 = (0 as u32);
            let mut frame_rc_buf_size: u32 = (0 as u32);
            width_in_lcus = { let __a: u32 = ((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            height_in_lcus = { let __a: u32 = ((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            num_lcu_in_frame = ((width_in_lcus).wrapping_mul(height_in_lcus));
            frame_width_coded = ((width_in_lcus).wrapping_mul((((16 as i32)) as u32)));
            frame_height_coded = ((height_in_lcus).wrapping_mul((((16 as i32)) as u32)));
            num_lcumb = (({ let __a: u32 = frame_height_coded; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((frame_width_coded).wrapping_add((((128 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
            {
                frame_rc_buf_size = (((((256 as i32)) as u32)).wrapping_add((((((16 as i32)) as u32)).wrapping_mul((((((14 as i32)) as u32)).wrapping_add(((((((frame_height_coded) >> (((4 as i32)) as u32))).wrapping_add((((7 as i32)) as u32)))) >> (((3 as i32)) as u32))))))));
                { let __old = frame_rc_buf_size; let __nv = __old.wrapping_mul((((11 as i32)) as u32)); frame_rc_buf_size = __nv; __nv };
                if ((num_vpp_pipes) > ((((1 as i32)) as u32))) {
                    frame_rc_buf_size = ((((((((frame_rc_buf_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                }
                {
                    frame_rc_buf_size = ((((((((frame_rc_buf_size).wrapping_add((((512 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((511 as i32)))) as u32)))).wrapping_mul((((6 as i32)) as u32)));
                }
            }
            size = (((((((((((((((((((((((((((((256 as i32)) as u32)).wrapping_add(((num_lcu_in_frame) << (((4 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((20480 as i32)) as u32)))).wrapping_add((((6144 as i32)) as u32)))).wrapping_add(frame_rc_buf_size))).wrapping_add((((((((((((256 as i32)) as u32)).wrapping_add((((((4 as i32)) as u32)).wrapping_mul(num_lcu_in_frame))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((((256 as i32)) as u32)).wrapping_add(((num_lcu_in_frame) >> (((3 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((98304 as i32)) as u32)))).wrapping_add((((2816 as i32)) as u32)))).wrapping_add((((((((((((((16 as i32)) as u32)).wrapping_mul(((((num_lcumb).wrapping_add((((7 as i32)) as u32)))) >> (((3 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((2 as i32)) as u32)))))).wrapping_add(((((((((((((((num_lcu_in_frame) << (((1 as i32)) as u32))).wrapping_add((((7 as i32)) as u32)))) & ((((!((7 as i32)))) as u32)))).wrapping_mul((((3 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))));
        }
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            {
                let mut width_in_lcus: u32 = (0 as u32);
                let mut height_in_lcus: u32 = (0 as u32);
                let mut frame_width_coded: u32 = (0 as u32);
                let mut frame_height_coded: u32 = (0 as u32);
                let mut num_lcu_in_frame: u32 = (0 as u32);
                let mut num_lcumb: u32 = (0 as u32);
                let mut frame_rc_buf_size: u32 = (0 as u32);
                width_in_lcus = { let __a: u32 = ((((width).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                height_in_lcus = { let __a: u32 = ((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                num_lcu_in_frame = ((width_in_lcus).wrapping_mul(height_in_lcus));
                frame_width_coded = ((width_in_lcus).wrapping_mul((((32 as i32)) as u32)));
                frame_height_coded = ((height_in_lcus).wrapping_mul((((32 as i32)) as u32)));
                num_lcumb = (({ let __a: u32 = frame_height_coded; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((frame_width_coded).wrapping_add((((256 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
                {
                    frame_rc_buf_size = (((((256 as i32)) as u32)).wrapping_add((((((16 as i32)) as u32)).wrapping_mul((((((14 as i32)) as u32)).wrapping_add(((((((frame_height_coded) >> (((5 as i32)) as u32))).wrapping_add((((7 as i32)) as u32)))) >> (((3 as i32)) as u32))))))));
                    { let __old = frame_rc_buf_size; let __nv = __old.wrapping_mul((((11 as i32)) as u32)); frame_rc_buf_size = __nv; __nv };
                    if ((num_vpp_pipes) > ((((1 as i32)) as u32))) {
                        frame_rc_buf_size = ((((((((frame_rc_buf_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                    }
                    if ((true) && (((((profile) == ((((4 as i32)) as u32)))) || (((profile) == ((((5 as i32)) as u32))))))) {
                        frame_rc_buf_size = ((((((((frame_rc_buf_size).wrapping_add((((512 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((511 as i32)))) as u32)))).wrapping_mul((((10 as i32)) as u32)));
                    } else {
                        frame_rc_buf_size = ((((((((frame_rc_buf_size).wrapping_add((((512 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((511 as i32)))) as u32)))).wrapping_mul((((6 as i32)) as u32)));
                    }
                }
                size = (((((((((((((((((((((((((((((((256 as i32)) as u32)).wrapping_add(((num_lcu_in_frame) << (((4 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((20480 as i32)) as u32)))).wrapping_add((((6144 as i32)) as u32)))).wrapping_add(frame_rc_buf_size))).wrapping_add((((((((((((256 as i32)) as u32)).wrapping_add((((((4 as i32)) as u32)).wrapping_mul(num_lcu_in_frame))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((((256 as i32)) as u32)).wrapping_add(((num_lcu_in_frame) >> (((3 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((98304 as i32)) as u32)))).wrapping_add((((2816 as i32)) as u32)))).wrapping_add((((((((((((((16 as i32)) as u32)).wrapping_mul(((((num_lcumb).wrapping_add((((7 as i32)) as u32)))) >> (((3 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((2 as i32)) as u32)))))).wrapping_add(((((((((((((((num_lcu_in_frame) << (((1 as i32)) as u32))).wrapping_add((((7 as i32)) as u32)))) & ((((!((7 as i32)))) as u32)))).wrapping_mul((((3 as i32)) as u32)))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((if ((true) && (((profile) == ((((2 as i32)) as u32))))) { (8192 as i32) } else { (0 as i32) })) as u32)));
            }
            { let __old = size; let __nv = __old.wrapping_add((((256 as i32)) as u32)); size = __nv; __nv };
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_encoder_non_comv_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 407
unsafe extern "C" fn msm_vidc_encoder_line_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut pixfmt: u32 = 0 as u32;
    let mut num_vpp_pipes: u32 = 0 as u32;
    let mut is_tenbit: bool = ((0 as i32)) != 0;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    num_vpp_pipes = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((21 as i32)) as isize))).value) as u32);
    pixfmt = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).value) as u32);
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    is_tenbit = ((((pixfmt) == ((16 as u32)))) || (((pixfmt) == ((8 as u32)))));
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        {
            let mut width_in_lcus: u32 = (0 as u32);
            let mut height_in_lcus: u32 = (0 as u32);
            let mut frame_width_coded: u32 = (0 as u32);
            let mut frame_height_coded: u32 = (0 as u32);
            let mut line_buff_data_size: u32 = (0 as u32);
            let mut left_line_buff_ctrl_size: u32 = (0 as u32);
            let mut left_line_buff_recon_pix_size: u32 = (0 as u32);
            let mut top_line_buff_ctrl_fe_size: u32 = (0 as u32);
            let mut left_line_buff_metadata_recon__y__size: u32 = (0 as u32);
            let mut left_line_buff_metadata_recon__uv__size: u32 = (0 as u32);
            let mut line_buff_recon_pix_size: u32 = (0 as u32);
            let mut vpss_line_buff_size: u32 = (0 as u32);
            width_in_lcus = { let __a: u32 = ((((width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            height_in_lcus = { let __a: u32 = ((((height).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            frame_width_coded = ((width_in_lcus).wrapping_mul((((16 as i32)) as u32)));
            frame_height_coded = ((height_in_lcus).wrapping_mul((((16 as i32)) as u32)));
            {
                line_buff_data_size = (((((((((((((8 as i32)) as u32)).wrapping_mul(frame_width_coded))).wrapping_add((((1024 as i32)) as u32)))).wrapping_add((((255 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((((((((((((((8 as i32)) as u32)).wrapping_mul(frame_width_coded))).wrapping_add((((1024 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add((((255 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((2 as i32)) as u32)))));
            }
            {
                left_line_buff_ctrl_size = (((({ let __a: u32 = ((frame_height_coded).wrapping_add((((15 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((5 as i32)) as u32)))).wrapping_mul((((16 as i32)) as u32)));
                if ((num_vpp_pipes) > ((((1 as i32)) as u32))) {
                    { let __old = left_line_buff_ctrl_size; let __nv = __old.wrapping_add((((512 as i32)) as u32)); left_line_buff_ctrl_size = __nv; __nv };
                    left_line_buff_ctrl_size = ((((((((left_line_buff_ctrl_size).wrapping_add((((512 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((511 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                }
                left_line_buff_ctrl_size = ((((((left_line_buff_ctrl_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
            }
            {
                left_line_buff_recon_pix_size = (((((((((((((2 as i32)) as u32)).wrapping_mul(frame_height_coded))).wrapping_add((((256 as i32)) as u32)))).wrapping_add((((((256 as i32)) << ((((num_vpp_pipes).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((((((256 as i32)) << ((((num_vpp_pipes).wrapping_sub((((1 as i32)) as u32)))) as u32))).wrapping_sub((1 as i32)))))) as u32)));
            }
            {
                top_line_buff_ctrl_fe_size = (((((256 as i32)) as u32)).wrapping_add((((((16 as i32)) as u32)).wrapping_mul(((frame_width_coded) >> (((4 as i32)) as u32))))));
                top_line_buff_ctrl_fe_size = ((((((top_line_buff_ctrl_fe_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
            }
            {
                left_line_buff_metadata_recon__y__size = (((((256 as i32)) as u32)).wrapping_add((((((64 as i32)) as u32)).wrapping_mul({ let __a: u32 = frame_height_coded; let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))));
                left_line_buff_metadata_recon__y__size = ((((((left_line_buff_metadata_recon__y__size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                left_line_buff_metadata_recon__y__size = ((left_line_buff_metadata_recon__y__size).wrapping_mul(num_vpp_pipes));
            }
            {
                left_line_buff_metadata_recon__uv__size = (((((256 as i32)) as u32)).wrapping_add((((((64 as i32)) as u32)).wrapping_mul({ let __a: u32 = frame_height_coded; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))));
                left_line_buff_metadata_recon__uv__size = ((((((left_line_buff_metadata_recon__uv__size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                left_line_buff_metadata_recon__uv__size = ((left_line_buff_metadata_recon__uv__size).wrapping_mul(num_vpp_pipes));
            }
            {
                line_buff_recon_pix_size = (((((2 as i32)) as u32)).wrapping_mul(frame_width_coded));
                line_buff_recon_pix_size = ((((((line_buff_recon_pix_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
            }
            {
                let mut vpss_4tap_top: u32 = (0 as u32);
                let mut vpss_4tap_left: u32 = (0 as u32);
                let mut vpss_div2_top: u32 = (0 as u32);
                let mut vpss_div2_left: u32 = (0 as u32);
                let mut vpss_top_lb: u32 = (0 as u32);
                let mut vpss_left_lb: u32 = (0 as u32);
                let mut size_left: u32 = (0 as u32);
                let mut size_top: u32 = (0 as u32);
                let mut color_comp: u32 = (((2 as i32)) as u32);
                vpss_4tap_top = (((((((((((if ((frame_width_coded) > (frame_height_coded)) { frame_width_coded } else { frame_height_coded })).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((3 as i32)) as u32)))) >> (((2 as i32)) as u32))) << (((4 as i32)) as u32))).wrapping_add((((256 as i32)) as u32)));
                vpss_4tap_left = (((65600 as i32)) as u32);
                vpss_div2_top = (((((((((if ((frame_width_coded) > (frame_height_coded)) { frame_width_coded } else { frame_height_coded })).wrapping_add((((3 as i32)) as u32)))) >> (((2 as i32)) as u32))) << (((4 as i32)) as u32))).wrapping_add((((256 as i32)) as u32)));
                vpss_div2_left = (((((((((((if ((frame_width_coded) > (frame_height_coded)) { frame_width_coded } else { frame_height_coded })).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((3 as i32)) as u32)))) >> (((2 as i32)) as u32))) << (((5 as i32)) as u32))).wrapping_add((((64 as i32)) as u32)));
                vpss_top_lb = ((((frame_width_coded).wrapping_add((((1 as i32)) as u32)))) << (((3 as i32)) as u32));
                vpss_left_lb = ((((frame_height_coded) << (((3 as i32)) as u32))).wrapping_mul(num_vpp_pipes));
                size_left = ((((((vpss_4tap_left).wrapping_add(vpss_div2_left))).wrapping_mul(color_comp))).wrapping_mul(num_vpp_pipes));
                size_top = ((((vpss_4tap_top).wrapping_add(vpss_div2_top))).wrapping_mul(color_comp));
                vpss_line_buff_size = ((((((size_left).wrapping_add(size_top))).wrapping_add(vpss_top_lb))).wrapping_add(vpss_left_lb));
                vpss_line_buff_size = ((((((vpss_line_buff_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
            }
            size = ((((((((((((((((((((((((((((((frame_width_coded).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add(((((((frame_width_coded).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(line_buff_data_size))).wrapping_add(left_line_buff_ctrl_size))).wrapping_add(left_line_buff_recon_pix_size))).wrapping_add(top_line_buff_ctrl_fe_size))).wrapping_add(left_line_buff_metadata_recon__y__size))).wrapping_add(left_line_buff_metadata_recon__uv__size))).wrapping_add(line_buff_recon_pix_size))).wrapping_add(vpss_line_buff_size))).wrapping_add((((((((((((((256 as i32)) as u32)).wrapping_add((((((64 as i32)) as u32)).wrapping_mul(((frame_height_coded) >> (((4 as i32)) as u32))))))).wrapping_add((((((256 as i32)) << ((((num_vpp_pipes).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((((((256 as i32)) << ((((num_vpp_pipes).wrapping_sub((((1 as i32)) as u32)))) as u32))).wrapping_sub((1 as i32)))))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add((((((((((((256 as i32)) as u32)).wrapping_add((((((16 as i32)) as u32)).wrapping_mul(((frame_width_coded) >> (((4 as i32)) as u32))))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((((16 as i32)) as u32)).wrapping_mul(((frame_width_coded) >> (((5 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))));
        }
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            {
                let mut width_in_lcus: u32 = (0 as u32);
                let mut height_in_lcus: u32 = (0 as u32);
                let mut frame_width_coded: u32 = (0 as u32);
                let mut frame_height_coded: u32 = (0 as u32);
                let mut line_buff_data_size: u32 = (0 as u32);
                let mut left_line_buff_ctrl_size: u32 = (0 as u32);
                let mut left_line_buff_recon_pix_size: u32 = (0 as u32);
                let mut top_line_buff_ctrl_fe_size: u32 = (0 as u32);
                let mut left_line_buff_metadata_recon__y__size: u32 = (0 as u32);
                let mut left_line_buff_metadata_recon__uv__size: u32 = (0 as u32);
                let mut line_buff_recon_pix_size: u32 = (0 as u32);
                let mut vpss_line_buff_size: u32 = (0 as u32);
                width_in_lcus = { let __a: u32 = ((((width).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                height_in_lcus = { let __a: u32 = ((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                frame_width_coded = ((width_in_lcus).wrapping_mul((((32 as i32)) as u32)));
                frame_height_coded = ((height_in_lcus).wrapping_mul((((32 as i32)) as u32)));
                {
                    line_buff_data_size = (if (((is_tenbit) as i32)) != 0 { (((((((((((((10 as i32)) as u32)).wrapping_mul(frame_width_coded))).wrapping_add((((1024 as i32)) as u32)))).wrapping_add((((255 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((((((((((((((10 as i32)) as u32)).wrapping_mul(frame_width_coded))).wrapping_add((((1024 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add((((255 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((2 as i32)) as u32))))) } else { (((((((((((((8 as i32)) as u32)).wrapping_mul(frame_width_coded))).wrapping_add((((1024 as i32)) as u32)))).wrapping_add((((255 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add((((((((((((((((8 as i32)) as u32)).wrapping_mul(frame_width_coded))).wrapping_add((((1024 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add((((255 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_mul((((2 as i32)) as u32))))) });
                }
                {
                    left_line_buff_ctrl_size = (((({ let __a: u32 = ((frame_height_coded).wrapping_add((((32 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((4 as i32)) as u32)))).wrapping_mul((((16 as i32)) as u32)));
                    if ((num_vpp_pipes) > ((((1 as i32)) as u32))) {
                        { let __old = left_line_buff_ctrl_size; let __nv = __old.wrapping_add((((512 as i32)) as u32)); left_line_buff_ctrl_size = __nv; __nv };
                        left_line_buff_ctrl_size = ((((((((left_line_buff_ctrl_size).wrapping_add((((512 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((511 as i32)))) as u32)))).wrapping_mul(num_vpp_pipes));
                    }
                    left_line_buff_ctrl_size = ((((((left_line_buff_ctrl_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                }
                {
                    left_line_buff_recon_pix_size = ((((((((((((((((((is_tenbit) as i32)).wrapping_add((1 as i32)))).wrapping_mul((2 as i32)))) as u32)).wrapping_mul(frame_height_coded))).wrapping_add((((256 as i32)) as u32)))).wrapping_add((((((256 as i32)) << ((((num_vpp_pipes).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((((((256 as i32)) << ((((num_vpp_pipes).wrapping_sub((((1 as i32)) as u32)))) as u32))).wrapping_sub((1 as i32)))))) as u32)));
                }
                {
                    top_line_buff_ctrl_fe_size = (((((64 as i32)) as u32)).wrapping_mul(((frame_width_coded) >> (((5 as i32)) as u32))));
                    top_line_buff_ctrl_fe_size = ((((((top_line_buff_ctrl_fe_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                }
                {
                    left_line_buff_metadata_recon__y__size = (((((256 as i32)) as u32)).wrapping_add((((((64 as i32)) as u32)).wrapping_mul({ let __a: u32 = frame_height_coded; let __b: u32 = (((((8 as i32)).wrapping_mul((if (((is_tenbit) as i32)) != 0 { (4 as i32) } else { (8 as i32) })))) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))));
                    left_line_buff_metadata_recon__y__size = ((((((left_line_buff_metadata_recon__y__size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                    left_line_buff_metadata_recon__y__size = ((left_line_buff_metadata_recon__y__size).wrapping_mul(num_vpp_pipes));
                }
                {
                    left_line_buff_metadata_recon__uv__size = (((((256 as i32)) as u32)).wrapping_add((((((64 as i32)) as u32)).wrapping_mul({ let __a: u32 = frame_height_coded; let __b: u32 = (((((4 as i32)).wrapping_mul((if (((is_tenbit) as i32)) != 0 { (4 as i32) } else { (8 as i32) })))) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))));
                    left_line_buff_metadata_recon__uv__size = ((((((left_line_buff_metadata_recon__uv__size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                    left_line_buff_metadata_recon__uv__size = ((left_line_buff_metadata_recon__uv__size).wrapping_mul(num_vpp_pipes));
                }
                {
                    line_buff_recon_pix_size = (((((if (((is_tenbit) as i32)) != 0 { (3 as i32) } else { (2 as i32) })) as u32)).wrapping_mul(frame_width_coded));
                    line_buff_recon_pix_size = ((((((line_buff_recon_pix_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                }
                {
                    let mut vpss_4tap_top: u32 = (0 as u32);
                    let mut vpss_4tap_left: u32 = (0 as u32);
                    let mut vpss_div2_top: u32 = (0 as u32);
                    let mut vpss_div2_left: u32 = (0 as u32);
                    let mut vpss_top_lb: u32 = (0 as u32);
                    let mut vpss_left_lb: u32 = (0 as u32);
                    let mut size_left: u32 = (0 as u32);
                    let mut size_top: u32 = (0 as u32);
                    let mut color_comp: u32 = (((2 as i32)) as u32);
                    vpss_4tap_top = (((((((((((if ((frame_width_coded) > (frame_height_coded)) { frame_width_coded } else { frame_height_coded })).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((3 as i32)) as u32)))) >> (((2 as i32)) as u32))) << (((4 as i32)) as u32))).wrapping_add((((256 as i32)) as u32)));
                    vpss_4tap_left = (((65600 as i32)) as u32);
                    vpss_div2_top = (((((((((if ((frame_width_coded) > (frame_height_coded)) { frame_width_coded } else { frame_height_coded })).wrapping_add((((3 as i32)) as u32)))) >> (((2 as i32)) as u32))) << (((4 as i32)) as u32))).wrapping_add((((256 as i32)) as u32)));
                    vpss_div2_left = (((((((((((if ((frame_width_coded) > (frame_height_coded)) { frame_width_coded } else { frame_height_coded })).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((3 as i32)) as u32)))) >> (((2 as i32)) as u32))) << (((5 as i32)) as u32))).wrapping_add((((64 as i32)) as u32)));
                    vpss_top_lb = ((((frame_width_coded).wrapping_add((((1 as i32)) as u32)))) << (((3 as i32)) as u32));
                    vpss_left_lb = ((((frame_height_coded) << (((3 as i32)) as u32))).wrapping_mul(num_vpp_pipes));
                    size_left = ((((((vpss_4tap_left).wrapping_add(vpss_div2_left))).wrapping_mul(color_comp))).wrapping_mul(num_vpp_pipes));
                    size_top = ((((vpss_4tap_top).wrapping_add(vpss_div2_top))).wrapping_mul(color_comp));
                    vpss_line_buff_size = ((((((size_left).wrapping_add(size_top))).wrapping_add(vpss_top_lb))).wrapping_add(vpss_left_lb));
                    vpss_line_buff_size = ((((((vpss_line_buff_size).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)));
                }
                size = ((((((((((((((((((((((((((((((frame_width_coded).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))).wrapping_add(((((((frame_width_coded).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add(line_buff_data_size))).wrapping_add(left_line_buff_ctrl_size))).wrapping_add(left_line_buff_recon_pix_size))).wrapping_add(top_line_buff_ctrl_fe_size))).wrapping_add(left_line_buff_metadata_recon__y__size))).wrapping_add(left_line_buff_metadata_recon__uv__size))).wrapping_add(line_buff_recon_pix_size))).wrapping_add(vpss_line_buff_size))).wrapping_add((((((((((((((256 as i32)) as u32)).wrapping_add((((((64 as i32)) as u32)).wrapping_mul(((frame_height_coded) >> (((4 as i32)) as u32))))))).wrapping_add((((((256 as i32)) << ((((num_vpp_pipes).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((((((256 as i32)) << ((((num_vpp_pipes).wrapping_sub((((1 as i32)) as u32)))) as u32))).wrapping_sub((1 as i32)))))) as u32)))).wrapping_mul(num_vpp_pipes))))).wrapping_add((((((((((((256 as i32)) as u32)).wrapping_add((((((16 as i32)) as u32)).wrapping_mul(((frame_width_coded) >> (((4 as i32)) as u32))))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))))).wrapping_add((((((((((((16 as i32)) as u32)).wrapping_mul(((frame_width_coded) >> (((5 as i32)) as u32))))).wrapping_add((((256 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((255 as i32)))) as u32)))));
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_encoder_line_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 433
unsafe extern "C" fn msm_vidc_encoder_dpb_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut pixfmt: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut is_tenbit: bool = false;
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    pixfmt = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).value) as u32);
    is_tenbit = ((((pixfmt) == ((16 as u32)))) || (((pixfmt) == ((8 as u32)))));
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        {
            let mut metadata_stride: u32 = 0 as u32;
            let mut metadata_buf_height: u32 = 0 as u32;
            let mut meta_size_y: u32 = 0 as u32;
            let mut meta_size_c: u32 = 0 as u32;
            let mut ten_bit_ref_buf_size: u32 = (0 as u32);
            let mut ref_buf_size: u32 = (0 as u32);
            {
                {
                    let mut u_buffer_width: u32 = (0 as u32);
                    let mut u_buffer_height: u32 = (0 as u32);
                    let mut u_chroma_buffer_height: u32 = (0 as u32);
                    u_buffer_height = ((((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                    u_chroma_buffer_height = ((height) >> (((1 as i32)) as u32));
                    u_chroma_buffer_height = ((((((u_chroma_buffer_height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                    u_buffer_width = ((((((width).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)));
                    ref_buf_size = ((((u_buffer_height).wrapping_add(u_chroma_buffer_height))).wrapping_mul(u_buffer_width));
                }
                metadata_stride = (((((({ let __a: u32 = ((width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)));
                metadata_buf_height = (((((({ let __a: u32 = ((height).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                meta_size_y = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                meta_size_c = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                size = ((((ref_buf_size).wrapping_add(meta_size_y))).wrapping_add(meta_size_c));
            }
        }
    } else {
        if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
            {
                let mut metadata_stride: u32 = 0 as u32;
                let mut metadata_buf_height: u32 = 0 as u32;
                let mut meta_size_y: u32 = 0 as u32;
                let mut meta_size_c: u32 = 0 as u32;
                let mut ten_bit_ref_buf_size: u32 = (0 as u32);
                let mut ref_buf_size: u32 = (0 as u32);
                if (!(is_tenbit)) {
                    {
                        let mut u_buffer_width: u32 = (0 as u32);
                        let mut u_buffer_height: u32 = (0 as u32);
                        let mut u_chroma_buffer_height: u32 = (0 as u32);
                        u_buffer_height = ((((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        u_chroma_buffer_height = ((height) >> (((1 as i32)) as u32));
                        u_chroma_buffer_height = ((((((u_chroma_buffer_height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        u_buffer_width = ((((((width).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)));
                        ref_buf_size = ((((u_buffer_height).wrapping_add(u_chroma_buffer_height))).wrapping_mul(u_buffer_width));
                    }
                    metadata_stride = (((((({ let __a: u32 = ((width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)));
                    metadata_buf_height = (((((({ let __a: u32 = ((height).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                    meta_size_y = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                    meta_size_c = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                    size = ((((ref_buf_size).wrapping_add(meta_size_y))).wrapping_add(meta_size_c));
                } else {
                    {
                        let mut ref_buf_height: u32 = (0 as u32);
                        let mut ref_luma_stride_in_bytes: u32 = (0 as u32);
                        let mut u_ref_stride: u32 = (0 as u32);
                        let mut luma_size: u32 = (0 as u32);
                        let mut ref_chrm_height_in_bytes: u32 = (0 as u32);
                        let mut chroma_size: u32 = (0 as u32);
                        let mut ref_buf_size: u32 = (0 as u32);
                        ref_buf_height = ((((height).wrapping_add((((31 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        ref_luma_stride_in_bytes = (({ let __a: u32 = ((((width).wrapping_add((((192 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((192 as i32)) as u32)));
                        u_ref_stride = (((((4 as i32)) as u32)).wrapping_mul({ let __a: u32 = ref_luma_stride_in_bytes; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
                        u_ref_stride = ((((u_ref_stride).wrapping_add((((127 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)));
                        luma_size = ((ref_buf_height).wrapping_mul(u_ref_stride));
                        ref_chrm_height_in_bytes = ((((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add((((31 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        chroma_size = ((u_ref_stride).wrapping_mul(ref_chrm_height_in_bytes));
                        luma_size = ((((luma_size).wrapping_add((((4095 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                        chroma_size = ((((chroma_size).wrapping_add((((4095 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                        ref_buf_size = ((luma_size).wrapping_add(chroma_size));
                        ten_bit_ref_buf_size = ref_buf_size;
                    }
                    metadata_stride = (((((({ let __a: u32 = ((width).wrapping_add((((47 as i32)) as u32))); let __b: u32 = (((48 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)));
                    metadata_buf_height = (((((({ let __a: u32 = ((height).wrapping_add((((3 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                    meta_size_y = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                    meta_size_c = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                    size = ((((ten_bit_ref_buf_size).wrapping_add(meta_size_y))).wrapping_add(meta_size_c));
                }
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_encoder_dpb_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 456
unsafe extern "C" fn msm_vidc_encoder_arp_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    {
        size = (((204800 as i32)) as u32);
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_encoder_arp_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 465
unsafe extern "C" fn msm_vidc_encoder_vpss_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut size: u32 = (0 as u32);
    let mut ds_enable: bool = ((0 as i32)) != 0;
    let mut is_tenbit: bool = ((0 as i32)) != 0;
    let mut blur: bool = ((0 as i32)) != 0;
    let mut rotation_val: u32 = (0 as u32);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut driver_colorfmt: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    ds_enable = is_scaling_enabled(inst);
    msm_vidc_v4l2_to_hfi_enum(inst, (((103 as i32)) as u32), (((&raw mut (rotation_val))) as *mut u32));
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    if is_rotation_90_or_270(inst) {
        width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
        height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    } else {
        width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
        height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    }
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
    driver_colorfmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_encoder_vpss_size_iris35\0".as_ptr()) as *const u8));
    is_tenbit = is_10bit_colorformat(driver_colorfmt);
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((67 as i32)) as isize))).value) != ((0 as i64))) {
        blur = ((1 as i32)) != 0;
    }
    {
        size = (0 as u32);
        if (((((ds_enable) as i32)) != 0) || ((((blur) as i32)) != 0)) {
            {
                let mut metadata_stride: u32 = 0 as u32;
                let mut metadata_buf_height: u32 = 0 as u32;
                let mut meta_size_y: u32 = 0 as u32;
                let mut meta_size_c: u32 = 0 as u32;
                let mut ten_bit_ref_buf_size: u32 = (0 as u32);
                let mut ref_buf_size: u32 = (0 as u32);
                if (!(is_tenbit)) {
                    {
                        let mut u_buffer_width: u32 = (0 as u32);
                        let mut u_buffer_height: u32 = (0 as u32);
                        let mut u_chroma_buffer_height: u32 = (0 as u32);
                        u_buffer_height = ((((((height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        u_chroma_buffer_height = ((height) >> (((1 as i32)) as u32));
                        u_chroma_buffer_height = ((((((u_chroma_buffer_height).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        u_buffer_width = ((((((width).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)));
                        ref_buf_size = ((((u_buffer_height).wrapping_add(u_chroma_buffer_height))).wrapping_mul(u_buffer_width));
                    }
                    metadata_stride = (((((({ let __a: u32 = ((width).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)));
                    metadata_buf_height = (((((({ let __a: u32 = ((height).wrapping_add((((7 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                    meta_size_y = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                    meta_size_c = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                    size = ((((ref_buf_size).wrapping_add(meta_size_y))).wrapping_add(meta_size_c));
                } else {
                    {
                        let mut ref_buf_height: u32 = (0 as u32);
                        let mut ref_luma_stride_in_bytes: u32 = (0 as u32);
                        let mut u_ref_stride: u32 = (0 as u32);
                        let mut luma_size: u32 = (0 as u32);
                        let mut ref_chrm_height_in_bytes: u32 = (0 as u32);
                        let mut chroma_size: u32 = (0 as u32);
                        let mut ref_buf_size: u32 = (0 as u32);
                        ref_buf_height = ((((height).wrapping_add((((31 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        ref_luma_stride_in_bytes = (({ let __a: u32 = ((((width).wrapping_add((((192 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((192 as i32)) as u32)));
                        u_ref_stride = (((((4 as i32)) as u32)).wrapping_mul({ let __a: u32 = ref_luma_stride_in_bytes; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
                        u_ref_stride = ((((u_ref_stride).wrapping_add((((127 as i32)) as u32)))) & ((((!((127 as i32)))) as u32)));
                        luma_size = ((ref_buf_height).wrapping_mul(u_ref_stride));
                        ref_chrm_height_in_bytes = ((((((((height).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))).wrapping_add((((31 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
                        chroma_size = ((u_ref_stride).wrapping_mul(ref_chrm_height_in_bytes));
                        luma_size = ((((luma_size).wrapping_add((((4095 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                        chroma_size = ((((chroma_size).wrapping_add((((4095 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                        ref_buf_size = ((luma_size).wrapping_add(chroma_size));
                        ten_bit_ref_buf_size = ref_buf_size;
                    }
                    metadata_stride = (((((({ let __a: u32 = ((width).wrapping_add((((47 as i32)) as u32))); let __b: u32 = (((48 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((63 as i32)))) as u32)));
                    metadata_buf_height = (((((({ let __a: u32 = ((height).wrapping_add((((3 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((15 as i32)))) as u32)));
                    meta_size_y = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                    meta_size_c = ((((((((metadata_stride).wrapping_mul(metadata_buf_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
                    size = ((((ten_bit_ref_buf_size).wrapping_add(meta_size_y))).wrapping_add(meta_size_c));
                }
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: size %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_encoder_vpss_size_iris35\0".as_ptr()) as *const u8), size) };
        }
    }
    return size;
}

// source line 502
unsafe extern "C" fn msm_vidc_encoder_output_size_iris35(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut frame_size: u32 = 0 as u32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut is_ten_bit: bool = ((0 as i32)) != 0;
    let mut bitrate_mode: i32 = 0 as i32;
    let mut frame_rc: i32 = 0 as i32;
    let mut hfi_rc_type: u32 = (0 as u32);
    let mut codec: u32 = 0 as u32;
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    codec = v4l2_codec_to_driver(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_encoder_output_size_iris35\0".as_ptr()) as *const u8));
    if ((((codec) == ((((2 as i32)) as u32)))) || (((codec) == ((((8 as i32)) as u32))))) {
        is_ten_bit = ((1 as i32)) != 0;
    }
    bitrate_mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((110 as i32)) as isize))).value) as i32);
    frame_rc = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((113 as i32)) as isize))).value) as i32);
    if (((!((frame_rc) != 0))) && ((!(is_image_session(inst))))) {
        hfi_rc_type = (((3 as i32)) as u32);
    } else {
        if ((bitrate_mode) == ((2 as i32))) {
            hfi_rc_type = (((2 as i32)) as u32);
        }
    }
    {
        let mut aligned_width: u32 = 0 as u32;
        let mut aligned_height: u32 = 0 as u32;
        let mut bitstream_size: u32 = 0 as u32;
        let mut yuv_size: u32 = 0 as u32;
        aligned_width = ((((((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32)).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
        aligned_height = ((((((core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32)).wrapping_add((((32 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((31 as i32)))) as u32)));
        bitstream_size = ((((aligned_width).wrapping_mul(aligned_height))).wrapping_mul((((3 as i32)) as u32)));
        yuv_size = ((((((aligned_width).wrapping_mul(aligned_height))).wrapping_mul((((3 as i32)) as u32)))) >> (((1 as i32)) as u32));
        if ((((aligned_width).wrapping_mul(aligned_height))) > ((((8912896 as i32)) as u32))) {
            bitstream_size = ((bitstream_size) >> (((3 as i32)) as u32));
        } else {
            if ((((aligned_width).wrapping_mul(aligned_height))) > ((((921600 as i32)) as u32))) {
                bitstream_size = ((bitstream_size) >> (((2 as i32)) as u32));
            } else {
            }
        }
        if ((((((hfi_rc_type) == ((((2 as i32)) as u32)))) || (((hfi_rc_type) == ((((3 as i32)) as u32)))))) && (((bitstream_size) < (yuv_size)))) {
            bitstream_size = ((bitstream_size) << (((1 as i32)) as u32));
        }
        if is_ten_bit {
            bitstream_size = ((bitstream_size).wrapping_add(((bitstream_size) >> (((2 as i32)) as u32))));
        }
        frame_size = ((((((bitstream_size).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((((!((4095 as i32)))) as u32)));
    }
    frame_size = msm_vidc_enc_delivery_mode_based_output_buf_size(inst, frame_size);
    return frame_size;
}

// source line 536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_buffer_size_iris35(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut size: u32 = 0 as u32;
    let mut buf_type_handle_size: u32 = 0 as u32;
    let mut buf_type_handle_arr: *const msm_vidc_buf_type_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_vidc_buf_type_handle);
    static dec_buf_type_handle: [msm_vidc_buf_type_handle; 11] = unsafe { { let mut __init: [msm_vidc_buf_type_handle; 11] = core::mem::zeroed();
__init[0].r#type = (((1 as i32)) as u32);
__init[0].handle = Some(msm_vidc_decoder_input_size);
__init[1].r#type = (((2 as i32)) as u32);
__init[1].handle = Some(msm_vidc_decoder_output_size);
__init[2].r#type = (((3 as i32)) as u32);
__init[2].handle = Some(msm_vidc_decoder_input_meta_size);
__init[3].r#type = (((4 as i32)) as u32);
__init[3].handle = Some(msm_vidc_decoder_output_meta_size);
__init[4].r#type = (((7 as i32)) as u32);
__init[4].handle = Some(msm_vidc_decoder_bin_size_iris35);
__init[5].r#type = (((9 as i32)) as u32);
__init[5].handle = Some(msm_vidc_decoder_comv_size_iris35);
__init[6].r#type = (((10 as i32)) as u32);
__init[6].handle = Some(msm_vidc_decoder_non_comv_size_iris35);
__init[7].r#type = (((11 as i32)) as u32);
__init[7].handle = Some(msm_vidc_decoder_line_size_iris35);
__init[8].r#type = (((13 as i32)) as u32);
__init[8].handle = Some(msm_vidc_decoder_persist_size_iris35);
__init[9].r#type = (((12 as i32)) as u32);
__init[9].handle = Some(msm_vidc_decoder_dpb_size_iris35);
__init[10].r#type = (((15 as i32)) as u32);
__init[10].handle = Some(msm_vidc_decoder_partial_data_size_iris35);
__init } };
    static enc_buf_type_handle: [msm_vidc_buf_type_handle; 11] = unsafe { { let mut __init: [msm_vidc_buf_type_handle; 11] = core::mem::zeroed();
__init[0].r#type = (((1 as i32)) as u32);
__init[0].handle = Some(msm_vidc_encoder_input_size);
__init[1].r#type = (((2 as i32)) as u32);
__init[1].handle = Some(msm_vidc_encoder_output_size_iris35);
__init[2].r#type = (((3 as i32)) as u32);
__init[2].handle = Some(msm_vidc_encoder_input_meta_size);
__init[3].r#type = (((4 as i32)) as u32);
__init[3].handle = Some(msm_vidc_encoder_output_meta_size);
__init[4].r#type = (((7 as i32)) as u32);
__init[4].handle = Some(msm_vidc_encoder_bin_size_iris35);
__init[5].r#type = (((9 as i32)) as u32);
__init[5].handle = Some(msm_vidc_encoder_comv_size_iris35);
__init[6].r#type = (((10 as i32)) as u32);
__init[6].handle = Some(msm_vidc_encoder_non_comv_size_iris35);
__init[7].r#type = (((11 as i32)) as u32);
__init[7].handle = Some(msm_vidc_encoder_line_size_iris35);
__init[8].r#type = (((12 as i32)) as u32);
__init[8].handle = Some(msm_vidc_encoder_dpb_size_iris35);
__init[9].r#type = (((8 as i32)) as u32);
__init[9].handle = Some(msm_vidc_encoder_arp_size_iris35);
__init[10].r#type = (((14 as i32)) as u32);
__init[10].handle = Some(msm_vidc_encoder_vpss_size_iris35);
__init } };
    '__lbl_exit: {
        size = (0 as u32);
        buf_type_handle_size = (0 as u32);
        buf_type_handle_arr = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_vidc_buf_type_handle);
        if is_decode_session(inst) {
            buf_type_handle_size = (((11 as u64)) as u32);
            buf_type_handle_arr = (((&raw const (dec_buf_type_handle))) as *const msm_vidc_buf_type_handle);
        } else {
            if is_encode_session(inst) {
                buf_type_handle_size = (((11 as u64)) as u32);
                buf_type_handle_arr = (((&raw const (enc_buf_type_handle))) as *const msm_vidc_buf_type_handle);
            }
        }
        if (((!(!(buf_type_handle_arr).is_null()))) || ((!((buf_type_handle_size) != 0)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_buffer_size_iris35\0".as_ptr()) as *const u8), (*(inst)).domain) };
                }
            }
            return ((size) as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (buf_type_handle_size))) { break '__kf_loop_1; }
                if ((((*(buf_type_handle_arr).wrapping_offset((i) as isize))).r#type) == (buffer_type)) {
                    size = ((((*(buf_type_handle_arr).wrapping_offset((i) as isize))).handle).unwrap_unchecked())(inst);
                    break '__kf_loop_1;
                }
            }
        }
        if ((((i) as u32)) == (buf_type_handle_size)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unknown buffer type %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_buffer_size_iris35\0".as_ptr()) as *const u8), buffer_type) };
                }
            }
            break '__lbl_exit;
        }
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: buffer_size: type: %11s,  size: %9u\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name(buffer_type), size) };
            }
        }
    } // label: exit
    return ((size) as i32);
    0 as i32
}

// source line 603
unsafe extern "C" fn msm_vidc_input_min_count_iris35(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut input_min_count: u32 = (0 as u32);
    let mut hfi_codec: u32 = (0 as u32);
    let mut profile: u32 = 0 as u32;
    let mut total_hb_layer: u32 = (0 as u32);
    if is_decode_session(inst) {
        input_min_count = (((4 as i32)) as u32);
    } else {
        if is_encode_session(inst) {
            total_hb_layer = (((if (((is_hierb_type_requested(inst)) as i32)) != 0 { ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value).wrapping_add((((1 as i32)) as i64))) } else { (0 as i64) })) as u32);
            if (((((*(inst)).codec) == ((((1 as i32)) as u32)))) && ((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((131 as i32)) as isize))).value) != 0)))) {
                total_hb_layer = (0 as u32);
            }
            if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
                hfi_codec = (((2 as i32)) as u32);
            } else {
                if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((8 as i32)) as u32))))) {
                    hfi_codec = (((4 as i32)) as u32);
                }
            }
            profile = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((58 as i32)) as isize))).value) as u32);
            {
                input_min_count = (((3 as i32)) as u32);
                if ((total_hb_layer) >= ((((2 as i32)) as u32))) {
                    input_min_count = (((((((1 as i32)) << ((((total_hb_layer).wrapping_sub((((1 as i32)) as u32)))) as u32))).wrapping_add((2 as i32)))) as u32);
                    if ((((profile) == ((((4 as i32)) as u32)))) && (((((hfi_codec) == ((((4 as i32)) as u32)))) || (((hfi_codec) == ((((5 as i32)) as u32))))))) {
                        input_min_count = (((((((((((1 as i32)) << ((((total_hb_layer).wrapping_sub((((1 as i32)) as u32)))) as u32))).wrapping_mul((2 as i32)))).wrapping_sub((1 as i32)))).wrapping_add((2 as i32)))) as u32);
                    }
                }
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid domain %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_min_count_iris35\0".as_ptr()) as *const u8), (*(inst)).domain) };
                }
            }
            return (0 as i32);
        }
    }
    if (((((is_thumbnail_session(inst)) as i32)) != 0) || ((((is_image_session(inst)) as i32)) != 0)) {
        input_min_count = (((1 as i32)) as u32);
    }
    return ((input_min_count) as i32);
}

// source line 638
unsafe extern "C" fn msm_buffer_dpb_count(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut count: i32 = (0 as i32);
    if is_encode_session(inst) {
        return ((msm_vidc_get_recon_buf_count(inst)) as i32);
    }
    if is_split_mode_enabled(inst) {
        count = (((if ((*(inst)).fw_min_count) != 0 { (*(inst)).fw_min_count } else { (((*(inst)).buffers).output).min_count })) as i32);
    }
    return count;
}

// source line 655
unsafe extern "C" fn msm_buffer_delivery_mode_based_min_count_iris35(mut inst: *mut msm_vidc_inst, mut count: u32) -> i32 {
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut total_num_slices: u32 = (((1 as i32)) as u32);
    let mut hfi_codec: u32 = (0 as u32);
    let mut max_mbs_per_slice: u32 = (0 as u32);
    let mut slice_mode: u32 = (0 as u32);
    let mut delivery_mode: u32 = (0 as u32);
    slice_mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((69 as i32)) as isize))).value) as u32);
    delivery_mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((51 as i32)) as isize))).value) as u32);
    if ((((slice_mode) != ((((1 as i32)) as u32)))) || ((!((delivery_mode) != 0)))) {
        return ((count) as i32);
    }
    f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
    width = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32);
    max_mbs_per_slice = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((149 as i32)) as isize))).value) as u32);
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        hfi_codec = (((2 as i32)) as u32);
    } else {
        if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
            hfi_codec = (((4 as i32)) as u32);
        }
    }
    {
        let mut tile_size: u32 = 0 as u32;
        let mut tile_count: u32 = 0 as u32;
        let mut last_tile_size: u32 = 0 as u32;
        let mut slice_count_per_tile: u32 = 0 as u32;
        let mut slice_count_in_last_tile: u32 = 0 as u32;
        let mut mbs_in_one_tile: u32 = 0 as u32;
        let mut mbs_in_last_tile: u32 = 0 as u32;
        let mut frame_width_coded: u32 = 0 as u32;
        let mut frame_height_coded: u32 = 0 as u32;
        let mut lcu_size: u32 = 0 as u32;
        lcu_size = (((if ((hfi_codec) == ((((4 as i32)) as u32))) { (32 as i32) } else { (16 as i32) })) as u32);
        frame_width_coded = (if (((lcu_size) & (((lcu_size).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((width).wrapping_add(lcu_size))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(lcu_size)) } else { ((((((width).wrapping_add(lcu_size))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((lcu_size).wrapping_sub((((1 as i32)) as u32))))))) });
        frame_height_coded = (if (((lcu_size) & (((lcu_size).wrapping_sub((((1 as i32)) as u32)))))) != 0 { (({ let __a: u32 = ((((height).wrapping_add(lcu_size))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(lcu_size)) } else { ((((((height).wrapping_add(lcu_size))).wrapping_sub((((1 as i32)) as u32)))) & ((!(((lcu_size).wrapping_sub((((1 as i32)) as u32))))))) });
        {
            let mut without_tile_enc_width: u32 = 0 as u32;
            let mut min_tile_size: u32 = (((352 as i32)) as u32);
            let mut fixed_tile_width: u32 = (((960 as i32)) as u32);
            without_tile_enc_width = ((min_tile_size).wrapping_add(fixed_tile_width));
            if ((((hfi_codec) == ((((4 as i32)) as u32)))) && (((frame_width_coded) > (without_tile_enc_width)))) {
                tile_size = fixed_tile_width;
                tile_count = { let __a: u32 = ((((frame_width_coded).wrapping_add(tile_size))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = tile_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                last_tile_size = ((frame_width_coded).wrapping_sub(((tile_size).wrapping_mul(((tile_count).wrapping_sub((((1 as i32)) as u32)))))));
                if ((last_tile_size) < (min_tile_size)) {
                    { let __old = tile_count; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); tile_count = __nv; __nv };
                    last_tile_size = ((tile_size).wrapping_add(min_tile_size));
                }
            } else {
                tile_size = frame_width_coded;
                tile_count = (((1 as i32)) as u32);
                last_tile_size = (0 as u32);
            }
        }
        mbs_in_one_tile = { let __a: u32 = ((tile_size).wrapping_mul(frame_height_coded)); let __b: u32 = ((lcu_size).wrapping_mul(lcu_size)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        slice_count_per_tile = { let __a: u32 = ((((mbs_in_one_tile).wrapping_add(max_mbs_per_slice))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = max_mbs_per_slice; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if (last_tile_size) != 0 {
            mbs_in_last_tile = { let __a: u32 = ((last_tile_size).wrapping_mul(frame_height_coded)); let __b: u32 = ((lcu_size).wrapping_mul(lcu_size)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            slice_count_in_last_tile = { let __a: u32 = ((((mbs_in_last_tile).wrapping_add(max_mbs_per_slice))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = max_mbs_per_slice; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            total_num_slices = ((((slice_count_per_tile).wrapping_mul(((tile_count).wrapping_sub((((1 as i32)) as u32)))))).wrapping_add(slice_count_in_last_tile));
        } else {
            total_num_slices = ((slice_count_per_tile).wrapping_mul(tile_count));
        }
    }
    return ((((total_num_slices).wrapping_mul(count))) as i32);
}

// source line 689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_buffer_min_count_iris35(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> i32 {
    let mut count: i32 = (0 as i32);
    match ((buffer_type) as i128) {
        1 | 3 => '__kf_sw_1: {
            count = msm_vidc_input_min_count_iris35(inst);
            break '__kf_sw_1;
        },
        2 | 4 => '__kf_sw_1: {
            count = ((msm_vidc_output_min_count(inst)) as i32);
            count = msm_buffer_delivery_mode_based_min_count_iris35(inst, ((count) as u32));
            break '__kf_sw_1;
        },
        7 | 9 | 10 | 11 | 13 | 8 | 14 | 15 => '__kf_sw_1: {
            count = ((msm_vidc_internal_buffer_count(inst, buffer_type)) as i32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            count = msm_buffer_dpb_count(inst);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s:   min_count: type: %11s, count: %9u\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name(buffer_type), count) };
        }
    }
    return count;
}

// source line 725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_buffer_extra_count_iris35(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> i32 {
    let mut count: i32 = (0 as i32);
    match ((buffer_type) as i128) {
        1 | 3 => '__kf_sw_1: {
            count = ((msm_vidc_input_extra_count(inst)) as i32);
            break '__kf_sw_1;
        },
        2 | 4 => '__kf_sw_1: {
            count = ((msm_vidc_output_extra_count(inst)) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: extra_count: type: %11s, count: %9u\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name(buffer_type), count) };
        }
    }
    return count;
}

