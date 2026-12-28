// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_dnsc_blur
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_dnsc_blur.c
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

// source line 43
unsafe extern "C" fn _dnsc_blur_offset(mut idx: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_dnsc_blur_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).dnsc_blur_count))) { break '__kf_loop_1; }
            if ((idx) == (((*((((&raw mut (*(m)).dnsc_blur)) as *mut sde_dnsc_blur_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).dnsc_blur)) as *mut sde_dnsc_blur_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).dnsc_blur)) as *mut sde_dnsc_blur_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((262144 as i32)) as u32);
                return (((((((&raw mut (*(m)).dnsc_blur)) as *mut sde_dnsc_blur_cfg)).wrapping_offset((i) as isize))) as *mut sde_dnsc_blur_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_dnsc_blur_cfg);
}

// source line 62
#[inline(always)]
unsafe extern "C" fn _dnsc_blur_subblk_offset(mut hw_dnsc_blur: *mut sde_hw_dnsc_blur, mut s_id: i32, mut base: *mut u32) -> i32 {
    let mut sblk: *const sde_dnsc_blur_sub_blks = (((*((*(hw_dnsc_blur)).caps)).sblk) as *const sde_dnsc_blur_sub_blks);
    match ((s_id) as i128) {
        0 => '__kf_sw_1: {
            (*(base)) = ((*(sblk)).gaus_lut).base;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(base)) = ((*(sblk)).dither).base;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 83
unsafe extern "C" fn _sde_hw_dnsc_blur_gaus_lut_setup(mut hw_dnsc_blur: *mut sde_hw_dnsc_blur, mut cfg: *mut sde_drm_dnsc_blur_cfg, mut lut_sel: u32) {
    let mut hw: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_dnsc_blur)).hw)) as *mut sde_hw_blk_reg_map);
    let mut lut_off: u32 = 0 as u32;
    let mut base: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (_dnsc_blur_subblk_offset(hw_dnsc_blur, (0 as i32), (((&raw mut (base))) as *mut u32))) != 0 {
        return;
    }
    sde_reg_write(hw, (((32 as i32)) as u32), lut_sel, ((b"DNSC_BLUR_GAUS_COEF_LUT_SEL\0".as_ptr()) as *const u8));
    if ((((*(cfg)).flags_h) & ((((1 as i32)) as u32)))) != 0 {
        lut_off = (((if (lut_sel) != 0 { (512 as i32) } else { (0 as i32) })) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
                sde_reg_write(hw, ((((lut_off).wrapping_add(((((i).wrapping_mul((4 as i32)))) as u32)))).wrapping_add(base)), (*((((&raw mut (*(cfg)).coef_hori)) as *mut u32)).wrapping_offset((i) as isize)), ((b"lut_off + (i * 0x4) + base\0".as_ptr()) as *const u8));
            }
        }
    }
    if ((((*(cfg)).flags_v) & ((((1 as i32)) as u32)))) != 0 {
        lut_off = (((if (lut_sel) != 0 { (768 as i32) } else { (256 as i32) })) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((64 as i32)))) { break '__kf_loop_2; }
                sde_reg_write(hw, ((((lut_off).wrapping_add(((((i).wrapping_mul((4 as i32)))) as u32)))).wrapping_add(base)), (*((((&raw mut (*(cfg)).coef_vert)) as *mut u32)).wrapping_offset((i) as isize)), ((b"lut_off + (i * 0x4) + base\0".as_ptr()) as *const u8));
            }
        }
    }
}

