// ===========================================================================
// LAYER 1: Module Core Logic — sde_plane
// Source: qcom/opensource/display-drivers/msm/sde/sde_plane.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t47_trace_sde_perf_set_qos_luts"]
    fn trace_sde_perf_set_qos_luts(pnum: u32, fmt: u32, mode: u32, danger_lut: u32, safe_lut: u32, creq_lut: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut plane_prop_array: [i32; 49] = unsafe { { let mut __init: [i32; 49] = core::mem::zeroed();
__init[0] = (((4294443551 as u32)) as i32);
__init } };
    pub static sde_plane_danger_enable: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_plane_danger_read);
__init.write = Some(_sde_plane_danger_write);
__init } };
    pub static sde_plane_funcs: drm_plane_funcs = unsafe { { let mut __init: drm_plane_funcs = core::mem::zeroed();
__init.update_plane = Some(drm_atomic_helper_update_plane);
__init.disable_plane = Some(drm_atomic_helper_disable_plane);
__init.destroy = Some(sde_plane_destroy);
__init.atomic_set_property = Some(sde_plane_atomic_set_property);
__init.atomic_get_property = Some(sde_plane_atomic_get_property);
__init.atomic_create_state = Some(sde_plane_create_state);
__init.atomic_duplicate_state = Some(sde_plane_duplicate_state);
__init.atomic_destroy_state = Some(sde_plane_destroy_state);
__init.late_register = Some(sde_plane_late_register);
__init.early_unregister = Some(sde_plane_early_unregister);
__init.format_mod_supported = Some(sde_plane_format_mod_supported);
__init } };
    pub static sde_plane_helper_funcs: drm_plane_helper_funcs = unsafe { { let mut __init: drm_plane_helper_funcs = core::mem::zeroed();
__init.prepare_fb = Some(sde_plane_prepare_fb);
__init.cleanup_fb = Some(sde_plane_cleanup_fb);
__init.atomic_check = Some(sde_plane_atomic_check);
__init.atomic_update = Some(sde_plane_atomic_update);
__init } };
}
use __globals::plane_prop_array;
use __globals::sde_plane_danger_enable;
use __globals::sde_plane_funcs;
use __globals::sde_plane_helper_funcs;

// source line 84
unsafe extern "C" fn _sde_plane_get_kms(mut plane: *mut drm_plane) -> *mut sde_kms {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).dev).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    }
    r#priv = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
    if (!(!(r#priv).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    }
    return { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
}

// source line 96
unsafe extern "C" fn _sde_plane_get_hw_ctl(mut plane: *const drm_plane, mut old_state: *mut drm_plane_state) -> *mut sde_hw_ctl {
    let mut pstate: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut drm_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut mixer: *mut sde_crtc_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_mixer);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (!(!(plane).is_null())) {
        __drm_err(((b"Invalid plane %pK\n\0".as_ptr()) as *const u8), plane);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    }
    pstate = (*(plane)).state;
    if (!(!(pstate).is_null())) {
        __drm_err(((b"Invalid plane state %pK\n\0".as_ptr()) as *const u8), pstate);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    }
    drm_crtc = (*(pstate)).crtc;
    if (!(!(drm_crtc).is_null())) {
        if ((!(old_state).is_null()) && (!((*(old_state)).crtc).is_null())) {
            drm_crtc = (*(old_state)).crtc;
        }
        if (!(!(drm_crtc).is_null())) {
            __drm_err(((b"Invalid drm_crtc %pK\n\0".as_ptr()) as *const u8), drm_crtc);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
        }
    }
    sde_crtc = { {
}
(((((((drm_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        __drm_err(((b"invalid sde_crtc %pK\n\0".as_ptr()) as *const u8), sde_crtc);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    }
    mixer = (((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer);
    if (!(!(mixer).is_null())) {
        __drm_err(((b"invalid mixer %pK\n\0".as_ptr()) as *const u8), mixer);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    }
    ctl = (*(mixer)).hw_ctl;
    if (!(!(mixer).is_null())) {
        __drm_err(((b"invalid ctl %pK\n\0".as_ptr()) as *const u8), ctl);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    }
    return ctl;
}

// source line 148
unsafe extern "C" fn _sde_plane_setup_panel_stacking(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state) {
    let mut cfg: *mut sde_hw_pipe_line_insertion_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pipe_line_insertion_cfg);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut h_start: u32 = (0 as u32);
    let mut h_total: u32 = (0 as u32);
    let mut y_start: u32 = (0 as u32);
    let mut dpstate: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut drm_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut ret: i32 = 0 as i32;
    if (((((!(!(psde).is_null()))) || ((!(!(((*(psde)).base).state).is_null()))))) || ((!(!((*(((*(psde)).base).state)).crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid plane psde %p or drm plane state or drm crtc\n\0".as_ptr()) as *const u8), ((b"_sde_plane_setup_panel_stacking\0".as_ptr()) as *const u8), (159 as i32), psde) };
        return;
    }
    dpstate = ((*(psde)).base).state;
    drm_crtc = (*(dpstate)).crtc;
    cstate = { {
}
((((((((*(drm_crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(psde)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((34 as i32)) as u64), (((((&raw mut (*(psde)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((34 as i32)) as u64), (((((&raw mut (*(psde)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    cfg = (((&raw mut (*(pstate)).line_insertion_cfg)) as *mut sde_hw_pipe_line_insertion_cfg);
    memset(((cfg) as *mut core::ffi::c_void), (0 as i32), (20u64));
    if (!((((*(cstate)).line_insertion).padding_height) != 0)) {
        return;
    }
    ret = sde_crtc_calc_vpadding_param((*((*(((*(psde)).base).state)).crtc)).state, ((((*(pstate)).base).crtc_y) as u32), ((*(pstate)).base).crtc_h, (((&raw mut (y_start))) as *mut u32), (((&raw mut (h_start))) as *mut u32), (((&raw mut (h_total))) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to calculate vpadding parameters\n\0".as_ptr()) as *const u8), ((b"_sde_plane_setup_panel_stacking\0".as_ptr()) as *const u8), (179 as i32)) };
        return;
    }
    (*(cfg)).enable = ((1 as i32)) != 0;
    (*(cfg)).dummy_lines = ((*(cstate)).line_insertion).padding_dummy;
    (*(cfg)).active_lines = ((*(cstate)).line_insertion).padding_active;
    (*(cfg)).first_active_lines = h_start;
    (*(cfg)).dst_h = h_total;
    { let __lp = ((&raw mut (((*(psde)).pipe_cfg).dst_rect).y)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((y_start).wrapping_sub(((((*(pstate)).base).crtc_y) as u32)))) as u16)); *__lp = __nv; __nv };
}

// source line 191
unsafe extern "C" fn sde_plane_enabled(mut state: *const drm_plane_state) -> bool {
    return ((((!(state).is_null()) && (!((*(state)).fb).is_null()))) && (!((*(state)).crtc).is_null()));
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_is_sec_ui_allowed(mut plane: *mut drm_plane) -> bool {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    if (!(!(plane).is_null())) {
        return ((0 as i32)) != 0;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    return (!(((((*(psde)).features) & ((2097152 as u64)))) != 0));
}

// source line 208
#[inline(always)]
unsafe extern "C" fn sde_plane_in_cac_fetch_mode(mut pstate: *mut sde_plane_state) -> bool {
    let mut cac_mode: i32 = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    return ((((cac_mode) == ((2 as i32)))) || (((cac_mode) == ((8 as i32)))));
}

// source line 216
#[inline(always)]
unsafe extern "C" fn sde_plane_has_cac_enabled(mut psde: *mut sde_plane) -> bool {
    return ((((((*(psde)).features) & ((1099511627776 as u64)))) != 0) || (((((*(psde)).features) & ((2199023255552 as u64)))) != 0));
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_setup_src_split_order(mut plane: *mut drm_plane, mut rect_mode: u32, mut enable: bool) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut cac_pref_lm: u32 = 0 as u32;
    let mut cac_mode: i32 = 0 as i32;
    let mut cac_type: i32 = 0 as i32;
    if (!(!(plane).is_null())) {
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    if (((((sde_plane_in_cac_fetch_mode(pstate)) as i32)) != 0) && (((((rect_mode) == ((((1 as i32)) as u32)))) || (((rect_mode) == ((((2 as i32)) as u32))))))) {
        cac_mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as i32);
        cac_type = (if (((*((*(psde)).catalog)).cac_version) == ((((41 as i32)) as u32))) { (1 as i32) } else { (0 as i32) });
        cac_pref_lm = (*((((((((&raw const (*((*(psde)).pipe_sblk)).cac_lm_pref)) as *const [u32; 2])).wrapping_offset((cac_type) as isize))) as *const u32)).wrapping_offset((((rect_mode).wrapping_sub((((1 as i32)) as u32)))) as isize));
        enable = ((if ((cac_pref_lm) == ((((255 as i32)) as u32))) { ((enable) as u32) } else { { let __a: u32 = cac_pref_lm; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b } })) != 0;
    }
    if (((*((*(psde)).pipe_hw)).ops).set_src_split_order).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).set_src_split_order).unwrap_unchecked())((*(psde)).pipe_hw, rect_mode, enable);
    }
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_set_sid(mut plane: *mut drm_plane, mut vm: u32) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_set_sid\0".as_ptr()) as *const u8), (267 as i32)) };
        return;
    }
    r#priv = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid KMS reference\n\0".as_ptr()) as *const u8), ((b"sde_plane_set_sid\0".as_ptr()) as *const u8), (273 as i32)) };
        return;
    }
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    sde_hw_set_sspp_sid((*(sde_kms)).hw_sid, (*(psde)).pipe, vm, (*(sde_kms)).catalog);
}

// source line 283
unsafe extern "C" fn _sde_plane_set_qos_lut(mut plane: *mut drm_plane, mut crtc: *mut drm_crtc, mut fb: *mut drm_framebuffer) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut frame_rate: u32 = 0 as u32;
    let mut qos_count: u32 = 0 as u32;
    let mut fps_index: u32 = (0 as u32);
    let mut lut_index: u32 = 0 as u32;
    let mut creq_lut_index: u32 = 0 as u32;
    let mut ds_lut_index: u32 = 0 as u32;
    let mut perf: *mut sde_perf_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_perf_cfg);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut inline_rot: bool = ((0 as i32)) != 0;
    let mut landscape: bool = ((0 as i32)) != 0;
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut fl_require0: u32 = (0 as u32);
    if (((!(!(plane).is_null()))) || ((!(!(fb).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_qos_lut\0".as_ptr()) as *const u8), (298 as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    if (((((!(!((*(psde)).pipe_hw).is_null()))) || ((!(!((*(psde)).pipe_sblk).is_null()))))) || ((!(!((*(psde)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_qos_lut\0".as_ptr()) as *const u8), (306 as i32)) };
        return;
    } else {
        if (!((((*((*(psde)).pipe_hw)).ops).setup_qos_lut).is_some())) {
            return;
        } else {
            if sde_plane_in_cac_fetch_mode(pstate) {
                memset((((((&raw mut (*(psde)).pipe_qos_cfg)) as *mut sde_hw_pipe_qos_cfg)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                ((((*((*(psde)).pipe_hw)).ops).setup_qos_lut).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).pipe_qos_cfg)) as *mut sde_hw_pipe_qos_cfg));
                return;
            }
        }
    }
    mode = (((&raw mut (*((*(crtc)).state)).adjusted_mode)) as *mut drm_display_mode);
    landscape = ((if (((((*(mode)).hdisplay) as i32)) > ((((*(mode)).vdisplay) as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
    frame_rate = ((drm_mode_vrefresh((((((&raw mut (*(crtc)).mode)) as *mut drm_display_mode)) as *const drm_display_mode))) as u32);
    perf = (((&raw mut (*((*(psde)).catalog)).perf)) as *mut sde_perf_cfg);
    qos_count = (*(perf)).qos_refresh_count;
    '__kf_loop_1: while ((((fps_index) < (qos_count))) && (!((*(perf)).qos_refresh_rate).is_null())) {
        if ((((frame_rate) <= ((*((*(perf)).qos_refresh_rate).wrapping_offset((fps_index) as isize))))) || (((fps_index) == (((qos_count).wrapping_sub((((1 as i32)) as u32))))))) {
            break '__kf_loop_1;
        }
        { let __old = fps_index; let __nv = (__old).wrapping_add(1); fps_index = __nv; __old };
    }
    if (*(psde)).is_rt_pipe {
        if core::hint::likely(((((((!((*(psde)).cached_fmt).is_null()) && ((((*(psde)).cached_fourcc) == ((*((*(fb)).format)).format))))) && ((((*(psde)).cached_modifier) == ((*(fb)).modifier))))) && ((!((memcmp((((((&raw mut (*(psde)).cached_pitches)) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut (*(fb)).pitches)) as *mut u32)) as *const core::ffi::c_void), (16u64))) != 0))))) {
            fmt = (*(psde)).cached_fmt;
        } else {
            fmt = sde_get_sde_format_ext((*((*(fb)).format)).format, (*(fb)).modifier);
            (*(psde)).cached_fmt = fmt;
            (*(psde)).cached_fourcc = (*((*(fb)).format)).format;
            (*(psde)).cached_modifier = (*(fb)).modifier;
            memcpy((((((&raw mut (*(psde)).cached_pitches)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(fb)).pitches)) as *mut u32)) as *const core::ffi::c_void), (16u64));
        }
        inline_rot = ((((*(pstate)).rotation) & ((((2 as i32)) as u32)))) != 0;
        if (((((inline_rot) as i32)) != 0) && (((if !((*(psde)).catalog).is_null() { ((((sde_format_validate_fmt((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms), fmt, (((*((*(psde)).catalog)).inline_rot_restricted_formats) as *const sde_format_extended))) == ((0 as i32)))) as i32) } else { (0 as i32) })) != 0)) {
            lut_index = (((6 as i32)) as u32);
        } else {
            if inline_rot {
                lut_index = (((5 as i32)) as u32);
            } else {
                if ((!(fmt).is_null()) && ((((*(fmt)).fetch_mode) == ((0 as u32))))) {
                    lut_index = (0 as u32);
                } else {
                    lut_index = (((1 as i32)) as u32);
                }
            }
        }
    } else {
        lut_index = (((if (((((*(psde)).wb_usage_type) == ((((2 as i32)) as u32)))) || ((((*(psde)).wb_usage_type) == ((((3 as i32)) as u32))))) { (7 as i32) } else { (2 as i32) })) as u32);
    }
    creq_lut_index = ((lut_index).wrapping_mul((((2 as i32)) as u32)));
    if (((*(psde)).scaler3_cfg).enable) != 0 {
        { let __old = creq_lut_index; let __nv = __old.wrapping_add((((1 as i32)) as u32)); creq_lut_index = __nv; __nv };
    }
    { let __old = creq_lut_index; let __nv = __old.wrapping_add(((((fps_index).wrapping_mul((((9 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))); creq_lut_index = __nv; __nv };
    ((*(psde)).pipe_qos_cfg).creq_lut = (*((*(perf)).creq_lut).wrapping_offset((creq_lut_index) as isize));
    ds_lut_index = ((lut_index).wrapping_mul((((2 as i32)) as u32)));
    if landscape {
        if ((((*((*(psde)).catalog)).qos_target_time_ns) != 0) && (((*(sde_crtc)).line_time_in_ns) != 0)) {
            fl_require0 = { let __a: u32 = (*((*(psde)).catalog)).qos_target_time_ns; let __b: u32 = (((*(sde_crtc)).line_time_in_ns).wrapping_mul((((2 as i32)) as u32))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        if (((!((fl_require0) != 0))) || (((((fl_require0) as f64)) < ((4.5 as f64))))) {
            { let __old = ds_lut_index; let __nv = __old.wrapping_add((((1 as i32)) as u32)); ds_lut_index = __nv; __nv };
        }
    }
    { let __old = ds_lut_index; let __nv = __old.wrapping_add(((((fps_index).wrapping_mul((((9 as i32)) as u32)))).wrapping_mul((((2 as i32)) as u32)))); ds_lut_index = __nv; __nv };
    ((*(psde)).pipe_qos_cfg).danger_lut = (((*((*(perf)).danger_lut).wrapping_offset((ds_lut_index) as isize))) as u32);
    ((*(psde)).pipe_qos_cfg).safe_lut = (((*((*(perf)).safe_lut).wrapping_offset((ds_lut_index) as isize))) as u32);
    trace_sde_perf_set_qos_luts((((*(psde)).pipe).wrapping_sub((((1 as i32)) as u32))), (if !(fmt).is_null() { ((*(fmt)).base).pixel_format } else { (0 as u32) }), (if !(fmt).is_null() { (*(fmt)).fetch_mode } else { (0 as u32) }), ((*(psde)).pipe_qos_cfg).danger_lut, ((*(psde)).pipe_qos_cfg).safe_lut, ((*(psde)).pipe_qos_cfg).creq_lut);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%u: pnum:%d fmt:%4.4s fps:%d mode:%d lut[0x%x,0x%x 0x%llx] rt:%d type:%d\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, (((*(psde)).pipe).wrapping_sub((((1 as i32)) as u32))), (if !(fmt).is_null() { (((((&raw const ((*(fmt)).base).pixel_format)) as *const u32)) as *mut u8) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) }), frame_rate, (if !(fmt).is_null() { (*(fmt)).fetch_mode } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(psde)).pipe_qos_cfg).danger_lut, ((*(psde)).pipe_qos_cfg).safe_lut, ((*(psde)).pipe_qos_cfg).creq_lut, (((*(psde)).is_rt_pipe) as i32), (*(psde)).wb_usage_type);
        } else {
            (0 as i32);
        }
    }
    ((((*((*(psde)).pipe_hw)).ops).setup_qos_lut).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).pipe_qos_cfg)) as *mut sde_hw_pipe_qos_cfg));
}

// source line 400
unsafe extern "C" fn _sde_plane_set_qos_ctrl(mut plane: *mut drm_plane, mut enable: bool, mut flags: u32) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_qos_ctrl\0".as_ptr()) as *const u8), (407 as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    if (((!(!((*(psde)).pipe_hw).is_null()))) || ((!(!((*(psde)).pipe_sblk).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_qos_ctrl\0".as_ptr()) as *const u8), (415 as i32)) };
        return;
    } else {
        if (!((((*((*(psde)).pipe_hw)).ops).setup_qos_ctrl).is_some())) {
            return;
        }
    }
    if (((flags) & ((((1 as i32)) as u32)))) != 0 {
        ((*(psde)).pipe_qos_cfg).creq_vblank = (*((*(psde)).pipe_sblk)).creq_vblank;
        ((*(psde)).pipe_qos_cfg).danger_vblank = (*((*(psde)).pipe_sblk)).danger_vblank;
        ((*(psde)).pipe_qos_cfg).vblank_en = enable;
    }
    if (((flags) & ((((2 as i32)) as u32)))) != 0 {
        ((*(psde)).pipe_qos_cfg).vblank_en = ((0 as i32)) != 0;
        ((*(psde)).pipe_qos_cfg).creq_vblank = (0 as u32);
        ((*(psde)).pipe_qos_cfg).danger_vblank = (0 as u32);
    }
    if (((flags) & ((((4 as i32)) as u32)))) != 0 {
        ((*(psde)).pipe_qos_cfg).danger_safe_en = enable;
    }
    if (!((*(psde)).is_rt_pipe)) {
        ((*(psde)).pipe_qos_cfg).vblank_en = ((0 as i32)) != 0;
        ((*(psde)).pipe_qos_cfg).danger_safe_en = ((0 as i32)) != 0;
    }
    if sde_plane_in_cac_fetch_mode(pstate) {
        ((*(psde)).pipe_qos_cfg).vblank_en = ((0 as i32)) != 0;
        ((*(psde)).pipe_qos_cfg).danger_safe_en = ((0 as i32)) != 0;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%u: pnum:%d ds:%d vb:%d pri[0x%x, 0x%x] is_rt:%d\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, (((*(psde)).pipe).wrapping_sub((((1 as i32)) as u32))), ((((*(psde)).pipe_qos_cfg).danger_safe_en) as i32), ((((*(psde)).pipe_qos_cfg).vblank_en) as i32), ((*(psde)).pipe_qos_cfg).creq_vblank, ((*(psde)).pipe_qos_cfg).danger_vblank, (((*(psde)).is_rt_pipe) as i32));
        } else {
            (0 as i32);
        }
    }
    ((((*((*(psde)).pipe_hw)).ops).setup_qos_ctrl).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).pipe_qos_cfg)) as *mut sde_hw_pipe_qos_cfg));
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_set_revalidate(mut plane: *mut drm_plane, mut enable: bool) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    if (!(!(plane).is_null())) {
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    (*(psde)).revalidate = enable;
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_danger_signal_ctrl(mut plane: *mut drm_plane, mut enable: bool) -> i32 {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        if (!(!(plane).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_plane_danger_signal_ctrl\0".as_ptr()) as *const u8), (477 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
        if (!((*(psde)).is_rt_pipe)) {
            break '__lbl_end;
        }
        rc = pm_runtime_resume_and_get((*((*(plane)).dev)).dev);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"sde_plane_danger_signal_ctrl\0".as_ptr()) as *const u8), (488 as i32), rc) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_plane_danger_signal_ctrl\0".as_ptr()) as *const u8), (489 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
            return rc;
        }
        _sde_plane_set_qos_ctrl(plane, enable, (((4 as i32)) as u32));
        pm_runtime_put_sync((*((*(plane)).dev)).dev);
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 506
unsafe extern "C" fn _sde_plane_set_ot_limit(mut plane: *mut drm_plane, mut crtc: *mut drm_crtc) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut ot_params: sde_vbif_set_ot_params = core::mem::zeroed::<sde_vbif_set_ot_params>();
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((((!(!(plane).is_null()))) || ((!(!((*(plane)).dev).is_null()))))) || ((!(!(crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments plane %d crtc %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_ot_limit\0".as_ptr()) as *const u8), (516 as i32), (((!(!(plane).is_null()))) as i32), (((!(!(crtc).is_null()))) as i32)) };
        return;
    }
    r#priv = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid KMS reference\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_ot_limit\0".as_ptr()) as *const u8), (522 as i32)) };
        return;
    }
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if (!(!((*(psde)).pipe_hw).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid pipe reference\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_ot_limit\0".as_ptr()) as *const u8), (529 as i32)) };
        return;
    }
    memset((((((&raw mut (ot_params))) as *mut sde_vbif_set_ot_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (ot_params).xin_id = (*((*((*(psde)).pipe_hw)).cap)).xin_id;
    (ot_params).num = (*((*(psde)).pipe_hw)).idx;
    (ot_params).width = (((((*(psde)).pipe_cfg).src_rect).w) as u32);
    (ot_params).height = (((((*(psde)).pipe_cfg).src_rect).h) as u32);
    (ot_params).is_wfd = ((if ((((((*(psde)).is_rt_pipe) as i32)) != 0) || ((((*(psde)).wb_usage_type) == ((((2 as i32)) as u32))))) { (0 as i32) } else { (1 as i32) })) != 0;
    (ot_params).frame_rate = ((drm_mode_vrefresh((((((&raw mut (*(crtc)).mode)) as *mut drm_display_mode)) as *const drm_display_mode))) as u32);
    (ot_params).vbif_idx = (0 as u32);
    (ot_params).clk_ctrl = (*((*((*(psde)).pipe_hw)).cap)).clk_ctrl;
    (ot_params).rd = ((1 as i32)) != 0;
    sde_vbif_set_ot_limit(sde_kms, (((&raw mut (ot_params))) as *mut sde_vbif_set_ot_params));
}

// source line 552
unsafe extern "C" fn _sde_plane_set_qos_remap(mut plane: *mut drm_plane) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut qos_params: sde_vbif_set_qos_params = core::mem::zeroed::<sde_vbif_set_qos_params>();
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_qos_remap\0".as_ptr()) as *const u8), (560 as i32)) };
        return;
    }
    r#priv = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid KMS reference\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_qos_remap\0".as_ptr()) as *const u8), (566 as i32)) };
        return;
    }
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if (!(!((*(psde)).pipe_hw).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid pipe reference\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_qos_remap\0".as_ptr()) as *const u8), (573 as i32)) };
        return;
    }
    if (*(psde)).is_virtual {
        return;
    }
    memset((((((&raw mut (qos_params))) as *mut sde_vbif_set_qos_params)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    (qos_params).vbif_idx = (0 as u32);
    (qos_params).clk_ctrl = (*((*((*(psde)).pipe_hw)).cap)).clk_ctrl;
    (qos_params).xin_id = (*((*((*(psde)).pipe_hw)).cap)).xin_id;
    (qos_params).num = (((*((*(psde)).pipe_hw)).idx).wrapping_sub((((1 as i32)) as u32)));
    if (*(psde)).is_rt_pipe {
        (qos_params).client_type = (0 as u32);
    } else {
        (qos_params).client_type = (((if (((*(psde)).wb_usage_type) == ((((2 as i32)) as u32))) { (5 as i32) } else { (1 as i32) })) as u32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d pipe:%d vbif:%d xin:%d rt:%d, clk_ctrl:%d\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, (qos_params).num, (qos_params).vbif_idx, (qos_params).xin_id, (qos_params).client_type, (qos_params).clk_ctrl);
        } else {
            (0 as i32);
        }
    }
    sde_vbif_set_qos_remap(sde_kms, (((&raw mut (qos_params))) as *mut sde_vbif_set_qos_params));
}

// source line 605
unsafe extern "C" fn _sde_plane_set_ts_prefill(mut plane: *mut drm_plane, mut pstate: *mut sde_plane_state) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut cfg: sde_hw_pipe_ts_cfg = core::mem::zeroed::<sde_hw_pipe_ts_cfg>();
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\0".as_ptr()) as *const u8), ((b"_sde_plane_set_ts_prefill\0".as_ptr()) as *const u8), (614 as i32)) };
        return;
    }
    r#priv = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid KMS reference\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_ts_prefill\0".as_ptr()) as *const u8), (620 as i32)) };
        return;
    }
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if (!(!((*(psde)).pipe_hw).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid pipe reference\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_ts_prefill\0".as_ptr()) as *const u8), (627 as i32)) };
        return;
    }
    if (((!(!((*(psde)).pipe_hw).is_null()))) || ((!((((*((*(psde)).pipe_hw)).ops).setup_ts_prefill).is_some())))) {
        return;
    }
    _sde_plane_set_qos_ctrl(plane, ((0 as i32)) != 0, (((2 as i32)) as u32));
    memset((((((&raw mut (cfg))) as *mut sde_hw_pipe_ts_cfg)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (cfg).size = (if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((28 as i32)) as isize))).value } else { (0 as u64) });
    (cfg).time = (if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((29 as i32)) as isize))).value } else { (0 as u64) });
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d size:%llu time:%llu\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, (cfg).size, (cfg).time);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_set_ts_prefill\0".as_ptr()) as *const u8), (644 as i32), (4 as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (cfg).size, (cfg).time, (3235823343 as u32));
    ((((*((*(psde)).pipe_hw)).ops).setup_ts_prefill).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (cfg))) as *mut sde_hw_pipe_ts_cfg), (*(pstate)).multirect_index);
}

// source line 650
unsafe extern "C" fn _sde_plane_set_input_fence(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut fd: u64) {
    if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), plane %d state %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_input_fence\0".as_ptr()) as *const u8), (655 as i32), (((!(!(psde).is_null()))) as i32), (((!(!(pstate).is_null()))) as i32)) };
        return;
    }
    if !((*(pstate)).input_fence).is_null() {
        sde_sync_put((*(pstate)).input_fence);
    }
    if ((fd) == ((0 as u64))) {
        (*(pstate)).input_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } else {
        (*(pstate)).input_fence = sde_sync_get(fd);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d 0x%llX\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), fd);
        } else {
            (0 as i32);
        }
    }
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_dump_input_fence(mut plane: *mut drm_plane) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut input_fence: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_dump_input_fence\0".as_ptr()) as *const u8), (679 as i32)) };
    } else {
        if (!(!((*(plane)).state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid state\n\0".as_ptr()) as *const u8), ((b"sde_plane_dump_input_fence\0".as_ptr()) as *const u8), (681 as i32), (if !({ {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) }).is_null() { (((*({ {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) })).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        } else {
            psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
            pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
            input_fence = (*(pstate)).input_fence;
            if !(input_fence).is_null() {
                sde_fence_dump(((input_fence) as *mut dma_fence));
            }
        }
    }
}

// source line 692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_is_sw_fence_signaled(mut plane: *mut drm_plane) -> bool {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_is_sw_fence_signaled\0".as_ptr()) as *const u8), (699 as i32)) };
    } else {
        if (!(!((*(plane)).state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid state\n\0".as_ptr()) as *const u8), ((b"sde_plane_is_sw_fence_signaled\0".as_ptr()) as *const u8), (701 as i32), (if !({ {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) }).is_null() { (((*({ {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) })).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        } else {
            psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
            pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
            if !((*(pstate)).input_fence).is_null() {
                fence = (((*(pstate)).input_fence) as *mut dma_fence);
                return dma_fence_is_signaled(fence);
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_wait_input_fence(mut plane: *mut drm_plane, mut wait_ms: u32, mut error_status: *mut i32) -> i32 {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut prefix: u32 = 0 as u32;
    let mut input_fence: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut rc: i64 = 0 as i64;
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_wait_input_fence\0".as_ptr()) as *const u8), (725 as i32)) };
    } else {
        if (!(!((*(plane)).state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid state\n\0".as_ptr()) as *const u8), ((b"sde_plane_wait_input_fence\0".as_ptr()) as *const u8), (727 as i32), (if !({ {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) }).is_null() { (((*({ {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) })).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        } else {
            psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
            pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
            input_fence = (*(pstate)).input_fence;
            if !(input_fence).is_null() {
                prefix = sde_sync_get_name_prefix(input_fence);
                rc = sde_sync_wait(input_fence, ((wait_ms) as i64), error_status);
                match ((rc) as i128) {
                    0 => '__kf_sw_1: {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d %ums timeout on %08X fd %lld\n\0".as_ptr()) as *const u8), ((b"sde_plane_wait_input_fence\0".as_ptr()) as *const u8), (741 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), wait_ms, prefix, (if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((22 as i32)) as isize))).value } else { (0 as u64) })) };
                        sde_kms_timeline_status((*(plane)).dev);
                        ret = ((110 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    },
                    -512 => '__kf_sw_1: {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d %ums wait interrupted on %08X\n\0".as_ptr()) as *const u8), ((b"sde_plane_wait_input_fence\0".as_ptr()) as *const u8), (748 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), wait_ms, prefix) };
                        (*(psde)).is_error = ((1 as i32)) != 0;
                        ret = ((512 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    },
                    -22 => '__kf_sw_1: {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid fence param for %08X\n\0".as_ptr()) as *const u8), ((b"sde_plane_wait_input_fence\0".as_ptr()) as *const u8), (755 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), prefix) };
                        (*(psde)).is_error = ((1 as i32)) != 0;
                        ret = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    },
                    -9 => '__kf_sw_1: {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                { {
}
_printk(((b"\x016[drm] plane%d spec fd signaled on bind failure fd %lld\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, (if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((22 as i32)) as isize))).value } else { (0 as u64) })) };
                            } else {
                                { {
}
_printk(((b"\x016[drm:%s:%d] plane%d spec fd signaled on bind failure fd %lld\n\0".as_ptr()) as *const u8), ((b"sde_plane_wait_input_fence\0".as_ptr()) as *const u8), (762 as i32), ((*(plane)).base).id, (if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((22 as i32)) as isize))).value } else { (0 as u64) })) };
                            }
                        }
                        ret = (0 as i32);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d signaled\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                            } else {
                                (0 as i32);
                            }
                        }
                        ret = (0 as i32);
                        break '__kf_sw_1;
                    },
                }
                if (ret) != 0 {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_plane_wait_input_fence\0".as_ptr()) as *const u8), (772 as i32), ((-1i128) as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (ret).wrapping_neg(), prefix, (60333 as i32), (3235823343 as u32));
                } else {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_plane_wait_input_fence\0".as_ptr()) as *const u8), (774 as i32), (4 as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (ret).wrapping_neg(), prefix, (3235823343 as u32));
                }
            } else {
                ret = (0 as i32);
            }
        }
    }
    return ret;
}

// source line 786
unsafe extern "C" fn _sde_plane_get_aspace(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut aspace: *mut *mut msm_gem_address_space) -> i32 {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut mode: i32 = 0 as i32;
    if (((((!(!(psde).is_null()))) || ((!(!(pstate).is_null()))))) || ((!(!(aspace).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_plane_get_aspace\0".as_ptr()) as *const u8), (795 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    kms = _sde_plane_get_kms((((&raw mut (*(psde)).base)) as *mut drm_plane));
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_plane_get_aspace\0".as_ptr()) as *const u8), (801 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            (*(aspace)) = (*((((&raw mut (*(kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize));
            if (!(!((*(aspace))).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(aspace)) = (*((((&raw mut (*(kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((2 as i32)) as isize));
            if (!(!((*(aspace))).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            (*(aspace)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid fb_translation mode:%d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_get_aspace\0".as_ptr()) as *const u8), (824 as i32), mode) };
            return ((14 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 831
#[inline(always)]
unsafe extern "C" fn _sde_plane_set_scanout(mut plane: *mut drm_plane, mut pstate: *mut sde_plane_state, mut pipe_cfg: *mut sde_hw_pipe_cfg, mut fb: *mut drm_framebuffer) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    let mut ret: i32 = 0 as i32;
    let mut mode: i32 = 0 as i32;
    let mut secure: bool = ((0 as i32)) != 0;
    if (((((((!(!(plane).is_null()))) || ((!(!(pstate).is_null()))))) || ((!(!(pipe_cfg).is_null()))))) || ((!(!(fb).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), plane %d state %d cfg %d fb %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scanout\0".as_ptr()) as *const u8), (844 as i32), (((!(!(plane).is_null()))) as i32), (((!(!(pstate).is_null()))) as i32), (((!(!(pipe_cfg).is_null()))) as i32), (((!(!(fb).is_null()))) as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if (!(!((*(psde)).pipe_hw).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid pipe_hw\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scanout\0".as_ptr()) as *const u8), (850 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    if sde_plane_in_cac_fetch_mode(pstate) {
        ret = sde_format_populate_layout((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space), fb, (((&raw mut (*(pipe_cfg)).layout)) as *mut sde_hw_fmt_layout));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d format populate layout failed\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scanout\0".as_ptr()) as *const u8), (862 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        }
        return;
    }
    ret = _sde_plane_get_aspace(psde, pstate, (((&raw mut (aspace))) as *mut *mut msm_gem_address_space));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d Failed to get aspace %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scanout\0".as_ptr()) as *const u8), (868 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        return;
    }
    if ((!(aspace).is_null()) && (((((*(pstate)).defer_prepare_fb) as i32)) != 0)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_set_scanout\0".as_ptr()) as *const u8), (879 as i32), ((-1i128) as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(psde)).pipe, (((*(aspace)).domain_attached) as i32), (3235823343 as u32));
        ret = msm_framebuffer_prepare(fb, (*(pstate)).aspace);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to prepare framebuffer %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scanout\0".as_ptr()) as *const u8), (883 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            return;
        }
        (*(pstate)).defer_prepare_fb = ((0 as i32)) != 0;
    }
    mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    if ((((mode) == ((1 as i32)))) || (((mode) == ((3 as i32))))) {
        secure = ((1 as i32)) != 0;
    }
    ret = sde_format_populate_layout(aspace, fb, (((&raw mut (*(pipe_cfg)).layout)) as *mut sde_hw_fmt_layout));
    if ((ret) == (((11 as i32)).wrapping_neg())) {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d not updating same src addrs\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    } else {
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to get format layout, %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scanout\0".as_ptr()) as *const u8), (896 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            (*(psde)).is_error = ((1 as i32)) != 0;
        } else {
            if (((*((*(psde)).pipe_hw)).ops).setup_sourceaddress).is_some() {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_set_scanout\0".as_ptr()) as *const u8), (916 as i32), (4 as i32), (*((*(psde)).pipe_hw)).idx, ((*(pipe_cfg)).layout).width, ((*(pipe_cfg)).layout).height, (*((((&raw mut ((*(pipe_cfg)).layout).plane_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(pipe_cfg)).layout).plane_size)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(pipe_cfg)).layout).plane_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(pipe_cfg)).layout).plane_size)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(pipe_cfg)).layout).plane_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(pipe_cfg)).layout).plane_size)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(pipe_cfg)).layout).plane_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut ((*(pipe_cfg)).layout).plane_size)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*(pstate)).multirect_index, ((secure) as i32), (3235823343 as u32));
                ((((*((*(psde)).pipe_hw)).ops).setup_sourceaddress).unwrap_unchecked())((*(psde)).pipe_hw, pipe_cfg, (*(pstate)).multirect_index);
            }
        }
    }
}

// source line 922
unsafe extern "C" fn _sde_plane_setup_scaler3_lut(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state) -> i32 {
    let mut cfg: *mut sde_hw_scaler3_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_scaler3_cfg);
    let mut ret: i32 = (0 as i32);
    if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args\n\0".as_ptr()) as *const u8), ((b"_sde_plane_setup_scaler3_lut\0".as_ptr()) as *const u8), (929 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cfg = (((&raw mut (*(psde)).scaler3_cfg)) as *mut sde_hw_scaler3_cfg);
    (*(cfg)).dir_lut = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (*(cfg)).dir_len)) as *mut u64), (((3 as i32)) as u32))) as *mut u32);
    (*(cfg)).cir_lut = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (*(cfg)).cir_len)) as *mut u64), (((4 as i32)) as u32))) as *mut u32);
    (*(cfg)).sep_lut = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (*(cfg)).sep_len)) as *mut u64), (((5 as i32)) as u32))) as *mut u32);
    if (((((!(!((*(cfg)).dir_lut).is_null()))) || ((!(!((*(cfg)).cir_lut).is_null()))))) || ((!(!((*(cfg)).sep_lut).is_null())))) {
        ret = ((61 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 952
unsafe extern "C" fn _sde_plane_setup_scaler3lite_lut(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state) -> i32 {
    let mut cfg: *mut sde_hw_scaler3_cfg = (((&raw mut (*(psde)).scaler3_cfg)) as *mut sde_hw_scaler3_cfg);
    (*(cfg)).sep_lut = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (*(cfg)).sep_len)) as *mut u64), (((5 as i32)) as u32))) as *mut u32);
    return (if !((*(cfg)).sep_lut).is_null() { (0 as i32) } else { ((61 as i32)).wrapping_neg() });
}

