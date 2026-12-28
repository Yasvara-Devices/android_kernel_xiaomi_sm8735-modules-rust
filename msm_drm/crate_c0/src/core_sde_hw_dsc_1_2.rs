// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_dsc_1_2
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_dsc_1_2.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 62
unsafe extern "C" fn _dsc_calc_ob_max_addr(mut hw_dsc: *mut sde_hw_dsc, mut num_ss: i32) -> i32 {
    let mut idx: u32 = 0 as u32;
    let mut reduced_ob_max: bool = false;
    idx = (*(hw_dsc)).idx;
    reduced_ob_max = ((((*((*(hw_dsc)).caps)).features) & ((32 as u64)))) != 0;
    if (!(((((*((*(hw_dsc)).caps)).features) & ((16 as u64)))) != 0)) {
        if ((num_ss) == ((1 as i32))) {
            return (if (((reduced_ob_max) as i32)) != 0 { (1199 as i32) } else { (2399 as i32) });
        } else {
            if ((num_ss) == ((2 as i32))) {
                return (if (((reduced_ob_max) as i32)) != 0 { (599 as i32) } else { (1199 as i32) });
            }
        }
    } else {
        if ((num_ss) == ((1 as i32))) {
            return (if (((reduced_ob_max) as i32)) != 0 { (599 as i32) } else { (1199 as i32) });
        } else {
            if ((num_ss) == ((2 as i32))) {
                return (if (((reduced_ob_max) as i32)) != 0 { (299 as i32) } else { (599 as i32) });
            }
        }
    }
    return (0 as i32);
}

