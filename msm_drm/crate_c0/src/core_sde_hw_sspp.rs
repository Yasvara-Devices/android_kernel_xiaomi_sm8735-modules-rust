// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_sspp
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_sspp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 194
#[inline(always)]
unsafe extern "C" fn _sspp_subblk_offset(mut ctx: *mut sde_hw_pipe, mut s_id: i32, mut idx: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sblk: *const sde_sspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_sspp_sub_blks);
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sblk = (((*((*(ctx)).cap)).sblk) as *const sde_sspp_sub_blks);
    match ((s_id) as i128) {
        1 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).src_blk).base;
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).scaler_blk).base;
            break '__kf_sw_1;
        },
        4 | 5 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).csc_blk).base;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).hsic_blk).base;
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).pcc_blk).base;
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).memcolor_blk).base;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 233
unsafe extern "C" fn sde_hw_sspp_update_multirect(mut ctx: *mut sde_hw_pipe, mut enable: bool, mut index: u32, mut mode: u32) {
    let mut mode_mask: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if ((index) == ((0 as u32))) {
        mode_mask = (0 as u32);
    } else {
        mode_mask = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((368 as i32)) as u32)).wrapping_add(idx)))) as u32);
        if enable {
            { let __old = mode_mask; let __nv = (__old | (index)); mode_mask = __nv; __nv };
        } else {
            { let __old = mode_mask; let __nv = (__old & ((!(index)))); mode_mask = __nv; __nv };
        }
        if (((((enable) as i32)) != 0) && (((mode) == ((((2 as i32)) as u32))))) {
            { let __old = mode_mask; let __nv = (__old | ((((4 as u64)) as u32))); mode_mask = __nv; __nv };
        } else {
            { let __old = mode_mask; let __nv = (__old & ((((!((4 as u64)))) as u32))); mode_mask = __nv; __nv };
        }
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((368 as i32)) as u32)).wrapping_add(idx)), mode_mask, ((b"SSPP_MULTIRECT_OPMODE + idx\0".as_ptr()) as *const u8));
}

// source line 268
unsafe extern "C" fn _sspp_setup_opmode(mut ctx: *mut sde_hw_pipe, mut mask: u32, mut en: u8) {
    let mut idx: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    if (((((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((_sspp_subblk_offset(ctx, (2 as i32), (((&raw mut (idx))) as *mut u32))) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return;
    }
    opmode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((0 as u32)).wrapping_add(idx)))) as u32);
    if (en) != 0 {
        { let __old = opmode; let __nv = (__old | (mask)); opmode = __nv; __nv };
    } else {
        { let __old = opmode; let __nv = (__old & ((!(mask)))); opmode = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((0 as u32)).wrapping_add(idx)), opmode, ((b"SSPP_VIG_OP_MODE + idx\0".as_ptr()) as *const u8));
}

// source line 289
unsafe extern "C" fn _sspp_setup_csc10_opmode(mut ctx: *mut sde_hw_pipe, mut mask: u32, mut en: u8) {
    let mut idx: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (5 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    opmode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((0 as u32)).wrapping_add(idx)))) as u32);
    if (en) != 0 {
        { let __old = opmode; let __nv = (__old | (mask)); opmode = __nv; __nv };
    } else {
        { let __old = opmode; let __nv = (__old & ((!(mask)))); opmode = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((0 as u32)).wrapping_add(idx)), opmode, ((b"SSPP_VIG_CSC_10_OP_MODE + idx\0".as_ptr()) as *const u8));
}

