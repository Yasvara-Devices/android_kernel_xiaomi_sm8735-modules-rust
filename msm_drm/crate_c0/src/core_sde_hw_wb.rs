// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_wb
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_wb.c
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
    pub static mut dither_depth_map: [u32; 9] = unsafe { { let mut __init: [u32; 9] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (0 as u32);
__init[5] = (((1 as i32)) as u32);
__init[6] = (((2 as i32)) as u32);
__init[7] = (((3 as i32)) as u32);
__init[8] = (((3 as i32)) as u32);
__init } };
}
use __globals::dither_depth_map;

// source line 58
unsafe extern "C" fn _wb_offset(mut wb: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_wb_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).wb_count))) { break '__kf_loop_1; }
            if ((wb) == (((*((((&raw mut (*(m)).wb)) as *mut sde_wb_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).wb)) as *mut sde_wb_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).wb)) as *mut sde_wb_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((256 as i32)) as u32);
                return (((((((&raw mut (*(m)).wb)) as *mut sde_wb_cfg)).wrapping_offset((i) as isize))) as *mut sde_wb_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_wb_cfg);
}

// source line 78
unsafe extern "C" fn _sde_hw_cwb_ctrl_init(mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) {
    let mut i: i32 = 0 as i32;
    let mut blk_off: u32 = 0 as u32;
    let mut name: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (!(!(b).is_null())) {
        return;
    }
    (*(b)).base_off = addr;
    (*(b)).blk_off = (*((((&raw mut (*(m)).cwb_blk_off)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(b)).length = (((32 as i32)) as u32);
    (*(b)).hw_rev = (*(m)).hw_rev;
    (*(b)).log_mask = (((256 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).pingpong_count))) { break '__kf_loop_1; }
            snprintf((((&raw mut (name))) as *mut u8), (64u64), ((b"cwb%d\0".as_ptr()) as *const u8), i);
            blk_off = (((*(b)).blk_off).wrapping_add((((*(m)).cwb_blk_stride).wrapping_mul(((i) as u32)))));
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (name))) as *mut u8)) as *const u8), blk_off, ((blk_off).wrapping_add((*(b)).length)), (((255 as i32)) as u32));
        }
    }
}

// source line 103
unsafe extern "C" fn _sde_hw_dcwb_ctrl_init(mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut hw_wb: *mut sde_hw_wb) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut blk_off: u32 = 0 as u32;
    let mut name: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (!(!(hw_wb).is_null())) {
        return;
    }
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ({ let __a: u32 = (*(m)).dcwb_count; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(hw_wb)).dcwb_hw)) as *mut sde_hw_blk_reg_map)).wrapping_offset((j) as isize))).base_off = addr;
            ((*((((&raw mut (*(hw_wb)).dcwb_hw)) as *mut sde_hw_blk_reg_map)).wrapping_offset((j) as isize))).blk_off = (*((((&raw mut (*(m)).cwb_blk_off)) as *mut u32)).wrapping_offset((j) as isize));
            ((*((((&raw mut (*(hw_wb)).dcwb_hw)) as *mut sde_hw_blk_reg_map)).wrapping_offset((j) as isize))).length = (((32 as i32)) as u32);
            ((*((((&raw mut (*(hw_wb)).dcwb_hw)) as *mut sde_hw_blk_reg_map)).wrapping_offset((j) as isize))).hw_rev = (*(m)).hw_rev;
            ((*((((&raw mut (*(hw_wb)).dcwb_hw)) as *mut sde_hw_blk_reg_map)).wrapping_offset((j) as isize))).log_mask = (((256 as i32)) as u32);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                    snprintf((((&raw mut (name))) as *mut u8), (64u64), ((b"dcwb%d\0".as_ptr()) as *const u8), i);
                    blk_off = ((((*((((&raw mut (*(hw_wb)).dcwb_hw)) as *mut sde_hw_blk_reg_map)).wrapping_offset((j) as isize))).blk_off).wrapping_add((((*(m)).cwb_blk_stride).wrapping_mul(((i) as u32)))));
                    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (name))) as *mut u8)) as *const u8), blk_off, ((blk_off).wrapping_add(((*((((&raw mut (*(hw_wb)).dcwb_hw)) as *mut sde_hw_blk_reg_map)).wrapping_offset((j) as isize))).length)), (((255 as i32)) as u32));
                }
            }
        }
    }
}

