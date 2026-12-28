// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_color_proc_v4
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_color_proc_v4.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 11
unsafe extern "C" fn sde_write_3d_gamut(mut hw: *mut sde_hw_blk_reg_map, mut payload: *mut drm_msm_3d_gamut, mut base: u32, mut opcode: *mut u32, mut pipe: u32, mut scale_tbl_a_len: u32, mut scale_tbl_b_len: u32) -> i32 {
    let mut reg: u32 = 0 as u32;
    let mut tbl_len: u32 = 0 as u32;
    let mut tbl_off: u32 = 0 as u32;
    let mut scale_off: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut scale_tbl_len: u32 = 0 as u32;
    let mut scale_tbl_off: u32 = 0 as u32;
    let mut scale_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (((((!(!(payload).is_null()))) || ((!(!(opcode).is_null()))))) || ((!(!(hw).is_null())))) {
        __drm_err(((b"invalid payload %pK opcode %pK hw %pK\n\0".as_ptr()) as *const u8), payload, opcode, hw);
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(payload)).mode) as i128) {
        1 => '__kf_sw_1: {
            tbl_len = (((1229 as i32)) as u32);
            tbl_off = (0 as u32);
            if ((pipe) == ((((1 as i32)) as u32))) {
                scale_off = (((16 as i32)) as u32);
                (*(opcode)) = (0 as u32);
            } else {
                (*(opcode)) = (((((((((*(opcode))) as u64)) & ((31 as u64)))) >> (((2 as i32)) as u32))) as u32);
                if (((*(opcode))) == ((((4 as i32)) as u32))) {
                    (*(opcode)) = (0 as u32);
                } else {
                    (*(opcode)) = (((4 as i32)) as u32);
                }
                scale_off = (((if (((*(opcode))) == ((0 as u32))) { (16 as i32) } else { (224 as i32) })) as u32);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(opcode)) = (((((((((*(opcode))) as u64)) & ((15 as u64)))) >> (((2 as i32)) as u32))) as u32);
            if (((*(opcode))) == ((((2 as i32)) as u32))) {
                (*(opcode)) = (((3 as i32)) as u32);
            } else {
                (*(opcode)) = (((2 as i32)) as u32);
            }
            tbl_len = (((550 as i32)) as u32);
            tbl_off = (((if (((*(opcode))) == ((((2 as i32)) as u32))) { (0 as i32) } else { (640 as i32) })) as u32);
            scale_off = (((if (((*(opcode))) == ((((2 as i32)) as u32))) { (16 as i32) } else { (224 as i32) })) as u32);
            { let __lp = (opcode) as *mut u32; let __old = *__lp; let __nv = (__old << (((2 as i32)) as u32)); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(opcode)) = (((4 as i32)) as u32);
            tbl_len = (((32 as i32)) as u32);
            tbl_off = (((1248 as i32)) as u32);
            scale_off = (((224 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_err(((b"invalid mode %d\n\0".as_ptr()) as *const u8), (*(payload)).mode);
            return ((22 as i32)).wrapping_neg();
        },
    }
    if ((((*(payload)).flags) & ((((1 as i32)) as u64)))) != 0 {
        { let __lp = (opcode) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = (opcode) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
            reg = (((((4096 as u64)) << ((i) as u32))) as u32);
            { let __old = reg; let __nv = (__old | (((((((tbl_off) as u64)) & ((2047 as u64)))) as u32))); reg = __nv; __nv };
            sde_reg_write(hw, ((base).wrapping_add((((4 as i32)) as u32))), reg, ((b"base + GAMUT_TABLE_SEL_OFF\0".as_ptr()) as *const u8));
            {
                j = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (tbl_len))) { break '__kf_loop_3; }
                    sde_reg_write(hw, ((base).wrapping_add((((12 as i32)) as u32))), ((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset((j) as isize))).c2_c1, ((b"base + GAMUT_LOWER_COLOR_OFF\0".as_ptr()) as *const u8));
                    sde_reg_write(hw, ((base).wrapping_add((((8 as i32)) as u32))), ((*((((((((&raw mut (*(payload)).col)) as *mut [drm_msm_3d_col; 1229])).wrapping_offset((i) as isize))) as *mut drm_msm_3d_col)).wrapping_offset((j) as isize))).c0, ((b"base + GAMUT_UPPER_COLOR_OFF\0".as_ptr()) as *const u8));
                }
            }
        }
    }
    if ((((((*(opcode))) as u64)) & ((2 as u64)))) != 0 {
        if ((scale_off) == ((((16 as i32)) as u32))) {
            scale_tbl_len = scale_tbl_a_len;
        } else {
            scale_tbl_len = scale_tbl_b_len;
        }
        {
            i = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_4; }
                scale_tbl_off = ((((((((base).wrapping_add(scale_off))) as u64)).wrapping_add(((((((i).wrapping_mul(scale_tbl_len))) as u64)).wrapping_mul((4u64)))))) as u32);
                scale_data = (((((((((((&raw mut (*(payload)).scale_off)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                {
                    j = (0 as u32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (scale_tbl_len))) { break '__kf_loop_5; }
                        sde_reg_write(hw, ((((((scale_tbl_off) as u64)).wrapping_add(((((j) as u64)).wrapping_mul((4u64)))))) as u32), (*(scale_data).wrapping_offset((j) as isize)), ((b"scale_tbl_off + (j * sizeof(u32))\0".as_ptr()) as *const u8));
                    }
                }
            }
        }
    }
    sde_reg_write(hw, base, (*(opcode)), ((b"base\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_3d_gamutv4(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut payload: *mut drm_msm_3d_gamut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_3d_gamut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut op_mode: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gamut).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable gamut feature\n\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gamut).base, (0 as u32), ((b"ctx->cap->sblk->gamut.base\0".as_ptr()) as *const u8));
        return;
    }
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_3d_gamut);
    sde_write_3d_gamut((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), payload, ((*((*((*(ctx)).cap)).sblk)).gamut).base, (((&raw mut (op_mode))) as *mut u32), (((1 as i32)) as u32), (((16 as i32)) as u32), (((12 as i32)) as u32));
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_3d_gamutv41(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut payload: *mut drm_msm_3d_gamut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_3d_gamut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut op_mode: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gamut).base)) as u32);
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable gamut feature\n\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).gamut).base, (0 as u32), ((b"ctx->cap->sblk->gamut.base\0".as_ptr()) as *const u8));
        return;
    }
    payload = (((*(hw_cfg)).payload) as *mut drm_msm_3d_gamut);
    sde_write_3d_gamut((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), payload, ((*((*((*(ctx)).cap)).sblk)).gamut).base, (((&raw mut (op_mode))) as *mut u32), (((1 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_igcv3(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut lut_cfg: *mut drm_msm_igc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_igc_lut);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut addr: [*mut u32; 3] = core::mem::zeroed::<[*mut u32; 3]>();
    let mut offset: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable igc feature\n\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (0 as u32), (0 as u32), ((b"IGC_OPMODE_OFF\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((4632u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (4632u64));
        return;
    }
    lut_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_igc_lut);
    (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c0)) as *mut u32);
    (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c1)) as *mut u32);
    (*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (*(lut_cfg)).c2)) as *mut u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            offset = (((((0 as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((256 as i32)))) { break '__kf_loop_2; }
                    { let __lp = ((((*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((4095 as u64)) as u32))); *__lp = __nv; __nv };
                    { let __lp = ((((*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((15 as u64)) & ((((!((((1 as i32)) << (((((*(ctx)).idx).wrapping_sub((((1 as i32)) as u32)))) as u32))))) as u64)))) << (((28 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                    if ((j) == ((0 as i32))) {
                        { let __lp = ((((*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((33554432 as u64)) as u32))); *__lp = __nv; __nv };
                    }
                    sde_reg_write((((&raw mut (*(ctx)).hw_top)) as *mut sde_hw_blk_reg_map), offset, (*((*((((&raw mut (addr))) as *mut *mut u32)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize)), ((b"offset\0".as_ptr()) as *const u8));
                }
            }
        }
    }
    if ((((*(lut_cfg)).flags) & ((((1 as i32)) as u64)))) != 0 {
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((2016 as i32)) as u32), (((((((*(lut_cfg)).strength) as u64)) & ((15 as u64)))) as u32), ((b"IGC_DITHER_OFF\0".as_ptr()) as *const u8));
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (0 as u32), (((1 as u64)) as u32), ((b"IGC_OPMODE_OFF\0".as_ptr()) as *const u8));
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_pccv4(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut pcc_cfg: *mut drm_msm_pcc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pcc);
    let mut coeffs: *mut drm_msm_pcc_coeff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pcc_coeff);
    let mut i: i32 = (0 as i32);
    let mut base: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid param ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable pcc feature\n\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).pcc).base, (0 as u32), ((b"ctx->cap->sblk->pcc.base\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(hw_cfg)).len) as u64)) != ((144u64))) {
        __drm_err(((b"invalid size of payload len %d exp %zd\n\0".as_ptr()) as *const u8), (*(hw_cfg)).len, (144u64));
        return;
    }
    pcc_cfg = (((*(hw_cfg)).payload) as *mut drm_msm_pcc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            base = ((((((((*((*((*(ctx)).cap)).sblk)).pcc).base) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32);
            match ((i) as i128) {
                0 => '__kf_sw_2: {
                    coeffs = (((&raw mut (*(pcc_cfg)).r)) as *mut drm_msm_pcc_coeff);
                    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((100 as i32)) as u32))), (*(pcc_cfg)).r_rr, ((b"base + PCC_RR_OFF\0".as_ptr()) as *const u8));
                    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((112 as i32)) as u32))), (*(pcc_cfg)).r_gg, ((b"base + PCC_GG_OFF\0".as_ptr()) as *const u8));
                    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((124 as i32)) as u32))), (*(pcc_cfg)).r_bb, ((b"base + PCC_BB_OFF\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    coeffs = (((&raw mut (*(pcc_cfg)).g)) as *mut drm_msm_pcc_coeff);
                    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((100 as i32)) as u32))), (*(pcc_cfg)).g_rr, ((b"base + PCC_RR_OFF\0".as_ptr()) as *const u8));
                    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((112 as i32)) as u32))), (*(pcc_cfg)).g_gg, ((b"base + PCC_GG_OFF\0".as_ptr()) as *const u8));
                    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((124 as i32)) as u32))), (*(pcc_cfg)).g_bb, ((b"base + PCC_BB_OFF\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    coeffs = (((&raw mut (*(pcc_cfg)).b)) as *mut drm_msm_pcc_coeff);
                    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((100 as i32)) as u32))), (*(pcc_cfg)).b_rr, ((b"base + PCC_RR_OFF\0".as_ptr()) as *const u8));
                    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((112 as i32)) as u32))), (*(pcc_cfg)).b_gg, ((b"base + PCC_GG_OFF\0".as_ptr()) as *const u8));
                    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((124 as i32)) as u32))), (*(pcc_cfg)).b_bb, ((b"base + PCC_BB_OFF\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    __drm_err(((b"invalid pcc plane: %d\n\0".as_ptr()) as *const u8), i);
                    return;
                },
            }
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((4 as i32)) as u32))), (*(coeffs)).c, ((b"base + PCC_C_OFF\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((16 as i32)) as u32))), (*(coeffs)).r, ((b"base + PCC_R_OFF\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((28 as i32)) as u32))), (*(coeffs)).g, ((b"base + PCC_G_OFF\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((40 as i32)) as u32))), (*(coeffs)).b, ((b"base + PCC_B_OFF\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((52 as i32)) as u32))), (*(coeffs)).rg, ((b"base + PCC_RG_OFF\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((64 as i32)) as u32))), (*(coeffs)).rb, ((b"base + PCC_RB_OFF\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((76 as i32)) as u32))), (*(coeffs)).gb, ((b"base + PCC_GB_OFF\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((base).wrapping_add((((88 as i32)) as u32))), (*(coeffs)).rgb, ((b"base + PCC_RGB_OFF\0".as_ptr()) as *const u8));
        }
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((*((*((*(ctx)).cap)).sblk)).pcc).base, (((1 as u64)) as u32), ((b"ctx->cap->sblk->pcc.base\0".as_ptr()) as *const u8));
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_ltm_threshv1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut thresh: u64 = (0 as u64);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK cfg %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"Disable LTM noise thresh feature\n\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((96 as i32)) as u32))), (0 as u32), ((b"ctx->cap->sblk->ltm.base + 0x60\0".as_ptr()) as *const u8));
        return;
    }
    thresh = (*((((*(hw_cfg)).payload) as *mut u64)));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((96 as i32)) as u32))), ((((thresh) & ((((1023 as i32)) as u64)))) as u32), ((b"ctx->cap->sblk->ltm.base + 0x60\0".as_ptr()) as *const u8));
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_ltm_hist_bufferv1(mut ctx: *mut sde_hw_dspp, mut addr: u64) {
    let mut hist: *mut drm_msm_ltm_stats_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_stats_data);
    let mut lh_addr: u64 = 0 as u64;
    let mut hs_addr: u64 = 0 as u64;
    if (((!(!(ctx).is_null()))) || ((!((addr) != 0)))) {
        __drm_err(((b"invalid parameter ctx %pK addr 0x%llx\n\0".as_ptr()) as *const u8), ctx, addr);
        return;
    }
    hist = ((addr) as *mut drm_msm_ltm_stats_data);
    lh_addr = (((((((((&raw mut (*(hist)).stats_02)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as u64);
    hs_addr = (((((((((&raw mut (*(hist)).stats_03)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as u64);
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((112 as i32)) as u32))), ((((addr) & ((((4294967040 as u32)) as u64)))) as u32), ((b"ctx->cap->sblk->ltm.base + 0x70\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((116 as i32)) as u32))), ((((lh_addr) & ((((4294967040 as u32)) as u64)))) as u32), ((b"ctx->cap->sblk->ltm.base + 0x74\0".as_ptr()) as *const u8));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((120 as i32)) as u32))), ((((hs_addr) & ((((4294967040 as u32)) as u64)))) as u32), ((b"ctx->cap->sblk->ltm.base + 0x78\0".as_ptr()) as *const u8));
}

// source line 320
unsafe extern "C" fn sde_setup_dspp_ltm_hist_ctrl_common(mut ctx: *mut sde_hw_dspp, mut addr: u64, mut op_mode: u32, mut phase: *mut sde_ltm_phase_info) {
    let mut offset: u32 = 0 as u32;
    if (((*(ctx)).idx) >= ((((5 as i32)) as u32))) {
        __drm_err(((b"Invalid idx %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx);
        return;
    }
    if (*(phase)).portrait_en {
        { let __old = op_mode; let __nv = (__old | ((((4 as u64)) as u32))); op_mode = __nv; __nv };
    } else {
        { let __old = op_mode; let __nv = (__old & ((((!((4 as u64)))) as u32))); op_mode = __nv; __nv };
    }
    offset = ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((8 as i32)) as u32)));
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, (((*((((&raw mut (*(phase)).init_h)) as *mut u32)).wrapping_offset(((*(ctx)).idx) as isize))) & ((((134217727 as i32)) as u32))), ((b"offset\0".as_ptr()) as *const u8));
    { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, (((*(phase)).init_v) & ((((16777215 as i32)) as u32))), ((b"offset\0".as_ptr()) as *const u8));
    { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, (((*(phase)).inc_h) & ((((16777215 as i32)) as u32))), ((b"offset\0".as_ptr()) as *const u8));
    { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, (((*(phase)).inc_v) & ((((16777215 as i32)) as u32))), ((b"offset\0".as_ptr()) as *const u8));
    { let __old = op_mode; let __nv = (__old | ((((1 as u64)) as u32))); op_mode = __nv; __nv };
    sde_setup_dspp_ltm_hist_bufferv1(ctx, addr);
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((4 as i32)) as u32))), ((op_mode) & ((((33554431 as i32)) as u32))), ((b"ctx->cap->sblk->ltm.base + 0x4\0".as_ptr()) as *const u8));
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_ltm_hist_ctrlv1(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut enable: bool, mut addr: u64) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut phase: sde_ltm_phase_info = core::mem::zeroed::<sde_ltm_phase_info>();
    let mut op_mode: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid parameters ctx %pK\n\0".as_ptr()) as *const u8), ctx);
        return;
    }
    if (((((enable) as i32)) != 0) && ((((!((addr) != 0))) || ((!(!(cfg).is_null())))))) {
        __drm_err(((b"invalid addr 0x%llx cfg %pK\n\0".as_ptr()) as *const u8), addr, cfg);
        return;
    }
    offset = ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((4 as i32)) as u32)));
    op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset)) as u32);
    if (!(enable)) {
        if (((((op_mode) as u64)) & ((2 as u64)))) != 0 {
            { let __old = op_mode; let __nv = (__old & ((((!((1 as u64)))) as u32))); op_mode = __nv; __nv };
        } else {
            { let __old = op_mode; let __nv = (__old & ((((196608 as u64)) as u32))); op_mode = __nv; __nv };
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((4 as i32)) as u32))), ((op_mode) & ((((33554431 as i32)) as u32))), ((b"ctx->cap->sblk->ltm.base + 0x4\0".as_ptr()) as *const u8));
        return;
    }
    memset((((((&raw mut (phase))) as *mut sde_ltm_phase_info)) as *mut core::ffi::c_void), (0 as i32), (36u64));
    sde_ltm_get_phase_info(hw_cfg, (((&raw mut (phase))) as *mut sde_ltm_phase_info));
    if (phase).merge_en {
        { let __old = op_mode; let __nv = (__old | ((((65536 as u64)) as u32))); op_mode = __nv; __nv };
    } else {
        { let __old = op_mode; let __nv = (__old & ((((!((196608 as u64)))) as u32))); op_mode = __nv; __nv };
    }
    sde_setup_dspp_ltm_hist_ctrl_common(ctx, addr, op_mode, (((&raw mut (phase))) as *mut sde_ltm_phase_info));
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_dspp_ltm_hist_ctrlv1_2(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void, mut enable: bool, mut addr: u64) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut phase: sde_ltm_phase_info = core::mem::zeroed::<sde_ltm_phase_info>();
    let mut op_mode: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut merge_mode: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid parameters ctx %pK\n\0".as_ptr()) as *const u8), ctx);
        return;
    }
    if (((((enable) as i32)) != 0) && ((((!((addr) != 0))) || ((!(!(cfg).is_null())))))) {
        __drm_err(((b"invalid addr 0x%llx cfg %pK\n\0".as_ptr()) as *const u8), addr, cfg);
        return;
    }
    offset = ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((4 as i32)) as u32)));
    op_mode = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset)) as u32);
    if (!(enable)) {
        if (((((op_mode) as u64)) & ((2 as u64)))) != 0 {
            { let __old = op_mode; let __nv = (__old & ((((!((1 as u64)))) as u32))); op_mode = __nv; __nv };
        } else {
            op_mode = (0 as u32);
        }
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((4 as i32)) as u32))), ((op_mode) & ((((33554431 as i32)) as u32))), ((b"ctx->cap->sblk->ltm.base + 0x4\0".as_ptr()) as *const u8));
        return;
    }
    memset((((((&raw mut (phase))) as *mut sde_ltm_phase_info)) as *mut core::ffi::c_void), (0 as i32), (36u64));
    sde_ltm_get_phase_info(hw_cfg, (((&raw mut (phase))) as *mut sde_ltm_phase_info));
    offset = ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((24 as i32)) as u32)));
    if (phase).merge_en {
        merge_mode = (((1 as u64)) as u32);
    } else {
        merge_mode = (0 as u32);
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), offset, ((merge_mode) & ((((3 as i32)) as u32))), ((b"offset\0".as_ptr()) as *const u8));
    sde_setup_dspp_ltm_hist_ctrl_common(ctx, addr, op_mode, (((&raw mut (phase))) as *mut sde_ltm_phase_info));
}

