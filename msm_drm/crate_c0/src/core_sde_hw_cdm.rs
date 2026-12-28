// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_cdm
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_cdm.c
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
    pub static mut cosite_h_coeff: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((22 as i32)) as u32);
__init[1] = (((460 as i32)) as u32);
__init[2] = (((16777374 as i32)) as u32);
__init } };
    pub static mut offsite_h_coeff: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((720901 as i32)) as u32);
__init[1] = (((31130091 as i32)) as u32);
__init[2] = (((14942278 as i32)) as u32);
__init } };
    pub static mut cosite_v_coeff: [u32; 1] = unsafe { { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((524292 as i32)) as u32);
__init } };
    pub static mut offsite_v_coeff: [u32; 1] = unsafe { { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((393218 as i32)) as u32);
__init } };
    pub static mut rgb2yuv_cfg: sde_csc_cfg = unsafe { { let mut __init: sde_csc_cfg = core::mem::zeroed();
__init.csc_mv[0] = (((131 as i32)) as u32);
__init.csc_mv[1] = (((258 as i32)) as u32);
__init.csc_mv[2] = (((50 as i32)) as u32);
__init.csc_mv[3] = (((8117 as i32)) as u32);
__init.csc_mv[4] = (((8044 as i32)) as u32);
__init.csc_mv[5] = (((225 as i32)) as u32);
__init.csc_mv[6] = (((225 as i32)) as u32);
__init.csc_mv[7] = (((8005 as i32)) as u32);
__init.csc_mv[8] = (((8156 as i32)) as u32);
__init.csc_pre_bv[0] = (0 as u32);
__init.csc_pre_bv[1] = (0 as u32);
__init.csc_pre_bv[2] = (0 as u32);
__init.csc_post_bv[0] = (((64 as i32)) as u32);
__init.csc_post_bv[1] = (((512 as i32)) as u32);
__init.csc_post_bv[2] = (((512 as i32)) as u32);
__init.csc_pre_lv[0] = (0 as u32);
__init.csc_pre_lv[1] = (((1023 as i32)) as u32);
__init.csc_pre_lv[2] = (0 as u32);
__init.csc_pre_lv[3] = (((1023 as i32)) as u32);
__init.csc_pre_lv[4] = (0 as u32);
__init.csc_pre_lv[5] = (((1023 as i32)) as u32);
__init.csc_post_lv[0] = (((64 as i32)) as u32);
__init.csc_post_lv[1] = (((940 as i32)) as u32);
__init.csc_post_lv[2] = (((64 as i32)) as u32);
__init.csc_post_lv[3] = (((960 as i32)) as u32);
__init.csc_post_lv[4] = (((64 as i32)) as u32);
__init.csc_post_lv[5] = (((960 as i32)) as u32);
__init } };
}
use __globals::cosite_h_coeff;
use __globals::offsite_h_coeff;
use __globals::cosite_v_coeff;
use __globals::offsite_v_coeff;
use __globals::rgb2yuv_cfg;

// source line 68
unsafe extern "C" fn _cdm_offset(mut cdm: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_cdm_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).cdm_count))) { break '__kf_loop_1; }
            if ((cdm) == (((*((((&raw mut (*(m)).cdm)) as *mut sde_cdm_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).cdm)) as *mut sde_cdm_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).cdm)) as *mut sde_cdm_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((2 as i32)) as u32);
                return (((((((&raw mut (*(m)).cdm)) as *mut sde_cdm_cfg)).wrapping_offset((i) as isize))) as *mut sde_cdm_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_cdm_cfg);
}

