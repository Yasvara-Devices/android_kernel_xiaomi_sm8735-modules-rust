// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_color_processing_v1_7
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_color_processing_v1_7.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 141
unsafe extern "C" fn __setup_pa_hue(mut hw: *mut sde_hw_blk_reg_map, mut blk: *const sde_pp_blk, mut hue: u32, mut loc: i32) {
    let mut base: u32 = (*(blk)).base;
    let mut offset: u32 = (((if ((loc) == ((1 as i32))) { (28 as i32) } else { (272 as i32) })) as u32);
    let mut op_hue_en: u32 = (((if ((loc) == ((1 as i32))) { (33554432 as u64) } else { (33554432 as u64) })) as u32);
    let mut op_pa_en: u32 = (((if ((loc) == ((1 as i32))) { (1048576 as u64) } else { (16 as u64) })) as u32);
    let mut disable_req: u32 = 0 as u32;
    let mut opmode: u32 = ((sde_reg_read(hw, base)) as u32);
    sde_reg_write(hw, ((base).wrapping_add(offset)), ((hue) & ((((4095 as i32)) as u32))), ((b"base + offset\0".as_ptr()) as *const u8));
    if (!((hue) != 0)) {
        { let __old = opmode; let __nv = (__old & ((!(op_hue_en)))); opmode = __nv; __nv };
        disable_req = (((if ((loc) == ((1 as i32))) { (((!((((((opmode) as u64)) & ((4261478624 as u64)))) != 0))) as i32) } else { (((!((((((opmode) as u64)) & ((503316704 as u64)))) != 0))) as i32) })) as u32);
        if (disable_req) != 0 {
            { let __old = opmode; let __nv = (__old & ((!(op_pa_en)))); opmode = __nv; __nv };
        }
    } else {
        { let __old = opmode; let __nv = (__old | (((op_hue_en) | (op_pa_en)))); opmode = __nv; __nv };
    }
    sde_reg_write(hw, base, opmode, ((b"base\0".as_ptr()) as *const u8));
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_pipe_pa_hue_v1_7(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut hue: u32 = (*(((cfg) as *mut u32)));
    __setup_pa_hue((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((&raw mut (*((*((*(ctx)).cap)).sblk)).hsic_blk)) as *mut sde_pp_blk)) as *const sde_pp_blk), hue, (0 as i32));
}

// source line 175
unsafe extern "C" fn __setup_pa_sat(mut hw: *mut sde_hw_blk_reg_map, mut blk: *const sde_pp_blk, mut sat: u32, mut loc: i32) {
    let mut base: u32 = (*(blk)).base;
    let mut offset: u32 = (((if ((loc) == ((1 as i32))) { (32 as i32) } else { (276 as i32) })) as u32);
    let mut op_sat_en: u32 = (((if ((loc) == ((1 as i32))) { (67108864 as u64) } else { (67108864 as u64) })) as u32);
    let mut op_pa_en: u32 = (((if ((loc) == ((1 as i32))) { (1048576 as u64) } else { (16 as u64) })) as u32);
    let mut disable_req: u32 = 0 as u32;
    let mut opmode: u32 = ((sde_reg_read(hw, base)) as u32);
    sde_reg_write(hw, ((base).wrapping_add(offset)), ((sat) & ((((65535 as i32)) as u32))), ((b"base + offset\0".as_ptr()) as *const u8));
    if (!((sat) != 0)) {
        { let __old = opmode; let __nv = (__old & ((!(op_sat_en)))); opmode = __nv; __nv };
        disable_req = (((if ((loc) == ((1 as i32))) { (((!((((((opmode) as u64)) & ((4261478624 as u64)))) != 0))) as i32) } else { (((!((((((opmode) as u64)) & ((503316704 as u64)))) != 0))) as i32) })) as u32);
        if (disable_req) != 0 {
            { let __old = opmode; let __nv = (__old & ((!(op_pa_en)))); opmode = __nv; __nv };
        }
    } else {
        { let __old = opmode; let __nv = (__old | (((op_sat_en) | (op_pa_en)))); opmode = __nv; __nv };
    }
    sde_reg_write(hw, base, opmode, ((b"base\0".as_ptr()) as *const u8));
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_pipe_pa_sat_v1_7(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut sat: u32 = (*(((cfg) as *mut u32)));
    __setup_pa_sat((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((&raw mut (*((*((*(ctx)).cap)).sblk)).hsic_blk)) as *mut sde_pp_blk)) as *const sde_pp_blk), sat, (0 as i32));
}