// source line 437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_ltm_read_intr_status(mut ctx: *mut sde_hw_dspp, mut status: *mut u32) {
    let mut clear: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || ((!(!(status).is_null())))) {
        __drm_err(((b"invalid parameters ctx %pK status %pK\n\0".as_ptr()) as *const u8), ctx, status);
        return;
    }
    (*(status)) = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((84 as i32)) as u32))))) as u32);
    (0 as i32);
    clear = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((88 as i32)) as u32))))) as u32);
    { let __old = clear; let __nv = (__old | ((((6 as u64)) as u32))); clear = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((88 as i32)) as u32))), clear, ((b"ctx->cap->sblk->ltm.base + 0x58\0".as_ptr()) as *const u8));
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_ltm_clear_merge_modev1_2(mut ctx: *mut sde_hw_dspp) {
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid parameters ctx %pK\n\0".as_ptr()) as *const u8), ctx);
        return;
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((24 as i32)) as u32))), (0 as u32), ((b"ctx->cap->sblk->ltm.base + 0x18\0".as_ptr()) as *const u8));
}

// source line 466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_ltm_clear_merge_mode(mut ctx: *mut sde_hw_dspp) {
    let mut clear: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid parameters ctx %pK\n\0".as_ptr()) as *const u8), ctx);
        return;
    }
    clear = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((4 as i32)) as u32))))) as u32);
    { let __old = clear; let __nv = (__old & ((((!((196608 as u64)))) as u32))); clear = __nv; __nv };
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).ltm).base).wrapping_add((((4 as i32)) as u32))), clear, ((b"ctx->cap->sblk->ltm.base + 0x04\0".as_ptr()) as *const u8));
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_demura_backlight_cfg(mut ctx: *mut sde_hw_dspp, mut hw_cfg: *mut sde_hw_cp_cfg) {
    let mut backlight: u32 = 0 as u32;
    let mut val_ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    if (((!(!(ctx).is_null()))) || ((!(!(hw_cfg).is_null())))) {
        __drm_err(((b"invalid parameter ctx %pK hw_cfg %pK\n\0".as_ptr()) as *const u8), ctx, hw_cfg);
        return;
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"disable demura backlight feature\n\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add((((8 as i32)) as u32))), (0 as u32), ((b"ctx->cap->sblk->demura.base + 0x8\0".as_ptr()) as *const u8));
        return;
    }
    val_ptr = (((*(hw_cfg)).payload) as *mut u64);
    backlight = (((((*(val_ptr))) & ((4294967295 as u64)))) as u32);
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(ctx)).cap)).sblk)).demura).base).wrapping_add((((8 as i32)) as u32))), backlight, ((b"ctx->cap->sblk->demura.base + 0x8\0".as_ptr()) as *const u8));
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_fp16_cscv1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut fp16_csc: *mut drm_msm_fp16_csc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_fp16_csc);
    let mut csc_base: u32 = 0 as u32;
    let mut csc: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    '__lbl_write_base: {
        hw_cfg = ((data) as *mut sde_hw_cp_cfg);
        offset = (0 as u32);
        if (((((!(!(ctx).is_null()))) || ((!(!(data).is_null()))))) || (((index) == ((((3 as i32)) as u32))))) {
            __drm_err(((b"invalid parameter\tctx: %pK\tdata: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, data, index);
            return;
        }
        if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
            csc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).fp16_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
        } else {
            csc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).fp16_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
        }
        if (!((csc_base) != 0)) {
            __drm_err(((b"invalid offset for FP16 CSC CP block\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index);
            return;
        }
        fp16_csc = (((*(hw_cfg)).payload) as *mut drm_msm_fp16_csc);
        if (!(!(fp16_csc).is_null())) {
            break '__lbl_write_base;
        }
        if (((((((*(hw_cfg)).len) as u64)) != ((96u64)))) || ((!(!((*(hw_cfg)).payload).is_null())))) {
            __drm_err(((b"invalid hw_cfg payload\tpipe: %d\tindex: %d\tlen: %d\tpayload: %pK\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index, (*(hw_cfg)).len, (*(hw_cfg)).payload);
            return;
        }
        if (((*(fp16_csc)).cfg_param_0_len) != ((((12 as i32)) as u32))) {
            __drm_err(((b"invalid param 0 length! Got: %d\tExpected: %d\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(fp16_csc)).cfg_param_0_len, (12 as i32), (*(ctx)).idx, index);
            return;
        } else {
            if (((*(fp16_csc)).cfg_param_1_len) != ((((8 as i32)) as u32))) {
                __drm_err(((b"invalid param 1 length! Got: %d\tExpected: %d\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(fp16_csc)).cfg_param_1_len, (8 as i32), (*(ctx)).idx, index);
                return;
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ({ let __a: u32 = (*(fp16_csc)).cfg_param_0_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
                csc = (((*((((&raw mut (*(fp16_csc)).cfg_param_0)) as *mut u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(i))) as isize))) & ((((65535 as i32)) as u32)));
                { let __old = csc; let __nv = (__old | ((((((*((((&raw mut (*(fp16_csc)).cfg_param_0)) as *mut u32)).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32)))); csc = __nv; __nv };
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((csc_base).wrapping_add(offset)), csc, ((b"csc_base + offset\0".as_ptr()) as *const u8));
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ({ let __a: u32 = (*(fp16_csc)).cfg_param_1_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
                csc = (((*((((&raw mut (*(fp16_csc)).cfg_param_1)) as *mut u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(i))) as isize))) & ((((65535 as i32)) as u32)));
                { let __old = csc; let __nv = (__old | ((((((*((((&raw mut (*(fp16_csc)).cfg_param_1)) as *mut u32)).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32)))); csc = __nv; __nv };
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((csc_base).wrapping_add(offset)), csc, ((b"csc_base + offset\0".as_ptr()) as *const u8));
            }
        }
    } // label: write_base
    csc = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), csc_base)) as u32);
    if !(fp16_csc).is_null() {
        { let __old = csc; let __nv = (__old | ((((4 as u64)) as u32))); csc = __nv; __nv };
    } else {
        { let __old = csc; let __nv = (__old & ((((!((4 as u64)))) as u32))); csc = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), csc_base, csc, ((b"csc_base\0".as_ptr()) as *const u8));
}

// source line 572
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_fp16_gcv1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((data) as *mut sde_hw_cp_cfg);
    let mut fp16_gc: *mut drm_msm_fp16_gc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_fp16_gc);
    let mut gc_base: u32 = 0 as u32;
    let mut gc: u32 = 0 as u32;
    if (((((!(!(ctx).is_null()))) || ((!(!(data).is_null()))))) || (((index) == ((((3 as i32)) as u32))))) {
        __drm_err(((b"invalid parameter\tctx: %pK\tdata: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, data, index);
        return;
    }
    fp16_gc = (((*(hw_cfg)).payload) as *mut drm_msm_fp16_gc);
    if ((!(fp16_gc).is_null()) && ((((((((*(hw_cfg)).len) as u64)) != ((16u64)))) || ((((*(fp16_gc)).mode) == ((0 as u64))))))) {
        __drm_err(((b"invalid hw_cfg payload\tpipe: %d\tindex: %d\tlen: %d\tmode: %lld\0".as_ptr()) as *const u8), (*(ctx)).idx, index, (*(hw_cfg)).len, (*(fp16_gc)).mode);
        return;
    }
    if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
        gc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).fp16_gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
    } else {
        gc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).fp16_gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
    }
    if (!((gc_base) != 0)) {
        __drm_err(((b"invalid offset for FP16 GC CP block\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index);
        return;
    }
    gc = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), gc_base)) as u32);
    { let __old = gc; let __nv = (__old & ((((!((248 as i32)))) as u32))); gc = __nv; __nv };
    if !(fp16_gc).is_null() {
        { let __old = gc; let __nv = (__old | ((((16 as u64)) as u32))); gc = __nv; __nv };
        if ((((*(fp16_gc)).flags) & ((((1 as i32)) as u64)))) != 0 {
            { let __old = gc; let __nv = (__old | ((((8 as u64)) as u32))); gc = __nv; __nv };
        }
        if (((*(fp16_gc)).mode) == ((((2 as i32)) as u64))) {
            { let __old = gc; let __nv = (__old | ((((32 as u64)) as u32))); gc = __nv; __nv };
        }
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), gc_base, gc, ((b"gc_base\0".as_ptr()) as *const u8));
}

// source line 619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_fp16_igcv1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((data) as *mut sde_hw_cp_cfg);
    let mut fp16_igc: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    let mut igc_base: u32 = 0 as u32;
    let mut igc: u32 = 0 as u32;
    if (((((!(!(ctx).is_null()))) || ((!(!(data).is_null()))))) || (((index) == ((((3 as i32)) as u32))))) {
        __drm_err(((b"invalid parameter\tctx: %pK\tdata: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, data, index);
        return;
    } else {
        if (((((*(hw_cfg)).len) as u64)) != ((1u64))) {
            __drm_err(((b"invalid hw_cfg payload\tpipe: %d\tindex: %d\tlen: %d\0".as_ptr()) as *const u8), (*(ctx)).idx, index, (*(hw_cfg)).len);
            return;
        }
    }
    if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
        igc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).fp16_igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
    } else {
        igc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).fp16_igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
    }
    if (!((igc_base) != 0)) {
        __drm_err(((b"invalid offset for FP16 IGC CP block\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index);
        return;
    }
    igc = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), igc_base)) as u32);
    fp16_igc = (((*(hw_cfg)).payload) as *mut bool);
    if ((!(fp16_igc).is_null()) && (((((*(fp16_igc))) as i32)) != 0)) {
        { let __old = igc; let __nv = (__old | ((((2 as u64)) as u32))); igc = __nv; __nv };
    } else {
        { let __old = igc; let __nv = (__old & ((((!((2 as u64)))) as u32))); igc = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), igc_base, igc, ((b"igc_base\0".as_ptr()) as *const u8));
}

// source line 658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_fp16_unmultv1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((data) as *mut sde_hw_cp_cfg);
    let mut fp16_unmult: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    let mut unmult_base: u32 = 0 as u32;
    let mut unmult: u32 = 0 as u32;
    if (((((!(!(ctx).is_null()))) || ((!(!(data).is_null()))))) || (((index) == ((((3 as i32)) as u32))))) {
        __drm_err(((b"invalid parameter\tctx: %pK\tdata: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, data, index);
        return;
    } else {
        if (((((*(hw_cfg)).len) as u64)) != ((1u64))) {
            __drm_err(((b"invalid hw_cfg payload\tpipe: %d\tindex: %d\tlen: %d\0".as_ptr()) as *const u8), (*(ctx)).idx, index, (*(hw_cfg)).len);
            return;
        }
    }
    if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
        unmult_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).fp16_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
    } else {
        unmult_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).fp16_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
    }
    if (!((unmult_base) != 0)) {
        __drm_err(((b"invalid offset for FP16 UNMULT CP block\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index);
        return;
    }
    unmult = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), unmult_base)) as u32);
    fp16_unmult = (((*(hw_cfg)).payload) as *mut bool);
    if ((!(fp16_unmult).is_null()) && (((((*(fp16_unmult))) as i32)) != 0)) {
        { let __old = unmult; let __nv = (__old | ((((1 as u64)) as u32))); unmult = __nv; __nv };
    } else {
        { let __old = unmult; let __nv = (__old & ((((!((1 as u64)))) as u32))); unmult = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), unmult_base, unmult, ((b"unmult_base\0".as_ptr()) as *const u8));
}

// source line 697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_demura_read_plane_status(mut ctx: *mut sde_hw_dspp, mut status: *mut u32) {
    let mut demura_base: u32 = 0 as u32;
    let mut value: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid parameter ctx %pK\0".as_ptr()) as *const u8), ctx);
        return;
    }
    demura_base = ((*((*((*(ctx)).cap)).sblk)).demura).base;
    value = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((demura_base).wrapping_add((((4 as i32)) as u32))))) as u32);
    if (!((((value) & ((((4 as i32)) as u32)))) != 0)) {
        (*(status)) = (((4 as i32)) as u32);
    } else {
        if (((((*(ctx)).idx) == ((((1 as i32)) as u32)))) || ((((*(ctx)).idx) == ((((3 as i32)) as u32))))) {
            if (((value) & ((2147483648 as u32)))) != 0 {
                (*(status)) = (0 as u32);
            } else {
                (*(status)) = (((2 as i32)) as u32);
            }
        } else {
            if (((((*(ctx)).idx) == ((((2 as i32)) as u32)))) || ((((*(ctx)).idx) == ((((4 as i32)) as u32))))) {
                if (((value) & ((2147483648 as u32)))) != 0 {
                    (*(status)) = (((1 as i32)) as u32);
                } else {
                    (*(status)) = (((3 as i32)) as u32);
                }
            }
        }
    }
}