// source line 967
unsafe extern "C" fn _sde_plane_setup_scaler3(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut fmt: *const sde_format, mut chroma_subsmpl_h: u32, mut chroma_subsmpl_v: u32) {
    let mut decimated: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut src_w: u32 = 0 as u32;
    let mut src_h: u32 = 0 as u32;
    let mut dst_w: u32 = 0 as u32;
    let mut dst_h: u32 = 0 as u32;
    let mut src_h_pre_down: u32 = 0 as u32;
    let mut scale_cfg: *mut sde_hw_scaler3_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_scaler3_cfg);
    let mut pre_down_supported: bool = ((((*(psde)).features) & ((33554432 as u64)))) != 0;
    let mut inline_rotation: bool = ((((*(pstate)).rotation) & ((((2 as i32)) as u32)))) != 0;
    if (((((!(!(fmt).is_null()))) || ((!((chroma_subsmpl_h) != 0))))) || ((!((chroma_subsmpl_v) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fmt %d smp_h %d smp_v %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_setup_scaler3\0".as_ptr()) as *const u8), (978 as i32), (((!(!(fmt).is_null()))) as i32), chroma_subsmpl_h, chroma_subsmpl_v) };
        return;
    }
    scale_cfg = (((&raw mut (*(psde)).scaler3_cfg)) as *mut sde_hw_scaler3_cfg);
    src_w = (((((*(psde)).pipe_cfg).src_rect).w) as u32);
    src_h = (((((*(psde)).pipe_cfg).src_rect).h) as u32);
    dst_w = (((((*(psde)).pipe_cfg).dst_rect).w) as u32);
    dst_h = (((((*(psde)).pipe_cfg).dst_rect).h) as u32);
    memset(((scale_cfg) as *mut core::ffi::c_void), (0 as i32), (536u64));
    memset((((((&raw mut (*(psde)).pixel_ext)) as *mut sde_hw_pixel_ext)) as *mut core::ffi::c_void), (0 as i32), (324u64));
    if inline_rotation {
        let mut __tmp: u32 = src_w;
        src_w = src_h;
        src_h = __tmp;
    }
    decimated = ((((src_w).wrapping_add((((((((1 as i32)) << ((((((*(psde)).pipe_cfg).horz_decimation) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32)))) >> ((((((*(psde)).pipe_cfg).horz_decimation) as i32)) as u32));
    (*((((&raw mut (*(scale_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (({ let mut x_: i32 = (2097152 as i32);
let mut n_: u32 = decimated;
let mut d_: u32 = dst_w;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
    decimated = ((((src_h).wrapping_add((((((((1 as i32)) << ((((((*(psde)).pipe_cfg).vert_decimation) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32)))) >> ((((((*(psde)).pipe_cfg).vert_decimation) as i32)) as u32));
    (*((((&raw mut (*(scale_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (({ let mut x_: i32 = (2097152 as i32);
let mut n_: u32 = decimated;
let mut d_: u32 = dst_h;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
    (*((((&raw mut (*(scale_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (({ let __a: u32 = (((*((((&raw mut (*(scale_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32); let __b: u32 = chroma_subsmpl_v; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    (*((((&raw mut (*(scale_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (({ let __a: u32 = (((*((((&raw mut (*(scale_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32); let __b: u32 = chroma_subsmpl_h; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    (*((((&raw mut (*(scale_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(scale_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (*(scale_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(scale_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (*(scale_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(scale_cfg)).phase_step_x)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (*(scale_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(scale_cfg)).phase_step_y)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            src_h_pre_down = src_h;
            if (((((pre_down_supported) as i32)) != 0) && ((((inline_rotation) as i32)) != 0)) {
                if ((((i) == ((0 as u32)))) && (((src_h) > ({ let mut x_: u32 = dst_h;
let mut n_: i32 = (11 as i32);
let mut d_: i32 = (5 as i32);
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = ((d_) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = ((d_) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u32)))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(((n_) as u32))); let __b: u32 = ((d_) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) })))) {
                    src_h_pre_down = { let __a: u32 = src_h; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
            }
            (*((((&raw mut (*(scale_cfg)).src_width)) as *mut u32)).wrapping_offset((i) as isize)) = ((((src_w).wrapping_add((((((((1 as i32)) << ((((((*(psde)).pipe_cfg).horz_decimation) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32)))) >> ((((((*(psde)).pipe_cfg).horz_decimation) as i32)) as u32));
            (*((((&raw mut (*(scale_cfg)).src_height)) as *mut u32)).wrapping_offset((i) as isize)) = ((((src_h_pre_down).wrapping_add((((((((1 as i32)) << ((((((*(psde)).pipe_cfg).vert_decimation) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32)))) >> ((((((*(psde)).pipe_cfg).vert_decimation) as i32)) as u32));
            if ((((i) == ((((1 as i32)) as u32)))) || (((i) == ((((2 as i32)) as u32))))) {
                { let __lp = ((((((&raw mut (*(scale_cfg)).src_width)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = chroma_subsmpl_h; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(scale_cfg)).src_height)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = chroma_subsmpl_v; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
            }
            (*((((&raw mut (*(scale_cfg)).preload_x)) as *mut u32)).wrapping_offset((i) as isize)) = ((*((*(psde)).pipe_sblk)).scaler_blk).h_preload;
            (*((((&raw mut (*(scale_cfg)).preload_y)) as *mut u32)).wrapping_offset((i) as isize)) = ((*((*(psde)).pipe_sblk)).scaler_blk).v_preload;
            if inline_rotation {
                (*((((&raw mut ((*(psde)).pixel_ext).num_ext_pxls_top)) as *mut i32)).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(scale_cfg)).src_width)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                (*((((&raw mut ((*(psde)).pixel_ext).num_ext_pxls_left)) as *mut i32)).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(scale_cfg)).src_height)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
            } else {
                (*((((&raw mut ((*(psde)).pixel_ext).num_ext_pxls_top)) as *mut i32)).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(scale_cfg)).src_height)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                (*((((&raw mut ((*(psde)).pixel_ext).num_ext_pxls_left)) as *mut i32)).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(scale_cfg)).src_width)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
            }
        }
    }
    if (((((((((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) && (((src_h) == (dst_h))))) && (((src_w) == (dst_w))))) && ((!(inline_rotation))))) || (((*(pstate)).multirect_mode) != 0)) {
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d setting bilinear: src:%dx%d dst:%dx%d chroma:%dx%d fmt:%x\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), src_w, src_h, dst_w, dst_h, chroma_subsmpl_v, chroma_subsmpl_h, ((*(fmt)).base).pixel_format);
        } else {
            (0 as i32);
        }
    }
    (*(scale_cfg)).dst_width = dst_w;
    (*(scale_cfg)).dst_height = dst_h;
    (*(scale_cfg)).y_rgb_filter_cfg = (((3 as i32)) as u32);
    (*(scale_cfg)).uv_filter_cfg = (((3 as i32)) as u32);
    (*(scale_cfg)).alpha_filter_cfg = (((1 as i32)) as u32);
    (*(scale_cfg)).lut_flag = (0 as u32);
    (*(scale_cfg)).blend_cfg = (((1 as i32)) as u32);
    (*(scale_cfg)).enable = (((1 as i32)) as u32);
    (*(scale_cfg)).dyn_exp_disabled = (0 as u32);
}

// source line 1097
unsafe extern "C" fn _sde_plane_setup_scaler2(mut psde: *mut sde_plane, mut src: u32, mut dst: u32, mut phase_steps: *mut u32, mut filter: *mut u32, mut fmt: *const sde_format, mut chroma_subsampling: u32) -> i32 {
    if (((((((!(!(psde).is_null()))) || ((!(!(phase_steps).is_null()))))) || ((!(!(filter).is_null()))))) || ((!(!(fmt).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), plane %d phase %d filter %d fmt %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_setup_scaler2\0".as_ptr()) as *const u8), (1105 as i32), (((!(!(psde).is_null()))) as i32), (((!(!(phase_steps).is_null()))) as i32), (((!(!(filter).is_null()))) as i32), (((!(!(fmt).is_null()))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(phase_steps).wrapping_offset(((0 as i32)) as isize)) = { let mut x_: i32 = (2097152 as i32);
let mut n_: u32 = src;
let mut d_: u32 = dst;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    (*(phase_steps).wrapping_offset(((1 as i32)) as isize)) = { let __a: u32 = (*(phase_steps).wrapping_offset(((0 as i32)) as isize)); let __b: u32 = chroma_subsampling; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(phase_steps).wrapping_offset(((2 as i32)) as isize)) = (*(phase_steps).wrapping_offset(((1 as i32)) as isize));
    (*(phase_steps).wrapping_offset(((3 as i32)) as isize)) = (*(phase_steps).wrapping_offset(((0 as i32)) as isize));
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0) || (((src) != (dst)))) {
        (*(filter).wrapping_offset(((3 as i32)) as isize)) = (((if ((src) <= (dst)) { (1 as i32) } else { (2 as i32) })) as u32);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
            (*(filter).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u32);
            (*(filter).wrapping_offset(((1 as i32)) as isize)) = (*(filter).wrapping_offset(((3 as i32)) as isize));
        } else {
            (*(filter).wrapping_offset(((0 as i32)) as isize)) = (*(filter).wrapping_offset(((3 as i32)) as isize));
            (*(filter).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
        }
    } else {
        (*(filter).wrapping_offset(((0 as i32)) as isize)) = (((4 as i32)) as u32);
        (*(filter).wrapping_offset(((1 as i32)) as isize)) = (((4 as i32)) as u32);
        (*(filter).wrapping_offset(((3 as i32)) as isize)) = (((4 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 1155
unsafe extern "C" fn _sde_plane_setup_pixel_ext(mut psde: *mut sde_plane, mut src: u32, mut dst: u32, mut decimated_src: u32, mut phase_steps: *mut u32, mut out_src: *mut u32, mut out_edge1: *mut i32, mut out_edge2: *mut i32, mut filter: *mut u32, mut fmt: *const sde_format, mut chroma_subsampling: u32, mut post_compare: bool) {
    let mut edge1: i64 = 0 as i64;
    let mut edge2: i64 = 0 as i64;
    let mut caf: i64 = 0 as i64;
    let mut src_work: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    if ((((((((((((!(psde).is_null()) && (!(phase_steps).is_null()))) && (!(out_src).is_null()))) && (!(out_edge1).is_null()))) && (!(out_edge2).is_null()))) && (!(filter).is_null()))) && (!(fmt).is_null())) {
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0) && ((((*(filter))) == ((((3 as i32)) as u32))))) {
            caf = (((2097152 as i32)) as i64);
        } else {
            caf = (0 as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                src_work = decimated_src;
                if ((((i) == ((1 as i32)))) || (((i) == ((2 as i32))))) {
                    { let __old = src_work; let __nv = { let __b: u32 = chroma_subsampling; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; src_work = __nv; __nv };
                }
                if post_compare {
                    src = src_work;
                }
                if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) && (((src) == (dst)))) {
                    edge1 = (0 as i64);
                    edge2 = (0 as i64);
                } else {
                    if ((dst) >= (src)) {
                        edge1 = (((32768 as i32)) as i64);
                        { let __old = edge1; let __nv = __old.wrapping_sub(caf); edge1 = __nv; __nv };
                        edge2 = (((32768 as i32)) as i64);
                        { let __old = edge2; let __nv = __old.wrapping_add(((((((dst).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((*((phase_steps).wrapping_offset((i) as isize)))))) as i64)); edge2 = __nv; __nv };
                        { let __old = edge2; let __nv = __old.wrapping_sub(((((((src_work).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((2097152 as i32)) as u32)))) as i64)); edge2 = __nv; __nv };
                        { let __old = edge2; let __nv = __old.wrapping_add(caf); edge2 = __nv; __nv };
                        edge2 = (edge2).wrapping_neg();
                    } else {
                        edge1 = (0 as i64);
                        edge2 = ((((((dst).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((*((phase_steps).wrapping_offset((i) as isize)))))) as i64);
                        { let __old = edge2; let __nv = __old.wrapping_sub(((((((src_work).wrapping_sub((((1 as i32)) as u32)))).wrapping_mul((((2097152 as i32)) as u32)))) as i64)); edge2 = __nv; __nv };
                        { let __old = edge2; let __nv = __old.wrapping_add((((*((phase_steps).wrapping_offset((i) as isize)))) as i64)); edge2 = __nv; __nv };
                        edge2 = (edge2).wrapping_neg();
                    }
                }
                caf = (0 as i64);
                (*((out_src).wrapping_offset((i) as isize))) = src_work;
                if ((edge1) >= ((0 as i64))) {
                    tmp = ((((edge1) as u32)) as i32);
                    { let __old = tmp; let __nv = (__old >> (((21 as i32)) as u32)); tmp = __nv; __nv };
                    (*((out_edge1).wrapping_offset((i) as isize))) = (tmp).wrapping_neg();
                } else {
                    tmp = (((((edge1).wrapping_neg()) as u32)) as i32);
                    (*((out_edge1).wrapping_offset((i) as isize))) = ((((((tmp).wrapping_add((2097152 as i32)))).wrapping_sub((1 as i32)))) >> (((21 as i32)) as u32));
                }
                if ((edge2) >= ((0 as i64))) {
                    tmp = ((((edge2) as u32)) as i32);
                    { let __old = tmp; let __nv = (__old >> (((21 as i32)) as u32)); tmp = __nv; __nv };
                    (*((out_edge2).wrapping_offset((i) as isize))) = (tmp).wrapping_neg();
                } else {
                    tmp = (((((edge2).wrapping_neg()) as u32)) as i32);
                    (*((out_edge2).wrapping_offset((i) as isize))) = ((((((tmp).wrapping_add((2097152 as i32)))).wrapping_sub((1 as i32)))) >> (((21 as i32)) as u32));
                }
            }
        }
    }
}

// source line 1233
#[inline(always)]
unsafe extern "C" fn _sde_plane_setup_csc(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut format_is_yuv: bool) {
    static sde_csc_YUV2RGB_601L: sde_csc_cfg = unsafe { { let mut __init: sde_csc_cfg = core::mem::zeroed();
__init.csc_mv[0] = (((76288 as i32)) as u32);
__init.csc_mv[1] = (0 as u32);
__init.csc_mv[2] = (((104576 as i32)) as u32);
__init.csc_mv[3] = (((76288 as i32)) as u32);
__init.csc_mv[4] = (4294941568 as u32);
__init.csc_mv[5] = (4294914048 as u32);
__init.csc_mv[6] = (((76288 as i32)) as u32);
__init.csc_mv[7] = (((132224 as i32)) as u32);
__init.csc_mv[8] = (0 as u32);
__init.csc_pre_bv[0] = (((65520 as i32)) as u32);
__init.csc_pre_bv[1] = (((65408 as i32)) as u32);
__init.csc_pre_bv[2] = (((65408 as i32)) as u32);
__init.csc_post_bv[0] = (0 as u32);
__init.csc_post_bv[1] = (0 as u32);
__init.csc_post_bv[2] = (0 as u32);
__init.csc_pre_lv[0] = (((16 as i32)) as u32);
__init.csc_pre_lv[1] = (((235 as i32)) as u32);
__init.csc_pre_lv[2] = (((16 as i32)) as u32);
__init.csc_pre_lv[3] = (((240 as i32)) as u32);
__init.csc_pre_lv[4] = (((16 as i32)) as u32);
__init.csc_pre_lv[5] = (((240 as i32)) as u32);
__init.csc_post_lv[0] = (0 as u32);
__init.csc_post_lv[1] = (((255 as i32)) as u32);
__init.csc_post_lv[2] = (0 as u32);
__init.csc_post_lv[3] = (((255 as i32)) as u32);
__init.csc_post_lv[4] = (0 as u32);
__init.csc_post_lv[5] = (((255 as i32)) as u32);
__init } };
    static sde_csc10_YUV2RGB_601L: sde_csc_cfg = unsafe { { let mut __init: sde_csc_cfg = core::mem::zeroed();
__init.csc_mv[0] = (((76288 as i32)) as u32);
__init.csc_mv[1] = (0 as u32);
__init.csc_mv[2] = (((104576 as i32)) as u32);
__init.csc_mv[3] = (((76288 as i32)) as u32);
__init.csc_mv[4] = (4294941568 as u32);
__init.csc_mv[5] = (4294914048 as u32);
__init.csc_mv[6] = (((76288 as i32)) as u32);
__init.csc_mv[7] = (((132224 as i32)) as u32);
__init.csc_mv[8] = (0 as u32);
__init.csc_pre_bv[0] = (((65472 as i32)) as u32);
__init.csc_pre_bv[1] = (((65024 as i32)) as u32);
__init.csc_pre_bv[2] = (((65024 as i32)) as u32);
__init.csc_post_bv[0] = (0 as u32);
__init.csc_post_bv[1] = (0 as u32);
__init.csc_post_bv[2] = (0 as u32);
__init.csc_pre_lv[0] = (((64 as i32)) as u32);
__init.csc_pre_lv[1] = (((940 as i32)) as u32);
__init.csc_pre_lv[2] = (((64 as i32)) as u32);
__init.csc_pre_lv[3] = (((960 as i32)) as u32);
__init.csc_pre_lv[4] = (((64 as i32)) as u32);
__init.csc_pre_lv[5] = (((960 as i32)) as u32);
__init.csc_post_lv[0] = (0 as u32);
__init.csc_post_lv[1] = (((1023 as i32)) as u32);
__init.csc_post_lv[2] = (0 as u32);
__init.csc_post_lv[3] = (((1023 as i32)) as u32);
__init.csc_post_lv[4] = (0 as u32);
__init.csc_post_lv[5] = (((1023 as i32)) as u32);
__init } };
    if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"_sde_plane_setup_csc\0".as_ptr()) as *const u8), (1266 as i32)) };
        return;
    }
    mutex_lock((((&raw mut ((*(psde)).property_info).property_lock)) as *mut mutex));
    if (!(format_is_yuv)) {
        (*(pstate)).csc_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_csc_cfg);
        mutex_unlock((((&raw mut ((*(psde)).property_info).property_lock)) as *mut mutex));
        return;
    }
    if !((*(pstate)).csc_usr_ptr).is_null() {
        (*(pstate)).csc_ptr = (*(pstate)).csc_usr_ptr;
    } else {
        if ((((32 as u64)) & ((*(psde)).features))) != 0 {
            (*(pstate)).csc_ptr = (((((&raw const (sde_csc10_YUV2RGB_601L))) as *const sde_csc_cfg)) as *mut sde_csc_cfg);
        } else {
            (*(pstate)).csc_ptr = (((((&raw const (sde_csc_YUV2RGB_601L))) as *const sde_csc_cfg)) as *mut sde_csc_cfg);
        }
    }
    mutex_unlock((((&raw mut ((*(psde)).property_info).property_lock)) as *mut mutex));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d using 0x%X 0x%X 0x%X...\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((((&raw mut (*((*(pstate)).csc_ptr)).csc_mv)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((*(pstate)).csc_ptr)).csc_mv)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((*(pstate)).csc_ptr)).csc_mv)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
        } else {
            (0 as i32);
        }
    }
}

// source line 1291
unsafe extern "C" fn sde_color_process_plane_setup(mut plane: *mut drm_plane) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut hue: u32 = 0 as u32;
    let mut saturation: u32 = 0 as u32;
    let mut value: u32 = 0 as u32;
    let mut contrast: u32 = 0 as u32;
    let mut memcol: *mut drm_msm_memcol = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_memcol);
    let mut vig_gamut: *mut drm_msm_3d_gamut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_3d_gamut);
    let mut igc: *mut drm_msm_igc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_igc_lut);
    let mut gc: *mut drm_msm_pgc_lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_pgc_lut);
    let mut memcol_sz: u64 = (0 as u64);
    let mut size: u64 = (0 as u64);
    let mut hw_cfg: sde_hw_cp_cfg = core::mem::zeroed::<sde_hw_cp_cfg>();
    let mut ctl: *mut sde_hw_ctl = _sde_plane_get_hw_ctl(((plane) as *const drm_plane), (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state));
    let mut fp16_igc: bool = false;
    let mut fp16_unmult: bool = false;
    let mut ucsc_unmult: bool = false;
    let mut ucsc_alpha_dither: bool = false;
    let mut ucsc_gc: i32 = 0 as i32;
    let mut ucsc_igc: i32 = 0 as i32;
    let mut fp16_gc: *mut drm_msm_fp16_gc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_fp16_gc);
    let mut fp16_csc: *mut drm_msm_fp16_csc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_fp16_csc);
    let mut ucsc_csc: *mut drm_msm_ucsc_csc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ucsc_csc);
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    hue = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((23 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((*((*(psde)).pipe_hw)).ops).setup_pa_hue).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).setup_pa_hue).unwrap_unchecked())((*(psde)).pipe_hw, (((((&raw mut (hue))) as *mut u32)) as *mut core::ffi::c_void));
    }
    saturation = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((*((*(psde)).pipe_hw)).ops).setup_pa_sat).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).setup_pa_sat).unwrap_unchecked())((*(psde)).pipe_hw, (((((&raw mut (saturation))) as *mut u32)) as *mut core::ffi::c_void));
    }
    value = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((25 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((*((*(psde)).pipe_hw)).ops).setup_pa_val).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).setup_pa_val).unwrap_unchecked())((*(psde)).pipe_hw, (((((&raw mut (value))) as *mut u32)) as *mut core::ffi::c_void));
    }
    contrast = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((26 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((*((*(psde)).pipe_hw)).ops).setup_pa_cont).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).setup_pa_cont).unwrap_unchecked())((*(psde)).pipe_hw, (((((&raw mut (contrast))) as *mut u32)) as *mut core::ffi::c_void));
    }
    if (((*((*(psde)).pipe_hw)).ops).setup_pa_memcolor).is_some() {
        memcol = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (memcol_sz))) as *mut u64), (((6 as i32)) as u32))) as *mut drm_msm_memcol);
        ((((*((*(psde)).pipe_hw)).ops).setup_pa_memcolor).unwrap_unchecked())((*(psde)).pipe_hw, (0 as u32), ((memcol) as *mut core::ffi::c_void));
        memcol = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (memcol_sz))) as *mut u64), (((7 as i32)) as u32))) as *mut drm_msm_memcol);
        ((((*((*(psde)).pipe_hw)).ops).setup_pa_memcolor).unwrap_unchecked())((*(psde)).pipe_hw, (((1 as i32)) as u32), ((memcol) as *mut core::ffi::c_void));
        memcol = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (memcol_sz))) as *mut u64), (((8 as i32)) as u32))) as *mut drm_msm_memcol);
        ((((*((*(psde)).pipe_hw)).ops).setup_pa_memcolor).unwrap_unchecked())((*(psde)).pipe_hw, (((2 as i32)) as u32), ((memcol) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((32 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_vig_gamut).is_some())) {
        vig_gamut = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (size))) as *mut u64), (((9 as i32)) as u32))) as *mut drm_msm_3d_gamut);
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = ((size) as u32);
        (hw_cfg).payload = ((vig_gamut) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_vig_gamut).unwrap_unchecked())((*(psde)).pipe_hw, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((64 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_vig_igc).is_some())) {
        igc = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (size))) as *mut u64), (((10 as i32)) as u32))) as *mut drm_msm_igc_lut);
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = ((size) as u32);
        (hw_cfg).payload = ((igc) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_vig_igc).unwrap_unchecked())((*(psde)).pipe_hw, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((128 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_dma_igc).is_some())) {
        igc = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (size))) as *mut u64), (((11 as i32)) as u32))) as *mut drm_msm_igc_lut);
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = ((size) as u32);
        (hw_cfg).payload = ((igc) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_dma_igc).unwrap_unchecked())((*(psde)).pipe_hw, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void), (*(pstate)).multirect_index);
    }
    if ((((((*(pstate)).dirty) & ((((256 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_dma_gc).is_some())) {
        gc = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (size))) as *mut u64), (((12 as i32)) as u32))) as *mut drm_msm_pgc_lut);
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = ((size) as u32);
        (hw_cfg).payload = ((gc) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_dma_gc).unwrap_unchecked())((*(psde)).pipe_hw, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void), (*(pstate)).multirect_index);
    }
    if ((((((*(pstate)).dirty) & ((((1024 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_fp16_igc).is_some())) {
        fp16_igc = (!((!(((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((33 as i32)) as isize))).value } else { (0 as u64) })) != 0))));
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = (((1u64)) as u32);
        (hw_cfg).payload = (((((&raw mut (fp16_igc))) as *mut bool)) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_fp16_igc).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((2048 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_fp16_gc).is_some())) {
        fp16_gc = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (size))) as *mut u64), (((13 as i32)) as u32))) as *mut drm_msm_fp16_gc);
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = ((size) as u32);
        (hw_cfg).payload = ((fp16_gc) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_fp16_gc).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((4096 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_fp16_csc).is_some())) {
        fp16_csc = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (size))) as *mut u64), (((14 as i32)) as u32))) as *mut drm_msm_fp16_csc);
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = ((size) as u32);
        (hw_cfg).payload = ((fp16_csc) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_fp16_csc).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((8192 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_fp16_unmult).is_some())) {
        fp16_unmult = (!((!(((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((34 as i32)) as isize))).value } else { (0 as u64) })) != 0))));
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = (((1u64)) as u32);
        (hw_cfg).payload = (((((&raw mut (fp16_unmult))) as *mut bool)) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_fp16_unmult).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((16384 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_igc).is_some())) {
        ucsc_igc = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((43 as i32)) as isize))).value } else { (0 as u64) })) as i32);
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = (((4u64)) as u32);
        (hw_cfg).payload = (((((&raw mut (ucsc_igc))) as *mut i32)) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_igc).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((32768 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_gc).is_some())) {
        ucsc_gc = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((44 as i32)) as isize))).value } else { (0 as u64) })) as i32);
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = (((4u64)) as u32);
        (hw_cfg).payload = (((((&raw mut (ucsc_gc))) as *mut i32)) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_gc).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((65536 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_csc).is_some())) {
        ucsc_csc = ((msm_property_get_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (size))) as *mut u64), (((16 as i32)) as u32))) as *mut drm_msm_ucsc_csc);
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = ((size) as u32);
        (hw_cfg).payload = ((ucsc_csc) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_csc).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((131072 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_unmult).is_some())) {
        ucsc_unmult = (!((!(((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((35 as i32)) as isize))).value } else { (0 as u64) })) != 0))));
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = (((1u64)) as u32);
        (hw_cfg).payload = (((((&raw mut (ucsc_unmult))) as *mut bool)) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_unmult).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
    if ((((((*(pstate)).dirty) & ((((262144 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_alpha_dither).is_some())) {
        ucsc_alpha_dither = (!((!(((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((36 as i32)) as isize))).value } else { (0 as u64) })) != 0))));
        (hw_cfg).last_feature = (0 as u32);
        (hw_cfg).ctl = ((ctl) as *mut core::ffi::c_void);
        (hw_cfg).len = (((1u64)) as u32);
        (hw_cfg).payload = (((((&raw mut (ucsc_alpha_dither))) as *mut bool)) as *mut core::ffi::c_void);
        ((((*((*(psde)).pipe_hw)).ops).setup_ucsc_alpha_dither).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((((&raw mut (hw_cfg))) as *mut sde_hw_cp_cfg)) as *mut core::ffi::c_void));
    }
}