// source line 209
unsafe extern "C" fn __setup_pa_val(mut hw: *mut sde_hw_blk_reg_map, mut blk: *const sde_pp_blk, mut value: u32, mut loc: i32) {
    let mut base: u32 = (*(blk)).base;
    let mut offset: u32 = (((if ((loc) == ((1 as i32))) { (36 as i32) } else { (280 as i32) })) as u32);
    let mut op_val_en: u32 = (((if ((loc) == ((1 as i32))) { (134217728 as u64) } else { (134217728 as u64) })) as u32);
    let mut op_pa_en: u32 = (((if ((loc) == ((1 as i32))) { (1048576 as u64) } else { (16 as u64) })) as u32);
    let mut disable_req: u32 = 0 as u32;
    let mut opmode: u32 = ((sde_reg_read(hw, base)) as u32);
    sde_reg_write(hw, ((base).wrapping_add(offset)), ((value) & ((((255 as i32)) as u32))), ((b"base + offset\0".as_ptr()) as *const u8));
    if (!((value) != 0)) {
        { let __old = opmode; let __nv = (__old & ((!(op_val_en)))); opmode = __nv; __nv };
        disable_req = (((if ((loc) == ((1 as i32))) { (((!((((((opmode) as u64)) & ((4261478624 as u64)))) != 0))) as i32) } else { (((!((((((opmode) as u64)) & ((503316704 as u64)))) != 0))) as i32) })) as u32);
        if (disable_req) != 0 {
            { let __old = opmode; let __nv = (__old & ((!(op_pa_en)))); opmode = __nv; __nv };
        }
    } else {
        { let __old = opmode; let __nv = (__old | (((op_val_en) | (op_pa_en)))); opmode = __nv; __nv };
    }
    sde_reg_write(hw, base, opmode, ((b"base\0".as_ptr()) as *const u8));
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_pipe_pa_val_v1_7(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut value: u32 = (*(((cfg) as *mut u32)));
    __setup_pa_val((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((&raw mut (*((*((*(ctx)).cap)).sblk)).hsic_blk)) as *mut sde_pp_blk)) as *const sde_pp_blk), value, (0 as i32));
}

