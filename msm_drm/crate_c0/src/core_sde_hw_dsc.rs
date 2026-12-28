// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_dsc
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_dsc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 41
unsafe extern "C" fn sde_hw_dsc_disable(mut dsc: *mut sde_hw_dsc) {
    let mut dsc_c: *mut sde_hw_blk_reg_map = (((&raw mut (*(dsc)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(dsc_c, (0 as u32), (0 as u32), ((b"DSC_COMMON_MODE\0".as_ptr()) as *const u8));
}

// source line 48
unsafe extern "C" fn sde_hw_dsc_config(mut hw_dsc: *mut sde_hw_dsc, mut dsc: *mut msm_display_dsc_info, mut mode: u32, mut ich_reset_override: bool) {
    let mut data: u32 = 0 as u32;
    let mut initial_lines: u32 = (((*(dsc)).initial_lines) as u32);
    let mut dsc_c: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_dsc)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(dsc_c, (0 as u32), mode, ((b"DSC_COMMON_MODE\0".as_ptr()) as *const u8));
    data = (0 as u32);
    if ich_reset_override {
        data = (((805306368 as i32)) as u32);
    }
    { let __old = data; let __nv = (__old | (((initial_lines) << (((20 as i32)) as u32)))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((*(dsc)).slice_last_group_size) << (((18 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).bits_per_pixel) as i32)) << (((8 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).block_pred_enable) as i32)) << (((7 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).line_buf_depth) as i32)) << (((3 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).simple_422) as i32)) << (((2 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).convert_rgb) as i32)) << (((1 as i32)) as u32))) as u32))); data = __nv; __nv };
    if ((((((*(dsc)).config).bits_per_component) as i32)) == ((10 as i32))) {
        { let __old = data; let __nv = (__old | ((((1 as u64)) as u32))); data = __nv; __nv };
    }
    sde_reg_write(dsc_c, (((4 as i32)) as u32), data, ((b"DSC_ENC\0".as_ptr()) as *const u8));
    data = ((((((((*(dsc)).config).pic_width) as i32)) << (((16 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old | (((((*(dsc)).config).pic_height) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((8 as i32)) as u32), data, ((b"DSC_PICTURE\0".as_ptr()) as *const u8));
    data = ((((((((*(dsc)).config).slice_width) as i32)) << (((16 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old | (((((*(dsc)).config).slice_height) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((12 as i32)) as u32), data, ((b"DSC_SLICE\0".as_ptr()) as *const u8));
    data = ((((((((*(dsc)).config).slice_chunk_size) as i32)) << (((16 as i32)) as u32))) as u32);
    sde_reg_write(dsc_c, (((16 as i32)) as u32), data, ((b"DSC_CHUNK_SIZE\0".as_ptr()) as *const u8));
    data = ((((((((*(dsc)).config).initial_dec_delay) as i32)) << (((16 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old | (((((*(dsc)).config).initial_xmit_delay) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((20 as i32)) as u32), data, ((b"DSC_DELAY\0".as_ptr()) as *const u8));
    data = ((((*(dsc)).config).initial_scale_value) as u32);
    sde_reg_write(dsc_c, (((24 as i32)) as u32), data, ((b"DSC_SCALE_INITIAL\0".as_ptr()) as *const u8));
    data = ((((*(dsc)).config).scale_decrement_interval) as u32);
    sde_reg_write(dsc_c, (((28 as i32)) as u32), data, ((b"DSC_SCALE_DEC_INTERVAL\0".as_ptr()) as *const u8));
    data = ((((*(dsc)).config).scale_increment_interval) as u32);
    sde_reg_write(dsc_c, (((32 as i32)) as u32), data, ((b"DSC_SCALE_INC_INTERVAL\0".as_ptr()) as *const u8));
    data = ((((*(dsc)).config).first_line_bpg_offset) as u32);
    sde_reg_write(dsc_c, (((36 as i32)) as u32), data, ((b"DSC_FIRST_LINE_BPG_OFFSET\0".as_ptr()) as *const u8));
    data = ((((((((*(dsc)).config).nfl_bpg_offset) as i32)) << (((16 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old | (((((*(dsc)).config).slice_bpg_offset) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((40 as i32)) as u32), data, ((b"DSC_BPG_OFFSET\0".as_ptr()) as *const u8));
    data = ((((((((*(dsc)).config).initial_offset) as i32)) << (((16 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old | (((((*(dsc)).config).final_offset) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((44 as i32)) as u32), data, ((b"DSC_DSC_OFFSET\0".as_ptr()) as *const u8));
    data = (((((*(dsc)).det_thresh_flatness) << (((10 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).flatness_max_qp) as i32)) << (((5 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((*(dsc)).config).flatness_min_qp) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((48 as i32)) as u32), data, ((b"DSC_FLATNESS\0".as_ptr()) as *const u8));
    data = ((((*(dsc)).config).rc_model_size) as u32);
    sde_reg_write(dsc_c, (((52 as i32)) as u32), data, ((b"DSC_RC_MODEL_SIZE\0".as_ptr()) as *const u8));
    data = ((((((((*(dsc)).config).rc_tgt_offset_low) as i32)) << (((18 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).rc_tgt_offset_high) as i32)) << (((14 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).rc_quant_incr_limit1) as i32)) << (((9 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((((((*(dsc)).config).rc_quant_incr_limit0) as i32)) << (((4 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | (((((*(dsc)).config).rc_edge_factor) as u32))); data = __nv; __nv };
    sde_reg_write(dsc_c, (((56 as i32)) as u32), data, ((b"DSC_RC\0".as_ptr()) as *const u8));
}

// source line 126
unsafe extern "C" fn sde_hw_dsc_config_thresh(mut hw_dsc: *mut sde_hw_dsc, mut dsc: *mut msm_display_dsc_info) {
    let mut lp: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut i: i32 = 0 as i32;
    let mut dsc_c: *mut sde_hw_blk_reg_map = (((&raw mut (*(hw_dsc)).hw)) as *mut sde_hw_blk_reg_map);
    let mut off: u32 = (0 as u32);
    let mut rc: *mut drm_dsc_rc_range_parameters = (((&raw mut ((*(dsc)).config).rc_range_params)) as *mut drm_dsc_rc_range_parameters);
    lp = (((&raw mut ((*(dsc)).config).rc_buf_thresh)) as *mut u16);
    off = (((60 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((14 as i32)))) { break '__kf_loop_1; }
            sde_reg_write(dsc_c, off, (((*({ let __old = lp; let __nv = (__old).wrapping_offset(1); lp = __nv; __old }))) as u32), ((b"off\0".as_ptr()) as *const u8));
            { let __old = off; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off = __nv; __nv };
        }
    }
    off = (((116 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_2; }
            sde_reg_write(dsc_c, off, ((((*(rc).wrapping_offset((i) as isize))).range_min_qp) as u32), ((b"off\0".as_ptr()) as *const u8));
            { let __old = off; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off = __nv; __nv };
        }
    }
    off = (((176 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_3; }
            sde_reg_write(dsc_c, off, ((((*(rc).wrapping_offset((i) as isize))).range_max_qp) as u32), ((b"off\0".as_ptr()) as *const u8));
            { let __old = off; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off = __nv; __nv };
        }
    }
    off = (((236 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_4; }
            sde_reg_write(dsc_c, off, ((((*(rc).wrapping_offset((i) as isize))).range_bpg_offset) as u32), ((b"off\0".as_ptr()) as *const u8));
            { let __old = off; let __nv = __old.wrapping_add((((4 as i32)) as u32)); off = __nv; __nv };
        }
    }
}

// source line 163
unsafe extern "C" fn sde_hw_dsc_bind_pingpong_blk(mut hw_dsc: *mut sde_hw_dsc, mut enable: bool, mut pp: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut mux_cfg: i32 = (15 as i32);
    let mut dsc_ctl_offset: u32 = 0 as u32;
    if (!(!(hw_dsc).is_null())) {
        return;
    }
    c = (((&raw mut (*(hw_dsc)).hw)) as *mut sde_hw_blk_reg_map);
    dsc_ctl_offset = (if (((((*(hw_dsc)).idx) == ((0 as u32)))) || ((((*(hw_dsc)).idx) >= ((((9 as i32)) as u32))))) { (0 as u32) } else { (((((6144 as i32)) as u32)).wrapping_sub((((((1020 as i32)) as u32)).wrapping_mul((((*(hw_dsc)).idx).wrapping_sub((((1 as i32)) as u32))))))) });
    if enable {
        mux_cfg = ((((((pp).wrapping_sub((((1 as i32)) as u32)))) & ((((7 as i32)) as u32)))) as i32);
    }
    if (dsc_ctl_offset) != 0 {
        sde_reg_write(c, dsc_ctl_offset, ((mux_cfg) as u32), ((b"dsc_ctl_offset\0".as_ptr()) as *const u8));
    }
}

// source line 186
unsafe extern "C" fn _dsc_offset(mut dsc: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_dsc_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).dsc_count))) { break '__kf_loop_1; }
            if ((dsc) == (((*((((&raw mut (*(m)).dsc)) as *mut sde_dsc_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).dsc)) as *mut sde_dsc_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).dsc)) as *mut sde_dsc_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((2048 as i32)) as u32);
                return (((((((&raw mut (*(m)).dsc)) as *mut sde_dsc_cfg)).wrapping_offset((i) as isize))) as *mut sde_dsc_cfg);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dsc_cfg);
}

// source line 207
unsafe extern "C" fn _setup_dsc_ops(mut ops: *mut sde_hw_dsc_ops, mut features: u64) {
    (*(ops)).dsc_disable = Some(sde_hw_dsc_disable);
    (*(ops)).dsc_config = Some(sde_hw_dsc_config);
    (*(ops)).dsc_config_thresh = Some(sde_hw_dsc_config_thresh);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).bind_pingpong_blk = Some(sde_hw_dsc_bind_pingpong_blk);
    }
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_dsc_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_dsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dsc);
    let mut cfg: *mut sde_dsc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dsc_cfg);
    let mut dsc_ctl_offset: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut blk_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    '__lbl_error_inv: {
        c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_dsc);
        if (!(!(c).is_null())) {
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
        }
        cfg = _dsc_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
        if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
            break '__lbl_error_inv;
        }
        (*(c)).idx = idx;
        (*(c)).caps = ((cfg) as *const sde_dsc_cfg);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(c)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(c)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*(c)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
            _setup_dsc_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_dsc_ops), (*((*(c)).caps)).features);
            sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
            if (((((*(c)).idx) == ((((1 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                dsc_ctl_offset = (if (((((*(c)).idx) == ((0 as u32)))) || ((((*(c)).idx) >= ((((9 as i32)) as u32))))) { (0 as u32) } else { (((((6144 as i32)) as u32)).wrapping_sub((((((1020 as i32)) as u32)).wrapping_mul((((*(c)).idx).wrapping_sub((((1 as i32)) as u32))))))) });
                sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), ((b"dsc_ctl\0".as_ptr()) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(dsc_ctl_offset)), ((((((*(c)).hw).blk_off).wrapping_add(dsc_ctl_offset))).wrapping_add((((768 as i32)) as u32))), ((*(c)).hw).xin_id);
            }
        } else {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(c)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw const (*((*(c)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw const (*((*(c)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
                sde_dsc1_2_setup_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_dsc_ops), (*((*(c)).caps)).features);
                sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
                snprintf((((&raw mut (blk_name))) as *mut u8), (32u64), ((b"dsc_enc_%u\0".as_ptr()) as *const u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
                sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (blk_name))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*((*(c)).caps)).sblk)).enc).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*((*(c)).caps)).sblk)).enc).base))).wrapping_add(((*((*((*(c)).caps)).sblk)).enc).len)), ((*(c)).hw).xin_id);
                snprintf((((&raw mut (blk_name))) as *mut u8), (32u64), ((b"dsc_ctl_%u\0".as_ptr()) as *const u8), (((*(c)).idx).wrapping_sub((((1 as i32)) as u32))));
                sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (blk_name))) as *mut u8)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*((*(c)).caps)).sblk)).ctl).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*((*(c)).caps)).sblk)).ctl).base))).wrapping_add(((*((*((*(c)).caps)).sblk)).ctl).len)), ((*(c)).hw).xin_id);
            } else {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to setup ops\n\0".as_ptr()) as *const u8), ((b"sde_hw_dsc_init\0".as_ptr()) as *const u8), (282 as i32)) };
                break '__lbl_error_inv;
            }
        }
        return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
    } // label: error_inv
    kfree(((c) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map)
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_dsc_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    if !(hw).is_null() {
        kfree(((to_sde_hw_dsc(hw)) as *const core::ffi::c_void));
    }
}