// source line 307
unsafe extern "C" fn sde_hw_sspp_set_src_split_order(mut ctx: *mut sde_hw_pipe, mut rect_mode: u32, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut opmode: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut op_mode_off: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if ((((rect_mode) == ((0 as u32)))) || (((rect_mode) == ((((1 as i32)) as u32))))) {
        op_mode_off = (((56 as i32)) as u32);
    } else {
        op_mode_off = (((380 as i32)) as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    opmode = ((sde_reg_read(c, ((op_mode_off).wrapping_add(idx)))) as u32);
    if enable {
        { let __old = opmode; let __nv = (__old | ((((16 as u64)) as u32))); opmode = __nv; __nv };
    } else {
        { let __old = opmode; let __nv = (__old & ((((!((16 as u64)))) as u32))); opmode = __nv; __nv };
    }
    sde_reg_write(c, ((op_mode_off).wrapping_add(idx)), opmode, ((b"op_mode_off + idx\0".as_ptr()) as *const u8));
}

// source line 332
unsafe extern "C" fn sde_hw_sspp_setup_ubwc(mut ctx: *mut sde_hw_pipe, mut c: *mut sde_hw_blk_reg_map, mut fmt: *const sde_format, mut const_alpha_en: bool, mut const_color_en: bool, mut rect_mode: u32) {
    let mut alpha_en_mask: u32 = (0 as u32);
    let mut color_en_mask: u32 = (0 as u32);
    let mut ubwc_ctrl_off: u32 = 0 as u32;
    let mut ctrl_val: u32 = (0 as u32);
    sde_reg_write(c, (((72 as i32)) as u32), (((((135 as i32)) as u32)) | ((((*((*(ctx)).mdp)).highest_bank_bit) << (((18 as i32)) as u32)))), ((b"SSPP_FETCH_CONFIG\0".as_ptr()) as *const u8));
    if ((((((rect_mode) == ((0 as u32)))) || (((rect_mode) == ((((1 as i32)) as u32)))))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((32 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((32 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        ubwc_ctrl_off = (((68 as i32)) as u32);
    } else {
        ubwc_ctrl_off = (((448 as i32)) as u32);
    }
    if (((((*((*(ctx)).catalog)).ubwc_rev) >> (((28 as i32)) as u32))) >= ((((5 as i32)) as u32))) {
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            { let __old = ctrl_val; let __nv = (__old | ((((if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) { (1073741824 as u64) } else { (3221225472 as u64) })) as u32))); ctrl_val = __nv; __nv };
        }
        { let __old = ctrl_val; let __nv = (__old | ((((if (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) { (196608 as i32) } else { (0 as i32) })) as u32))); ctrl_val = __nv; __nv };
        { let __old = ctrl_val; let __nv = (__old | ((((if (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) { (65536 as u64) } else { (0 as u64) })) as u32))); ctrl_val = __nv; __nv };
        sde_reg_write(c, ubwc_ctrl_off, ctrl_val, ((b"ubwc_ctrl_off\0".as_ptr()) as *const u8));
    } else {
        if (((((*((*(ctx)).catalog)).ubwc_rev) >> (((28 as i32)) as u32))) == ((((4 as i32)) as u32))) {
            sde_reg_write(c, ubwc_ctrl_off, (((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 { (0 as u64) } else { (1073741824 as u64) })) as u32), ((b"ubwc_ctrl_off\0".as_ptr()) as *const u8));
        } else {
            if (((((*((*(ctx)).catalog)).ubwc_rev) >> (((16 as i32)) as u32))) == ((((12288 as i32)) as u32))) {
                color_en_mask = (((if (((const_color_en) as i32)) != 0 { (1073741824 as u64) } else { (0 as u64) })) as u32);
                sde_reg_write(c, ubwc_ctrl_off, ((((color_en_mask) | ((*((*(ctx)).mdp)).ubwc_swizzle))) | ((((*((*(ctx)).mdp)).highest_bank_bit) << (((4 as i32)) as u32)))), ((b"ubwc_ctrl_off\0".as_ptr()) as *const u8));
            } else {
                if (((((*((*(ctx)).catalog)).ubwc_rev) >> (((16 as i32)) as u32))) == ((((8192 as i32)) as u32))) {
                    alpha_en_mask = (((if (((const_alpha_en) as i32)) != 0 { (2147483648 as u64) } else { (0 as u64) })) as u32);
                    sde_reg_write(c, ubwc_ctrl_off, ((((alpha_en_mask) | ((*((*(ctx)).mdp)).ubwc_swizzle))) | ((((*((*(ctx)).mdp)).highest_bank_bit) << (((4 as i32)) as u32)))), ((b"ubwc_ctrl_off\0".as_ptr()) as *const u8));
                } else {
                    if (((((*((*(ctx)).catalog)).ubwc_rev) >> (((16 as i32)) as u32))) == ((((4096 as i32)) as u32))) {
                        alpha_en_mask = (((if (((const_alpha_en) as i32)) != 0 { (2147483648 as u64) } else { (0 as u64) })) as u32);
                        sde_reg_write(c, ubwc_ctrl_off, ((((((((((alpha_en_mask) | ((((*((*(ctx)).mdp)).ubwc_swizzle) & ((((1 as i32)) as u32)))))) as u64)) | ((256 as u64)))) | ((((((*((*(ctx)).mdp)).highest_bank_bit) << (((4 as i32)) as u32))) as u64)))) as u32), ((b"ubwc_ctrl_off\0".as_ptr()) as *const u8));
                    }
                }
            }
        }
    }
}

// source line 375
unsafe extern "C" fn sde_hw_sspp_override_unpack(mut color_mask: u32, mut unpack: u32) -> u32 {
    let mut shift: u32 = (0 as u32);
    let mut val: u32 = (0 as u32);
    let mut color_mask_val: u32 = (0 as u32);
    let mut result: u32 = (0 as u32);
    if ((color_mask) > ((((8 as i32)) as u32))) {
        return unpack;
    }
    '__kf_loop_1: while ((unpack) > ((0 as u32))) {
        val = ((unpack) & ((((255 as i32)) as u32)));
        color_mask_val = (((((1 as u64)) << ((val) as u32))) as u32);
        if ((val) == ((((3 as i32)) as u32))) {
            val = (((2 as i32)) as u32);
        }
        { let __old = result; let __nv = (__old | ((((if (((color_mask) & (color_mask_val))) != 0 { val } else { (((3 as i32)) as u32) })) << ((shift) as u32)))); result = __nv; __nv };
        { let __old = unpack; let __nv = (__old >> (((8 as i32)) as u32)); unpack = __nv; __nv };
        { let __old = shift; let __nv = __old.wrapping_add((((8 as i32)) as u32)); shift = __nv; __nv };
    }
    return result;
}

// source line 405
unsafe extern "C" fn sde_hw_sspp_setup_format(mut ctx: *mut sde_hw_pipe, mut fmt: *const sde_format, mut const_alpha_en: bool, mut flags: u32, mut rect_mode: u32, mut color_mask: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut chroma_samp: u32 = 0 as u32;
    let mut unpack: u32 = 0 as u32;
    let mut src_format: u32 = 0 as u32;
    let mut opmode: u32 = (0 as u32);
    let mut op_mode_off: u32 = 0 as u32;
    let mut unpack_pat_off: u32 = 0 as u32;
    let mut format_off: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut const_color_en: bool = ((1 as i32)) != 0;
    if (((_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0) || ((!(!(fmt).is_null())))) {
        return;
    }
    if ((((rect_mode) == ((0 as u32)))) || (((rect_mode) == ((((1 as i32)) as u32))))) {
        op_mode_off = (((56 as i32)) as u32);
        unpack_pat_off = (((52 as i32)) as u32);
        format_off = (((48 as i32)) as u32);
    } else {
        op_mode_off = (((380 as i32)) as u32);
        unpack_pat_off = (((376 as i32)) as u32);
        format_off = (((372 as i32)) as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    opmode = ((sde_reg_read(c, ((op_mode_off).wrapping_add(idx)))) as u32);
    { let __old = opmode; let __nv = (__old & ((((!((2147508225 as u64)))) as u32))); opmode = __nv; __nv };
    if (((flags) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = opmode; let __nv = (__old | ((((8192 as u64)) as u32))); opmode = __nv; __nv };
    }
    if (((flags) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = opmode; let __nv = (__old | ((((16384 as u64)) as u32))); opmode = __nv; __nv };
    }
    chroma_samp = (*(fmt)).chroma_sample;
    if (((flags) & ((((8 as i32)) as u32)))) != 0 {
        if ((chroma_samp) == ((((1 as i32)) as u32))) {
            chroma_samp = (((2 as i32)) as u32);
        } else {
            if ((chroma_samp) == ((((2 as i32)) as u32))) {
                chroma_samp = (((1 as i32)) as u32);
            }
        }
    }
    src_format = ((((((((((((chroma_samp) << (((23 as i32)) as u32))) | ((((*(fmt)).fetch_planes) << (((19 as i32)) as u32))))) | ((((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((6 as i32)) as u32))) as u32)))) | ((((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))) as u32)))) | ((((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((2 as i32)) as u32))) as u32)))) | ((((((*((((&raw const (*(fmt)).bits)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32)));
    if (((flags) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = src_format; let __nv = (__old | ((((2048 as u64)) as u32))); src_format = __nv; __nv };
    }
    if ((((((*(fmt)).alpha_enable) as i32)) != 0) && ((((*(fmt)).fetch_planes) == ((0 as u32))))) {
        { let __old = src_format; let __nv = (__old | ((((256 as u64)) as u32))); src_format = __nv; __nv };
    }
    if (((flags) & ((((32 as i32)) as u32)))) != 0 {
        { let __old = src_format; let __nv = (__old | ((((4194304 as u64)) as u32))); src_format = __nv; __nv };
    }
    unpack = (((((((((((((*((((&raw const (*(fmt)).element)) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*((((&raw const (*(fmt)).element)) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw const (*(fmt)).element)) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*((((&raw const (*(fmt)).element)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))) as u32);
    if ((color_mask) != ((0 as u32))) {
        unpack = sde_hw_sspp_override_unpack(color_mask, unpack);
    }
    { let __old = src_format; let __nv = (__old | ((((((((((((((*(fmt)).unpack_count) as i32)).wrapping_sub((1 as i32)))) << (((12 as i32)) as u32))) | ((((((*(fmt)).unpack_tight) as i32)) << (((17 as i32)) as u32))))) | ((((((*(fmt)).unpack_align_msb) as i32)) << (((18 as i32)) as u32))))) as u32))); src_format = __nv; __nv };
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
        { let __old = src_format; let __nv = (__old | ((((67072 as u64)) as u32))); src_format = __nv; __nv };
    } else {
        if (((((*(fmt)).bpp) as i32)) <= ((4 as i32))) {
            { let __old = src_format; let __nv = (__old | ((((((((((*(fmt)).bpp) as i32)).wrapping_sub((1 as i32)))) << (((9 as i32)) as u32))) as u32))); src_format = __nv; __nv };
        } else {
            if (((((*(fmt)).bpp) as i32)) <= ((8 as i32))) {
                { let __old = src_format; let __nv = (__old | ((((((65536 as u64)) | ((((((((((*(fmt)).bpp) as i32)).wrapping_sub((5 as i32)))) << (((9 as i32)) as u32))) as u64)))) as u32))); src_format = __nv; __nv };
            }
        }
    }
    if (((((flags) & ((((16 as i32)) as u32)))) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((27 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((27 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        const_color_en = ((0 as i32)) != 0;
    }
    if (((*(fmt)).fetch_mode) != ((0 as u32))) {
        if (((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            { let __old = opmode; let __nv = (__old | ((((1 as u64)) as u32))); opmode = __nv; __nv };
        }
        { let __old = src_format; let __nv = (__old | ((((((*(fmt)).fetch_mode) & ((((3 as i32)) as u32)))) << (((30 as i32)) as u32)))); src_format = __nv; __nv };
        sde_hw_sspp_setup_ubwc(ctx, c, fmt, const_alpha_en, const_color_en, rect_mode);
    }
    { let __old = opmode; let __nv = (__old | ((((2147483648 as u64)) as u32))); opmode = __nv; __nv };
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
        { let __old = src_format; let __nv = (__old | ((((32768 as u64)) as u32))); src_format = __nv; __nv };
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
        { let __old = src_format; let __nv = (__old | ((((16384 as u64)) as u32))); src_format = __nv; __nv };
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        _sspp_setup_opmode(ctx, (((393216 as u64)) as u32), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) as u8));
    } else {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            _sspp_setup_csc10_opmode(ctx, (((3 as u64)) as u32), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) as u8));
        }
    }
    sde_reg_write(c, ((format_off).wrapping_add(idx)), src_format, ((b"format_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((unpack_pat_off).wrapping_add(idx)), unpack, ((b"unpack_pat_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((op_mode_off).wrapping_add(idx)), opmode, ((b"op_mode_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((312 as i32)) as u32)).wrapping_add(idx)), (((2147483648 as u64)) as u32), ((b"SSPP_UBWC_ERROR_STATUS + idx\0".as_ptr()) as *const u8));
}

// source line 517
unsafe extern "C" fn sde_hw_sspp_clear_ubwc_error(mut ctx: *mut sde_hw_pipe, mut multirect_index: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((312 as i32)) as u32), (((2147483648 as u64)) as u32), ((b"SSPP_UBWC_ERROR_STATUS\0".as_ptr()) as *const u8));
}

// source line 527
unsafe extern "C" fn sde_hw_sspp_get_ubwc_error(mut ctx: *mut sde_hw_pipe, mut multirect_index: u32) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg_code: u32 = 0 as u32;
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    reg_code = ((sde_reg_read(c, (((312 as i32)) as u32))) as u32);
    return reg_code;
}

// source line 540
unsafe extern "C" fn sde_hw_sspp_clear_ubwc_error_v1(mut ctx: *mut sde_hw_pipe, mut multirect_index: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if ((multirect_index) == ((((2 as i32)) as u32))) {
        sde_reg_write(c, (((456 as i32)) as u32), (((2147483648 as u64)) as u32), ((b"SSPP_UBWC_ERROR_STATUS_REC1\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, (((312 as i32)) as u32), (((2147483648 as u64)) as u32), ((b"SSPP_UBWC_ERROR_STATUS\0".as_ptr()) as *const u8));
    }
}

// source line 553
unsafe extern "C" fn sde_hw_sspp_get_ubwc_error_v1(mut ctx: *mut sde_hw_pipe, mut multirect_index: u32) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg_code: u32 = 0 as u32;
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if ((multirect_index) == ((((2 as i32)) as u32))) {
        reg_code = ((sde_reg_read(c, (((456 as i32)) as u32))) as u32);
    } else {
        reg_code = ((sde_reg_read(c, (((312 as i32)) as u32))) as u32);
    }
    return reg_code;
}

// source line 569
unsafe extern "C" fn sde_hw_sspp_clear_meta_error(mut ctx: *mut sde_hw_pipe, mut multirect_index: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if ((multirect_index) == ((((2 as i32)) as u32))) {
        sde_reg_write(c, (((452 as i32)) as u32), (((2147483648 as u64)) as u32), ((b"SSPP_META_ERROR_STATUS_REC1\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, (((300 as i32)) as u32), (((2147483648 as u64)) as u32), ((b"SSPP_META_ERROR_STATUS\0".as_ptr()) as *const u8));
    }
}

// source line 582
unsafe extern "C" fn sde_hw_sspp_get_meta_error(mut ctx: *mut sde_hw_pipe, mut multirect_index: u32) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut reg_code: u32 = 0 as u32;
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if ((multirect_index) == ((((2 as i32)) as u32))) {
        reg_code = ((sde_reg_read(c, (((452 as i32)) as u32))) as u32);
    } else {
        reg_code = ((sde_reg_read(c, (((300 as i32)) as u32))) as u32);
    }
    return reg_code;
}

// source line 598
unsafe extern "C" fn sde_hw_sspp_ubwc_stats_set_roi(mut ctx: *mut sde_hw_pipe, mut multirect_index: u32, mut roi: *mut sde_drm_ubwc_stats_roi) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut idx: u32 = 0 as u32;
    let mut ctrl_off: u32 = 0 as u32;
    let mut roi_off: u32 = 0 as u32;
    let mut ctrl_val: u32 = (0 as u32);
    let mut roi_val: u32 = (0 as u32);
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if ((((multirect_index) == ((0 as u32)))) || (((multirect_index) == ((((1 as i32)) as u32))))) {
        ctrl_off = (((((68 as i32)) as u32)).wrapping_add(idx));
        roi_off = (((((124 as i32)) as u32)).wrapping_add(idx));
    } else {
        ctrl_off = (((((448 as i32)) as u32)).wrapping_add(idx));
        roi_off = (((((180 as i32)) as u32)).wrapping_add(idx));
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    ctrl_val = ((sde_reg_read(c, ctrl_off)) as u32);
    if !(roi).is_null() {
        { let __old = ctrl_val; let __nv = (__old | ((((16777216 as u64)) as u32))); ctrl_val = __nv; __nv };
        if ((*(roi)).y_coord0) != 0 {
            { let __old = ctrl_val; let __nv = (__old | ((((33554432 as u64)) as u32))); ctrl_val = __nv; __nv };
            { let __old = roi_val; let __nv = (__old | ((((*(roi)).y_coord0) as u32))); roi_val = __nv; __nv };
            if ((*(roi)).y_coord1) != 0 {
                { let __old = ctrl_val; let __nv = (__old | ((((67108864 as u64)) as u32))); ctrl_val = __nv; __nv };
                { let __old = roi_val; let __nv = (__old | ((((((((*(roi)).y_coord1) as i32)) << (((16 as i32)) as u32))) as u32))); roi_val = __nv; __nv };
            }
        }
    } else {
        { let __old = ctrl_val; let __nv = (__old & ((((!((117440512 as u64)))) as u32))); ctrl_val = __nv; __nv };
    }
    sde_reg_write(c, ctrl_off, ctrl_val, ((b"ctrl_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, roi_off, roi_val, ((b"roi_off\0".as_ptr()) as *const u8));
}

// source line 640
unsafe extern "C" fn sde_hw_sspp_ubwc_stats_get_data(mut ctx: *mut sde_hw_pipe, mut multirect_index: u32, mut data: *mut sde_drm_ubwc_stats_data) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut idx: u32 = 0 as u32;
    let mut value: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if ((((multirect_index) == ((0 as u32)))) || (((multirect_index) == ((((1 as i32)) as u32))))) {
        { let __old = idx; let __nv = __old.wrapping_add((((128 as i32)) as u32)); idx = __nv; __nv };
    } else {
        { let __old = idx; let __nv = __old.wrapping_add((((184 as i32)) as u32)); idx = __nv; __nv };
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            value = ((sde_reg_read(c, idx)) as u32);
            (*((((&raw mut (*(data)).worst_bw)) as *mut u16)).wrapping_offset((i) as isize)) = ((((value) & ((((65535 as i32)) as u32)))) as u16);
            (*((((&raw mut (*(data)).worst_bw_y_coord)) as *mut u16)).wrapping_offset((i) as isize)) = ((((((value) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as u16);
            (*((((&raw mut (*(data)).total_bw)) as *mut u32)).wrapping_offset((i) as isize)) = ((sde_reg_read(c, ((idx).wrapping_add((((4 as i32)) as u32))))) as u32);
            { let __old = idx; let __nv = __old.wrapping_add((((8 as i32)) as u32)); idx = __nv; __nv };
        }
    }
}

// source line 667
unsafe extern "C" fn sde_hw_sspp_setup_secure(mut ctx: *mut sde_hw_pipe, mut rect_mode: u32, mut enable: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut secure: u32 = (0 as u32);
    let mut secure_bit_mask: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if ((((rect_mode) == ((0 as u32)))) || (((rect_mode) == ((((1 as i32)) as u32))))) {
        secure_bit_mask = (((if ((rect_mode) == ((0 as u32))) { (15 as i32) } else { (5 as i32) })) as u32);
    } else {
        secure_bit_mask = (((10 as i32)) as u32);
    }
    secure = ((sde_reg_read(c, (((((112 as i32)) as u32)).wrapping_add(idx)))) as u32);
    if enable {
        { let __old = secure; let __nv = (__old | (secure_bit_mask)); secure = __nv; __nv };
    } else {
        { let __old = secure; let __nv = (__old & ((!(secure_bit_mask)))); secure = __nv; __nv };
    }
    sde_reg_write(c, (((((112 as i32)) as u32)).wrapping_add(idx)), secure, ((b"SSPP_SRC_ADDR_SW_STATUS + idx\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 701
unsafe extern "C" fn sde_hw_sspp_setup_pe_config(mut ctx: *mut sde_hw_pipe, mut pe_ext: *mut sde_hw_pixel_ext, mut cac_en: bool) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut color: u8 = 0 as u8;
    let mut lr_pe: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut tb_pe: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut tot_req_pixels: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut bytemask: u32 = (((255 as i32)) as u32);
    let mut shortmask: u32 = (((65535 as i32)) as u32);
    let mut idx: u32 = 0 as u32;
    if (((_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0) || ((!(!(pe_ext).is_null())))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    {
        color = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = color; let __nv = (__old).wrapping_add(1); color = __nv; __old }; }
            if !(((((color) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (lr_pe))) as *mut u32)).wrapping_offset((color) as isize)) = (((((((((((((*((((&raw mut (*(pe_ext)).right_ftch)) as *mut i32)).wrapping_offset((color) as isize))) as u32)) & (bytemask))) << (((24 as i32)) as u32))) | ((((((((*((((&raw mut (*(pe_ext)).right_rpt)) as *mut i32)).wrapping_offset((color) as isize))) as u32)) & (bytemask))) << (((16 as i32)) as u32))))) | ((((((((*((((&raw mut (*(pe_ext)).left_ftch)) as *mut i32)).wrapping_offset((color) as isize))) as u32)) & (bytemask))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(pe_ext)).left_rpt)) as *mut i32)).wrapping_offset((color) as isize))) as u32)) & (bytemask))));
            (*((((&raw mut (tb_pe))) as *mut u32)).wrapping_offset((color) as isize)) = (((((((((((((*((((&raw mut (*(pe_ext)).btm_ftch)) as *mut i32)).wrapping_offset((color) as isize))) as u32)) & (bytemask))) << (((24 as i32)) as u32))) | ((((((((*((((&raw mut (*(pe_ext)).btm_rpt)) as *mut i32)).wrapping_offset((color) as isize))) as u32)) & (bytemask))) << (((16 as i32)) as u32))))) | ((((((((*((((&raw mut (*(pe_ext)).top_ftch)) as *mut i32)).wrapping_offset((color) as isize))) as u32)) & (bytemask))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(pe_ext)).top_rpt)) as *mut i32)).wrapping_offset((color) as isize))) as u32)) & (bytemask))));
            (*((((&raw mut (tot_req_pixels))) as *mut u32)).wrapping_offset((color) as isize)) = (((((((((((*((((&raw mut (*(pe_ext)).roi_h)) as *mut u32)).wrapping_offset((color) as isize))).wrapping_add((((*((((&raw mut (*(pe_ext)).num_ext_pxls_top)) as *mut i32)).wrapping_offset((color) as isize))) as u32)))).wrapping_add((((*((((&raw mut (*(pe_ext)).num_ext_pxls_btm)) as *mut i32)).wrapping_offset((color) as isize))) as u32)))) & (shortmask))) << (((16 as i32)) as u32))) | ((((((((*((((&raw mut (*(pe_ext)).roi_w)) as *mut u32)).wrapping_offset((color) as isize))).wrapping_add((((*((((&raw mut (*(pe_ext)).num_ext_pxls_left)) as *mut i32)).wrapping_offset((color) as isize))) as u32)))).wrapping_add((((*((((&raw mut (*(pe_ext)).num_ext_pxls_right)) as *mut i32)).wrapping_offset((color) as isize))) as u32)))) & (shortmask))));
        }
    }
    sde_reg_write(c, (((((256 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (lr_pe))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C0_LR + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((260 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (tb_pe))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C0_TB + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((264 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (tot_req_pixels))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C0_REQ_PIXELS + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((272 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (lr_pe))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C1C2_LR + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((276 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (tb_pe))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C1C2_TB + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((280 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (tot_req_pixels))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C1C2_REQ_PIXELS + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((288 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (lr_pe))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C3_LR + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((292 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (tb_pe))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C3_TB + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((296 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (tot_req_pixels))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C3_REQ_PIXELS + idx\0".as_ptr()) as *const u8));
    if cac_en {
        sde_reg_write(c, (((((800 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (lr_pe))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C2_LR + idx\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((((804 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut (tb_pe))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"SSPP_SW_PIX_EXT_C2_TB + idx\0".as_ptr()) as *const u8));
    }
}

// source line 762
unsafe extern "C" fn _sde_hw_sspp_setup_scaler(mut ctx: *mut sde_hw_pipe, mut sspp: *mut sde_hw_pipe_cfg, mut pe: *mut sde_hw_pixel_ext, mut scaler_cfg: *mut core::ffi::c_void) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut config_h: i32 = (0 as i32);
    let mut config_v: i32 = (0 as i32);
    let mut idx: u32 = 0 as u32;
    sspp;
    scaler_cfg;
    if (((_sspp_subblk_offset(ctx, (2 as i32), (((&raw mut (idx))) as *mut u32))) != 0) || ((!(!(pe).is_null())))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if (((*((((&raw mut (*(pe)).horz_filter)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) < ((((4 as i32)) as u32))) {
        { let __old = config_h; let __nv = (__old | ((((((*((((&raw mut (*(pe)).horz_filter)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((8 as i32)) as u32))) as i32))); config_h = __nv; __nv };
    }
    if (((*((((&raw mut (*(pe)).horz_filter)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) < ((((4 as i32)) as u32))) {
        { let __old = config_h; let __nv = (__old | ((((((*((((&raw mut (*(pe)).horz_filter)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((12 as i32)) as u32))) as i32))); config_h = __nv; __nv };
    }
    if (((*((((&raw mut (*(pe)).horz_filter)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) < ((((4 as i32)) as u32))) {
        { let __old = config_h; let __nv = (__old | ((((((*((((&raw mut (*(pe)).horz_filter)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) << (((16 as i32)) as u32))) as i32))); config_h = __nv; __nv };
    }
    if (config_h) != 0 {
        { let __old = config_h; let __nv = (__old | ((((1 as u64)) as i32))); config_h = __nv; __nv };
    }
    if (((*((((&raw mut (*(pe)).vert_filter)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) < ((((4 as i32)) as u32))) {
        { let __old = config_v; let __nv = (__old | ((((((*((((&raw mut (*(pe)).vert_filter)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((10 as i32)) as u32))) as i32))); config_v = __nv; __nv };
    }
    if (((*((((&raw mut (*(pe)).vert_filter)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) < ((((4 as i32)) as u32))) {
        { let __old = config_v; let __nv = (__old | ((((((*((((&raw mut (*(pe)).vert_filter)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((14 as i32)) as u32))) as i32))); config_v = __nv; __nv };
    }
    if (((*((((&raw mut (*(pe)).vert_filter)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) < ((((4 as i32)) as u32))) {
        { let __old = config_v; let __nv = (__old | ((((((*((((&raw mut (*(pe)).vert_filter)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) << (((18 as i32)) as u32))) as i32))); config_v = __nv; __nv };
    }
    if (config_v) != 0 {
        { let __old = config_v; let __nv = (__old | ((((2 as u64)) as i32))); config_v = __nv; __nv };
    }
    sde_reg_write(c, (((((4 as i32)) as u32)).wrapping_add(idx)), ((((config_h) | (config_v))) as u32), ((b"SCALE_CONFIG + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((32 as i32)) as u32)).wrapping_add(idx)), (((*((((&raw mut (*(pe)).init_phase_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32), ((b"COMP0_3_INIT_PHASE_X + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((36 as i32)) as u32)).wrapping_add(idx)), (((*((((&raw mut (*(pe)).init_phase_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32), ((b"COMP0_3_INIT_PHASE_Y + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((16 as i32)) as u32)).wrapping_add(idx)), (((*((((&raw mut (*(pe)).phase_step_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32), ((b"COMP0_3_PHASE_STEP_X + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((20 as i32)) as u32)).wrapping_add(idx)), (((*((((&raw mut (*(pe)).phase_step_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32), ((b"COMP0_3_PHASE_STEP_Y + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((40 as i32)) as u32)).wrapping_add(idx)), (((*((((&raw mut (*(pe)).init_phase_x)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32), ((b"COMP1_2_INIT_PHASE_X + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((44 as i32)) as u32)).wrapping_add(idx)), (((*((((&raw mut (*(pe)).init_phase_y)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32), ((b"COMP1_2_INIT_PHASE_Y + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((24 as i32)) as u32)).wrapping_add(idx)), (((*((((&raw mut (*(pe)).phase_step_x)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32), ((b"COMP1_2_PHASE_STEP_X + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((28 as i32)) as u32)).wrapping_add(idx)), (((*((((&raw mut (*(pe)).phase_step_y)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32), ((b"COMP1_2_PHASE_STEP_Y + idx\0".as_ptr()) as *const u8));
}

// source line 820
unsafe extern "C" fn _sde_hw_sspp_setup_scaler3(mut ctx: *mut sde_hw_pipe, mut sspp: *mut sde_hw_pipe_cfg, mut pe: *mut sde_hw_pixel_ext, mut scaler_cfg: *mut core::ffi::c_void) {
    let mut idx: u32 = 0 as u32;
    let mut de_lpf_en: bool = ((0 as i32)) != 0;
    let mut scaler3_cfg: *mut sde_hw_scaler3_cfg = ((scaler_cfg) as *mut sde_hw_scaler3_cfg);
    pe;
    if (((((((((((_sspp_subblk_offset(ctx, (3 as i32), (((&raw mut (idx))) as *mut u32))) != 0) || ((!(!(sspp).is_null()))))) || ((!(!(scaler3_cfg).is_null()))))) || ((!(!(ctx).is_null()))))) || ((!(!((*(ctx)).cap).is_null()))))) || ((!(!((*((*(ctx)).cap)).sblk).is_null())))) {
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((33 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((33 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        de_lpf_en = ((1 as i32)) != 0;
    }
    sde_hw_setup_scaler3((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), scaler3_cfg, ((*((*((*(ctx)).cap)).sblk)).scaler_blk).version, idx, ((*(sspp)).layout).format, de_lpf_en);
}

// source line 841
unsafe extern "C" fn sde_hw_sspp_setup_pre_downscale(mut ctx: *mut sde_hw_pipe, mut pre_down: *mut sde_hw_inline_pre_downscale_cfg) {
    let mut idx: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    if (((((!(!(ctx).is_null()))) || ((!(!(pre_down).is_null()))))) || ((_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0)) {
        return;
    }
    val = (((((((*(pre_down)).pre_downscale_x_0) | ((((*(pre_down)).pre_downscale_x_1) << (((4 as i32)) as u32))))) | ((((*(pre_down)).pre_downscale_y_0) << (((8 as i32)) as u32))))) | ((((*(pre_down)).pre_downscale_y_1) << (((12 as i32)) as u32))));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((80 as i32)) as u32)).wrapping_add(idx)), val, ((b"SSPP_PRE_DOWN_SCALE + idx\0".as_ptr()) as *const u8));
}

// source line 860
unsafe extern "C" fn sde_hw_sspp_setup_rects(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_pipe_cfg, mut rect_index: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut src_size: u32 = 0 as u32;
    let mut src_xy: u32 = 0 as u32;
    let mut dst_size: u32 = 0 as u32;
    let mut dst_xy: u32 = 0 as u32;
    let mut ystride0: u32 = 0 as u32;
    let mut ystride1: u32 = 0 as u32;
    let mut src_size_off: u32 = 0 as u32;
    let mut src_xy_off: u32 = 0 as u32;
    let mut out_size_off: u32 = 0 as u32;
    let mut out_xy_off: u32 = 0 as u32;
    let mut src_size_ext_off: u32 = 0 as u32;
    let mut src_xy_ext_off: u32 = 0 as u32;
    let mut out_size_ext_off: u32 = 0 as u32;
    let mut out_xy_ext_off: u32 = 0 as u32;
    let mut src_extn_size: u32 = 0 as u32;
    let mut src_extn_xy: u32 = 0 as u32;
    let mut dst_extn_size: u32 = 0 as u32;
    let mut dst_extn_xy: u32 = 0 as u32;
    let mut decimation: u32 = (0 as u32);
    let mut idx: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut mask_extn: u32 = (0 as u32);
    if (((_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0) || ((!(!(cfg).is_null())))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if ((((rect_index) == ((0 as u32)))) || (((rect_index) == ((((1 as i32)) as u32))))) {
        src_size_off = (0 as u32);
        src_xy_off = (((8 as i32)) as u32);
        out_size_off = (((12 as i32)) as u32);
        out_xy_off = (((16 as i32)) as u32);
    } else {
        src_size_off = (((364 as i32)) as u32);
        src_xy_off = (((360 as i32)) as u32);
        out_size_off = (((352 as i32)) as u32);
        out_xy_off = (((356 as i32)) as u32);
    }
    src_xy = ((((((((((*(cfg)).src_rect).y) as i32)) << (((16 as i32)) as u32))) | (((((*(cfg)).src_rect).x) as i32)))) as u32);
    src_size = ((((((((((*(cfg)).src_rect).h) as i32)) << (((16 as i32)) as u32))) | (((((*(cfg)).src_rect).w) as i32)))) as u32);
    dst_xy = ((((((((((*(cfg)).dst_rect).y) as i32)) << (((16 as i32)) as u32))) | (((((*(cfg)).dst_rect).x) as i32)))) as u32);
    dst_size = ((((((((((*(cfg)).dst_rect).h) as i32)) << (((16 as i32)) as u32))) | (((((*(cfg)).dst_rect).w) as i32)))) as u32);
    if ((rect_index) == ((0 as u32))) {
        ystride0 = (((*((((&raw mut ((*(cfg)).layout).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) | ((((*((((&raw mut ((*(cfg)).layout).plane_pitch)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((16 as i32)) as u32))));
        ystride1 = (((*((((&raw mut ((*(cfg)).layout).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) | ((((*((((&raw mut ((*(cfg)).layout).plane_pitch)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) << (((16 as i32)) as u32))));
    } else {
        ystride0 = ((sde_reg_read(c, (((((36 as i32)) as u32)).wrapping_add(idx)))) as u32);
        ystride1 = ((sde_reg_read(c, (((((40 as i32)) as u32)).wrapping_add(idx)))) as u32);
        if ((rect_index) == ((((1 as i32)) as u32))) {
            ystride0 = ((((ystride0) & ((4294901760 as u32)))) | ((((*((((&raw mut ((*(cfg)).layout).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)))));
            ystride1 = ((((ystride1) & ((4294901760 as u32)))) | ((((*((((&raw mut ((*(cfg)).layout).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & ((((65535 as i32)) as u32)))));
        } else {
            ystride0 = ((((ystride0) & ((((65535 as i32)) as u32)))) | ((((((*((((&raw mut ((*(cfg)).layout).plane_pitch)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((16 as i32)) as u32))) & ((4294901760 as u32)))));
            ystride1 = ((((ystride1) & ((((65535 as i32)) as u32)))) | ((((((*((((&raw mut ((*(cfg)).layout).plane_pitch)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) << (((16 as i32)) as u32))) & ((4294901760 as u32)))));
        }
    }
    if ((((*((*(ctx)).cap)).features) & ((4194316 as u64)))) != 0 {
        decimation = (((((((((1 as i32)) << (((((*(cfg)).horz_decimation) as i32)) as u32))).wrapping_sub((1 as i32)))) << (((8 as i32)) as u32))) as u32);
        { let __old = decimation; let __nv = (__old | ((((((((1 as i32)) << (((((*(cfg)).vert_decimation) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32))); decimation = __nv; __nv };
    }
    sde_reg_write(c, ((src_size_off).wrapping_add(idx)), src_size, ((b"src_size_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((src_xy_off).wrapping_add(idx)), src_xy, ((b"src_xy_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((out_size_off).wrapping_add(idx)), dst_size, ((b"out_size_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((out_xy_off).wrapping_add(idx)), dst_xy, ((b"out_xy_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((36 as i32)) as u32)).wrapping_add(idx)), ystride0, ((b"SSPP_SRC_YSTRIDE0 + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((40 as i32)) as u32)).wrapping_add(idx)), ystride1, ((b"SSPP_SRC_YSTRIDE1 + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((180 as i32)) as u32)).wrapping_add(idx)), decimation, ((b"SSPP_DECIMATION_CONFIG + idx\0".as_ptr()) as *const u8));
    if ((rect_index) == ((0 as u32))) {
        return;
    }
    src_extn_size = ((((((((((*(cfg)).src_rect_extn).h) as i32)) << (((16 as i32)) as u32))) | (((((*(cfg)).src_rect_extn).w) as i32)))) as u32);
    dst_extn_size = ((((((((((*(cfg)).dst_rect_extn).h) as i32)) << (((16 as i32)) as u32))) | (((((*(cfg)).dst_rect_extn).w) as i32)))) as u32);
    src_extn_xy = ((((((((((*(cfg)).src_rect_extn).y) as i32)) << (((16 as i32)) as u32))) | (((((*(cfg)).src_rect_extn).x) as i32)))) as u32);
    dst_extn_xy = ((((((((((*(cfg)).dst_rect_extn).y) as i32)) << (((16 as i32)) as u32))) | (((((*(cfg)).dst_rect_extn).x) as i32)))) as u32);
    opmode = ((sde_reg_read(c, (((((368 as i32)) as u32)).wrapping_add(idx)))) as u32);
    if ((rect_index) == ((((1 as i32)) as u32))) {
        mask_extn = (((256 as u64)) as u32);
        src_size_ext_off = (((780 as i32)) as u32);
        src_xy_ext_off = (((776 as i32)) as u32);
        out_size_ext_off = (((768 as i32)) as u32);
        out_xy_ext_off = (((772 as i32)) as u32);
    } else {
        mask_extn = (((512 as u64)) as u32);
        src_size_ext_off = (((796 as i32)) as u32);
        src_xy_ext_off = (((792 as i32)) as u32);
        out_size_ext_off = (((784 as i32)) as u32);
        out_xy_ext_off = (((788 as i32)) as u32);
    }
    if (((!((src_extn_size) != 0))) && ((!((dst_extn_size) != 0)))) {
        { let __old = opmode; let __nv = (__old & ((!(mask_extn)))); opmode = __nv; __nv };
        sde_reg_write(c, (((((368 as i32)) as u32)).wrapping_add(idx)), opmode, ((b"SSPP_MULTIRECT_OPMODE + idx\0".as_ptr()) as *const u8));
        return;
    }
    { let __old = opmode; let __nv = (__old | (mask_extn)); opmode = __nv; __nv };
    sde_reg_write(c, (((((368 as i32)) as u32)).wrapping_add(idx)), opmode, ((b"SSPP_MULTIRECT_OPMODE + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((src_size_ext_off).wrapping_add(idx)), src_extn_size, ((b"src_size_ext_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((src_xy_ext_off).wrapping_add(idx)), src_extn_xy, ((b"src_xy_ext_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((out_size_ext_off).wrapping_add(idx)), dst_extn_size, ((b"out_size_ext_off + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((out_xy_ext_off).wrapping_add(idx)), dst_extn_xy, ((b"out_xy_ext_off + idx\0".as_ptr()) as *const u8));
}

// source line 980
unsafe extern "C" fn _sde_hw_sspp_setup_excl_rect(mut ctx: *mut sde_hw_pipe, mut excl_rect: *mut sde_rect, mut rect_index: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut size: u32 = 0 as u32;
    let mut xy: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut reg_xy: u32 = 0 as u32;
    let mut reg_size: u32 = 0 as u32;
    let mut excl_ctrl: u32 = (((1 as u64)) as u32);
    let mut enable_bit: u32 = 0 as u32;
    if (((_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0) || ((!(!(excl_rect).is_null())))) {
        return;
    }
    if ((((rect_index) == ((((1 as i32)) as u32)))) || (((rect_index) == ((0 as u32))))) {
        reg_xy = (((440 as i32)) as u32);
        reg_size = (((436 as i32)) as u32);
        enable_bit = (((1 as u64)) as u32);
    } else {
        reg_xy = (((392 as i32)) as u32);
        reg_size = (((388 as i32)) as u32);
        enable_bit = (((2 as u64)) as u32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    xy = (((((((((*(excl_rect)).y) as i32)) << (((16 as i32)) as u32))) | ((((*(excl_rect)).x) as i32)))) as u32);
    size = (((((((((*(excl_rect)).h) as i32)) << (((16 as i32)) as u32))) | ((((*(excl_rect)).w) as i32)))) as u32);
    if ((rect_index) != ((0 as u32))) {
        excl_ctrl = ((sde_reg_read(c, (((((64 as i32)) as u32)).wrapping_add(idx)))) as u32);
    }
    if (!((size) != 0)) {
        sde_reg_write(c, (((((64 as i32)) as u32)).wrapping_add(idx)), ((excl_ctrl) & ((!(enable_bit)))), ((b"SSPP_EXCL_REC_CTL + idx\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, (((((64 as i32)) as u32)).wrapping_add(idx)), ((excl_ctrl) | (enable_bit)), ((b"SSPP_EXCL_REC_CTL + idx\0".as_ptr()) as *const u8));
        sde_reg_write(c, ((reg_size).wrapping_add(idx)), size, ((b"reg_size + idx\0".as_ptr()) as *const u8));
        sde_reg_write(c, ((reg_xy).wrapping_add(idx)), xy, ((b"reg_xy + idx\0".as_ptr()) as *const u8));
    }
}

// source line 1024
unsafe extern "C" fn sde_hw_sspp_setup_sourceaddress(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_pipe_cfg, mut rect_mode: u32) {
    let mut i: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if ((rect_mode) == ((0 as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((((20 as i32)) as u32)).wrapping_add(idx))).wrapping_add(((((i).wrapping_mul((4 as i32)))) as u32))), (*((((&raw mut ((*(cfg)).layout).plane_addr)) as *mut u32)).wrapping_offset((i) as isize)), ((b"SSPP_SRC0_ADDR + idx + i * 0x4\0".as_ptr()) as *const u8));
            }
        }
    } else {
        if ((rect_mode) == ((((1 as i32)) as u32))) {
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((20 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut ((*(cfg)).layout).plane_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"SSPP_SRC0_ADDR + idx\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((28 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut ((*(cfg)).layout).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"SSPP_SRC2_ADDR + idx\0".as_ptr()) as *const u8));
        } else {
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((24 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut ((*(cfg)).layout).plane_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"SSPP_SRC1_ADDR + idx\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((32 as i32)) as u32)).wrapping_add(idx)), (*((((&raw mut ((*(cfg)).layout).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"SSPP_SRC3_ADDR + idx\0".as_ptr()) as *const u8));
        }
    }
}

// source line 1051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_sspp_get_source_addr(mut ctx: *mut sde_hw_pipe, mut is_virtual: bool) -> u32 {
    let mut idx: u32 = 0 as u32;
    let mut offset: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0)) {
        return (0 as u32);
    }
    offset = (if (((is_virtual) as i32)) != 0 { (((((24 as i32)) as u32)).wrapping_add(idx)) } else { (((((20 as i32)) as u32)).wrapping_add(idx)) });
    return ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset)) as u32);
}

// source line 1064
unsafe extern "C" fn sde_hw_sspp_setup_csc(mut ctx: *mut sde_hw_pipe, mut data: *mut sde_csc_cfg) {
    let mut idx: u32 = 0 as u32;
    let mut csc10: bool = ((0 as i32)) != 0;
    if (((_sspp_subblk_offset(ctx, (4 as i32), (((&raw mut (idx))) as *mut u32))) != 0) || ((!(!(data).is_null())))) {
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        { let __old = idx; let __nv = __old.wrapping_add((((4 as i32)) as u32)); idx = __nv; __nv };
        csc10 = ((1 as i32)) != 0;
    }
    sde_hw_csc_setup((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), idx, data, csc10);
}

// source line 1081
unsafe extern "C" fn sde_hw_sspp_setup_sharpening(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_sharp_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut idx: u32 = 0 as u32;
    if (((((_sspp_subblk_offset(ctx, (2 as i32), (((&raw mut (idx))) as *mut u32))) != 0) || ((!(!(cfg).is_null()))))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((((48 as i32)) as u32)).wrapping_add(idx)), (*(cfg)).strength, ((b"VIG_0_QSEED2_SHARP + idx\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((((48 as i32)) as u32)).wrapping_add(idx))).wrapping_add((((4 as i32)) as u32))), (*(cfg)).edge_thr, ((b"VIG_0_QSEED2_SHARP + idx + 0x4\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((((48 as i32)) as u32)).wrapping_add(idx))).wrapping_add((((8 as i32)) as u32))), (*(cfg)).smooth_thr, ((b"VIG_0_QSEED2_SHARP + idx + 0x8\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((((48 as i32)) as u32)).wrapping_add(idx))).wrapping_add((((12 as i32)) as u32))), (*(cfg)).noise_thr, ((b"VIG_0_QSEED2_SHARP + idx + 0xC\0".as_ptr()) as *const u8));
}

// source line 1099
unsafe extern "C" fn sde_hw_sspp_setup_solidfill(mut ctx: *mut sde_hw_pipe, mut color: u32, mut rect_index: u32) {
    let mut idx: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if ((((rect_index) == ((0 as u32)))) || (((rect_index) == ((((1 as i32)) as u32))))) {
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((60 as i32)) as u32)).wrapping_add(idx)), color, ((b"SSPP_SRC_CONSTANT_COLOR + idx\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((384 as i32)) as u32)).wrapping_add(idx)), color, ((b"SSPP_SRC_CONSTANT_COLOR_REC1 + idx\0".as_ptr()) as *const u8));
    }
}

// source line 1114
unsafe extern "C" fn sde_hw_sspp_setup_qos_lut(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_pipe_qos_cfg) {
    let mut idx: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((96 as i32)) as u32)).wrapping_add(idx)), (*(cfg)).danger_lut, ((b"SSPP_DANGER_LUT + idx\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((100 as i32)) as u32)).wrapping_add(idx)), (*(cfg)).safe_lut, ((b"SSPP_SAFE_LUT + idx\0".as_ptr()) as *const u8));
    if ((!((*(ctx)).cap).is_null()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ctx)).cap)).perf_features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).perf_features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*((*(ctx)).cap)).perf_features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((116 as i32)) as u32)).wrapping_add(idx)), (((*(cfg)).creq_lut) as u32), ((b"SSPP_CREQ_LUT_0 + idx\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((120 as i32)) as u32)).wrapping_add(idx)), (((((*(cfg)).creq_lut) >> (((32 as i32)) as u32))) as u32), ((b"SSPP_CREQ_LUT_1 + idx\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((104 as i32)) as u32)).wrapping_add(idx)), (((*(cfg)).creq_lut) as u32), ((b"SSPP_CREQ_LUT + idx\0".as_ptr()) as *const u8));
    }
}

// source line 1135
unsafe extern "C" fn sde_hw_sspp_setup_qos_ctrl(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_pipe_qos_cfg) {
    let mut idx: u32 = 0 as u32;
    let mut qos_ctrl: u32 = (0 as u32);
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if (*(cfg)).vblank_en {
        { let __old = qos_ctrl; let __nv = (__old | ((((((*(cfg)).creq_vblank) & ((((3 as i32)) as u32)))) << (((20 as i32)) as u32)))); qos_ctrl = __nv; __nv };
        { let __old = qos_ctrl; let __nv = (__old | ((((((*(cfg)).danger_vblank) & ((((3 as i32)) as u32)))) << (((4 as i32)) as u32)))); qos_ctrl = __nv; __nv };
        { let __old = qos_ctrl; let __nv = (__old | ((((65536 as u64)) as u32))); qos_ctrl = __nv; __nv };
    }
    if (*(cfg)).danger_safe_en {
        { let __old = qos_ctrl; let __nv = (__old | ((((1 as u64)) as u32))); qos_ctrl = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((108 as i32)) as u32)).wrapping_add(idx)), qos_ctrl, ((b"SSPP_QOS_CTRL + idx\0".as_ptr()) as *const u8));
}

// source line 1160
unsafe extern "C" fn sde_hw_sspp_setup_ts_prefill(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_pipe_ts_cfg, mut index: u32) {
    let mut idx: u32 = 0 as u32;
    let mut ts_offset: u32 = 0 as u32;
    let mut ts_prefill_offset: u32 = 0 as u32;
    let mut ts_count: u32 = (0 as u32);
    let mut ts_bytes: u32 = (0 as u32);
    let mut cap: *const sde_sspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_sspp_cfg);
    if (((((!(!(ctx).is_null()))) || ((!(!(cfg).is_null()))))) || ((!(!((*(ctx)).cap).is_null())))) {
        return;
    }
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    cap = (((*(ctx)).cap) as *const sde_sspp_cfg);
    if ((((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32)))))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(cap)).perf_features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw const (*(cap)).perf_features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw const (*(cap)).perf_features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        ts_offset = (((304 as i32)) as u32);
        ts_prefill_offset = (((336 as i32)) as u32);
    } else {
        if ((((index) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(cap)).perf_features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw const (*(cap)).perf_features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw const (*(cap)).perf_features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            ts_offset = (((344 as i32)) as u32);
            ts_prefill_offset = (((340 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[drm:%s:%d] %s: unexpected idx:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_sspp_setup_ts_prefill\0".as_ptr()) as *const u8), (1188 as i32), ((b"sde_hw_sspp_setup_ts_prefill\0".as_ptr()) as *const u8), index) };
            return;
        }
    }
    if ((*(cfg)).time) != 0 {
        ts_count = (({ let mut _tmp: u64 = (((((((((19200000 as i32)) as u64)).wrapping_mul((*(cfg)).time))).wrapping_add((1000000 as u64)))).wrapping_sub((((1 as i32)) as u64)));
{ let mut __base: u32 = (((1000000 as u64)) as u32);
let mut __rem: u32 = (({ let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
_tmp = { let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
_tmp }) as u32);
        ts_bytes = (({ let mut _tmp: u64 = (((((*(cfg)).size).wrapping_add(((ts_count) as u64)))).wrapping_sub((((1 as i32)) as u64)));
{ let mut __base: u32 = ts_count;
let mut __rem: u32 = (({ let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
_tmp = { let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
_tmp }) as u32);
        if ((ts_bytes) > ((((255 as i32)) as u32))) {
            ts_bytes = (((255 as i32)) as u32);
        }
    }
    if (ts_count) != 0 {
        { let __old = ts_bytes; let __nv = (__old | ((((2281701376 as u64)) as u32))); ts_bytes = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ts_offset, ts_bytes, ((b"ts_offset\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ts_prefill_offset, ts_count, ((b"ts_prefill_offset\0".as_ptr()) as *const u8));
}

// source line 1206
unsafe extern "C" fn sde_hw_sspp_setup_cdp(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_pipe_cdp_cfg, mut index: u32) {
    let mut idx: u32 = 0 as u32;
    let mut cdp_cntl: u32 = (0 as u32);
    let mut cdp_cntl_offset: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
        cdp_cntl_offset = (((308 as i32)) as u32);
    } else {
        if ((index) == ((((2 as i32)) as u32))) {
            cdp_cntl_offset = (((316 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013[drm:%s:%d] %s: unexpected idx:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_sspp_setup_cdp\0".as_ptr()) as *const u8), (1225 as i32), ((b"sde_hw_sspp_setup_cdp\0".as_ptr()) as *const u8), index) };
            return;
        }
    }
    if (*(cfg)).enable {
        { let __old = cdp_cntl; let __nv = (__old | ((((1 as u64)) as u32))); cdp_cntl = __nv; __nv };
    }
    if (*(cfg)).ubwc_meta_enable {
        { let __old = cdp_cntl; let __nv = (__old | ((((2 as u64)) as u32))); cdp_cntl = __nv; __nv };
    }
    if (*(cfg)).tile_amortize_enable {
        { let __old = cdp_cntl; let __nv = (__old | ((((4 as u64)) as u32))); cdp_cntl = __nv; __nv };
    }
    if (((*(cfg)).preload_ahead) == ((((1 as i32)) as u32))) {
        { let __old = cdp_cntl; let __nv = (__old | ((((8 as u64)) as u32))); cdp_cntl = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), cdp_cntl_offset, cdp_cntl, ((b"cdp_cntl_offset\0".as_ptr()) as *const u8));
}

// source line 1241
unsafe extern "C" fn sde_hw_sspp_setup_sys_cache(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_pipe_sc_cfg) {
    let mut idx: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if (!(!(cfg).is_null())) {
        return;
    }
    val = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((444 as i32)) as u32)).wrapping_add(idx)))) as u32);
    if ((((((*(cfg)).flags) as u64)) & ((1 as u64)))) != 0 {
        val = ((((((((val) as u64)) & ((!((32768 as u64)))))) | ((((((((((*(cfg)).rd_en) as i32)) & ((1 as i32)))) << (((15 as i32)) as u32))) as u64)))) as u32);
    }
    if ((((((*(cfg)).flags) as u64)) & ((2 as u64)))) != 0 {
        if (((((*((*(ctx)).catalog)).hw_rev) >> (((28 as i32)) as u32))) >= ((12 as u32))) {
            val = ((((val) & ((((!((16128 as i32)))) as u32)))) | ((((((*(cfg)).rd_scid) & ((((63 as i32)) as u32)))) << (((8 as i32)) as u32))));
        } else {
            val = ((((val) & ((((!((7936 as i32)))) as u32)))) | ((((((*(cfg)).rd_scid) & ((((31 as i32)) as u32)))) << (((8 as i32)) as u32))));
        }
    }
    if ((((((*(cfg)).flags) as u64)) & ((4 as u64)))) != 0 {
        val = ((((val) & ((((!((786432 as i32)))) as u32)))) | ((((((*(cfg)).op_mode) & ((((3 as i32)) as u32)))) << (((18 as i32)) as u32))));
    }
    if ((((((*(cfg)).flags) as u64)) & ((8 as u64)))) != 0 {
        val = ((((val) & ((((!((15 as i32)))) as u32)))) | ((((*(cfg)).rd_op_type) & ((((15 as i32)) as u32)))));
    }
    if ((((((*(cfg)).flags) as u64)) & ((16 as u64)))) != 0 {
        val = ((((val) & ((((!((16 as i32)))) as u32)))) | ((((((((((*(cfg)).rd_noallocate) as i32)) & ((1 as i32)))) << (((4 as i32)) as u32))) as u32)));
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((444 as i32)) as u32)).wrapping_add(idx)), val, ((b"SSPP_SYS_CACHE_MODE + idx\0".as_ptr()) as *const u8));
}

// source line 1275
unsafe extern "C" fn sde_hw_sspp_setup_uidle_fill_scale(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_pipe_uidle_cfg) {
    let mut idx: u32 = 0 as u32;
    let mut fill_lvl: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    fill_lvl = (((*(cfg)).fill_level_scale) & ((((15 as i32)) as u32)));
    { let __old = fill_lvl; let __nv = (__old | ((((((*(cfg)).fill_level_scale) & ((((15 as i32)) as u32)))) << (((8 as i32)) as u32)))); fill_lvl = __nv; __nv };
    { let __old = fill_lvl; let __nv = (__old | ((((((*(cfg)).fill_level_scale) & ((((15 as i32)) as u32)))) << (((16 as i32)) as u32)))); fill_lvl = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((504 as i32)) as u32)).wrapping_add(idx)), fill_lvl, ((b"SSPP_FILL_LEVEL_SCALE + idx\0".as_ptr()) as *const u8));
}

// source line 1291
unsafe extern "C" fn sde_hw_sspp_setup_uidle(mut ctx: *mut sde_hw_pipe, mut cfg: *mut sde_hw_pipe_uidle_cfg, mut index: u32) {
    let mut idx: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    if ((index) == ((((2 as i32)) as u32))) {
        offset = (((500 as i32)) as u32);
    } else {
        offset = (((496 as i32)) as u32);
    }
    val = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((offset).wrapping_add(idx)))) as u32);
    val = ((((((((val) as u64)) & ((!((2147483648 as u64)))))) | ((if ((*(cfg)).enable) != 0 { (0 as u64) } else { (2147483648 as u64) })))) as u32);
    val = ((((val) & ((((!((267386880 as i32)))) as u32)))) | ((((*(cfg)).fal_allowed_threshold) << (((20 as i32)) as u32))));
    val = ((((val) & ((((!((983040 as i32)))) as u32)))) | ((((*(cfg)).fal10_exit_threshold) << (((16 as i32)) as u32))));
    val = ((((val) & ((((!((3840 as i32)))) as u32)))) | ((((*(cfg)).fal10_threshold) << (((8 as i32)) as u32))));
    val = ((((val) & ((((!((15 as i32)))) as u32)))) | ((*(cfg)).fal1_threshold));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((offset).wrapping_add(idx)), val, ((b"offset + idx\0".as_ptr()) as *const u8));
}

// source line 1316
unsafe extern "C" fn _setup_layer_ops_colorproc(mut c: *mut sde_hw_pipe, mut features: u64, mut is_virtual_pipe: bool) {
    let mut ret: i32 = (0 as i32);
    if is_virtual_pipe {
        { let __old = features; let __nv = (__old & ((!((24576 as u64))))); features = __nv; __nv };
        (*((*(c)).cap)).features = features;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((*((*(c)).cap)).sblk)).hsic_blk).version) == ((((65543 as i32)) as u32))) {
            ((*(c)).ops).setup_pa_hue = Some(sde_setup_pipe_pa_hue_v1_7);
            ((*(c)).ops).setup_pa_sat = Some(sde_setup_pipe_pa_sat_v1_7);
            ((*(c)).ops).setup_pa_val = Some(sde_setup_pipe_pa_val_v1_7);
            ((*(c)).ops).setup_pa_cont = Some(sde_setup_pipe_pa_cont_v1_7);
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((*((*(c)).cap)).sblk)).memcolor_blk).version) == ((((65543 as i32)) as u32))) {
            ((*(c)).ops).setup_pa_memcolor = Some(sde_setup_pipe_pa_memcol_v1_7);
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((*((*(c)).cap)).sblk)).gamut_blk).version) == ((((327680 as i32)) as u32))) {
            ret = reg_dmav1_init_sspp_op_v4((14 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_vig_gamut = Some(reg_dmav1_setup_vig_gamutv5);
            } else {
                ((*(c)).ops).setup_vig_gamut = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, *mut core::ffi::c_void)>::None);
            }
        }
        if ((((*((*((*(c)).cap)).sblk)).gamut_blk).version) == ((((393216 as i32)) as u32))) {
            ret = reg_dmav1_init_sspp_op_v4((14 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_vig_gamut = Some(reg_dmav1_setup_vig_gamutv6);
            } else {
                ((*(c)).ops).setup_vig_gamut = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, *mut core::ffi::c_void)>::None);
            }
        } else {
            if ((((*((*((*(c)).cap)).sblk)).gamut_blk).version) == ((((393217 as i32)) as u32))) {
                ret = reg_dmav1_init_sspp_op_v4((14 as i32), c);
                if (!((ret) != 0)) {
                    ((*(c)).ops).setup_vig_gamut = Some(reg_dmav2_setup_vig_gamutv61);
                } else {
                    ((*(c)).ops).setup_vig_gamut = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, *mut core::ffi::c_void)>::None);
                }
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((327680 as i32)) as u32))) {
            ret = reg_dmav1_init_sspp_op_v4((13 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_vig_igc = Some(reg_dmav1_setup_vig_igcv5);
            } else {
                ((*(c)).ops).setup_vig_igc = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, *mut core::ffi::c_void)>::None);
            }
        }
        if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((393216 as i32)) as u32))) {
            ret = reg_dmav1_init_sspp_op_v4((13 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_vig_igc = Some(reg_dmav1_setup_vig_igcv6);
            } else {
                ((*(c)).ops).setup_vig_igc = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, *mut core::ffi::c_void)>::None);
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((327680 as i32)) as u32))) {
            ret = reg_dmav1_init_sspp_op_v4((15 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_dma_igc = Some(reg_dmav1_setup_dma_igcv5);
            } else {
                ((*(c)).ops).setup_dma_igc = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, *mut core::ffi::c_void, u32)>::None);
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((327680 as i32)) as u32))) {
            ret = reg_dmav1_init_sspp_op_v4((16 as i32), c);
            if (!((ret) != 0)) {
                ((*(c)).ops).setup_dma_gc = Some(reg_dmav1_setup_dma_gcv5);
            } else {
                ((*(c)).ops).setup_dma_gc = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, *mut core::ffi::c_void, u32)>::None);
            }
        }
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((28 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((28 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((*((((&raw mut (*((*((*(c)).cap)).sblk)).fp16_igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65536 as i32)) as u32))))) {
        ((*(c)).ops).setup_fp16_igc = Some(sde_setup_fp16_igcv1);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((29 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((29 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((*((((&raw mut (*((*((*(c)).cap)).sblk)).fp16_gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65536 as i32)) as u32))))) {
        ((*(c)).ops).setup_fp16_gc = Some(sde_setup_fp16_gcv1);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((30 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((30 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((*((((&raw mut (*((*((*(c)).cap)).sblk)).fp16_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65536 as i32)) as u32))))) {
        ((*(c)).ops).setup_fp16_csc = Some(sde_setup_fp16_cscv1);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((*((((&raw mut (*((*((*(c)).cap)).sblk)).fp16_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65536 as i32)) as u32))))) {
        ((*(c)).ops).setup_fp16_unmult = Some(sde_setup_fp16_unmultv1);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((35 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((35 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).ucsc_igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65537 as i32)) as u32))) {
            ((*(c)).ops).setup_ucsc_igc = Some(sde_setup_ucsc_igcv1_1);
        } else {
            if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).ucsc_igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65536 as i32)) as u32))) {
                ((*(c)).ops).setup_ucsc_igc = Some(sde_setup_ucsc_igcv1);
            } else {
                ((*(c)).ops).setup_ucsc_igc = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, u32, *mut core::ffi::c_void)>::None);
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((36 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((36 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).ucsc_gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65537 as i32)) as u32))) {
            ((*(c)).ops).setup_ucsc_gc = Some(sde_setup_ucsc_gcv1_1);
        } else {
            if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).ucsc_gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65536 as i32)) as u32))) {
                ((*(c)).ops).setup_ucsc_gc = Some(sde_setup_ucsc_gcv1);
            } else {
                ((*(c)).ops).setup_ucsc_gc = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, u32, *mut core::ffi::c_void)>::None);
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((37 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((37 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65537 as i32)) as u32))) {
            ((*(c)).ops).setup_ucsc_csc = Some(sde_setup_ucsc_cscv1_1);
        } else {
            if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65536 as i32)) as u32))) {
                ((*(c)).ops).setup_ucsc_csc = Some(sde_setup_ucsc_cscv1);
            } else {
                ((*(c)).ops).setup_ucsc_csc = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, u32, *mut core::ffi::c_void)>::None);
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).ucsc_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65537 as i32)) as u32))) {
            ((*(c)).ops).setup_ucsc_unmult = Some(sde_setup_ucsc_unmultv1_1);
        } else {
            if ((((*((((&raw mut (*((*((*(c)).cap)).sblk)).ucsc_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65536 as i32)) as u32))) {
                ((*(c)).ops).setup_ucsc_unmult = Some(sde_setup_ucsc_unmultv1);
            } else {
                ((*(c)).ops).setup_ucsc_unmult = (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, u32, *mut core::ffi::c_void)>::None);
            }
        }
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((39 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((39 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((*((((&raw mut (*((*((*(c)).cap)).sblk)).ucsc_alpha_dither_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) == ((((65536 as i32)) as u32))))) {
        ((*(c)).ops).setup_ucsc_alpha_dither = Some(sde_setup_ucsc_alpha_ditherv1);
    }
}

// source line 1488
unsafe extern "C" fn sde_hw_sspp_setup_inverse_pma(mut ctx: *mut sde_hw_pipe, mut index: u32, mut enable: u32) {
    let mut op_mode: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || (((index) == ((((2 as i32)) as u32))))) {
        return;
    }
    offset = (*((((&raw mut (*((*((*(ctx)).cap)).sblk)).unmult_offset)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if (enable) != 0 {
        { let __old = op_mode; let __nv = (__old | ((((1 as u64)) as u32))); op_mode = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, op_mode, ((b"offset\0".as_ptr()) as *const u8));
}

// source line 1505
unsafe extern "C" fn sde_hw_sspp_setup_dgm_inverse_pma(mut ctx: *mut sde_hw_pipe, mut index: u32, mut enable: u32) {
    let mut offset: u32 = 0 as u32;
    let mut op_mode: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        return;
    }
    if ((index) == ((((2 as i32)) as u32))) {
        offset = (*((((&raw mut (*((*((*(ctx)).cap)).sblk)).unmult_offset)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    } else {
        offset = (*((((&raw mut (*((*((*(ctx)).cap)).sblk)).unmult_offset)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    }
    op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset)) as u32);
    if (enable) != 0 {
        { let __old = op_mode; let __nv = (__old | ((((1 as u64)) as u32))); op_mode = __nv; __nv };
    } else {
        { let __old = op_mode; let __nv = (__old & ((((!((1 as u64)))) as u32))); op_mode = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, op_mode, ((b"offset\0".as_ptr()) as *const u8));
}

// source line 1529
unsafe extern "C" fn sde_hw_sspp_setup_dgm_csc(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut sde_csc_cfg) {
    let mut idx: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    let mut op_mode: u32 = (0 as u32);
    let mut sblk: *const sde_sspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_sspp_sub_blks);
    if (((((!(!(ctx).is_null()))) || ((!(!((*(ctx)).cap).is_null()))))) || ((!(!((*((*(ctx)).cap)).sblk).is_null())))) {
        return;
    }
    sblk = (((*((*(ctx)).cap)).sblk) as *const sde_sspp_sub_blks);
    if ((index) == ((((2 as i32)) as u32))) {
        idx = (((1 as i32)) as u32);
    }
    offset = ((*((((&raw const (*(sblk)).dgm_csc_blk)) as *const sde_pp_blk)).wrapping_offset((idx) as isize))).base;
    if !(data).is_null() {
        { let __old = op_mode; let __nv = (__old | ((((1 as u64)) as u32))); op_mode = __nv; __nv };
        sde_hw_csc_matrix_coeff_setup((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((offset).wrapping_add((((4 as i32)) as u32))), data, (0 as u32));
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, op_mode, ((b"offset\0".as_ptr()) as *const u8));
}

// source line 1554
unsafe extern "C" fn sde_hw_sspp_setup_clk_force_ctrl(mut hw: *mut sde_hw_blk_reg_map, mut clk_ctrl: u32, mut enable: bool) -> bool {
    let mut reg_val: u32 = 0 as u32;
    let mut new_val: u32 = 0 as u32;
    if (!(!(hw).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(((((clk_ctrl) >= ((((1 as i32)) as u32)))) && (((clk_ctrl) < ((((15 as i32)) as u32))))))) {
        return ((0 as i32)) != 0;
    }
    reg_val = ((sde_reg_read(hw, (((816 as i32)) as u32))) as u32);
    if enable {
        new_val = ((((((reg_val) as u64)) | ((1 as u64)))) as u32);
    } else {
        new_val = ((((((reg_val) as u64)) & ((!((1 as u64)))))) as u32);
    }
    sde_reg_write(hw, (((816 as i32)) as u32), new_val, ((b"SSPP_CLK_CTRL\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (!((((((reg_val) as u64)) & ((1 as u64)))) != 0));
}

// source line 1578
unsafe extern "C" fn sde_hw_sspp_get_clk_ctrl_status(mut hw: *mut sde_hw_blk_reg_map, mut clk_ctrl: u32, mut status: *mut bool) -> i32 {
    if (!(!(hw).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((clk_ctrl) >= ((((1 as i32)) as u32)))) && (((clk_ctrl) < ((((15 as i32)) as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(status)) = (((((sde_reg_read(hw, (((820 as i32)) as u32))) as u64)) & ((1 as u64)))) != 0;
    return (0 as i32);
}

// source line 1592
unsafe extern "C" fn sde_hw_sspp_setup_line_insertion(mut ctx: *mut sde_hw_pipe, mut rect_index: u32, mut cfg: *mut sde_hw_pipe_line_insertion_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut ctl_off: u32 = (0 as u32);
    let mut size_off: u32 = (0 as u32);
    let mut ctl_val: u32 = (0 as u32);
    let mut idx: u32 = 0 as u32;
    if (((_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0) || ((!(!(cfg).is_null())))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if ((((rect_index) == ((0 as u32)))) || (((rect_index) == ((((1 as i32)) as u32))))) {
        ctl_off = (((480 as i32)) as u32);
        size_off = (((488 as i32)) as u32);
    } else {
        ctl_off = (((484 as i32)) as u32);
        size_off = (((492 as i32)) as u32);
    }
    if (*(cfg)).enable {
        ctl_val = (((((((((2147483648 as u64)) | ((((((*(cfg)).dummy_lines) << (((16 as i32)) as u32))) as u64)))) | ((((((*(cfg)).first_active_lines) << (((8 as i32)) as u32))) as u64)))) | ((((*(cfg)).active_lines) as u64)))) as u32);
    }
    sde_reg_write(c, ctl_off, ctl_val, ((b"ctl_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, size_off, (((*(cfg)).dst_h) << (((16 as i32)) as u32)), ((b"size_off\0".as_ptr()) as *const u8));
}

// source line 1623
unsafe extern "C" fn sde_hw_sspp_setup_cac(mut ctx: *mut sde_hw_pipe, mut cac_mode: u32, mut fov_en: bool, mut pp_idx: u32) {
    let mut opmode: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    opmode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((808 as i32)) as u32)).wrapping_add(idx)))) as u32);
    if ((cac_mode) == ((((1 as i32)) as u32))) {
        { let __old = opmode; let __nv = (__old | ((((256 as u64)) as u32))); opmode = __nv; __nv };
    } else {
        if ((cac_mode) == ((((2 as i32)) as u32))) {
            { let __old = opmode; let __nv = (__old | ((((257 as u64)) as u32))); opmode = __nv; __nv };
        } else {
            if ((cac_mode) == ((((8 as i32)) as u32))) {
                if (((((*(ctx)).idx) >= ((((1 as i32)) as u32)))) && ((((*(ctx)).idx) <= ((((8 as i32)) as u32))))) {
                    { let __old = opmode; let __nv = (__old & (((pp_idx) << (((24 as i32)) as u32)))); opmode = __nv; __nv };
                    { let __old = opmode; let __nv = (__old | ((((65793 as u64)) as u32))); opmode = __nv; __nv };
                } else {
                    { let __old = opmode; let __nv = (__old | ((((257 as u64)) as u32))); opmode = __nv; __nv };
                }
            } else {
                { let __old = opmode; let __nv = (__old | ((((251658240 as i32)) as u32))); opmode = __nv; __nv };
                { let __old = opmode; let __nv = (__old & ((((!((65793 as u64)))) as u32))); opmode = __nv; __nv };
            }
        }
    }
    if fov_en {
        { let __old = opmode; let __nv = (__old | ((((4096 as u64)) as u32))); opmode = __nv; __nv };
    } else {
        { let __old = opmode; let __nv = (__old & ((((!((4096 as u64)))) as u32))); opmode = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((808 as i32)) as u32)).wrapping_add(idx)), opmode, ((b"SSPP_CAC_CTRL + idx\0".as_ptr()) as *const u8));
}

// source line 1656
unsafe extern "C" fn sde_hw_sspp_setup_scaler_cac(mut ctx: *mut sde_hw_pipe, mut cac_cfg: *mut sde_hw_cac_cfg) {
    let mut idx: u32 = 0 as u32;
    if (((((!(!(ctx).is_null()))) || ((!(!(cac_cfg).is_null()))))) || ((_sspp_subblk_offset(ctx, (3 as i32), (((&raw mut (idx))) as *mut u32))) != 0)) {
        return;
    }
    sde_hw_setup_scaler_cac((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), idx, cac_cfg);
}

// source line 1668
unsafe extern "C" fn sde_hw_sspp_setup_img_size(mut ctx: *mut sde_hw_pipe, mut img_rec: *mut sde_rect) {
    let mut img_size: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    if (_sspp_subblk_offset(ctx, (1 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    img_size = (((((((((*(img_rec)).h) as i32)) << (((16 as i32)) as u32))) | ((((*(img_rec)).w) as i32)))) as u32);
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((4 as i32)) as u32)).wrapping_add(idx)), img_size, ((b"SSPP_SRC_IMG_SIZE + idx\0".as_ptr()) as *const u8));
}

// source line 1681
unsafe extern "C" fn _setup_layer_ops(mut c: *mut sde_hw_pipe, mut features: u64, mut perf_features: u64, mut is_virtual_pipe: bool) {
    let mut ret: i32 = 0 as i32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_format = Some(sde_hw_sspp_setup_format);
        ((*(c)).ops).setup_rects = Some(sde_hw_sspp_setup_rects);
        ((*(c)).ops).setup_sourceaddress = Some(sde_hw_sspp_setup_sourceaddress);
        ((*(c)).ops).get_sourceaddress = Some(sde_hw_sspp_get_source_addr);
        ((*(c)).ops).setup_solidfill = Some(sde_hw_sspp_setup_solidfill);
        ((*(c)).ops).setup_pe = Some(sde_hw_sspp_setup_pe_config);
        ((*(c)).ops).setup_secure_address = Some(sde_hw_sspp_setup_secure);
        ((*(c)).ops).set_src_split_order = Some(sde_hw_sspp_set_src_split_order);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_excl_rect = Some(_sde_hw_sspp_setup_excl_rect);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_qos_lut = Some(sde_hw_sspp_setup_qos_lut);
        ((*(c)).ops).setup_qos_ctrl = Some(sde_hw_sspp_setup_qos_ctrl);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (perf_features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_ts_prefill = Some(sde_hw_sspp_setup_ts_prefill);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        ((*(c)).ops).setup_csc = Some(sde_hw_sspp_setup_csc);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_dgm_csc = Some(sde_hw_sspp_setup_dgm_csc);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_sharpening = Some(sde_hw_sspp_setup_sharpening);
        ((*(c)).ops).setup_scaler = Some(_sde_hw_sspp_setup_scaler);
    }
    if sde_hw_sspp_multirect_enabled((((*(c)).cap) as *const sde_sspp_cfg)) {
        ((*(c)).ops).update_multirect = Some(sde_hw_sspp_update_multirect);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((40 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((40 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((41 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((41 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        ((*(c)).ops).setup_img_size = Some(sde_hw_sspp_setup_img_size);
        ((*(c)).ops).setup_cac_ctrl = Some(sde_hw_sspp_setup_cac);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        ((*(c)).ops).setup_scaler = Some(_sde_hw_sspp_setup_scaler3);
        ((*(c)).ops).setup_scaler_lut = (if (((is_qseed3_rev_qseed3lite((*(c)).catalog)) as i32)) != 0 { Some(reg_dmav1_setup_scaler3lite_lut) } else { Some(reg_dmav1_setup_scaler3_lut) });
        ret = reg_dmav1_init_sspp_op_v4((if (((is_qseed3_rev_qseed3lite((*(c)).catalog)) as i32)) != 0 { (22 as i32) } else { (3 as i32) }), c);
        if (!((ret) != 0)) {
            ((*(c)).ops).setup_scaler = Some(reg_dmav1_setup_vig_qseed3);
        } else {
            ((*(c)).ops).setup_scaler_cac = (if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((40 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((40 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((41 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((41 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0)) { Some(sde_hw_sspp_setup_scaler_cac) } else { (Option::<unsafe extern "C" fn(*mut sde_hw_pipe, *mut sde_hw_cac_cfg)>::None) });
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).get_meta_error = Some(sde_hw_sspp_get_meta_error);
        ((*(c)).ops).clear_meta_error = Some(sde_hw_sspp_clear_meta_error);
        ((*(c)).ops).get_ubwc_error = Some(sde_hw_sspp_get_ubwc_error_v1);
        ((*(c)).ops).clear_ubwc_error = Some(sde_hw_sspp_clear_ubwc_error_v1);
    } else {
        ((*(c)).ops).get_ubwc_error = Some(sde_hw_sspp_get_ubwc_error);
        ((*(c)).ops).clear_ubwc_error = Some(sde_hw_sspp_clear_ubwc_error);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((25 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((25 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_pre_downscale = Some(sde_hw_sspp_setup_pre_downscale);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (perf_features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_sys_cache = Some(sde_hw_sspp_setup_sys_cache);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (perf_features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_cdp = Some(sde_hw_sspp_setup_cdp);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (perf_features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_uidle = Some(sde_hw_sspp_setup_uidle);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (perf_features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (perf_features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            ((*(c)).ops).setup_uidle_fill_scale = Some(sde_hw_sspp_setup_uidle_fill_scale);
        }
    }
    _setup_layer_ops_colorproc(c, features, is_virtual_pipe);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_inverse_pma = Some(sde_hw_sspp_setup_dgm_inverse_pma);
    } else {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            ((*(c)).ops).setup_inverse_pma = Some(sde_hw_sspp_setup_inverse_pma);
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((32 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((32 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).set_ubwc_stats_roi = Some(sde_hw_sspp_ubwc_stats_set_roi);
        ((*(c)).ops).get_ubwc_stats_data = Some(sde_hw_sspp_ubwc_stats_get_data);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((34 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((34 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(c)).ops).setup_line_insertion = Some(sde_hw_sspp_setup_line_insertion);
    }
}

// source line 1790
unsafe extern "C" fn _sspp_offset(mut sspp: u32, mut addr: *mut core::ffi::c_void, mut catalog: *mut sde_mdss_cfg, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_sspp_cfg {
    let mut i: i32 = 0 as i32;
    let mut cfg: *mut sde_sspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_cfg);
    if ((((((((sspp) < ((((15 as i32)) as u32)))) && (!(catalog).is_null()))) && (!(addr).is_null()))) && (!(b).is_null())) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(catalog)).sspp_count))) { break '__kf_loop_1; }
                if ((sspp) == (((*((((&raw mut (*(catalog)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).id)) {
                    (*(b)).base_off = addr;
                    (*(b)).blk_off = ((*((((&raw mut (*(catalog)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).base;
                    (*(b)).length = ((*((((&raw mut (*(catalog)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))).len;
                    (*(b)).hw_rev = (*(catalog)).hw_rev;
                    (*(b)).log_mask = (((128 as i32)) as u32);
                    cfg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof((((((((((&raw mut (*(catalog)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_sspp_cfg)) as *const core::ffi::c_void), (72u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof((((((((((&raw mut (*(catalog)).sspp)) as *mut sde_sspp_cfg)).wrapping_offset((i) as isize))) as *mut sde_sspp_cfg)) as *const core::ffi::c_void), (72u64), (3264 as u32));
}
_res } }) as *mut sde_sspp_cfg);
                    if (!(!(cfg).is_null())) {
                        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_sspp_cfg);
                    }
                    return cfg;
                }
            }
        }
    }
    return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_sspp_cfg);
}

// source line 1821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_sspp_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut catalog: *mut sde_mdss_cfg, mut is_virtual_pipe: bool, mut clk_client: *mut sde_vbif_clk_client, mut dpu_idx: u32) -> *mut sde_hw_pipe {
    let mut hw_pipe: *mut sde_hw_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pipe);
    let mut cfg: *mut sde_sspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_sspp_cfg);
    if (((!(!(addr).is_null()))) || ((!(!(catalog).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_pipe);
    }
    hw_pipe = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((504u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((504u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_pipe);
    if (!(!(hw_pipe).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_pipe);
    }
    cfg = _sspp_offset(idx, addr, catalog, (((&raw mut (*(hw_pipe)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((hw_pipe) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_pipe);
    }
    (*(hw_pipe)).catalog = catalog;
    (*(hw_pipe)).mdp = (((((((&raw mut (*(catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_mdp_cfg);
    (*(hw_pipe)).idx = idx;
    (*(hw_pipe)).cap = cfg;
    (*(hw_pipe)).dpu_idx = dpu_idx;
    _setup_layer_ops(hw_pipe, (*((*(hw_pipe)).cap)).features, (*((*(hw_pipe)).cap)).perf_features, is_virtual_pipe);
    if ((*(catalog)).qseed_hw_rev) != 0 {
        sde_init_scaler_blk((((&raw mut (*((*((*(hw_pipe)).cap)).sblk)).scaler_blk)) as *mut sde_scaler_blk), (*(catalog)).qseed_hw_rev);
    }
    if (!(is_virtual_pipe)) {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(hw_pipe)).hw).blk_off, ((((*(hw_pipe)).hw).blk_off).wrapping_add(((*(hw_pipe)).hw).length)), ((*(hw_pipe)).hw).xin_id);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"CSC_0\0".as_ptr()) as *const u8), ((((*(hw_pipe)).hw).blk_off).wrapping_add((((2048 as i32)) as u32))), ((((((*(hw_pipe)).hw).blk_off).wrapping_add((((2048 as i32)) as u32)))).wrapping_add((((252 as i32)) as u32))), ((*(hw_pipe)).hw).xin_id);
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"CSC_1\0".as_ptr()) as *const u8), ((((*(hw_pipe)).hw).blk_off).wrapping_add((((6144 as i32)) as u32))), ((((((*(hw_pipe)).hw).blk_off).wrapping_add((((6144 as i32)) as u32)))).wrapping_add((((252 as i32)) as u32))), ((*(hw_pipe)).hw).xin_id);
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"DGM_0\0".as_ptr()) as *const u8), ((((*(hw_pipe)).hw).blk_off).wrapping_add((((2544 as i32)) as u32))), ((((((*(hw_pipe)).hw).blk_off).wrapping_add((((2544 as i32)) as u32)))).wrapping_add((((1056 as i32)) as u32))), ((*(hw_pipe)).hw).xin_id);
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"DGM_1\0".as_ptr()) as *const u8), ((((*(hw_pipe)).hw).blk_off).wrapping_add((((6640 as i32)) as u32))), ((((((*(hw_pipe)).hw).blk_off).wrapping_add((((6640 as i32)) as u32)))).wrapping_add((((1056 as i32)) as u32))), ((*(hw_pipe)).hw).xin_id);
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut ((*((*(cfg)).sblk)).gamut_blk).name)) as *mut u8)) as *const u8), ((((*(hw_pipe)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).gamut_blk).base)), ((((((*(hw_pipe)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).gamut_blk).base))).wrapping_add((((460 as i32)) as u32))), ((*(hw_pipe)).hw).xin_id);
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((37 as i32)) as u64), (((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((37 as i32)) as u64), (((((&raw mut (*((*(hw_pipe)).cap)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"UCSC_0\0".as_ptr()) as *const u8), ((((*(hw_pipe)).hw).blk_off).wrapping_add(((*((((&raw mut (*((*(cfg)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base)), ((((((*(hw_pipe)).hw).blk_off).wrapping_add(((*((((&raw mut (*((*(cfg)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base))).wrapping_add((((128 as i32)) as u32))), ((*(hw_pipe)).hw).xin_id);
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"UCSC_1\0".as_ptr()) as *const u8), ((((*(hw_pipe)).hw).blk_off).wrapping_add(((*((((&raw mut (*((*(cfg)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base)), ((((((*(hw_pipe)).hw).blk_off).wrapping_add(((*((((&raw mut (*((*(cfg)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base))).wrapping_add((((128 as i32)) as u32))), ((*(hw_pipe)).hw).xin_id);
        }
    }
    if (((((*((*(cfg)).sblk)).scaler_blk).len) != 0) && ((!(is_virtual_pipe)))) {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut ((*((*(cfg)).sblk)).scaler_blk).name)) as *mut u8)) as *const u8), ((((*(hw_pipe)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).scaler_blk).base)), ((((((*(hw_pipe)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).scaler_blk).base))).wrapping_add(((*((*(cfg)).sblk)).scaler_blk).len)), ((*(hw_pipe)).hw).xin_id);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if (((((*(cfg)).clk_ctrl) >= ((((1 as i32)) as u32)))) && ((((*(cfg)).clk_ctrl) < ((((15 as i32)) as u32))))) {
            (*(clk_client)).hw = (((&raw mut (*(hw_pipe)).hw)) as *mut sde_hw_blk_reg_map);
            (*(clk_client)).clk_ctrl = (*(cfg)).clk_ctrl;
            ((*(clk_client)).ops).get_clk_ctrl_status = Some(sde_hw_sspp_get_clk_ctrl_status);
            ((*(clk_client)).ops).setup_clk_force_ctrl = Some(sde_hw_sspp_setup_clk_force_ctrl);
        } else {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sspp clk ctrl type %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_sspp_init\0".as_ptr()) as *const u8), (1917 as i32), (*(cfg)).clk_ctrl) };
        }
    }
    return hw_pipe;
}

// source line 1924
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_sspp_destroy(mut ctx: *mut sde_hw_pipe) {
    if !(ctx).is_null() {
        reg_dmav1_deinit_sspp_ops(ctx);
        kfree((((*(ctx)).cap) as *const core::ffi::c_void));
    }
    kfree(((ctx) as *const core::ffi::c_void));
}