// source line 243
unsafe extern "C" fn __setup_pa_cont(mut hw: *mut sde_hw_blk_reg_map, mut blk: *const sde_pp_blk, mut contrast: u32, mut loc: i32) {
    let mut base: u32 = (*(blk)).base;
    let mut offset: u32 = (((if ((loc) == ((1 as i32))) { (40 as i32) } else { (284 as i32) })) as u32);
    let mut op_cont_en: u32 = (((if ((loc) == ((1 as i32))) { (268435456 as u64) } else { (268435456 as u64) })) as u32);
    let mut op_pa_en: u32 = (((if ((loc) == ((1 as i32))) { (1048576 as u64) } else { (16 as u64) })) as u32);
    let mut disable_req: u32 = 0 as u32;
    let mut opmode: u32 = ((sde_reg_read(hw, base)) as u32);
    sde_reg_write(hw, ((base).wrapping_add(offset)), ((contrast) & ((((255 as i32)) as u32))), ((b"base + offset\0".as_ptr()) as *const u8));
    if (!((contrast) != 0)) {
        { let __old = opmode; let __nv = (__old & ((!(op_cont_en)))); opmode = __nv; __nv };
        disable_req = (((if ((loc) == ((1 as i32))) { (((!((((((opmode) as u64)) & ((4261478624 as u64)))) != 0))) as i32) } else { (((!((((((opmode) as u64)) & ((503316704 as u64)))) != 0))) as i32) })) as u32);
        if (disable_req) != 0 {
            { let __old = opmode; let __nv = (__old & ((!(op_pa_en)))); opmode = __nv; __nv };
        }
    } else {
        { let __old = opmode; let __nv = (__old | (((op_cont_en) | (op_pa_en)))); opmode = __nv; __nv };
    }
    sde_reg_write(hw, base, opmode, ((b"base\0".as_ptr()) as *const u8));
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_pipe_pa_cont_v1_7(mut ctx: *mut sde_hw_pipe, mut cfg: *mut core::ffi::c_void) {
    let mut contrast: u32 = (*(((cfg) as *mut u32)));
    __setup_pa_cont((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((&raw mut (*((*((*(ctx)).cap)).sblk)).hsic_blk)) as *mut sde_pp_blk)) as *const sde_pp_blk), contrast, (0 as i32));
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_pa_hsic_v17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut hsic_cfg: *mut drm_msm_pa_hsic = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pa_hsic);
    let mut hue: u32 = (0 as u32);
    let mut sat: u32 = (0 as u32);
    let mut val: u32 = (0 as u32);
    let mut cont: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    if ((!((*(hw_cfg)).payload).is_null()) && ((((((*(hw_cfg)).len) as u64)) != ((24u64))))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (24u64));
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable pa hsic feature\n\0".as_ptr()) as *const u8));
    } else {
        hsic_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_pa_hsic);
        if ((((*(hsic_cfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
            hue = (*(hsic_cfg)).hue;
        }
        if ((((*(hsic_cfg)).flags) & ((((2 as i32)) as u64)))) != 0 {
            sat = (*(hsic_cfg)).saturation;
        }
        if ((((*(hsic_cfg)).flags) & ((((4 as i32)) as u64)))) != 0 {
            val = (*(hsic_cfg)).value;
        }
        if ((((*(hsic_cfg)).flags) & ((((8 as i32)) as u64)))) != 0 {
            cont = (*(hsic_cfg)).contrast;
        }
    }
    __setup_pa_hue((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((&raw mut (*((*((*(ctx)).cap)).sblk)).hsic)) as *mut sde_pp_blk)) as *const sde_pp_blk), hue, (1 as i32));
    __setup_pa_sat((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((&raw mut (*((*((*(ctx)).cap)).sblk)).hsic)) as *mut sde_pp_blk)) as *const sde_pp_blk), sat, (1 as i32));
    __setup_pa_val((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((&raw mut (*((*((*(ctx)).cap)).sblk)).hsic)) as *mut sde_pp_blk)) as *const sde_pp_blk), val, (1 as i32));
    __setup_pa_cont((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((((&raw mut (*((*((*(ctx)).cap)).sblk)).hsic)) as *mut sde_pp_blk)) as *const sde_pp_blk), cont, (1 as i32));
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_sixzone_v17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut sixzone: *mut drm_msm_sixzone = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_sixzone);
    let mut opcode: u32 = (0 as u32);
    let mut local_opcode: u32 = (0 as u32);
    let mut reg: u32 = (0 as u32);
    let mut hold: u32 = (0 as u32);
    let mut local_hold: u32 = (0 as u32);
    let mut addr: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable sixzone feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((3758096384 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((4648u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (4648u64));
        return;
    }
    sixzone = (((*(hw_cfg)).payload) as *mut drm_msm_sixzone);
    reg = (((67108864 as u64)) as u32);
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).sixzone).base, reg, ((b"ctx->cap->sblk->sixzone.base\0".as_ptr()) as *const u8));
    addr = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((4 as i32)) as u32)));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((384 as i32)))) { break '__kf_loop_1; }
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, ((*((((&raw mut (*(sixzone)).curve)) as *mut drm_msm_sixzone_curve)).wrapping_offset((i) as isize))).p1, ((b"addr\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((addr).wrapping_sub((((4 as i32)) as u32))), ((*((((&raw mut (*(sixzone)).curve)) as *mut drm_msm_sixzone_curve)).wrapping_offset((i) as isize))).p0, ((b"(addr - 4)\0".as_ptr()) as *const u8));
        }
    }
    addr = ((((*((*((*(ctx)).cap)).sblk)).sixzone).base).wrapping_add((((8 as i32)) as u32)));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, (*(sixzone)).threshold, ((b"addr\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((addr).wrapping_add((((4 as i32)) as u32))), (*(sixzone)).adjust_p0, ((b"(addr + 4)\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((addr).wrapping_add((((8 as i32)) as u32))), (*(sixzone)).adjust_p1, ((b"(addr + 8)\0".as_ptr()) as *const u8));
    hold = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((64 as i32)) as u32))))) as u32);
    local_hold = (((((((((*(sixzone)).sat_hold) as u64)) & ((3 as u64)))) << (((12 as i32)) as u32))) as u32);
    { let __old = local_hold; let __nv = (__old | ((((((((((*(sixzone)).val_hold) as u64)) & ((3 as u64)))) << (((14 as i32)) as u32))) as u32))); local_hold = __nv; __nv };
    { let __old = hold; let __nv = (__old & ((((!((61440 as u64)))) as u32))); hold = __nv; __nv };
    { let __old = hold; let __nv = (__old | (local_hold)); hold = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((64 as i32)) as u32))), hold, ((b"(ctx->cap->sblk->hsic.base + DSPP_PA_PWL_HOLD_OFF)\0".as_ptr()) as *const u8));
    if ((((*(sixzone)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((536870912 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if ((((*(sixzone)).flags) & ((((2 as i32)) as u64)))) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((1073741824 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if ((((*(sixzone)).flags) & ((((4 as i32)) as u64)))) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((2147483648 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    if (local_opcode) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((1048576 as u64)) as u32))); local_opcode = __nv; __nv };
    }
    { let __old = opcode; let __nv = (__old & ((((!((3758096384 as u64)))) as u32))); opcode = __nv; __nv };
    { let __old = opcode; let __nv = (__old | (local_opcode)); opcode = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_pipe_pa_memcol_v1_7(mut ctx: *mut sde_hw_pipe, mut r#type: u32, mut cfg: *mut core::ffi::c_void) {
    let mut mc: *mut drm_msm_memcol = ((cfg) as *mut drm_msm_memcol);
    let mut base: u32 = ((*((*((*(ctx)).cap)).sblk)).memcolor_blk).base;
    let mut off: u32 = 0 as u32;
    let mut op: u32 = 0 as u32;
    let mut mc_en: u32 = 0 as u32;
    let mut hold: u32 = (0 as u32);
    let mut mc_i: u32 = (0 as u32);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            mc_en = (((32 as u64)) as u32);
            mc_i = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            mc_en = (((128 as u64)) as u32);
            mc_i = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            mc_en = (((64 as u64)) as u32);
            mc_i = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"Invalid memory color type %d\n\0".as_ptr()) as *const u8), r#type);
            return;
        },
    }
    op = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), base)) as u32);
    if (!(!(mc).is_null())) {
        { let __old = op; let __nv = (__old & ((!(mc_en)))); op = __nv; __nv };
        if (!((((((op) as u64)) & ((503316704 as u64)))) != 0)) {
            { let __old = op; let __nv = (__old & ((((!((16 as u64)))) as u32))); op = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), base, op, ((b"base\0".as_ptr()) as *const u8));
        return;
    }
    off = ((base).wrapping_add(((mc_i).wrapping_mul((((20 as i32)) as u32)))));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((off).wrapping_add((((136 as i32)) as u32))), (((*(mc)).color_adjust_p0) & ((4294903807 as u32))), ((b"(off + MEMCOL_PWL0_OFF)\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((off).wrapping_add((((140 as i32)) as u32))), (((*(mc)).color_adjust_p1) & ((4294967295 as u32))), ((b"(off + MEMCOL_PWL1_OFF)\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((off).wrapping_add((((144 as i32)) as u32))), (((*(mc)).hue_region) & ((((134154239 as i32)) as u32))), ((b"(off + MEMCOL_HUE_REGION_OFF)\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((off).wrapping_add((((148 as i32)) as u32))), (((*(mc)).sat_region) & ((((16777215 as i32)) as u32))), ((b"(off + MEMCOL_SAT_REGION_OFF)\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((off).wrapping_add((((152 as i32)) as u32))), (((*(mc)).val_region) & ((((16777215 as i32)) as u32))), ((b"(off + MEMCOL_VAL_REGION_OFF)\0".as_ptr()) as *const u8));
    off = ((base).wrapping_add(((mc_i).wrapping_mul((((8 as i32)) as u32)))));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((off).wrapping_add((((536 as i32)) as u32))), (((*(mc)).color_adjust_p2) & ((4294967295 as u32))), ((b"(off + MEMCOL_PWL2_OFF)\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((off).wrapping_add((((540 as i32)) as u32))), (*(mc)).blend_gain, ((b"(off + MEMCOL_BLEND_GAIN_OFF)\0".as_ptr()) as *const u8));
    hold = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((off).wrapping_add((((532 as i32)) as u32))))) as u32);
    { let __old = hold; let __nv = (__old & ((((!((((15 as i32)) << ((((mc_i).wrapping_mul((((4 as i32)) as u32)))) as u32))))) as u32))); hold = __nv; __nv };
    { let __old = hold; let __nv = (__old | ((((((*(mc)).sat_hold) & ((((3 as i32)) as u32)))) << ((((mc_i).wrapping_mul((((4 as i32)) as u32)))) as u32)))); hold = __nv; __nv };
    { let __old = hold; let __nv = (__old | ((((((*(mc)).val_hold) & ((((3 as i32)) as u32)))) << ((((((mc_i).wrapping_mul((((4 as i32)) as u32)))).wrapping_add((((2 as i32)) as u32)))) as u32)))); hold = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((off).wrapping_add((((532 as i32)) as u32))), hold, ((b"(off + MEMCOL_PWL_HOLD_OFF)\0".as_ptr()) as *const u8));
    { let __old = op; let __nv = (__old | ((((((16 as u64)) | (((mc_en) as u64)))) as u32))); op = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), base, op, ((b"base\0".as_ptr()) as *const u8));
}