// source line 1523
unsafe extern "C" fn _sde_plane_setup_scaler(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut fmt: *const sde_format, mut color_fill: bool) {
    let mut pe: *mut sde_hw_pixel_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pixel_ext);
    let mut chroma_subsmpl_h: u32 = 0 as u32;
    let mut chroma_subsmpl_v: u32 = 0 as u32;
    let mut info: *const drm_format_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_format_info);
    if (((((!(!(psde).is_null()))) || ((!(!(fmt).is_null()))))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), plane %d fmt %d state %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_setup_scaler\0".as_ptr()) as *const u8), (1533 as i32), (((!(!(psde).is_null()))) as i32), (((!(!(fmt).is_null()))) as i32), (((!(!(pstate).is_null()))) as i32)) };
        return;
    }
    memcpy((((((&raw mut (*(psde)).scaler3_cfg)) as *mut sde_hw_scaler3_cfg)) as *mut core::ffi::c_void), (((((&raw mut (*(pstate)).scaler3_cfg)) as *mut sde_hw_scaler3_cfg)) as *const core::ffi::c_void), (536u64));
    memcpy((((((&raw mut (*(psde)).pixel_ext)) as *mut sde_hw_pixel_ext)) as *mut core::ffi::c_void), (((((&raw mut (*(pstate)).pixel_ext)) as *mut sde_hw_pixel_ext)) as *const core::ffi::c_void), (324u64));
    info = drm_format_info(((*(fmt)).base).pixel_format);
    pe = (((&raw mut (*(psde)).pixel_ext)) as *mut sde_hw_pixel_ext);
    ((*(psde)).pipe_cfg).horz_decimation = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((20 as i32)) as isize))).value } else { (0 as u64) })) as u8);
    ((*(psde)).pipe_cfg).vert_decimation = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((21 as i32)) as isize))).value } else { (0 as u64) })) as u8);
    chroma_subsmpl_h = (((if (((((*(psde)).pipe_cfg).horz_decimation) as i32)) != 0 { (1 as i32) } else { (((*(info)).hsub) as i32) })) as u32);
    chroma_subsmpl_v = (((if (((((*(psde)).pipe_cfg).vert_decimation) as i32)) != 0 { (1 as i32) } else { (((*(info)).vsub) as i32) })) as u32);
    if ((((((*(psde)).features) & ((8 as u64)))) != 0) || (((((*(psde)).features) & ((4194304 as u64)))) != 0)) {
        let mut rc: i32 = ((22 as i32)).wrapping_neg();
        if (((!(color_fill))) && ((!((*(psde)).debugfs_default_scale)))) {
            rc = (if (((is_qseed3_rev_qseed3lite((*((*(psde)).pipe_hw)).catalog)) as i32)) != 0 { _sde_plane_setup_scaler3lite_lut(psde, pstate) } else { _sde_plane_setup_scaler3_lut(psde, pstate) });
        }
        if (((rc) != 0) || ((((*(pstate)).scaler_check_state) != ((((4 as i32)) as u32))))) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_setup_scaler\0".as_ptr()) as *const u8), (1572 as i32), (4 as i32), (if !((((&raw mut (*(psde)).base)) as *mut drm_plane)).is_null() { ((*((((&raw mut (*(psde)).base)) as *mut drm_plane))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((color_fill) as i32), (*(pstate)).scaler_check_state, (((*(psde)).debugfs_default_scale) as i32), rc, (((((*(psde)).pipe_cfg).src_rect).w) as i32), (((((*(psde)).pipe_cfg).src_rect).h) as i32), (((((*(psde)).pipe_cfg).dst_rect).w) as i32), (((((*(psde)).pipe_cfg).dst_rect).h) as i32), (*(pstate)).multirect_mode, (3235823343 as u32));
            _sde_plane_setup_scaler3(psde, pstate, fmt, chroma_subsmpl_h, chroma_subsmpl_v);
        }
    } else {
        if (((((((*(pstate)).scaler_check_state) != ((((2 as i32)) as u32)))) || ((((color_fill) as i32)) != 0))) || (((((*(psde)).debugfs_default_scale) as i32)) != 0)) {
            let mut deci_dim: u32 = 0 as u32;
            let mut i: u32 = 0 as u32;
            memset(((pe) as *mut core::ffi::c_void), (0 as i32), (324u64));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d default config\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            deci_dim = (((((((((((*(psde)).pipe_cfg).src_rect).w) as i32)).wrapping_add((((((1 as i32)) << ((((((*(psde)).pipe_cfg).horz_decimation) as i32)) as u32))).wrapping_sub((1 as i32)))))) >> ((((((*(psde)).pipe_cfg).horz_decimation) as i32)) as u32))) as u32);
            _sde_plane_setup_scaler2(psde, deci_dim, (((((*(psde)).pipe_cfg).dst_rect).w) as u32), (((((&raw mut (*(pe)).phase_step_x)) as *mut i32)) as *mut u32), (((&raw mut (*(pe)).horz_filter)) as *mut u32), fmt, chroma_subsmpl_h);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
                { let __old = deci_dim; let __nv = (__old & ((((!((1 as i32)))) as u32))); deci_dim = __nv; __nv };
            }
            _sde_plane_setup_pixel_ext(psde, (((((*(psde)).pipe_cfg).src_rect).w) as u32), (((((*(psde)).pipe_cfg).dst_rect).w) as u32), deci_dim, (((((&raw mut (*(pe)).phase_step_x)) as *mut i32)) as *mut u32), (((&raw mut (*(pe)).roi_w)) as *mut u32), (((&raw mut (*(pe)).num_ext_pxls_left)) as *mut i32), (((&raw mut (*(pe)).num_ext_pxls_right)) as *mut i32), (((&raw mut (*(pe)).horz_filter)) as *mut u32), fmt, chroma_subsmpl_h, ((0 as i32)) != 0);
            deci_dim = (((((((((((*(psde)).pipe_cfg).src_rect).h) as i32)).wrapping_add((((((1 as i32)) << ((((((*(psde)).pipe_cfg).vert_decimation) as i32)) as u32))).wrapping_sub((1 as i32)))))) >> ((((((*(psde)).pipe_cfg).vert_decimation) as i32)) as u32))) as u32);
            _sde_plane_setup_scaler2(psde, deci_dim, (((((*(psde)).pipe_cfg).dst_rect).h) as u32), (((((&raw mut (*(pe)).phase_step_y)) as *mut i32)) as *mut u32), (((&raw mut (*(pe)).vert_filter)) as *mut u32), fmt, chroma_subsmpl_v);
            _sde_plane_setup_pixel_ext(psde, (((((*(psde)).pipe_cfg).src_rect).h) as u32), (((((*(psde)).pipe_cfg).dst_rect).h) as u32), deci_dim, (((((&raw mut (*(pe)).phase_step_y)) as *mut i32)) as *mut u32), (((&raw mut (*(pe)).roi_h)) as *mut u32), (((&raw mut (*(pe)).num_ext_pxls_top)) as *mut i32), (((&raw mut (*(pe)).num_ext_pxls_btm)) as *mut i32), (((&raw mut (*(pe)).vert_filter)) as *mut u32), fmt, chroma_subsmpl_v, ((1 as i32)) != 0);
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                    if (((*((((&raw mut (*(pe)).num_ext_pxls_left)) as *mut i32)).wrapping_offset((i) as isize))) >= ((0 as i32))) {
                        (*((((&raw mut (*(pe)).left_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(pe)).num_ext_pxls_left)) as *mut i32)).wrapping_offset((i) as isize));
                    } else {
                        (*((((&raw mut (*(pe)).left_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(pe)).num_ext_pxls_left)) as *mut i32)).wrapping_offset((i) as isize));
                    }
                    if (((*((((&raw mut (*(pe)).num_ext_pxls_right)) as *mut i32)).wrapping_offset((i) as isize))) >= ((0 as i32))) {
                        (*((((&raw mut (*(pe)).right_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(pe)).num_ext_pxls_right)) as *mut i32)).wrapping_offset((i) as isize));
                    } else {
                        (*((((&raw mut (*(pe)).right_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(pe)).num_ext_pxls_right)) as *mut i32)).wrapping_offset((i) as isize));
                    }
                    if (((*((((&raw mut (*(pe)).num_ext_pxls_top)) as *mut i32)).wrapping_offset((i) as isize))) >= ((0 as i32))) {
                        (*((((&raw mut (*(pe)).top_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(pe)).num_ext_pxls_top)) as *mut i32)).wrapping_offset((i) as isize));
                    } else {
                        (*((((&raw mut (*(pe)).top_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(pe)).num_ext_pxls_top)) as *mut i32)).wrapping_offset((i) as isize));
                    }
                    if (((*((((&raw mut (*(pe)).num_ext_pxls_btm)) as *mut i32)).wrapping_offset((i) as isize))) >= ((0 as i32))) {
                        (*((((&raw mut (*(pe)).btm_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(pe)).num_ext_pxls_btm)) as *mut i32)).wrapping_offset((i) as isize));
                    } else {
                        (*((((&raw mut (*(pe)).btm_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(pe)).num_ext_pxls_btm)) as *mut i32)).wrapping_offset((i) as isize));
                    }
                }
            }
        }
    }
    if (((*((*(psde)).pipe_hw)).ops).setup_pre_downscale).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).setup_pre_downscale).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(pstate)).pre_down)) as *mut sde_hw_inline_pre_downscale_cfg));
    }
}

// source line 1654
unsafe extern "C" fn _sde_plane_color_fill(mut psde: *mut sde_plane, mut color: u32, mut alpha: u32) -> i32 {
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut plane: *const drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut blend_enable: bool = ((1 as i32)) != 0;
    if (((!(!(psde).is_null()))) || ((!(!(((*(psde)).base).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"_sde_plane_color_fill\0".as_ptr()) as *const u8), (1663 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(psde)).pipe_hw).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid plane h/w pointer\n\0".as_ptr()) as *const u8), ((b"_sde_plane_color_fill\0".as_ptr()) as *const u8), (1668 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    plane = (((((&raw mut (*(psde)).base)) as *mut drm_plane)) as *const drm_plane);
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    fmt = sde_get_sde_format_ext((875708993 as u32), (0 as u64));
    blend_enable = (((((1 as i32)) as u64)) != ((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })));
    if ((!(fmt).is_null()) && ((((*((*(psde)).pipe_hw)).ops).setup_solidfill).is_some())) {
        ((((*((*(psde)).pipe_hw)).ops).setup_solidfill).unwrap_unchecked())((*(psde)).pipe_hw, ((((color) & ((((16777215 as i32)) as u32)))) | (((((alpha) & ((((255 as i32)) as u32)))) << (((24 as i32)) as u32)))), (*(pstate)).multirect_index);
        (((*(psde)).pipe_cfg).src_rect).x = (0 as u16);
        (((*(psde)).pipe_cfg).src_rect).y = (0 as u16);
        (((*(psde)).pipe_cfg).src_rect).w = (((*(psde)).pipe_cfg).dst_rect).w;
        (((*(psde)).pipe_cfg).src_rect).h = (((*(psde)).pipe_cfg).dst_rect).h;
        _sde_plane_setup_scaler(psde, pstate, fmt, ((1 as i32)) != 0);
        if (((*((*(psde)).pipe_hw)).ops).setup_format).is_some() {
            ((((*((*(psde)).pipe_hw)).ops).setup_format).unwrap_unchecked())((*(psde)).pipe_hw, fmt, blend_enable, (((32 as i32)) as u32), (*(pstate)).multirect_index, (0 as u32));
        }
        if (((*((*(psde)).pipe_hw)).ops).setup_rects).is_some() {
            ((((*((*(psde)).pipe_hw)).ops).setup_rects).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).pipe_cfg)) as *mut sde_hw_pipe_cfg), (*(pstate)).multirect_index);
        }
        if (((*((*(psde)).pipe_hw)).ops).setup_pe).is_some() {
            ((((*((*(psde)).pipe_hw)).ops).setup_pe).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).pixel_ext)) as *mut sde_hw_pixel_ext), ((0 as i32)) != 0);
        }
        if (((((*((*(psde)).pipe_hw)).ops).setup_scaler).is_some()) && ((((*(pstate)).multirect_index) != ((((2 as i32)) as u32))))) {
            (*((*(psde)).pipe_hw)).ctl = _sde_plane_get_hw_ctl(plane, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state));
            ((((*((*(psde)).pipe_hw)).ops).setup_scaler).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).pipe_cfg)) as *mut sde_hw_pipe_cfg), (((&raw mut (*(psde)).pixel_ext)) as *mut sde_hw_pixel_ext), (((((&raw mut (*(psde)).scaler3_cfg)) as *mut sde_hw_scaler3_cfg)) as *mut core::ffi::c_void));
        }
        if (((((((*((*(psde)).pipe_hw)).ops).setup_scaler_cac).is_some()) && ((!((*(psde)).is_virtual))))) && ((((((sde_plane_in_cac_fetch_mode(pstate)) as i32)) != 0) || ((((((*(psde)).scaler3_cfg).cac_cfg).fov_mode) != ((0 as u32))))))) {
            ((((*((*(psde)).pipe_hw)).ops).setup_scaler_cac).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut ((*(psde)).scaler3_cfg).cac_cfg)) as *mut sde_hw_cac_cfg));
        }
        if (((*((*(psde)).pipe_hw)).ops).setup_cac_ctrl).is_some() {
            ((((*((*(psde)).pipe_hw)).ops).setup_cac_ctrl).unwrap_unchecked())((*(psde)).pipe_hw, (0 as u32), ((0 as i32)) != 0, (((15 as i32)) as u32));
        }
    }
    return (0 as i32);
}

// source line 1742
unsafe extern "C" fn sde_plane_rot_atomic_check(mut plane: *mut drm_plane, mut state: *mut drm_plane_state) -> i32 {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut old_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut ret: i32 = 0 as i32;
    let mut rotation: u32 = 0 as u32;
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut msm_fmt: *const msm_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_format);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut src: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut q16_data: bool = false;
    '__lbl_exit: {
        ret = (0 as i32);
        if (((!(!(plane).is_null()))) || ((!(!(state).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane/state\n\0".as_ptr()) as *const u8), ((b"sde_plane_rot_atomic_check\0".as_ptr()) as *const u8), (1751 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
        pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
        old_pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
        rotation = drm_rotation_simplify((*(state)).rotation, (((51 as i32)) as u32));
        if (((((rotation) & ((((4 as i32)) as u32)))) != 0) || ((((rotation) & ((((8 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid rotation transform must be simplified 0x%x\n\0".as_ptr()) as *const u8), ((b"sde_plane_rot_atomic_check\0".as_ptr()) as *const u8), (1769 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rotation) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((rotation) & ((((2 as i32)) as u32)))) != 0 {
            r#priv = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
            q16_data = ((1 as i32)) != 0;
            {
                (*((((&raw mut (src))) as *mut sde_rect))).x = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_x) >> (((16 as i32)) as u32)) } else { (*(state)).src_x })) as u16);
                (*((((&raw mut (src))) as *mut sde_rect))).y = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_y) >> (((16 as i32)) as u32)) } else { (*(state)).src_y })) as u16);
                (*((((&raw mut (src))) as *mut sde_rect))).w = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_w) >> (((16 as i32)) as u32)) } else { (*(state)).src_w })) as u16);
                (*((((&raw mut (src))) as *mut sde_rect))).h = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_h) >> (((16 as i32)) as u32)) } else { (*(state)).src_h })) as u16);
            }
            { let __old = rotation; let __nv = (__old ^ ((((48 as i32)) as u32))); rotation = __nv; __nv };
            if (((((((((((!(((*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_num) != 0))) || ((!(((*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_denom) != 0))))) || ((!(((*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_nrt) != 0))))) || ((!(((*((*(psde)).pipe_sblk)).in_rot_maxheight) != 0))))) || ((!(!((*((*(psde)).pipe_sblk)).in_rot_format_list).is_null()))))) || ((!(((((*(psde)).features) & ((8388608 as u64)))) != 0)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d wrong config rt:%d/%d nrt:%d fmt:%d h:%d 0x%llx\n\0".as_ptr()) as *const u8), ((b"sde_plane_rot_atomic_check\0".as_ptr()) as *const u8), (1804 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((!(((*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_num) != 0))) as i32), (((!(((*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_denom) != 0))) as i32), (((!(((*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_nrt) != 0))) as i32), (((!(!((*((*(psde)).pipe_sblk)).in_rot_format_list).is_null()))) as i32), (((!(((*((*(psde)).pipe_sblk)).in_rot_maxheight) != 0))) as i32), (*(psde)).features) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            if (((((src).h) as u32)) > ((*((*(psde)).pipe_sblk)).in_rot_maxheight)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid height for inline rot:%d max:%d\n\0".as_ptr()) as *const u8), ((b"sde_plane_rot_atomic_check\0".as_ptr()) as *const u8), (1813 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((src).h) as i32), (*((*(psde)).pipe_sblk)).in_rot_maxheight) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            if (!(sde_plane_enabled(((state) as *const drm_plane_state)))) {
                break '__lbl_exit;
            }
            sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
            msm_fmt = msm_framebuffer_format((*(state)).fb);
            fmt = (({ {
}
(((((((msm_fmt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) }) as *const sde_format);
            ret = sde_format_validate_fmt((((&raw mut (*(sde_kms)).base)) as *mut msm_kms), fmt, (*((*(psde)).pipe_sblk)).in_rot_format_list);
        }
    } // label: exit
    (*(pstate)).rotation = rotation;
    return ret;
    0 as i32
}

// source line 1834
unsafe extern "C" fn _sde_plane_halt_requests(mut plane: *mut drm_plane, mut xin_id: u32, mut halt_forced_clk: bool, mut enable: bool) -> bool {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut halt_params: sde_vbif_set_xin_halt_params = core::mem::zeroed::<sde_vbif_set_xin_halt_params>();
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_plane_halt_requests\0".as_ptr()) as *const u8), (1842 as i32)) };
        return ((0 as i32)) != 0;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if (((!(!((*(psde)).pipe_hw).is_null()))) || ((!(!((*((*(psde)).pipe_hw)).cap).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid pipe reference\n\0".as_ptr()) as *const u8), ((b"_sde_plane_halt_requests\0".as_ptr()) as *const u8), (1848 as i32)) };
        return ((0 as i32)) != 0;
    }
    r#priv = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid KMS reference\n\0".as_ptr()) as *const u8), ((b"_sde_plane_halt_requests\0".as_ptr()) as *const u8), (1854 as i32)) };
        return ((0 as i32)) != 0;
    }
    memset((((((&raw mut (halt_params))) as *mut sde_vbif_set_xin_halt_params)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (halt_params).vbif_idx = (0 as u32);
    (halt_params).xin_id = xin_id;
    (halt_params).clk_ctrl = (*((*((*(psde)).pipe_hw)).cap)).clk_ctrl;
    (halt_params).forced_on = halt_forced_clk;
    (halt_params).enable = enable;
    return sde_vbif_set_xin_halt({ {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) }, (((&raw mut (halt_params))) as *mut sde_vbif_set_xin_halt_params));
}

// source line 1868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_halt_requests(mut plane: *mut drm_plane, mut enable: bool) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_halt_requests\0".as_ptr()) as *const u8), (1873 as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if (((!(!((*(psde)).pipe_hw).is_null()))) || ((!(!((*((*(psde)).pipe_hw)).cap).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid pipe reference\n\0".as_ptr()) as *const u8), ((b"sde_plane_halt_requests\0".as_ptr()) as *const u8), (1879 as i32)) };
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_plane_halt_requests\0".as_ptr()) as *const u8), (1883 as i32), ((-1i128) as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(psde)).xin_halt_forced_clk) as i32), ((enable) as i32), (3235823343 as u32));
    (*(psde)).xin_halt_forced_clk = _sde_plane_halt_requests(plane, (*((*((*(psde)).pipe_hw)).cap)).xin_id, (*(psde)).xin_halt_forced_clk, enable);
}

// source line 1890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_secure_ctrl_xin_client(mut plane: *mut drm_plane, mut crtc: *mut drm_crtc) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    if (((!(!(plane).is_null()))) || ((!(!(crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane/crtc\n\0".as_ptr()) as *const u8), ((b"sde_plane_secure_ctrl_xin_client\0".as_ptr()) as *const u8), (1896 as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if ((((*(psde)).features) & ((2097152 as u64)))) != 0 {
        return;
    }
    _sde_plane_set_qos_remap(plane);
    _sde_plane_set_ot_limit(plane, crtc);
}

// source line 1915
unsafe extern "C" fn sde_plane_rot_install_properties(mut plane: *mut drm_plane, mut catalog: *mut sde_mdss_cfg) {
    let mut psde: *mut sde_plane = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    let mut supported_rotations: u32 = (((53 as i32)) as u32);
    let mut ret: i32 = (0 as i32);
    if (((!(!(plane).is_null()))) || ((!(!(psde).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_rot_install_properties\0".as_ptr()) as *const u8), (1924 as i32)) };
        return;
    } else {
        if (!(!(catalog).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid catalog\n\0".as_ptr()) as *const u8), ((b"sde_plane_rot_install_properties\0".as_ptr()) as *const u8), (1927 as i32)) };
            return;
        }
    }
    if (((!((*(psde)).is_virtual))) && (((((*(psde)).features) & ((8388608 as u64)))) != 0)) {
        { let __old = supported_rotations; let __nv = (__old | ((((10 as i32)) as u32))); supported_rotations = __nv; __nv };
    }
    ret = drm_plane_create_rotation_property(plane, (((1 as i32)) as u32), supported_rotations);
    if (ret) != 0 {
        __drm_err(((b"create rotation property failed: %d\n\0".as_ptr()) as *const u8), ret);
        return;
    }
}

// source line 1942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_clear_multirect(mut drm_state: *const drm_plane_state) {
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    if (!(!(drm_state).is_null())) {
        return;
    }
    pstate = { {
}
(((((((drm_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    (*(pstate)).multirect_index = (0 as u32);
    (*(pstate)).multirect_mode = (0 as u32);
}

// source line 1961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_validate_multirect_v2(mut plane: *mut sde_multirect_plane_states) -> i32 {
    let mut pstate: [*mut sde_plane_state; 2] = core::mem::zeroed::<[*mut sde_plane_state; 2]>();
    let mut drm_state: [*const drm_plane_state; 2] = core::mem::zeroed::<[*const drm_plane_state; 2]>();
    let mut src: [sde_rect; 2] = core::mem::zeroed::<[sde_rect; 2]>();
    let mut dst: [sde_rect; 2] = core::mem::zeroed::<[sde_rect; 2]>();
    let mut sde_plane: [*mut sde_plane; 2] = core::mem::zeroed::<[*mut sde_plane; 2]>();
    let mut fmt: [*const sde_format; 2] = core::mem::zeroed::<[*const sde_format; 2]>();
    let mut xin_id: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut q16_data: bool = ((1 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut buffer_lines: i32 = 0 as i32;
    let mut width_threshold: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut max_tile_height: u32 = (((1 as i32)) as u32);
    let mut parallel_fetch_qualified: bool = ((1 as i32)) != 0;
    let mut mode: u32 = (0 as u32);
    let mut msm_fmt: *const msm_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_format);
    let mut const_alpha_enable: bool = ((1 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)) = (if (i) != 0 { (*(plane)).r1 } else { (*(plane)).r0 });
            if (!(!((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize))).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]drm plane state is NULL\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (1980 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            (*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset((i) as isize)) = { {
}
((((((((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
            (*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize)) = { {
}
((((((((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
            (*((((&raw mut (xin_id))) as *mut i32)).wrapping_offset((i) as isize)) = (((*((*((*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize)))).pipe_hw)).cap)).xin_id) as i32);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (i))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (xin_id))) as *mut i32)).wrapping_offset((i) as isize))) != ((*((((&raw mut (xin_id))) as *mut i32)).wrapping_offset((j) as isize)))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid multirect validate call base:%d xin_id:%d curr:%d xin:%d\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (1992 as i32), (if !((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize))).is_null() { (((*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize)))).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), j, (*((((&raw mut (xin_id))) as *mut i32)).wrapping_offset((j) as isize)), i, (*((((&raw mut (xin_id))) as *mut i32)).wrapping_offset((i) as isize))) };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
            msm_fmt = msm_framebuffer_format((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).fb);
            if (!(!(msm_fmt).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d null fb\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (1999 as i32), (if !((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize))).is_null() { (((*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize)))).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ((22 as i32)).wrapping_neg();
            }
            (*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)) = (({ {
}
(((((((msm_fmt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) }) as *const sde_format);
            if (((((((*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) && ((((((*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).tile_height) as u32)) > (max_tile_height)))) {
                max_tile_height = (((*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).tile_height) as u32);
            }
            {
                (*((((((((&raw mut (src))) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect))).x = (((if (((q16_data) as i32)) != 0 { (((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).src_x) >> (((16 as i32)) as u32)) } else { (*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).src_x })) as u16);
                (*((((((((&raw mut (src))) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect))).y = (((if (((q16_data) as i32)) != 0 { (((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).src_y) >> (((16 as i32)) as u32)) } else { (*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).src_y })) as u16);
                (*((((((((&raw mut (src))) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect))).w = (((if (((q16_data) as i32)) != 0 { (((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).src_w) >> (((16 as i32)) as u32)) } else { (*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).src_w })) as u16);
                (*((((((((&raw mut (src))) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect))).h = (((if (((q16_data) as i32)) != 0 { (((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).src_h) >> (((16 as i32)) as u32)) } else { (*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).src_h })) as u16);
            }
            {
                (*((((((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect))).x = (((if (!(q16_data)) { (((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).crtc_x) >> (((16 as i32)) as u32)) } else { (*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).crtc_x })) as u16);
                (*((((((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect))).y = (((if (!(q16_data)) { (((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).crtc_y) >> (((16 as i32)) as u32)) } else { (*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).crtc_y })) as u16);
                (*((((((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect))).w = (((if (!(q16_data)) { (((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).crtc_w) >> (((16 as i32)) as u32)) } else { (*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).crtc_w })) as u16);
                (*((((((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect))).h = (((if (!(q16_data)) { (((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).crtc_h) >> (((16 as i32)) as u32)) } else { (*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).crtc_h })) as u16);
            }
            if (((!(sde_plane_is_cac_enabled((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset((i) as isize)))))) && (((((((((*((((&raw mut (src))) as *mut sde_rect)).wrapping_offset((i) as isize))).w) as i32)) != (((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset((i) as isize))).w) as i32)))) || (((((((*((((&raw mut (src))) as *mut sde_rect)).wrapping_offset((i) as isize))).h) as i32)) != (((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset((i) as isize))).h) as i32))))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d scaling is not supported in multirect mode\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2017 as i32), (if !((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize))).is_null() { (((*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize)))).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ((22 as i32)).wrapping_neg();
            }
            if ((((*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset((i) as isize)))).rotation) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d inline rotation is not supported in mulirect mode\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2023 as i32), (if !((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize))).is_null() { (((*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize)))).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ((22 as i32)).wrapping_neg();
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).flag)) as *const u64)) as *const u64))) as i32) })) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d Unsupported format for multirect mode\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2029 as i32), (if !((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize))).is_null() { (((*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize)))).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ((22 as i32)).wrapping_neg();
            }
            (*((((&raw mut (width_threshold))) as *mut i32)).wrapping_offset((i) as isize)) = (((*((*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize)))).pipe_sblk)).maxlinewidth) as i32);
            if (((((*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*((*((((&raw mut (fmt))) as *mut *const sde_format)).wrapping_offset((i) as isize)))).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
                { let __lp = ((((((&raw mut (width_threshold))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (2 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
            }
            if (((((parallel_fetch_qualified) as i32)) != 0) && (((((((*((((&raw mut (src))) as *mut sde_rect)).wrapping_offset((i) as isize))).w) as i32)) > ((*((((&raw mut (width_threshold))) as *mut i32)).wrapping_offset((i) as isize)))))) {
                parallel_fetch_qualified = ((0 as i32)) != 0;
            }
            if (*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset((i) as isize)))).is_virtual {
                mode = (((if ((!((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset((i) as isize))).is_null()) && (true)) { ((*((((&raw mut (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset((i) as isize)))).property_values)) as *mut msm_property_value)).wrapping_offset(((42 as i32)) as isize))).value } else { (0 as u64) })) as u32);
            }
            if (((((*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset((i) as isize)))).const_alpha_en) as i32)) != (((const_alpha_enable) as i32))) {
                const_alpha_enable = ((0 as i32)) != 0;
            }
        }
    }
    buffer_lines = (((((((2 as i32)) as u32)).wrapping_mul(max_tile_height))) as i32);
    match ((mode) as i128) {
        0 => '__kf_sw_3: {
            if parallel_fetch_qualified {
                mode = (((1 as i32)) as u32);
            } else {
                if ((((((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))).y) as i32)) >= (((((((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).y) as i32)).wrapping_add(((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).h) as i32)))).wrapping_add(buffer_lines))))) || (((((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).y) as i32)) >= (((((((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))).y) as i32)).wrapping_add(((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))).h) as i32)))).wrapping_add(buffer_lines)))))) {
                    mode = (((2 as i32)) as u32);
                } else {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]planes(%d - %d) multirect mode selection fail\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2075 as i32), ((*((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset(((0 as i32)) as isize)))).plane)).base).id, ((*((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset(((1 as i32)) as isize)))).plane)).base).id) };
                }
            }
            break '__kf_sw_3;
        },
        1 => '__kf_sw_3: {
            if (!(parallel_fetch_qualified)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]R0 plane:%d width_threshold:%d src_w:%d\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2082 as i32), ((*((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset(((0 as i32)) as isize)))).plane)).base).id, (*((((&raw mut (width_threshold))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), ((((*((((&raw mut (src))) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).w) as i32)) };
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]R1 plane:%d width_threshold:%d src_w:%d\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2085 as i32), ((*((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset(((1 as i32)) as isize)))).plane)).base).id, (*((((&raw mut (width_threshold))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), ((((*((((&raw mut (src))) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))).w) as i32)) };
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]parallel fetch not qualified\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2086 as i32)) };
                mode = (0 as u32);
            }
            break '__kf_sw_3;
        },
        2 => '__kf_sw_3: {
            if (((!(((((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))).y) as i32)) >= (((((((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).y) as i32)).wrapping_add(((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).h) as i32)))).wrapping_add(buffer_lines))))))) && ((!(((((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).y) as i32)) >= (((((((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))).y) as i32)).wrapping_add(((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))).h) as i32)))).wrapping_add(buffer_lines)))))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]buffer_lines:%d R0 plane:%d dst_y:%d dst_h:%d\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2097 as i32), buffer_lines, ((*((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset(((0 as i32)) as isize)))).plane)).base).id, ((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).y) as i32), ((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).h) as i32)) };
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]buffer_lines:%d R1 plane:%d dst_y:%d dst_h:%d\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2101 as i32), buffer_lines, ((*((*((*((((&raw mut (drm_state))) as *mut *const drm_plane_state)).wrapping_offset(((1 as i32)) as isize)))).plane)).base).id, ((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))).y) as i32), ((((*((((&raw mut (dst))) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))).h) as i32)) };
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]time multiplexed fetch not qualified\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2102 as i32)) };
                mode = (0 as u32);
            }
            break '__kf_sw_3;
        },
        _ => '__kf_sw_3: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]bad mode:%d selection\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_multirect_v2\0".as_ptr()) as *const u8), (2108 as i32), mode) };
            mode = (0 as u32);
            break '__kf_sw_3;
        },
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_4; }
            (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset((i) as isize)))).multirect_mode = mode;
            (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset((i) as isize)))).const_alpha_en = const_alpha_enable;
        }
    }
    if ((mode) == ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset(((0 as i32)) as isize)))).is_virtual {
        (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset(((0 as i32)) as isize)))).multirect_index = (((2 as i32)) as u32);
        (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset(((1 as i32)) as isize)))).multirect_index = (((1 as i32)) as u32);
    } else {
        (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset(((0 as i32)) as isize)))).multirect_index = (((1 as i32)) as u32);
        (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset(((1 as i32)) as isize)))).multirect_index = (((2 as i32)) as u32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d R0: %d - %d\n\0".as_ptr()) as *const u8), (if !((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset(((0 as i32)) as isize))).is_null() { (((*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset(((0 as i32)) as isize)))).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset(((0 as i32)) as isize)))).multirect_mode, (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset(((0 as i32)) as isize)))).multirect_index);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d R1: %d - %d\n\0".as_ptr()) as *const u8), (if !((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset(((1 as i32)) as isize))).is_null() { (((*((*((((&raw mut (sde_plane))) as *mut *mut sde_plane)).wrapping_offset(((1 as i32)) as isize)))).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset(((1 as i32)) as isize)))).multirect_mode, (*((*((((&raw mut (pstate))) as *mut *mut sde_plane_state)).wrapping_offset(((1 as i32)) as isize)))).multirect_index);
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 2143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_ctl_flush(mut plane: *mut drm_plane, mut ctl: *mut sde_hw_ctl, mut set: bool) {
    if (((!(!(plane).is_null()))) || ((!(!(ctl).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_plane_ctl_flush\0".as_ptr()) as *const u8), (2147 as i32)) };
        return;
    }
    if (!((((*(ctl)).ops).update_bitmask_sspp).is_some())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid ops\n\0".as_ptr()) as *const u8), ((b"sde_plane_ctl_flush\0".as_ptr()) as *const u8), (2152 as i32)) };
        return;
    }
    ((((*(ctl)).ops).update_bitmask_sspp).unwrap_unchecked())(ctl, sde_plane_pipe(plane), set);
}

// source line 2159
unsafe extern "C" fn sde_plane_prepare_fb(mut plane: *mut drm_plane, mut new_state: *mut drm_plane_state) -> i32 {
    let mut fb: *mut drm_framebuffer = (*(new_state)).fb;
    let mut psde: *mut sde_plane = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    let mut pstate: *mut sde_plane_state = { {
}
(((((((new_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    let mut layout: sde_hw_fmt_layout = core::mem::zeroed::<sde_hw_fmt_layout>();
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    let mut ret: i32 = 0 as i32;
    let mut mode: i32 = 0 as i32;
    if (!(!(fb).is_null())) {
        return (0 as i32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d FB[%u]\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(fb)).base).id);
        } else {
            (0 as i32);
        }
    }
    if sde_plane_in_cac_fetch_mode(pstate) {
        return (0 as i32);
    }
    ret = _sde_plane_get_aspace(psde, pstate, (((&raw mut (aspace))) as *mut *mut msm_gem_address_space));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d Failed to get aspace\n\0".as_ptr()) as *const u8), ((b"sde_plane_prepare_fb\0".as_ptr()) as *const u8), (2184 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ret;
    }
    (*(pstate)).aspace = aspace;
    (*(pstate)).defer_prepare_fb = ((if ((!(aspace).is_null()) && ((!((*(aspace)).domain_attached)))) { (1 as i32) } else { (0 as i32) })) != 0;
    if (*(pstate)).defer_prepare_fb {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_plane_prepare_fb\0".as_ptr()) as *const u8), (2201 as i32), ((-1i128) as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(psde)).pipe, (3235823343 as u32));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d domain not attached, prepare_fb handled later\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if ((!((*(pstate)).aspace).is_null()) && (!(fb).is_null())) {
        ret = msm_framebuffer_prepare(fb, (*(pstate)).aspace);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to prepare framebuffer fb:%d plane:%d pipe:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_plane_prepare_fb\0".as_ptr()) as *const u8), (2212 as i32), ((*(fb)).base).id, ((*(plane)).base).id, (*(psde)).pipe, ret) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_plane_prepare_fb\0".as_ptr()) as *const u8), (2213 as i32), ((-1i128) as i32), ((*(fb)).base).id, ((*(plane)).base).id, (*(psde)).pipe, ret, (60333 as i32), (3235823343 as u32));
            return ret;
        }
    }
    mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    if ((mode) != ((3 as i32))) {
        if core::hint::unlikely((((((((!(!((*(psde)).cached_fmt).is_null()))) || ((((*(psde)).cached_fourcc) != ((*((*(fb)).format)).format))))) || ((((*(psde)).cached_modifier) != ((*(fb)).modifier))))) || ((memcmp((((((&raw mut (*(psde)).cached_pitches)) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut (*(fb)).pitches)) as *mut u32)) as *const core::ffi::c_void), (16u64))) != 0))) {
            (*(psde)).cached_fmt = (({ {
}
(((((((msm_framebuffer_format(fb)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) }) as *const sde_format);
            (*(psde)).cached_fourcc = (*((*(fb)).format)).format;
            (*(psde)).cached_modifier = (*(fb)).modifier;
            memcpy((((((&raw mut (*(psde)).cached_pitches)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(fb)).pitches)) as *mut u32)) as *const core::ffi::c_void), (16u64));
        }
        ret = sde_format_populate_layout((*(pstate)).aspace, fb, (((&raw mut (layout))) as *mut sde_hw_fmt_layout));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to get format layout, %d\n\0".as_ptr()) as *const u8), ((b"sde_plane_prepare_fb\0".as_ptr()) as *const u8), (2238 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            return ret;
        }
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"deferring dma-buf mapping to commit phase\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_plane_prepare_fb\0".as_ptr()) as *const u8), (2243 as i32), ((-1i128) as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(fb)).base).id, mode, (3235823343 as u32));
    }
    return (0 as i32);
}

