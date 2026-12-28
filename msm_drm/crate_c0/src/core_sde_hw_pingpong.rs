// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_pingpong
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_pingpong.c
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

// source line 48
unsafe extern "C" fn _merge_3d_offset(mut idx: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_merge_3d_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).merge_3d_count))) { break '__kf_loop_1; }
            if ((idx) == (((*((((&raw mut (*(m)).merge_3d)) as *mut sde_merge_3d_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).merge_3d)) as *mut sde_merge_3d_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).merge_3d)) as *mut sde_merge_3d_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((64 as i32)) as u32);
                return (((((((&raw mut (*(m)).merge_3d)) as *mut sde_merge_3d_cfg)).wrapping_offset((i) as isize))) as *mut sde_merge_3d_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_merge_3d_cfg);
}

// source line 69
unsafe extern "C" fn _sde_hw_merge_3d_setup_blend_mode(mut ctx: *mut sde_hw_merge_3d, mut cfg: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut mode: u32 = (0 as u32);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    if (cfg) != 0 {
        mode = (((1 as u64)) as u32);
        { let __old = mode; let __nv = (__old | (((((cfg).wrapping_sub((((1 as i32)) as u32)))) << (((1 as i32)) as u32)))); mode = __nv; __nv };
    }
    sde_reg_write(c, (((4 as i32)) as u32), mode, ((b"MERGE_3D_MODE\0".as_ptr()) as *const u8));
}

// source line 87
unsafe extern "C" fn sde_hw_merge_3d_reset_blend_mode(mut ctx: *mut sde_hw_merge_3d) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(ctx).is_null())) {
        return;
    }
    c = (((&raw mut (*(ctx)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((4 as i32)) as u32), (0 as u32), ((b"MERGE_3D_MODE\0".as_ptr()) as *const u8));
    sde_reg_write(c, (0 as u32), (0 as u32), ((b"MERGE_3D_MUX\0".as_ptr()) as *const u8));
}

// source line 99
unsafe extern "C" fn _setup_merge_3d_ops(mut ops: *mut sde_hw_merge_3d_ops, mut hw_cap: *const sde_merge_3d_cfg) {
    (*(ops)).setup_blend_mode = Some(_sde_hw_merge_3d_setup_blend_mode);
    (*(ops)).reset_blend_mode = Some(sde_hw_merge_3d_reset_blend_mode);
}

// source line 106
unsafe extern "C" fn _sde_pp_merge_3d_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_merge_3d {
    let mut c: *mut sde_hw_merge_3d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_merge_3d);
    let mut cfg: *mut sde_merge_3d_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_merge_3d_cfg);
    static mut merge3d_init_mask: u32 = 0 as u32;
    if ((idx) < ((((1 as i32)) as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_merge_3d);
    }
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_merge_3d);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_merge_3d);
    }
    cfg = _merge_3d_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid merge_3d cfg%d\n\0".as_ptr()) as *const u8), ((b"_sde_pp_merge_3d_init\0".as_ptr()) as *const u8), (123 as i32), idx) };
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_merge_3d);
    }
    (*(c)).idx = idx;
    (*(c)).caps = ((cfg) as *const sde_merge_3d_cfg);
    _setup_merge_3d_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_merge_3d_ops), (*(c)).caps);
    if (!((((((merge3d_init_mask) as u64)) & ((((1 as u64)) << ((idx) as u32))))) != 0)) {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
        { let __old = merge3d_init_mask; let __nv = (__old | ((((((1 as u64)) << ((idx) as u32))) as u32))); merge3d_init_mask = __nv; __nv };
    }
    return c;
}

