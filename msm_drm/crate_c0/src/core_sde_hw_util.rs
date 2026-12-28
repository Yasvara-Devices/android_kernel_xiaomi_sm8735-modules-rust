// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_util
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_util.c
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
    pub static mut sde_hw_util_log_mask: u32 = (((1 as i32)) as u32);
}
use __globals::sde_hw_util_log_mask;

// source line 101
unsafe extern "C" fn sde_qtimer_irq_cb(mut irq: i32, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dev: *mut drm_device = ((arg) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_qtimer_irq_cb\0".as_ptr()) as *const u8), (107 as i32), ((-1i128) as i32), (0 as i32), (3235823343 as u32));
    if (((*(sde_kms)).sde_qtimer).qtimer_cb).is_some() {
        sde_qtimer_start((((&raw mut (*(sde_kms)).sde_qtimer)) as *mut sde_qtimer));
    }
    return (((1 as i32)) as u32);
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_sde_qtimer_install(mut dev: *mut device) {
    let mut ret: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut irq: i32 = 0 as i32;
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ddev: *mut drm_device = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (((*(ddev)).dev_private) as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    let mut qtimer_res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut qtimer_reg_size: u64 = 0 as u64;
    if (!(!(pdev).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] pdev is NULL\n\0".as_ptr()) as *const u8), ((b"msm_sde_qtimer_install\0".as_ptr()) as *const u8), (125 as i32)) };
        return;
    }
    count = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"interrupt-names\0".as_ptr()) as *const u8));
    if ((count) <= ((1 as i32))) {
        (0 as i32);
        return;
    }
    irq = platform_get_irq(pdev, (((1 as i32)) as u32));
    if ((irq) < ((0 as i32))) {
        (0 as i32);
        return;
    }
    qtimer_res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), ((b"qtimer_reg\0".as_ptr()) as *const u8));
    qtimer_reg_size = resource_size(((qtimer_res) as *const resource));
    ((*(sde_kms)).sde_qtimer).qtimer_cb = Some(sde_qtimer_irq_cb);
    ret = request_irq(((irq) as u32), ((*(sde_kms)).sde_qtimer).qtimer_cb, (((66048 as i32)) as u64), (((*((*(ddev)).driver)).name) as *const u8), ((ddev) as *mut core::ffi::c_void));
    enable_irq_wake(((irq) as u32));
    ((*(sde_kms)).sde_qtimer).qtimer_mmio = __ioremap_prot((*(qtimer_res)).start, qtimer_reg_size, { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
}

// source line 151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_qtimer_start(mut sde_qtimer: *mut sde_qtimer) {
    let mut q_cycles: u64 = 0 as u64;
    let mut q_freq: u64 = 0 as u64;
    q_freq = ((readl_relaxed(((((((*(sde_qtimer)).qtimer_mmio) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
    q_cycles = { let __a: u64 = ((q_freq).wrapping_mul((*(sde_qtimer)).time_in_ns)); let __b: u64 = (((1000000000 as i64)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    writel_relaxed((((2 as i32)) as u32), ((((((*(sde_qtimer)).qtimer_mmio) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((q_cycles) as u32), ((((((*(sde_qtimer)).qtimer_mmio) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((1 as i32)) as u32), ((((((*(sde_qtimer)).qtimer_mmio) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_qtimer_start\0".as_ptr()) as *const u8), (170 as i32), ((-1i128) as i32), ((q_cycles) >> (((32 as i32)) as u32)), q_cycles, (3235823343 as u32));
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_qtimer_stop(mut sde_qtimer: *mut sde_qtimer) {
    writel_relaxed((((2 as i32)) as u32), ((((((*(sde_qtimer)).qtimer_mmio) as *mut u8).wrapping_offset(((44 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_qtimer_stop\0".as_ptr()) as *const u8), (177 as i32), ((-1i128) as i32), (0 as i32), (3235823343 as u32));
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_reg_write(mut c: *mut sde_hw_blk_reg_map, mut reg_off: u32, mut val: u32, mut name: *const u8) {
    if ((((*(c)).log_mask) & (sde_hw_util_log_mask))) != 0 {
        if drm_debug_enabled_raw((((1 as i32)) as u32)) {
            __drm_err(((b"[%s:0x%X] <= 0x%X\n\0".as_ptr()) as *const u8), name, (((*(c)).blk_off).wrapping_add(reg_off)), val);
        } else {
            (0 as i32);
        }
    }
    writel_relaxed(val, (((((((((*(c)).base_off) as *mut u8).wrapping_offset(((*(c)).blk_off) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_off) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    sde_reglog_log((((if ((*(c)).log_mask) != 0 { ((__ilog2_u32((*(c)).log_mask)).wrapping_add((1 as i32))) } else { (0 as i32) })) as u8), val, (((*(c)).blk_off).wrapping_add(reg_off)));
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_reg_read(mut c: *mut sde_hw_blk_reg_map, mut reg_off: u32) -> i32 {
    return ((readl_relaxed((((((((((*(c)).base_off) as *mut u8).wrapping_offset(((*(c)).blk_off) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_off) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as i32);
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_util_get_log_mask_ptr() -> *mut u32 {
    return (((&raw mut (sde_hw_util_log_mask))) as *mut u32);
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_init_scaler_blk(mut blk: *mut sde_scaler_blk, mut version: u32) {
    if (!(!(blk).is_null())) {
        return;
    }
    (*(blk)).version = version;
    (*(blk)).v_preload = (((2 as i32)) as u32);
    (*(blk)).h_preload = (((4 as i32)) as u32);
    if ((version) < ((((12288 as i32)) as u32))) {
        (*(blk)).v_preload = (((3 as i32)) as u32);
        (*(blk)).h_preload = (((4 as i32)) as u32);
    }
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_set_scaler_v2(mut cfg: *mut sde_hw_scaler3_cfg, mut scale_v2: *const sde_drm_scaler_v2) {
    let mut i: i32 = 0 as i32;
    (*(cfg)).enable = (*(scale_v2)).enable;
    (*(cfg)).dir_en = (*(scale_v2)).dir_en;
    (*(cfg)).dir45_en = (*(scale_v2)).dir45_en;
    (*(cfg)).cor_en = (*(scale_v2)).cor_en;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cfg)).init_phase_x)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw const (*(scale_v2)).init_phase_x)) as *const i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).phase_step_x)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw const (*(scale_v2)).phase_step_x)) as *const i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).init_phase_y)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw const (*(scale_v2)).init_phase_y)) as *const i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).phase_step_y)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw const (*(scale_v2)).phase_step_y)) as *const i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).preload_x)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw const (*(scale_v2)).preload_x)) as *const u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).preload_y)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw const (*(scale_v2)).preload_y)) as *const u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).src_width)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw const (*(scale_v2)).src_width)) as *const u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).src_height)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw const (*(scale_v2)).src_height)) as *const u32)).wrapping_offset((i) as isize));
        }
    }
    (*(cfg)).dst_width = (*(scale_v2)).dst_width;
    (*(cfg)).dst_height = (*(scale_v2)).dst_height;
    (*(cfg)).y_rgb_filter_cfg = (*(scale_v2)).y_rgb_filter_cfg;
    (*(cfg)).uv_filter_cfg = (*(scale_v2)).uv_filter_cfg;
    (*(cfg)).alpha_filter_cfg = (*(scale_v2)).alpha_filter_cfg;
    (*(cfg)).blend_cfg = (*(scale_v2)).blend_cfg;
    (*(cfg)).lut_flag = (*(scale_v2)).lut_flag;
    (*(cfg)).dir_lut_idx = (*(scale_v2)).dir_lut_idx;
    (*(cfg)).y_rgb_cir_lut_idx = (*(scale_v2)).y_rgb_cir_lut_idx;
    (*(cfg)).uv_cir_lut_idx = (*(scale_v2)).uv_cir_lut_idx;
    (*(cfg)).y_rgb_sep_lut_idx = (*(scale_v2)).y_rgb_sep_lut_idx;
    (*(cfg)).uv_sep_lut_idx = (*(scale_v2)).uv_sep_lut_idx;
    ((*(cfg)).de).prec_shift = ((*(scale_v2)).de).prec_shift;
    (*(cfg)).dir_weight = (*(scale_v2)).dir_weight;
    (*(cfg)).dyn_exp_disabled = (((if ((((*(scale_v2)).flags) & ((((1 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    ((*(cfg)).de).enable = ((*(scale_v2)).de).enable;
    ((*(cfg)).de).sharpen_level1 = ((*(scale_v2)).de).sharpen_level1;
    ((*(cfg)).de).sharpen_level2 = ((*(scale_v2)).de).sharpen_level2;
    ((*(cfg)).de).clip = ((*(scale_v2)).de).clip;
    ((*(cfg)).de).limit = ((*(scale_v2)).de).limit;
    ((*(cfg)).de).thr_quiet = ((*(scale_v2)).de).thr_quiet;
    ((*(cfg)).de).thr_dieout = ((*(scale_v2)).de).thr_dieout;
    ((*(cfg)).de).thr_low = ((*(scale_v2)).de).thr_low;
    ((*(cfg)).de).thr_high = ((*(scale_v2)).de).thr_high;
    ((*(cfg)).de).blend = (*(scale_v2)).de_blend;
    (*(cfg)).de_lpf_flags = (*(scale_v2)).de_lpf_flags;
    (*(cfg)).de_lpf_h = (*(scale_v2)).de_lpf_h;
    (*(cfg)).de_lpf_l = (*(scale_v2)).de_lpf_l;
    (*(cfg)).de_lpf_m = (*(scale_v2)).de_lpf_m;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut ((*(cfg)).de).adjust_a)) as *mut i16)).wrapping_offset((i) as isize)) = (*((((&raw const ((*(scale_v2)).de).adjust_a)) as *const i16)).wrapping_offset((i) as isize));
            (*((((&raw mut ((*(cfg)).de).adjust_b)) as *mut i16)).wrapping_offset((i) as isize)) = (*((((&raw const ((*(scale_v2)).de).adjust_b)) as *const i16)).wrapping_offset((i) as isize));
            (*((((&raw mut ((*(cfg)).de).adjust_c)) as *mut i16)).wrapping_offset((i) as isize)) = (*((((&raw const ((*(scale_v2)).de).adjust_c)) as *const i16)).wrapping_offset((i) as isize));
        }
    }
}

// source line 279
unsafe extern "C" fn _sde_hw_setup_scaler3_lut(mut c: *mut sde_hw_blk_reg_map, mut scaler3_cfg: *mut sde_hw_scaler3_cfg, mut offset: u32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut filter: i32 = 0 as i32;
    let mut config_lut: i32 = (0 as i32);
    let mut lut_flags: u64 = 0 as u64;
    let mut lut_addr: u32 = 0 as u32;
    let mut lut_offset: u32 = 0 as u32;
    let mut lut_len: u32 = 0 as u32;
    let mut lut: [*mut u32; 5] = { let mut __init: [*mut u32; 5] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init };
    static off_tbl: [[[u32; 2]; 4]; 5] = unsafe { { let mut __init: [[[u32; 2]; 4]; 5] = core::mem::zeroed();
__init[0][0][0] = (((18 as i32)) as u32);
__init[0][0][1] = (0 as u32);
__init[0][1][0] = (((12 as i32)) as u32);
__init[0][1][1] = (((288 as i32)) as u32);
__init[0][2][0] = (((12 as i32)) as u32);
__init[0][2][1] = (((480 as i32)) as u32);
__init[0][3][0] = (((8 as i32)) as u32);
__init[0][3][1] = (((672 as i32)) as u32);
__init[1][0][0] = (((6 as i32)) as u32);
__init[1][0][1] = (((800 as i32)) as u32);
__init[1][1][0] = (((3 as i32)) as u32);
__init[1][1][1] = (((992 as i32)) as u32);
__init[1][2][0] = (((3 as i32)) as u32);
__init[1][2][1] = (((1088 as i32)) as u32);
__init[1][3][0] = (((3 as i32)) as u32);
__init[1][3][1] = (((1184 as i32)) as u32);
__init[2][0][0] = (((6 as i32)) as u32);
__init[2][0][1] = (((1280 as i32)) as u32);
__init[2][1][0] = (((3 as i32)) as u32);
__init[2][1][1] = (((1472 as i32)) as u32);
__init[2][2][0] = (((3 as i32)) as u32);
__init[2][2][1] = (((1568 as i32)) as u32);
__init[2][3][0] = (((3 as i32)) as u32);
__init[2][3][1] = (((1664 as i32)) as u32);
__init[3][0][0] = (((6 as i32)) as u32);
__init[3][0][1] = (((896 as i32)) as u32);
__init[3][1][0] = (((3 as i32)) as u32);
__init[3][1][1] = (((1040 as i32)) as u32);
__init[3][2][0] = (((3 as i32)) as u32);
__init[3][2][1] = (((1136 as i32)) as u32);
__init[3][3][0] = (((3 as i32)) as u32);
__init[3][3][1] = (((1232 as i32)) as u32);
__init[4][0][0] = (((6 as i32)) as u32);
__init[4][0][1] = (((1376 as i32)) as u32);
__init[4][1][0] = (((3 as i32)) as u32);
__init[4][1][1] = (((1520 as i32)) as u32);
__init[4][2][0] = (((3 as i32)) as u32);
__init[4][2][1] = (((1616 as i32)) as u32);
__init[4][3][0] = (((3 as i32)) as u32);
__init[4][3][1] = (((1712 as i32)) as u32);
__init } };
    lut_flags = (((*(scaler3_cfg)).lut_flag) as u64);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).dir_len) == ((800 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(scaler3_cfg)).dir_lut;
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).y_rgb_cir_lut_idx) < ((((9 as i32)) as u32)))))) && ((((*(scaler3_cfg)).cir_len) == ((2160 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(scaler3_cfg)).cir_lut).wrapping_offset(((((*(scaler3_cfg)).y_rgb_cir_lut_idx).wrapping_mul((((60 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).uv_cir_lut_idx) < ((((9 as i32)) as u32)))))) && ((((*(scaler3_cfg)).cir_len) == ((2160 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((*(scaler3_cfg)).cir_lut).wrapping_offset(((((*(scaler3_cfg)).uv_cir_lut_idx).wrapping_mul((((60 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).y_rgb_sep_lut_idx) < ((((10 as i32)) as u32)))))) && ((((*(scaler3_cfg)).sep_len) == ((2400 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((*(scaler3_cfg)).sep_lut).wrapping_offset(((((*(scaler3_cfg)).y_rgb_sep_lut_idx).wrapping_mul((((60 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).uv_sep_lut_idx) < ((((10 as i32)) as u32)))))) && ((((*(scaler3_cfg)).sep_len) == ((2400 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((4 as i32)) as isize)) = ((*(scaler3_cfg)).sep_lut).wrapping_offset(((((*(scaler3_cfg)).uv_sep_lut_idx).wrapping_mul((((60 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if (config_lut) != 0 {
        {
            filter = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = filter; let __nv = (__old).wrapping_add(1); filter = __nv; __old }; }
                if !(((filter) < ((5 as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset((filter) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                lut_offset = (0 as u32);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                        lut_addr = (((((((256 as i32)) as u32)).wrapping_add(offset))).wrapping_add((*((((((((((((&raw const (off_tbl))) as *mut [[u32; 2]; 4])).wrapping_offset((filter) as isize))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((1 as i32)) as isize))));
                        lut_len = (((*((((((((((((&raw const (off_tbl))) as *mut [[u32; 2]; 4])).wrapping_offset((filter) as isize))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((0 as i32)) as isize))) << (((2 as i32)) as u32));
                        {
                            j = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (lut_len))) { break '__kf_loop_3; }
                                sde_reg_write(c, lut_addr, (*((*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset((filter) as isize))).wrapping_offset(({ let __old = lut_offset; let __nv = (__old).wrapping_add(1); lut_offset = __nv; __old }) as isize)), ((b"lut_addr\0".as_ptr()) as *const u8));
                                { let __old = lut_addr; let __nv = __old.wrapping_add((((4 as i32)) as u32)); lut_addr = __nv; __nv };
                            }
                        }
                    }
                }
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        sde_reg_write(c, (((((76 as i32)) as u32)).wrapping_add(offset)), (((1 as u64)) as u32), ((b"QSEED3_COEF_LUT_CTRL + offset\0".as_ptr()) as *const u8));
    }
}

// source line 354
unsafe extern "C" fn _sde_hw_setup_scaler3lite_lut(mut c: *mut sde_hw_blk_reg_map, mut scaler3_cfg: *mut sde_hw_scaler3_cfg, mut offset: u32) {
    let mut i: i32 = 0 as i32;
    let mut filter: i32 = 0 as i32;
    let mut config_lut: i32 = (0 as i32);
    let mut lut_flags: u64 = 0 as u64;
    let mut lut_addr: u32 = 0 as u32;
    let mut lut_offset: u32 = 0 as u32;
    let mut lut: [*mut u32; 2] = { let mut __init: [*mut u32; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init };
    static off_tbl: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((512 as i32)) as u32);
__init } };
    sde_reg_write(c, (((((96 as i32)) as u32)).wrapping_add(offset)), (((*(scaler3_cfg)).dir_weight) & ((((255 as i32)) as u32))), ((b"QSEED3L_DIR_FILTER_WEIGHT + offset\0".as_ptr()) as *const u8));
    if (!(!((*(scaler3_cfg)).sep_lut).is_null())) {
        return;
    }
    lut_flags = (((*(scaler3_cfg)).lut_flag) as u64);
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).y_rgb_sep_lut_idx) < ((((10 as i32)) as u32)))))) && ((((*(scaler3_cfg)).sep_len) == ((1320 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(scaler3_cfg)).sep_lut).wrapping_offset(((((*(scaler3_cfg)).y_rgb_sep_lut_idx).wrapping_mul((((33 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*(scaler3_cfg)).uv_sep_lut_idx) < ((((10 as i32)) as u32)))))) && ((((*(scaler3_cfg)).sep_len) == ((1320 as u64))))) {
        (*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(scaler3_cfg)).sep_lut).wrapping_offset(((((*(scaler3_cfg)).uv_sep_lut_idx).wrapping_mul((((33 as i32)) as u32)))) as isize);
        config_lut = (1 as i32);
    }
    if (config_lut) != 0 {
        {
            filter = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = filter; let __nv = (__old).wrapping_add(1); filter = __nv; __old }; }
                if !(((filter) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset((filter) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                lut_offset = (0 as u32);
                lut_addr = (((((((256 as i32)) as u32)).wrapping_add(offset))).wrapping_add((*((((&raw const (off_tbl))) as *const u32)).wrapping_offset((filter) as isize))));
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((33 as i32)))) { break '__kf_loop_2; }
                        sde_reg_write(c, lut_addr, (*((*((((&raw mut (lut))) as *mut *mut u32)).wrapping_offset((filter) as isize))).wrapping_offset(({ let __old = lut_offset; let __nv = (__old).wrapping_add(1); lut_offset = __nv; __old }) as isize)), ((b"lut_addr\0".as_ptr()) as *const u8));
                        { let __old = lut_addr; let __nv = __old.wrapping_add((((4 as i32)) as u32)); lut_addr = __nv; __nv };
                    }
                }
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (lut_flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (lut_flags))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        sde_reg_write(c, (((((76 as i32)) as u32)).wrapping_add(offset)), (((1 as u64)) as u32), ((b"QSEED3L_COEF_LUT_CTRL + offset\0".as_ptr()) as *const u8));
    }
}

// source line 406
unsafe extern "C" fn _sde_hw_setup_scaler3_de(mut c: *mut sde_hw_blk_reg_map, mut de_cfg: *mut sde_hw_scaler3_de_cfg, mut offset: u32) {
    let mut sharp_lvl: u32 = 0 as u32;
    let mut sharp_ctl: u32 = 0 as u32;
    let mut shape_ctl: u32 = 0 as u32;
    let mut de_thr: u32 = 0 as u32;
    let mut adjust_a: u32 = 0 as u32;
    let mut adjust_b: u32 = 0 as u32;
    let mut adjust_c: u32 = 0 as u32;
    if (!(((*(de_cfg)).enable) != 0)) {
        return;
    }
    sharp_lvl = (((((((((*(de_cfg)).sharpen_level1) as i32)) & ((511 as i32)))) | ((((((((*(de_cfg)).sharpen_level2) as i32)) & ((511 as i32)))) << (((16 as i32)) as u32))))) as u32);
    sharp_ctl = (((((((((((((((*(de_cfg)).limit) as i32)) & ((15 as i32)))) << (((9 as i32)) as u32))) | ((((((((*(de_cfg)).prec_shift) as i32)) & ((7 as i32)))) << (((13 as i32)) as u32))))) | ((((((((*(de_cfg)).clip) as i32)) & ((7 as i32)))) << (((16 as i32)) as u32))))) as u32)) | ((((((*(de_cfg)).blend) & ((((15 as i32)) as u32)))) << (((20 as i32)) as u32))));
    shape_ctl = (((((((((*(de_cfg)).thr_quiet) as i32)) & ((255 as i32)))) | ((((((((*(de_cfg)).thr_dieout) as i32)) & ((1023 as i32)))) << (((16 as i32)) as u32))))) as u32);
    de_thr = (((((((((*(de_cfg)).thr_low) as i32)) & ((1023 as i32)))) | ((((((((*(de_cfg)).thr_high) as i32)) & ((1023 as i32)))) << (((16 as i32)) as u32))))) as u32);
    adjust_a = (((((((((((*((((&raw mut (*(de_cfg)).adjust_a)) as *mut i16)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((1023 as i32)))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_a)) as *mut i16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_a)) as *mut i16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((20 as i32)) as u32))))) as u32);
    adjust_b = (((((((((((*((((&raw mut (*(de_cfg)).adjust_b)) as *mut i16)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((1023 as i32)))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_b)) as *mut i16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_b)) as *mut i16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((20 as i32)) as u32))))) as u32);
    adjust_c = (((((((((((*((((&raw mut (*(de_cfg)).adjust_c)) as *mut i16)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((1023 as i32)))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_c)) as *mut i16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((10 as i32)) as u32))))) | ((((((((*((((&raw mut (*(de_cfg)).adjust_c)) as *mut i16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((1023 as i32)))) << (((20 as i32)) as u32))))) as u32);
    sde_reg_write(c, (((((36 as i32)) as u32)).wrapping_add(offset)), sharp_lvl, ((b"QSEED3_DE_SHARPEN + offset\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((40 as i32)) as u32)).wrapping_add(offset)), sharp_ctl, ((b"QSEED3_DE_SHARPEN_CTL + offset\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((44 as i32)) as u32)).wrapping_add(offset)), shape_ctl, ((b"QSEED3_DE_SHAPE_CTL + offset\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((48 as i32)) as u32)).wrapping_add(offset)), de_thr, ((b"QSEED3_DE_THRESHOLD + offset\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((52 as i32)) as u32)).wrapping_add(offset)), adjust_a, ((b"QSEED3_DE_ADJUST_DATA_0 + offset\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((56 as i32)) as u32)).wrapping_add(offset)), adjust_b, ((b"QSEED3_DE_ADJUST_DATA_1 + offset\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((60 as i32)) as u32)).wrapping_add(offset)), adjust_c, ((b"QSEED3_DE_ADJUST_DATA_2 + offset\0".as_ptr()) as *const u8));
}

// source line 451
#[inline(always)]
unsafe extern "C" fn get_scaler_lut(mut scaler3_cfg: *mut sde_hw_scaler3_cfg, mut scaler_version: u32) -> Option<unsafe extern "C" fn(*mut sde_hw_blk_reg_map, *mut sde_hw_scaler3_cfg, u32)> {
    let mut lut_ptr: Option<unsafe extern "C" fn(*mut sde_hw_blk_reg_map, *mut sde_hw_scaler3_cfg, u32)> = Some(_sde_hw_setup_scaler3lite_lut);
    if (!(((*(scaler3_cfg)).lut_flag) != 0)) {
        return (Option::<unsafe extern "C" fn(*mut sde_hw_blk_reg_map, *mut sde_hw_scaler3_cfg, u32)>::None);
    }
    if ((scaler_version) < ((((8196 as i32)) as u32))) {
        lut_ptr = Some(_sde_hw_setup_scaler3_lut);
    }
    return lut_ptr;
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_setup_scaler_cac(mut c: *mut sde_hw_blk_reg_map, mut sspp_blk_off: u32, mut cac_cfg: *mut sde_hw_cac_cfg) {
    let mut phase_step_y_h: u32 = 0 as u32;
    let mut phase_step_y_v: u32 = 0 as u32;
    let mut phase_step_uv_h: u32 = 0 as u32;
    let mut phase_step_uv_v: u32 = 0 as u32;
    let mut preload_re: u32 = 0 as u32;
    let mut thresh_le_y: u32 = 0 as u32;
    let mut thresh_le_uv: u32 = 0 as u32;
    let mut dst_uv: u32 = 0 as u32;
    let mut dst_le_off: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    phase_step_y_h = ((sde_reg_read(c, (((((16 as i32)) as u32)).wrapping_add(sspp_blk_off)))) as u32);
    phase_step_y_v = ((sde_reg_read(c, (((((20 as i32)) as u32)).wrapping_add(sspp_blk_off)))) as u32);
    phase_step_uv_h = ((sde_reg_read(c, (((((24 as i32)) as u32)).wrapping_add(sspp_blk_off)))) as u32);
    phase_step_uv_v = ((sde_reg_read(c, (((((28 as i32)) as u32)).wrapping_add(sspp_blk_off)))) as u32);
    opmode = ((sde_reg_read(c, (((((4 as i32)) as u32)).wrapping_add(sspp_blk_off)))) as u32);
    { let __old = opmode; let __nv = (__old | ((((*(cac_cfg)).cac_mode) << (((1 as i32)) as u32)))); opmode = __nv; __nv };
    { let __old = opmode; let __nv = (__old | ((((((*(cac_cfg)).uv_filter_cfg) & ((((3 as i32)) as u32)))) << (((24 as i32)) as u32)))); opmode = __nv; __nv };
    { let __old = opmode; let __nv = (__old | ((((((*(cac_cfg)).fov_mode) & ((((3 as i32)) as u32)))) << (((20 as i32)) as u32)))); opmode = __nv; __nv };
    { let __old = phase_step_y_h; let __nv = (__old | ((((((((((*((((&raw mut (*(cac_cfg)).cac_le_inc_skip_x)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((29 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_phase_inc_first_x)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) as u32))); phase_step_y_h = __nv; __nv };
    { let __old = phase_step_y_v; let __nv = (__old | ((((((((((((*((((&raw mut (*(cac_cfg)).cac_le_inc_skip_y)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((29 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_phase_inc_first_y)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) | ((((((*((((&raw mut (*(cac_cfg)).cac_re_inc_skip_y)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((30 as i32)) as u32))))) as u32))); phase_step_y_v = __nv; __nv };
    { let __old = phase_step_uv_h; let __nv = (__old | ((((((((((*((((&raw mut (*(cac_cfg)).cac_le_inc_skip_x)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((29 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_phase_inc_first_x)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) as u32))); phase_step_uv_h = __nv; __nv };
    { let __old = phase_step_uv_v; let __nv = (__old | ((((((((((((*((((&raw mut (*(cac_cfg)).cac_le_inc_skip_y)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((29 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_phase_inc_first_y)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((28 as i32)) as u32))))) | ((((((*((((&raw mut (*(cac_cfg)).cac_re_inc_skip_y)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((30 as i32)) as u32))))) as u32))); phase_step_uv_v = __nv; __nv };
    preload_re = (((((((*((((&raw mut (*(cac_cfg)).cac_re_preload_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((24 as i32)) as u32))) | ((((((*((((&raw mut (*(cac_cfg)).cac_re_preload_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((8 as i32)) as u32))));
    thresh_le_y = (((((((*((((&raw mut (*(cac_cfg)).cac_le_thr_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*((((&raw mut (*(cac_cfg)).cac_le_thr_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)))));
    thresh_le_uv = (((((((*((((&raw mut (*(cac_cfg)).cac_le_thr_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*((((&raw mut (*(cac_cfg)).cac_le_thr_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((65535 as i32)) as u32)))));
    dst_uv = (((((((*(cac_cfg)).cac_dst_uv_h) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cac_cfg)).cac_dst_uv_w) & ((((65535 as i32)) as u32)))));
    dst_le_off = (((((((*(cac_cfg)).cac_le_dst_v_offset) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((*(cac_cfg)).cac_le_dst_h_offset) & ((((65535 as i32)) as u32)))));
    sde_reg_write(c, (((((160 as i32)) as u32)).wrapping_add(sspp_blk_off)), preload_re, ((b"QSEED3_CAC_RE_PRELOAD + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((164 as i32)) as u32)).wrapping_add(sspp_blk_off)), (((*((((&raw mut (*(cac_cfg)).cac_re_phase_init_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((2097151 as i32)) as u32))), ((b"QSEED3_CAC_RE_PHASE_INIT_Y_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((168 as i32)) as u32)).wrapping_add(sspp_blk_off)), (((*((((&raw mut (*(cac_cfg)).cac_re_phase_init_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((2097151 as i32)) as u32))), ((b"QSEED3_CAC_RE_PHASE_INIT_UV_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((172 as i32)) as u32)).wrapping_add(sspp_blk_off)), (*((((&raw mut (*(cac_cfg)).cac_le_phase_init2_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"QSEED3_CAC_LE_PHASE_INIT2_Y_H + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((180 as i32)) as u32)).wrapping_add(sspp_blk_off)), (*((((&raw mut (*(cac_cfg)).cac_le_phase_init2_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"QSEED3_CAC_LE_PHASE_INIT2_UV_H + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((176 as i32)) as u32)).wrapping_add(sspp_blk_off)), (*((((&raw mut (*(cac_cfg)).cac_le_phase_init2_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"QSEED3_CAC_LE_PHASE_INIT2_Y_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((184 as i32)) as u32)).wrapping_add(sspp_blk_off)), (*((((&raw mut (*(cac_cfg)).cac_le_phase_init2_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"QSEED3_CAC_LE_PHASE_INIT2_UV_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((188 as i32)) as u32)).wrapping_add(sspp_blk_off)), (*((((&raw mut (*(cac_cfg)).cac_re_phase_init2_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"QSEED3_CAC_RE_PHASE_INIT2_Y_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((192 as i32)) as u32)).wrapping_add(sspp_blk_off)), (*((((&raw mut (*(cac_cfg)).cac_re_phase_init2_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"QSEED3_CAC_RE_PHASE_INIT2_UV_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((196 as i32)) as u32)).wrapping_add(sspp_blk_off)), thresh_le_y, ((b"QSEED3_CAC_LE_Y + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((200 as i32)) as u32)).wrapping_add(sspp_blk_off)), thresh_le_uv, ((b"QSEED3_CAC_LE_UV + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((204 as i32)) as u32)).wrapping_add(sspp_blk_off)), (((((*((((&raw mut (*(cac_cfg)).cac_re_thr_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32)), ((b"QSEED3_CAC_RE_Y + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((208 as i32)) as u32)).wrapping_add(sspp_blk_off)), (((((*((((&raw mut (*(cac_cfg)).cac_re_thr_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32)), ((b"QSEED3_CAC_RE_UV + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((212 as i32)) as u32)).wrapping_add(sspp_blk_off)), dst_uv, ((b"QSEED3_DST_UV_SIZE + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((216 as i32)) as u32)).wrapping_add(sspp_blk_off)), dst_le_off, ((b"QSEED3_DST_LE_OFFSET + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((220 as i32)) as u32)).wrapping_add(sspp_blk_off)), (((((*(cac_cfg)).cac_re_dst_v_offset) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32)), ((b"QSEED3_DST_RE_OFFSET + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((16 as i32)) as u32)).wrapping_add(sspp_blk_off)), phase_step_y_h, ((b"QSEED3_PHASE_STEP_Y_H + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((20 as i32)) as u32)).wrapping_add(sspp_blk_off)), phase_step_y_v, ((b"QSEED3_PHASE_STEP_Y_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((24 as i32)) as u32)).wrapping_add(sspp_blk_off)), phase_step_uv_h, ((b"QSEED3_PHASE_STEP_UV_H + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((28 as i32)) as u32)).wrapping_add(sspp_blk_off)), phase_step_uv_v, ((b"QSEED3_PHASE_STEP_UV_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((4 as i32)) as u32)).wrapping_add(sspp_blk_off)), opmode, ((b"QSEED3_OP_MODE + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((104 as i32)) as u32)).wrapping_add(sspp_blk_off)), (((*(cac_cfg)).cac_asym_phase_step_h) & ((((16777215 as i32)) as u32))), ((b"QSEED3_ASYM_PHASE_STEP_H + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((108 as i32)) as u32)).wrapping_add(sspp_blk_off)), (((*(cac_cfg)).cac_asym_phase_step_v) & ((((16777215 as i32)) as u32))), ((b"QSEED3_ASYM_PHASE_STEP_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((136 as i32)) as u32)).wrapping_add(sspp_blk_off)), (((*(cac_cfg)).cac_re_phase_step_v) & ((((16777215 as i32)) as u32))), ((b"QSEED3_FOV_RE_PHASE_STEP2_V + sspp_blk_off\0".as_ptr()) as *const u8));
    sde_reg_write(c, (((((140 as i32)) as u32)).wrapping_add(sspp_blk_off)), (((*(cac_cfg)).cac_re_asym_phase_step_v) & ((((16777215 as i32)) as u32))), ((b"QSEED3_FOV_RE_ASYM_PHASE_STEP_V + sspp_blk_off\0".as_ptr()) as *const u8));
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_setup_scaler3(mut c: *mut sde_hw_blk_reg_map, mut scaler3_cfg: *mut sde_hw_scaler3_cfg, mut scaler_version: u32, mut scaler_offset: u32, mut format: *const sde_format, mut de_lpf: bool) {
    let mut op_mode: u32 = 0 as u32;
    let mut phase_init: u32 = 0 as u32;
    let mut preload: u32 = 0 as u32;
    let mut src_y_rgb: u32 = 0 as u32;
    let mut src_uv: u32 = 0 as u32;
    let mut dst: u32 = 0 as u32;
    let mut setup_lut: Option<unsafe extern "C" fn(*mut sde_hw_blk_reg_map, *mut sde_hw_scaler3_cfg, u32)> = (Option::<unsafe extern "C" fn(*mut sde_hw_blk_reg_map, *mut sde_hw_scaler3_cfg, u32)>::None);
    let mut de_lpf_blend: u32 = 0 as u32;
    '__lbl_end: {
        op_mode = (0 as u32);
        setup_lut = (Option::<unsafe extern "C" fn(*mut sde_hw_blk_reg_map, *mut sde_hw_scaler3_cfg, u32)>::None);
        de_lpf_blend = (0 as u32);
        if (!(((*(scaler3_cfg)).enable) != 0)) {
            break '__lbl_end;
        }
        { let __old = op_mode; let __nv = (__old | ((((1 as u64)) as u32))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((((*(scaler3_cfg)).y_rgb_filter_cfg) & ((((3 as i32)) as u32)))) << (((16 as i32)) as u32)))); op_mode = __nv; __nv };
        if ((!(format).is_null()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            { let __old = op_mode; let __nv = (__old | ((((4096 as u64)) as u32))); op_mode = __nv; __nv };
            { let __old = op_mode; let __nv = (__old | ((((((*(scaler3_cfg)).uv_filter_cfg) & ((((3 as i32)) as u32)))) << (((24 as i32)) as u32)))); op_mode = __nv; __nv };
        }
        { let __old = op_mode; let __nv = (__old | ((((((*(scaler3_cfg)).blend_cfg) & ((((1 as i32)) as u32)))) << (((31 as i32)) as u32)))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((if ((*(scaler3_cfg)).dir_en) != 0 { (16 as u64) } else { (0 as u64) })) as u32))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((if ((((*(scaler3_cfg)).dir_en) != 0) && (((*(scaler3_cfg)).cor_en) != 0)) { (32 as u64) } else { (0 as u64) })) as u32))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((if ((((*(scaler3_cfg)).dir_en) != 0) && (((*(scaler3_cfg)).dir45_en) != 0)) { (64 as u64) } else { (0 as u64) })) as u32))); op_mode = __nv; __nv };
        { let __old = op_mode; let __nv = (__old | ((((if ((*(scaler3_cfg)).dyn_exp_disabled) != 0 { (8192 as u64) } else { (0 as u64) })) as u32))); op_mode = __nv; __nv };
        preload = (((((((((*((((&raw mut (*(scaler3_cfg)).preload_x)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((127 as i32)) as u32)))) | ((((((*((((&raw mut (*(scaler3_cfg)).preload_y)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(scaler3_cfg)).preload_x)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(scaler3_cfg)).preload_y)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((127 as i32)) as u32)))) << (((24 as i32)) as u32))));
        src_y_rgb = (((((*((((&raw mut (*(scaler3_cfg)).src_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((131071 as i32)) as u32)))) | ((((((*((((&raw mut (*(scaler3_cfg)).src_height)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((131071 as i32)) as u32)))) << (((16 as i32)) as u32))));
        src_uv = (((((*((((&raw mut (*(scaler3_cfg)).src_width)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((131071 as i32)) as u32)))) | ((((((*((((&raw mut (*(scaler3_cfg)).src_height)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((131071 as i32)) as u32)))) << (((16 as i32)) as u32))));
        dst = (((((*(scaler3_cfg)).dst_width) & ((((131071 as i32)) as u32)))) | ((((((*(scaler3_cfg)).dst_height) & ((((131071 as i32)) as u32)))) << (((16 as i32)) as u32))));
        if (((*(scaler3_cfg)).de).enable) != 0 {
            _sde_hw_setup_scaler3_de(c, (((&raw mut (*(scaler3_cfg)).de)) as *mut sde_hw_scaler3_de_cfg), scaler_offset);
            { let __old = op_mode; let __nv = (__old | ((((256 as u64)) as u32))); op_mode = __nv; __nv };
        }
        setup_lut = get_scaler_lut(scaler3_cfg, scaler_version);
        if (setup_lut).is_some() {
            ((setup_lut).unwrap_unchecked())(c, scaler3_cfg, scaler_offset);
        }
        if ((scaler_version) == ((((4098 as i32)) as u32))) {
            phase_init = (((((((((((*((((&raw mut (*(scaler3_cfg)).init_phase_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((63 as i32)))) | ((((((*((((&raw mut (*(scaler3_cfg)).init_phase_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((63 as i32)))) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(scaler3_cfg)).init_phase_x)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((63 as i32)))) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(scaler3_cfg)).init_phase_y)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((63 as i32)))) << (((24 as i32)) as u32))))) as u32);
            sde_reg_write(c, (((((12 as i32)) as u32)).wrapping_add(scaler_offset)), phase_init, ((b"QSEED3_PHASE_INIT + scaler_offset\0".as_ptr()) as *const u8));
        } else {
            sde_reg_write(c, (((((144 as i32)) as u32)).wrapping_add(scaler_offset)), (((((*((((&raw mut (*(scaler3_cfg)).init_phase_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((2097151 as i32)))) as u32), ((b"QSEED3_PHASE_INIT_Y_H + scaler_offset\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((((148 as i32)) as u32)).wrapping_add(scaler_offset)), (((((*((((&raw mut (*(scaler3_cfg)).init_phase_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((2097151 as i32)))) as u32), ((b"QSEED3_PHASE_INIT_Y_V + scaler_offset\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((((152 as i32)) as u32)).wrapping_add(scaler_offset)), (((((*((((&raw mut (*(scaler3_cfg)).init_phase_x)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((2097151 as i32)))) as u32), ((b"QSEED3_PHASE_INIT_UV_H + scaler_offset\0".as_ptr()) as *const u8));
            sde_reg_write(c, (((((156 as i32)) as u32)).wrapping_add(scaler_offset)), (((((*((((&raw mut (*(scaler3_cfg)).init_phase_y)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((2097151 as i32)))) as u32), ((b"QSEED3_PHASE_INIT_UV_V + scaler_offset\0".as_ptr()) as *const u8));
        }
        sde_reg_write(c, (((((16 as i32)) as u32)).wrapping_add(scaler_offset)), (((((*((((&raw mut (*(scaler3_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((16777215 as i32)))) as u32), ((b"QSEED3_PHASE_STEP_Y_H + scaler_offset\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((((20 as i32)) as u32)).wrapping_add(scaler_offset)), (((((*((((&raw mut (*(scaler3_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) & ((16777215 as i32)))) as u32), ((b"QSEED3_PHASE_STEP_Y_V + scaler_offset\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((((24 as i32)) as u32)).wrapping_add(scaler_offset)), (((((*((((&raw mut (*(scaler3_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((16777215 as i32)))) as u32), ((b"QSEED3_PHASE_STEP_UV_H + scaler_offset\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((((28 as i32)) as u32)).wrapping_add(scaler_offset)), (((((*((((&raw mut (*(scaler3_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) & ((16777215 as i32)))) as u32), ((b"QSEED3_PHASE_STEP_UV_V + scaler_offset\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((((32 as i32)) as u32)).wrapping_add(scaler_offset)), preload, ((b"QSEED3_PRELOAD + scaler_offset\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((((64 as i32)) as u32)).wrapping_add(scaler_offset)), src_y_rgb, ((b"QSEED3_SRC_SIZE_Y_RGB_A + scaler_offset\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((((68 as i32)) as u32)).wrapping_add(scaler_offset)), src_uv, ((b"QSEED3_SRC_SIZE_UV + scaler_offset\0".as_ptr()) as *const u8));
        sde_reg_write(c, (((((72 as i32)) as u32)).wrapping_add(scaler_offset)), dst, ((b"QSEED3_DST_SIZE + scaler_offset\0".as_ptr()) as *const u8));
        if de_lpf {
            if ((((*(scaler3_cfg)).de_lpf_flags) & ((((1 as i32)) as u32)))) != 0 {
                de_lpf_blend = (((((((*(scaler3_cfg)).de_lpf_l) & ((((1023 as i32)) as u32)))) | ((((((*(scaler3_cfg)).de_lpf_m) & ((((1023 as i32)) as u32)))) << (((10 as i32)) as u32))))) | ((((((*(scaler3_cfg)).de_lpf_h) & ((((1023 as i32)) as u32)))) << (((20 as i32)) as u32))));
                sde_reg_write(c, (((((100 as i32)) as u32)).wrapping_add(scaler_offset)), de_lpf_blend, ((b"QSEED3_DE_LPF_BLEND + scaler_offset\0".as_ptr()) as *const u8));
            } else {
                sde_reg_write(c, (((((100 as i32)) as u32)).wrapping_add(scaler_offset)), (((1072693248 as i32)) as u32), ((b"QSEED3_DE_LPF_BLEND + scaler_offset\0".as_ptr()) as *const u8));
            }
        }
    } // label: end
    if ((!(format).is_null()) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(format)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw const (*(format)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)))) {
        { let __old = op_mode; let __nv = (__old | ((((16384 as u64)) as u32))); op_mode = __nv; __nv };
    }
    if ((!(format).is_null()) && (((((*(format)).alpha_enable) as i32)) != 0)) {
        { let __old = op_mode; let __nv = (__old | ((((1024 as u64)) as u32))); op_mode = __nv; __nv };
        if ((scaler_version) == ((((4098 as i32)) as u32))) {
            { let __old = op_mode; let __nv = (__old | ((((((*(scaler3_cfg)).alpha_filter_cfg) & ((((1 as i32)) as u32)))) << (((30 as i32)) as u32)))); op_mode = __nv; __nv };
        } else {
            { let __old = op_mode; let __nv = (__old | ((((((*(scaler3_cfg)).alpha_filter_cfg) & ((((3 as i32)) as u32)))) << (((29 as i32)) as u32)))); op_mode = __nv; __nv };
        }
    }
    sde_reg_write(c, (((((4 as i32)) as u32)).wrapping_add(scaler_offset)), op_mode, ((b"QSEED3_OP_MODE + scaler_offset\0".as_ptr()) as *const u8));
}

// source line 676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_csc_matrix_coeff_setup(mut c: *mut sde_hw_blk_reg_map, mut csc_reg_off: u32, mut data: *mut sde_csc_cfg, mut shift_bit: u32) {
    let mut val: u32 = 0 as u32;
    if (((!(!(c).is_null()))) || ((!(!(data).is_null())))) {
        return;
    }
    val = (((((((*((((&raw mut (*(data)).csc_mv)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> ((shift_bit) as u32))) & ((((8191 as i32)) as u32)))) | ((((((((*((((&raw mut (*(data)).csc_mv)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> ((shift_bit) as u32))) & ((((8191 as i32)) as u32)))) << (((16 as i32)) as u32))));
    sde_reg_write(c, csc_reg_off, val, ((b"csc_reg_off\0".as_ptr()) as *const u8));
    val = (((((((*((((&raw mut (*(data)).csc_mv)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> ((shift_bit) as u32))) & ((((8191 as i32)) as u32)))) | ((((((((*((((&raw mut (*(data)).csc_mv)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) >> ((shift_bit) as u32))) & ((((8191 as i32)) as u32)))) << (((16 as i32)) as u32))));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((4 as i32)) as u32))), val, ((b"csc_reg_off + 0x4\0".as_ptr()) as *const u8));
    val = (((((((*((((&raw mut (*(data)).csc_mv)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) >> ((shift_bit) as u32))) & ((((8191 as i32)) as u32)))) | ((((((((*((((&raw mut (*(data)).csc_mv)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) >> ((shift_bit) as u32))) & ((((8191 as i32)) as u32)))) << (((16 as i32)) as u32))));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((8 as i32)) as u32))), val, ((b"csc_reg_off + 0x8\0".as_ptr()) as *const u8));
    val = (((((((*((((&raw mut (*(data)).csc_mv)) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) >> ((shift_bit) as u32))) & ((((8191 as i32)) as u32)))) | ((((((((*((((&raw mut (*(data)).csc_mv)) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) >> ((shift_bit) as u32))) & ((((8191 as i32)) as u32)))) << (((16 as i32)) as u32))));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((12 as i32)) as u32))), val, ((b"csc_reg_off + 0xc\0".as_ptr()) as *const u8));
    val = (((((*((((&raw mut (*(data)).csc_mv)) as *mut u32)).wrapping_offset(((8 as i32)) as isize))) >> ((shift_bit) as u32))) & ((((8191 as i32)) as u32)));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((16 as i32)) as u32))), val, ((b"csc_reg_off + 0x10\0".as_ptr()) as *const u8));
}

// source line 701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_csc_setup(mut c: *mut sde_hw_blk_reg_map, mut csc_reg_off: u32, mut data: *mut sde_csc_cfg, mut csc10: bool) {
    let mut clamp_shift: u32 = (((if (((csc10) as i32)) != 0 { (16 as i32) } else { (8 as i32) })) as u32);
    let mut val: u32 = 0 as u32;
    if (((!(!(c).is_null()))) || ((!(!(data).is_null())))) {
        return;
    }
    sde_hw_csc_matrix_coeff_setup(c, csc_reg_off, data, (((7 as i32)) as u32));
    val = (((((*((((&raw mut (*(data)).csc_pre_lv)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << ((clamp_shift) as u32))) | ((*((((&raw mut (*(data)).csc_pre_lv)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((20 as i32)) as u32))), val, ((b"csc_reg_off + 0x14\0".as_ptr()) as *const u8));
    val = (((((*((((&raw mut (*(data)).csc_pre_lv)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) << ((clamp_shift) as u32))) | ((*((((&raw mut (*(data)).csc_pre_lv)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((24 as i32)) as u32))), val, ((b"csc_reg_off + 0x18\0".as_ptr()) as *const u8));
    val = (((((*((((&raw mut (*(data)).csc_pre_lv)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) << ((clamp_shift) as u32))) | ((*((((&raw mut (*(data)).csc_pre_lv)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((28 as i32)) as u32))), val, ((b"csc_reg_off + 0x1c\0".as_ptr()) as *const u8));
    val = (((((*((((&raw mut (*(data)).csc_post_lv)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << ((clamp_shift) as u32))) | ((*((((&raw mut (*(data)).csc_post_lv)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((32 as i32)) as u32))), val, ((b"csc_reg_off + 0x20\0".as_ptr()) as *const u8));
    val = (((((*((((&raw mut (*(data)).csc_post_lv)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) << ((clamp_shift) as u32))) | ((*((((&raw mut (*(data)).csc_post_lv)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((36 as i32)) as u32))), val, ((b"csc_reg_off + 0x24\0".as_ptr()) as *const u8));
    val = (((((*((((&raw mut (*(data)).csc_post_lv)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) << ((clamp_shift) as u32))) | ((*((((&raw mut (*(data)).csc_post_lv)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((40 as i32)) as u32))), val, ((b"csc_reg_off + 0x28\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((44 as i32)) as u32))), (*((((&raw mut (*(data)).csc_pre_bv)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"csc_reg_off + 0x2c\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((48 as i32)) as u32))), (*((((&raw mut (*(data)).csc_pre_bv)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"csc_reg_off + 0x30\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((52 as i32)) as u32))), (*((((&raw mut (*(data)).csc_pre_bv)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"csc_reg_off + 0x34\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((56 as i32)) as u32))), (*((((&raw mut (*(data)).csc_post_bv)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"csc_reg_off + 0x38\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((60 as i32)) as u32))), (*((((&raw mut (*(data)).csc_post_bv)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((b"csc_reg_off + 0x3c\0".as_ptr()) as *const u8));
    sde_reg_write(c, ((csc_reg_off).wrapping_add((((64 as i32)) as u32))), (*((((&raw mut (*(data)).csc_post_bv)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), ((b"csc_reg_off + 0x40\0".as_ptr()) as *const u8));
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_copy_formats(mut dst_list: *mut sde_format_extended, mut dst_list_size: u32, mut dst_list_pos: u32, mut src_list: *const sde_format_extended, mut src_list_size: u32) -> u32 {
    let mut cur_pos: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    if (((((!(!(dst_list).is_null()))) || ((!(!(src_list).is_null()))))) || (((dst_list_pos) >= (((dst_list_size).wrapping_sub((((1 as i32)) as u32))))))) {
        return (0 as u32);
    }
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = dst_list_pos; cur_pos = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; { let __old = cur_pos; let __nv = (__old).wrapping_add(1); cur_pos = __nv; __nv } }; }
            if !(((((((cur_pos) < (((dst_list_size).wrapping_sub((((1 as i32)) as u32)))))) && (((i) < (src_list_size))))) && ((((*(src_list).wrapping_offset((i) as isize))).fourcc_format) != 0))) { break '__kf_loop_1; }
            (*(dst_list).wrapping_offset((cur_pos) as isize)) = (*(src_list).wrapping_offset((i) as isize));
        }
    }
    ((*(dst_list).wrapping_offset((cur_pos) as isize))).fourcc_format = (0 as u32);
    return i;
}