// source line 108
unsafe extern "C" fn _sde_hw_dnsc_blur_filter_setup(mut hw_dnsc_blur: *mut sde_hw_dnsc_blur, mut cfg: *mut sde_drm_dnsc_blur_cfg, mut lut_sel: u32) {
    let mut hw: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_dnsc_blur)).hw)) as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    if ((((*(cfg)).flags_h) & ((((2 as i32)) as u32)))) != 0 {
        sde_reg_write(hw, (((12 as i32)) as u32), (*(cfg)).phase_init_h, ((b"DNSC_BLUR_PCMN_PHASE_INIT_H\0".as_ptr()) as *const u8));
        sde_reg_write(hw, (((16 as i32)) as u32), (*(cfg)).phase_step_h, ((b"DNSC_BLUR_PCMN_PHASE_STEP_H\0".as_ptr()) as *const u8));
    }
    if ((((*(cfg)).flags_v) & ((((2 as i32)) as u32)))) != 0 {
        sde_reg_write(hw, (((20 as i32)) as u32), (*(cfg)).phase_init_v, ((b"DNSC_BLUR_PCMN_PHASE_INIT_V\0".as_ptr()) as *const u8));
        sde_reg_write(hw, (((24 as i32)) as u32), (*(cfg)).phase_step_v, ((b"DNSC_BLUR_PCMN_PHASE_STEP_V\0".as_ptr()) as *const u8));
    }
    if ((((*(cfg)).flags_h) & ((((1 as i32)) as u32)))) != 0 {
        val = (((((*(cfg)).norm_h) << (((16 as i32)) as u32))) | ((*(cfg)).ratio_h));
        sde_reg_write(hw, (((4 as i32)) as u32), val, ((b"DNSC_BLUR_BLUR_RATIO_H\0".as_ptr()) as *const u8));
    }
    if ((((*(cfg)).flags_v) & ((((1 as i32)) as u32)))) != 0 {
        val = (((((*(cfg)).norm_v) << (((16 as i32)) as u32))) | ((*(cfg)).ratio_v));
        sde_reg_write(hw, (((8 as i32)) as u32), val, ((b"DNSC_BLUR_BLUR_RATIO_V\0".as_ptr()) as *const u8));
    }
    if ((((((*(cfg)).flags_v) | ((*(cfg)).flags_h))) & ((((1 as i32)) as u32)))) != 0 {
        _sde_hw_dnsc_blur_gaus_lut_setup(hw_dnsc_blur, cfg, lut_sel);
    }
}

// source line 140
unsafe extern "C" fn _sde_hw_dnsc_blur_setup(mut hw_dnsc_blur: *mut sde_hw_dnsc_blur, mut cfg: *mut sde_drm_dnsc_blur_cfg, mut lut_sel: u32) {
    let mut hw: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_dnsc_blur)).hw)) as *mut sde_hw_blk_reg_map);
    let mut opmode: u32 = (0 as u32);
    if (((!(!(cfg).is_null()))) || ((!(((((*(cfg)).flags) & ((((1 as i32)) as u64)))) != 0)))) {
        sde_reg_write(hw, (0 as u32), (0 as u32), ((b"DNSC_BLUR_OP_MODE\0".as_ptr()) as *const u8));
        return;
    }
    opmode = (((1 as u64)) as u32);
    { let __old = opmode; let __nv = (__old | ((((if ((((*(cfg)).flags) & ((((2 as i32)) as u64)))) != 0 { (65536 as u64) } else { (0 as u64) })) as u32))); opmode = __nv; __nv };
    if ((*(cfg)).flags_h) != 0 {
        { let __old = opmode; let __nv = (__old | ((((2 as u64)) as u32))); opmode = __nv; __nv };
        { let __old = opmode; let __nv = (__old | ((((if ((((*(cfg)).flags_h) & ((((2 as i32)) as u32)))) != 0 { (256 as u64) } else { (0 as u64) })) as u32))); opmode = __nv; __nv };
    }
    if ((*(cfg)).flags_v) != 0 {
        { let __old = opmode; let __nv = (__old | ((((4 as u64)) as u32))); opmode = __nv; __nv };
        { let __old = opmode; let __nv = (__old | ((((if ((((*(cfg)).flags_v) & ((((2 as i32)) as u32)))) != 0 { (4096 as u64) } else { (0 as u64) })) as u32))); opmode = __nv; __nv };
    }
    _sde_hw_dnsc_blur_filter_setup(hw_dnsc_blur, cfg, lut_sel);
    sde_reg_write(hw, (0 as u32), opmode, ((b"DNSC_BLUR_OP_MODE\0".as_ptr()) as *const u8));
    sde_reg_write(hw, (((28 as i32)) as u32), (((((*(cfg)).dst_height) << (((16 as i32)) as u32))) | ((*(cfg)).dst_width)), ((b"DNSC_BLUR_OUT_IMG_SIZE\0".as_ptr()) as *const u8));
    sde_reg_write(hw, (((40 as i32)) as u32), (((((*(cfg)).src_height) << (((16 as i32)) as u32))) | ((*(cfg)).src_width)), ((b"DNSC_BLUR_SRC_IMG_SIZE\0".as_ptr()) as *const u8));
}