// source line 2249
unsafe extern "C" fn sde_plane_cleanup_fb(mut plane: *mut drm_plane, mut old_state: *mut drm_plane_state) {
    let mut psde: *mut sde_plane = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    let mut old_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    if (((((!(!(old_state).is_null()))) || ((!(!((*(old_state)).fb).is_null()))))) || ((!(!(plane).is_null())))) {
        return;
    }
    old_pstate = { {
}
(((((((old_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d FB[%u]\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*((*(old_state)).fb)).base).id);
        } else {
            (0 as i32);
        }
    }
    msm_framebuffer_cleanup((*(old_state)).fb, (*(old_pstate)).aspace);
}

// source line 2266
unsafe extern "C" fn _sde_plane_sspp_atomic_check_mode_changed(mut psde: *mut sde_plane, mut state: *mut drm_plane_state, mut old_state: *mut drm_plane_state) {
    let mut pstate: *mut sde_plane_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    let mut old_pstate: *mut sde_plane_state = { {
}
(((((((old_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut old_fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    if (((*(pstate)).dirty) == ((4294443551 as u32))) {
        return;
    }
    if (((((!(sde_plane_enabled(((state) as *const drm_plane_state))))) || ((!(sde_plane_enabled(((old_state) as *const drm_plane_state))))))) || (((((*(psde)).is_error) as i32)) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d enabling/disabling full modeset required\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((4294443551 as u32))); *__lp = __nv; __nv };
    } else {
        if (*({ {
}
(((((((old_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) })).pending {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d still pending\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((4294443551 as u32))); *__lp = __nv; __nv };
        } else {
            if (((((*(pstate)).multirect_index) != ((*(old_pstate)).multirect_index))) || ((((*(pstate)).multirect_mode) != ((*(old_pstate)).multirect_mode)))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d multirect config updated\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                    } else {
                        (0 as i32);
                    }
                }
                { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((4294443551 as u32))); *__lp = __nv; __nv };
            } else {
                if (((((((((*(state)).src_w) != ((*(old_state)).src_w))) || ((((*(state)).src_h) != ((*(old_state)).src_h))))) || ((((*(state)).src_x) != ((*(old_state)).src_x))))) || ((((*(state)).src_y) != ((*(old_state)).src_y)))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d src rect updated\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                        } else {
                            (0 as i32);
                        }
                    }
                    { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                } else {
                    if (((((((((*(state)).crtc_w) != ((*(old_state)).crtc_w))) || ((((*(state)).crtc_h) != ((*(old_state)).crtc_h))))) || ((((*(state)).crtc_x) != ((*(old_state)).crtc_x))))) || ((((*(state)).crtc_y) != ((*(old_state)).crtc_y)))) {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d crtc rect updated\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                            } else {
                                (0 as i32);
                            }
                        }
                        { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                    } else {
                        if ((((((((((((*(pstate)).excl_rect).w) as i32)) != (((((*(old_pstate)).excl_rect).w) as i32)))) || (((((((*(pstate)).excl_rect).h) as i32)) != (((((*(old_pstate)).excl_rect).h) as i32)))))) || (((((((*(pstate)).excl_rect).x) as i32)) != (((((*(old_pstate)).excl_rect).x) as i32)))))) || (((((((*(pstate)).excl_rect).y) as i32)) != (((((*(old_pstate)).excl_rect).y) as i32))))) {
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d excl_rect updated\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                                } else {
                                    (0 as i32);
                                }
                            }
                            { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                        } else {
                            if (((*(pstate)).rotation) != ((*(old_pstate)).rotation)) {
                                {
                                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d rotation updated 0x%x->0x%x\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(pstate)).rotation, (*(old_pstate)).rotation);
                                    } else {
                                        (0 as i32);
                                    }
                                }
                                { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                            }
                        }
                    }
                }
            }
        }
    }
    fb = (*(state)).fb;
    old_fb = (*(old_state)).fb;
    if (((!(!(fb).is_null()))) || ((!(!(old_fb).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d can't compare fb handles\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
    } else {
        if (((((*((*(fb)).format)).format) != ((*((*(old_fb)).format)).format))) || ((((((*(pstate)).const_alpha_en) as i32)) != ((((*(old_pstate)).const_alpha_en) as i32))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d format change\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u32))); *__lp = __nv; __nv };
        } else {
            let mut new_mod: u64 = (*(fb)).modifier;
            let mut old_mod: u64 = (*(old_fb)).modifier;
            let mut new_pitches: *mut u32 = (((&raw mut (*(fb)).pitches)) as *mut u32);
            let mut old_pitches: *mut u32 = (((&raw mut (*(old_fb)).pitches)) as *mut u32);
            let mut new_offset: *mut u32 = (((&raw mut (*(fb)).offsets)) as *mut u32);
            let mut old_offset: *mut u32 = (((&raw mut (*(old_fb)).offsets)) as *mut u32);
            let mut i: i32 = 0 as i32;
            if ((new_mod) != (old_mod)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d format modifiers change new_mode:%llu old_mode:%llu\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), new_mod, old_mod);
                    } else {
                        (0 as i32);
                    }
                }
                { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u32))); *__lp = __nv; __nv };
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
                    if (((*(new_pitches).wrapping_offset((i) as isize))) != ((*(old_pitches).wrapping_offset((i) as isize)))) {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d pitches change plane:%d old_pitches:%u new_pitches:%u\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, (*(old_pitches).wrapping_offset((i) as isize)), (*(new_pitches).wrapping_offset((i) as isize)));
                            } else {
                                (0 as i32);
                            }
                        }
                        { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                        break '__kf_loop_1;
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_2; }
                    if (((*(new_offset).wrapping_offset((i) as isize))) != ((*(old_offset).wrapping_offset((i) as isize)))) {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d offset change plane:%d old_offset:%u new_offset:%u\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, (*(old_offset).wrapping_offset((i) as isize)), (*(new_offset).wrapping_offset((i) as isize)));
                            } else {
                                (0 as i32);
                            }
                        }
                        { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u32))); *__lp = __nv; __nv };
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
}