// source line 455
unsafe extern "C" fn __setup_dspp_memcol(mut ctx: *mut sde_hw_dspp, mut r#type: u32, mut memcolor: *mut drm_msm_memcol) {
    let mut addr: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut idx: u32 = (0 as u32);
    let mut hold: u32 = (0 as u32);
    let mut local_hold: u32 = (0 as u32);
    let mut hold_shift: u32 = (0 as u32);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            idx = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            idx = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            idx = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"Invalid memory color type %d\n\0".as_ptr()) as *const u8), r#type);
            return;
        },
    }
    offset = (((0 as u32)).wrapping_add(((idx).wrapping_mul((((20 as i32)) as u32)))));
    addr = ((((*((*((*(ctx)).cap)).sblk)).memcolor).base).wrapping_add(offset));
    hold_shift = ((idx).wrapping_mul((((4 as i32)) as u32)));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, (*(memcolor)).color_adjust_p0, ((b"addr\0".as_ptr()) as *const u8));
    { let __old = addr; let __nv = __old.wrapping_add((((4 as i32)) as u32)); addr = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, (*(memcolor)).color_adjust_p1, ((b"addr\0".as_ptr()) as *const u8));
    { let __old = addr; let __nv = __old.wrapping_add((((4 as i32)) as u32)); addr = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, (*(memcolor)).hue_region, ((b"addr\0".as_ptr()) as *const u8));
    { let __old = addr; let __nv = __old.wrapping_add((((4 as i32)) as u32)); addr = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, (*(memcolor)).sat_region, ((b"addr\0".as_ptr()) as *const u8));
    { let __old = addr; let __nv = __old.wrapping_add((((4 as i32)) as u32)); addr = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, (*(memcolor)).val_region, ((b"addr\0".as_ptr()) as *const u8));
    offset = (((((60 as i32)) as u32)).wrapping_add(((idx).wrapping_mul((((8 as i32)) as u32)))));
    addr = ((((*((*((*(ctx)).cap)).sblk)).memcolor).base).wrapping_add(offset));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, (*(memcolor)).color_adjust_p2, ((b"addr\0".as_ptr()) as *const u8));
    { let __old = addr; let __nv = __old.wrapping_add((((4 as i32)) as u32)); addr = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, (*(memcolor)).blend_gain, ((b"addr\0".as_ptr()) as *const u8));
    addr = ((((*((*((*(ctx)).cap)).sblk)).hsic).base).wrapping_add((((64 as i32)) as u32)));
    hold = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr)) as u32);
    local_hold = (((((((((*(memcolor)).sat_hold) as u64)) & ((3 as u64)))) << ((hold_shift) as u32))) as u32);
    { let __old = local_hold; let __nv = (__old | ((((((((((*(memcolor)).val_hold) as u64)) & ((3 as u64)))) << ((((hold_shift).wrapping_add((((2 as i32)) as u32)))) as u32))) as u32))); local_hold = __nv; __nv };
    { let __old = hold; let __nv = (__old & ((((!((((15 as u64)) << ((hold_shift) as u32))))) as u32))); hold = __nv; __nv };
    { let __old = hold; let __nv = (__old | (local_hold)); hold = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), addr, hold, ((b"addr\0".as_ptr()) as *const u8));
}