// source line 172
unsafe extern "C" fn _sde_hw_dnsc_blur_dither_setup(mut hw_dnsc_blur: *mut sde_hw_dnsc_blur, mut cfg: *mut sde_drm_dnsc_blur_cfg) {
    let mut hw: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_dnsc_blur)).hw)) as *mut sde_hw_blk_reg_map);
    let mut i: i32 = 0 as i32;
    let mut base: u32 = 0 as u32;
    let mut data: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    if (_dnsc_blur_subblk_offset(hw_dnsc_blur, (1 as i32), (((&raw mut (base))) as *mut u32))) != 0 {
        return;
    }
    if (((!(!(cfg).is_null()))) || ((!(((((*(cfg)).flags) & ((((4 as i32)) as u64)))) != 0)))) {
        sde_reg_write(hw, (((0 as u32)).wrapping_add(base)), (0 as u32), ((b"DNSC_BLUR_DITHER_OP_MODE + base\0".as_ptr()) as *const u8));
        return;
    }
    data = (((((((((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(cfg)).c0_bitdepth) as isize))) as u64)) & ((3 as u64)))) | ((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(cfg)).c1_bitdepth) as isize))) as u64)) & ((3 as u64)))) << (((2 as i32)) as u32))))) | ((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(cfg)).c2_bitdepth) as isize))) as u64)) & ((3 as u64)))) << (((4 as i32)) as u32))))) | ((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(cfg)).c3_bitdepth) as isize))) as u64)) & ((3 as u64)))) << (((6 as i32)) as u32))))) | ((((if ((*(cfg)).temporal_en) != 0 { (256 as i32) } else { (0 as i32) })) as u64)))) as u32);
    sde_reg_write(hw, (((((4 as i32)) as u32)).wrapping_add(base)), data, ((b"DNSC_BLUR_DITHER_BITDEPTH + base\0".as_ptr()) as *const u8));
    offset = (((8 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
            if !(((i) < ((13 as i32)))) { break '__kf_loop_1; }
            data = (((((((((((((*((((&raw mut (*(cfg)).dither_matrix)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((15 as u64)))) | ((((((((*((((&raw mut (*(cfg)).dither_matrix)) as *mut u32)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as u64)) & ((15 as u64)))) << (((4 as i32)) as u32))))) | ((((((((*((((&raw mut (*(cfg)).dither_matrix)) as *mut u32)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize))) as u64)) & ((15 as u64)))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut (*(cfg)).dither_matrix)) as *mut u32)).wrapping_offset((((i).wrapping_add((3 as i32)))) as isize))) as u64)) & ((15 as u64)))) << (((12 as i32)) as u32))))) as u32);
            sde_reg_write(hw, ((base).wrapping_add(offset)), data, ((b"base + offset\0".as_ptr()) as *const u8));
            { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
        }
    }
    data = (((1 as u64)) as u32);
    { let __old = data; let __nv = (__old | ((((if ((((*(cfg)).dither_flags) & ((((1 as i32)) as u64)))) != 0 { (16 as u64) } else { (0 as u64) })) as u32))); data = __nv; __nv };
    sde_reg_write(hw, (((0 as u32)).wrapping_add(base)), data, ((b"DNSC_BLUR_DITHER_OP_MODE + base\0".as_ptr()) as *const u8));
}

// source line 210
unsafe extern "C" fn _sde_hw_dnsc_blur_bind_pingpong_blk(mut hw_dnsc_blur: *mut sde_hw_dnsc_blur, mut enable: bool, mut pp: u32, mut cwb: bool) {
    let mut hw: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_dnsc_blur)).hw)) as *mut sde_hw_blk_reg_map);
    let mut mux_cfg: i32 = 0 as i32;
    if (((((enable) as i32)) != 0) && (((((pp) < ((((1 as i32)) as u32)))) || (((pp) >= ((((14 as i32)) as u32))))))) {
        { {
}
_printk(((b"\x013[sde error]invalid args enable:%d pp:%d\n\0".as_ptr()) as *const u8), ((enable) as i32), ((pp).wrapping_sub((((1 as i32)) as u32)))) };
        return;
    }
    if (((((cwb) as i32)) != 0) && (((pp) < ((((9 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde error]invalid pp:%d for cwb\n\0".as_ptr()) as *const u8), ((pp).wrapping_sub((((1 as i32)) as u32)))) };
        return;
    }
    if enable {
        mux_cfg = (((if (((cwb) as i32)) != 0 { (((if ((pp) < ((((11 as i32)) as u32))) { (13 as i32) } else { (11 as i32) })) as u32) } else { ((((pp).wrapping_sub((((1 as i32)) as u32)))) & ((((7 as i32)) as u32))) })) as i32);
    } else {
        mux_cfg = (15 as i32);
    }
    sde_reg_write(hw, (((36 as i32)) as u32), ((mux_cfg) as u32), ((b"DNSC_BLUR_MUX\0".as_ptr()) as *const u8));
}

// source line 234
unsafe extern "C" fn _setup_dnsc_blur_ops(mut ops: *mut sde_hw_dnsc_blur_ops, mut features: u64) {
    (*(ops)).setup_dnsc_blur = Some(_sde_hw_dnsc_blur_setup);
    (*(ops)).setup_dither = Some(_sde_hw_dnsc_blur_dither_setup);
    (*(ops)).bind_pingpong_blk = Some(_sde_hw_dnsc_blur_bind_pingpong_blk);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_dnsc_blur_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_dnsc_blur = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dnsc_blur);
    let mut cfg: *mut sde_dnsc_blur_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dnsc_blur_cfg);
    if (((!(!(addr).is_null()))) || ((!(!(m).is_null())))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_dnsc_blur);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _dnsc_blur_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    (*(c)).idx = idx;
    (*(c)).caps = ((cfg) as *const sde_dnsc_blur_cfg);
    _setup_dnsc_blur_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_dnsc_blur_ops), (*((*(c)).caps)).features);
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    if (((((*((*(cfg)).sblk)).gaus_lut).base) != 0) && ((((*((*(cfg)).sblk)).gaus_lut).len) != 0)) {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut ((*((*(cfg)).sblk)).gaus_lut).name)) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).gaus_lut).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).gaus_lut).base))).wrapping_add(((*((*(cfg)).sblk)).gaus_lut).len)), ((*(c)).hw).xin_id);
    }
    if (((((*((*(cfg)).sblk)).dither).base) != 0) && ((((*((*(cfg)).sblk)).dither).len) != 0)) {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut ((*((*(cfg)).sblk)).dither).name)) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).dither).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).dither).base))).wrapping_add(((*((*(cfg)).sblk)).dither).len)), ((*(c)).hw).xin_id);
    }
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_dnsc_blur_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_dnsc_blur(hw)) as *const core::ffi::c_void));
    }
}

