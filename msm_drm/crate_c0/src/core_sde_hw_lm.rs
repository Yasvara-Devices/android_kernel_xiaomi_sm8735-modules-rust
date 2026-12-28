// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_lm
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_lm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
unsafe extern "C" fn _lm_offset(mut mixer: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_lm_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).mixer_count))) { break '__kf_loop_1; }
            if ((mixer) == (((*((((&raw mut (*(m)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((16 as i32)) as u32);
                return (((((((&raw mut (*(m)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((i) as isize))) as *mut sde_lm_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_lm_cfg);
}

// source line 79
#[inline(always)]
unsafe extern "C" fn _stage_offset(mut ctx: *mut sde_hw_mixer, mut stage: u32) -> i32 {
    let mut sblk: *const sde_lm_sub_blks = (((*((*(ctx)).cap)).sblk) as *const sde_lm_sub_blks);
    let mut rc: i32 = 0 as i32;
    if ((stage) == ((0 as u32))) {
        rc = ((22 as i32)).wrapping_neg();
    } else {
        if ((stage) <= ((*(sblk)).maxblendstages)) {
            rc = (((*((((&raw const (*(sblk)).blendstage_base)) as *const u32)).wrapping_offset((((stage).wrapping_sub((((1 as i32)) as u32)))) as isize))) as i32);
        } else {
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 94
unsafe extern "C" fn sde_hw_lm_setup_out(mut ctx: *mut sde_hw_mixer, mut mixer: *mut sde_hw_mixer_cfg) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut outsize: u32 = 0 as u32;
    let mut op_mode: u32 = ((sde_reg_read(c, (0 as u32))) as u32);
    outsize = (((((*(mixer)).out_height) << (((16 as i32)) as u32))) | ((*(mixer)).out_width));
    sde_reg_write(c, (((4 as i32)) as u32), outsize, ((b"LM_OUT_SIZE\0".as_ptr()) as *const u8));
    if (*(mixer)).right_mixer {
        { let __old = op_mode; let __nv = (__old | ((((2147483648 as u64)) as u32))); op_mode = __nv; __nv };
    } else {
        { let __old = op_mode; let __nv = (__old & ((((!((2147483648 as u64)))) as u32))); op_mode = __nv; __nv };
    }
    sde_reg_write(c, (0 as u32), op_mode, ((b"LM_OP_MODE\0".as_ptr()) as *const u8));
}

// source line 114
unsafe extern "C" fn sde_hw_lm_setup_border_color(mut ctx: *mut sde_hw_mixer, mut color: *mut sde_mdss_color, mut border_en: u8) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if (border_en) != 0 {
        sde_reg_write(c, (((8 as i32)) as u32), (((((*(color)).color_0) & ((((4095 as i32)) as u32)))) | ((((((*(color)).color_1) & ((((4095 as i32)) as u32)))) << (((16 as i32)) as u32)))), ((b"LM_BORDER_COLOR_0\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((16 as i32)) as u32), (((((*(color)).color_2) & ((((4095 as i32)) as u32)))) | ((((((*(color)).color_3) & ((((4095 as i32)) as u32)))) << (((16 as i32)) as u32)))), ((b"LM_BORDER_COLOR_1\0".as_ptr()) as *const u8));
    }
}

// source line 130
unsafe extern "C" fn sde_hw_lm_setup_border_color_v1(mut ctx: *mut sde_hw_mixer, mut color: *mut sde_mdss_color, mut border_en: u8) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if (border_en) != 0 {
        sde_reg_write(c, (((28 as i32)) as u32), (((((*(color)).color_0) & ((((4095 as i32)) as u32)))) | ((((((*(color)).color_1) & ((((4095 as i32)) as u32)))) << (((16 as i32)) as u32)))), ((b"LM_BORDER_COLOR_0_V1\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((32 as i32)) as u32), (((((*(color)).color_2) & ((((4095 as i32)) as u32)))) | ((((((*(color)).color_3) & ((((4095 as i32)) as u32)))) << (((16 as i32)) as u32)))), ((b"LM_BORDER_COLOR_1_V1\0".as_ptr()) as *const u8));
    }
}

// source line 146
unsafe extern "C" fn sde_hw_lm_setup_border_color_10_bits(mut ctx: *mut sde_hw_mixer, mut color: *mut sde_mdss_color, mut border_en: u8) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if (!((border_en) != 0)) {
        return;
    }
    sde_reg_write(c, (((28 as i32)) as u32), (((((*(color)).color_0) & ((((1023 as i32)) as u32)))) | ((((((*(color)).color_1) & ((((1023 as i32)) as u32)))) << (((16 as i32)) as u32)))), ((b"LM_BORDER_COLOR_0_V1\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((32 as i32)) as u32), (((((*(color)).color_2) & ((((1023 as i32)) as u32)))) | ((((((*(color)).color_3) & ((((1023 as i32)) as u32)))) << (((16 as i32)) as u32)))), ((b"LM_BORDER_COLOR_1_V1\0".as_ptr()) as *const u8));
}

// source line 163
unsafe extern "C" fn sde_hw_lm_setup_blend_config_combined_alpha(mut ctx: *mut sde_hw_mixer, mut stage: u32, mut fg_alpha: u32, mut bg_alpha: u32, mut blend_op: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut const_alpha: u32 = 0 as u32;
    if ((stage) == ((0 as u32))) {
        return;
    }
    stage_off = _stage_offset(ctx, stage);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((stage_off) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_hw_lm_22();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    const_alpha = ((((bg_alpha) & ((((255 as i32)) as u32)))) | (((((fg_alpha) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((4 as i32)).wrapping_add(stage_off))) as u32), const_alpha, ((b"LM_BLEND0_CONST_ALPHA + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), blend_op, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
}

// source line 183
unsafe extern "C" fn sde_hw_lm_setup_blend_config_combined_alpha_v1(mut ctx: *mut sde_hw_mixer, mut stage: u32, mut fg_alpha: u32, mut bg_alpha: u32, mut blend_op: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut const_alpha: u32 = 0 as u32;
    if ((stage) == ((0 as u32))) {
        return;
    }
    stage_off = _stage_offset(ctx, stage);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((stage_off) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_hw_lm_23();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    const_alpha = ((((bg_alpha) & ((((255 as i32)) as u32)))) | (((((fg_alpha) & ((((255 as i32)) as u32)))) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), const_alpha, ((b"LM_BLEND0_CONST_ALPHA_V1 + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), blend_op, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
}

// source line 203
unsafe extern "C" fn sde_hw_lm_setup_blend_config_combined_alpha_10_bits(mut ctx: *mut sde_hw_mixer, mut stage: u32, mut fg_alpha: u32, mut bg_alpha: u32, mut blend_op: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut const_alpha: u32 = 0 as u32;
    if ((stage) == ((0 as u32))) {
        return;
    }
    stage_off = _stage_offset(ctx, stage);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((stage_off) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_hw_lm_24();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    const_alpha = ((((bg_alpha) & ((((1023 as i32)) as u32)))) | (((((fg_alpha) & ((((1023 as i32)) as u32)))) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), const_alpha, ((b"LM_BLEND0_CONST_ALPHA_V1 + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), blend_op, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
}

// source line 223
unsafe extern "C" fn sde_hw_lm_setup_blend_config(mut ctx: *mut sde_hw_mixer, mut stage: u32, mut fg_alpha: u32, mut bg_alpha: u32, mut blend_op: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    if ((stage) == ((0 as u32))) {
        return;
    }
    stage_off = _stage_offset(ctx, stage);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((stage_off) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_hw_lm_25();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    sde_reg_write(c, (((((4 as i32)).wrapping_add(stage_off))) as u32), fg_alpha, ((b"LM_BLEND0_FG_ALPHA + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), bg_alpha, ((b"LM_BLEND0_BG_ALPHA + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), blend_op, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
}

// source line 241
unsafe extern "C" fn sde_hw_lm_setup_color3(mut ctx: *mut sde_hw_mixer, mut mixer_op_mode: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut op_mode: i32 = sde_reg_read(c, (0 as u32));
    op_mode = ((((((((op_mode) as u64)) & ((3221225472 as u64)))) | (((mixer_op_mode) as u64)))) as i32);
    sde_reg_write(c, (0 as u32), ((op_mode) as u32), ((b"LM_OP_MODE\0".as_ptr()) as *const u8));
}

// source line 255
unsafe extern "C" fn sde_hw_lm_setup_color3_v1(mut ctx: *mut sde_hw_mixer, mut mixer_op_mode: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut stages: i32 = 0 as i32;
    let mut stage_off: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    stages = (((*((*((*(ctx)).cap)).sblk)).maxblendstages) as i32);
    if ((stages) < ((0 as i32))) {
        return;
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (stages))) { break '__kf_loop_1; }
            stage_off = _stage_offset(ctx, ((i) as u32));
            if ({ let mut __ret_warn_on: i32 = (((!((!(((stage_off) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_hw_lm_26();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                return;
            }
            val = sde_reg_read(c, (((((0 as i32)).wrapping_add(stage_off))) as u32));
            if (((((mixer_op_mode) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                { let __old = val; let __nv = (__old | ((((1073741824 as u64)) as i32))); val = __nv; __nv };
            } else {
                { let __old = val; let __nv = (__old & ((((!((1073741824 as u64)))) as i32))); val = __nv; __nv };
            }
            sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), ((val) as u32), ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
        }
    }
}

// source line 285
unsafe extern "C" fn sde_hw_lm_gc(mut mixer: *mut sde_hw_mixer, mut cfg: *mut core::ffi::c_void) {
}

// source line 290
unsafe extern "C" fn sde_hw_lm_clear_dim_layer(mut ctx: *mut sde_hw_mixer) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut sblk: *const sde_lm_sub_blks = (((*((*(ctx)).cap)).sblk) as *const sde_lm_sub_blks);
    let mut stage_off: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut reset: u32 = (((65536 as u64)) as u32);
    let mut val: u32 = 0 as u32;
    reset = (!(reset));
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) <= ((*(sblk)).maxblendstages))) { break '__kf_loop_1; }
            stage_off = _stage_offset(ctx, ((i) as u32));
            if ({ let mut __ret_warn_on: i32 = (((!((!(((stage_off) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_hw_lm_27();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                return;
            }
            val = ((sde_reg_read(c, (((((0 as i32)).wrapping_add(stage_off))) as u32))) as u32);
            { let __old = val; let __nv = (__old & (reset)); val = __nv; __nv };
            sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
        }
    }
}

// source line 313
unsafe extern "C" fn sde_hw_lm_setup_dim_layer(mut ctx: *mut sde_hw_mixer, mut dim_layer: *mut sde_hw_dim_layer) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut val: u32 = (0 as u32);
    let mut alpha: u32 = (0 as u32);
    if (((*(dim_layer)).stage) == ((0 as u32))) {
        return;
    }
    stage_off = _stage_offset(ctx, (*(dim_layer)).stage);
    if ((stage_off) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid stage_off:%d for dim layer\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_dim_layer\0".as_ptr()) as *const u8), (325 as i32), stage_off) };
        return;
    }
    alpha = ((((*(dim_layer)).color_fill).color_3) & ((((255 as i32)) as u32)));
    val = ((((((((((*(dim_layer)).color_fill).color_1) << (((2 as i32)) as u32))) & ((((4095 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((((((*(dim_layer)).color_fill).color_0) << (((2 as i32)) as u32))) & ((((4095 as i32)) as u32)))));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_COLOR_0 + stage_off\0".as_ptr()) as *const u8));
    val = ((((((alpha) << (((4 as i32)) as u32))) << (((16 as i32)) as u32))) | (((((((*(dim_layer)).color_fill).color_2) << (((2 as i32)) as u32))) & ((((4095 as i32)) as u32)))));
    sde_reg_write(c, (((((12 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_COLOR_1 + stage_off\0".as_ptr()) as *const u8));
    val = ((((((((((*(dim_layer)).rect).h) as i32)) << (((16 as i32)) as u32))) | (((((*(dim_layer)).rect).w) as i32)))) as u32);
    sde_reg_write(c, (((((16 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_SIZE + stage_off\0".as_ptr()) as *const u8));
    val = ((((((((((*(dim_layer)).rect).y) as i32)) << (((16 as i32)) as u32))) | (((((*(dim_layer)).rect).x) as i32)))) as u32);
    sde_reg_write(c, (((((20 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_XY + stage_off\0".as_ptr()) as *const u8));
    val = (((65536 as u64)) as u32);
    { let __old = val; let __nv = (__old | ((((256 as i32)) as u32))); val = __nv; __nv };
    if ((((*(dim_layer)).flags) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = val; let __nv = (__old | ((((131072 as u64)) as u32))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old & ((((!((131072 as u64)))) as u32))); val = __nv; __nv };
    }
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
    val = ((((alpha) << (((16 as i32)) as u32))) | ((((((255 as i32)) as u32)).wrapping_sub(alpha))));
    sde_reg_write(c, (((((4 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_CONST_ALPHA + stage_off\0".as_ptr()) as *const u8));
}

// source line 355
unsafe extern "C" fn sde_hw_lm_setup_dim_layer_v1(mut ctx: *mut sde_hw_mixer, mut dim_layer: *mut sde_hw_dim_layer) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut val: u32 = (0 as u32);
    let mut alpha: u32 = (0 as u32);
    if (((*(dim_layer)).stage) == ((0 as u32))) {
        return;
    }
    stage_off = _stage_offset(ctx, (*(dim_layer)).stage);
    if ((stage_off) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid stage_off:%d for dim layer\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_dim_layer_v1\0".as_ptr()) as *const u8), (367 as i32), stage_off) };
        return;
    }
    alpha = ((((*(dim_layer)).color_fill).color_3) & ((((255 as i32)) as u32)));
    val = ((((((((((*(dim_layer)).color_fill).color_1) << (((2 as i32)) as u32))) & ((((4095 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((((((*(dim_layer)).color_fill).color_0) << (((2 as i32)) as u32))) & ((((4095 as i32)) as u32)))));
    sde_reg_write(c, (((((12 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_COLOR_0_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((((((alpha) << (((4 as i32)) as u32))) << (((16 as i32)) as u32))) | (((((((*(dim_layer)).color_fill).color_2) << (((2 as i32)) as u32))) & ((((4095 as i32)) as u32)))));
    sde_reg_write(c, (((((16 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_COLOR_1_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((((((((((*(dim_layer)).rect).h) as i32)) << (((16 as i32)) as u32))) | (((((*(dim_layer)).rect).w) as i32)))) as u32);
    sde_reg_write(c, (((((20 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_SIZE_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((((((((((*(dim_layer)).rect).y) as i32)) << (((16 as i32)) as u32))) | (((((*(dim_layer)).rect).x) as i32)))) as u32);
    sde_reg_write(c, (((((24 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_XY_V1 + stage_off\0".as_ptr()) as *const u8));
    val = (((65536 as u64)) as u32);
    { let __old = val; let __nv = (__old | ((((256 as i32)) as u32))); val = __nv; __nv };
    if ((((*(dim_layer)).flags) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = val; let __nv = (__old | ((((131072 as u64)) as u32))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old & ((((!((131072 as u64)))) as u32))); val = __nv; __nv };
    }
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
    val = ((((alpha) << (((16 as i32)) as u32))) | ((((((255 as i32)) as u32)).wrapping_sub(alpha))));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_CONST_ALPHA_V1 + stage_off\0".as_ptr()) as *const u8));
}

// source line 397
unsafe extern "C" fn sde_hw_lm_setup_dim_layer_10_bits(mut ctx: *mut sde_hw_mixer, mut dim_layer: *mut sde_hw_dim_layer) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut val: u32 = (0 as u32);
    let mut alpha: u32 = (0 as u32);
    if (((*(dim_layer)).stage) == ((0 as u32))) {
        return;
    }
    stage_off = _stage_offset(ctx, (*(dim_layer)).stage);
    if ((stage_off) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid stage_off:%d for dim layer\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_dim_layer_10_bits\0".as_ptr()) as *const u8), (409 as i32), stage_off) };
        return;
    }
    alpha = ((((*(dim_layer)).color_fill).color_3) & ((((1023 as i32)) as u32)));
    val = ((((((((*(dim_layer)).color_fill).color_1) & ((((1023 as i32)) as u32)))) << (((16 as i32)) as u32))) | (((((*(dim_layer)).color_fill).color_0) & ((((1023 as i32)) as u32)))));
    sde_reg_write(c, (((((12 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_COLOR_0_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((((alpha) << (((16 as i32)) as u32))) | (((((*(dim_layer)).color_fill).color_2) & ((((1023 as i32)) as u32)))));
    sde_reg_write(c, (((((16 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_COLOR_1_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((((((((((*(dim_layer)).rect).h) as i32)) << (((16 as i32)) as u32))) | (((((*(dim_layer)).rect).w) as i32)))) as u32);
    sde_reg_write(c, (((((20 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_SIZE_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((((((((((*(dim_layer)).rect).y) as i32)) << (((16 as i32)) as u32))) | (((((*(dim_layer)).rect).x) as i32)))) as u32);
    sde_reg_write(c, (((((24 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_XY_V1 + stage_off\0".as_ptr()) as *const u8));
    val = (((65536 as u64)) as u32);
    { let __old = val; let __nv = (__old | ((((256 as i32)) as u32))); val = __nv; __nv };
    if ((((*(dim_layer)).flags) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = val; let __nv = (__old | ((((131072 as u64)) as u32))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old & ((((!((131072 as u64)))) as u32))); val = __nv; __nv };
    }
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
    val = ((((alpha) << (((16 as i32)) as u32))) | ((((((1023 as i32)) as u32)).wrapping_sub(alpha))));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_CONST_ALPHA_V1 + stage_off\0".as_ptr()) as *const u8));
}

// source line 439
unsafe extern "C" fn sde_hw_lm_setup_misr(mut ctx: *mut sde_hw_mixer, mut enable: bool, mut frame_count: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut config: u32 = (0 as u32);
    sde_reg_write(c, (((784 as i32)) as u32), (((1024 as u64)) as u32), ((b"LM_MISR_CTRL\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if enable {
        config = ((((((((((frame_count) & ((((255 as i32)) as u32)))) as u64)) | ((256 as u64)))) | ((2147483648 as u64)))) as u32);
    }
    sde_reg_write(c, (((784 as i32)) as u32), config, ((b"LM_MISR_CTRL\0".as_ptr()) as *const u8));
}

// source line 456
unsafe extern "C" fn sde_hw_lm_collect_misr(mut ctx: *mut sde_hw_mixer, mut nonblock: bool, mut misr_value: *mut u32) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut ctrl: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (!(!(misr_value).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ctrl = ((sde_reg_read(c, (((784 as i32)) as u32))) as u32);
    if (!(nonblock)) {
        if (((((ctrl) as u64)) & ((256 as u64)))) != 0 {
            rc = { let mut __timeout_us: u64 = (((84000 as i32)) as u64);
let mut __sleep_us: u64 = (((500 as i32)) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        ctrl = ((sde_reg_read(c, (((784 as i32)) as u32))) as u32);
        if ((((((ctrl) as u64)) & ((512 as u64)))) > ((0 as u64))) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
            if (rc) != 0 {
                return rc;
            }
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(misr_value)) = ((sde_reg_read(c, (((788 as i32)) as u32))) as u32);
    return rc;
}

// source line 483
unsafe extern "C" fn sde_hw_clear_noise_layer(mut ctx: *mut sde_hw_mixer) {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut sblk: *const sde_lm_sub_blks = (((*((*(ctx)).cap)).sblk) as *const sde_lm_sub_blks);
    let mut stage_off: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut reset: u32 = (((2147745792 as u64)) as u32);
    let mut val: u32 = 0 as u32;
    reset = (!(reset));
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) <= ((*(sblk)).maxblendstages))) { break '__kf_loop_1; }
            stage_off = _stage_offset(ctx, ((i) as u32));
            if ({ let mut __ret_warn_on: i32 = (((!((!(((stage_off) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_hw_lm_28();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                return;
            }
            val = ((sde_reg_read(c, (((((0 as i32)).wrapping_add(stage_off))) as u32))) as u32);
            { let __old = val; let __nv = (__old & (reset)); val = __nv; __nv };
            sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
        }
    }
    sde_reg_write(c, (((800 as i32)) as u32), (0 as u32), ((b"LM_NOISE_LAYER\0".as_ptr()) as *const u8));
}

// source line 506
unsafe extern "C" fn sde_hw_lm_setup_noise_layer(mut ctx: *mut sde_hw_mixer, mut cfg: *mut sde_hw_noise_layer_cfg) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut val: u32 = (0 as u32);
    let mut alpha: u32 = (0 as u32);
    let mut sblk: *const sde_lm_sub_blks = (((*((*(ctx)).cap)).sblk) as *const sde_lm_sub_blks);
    let mut mixer: *mut sde_hw_mixer_cfg = (((&raw mut (*(ctx)).cfg)) as *mut sde_hw_mixer_cfg);
    sde_hw_clear_noise_layer(ctx);
    if (!(!(cfg).is_null())) {
        return (0 as i32);
    }
    if (((((((*(cfg)).noise_blend_stage) == ((0 as u32)))) || ((((((*(cfg)).noise_blend_stage).wrapping_add((((1 as i32)) as u32)))) != ((*(cfg)).attn_blend_stage))))) || ((((*(cfg)).attn_blend_stage) >= ((*(sblk)).maxblendstages)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid noise_blend_stage %d attn_blend_stage %d max stage %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_noise_layer\0".as_ptr()) as *const u8), (523 as i32), (*(cfg)).noise_blend_stage, (*(cfg)).attn_blend_stage, (*(sblk)).maxblendstages) };
        return ((22 as i32)).wrapping_neg();
    }
    stage_off = _stage_offset(ctx, (*(cfg)).noise_blend_stage);
    if ((stage_off) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid stage_off:%d for noise layer blend stage:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_noise_layer\0".as_ptr()) as *const u8), (530 as i32), stage_off, (*(cfg)).noise_blend_stage) };
        return ((22 as i32)).wrapping_neg();
    }
    val = (((2147745792 as u64)) as u32);
    { let __old = val; let __nv = (__old | ((((256 as i32)) as u32))); val = __nv; __nv };
    alpha = (((((255 as i32)) as u32)) | ((((*(cfg)).alpha_noise) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((4 as i32)).wrapping_add(stage_off))) as u32), alpha, ((b"LM_BLEND0_CONST_ALPHA + stage_off\0".as_ptr()) as *const u8));
    val = ((((*(ctx)).cfg).out_width) | (((((*(ctx)).cfg).out_height) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((16 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_SIZE + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((20 as i32)).wrapping_add(stage_off))) as u32), (0 as u32), ((b"LM_BLEND0_FG_COLOR_FILL_XY + stage_off\0".as_ptr()) as *const u8));
    val = ((sde_reg_read(c, (0 as u32))) as u32);
    val = (((((((1 as i32)) << (((*(cfg)).noise_blend_stage) as u32))) as u32)) | (val));
    sde_reg_write(c, (0 as u32), val, ((b"LM_OP_MODE\0".as_ptr()) as *const u8));
    stage_off = _stage_offset(ctx, (*(cfg)).attn_blend_stage);
    if ((stage_off) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid stage_off:%d for atten layer blend stage:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_noise_layer\0".as_ptr()) as *const u8), (549 as i32), stage_off, (*(cfg)).attn_blend_stage) };
        sde_hw_clear_noise_layer(ctx);
        return ((22 as i32)).wrapping_neg();
    }
    val = (((2147549185 as u64)) as u32);
    { let __old = val; let __nv = (__old | ((((4 as u64)) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((256 as i32)) as u32))); val = __nv; __nv };
    alpha = (*(cfg)).attn_factor;
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((4 as i32)).wrapping_add(stage_off))) as u32), alpha, ((b"LM_BLEND0_CONST_ALPHA + stage_off\0".as_ptr()) as *const u8));
    val = ((sde_reg_read(c, (0 as u32))) as u32);
    val = (((((((1 as i32)) << (((*(cfg)).attn_blend_stage) as u32))) as u32)) | (val));
    sde_reg_write(c, (0 as u32), val, ((b"LM_OP_MODE\0".as_ptr()) as *const u8));
    val = ((((*(ctx)).cfg).out_width) | (((((*(ctx)).cfg).out_height) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((16 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_SIZE + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((20 as i32)).wrapping_add(stage_off))) as u32), (0 as u32), ((b"LM_BLEND0_FG_COLOR_FILL_XY + stage_off\0".as_ptr()) as *const u8));
    val = (((1 as i32)) as u32);
    if (*(mixer)).right_mixer {
        { let __old = val; let __nv = (__old | ((((({ let __a: u32 = (*(mixer)).out_width; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) & ((((3 as i32)) as u32)))) << (((4 as i32)) as u32)))); val = __nv; __nv };
    }
    if ((((*(cfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((2 as u64)) as u32))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((((*(cfg)).strength) & ((((7 as i32)) as u32)))) << (((8 as i32)) as u32)))); val = __nv; __nv };
    sde_reg_write(c, (((800 as i32)) as u32), val, ((b"LM_NOISE_LAYER\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 578
unsafe extern "C" fn sde_hw_lm_setup_noise_layer_v1(mut ctx: *mut sde_hw_mixer, mut cfg: *mut sde_hw_noise_layer_cfg) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut val: u32 = (0 as u32);
    let mut alpha: u32 = (0 as u32);
    let mut sblk: *const sde_lm_sub_blks = (((*((*(ctx)).cap)).sblk) as *const sde_lm_sub_blks);
    let mut mixer: *mut sde_hw_mixer_cfg = (((&raw mut (*(ctx)).cfg)) as *mut sde_hw_mixer_cfg);
    sde_hw_clear_noise_layer(ctx);
    if (!(!(cfg).is_null())) {
        return (0 as i32);
    }
    if (((((((*(cfg)).noise_blend_stage) == ((0 as u32)))) || ((((((*(cfg)).noise_blend_stage).wrapping_add((((1 as i32)) as u32)))) != ((*(cfg)).attn_blend_stage))))) || ((((*(cfg)).attn_blend_stage) >= ((*(sblk)).maxblendstages)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid noise_blend_stage %d attn_blend_stage %d max stage %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_noise_layer_v1\0".as_ptr()) as *const u8), (595 as i32), (*(cfg)).noise_blend_stage, (*(cfg)).attn_blend_stage, (*(sblk)).maxblendstages) };
        return ((22 as i32)).wrapping_neg();
    }
    stage_off = _stage_offset(ctx, (*(cfg)).noise_blend_stage);
    if ((stage_off) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid stage_off:%d for noise layer blend stage:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_noise_layer_v1\0".as_ptr()) as *const u8), (602 as i32), stage_off, (*(cfg)).noise_blend_stage) };
        return ((22 as i32)).wrapping_neg();
    }
    val = (((2147745792 as u64)) as u32);
    { let __old = val; let __nv = (__old | ((((256 as i32)) as u32))); val = __nv; __nv };
    alpha = (((((255 as i32)) as u32)) | ((((*(cfg)).alpha_noise) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), alpha, ((b"LM_BLEND0_CONST_ALPHA_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((((*(ctx)).cfg).out_width) | (((((*(ctx)).cfg).out_height) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((20 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_SIZE_V1 + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((24 as i32)).wrapping_add(stage_off))) as u32), (0 as u32), ((b"LM_BLEND0_FG_COLOR_FILL_XY_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((sde_reg_read(c, (0 as u32))) as u32);
    val = (((((((1 as i32)) << (((*(cfg)).noise_blend_stage) as u32))) as u32)) | (val));
    sde_reg_write(c, (0 as u32), val, ((b"LM_OP_MODE\0".as_ptr()) as *const u8));
    stage_off = _stage_offset(ctx, (*(cfg)).attn_blend_stage);
    if ((stage_off) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid stage_off:%d for atten layer blend stage:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_noise_layer_v1\0".as_ptr()) as *const u8), (621 as i32), stage_off, (*(cfg)).attn_blend_stage) };
        sde_hw_clear_noise_layer(ctx);
        return ((22 as i32)).wrapping_neg();
    }
    val = (((2147549185 as u64)) as u32);
    { let __old = val; let __nv = (__old | ((((4 as u64)) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((256 as i32)) as u32))); val = __nv; __nv };
    alpha = (*(cfg)).attn_factor;
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), alpha, ((b"LM_BLEND0_CONST_ALPHA_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((sde_reg_read(c, (0 as u32))) as u32);
    val = (((((((1 as i32)) << (((*(cfg)).attn_blend_stage) as u32))) as u32)) | (val));
    sde_reg_write(c, (0 as u32), val, ((b"LM_OP_MODE\0".as_ptr()) as *const u8));
    val = ((((*(ctx)).cfg).out_width) | (((((*(ctx)).cfg).out_height) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((20 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_SIZE_V1 + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((24 as i32)).wrapping_add(stage_off))) as u32), (0 as u32), ((b"LM_BLEND0_FG_COLOR_FILL_XY_V1 + stage_off\0".as_ptr()) as *const u8));
    val = (((1 as i32)) as u32);
    if (*(mixer)).right_mixer {
        { let __old = val; let __nv = (__old | ((((({ let __a: u32 = (*(mixer)).out_width; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) & ((((3 as i32)) as u32)))) << (((4 as i32)) as u32)))); val = __nv; __nv };
    }
    if ((((*(cfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((2 as u64)) as u32))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((((*(cfg)).strength) & ((((7 as i32)) as u32)))) << (((8 as i32)) as u32)))); val = __nv; __nv };
    sde_reg_write(c, (((800 as i32)) as u32), val, ((b"LM_NOISE_LAYER\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 650
unsafe extern "C" fn sde_hw_lm_setup_noise_layer_10_bits(mut ctx: *mut sde_hw_mixer, mut cfg: *mut sde_hw_noise_layer_cfg) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut val: u32 = (0 as u32);
    let mut alpha: u32 = (0 as u32);
    let mut sblk: *const sde_lm_sub_blks = (((*((*(ctx)).cap)).sblk) as *const sde_lm_sub_blks);
    let mut mixer: *mut sde_hw_mixer_cfg = (((&raw mut (*(ctx)).cfg)) as *mut sde_hw_mixer_cfg);
    sde_hw_clear_noise_layer(ctx);
    if (!(!(cfg).is_null())) {
        return (0 as i32);
    }
    if (((((((*(cfg)).noise_blend_stage) == ((0 as u32)))) || ((((((*(cfg)).noise_blend_stage).wrapping_add((((1 as i32)) as u32)))) != ((*(cfg)).attn_blend_stage))))) || ((((*(cfg)).attn_blend_stage) >= ((*(sblk)).maxblendstages)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid noise_blend_stage %d attn_blend_stage %d max stage %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_noise_layer_10_bits\0".as_ptr()) as *const u8), (667 as i32), (*(cfg)).noise_blend_stage, (*(cfg)).attn_blend_stage, (*(sblk)).maxblendstages) };
        return ((22 as i32)).wrapping_neg();
    }
    stage_off = _stage_offset(ctx, (*(cfg)).noise_blend_stage);
    if ((stage_off) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid stage_off:%d for noise layer blend stage:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_noise_layer_10_bits\0".as_ptr()) as *const u8), (674 as i32), stage_off, (*(cfg)).noise_blend_stage) };
        return ((22 as i32)).wrapping_neg();
    }
    val = (((2147745792 as u64)) as u32);
    { let __old = val; let __nv = (__old | ((((256 as i32)) as u32))); val = __nv; __nv };
    alpha = (((((1023 as i32)) as u32)) | ((((*(cfg)).alpha_noise) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), alpha, ((b"LM_BLEND0_CONST_ALPHA_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((((*(ctx)).cfg).out_width) | (((((*(ctx)).cfg).out_height) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((20 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_SIZE_V1 + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((24 as i32)).wrapping_add(stage_off))) as u32), (0 as u32), ((b"LM_BLEND0_FG_COLOR_FILL_XY_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((sde_reg_read(c, (0 as u32))) as u32);
    val = (((((((1 as i32)) << (((*(cfg)).noise_blend_stage) as u32))) as u32)) | (val));
    sde_reg_write(c, (0 as u32), val, ((b"LM_OP_MODE\0".as_ptr()) as *const u8));
    stage_off = _stage_offset(ctx, (*(cfg)).attn_blend_stage);
    if ((stage_off) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid stage_off:%d for atten layer blend stage:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_lm_setup_noise_layer_10_bits\0".as_ptr()) as *const u8), (693 as i32), stage_off, (*(cfg)).attn_blend_stage) };
        sde_hw_clear_noise_layer(ctx);
        return ((22 as i32)).wrapping_neg();
    }
    val = (((2147549185 as u64)) as u32);
    { let __old = val; let __nv = (__old | ((((4 as u64)) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((256 as i32)) as u32))); val = __nv; __nv };
    alpha = (*(cfg)).attn_factor;
    sde_reg_write(c, (((((0 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_OP + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((8 as i32)).wrapping_add(stage_off))) as u32), alpha, ((b"LM_BLEND0_CONST_ALPHA_V1 + stage_off\0".as_ptr()) as *const u8));
    val = ((sde_reg_read(c, (0 as u32))) as u32);
    val = (((((((1 as i32)) << (((*(cfg)).attn_blend_stage) as u32))) as u32)) | (val));
    sde_reg_write(c, (0 as u32), val, ((b"LM_OP_MODE\0".as_ptr()) as *const u8));
    val = ((((*(ctx)).cfg).out_width) | (((((*(ctx)).cfg).out_height) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((((20 as i32)).wrapping_add(stage_off))) as u32), val, ((b"LM_BLEND0_FG_COLOR_FILL_SIZE_V1 + stage_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((24 as i32)).wrapping_add(stage_off))) as u32), (0 as u32), ((b"LM_BLEND0_FG_COLOR_FILL_XY_V1 + stage_off\0".as_ptr()) as *const u8));
    val = (((1 as i32)) as u32);
    if (*(mixer)).right_mixer {
        { let __old = val; let __nv = (__old | ((((({ let __a: u32 = (*(mixer)).out_width; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) & ((((3 as i32)) as u32)))) << (((4 as i32)) as u32)))); val = __nv; __nv };
    }
    if ((((*(cfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((2 as u64)) as u32))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((((*(cfg)).strength) & ((((7 as i32)) as u32)))) << (((8 as i32)) as u32)))); val = __nv; __nv };
    sde_reg_write(c, (((800 as i32)) as u32), val, ((b"LM_NOISE_LAYER\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 722
unsafe extern "C" fn _set_staged_sspp(mut stage: u32, mut stage_cfg: *mut sde_hw_stage_cfg, mut pipes_per_stage: i32, mut value: *mut u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut pipe_type: u32 = (0 as u32);
    let mut pipe_id: u32 = (0 as u32);
    let mut rec_id: u32 = (0 as u32);
    let mut layout: u32 = (0 as u32);
    let mut src_sel: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    (*(value)) = (((49344 as i32)) as u32);
    if (((!(!(stage_cfg).is_null()))) || ((!((pipes_per_stage) != 0)))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pipes_per_stage))) { break '__kf_loop_1; }
            let mut pipe: u32 = (*((((((((&raw mut (*(stage_cfg)).stage)) as *mut [u32; 2])).wrapping_offset((stage) as isize))) as *mut u32)).wrapping_offset((i) as isize));
            let mut rect_index: u32 = (*((((((((&raw mut (*(stage_cfg)).multirect_index)) as *mut [u32; 2])).wrapping_offset((stage) as isize))) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (src_sel))) as *mut u32)).wrapping_offset((i) as isize)) = (((49344 as i32)) as u32);
            if (((((!((pipe) != 0))) || (((pipe) >= ((((15 as i32)) as u32)))))) || (((rect_index) >= ((((3 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            if ((((pipe) >= ((((9 as i32)) as u32)))) && (((pipe) <= ((((14 as i32)) as u32))))) {
                pipe_type = (0 as u32);
                pipe_id = ((pipe).wrapping_sub((((9 as i32)) as u32)));
            } else {
                if ((((pipe) >= ((((1 as i32)) as u32)))) && (((pipe) <= ((((8 as i32)) as u32))))) {
                    pipe_type = (((1 as i32)) as u32);
                    pipe_id = ((pipe).wrapping_sub((((1 as i32)) as u32)));
                } else {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rec-%d pipe:%d\n\0".as_ptr()) as *const u8), ((b"_set_staged_sspp\0".as_ptr()) as *const u8), (751 as i32), i, pipe) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            if ((((rect_index) == ((0 as u32)))) || (((rect_index) == ((((1 as i32)) as u32))))) {
                rec_id = (0 as u32);
            } else {
                if ((rect_index) == ((((2 as i32)) as u32))) {
                    rec_id = (((1 as i32)) as u32);
                } else {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rec-%d rect_index:%d\n\0".as_ptr()) as *const u8), ((b"_set_staged_sspp\0".as_ptr()) as *const u8), (761 as i32), i, rect_index) };
                    rec_id = (0 as u32);
                }
            }
            (*((((&raw mut (src_sel))) as *mut u32)).wrapping_offset((i) as isize)) = ((((((((pipe_type) & ((((3 as i32)) as u32)))) << (((6 as i32)) as u32))) | (((((rec_id) & ((((3 as i32)) as u32)))) << (((4 as i32)) as u32))))) | (((pipe_id) & ((((15 as i32)) as u32)))));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pipes_per_stage))) { break '__kf_loop_2; }
            if (((*((((&raw mut (src_sel))) as *mut u32)).wrapping_offset((i) as isize))) == ((((49344 as i32)) as u32))) {
                continue '__kf_loop_2;
            }
            layout = (*((((((((&raw mut (*(stage_cfg)).layout)) as *mut [u32; 2])).wrapping_offset((stage) as isize))) as *mut u32)).wrapping_offset((i) as isize));
            (*(value)) = (((*(value))) & ((((!((((255 as i32)) << ((((layout).wrapping_mul((((8 as i32)) as u32)))) as u32))))) as u32)));
            { let __lp = (value) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*((((&raw mut (src_sel))) as *mut u32)).wrapping_offset((i) as isize))) << ((((layout).wrapping_mul((((8 as i32)) as u32)))) as u32)))); *__lp = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 782
unsafe extern "C" fn sde_hw_lm_setup_blendstage(mut ctx: *mut sde_hw_mixer, mut lm: u32, mut stage_cfg: *mut sde_hw_stage_cfg, mut disable_border: bool) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut stages: i32 = 0 as i32;
    let mut stage_off: i32 = 0 as i32;
    let mut pipes_per_stage: i32 = 0 as i32;
    let mut value: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((lm) < ((((1 as i32)) as u32)))) || (((lm) >= ((((13 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    stages = (((*((*((*(ctx)).cap)).sblk)).maxblendstages) as i32);
    if ((stages) <= ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(ctx)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(ctx)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(ctx)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        pipes_per_stage = (2 as i32);
    } else {
        pipes_per_stage = (1 as i32);
    }
    if (!(!(stage_cfg).is_null())) {
        sde_reg_write(c, (((20 as i32)) as u32), (((49344 as i32)) as u32), ((b"LM_BG_SRC_SEL_V1\0".as_ptr()) as *const u8));
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (stages))) { break '__kf_loop_1; }
            stage_off = _stage_offset(ctx, ((i) as u32));
            if ((stage_off) < ((0 as i32))) {
                return stage_off;
            }
            ret = _set_staged_sspp(((i) as u32), stage_cfg, pipes_per_stage, (((&raw mut (value))) as *mut u32));
            if (ret) != 0 {
                return ret;
            }
            sde_reg_write(c, (((((4 as i32)).wrapping_add(stage_off))) as u32), value, ((b"LM_BLEND0_FG_SRC_SEL_V1 + stage_off\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 828
unsafe extern "C" fn _get_staged_sspp(mut value: u32, mut pipes_per_stage: i32, mut info: *mut sde_sspp_index_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut pipe_type: u32 = (0 as u32);
    let mut rec_id: u32 = (0 as u32);
    let mut pipe_count: u32 = (0 as u32);
    let mut pipe_id: u64 = (0 as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pipes_per_stage))) { break '__kf_loop_1; }
            pipe_type = ((((value) >> ((((((i).wrapping_mul((8 as i32)))).wrapping_add((6 as i32)))) as u32))) & ((((3 as i32)) as u32)));
            rec_id = ((((value) >> ((((((i).wrapping_mul((8 as i32)))).wrapping_add((4 as i32)))) as u32))) & ((((3 as i32)) as u32)));
            pipe_id = ((((((value) >> ((((i).wrapping_mul((8 as i32)))) as u32))) & ((((15 as i32)) as u32)))) as u64);
            if ((rec_id) < ((((2 as i32)) as u32))) {
                if ((pipe_type) == ((0 as u32))) {
                    set_bit(((((pipe_id).wrapping_add((((9 as i32)) as u64)))) as i64), (((if (rec_id) != 0 { (((&raw mut (*(info)).virt_pipes)) as *mut u64) } else { (((&raw mut (*(info)).pipes)) as *mut u64) })) as *mut u64));
                    { let __old = pipe_count; let __nv = (__old).wrapping_add(1); pipe_count = __nv; __old };
                } else {
                    if ((pipe_type) == ((((1 as i32)) as u32))) {
                        set_bit(((((pipe_id).wrapping_add((((1 as i32)) as u64)))) as i64), (((if (rec_id) != 0 { (((&raw mut (*(info)).virt_pipes)) as *mut u64) } else { (((&raw mut (*(info)).pipes)) as *mut u64) })) as *mut u64));
                        { let __old = pipe_count; let __nv = (__old).wrapping_add(1); pipe_count = __nv; __old };
                    } else {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid rec-%d pipe_type %d, value:0x%x\n\0".as_ptr()) as *const u8), i, pipe_type, value);
                            } else {
                                (0 as i32);
                            }
                        }
                        return (0 as i32);
                    }
                }
            }
        }
    }
    return ((pipe_count) as i32);
}

// source line 859
unsafe extern "C" fn sde_hw_lm_get_staged_sspp(mut ctx: *mut sde_hw_mixer, mut lm: u32, mut info: *mut sde_sspp_index_info) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut stage_off: i32 = 0 as i32;
    let mut pipes_per_stage: i32 = 0 as i32;
    let mut value: u32 = 0 as u32;
    let mut pipe_count: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut stages: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (((!(!(ctx).is_null()))) || ((!(!(info).is_null())))) {
        return (0 as i32);
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    stages = (((*((*((*(ctx)).cap)).sblk)).maxblendstages) as i32);
    if ((stages) <= ((0 as i32))) {
        return (0 as i32);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(ctx)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(ctx)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(ctx)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        pipes_per_stage = (2 as i32);
    } else {
        pipes_per_stage = (1 as i32);
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (stages))) { break '__kf_loop_1; }
            stage_off = _stage_offset(ctx, ((i) as u32));
            if ((stage_off) < ((0 as i32))) {
                return (0 as i32);
            }
            value = ((sde_reg_read(c, (((((4 as i32)).wrapping_add(stage_off))) as u32))) as u32);
            ret = _get_staged_sspp(value, pipes_per_stage, info);
            if ((ret) > ((0 as i32))) {
                { let __old = pipe_count; let __nv = (__old).wrapping_add(1); pipe_count = __nv; __old };
            }
        }
    }
    return ((pipe_count) as i32);
}

// source line 894
unsafe extern "C" fn sde_hw_lm_clear_all_blendstages(mut ctx: *mut sde_hw_mixer) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut i: i32 = 0 as i32;
    let mut stages: i32 = 0 as i32;
    let mut stage_off: i32 = 0 as i32;
    if (!(!(ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    stages = (((*((*((*(ctx)).cap)).sblk)).maxblendstages) as i32);
    if ((stages) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_reg_write(c, (((20 as i32)) as u32), (((49344 as i32)) as u32), ((b"LM_BG_SRC_SEL_V1\0".as_ptr()) as *const u8));
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (stages))) { break '__kf_loop_1; }
            stage_off = _stage_offset(ctx, ((i) as u32));
            if ((stage_off) < ((0 as i32))) {
                return stage_off;
            }
            sde_reg_write(c, (((((4 as i32)).wrapping_add(stage_off))) as u32), (((49344 as i32)) as u32), ((b"LM_BLEND0_FG_SRC_SEL_V1 + stage_off\0".as_ptr()) as *const u8));
        }
    }
    return (0 as i32);
}

// source line 921
unsafe extern "C" fn _setup_mixer_ops(mut m: *mut sde_mdss_cfg, mut ops: *mut sde_hw_lm_ops, mut features: u64) {
    (*(ops)).setup_mixer_out = Some(sde_hw_lm_setup_out);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (*(ops)).setup_blend_config = Some(sde_hw_lm_setup_blend_config_combined_alpha_10_bits);
        } else {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(m)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((48 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((48 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                (*(ops)).setup_blend_config = Some(sde_hw_lm_setup_blend_config_combined_alpha_v1);
            } else {
                (*(ops)).setup_blend_config = Some(sde_hw_lm_setup_blend_config_combined_alpha);
            }
        }
    } else {
        (*(ops)).setup_blend_config = Some(sde_hw_lm_setup_blend_config);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).setup_blendstage = Some(sde_hw_lm_setup_blendstage);
        (*(ops)).get_staged_sspp = Some(sde_hw_lm_get_staged_sspp);
        (*(ops)).clear_all_blendstages = Some(sde_hw_lm_clear_all_blendstages);
        (*(ops)).setup_alpha_out = Some(sde_hw_lm_setup_color3_v1);
    } else {
        (*(ops)).setup_alpha_out = Some(sde_hw_lm_setup_color3);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).setup_border_color = Some(sde_hw_lm_setup_border_color_10_bits);
    } else {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(m)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((48 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((48 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (*(ops)).setup_border_color = Some(sde_hw_lm_setup_border_color_v1);
        } else {
            (*(ops)).setup_border_color = Some(sde_hw_lm_setup_border_color);
        }
    }
    (*(ops)).setup_gc = Some(sde_hw_lm_gc);
    (*(ops)).setup_misr = Some(sde_hw_lm_setup_misr);
    (*(ops)).collect_misr = Some(sde_hw_lm_collect_misr);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (*(ops)).setup_dim_layer = Some(sde_hw_lm_setup_dim_layer_10_bits);
        } else {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(m)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((48 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((48 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                (*(ops)).setup_dim_layer = Some(sde_hw_lm_setup_dim_layer_v1);
            } else {
                (*(ops)).setup_dim_layer = Some(sde_hw_lm_setup_dim_layer);
            }
        }
        (*(ops)).clear_dim_layer = Some(sde_hw_lm_clear_dim_layer);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (*(ops)).setup_noise_layer = Some(sde_hw_lm_setup_noise_layer_10_bits);
        } else {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(m)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((48 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((48 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                (*(ops)).setup_noise_layer = Some(sde_hw_lm_setup_noise_layer_v1);
            } else {
                (*(ops)).setup_noise_layer = Some(sde_hw_lm_setup_noise_layer);
            }
        }
    }
}

// source line 980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_lm_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut cfg: *mut sde_lm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_lm_cfg);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_done: {
        c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((184u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((184u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_mixer);
        if (!(!(c).is_null())) {
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
        }
        cfg = _lm_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
        if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
            kfree(((c) as *const core::ffi::c_void));
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
        }
        (*(c)).idx = idx;
        (*(c)).cap = ((cfg) as *const sde_lm_cfg);
        if (*(cfg)).dummy_mixer {
            break '__lbl_done;
        }
        _setup_mixer_ops(m, (((&raw mut (*(c)).ops)) as *mut sde_hw_lm_ops), (*((*(c)).cap)).features);
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    } // label: done
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map)
}

// source line 1014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_lm_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_mixer(hw)) as *const core::ffi::c_void));
    }
}