// source line 142
unsafe extern "C" fn _pingpong_offset(mut pp: u32, mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut b: *mut sde_hw_blk_reg_map) -> *mut sde_pingpong_cfg {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(m)).pingpong_count))) { break '__kf_loop_1; }
            if ((pp) == (((*((((&raw mut (*(m)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset((i) as isize))).id)) {
                (*(b)).base_off = addr;
                (*(b)).blk_off = ((*((((&raw mut (*(m)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset((i) as isize))).base;
                (*(b)).length = ((*((((&raw mut (*(m)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset((i) as isize))).len;
                (*(b)).hw_rev = (*(m)).hw_rev;
                (*(b)).log_mask = (((64 as i32)) as u32);
                return (((((((&raw mut (*(m)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset((i) as isize))) as *mut sde_pingpong_cfg);
            }
        }
    }
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_pingpong_cfg);
}

// source line 163
unsafe extern "C" fn sde_hw_pp_setup_te_config(mut pp: *mut sde_hw_pingpong, mut te: *mut sde_hw_tear_check) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut cfg: i32 = 0 as i32;
    if (((!(!(pp).is_null()))) || ((!(!(te).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    cfg = (((524288 as u64)) as i32);
    if ((*(te)).hw_vsync_mode) != 0 {
        { let __old = cfg; let __nv = (__old | ((((1048576 as u64)) as i32))); cfg = __nv; __nv };
    }
    { let __old = cfg; let __nv = (__old | ((((*(te)).vsync_count) as i32))); cfg = __nv; __nv };
    sde_reg_write(c, (((4 as i32)) as u32), ((cfg) as u32), ((b"PP_SYNC_CONFIG_VSYNC\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((8 as i32)) as u32), (*(te)).sync_cfg_height, ((b"PP_SYNC_CONFIG_HEIGHT\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((16 as i32)) as u32), (*(te)).vsync_init_val, ((b"PP_VSYNC_INIT_VAL\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((32 as i32)) as u32), (*(te)).rd_ptr_irq, ((b"PP_RD_PTR_IRQ\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((36 as i32)) as u32), (*(te)).wr_ptr_irq, ((b"PP_WR_PTR_IRQ\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((28 as i32)) as u32), (*(te)).start_pos, ((b"PP_START_POS\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((24 as i32)) as u32), (((((*(te)).sync_threshold_continue) << (((16 as i32)) as u32))) | ((*(te)).sync_threshold_start)), ((b"PP_SYNC_THRESH\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((12 as i32)) as u32), (((((*(te)).start_pos).wrapping_add((*(te)).sync_threshold_start))).wrapping_add((((1 as i32)) as u32))), ((b"PP_SYNC_WRCOUNT\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 194
unsafe extern "C" fn sde_hw_pp_update_te(mut pp: *mut sde_hw_pingpong, mut te: *mut sde_hw_tear_check) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut cfg: i32 = 0 as i32;
    if (((!(!(pp).is_null()))) || ((!(!(te).is_null())))) {
        return;
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    cfg = sde_reg_read(c, (((24 as i32)) as u32));
    { let __old = cfg; let __nv = (__old & ((!((65535 as i32))))); cfg = __nv; __nv };
    { let __old = cfg; let __nv = (__old | ((((*(te)).sync_threshold_start) as i32))); cfg = __nv; __nv };
    sde_reg_write(c, (((24 as i32)) as u32), ((cfg) as u32), ((b"PP_SYNC_THRESH\0".as_ptr()) as *const u8));
}

// source line 210
unsafe extern "C" fn sde_hw_pp_setup_autorefresh_config(mut pp: *mut sde_hw_pingpong, mut cfg: *mut sde_hw_autorefresh) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut refresh_cfg: u32 = 0 as u32;
    if (((!(!(pp).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    if (*(cfg)).enable {
        refresh_cfg = (((((2147483648 as u64)) | ((((*(cfg)).frame_count) as u64)))) as u32);
    } else {
        refresh_cfg = (0 as u32);
    }
    sde_reg_write(c, (((48 as i32)) as u32), refresh_cfg, ((b"PP_AUTOREFRESH_CONFIG\0".as_ptr()) as *const u8));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_pp_setup_autorefresh_config\0".as_ptr()) as *const u8), (226 as i32), ((-1i128) as i32), (((*(pp)).idx).wrapping_sub((((1 as i32)) as u32))), refresh_cfg, (3235823343 as u32));
    return (0 as i32);
}

// source line 231
unsafe extern "C" fn sde_hw_pp_get_autorefresh_config(mut pp: *mut sde_hw_pingpong, mut cfg: *mut sde_hw_autorefresh) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    if (((!(!(pp).is_null()))) || ((!(!(cfg).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    val = ((sde_reg_read(c, (((48 as i32)) as u32))) as u32);
    (*(cfg)).enable = (((((((val) as u64)) & ((2147483648 as u64)))) >> (((31 as i32)) as u32))) != 0;
    (*(cfg)).frame_count = ((val) & ((((65535 as i32)) as u32)));
    return (0 as i32);
}

// source line 248
unsafe extern "C" fn sde_hw_pp_poll_timeout_wr_ptr(mut pp: *mut sde_hw_pingpong, mut timeout_us: u32) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    if (!(!(pp).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    return { let mut __timeout_us: u64 = ((timeout_us) as u64);
let mut __sleep_us: u64 = (((10 as i32)) as u64);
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
        val = ((sde_reg_read(c, (((44 as i32)) as u32))) as u32);
        if ((((val) & ((((65535 as i32)) as u32)))) >= ((((1 as i32)) as u32))) {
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
}

// source line 262
unsafe extern "C" fn sde_hw_pp_dsc_enable(mut pp: *mut sde_hw_pingpong) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(pp).is_null())) {
        return;
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (((160 as i32)) as u32), (((1 as i32)) as u32), ((b"PP_DSC_MODE\0".as_ptr()) as *const u8));
}

// source line 273
unsafe extern "C" fn sde_hw_pp_dsc_disable(mut pp: *mut sde_hw_pingpong) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut data: u32 = 0 as u32;
    if (!(!(pp).is_null())) {
        return;
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    data = ((sde_reg_read(c, (((200 as i32)) as u32))) as u32);
    { let __old = data; let __nv = (__old & ((((!((262144 as u64)))) as u32))); data = __nv; __nv };
    sde_reg_write(c, (((200 as i32)) as u32), data, ((b"PP_DCE_DATA_OUT_SWAP\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((160 as i32)) as u32), (0 as u32), ((b"PP_DSC_MODE\0".as_ptr()) as *const u8));
}

// source line 289
unsafe extern "C" fn sde_hw_pp_setup_dsc(mut pp: *mut sde_hw_pingpong) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut data: i32 = 0 as i32;
    if (!(!(pp).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    data = sde_reg_read(c, (((200 as i32)) as u32));
    { let __old = data; let __nv = (__old | ((((262144 as u64)) as i32))); data = __nv; __nv };
    sde_reg_write(c, (((200 as i32)) as u32), ((data) as u32), ((b"PP_DCE_DATA_OUT_SWAP\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 304
unsafe extern "C" fn sde_hw_pp_setup_dither(mut pp: *mut sde_hw_pingpong, mut cfg: *mut core::ffi::c_void, mut len: u64) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut dither: *mut drm_msm_dither = ((cfg) as *mut drm_msm_dither);
    let mut base: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut data: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    if (!(!(pp).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    base = ((*((*((*(pp)).caps)).sblk)).dither).base;
    if (!(!(dither).is_null())) {
        sde_reg_write(c, base, (0 as u32), ((b"base\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if ((len) != ((96u64))) {
        __drm_err(((b"input len %zu, expected len %zu\n\0".as_ptr()) as *const u8), len, (96u64));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((*(dither)).c0_bitdepth) >= ((((9 as i32)) as u32)))) || ((((*(dither)).c1_bitdepth) >= ((((9 as i32)) as u32)))))) || ((((*(dither)).c2_bitdepth) >= ((((9 as i32)) as u32)))))) || ((((*(dither)).c3_bitdepth) >= ((((9 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
    data = (((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(dither)).c0_bitdepth) as isize))) as u64)) & ((3 as u64)))) as u32);
    { let __old = data; let __nv = (__old | ((((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(dither)).c1_bitdepth) as isize))) as u64)) & ((3 as u64)))) << (((2 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(dither)).c2_bitdepth) as isize))) as u64)) & ((3 as u64)))) << (((4 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((((((((*((((&raw mut (dither_depth_map))) as *mut u32)).wrapping_offset(((*(dither)).c3_bitdepth) as isize))) as u64)) & ((3 as u64)))) << (((6 as i32)) as u32))) as u32))); data = __nv; __nv };
    { let __old = data; let __nv = (__old | ((((if ((*(dither)).temporal_en) != 0 { (256 as i32) } else { (0 as i32) })) as u32))); data = __nv; __nv };
    sde_reg_write(c, ((base).wrapping_add(offset)), data, ((b"base + offset\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((4 as i32)) as u32)); i = __nv; __nv }; }
            if !(((i) < ((((13 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u32)); offset = __nv; __nv };
            data = (((((((((((((*((((&raw mut (*(dither)).matrix)) as *mut u32)).wrapping_offset((i) as isize))) as u64)) & ((15 as u64)))) | ((((((((*((((&raw mut (*(dither)).matrix)) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((4 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dither)).matrix)) as *mut u32)).wrapping_offset((((i).wrapping_add((((2 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((8 as i32)) as u32))))) | ((((((((*((((&raw mut (*(dither)).matrix)) as *mut u32)).wrapping_offset((((i).wrapping_add((((3 as i32)) as u32)))) as isize))) as u64)) & ((15 as u64)))) << (((12 as i32)) as u32))))) as u32);
            sde_reg_write(c, ((base).wrapping_add(offset)), data, ((b"base + offset\0".as_ptr()) as *const u8));
        }
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(pp)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw const (*((*(pp)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw const (*((*(pp)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0) && (((((*(dither)).flags) & ((((1 as i32)) as u64)))) != 0)) {
        sde_reg_write(c, base, (((17 as i32)) as u32), ((b"base\0".as_ptr()) as *const u8));
    } else {
        sde_reg_write(c, base, (((1 as i32)) as u32), ((b"base\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 360
unsafe extern "C" fn sde_hw_pp_enable_te(mut pp: *mut sde_hw_pingpong, mut enable: bool) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    if (!(!(pp).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    sde_reg_write(c, (0 as u32), ((enable) as u32), ((b"PP_TEAR_CHECK_EN\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 372
unsafe extern "C" fn sde_hw_pp_connect_external_te(mut pp: *mut sde_hw_pingpong, mut enable_external_te: bool) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    let mut cfg: u32 = 0 as u32;
    let mut orig: i32 = 0 as i32;
    if (!(!(pp).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    cfg = ((sde_reg_read(c, (((4 as i32)) as u32))) as u32);
    orig = (((((((cfg) as u64)) & ((1048576 as u64)))) != 0) as i32);
    if enable_external_te {
        { let __old = cfg; let __nv = (__old | ((((1048576 as u64)) as u32))); cfg = __nv; __nv };
    } else {
        { let __old = cfg; let __nv = (__old & ((((!((1048576 as u64)))) as u32))); cfg = __nv; __nv };
    }
    sde_reg_write(c, (((4 as i32)) as u32), cfg, ((b"PP_SYNC_CONFIG_VSYNC\0".as_ptr()) as *const u8));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_pp_connect_external_te\0".as_ptr()) as *const u8), (390 as i32), ((-1i128) as i32), (((*(pp)).idx).wrapping_sub((((1 as i32)) as u32))), cfg, (3235823343 as u32));
    return orig;
}

// source line 395
unsafe extern "C" fn sde_hw_pp_get_vsync_info(mut pp: *mut sde_hw_pingpong, mut info: *mut sde_hw_pp_vsync_info) -> i32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    if (((!(!(pp).is_null()))) || ((!(!(info).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    val = ((sde_reg_read(c, (((16 as i32)) as u32))) as u32);
    (*(info)).rd_ptr_init_val = ((val) & ((((65535 as i32)) as u32)));
    val = ((sde_reg_read(c, (((20 as i32)) as u32))) as u32);
    (*(info)).rd_ptr_frame_count = ((((val) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
    (*(info)).rd_ptr_line_count = ((val) & ((((65535 as i32)) as u32)));
    val = ((sde_reg_read(c, (((44 as i32)) as u32))) as u32);
    (*(info)).wr_ptr_line_count = ((val) & ((((65535 as i32)) as u32)));
    return (0 as i32);
}

// source line 418
unsafe extern "C" fn sde_hw_pp_get_line_count(mut pp: *mut sde_hw_pingpong) -> u32 {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut height: u32 = 0 as u32;
    let mut init: u32 = 0 as u32;
    let mut line: u32 = 0 as u32;
    '__lbl_line_count_exit: {
        c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
        line = (((65535 as i32)) as u32);
        if (!(!(pp).is_null())) {
            return (0 as u32);
        }
        c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
        init = ((((sde_reg_read(c, (((16 as i32)) as u32))) & ((65535 as i32)))) as u32);
        height = ((((sde_reg_read(c, (((8 as i32)) as u32))) & ((65535 as i32)))) as u32);
        if ((height) < (init)) {
            break '__lbl_line_count_exit;
        }
        line = ((((sde_reg_read(c, (((20 as i32)) as u32))) & ((65535 as i32)))) as u32);
        if ((line) < (init)) {
            { let __old = line; let __nv = __old.wrapping_add((((((65535 as i32)) as u32)).wrapping_sub(init))); line = __nv; __nv };
        } else {
            { let __old = line; let __nv = __old.wrapping_sub(init); line = __nv; __nv };
        }
    } // label: line_count_exit
    return line;
    0 as u32
}

// source line 445
unsafe extern "C" fn sde_hw_pp_set_ppb_fifo_size(mut pp: *mut sde_hw_pingpong, mut pixels: u32) {
    let mut c: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut val: u32 = 0 as u32;
    if (!(!(pp).is_null())) {
        return;
    }
    c = (((&raw mut (*(pp)).hw)) as *mut sde_hw_blk_reg_map);
    val = (({ let __a: u32 = pixels; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((((4095 as i32)) as u32)));
    sde_reg_write(c, (((28 as i32)) as u32), val, ((b"PPB_FIFO_SIZE_CFG\0".as_ptr()) as *const u8));
}

// source line 461
unsafe extern "C" fn sde_hw_pp_setup_3d_merge_mode(mut pp: *mut sde_hw_pingpong, mut cfg: u32) {
    if ((!((*(pp)).merge_3d).is_null()) && ((((*((*(pp)).merge_3d)).ops).setup_blend_mode).is_some())) {
        ((((*((*(pp)).merge_3d)).ops).setup_blend_mode).unwrap_unchecked())((*(pp)).merge_3d, cfg);
    }
}

// source line 468
unsafe extern "C" fn sde_hw_pp_reset_3d_merge_mode(mut pp: *mut sde_hw_pingpong) {
    if ((!((*(pp)).merge_3d).is_null()) && ((((*((*(pp)).merge_3d)).ops).reset_blend_mode).is_some())) {
        ((((*((*(pp)).merge_3d)).ops).reset_blend_mode).unwrap_unchecked())((*(pp)).merge_3d);
    }
}

// source line 474
unsafe extern "C" fn sde_hw_pp_get_caps(mut pp: *mut sde_hw_pingpong) -> u64 {
    return (if (!(!(pp).is_null())) { (0 as u64) } else { (*((*(pp)).caps)).features });
}

// source line 479
unsafe extern "C" fn _setup_pingpong_ops(mut ops: *mut sde_hw_pingpong_ops, mut hw_cap: *const sde_pingpong_cfg) {
    let mut version: u32 = (0 as u32);
    (*(ops)).get_hw_caps = Some(sde_hw_pp_get_caps);
    if ((((*(hw_cap)).features) & ((2 as u64)))) != 0 {
        (*(ops)).setup_tearcheck = Some(sde_hw_pp_setup_te_config);
        (*(ops)).enable_tearcheck = Some(sde_hw_pp_enable_te);
        (*(ops)).update_tearcheck = Some(sde_hw_pp_update_te);
        (*(ops)).connect_external_te = Some(sde_hw_pp_connect_external_te);
        (*(ops)).get_vsync_info = Some(sde_hw_pp_get_vsync_info);
        (*(ops)).setup_autorefresh = Some(sde_hw_pp_setup_autorefresh_config);
        (*(ops)).get_autorefresh = Some(sde_hw_pp_get_autorefresh_config);
        (*(ops)).poll_timeout_wr_ptr = Some(sde_hw_pp_poll_timeout_wr_ptr);
        (*(ops)).get_line_count = Some(sde_hw_pp_get_line_count);
    } else {
        if ((((*(hw_cap)).features) & ((2048 as u64)))) != 0 {
            (*(ops)).set_ppb_fifo_size = Some(sde_hw_pp_set_ppb_fifo_size);
        }
    }
    if ((((*(hw_cap)).features) & ((32 as u64)))) != 0 {
        (*(ops)).setup_dsc = Some(sde_hw_pp_setup_dsc);
        (*(ops)).enable_dsc = Some(sde_hw_pp_dsc_enable);
        (*(ops)).disable_dsc = Some(sde_hw_pp_dsc_disable);
    }
    version = ((((((*((*(hw_cap)).sblk)).dither).version) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
    match ((version) as i128) {
        1 | 2 => '__kf_sw_1: {
            (*(ops)).setup_dither = Some(sde_hw_pp_setup_dither);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(ops)).setup_dither = (Option::<unsafe extern "C" fn(*mut sde_hw_pingpong, *mut core::ffi::c_void, u64) -> i32>::None);
            break '__kf_sw_1;
        },
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(hw_cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw const (*(hw_cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw const (*(hw_cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        (*(ops)).setup_3d_mode = Some(sde_hw_pp_setup_3d_merge_mode);
        (*(ops)).reset_3d_mode = Some(sde_hw_pp_reset_3d_merge_mode);
    }
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_pingpong_init(mut idx: u32, mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_blk_reg_map {
    let mut c: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut cfg: *mut sde_pingpong_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_pingpong_cfg);
    c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_pingpong);
    if (!(!(c).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    cfg = _pingpong_offset(idx, m, addr, (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map));
    if IS_ERR_OR_NULL(((cfg) as *const core::ffi::c_void)) {
        kfree(((c) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
    }
    (*(c)).idx = idx;
    (*(c)).caps = ((cfg) as *const sde_pingpong_cfg);
    (*(c)).dcwb_idx = (*(cfg)).dcwb_id;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(c)).merge_3d = _sde_pp_merge_3d_init((((*(cfg)).merge_3d_id) as u32), addr, m);
        if __kforge_is_err((((*(c)).merge_3d) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid merge_3d block %d\n\0".as_ptr()) as *const u8), ((b"sde_hw_pingpong_init\0".as_ptr()) as *const u8), (545 as i32), idx) };
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_hw_blk_reg_map);
        }
    }
    _setup_pingpong_ops((((&raw mut (*(c)).ops)) as *mut sde_hw_pingpong_ops), (*(c)).caps);
    sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((((&raw mut (*(cfg)).name)) as *mut u8)) as *const u8), ((*(c)).hw).blk_off, ((((*(c)).hw).blk_off).wrapping_add(((*(c)).hw).length)), ((*(c)).hw).xin_id);
    if (((((*((*(cfg)).sblk)).dither).base) != 0) && ((((*((*(cfg)).sblk)).dither).len) != 0)) {
        sde_dbg_reg_register_dump_range(((b"sde\0".as_ptr()) as *const u8), (((&raw const ((*((*(cfg)).sblk)).dither).name)) as *const u8), ((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).dither).base)), ((((((*(c)).hw).blk_off).wrapping_add(((*((*(cfg)).sblk)).dither).base))).wrapping_add(((*((*(cfg)).sblk)).dither).len)), ((*(c)).hw).xin_id);
    }
    return (((&raw mut (*(c)).hw)) as *mut sde_hw_blk_reg_map);
}

// source line 567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_pingpong_destroy(mut hw: *mut sde_hw_blk_reg_map) {
    let mut pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    if !(hw).is_null() {
        pp = to_sde_hw_pingpong(hw);
        kfree((((*(pp)).merge_3d) as *const core::ffi::c_void));
        kfree(((pp) as *const core::ffi::c_void));
    }
}