// source line 130
unsafe extern "C" fn _sde_hw_dcwb_pp_ctrl_init(mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut hw_wb: *mut sde_hw_wb) {
    let mut i: i32 = (0 as i32);
    let mut dcwb_pp_count: i32 = (0 as i32);
    let mut pp_blk: *mut sde_pingpong_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_pingpong_cfg);
    if (!(!(hw_wb).is_null())) {
        __drm_err(((b"hw_wb is null\n\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).pingpong_count))) { break '__kf_loop_1; }
            pp_blk = (((((((&raw mut (*(m)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset((i) as isize))) as *mut sde_pingpong_cfg);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pp_blk)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(pp_blk)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(pp_blk)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if ((dcwb_pp_count) < ((4 as i32))) {
                    ((*((((&raw mut (*(hw_wb)).dcwb_pp_hw)) as *mut sde_hw_pingpong)).wrapping_offset((dcwb_pp_count) as isize))).caps = ((pp_blk) as *const sde_pingpong_cfg);
                    ((*((((&raw mut (*(hw_wb)).dcwb_pp_hw)) as *mut sde_hw_pingpong)).wrapping_offset((dcwb_pp_count) as isize))).idx = (*(pp_blk)).id;
                    (((*((((&raw mut (*(hw_wb)).dcwb_pp_hw)) as *mut sde_hw_pingpong)).wrapping_offset((dcwb_pp_count) as isize))).hw).base_off = addr;
                    (((*((((&raw mut (*(hw_wb)).dcwb_pp_hw)) as *mut sde_hw_pingpong)).wrapping_offset((dcwb_pp_count) as isize))).hw).blk_off = (*(pp_blk)).base;
                    (((*((((&raw mut (*(hw_wb)).dcwb_pp_hw)) as *mut sde_hw_pingpong)).wrapping_offset((dcwb_pp_count) as isize))).hw).length = (*(pp_blk)).len;
                    (((*((((&raw mut (*(hw_wb)).dcwb_pp_hw)) as *mut sde_hw_pingpong)).wrapping_offset((dcwb_pp_count) as isize))).hw).hw_rev = (*(m)).hw_rev;
                    (((*((((&raw mut (*(hw_wb)).dcwb_pp_hw)) as *mut sde_hw_pingpong)).wrapping_offset((dcwb_pp_count) as isize))).hw).log_mask = (((256 as i32)) as u32);
                } else {
                    __drm_err(((b"Invalid dcwb pp count %d more than %d\0".as_ptr()) as *const u8), dcwb_pp_count, (4 as i32));
                    return;
                }
                { let __old = dcwb_pp_count; let __nv = (__old).wrapping_add(1); dcwb_pp_count = __nv; __nv };
            }
        }
    }
}

// source line 162
unsafe extern "C" fn sde_hw_wb_setup_outaddress(mut ctx: *mut sde_hw_wb, mut data: *mut sde_hw_wb_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((12 as i32)) as u32), (*((((&raw mut ((*(data)).dest).plane_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"WB_DST0_ADDR\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((16 as i32)) as u32), (*((((&raw mut ((*(data)).dest).plane_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"WB_DST1_ADDR\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((20 as i32)) as u32), (*((((&raw mut ((*(data)).dest).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"WB_DST2_ADDR\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((24 as i32)) as u32), (*((((&raw mut ((*(data)).dest).plane_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), ((b"WB_DST3_ADDR\0".as_ptr()) as *const u8));
}

// source line 173
unsafe extern "C" fn sde_hw_wb_setup_format(mut ctx: *mut sde_hw_wb, mut data: *mut sde_hw_wb_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut fmt: *const sde_format = ((*(data)).dest).format;
    let mut dst_format: u32 = 0 as u32;
    let mut pattern: u32 = 0 as u32;
    let mut ystride0: u32 = 0 as u32;
    let mut ystride1: u32 = 0 as u32;
    let mut outsize: u32 = 0 as u32;
    let mut chroma_samp: u32 = 0 as u32;
    let mut write_config: u32 = (0 as u32);
    let mut opmode: u32 = (0 as u32);
    let mut dst_addr_sw: u32 = (0 as u32);
    chroma_samp = (*(fmt)).chroma_sample;
    dst_format = ((((((((((((chroma_samp) << (((23 as i32)) as u32))) | ((((*(fmt)).fetch_planes) << (((19 as i32)) as u32))))) | ((((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((6 as i32)) as u32))) as u32)))) | ((((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))) as u32)))) | ((((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((2 as i32)) as u32))) as u32)))) | ((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32)));
    if ((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) != 0) || (((((*(fmt)).alpha_enable) as i32)) != 0)) {
        { let __old = dst_format; let __nv = (__old | ((((256 as u64)) as u32))); dst_format = __nv; __nv };
        if (((!(((*(fmt)).alpha_enable) != 0))) || ((!(((((*((*(ctx)).caps)).features) & ((256 as u64)))) != 0)))) {
            { let __old = dst_format; let __nv = (__old | ((((16384 as u64)) as u32))); dst_format = __nv; __nv };
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
        { let __old = dst_format; let __nv = (__old | ((((32768 as u64)) as u32))); dst_format = __nv; __nv };
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
        { let __old = dst_format; let __nv = (__old | ((((2097152 as u64)) as u32))); dst_format = __nv; __nv };
    }
    if (((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)))) {
        { let __old = dst_format; let __nv = (__old | ((((2147483648 as u64)) as u32))); dst_format = __nv; __nv };
    }
    if (*(data)).rotate_90 {
        { let __old = dst_format; let __nv = (__old | ((((2048 as u64)) as u32))); dst_format = __nv; __nv };
    }
    pattern = (((((((((((((*((((&raw const (*(fmt)).element)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*((((&raw const (*(fmt)).element)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw const (*(fmt)).element)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*((((&raw const (*(fmt)).element)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))) as u32);
    { let __old = dst_format; let __nv = (__old | ((((((((((((((*(fmt)).unpack_align_msb) as i32)) << (((18 as i32)) as u32))) | ((((((*(fmt)).unpack_tight) as i32)) << (((17 as i32)) as u32))))) | ((((((((*(fmt)).unpack_count) as i32)).wrapping_sub((1 as i32)))) << (((12 as i32)) as u32))))) | ((((((((*(fmt)).bpp) as i32)).wrapping_sub((1 as i32)))) << (((9 as i32)) as u32))))) as u32))); dst_format = __nv; __nv };
    ystride0 = (((*((((&raw mut ((*(data)).dest).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) | ((((*((((&raw mut ((*(data)).dest).plane_pitch)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((16 as i32)) as u32))));
    ystride1 = (((*((((&raw mut ((*(data)).dest).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) | ((((*((((&raw mut ((*(data)).dest).plane_pitch)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) << (((16 as i32)) as u32))));
    if (((((((*(data)).roi).h) as i32)) != 0) && ((((((*(data)).roi).w) as i32)) != 0)) {
        outsize = ((((((((((*(data)).roi).h) as i32)) << (((16 as i32)) as u32))) | (((((*(data)).roi).w) as i32)))) as u32);
    } else {
        outsize = ((((((*(data)).dest).height) << (((16 as i32)) as u32))) | (((*(data)).dest).width));
    }
    if (((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        { let __old = opmode; let __nv = (__old | ((((1 as u64)) as u32))); opmode = __nv; __nv };
        { let __old = dst_format; let __nv = (__old | ((((2147483648 as u64)) as u32))); dst_format = __nv; __nv };
        { let __old = write_config; let __nv = (__old | ((((*((*(ctx)).mdp)).highest_bank_bit) << (((8 as i32)) as u32)))); write_config = __nv; __nv };
        if ((((*(fmt)).base).pixel_format) == ((909199186 as u32))) {
            { let __old = write_config; let __nv = (__old | ((((8 as i32)) as u32))); write_config = __nv; __nv };
        }
        if (((((*((*(ctx)).catalog)).ubwc_rev) >> (((16 as i32)) as u32))) == ((((8192 as i32)) as u32))) {
            sde_reg_write(c, (((324 as i32)) as u32), (((*((*(ctx)).mdp)).ubwc_swizzle) | ((((*((*(ctx)).mdp)).highest_bank_bit) << (((4 as i32)) as u32)))), ((b"WB_UBWC_STATIC_CTRL\0".as_ptr()) as *const u8));
        }
        if (((((*((*(ctx)).catalog)).ubwc_rev) >> (((16 as i32)) as u32))) == ((((4096 as i32)) as u32))) {
            sde_reg_write(c, (((324 as i32)) as u32), (((((((((*((*(ctx)).mdp)).ubwc_swizzle) as u64)) | ((256 as u64)))) | ((((((*((*(ctx)).mdp)).highest_bank_bit) << (((4 as i32)) as u32))) as u64)))) as u32), ((b"WB_UBWC_STATIC_CTRL\0".as_ptr()) as *const u8));
        }
    }
    if (*(data)).is_secure {
        { let __old = dst_addr_sw; let __nv = (__old | ((((1 as u64)) as u32))); dst_addr_sw = __nv; __nv };
    }
    sde_reg_write(c, (((120 as i32)) as u32), (((255 as i32)) as u32), ((b"WB_ALPHA_X_VALUE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (0 as u32), dst_format, ((b"WB_DST_FORMAT\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((4 as i32)) as u32), opmode, ((b"WB_DST_OP_MODE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((8 as i32)) as u32), pattern, ((b"WB_DST_PACK_PATTERN\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((28 as i32)) as u32), ystride0, ((b"WB_DST_YSTRIDE0\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((32 as i32)) as u32), ystride1, ((b"WB_DST_YSTRIDE1\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((116 as i32)) as u32), outsize, ((b"WB_OUT_SIZE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((72 as i32)) as u32), write_config, ((b"WB_DST_WRITE_CONFIG\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((688 as i32)) as u32), dst_addr_sw, ((b"WB_DST_ADDR_SW_STATUS\0".as_ptr()) as *const u8));
}

// source line 263
unsafe extern "C" fn sde_hw_wb_roi(mut ctx: *mut sde_hw_wb, mut wb: *mut sde_hw_wb_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut image_size: u32 = 0 as u32;
    let mut out_size: u32 = 0 as u32;
    let mut out_xy: u32 = 0 as u32;
    image_size = ((((((*(wb)).dest).height) << (((16 as i32)) as u32))) | (((*(wb)).dest).width));
    out_xy = ((((((((((*(wb)).roi).y) as i32)) << (((16 as i32)) as u32))) | (((((*(wb)).roi).x) as i32)))) as u32);
    out_size = ((((((((((*(wb)).roi).h) as i32)) << (((16 as i32)) as u32))) | (((((*(wb)).roi).w) as i32)))) as u32);
    sde_reg_write(c, (((704 as i32)) as u32), image_size, ((b"WB_OUT_IMAGE_SIZE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((708 as i32)) as u32), out_xy, ((b"WB_OUT_XY\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((116 as i32)) as u32), out_size, ((b"WB_OUT_SIZE\0".as_ptr()) as *const u8));
}

// source line 277
unsafe extern "C" fn sde_hw_wb_crop(mut ctx: *mut sde_hw_wb, mut wb: *mut sde_hw_wb_cfg, mut crop: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut crop_xy: u32 = ((((((((((*(wb)).crop).y) as i32)) << (((16 as i32)) as u32))) | (((((*(wb)).crop).x) as i32)))) as u32);
    if crop {
        sde_reg_write(c, (((340 as i32)) as u32), (((1 as i32)) as u32), ((b"WB_CROP_CTRL\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((344 as i32)) as u32), crop_xy, ((b"WB_CROP_OFFSET\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, (((340 as i32)) as u32), (0 as u32), ((b"WB_CROP_CTRL\0".as_ptr()) as *const u8));
    }
}

// source line 292
unsafe extern "C" fn sde_hw_wb_setup_qos_lut(mut ctx: *mut sde_hw_wb, mut cfg: *mut sde_hw_wb_qos_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut qos_ctrl: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    sde_reg_write(c, (((132 as i32)) as u32), (*(cfg)).danger_lut, ((b"WB_DANGER_LUT\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((136 as i32)) as u32), (*(cfg)).safe_lut, ((b"WB_SAFE_LUT\0".as_ptr()) as *const u8));
    if ((!((*(ctx)).caps).is_null()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(ctx)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw const (*((*(ctx)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw const (*((*(ctx)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        sde_reg_write(c, (((152 as i32)) as u32), (((*(cfg)).creq_lut) as u32), ((b"WB_CREQ_LUT_0\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((156 as i32)) as u32), (((((*(cfg)).creq_lut) >> (((32 as i32)) as u32))) as u32), ((b"WB_CREQ_LUT_1\0".as_ptr()) as *const u8));
    }
    if (*(cfg)).danger_safe_en {
        { let __old = qos_ctrl; let __nv = (__old | ((((1 as u64)) as u32))); qos_ctrl = __nv; __nv };
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(ctx)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((21 as i32)) as u64), (((((&raw const (*((*(ctx)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((21 as i32)) as u64), (((((&raw const (*((*(ctx)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        sde_reg_write(c, (((64 as i32)) as u32), (((*(cfg)).bytes_per_clk) & ((((255 as i32)) as u32))), ((b"WB_TS_WR_CLIENT\0".as_ptr()) as *const u8));
        { let __old = qos_ctrl; let __nv = (__old | ((((*(cfg)).qos_mode) << (((1 as i32)) as u32)))); qos_ctrl = __nv; __nv };
    }
    sde_reg_write(c, (((144 as i32)) as u32), qos_ctrl, ((b"WB_QOS_CTRL\0".as_ptr()) as *const u8));
}

// source line 320
unsafe extern "C" fn sde_hw_wb_setup_cdp(mut ctx: *mut sde_hw_wb, mut cfg: *mut sde_hw_wb_cdp_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut cdp_cntl: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if (*(cfg)).enable {
        { let __old = cdp_cntl; let __nv = (__old | ((((1 as u64)) as u32))); cdp_cntl = __nv; __nv };
    }
    if (*(cfg)).ubwc_meta_enable {
        { let __old = cdp_cntl; let __nv = (__old | ((((2 as u64)) as u32))); cdp_cntl = __nv; __nv };
    }
    if (((*(cfg)).preload_ahead) == ((((1 as i32)) as u32))) {
        { let __old = cdp_cntl; let __nv = (__old | ((((8 as u64)) as u32))); cdp_cntl = __nv; __nv };
    }
    sde_reg_write(c, (((692 as i32)) as u32), cdp_cntl, ((b"WB_CDP_CNTL\0".as_ptr()) as *const u8));
}

// source line 341
unsafe extern "C" fn sde_hw_wb_bind_pingpong_blk(mut ctx: *mut sde_hw_wb, mut enable: bool, mut pp: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut mux_cfg: i32 = (15 as i32);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if enable {
        mux_cfg = ((((((pp).wrapping_sub((((1 as i32)) as u32)))) & ((((7 as i32)) as u32)))) as i32);
    }
    sde_reg_write(c, (((336 as i32)) as u32), ((mux_cfg) as u32), ((b"WB_MUX\0".as_ptr()) as *const u8));
}

// source line 359
unsafe extern "C" fn sde_hw_wb_bind_dcwb_pp_blk(mut ctx: *mut sde_hw_wb, mut enable: bool, mut pp: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut mux_cfg: i32 = (15 as i32);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if enable {
        mux_cfg = (if ((pp) < ((((11 as i32)) as u32))) { (13 as i32) } else { (11 as i32) });
    }
    sde_reg_write(c, (((336 as i32)) as u32), ((mux_cfg) as u32), ((b"WB_MUX\0".as_ptr()) as *const u8));
}

// source line 377
unsafe extern "C" fn sde_hw_wb_program_dcwb_ctrl(mut ctx: *mut sde_hw_wb, mut cur_idx: u32, mut data_src: u32, mut tap_location: i32, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut blk_base: u32 = 0 as u32;
    let mut idx: i32 = 0 as i32;
    if (!(!(ctx).is_null())) {
        return;
    }
    idx = (if ((cur_idx) < ((((3 as i32)) as u32))) { (0 as i32) } else { (1 as i32) });
    c = (((((((&raw mut (*(ctx)).dcwb_hw)) as *mut sde_hw_blk_reg_map)).wrapping_offset((idx) as isize))) as *mut sde_hw_blk_reg_map);
    blk_base = (((*((*(ctx)).catalog)).cwb_blk_stride).wrapping_mul({ let __a: u32 = ((cur_idx).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
    if enable {
        sde_reg_write(c, blk_base, ((data_src).wrapping_sub((((1 as i32)) as u32))), ((b"blk_base + CWB_CTRL_SRC_SEL\0".as_ptr()) as *const u8));
        sde_reg_write(c, ((blk_base).wrapping_add((((4 as i32)) as u32))), ((tap_location) as u32), ((b"blk_base + CWB_CTRL_MODE\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, blk_base, (((15 as i32)) as u32), ((b"blk_base + CWB_CTRL_SRC_SEL\0".as_ptr()) as *const u8));
        sde_reg_write(c, ((blk_base).wrapping_add((((4 as i32)) as u32))), (0 as u32), ((b"blk_base + CWB_CTRL_MODE\0".as_ptr()) as *const u8));
    }
}

// source line 401
unsafe extern "C" fn sde_hw_wb_program_cwb_ctrl(mut ctx: *mut sde_hw_wb, mut cur_idx: u32, mut data_src: u32, mut dspp_out: bool, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut blk_base: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).cwb_hw)) as *mut sde_hw_blk_reg_map);
    blk_base = (((*((*(ctx)).catalog)).cwb_blk_stride).wrapping_mul(((cur_idx).wrapping_sub((((1 as i32)) as u32)))));
    if enable {
        sde_reg_write(c, blk_base, ((data_src).wrapping_sub((((1 as i32)) as u32))), ((b"blk_base + CWB_CTRL_SRC_SEL\0".as_ptr()) as *const u8));
        sde_reg_write(c, ((blk_base).wrapping_add((((4 as i32)) as u32))), ((dspp_out) as u32), ((b"blk_base + CWB_CTRL_MODE\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, blk_base, (((15 as i32)) as u32), ((b"blk_base + CWB_CTRL_SRC_SEL\0".as_ptr()) as *const u8));
        sde_reg_write(c, ((blk_base).wrapping_add((((4 as i32)) as u32))), (0 as u32), ((b"blk_base + CWB_CTRL_MODE\0".as_ptr()) as *const u8));
    }
}

// source line 423
unsafe extern "C" fn sde_hw_wb_setup_sys_cache(mut ctx: *mut sde_hw_wb, mut cfg: *mut sde_hw_wb_sc_cfg) {
    let mut val: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    if ((((((*(cfg)).flags) as u64)) & ((1 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((if ((((*(cfg)).wr_en) as i32)) != 0 { (32768 as u64) } else { (0 as u64) })) as u32))); val = __nv; __nv };
    }
    if ((((((*(cfg)).flags) as u64)) & ((2 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((((*(cfg)).wr_scid) & ((((31 as i32)) as u32)))) << (((8 as i32)) as u32)))); val = __nv; __nv };
    }
    if ((((((*(cfg)).flags) as u64)) & ((8 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((*(cfg)).wr_op_type) & ((((15 as i32)) as u32))))); val = __nv; __nv };
    }
    if ((((((*(cfg)).flags) as u64)) & ((16 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((((((((*(cfg)).wr_noallocate) as i32)) & ((1 as i32)))) << (((4 as i32)) as u32))) as u32))); val = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((148 as i32)) as u32), val, ((b"WB_SYS_CACHE_MODE\0".as_ptr()) as *const u8));
}

// source line 445
unsafe extern "C" fn sde_hw_wb_program_cwb_dither_ctrl(mut ctx: *mut sde_hw_wb, mut dcwb_idx: u32, mut cfg: *mut core::ffi::c_void, mut len: u64, mut enable: bool) {
    let mut pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut dither_data: *mut drm_msm_dither = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_dither);
    let mut pp_id: u32 = (((14 as i32)) as u32);
    let mut dither_base: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut data: u32 = (0 as u32);
    let mut idx: u32 = (0 as u32);
    let mut found: bool = ((0 as i32)) != 0;
    if (!(!(ctx).is_null())) {
        __drm_err(((b"Invalid pointer ctx is null\n\0".as_ptr()) as *const u8));
        return;
    }
    if ((dcwb_idx) >= ((((5 as i32)) as u32))) {
        __drm_err(((b"Invalid dcwb_idx %d\n\0".as_ptr()) as *const u8), dcwb_idx);
        return;
    }
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv }; }
            if !(((idx) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            pp = (((((((&raw mut (*(ctx)).dcwb_pp_hw)) as *mut sde_hw_pingpong)).wrapping_offset((idx) as isize))) as *mut sde_hw_pingpong);
            if ((!(pp).is_null()) && (((dcwb_idx) == (((idx).wrapping_add((((1 as i32)) as u32))))))) {
                pp_id = (*(pp)).idx;
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        __drm_err(((b"Not found pp id %d\n\0".as_ptr()) as *const u8), pp_id);
        return;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(pp)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw const (*((*(pp)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw const (*((*(pp)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        __drm_err(((b"Invalid ping-pong cwb config dcwb idx %d pp id %d\n\0".as_ptr()) as *const u8), dcwb_idx, pp_id);
        return;
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    dither_base = ((*((*((*(pp)).caps)).sblk)).dither).base;
    dither_data = ((cfg) as *mut drm_msm_dither);
    if (((!(!(dither_data).is_null()))) || ((!(enable)))) {
        sde_reg_write(c, dither_base, (0 as u32), ((b"dither_base\0".as_ptr()) as *const u8));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cwb dither disabled, dcwb_idx %u pp_id %u\n\0".as_ptr()) as *const u8), dcwb_idx, pp_id);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if ((len) != ((96u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]input len %zu, expected len %zu\n\0".as_ptr()) as *const u8), ((b"sde_hw_wb_program_cwb_dither_ctrl\0".as_ptr()) as *const u8), (497 as i32), len, (96u64)) };
        return;
    }
    if (((((((((*(dither_data)).c0_bitdepth) >= ((((9 as i32)) as u32)))) || ((((*(dither_data)).c1_bitdepth) >= ((((9 as i32)) as u32)))))) || ((((*(dither_data)).c2_bitdepth) >= ((((9 as i32)) as u32)))))) || ((((*(dither_data)).c3_bitdepth) >= ((((9 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid bitdepth [c0, c1, c2, c3] = [%u, %u, %u, %u]\n\0".as_ptr()) as *const u8), ((b"sde_hw_wb_program_cwb_dither_ctrl\0".as_ptr()) as *const u8), (507 as i32), (*(dither_data)).c0_bitdepth, (*(dither_data)).c1_bitdepth, (*(dither_data)).c2_bitdepth, (*(dither_data)).c3_bitdepth) };
        return;
    }
    { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
    data = (((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(dither_data)).c0_bitdepth) as isize))) as u64)) & ((3 as u64)))) as u32);
    { let __old = data; let __nv = (__old | ((((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(dither_data)).c1_bitdepth) as isize))) as u64)) & ((3 as u64)))) << (((2 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(dither_data)).c2_bitdepth) as isize))) as u64)) & ((3 as u64)))) << (((4 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(dither_data)).c3_bitdepth) as isize))) as u64)) & ((3 as u64)))) << (((6 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((if ((*(dither_data)).temporal_en) != 0 { (256 as i32) } else { (0 as i32) })) as u32))); data = __nv; __nv };
    sde_reg_write(c, ((dither_base).wrapping_add(offset)), data, ((b"dither_base + offset\0".as_ptr()) as *const u8));
    {
        idx = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = __old.wrapping_add((((4 as i32)) as u32)); idx = __nv; __nv }; }
            if !(((idx) < ((((13 as i32)) as u32)))) { break '__kf_loop_2; }
            { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
            data = (((((((((((((*((((&raw mut (*(dither_data)).matrix)) as *mut u32)).wrapping_offset((idx) as isize))) as u64)) & ((15 as u64)))) | ((((((((*((((&raw mut (*(dither_data)).matrix)) as *mut u32)).wrapping_offset((((idx).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((4 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dither_data)).matrix)) as *mut u32)).wrapping_offset((((idx).wrapping_add((((2 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dither_data)).matrix)) as *mut u32)).wrapping_offset((((idx).wrapping_add((((3 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((12 as i32)) as u32))))) as u32);
            sde_reg_write(c, ((dither_base).wrapping_add(offset)), data, ((b"dither_base + offset\0".as_ptr()) as *const u8));
        }
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(pp)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw const (*((*(pp)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw const (*((*(pp)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0) && (((((*(dither_data)).flags) & ((((1 as i32)) as u64)))) != 0)) {
        sde_reg_write(c, dither_base, (((17 as i32)) as u32), ((b"dither_base\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, dither_base, (((1 as i32)) as u32), ((b"dither_base\0".as_ptr()) as *const u8));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cwb dither enabled, dcwb_idx %u pp_id %u\n\0".as_ptr()) as *const u8), dcwb_idx, pp_id);
        } else {
            (0 as i32);
        }
    }
}

// source line 537
unsafe extern "C" fn sde_hw_wb_setup_clk_force_ctrl(mut hw: *mut sde_hw_blk_reg_map, mut clk_ctrl: u32, mut enable: bool) -> bool {
    let mut reg_val: u32 = 0 as u32;
    let mut new_val: u32 = 0 as u32;
    if (!(!(hw).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(((((clk_ctrl) >= ((((15 as i32)) as u32)))) && (((clk_ctrl) < ((((18 as i32)) as u32))))))) {
        return ((0 as i32)) != 0;
    }
    reg_val = ((sde_reg_read(hw, (((376 as i32)) as u32))) as u32);
    if enable {
        new_val = ((((((reg_val) as u64)) | ((1 as u64)))) as u32);
    } else {
        new_val = ((((((reg_val) as u64)) & ((!((1 as u64)))))) as u32);
    }
    sde_reg_write(hw, (((376 as i32)) as u32), new_val, ((b"WB_CLK_CTRL\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (!((((((reg_val) as u64)) & ((1 as u64)))) != 0));
}

// source line 561
unsafe extern "C" fn sde_hw_wb_get_clk_ctrl_status(mut hw: *mut sde_hw_blk_reg_map, mut clk_ctrl: u32, mut status: *mut bool) -> i32 {
    if (!(!(hw).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((clk_ctrl) >= ((((15 as i32)) as u32)))) && (((clk_ctrl) < ((((18 as i32)) as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(status)) = (((((sde_reg_read(hw, (((380 as i32)) as u32))) as u64)) & ((1 as u64)))) != 0;
    return (0 as i32);
}

// source line 575
unsafe extern "C" fn sde_hw_wb_get_line_count(mut ctx: *mut sde_hw_wb) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    return ((((sde_reg_read(c, (((388 as i32)) as u32))) & ((65535 as i32)))) as u32);
}

// source line 584
unsafe extern "C" fn sde_hw_wb_set_prog_line_count(mut ctx: *mut sde_hw_wb, mut val: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((392 as i32)) as u32), val, ((b"WB_PROG_LINE_COUNT\0".as_ptr()) as *const u8));
}

// source line 593
unsafe extern "C" fn sde_hw_wb_get_ubwc_error(mut ctx: *mut sde_hw_wb) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    return ((((sde_reg_read(c, (((700 as i32)) as u32))) & ((255 as i32)))) as u32);
}

// source line 602
unsafe extern "C" fn sde_hw_wb_clear_ubwc_error(mut ctx: *mut sde_hw_wb) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((700 as i32)) as u32), (((2147483648 as u64)) as u32), ((b"WB_UBWC_ERROR_STATUS\0".as_ptr()) as *const u8));
    return;
}

// source line 611
unsafe extern "C" fn sde_hw_wb_get_frame_count(mut ctx: *mut sde_hw_wb) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    return ((((sde_reg_read(c, (((408 as i32)) as u32))) & ((65535 as i32)))) as u32);
}

// source line 620
unsafe extern "C" fn _setup_wb_ops(mut ops: *mut sde_hw_wb_ops, mut features: u64) {
    (*(ops)).setup_outaddress = Some(sde_hw_wb_setup_outaddress);
    (*(ops)).setup_outformat = Some(sde_hw_wb_setup_format);
    (*(ops)).setup_qos_lut = Some(sde_hw_wb_setup_qos_lut);
    (*(ops)).setup_roi = Some(sde_hw_wb_roi);
    (*(ops)).get_ubwc_error = Some(sde_hw_wb_get_ubwc_error);
    (*(ops)).clear_ubwc_error = Some(sde_hw_wb_clear_ubwc_error);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).setup_crop = Some(sde_hw_wb_crop);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).setup_cdp = Some(sde_hw_wb_setup_cdp);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).bind_pingpong_blk = Some(sde_hw_wb_bind_pingpong_blk);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).program_cwb_ctrl = Some(sde_hw_wb_program_cwb_ctrl);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).program_dcwb_ctrl = Some(sde_hw_wb_program_dcwb_ctrl);
        (*(ops)).bind_dcwb_pp_blk = Some(sde_hw_wb_bind_dcwb_pp_blk);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).setup_sys_cache = Some(sde_hw_wb_setup_sys_cache);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).program_cwb_dither_ctrl = Some(sde_hw_wb_program_cwb_dither_ctrl);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((20 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((20 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).get_line_count = Some(sde_hw_wb_get_line_count);
        (*(ops)).set_prog_line_count = Some(sde_hw_wb_set_prog_line_count);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).get_frame_count = Some(sde_hw_wb_get_frame_count);
    }
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_wb_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg, mut hw_mdp: *mut sde_hw_mdp, mut clk_client: *mut sde_vbif_clk_client) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_wb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_wb);
    let mut cfg: *mut sde_wb_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_wb_cfg);
    if (((((!(!(addr).is_null()))) || ((!(!(m).is_null()))))) || ((!(!(hw_mdp).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1144u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1144u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_wb);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _wb_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if __kforge_is_err(((cfg) as *const core::ffi::c_void)) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Unable to find wb idx=%d\n\0".as_ptr()) as *const u8), idx);
    __kabi_asm_msm_drm_c0_sde_hw_wb_29();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    (*(c)).catalog = m;
    (*(c)).mdp = (((((((&raw mut (*(m)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_mdp_cfg);
    (*(c)).idx = ((idx) as i32);
    (*(c)).caps = ((cfg) as *const sde_wb_cfg);
    _setup_wb_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_wb_ops), (*((*(c)).caps)).features);
    (*(c)).hw_mdp = hw_mdp;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(m)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if (((((*(cfg)).clk_ctrl) >= ((((15 as i32)) as u32)))) && ((((*(cfg)).clk_ctrl) < ((((18 as i32)) as u32))))) {
            (*(clk_client)).hw = (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
            (*(clk_client)).clk_ctrl = (*(cfg)).clk_ctrl;
            ((*(clk_client)).ops).get_clk_ctrl_status = Some(sde_hw_wb_get_clk_ctrl_status);
            ((*(clk_client)).ops).setup_clk_force_ctrl = Some(sde_hw_wb_setup_clk_force_ctrl);
        } else {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid wb clk ctrl type %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_wb_init\0".as_ptr()) as *const u8), (700 as i32), (*(cfg)).clk_ctrl) };
        }
    }
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        _sde_hw_cwb_ctrl_init(m, addr, (((&raw mut (*(c)).cwb_hw)) as *mut sde_hw_blk_reg_map));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        _sde_hw_dcwb_ctrl_init(m, addr, c);
        _sde_hw_dcwb_pp_ctrl_init(m, addr, c);
    }
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_wb_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_wb(hw)) as *const core::ffi::c_void));
    }
}