// source line 2362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_validate_src_addr(mut plane: *mut drm_plane, mut base_addr: u64, mut size: u32) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut addr: u32 = 0 as u32;
    let mut psde: *mut sde_plane = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if (((((!(!(psde).is_null()))) || ((!((base_addr) != 0))))) || ((!((size) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_plane_validate_src_addr\0".as_ptr()) as *const u8), (2370 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ret;
    }
    if ((!((*(psde)).pipe_hw).is_null()) && ((((*((*(psde)).pipe_hw)).ops).get_sourceaddress).is_some())) {
        addr = ((((*((*(psde)).pipe_hw)).ops).get_sourceaddress).unwrap_unchecked())((*(psde)).pipe_hw, is_sde_plane_virtual(plane));
        if ((((((addr) as u64)) >= (base_addr))) && (((((addr) as u64)) < (((base_addr).wrapping_add(((size) as u64))))))) {
            ret = (0 as i32);
        }
    }
    return ret;
}

// source line 2384
#[inline(always)]
unsafe extern "C" fn _sde_plane_is_pre_downscale_enabled(mut pre_down: *mut sde_hw_inline_pre_downscale_cfg) -> bool {
    return ((((*(pre_down)).pre_downscale_x_0) != 0) || (((*(pre_down)).pre_downscale_y_0) != 0));
}

// source line 2390
unsafe extern "C" fn _sde_plane_validate_scaler_v2(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut fmt: *const sde_format, mut img_w: u32, mut img_h: u32, mut src_w: u32, mut src_h: u32, mut deci_w: u32, mut deci_h: u32) -> i32 {
    let mut pd_cfg: *mut sde_hw_inline_pre_downscale_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_inline_pre_downscale_cfg);
    let mut pre_down_en: bool = false;
    let mut i: i32 = 0 as i32;
    if (((((!(!(psde).is_null()))) || ((!(!(pstate).is_null()))))) || ((!(!(fmt).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_plane_validate_scaler_v2\0".as_ptr()) as *const u8), (2402 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(psde)).debugfs_default_scale) as i32)) != 0) || ((((((*(pstate)).scaler_check_state) != ((((4 as i32)) as u32)))) && ((((*(pstate)).scaler_check_state) != ((((5 as i32)) as u32))))))) {
        return (0 as i32);
    }
    pd_cfg = (((&raw mut (*(pstate)).pre_down)) as *mut sde_hw_inline_pre_downscale_cfg);
    pre_down_en = _sde_plane_is_pre_downscale_enabled(pd_cfg);
    (*(pstate)).scaler_check_state = (((1 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            let mut hor_req_pixels: u32 = 0 as u32;
            let mut hor_fetch_pixels: u32 = 0 as u32;
            let mut vert_req_pixels: u32 = 0 as u32;
            let mut vert_fetch_pixels: u32 = 0 as u32;
            let mut src_w_tmp: u32 = 0 as u32;
            let mut src_h_tmp: u32 = 0 as u32;
            let mut scaler_w: u32 = 0 as u32;
            let mut scaler_h: u32 = 0 as u32;
            let mut pre_down_ratio_x: u32 = (((1 as i32)) as u32);
            let mut pre_down_ratio_y: u32 = (((1 as i32)) as u32);
            let mut rot: bool = false;
            if ((i) == ((2 as i32))) {
                continue '__kf_loop_1;
            }
            if pre_down_en {
                if ((((i) == ((0 as i32)))) && (((*(pd_cfg)).pre_downscale_x_0) != 0)) {
                    pre_down_ratio_x = (*(pd_cfg)).pre_downscale_x_0;
                }
                if ((((i) == ((0 as i32)))) && (((*(pd_cfg)).pre_downscale_y_0) != 0)) {
                    pre_down_ratio_y = (*(pd_cfg)).pre_downscale_y_0;
                }
                if ((((((i) == ((1 as i32)))) || (((i) == ((2 as i32)))))) && (((*(pd_cfg)).pre_downscale_x_1) != 0)) {
                    pre_down_ratio_x = (*(pd_cfg)).pre_downscale_x_1;
                }
                if ((((((i) == ((1 as i32)))) || (((i) == ((2 as i32)))))) && (((*(pd_cfg)).pre_downscale_y_1) != 0)) {
                    pre_down_ratio_y = (*(pd_cfg)).pre_downscale_y_1;
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d pre_down[%d]: x:%d, y:%d\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, pre_down_ratio_x, pre_down_ratio_y);
                    } else {
                        (0 as i32);
                    }
                }
            }
            src_w_tmp = src_w;
            src_h_tmp = src_h;
            if ((i) == ((1 as i32))) {
                if (((!((deci_w) != 0))) && ((((((*(fmt)).chroma_sample) == ((((3 as i32)) as u32)))) || ((((*(fmt)).chroma_sample) == ((((1 as i32)) as u32))))))) {
                    { let __old = src_w_tmp; let __nv = (__old >> (((1 as i32)) as u32)); src_w_tmp = __nv; __nv };
                }
                if (((!((deci_h) != 0))) && ((((((*(fmt)).chroma_sample) == ((((3 as i32)) as u32)))) || ((((*(fmt)).chroma_sample) == ((((2 as i32)) as u32))))))) {
                    { let __old = src_h_tmp; let __nv = (__old >> (((1 as i32)) as u32)); src_h_tmp = __nv; __nv };
                }
            }
            hor_req_pixels = (*((((&raw mut ((*(pstate)).pixel_ext).roi_w)) as *mut u32)).wrapping_offset((i) as isize));
            vert_req_pixels = (*((((&raw mut ((*(pstate)).pixel_ext).roi_h)) as *mut u32)).wrapping_offset((i) as isize));
            hor_fetch_pixels = ((((((((src_w_tmp).wrapping_add((((((((*((((&raw mut ((*(pstate)).pixel_ext).left_ftch)) as *mut i32)).wrapping_offset((i) as isize))) & ((255 as i32)))) as i8)) as u32)))).wrapping_add((((((((*((((&raw mut ((*(pstate)).pixel_ext).right_ftch)) as *mut i32)).wrapping_offset((i) as isize))) & ((255 as i32)))) as i8)) as u32)))).wrapping_add((((((((1 as i32)) << ((deci_w) as u32))).wrapping_sub((1 as i32)))) as u32)))) >> ((deci_w) as u32));
            vert_fetch_pixels = ((((((((src_h_tmp).wrapping_add((((((((*((((&raw mut ((*(pstate)).pixel_ext).top_ftch)) as *mut i32)).wrapping_offset((i) as isize))) & ((255 as i32)))) as i8)) as u32)))).wrapping_add((((((((*((((&raw mut ((*(pstate)).pixel_ext).btm_ftch)) as *mut i32)).wrapping_offset((i) as isize))) & ((255 as i32)))) as i8)) as u32)))).wrapping_add((((((((1 as i32)) << ((deci_h) as u32))).wrapping_sub((1 as i32)))) as u32)))) >> ((deci_h) as u32));
            if ((((((((hor_req_pixels) != (hor_fetch_pixels))) || (((hor_fetch_pixels) > (img_w))))) || (((vert_req_pixels) != (vert_fetch_pixels))))) || (((vert_fetch_pixels) > (img_h)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d req %d/%d, fetch %d/%d, src %dx%d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_validate_scaler_v2\0".as_ptr()) as *const u8), (2480 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), hor_req_pixels, vert_req_pixels, hor_fetch_pixels, vert_fetch_pixels, img_w, img_h) };
                return ((22 as i32)).wrapping_neg();
            }
            rot = ((((*(pstate)).rotation) & ((((2 as i32)) as u32)))) != 0;
            scaler_w = (if (((rot) as i32)) != 0 { (*((((&raw mut ((*(pstate)).scaler3_cfg).src_height)) as *mut u32)).wrapping_offset((i) as isize)) } else { (*((((&raw mut ((*(pstate)).scaler3_cfg).src_width)) as *mut u32)).wrapping_offset((i) as isize)) });
            scaler_h = (if (((rot) as i32)) != 0 { (*((((&raw mut ((*(pstate)).scaler3_cfg).src_width)) as *mut u32)).wrapping_offset((i) as isize)) } else { (*((((&raw mut ((*(pstate)).scaler3_cfg).src_height)) as *mut u32)).wrapping_offset((i) as isize)) });
            if ((((i) != ((3 as i32)))) && ((((({ let __a: u32 = hor_req_pixels; let __b: u32 = pre_down_ratio_x; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) != (scaler_w))) || ((({ let __a: u32 = vert_req_pixels; let __b: u32 = pre_down_ratio_y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) != (scaler_h)))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d roi[%d] roi:%dx%d scaler:%dx%d src:%dx%d rot:%d pd:%d/%d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_validate_scaler_v2\0".as_ptr()) as *const u8), (2506 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, (*((((&raw mut ((*(pstate)).pixel_ext).roi_w)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut ((*(pstate)).pixel_ext).roi_h)) as *mut u32)).wrapping_offset((i) as isize)), scaler_w, scaler_h, src_w, src_h, ((rot) as i32), pre_down_ratio_x, pre_down_ratio_y) };
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((i) == ((0 as i32)))) && (((((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((40 as i32)) as isize))).value } else { (0 as u64) })) & ((1 as u64)))) != 0))) && ((((((*((((&raw mut ((*(pstate)).scaler3_cfg).src_height)) as *mut u32)).wrapping_offset((i) as isize))) != ({ let __a: u32 = src_h; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) || ((((*((((&raw mut ((*(pstate)).pixel_ext).roi_h)) as *mut u32)).wrapping_offset((i) as isize))) != ({ let __a: u32 = src_h; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d de-interlace fail roi[%d] %d/%d, src %dx%d, src %dx%d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_validate_scaler_v2\0".as_ptr()) as *const u8), (2525 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, (*((((&raw mut ((*(pstate)).pixel_ext).roi_w)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut ((*(pstate)).pixel_ext).roi_h)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut ((*(pstate)).scaler3_cfg).src_width)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut ((*(pstate)).scaler3_cfg).src_height)) as *mut u32)).wrapping_offset((i) as isize)), src_w, src_h) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    (*(pstate)).scaler_check_state = (((4 as i32)) as u32);
    return (0 as i32);
}

// source line 2534
#[inline(always)]
unsafe extern "C" fn _sde_plane_has_pre_downscale(mut psde: *mut sde_plane) -> bool {
    return ((((*(psde)).features) & ((33554432 as u64)))) != 0;
}

// source line 2539
unsafe extern "C" fn _sde_atomic_check_pre_downscale(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut dst: *mut sde_rect, mut src_w: u32, mut src_h: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut min_ratio_numer: u32 = 0 as u32;
    let mut min_ratio_denom: u32 = 0 as u32;
    let mut pd_cfg: *mut sde_hw_inline_pre_downscale_cfg = (((&raw mut (*(pstate)).pre_down)) as *mut sde_hw_inline_pre_downscale_cfg);
    let mut pd_x: bool = false;
    let mut pd_y: bool = false;
    if (!(_sde_plane_is_pre_downscale_enabled(pd_cfg))) {
        return ret;
    }
    pd_x = (((*(pd_cfg)).pre_downscale_x_0) > ((((1 as i32)) as u32)));
    pd_y = (((*(pd_cfg)).pre_downscale_y_0) > ((((1 as i32)) as u32)));
    min_ratio_numer = (*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_nopd_num;
    min_ratio_denom = (*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_nopd_denom;
    if (((((pd_x) as i32)) != 0) && ((!(_sde_plane_has_pre_downscale(psde))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d hw does not support pre-downscale X: 0x%llx\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_pre_downscale\0".as_ptr()) as *const u8), (2561 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(psde)).features) };
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (((((pd_y) as i32)) != 0) && ((!(((((*(psde)).features) & ((67108864 as u64)))) != 0)))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d hw does not support pre-downscale Y: 0x%llx\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_pre_downscale\0".as_ptr()) as *const u8), (2566 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(psde)).features) };
            ret = ((22 as i32)).wrapping_neg();
        } else {
            if (((!((min_ratio_numer) != 0))) || ((!((min_ratio_denom) != 0)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d min downscale ratio not set! %u / %u\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_pre_downscale\0".as_ptr()) as *const u8), (2571 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), min_ratio_numer, min_ratio_denom) };
                ret = ((22 as i32)).wrapping_neg();
            } else {
                if (((((pd_x) as i32)) != 0) && (((src_w) < ({ let mut x_: u16 = (*(dst)).h;
let mut n_: u32 = min_ratio_numer;
let mut d_: u32 = min_ratio_denom;
let mut q: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) })))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed min downscale-x check %u->%u, %u/%u\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_pre_downscale\0".as_ptr()) as *const u8), (2578 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), src_w, (((*(dst)).h) as i32), min_ratio_numer, min_ratio_denom) };
                    ret = ((22 as i32)).wrapping_neg();
                } else {
                    if (((((pd_y) as i32)) != 0) && (((src_h) < ({ let mut x_: u16 = (*(dst)).w;
let mut n_: u32 = min_ratio_numer;
let mut d_: u32 = min_ratio_denom;
let mut q: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) })))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed min downscale-y check %u->%u, %u/%u\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_pre_downscale\0".as_ptr()) as *const u8), (2584 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), src_h, (((*(dst)).w) as i32), min_ratio_numer, min_ratio_denom) };
                        ret = ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
    }
    return ret;
}

// source line 2591
unsafe extern "C" fn _sde_plane_get_max_downscale_limits(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut rt_client: bool, mut dst_h: u32, mut src_h: u32, mut max_numer_w: *mut u32, mut max_denom_w: *mut u32, mut max_numer_h: *mut u32, mut max_denom_h: *mut u32) {
    let mut rotated: bool = false;
    let mut has_predown: bool = false;
    let mut default_scale: bool = false;
    let mut sblk: *const sde_sspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_sspp_sub_blks);
    let mut pd: *mut sde_hw_inline_pre_downscale_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_inline_pre_downscale_cfg);
    rotated = ((((*(pstate)).rotation) & ((((2 as i32)) as u32)))) != 0;
    sblk = (*(psde)).pipe_sblk;
    (*(max_numer_w)) = (*(sblk)).maxdwnscale;
    (*(max_denom_w)) = (((1 as i32)) as u32);
    (*(max_numer_h)) = (*(sblk)).maxdwnscale;
    (*(max_denom_h)) = (((1 as i32)) as u32);
    has_predown = _sde_plane_has_pre_downscale(psde);
    if has_predown {
        pd = (((&raw mut (*(pstate)).pre_down)) as *mut sde_hw_inline_pre_downscale_cfg);
    }
    default_scale = ((((((*(psde)).debugfs_default_scale) as i32)) != 0) || ((((((*(pstate)).scaler_check_state) != ((((4 as i32)) as u32)))) && ((((*(pstate)).scaler_check_state) != ((((5 as i32)) as u32)))))));
    if rotated {
        if ((((((pd) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_inline_pre_downscale_cfg)))) && ((((rt_client) as i32)) != 0))) && ((((has_predown) as i32)) != 0)) {
            if default_scale {
                (*(pd)).pre_downscale_x_0 = (((if ((src_h) > ({ let mut x_: u32 = dst_h;
let mut n_: i32 = (11 as i32);
let mut d_: i32 = (5 as i32);
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = ((d_) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = ((d_) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u32)))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(((n_) as u32))); let __b: u32 = ((d_) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) })) { (2 as i32) } else { (0 as i32) })) as u32);
            }
            (*(max_numer_h)) = (if ((*(pd)).pre_downscale_x_0) != 0 { (*(sblk)).in_rot_maxdwnscale_rt_num } else { (*(sblk)).in_rot_maxdwnscale_rt_nopd_num });
            (*(max_denom_h)) = (if ((*(pd)).pre_downscale_x_0) != 0 { (*(sblk)).in_rot_maxdwnscale_rt_denom } else { (*(sblk)).in_rot_maxdwnscale_rt_nopd_denom });
        } else {
            if rt_client {
                (*(max_numer_h)) = (*(sblk)).in_rot_maxdwnscale_rt_num;
                (*(max_denom_h)) = (*(sblk)).in_rot_maxdwnscale_rt_denom;
            } else {
                (*(max_numer_h)) = (*(sblk)).in_rot_maxdwnscale_nrt;
            }
        }
    }
}

// source line 2639
unsafe extern "C" fn _sde_atomic_check_decimation_scaler(mut state: *mut drm_plane_state, mut psde: *mut sde_plane, mut fmt: *const sde_format, mut pstate: *mut sde_plane_state, mut src: *mut sde_rect, mut dst: *mut sde_rect, mut width: u32, mut height: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut deci_w: u32 = 0 as u32;
    let mut deci_h: u32 = 0 as u32;
    let mut src_deci_w: u32 = 0 as u32;
    let mut src_deci_h: u32 = 0 as u32;
    let mut scaler_src_w: u32 = 0 as u32;
    let mut scaler_src_h: u32 = 0 as u32;
    let mut max_downscale_num_w: u32 = 0 as u32;
    let mut max_downscale_denom_w: u32 = 0 as u32;
    let mut max_downscale_num_h: u32 = 0 as u32;
    let mut max_downscale_denom_h: u32 = 0 as u32;
    let mut max_upscale: u32 = 0 as u32;
    let mut max_linewidth: u32 = 0 as u32;
    let mut inline_rotation: bool = false;
    let mut rt_client: bool = false;
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_cstate: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut sblk: *const sde_sspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_sspp_sub_blks);
    if (((((!(!(state).is_null()))) || ((!(!((*(state)).state).is_null()))))) || ((!(!((*(state)).crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_decimation_scaler\0".as_ptr()) as *const u8), (2656 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    if sde_plane_is_cac_enabled(pstate) {
        return (0 as i32);
    }
    deci_w = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((20 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    deci_h = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((21 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    src_deci_w = (((((((((*(src)).w) as i32)).wrapping_add((((((1 as i32)) << ((deci_w) as u32))).wrapping_sub((1 as i32)))))) >> ((deci_w) as u32))) as u32);
    src_deci_h = (((((((((*(src)).h) as i32)).wrapping_add((((((1 as i32)) << ((deci_h) as u32))).wrapping_sub((1 as i32)))))) >> ((deci_h) as u32))) as u32);
    inline_rotation = ((if ((((*(pstate)).rotation) & ((((2 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if inline_rotation {
        scaler_src_w = src_deci_h;
        scaler_src_h = src_deci_w;
    } else {
        scaler_src_w = src_deci_w;
        scaler_src_h = src_deci_h;
    }
    sblk = (*(psde)).pipe_sblk;
    max_upscale = (*(sblk)).maxupscale;
    if inline_rotation {
        max_linewidth = (*(sblk)).in_rot_maxheight;
    } else {
        if ((((scaler_src_w) != ((*(state)).crtc_w))) || (((scaler_src_h) != ((*(state)).crtc_h)))) {
            max_linewidth = (*(sblk)).scaling_linewidth;
        } else {
            max_linewidth = (*(sblk)).maxlinewidth;
        }
    }
    crtc = (*(state)).crtc;
    new_cstate = drm_atomic_get_new_crtc_state((((*(state)).state) as *const drm_atomic_commit), crtc);
    rt_client = sde_crtc_is_rt_client(crtc, new_cstate);
    _sde_plane_get_max_downscale_limits(psde, pstate, rt_client, (((*(dst)).h) as u32), scaler_src_h, (((&raw mut (max_downscale_num_w))) as *mut u32), (((&raw mut (max_downscale_denom_w))) as *mut u32), (((&raw mut (max_downscale_num_h))) as *mut u32), (((&raw mut (max_downscale_denom_h))) as *mut u32));
    if (((((deci_w) != 0) || ((deci_h) != 0))) && (((((deci_w) > ((*(sblk)).maxhdeciexp))) || (((deci_h) > ((*(sblk)).maxvdeciexp)))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d too much decimation requested\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_decimation_scaler\0".as_ptr()) as *const u8), (2701 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (((((deci_w) != 0) || ((deci_h) != 0))) && ((((*(fmt)).fetch_mode) != ((0 as u32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d decimation requires linear fetch\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_decimation_scaler\0".as_ptr()) as *const u8), (2706 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            ret = ((22 as i32)).wrapping_neg();
        } else {
            if (((!(((((*(psde)).features) & ((4194316 as u64)))) != 0))) && ((((((((*(src)).w) as i32)) != ((((*(dst)).w) as i32)))) || ((((((*(src)).h) as i32)) != ((((*(dst)).h) as i32))))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d pipe doesn't support scaling %ux%u->%ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_decimation_scaler\0".as_ptr()) as *const u8), (2713 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(src)).w) as i32), (((*(src)).h) as i32), (((*(dst)).w) as i32), (((*(dst)).h) as i32)) };
                ret = ((22 as i32)).wrapping_neg();
            } else {
                if ((scaler_src_w) > (max_linewidth)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid src w:%u, scaler w:%u, line w:%u, rot: %d\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_decimation_scaler\0".as_ptr()) as *const u8), (2720 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(src)).w) as i32), scaler_src_w, max_linewidth, ((inline_rotation) as i32)) };
                    ret = ((7 as i32)).wrapping_neg();
                } else {
                    if ((((((((((scaler_src_w).wrapping_mul(max_upscale))) < ((((*(dst)).w) as u32)))) || (((((scaler_src_h).wrapping_mul(max_upscale))) < ((((*(dst)).h) as u32)))))) || ((({ let mut x_: u16 = (*(dst)).w;
let mut n_: u32 = max_downscale_num_w;
let mut d_: u32 = max_downscale_denom_w;
let mut q: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) < (scaler_src_w))))) || ((({ let mut x_: u16 = (*(dst)).h;
let mut n_: u32 = max_downscale_num_h;
let mut d_: u32 = max_downscale_denom_h;
let mut q: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) < (scaler_src_h)))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d too much scaling %ux%u->%ux%u rot:%d dwn:%d/%d %d/%d\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_decimation_scaler\0".as_ptr()) as *const u8), (2735 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), scaler_src_w, scaler_src_h, (((*(dst)).w) as i32), (((*(dst)).h) as i32), ((inline_rotation) as i32), max_downscale_num_w, max_downscale_denom_w, max_downscale_num_h, max_downscale_denom_h) };
                        ret = ((7 as i32)).wrapping_neg();
                    } else {
                        if (((((inline_rotation) as i32)) != 0) && ((_sde_atomic_check_pre_downscale(psde, pstate, dst, src_deci_w, src_deci_h)) != 0)) {
                            ret = ((22 as i32)).wrapping_neg();
                        } else {
                            if (_sde_plane_validate_scaler_v2(psde, pstate, fmt, width, height, (((*(src)).w) as u32), (((*(src)).h) as u32), deci_w, deci_h)) != 0 {
                                ret = ((22 as i32)).wrapping_neg();
                            }
                        }
                    }
                }
            }
        }
    }
    return ret;
}

// source line 2753
unsafe extern "C" fn _sde_atomic_check_excl_rect(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut src: *mut sde_rect, mut fmt: *const sde_format, mut ret: i32) -> i32 {
    if (((((!((ret) != 0))) && ((((((*(pstate)).excl_rect).w) as i32)) != 0))) && ((((((*(pstate)).excl_rect).h) as i32)) != 0)) {
        let mut intersect: sde_rect = core::mem::zeroed::<sde_rect>();
        sde_kms_rect_intersect(((src) as *const sde_rect), (((((&raw mut (*(pstate)).excl_rect)) as *mut sde_rect)) as *const sde_rect), (((&raw mut (intersect))) as *mut sde_rect));
        if (((((((((intersect).w) as i32)) != (((((*(pstate)).excl_rect).w) as i32)))) || ((((((intersect).h) as i32)) != (((((*(pstate)).excl_rect).h) as i32)))))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid excl_rect:{%d,%d,%d,%d} src:{%d,%d,%d,%d}, fmt: %4.4s\n\0".as_ptr()) as *const u8), ((b"_sde_atomic_check_excl_rect\0".as_ptr()) as *const u8), (2775 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((((*(pstate)).excl_rect).x) as i32), ((((*(pstate)).excl_rect).y) as i32), ((((*(pstate)).excl_rect).w) as i32), ((((*(pstate)).excl_rect).h) as i32), (((*(src)).x) as i32), (((*(src)).y) as i32), (((*(src)).w) as i32), (((*(src)).h) as i32), (((((&raw const ((*(fmt)).base).pixel_format)) as *const u32)) as *mut u8)) };
            ret = ((22 as i32)).wrapping_neg();
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d excl_rect: {%d,%d,%d,%d}\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((((*(pstate)).excl_rect).x) as i32), ((((*(pstate)).excl_rect).y) as i32), ((((*(pstate)).excl_rect).w) as i32), ((((*(pstate)).excl_rect).h) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    return ret;
}

// source line 2787
unsafe extern "C" fn _sde_plane_validate_shared_crtc(mut psde: *mut sde_plane, mut state: *mut drm_plane_state) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut i: i32 = 0 as i32;
    sde_kms = _sde_plane_get_kms((((&raw mut (*(psde)).base)) as *mut drm_plane));
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(state)).crtc).is_null())))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            splash_display = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
            if ((((((!(splash_display).is_null()) && (((((*(splash_display)).cont_splash_enabled) as i32)) != 0))) && (!((*(splash_display)).encoder).is_null()))) && ((((*(state)).crtc) != ((*((*(splash_display)).encoder)).crtc)))) {
                let mut pipe_info: *mut sde_sspp_index_info = (((&raw mut (*(splash_display)).pipe_info)) as *mut sde_sspp_index_info);
                if (((((generic_test_bit((((*(psde)).pipe) as u64), (((((&raw mut (*(pipe_info)).pipes)) as *mut u64)) as *const u64))) as i32)) != 0) || ((((generic_test_bit((((*(psde)).pipe) as u64), (((((&raw mut (*(pipe_info)).virt_pipes)) as *mut u64)) as *const u64))) as i32)) != 0)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d pipe:%d used in cont-splash on crtc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_validate_shared_crtc\0".as_ptr()) as *const u8), (2811 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(psde)).pipe, ((*((*((*(splash_display)).encoder)).crtc)).base).id) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2821
unsafe extern "C" fn _sde_plane_sspp_atomic_check_helper(mut psde: *mut sde_plane, mut fmt: *const sde_format, mut src: sde_rect, mut dst: sde_rect, mut width: u32, mut height: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut min_src_size: u32 = (((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0) && ((((!(((((*(psde)).features) & ((4194316 as u64)))) != 0))) || ((!(((((*(psde)).features) & ((48 as u64)))) != 0)))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d plane doesn't have scaler/csc for yuv\n\0".as_ptr()) as *const u8), ((b"_sde_plane_sspp_atomic_check_helper\0".as_ptr()) as *const u8), (2834 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if ((((((((((((width) > ((((16383 as i32)) as u32)))) || (((height) > ((((16383 as i32)) as u32)))))) || ((((((src).w) as u32)) < (min_src_size))))) || ((((((src).h) as u32)) < (min_src_size))))) || ((((((((src).w) as u32)) > (width))) || ((((((src).x) as u32)) > (((width).wrapping_sub((((src).w) as u32)))))))))) || ((((((((src).h) as u32)) > (height))) || ((((((src).y) as u32)) > (((height).wrapping_sub((((src).h) as u32))))))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid source %u, %u, %ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_plane_sspp_atomic_check_helper\0".as_ptr()) as *const u8), (2843 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((src).x) as i32), (((src).y) as i32), (((src).w) as i32), (((src).h) as i32)) };
            ret = ((7 as i32)).wrapping_neg();
        } else {
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0) && (((((((((((((src).x) as i32)) & ((1 as i32)))) != 0) || (((((((src).y) as i32)) & ((1 as i32)))) != 0))) || (((((((src).w) as i32)) & ((1 as i32)))) != 0))) || (((((((src).h) as i32)) & ((1 as i32)))) != 0)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid yuv source %u, %u, %ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_plane_sspp_atomic_check_helper\0".as_ptr()) as *const u8), (2850 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((src).x) as i32), (((src).y) as i32), (((src).w) as i32), (((src).h) as i32)) };
                ret = ((22 as i32)).wrapping_neg();
            } else {
                if (((((((dst).w) as i32)) < ((1 as i32)))) || ((((((dst).h) as i32)) < ((1 as i32))))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid dest rect %u, %u, %ux%u\n\0".as_ptr()) as *const u8), ((b"_sde_plane_sspp_atomic_check_helper\0".as_ptr()) as *const u8), (2856 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((dst).x) as i32), (((dst).y) as i32), (((dst).w) as i32), (((dst).h) as i32)) };
                    ret = ((22 as i32)).wrapping_neg();
                } else {
                    if (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) && ((!(((*((*(psde)).catalog)).ubwc_rev) != 0)))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d ubwc not supported\n\0".as_ptr()) as *const u8), ((b"_sde_plane_sspp_atomic_check_helper\0".as_ptr()) as *const u8), (2860 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                        ret = ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
    }
    return ret;
}

// source line 2867
unsafe extern "C" fn sde_plane_check_cac_fetch(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut fmt: *const sde_format, mut cac_mode: u32) -> i32 {
    let mut bg_alpha: u32 = 0 as u32;
    let mut rec_id: u32 = 0 as u32;
    let mut pref_lm: u32 = 0 as u32;
    let mut cac_type: u32 = 0 as u32;
    if (((!(!(pstate).is_null()))) || ((!(!(fmt).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_plane_check_cac_fetch\0".as_ptr()) as *const u8), (2874 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    bg_alpha = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((37 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((bg_alpha) != ((((255 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid bg alpha\n\0".as_ptr()) as *const u8), ((b"sde_plane_check_cac_fetch\0".as_ptr()) as *const u8), (2880 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid format for cac fetch mode\n\0".as_ptr()) as *const u8), ((b"sde_plane_check_cac_fetch\0".as_ptr()) as *const u8), (2885 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    cac_type = (((if (((*((*(psde)).catalog)).cac_version) == ((((41 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    rec_id = (((if ((((*(psde)).is_virtual) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    pref_lm = (*((((((((&raw const (*((*(psde)).pipe_sblk)).cac_lm_pref)) as *const [u32; 2])).wrapping_offset((cac_type) as isize))) as *const u32)).wrapping_offset((rec_id) as isize));
    if ((pref_lm) == ((((255 as i32)) as u32))) {
        (*(pstate)).layout = (0 as u32);
        (*(pstate)).pref_lm = ((pref_lm) as i32);
    }
    if ((cac_mode) == ((((2 as i32)) as u32))) {
        if ((pref_lm) >= ((((2 as i32)) as u32))) {
            (*(pstate)).layout = (((2 as i32)) as u32);
        } else {
            (*(pstate)).layout = (((1 as i32)) as u32);
        }
        (*(pstate)).pref_lm = (255 as i32);
    } else {
        (*(pstate)).pref_lm = ((pref_lm) as i32);
        (*(pstate)).layout = { let __a: u32 = pref_lm; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    return (0 as i32);
}

// source line 2913
unsafe extern "C" fn sde_plane_check_cac_unpack(mut plane: *mut drm_plane, mut pstate: *mut sde_plane_state, mut fmt: *const sde_format) -> i32 {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut ret: i32 = (0 as i32);
    let mut cac_mode: u32 = 0 as u32;
    let mut rec_id: u32 = 0 as u32;
    let mut pref_lm: u32 = 0 as u32;
    let mut cac_type: u32 = 0 as u32;
    if (((((!(!(pstate).is_null()))) || ((!(!(fmt).is_null()))))) || ((!(!(plane).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_plane_check_cac_unpack\0".as_ptr()) as *const u8), (2923 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    r#priv = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    cac_mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((cac_mode) == ((((1 as i32)) as u32))) {
        ret = sde_format_validate_fmt((((&raw mut (*(sde_kms)).base)) as *mut msm_kms), fmt, (*((*(psde)).pipe_sblk)).cac_format_list);
    } else {
        if ((cac_mode) == ((((4 as i32)) as u32))) {
            ret = sde_format_validate_fmt((((&raw mut (*(sde_kms)).base)) as *mut msm_kms), fmt, (*((*(psde)).pipe_sblk)).format_list);
        }
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid sspp format\n\0".as_ptr()) as *const u8), ((b"sde_plane_check_cac_unpack\0".as_ptr()) as *const u8), (2939 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    cac_type = (((if (((*((*(psde)).catalog)).cac_version) == ((((41 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    rec_id = (((if ((((*(psde)).is_virtual) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    pref_lm = (*((((((((&raw const (*((*(psde)).pipe_sblk)).cac_lm_pref)) as *const [u32; 2])).wrapping_offset((cac_type) as isize))) as *const u32)).wrapping_offset((rec_id) as isize));
    if ((pref_lm) == ((((255 as i32)) as u32))) {
        (*(pstate)).layout = (0 as u32);
        (*(pstate)).pref_lm = (255 as i32);
    } else {
        (*(pstate)).pref_lm = ((pref_lm) as i32);
        (*(pstate)).layout = { let __a: u32 = pref_lm; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    return (0 as i32);
}

// source line 2959
unsafe extern "C" fn sde_plane_check_cac_portrait_mode(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state) -> i32 {
    let mut is_valid_src_rect: bool = false;
    let mut is_valid_dst_rect: bool = false;
    if (((((msm_property_is_dirty((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((46 as i32)) as u32))) as i32)) != 0) && ((((msm_property_is_dirty((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((47 as i32)) as u32))) as i32)) != 0)) {
        is_valid_src_rect = (!(sde_kms_rect_is_null((((((&raw mut (*(pstate)).src_rect_extn)) as *mut sde_rect)) as *const sde_rect))));
        is_valid_dst_rect = (!(sde_kms_rect_is_null((((((&raw mut (*(pstate)).dst_rect_extn)) as *mut sde_rect)) as *const sde_rect))));
        if (((((is_valid_src_rect) as i32)) != 0) && ((!(is_valid_dst_rect)))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid dest rect extn params\n\0".as_ptr()) as *const u8), ((b"sde_plane_check_cac_portrait_mode\0".as_ptr()) as *const u8), (2972 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ((22 as i32)).wrapping_neg();
        } else {
            if (((!(is_valid_src_rect))) && ((((is_valid_dst_rect) as i32)) != 0)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid src rect extn params\n\0".as_ptr()) as *const u8), ((b"sde_plane_check_cac_portrait_mode\0".as_ptr()) as *const u8), (2975 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 2982
unsafe extern "C" fn _sde_plane_check_cac_mode(mut plane: *mut drm_plane, mut state: *mut drm_plane_state) -> i32 {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut cac_mode: u32 = 0 as u32;
    let mut sblk_cac_mode: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    if (((!(!(plane).is_null()))) || ((!(!(state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_plane_check_cac_mode\0".as_ptr()) as *const u8), (2992 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    if (!(sde_plane_has_cac_enabled(psde))) {
        return (0 as i32);
    }
    cac_mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((cac_mode) == ((0 as u32))) {
        (*(pstate)).layout = (0 as u32);
        (*(pstate)).pref_lm = (255 as i32);
        return (0 as i32);
    }
    if (!(sde_kms_rect_is_null((((((&raw mut (*(pstate)).excl_rect)) as *mut sde_rect)) as *const sde_rect)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d cac does not support excl rect\n\0".as_ptr()) as *const u8), ((b"_sde_plane_check_cac_mode\0".as_ptr()) as *const u8), (3011 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    sblk_cac_mode = (((*((*(psde)).pipe_sblk)).cac_mode) as u32);
    if ((((*(psde)).features) & ((1099511627776 as u64)))) != 0 {
        { let __old = sblk_cac_mode; let __nv = (__old & ((((3 as i32)) as u32))); sblk_cac_mode = __nv; __nv };
    } else {
        { let __old = sblk_cac_mode; let __nv = (__old & ((((12 as i32)) as u32))); sblk_cac_mode = __nv; __nv };
    }
    if ((cac_mode) != (sblk_cac_mode)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid cac mode\n\0".as_ptr()) as *const u8), ((b"_sde_plane_check_cac_mode\0".as_ptr()) as *const u8), (3022 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    fmt = (({ {
}
(((((((msm_framebuffer_format((*(state)).fb)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) }) as *const sde_format);
    ret = sde_plane_check_cac_portrait_mode(psde, pstate);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d Invalid cac portrait mode params\n\0".as_ptr()) as *const u8), ((b"_sde_plane_check_cac_mode\0".as_ptr()) as *const u8), (3031 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    if sde_plane_in_cac_fetch_mode(pstate) {
        ret = sde_plane_check_cac_fetch(psde, pstate, fmt, cac_mode);
    } else {
        if ((((cac_mode) == ((((1 as i32)) as u32)))) || (((cac_mode) == ((((4 as i32)) as u32))))) {
            ret = sde_plane_check_cac_unpack(plane, pstate, fmt);
        }
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d cac check failed\n\0".as_ptr()) as *const u8), ((b"_sde_plane_check_cac_mode\0".as_ptr()) as *const u8), (3041 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(psde)).features) & ((8 as u64)))) != 0) || (((((*(psde)).features) & ((4194304 as u64)))) != 0)) {
        (*(pstate)).scaler_check_state = (((4 as i32)) as u32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d cac mode = %u, rec_id = %u, layout = %u\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), cac_mode, (if ((((*(psde)).is_virtual) as i32)) != 0 { (1 as i32) } else { (0 as i32) }), (*(pstate)).layout);
        } else {
            (0 as i32);
        }
    }
    return ret;
}

// source line 3054
unsafe extern "C" fn sde_plane_sspp_atomic_check(mut plane: *mut drm_plane, mut state: *mut drm_plane_state) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut msm_fmt: *const msm_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_format);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut src: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut dst: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut q16_data: bool = false;
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    '__lbl_modeset_update: {
        ret = (0 as i32);
        q16_data = ((1 as i32)) != 0;
        psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
        pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
        if (!(!((*(psde)).pipe_sblk).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid catalog\n\0".as_ptr()) as *const u8), ((b"sde_plane_sspp_atomic_check\0".as_ptr()) as *const u8), (3072 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            (*((((&raw mut (src))) as *mut sde_rect))).x = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_x) >> (((16 as i32)) as u32)) } else { (*(state)).src_x })) as u16);
            (*((((&raw mut (src))) as *mut sde_rect))).y = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_y) >> (((16 as i32)) as u32)) } else { (*(state)).src_y })) as u16);
            (*((((&raw mut (src))) as *mut sde_rect))).w = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_w) >> (((16 as i32)) as u32)) } else { (*(state)).src_w })) as u16);
            (*((((&raw mut (src))) as *mut sde_rect))).h = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_h) >> (((16 as i32)) as u32)) } else { (*(state)).src_h })) as u16);
        }
        {
            (*((((&raw mut (dst))) as *mut sde_rect))).x = (((if (!(q16_data)) { (((*(state)).crtc_x) >> (((16 as i32)) as u32)) } else { (*(state)).crtc_x })) as u16);
            (*((((&raw mut (dst))) as *mut sde_rect))).y = (((if (!(q16_data)) { (((*(state)).crtc_y) >> (((16 as i32)) as u32)) } else { (*(state)).crtc_y })) as u16);
            (*((((&raw mut (dst))) as *mut sde_rect))).w = (((if (!(q16_data)) { (((*(state)).crtc_w) >> (((16 as i32)) as u32)) } else { (*(state)).crtc_w })) as u16);
            (*((((&raw mut (dst))) as *mut sde_rect))).h = (((if (!(q16_data)) { (((*(state)).crtc_h) >> (((16 as i32)) as u32)) } else { (*(state)).crtc_h })) as u16);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d check %d -> %d\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((sde_plane_enabled((((*(plane)).state) as *const drm_plane_state))) as i32), ((sde_plane_enabled(((state) as *const drm_plane_state))) as i32));
            } else {
                (0 as i32);
            }
        }
        if (!(sde_plane_enabled(((state) as *const drm_plane_state)))) {
            break '__lbl_modeset_update;
        }
        fb = (*(state)).fb;
        width = (if !(fb).is_null() { (*((*(state)).fb)).width } else { (0 as u32) });
        height = (if !(fb).is_null() { (*((*(state)).fb)).height } else { (0 as u32) });
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d sspp:%x/%dx%d/%4.4s/%llx\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, (*(pstate)).rotation, width, height, (if !(fb).is_null() { (((((&raw const (*((*((*(state)).fb)).format)).format)) as *const u32)) as *mut u8) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) }), (if !(fb).is_null() { (*((*(state)).fb)).modifier } else { (0 as u64) }));
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"src:%dx%d %d,%d crtc:%dx%d+%d+%d\n\0".as_ptr()) as *const u8), (((*(state)).src_w) >> (((16 as i32)) as u32)), (((*(state)).src_h) >> (((16 as i32)) as u32)), (((*(state)).src_x) >> (((16 as i32)) as u32)), (((*(state)).src_y) >> (((16 as i32)) as u32)), (*(state)).crtc_w, (*(state)).crtc_h, (*(state)).crtc_x, (*(state)).crtc_y);
            } else {
                (0 as i32);
            }
        }
        msm_fmt = msm_framebuffer_format(fb);
        fmt = (({ {
}
(((((((msm_fmt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) }) as *const sde_format);
        ret = _sde_plane_sspp_atomic_check_helper(psde, fmt, src, dst, width, height);
        if (ret) != 0 {
            return ret;
        }
        ret = _sde_atomic_check_decimation_scaler(state, psde, fmt, pstate, (((&raw mut (src))) as *mut sde_rect), (((&raw mut (dst))) as *mut sde_rect), width, height);
        if (ret) != 0 {
            return ret;
        }
        ret = _sde_atomic_check_excl_rect(psde, pstate, (((&raw mut (src))) as *mut sde_rect), fmt, ret);
        if (ret) != 0 {
            return ret;
        }
        ret = _sde_plane_validate_shared_crtc(psde, state);
        if (ret) != 0 {
            return ret;
        }
        ret = _sde_plane_check_cac_mode(plane, state);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d cac check failed\n\0".as_ptr()) as *const u8), ((b"sde_plane_sspp_atomic_check\0".as_ptr()) as *const u8), (3128 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ret;
        }
        (*(pstate)).const_alpha_en = ((((((((*(fmt)).alpha_enable) as i32)) != 0) && ((((((1 as i32)) as u64)) != ((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })))))) && ((((*(pstate)).stage) != ((((1 as i32)) as u32)))));
    } // label: modeset_update
    if (!((ret) != 0)) {
        _sde_plane_sspp_atomic_check_mode_changed(psde, state, (*(plane)).state);
    }
    return ret;
    0 as i32
}

// source line 3144
unsafe extern "C" fn _sde_plane_atomic_check(mut plane: *mut drm_plane, mut state: *mut drm_plane_state) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    '__lbl_exit: {
        ret = (0 as i32);
        psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
        pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        ret = sde_plane_rot_atomic_check(plane, state);
        if (ret) != 0 {
            break '__lbl_exit;
        }
        ret = sde_plane_sspp_atomic_check(plane, state);
    } // label: exit
    return ret;
    0 as i32
}

// source line 3168
unsafe extern "C" fn sde_plane_atomic_check(mut plane: *mut drm_plane, mut atomic_state: *mut drm_atomic_commit) -> i32 {
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    if (((!(!(plane).is_null()))) || ((!(!(atomic_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), plane %d atomic_state %d\n\0".as_ptr()) as *const u8), ((b"sde_plane_atomic_check\0".as_ptr()) as *const u8), (3175 as i32), (((!(!(plane).is_null()))) as i32), (((!(!(atomic_state).is_null()))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    state = drm_atomic_get_new_plane_state(((atomic_state) as *const drm_atomic_commit), plane);
    return _sde_plane_atomic_check(plane, state);
}

// source line 3195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_flush(mut plane: *mut drm_plane) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_flush\0".as_ptr()) as *const u8), (3201 as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    if (*(psde)).is_error {
        _sde_plane_color_fill(psde, (((16777215 as i32)) as u32), (((255 as i32)) as u32));
    } else {
        if ((((((*(psde)).color_fill) as u64)) & ((2147483648 as u64)))) != 0 {
            _sde_plane_color_fill(psde, (*(psde)).color_fill, (((255 as i32)) as u32));
        } else {
            if ((((!((*(psde)).pipe_hw).is_null()) && (!((*(pstate)).csc_ptr).is_null()))) && ((((*((*(psde)).pipe_hw)).ops).setup_csc).is_some())) {
                ((((*((*(psde)).pipe_hw)).ops).setup_csc).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).csc_ptr);
            }
        }
    }
    if !((*(plane)).state).is_null() {
        (*(pstate)).pending = ((0 as i32)) != 0;
    }
}

// source line 3230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_set_error(mut plane: *mut drm_plane, mut error: bool) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    if (!(!(plane).is_null())) {
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    (*(psde)).is_error = error;
}

// source line 3241
unsafe extern "C" fn _sde_plane_sspp_setup_sys_cache(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state) {
    let mut state: *mut drm_plane_state = ((*(psde)).base).state;
    let mut sc_cfg: *mut sde_sc_cfg = (((&raw mut (*((*(psde)).catalog)).sc_cfg)) as *mut sde_sc_cfg);
    let mut cfg: *mut sde_hw_pipe_sc_cfg = (((&raw mut (*(pstate)).sc_cfg)) as *mut sde_hw_pipe_sc_cfg);
    let mut prev_rd_en: bool = (*(cfg)).rd_en;
    let mut cache_flag: u32 = 0 as u32;
    let mut cache_rd_type: u32 = 0 as u32;
    let mut cache_wr_type: u32 = 0 as u32;
    let mut cache_state: u32 = 0 as u32;
    if (!(!((*(state)).fb).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid fb on plane %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_sspp_setup_sys_cache\0".as_ptr()) as *const u8), (3252 as i32), (if !((((&raw mut (*(psde)).base)) as *mut drm_plane)).is_null() { ((*((((&raw mut (*(psde)).base)) as *mut drm_plane))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    cache_state = (*(pstate)).static_cache_state;
    msm_framebuffer_get_cache_hint((*(state)).fb, (((&raw mut (cache_flag))) as *mut u32), (((&raw mut (cache_rd_type))) as *mut u32), (((&raw mut (cache_wr_type))) as *mut u32));
    (*(cfg)).rd_en = ((0 as i32)) != 0;
    (*(cfg)).rd_scid = (0 as u32);
    (*(cfg)).flags = (((3 as u64)) as u32);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(psde)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*((*(psde)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*((*(psde)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((cache_state) == ((((4 as i32)) as u32)))) || (((cache_state) == ((((5 as i32)) as u32))))))) {
        (*(cfg)).r#type = (*(pstate)).static_cache_type;
        (*(cfg)).rd_en = ((1 as i32)) != 0;
        (*(cfg)).rd_scid = ((((*(sc_cfg).wrapping_offset(((*(cfg)).r#type) as isize))).llcc_scid) as u32);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(psde)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((40 as i32)) as u64), (((((&raw mut (*((*(psde)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((40 as i32)) as u64), (((((&raw mut (*((*(psde)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (*(cfg)).rd_noallocate = ((0 as i32)) != 0;
            (*(pstate)).static_cache_state = (((2 as i32)) as u32);
        } else {
            (*(cfg)).rd_noallocate = ((cache_state) == ((((5 as i32)) as u32)));
        }
        { let __lp = ((&raw mut (*(cfg)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
    } else {
        if (((((generic_test_bit(((cache_rd_type) as u64), (((((&raw mut (*((*(psde)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32)) != 0) && ((cache_flag) != 0)) {
            (*(cfg)).rd_en = ((1 as i32)) != 0;
            (*(cfg)).r#type = cache_rd_type;
            (*(cfg)).rd_scid = ((((*(sc_cfg).wrapping_offset((cache_rd_type) as isize))).llcc_scid) as u32);
            (*(cfg)).rd_noallocate = ((0 as i32)) != 0;
            { let __lp = ((&raw mut (*(cfg)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
            cache_flag = (((2 as i32)) as u32);
            msm_framebuffer_set_cache_hint((*(state)).fb, cache_flag, cache_rd_type, cache_wr_type);
        }
    }
    if (((!((*(cfg)).rd_en))) && ((!(prev_rd_en)))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_sspp_setup_sys_cache\0".as_ptr()) as *const u8), (3301 as i32), ((-1i128) as i32), (if !((((&raw mut (*(psde)).base)) as *mut drm_plane)).is_null() { ((*((((&raw mut (*(psde)).base)) as *mut drm_plane))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cfg)).r#type, (*(cfg)).rd_scid, (((*(cfg)).rd_en) as i32), (((*(cfg)).rd_noallocate) as i32), (*(cfg)).flags, cache_state, cache_flag, cache_rd_type, cache_wr_type, ((*((*(state)).fb)).base).id, (3235823343 as u32));
    ((((*((*(psde)).pipe_hw)).ops).setup_sys_cache).unwrap_unchecked())((*(psde)).pipe_hw, cfg);
}

// source line 3305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_static_img_control(mut plane: *mut drm_plane, mut state: u32, mut r#type: u32) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_static_img_control\0".as_ptr()) as *const u8), (3312 as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    (*(pstate)).static_cache_state = state;
    (*(pstate)).static_cache_type = r#type;
    if ((((state) == ((((4 as i32)) as u32)))) || (((state) == ((((5 as i32)) as u32))))) {
        _sde_plane_sspp_setup_sys_cache(psde, pstate);
    }
}

// source line 3326
unsafe extern "C" fn _sde_plane_map_prop_to_dirty_bits() {
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((30 as i32)) as isize)) = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((31 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((20 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((21 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((40 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((17 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((27 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((15 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((45 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((38 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((46 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((47 as i32)) as isize))) as *mut i32; let __v: i32 = (1 as i32); *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v };
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((32 as i32)) as isize))) as *mut i32; let __v: i32 = (2 as i32); *__lp = __v; __v }; *__lp = __v; __v };
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((42 as i32)) as isize)) = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((19 as i32)) as isize))) as *mut i32; let __v: i32 = (((4294443551 as u32)) as i32); *__lp = __v; __v };
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((18 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((22 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((39 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((37 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((48 as i32)) as isize))) as *mut i32; let __v: i32 = (0 as i32); *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v };
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((41 as i32)) as isize)) = (16 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((28 as i32)) as isize)) = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((29 as i32)) as isize))) as *mut i32; let __v: i32 = (8 as i32); *__lp = __v; __v };
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((9 as i32)) as isize)) = (32 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((10 as i32)) as isize)) = (64 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((11 as i32)) as isize)) = (128 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((12 as i32)) as isize)) = (256 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((6 as i32)) as isize)) = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((7 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((8 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((23 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((24 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((25 as i32)) as isize))) as *mut i32; let __v: i32 = { let __lp = ((((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((26 as i32)) as isize))) as *mut i32; let __v: i32 = (((4294443551 as u32)) as i32); *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v }; *__lp = __v; __v };
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((33 as i32)) as isize)) = (1024 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((13 as i32)) as isize)) = (2048 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((14 as i32)) as isize)) = (4096 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((34 as i32)) as isize)) = (8192 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((35 as i32)) as isize)) = (131072 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((43 as i32)) as isize)) = (16384 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((16 as i32)) as isize)) = (65536 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((44 as i32)) as isize)) = (32768 as i32);
    (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset(((36 as i32)) as isize)) = (262144 as i32);
}

// source line 3394
#[inline(always)]
unsafe extern "C" fn _sde_plane_allow_uidle(mut psde: *mut sde_plane, mut src: *mut sde_rect, mut dst: *mut sde_rect) -> bool {
    let mut max_downscale: u32 = ((*((*(psde)).catalog)).uidle_cfg).max_dwnscale;
    let mut downscale: u32 = (({ let __a: i32 = (((((*(src)).h) as i32)).wrapping_mul((1000 as i32))); let __b: i32 = (((*(dst)).h) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    return ((if ((downscale) > (max_downscale)) { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 3403
unsafe extern "C" fn _sde_plane_setup_uidle(mut crtc: *mut drm_crtc, mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut src: *mut sde_rect, mut dst: *mut sde_rect) {
    let mut cfg: sde_hw_pipe_uidle_cfg = core::mem::zeroed::<sde_hw_pipe_uidle_cfg>();
    let mut line_time: u32 = sde_crtc_get_line_time(crtc);
    let mut fal1_target_idle_time_ns: u32 = ((((*((*(psde)).catalog)).uidle_cfg).fal1_target_idle_time).wrapping_mul((((1000 as i32)) as u32)));
    let mut fal10_target_idle_time_ns: u32 = ((((*((*(psde)).catalog)).uidle_cfg).fal10_target_idle_time).wrapping_mul((((1000 as i32)) as u32)));
    let mut fal10_threshold: u32 = ((*((*(psde)).catalog)).uidle_cfg).fal10_threshold;
    if (((((((line_time) != 0) && ((fal10_threshold) != 0))) && ((fal10_target_idle_time_ns) != 0))) && ((fal1_target_idle_time_ns) != 0)) {
        (cfg).enable = ((_sde_plane_allow_uidle(psde, src, dst)) as u32);
        (cfg).fal10_threshold = fal10_threshold;
        (cfg).fal10_exit_threshold = ((fal10_threshold).wrapping_add((((2 as i32)) as u32)));
        (cfg).fal1_threshold = { let mut __UNIQUE_ID_x__751: u32 = (((((1 as i32)) as u32)).wrapping_add({ let __a: u32 = (({ let __a: u32 = ((fal1_target_idle_time_ns).wrapping_mul((((1000 as i32)) as u32))); let __b: u32 = line_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
let mut __UNIQUE_ID_y__752: u32 = ((*((*(psde)).catalog)).uidle_cfg).fal1_max_threshold;
{
    {
    }
}
(if ((__UNIQUE_ID_x__751) < (__UNIQUE_ID_y__752)) { __UNIQUE_ID_x__751 } else { __UNIQUE_ID_y__752 }) };
        (cfg).fal_allowed_threshold = ((fal10_threshold).wrapping_add({ let __a: u32 = (({ let __a: u32 = ((fal10_target_idle_time_ns).wrapping_mul((((1000 as i32)) as u32))); let __b: u32 = line_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
        (cfg).fill_level_scale = (0 as u32);
        if (((*((*(psde)).pipe_hw)).ops).setup_uidle_fill_scale).is_some() {
            let mut fl_require0: u32 = (({ let __a: u32 = (*((*(psde)).catalog)).qos_target_time_ns; let __b: u32 = line_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32)));
            let mut fl_require: u32 = { let mut __UNIQUE_ID_x__754: u32 = ((fal10_threshold).wrapping_mul((((1000 as i32)) as u32)));
let mut __UNIQUE_ID_y__755: u32 = fl_require0;
{
    {
    }
}
(if ((__UNIQUE_ID_x__754) > (__UNIQUE_ID_y__755)) { __UNIQUE_ID_x__754 } else { __UNIQUE_ID_y__755 }) };
            let mut fl_scale: u32 = { let __a: u32 = fl_require; let __b: u32 = fal10_threshold; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            let mut fal10_threshold_noscale: u32 = 0 as u32;
            (cfg).fill_level_scale = (if ((fl_scale) <= ((((1 as i32)) as u32))) { (0 as u32) } else { { let __a: u32 = (((32 as i32)) as u32); let __b: u32 = fl_scale; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
            if ((cfg).fill_level_scale) != 0 {
                fal10_threshold_noscale = { let __a: u32 = ((fal10_threshold).wrapping_mul((((32 as i32)) as u32))); let __b: u32 = (cfg).fill_level_scale; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (cfg).fal_allowed_threshold = ((fal10_threshold_noscale).wrapping_add({ let __a: u32 = (({ let __a: u32 = ((fal10_target_idle_time_ns).wrapping_mul((((1000 as i32)) as u32))); let __b: u32 = line_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
            }
        }
    } else {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid settings, will disable UIDLE %d %d %d %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_setup_uidle\0".as_ptr()) as *const u8), (3452 as i32), line_time, fal10_threshold, fal10_target_idle_time_ns, fal1_target_idle_time_ns) };
        memset((((((&raw mut (cfg))) as *mut sde_hw_pipe_uidle_cfg)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d tholds: fal10=%d fal10_exit=%d fal1=%d fal_allowed=%d fill_scale=%d\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (cfg).fal10_threshold, (cfg).fal10_exit_threshold, (cfg).fal1_threshold, (cfg).fal_allowed_threshold, (cfg).fill_level_scale);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d times: line:%d fal1_idle:%d fal10_idle:%d dwnscale:%d\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), line_time, fal1_target_idle_time_ns, fal10_target_idle_time_ns, ((*((*(psde)).catalog)).uidle_cfg).max_dwnscale);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_setup_uidle\0".as_ptr()) as *const u8), (3469 as i32), (4 as i32), (cfg).enable, (cfg).fal10_threshold, (cfg).fal10_exit_threshold, (cfg).fal1_threshold, (cfg).fal_allowed_threshold, (cfg).fill_level_scale, ((*((*(psde)).catalog)).uidle_cfg).max_dwnscale, (3235823343 as u32));
    if (((*((*(psde)).pipe_hw)).ops).setup_uidle_fill_scale).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).setup_uidle_fill_scale).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (cfg))) as *mut sde_hw_pipe_uidle_cfg));
    }
    ((((*((*(psde)).pipe_hw)).ops).setup_uidle).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (cfg))) as *mut sde_hw_pipe_uidle_cfg), (*(pstate)).multirect_index);
}

// source line 3479
unsafe extern "C" fn _sde_plane_update_secure_session(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state) {
    let mut enable: bool = ((0 as i32)) != 0;
    let mut mode: i32 = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    if ((((mode) == ((1 as i32)))) || (((mode) == ((3 as i32))))) {
        enable = ((1 as i32)) != 0;
    }
    ((((*((*(psde)).pipe_hw)).ops).setup_secure_address).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, enable);
}

// source line 3496
unsafe extern "C" fn _sde_plane_cac_loopback_update_pp_idx(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut cac_mode: u32) -> u32 {
    let mut mixer: *mut sde_lm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_lm_cfg);
    let mut pp_idx: u32 = (((15 as i32)) as u32);
    let mut pref_lm: u32 = 0 as u32;
    let mut parent_lm: u32 = 0 as u32;
    let mut rect_id: i32 = 0 as i32;
    if ((((cac_mode) == ((((8 as i32)) as u32)))) && ((((((*(psde)).pipe) >= ((((1 as i32)) as u32)))) && ((((*(psde)).pipe) <= ((((8 as i32)) as u32))))))) {
        rect_id = (if ((((*(psde)).is_virtual) as i32)) != 0 { (1 as i32) } else { (0 as i32) });
        pref_lm = (*((((((((&raw const (*((*(psde)).pipe_sblk)).cac_lm_pref)) as *const [u32; 2])).wrapping_offset(((1 as i32)) as isize))) as *const u32)).wrapping_offset((rect_id) as isize));
        mixer = ((((&raw mut (*((*(psde)).catalog)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((pref_lm) as isize);
        parent_lm = (*(mixer)).parent_mixer_id;
        mixer = ((((&raw mut (*((*(psde)).catalog)).mixer)) as *mut sde_lm_cfg)).wrapping_offset((parent_lm) as isize);
        pp_idx = (*(mixer)).pingpong;
        return ((pp_idx).wrapping_sub((((1 as i32)) as u32)));
    } else {
        return pp_idx;
    }
    0 as u32
}

// source line 3523
unsafe extern "C" fn _sde_plane_update_roi_config(mut plane: *mut drm_plane, mut crtc: *mut drm_crtc, mut fb: *mut drm_framebuffer) {
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut msm_fmt: *const msm_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_format);
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut src: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut dst: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut crtc_roi: *const sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rect);
    let mut q16_data: bool = ((1 as i32)) != 0;
    let mut idx: i32 = 0 as i32;
    let mut cac_pipe: bool = ((0 as i32)) != 0;
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    state = (*(plane)).state;
    pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    cac_pipe = sde_plane_is_cac_enabled(pstate);
    msm_fmt = msm_framebuffer_format(fb);
    if (!(!(msm_fmt).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d plane%d: null format\n\0".as_ptr()) as *const u8), ((b"_sde_plane_update_roi_config\0".as_ptr()) as *const u8), (3547 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    fmt = (({ {
}
(((((((msm_fmt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) }) as *const sde_format);
    {
        (*((((&raw mut (src))) as *mut sde_rect))).x = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_x) >> (((16 as i32)) as u32)) } else { (*(state)).src_x })) as u16);
        (*((((&raw mut (src))) as *mut sde_rect))).y = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_y) >> (((16 as i32)) as u32)) } else { (*(state)).src_y })) as u16);
        (*((((&raw mut (src))) as *mut sde_rect))).w = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_w) >> (((16 as i32)) as u32)) } else { (*(state)).src_w })) as u16);
        (*((((&raw mut (src))) as *mut sde_rect))).h = (((if (((q16_data) as i32)) != 0 { (((*(state)).src_h) >> (((16 as i32)) as u32)) } else { (*(state)).src_h })) as u16);
    }
    {
        (*((((&raw mut (dst))) as *mut sde_rect))).x = (((if (!(q16_data)) { (((*(state)).crtc_x) >> (((16 as i32)) as u32)) } else { (*(state)).crtc_x })) as u16);
        (*((((&raw mut (dst))) as *mut sde_rect))).y = (((if (!(q16_data)) { (((*(state)).crtc_y) >> (((16 as i32)) as u32)) } else { (*(state)).crtc_y })) as u16);
        (*((((&raw mut (dst))) as *mut sde_rect))).w = (((if (!(q16_data)) { (((*(state)).crtc_w) >> (((16 as i32)) as u32)) } else { (*(state)).crtc_w })) as u16);
        (*((((&raw mut (dst))) as *mut sde_rect))).h = (((if (!(q16_data)) { (((*(state)).crtc_h) >> (((16 as i32)) as u32)) } else { (*(state)).crtc_h })) as u16);
    }
    {
        (*((((&raw mut ((*(psde)).pipe_cfg).src_rect_extn)) as *mut sde_rect))).x = ((((((*(pstate)).src_rect_extn).x) as i32)) as u16);
        (*((((&raw mut ((*(psde)).pipe_cfg).src_rect_extn)) as *mut sde_rect))).y = ((((((*(pstate)).src_rect_extn).y) as i32)) as u16);
        (*((((&raw mut ((*(psde)).pipe_cfg).src_rect_extn)) as *mut sde_rect))).w = ((((((*(pstate)).src_rect_extn).w) as i32)) as u16);
        (*((((&raw mut ((*(psde)).pipe_cfg).src_rect_extn)) as *mut sde_rect))).h = ((((((*(pstate)).src_rect_extn).h) as i32)) as u16);
    }
    {
        (*((((&raw mut ((*(psde)).pipe_cfg).dst_rect_extn)) as *mut sde_rect))).x = ((((((*(pstate)).dst_rect_extn).x) as i32)) as u16);
        (*((((&raw mut ((*(psde)).pipe_cfg).dst_rect_extn)) as *mut sde_rect))).y = ((((((*(pstate)).dst_rect_extn).y) as i32)) as u16);
        (*((((&raw mut ((*(psde)).pipe_cfg).dst_rect_extn)) as *mut sde_rect))).w = ((((((*(pstate)).dst_rect_extn).w) as i32)) as u16);
        (*((((&raw mut ((*(psde)).pipe_cfg).dst_rect_extn)) as *mut sde_rect))).h = ((((((*(pstate)).dst_rect_extn).h) as i32)) as u16);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d FB[%u] %u,%u,%ux%u->crtc%u %d,%d,%ux%u, %4.4s ubwc %d\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(fb)).base).id, (((src).x) as i32), (((src).y) as i32), (((src).w) as i32), (((src).h) as i32), ((*(crtc)).base).id, (((dst).x) as i32), (((dst).y) as i32), (((dst).w) as i32), (((dst).h) as i32), (((((&raw const ((*(fmt)).base).pixel_format)) as *const u32)) as *mut u8), (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) as i32));
        } else {
            (0 as i32);
        }
    }
    if ((((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((40 as i32)) as isize))).value } else { (0 as u64) })) & ((1 as u64)))) != 0 {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d deinterlace\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        {
            idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv }; }
                if !(((idx) < ((4 as i32)))) { break '__kf_loop_1; }
                { let __lp = ((((((&raw mut (((*(psde)).pipe_cfg).layout).plane_pitch)) as *mut u32)).wrapping_offset((idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old << (((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        { let __lp = ((&raw mut (src).h)) as *mut u16; let __old = *__lp; let __nv = { let __b: u16 = (((2 as i32)) as u16); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        (src).y = (({ let __a: i32 = (((((((src).y) as i32)).wrapping_add((2 as i32)))).wrapping_sub((1 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        { let __lp = ((&raw mut (src).y)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u16))); *__lp = __nv; __nv };
    }
    sde_crtc_get_crtc_roi((*(crtc)).state, (((&raw mut (crtc_roi))) as *mut *const sde_rect));
    { let __lp = ((&raw mut (dst).x)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub((((((*(crtc_roi)).x) as i32)) as u16)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (dst).y)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub((((((*(crtc_roi)).y) as i32)) as u16)); *__lp = __nv; __nv };
    if (((*((*(psde)).pipe_hw)).ops).setup_uidle).is_some() {
        _sde_plane_setup_uidle(crtc, psde, pstate, (((&raw mut (src))) as *mut sde_rect), (((&raw mut (dst))) as *mut sde_rect));
    }
    ((*(psde)).pipe_cfg).src_rect = src;
    ((*(psde)).pipe_cfg).dst_rect = dst;
    _sde_plane_setup_scaler(psde, pstate, fmt, ((0 as i32)) != 0);
    _sde_plane_setup_panel_stacking(psde, pstate);
    (*(psde)).color_fill = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((19 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((((((*(psde)).color_fill) as u64)) & ((2147483648 as u64)))) != 0 {
        (*(pstate)).dirty = (0 as u32);
    } else {
        if (((*((*(psde)).pipe_hw)).ops).setup_rects).is_some() {
            ((((*((*(psde)).pipe_hw)).ops).setup_rects).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).pipe_cfg)) as *mut sde_hw_pipe_cfg), (*(pstate)).multirect_index);
        }
    }
    if (((((*((*(psde)).pipe_hw)).ops).setup_pe).is_some()) && ((((*(pstate)).multirect_index) != ((((2 as i32)) as u32))))) {
        ((((*((*(psde)).pipe_hw)).ops).setup_pe).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).pixel_ext)) as *mut sde_hw_pixel_ext), cac_pipe);
    }
    if (((((*((*(psde)).pipe_hw)).ops).setup_scaler).is_some()) && ((((*(pstate)).multirect_index) != ((((2 as i32)) as u32))))) {
        (*((*(psde)).pipe_hw)).ctl = _sde_plane_get_hw_ctl(((plane) as *const drm_plane), (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state));
        ((((*((*(psde)).pipe_hw)).ops).setup_scaler).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).pipe_cfg)) as *mut sde_hw_pipe_cfg), (((&raw mut (*(psde)).pixel_ext)) as *mut sde_hw_pixel_ext), (((((&raw mut (*(psde)).scaler3_cfg)) as *mut sde_hw_scaler3_cfg)) as *mut core::ffi::c_void));
    }
    if (((*((*(psde)).pipe_hw)).ops).setup_excl_rect).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).setup_excl_rect).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(pstate)).excl_rect)) as *mut sde_rect), (*(pstate)).multirect_index);
    }
    if (((*((*(psde)).pipe_hw)).ops).update_multirect).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).update_multirect).unwrap_unchecked())((*(psde)).pipe_hw, ((1 as i32)) != 0, (*(pstate)).multirect_index, (*(pstate)).multirect_mode);
    }
    if (((*((*(psde)).pipe_hw)).ops).setup_line_insertion).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).setup_line_insertion).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((&raw mut (*(pstate)).line_insertion_cfg)) as *mut sde_hw_pipe_line_insertion_cfg));
    }
    if (((((((*((*(psde)).pipe_hw)).ops).setup_scaler_cac).is_some()) && ((!(is_sde_plane_virtual(plane)))))) && ((((((sde_plane_in_cac_fetch_mode(pstate)) as i32)) != 0) || ((((((*(psde)).scaler3_cfg).cac_cfg).fov_mode) != ((0 as u32))))))) {
        ((((*((*(psde)).pipe_hw)).ops).setup_scaler_cac).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut ((*(psde)).scaler3_cfg).cac_cfg)) as *mut sde_hw_cac_cfg));
    }
    if (((((*((*(psde)).pipe_hw)).ops).setup_img_size).is_some()) && ((((cac_pipe) as i32)) != 0)) {
        ((((*((*(psde)).pipe_hw)).ops).setup_img_size).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(pstate)).src_img_rec)) as *mut sde_rect));
    }
}

// source line 3660
#[inline(always)]
unsafe extern "C" fn sde_plane_is_fov_dual_eye(mut fov_mode: u32) -> bool {
    return ((((fov_mode) == ((((2 as i32)) as u32)))) || (((fov_mode) == ((((3 as i32)) as u32)))));
}

// source line 3670
unsafe extern "C" fn _sde_plane_update_format_and_rects(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut fmt: *const sde_format) {
    let mut src_flags: u32 = (0 as u32);
    let mut color_mask: u32 = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((48 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    let mut cac_mode: u32 = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    let mut fov_en: bool = ((0 as i32)) != 0;
    let mut pp_idx: u32 = 0 as u32;
    let mut format_is_yuv: bool = false;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d rotation 0x%X\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(pstate)).rotation);
        } else {
            (0 as i32);
        }
    }
    if ((((*(pstate)).rotation) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = src_flags; let __nv = (__old | ((((2 as i32)) as u32))); src_flags = __nv; __nv };
    }
    if ((((*(pstate)).rotation) & ((((32 as i32)) as u32)))) != 0 {
        { let __old = src_flags; let __nv = (__old | ((((4 as i32)) as u32))); src_flags = __nv; __nv };
    }
    if ((((*(pstate)).rotation) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = src_flags; let __nv = (__old | ((((16 as i32)) as u32))); src_flags = __nv; __nv };
    }
    ((((*((*(psde)).pipe_hw)).ops).setup_format).unwrap_unchecked())((*(psde)).pipe_hw, fmt, (*(pstate)).const_alpha_en, src_flags, (*(pstate)).multirect_index, color_mask);
    if (((*((*(psde)).pipe_hw)).ops).setup_cdp).is_some() {
        let mut cdp_cfg: *mut sde_hw_pipe_cdp_cfg = (((&raw mut (*(pstate)).cdp_cfg)) as *mut sde_hw_pipe_cdp_cfg);
        memset(((cdp_cfg) as *mut core::ffi::c_void), (0 as i32), (8u64));
        (*(cdp_cfg)).enable = ((*((((&raw mut ((*((*(psde)).catalog)).perf).cdp_cfg)) as *mut sde_perf_cdp_cfg)).wrapping_offset(((0 as i32)) as isize))).rd_enable;
        (*(cdp_cfg)).ubwc_meta_enable = (((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0));
        (*(cdp_cfg)).tile_amortize_enable = (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) || ((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))))));
        (*(cdp_cfg)).preload_ahead = (((1 as i32)) as u32);
        ((((*((*(psde)).pipe_hw)).ops).setup_cdp).unwrap_unchecked())((*(psde)).pipe_hw, cdp_cfg, (*(pstate)).multirect_index);
    }
    _sde_plane_sspp_setup_sys_cache(psde, pstate);
    format_is_yuv = ((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    _sde_plane_setup_csc(psde, pstate, format_is_yuv);
    if (((*((*(psde)).pipe_hw)).ops).setup_inverse_pma).is_some() {
        let mut pma_mode: u32 = (0 as u32);
        if ((*(fmt)).alpha_enable) != 0 {
            pma_mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((32 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        }
        ((((*((*(psde)).pipe_hw)).ops).setup_inverse_pma).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, pma_mode);
    }
    if (((*((*(psde)).pipe_hw)).ops).setup_dgm_csc).is_some() {
        ((((*((*(psde)).pipe_hw)).ops).setup_dgm_csc).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (*(pstate)).csc_usr_ptr);
    }
    if (((*((*(psde)).pipe_hw)).ops).set_ubwc_stats_roi).is_some() {
        if (((((((*(fmt)).fetch_mode) == ((((2 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*(fmt)).flag)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw const (*(fmt)).flag)) as *const u64)) as *const u64))) as i32) })) != 0)))) {
            ((((*((*(psde)).pipe_hw)).ops).set_ubwc_stats_roi).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (((&raw mut (*(pstate)).ubwc_stats_roi)) as *mut sde_drm_ubwc_stats_roi));
        } else {
            ((((*((*(psde)).pipe_hw)).ops).set_ubwc_stats_roi).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_ubwc_stats_roi));
        }
    }
    if (((*((*(psde)).pipe_hw)).ops).setup_cac_ctrl).is_some() {
        fov_en = sde_plane_is_fov_dual_eye((((*(psde)).scaler3_cfg).cac_cfg).fov_mode);
        pp_idx = _sde_plane_cac_loopback_update_pp_idx(psde, pstate, cac_mode);
        ((((*((*(psde)).pipe_hw)).ops).setup_cac_ctrl).unwrap_unchecked())((*(psde)).pipe_hw, cac_mode, fov_en, pp_idx);
    }
}

// source line 3747
unsafe extern "C" fn _sde_plane_update_sharpening(mut psde: *mut sde_plane) {
    ((*(psde)).sharp_cfg).strength = (((32 as i32)) as u32);
    ((*(psde)).sharp_cfg).edge_thr = (((112 as i32)) as u32);
    ((*(psde)).sharp_cfg).smooth_thr = (((8 as i32)) as u32);
    ((*(psde)).sharp_cfg).noise_thr = (((2 as i32)) as u32);
    ((((*((*(psde)).pipe_hw)).ops).setup_sharpening).unwrap_unchecked())((*(psde)).pipe_hw, (((&raw mut (*(psde)).sharp_cfg)) as *mut sde_hw_sharp_cfg));
}

// source line 3758
unsafe extern "C" fn _sde_plane_update_properties(mut plane: *mut drm_plane, mut crtc: *mut drm_crtc, mut fb: *mut drm_framebuffer) {
    let mut nplanes: u32 = 0 as u32;
    let mut msm_fmt: *const msm_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_format);
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    state = (*(plane)).state;
    pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    if (!(!(pstate).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane state for plane%d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_update_properties\0".as_ptr()) as *const u8), (3774 as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    msm_fmt = msm_framebuffer_format(fb);
    if (!(!(msm_fmt).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d plane%d: null format\n\0".as_ptr()) as *const u8), ((b"_sde_plane_update_properties\0".as_ptr()) as *const u8), (3781 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    fmt = (({ {
}
(((((((msm_fmt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) }) as *const sde_format);
    nplanes = (((*(fmt)).num_planes) as u32);
    if ((((*(pstate)).dirty) & ((((16 as i32)) as u32)))) != 0 {
        _sde_plane_update_secure_session(psde, pstate);
    }
    if ((((*(pstate)).dirty) & ((((1 as i32)) as u32)))) != 0 {
        _sde_plane_update_roi_config(plane, crtc, fb);
    }
    if ((((((((*(pstate)).dirty) & ((((2 as i32)) as u32)))) != 0) || (((((*(pstate)).dirty) & ((((1 as i32)) as u32)))) != 0))) && ((((*((*(psde)).pipe_hw)).ops).setup_format).is_some())) {
        _sde_plane_update_format_and_rects(psde, pstate, fmt);
    }
    sde_color_process_plane_setup(plane);
    if ((((((*(pstate)).dirty) & ((((4 as i32)) as u32)))) != 0) && ((((*((*(psde)).pipe_hw)).ops).setup_sharpening).is_some())) {
        _sde_plane_update_sharpening(psde);
    }
    if ((((*(pstate)).dirty) & ((((515 as i32)) as u32)))) != 0 {
        _sde_plane_set_qos_lut(plane, crtc, fb);
    }
    _sde_plane_set_qos_ctrl(plane, ((1 as i32)) != 0, (((4 as i32)) as u32));
    _sde_plane_set_ot_limit(plane, crtc);
    if ((((*(pstate)).dirty) & ((((8 as i32)) as u32)))) != 0 {
        _sde_plane_set_ts_prefill(plane, pstate);
    }
    if ((((*(pstate)).dirty) & ((((512 as i32)) as u32)))) != 0 {
        _sde_plane_set_qos_remap(plane);
    }
    sde_kms = _sde_plane_get_kms(plane);
    if (((((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })) == ((((5 as i32)) as u64)))) && (!(sde_kms).is_null())) {
        sde_vbif_setup_clk_force_ctrl(sde_kms, (*((*((*(psde)).pipe_hw)).cap)).clk_ctrl, ((1 as i32)) != 0);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_update_properties\0".as_ptr()) as *const u8), (3824 as i32), ((-1i128) as i32), (*((*((*(psde)).pipe_hw)).cap)).clk_ctrl, (1 as i32), (3235823343 as u32));
    }
    (*(pstate)).dirty = (0 as u32);
}

// source line 3831
unsafe extern "C" fn _sde_plane_check_lut_dirty(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state) {
    if (((((*(pstate)).scaler3_cfg).lut_flag) != 0) || ((!((((*(pstate)).scaler3_cfg).enable) != 0)))) {
        return;
    }
    ((*(pstate)).scaler3_cfg).lut_flag = (*(psde)).cached_lut_flag;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_check_lut_dirty\0".as_ptr()) as *const u8), (3842 as i32), ((-1i128) as i32), (if !((((&raw mut (*(psde)).base)) as *mut drm_plane)).is_null() { ((*((((&raw mut (*(psde)).base)) as *mut drm_plane))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(pstate)).scaler3_cfg).lut_flag, (60333 as i32), (3235823343 as u32));
}

// source line 3845
unsafe extern "C" fn sde_plane_sspp_atomic_update(mut plane: *mut drm_plane, mut old_state: *mut drm_plane_state) -> i32 {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut old_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut idx: i32 = 0 as i32;
    let mut dirty_prop_flag: i32 = 0 as i32;
    let mut is_rt: bool = false;
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_sspp_atomic_update\0".as_ptr()) as *const u8), (3859 as i32)) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(!((*(plane)).state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane state\n\0".as_ptr()) as *const u8), ((b"sde_plane_sspp_atomic_update\0".as_ptr()) as *const u8), (3862 as i32)) };
            return ((22 as i32)).wrapping_neg();
        } else {
            if (!(!(old_state).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid old state\n\0".as_ptr()) as *const u8), ((b"sde_plane_sspp_atomic_update\0".as_ptr()) as *const u8), (3865 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    state = (*(plane)).state;
    pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    old_pstate = { {
}
(((((((old_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    crtc = (*(state)).crtc;
    fb = (*(state)).fb;
    if (((!(!(crtc).is_null()))) || ((!(!(fb).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid crtc %d or fb %d\n\0".as_ptr()) as *const u8), ((b"sde_plane_sspp_atomic_update\0".as_ptr()) as *const u8), (3880 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((!(!(crtc).is_null()))) as i32), (((!(!(fb).is_null()))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d sspp:%dx%d/%4.4s/%llx/%dx%d+%d+%d/%x crtc:%dx%d+%d+%d\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, (*((*(state)).fb)).width, (*((*(state)).fb)).height, (((((&raw const (*((*((*(state)).fb)).format)).format)) as *const u32)) as *mut u8), (*((*(state)).fb)).modifier, (((*(state)).src_w) >> (((16 as i32)) as u32)), (((*(state)).src_h) >> (((16 as i32)) as u32)), (((*(state)).src_x) >> (((16 as i32)) as u32)), (((*(state)).src_y) >> (((16 as i32)) as u32)), (*(pstate)).rotation, (*(state)).crtc_w, (*(state)).crtc_h, (*(state)).crtc_x, (*(state)).crtc_y);
        } else {
            (0 as i32);
        }
    }
    if (((((*(pstate)).scaler3_cfg).enable) != 0) && ((((*(pstate)).scaler3_cfg).lut_flag) != 0)) {
        (*(psde)).cached_lut_flag = ((*(pstate)).scaler3_cfg).lut_flag;
    }
    if (*(psde)).revalidate {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane:%d - reconfigure all the parameters\n\0".as_ptr()) as *const u8), ((*(plane)).base).id);
            } else {
                (0 as i32);
            }
        }
        _sde_plane_check_lut_dirty(psde, pstate);
        (*(pstate)).dirty = (4294967295 as u32);
        (*(psde)).revalidate = ((0 as i32)) != 0;
    }
    mutex_lock((((&raw mut ((*(psde)).property_info).property_lock)) as *mut mutex));
    '__kf_loop_1: while (({ let __v: i32 = msm_property_pop_dirty((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state)); idx = __v; __v }) >= ((0 as i32))) {
        dirty_prop_flag = (*((((&raw mut (plane_prop_array))) as *mut i32)).wrapping_offset((idx) as isize));
        { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | (((dirty_prop_flag) as u32))); *__lp = __nv; __nv };
    }
    mutex_unlock((((&raw mut ((*(psde)).property_info).property_lock)) as *mut mutex));
    _sde_plane_sspp_atomic_check_mode_changed(psde, state, old_state);
    if sde_crtc_is_crtc_roi_dirty((*(crtc)).state) {
        { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(pstate)).dirty) & ((((1 as i32)) as u32)))) != 0 {
        memset((((((&raw mut (*(psde)).pipe_cfg)) as *mut sde_hw_pipe_cfg)) as *mut core::ffi::c_void), (0 as i32), (112u64));
    }
    _sde_plane_set_scanout(plane, pstate, (((&raw mut (*(psde)).pipe_cfg)) as *mut sde_hw_pipe_cfg), fb);
    is_rt = sde_crtc_is_rt_client(crtc, (*(crtc)).state);
    if ((((((is_rt) as i32)) != ((((*(psde)).is_rt_pipe) as i32)))) || ((((drm_crtc_state::__bf_get_mode_changed((((*(crtc)).state) as *const drm_crtc_state))) as i32)) != 0)) {
        (*(psde)).is_rt_pipe = is_rt;
        (*(psde)).wb_usage_type = (if ((((*(psde)).is_rt_pipe) as i32)) != 0 { (0 as u32) } else { sde_crtc_get_wb_usage_type(crtc) });
        { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (!(((*(pstate)).dirty) != 0)) {
        return (0 as i32);
    }
    (*(pstate)).pending = ((1 as i32)) != 0;
    _sde_plane_set_qos_ctrl(plane, ((0 as i32)) != 0, (((4 as i32)) as u32));
    _sde_plane_update_properties(plane, crtc, fb);
    return (0 as i32);
}

// source line 3957
unsafe extern "C" fn _sde_plane_atomic_disable(mut plane: *mut drm_plane, mut old_state: *mut drm_plane_state) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut old_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut multirect_index: u32 = (((1 as i32)) as u32);
    let mut skip_blend_plane: sde_cp_crtc_skip_blend_plane = core::mem::zeroed::<sde_cp_crtc_skip_blend_plane>();
    let mut blend_type: u32 = 0 as u32;
    let mut old_cac_mode: u32 = 0 as u32;
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"_sde_plane_atomic_disable\0".as_ptr()) as *const u8), (3970 as i32)) };
        return;
    } else {
        if (!(!((*(plane)).state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane state\n\0".as_ptr()) as *const u8), ((b"_sde_plane_atomic_disable\0".as_ptr()) as *const u8), (3973 as i32)) };
            return;
        } else {
            if (!(!(old_state).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid old state\n\0".as_ptr()) as *const u8), ((b"_sde_plane_atomic_disable\0".as_ptr()) as *const u8), (3976 as i32)) };
                return;
            }
        }
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    state = (*(plane)).state;
    pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    old_pstate = { {
}
(((((((old_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    blend_type = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    old_cac_mode = (((if ((!(old_pstate).is_null()) && (true)) { ((*((((&raw mut (*(old_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((((blend_type) == ((((5 as i32)) as u32)))) && (!((*(old_state)).crtc).is_null())) {
        (skip_blend_plane).valid_plane = ((0 as i32)) != 0;
        (skip_blend_plane).plane = (0 as u32);
        (skip_blend_plane).is_virtual = is_sde_plane_virtual(plane);
        sde_cp_set_skip_blend_plane_info((*(old_state)).crtc, (((&raw mut (skip_blend_plane))) as *mut sde_cp_crtc_skip_blend_plane));
        sde_crtc_disable_cp_features((*(old_state)).crtc);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_atomic_disable\0".as_ptr()) as *const u8), (4000 as i32), ((-1i128) as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((is_sde_plane_virtual(plane)) as i32), (*(pstate)).multirect_mode, (3235823343 as u32));
    (*(pstate)).pending = ((1 as i32)) != 0;
    (*(pstate)).static_cache_state = (0 as u32);
    if is_sde_plane_virtual(plane) {
        multirect_index = (((2 as i32)) as u32);
    }
    if ((!((*(psde)).pipe_hw).is_null()) && ((((*((*(psde)).pipe_hw)).ops).update_multirect).is_some())) {
        ((((*((*(psde)).pipe_hw)).ops).update_multirect).unwrap_unchecked())((*(psde)).pipe_hw, ((0 as i32)) != 0, multirect_index, (((2 as i32)) as u32));
    }
    if ((old_cac_mode) != ((0 as u32))) {
        if ((!((*(psde)).pipe_hw).is_null()) && ((((*((*(psde)).pipe_hw)).ops).setup_cac_ctrl).is_some())) {
            ((((*((*(psde)).pipe_hw)).ops).setup_cac_ctrl).unwrap_unchecked())((*(psde)).pipe_hw, (0 as u32), ((0 as i32)) != 0, (((15 as i32)) as u32));
        }
        sde_plane_ctl_flush(plane, _sde_plane_get_hw_ctl(((plane) as *const drm_plane), old_state), ((1 as i32)) != 0);
    }
}

// source line 4025
unsafe extern "C" fn _sde_plane_atomic_update(mut plane: *mut drm_plane, mut old_state: *mut drm_plane_state) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"_sde_plane_atomic_update\0".as_ptr()) as *const u8), (4036 as i32)) };
        return;
    } else {
        if (!(!((*(plane)).state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane state\n\0".as_ptr()) as *const u8), ((b"_sde_plane_atomic_update\0".as_ptr()) as *const u8), (4039 as i32)) };
            return;
        }
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    (*(psde)).is_error = ((0 as i32)) != 0;
    state = (*(plane)).state;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    if (!(sde_plane_enabled(((state) as *const drm_plane_state)))) {
        _sde_plane_atomic_disable(plane, old_state);
    } else {
        let mut ret: i32 = sde_plane_sspp_atomic_update(plane, old_state);
        { let mut __ret_warn_on: i32 = (((!((!(((ret) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_plane_21();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
}

// source line 4061
unsafe extern "C" fn sde_plane_atomic_update(mut plane: *mut drm_plane, mut atomic_state: *mut drm_atomic_commit) {
    let mut old_state: *mut drm_plane_state = drm_atomic_get_old_plane_state(((atomic_state) as *const drm_atomic_commit), plane);
    _sde_plane_atomic_update(plane, old_state);
}

// source line 4070
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_restore(mut plane: *mut drm_plane) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_restore\0".as_ptr()) as *const u8), (4075 as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if (!((*(psde)).revalidate)) {
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    _sde_plane_atomic_update(plane, (*(plane)).state);
}

// source line 4098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_is_cache_required(mut plane: *mut drm_plane, mut r#type: u32) -> bool {
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut cache_flag: u32 = 0 as u32;
    let mut cache_rd_type: u32 = 0 as u32;
    let mut cache_wr_type: u32 = 0 as u32;
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_is_cache_required\0".as_ptr()) as *const u8), (4105 as i32)) };
        return ((0 as i32)) != 0;
    }
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    msm_framebuffer_get_cache_hint((*((*(plane)).state)).fb, (((&raw mut (cache_flag))) as *mut u32), (((&raw mut (cache_rd_type))) as *mut u32), (((&raw mut (cache_wr_type))) as *mut u32));
    if (((((((*(pstate)).sc_cfg).rd_en) as i32)) != 0) && (((((((((*(pstate)).sc_cfg).r#type) == (r#type))) || ((((cache_flag) != 0) && (((cache_rd_type) == (r#type))))))) || ((((cache_flag) != 0) && (((cache_wr_type) == (r#type)))))))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_plane_is_cache_required\0".as_ptr()) as *const u8), (4119 as i32), (4 as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), r#type, ((((*(pstate)).sc_cfg).rd_en) as i32), ((*(pstate)).sc_cfg).r#type, cache_flag, cache_rd_type, cache_wr_type, ((*((*((*(plane)).state)).fb)).base).id, (3235823343 as u32));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4126
unsafe extern "C" fn _sde_plane_install_master_only_properties(mut psde: *mut sde_plane) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    if ((*((*(psde)).pipe_sblk)).maxhdeciexp) != 0 {
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"h_decimate\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((*((*(psde)).pipe_sblk)).maxhdeciexp) as u64), (0 as u64), (((20 as i32)) as u32));
    }
    if ((*((*(psde)).pipe_sblk)).maxvdeciexp) != 0 {
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"v_decimate\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((*((*(psde)).pipe_sblk)).maxvdeciexp) as u64), (0 as u64), (((21 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((8 as u64)))) != 0 {
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"scaler_v2\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((31 as i32)) as u32));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"lut_ed\0".as_ptr()) as *const u8), (0 as i32), (((3 as i32)) as u32));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"lut_cir\0".as_ptr()) as *const u8), (0 as i32), (((4 as i32)) as u32));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"lut_sep\0".as_ptr()) as *const u8), (0 as i32), (((5 as i32)) as u32));
    } else {
        if ((((*(psde)).features) & ((4194304 as u64)))) != 0 {
            msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"scaler_v2\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((31 as i32)) as u32));
            msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"lut_sep\0".as_ptr()) as *const u8), (0 as i32), (((5 as i32)) as u32));
        } else {
            if ((((*(psde)).features) & ((4194316 as u64)))) != 0 {
                msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"scaler_v1\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((30 as i32)) as u32));
            }
        }
    }
    if ((((((*(psde)).features) & ((16 as u64)))) != 0) || (((((*(psde)).features) & ((32 as u64)))) != 0)) {
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"csc_v1\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (0 as u32));
    }
    if ((((*(psde)).features) & ((64 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_HUE_V\0".as_ptr()) as *mut u8), ((((*((*(psde)).pipe_sblk)).hsic_blk).version) >> (((16 as i32)) as u32)));
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as u64), (((4294967295 as u32)) as u64), (0 as u64), (((23 as i32)) as u32));
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_SATURATION_V\0".as_ptr()) as *mut u8), ((((*((*(psde)).pipe_sblk)).hsic_blk).version) >> (((16 as i32)) as u32)));
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as u64), (((4294967295 as u32)) as u64), (0 as u64), (((24 as i32)) as u32));
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_VALUE_V\0".as_ptr()) as *mut u8), ((((*((*(psde)).pipe_sblk)).hsic_blk).version) >> (((16 as i32)) as u32)));
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as u64), (((4294967295 as u32)) as u64), (0 as u64), (((25 as i32)) as u32));
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_CONTRAST_V\0".as_ptr()) as *mut u8), ((((*((*(psde)).pipe_sblk)).hsic_blk).version) >> (((16 as i32)) as u32)));
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as u64), (((4294967295 as u32)) as u64), (0 as u64), (((26 as i32)) as u32));
    }
}

// source line 4204
unsafe extern "C" fn _sde_plane_install_colorproc_properties(mut psde: *mut sde_plane, mut info: *mut sde_kms_info) {
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut is_master: bool = (!((*(psde)).is_virtual));
    static ucsc_gc: [drm_prop_enum_list; 5] = unsafe { { let mut __init: [drm_prop_enum_list; 5] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"disable\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"srgb\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"pq\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"gamma2_2\0".as_ptr()) as *const u8);
__init[4].r#type = (4 as i32);
__init[4].name = ((b"hlg\0".as_ptr()) as *const u8);
__init } };
    static ucsc_igc: [drm_prop_enum_list; 6] = unsafe { { let mut __init: [drm_prop_enum_list; 6] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"disable\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"srgb\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"rec709\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"gamma2_2\0".as_ptr()) as *const u8);
__init[4].r#type = (4 as i32);
__init[4].name = ((b"hlg\0".as_ptr()) as *const u8);
__init[5].r#type = (5 as i32);
__init[5].name = ((b"pq\0".as_ptr()) as *const u8);
__init } };
    if (((((((is_master) as i32)) != 0) && (((((*(psde)).features) & ((131072 as u64)))) != 0))) || (((((*(psde)).features) & ((262144 as u64)))) != 0)) {
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"inverse_pma\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((1 as i32)) as u64), (0 as u64), (((32 as i32)) as u32));
        sde_kms_info_add_keyint(info, ((b"inverse_pma\0".as_ptr()) as *const u8), (((1 as i32)) as i64));
    }
    if ((((*(psde)).features) & ((524288 as u64)))) != 0 {
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"csc_dma_v1\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((1 as i32)) as u32));
        sde_kms_info_add_keyint(info, ((b"csc_dma_v1\0".as_ptr()) as *const u8), (((1 as i32)) as i64));
    }
    if ((((*(psde)).features) & ((128 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_SKIN_COLOR_V\0".as_ptr()) as *mut u8), ((((*((*(psde)).pipe_sblk)).memcolor_blk).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((6 as i32)) as u32));
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_SKY_COLOR_V\0".as_ptr()) as *mut u8), ((((*((*(psde)).pipe_sblk)).memcolor_blk).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((7 as i32)) as u32));
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_FOLIAGE_COLOR_V\0".as_ptr()) as *mut u8), ((((*((*(psde)).pipe_sblk)).memcolor_blk).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((8 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((16384 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_VIG_3D_LUT_GAMUT_V\0".as_ptr()) as *mut u8), ((((*((*(psde)).pipe_sblk)).gamut_blk).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((9 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((8192 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_VIG_1D_LUT_IGC_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).igc_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((10 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((32768 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DGM_1D_LUT_IGC_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).igc_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((11 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((65536 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_DGM_1D_LUT_GC_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).gc_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((12 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((268435456 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_FP16_IGC_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).fp16_igc_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as u64), (((1 as i32)) as u64), (0 as u64), (((33 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((536870912 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_FP16_GC_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).fp16_gc_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((13 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((1073741824 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_FP16_CSC_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).fp16_csc_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((14 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((2147483648 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_FP16_UNMULT_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).fp16_unmult_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as u64), (((1 as i32)) as u64), (0 as u64), (((34 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((34359738368 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_UCSC_IGC_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).ucsc_igc_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_volatile_enum((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as i32), (((&raw const (ucsc_igc))) as *const drm_prop_enum_list), (((6 as u64)) as i32), (0 as u32), (((43 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((68719476736 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_UCSC_GC_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).ucsc_gc_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_volatile_enum((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as i32), (((&raw const (ucsc_gc))) as *const drm_prop_enum_list), (((5 as u64)) as i32), (0 as u32), (((44 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((137438953472 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_UCSC_CSC_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).ucsc_csc_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (((16 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((274877906944 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_UCSC_UNMULT_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).ucsc_unmult_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as u64), (((1 as i32)) as u64), (0 as u64), (((35 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((549755813888 as u64)))) != 0 {
        snprintf((((&raw mut (feature_name))) as *mut u8), (256u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_SSPP_UCSC_ALPHA_DITHER_V\0".as_ptr()) as *mut u8), ((((*((((&raw const (*((*(psde)).pipe_sblk)).ucsc_alpha_dither_blk)) as *const sde_pp_blk)).wrapping_offset(((0 as i32)) as isize))).version) >> (((16 as i32)) as u32)));
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as u64), (((1 as i32)) as u64), (0 as u64), (((36 as i32)) as u32));
    }
}

// source line 4365
unsafe extern "C" fn _sde_plane_setup_capabilities_blob(mut psde: *mut sde_plane, mut master_plane_id: u32, mut info: *mut sde_kms_info, mut catalog: *mut sde_mdss_cfg) {
    let mut is_master: bool = (!((*(psde)).is_virtual));
    let mut format_list: *const sde_format_extended = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format_extended);
    let mut index: u32 = 0 as u32;
    let mut pipe_id: i32 = 0 as i32;
    if is_master {
        format_list = (*((*(psde)).pipe_sblk)).format_list;
    } else {
        format_list = (*((*(psde)).pipe_sblk)).virt_format_list;
        sde_kms_info_add_keyint(info, ((b"primary_smart_plane_id\0".as_ptr()) as *const u8), ((master_plane_id) as i64));
    }
    if !(format_list).is_null() {
        sde_kms_info_start(info, ((b"pixel_formats\0".as_ptr()) as *const u8));
        '__kf_loop_1: while ((*(format_list)).fourcc_format) != 0 {
            sde_kms_info_append_format(info, (*(format_list)).fourcc_format, (*(format_list)).modifier);
            { let __old = format_list; let __nv = (__old).wrapping_offset(1); format_list = __nv; __nv };
        }
        sde_kms_info_stop(info);
    }
    if ((!((*(psde)).pipe_hw).is_null()) && (((*(catalog)).qseed_hw_rev) != 0)) {
        sde_kms_info_add_keyint(info, ((b"scaler_step_ver\0".as_ptr()) as *const u8), (((*(catalog)).qseed_hw_rev) as i64));
    }
    format_list = (*((*(psde)).pipe_sblk)).cac_format_list;
    if ((((((*((*(psde)).pipe_sblk)).cac_mode) & ((1 as i32)))) != 0) && (!(format_list).is_null())) {
        sde_kms_info_start(info, ((b"cac_pixel_formats\0".as_ptr()) as *const u8));
        '__kf_loop_2: while ((*(format_list)).fourcc_format) != 0 {
            sde_kms_info_append_format(info, (*(format_list)).fourcc_format, (*(format_list)).modifier);
            { let __old = format_list; let __nv = (__old).wrapping_offset(1); format_list = __nv; __nv };
        }
        sde_kms_info_stop(info);
    }
    sde_kms_info_add_keyint(info, ((b"max_linewidth\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).maxlinewidth) as i64));
    sde_kms_info_add_keyint(info, ((b"max_upscale\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).maxupscale) as i64));
    sde_kms_info_add_keyint(info, ((b"max_downscale\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).maxdwnscale) as i64));
    sde_kms_info_add_keyint(info, ((b"max_horizontal_deci\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).maxhdeciexp) as i64));
    sde_kms_info_add_keyint(info, ((b"max_vertical_deci\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).maxvdeciexp) as i64));
    sde_kms_info_add_keyint(info, ((b"max_per_pipe_bw\0".as_ptr()) as *const u8), (((((*((*(psde)).pipe_sblk)).max_per_pipe_bw) as i64)).wrapping_mul((1000 as i64))));
    sde_kms_info_add_keyint(info, ((b"max_per_pipe_bw_high\0".as_ptr()) as *const u8), (((((*((*(psde)).pipe_sblk)).max_per_pipe_bw_high) as i64)).wrapping_mul((1000 as i64))));
    if (((((*(psde)).pipe) >= ((((1 as i32)) as u32)))) && ((((*(psde)).pipe) <= ((((8 as i32)) as u32))))) {
        pipe_id = (((((*(psde)).pipe).wrapping_sub((((1 as i32)) as u32)))) as i32);
    } else {
        if (((((*(psde)).pipe) >= ((((9 as i32)) as u32)))) && ((((*(psde)).pipe) <= ((((14 as i32)) as u32))))) {
            pipe_id = (((((*(psde)).pipe).wrapping_sub((((9 as i32)) as u32)))) as i32);
        } else {
            pipe_id = ((1 as i32)).wrapping_neg();
        }
    }
    sde_kms_info_add_keyint(info, ((b"pipe_idx\0".as_ptr()) as *const u8), ((pipe_id) as i64));
    index = (((if ((master_plane_id) == ((0 as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((*((((((((&raw mut (*(catalog)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((*(psde)).pipe) as isize))) as *mut u32)).wrapping_offset((index) as isize))) != ((((!((0 as i32)))) as u32))))) {
        sde_kms_info_add_keyint(info, ((b"demura_block\0".as_ptr()) as *const u8), (((*((((((((&raw mut (*(catalog)).demura_supported)) as *mut [u32; 2])).wrapping_offset(((*(psde)).pipe) as isize))) as *mut u32)).wrapping_offset((index) as isize))) as i64));
    }
    if ((((*(psde)).features) & ((1048576 as u64)))) != 0 {
        sde_kms_info_add_keyint(info, ((b"sec_ui_allowed\0".as_ptr()) as *const u8), (((1 as i32)) as i64));
    }
    if ((((*(psde)).features) & ((2097152 as u64)))) != 0 {
        sde_kms_info_add_keyint(info, ((b"block_sec_ui\0".as_ptr()) as *const u8), (((1 as i32)) as i64));
    }
    if sde_plane_has_cac_enabled(psde) {
        sde_kms_info_add_keyint(info, ((b"cac_mode\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).cac_mode) as i64));
        if (((*((((&raw const (*((*(psde)).pipe_sblk)).cac_parent_rec)) as *const u32)).wrapping_offset((index) as isize))) != ((((255 as i32)) as u32))) {
            sde_kms_info_add_keyint(info, ((b"cac_parent_rec\0".as_ptr()) as *const u8), (((*((((&raw const (*((*(psde)).pipe_sblk)).cac_parent_rec)) as *const u32)).wrapping_offset((index) as isize))) as i64));
        }
    }
    if ((((*(psde)).features) & ((8388608 as u64)))) != 0 {
        let mut inline_rot_fmt_list: *const sde_format_extended = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format_extended);
        sde_kms_info_add_keyint(info, ((b"true_inline_rot_rev\0".as_ptr()) as *const u8), (((*(catalog)).true_inline_rot_rev) as i64));
        sde_kms_info_add_keyint(info, ((b"true_inline_dwnscale_rt\0".as_ptr()) as *const u8), (((({ let __a: u32 = (*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_num; let __b: u32 = (*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_denom; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32)) as i64));
        sde_kms_info_add_keyint(info, ((b"true_inline_dwnscale_rt_numerator\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_num) as i64));
        sde_kms_info_add_keyint(info, ((b"true_inline_dwnscale_rt_denominator\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_denom) as i64));
        sde_kms_info_add_keyint(info, ((b"true_inline_dwnscale_nrt\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_nrt) as i64));
        sde_kms_info_add_keyint(info, ((b"true_inline_max_height\0".as_ptr()) as *const u8), (((*((*(psde)).pipe_sblk)).in_rot_maxheight) as i64));
        inline_rot_fmt_list = (*((*(psde)).pipe_sblk)).in_rot_format_list;
        if !(inline_rot_fmt_list).is_null() {
            sde_kms_info_start(info, ((b"inline_rot_pixel_formats\0".as_ptr()) as *const u8));
            '__kf_loop_3: while ((*(inline_rot_fmt_list)).fourcc_format) != 0 {
                sde_kms_info_append_format(info, (*(inline_rot_fmt_list)).fourcc_format, (*(inline_rot_fmt_list)).modifier);
                { let __old = inline_rot_fmt_list; let __nv = (__old).wrapping_offset(1); inline_rot_fmt_list = __nv; __nv };
            }
            sde_kms_info_stop(info);
        }
    }
}

// source line 4485
unsafe extern "C" fn _sde_plane_install_properties(mut plane: *mut drm_plane, mut catalog: *mut sde_mdss_cfg, mut master_plane_id: u32) {
    static e_blend_op: [drm_prop_enum_list; 5] = unsafe { { let mut __init: [drm_prop_enum_list; 5] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"not_defined\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"opaque\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"premultiplied\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"coverage\0".as_ptr()) as *const u8);
__init[4].r#type = (5 as i32);
__init[4].name = ((b"skip_blending\0".as_ptr()) as *const u8);
__init } };
    static e_src_config: [drm_prop_enum_list; 1] = unsafe { { let mut __init: [drm_prop_enum_list; 1] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"deinterlace\0".as_ptr()) as *const u8);
__init } };
    static e_fb_translation_mode: [drm_prop_enum_list; 4] = unsafe { { let mut __init: [drm_prop_enum_list; 4] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"non_sec\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"sec\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"non_sec_direct_translation\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"sec_direct_translation\0".as_ptr()) as *const u8);
__init } };
    static e_multirect_mode: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"parallel\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"serial\0".as_ptr()) as *const u8);
__init } };
    static e_cac_type: [drm_prop_enum_list; 5] = unsafe { { let mut __init: [drm_prop_enum_list; 5] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"cac_none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"cac_unpack\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"cac_fetch\0".as_ptr()) as *const u8);
__init[3].r#type = (4 as i32);
__init[3].name = ((b"cac_loopback_unpack\0".as_ptr()) as *const u8);
__init[4].r#type = (8 as i32);
__init[4].name = ((b"cac_loopback_fetch\0".as_ptr()) as *const u8);
__init } };
    static e_color_mask: [drm_prop_enum_list; 4] = unsafe { { let mut __init: [drm_prop_enum_list; 4] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"green\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"blue\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"red\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"alpha\0".as_ptr()) as *const u8);
__init } };
    let mut info: *mut sde_kms_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_info);
    let mut psde: *mut sde_plane = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    let mut is_master: bool = false;
    let mut zpos_max: i32 = (255 as i32);
    let mut zpos_def: i32 = (0 as i32);
    if (((!(!(plane).is_null()))) || ((!(!(psde).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"_sde_plane_install_properties\0".as_ptr()) as *const u8), (4531 as i32)) };
        return;
    } else {
        if (((!(!((*(psde)).pipe_hw).is_null()))) || ((!(!((*(psde)).pipe_sblk).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane, pipe_hw %d pipe_sblk %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_install_properties\0".as_ptr()) as *const u8), (4535 as i32), (((!(!((*(psde)).pipe_hw).is_null()))) as i32), (((!(!((*(psde)).pipe_sblk).is_null()))) as i32)) };
            return;
        } else {
            if (!(!(catalog).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid catalog\n\0".as_ptr()) as *const u8), ((b"_sde_plane_install_properties\0".as_ptr()) as *const u8), (4538 as i32)) };
                return;
            }
        }
    }
    (*(psde)).catalog = catalog;
    is_master = (!((*(psde)).is_virtual));
    info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((16396u64));
    {
    }
} else {
    _res = vzalloc_noprof((16396u64));
}
_res } }) as *mut sde_kms_info);
    if (!(!(info).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate info memory\n\0".as_ptr()) as *const u8), ((b"_sde_plane_install_properties\0".as_ptr()) as *const u8), (4547 as i32)) };
        return;
    }
    if sde_is_custom_client() {
        if ((((*(catalog)).mixer_count) != 0) && (((*(((*((((&raw mut (*(catalog)).mixer)) as *mut sde_lm_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).maxblendstages) != 0)) {
            zpos_max = (((((*(((*((((&raw mut (*(catalog)).mixer)) as *mut sde_lm_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).maxblendstages).wrapping_sub((((1 as i32)) as u32)))) as i32);
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((zpos_max) > ((11 as i32))))) {
                zpos_max = (11 as i32);
            } else {
                if ((zpos_max) > ((10 as i32))) {
                    zpos_max = (10 as i32);
                }
            }
        }
    } else {
        if (((*(plane)).r#type) != ((((1 as i32)) as u32))) {
            zpos_def = ((((drm_plane_index(((plane) as *const drm_plane))).wrapping_add((((1 as i32)) as u32)))) as i32);
        }
    }
    msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"zpos\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), ((zpos_max) as u64), ((zpos_def) as u64), (((17 as i32)) as u32));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((45 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((45 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"alpha\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((65535 as i32)) as u64), (((65535 as i32)) as u64), (((18 as i32)) as u32));
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"bg_alpha\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((65535 as i32)) as u64), (((65535 as i32)) as u64), (((37 as i32)) as u32));
    } else {
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"alpha\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((255 as i32)) as u64), (((255 as i32)) as u64), (((18 as i32)) as u32));
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"bg_alpha\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((255 as i32)) as u64), (((255 as i32)) as u64), (((37 as i32)) as u32));
    }
    msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"input_fence\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((4096 as i32)) as u64), (0 as u64), (((22 as i32)) as u32));
    if is_master {
        _sde_plane_install_master_only_properties(psde);
    } else {
        msm_property_install_enum((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"multirect_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_multirect_mode))) as *const drm_prop_enum_list), (((3 as u64)) as i32), (0 as u32), (((42 as i32)) as u32));
    }
    if ((((*(psde)).features) & ((512 as u64)))) != 0 {
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"excl_rect_v1\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((27 as i32)) as u32));
    }
    sde_plane_rot_install_properties(plane, catalog);
    msm_property_install_enum((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"blend_op\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_blend_op))) as *const drm_prop_enum_list), (((5 as u64)) as i32), (0 as u32), (((39 as i32)) as u32));
    msm_property_install_enum((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"src_config\0".as_ptr()) as *const u8), (0 as i32), (1 as i32), (((&raw const (e_src_config))) as *const drm_prop_enum_list), (((1 as u64)) as i32), (0 as u32), (((40 as i32)) as u32));
    if sde_plane_has_cac_enabled(psde) {
        msm_property_install_enum((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"cac_type\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_cac_type))) as *const drm_prop_enum_list), (((5 as u64)) as i32), (0 as u32), (((45 as i32)) as u32));
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"src_img_size\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((38 as i32)) as u32));
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"src_rect_extn\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((46 as i32)) as u32));
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"dst_rect_extn\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((47 as i32)) as u32));
    }
    msm_property_install_enum((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"color_mask_override\0".as_ptr()) as *const u8), (0 as i32), (1 as i32), (((&raw const (e_color_mask))) as *const drm_prop_enum_list), (((4 as u64)) as i32), (0 as u32), (((48 as i32)) as u32));
    if (((*((*(psde)).pipe_hw)).ops).setup_solidfill).is_some() {
        msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"color_fill\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((4294967295 as u32)) as u64), (0 as u64), (((19 as i32)) as u32));
    }
    msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"prefill_size\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((28 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"prefill_time\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((29 as i32)) as u32));
    msm_property_install_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"capabilities\0".as_ptr()) as *const u8), (4 as i32), (((2 as i32)) as u32));
    sde_kms_info_reset(info);
    _sde_plane_setup_capabilities_blob(psde, master_plane_id, info, catalog);
    _sde_plane_install_colorproc_properties(psde, info);
    msm_property_set_blob((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(psde)).blob_info)) as *mut *mut drm_property_blob), (((((&raw mut (*(info)).data)) as *mut u8)) as *mut core::ffi::c_void), (((if !(info).is_null() { (((*(info)).len).wrapping_add((((1 as i32)) as u32))) } else { (0 as u32) })) as u64), (((2 as i32)) as u32));
    msm_property_install_enum((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"fb_translation_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_fb_translation_mode))) as *const drm_prop_enum_list), (((4 as u64)) as i32), (0 as u32), (((41 as i32)) as u32));
    if (((*((*(psde)).pipe_hw)).ops).set_ubwc_stats_roi).is_some() {
        msm_property_install_volatile_range((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((b"ubwc_stats_roi\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((15 as i32)) as u32));
    }
    vfree(((info) as *const core::ffi::c_void));
}

// source line 4655
#[inline(always)]
unsafe extern "C" fn _sde_plane_set_csc_v1(mut psde: *mut sde_plane, mut usr_ptr: *mut core::ffi::c_void, mut pstate: *mut sde_plane_state) {
    let mut csc_v1: sde_drm_csc_v1 = core::mem::zeroed::<sde_drm_csc_v1>();
    let mut i: i32 = 0 as i32;
    if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_csc_v1\0".as_ptr()) as *const u8), (4662 as i32)) };
        return;
    }
    (*(pstate)).csc_usr_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_csc_cfg);
    if (!(!(usr_ptr).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d csc data removed\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (copy_from_user((((((&raw mut (csc_v1))) as *mut sde_drm_csc_v1)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (144u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to copy csc data\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_csc_v1\0".as_ptr()) as *const u8), (4673 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(pstate)).csc_cfg).csc_mv)) as *mut u32)).wrapping_offset((i) as isize)) = (((((*((((&raw mut (csc_v1).ctm_coeff)) as *mut i64)).wrapping_offset((i) as isize))) >> (((16 as i32)) as u32))) as u32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut ((*(pstate)).csc_cfg).csc_pre_bv)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (csc_v1).pre_bias)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut ((*(pstate)).csc_cfg).csc_post_bv)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (csc_v1).post_bias)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_3; }
            (*((((&raw mut ((*(pstate)).csc_cfg).csc_pre_lv)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (csc_v1).pre_clamp)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut ((*(pstate)).csc_cfg).csc_post_lv)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (csc_v1).post_clamp)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    (*(pstate)).csc_usr_ptr = (((&raw mut (*(pstate)).csc_cfg)) as *mut sde_csc_cfg);
}

// source line 4691
#[inline(always)]
unsafe extern "C" fn _sde_plane_set_scaler_v1(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut usr: *mut core::ffi::c_void) {
    let mut scale_v1: sde_drm_scaler_v1 = core::mem::zeroed::<sde_drm_scaler_v1>();
    let mut pe: *mut sde_hw_pixel_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pixel_ext);
    let mut i: i32 = 0 as i32;
    if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scaler_v1\0".as_ptr()) as *const u8), (4699 as i32)) };
        return;
    }
    (*(pstate)).scaler_check_state = (0 as u32);
    if (!(!(usr).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d scale data removed\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (copy_from_user((((((&raw mut (scale_v1))) as *mut sde_drm_scaler_v1)) as *mut core::ffi::c_void), ((usr) as *const core::ffi::c_void), (256u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to copy scale data\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scaler_v1\0".as_ptr()) as *const u8), (4710 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    msm_property_set_dirty((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (30 as i32));
    pe = (((&raw mut (*(pstate)).pixel_ext)) as *mut sde_hw_pixel_ext);
    memset(((pe) as *mut core::ffi::c_void), (0 as i32), (324u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(pe)).init_phase_x)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (scale_v1).init_phase_x)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).phase_step_x)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (scale_v1).phase_step_x)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).init_phase_y)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (scale_v1).init_phase_y)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).phase_step_y)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (scale_v1).phase_step_y)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).horz_filter)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (scale_v1).horz_filter)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).vert_filter)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (scale_v1).vert_filter)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(pe)).left_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v1).pe).left_ftch)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).right_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v1).pe).right_ftch)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).left_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v1).pe).left_rpt)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).right_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v1).pe).right_rpt)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).roi_w)) as *mut u32)).wrapping_offset((i) as isize)) = (((*((((&raw mut ((scale_v1).pe).num_ext_pxls_lr)) as *mut i32)).wrapping_offset((i) as isize))) as u32);
            (*((((&raw mut (*(pe)).top_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v1).pe).top_ftch)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).btm_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v1).pe).btm_ftch)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).top_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v1).pe).top_rpt)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).btm_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v1).pe).btm_rpt)) as *mut i32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(pe)).roi_h)) as *mut u32)).wrapping_offset((i) as isize)) = (((*((((&raw mut ((scale_v1).pe).num_ext_pxls_tb)) as *mut i32)).wrapping_offset((i) as isize))) as u32);
        }
    }
    (*(pstate)).scaler_check_state = (((2 as i32)) as u32);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_set_scaler_v1\0".as_ptr()) as *const u8), (4746 as i32), (4 as i32), (if !((((&raw mut (*(psde)).base)) as *mut drm_plane)).is_null() { ((*((((&raw mut (*(psde)).base)) as *mut drm_plane))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d user property data copied\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
}

// source line 4750
unsafe extern "C" fn _sde_plane_clear_predownscale_settings(mut pstate: *mut sde_plane_state) {
    ((*(pstate)).pre_down).pre_downscale_x_0 = (0 as u32);
    ((*(pstate)).pre_down).pre_downscale_x_1 = (0 as u32);
    ((*(pstate)).pre_down).pre_downscale_y_0 = (0 as u32);
    ((*(pstate)).pre_down).pre_downscale_y_1 = (0 as u32);
}

// source line 4759
unsafe extern "C" fn sde_set_cac_cfg(mut psde: *mut sde_plane, mut cfg: *mut sde_hw_cac_cfg, mut scale_v2: *mut sde_drm_scaler_v2) {
    let mut i: i32 = 0 as i32;
    (*(cfg)).cac_mode = ((*(scale_v2)).cac_cfg).cac_mode;
    (*(cfg)).fov_mode = ((*(scale_v2)).cac_cfg).fov_mode;
    if (((!(((*(cfg)).cac_mode) != 0))) && ((!(((*(cfg)).fov_mode) != 0)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cfg)).cac_le_phase_init2_x)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_le_phase_init2_x)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_le_phase_init2_y)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_le_phase_init2_y)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_re_phase_init2_y)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_re_phase_init2_y)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_re_phase_init_y)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_re_phase_init_y)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_le_thr_x)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_le_thr_x)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_le_thr_y)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_le_thr_y)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_re_thr_y)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_re_thr_y)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_re_preload_y)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_re_preload_y)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_phase_inc_first_x)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_phase_inc_first_x)) as *mut u16)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_phase_inc_first_y)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_phase_inc_first_y)) as *mut u16)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_le_inc_skip_x)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_le_inc_skip_x)) as *mut u16)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_le_inc_skip_y)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_le_inc_skip_y)) as *mut u16)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_re_inc_skip_x)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_re_inc_skip_x)) as *mut u16)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(cfg)).cac_re_inc_skip_y)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(scale_v2)).cac_cfg).cac_re_inc_skip_y)) as *mut u16)).wrapping_offset((i) as isize));
        }
    }
    (*(cfg)).cac_dst_uv_w = ((*(scale_v2)).cac_cfg).cac_dst_uv_w;
    (*(cfg)).cac_dst_uv_h = ((*(scale_v2)).cac_cfg).cac_dst_uv_h;
    (*(cfg)).cac_le_dst_h_offset = ((*(scale_v2)).cac_cfg).cac_le_dst_h_offset;
    (*(cfg)).cac_le_dst_v_offset = ((*(scale_v2)).cac_cfg).cac_le_dst_v_offset;
    (*(cfg)).cac_re_dst_v_offset = ((*(scale_v2)).cac_cfg).cac_re_dst_v_offset;
    (*(cfg)).uv_filter_cfg = (*(scale_v2)).uv_filter_cfg;
    (*(cfg)).cac_asym_phase_step_h = ((*(scale_v2)).cac_cfg).cac_asym_phase_step_h;
    (*(cfg)).cac_asym_phase_step_v = ((*(scale_v2)).cac_cfg).cac_asym_phase_step_v;
    (*(cfg)).cac_re_phase_step_v = ((*(scale_v2)).cac_cfg).cac_re_phase_step_v;
    (*(cfg)).cac_re_asym_phase_step_v = ((*(scale_v2)).cac_cfg).cac_re_asym_phase_step_v;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_set_cac_cfg\0".as_ptr()) as *const u8), (4813 as i32), (4 as i32), (if !((((&raw mut (*(psde)).base)) as *mut drm_plane)).is_null() { ((*((((&raw mut (*(psde)).base)) as *mut drm_plane))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cfg)).cac_mode, (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d copied cac scalar properties\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
}

// source line 4817
#[inline(always)]
unsafe extern "C" fn _sde_plane_set_scaler_v2(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut usr: *mut core::ffi::c_void) {
    let mut scale_v2: sde_drm_scaler_v2 = core::mem::zeroed::<sde_drm_scaler_v2>();
    let mut pe: *mut sde_hw_pixel_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pixel_ext);
    let mut i: i32 = 0 as i32;
    let mut cfg: *mut sde_hw_scaler3_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_scaler3_cfg);
    let mut pd_cfg: *mut sde_hw_inline_pre_downscale_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_inline_pre_downscale_cfg);
    '__lbl_end: {
        if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scaler_v2\0".as_ptr()) as *const u8), (4827 as i32)) };
            return;
        }
        cfg = (((&raw mut (*(pstate)).scaler3_cfg)) as *mut sde_hw_scaler3_cfg);
        pd_cfg = (((&raw mut (*(pstate)).pre_down)) as *mut sde_hw_inline_pre_downscale_cfg);
        (*(pstate)).scaler_check_state = (0 as u32);
        if (!(!(usr).is_null())) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d scale data removed\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            (*(cfg)).enable = (0 as u32);
            _sde_plane_clear_predownscale_settings(pstate);
            break '__lbl_end;
        }
        if (copy_from_user((((((&raw mut (scale_v2))) as *mut sde_drm_scaler_v2)) as *mut core::ffi::c_void), ((usr) as *const core::ffi::c_void), (668u64))) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to copy scale data\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_scaler_v2\0".as_ptr()) as *const u8), (4842 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return;
        }
        if (!(((scale_v2).enable) != 0)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d scale data removed\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            (*(cfg)).enable = (0 as u32);
            _sde_plane_clear_predownscale_settings(pstate);
            break '__lbl_end;
        }
        sde_set_scaler_v2(cfg, (((((&raw mut (scale_v2))) as *mut sde_drm_scaler_v2)) as *const sde_drm_scaler_v2));
        if _sde_plane_has_pre_downscale(psde) {
            (*(pd_cfg)).pre_downscale_x_0 = (scale_v2).pre_downscale_x_0;
            (*(pd_cfg)).pre_downscale_x_1 = (scale_v2).pre_downscale_x_1;
            (*(pd_cfg)).pre_downscale_y_0 = (scale_v2).pre_downscale_y_0;
            (*(pd_cfg)).pre_downscale_y_1 = (scale_v2).pre_downscale_y_1;
        }
        pe = (((&raw mut (*(pstate)).pixel_ext)) as *mut sde_hw_pixel_ext);
        memset(((pe) as *mut core::ffi::c_void), (0 as i32), (324u64));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(pe)).left_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v2).pe).left_ftch)) as *mut i32)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(pe)).right_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v2).pe).right_ftch)) as *mut i32)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(pe)).left_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v2).pe).left_rpt)) as *mut i32)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(pe)).right_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v2).pe).right_rpt)) as *mut i32)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(pe)).roi_w)) as *mut u32)).wrapping_offset((i) as isize)) = (((*((((&raw mut ((scale_v2).pe).num_ext_pxls_lr)) as *mut i32)).wrapping_offset((i) as isize))) as u32);
                (*((((&raw mut (*(pe)).top_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v2).pe).top_ftch)) as *mut i32)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(pe)).btm_ftch)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v2).pe).btm_ftch)) as *mut i32)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(pe)).top_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v2).pe).top_rpt)) as *mut i32)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(pe)).btm_rpt)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((scale_v2).pe).btm_rpt)) as *mut i32)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(pe)).roi_h)) as *mut u32)).wrapping_offset((i) as isize)) = (((*((((&raw mut ((scale_v2).pe).num_ext_pxls_tb)) as *mut i32)).wrapping_offset((i) as isize))) as u32);
            }
        }
        (*(pstate)).scaler_check_state = (((5 as i32)) as u32);
        memset((((((&raw mut (*(cfg)).cac_cfg)) as *mut sde_hw_cac_cfg)) as *mut core::ffi::c_void), (0 as i32), (224u64));
        sde_set_cac_cfg(psde, (((&raw mut (*(cfg)).cac_cfg)) as *mut sde_hw_cac_cfg), (((&raw mut (scale_v2))) as *mut sde_drm_scaler_v2));
    } // label: end
    msm_property_set_dirty((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (31 as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_set_scaler_v2\0".as_ptr()) as *const u8), (4893 as i32), (4 as i32), (if !((((&raw mut (*(psde)).base)) as *mut drm_plane)).is_null() { ((*((((&raw mut (*(psde)).base)) as *mut drm_plane))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cfg)).enable, ((*(cfg)).de).enable, (*((((&raw mut (*(cfg)).src_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(cfg)).src_height)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*(cfg)).dst_width, (*(cfg)).dst_height, (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d user property data copied\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
}

// source line 4897
unsafe extern "C" fn _sde_plane_set_excl_rect_v1(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut usr_ptr: *mut core::ffi::c_void) {
    let mut excl_rect_v1: drm_clip_rect = core::mem::zeroed::<drm_clip_rect>();
    if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_excl_rect_v1\0".as_ptr()) as *const u8), (4903 as i32)) };
        return;
    }
    if (!(!(usr_ptr).is_null())) {
        memset((((((&raw mut (*(pstate)).excl_rect)) as *mut sde_rect)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d excl_rect data cleared\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (copy_from_user((((((&raw mut (excl_rect_v1))) as *mut drm_clip_rect)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (8u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to copy excl_rect data\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_excl_rect_v1\0".as_ptr()) as *const u8), (4914 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    ((*(pstate)).excl_rect).x = (excl_rect_v1).x1;
    ((*(pstate)).excl_rect).y = (excl_rect_v1).y1;
    ((*(pstate)).excl_rect).w = (((((((excl_rect_v1).x2) as i32)).wrapping_sub((((excl_rect_v1).x1) as i32)))) as u16);
    ((*(pstate)).excl_rect).h = (((((((excl_rect_v1).y2) as i32)).wrapping_sub((((excl_rect_v1).y1) as i32)))) as u16);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d excl_rect: {%d,%d,%d,%d}\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((((*(pstate)).excl_rect).x) as i32), ((((*(pstate)).excl_rect).y) as i32), ((((*(pstate)).excl_rect).w) as i32), ((((*(pstate)).excl_rect).h) as i32));
        } else {
            (0 as i32);
        }
    }
}

// source line 4929
unsafe extern "C" fn _sde_plane_set_img_size(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut usr_ptr: *mut core::ffi::c_void) {
    let mut src_img_rec: drm_clip_rect = core::mem::zeroed::<drm_clip_rect>();
    if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_img_size\0".as_ptr()) as *const u8), (4935 as i32)) };
        return;
    }
    if (!(!(usr_ptr).is_null())) {
        memset((((((&raw mut (*(pstate)).src_img_rec)) as *mut sde_rect)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        return;
    }
    if (copy_from_user((((((&raw mut (src_img_rec))) as *mut drm_clip_rect)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (8u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to copy cac src img data\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_img_size\0".as_ptr()) as *const u8), (4945 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    ((*(pstate)).src_img_rec).x = (src_img_rec).x1;
    ((*(pstate)).src_img_rec).y = (src_img_rec).y1;
    ((*(pstate)).src_img_rec).w = (((((((src_img_rec).x2) as i32)).wrapping_sub((((src_img_rec).x1) as i32)))) as u16);
    ((*(pstate)).src_img_rec).h = (((((((src_img_rec).y2) as i32)).wrapping_sub((((src_img_rec).y1) as i32)))) as u16);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d img size: {%u,%u,%u,%u}\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((((*(pstate)).src_img_rec).x) as i32), ((((*(pstate)).src_img_rec).y) as i32), ((((*(pstate)).src_img_rec).w) as i32), ((((*(pstate)).src_img_rec).h) as i32));
        } else {
            (0 as i32);
        }
    }
}

// source line 4959
unsafe extern "C" fn _sde_plane_set_src_rect_extn(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut usr_ptr: *mut core::ffi::c_void) {
    let mut src_rect_extn: drm_clip_rect = core::mem::zeroed::<drm_clip_rect>();
    if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_src_rect_extn\0".as_ptr()) as *const u8), (4965 as i32)) };
        return;
    }
    if (!(!(usr_ptr).is_null())) {
        memset((((((&raw mut (*(pstate)).src_rect_extn)) as *mut sde_rect)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        return;
    }
    if (copy_from_user((((((&raw mut (src_rect_extn))) as *mut drm_clip_rect)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (8u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to copy src rect extn data\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_src_rect_extn\0".as_ptr()) as *const u8), (4975 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    ((*(pstate)).src_rect_extn).x = (src_rect_extn).x1;
    ((*(pstate)).src_rect_extn).y = (src_rect_extn).y1;
    ((*(pstate)).src_rect_extn).w = (((((((src_rect_extn).x2) as i32)).wrapping_sub((((src_rect_extn).x1) as i32)))) as u16);
    ((*(pstate)).src_rect_extn).h = (((((((src_rect_extn).y2) as i32)).wrapping_sub((((src_rect_extn).y1) as i32)))) as u16);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d src rect extn dimensions: {%d,%d,%d,%d}\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((((*(pstate)).src_rect_extn).x) as i32), ((((*(pstate)).src_rect_extn).y) as i32), ((((*(pstate)).src_rect_extn).w) as i32), ((((*(pstate)).src_rect_extn).h) as i32));
        } else {
            (0 as i32);
        }
    }
}

// source line 4989
unsafe extern "C" fn _sde_plane_set_dst_rect_extn(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut usr_ptr: *mut core::ffi::c_void) {
    let mut dst_rect_extn: drm_clip_rect = core::mem::zeroed::<drm_clip_rect>();
    if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_dst_rect_extn\0".as_ptr()) as *const u8), (4995 as i32)) };
        return;
    }
    if (!(!(usr_ptr).is_null())) {
        memset((((((&raw mut (*(pstate)).dst_rect_extn)) as *mut sde_rect)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        return;
    }
    if (copy_from_user((((((&raw mut (dst_rect_extn))) as *mut drm_clip_rect)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (8u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to copy dst rect extn data\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_dst_rect_extn\0".as_ptr()) as *const u8), (5005 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    ((*(pstate)).dst_rect_extn).x = (dst_rect_extn).x1;
    ((*(pstate)).dst_rect_extn).y = (dst_rect_extn).y1;
    ((*(pstate)).dst_rect_extn).w = (((((((dst_rect_extn).x2) as i32)).wrapping_sub((((dst_rect_extn).x1) as i32)))) as u16);
    ((*(pstate)).dst_rect_extn).h = (((((((dst_rect_extn).y2) as i32)).wrapping_sub((((dst_rect_extn).y1) as i32)))) as u16);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d dst rect extn dimensions: {%d,%d,%d,%d}\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((((*(pstate)).dst_rect_extn).x) as i32), ((((*(pstate)).dst_rect_extn).y) as i32), ((((*(pstate)).dst_rect_extn).w) as i32), ((((*(pstate)).dst_rect_extn).h) as i32));
        } else {
            (0 as i32);
        }
    }
}

// source line 5019
unsafe extern "C" fn _sde_plane_set_ubwc_stats_roi(mut psde: *mut sde_plane, mut pstate: *mut sde_plane_state, mut usr_ptr: *mut core::ffi::c_void) {
    let mut roi: sde_drm_ubwc_stats_roi = core::mem::zeroed::<sde_drm_ubwc_stats_roi>();
    '__lbl_end: {
        roi = { let mut __init: sde_drm_ubwc_stats_roi = core::mem::zeroed();
__init.y_coord0 = (0 as u16);
__init };
        if (((!(!(psde).is_null()))) || ((!(!(pstate).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_plane_set_ubwc_stats_roi\0".as_ptr()) as *const u8), (5025 as i32)) };
            return;
        }
        if (!(!(usr_ptr).is_null())) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d ubwc roi disabled\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_end;
        }
        if (copy_from_user((((((&raw mut (roi))) as *mut sde_drm_ubwc_stats_roi)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (4u64))) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to copy ubwc stats roi\0".as_ptr()) as *const u8), ((b"_sde_plane_set_ubwc_stats_roi\0".as_ptr()) as *const u8), (5035 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return;
        }
        if (((((((roi).y_coord0) as i32)) > ((((((*(psde)).pipe_cfg).src_rect).h) as i32)))) || ((((((roi).y_coord1) as i32)) > ((((((*(psde)).pipe_cfg).src_rect).h) as i32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid ubwc roi y0 0x%x, y1 0x%x, src height 0x%x\0".as_ptr()) as *const u8), ((b"_sde_plane_set_ubwc_stats_roi\0".as_ptr()) as *const u8), (5041 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((roi).y_coord0) as i32), (((roi).y_coord1) as i32), (((((*(psde)).pipe_cfg).src_rect).h) as i32)) };
            memset((((((&raw mut (roi))) as *mut sde_drm_ubwc_stats_roi)) as *mut core::ffi::c_void), (0 as i32), (4u64));
        }
    } // label: end
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_set_ubwc_stats_roi\0".as_ptr()) as *const u8), (5046 as i32), ((-1i128) as i32), psde, (((roi).y_coord0) as i32), (((roi).y_coord1) as i32), (3235823343 as u32));
    memcpy((((((&raw mut (*(pstate)).ubwc_stats_roi)) as *mut sde_drm_ubwc_stats_roi)) as *mut core::ffi::c_void), (((((&raw mut (roi))) as *mut sde_drm_ubwc_stats_roi)) as *const core::ffi::c_void), (4u64));
}

// source line 5050
unsafe extern "C" fn sde_plane_atomic_set_property(mut plane: *mut drm_plane, mut state: *mut drm_plane_state, mut property: *mut drm_property, mut val: u64) -> i32 {
    let mut psde: *mut sde_plane = (if !(plane).is_null() { { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane) });
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut idx: i32 = 0 as i32;
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_atomic_set_property\0".as_ptr()) as *const u8), (5061 as i32)) };
    } else {
        if (!(!(state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d invalid state\n\0".as_ptr()) as *const u8), ((b"sde_plane_atomic_set_property\0".as_ptr()) as *const u8), (5063 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        } else {
            pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
            ret = msm_property_atomic_set((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), property, val);
            if (!((ret) != 0)) {
                idx = msm_property_index((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), property);
                match ((idx) as i128) {
                    22 => '__kf_sw_1: {
                        _sde_plane_set_input_fence(psde, pstate, val);
                        break '__kf_sw_1;
                    },
                    0 | 1 => '__kf_sw_1: {
                        _sde_plane_set_csc_v1(psde, ((val) as *mut core::ffi::c_void), pstate);
                        break '__kf_sw_1;
                    },
                    30 => '__kf_sw_1: {
                        _sde_plane_set_scaler_v1(psde, pstate, ((val) as *mut core::ffi::c_void));
                        break '__kf_sw_1;
                    },
                    31 => '__kf_sw_1: {
                        _sde_plane_set_scaler_v2(psde, pstate, ((val) as *mut core::ffi::c_void));
                        break '__kf_sw_1;
                    },
                    27 => '__kf_sw_1: {
                        _sde_plane_set_excl_rect_v1(psde, pstate, ((val) as *mut core::ffi::c_void));
                        break '__kf_sw_1;
                    },
                    15 => '__kf_sw_1: {
                        _sde_plane_set_ubwc_stats_roi(psde, pstate, ((val) as *mut core::ffi::c_void));
                        break '__kf_sw_1;
                    },
                    38 => '__kf_sw_1: {
                        _sde_plane_set_img_size(psde, pstate, ((val) as *mut core::ffi::c_void));
                        break '__kf_sw_1;
                    },
                    46 => '__kf_sw_1: {
                        _sde_plane_set_src_rect_extn(psde, pstate, ((val) as *mut core::ffi::c_void));
                        break '__kf_sw_1;
                    },
                    47 => '__kf_sw_1: {
                        _sde_plane_set_dst_rect_extn(psde, pstate, ((val) as *mut core::ffi::c_void));
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        break '__kf_sw_1;
                    },
                }
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d %s[%d] <= 0x%llx ret=%d\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((&raw mut (*(property)).name)) as *mut u8), ((*(property)).base).id, val, ret);
        } else {
            (0 as i32);
        }
    }
    return ret;
}

// source line 5120
unsafe extern "C" fn sde_plane_atomic_get_property(mut plane: *mut drm_plane, mut state: *const drm_plane_state, mut property: *mut drm_property, mut val: *mut u64) -> i32 {
    let mut psde: *mut sde_plane = (if !(plane).is_null() { { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane) });
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_atomic_get_property\0".as_ptr()) as *const u8), (5129 as i32)) };
    } else {
        if (!(!(state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid state\n\0".as_ptr()) as *const u8), ((b"sde_plane_atomic_get_property\0".as_ptr()) as *const u8), (5131 as i32)) };
        } else {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
            ret = msm_property_atomic_get((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), property, val);
        }
    }
    return ret;
}

// source line 5142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_helper_reset_custom_properties(mut plane: *mut drm_plane, mut plane_state: *mut drm_plane_state) -> i32 {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut drm_prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_idx: u32 = 0 as u32;
    if (((!(!(plane).is_null()))) || ((!(!(plane_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_plane_helper_reset_custom_properties\0".as_ptr()) as *const u8), (5151 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
(((((((plane_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    (*(pstate)).static_cache_state = (0 as u32);
    {
        prop_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = prop_idx; let __nv = (__old).wrapping_add(1); prop_idx = __nv; __old }; }
            if !(((prop_idx) < ((((49 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut val: u64 = ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset((prop_idx) as isize))).value;
            let mut def: u64 = 0 as u64;
            let mut ret: i32 = 0 as i32;
            drm_prop = msm_property_index_to_drm_property((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), prop_idx);
            if (!(!(drm_prop).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d invalid property index %d\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), prop_idx);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            def = msm_property_get_default((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), prop_idx);
            if ((val) == (def)) {
                continue '__kf_loop_1;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d set prop %s idx %d from %llu to %llu\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((&raw mut (*(drm_prop)).name)) as *mut u8), prop_idx, val, def);
                } else {
                    (0 as i32);
                }
            }
            ret = sde_plane_atomic_set_property(plane, plane_state, drm_prop, def);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d set property failed, idx %d ret %d\n\0".as_ptr()) as *const u8), ((b"sde_plane_helper_reset_custom_properties\0".as_ptr()) as *const u8), (5186 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), prop_idx, ret) };
                continue '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 5194
unsafe extern "C" fn sde_plane_destroy(mut plane: *mut drm_plane) {
    let mut psde: *mut sde_plane = (if !(plane).is_null() { { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane) });
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    if !(psde).is_null() {
        _sde_plane_set_qos_ctrl(plane, ((0 as i32)) != 0, (((4 as i32)) as u32));
        if !((*(psde)).blob_info).is_null() {
            drm_property_blob_put((*(psde)).blob_info);
        }
        msm_property_destroy((((&raw mut (*(psde)).property_info)) as *mut msm_property_info));
        mutex_destroy((((&raw mut (*(psde)).lock)) as *mut mutex));
        drm_plane_cleanup(plane);
        if !((*(psde)).pipe_hw).is_null() {
            sde_hw_sspp_destroy((*(psde)).pipe_hw);
        }
        kfree(((psde) as *const core::ffi::c_void));
    }
}

// source line 5218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_destroy_fb(mut state: *mut drm_plane_state) {
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    if (!(!(state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg state %d\n\0".as_ptr()) as *const u8), ((b"sde_plane_destroy_fb\0".as_ptr()) as *const u8), (5223 as i32), (((!(!(state).is_null()))) as i32)) };
        return;
    }
    pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    if (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) == ((((1 as i32)) as u64))) {
        if !((*(state)).fb).is_null() {
            drm_framebuffer_put((*(state)).fb);
            (*(state)).fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
        }
    }
}

// source line 5240
unsafe extern "C" fn sde_plane_destroy_state(mut plane: *mut drm_plane, mut state: *mut drm_plane_state) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    if (((!(!(plane).is_null()))) || ((!(!(state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), plane %d state %d\n\0".as_ptr()) as *const u8), ((b"sde_plane_destroy_state\0".as_ptr()) as *const u8), (5248 as i32), (((!(!(plane).is_null()))) as i32), (((!(!(state).is_null()))) as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    if !((*(state)).fb).is_null() {
        drm_framebuffer_put((*(state)).fb);
    }
    if !((*(pstate)).input_fence).is_null() {
        sde_sync_put((*(pstate)).input_fence);
    }
    (*(pstate)).input_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    msm_property_destroy_state((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((pstate) as *mut core::ffi::c_void), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state));
}

// source line 5272
unsafe extern "C" fn sde_plane_duplicate_state(mut plane: *mut drm_plane) -> *mut drm_plane_state {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut old_state: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut drm_prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut input_fence_default: u64 = 0 as u64;
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_duplicate_state\0".as_ptr()) as *const u8), (5281 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    } else {
        if (!(!((*(plane)).state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane state\n\0".as_ptr()) as *const u8), ((b"sde_plane_duplicate_state\0".as_ptr()) as *const u8), (5284 as i32)) };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
        }
    }
    old_state = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if (*(old_state)).cont_splash_populated {
        (*((*(plane)).state)).crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
        (*(old_state)).cont_splash_populated = ((0 as i32)) != 0;
    }
    pstate = ((msm_property_alloc_state((((&raw mut (*(psde)).property_info)) as *mut msm_property_info))) as *mut sde_plane_state);
    if (!(!(pstate).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to allocate state\n\0".as_ptr()) as *const u8), ((b"sde_plane_duplicate_state\0".as_ptr()) as *const u8), (5298 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    msm_property_duplicate_state((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((old_state) as *mut core::ffi::c_void), ((pstate) as *mut core::ffi::c_void), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (*(pstate)).property_values)) as *mut msm_property_value));
    (*(pstate)).input_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    input_fence_default = msm_property_get_default((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((22 as i32)) as u32));
    drm_prop = msm_property_index_to_drm_property((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((22 as i32)) as u32));
    if (msm_property_atomic_set((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), drm_prop, input_fence_default)) != 0 {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d error clearing duplicated input fence\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    (*(pstate)).dirty = (0 as u32);
    (*(pstate)).pending = ((0 as i32)) != 0;
    __drm_atomic_helper_plane_duplicate_state(plane, (((&raw mut (*(pstate)).base)) as *mut drm_plane_state));
    if ((*(pstate)).layout_offset) != 0 {
        if (((*(pstate)).layout_offset) > ((0 as i32))) {
            { let __lp = ((&raw mut ((*(pstate)).base).crtc_x)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(pstate)).layout_offset); *__lp = __nv; __nv };
        }
        (*(pstate)).layout = (0 as u32);
        (*(pstate)).layout_offset = (0 as i32);
    }
    return (((&raw mut (*(pstate)).base)) as *mut drm_plane_state);
}

// source line 5336
unsafe extern "C" fn sde_plane_create_state(mut plane: *mut drm_plane) -> *mut drm_plane_state {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_create_state\0".as_ptr()) as *const u8), (5342 as i32)) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_plane_state);
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d \n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    pstate = ((msm_property_alloc_state((((&raw mut (*(psde)).property_info)) as *mut msm_property_info))) as *mut sde_plane_state);
    if (!(!(pstate).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane%d failed to allocate state\n\0".as_ptr()) as *const u8), ((b"sde_plane_create_state\0".as_ptr()) as *const u8), (5351 as i32), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_plane_state);
    }
    msm_property_reset_state((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), ((pstate) as *mut core::ffi::c_void), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), (((&raw mut (*(pstate)).property_values)) as *mut msm_property_value));
    ((*(pstate)).base).plane = plane;
    return (((&raw mut (*(pstate)).base)) as *mut drm_plane_state);
}

// source line 5365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_get_frame_data(mut plane: *mut drm_plane, mut data: *mut sde_drm_plane_frame_data) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut ubwc_stats: *mut sde_drm_ubwc_stats_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_ubwc_stats_data);
    if (!(!(plane).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_get_frame_data\0".as_ptr()) as *const u8), (5373 as i32)) };
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    ubwc_stats = (((&raw mut (*(data)).ubwc_stats)) as *mut sde_drm_ubwc_stats_data);
    (*(data)).plane_id = (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) });
    if (((*((*(psde)).pipe_hw)).ops).get_ubwc_stats_data).is_some() {
        memcpy((((((&raw mut (*(ubwc_stats)).roi)) as *mut sde_drm_ubwc_stats_roi)) as *mut core::ffi::c_void), (((((&raw mut (*(pstate)).ubwc_stats_roi)) as *mut sde_drm_ubwc_stats_roi)) as *const core::ffi::c_void), (4u64));
        ((((*((*(psde)).pipe_hw)).ops).get_ubwc_stats_data).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index, ubwc_stats);
    }
    if (((*((*(psde)).pipe_hw)).ops).get_ubwc_error).is_some() {
        (*(ubwc_stats)).error = ((((*((*(psde)).pipe_hw)).ops).get_ubwc_error).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index);
    }
    if (((((*((*(psde)).pipe_hw)).ops).clear_ubwc_error).is_some()) && (((*(ubwc_stats)).error) != 0)) {
        ((((*((*(psde)).pipe_hw)).ops).clear_ubwc_error).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index);
    }
    if (((*((*(psde)).pipe_hw)).ops).get_meta_error).is_some() {
        (*(ubwc_stats)).meta_error = ((((*((*(psde)).pipe_hw)).ops).get_meta_error).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index);
    }
    if (((((*((*(psde)).pipe_hw)).ops).clear_meta_error).is_some()) && (((*(ubwc_stats)).meta_error) != 0)) {
        ((((*((*(psde)).pipe_hw)).ops).clear_meta_error).unwrap_unchecked())((*(psde)).pipe_hw, (*(pstate)).multirect_index);
    }
    if ((((*(ubwc_stats)).error) != 0) || (((*(ubwc_stats)).meta_error) != 0)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_plane_get_frame_data\0".as_ptr()) as *const u8), (5406 as i32), ((-1i128) as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(ubwc_stats)).error, (*(ubwc_stats)).meta_error, (60333 as i32), (3235823343 as u32));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d ubwc_error:0x%x meta_error:0x%x\n\0".as_ptr()) as *const u8), (if !(psde).is_null() { (((*(psde)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(ubwc_stats)).error, (*(ubwc_stats)).meta_error);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 5413
unsafe extern "C" fn _sde_plane_danger_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut kms: *mut sde_kms = (((*(file)).private_data) as *mut sde_kms);
    let mut cfg: *mut sde_mdss_cfg = (*(kms)).catalog;
    let mut len: i32 = (0 as i32);
    let mut buf: [u8; 40] = { let mut __init: [u8; 40] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (!(!(cfg).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = snprintf((((&raw mut (buf))) as *mut u8), (40u64), ((b"%d\n\0".as_ptr()) as *const u8), (((!((*(kms)).has_danger_ctrl))) as i32));
    if ((((len) < ((0 as i32)))) || (((((len) as u64)) >= ((40u64))))) {
        return (0 as i64);
    }
    if ((((count) < ((40u64)))) || ((copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 5439
unsafe extern "C" fn _sde_plane_set_danger_state(mut kms: *mut sde_kms, mut enable: bool) {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(kms)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(kms)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((!((*(plane)).fb).is_null()) && (!((*(plane)).state).is_null())) {
                sde_plane_danger_signal_ctrl(plane, enable);
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane:%d img:%dx%d \0".as_ptr()) as *const u8), ((*(plane)).base).id, (*((*(plane)).fb)).width, (*((*(plane)).fb)).height);
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"src[%d,%d,%d,%d] dst[%d,%d,%d,%d]\n\0".as_ptr()) as *const u8), (((*((*(plane)).state)).src_x) >> (((16 as i32)) as u32)), (((*((*(plane)).state)).src_y) >> (((16 as i32)) as u32)), (((*((*(plane)).state)).src_w) >> (((16 as i32)) as u32)), (((*((*(plane)).state)).src_h) >> (((16 as i32)) as u32)), (*((*(plane)).state)).crtc_x, (*((*(plane)).state)).crtc_y, (*((*(plane)).state)).crtc_w, (*((*(plane)).state)).crtc_h);
                    } else {
                        (0 as i32);
                    }
                }
            } else {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Inactive plane:%d\n\0".as_ptr()) as *const u8), ((*(plane)).base).id);
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
}

// source line 5462
unsafe extern "C" fn _sde_plane_danger_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut kms: *mut sde_kms = (((*(file)).private_data) as *mut sde_kms);
    let mut cfg: *mut sde_mdss_cfg = (*(kms)).catalog;
    let mut disable_panic: i32 = 0 as i32;
    let mut buf: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    if (!(!(cfg).is_null())) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if ((count) >= ((10u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    if (kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (disable_panic))) as *mut i32))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (disable_panic) != 0 {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Disabling danger:\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        _sde_plane_set_danger_state(kms, ((0 as i32)) != 0);
        (*(kms)).has_danger_ctrl = ((0 as i32)) != 0;
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Enabling danger:\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        (*(kms)).has_danger_ctrl = ((1 as i32)) != 0;
        _sde_plane_set_danger_state(kms, ((1 as i32)) != 0);
    }
    return ((count) as i64);
}

// source line 5505
unsafe extern "C" fn _sde_plane_init_debugfs(mut plane: *mut drm_plane) -> i32 {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sblk: *const sde_sspp_sub_blks = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_sspp_sub_blks);
    let mut cfg: *const sde_sspp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_sspp_cfg);
    if (((!(!(plane).is_null()))) || ((!(!((*(plane)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_plane_init_debugfs\0".as_ptr()) as *const u8), (5514 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid KMS reference\n\0".as_ptr()) as *const u8), ((b"_sde_plane_init_debugfs\0".as_ptr()) as *const u8), (5520 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    if ((!(psde).is_null()) && (!((*(psde)).pipe_hw).is_null())) {
        cfg = (((*((*(psde)).pipe_hw)).cap) as *const sde_sspp_cfg);
    }
    if !(cfg).is_null() {
        sblk = (((*(cfg)).sblk) as *const sde_sspp_sub_blks);
    }
    if (!(!(sblk).is_null())) {
        return (0 as i32);
    }
    (*(psde)).debugfs_root = debugfs_create_dir((((((&raw mut (*(psde)).pipe_name)) as *mut u8)) as *const u8), (*((*((*(plane)).dev)).primary)).debugfs_root);
    if (!(!((*(psde)).debugfs_root).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    debugfs_create_x64(((b"features\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(psde)).debugfs_root, (((&raw mut (*(psde)).features)) as *mut u64));
    if ((((((((*(cfg)).features) & ((8 as u64)))) != 0) || (((((*(cfg)).features) & ((4194304 as u64)))) != 0))) || (((((*(cfg)).features) & ((4 as u64)))) != 0)) {
        debugfs_create_bool(((b"default_scaling\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(psde)).debugfs_root, (((&raw mut (*(psde)).debugfs_default_scale)) as *mut bool));
    }
    if ((((*(cfg)).features) & ((8388608 as u64)))) != 0 {
        debugfs_create_u32(((b"in_rot_max_downscale_rt_num\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(psde)).debugfs_root, (((((&raw const (*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_num)) as *const u32)) as *mut u32));
        debugfs_create_u32(((b"in_rot_max_downscale_rt_denom\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(psde)).debugfs_root, (((((&raw const (*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_rt_denom)) as *const u32)) as *mut u32));
        debugfs_create_u32(((b"in_rot_max_downscale_nrt\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(psde)).debugfs_root, (((((&raw const (*((*(psde)).pipe_sblk)).in_rot_maxdwnscale_nrt)) as *const u32)) as *mut u32));
        debugfs_create_u32(((b"in_rot_max_height\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(psde)).debugfs_root, (((((&raw const (*((*(psde)).pipe_sblk)).in_rot_maxheight)) as *const u32)) as *mut u32));
    }
    debugfs_create_u32(((b"xin_id\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(psde)).debugfs_root, (((((&raw const (*(cfg)).xin_id)) as *const u32)) as *mut u32));
    debugfs_create_x32(((b"creq_vblank\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(psde)).debugfs_root, (((((&raw const (*(sblk)).creq_vblank)) as *const u32)) as *mut u32));
    debugfs_create_x32(((b"danger_vblank\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(psde)).debugfs_root, (((((&raw const (*(sblk)).danger_vblank)) as *const u32)) as *mut u32));
    debugfs_create_file_full(((b"disable_danger\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(psde)).debugfs_root, ((kms) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_plane_danger_enable))) as *const file_operations));
    return (0 as i32);
}

// source line 5595
unsafe extern "C" fn _sde_plane_destroy_debugfs(mut plane: *mut drm_plane) {
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    if (!(!(plane).is_null())) {
        return;
    }
    psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    debugfs_remove((*(psde)).debugfs_root);
}

// source line 5615
unsafe extern "C" fn sde_plane_late_register(mut plane: *mut drm_plane) -> i32 {
    return _sde_plane_init_debugfs(plane);
}

// source line 5620
unsafe extern "C" fn sde_plane_early_unregister(mut plane: *mut drm_plane) {
    _sde_plane_destroy_debugfs(plane);
}

// source line 5626
unsafe extern "C" fn sde_plane_format_mod_supported(mut plane: *mut drm_plane, mut format: u32, mut modifier: u64) -> bool {
    return ((sde_get_sde_format_ext(format, modifier)) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format)));
}

// source line 5656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_pipe(mut plane: *mut drm_plane) -> u32 {
    return (if !(plane).is_null() { (*({ {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) })).pipe } else { (0 as u32) });
}

// source line 5661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_sde_plane_virtual(mut plane: *mut drm_plane) -> bool {
    return ((if !(plane).is_null() { (((*({ {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) })).is_virtual) as i32) } else { (0 as i32) })) != 0;
}

// source line 5667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_init(mut dev: *mut drm_device, mut pipe: u32, mut primary_plane: bool, mut possible_crtcs: u64, mut master_plane_id: u32) -> *mut drm_plane {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut master_plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut format_list: *const sde_format_extended = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format_extended);
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut r#type: u32 = 0 as u32;
    let mut clk_client: sde_vbif_clk_client = core::mem::zeroed::<sde_vbif_clk_client>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut mpsde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_exit: {
        '__lbl_clean_plane: {
            '__lbl_clean_sspp: {
                plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
                master_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
                ret = ((22 as i32)).wrapping_neg();
                if (!(!(dev).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%u]device is NULL\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5681 as i32), pipe) };
                    break '__lbl_exit;
                }
                r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
                if (!(!(r#priv).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%u]private data is NULL\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5687 as i32), pipe) };
                    break '__lbl_exit;
                }
                if (!(!((*(r#priv)).kms).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%u]invalid KMS reference\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5692 as i32), pipe) };
                    break '__lbl_exit;
                }
                kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
                if (!(!((*(kms)).catalog).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%u]invalid catalog reference\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5698 as i32), pipe) };
                    break '__lbl_exit;
                }
                psde = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((3720u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((3720u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_plane);
                if (!(!(psde).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%u]failed to allocate local plane struct\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5705 as i32), pipe) };
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                plane = (((&raw mut (*(psde)).base)) as *mut drm_plane);
                (*(psde)).pipe = pipe;
                (*(psde)).is_virtual = ((master_plane_id) != ((0 as u32)));
                INIT_LIST_HEAD((((&raw mut (*(psde)).mplane_list)) as *mut list_head));
                master_plane = drm_plane_find(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), master_plane_id);
                if !(master_plane).is_null() {
                    mpsde = { {
}
(((((((master_plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
                    list_add_tail((((&raw mut (*(psde)).mplane_list)) as *mut list_head), (((&raw mut (*(mpsde)).mplane_list)) as *mut list_head));
                }
                if !((*((*(kms)).dev)).primary).is_null() {
                    (*(psde)).pipe_hw = sde_hw_sspp_init(pipe, (*(kms)).mmio, (*(kms)).catalog, (*(psde)).is_virtual, (((&raw mut (clk_client))) as *mut sde_vbif_clk_client), (((*((*((*(kms)).dev)).primary)).index) as u32));
                }
                if IS_ERR_OR_NULL((((*(psde)).pipe_hw) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%u]SSPP init failed\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5728 as i32), pipe) };
                    ret = ((__kforge_ptr_err((((*(psde)).pipe_hw) as *const core::ffi::c_void))) as i32);
                    break '__lbl_clean_plane;
                } else {
                    if (((!(!((*((*(psde)).pipe_hw)).cap).is_null()))) || ((!(!((*((*((*(psde)).pipe_hw)).cap)).sblk).is_null())))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%u]SSPP init returned invalid cfg\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5732 as i32), pipe) };
                        break '__lbl_clean_sspp;
                    }
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((38 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    ret = sde_vbif_clk_register(kms, (((&raw mut (clk_client))) as *mut sde_vbif_clk_client));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to register vbif client %d\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5740 as i32), (clk_client).clk_ctrl) };
                        break '__lbl_clean_sspp;
                    }
                }
                (*(psde)).features = sde_sspp_cfg::__fld_get_features_ext((((*((*(psde)).pipe_hw)).cap) as *const sde_sspp_cfg));
                (*(psde)).perf_features = (((*((*((*(psde)).pipe_hw)).cap)).perf_features) as u32);
                (*(psde)).pipe_sblk = (((*((*((*(psde)).pipe_hw)).cap)).sblk) as *const sde_sspp_sub_blks);
                if (!(!((*(psde)).pipe_sblk).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%u]invalid sblk\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5750 as i32), pipe) };
                    break '__lbl_clean_sspp;
                }
                if (*(psde)).is_virtual {
                    format_list = (*((*(psde)).pipe_sblk)).virt_format_list;
                } else {
                    format_list = (*((*(psde)).pipe_sblk)).format_list;
                }
                (*(psde)).nformats = sde_populate_formats(format_list, (((&raw mut (*(psde)).formats)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (((64 as u64)) as u32));
                if (!(((*(psde)).nformats) != 0)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error][%u]no valid formats for plane\n\0".as_ptr()) as *const u8), ((b"sde_plane_init\0".as_ptr()) as *const u8), (5765 as i32), pipe) };
                    break '__lbl_clean_sspp;
                }
                if primary_plane {
                    r#type = (((1 as i32)) as u32);
                } else {
                    r#type = (0 as u32);
                }
                ret = drm_universal_plane_init(dev, plane, (((255 as i32)) as u32), (((&raw const (sde_plane_funcs))) as *const drm_plane_funcs), (((((&raw mut (*(psde)).formats)) as *mut u32)) as *const u32), (*(psde)).nformats, (core::ptr::null_mut::<core::ffi::c_void>() as *const u64), r#type, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
                if (ret) != 0 {
                    break '__lbl_clean_sspp;
                }
                _sde_plane_map_prop_to_dirty_bits();
                drm_plane_helper_add(plane, (((&raw const (sde_plane_helper_funcs))) as *const drm_plane_helper_funcs));
                msm_property_init((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(plane)).base)) as *mut drm_mode_object), dev, (((&raw mut (*(r#priv)).plane_property)) as *mut *mut drm_property), (((&raw mut (*(psde)).property_data)) as *mut msm_property_data), (((49 as i32)) as u32), (((17 as i32)) as u32), (((2968u64)) as u32));
                _sde_plane_install_properties(plane, (*(kms)).catalog, master_plane_id);
                snprintf((((&raw mut (*(psde)).pipe_name)) as *mut u8), (((12 as i32)) as u64), ((b"plane%u\0".as_ptr()) as *const u8), ((*(plane)).base).id);
                {
                    __mutex_init((((&raw mut (*(psde)).lock)) as *mut mutex), ((b"&psde->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s created for pipe:%u id:%u master:%u\n\0".as_ptr()) as *const u8), (((&raw mut (*(psde)).pipe_name)) as *mut u8), pipe, ((*(plane)).base).id, master_plane_id);
                    } else {
                        (0 as i32);
                    }
                }
                return plane;
            } // label: clean_sspp
            if ((!(psde).is_null()) && (!((*(psde)).pipe_hw).is_null())) {
                sde_hw_sspp_destroy((*(psde)).pipe_hw);
            }
        } // label: clean_plane
        kfree(((psde) as *const core::ffi::c_void));
    } // label: exit
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut drm_plane);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane)
}

// source line 5810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_add_data_to_minidump_va(mut plane: *mut drm_plane) {
    let mut sde_plane: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    sde_plane = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    sde_mini_dump_add_va_region(((b"sde_plane\0".as_ptr()) as *const u8), (((3720u64)) as u32), ((sde_plane) as *mut core::ffi::c_void));
    sde_mini_dump_add_va_region(((b"plane_state\0".as_ptr()) as *const u8), (((2968u64)) as u32), ((pstate) as *mut core::ffi::c_void));
}

// source line 5821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_plane_property_is_dirty(mut plane_state: *mut drm_plane_state, mut property_idx: u32) -> bool {
    let mut pstate: *mut sde_plane_state = { {
}
(((((((plane_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
    let mut psde: *mut sde_plane = { {
}
((((((((*(plane_state)).plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
    return msm_property_is_dirty((((&raw mut (*(psde)).property_info)) as *mut msm_property_info), (((&raw mut (*(pstate)).property_state)) as *mut msm_property_state), property_idx);
}