// source line 724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_demura_read_plane_status_v3(mut ctx: *mut sde_hw_dspp, mut status: *mut u32) {
    let mut demura_base: u32 = 0 as u32;
    let mut value: u32 = 0 as u32;
    if (!(!(ctx).is_null())) {
        __drm_err(((b"invalid parameter ctx %pK\0".as_ptr()) as *const u8), ctx);
        return;
    }
    (*(status)) = (((4 as i32)) as u32);
    demura_base = ((*((*((*(ctx)).cap)).sblk)).demura).base;
    value = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((demura_base).wrapping_add((((24 as i32)) as u32))))) as u32);
    if (((((*(ctx)).idx) == ((((1 as i32)) as u32)))) || ((((*(ctx)).idx) == ((((3 as i32)) as u32))))) {
        if ((value) == ((((1 as i32)) as u32))) {
            (*(status)) = (0 as u32);
        } else {
            if ((value) == ((((3 as i32)) as u32))) {
                (*(status)) = (((2 as i32)) as u32);
            }
        }
    } else {
        if (((((*(ctx)).idx) == ((((2 as i32)) as u32)))) || ((((*(ctx)).idx) == ((((4 as i32)) as u32))))) {
            if ((value) == ((((1 as i32)) as u32))) {
                (*(status)) = (((1 as i32)) as u32);
            } else {
                if ((value) == ((((3 as i32)) as u32))) {
                    (*(status)) = (((3 as i32)) as u32);
                }
            }
        }
    }
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_demura_pu_cfg(mut dspp: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) {
    let mut demura_base: u32 = 0 as u32;
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut roi_list: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    let mut temp: u32 = 0 as u32;
    if (!(!(dspp).is_null())) {
        __drm_err(((b"invalid parameter ctx %pK\0".as_ptr()) as *const u8), dspp);
        return;
    }
    demura_base = ((*((*((*(dspp)).cap)).sblk)).demura).base;
    if (((!(!(cfg).is_null()))) || ((!(!((*(hw_cfg)).payload).is_null())))) {
        temp = (0 as u32);
    } else {
        roi_list = (((*(hw_cfg)).payload) as *mut msm_roi_list);
        if (((*(hw_cfg)).panel_width) < ((*(hw_cfg)).panel_height)) {
            temp = { let __a: u32 = (((33554432 as i32)) as u32); let __b: u32 = (*(hw_cfg)).panel_height; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            temp = { let __a: u32 = (((16777216 as i32)) as u32); let __b: u32 = (*(hw_cfg)).panel_height; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        temp = ((temp).wrapping_mul(((((*((((&raw mut (*(roi_list)).roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y1) as u32)));
    }
    sde_reg_write((((&raw mut (*(dspp)).hw)) as *mut sde_hw_blk_reg_map), ((((*((*((*(dspp)).cap)).sblk)).demura).base).wrapping_add((((96 as i32)) as u32))), temp, ((b"dspp->cap->sblk->demura.base + 0x60\0".as_ptr()) as *const u8));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_demura_pu_cfg\0".as_ptr()) as *const u8), (777 as i32), ((-1i128) as i32), (96 as i32), temp, (*(dspp)).idx, (if !(roi_list).is_null() { ((((*((((&raw mut (*(roi_list)).roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y1) as i32) } else { ((1 as i32)).wrapping_neg() }), (if !(roi_list).is_null() { ((((*((((&raw mut (*(roi_list)).roi)) as *mut drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y2) as i32) } else { ((1 as i32)).wrapping_neg() }), (if !(hw_cfg).is_null() { (*(hw_cfg)).panel_height } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
}

// source line 780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_spr_check_init_cfg(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut spr_payload: *mut drm_msm_spr_init_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_spr_init_cfg);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut rc: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        return (0 as i32);
    }
    spr_payload = (((*(hw_cfg)).payload) as *mut drm_msm_spr_init_cfg);
    if ((*(spr_payload)).cfg18_en) != 0 {
        let mut invalid: bool = (((((((((*((((&raw mut (*(spr_payload)).cfg11)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((1 as i32)))) || ((((((*((((&raw mut (*(spr_payload)).cfg11)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((0 as i32)))))) || ((((((*((((&raw mut (*(spr_payload)).cfg11)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) != ((1 as i32)))));
        if ((((((*(spr_payload)).cfg4) as i32)) != 0) || ((((invalid) as i32)) != 0)) {
            __drm_err(((b"CFG18 can't be enabled with this config. CFG4: %u CFG11: %u\n\0".as_ptr()) as *const u8), (((*(spr_payload)).cfg4) as i32), ((invalid) as i32));
            return ((22 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_spr_check_udc_cfg(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut j: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut spr_payload: *mut drm_msm_spr_udc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_spr_udc_cfg);
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut invalid: bool = ((0 as i32)) != 0;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(hw_cfg)).payload).is_null())) {
        return (0 as i32);
    }
    spr_payload = (((*(hw_cfg)).payload) as *mut drm_msm_spr_udc_cfg);
    invalid = (!(((((((((*((((&raw mut (*(spr_payload)).init_cfg11)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0) || (((((*((((&raw mut (*(spr_payload)).init_cfg11)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0))) || (((((*((((&raw mut (*(spr_payload)).init_cfg11)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) != 0))));
    if ((((((*(spr_payload)).init_cfg4) as i32)) != 0) || ((((invalid) as i32)) != 0)) {
        __drm_err(((b"SPR UDC can not be used with this config. CFG4: %u CFG11: %u\0".as_ptr()) as *const u8), (((*(spr_payload)).init_cfg4) as i32), ((invalid) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut max_h: u32 = 0 as u32;
            let mut max_v: u32 = 0 as u32;
            let mut limit: u32 = 0 as u32;
            let mut cfg_1_start: u32 = (((((512 as i32)) as u32)).wrapping_mul(i));
            let mut x1: u32 = (((((((*((((&raw mut (*(spr_payload)).cfg1)) as *mut u16)).wrapping_offset(((((((9 as i32)) as u32)).wrapping_mul(i))) as isize))) as i32)) & ((65535 as i32)))) as u32);
            let mut y1: u32 = (((((((*((((&raw mut (*(spr_payload)).cfg1)) as *mut u16)).wrapping_offset(((((((((9 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)) & ((65535 as i32)))) as u32);
            let mut w: u32 = (((*((((&raw mut (*(spr_payload)).cfg1)) as *mut u16)).wrapping_offset(((((((((9 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((2 as i32)) as u32)))) as isize))) as u32);
            let mut lines: u32 = (((*((((&raw mut (*(spr_payload)).cfg1)) as *mut u16)).wrapping_offset(((((((((9 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((3 as i32)) as u32)))) as isize))) as u32);
            let mut x2: u32 = ((x1).wrapping_add(w));
            let mut y2: u32 = ((y1).wrapping_add(lines));
            match (((((*((((&raw mut (*(spr_payload)).init_cfg11)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) as i128) {
                0 => '__kf_sw_2: {
                    max_h = (*(hw_cfg)).panel_width;
                    max_v = (*(hw_cfg)).panel_height;
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    max_h = (((((*(hw_cfg)).panel_width).wrapping_add((((1 as i32)) as u32)))) >> (((1 as i32)) as u32));
                    max_v = (*(hw_cfg)).panel_height;
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    max_h = { let __a: u32 = (((((*(hw_cfg)).panel_width).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((2 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    max_v = (*(hw_cfg)).panel_height;
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    __drm_err(((b"Can't calculate decimation\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                },
            }
            if ((x2) >= (max_h)) {
                __drm_err(((b"Invalid CFG1 - C%u x2 %u\0".as_ptr()) as *const u8), i, x2);
                return ((22 as i32)).wrapping_neg();
            } else {
                if ((y2) >= (max_v)) {
                    __drm_err(((b"Invalid CFG1 - C%u y2 %u\0".as_ptr()) as *const u8), i, y2);
                    return ((22 as i32)).wrapping_neg();
                } else {
                    if ((((lines) < ((((2 as i32)) as u32)))) || (((lines) > ((((256 as i32)) as u32))))) {
                        __drm_err(((b"Invalid CFG1 - C%u Lines %u\0".as_ptr()) as *const u8), i, lines);
                        return ((22 as i32)).wrapping_neg();
                    } else {
                        if ((((w) < ((((2 as i32)) as u32)))) || (((w) > ((((512 as i32)) as u32))))) {
                            __drm_err(((b"Invalid CFG1 - C%u W %u\0".as_ptr()) as *const u8), i, w);
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
            j = (0 as u32);
            limit = ((w) >> (((1 as i32)) as u32));
            {
                j = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (lines))) { break '__kf_loop_3; }
                    let mut o1: u32 = (((*((((&raw mut (*(spr_payload)).cfg2)) as *mut u16)).wrapping_offset((((cfg_1_start).wrapping_add(((j).wrapping_mul((((2 as i32)) as u32)))))) as isize))) as u32);
                    let mut o2: u32 = (((*((((&raw mut (*(spr_payload)).cfg2)) as *mut u16)).wrapping_offset((((((cfg_1_start).wrapping_add(((j).wrapping_mul((((2 as i32)) as u32)))))).wrapping_add((((1 as i32)) as u32)))) as isize))) as u32);
                    if ((o1) > (limit)) {
                        __drm_err(((b"Invalid CFG2 - C%u L%u, o1 exceeds limits\0".as_ptr()) as *const u8), i, j);
                        return ((22 as i32)).wrapping_neg();
                    } else {
                        if ((o2) < (limit)) {
                            __drm_err(((b"Invalid CFG2 - C%u L%u, o2 should exceeds limits\0".as_ptr()) as *const u8), i, j);
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_spr_read_opr_value(mut ctx: *mut sde_hw_dspp, mut opr_value: *mut u32) -> i32 {
    let mut reg_off: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || ((!(!(opr_value).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    reg_off = ((((*((*((*(ctx)).cap)).sblk)).spr).base).wrapping_add((((120 as i32)) as u32)));
    (*(opr_value)) = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), reg_off)) as u32);
    return (0 as i32);
}

// source line 913
unsafe extern "C" fn ucsc_setup_int2fp_fp2int(mut ctx: *mut sde_hw_pipe, mut index: u32) {
    let mut ucsc_base: u32 = 0 as u32;
    let mut ucsc: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || (((index) == ((((3 as i32)) as u32))))) {
        __drm_err(((b"invalid parameter\tctx: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, index);
        return;
    }
    if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
        ucsc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
    } else {
        ucsc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
    }
    ucsc = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ucsc_base)) as u32);
    if (((ucsc) & ((((23 as i32)) as u32)))) != 0 {
        if ((((ucsc) & ((((3145728 as i32)) as u32)))) == ((((3145728 as i32)) as u32))) {
            return;
        }
        { let __old = ucsc; let __nv = (__old | ((((3145728 as u64)) as u32))); ucsc = __nv; __nv };
    } else {
        { let __old = ucsc; let __nv = (__old & ((((!((3145728 as u64)))) as u32))); ucsc = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ucsc_base, ucsc, ((b"ucsc_base\0".as_ptr()) as *const u8));
}

// source line 940
unsafe extern "C" fn sde_setup_ucsc_cscv1_common(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut ucsc_csc: *mut drm_msm_fp16_csc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_fp16_csc);
    let mut csc_base: u32 = 0 as u32;
    let mut csc: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    '__lbl_write_base: {
        hw_cfg = ((data) as *mut sde_hw_cp_cfg);
        offset = (0 as u32);
        if (((((!(!(ctx).is_null()))) || ((!(!(data).is_null()))))) || (((index) == ((((3 as i32)) as u32))))) {
            __drm_err(((b"invalid parameter\tctx: %pK\tdata: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, data, index);
            return;
        }
        if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
            csc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
        } else {
            csc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_csc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
        }
        if (!((csc_base) != 0)) {
            __drm_err(((b"invalid offset for UCSC CSC CP block\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index);
            return;
        }
        ucsc_csc = (((*(hw_cfg)).payload) as *mut drm_msm_fp16_csc);
        if (!(!(ucsc_csc).is_null())) {
            break '__lbl_write_base;
        }
        if (((((((*(hw_cfg)).len) as u64)) != ((96u64)))) || ((!(!((*(hw_cfg)).payload).is_null())))) {
            __drm_err(((b"invalid hw_cfg payload\tpipe: %d\tindex: %d\tlen: %d\tpayload: %pK\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index, (*(hw_cfg)).len, (*(hw_cfg)).payload);
            return;
        }
        if (((*(ucsc_csc)).cfg_param_0_len) != ((((12 as i32)) as u32))) {
            __drm_err(((b"invalid param 0 length! Got: %d\tExpected: %d\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ucsc_csc)).cfg_param_0_len, (12 as i32), (*(ctx)).idx, index);
            return;
        } else {
            if (((*(ucsc_csc)).cfg_param_1_len) != ((((8 as i32)) as u32))) {
                __drm_err(((b"invalid param 1 length! Got: %d\tExpected: %d\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ucsc_csc)).cfg_param_1_len, (8 as i32), (*(ctx)).idx, index);
                return;
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ({ let __a: u32 = (*(ucsc_csc)).cfg_param_0_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
                csc = (((*((((&raw mut (*(ucsc_csc)).cfg_param_0)) as *mut u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(i))) as isize))) & ((((65535 as i32)) as u32)));
                { let __old = csc; let __nv = (__old | ((((((*((((&raw mut (*(ucsc_csc)).cfg_param_0)) as *mut u32)).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32)))); csc = __nv; __nv };
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((csc_base).wrapping_add(offset)), csc, ((b"csc_base + offset\0".as_ptr()) as *const u8));
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ({ let __a: u32 = (*(ucsc_csc)).cfg_param_1_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
                csc = (((*((((&raw mut (*(ucsc_csc)).cfg_param_1)) as *mut u32)).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(i))) as isize))) & ((((65535 as i32)) as u32)));
                { let __old = csc; let __nv = (__old | ((((((*((((&raw mut (*(ucsc_csc)).cfg_param_1)) as *mut u32)).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32)))); csc = __nv; __nv };
                sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), ((csc_base).wrapping_add(offset)), csc, ((b"csc_base + offset\0".as_ptr()) as *const u8));
            }
        }
    } // label: write_base
    csc = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), csc_base)) as u32);
    if !(ucsc_csc).is_null() {
        { let __old = csc; let __nv = (__old | ((((4 as u64)) as u32))); csc = __nv; __nv };
    } else {
        { let __old = csc; let __nv = (__old & ((((!((4 as u64)))) as u32))); csc = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), csc_base, csc, ((b"csc_base\0".as_ptr()) as *const u8));
}

// source line 1010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ucsc_cscv1_1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    sde_setup_ucsc_cscv1_common(ctx, index, data);
    ucsc_setup_int2fp_fp2int(ctx, index);
}

// source line 1017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ucsc_cscv1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    sde_setup_ucsc_cscv1_common(ctx, index, data);
}

// source line 1023
unsafe extern "C" fn sde_setup_ucsc_gcv1_common(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut ucsc_gc: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut gc_base: u32 = 0 as u32;
    let mut gc: u32 = 0 as u32;
    '__lbl_reset_gc: {
        hw_cfg = ((data) as *mut sde_hw_cp_cfg);
        if (((((!(!(ctx).is_null()))) || ((!(!(data).is_null()))))) || (((index) == ((((3 as i32)) as u32))))) {
            __drm_err(((b"invalid parameter\tctx: %pK\tdata: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, data, index);
            return;
        }
        if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
            gc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
        } else {
            gc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_gc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
        }
        if (!((gc_base) != 0)) {
            __drm_err(((b"invalid offset for UCSC GC CP block\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index);
            return;
        }
        ucsc_gc = (((*(hw_cfg)).payload) as *mut i32);
        if (((!(!(ucsc_gc).is_null()))) || ((((((*(hw_cfg)).len) as u64)) != ((4u64))))) {
            __drm_err(((b"invalid hw_cfg payload\tpipe: %d\tindex: %d\tlen: %d\tpayload: %pK\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index, (*(hw_cfg)).len, ucsc_gc);
            return;
        }
        gc = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), gc_base)) as u32);
        { let __old = gc; let __nv = (__old & ((((!((248 as i32)))) as u32))); gc = __nv; __nv };
        if (((*(ucsc_gc))) == ((0 as i32))) {
            break '__lbl_reset_gc;
        }
        if ((!(ucsc_gc).is_null()) && (((*(ucsc_gc))) != 0)) {
            { let __old = gc; let __nv = (__old | ((((16 as u64)) as u32))); gc = __nv; __nv };
            match (((*(ucsc_gc))) as i128) {
                1 => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    { let __old = gc; let __nv = (__old | ((((32 as u64)) as u32))); gc = __nv; __nv };
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    { let __old = gc; let __nv = (__old | ((((64 as u64)) as u32))); gc = __nv; __nv };
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    { let __old = gc; let __nv = (__old | ((((96 as u64)) as u32))); gc = __nv; __nv };
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    __drm_err(((b"Invalid UCSC GC mode \tmode: %d\n\0".as_ptr()) as *const u8), (*(ucsc_gc)));
                    return;
                },
            }
        }
    } // label: reset_gc
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), gc_base, gc, ((b"gc_base\0".as_ptr()) as *const u8));
}

// source line 1087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ucsc_gcv1_1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    sde_setup_ucsc_gcv1_common(ctx, index, data);
    ucsc_setup_int2fp_fp2int(ctx, index);
}

// source line 1094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ucsc_gcv1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    sde_setup_ucsc_gcv1_common(ctx, index, data);
}

// source line 1100
unsafe extern "C" fn sde_setup_ucsc_igcv1_common(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cp_cfg);
    let mut ucsc_igc: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut igc_base: u32 = 0 as u32;
    let mut igc: u32 = 0 as u32;
    '__lbl_reset_igc: {
        hw_cfg = ((data) as *mut sde_hw_cp_cfg);
        if (((((!(!(ctx).is_null()))) || ((!(!(data).is_null()))))) || (((index) == ((((3 as i32)) as u32))))) {
            __drm_err(((b"invalid parameter\tctx: %pK\tdata: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, data, index);
            return;
        }
        if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
            igc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
        } else {
            igc_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_igc_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
        }
        if (!((igc_base) != 0)) {
            __drm_err(((b"invalid offset for UCSC GC CP block\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index);
            return;
        }
        ucsc_igc = (((*(hw_cfg)).payload) as *mut i32);
        if (((!(!(ucsc_igc).is_null()))) || ((((((*(hw_cfg)).len) as u64)) != ((4u64))))) {
            __drm_err(((b"invalid hw_cfg payload\tpipe: %d\tindex: %d\tlen: %d\tpayload: %pK\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index, (*(hw_cfg)).len, ucsc_igc);
            return;
        }
        igc = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), igc_base)) as u32);
        { let __old = igc; let __nv = (__old & ((((!((1794 as i32)))) as u32))); igc = __nv; __nv };
        if (((*(ucsc_igc))) == ((0 as i32))) {
            break '__lbl_reset_igc;
        }
        if ((!(ucsc_igc).is_null()) && (((*(ucsc_igc))) != 0)) {
            { let __old = igc; let __nv = (__old | ((((2 as u64)) as u32))); igc = __nv; __nv };
            match (((*(ucsc_igc))) as i128) {
                1 => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    { let __old = igc; let __nv = (__old | ((((256 as u64)) as u32))); igc = __nv; __nv };
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    { let __old = igc; let __nv = (__old | ((((512 as u64)) as u32))); igc = __nv; __nv };
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    { let __old = igc; let __nv = (__old | ((((768 as u64)) as u32))); igc = __nv; __nv };
                    break '__kf_sw_1;
                },
                5 => '__kf_sw_1: {
                    { let __old = igc; let __nv = (__old | ((((1024 as u64)) as u32))); igc = __nv; __nv };
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    __drm_err(((b"Invalid UCSC IGC mode \tmode: %d\n\0".as_ptr()) as *const u8), (*(ucsc_igc)));
                    return;
                },
            }
        }
    } // label: reset_igc
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), igc_base, igc, ((b"igc_base\0".as_ptr()) as *const u8));
}

// source line 1167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ucsc_igcv1_1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    sde_setup_ucsc_igcv1_common(ctx, index, data);
    ucsc_setup_int2fp_fp2int(ctx, index);
}

// source line 1174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ucsc_igcv1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    sde_setup_ucsc_igcv1_common(ctx, index, data);
}

// source line 1180
unsafe extern "C" fn sde_setup_ucsc_unmultv1_common(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((data) as *mut sde_hw_cp_cfg);
    let mut ucsc_unmult: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    let mut unmult_base: u32 = 0 as u32;
    let mut unmult: u32 = 0 as u32;
    if (((((!(!(ctx).is_null()))) || ((!(!(data).is_null()))))) || (((index) == ((((3 as i32)) as u32))))) {
        __drm_err(((b"invalid parameter\tctx: %pK\tdata: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, data, index);
        return;
    } else {
        if (((((((*(hw_cfg)).len) as u64)) != ((1u64)))) || ((!(!((*(hw_cfg)).payload).is_null())))) {
            __drm_err(((b"invalid hw_cfg payload\tpipe: %d\tindex: %d\tlen: %d\tpayload: %pK\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index, (*(hw_cfg)).len, (*(hw_cfg)).payload);
            return;
        }
    }
    if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
        unmult_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
    } else {
        unmult_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_unmult_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
    }
    if (!((unmult_base) != 0)) {
        __drm_err(((b"invalid offset for UCSC UNMULT CP block\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index);
        return;
    }
    unmult = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), unmult_base)) as u32);
    ucsc_unmult = (((*(hw_cfg)).payload) as *mut bool);
    if ((!(ucsc_unmult).is_null()) && (((((*(ucsc_unmult))) as i32)) != 0)) {
        { let __old = unmult; let __nv = (__old | ((((262145 as u64)) as u32))); unmult = __nv; __nv };
    } else {
        { let __old = unmult; let __nv = (__old & ((((!((262145 as u64)))) as u32))); unmult = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), unmult_base, unmult, ((b"unmult_base\0".as_ptr()) as *const u8));
}

// source line 1219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ucsc_unmultv1_1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    sde_setup_ucsc_unmultv1_common(ctx, index, data);
    ucsc_setup_int2fp_fp2int(ctx, index);
}

// source line 1226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ucsc_unmultv1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    sde_setup_ucsc_unmultv1_common(ctx, index, data);
}

// source line 1232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_setup_ucsc_alpha_ditherv1(mut ctx: *mut sde_hw_pipe, mut index: u32, mut data: *mut core::ffi::c_void) {
    let mut hw_cfg: *mut sde_hw_cp_cfg = ((data) as *mut sde_hw_cp_cfg);
    let mut ucsc_alpha_dither: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    let mut alpha_dither_base: u32 = 0 as u32;
    let mut alpha_dither: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || (((index) == ((((3 as i32)) as u32))))) {
        __drm_err(((b"invalid parameter\tctx: %pK\tindex: %d\n\0".as_ptr()) as *const u8), ctx, index);
        return;
    } else {
        if (((((((*(hw_cfg)).len) as u64)) != ((1u64)))) || ((!(!((*(hw_cfg)).payload).is_null())))) {
            __drm_err(((b"invalid hw_cfg payload\tpipe: %d\tindex: %d\tlen: %d\tpayload: %pK\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index, (*(hw_cfg)).len, (*(hw_cfg)).payload);
            return;
        }
    }
    if ((((index) == ((0 as u32)))) || (((index) == ((((1 as i32)) as u32))))) {
        alpha_dither_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_alpha_dither_blk)) as *mut sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).base;
    } else {
        alpha_dither_base = ((*((((&raw mut (*((*((*(ctx)).cap)).sblk)).ucsc_alpha_dither_blk)) as *mut sde_pp_blk)).wrapping_offset(((1 as i32)) as isize))).base;
    }
    if (!((alpha_dither_base) != 0)) {
        __drm_err(((b"invalid offset for UCSC ALPHA DITHER CP block\tpipe: %d\tindex: %d\n\0".as_ptr()) as *const u8), (*(ctx)).idx, index);
        return;
    }
    alpha_dither = ((sde_reg_read((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), alpha_dither_base)) as u32);
    ucsc_alpha_dither = (((*(hw_cfg)).payload) as *mut bool);
    if ((!(ucsc_alpha_dither).is_null()) && (((((*(ucsc_alpha_dither))) as i32)) != 0)) {
        { let __old = alpha_dither; let __nv = (__old | ((((131072 as u64)) as u32))); alpha_dither = __nv; __nv };
    } else {
        { let __old = alpha_dither; let __nv = (__old & ((((!((131072 as u64)))) as u32))); alpha_dither = __nv; __nv };
    }
    sde_reg_write((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), alpha_dither_base, alpha_dither, ((b"alpha_dither_base\0".as_ptr()) as *const u8));
}

// source line 1271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_validate_ltm_roiv1_3(mut ctx: *mut sde_hw_dspp, mut cfg: *mut core::ffi::c_void) -> i32 {
    let mut ltm_cfg: *mut sde_hw_cp_cfg = ((cfg) as *mut sde_hw_cp_cfg);
    let mut __loc_ltm_init: *mut drm_msm_ltm_cfg_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ltm_cfg_param);
    let mut expected_len: u64 = (24u64);
    let mut a1: u32 = 0 as u32;
    let mut a2: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || ((!(!(cfg).is_null())))) {
        __drm_err(((b"invalid parameter\tctx: %pK\tcfg: %pK\n\0".as_ptr()) as *const u8), ctx, cfg);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ltm_cfg)).payload).is_null())) {
        return (0 as i32);
    }
    if (((((*(ltm_cfg)).len) as u64)) != (expected_len)) {
        __drm_err(((b"invalid ltm_cfg payload\tdspp: %d\tlen: %u\tpayload: %pK\n\0".as_ptr()) as *const u8), (*(ctx)).idx, (*(ltm_cfg)).len, (*(ltm_cfg)).payload);
        return ((22 as i32)).wrapping_neg();
    }
    __loc_ltm_init = (((*(ltm_cfg)).payload) as *mut drm_msm_ltm_cfg_param);
    a1 = (((((*(__loc_ltm_init)).cfg_param_05) >> (((16 as i32)) as u32))) & ((((511 as i32)) as u32)));
    a2 = (((*(__loc_ltm_init)).cfg_param_05) & ((((511 as i32)) as u32)));
    if ((((a1).wrapping_add(a2))) > ((((256 as i32)) as u32))) {
        { {
}
_printk(((b"\x016[drm] cfg_param_05 exceeds expected limits\n\0".as_ptr()) as *const u8)) };
    }
    a1 = (((((*(__loc_ltm_init)).cfg_param_06) >> (((16 as i32)) as u32))) & ((((511 as i32)) as u32)));
    a2 = (((*(__loc_ltm_init)).cfg_param_06) & ((((511 as i32)) as u32)));
    if ((((a1).wrapping_add(a2))) > ((((256 as i32)) as u32))) {
        { {
}
_printk(((b"\x016[drm] cfg_param_06 exceeds expected limits\n\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