// source line 508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_memcol_skin_v17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut memcolor: *mut drm_msm_memcol = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_memcol);
    let mut opcode: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable memcolor skin feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((32 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((48u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (48u64));
        return;
    }
    memcolor = (((*(hw_cfg)).payload) as *mut drm_msm_memcol);
    __setup_dspp_memcol(ctx, (0 as u32), memcolor);
    { let __old = opcode; let __nv = (__old | ((((1048608 as u64)) as u32))); opcode = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
}

// source line 544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_memcol_sky_v17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut memcolor: *mut drm_msm_memcol = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_memcol);
    let mut opcode: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable memcolor sky feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((128 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((48u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (48u64));
        return;
    }
    memcolor = (((*(hw_cfg)).payload) as *mut drm_msm_memcol);
    __setup_dspp_memcol(ctx, (((1 as i32)) as u32), memcolor);
    { let __old = opcode; let __nv = (__old | ((((1048704 as u64)) as u32))); opcode = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
}

// source line 580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_memcol_foliage_v17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut memcolor: *mut drm_msm_memcol = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_memcol);
    let mut opcode: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable memcolor foliage feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((64 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((48u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (48u64));
        return;
    }
    memcolor = (((*(hw_cfg)).payload) as *mut drm_msm_memcol);
    __setup_dspp_memcol(ctx, (((2 as i32)) as u32), memcolor);
    { let __old = opcode; let __nv = (__old | ((((1048640 as u64)) as u32))); opcode = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
}

// source line 616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_memcol_prot_v17(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut memcolor: *mut drm_msm_memcol = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_memcol);
    let mut opcode: u32 = (0 as u32);
    let mut local_opcode: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    opcode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable memcolor prot feature\n\0".as_ptr()) as *const u8));
        { let __old = opcode; let __nv = (__old & ((((!((29753352 as u64)))) as u32))); opcode = __nv; __nv };
        if (!((((((opcode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = opcode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); opcode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((48u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (48u64));
        return;
    }
    memcolor = (((*(hw_cfg)).payload) as *mut drm_msm_memcol);
    if ((*(memcolor)).prot_flags) != 0 {
        if ((((*(memcolor)).prot_flags) & ((((1 as i32)) as u64)))) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((4194304 as u64)) as u32))); local_opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((2 as i32)) as u64)))) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((8388608 as u64)) as u32))); local_opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((4 as i32)) as u64)))) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((16777216 as u64)) as u32))); local_opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((8 as i32)) as u64)))) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((262144 as u64)) as u32))); local_opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((16 as i32)) as u64)))) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((131072 as u64)) as u32))); local_opcode = __nv; __nv };
        }
        if ((((*(memcolor)).prot_flags) & ((((32 as i32)) as u64)))) != 0 {
            { let __old = local_opcode; let __nv = (__old | ((((8 as u64)) as u32))); local_opcode = __nv; __nv };
        }
    }
    if (local_opcode) != 0 {
        { let __old = local_opcode; let __nv = (__old | ((((1048576 as u64)) as u32))); local_opcode = __nv; __nv };
        { let __old = opcode; let __nv = (__old & ((((!((29753352 as u64)))) as u32))); opcode = __nv; __nv };
        { let __old = opcode; let __nv = (__old | (local_opcode)); opcode = __nv; __nv };
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).hsic).base, opcode, ((b"ctx->cap->sblk->hsic.base\0".as_ptr()) as *const u8));
    }
}