// source line 84
#[inline(always)]
unsafe extern "C" fn _dsc_subblk_offset(mut hw_dsc: *mut sde_hw_dsc, mut s_id: i32, mut idx: *mut u32) -> i32 {
    let mut sblk: *const sde_dsc_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_dsc_sub_blks);
    if (!(!(hw_dsc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sblk = (((*((*(hw_dsc)).caps)).sblk) as *const sde_dsc_sub_blks);
    match ((s_id) as i128) {
        6 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).enc).base;
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(idx)) = ((*(sblk)).ctl).base;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 108
unsafe extern "C" fn sde_hw_dsc_disable(mut hw_dsc: *mut sde_hw_dsc) {
    let mut dsc_c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut idx: u32 = 0 as u32;
    if (!(!(hw_dsc).is_null())) {
        return;
    }
    if (_dsc_subblk_offset(hw_dsc, (7 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    dsc_c = (((&raw mut (*(hw_dsc)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(dsc_c, (((((4 as i32)) as u32)).wrapping_add(idx)), (0 as u32), ((b"DSC_CFG + idx\0".as_ptr()) as *const u8));
    if (_dsc_subblk_offset(hw_dsc, (6 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    sde_reg_write(dsc_c, (((0 as u32)).wrapping_add(idx)), (0 as u32), ((b"ENC_DF_CTRL + idx\0".as_ptr()) as *const u8));
    sde_reg_write(dsc_c, (((((48 as i32)) as u32)).wrapping_add(idx)), (0 as u32), ((b"DSC_MAIN_CONF + idx\0".as_ptr()) as *const u8));
}

// source line 129
unsafe extern "C" fn sde_hw_dsc_4hs_config(mut hw_dsc: *mut sde_hw_dsc, mut dsc: *mut msm_display_dsc_info, mut mode: u32, mut idx: u32) {
    let mut dsc_c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut data: u32 = (0 as u32);
    let mut en: u32 = (0 as u32);
    dsc_c = (((&raw mut (*(hw_dsc)).hw)) as *mut sde_hw_blk_reg_map);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_dsc)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw const (*((*(hw_dsc)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw const (*((*(hw_dsc)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        if (*(dsc)).dsc_4hsmerge_en {
            data = (((*(dsc)).dsc_4hsmerge_alignment) << (((12 as i32)) as u32));
            { let __old = data; let __nv = (__old | ((((*(dsc)).dsc_4hsmerge_padding) << (((8 as i32)) as u32)))); data = __nv; __nv };
            { let __old = data; let __nv = (__old | ((((if (((((mode) as u64)) & ((4 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32))); data = __nv; __nv };
            en = (((1 as u64)) as u32);
        }
        sde_reg_write(dsc_c, (((((20 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_4HS_MERGE_CFG + idx\0".as_ptr()) as *const u8));
        sde_reg_write(dsc_c, (((((16 as i32)) as u32)).wrapping_add(idx)), en, ((b"DSC_4HS_MERGE_EN + idx\0".as_ptr()) as *const u8));
    } else {
        if (*(dsc)).dsc_4hsmerge_en {
            data = ((sde_reg_read(dsc_c, (((((4 as i32)) as u32)).wrapping_add(idx)))) as u32);
            { let __old = data; let __nv = (__old | ((((*(dsc)).dsc_4hsmerge_padding) << (((18 as i32)) as u32)))); data = __nv; __nv };
            { let __old = data; let __nv = (__old | ((((*(dsc)).dsc_4hsmerge_alignment) << (((22 as i32)) as u32)))); data = __nv; __nv };
            { let __old = data; let __nv = (__old | ((((((if (((((mode) as u64)) & ((4 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((17 as i32)) as u32))) as u32))); data = __nv; __nv };
            { let __old = data; let __nv = (__old | ((((65536 as u64)) as u32))); data = __nv; __nv };
            sde_reg_write(dsc_c, (((((4 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_CFG + idx\0".as_ptr()) as *const u8));
        }
    }
}

// source line 159
unsafe extern "C" fn sde_hw_dsc_config(mut hw_dsc: *mut sde_hw_dsc, mut dsc: *mut msm_display_dsc_info, mut mode: u32, mut ich_reset_override: bool) {
    let mut dsc_c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut idx: u32 = 0 as u32;
    let mut data: u32 = (0 as u32);
    let mut bpp: u32 = 0 as u32;
    if (((!(!(hw_dsc).is_null()))) || ((!(!(dsc).is_null())))) {
        return;
    }
    if (_dsc_subblk_offset(hw_dsc, (6 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    dsc_c = (((&raw mut (*(hw_dsc)).hw)) as *mut sde_hw_blk_reg_map);
    if (((((mode) as u64)) & ((1 as u64)))) != 0 {
        { let __old = data; let __nv = (__old | ((((1 as u64)) as u32))); data = __nv; __nv };
    }
    if (((((mode) as u64)) & ((2 as u64)))) != 0 {
        { let __old = data; let __nv = (__old | ((((2 as u64)) as u32))); data = __nv; __nv };
    }
    { let __old = data; let __nv = (__old | ((((((((*(dsc)).num_active_ss_per_enc) & ((3 as i32)))) << (((7 as i32)) as u32))) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (0 as u32), data, ((b"DSC_CMN_MAIN_CNF\0".as_ptr()) as *const u8));
    data = (((((*(dsc)).initial_lines) & ((255 as i32)))) as u32);
    { let __old = data; let __nv = (__old | ((((((if (((((mode) as u64)) & ((4 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((9 as i32)) as u32))) as u32))); data = __nv; __nv };
    if ich_reset_override {
        { let __old = data; let __nv = (__old | ((((3072 as i32)) as u32))); data = __nv; __nv };
    }
    { let __old = data; let __nv = (__old | (((((_dsc_calc_ob_max_addr(hw_dsc, (*(dsc)).num_active_ss_per_enc)) << (((18 as i32)) as u32))) as u32))); data = __nv; __nv };
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(hw_dsc)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw const (*((*(hw_dsc)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw const (*((*(hw_dsc)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0) && (((((((*(dsc)).config).bits_per_component) as i32)) > ((8 as i32))))) {
        { let __old = data; let __nv = (__old | ((((4096 as u64)) as u32))); data = __nv; __nv };
    }
    sde_reg_write(dsc_c, (((0 as u32)).wrapping_add(idx)), data, ((b"ENC_DF_CTRL + idx\0".as_ptr()) as *const u8));
    data = ((((((((((*(dsc)).config).dsc_version_minor) as i32)) & ((15 as i32)))) << (((28 as i32)) as u32))) as u32);
    if ((((((*(dsc)).config).dsc_version_minor) as i32)) == ((2 as i32))) {
        if ((*(dsc)).config).native_422 {
            { let __old = data; let __nv = (__old | ((((4194304 as u64)) as u32))); data = __nv; __nv };
        }
        if ((*(dsc)).config).native_420 {
            { let __old = data; let __nv = (__old | ((((2097152 as u64)) as u32))); data = __nv; __nv };
        }
    }
    bpp = ((((*(dsc)).config).bits_per_pixel) as u32);
    if (((((((*(dsc)).config).native_422) as i32)) != 0) || ((((((*(dsc)).config).native_420) as i32)) != 0)) {
        bpp = (((((2 as i32)) as u32)).wrapping_mul(bpp));
    }
    { let __old = data; let __nv = (__old | ((((((if (((((*(dsc)).config).block_pred_enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) << (((20 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((bpp) << (((10 as i32)) as u32)))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((((*(dsc)).config).line_buf_depth) as i32)) & ((15 as i32)))) << (((6 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).convert_rgb) as i32)) << (((4 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).bits_per_component) as i32)) & ((15 as i32)))) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((((48 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_MAIN_CONF + idx\0".as_ptr()) as *const u8));
    data = ((((((((((*(dsc)).config).pic_width) as i32)) & ((65535 as i32)))) | (((((((((*(dsc)).config).pic_height) as i32)) & ((65535 as i32)))) << (((16 as i32)) as u32))))) as u32);
    sde_reg_write(dsc_c, (((((52 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_PICTURE_SIZE + idx\0".as_ptr()) as *const u8));
    data = ((((((((((*(dsc)).config).slice_width) as i32)) & ((65535 as i32)))) | (((((((((*(dsc)).config).slice_height) as i32)) & ((65535 as i32)))) << (((16 as i32)) as u32))))) as u32);
    sde_reg_write(dsc_c, (((((56 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_SLICE_SIZE + idx\0".as_ptr()) as *const u8));
    sde_reg_write(dsc_c, (((((60 as i32)) as u32)).wrapping_add(idx)), ((((((((*(dsc)).config).slice_chunk_size) as i32)) & ((65535 as i32)))) as u32), ((b"DSC_MISC_SIZE + idx\0".as_ptr()) as *const u8));
    data = ((((((((((*(dsc)).config).initial_xmit_delay) as i32)) & ((65535 as i32)))) | (((((((((*(dsc)).config).initial_dec_delay) as i32)) & ((65535 as i32)))) << (((16 as i32)) as u32))))) as u32);
    sde_reg_write(dsc_c, (((((64 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_HRD_DELAYS + idx\0".as_ptr()) as *const u8));
    sde_reg_write(dsc_c, (((((68 as i32)) as u32)).wrapping_add(idx)), ((((((((*(dsc)).config).initial_scale_value) as i32)) & ((63 as i32)))) as u32), ((b"DSC_RC_SCALE + idx\0".as_ptr()) as *const u8));
    data = ((((((((((*(dsc)).config).scale_increment_interval) as i32)) & ((65535 as i32)))) | (((((((((*(dsc)).config).scale_decrement_interval) as i32)) & ((2047 as i32)))) << (((16 as i32)) as u32))))) as u32);
    sde_reg_write(dsc_c, (((((72 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_RC_SCALE_INC_DEC + idx\0".as_ptr()) as *const u8));
    data = ((((((((((*(dsc)).config).first_line_bpg_offset) as i32)) & ((31 as i32)))) | (((((((((*(dsc)).config).second_line_bpg_offset) as i32)) & ((31 as i32)))) << (((5 as i32)) as u32))))) as u32);
    sde_reg_write(dsc_c, (((((76 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_RC_OFFSETS_1 + idx\0".as_ptr()) as *const u8));
    data = ((((((((((*(dsc)).config).nfl_bpg_offset) as i32)) & ((65535 as i32)))) | (((((((((*(dsc)).config).slice_bpg_offset) as i32)) & ((65535 as i32)))) << (((16 as i32)) as u32))))) as u32);
    sde_reg_write(dsc_c, (((((80 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_RC_OFFSETS_2 + idx\0".as_ptr()) as *const u8));
    data = ((((((((((*(dsc)).config).initial_offset) as i32)) & ((65535 as i32)))) | (((((((((*(dsc)).config).final_offset) as i32)) & ((65535 as i32)))) << (((16 as i32)) as u32))))) as u32);
    sde_reg_write(dsc_c, (((((84 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_RC_OFFSETS_3 + idx\0".as_ptr()) as *const u8));
    data = ((((((((((*(dsc)).config).nsl_bpg_offset) as i32)) & ((65535 as i32)))) | (((((((((*(dsc)).config).second_line_offset_adj) as i32)) & ((65535 as i32)))) << (((16 as i32)) as u32))))) as u32);
    sde_reg_write(dsc_c, (((((88 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_RC_OFFSETS_4 + idx\0".as_ptr()) as *const u8));
    data = ((((((((*(dsc)).config).flatness_min_qp) as i32)) & ((31 as i32)))) as u32);
    { let __old = data; let __nv = (__old | (((((((((((*(dsc)).config).flatness_max_qp) as i32)) & ((31 as i32)))) << (((5 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((*(dsc)).det_thresh_flatness) & ((255 as i32)))) << (((10 as i32)) as u32))) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((((92 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_FLATNESS_QP + idx\0".as_ptr()) as *const u8));
    sde_reg_write(dsc_c, (((((96 as i32)) as u32)).wrapping_add(idx)), ((((((((*(dsc)).config).rc_model_size) as i32)) & ((65535 as i32)))) as u32), ((b"DSC_RC_MODEL_SIZE + idx\0".as_ptr()) as *const u8));
    data = ((((((((*(dsc)).config).rc_edge_factor) as i32)) & ((15 as i32)))) as u32);
    { let __old = data; let __nv = (__old | (((((((((((*(dsc)).config).rc_quant_incr_limit0) as i32)) & ((31 as i32)))) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((((*(dsc)).config).rc_quant_incr_limit1) as i32)) & ((31 as i32)))) << (((13 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((((*(dsc)).config).rc_tgt_offset_high) as i32)) & ((15 as i32)))) << (((20 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((((*(dsc)).config).rc_tgt_offset_low) as i32)) & ((15 as i32)))) << (((24 as i32)) as u32))) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((((100 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_RC_CONFIG + idx\0".as_ptr()) as *const u8));
    if (_dsc_subblk_offset(hw_dsc, (7 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    data = (((1 as u64)) as u32);
    if ((*(dsc)).config).native_422 {
        { let __old = data; let __nv = (__old | ((((256 as u64)) as u32))); data = __nv; __nv };
    } else {
        if ((*(dsc)).config).native_420 {
            { let __old = data; let __nv = (__old | ((((512 as u64)) as u32))); data = __nv; __nv };
        }
    }
    if (!(((*(dsc)).config).convert_rgb)) {
        { let __old = data; let __nv = (__old | ((((1024 as u64)) as u32))); data = __nv; __nv };
    }
    if ((((((*(dsc)).config).bits_per_component) as i32)) == ((8 as i32))) {
        { let __old = data; let __nv = (__old | ((((2048 as u64)) as u32))); data = __nv; __nv };
    }
    if (((((mode) as u64)) & ((1 as u64)))) != 0 {
        { let __old = data; let __nv = (__old | ((((4096 as u64)) as u32))); data = __nv; __nv };
    }
    if (((((mode) as u64)) & ((2 as u64)))) != 0 {
        { let __old = data; let __nv = (__old | ((((8192 as u64)) as u32))); data = __nv; __nv };
    }
    sde_reg_write(dsc_c, (((((4 as i32)) as u32)).wrapping_add(idx)), data, ((b"DSC_CFG + idx\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    sde_hw_dsc_4hs_config(hw_dsc, dsc, mode, idx);
}

// source line 307
unsafe extern "C" fn sde_hw_dsc_config_thresh(mut hw_dsc: *mut sde_hw_dsc, mut dsc: *mut msm_display_dsc_info) {
    let mut dsc_c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut idx: u32 = 0 as u32;
    let mut off: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut rc: *mut drm_dsc_rc_range_parameters = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dsc_rc_range_parameters);
    let mut data: u32 = (0 as u32);
    let mut min_qp: u32 = (0 as u32);
    let mut max_qp: u32 = (0 as u32);
    let mut bpg_off: u32 = (0 as u32);
    if (((!(!(hw_dsc).is_null()))) || ((!(!(dsc).is_null())))) {
        return;
    }
    if (_dsc_subblk_offset(hw_dsc, (6 as i32), (((&raw mut (idx))) as *mut u32))) != 0 {
        return;
    }
    dsc_c = (((&raw mut (*(hw_dsc)).hw)) as *mut sde_hw_blk_reg_map);
    rc = (((&raw mut ((*(dsc)).config).rc_range_params)) as *mut drm_dsc_rc_range_parameters);
    off = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((14 as i32)))) { break '__kf_loop_1; }
            { let __old = data; let __nv = (__old | ((((((((*((((&raw mut ((*(dsc)).config).rc_buf_thresh)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) << (((((8 as i32)).wrapping_mul(j))) as u32))) as u32))); data = __nv; __nv };
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            if ((((j) == ((4 as i32)))) || (((i) == ((13 as i32))))) {
                sde_reg_write(dsc_c, (((((((104 as i32)) as u32)).wrapping_add(idx))).wrapping_add(off)), data, ((b"DSC_RC_BUF_THRESH_0 + idx + off\0".as_ptr()) as *const u8));
                { let __old = off; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off = __nv; __nv };
                j = (0 as i32);
                data = (0 as u32);
            }
        }
    }
    off = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_2; }
            { let __old = min_qp; let __nv = (__old | (((((((((((*(rc).wrapping_offset((i) as isize))).range_min_qp) as i32)) & ((31 as i32)))) << (((((5 as i32)).wrapping_mul(j))) as u32))) as u32))); min_qp = __nv; __nv };
            { let __old = max_qp; let __nv = (__old | (((((((((((*(rc).wrapping_offset((i) as isize))).range_max_qp) as i32)) & ((31 as i32)))) << (((((5 as i32)).wrapping_mul(j))) as u32))) as u32))); max_qp = __nv; __nv };
            { let __old = bpg_off; let __nv = (__old | (((((((((((*(rc).wrapping_offset((i) as isize))).range_bpg_offset) as i32)) & ((63 as i32)))) << (((((6 as i32)).wrapping_mul(j))) as u32))) as u32))); bpg_off = __nv; __nv };
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            if ((j) == ((5 as i32))) {
                sde_reg_write(dsc_c, (((((((120 as i32)) as u32)).wrapping_add(idx))).wrapping_add(off)), min_qp, ((b"DSC_RC_MIN_QP_0 + idx + off\0".as_ptr()) as *const u8));
                sde_reg_write(dsc_c, (((((((132 as i32)) as u32)).wrapping_add(idx))).wrapping_add(off)), max_qp, ((b"DSC_RC_MAX_QP_0 + idx + off\0".as_ptr()) as *const u8));
                sde_reg_write(dsc_c, (((((((144 as i32)) as u32)).wrapping_add(idx))).wrapping_add(off)), bpg_off, ((b"DSC_RC_RANGE_BPG_OFFSETS_0 + idx + off\0".as_ptr()) as *const u8));
                { let __old = off; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off = __nv; __nv };
                j = (0 as i32);
                min_qp = (0 as u32);
                max_qp = (0 as u32);
                bpg_off = (0 as u32);
            }
        }
    }
}

// source line 361
unsafe extern "C" fn sde_hw_dsc_bind_pingpong_blk(mut hw_dsc: *mut sde_hw_dsc, mut enable: bool, mut pp: u32) {
    let mut dsc_c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut idx: i32 = 0 as i32;
    let mut mux_cfg: i32 = (15 as i32);
    if (!(!(hw_dsc).is_null())) {
        return;
    }
    if (_dsc_subblk_offset(hw_dsc, (7 as i32), (((((&raw mut (idx))) as *mut i32)) as *mut u32))) != 0 {
        return;
    }
    dsc_c = (((&raw mut (*(hw_dsc)).hw)) as *mut sde_hw_blk_reg_map);
    if enable {
        mux_cfg = ((((((pp).wrapping_sub((((1 as i32)) as u32)))) & ((((7 as i32)) as u32)))) as i32);
    }
    sde_reg_write(dsc_c, (((((0 as i32)).wrapping_add(idx))) as u32), ((mux_cfg) as u32), ((b"DSC_CTL + idx\0".as_ptr()) as *const u8));
}

// source line 383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dsc1_2_setup_ops(mut ops: *mut sde_hw_dsc_ops, mut features: u64) {
    (*(ops)).dsc_disable = Some(sde_hw_dsc_disable);
    (*(ops)).dsc_config = Some(sde_hw_dsc_config);
    (*(ops)).dsc_config_thresh = Some(sde_hw_dsc_config_thresh);
    (*(ops)).bind_pingpong_blk = Some(sde_hw_dsc_bind_pingpong_blk);
}