// source line 89
unsafe extern "C" fn sde_hw_cdm_setup_csc_10bit(mut ctx: *mut sde_hw_cdm, mut data: *mut sde_csc_cfg) -> i32 {
    sde_hw_csc_setup((((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map), (((4 as i32)) as u32), data, ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 97
unsafe extern "C" fn sde_hw_cdm_setup_cdwn(mut ctx: *mut sde_hw_cdm, mut cfg: *mut sde_hw_cdm_cfg) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut opmode: u32 = (0 as u32);
    let mut out_size: u32 = (0 as u32);
    if (((*(cfg)).output_bit_depth) == ((((1 as i32)) as u32))) {
        { let __old = opmode; let __nv = (__old & ((((!((128 as u64)))) as u32))); opmode = __nv; __nv };
    } else {
        { let __old = opmode; let __nv = (__old | ((((128 as u64)) as u32))); opmode = __nv; __nv };
    }
    { let __old = opmode; let __nv = (__old | ((((2 as u64)) as u32))); opmode = __nv; __nv };
    match (((*(cfg)).h_cdwn_type) as i128) {
        0 => '__kf_sw_1: {
            { let __old = opmode; let __nv = (__old & ((((!((24 as i32)))) as u32))); opmode = __nv; __nv };
            { let __old = opmode; let __nv = (__old & ((((!((2 as u64)))) as u32))); opmode = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __old = opmode; let __nv = (__old & ((((!((24 as i32)))) as u32))); opmode = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __old = opmode; let __nv = (__old & ((((!((24 as i32)))) as u32))); opmode = __nv; __nv };
            { let __old = opmode; let __nv = (__old | ((((8 as i32)) as u32))); opmode = __nv; __nv };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { let __old = opmode; let __nv = (__old & ((((!((24 as i32)))) as u32))); opmode = __nv; __nv };
            { let __old = opmode; let __nv = (__old | ((((16 as i32)) as u32))); opmode = __nv; __nv };
            sde_reg_write(c, (((272 as i32)) as u32), (*((((&raw mut (cosite_h_coeff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"CDM_CDWN2_COEFF_COSITE_H_0\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((276 as i32)) as u32), (*((((&raw mut (cosite_h_coeff))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"CDM_CDWN2_COEFF_COSITE_H_1\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((280 as i32)) as u32), (*((((&raw mut (cosite_h_coeff))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"CDM_CDWN2_COEFF_COSITE_H_2\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { let __old = opmode; let __nv = (__old & ((((!((24 as i32)))) as u32))); opmode = __nv; __nv };
            { let __old = opmode; let __nv = (__old | ((((24 as i32)) as u32))); opmode = __nv; __nv };
            sde_reg_write(c, (((284 as i32)) as u32), (*((((&raw mut (offsite_h_coeff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"CDM_CDWN2_COEFF_OFFSITE_H_0\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((288 as i32)) as u32), (*((((&raw mut (offsite_h_coeff))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"CDM_CDWN2_COEFF_OFFSITE_H_1\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((292 as i32)) as u32), (*((((&raw mut (offsite_h_coeff))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"CDM_CDWN2_COEFF_OFFSITE_H_2\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s invalid horz down sampling type\n\0".as_ptr()) as *const u8), ((b"sde_hw_cdm_setup_cdwn\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    { let __old = opmode; let __nv = (__old | ((((4 as u64)) as u32))); opmode = __nv; __nv };
    match (((*(cfg)).v_cdwn_type) as i128) {
        0 => '__kf_sw_2: {
            { let __old = opmode; let __nv = (__old & ((((!((96 as i32)))) as u32))); opmode = __nv; __nv };
            { let __old = opmode; let __nv = (__old & ((((!((4 as u64)))) as u32))); opmode = __nv; __nv };
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            { let __old = opmode; let __nv = (__old & ((((!((96 as i32)))) as u32))); opmode = __nv; __nv };
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            { let __old = opmode; let __nv = (__old & ((((!((96 as i32)))) as u32))); opmode = __nv; __nv };
            { let __old = opmode; let __nv = (__old | ((((32 as i32)) as u32))); opmode = __nv; __nv };
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            { let __old = opmode; let __nv = (__old & ((((!((96 as i32)))) as u32))); opmode = __nv; __nv };
            { let __old = opmode; let __nv = (__old | ((((64 as i32)) as u32))); opmode = __nv; __nv };
            sde_reg_write(c, (((296 as i32)) as u32), (*((((&raw mut (cosite_v_coeff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"CDM_CDWN2_COEFF_COSITE_V\0".as_ptr()) as *const u8));
            break '__kf_sw_2;
        },
        4 => '__kf_sw_2: {
            { let __old = opmode; let __nv = (__old & ((((!((96 as i32)))) as u32))); opmode = __nv; __nv };
            { let __old = opmode; let __nv = (__old | ((((96 as i32)) as u32))); opmode = __nv; __nv };
            sde_reg_write(c, (((300 as i32)) as u32), (*((((&raw mut (offsite_v_coeff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"CDM_CDWN2_COEFF_OFFSITE_V\0".as_ptr()) as *const u8));
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    if ((((*(cfg)).v_cdwn_type) != 0) || (((*(cfg)).h_cdwn_type) != 0)) {
        { let __old = opmode; let __nv = (__old | ((((1 as u64)) as u32))); opmode = __nv; __nv };
    } else {
        { let __old = opmode; let __nv = (__old & ((((!((1 as u64)))) as u32))); opmode = __nv; __nv };
    }
    out_size = (((((*(cfg)).output_width) & ((((65535 as i32)) as u32)))) | ((((((*(cfg)).output_height) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))));
    sde_reg_write(c, (((304 as i32)) as u32), out_size, ((b"CDM_CDWN2_OUT_SIZE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((256 as i32)) as u32), opmode, ((b"CDM_CDWN2_OP_MODE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((260 as i32)) as u32), (((67043328 as i32)) as u32), ((b"CDM_CDWN2_CLAMP_OUT\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_cdm_enable(mut ctx: *mut sde_hw_cdm, mut cdm: *mut sde_hw_cdm_cfg) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut cdm_cfg: cdm_output_cfg = { let mut __init: cdm_output_cfg = core::mem::zeroed();
__init.wb_en = ((0 as i32)) != 0;
__init };
    let mut opmode: u32 = (0 as u32);
    let mut csc: u32 = (0 as u32);
    if (((!(!(ctx).is_null()))) || ((!(!(cdm).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    fmt = (*(cdm)).output_fmt;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cdm)).output_type) == ((0 as u32))) {
        if (((*(fmt)).chroma_sample) != ((((2 as i32)) as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
        opmode = (((1 as u64)) as u32);
        { let __old = opmode; let __nv = (__old | ((((*(fmt)).chroma_sample) << (((1 as i32)) as u32)))); opmode = __nv; __nv };
        (cdm_cfg).intf_en = ((1 as i32)) != 0;
    } else {
        opmode = (0 as u32);
        (cdm_cfg).wb_en = ((1 as i32)) != 0;
    }
    { let __old = csc; let __nv = (__old | ((((4 as u64)) as u32))); csc = __nv; __nv };
    { let __old = csc; let __nv = (__old & ((((!((2 as u64)))) as u32))); csc = __nv; __nv };
    { let __old = csc; let __nv = (__old | ((((1 as u64)) as u32))); csc = __nv; __nv };
    if ((!(ctx).is_null()) && ((((*(ctx)).ops).bind_pingpong_blk).is_some())) {
        ((((*(ctx)).ops).bind_pingpong_blk).unwrap_unchecked())(ctx, ((1 as i32)) != 0, (((*(cdm)).pp_id) as u32));
    } else {
        if ((!((*(ctx)).hw_mdp).is_null()) && ((((*((*(ctx)).hw_mdp)).ops).setup_cdm_output).is_some())) {
            ((((*((*(ctx)).hw_mdp)).ops).setup_cdm_output).unwrap_unchecked())((*(ctx)).hw_mdp, (((&raw mut (cdm_cfg))) as *mut cdm_output_cfg));
        }
    }
    sde_reg_write(c, (0 as u32), csc, ((b"CDM_CSC_10_OPMODE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((512 as i32)) as u32), opmode, ((b"CDM_HDMI_PACK_OP_MODE\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_cdm_disable(mut ctx: *mut sde_hw_cdm) {
    let mut cdm_cfg: cdm_output_cfg = { let mut __init: cdm_output_cfg = core::mem::zeroed();
__init.wb_en = ((0 as i32)) != 0;
__init };
    if (!(!(ctx).is_null())) {
        return;
    }
    if ((!(ctx).is_null()) && ((((*(ctx)).ops).bind_pingpong_blk).is_some())) {
        ((((*(ctx)).ops).bind_pingpong_blk).unwrap_unchecked())(ctx, ((0 as i32)) != 0, (0 as u32));
    } else {
        if ((!((*(ctx)).hw_mdp).is_null()) && ((((*((*(ctx)).hw_mdp)).ops).setup_cdm_output).is_some())) {
            ((((*((*(ctx)).hw_mdp)).ops).setup_cdm_output).unwrap_unchecked())((*(ctx)).hw_mdp, (((&raw mut (cdm_cfg))) as *mut cdm_output_cfg));
        }
    }
}

// source line 271
unsafe extern "C" fn sde_hw_cdm_bind_pingpong_blk(mut ctx: *mut sde_hw_cdm, mut enable: bool, mut pp: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut mux_cfg: i32 = (15 as i32);
    if (((!(!(ctx).is_null()))) || ((((((enable) as i32)) != 0) && (((((pp) < ((((1 as i32)) as u32)))) || (((pp) >= ((((14 as i32)) as u32))))))))) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if enable {
        mux_cfg = ((((((pp).wrapping_sub((((1 as i32)) as u32)))) & ((((7 as i32)) as u32)))) as i32);
    }
    sde_reg_write(c, (((548 as i32)) as u32), ((mux_cfg) as u32), ((b"CDM_MUX\0".as_ptr()) as *const u8));
}

// source line 291
unsafe extern "C" fn _setup_cdm_ops(mut ops: *mut sde_hw_cdm_ops, mut features: u64) {
    (*(ops)).setup_csc_data = Some(sde_hw_cdm_setup_csc_10bit);
    (*(ops)).setup_cdwn = Some(sde_hw_cdm_setup_cdwn);
    (*(ops)).enable = Some(sde_hw_cdm_enable);
    (*(ops)).disable = Some(sde_hw_cdm_disable);
    if (((features) & ((2 as u64)))) != 0 {
        (*(ops)).bind_pingpong_blk = Some(sde_hw_cdm_bind_pingpong_blk);
    }
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_cdm_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg, mut hw_mdp: *mut sde_hw_mdp) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_cdm);
    let mut cfg: *mut sde_cdm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cdm_cfg);
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((96u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((96u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_cdm);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _cdm_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    (*(c)).idx = idx;
    (*(c)).caps = ((cfg) as *const sde_cdm_cfg);
    _setup_cdm_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_cdm_ops), (*((*(c)).caps)).features);
    (*(c)).hw_mdp = hw_mdp;
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    if (!((*(m)).trusted_vm_env)) {
        sde_hw_cdm_setup_csc_10bit(c, (((&raw mut (rgb2yuv_cfg))) as *mut sde_csc_cfg));
    }
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_cdm_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_cdm(hw)) as *const core::ffi::c_void));
    }
}