// source line 669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_pcc_v1_7(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut pcc: *mut drm_msm_pcc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pcc);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((!(!(hw_cfg).is_null()))) || ((((((((*(hw_cfg)).len) as u64)) != ((144u64)))) && (!((*(hw_cfg)).payload).is_null())))) {
        __drm_err(((b"invalid params hw %pK payload %pK payloadsize %d exp size %zd\n\0".as_ptr()) as *const u8), hw_cfg, (if !(hw_cfg).is_null() { (*(hw_cfg)).payload } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) }), (if !(hw_cfg).is_null() { (*(hw_cfg)).len } else { (0 as u32) }), (144u64));
        return;
    }
    base = (((((*(ctx)).hw).base_off) as *mut u8).wrapping_offset(((*((*(ctx)).cap)).base) as isize) as *mut core::ffi::c_void);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).pcc).base, (0 as u32), ((b"ctx->cap->sblk->pcc.base\0".as_ptr()) as *const u8));
        return;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Enable PCC feature\n\0".as_ptr()) as *const u8));
    pcc = (((*(hw_cfg)).payload) as *mut drm_msm_pcc);
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((4 as i32)) as u32))), ((((*(pcc)).r).c) & ((((65535 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_CONST_COEFF_OFF\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((4 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32))), ((((*(pcc)).g).c) & ((((65535 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_CONST_COEFF_OFF + 4\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((4 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32))), ((((*(pcc)).b).c) & ((((65535 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_CONST_COEFF_OFF + 8\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((16 as i32)) as u32))), ((((*(pcc)).r).r) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_R_COEFF_OFF\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((16 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32))), ((((*(pcc)).g).r) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_R_COEFF_OFF + 4\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((16 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32))), ((((*(pcc)).b).r) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_R_COEFF_OFF + 8\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((28 as i32)) as u32))), ((((*(pcc)).r).g) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_G_COEFF_OFF\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((28 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32))), ((((*(pcc)).g).g) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_G_COEFF_OFF + 4\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((28 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32))), ((((*(pcc)).b).g) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_G_COEFF_OFF + 8\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((40 as i32)) as u32))), ((((*(pcc)).r).b) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_B_COEFF_OFF\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((40 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32))), ((((*(pcc)).g).b) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_B_COEFF_OFF + 4\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((40 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32))), ((((*(pcc)).b).b) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_B_COEFF_OFF + 8\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((52 as i32)) as u32))), ((((*(pcc)).r).rg) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_RG_COEFF_OFF\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((52 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32))), ((((*(pcc)).g).rg) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_RG_COEFF_OFF + 4\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((52 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32))), ((((*(pcc)).b).rg) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_RG_COEFF_OFF + 8\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((64 as i32)) as u32))), ((((*(pcc)).r).rb) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_RB_COEFF_OFF\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((64 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32))), ((((*(pcc)).g).rb) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_RB_COEFF_OFF + 4\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((64 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32))), ((((*(pcc)).b).rb) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_RB_COEFF_OFF + 8\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((76 as i32)) as u32))), ((((*(pcc)).r).gb) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_GB_COEFF_OFF\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((76 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32))), ((((*(pcc)).g).gb) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_GB_COEFF_OFF + 4\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((76 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32))), ((((*(pcc)).b).gb) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_GB_COEFF_OFF + 8\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((88 as i32)) as u32))), ((((*(pcc)).r).rgb) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_RGB_COEFF_OFF\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((88 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32))), ((((*(pcc)).g).rgb) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_RGB_COEFF_OFF + 4\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((((*((*((*(ctx)).cap)).sblk)).pcc).base).wrapping_add((((88 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32))), ((((*(pcc)).b).rgb) & ((((262143 as i32)) as u32))), ((b"ctx->cap->sblk->pcc.base + PCC_RGB_COEFF_OFF + 8\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).pcc).base, (((1 as u64)) as u32), ((b"ctx->cap->sblk->pcc.base\0".as_ptr()) as *const u8));
}

// source line 757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_pa_vlut_v1_7(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut payload: *mut drm_msm_pa_vlut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pa_vlut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut base: u32 = ((*((*((*(ctx)).cap)).sblk)).vlut).base;
    let mut offset: u32 = ((base).wrapping_add((((5120 as i32)) as u32)));
    let mut op_mode: u32 = 0 as u32;
    let mut tmp: u32 = 0 as u32;
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    if (((!(!(hw_cfg).is_null()))) || (((!((*(hw_cfg)).payload).is_null()) && ((((((*(hw_cfg)).len) as u64)) != ((1032u64))))))) {
        __drm_err(((b"hw %pK payload %pK payloadsize %d exp size %zd\n\0".as_ptr()) as *const u8), hw_cfg, (if !(hw_cfg).is_null() { (*(hw_cfg)).payload } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) }), (if !(hw_cfg).is_null() { (*(hw_cfg)).len } else { (0 as u32) }), (1032u64));
        return;
    }
    op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable vlut feature\n\0".as_ptr()) as *const u8));
        { let __old = op_mode; let __nv = (__old & ((!((((524288 as u64)) as u32))))); op_mode = __nv; __nv };
        if (!((((((op_mode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = op_mode; let __nv = (__old & ((!((((1048576 as u64)) as u32))))); op_mode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), base, op_mode, ((b"base\0".as_ptr()) as *const u8));
        return;
    }
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_pa_vlut);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Enable vlut feature flags %llx\n\0".as_ptr()) as *const u8), (*(payload)).flags);
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; { let __old = j; let __nv = __old.wrapping_add((4 as i32)); j = __nv; __nv } }; }
            if !(((((i) as u64)) < ((256 as u64)))) { break '__kf_loop_1; }
            tmp = (((((((((*((((&raw mut (*(payload)).val)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((1023 as u64)))) | ((((((((*((((&raw mut (*(payload)).val)) as *mut u32)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as u64)) & ((1023 as u64)))) << (((16 as i32)) as u32))))) as u32);
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((offset).wrapping_add(((j) as u32))), tmp, ((b"(offset + j)\0".as_ptr()) as *const u8));
        }
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((564 as i32)) as u32))), (((1 as i32)) as u32), ((b"(base + PA_LUT_SWAP_OFF)\0".as_ptr()) as *const u8));
    { let __old = op_mode; let __nv = (__old | ((((1572864 as u64)) as u32))); op_mode = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), base, op_mode, ((b"base\0".as_ptr()) as *const u8));
}

// source line 802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_pa_vlut_v1_8(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut payload: *mut drm_msm_pa_vlut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pa_vlut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut vlut_base: u32 = 0 as u32;
    let mut pa_hist_base: u32 = 0 as u32;
    let mut ctrl_off: u32 = 0 as u32;
    let mut swap_off: u32 = 0 as u32;
    let mut tmp: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    '__lbl_exit: {
        payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pa_vlut);
        hw_cfg = ((cfg) as *mut sde_hw_cp_cfg);
        ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
        tmp = (0 as u32);
        i = (0 as i32);
        j = (0 as i32);
        if (!(!(ctx).is_null())) {
            __drm_err(((b"invalid input parameter NULL ctx\n\0".as_ptr()) as *const u8));
            return;
        }
        if (((!(!(hw_cfg).is_null()))) || (((!((*(hw_cfg)).payload).is_null()) && ((((((*(hw_cfg)).len) as u64)) != ((1032u64))))))) {
            __drm_err(((b"hw %pK payload %pK payloadsize %d exp size %zd\n\0".as_ptr()) as *const u8), hw_cfg, (if !(hw_cfg).is_null() { (*(hw_cfg)).payload } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) }), (if !(hw_cfg).is_null() { (*(hw_cfg)).len } else { (0 as u32) }), (1032u64));
            return;
        }
        ctl = (((*(hw_cfg)).ctl) as *mut sde_hw_ctl);
        vlut_base = ((*((*((*(ctx)).cap)).sblk)).vlut).base;
        pa_hist_base = ((*((*((*(ctx)).cap)).sblk)).hist).base;
        ctrl_off = ((pa_hist_base).wrapping_add((((76 as i32)) as u32)));
        swap_off = ((pa_hist_base).wrapping_add((((24 as i32)) as u32)));
        if (!(!((*(hw_cfg)).payload).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable vlut feature\n\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ctrl_off, (0 as u32), ((b"ctrl_off\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        payload = (((*(hw_cfg)).payload) as *mut drm_msm_pa_vlut);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Enable vlut feature flags %llx\n\0".as_ptr()) as *const u8), (*(payload)).flags);
        {
            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; { let __old = j; let __nv = __old.wrapping_add((4 as i32)); j = __nv; __nv } }; }
                if !(((((i) as u64)) < ((256 as u64)))) { break '__kf_loop_1; }
                tmp = (((((((((*((((&raw mut (*(payload)).val)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((1023 as u64)))) | ((((((((*((((&raw mut (*(payload)).val)) as *mut u32)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as u64)) & ((1023 as u64)))) << (((16 as i32)) as u32))))) as u32);
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((vlut_base).wrapping_add(((j) as u32))), tmp, ((b"(vlut_base + j)\0".as_ptr()) as *const u8));
            }
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ctrl_off, (((1 as i32)) as u32), ((b"ctrl_off\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), swap_off, (((1 as i32)) as u32), ((b"swap_off\0".as_ptr()) as *const u8));
    } // label: exit
    if ((!(ctl).is_null()) && ((((*(ctl)).ops).update_bitmask_dspp_pavlut).is_some())) {
        ((((*(ctl)).ops).update_bitmask_dspp_pavlut).unwrap_unchecked())(ctl, (*(ctx)).idx, ((1 as i32)) != 0);
    }
}

// source line 854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_gc_v1_7(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut payload: *mut drm_msm_pgc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pgc_lut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut c0_off: u32 = 0 as u32;
    let mut c1_off: u32 = 0 as u32;
    let mut c2_off: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    if (((!(!(hw_cfg).is_null()))) || (((!((*(hw_cfg)).payload).is_null()) && ((((((*(hw_cfg)).len) as u64)) != ((7688u64))))))) {
        __drm_err(((b"hw %pK payload %pK payloadsize %d exp size %zd\n\0".as_ptr()) as *const u8), hw_cfg, (if !(hw_cfg).is_null() { (*(hw_cfg)).payload } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) }), (if !(hw_cfg).is_null() { (*(hw_cfg)).len } else { (0 as u32) }), (7688u64));
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable pgc feature\n\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gc).base, (0 as u32), ((b"ctx->cap->sblk->gc.base\0".as_ptr()) as *const u8));
        return;
    }
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_pgc_lut);
    c0_off = ((((*((*((*(ctx)).cap)).sblk)).gc).base).wrapping_add((((8 as i32)) as u32)));
    c1_off = ((((((c0_off) as u64)).wrapping_add((8 as u64)))) as u32);
    c2_off = ((((((c1_off) as u64)).wrapping_add((8 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), c0_off, (0 as u32), ((b"c0_off\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), c1_off, (0 as u32), ((b"c1_off\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), c2_off, (0 as u32), ((b"c2_off\0".as_ptr()) as *const u8));
    c0_off = ((((*((*((*(ctx)).cap)).sblk)).gc).base).wrapping_add((((4 as i32)) as u32)));
    c1_off = ((((((c0_off) as u64)).wrapping_add((8 as u64)))) as u32);
    c2_off = ((((((c1_off) as u64)).wrapping_add((8 as u64)))) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((512 as i32)) as u32)))) { break '__kf_loop_1; }
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), c0_off, (*((((&raw mut (*(payload)).c0)) as *mut u32)).wrapping_offset((i) as isize)), ((b"c0_off\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), c1_off, (*((((&raw mut (*(payload)).c1)) as *mut u32)).wrapping_offset((i) as isize)), ((b"c1_off\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), c2_off, (*((((&raw mut (*(payload)).c2)) as *mut u32)).wrapping_offset((i) as isize)), ((b"c2_off\0".as_ptr()) as *const u8));
        }
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).gc).base).wrapping_add((((28 as i32)) as u32))), (((1 as u64)) as u32), ((b"ctx->cap->sblk->gc.base + PGC_LUT_SWAP_OFF\0".as_ptr()) as *const u8));
    i = (((((1 as u64)) | ((if ((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0 { (2 as u64) } else { (0 as u64) })))) as u32);
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gc).base, i, ((b"ctx->cap->sblk->gc.base\0".as_ptr()) as *const u8));
}

// source line 900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_hist_v1_7(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut base: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut op_mode: u32 = 0 as u32;
    let mut feature_enabled: bool = false;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK cfg %pK\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    feature_enabled = (*(((cfg) as *mut bool)));
    base = ((*((*((*(ctx)).cap)).sblk)).hist).base;
    offset = ((base).wrapping_add((((4 as i32)) as u32)));
    op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), base)) as u32);
    if (!(feature_enabled)) {
        { let __old = op_mode; let __nv = (__old & ((((!((65536 as u64)))) as u32))); op_mode = __nv; __nv };
        if (!((((((op_mode) as u64)) & ((4261478624 as u64)))) != 0)) {
            { let __old = op_mode; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); op_mode = __nv; __nv };
        }
    } else {
        { let __old = op_mode; let __nv = (__old | ((((1114112 as u64)) as u32))); op_mode = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, (0 as u32), ((b"offset\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), base, op_mode, ((b"base\0".as_ptr()) as *const u8));
}

// source line 928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_read_dspp_hist_v1_7(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hist_data: *mut drm_msm_hist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_hist);
    let mut offset: u32 = 0 as u32;
    let mut offset_ctl: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK cfg %pK\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    hist_data = ((cfg) as *mut drm_msm_hist);
    offset = ((((*((*((*(ctx)).cap)).sblk)).hist).base).wrapping_add((((1024 as i32)) as u32)));
    offset_ctl = ((((*((*((*(ctx)).cap)).sblk)).hist).base).wrapping_add((((4 as i32)) as u32)));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((256 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __lp = ((((((&raw mut (*(hist_data)).data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((offset).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32))))))) as u64)) & ((16777215 as u64)))) as u32)); *__lp = __nv; __nv };
        }
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset_ctl, (0 as u32), ((b"offset_ctl\0".as_ptr()) as *const u8));
}

// source line 952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_lock_dspp_hist_v1_7(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut offset_ctl: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK cfg %pK\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    offset_ctl = ((((*((*((*(ctx)).cap)).sblk)).hist).base).wrapping_add((((4 as i32)) as u32)));
    val = (((*(((cfg) as *mut u32)))) & ((((1 as i32)) as u32)));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset_ctl, val, ((b"offset_ctl\0".as_ptr()) as *const u8));
}

// source line 967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_dither_v1_7(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut dither: *mut drm_msm_pa_dither = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pa_dither);
    let mut ctrl_off: u32 = 0 as u32;
    let mut matrix_off: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut data: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    if (((!(!(hw_cfg).is_null()))) || ((((((((*(hw_cfg)).len) as u64)) != ((80u64)))) && (!((*(hw_cfg)).payload).is_null())))) {
        __drm_err(((b"hw %pK payload %pK size %d expected sz %zd\n\0".as_ptr()) as *const u8), hw_cfg, (if !(hw_cfg).is_null() { (*(hw_cfg)).payload } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) }), (if !(hw_cfg).is_null() { (*(hw_cfg)).len } else { (0 as u32) }), (80u64));
        return;
    }
    ctrl_off = ((*((*((*(ctx)).cap)).sblk)).dither).base;
    matrix_off = ((ctrl_off).wrapping_add((((4 as i32)) as u32)));
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable DSPP dither feature\n\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ctrl_off, (0 as u32), ((b"ctrl_off\0".as_ptr()) as *const u8));
        return;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Enable DSPP Dither feature\n\0".as_ptr()) as *const u8));
    dither = (((*(hw_cfg)).payload) as *mut drm_msm_pa_dither);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((4 as i32)) as u32)); i = __nv; __nv }; }
            if !(((i) < ((((16 as i32)) as u32)))) { break '__kf_loop_1; }
            data = (((((((((((((*((((&raw mut (*(dither)).matrix)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((15 as u64)))) | ((((((((*((((&raw mut (*(dither)).matrix)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((4 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dither)).matrix)) as *mut u32)).wrapping_offset((((i).wrapping_add((((2 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dither)).matrix)) as *mut u32)).wrapping_offset((((i).wrapping_add((((3 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((12 as i32)) as u32))))) as u32);
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((matrix_off).wrapping_add(i)), data, ((b"matrix_off + i\0".as_ptr()) as *const u8));
        }
    }
    opmode = (((1 as u64)) as u32);
    { let __old = opmode; let __nv = (__old | ((((if ((*(dither)).offset_en) != 0 { (2 as u64) } else { (0 as u64) })) as u32))); opmode = __nv; __nv };
    { let __old = opmode; let __nv = (__old | ((((((((((*(dither)).strength) as u64)) & ((15 as u64)))) << (((4 as i32)) as u32))) as u32))); opmode = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ctrl_off, opmode, ((b"ctrl_off\0".as_ptr()) as *const u8));
}

