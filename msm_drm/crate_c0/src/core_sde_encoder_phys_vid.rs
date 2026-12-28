// ===========================================================================
// LAYER 1: Module Core Logic — sde_encoder_phys_vid
// Source: qcom/opensource/display-drivers/msm/sde/sde_encoder_phys_vid.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t39_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

// source line 40
unsafe extern "C" fn sde_encoder_phys_vid_is_master(mut phys_enc: *mut sde_encoder_phys) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    if (((*(phys_enc)).split_role) != ((((3 as i32)) as u32))) {
        ret = ((1 as i32)) != 0;
    }
    return ret;
}

// source line 51
unsafe extern "C" fn drm_mode_to_intf_timing_params(mut vid_enc: *const sde_encoder_phys_vid, mut mode: *const drm_display_mode, mut timing: *mut intf_timing_params) {
    let mut phys_enc: *const sde_encoder_phys = (((&raw const (*(vid_enc)).base)) as *const sde_encoder_phys);
    let mut comp_ratio: i64 = 0 as i64;
    let mut width: i64 = 0 as i64;
    memset(((timing) as *mut core::ffi::c_void), (0 as i32), (88u64));
    if (((((((((((((((*(mode)).htotal) as i32)) < ((((*(mode)).hsync_end) as i32)))) || ((((((*(mode)).hsync_start) as i32)) < ((((*(mode)).hdisplay) as i32)))))) || ((((((*(mode)).vtotal) as i32)) < ((((*(mode)).vsync_end) as i32)))))) || ((((((*(mode)).vsync_start) as i32)) < ((((*(mode)).vdisplay) as i32)))))) || ((((((*(mode)).hsync_end) as i32)) < ((((*(mode)).hsync_start) as i32)))))) || ((((((*(mode)).vsync_end) as i32)) < ((((*(mode)).vsync_start) as i32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params - hstart:%d,hend:%d,htot:%d,hdisplay:%d\n\0".as_ptr()) as *const u8), ((b"drm_mode_to_intf_timing_params\0".as_ptr()) as *const u8), (70 as i32), (((*(mode)).hsync_start) as i32), (((*(mode)).hsync_end) as i32), (((*(mode)).htotal) as i32), (((*(mode)).hdisplay) as i32)) };
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]vstart:%d,vend:%d,vtot:%d,vdisplay:%d\n\0".as_ptr()) as *const u8), ((b"drm_mode_to_intf_timing_params\0".as_ptr()) as *const u8), (73 as i32), (((*(mode)).vsync_start) as i32), (((*(mode)).vsync_end) as i32), (((*(mode)).vtotal) as i32), (((*(mode)).vdisplay) as i32)) };
        return;
    }
    (*(timing)).poms_align_vsync = (*(phys_enc)).poms_align_vsync;
    (*(timing)).width = (((*(mode)).hdisplay) as u32);
    (*(timing)).height = (((*(mode)).vdisplay) as u32);
    (*(timing)).xres = (*(timing)).width;
    (*(timing)).yres = (*(timing)).height;
    (*(timing)).h_back_porch = (((((((*(mode)).htotal) as i32)).wrapping_sub((((*(mode)).hsync_end) as i32)))) as u32);
    (*(timing)).h_front_porch = (((((((*(mode)).hsync_start) as i32)).wrapping_sub((((*(mode)).hdisplay) as i32)))) as u32);
    (*(timing)).v_back_porch = (((((((*(mode)).vtotal) as i32)).wrapping_sub((((*(mode)).vsync_end) as i32)))) as u32);
    (*(timing)).v_front_porch = (((((((*(mode)).vsync_start) as i32)).wrapping_sub((((*(mode)).vdisplay) as i32)))) as u32);
    (*(timing)).hsync_pulse_width = (((((((*(mode)).hsync_end) as i32)).wrapping_sub((((*(mode)).hsync_start) as i32)))) as u32);
    (*(timing)).vsync_pulse_width = (((((((*(mode)).vsync_end) as i32)).wrapping_sub((((*(mode)).vsync_start) as i32)))) as u32);
    (*(timing)).hsync_polarity = (((if ((((*(mode)).flags) & ((((2 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    (*(timing)).vsync_polarity = (((if ((((*(mode)).flags) & ((((8 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    (*(timing)).border_clr = (0 as u32);
    (*(timing)).underflow_clr = (((255 as i32)) as u32);
    (*(timing)).hsync_skew = (((*(mode)).hskew) as u32);
    (*(timing)).v_front_porch_fixed = ((((*(vid_enc)).base).vfp_cached) as u32);
    (*(timing)).vrefresh = ((drm_mode_vrefresh((((&raw const (*(phys_enc)).cached_mode)) as *const drm_display_mode))) as u32);
    if ((((*(vid_enc)).base).comp_type) != ((0 as u32))) {
        (*(timing)).compression_en = ((1 as i32)) != 0;
        (*(timing)).dce_bytes_per_line = ((*(vid_enc)).base).dce_bytes_per_line;
    }
    if (((*((*((*(phys_enc)).hw_intf)).cap)).r#type) == ((((1 as i32)) as u32))) {
        (*(timing)).hsync_polarity = (0 as u32);
        (*(timing)).vsync_polarity = (0 as u32);
    }
    if (((((*((*((*(phys_enc)).hw_intf)).cap)).r#type) == ((((10 as i32)) as u32)))) || ((((*((*((*(phys_enc)).hw_intf)).cap)).r#type) == ((((9 as i32)) as u32))))) {
        { let __lp = ((&raw mut (*(timing)).h_back_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(timing)).h_front_porch); *__lp = __nv; __nv };
        (*(timing)).h_front_porch = (0 as u32);
        { let __lp = ((&raw mut (*(timing)).v_back_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(timing)).v_front_porch); *__lp = __nv; __nv };
        (*(timing)).v_front_porch = (0 as u32);
    }
    (*(timing)).wide_bus_en = sde_encoder_is_widebus_enabled((*(phys_enc)).parent);
    (*(timing)).pclk_factor = sde_encoder_get_pclk_factor((*(phys_enc)).parent);
    if (((((*((*((*(phys_enc)).hw_intf)).cap)).r#type) == ((((10 as i32)) as u32)))) && (((((((*(timing)).wide_bus_en) as i32)) != 0) || (((((*(vid_enc)).base).comp_ratio) > ((((100 as i32)) as u32))))))) {
        (*(timing)).width = { let __a: u32 = (*(timing)).width; let __b: u32 = (*(timing)).pclk_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        (*(timing)).xres = { let __a: u32 = (*(timing)).xres; let __b: u32 = (*(timing)).pclk_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        (*(timing)).h_back_porch = { let __a: u32 = (*(timing)).h_back_porch; let __b: u32 = (*(timing)).pclk_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        (*(timing)).h_front_porch = { let __a: u32 = (*(timing)).h_front_porch; let __b: u32 = (*(timing)).pclk_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        (*(timing)).hsync_pulse_width = { let __a: u32 = (*(timing)).hsync_pulse_width; let __b: u32 = (*(timing)).pclk_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if ((((((*(vid_enc)).base).comp_type) == ((((1 as i32)) as u32)))) && (((((*(vid_enc)).base).comp_ratio) > ((((100 as i32)) as u32))))) {
            (*(timing)).extra_dto_cycles = ((*(vid_enc)).base).dsc_extra_pclk_cycle_cnt;
            { let __lp = ((&raw mut (*(timing)).width)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(vid_enc)).base).dsc_extra_disp_width); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(timing)).h_back_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(vid_enc)).base).dsc_extra_disp_width); *__lp = __nv; __nv };
        }
    }
    if (((((*((*((*(phys_enc)).hw_intf)).cap)).r#type) != ((((10 as i32)) as u32)))) && (((((((*(vid_enc)).base).comp_type) == ((((1 as i32)) as u32)))) || (((((*(vid_enc)).base).comp_type) == ((((2 as i32)) as u32))))))) {
        width = drm_fixp_from_fraction((((*(timing)).width) as i64), (((1 as i32)) as i64));
        comp_ratio = drm_fixp_from_fraction(((((*(vid_enc)).base).comp_ratio) as i64), (((100 as i32)) as i64));
        width = drm_fixp_div(width, comp_ratio);
        (*(timing)).width = ((drm_fixp2int_ceil(width)) as u32);
        (*(timing)).xres = (*(timing)).width;
    }
}

// source line 182
#[inline(always)]
unsafe extern "C" fn get_horizontal_total(mut timing: *const intf_timing_params) -> u32 {
    let mut active: u32 = (*(timing)).xres;
    let mut inactive: u32 = (((((*(timing)).h_back_porch).wrapping_add((*(timing)).h_front_porch))).wrapping_add((*(timing)).hsync_pulse_width));
    return ((active).wrapping_add(inactive));
}

// source line 191
#[inline(always)]
unsafe extern "C" fn get_vertical_total(mut timing: *const intf_timing_params) -> u32 {
    let mut active: u32 = (*(timing)).yres;
    let mut inactive: u32 = (((((*(timing)).v_back_porch).wrapping_add((*(timing)).v_front_porch))).wrapping_add((*(timing)).vsync_pulse_width));
    return ((active).wrapping_add(inactive));
}

// source line 213
unsafe extern "C" fn programmable_fetch_get_num_lines(mut vid_enc: *mut sde_encoder_phys_vid, mut timing: *const intf_timing_params) -> u32 {
    let mut phys_enc: *mut sde_encoder_phys = (((&raw mut (*(vid_enc)).base)) as *mut sde_encoder_phys);
    let mut m: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut sde_conn: *mut sde_connector = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut needed_prefill_lines: u32 = 0 as u32;
    let mut needed_vfp_lines: u32 = 0 as u32;
    let mut actual_vfp_lines: u32 = 0 as u32;
    let mut fixed_prefill_fps: u32 = (((60 as i32)) as u32);
    let mut default_prefill_lines: u32 = (*((*((*(phys_enc)).hw_intf)).cap)).prog_fetch_lines_worst_case;
    let mut start_of_frame_lines: u32 = (((*(timing)).v_back_porch).wrapping_add((*(timing)).vsync_pulse_width));
    let mut v_front_porch: u32 = (*(timing)).v_front_porch;
    let mut allowed_vfp: u32 = v_front_porch;
    let mut vrefresh: u32 = 0 as u32;
    let mut max_fps: u32 = 0 as u32;
    if ((*(sde_conn)).vrr_caps).video_psr_support {
        allowed_vfp = ((v_front_porch).wrapping_sub((((2 as i32)) as u32)));
    }
    m = (*((*(phys_enc)).sde_kms)).catalog;
    max_fps = sde_encoder_get_dfps_maxfps((*(phys_enc)).parent);
    vrefresh = (if ((max_fps) > ((*(timing)).vrefresh)) { max_fps } else { (*(timing)).vrefresh });
    needed_prefill_lines = (if ((vrefresh) > (fixed_prefill_fps)) { { let __a: u32 = ((default_prefill_lines).wrapping_mul(vrefresh)); let __b: u32 = fixed_prefill_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { default_prefill_lines });
    needed_vfp_lines = ((needed_prefill_lines).wrapping_sub(start_of_frame_lines));
    if ((start_of_frame_lines) >= (needed_prefill_lines)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d prog fetch always enabled case\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        actual_vfp_lines = (((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(m)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((25 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((25 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
    } else {
        if ((allowed_vfp) < (needed_vfp_lines)) {
            { let mut __ret_do_once: bool = true;
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { {
}
_printk(((b"\x014[drm:%s:%d] low vbp+vfp may lead to perf issues in some cases\n\0".as_ptr()) as *const u8), ((b"programmable_fetch_get_num_lines\0".as_ptr()) as *const u8), (257 as i32)) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d less vfp than fetch req, using entire vfp\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            actual_vfp_lines = allowed_vfp;
        } else {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d room in vfp for needed prefetch\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            actual_vfp_lines = needed_vfp_lines;
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d vrefresh:%u v_front_porch:%u v_back_porch:%u vsync_pulse_width:%u\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), vrefresh, v_front_porch, (*(timing)).v_back_porch, (*(timing)).vsync_pulse_width);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d prefill_lines:%u needed_vfp_lines:%u actual_vfp_lines:%u allowed_vfp:%u\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), needed_prefill_lines, needed_vfp_lines, actual_vfp_lines, allowed_vfp);
        } else {
            (0 as i32);
        }
    }
    return actual_vfp_lines;
}

// source line 287
unsafe extern "C" fn programmable_fetch_config(mut phys_enc: *mut sde_encoder_phys, mut timing: *const intf_timing_params) {
    let mut vid_enc: *mut sde_encoder_phys_vid = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    let mut f: intf_prog_fetch = { let mut __init: intf_prog_fetch = core::mem::zeroed();
__init.enable = (0 as u8);
__init };
    let mut vfp_fetch_lines: u32 = (0 as u32);
    let mut horiz_total: u32 = (0 as u32);
    let mut vert_total: u32 = (0 as u32);
    let mut vfp_fetch_start_vsync_counter: u32 = (0 as u32);
    let mut prog_dr_start_line: u32 = (0 as u32);
    let mut lock_flags: u64 = 0 as u64;
    let mut m: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!((((*((*(phys_enc)).hw_intf)).ops).setup_prg_fetch).is_some()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_12();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    m = (*((*(phys_enc)).sde_kms)).catalog;
    (*(phys_enc)).pf_time_in_us = (0 as u32);
    vfp_fetch_lines = programmable_fetch_get_num_lines(vid_enc, timing);
    if (vfp_fetch_lines) != 0 {
        vert_total = get_vertical_total(timing);
        horiz_total = get_horizontal_total(timing);
        vfp_fetch_start_vsync_counter = ((((((vert_total).wrapping_sub(vfp_fetch_lines))).wrapping_mul(horiz_total))).wrapping_add((((1 as i32)) as u32)));
        (*(phys_enc)).pf_time_in_us = { let __a: u32 = (((((((((1000000 as i32)) as u32)).wrapping_mul(vfp_fetch_lines))).wrapping_add(((vert_total).wrapping_mul((*(timing)).vrefresh))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ((vert_total).wrapping_mul((*(timing)).vrefresh)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(m)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((25 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((25 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            { let __old = vfp_fetch_start_vsync_counter; let __nv = __old.wrapping_add(horiz_total); vfp_fetch_start_vsync_counter = __nv; __nv };
        }
        (f).enable = (((1 as i32)) as u8);
        (f).fetch_start = vfp_fetch_start_vsync_counter;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d vfp_fetch_lines %u vfp_fetch_start_vsync_counter %u\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), vfp_fetch_lines, vfp_fetch_start_vsync_counter);
        } else {
            (0 as i32);
        }
    }
    prog_dr_start_line = { let __a: u32 = vfp_fetch_start_vsync_counter; let __b: u32 = horiz_total; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
        }
        {
        }
        {
        }
    }
    ((((*((*(phys_enc)).hw_intf)).ops).setup_prg_fetch).unwrap_unchecked())((*(phys_enc)).hw_intf, (((((&raw mut (f))) as *mut intf_prog_fetch)) as *const intf_prog_fetch));
    if (((*((*(phys_enc)).hw_intf)).ops).setup_prog_dynref).is_some() {
        ((((*((*(phys_enc)).hw_intf)).ops).setup_prog_dynref).unwrap_unchecked())((*(phys_enc)).hw_intf, prog_dr_start_line);
    }
    spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
    if (((((((sde_encoder_has_dpu_ctl_op_sync((*(phys_enc)).parent)) as i32)) != 0) && ((((sde_encoder_phys_has_role_master_dpu_master_intf(phys_enc)) as i32)) != 0))) && ((((*((*(phys_enc)).hw_intf)).ops).setup_dpu_sync_prog_intf_offset).is_some())) {
        ((((*((*(phys_enc)).hw_intf)).ops).setup_dpu_sync_prog_intf_offset).unwrap_unchecked())((*(phys_enc)).hw_intf, (((((&raw mut (f))) as *mut intf_prog_fetch)) as *const intf_prog_fetch));
    }
}

// source line 355
unsafe extern "C" fn sde_encoder_phys_vid_mode_fixup(mut phys_enc: *mut sde_encoder_phys, mut mode: *const drm_display_mode, mut adj_mode: *mut drm_display_mode) -> bool {
    if !(phys_enc).is_null() {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d \n\0".as_ptr()) as *const u8), (if ((!({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) }).is_null()) && (!(((*({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) })).base).parent).is_null())) { ((*(((*({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) })).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) }).is_null()) && (!(((*({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) })).base).hw_intf).is_null())) { (((*(((*({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) })).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    return ((1 as i32)) != 0;
}

// source line 368
unsafe extern "C" fn _sde_encoder_phys_vid_raw_te_setup(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    if (*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable {
        ((((*((*(phys_enc)).hw_ctl)).ops).hw_fence_ctrl).unwrap_unchecked())((*(phys_enc)).hw_ctl, ((1 as i32)) != 0, ((1 as i32)) != 0, (((1 as i32)) as u32), ((1 as i32)) != 0, (((*(sde_enc)).disp_info).vrr_caps).arp_support);
    }
    if (((((*(((*(vid_enc)).base).hw_intf)).ops).raw_te_setup).is_some()) && (((((((*(sde_enc)).disp_info).vrr_caps).arp_support) as i32)) != 0)) {
        ((((*(((*(vid_enc)).base).hw_intf)).ops).raw_te_setup).unwrap_unchecked())(((*(vid_enc)).base).hw_intf, enable);
    }
}

// source line 386
unsafe extern "C" fn _sde_encoder_phys_vid_setup_avr(mut phys_enc: *mut sde_encoder_phys, mut qsync_min_fps: u32) {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    if (((*(((*(vid_enc)).base).hw_intf)).ops).avr_setup).is_some() {
        let mut avr_params: intf_avr_params = { let mut __init: intf_avr_params = core::mem::zeroed();
__init.default_fps = (0 as u32);
__init };
        let mut default_fps: u32 = ((drm_mode_vrefresh((((((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode)) as *const drm_display_mode))) as u32);
        let mut ret: i32 = 0 as i32;
        let mut dpu_min_fps: u32 = (0 as u32);
        if (!((default_fps) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d invalid default fps %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_vid_setup_avr\0".as_ptr()) as *const u8), (402 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), default_fps) };
            return;
        }
        sde_conn = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if ((!(sde_conn).is_null()) && ((((((*(sde_conn)).vrr_caps).video_psr_support) as i32)) != 0)) {
            if ((!((*(sde_conn)).freq_pattern).is_null()) && (!((*((*(sde_conn)).freq_pattern)).freq_stepping_seq).is_null())) {
                dpu_min_fps = (*((*((*(sde_conn)).freq_pattern)).freq_stepping_seq).wrapping_offset(((0 as i32)) as isize));
            }
            if (((dpu_min_fps) != 0) && ((((*(sde_conn)).frame_interval) >= (dpu_min_fps)))) {
                qsync_min_fps = { let __a: u32 = dpu_min_fps; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            (avr_params).infinite_mode = ((1 as i32)) != 0;
        }
        if ((qsync_min_fps) > (default_fps)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d qsync fps %d must be less than default %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_vid_setup_avr\0".as_ptr()) as *const u8), (420 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), qsync_min_fps, default_fps) };
            return;
        }
        (avr_params).default_fps = default_fps;
        (avr_params).min_fps = qsync_min_fps;
        ret = ((((*(((*(vid_enc)).base).hw_intf)).ops).avr_setup).unwrap_unchecked())(((*(vid_enc)).base).hw_intf, (((((&raw mut (*(vid_enc)).timing_params)) as *mut intf_timing_params)) as *const intf_timing_params), (((((&raw mut (avr_params))) as *mut intf_avr_params)) as *const intf_avr_params));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d bad settings, can't configure AVR\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_vid_setup_avr\0".as_ptr()) as *const u8), (432 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d configure AVR, default_fps =%d,qsync_min_fps=%d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), default_fps, qsync_min_fps);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_vid_setup_avr\0".as_ptr()) as *const u8), (439 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), default_fps, qsync_min_fps, ret, (3235823343 as u32));
    }
}

// source line 443
unsafe extern "C" fn _sde_encoder_phys_vid_set_num_avr_step(mut phys_enc: *mut sde_encoder_phys) {
    let mut conn: *mut drm_connector = (*(phys_enc)).connector;
    let mut vid_enc: *mut sde_encoder_phys_vid = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut info: *mut msm_mode_info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    let mut intf: *mut sde_hw_intf = ((*(vid_enc)).base).hw_intf;
    let mut lock_flags: u64 = 0 as u64;
    let mut ept: u64 = 0 as u64;
    let mut delta_ts: u64 = (0 as u64);
    let mut avr_step_time: u64 = (0 as u64);
    let mut num_avr_step: u32 = (0 as u32);
    let mut cur_avr_step: u32 = (0 as u32);
    let mut current_ts: i64 = 0 as i64;
    let mut ept_ts: i64 = 0 as i64;
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
        }
        {
        }
        {
        }
    }
    current_ts = ((ktime_get_ns()) as i64);
    ept = (if ((!((*(conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((38 as i32)) as isize))).value } else { (0 as u64) });
    if (((!((ept) != 0))) || ((!(((*(info)).avr_step_fps) != 0)))) {
        spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
        return;
    }
    ept_ts = ktime_set((0 as i64), ept);
    if ktime_after(ept_ts, current_ts) {
        delta_ts = ((((ept_ts).wrapping_sub(current_ts))) as u64);
        avr_step_time = (({ let __a: i64 = (((((1000000000 as i64)).wrapping_add((((*(info)).avr_step_fps) as i64)))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = (((*(info)).avr_step_fps) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
        num_avr_step = (({ let __a: u64 = ((((delta_ts).wrapping_add(avr_step_time))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = avr_step_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    }
    spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
    if (((*(intf)).ops).get_cur_num_avr_step).is_some() {
        cur_avr_step = ((((*(intf)).ops).get_cur_num_avr_step).unwrap_unchecked())(intf);
    }
    { let __old = num_avr_step; let __nv = __old.wrapping_add(cur_avr_step); num_avr_step = __nv; __nv };
    if (((*(intf)).ops).set_num_avr_step).is_some() {
        ((((*(intf)).ops).set_num_avr_step).unwrap_unchecked())(intf, num_avr_step);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_vid_set_num_avr_step\0".as_ptr()) as *const u8), (481 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ktime_to_us(ept_ts), ktime_to_us(current_ts), ktime_to_us(((delta_ts) as i64)), (*(info)).avr_step_fps, cur_avr_step, num_avr_step, (3235823343 as u32));
}

// source line 484
unsafe extern "C" fn _sde_encoder_phys_flush_snapshot_setup(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut m: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut timing: *mut intf_timing_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut intf_timing_params);
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut snapshot_val: u32 = (0 as u32);
    let mut vfp_fetch_lines: u32 = (0 as u32);
    let mut snapshot_lines: u32 = (0 as u32);
    let mut vtotal: u32 = (0 as u32);
    let mut htotal: u32 = (0 as u32);
    m = (*((*(phys_enc)).sde_kms)).catalog;
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    timing = (((&raw mut (*(vid_enc)).timing_params)) as *mut intf_timing_params);
    if (!((((*((*(phys_enc)).hw_intf)).ops).setup_flush_snapshot).is_some())) {
        return;
    }
    if (((*((*((*(phys_enc)).hw_intf)).cap)).r#type) == ((((1 as i32)) as u32))) {
        vfp_fetch_lines = programmable_fetch_get_num_lines(vid_enc, ((timing) as *const intf_timing_params));
        if (((vfp_fetch_lines) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(m)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((25 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((25 as i32)) as u64), (((((&raw mut (*(m)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            vfp_fetch_lines = ((vfp_fetch_lines).wrapping_sub((((1 as i32)) as u32)));
        }
    }
    vtotal = get_vertical_total(((timing) as *const intf_timing_params));
    htotal = get_horizontal_total(((timing) as *const intf_timing_params));
    snapshot_lines = ((((vtotal).wrapping_sub(vfp_fetch_lines))).wrapping_sub((*((*((*(phys_enc)).hw_intf)).cap)).hw_flush_sync_val));
    if ((snapshot_lines) <= ((0 as u32))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"flush snapshot should be set before mdp vsync\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        ((((*((*(phys_enc)).hw_intf)).ops).setup_flush_snapshot).unwrap_unchecked())((*(phys_enc)).hw_intf, snapshot_val, ((0 as i32)) != 0);
    }
    snapshot_val = ((snapshot_lines).wrapping_mul(htotal));
    ((((*((*(phys_enc)).hw_intf)).ops).setup_flush_snapshot).unwrap_unchecked())((*(phys_enc)).hw_intf, snapshot_val, enable);
}

// source line 519
unsafe extern "C" fn _sde_encoder_phys_vid_avr_ctrl(mut phys_enc: *mut sde_encoder_phys) {
    let mut avr_params: intf_avr_params = core::mem::zeroed::<intf_avr_params>();
    let mut vid_enc: *mut sde_encoder_phys_vid = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    let mut conn: *mut drm_connector = (*(phys_enc)).connector;
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut info: *mut msm_mode_info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    let mut intf: *mut sde_hw_intf = ((*(vid_enc)).base).hw_intf;
    let mut avr_step_state: u32 = 0 as u32;
    if (((!(!(conn).is_null()))) || ((!(!((*(conn)).state).is_null())))) {
        return;
    }
    avr_step_state = (((if ((!((*(conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((37 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    memset((((((&raw mut (avr_params))) as *mut intf_avr_params)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    (avr_params).avr_mode = (if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
    if ((((((((*(sde_enc)).disp_info).vrr_caps).arp_support) as i32)) != 0) || (((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0)) {
        avr_step_state = (((1 as i32)) as u32);
        if ((avr_params).avr_mode) != 0 {
            _sde_encoder_phys_vid_raw_te_setup(phys_enc, ((1 as i32)) != 0);
        } else {
            _sde_encoder_phys_vid_raw_te_setup(phys_enc, ((0 as i32)) != 0);
        }
    }
    if ((((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0) && (((((*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable) as i32)) != 0)) {
        (avr_params).hw_avr_trigger = ((1 as i32)) != 0;
    }
    if ((((*(info)).avr_step_fps) != 0) && (((avr_step_state) == ((((1 as i32)) as u32))))) {
        (avr_params).avr_step_lines = { let mut x_: u16 = ((*(phys_enc)).cached_mode).vtotal;
let mut n_: u32 = ((*(vid_enc)).timing_params).vrefresh;
let mut d_: u32 = (*(info)).avr_step_fps;
let mut q: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    }
    if sde_encoder_trusted_vm_release(sde_enc) {
        (avr_params).infinite_mode = ((1 as i32)) != 0;
    }
    if (((*(intf)).ops).avr_ctrl).is_some() {
        ((((*(intf)).ops).avr_ctrl).unwrap_unchecked())(intf, (((((&raw mut (avr_params))) as *mut intf_avr_params)) as *const intf_avr_params));
    }
    if (((((*(intf)).ops).enable_te_level_trigger).is_some()) && ((!(((*(sde_enc)).disp_info).is_te_using_watchdog_timer)))) {
        ((((*(intf)).ops).enable_te_level_trigger).unwrap_unchecked())(intf, ((avr_step_state) == ((((1 as i32)) as u32))));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(intf)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((20 as i32)) as u64), (((((&raw const (*((*(intf)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((20 as i32)) as u64), (((((&raw const (*((*(intf)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        _sde_encoder_phys_vid_set_num_avr_step(phys_enc);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_vid_avr_ctrl\0".as_ptr()) as *const u8), (570 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (avr_params).avr_mode, (avr_params).avr_step_lines, (*(info)).avr_step_fps, avr_step_state, ((((*(sde_enc)).disp_info).is_te_using_watchdog_timer) as i32), (3235823343 as u32));
}

// source line 573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_encoder_phys_vid_setup_panic_ctrl(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut vid_enc: *mut sde_encoder_phys_vid = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    let mut info: *mut msm_mode_info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    let mut timing: *mut intf_timing_params = (((&raw mut (*(vid_enc)).timing_params)) as *mut intf_timing_params);
    let mut cfg: intf_panic_ctrl_cfg = { let mut __init: intf_panic_ctrl_cfg = core::mem::zeroed();
__init.enable = ((0 as i32)) != 0;
__init };
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    let mut qsync_en: bool = ((if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) })) != 0;
    let mut bw_update_time_lines: u32 = 0 as u32;
    let mut avr_cutoff: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut min_fps: u32 = 0 as u32;
    let mut vsync_slow_period: u32 = 0 as u32;
    let mut prefill_lines: u32 = 0 as u32;
    fps = ((*(vid_enc)).timing_params).vrefresh;
    min_fps = (*(info)).qsync_min_fps;
    (cfg).enable = ((1 as i32)) != 0;
    (cfg).ext_vfp_start = ((((((((((((*(phys_enc)).cached_mode).vdisplay) as i32)).wrapping_add((*(phys_enc)).vfp_cached))) as u32)).wrapping_add((*(timing)).v_back_porch))).wrapping_add((*(timing)).vsync_pulse_width));
    if ((!((*(phys_enc)).hw_intf).is_null()) && ((((*((*(phys_enc)).hw_intf)).ops).get_status).is_some())) {
        ((((*((*(phys_enc)).hw_intf)).ops).get_status).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (intf_status))) as *mut intf_status));
    }
    bw_update_time_lines = sde_encoder_helper_get_bw_update_time_lines(sde_enc);
    avr_cutoff = (((if ((((intf_status).is_prog_fetch_en) as i32)) != 0 { (1 as i32) } else { (3 as i32) })) as u32);
    if (((((*((*((*(phys_enc)).hw_intf)).cap)).r#type) == ((((1 as i32)) as u32)))) && (((((intf_status).is_prog_fetch_en) as i32)) != 0)) {
        (*(phys_enc)).prog_fetch_start = programmable_fetch_get_num_lines(vid_enc, ((timing) as *const intf_timing_params));
        prefill_lines = (*(phys_enc)).prog_fetch_start;
    } else {
        (*(phys_enc)).prog_fetch_start = (0 as u32);
        prefill_lines = (*(info)).prefill_lines;
    }
    vsync_slow_period = (if (((((qsync_en) as i32)) != 0) && ((min_fps) != 0)) { { let __a: u32 = ((((((((((*(phys_enc)).cached_mode).vtotal) as u32)).wrapping_mul(fps))).wrapping_add(min_fps))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = min_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { ((((*(phys_enc)).cached_mode).vtotal) as u32) });
    (cfg).panic_level = ((((((vsync_slow_period).wrapping_sub(prefill_lines))).wrapping_sub(bw_update_time_lines))).wrapping_sub(avr_cutoff));
    if (((cfg).ext_vfp_start) >= ((cfg).panic_level)) {
        (cfg).ext_vfp_start = (4294967295 as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_vid_setup_panic_ctrl\0".as_ptr()) as *const u8), (620 as i32), ((-1i128) as i32), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (((cfg).enable) as i32), (cfg).ext_vfp_start, (cfg).panic_level, ((((*(phys_enc)).cached_mode).vdisplay) as i32), ((((*(phys_enc)).cached_mode).vtotal) as i32), fps, min_fps, bw_update_time_lines, prefill_lines, (*(phys_enc)).prog_fetch_start, avr_cutoff, vsync_slow_period, ((qsync_en) as i32), (*(phys_enc)).vfp_cached, (3235823343 as u32));
    ((((*((*(phys_enc)).hw_intf)).ops).setup_intf_panic_ctrl).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (cfg))) as *mut intf_panic_ctrl_cfg));
}

// source line 625
unsafe extern "C" fn sde_encoder_phys_vid_setup_timing_engine(mut phys_enc: *mut sde_encoder_phys, mut from_idle: bool) {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut mode: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut timing_params: intf_timing_params = core::mem::zeroed::<intf_timing_params>();
    let mut fmt: *const sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
    let mut fmt_fourcc: u32 = 0 as u32;
    let mut qsync_min_fps: u32 = 0 as u32;
    let mut lock_flags: u64 = 0 as u64;
    let mut intf_cfg: sde_hw_intf_cfg = core::mem::zeroed::<sde_hw_intf_cfg>();
    let mut is_split_link: bool = false;
    let mut avr_enabled: bool = false;
    '__lbl_exit: {
        timing_params = { let mut __init: intf_timing_params = core::mem::zeroed();
__init.width = (0 as u32);
__init };
        fmt = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_format);
        fmt_fourcc = (875710290 as u32);
        qsync_min_fps = (0 as u32);
        intf_cfg = { let mut __init: sde_hw_intf_cfg = core::mem::zeroed();
__init.intf = (0 as u32);
__init };
        is_split_link = ((0 as i32)) != 0;
        avr_enabled = ((if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) })) != 0;
        if (((((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).sde_kms).is_null()))))) || ((!(!((*(phys_enc)).hw_ctl).is_null()))))) || ((!(!((*(phys_enc)).hw_intf).is_null()))))) || ((!(!((*(phys_enc)).connector).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_setup_timing_engine\0".as_ptr()) as *const u8), (643 as i32), (((!(!(phys_enc).is_null()))) as i32)) };
            return;
        }
        if sde_in_trusted_vm((((*(phys_enc)).sde_kms) as *const sde_kms)) {
            return;
        }
        mode = (*(phys_enc)).cached_mode;
        vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
        sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        if (!((((*((*(phys_enc)).hw_intf)).ops).setup_timing_gen).is_some())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]timing engine setup is not supported\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_setup_timing_engine\0".as_ptr()) as *const u8), (655 as i32)) };
            return;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d enabling mode:\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        drm_mode_debug_printmodeline((((((&raw mut (mode))) as *mut drm_display_mode)) as *const drm_display_mode));
        is_split_link = ((*((*(phys_enc)).hw_intf)).cfg).split_link_en;
        if (((((((*(phys_enc)).split_role) != ((0 as u32)))) && ((!(sde_encoder_master_in_solo_mode(phys_enc)))))) || ((((is_split_link) as i32)) != 0)) {
            { let __lp = ((&raw mut (mode).hdisplay)) as *mut u16; let __old = *__lp; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (mode).htotal)) as *mut u16; let __old = *__lp; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (mode).hsync_start)) as *mut u16; let __old = *__lp; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (mode).hsync_end)) as *mut u16; let __old = *__lp; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); *__lp = __nv; __nv };
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d split_role %d, halve horizontal %d %d %d %d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(phys_enc)).split_role, (((mode).hdisplay) as i32), (((mode).htotal) as i32), (((mode).hsync_start) as i32), (((mode).hsync_end) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        if (!(((*(phys_enc)).vfp_cached) != 0)) {
            (*(phys_enc)).vfp_cached = sde_connector_get_panel_vfp((*(phys_enc)).connector, (((&raw mut (mode))) as *mut drm_display_mode));
            if (((*(phys_enc)).vfp_cached) <= ((0 as i32))) {
                (*(phys_enc)).vfp_cached = (((((mode).vsync_start) as i32)).wrapping_sub((((mode).vdisplay) as i32)));
            }
        }
        drm_mode_to_intf_timing_params(((vid_enc) as *const sde_encoder_phys_vid), (((((&raw mut (mode))) as *mut drm_display_mode)) as *const drm_display_mode), (((&raw mut (timing_params))) as *mut intf_timing_params));
        (*(vid_enc)).timing_params = timing_params;
        if (*(phys_enc)).cont_splash_enabled {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d skipping intf programming since cont splash is enabled\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_exit;
        }
        fmt = sde_get_sde_format_ext(fmt_fourcc, (0 as u64));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d fmt_fourcc 0x%X\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), fmt_fourcc);
            } else {
                (0 as i32);
            }
        }
        {
            {
                (1 as i32);
                lock_flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
            }
            {
            }
            {
            }
        }
        ((((*((*(phys_enc)).hw_intf)).ops).setup_timing_gen).unwrap_unchecked())((*(phys_enc)).hw_intf, (((((&raw mut (timing_params))) as *mut intf_timing_params)) as *const intf_timing_params), fmt, (*(info)).esync_enabled, avr_enabled);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((*(phys_enc)).hw_ctl)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_ctl)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_ctl)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
            sde_encoder_helper_update_intf_cfg(phys_enc);
        } else {
            if (((*((*(phys_enc)).hw_ctl)).ops).setup_intf_cfg).is_some() {
                (intf_cfg).intf = (*((*(phys_enc)).hw_intf)).idx;
                (intf_cfg).intf_mode_sel = (0 as u32);
                (intf_cfg).stream_sel = (0 as i32);
                (intf_cfg).mode_3d = sde_encoder_helper_get_3d_blend_mode(phys_enc);
                ((((*((*(phys_enc)).hw_ctl)).ops).setup_intf_cfg).unwrap_unchecked())((*(phys_enc)).hw_ctl, (((&raw mut (intf_cfg))) as *mut sde_hw_intf_cfg));
            }
        }
        spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
        if (((*((*((*(phys_enc)).hw_intf)).cap)).r#type) == ((((1 as i32)) as u32))) {
            programmable_fetch_config(phys_enc, (((((&raw mut (timing_params))) as *mut intf_timing_params)) as *const intf_timing_params));
        }
        if (((((sde_encoder_has_dpu_ctl_op_sync((*(phys_enc)).parent)) as i32)) != 0) && ((((sde_encoder_phys_has_role_master_dpu_master_intf(phys_enc)) as i32)) != 0)) {
            _sde_encoder_phys_flush_snapshot_setup(phys_enc, ((1 as i32)) != 0);
        }
    } // label: exit
    if !(sde_encoder_get_cesta_client((*(phys_enc)).parent)).is_null() {
        _sde_encoder_phys_vid_setup_panic_ctrl(phys_enc);
        if ((((((((*(phys_enc)).cont_splash_enabled) as i32)) != 0) && (!((*(phys_enc)).hw_ctl).is_null()))) && ((((*((*(phys_enc)).hw_ctl)).ops).update_bitmask).is_some())) {
            ((((*((*(phys_enc)).hw_ctl)).ops).update_bitmask).unwrap_unchecked())((*(phys_enc)).hw_ctl, (((7 as i32)) as u32), (*((*(phys_enc)).hw_intf)).idx, ((1 as i32)) != 0);
        }
    }
    if (((*(phys_enc)).parent_ops).get_qsync_fps).is_some() {
        ((((*(phys_enc)).parent_ops).get_qsync_fps).unwrap_unchecked())((*(phys_enc)).parent, (((&raw mut (qsync_min_fps))) as *mut u32), (*((*(phys_enc)).connector)).state, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector));
    }
    if (qsync_min_fps) != 0 {
        ((*(sde_enc)).mode_info).qsync_min_fps = qsync_min_fps;
        _sde_encoder_phys_vid_setup_avr(phys_enc, qsync_min_fps);
        _sde_encoder_phys_vid_avr_ctrl(phys_enc);
    }
}

// source line 745
unsafe extern "C" fn sde_encoder_phys_vid_setup_esync_engine(mut phys_enc: *mut sde_encoder_phys, mut exit_idle: bool) -> i32 {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut backup_params: *mut backup_esync_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut backup_esync_params);
    let mut cached_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut esync_params: intf_esync_params = core::mem::zeroed::<intf_esync_params>();
    let mut timing_params: intf_timing_params = core::mem::zeroed::<intf_timing_params>();
    let mut emsync_fps: u32 = 0 as u32;
    let mut avr_step_fps: u32 = 0 as u32;
    let mut vrefresh: u32 = 0 as u32;
    let mut hsync_period_cycles: u32 = 0 as u32;
    let mut x_: u16 = 0 as u16;
    let mut n_: i32 = 0 as i32;
    let mut d_: u32 = 0 as u32;
    let mut q: u16 = 0 as u16;
    let mut r: u16 = 0 as u16;
    let mut x___1: u32 = 0 as u32;
    let mut n___2: u32 = 0 as u32;
    let mut d___3: i32 = 0 as i32;
    let mut q__4: u32 = 0 as u32;
    let mut r__5: u32 = 0 as u32;
    let mut x___6: u16 = 0 as u16;
    let mut n___7: u32 = 0 as u32;
    let mut d___8: u32 = 0 as u32;
    let mut q__9: u16 = 0 as u16;
    let mut r__10: u16 = 0 as u16;
    let mut x___11: u32 = 0 as u32;
    let mut n___12: u32 = 0 as u32;
    let mut d___13: i32 = 0 as i32;
    let mut q__14: u32 = 0 as u32;
    let mut r__15: u32 = 0 as u32;
    let mut x___16: u16 = 0 as u16;
    let mut n___17: u32 = 0 as u32;
    let mut d___18: i32 = 0 as i32;
    let mut q__19: u16 = 0 as u16;
    let mut r__20: u16 = 0 as u16;
    '__lbl_exit: {
        vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
        sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        backup_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut backup_esync_params);
        cached_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
        esync_params = { let mut __init: intf_esync_params = core::mem::zeroed();
__init.avr_step_lines = (0 as u32);
__init };
        timing_params = (*(vid_enc)).timing_params;
        emsync_fps = (if ((*(info)).esync_emsync_fps) != 0 { (*(info)).esync_emsync_fps } else { (((1 as i32)) as u32) });
        if (!((*(info)).esync_enabled)) {
            break '__lbl_exit;
        }
        if (!((((*((*(phys_enc)).hw_intf)).ops).prepare_esync).is_some())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]esync enabled but hw functions not defined\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_setup_esync_engine\0".as_ptr()) as *const u8), (763 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(phys_enc)).prog_fetch_start) <= ((0 as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]esync enabled but programmable fetch <= 0\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_setup_esync_engine\0".as_ptr()) as *const u8), (768 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if exit_idle {
            backup_params = (((&raw mut (*(phys_enc)).backup_esync_params)) as *mut backup_esync_params);
            cached_mode = (((&raw mut (*(backup_params)).backup_mode)) as *mut drm_display_mode);
            avr_step_fps = (*(backup_params)).avr_step_fps;
            vrefresh = (*(backup_params)).vrefresh;
        } else {
            cached_mode = (((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode);
            avr_step_fps = ((*(sde_enc)).mode_info).avr_step_fps;
            vrefresh = (timing_params).vrefresh;
        }
        hsync_period_cycles = (((((((timing_params).hsync_pulse_width).wrapping_add((timing_params).h_back_porch))).wrapping_add((timing_params).width))).wrapping_add((timing_params).h_front_porch));
        (esync_params).avr_step_lines = { let mut x_: u16 = (*(cached_mode)).vtotal;
let mut n_: i32 = drm_mode_vrefresh(((cached_mode) as *const drm_display_mode));
let mut d_: u32 = avr_step_fps;
let mut q: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((((q) as i32)).wrapping_mul(n_))) as u32)).wrapping_add({ let __a: u32 = ((((((r) as i32)).wrapping_mul(n_))) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (esync_params).emsync_pulse_width = { let mut x___1: u32 = (*(info)).esync_emsync_milli_pulse_width;
let mut n___2: u32 = hsync_period_cycles;
let mut d___3: i32 = (1000 as i32);
let mut q__4: u32 = { let __a: u32 = x___1; let __b: u32 = ((d___3) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r__5: u32 = { let __a: u32 = x___1; let __b: u32 = ((d___3) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q__4).wrapping_mul(n___2))).wrapping_add({ let __a: u32 = ((r__5).wrapping_mul(n___2)); let __b: u32 = ((d___3) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (esync_params).emsync_period_lines = { let mut x___6: u16 = (*(cached_mode)).vtotal;
let mut n___7: u32 = vrefresh;
let mut d___8: u32 = emsync_fps;
let mut q__9: u16 = (({ let __a: u32 = ((x___6) as u32); let __b: u32 = d___8; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r__10: u16 = (({ let __a: u32 = ((x___6) as u32); let __b: u32 = d___8; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q__9) as u32)).wrapping_mul(n___7))).wrapping_add({ let __a: u32 = ((((r__10) as u32)).wrapping_mul(n___7)); let __b: u32 = d___8; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (esync_params).hsync_pulse_width = { let mut x___11: u32 = (*(info)).esync_hsync_milli_pulse_width;
let mut n___12: u32 = hsync_period_cycles;
let mut d___13: i32 = (1000 as i32);
let mut q__14: u32 = { let __a: u32 = x___11; let __b: u32 = ((d___13) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r__15: u32 = { let __a: u32 = x___11; let __b: u32 = ((d___13) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q__14).wrapping_mul(n___12))).wrapping_add({ let __a: u32 = ((r__15).wrapping_mul(n___12)); let __b: u32 = ((d___13) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (esync_params).hsync_period_cycles = hsync_period_cycles;
        (esync_params).skew = { let mut x___16: u16 = (*(cached_mode)).htotal;
let mut n___17: u32 = (*(info)).esync_milli_skew;
let mut d___18: i32 = (1000 as i32);
let mut q__19: u16 = (({ let __a: i32 = ((x___16) as i32); let __b: i32 = d___18; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r__20: u16 = (({ let __a: i32 = ((x___16) as i32); let __b: i32 = d___18; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q__19) as u32)).wrapping_mul(n___17))).wrapping_add({ let __a: u32 = ((((r__20) as u32)).wrapping_mul(n___17)); let __b: u32 = ((d___18) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (esync_params).prog_fetch_start = { let __a: u32 = (((((((*(cached_mode)).vtotal) as u32)).wrapping_sub((*(phys_enc)).prog_fetch_start))).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (esync_params).avr_step_lines; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        (esync_params).hw_fence_enabled = (*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable;
        (esync_params).align_backup = exit_idle;
        ((((*((*(phys_enc)).hw_intf)).ops).prepare_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (esync_params))) as *mut intf_esync_params));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_setup_esync_engine\0".as_ptr()) as *const u8), (812 as i32), (4 as i32), (((*(cached_mode)).vtotal) as i32), (esync_params).avr_step_lines, avr_step_fps, drm_mode_vrefresh(((cached_mode) as *const drm_display_mode)), (*(phys_enc)).prog_fetch_start, (3235823343 as u32));
    } // label: exit
    return (0 as i32);
    0 as i32
}

// source line 818
unsafe extern "C" fn sde_encoder_phys_vid_setup_backup_esync_engine(mut phys_enc: *mut sde_encoder_phys, mut align: bool) -> i32 {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut backup_params: *mut backup_esync_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut backup_esync_params);
    let mut esync_params: intf_esync_params = core::mem::zeroed::<intf_esync_params>();
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut hblank: u32 = 0 as u32;
    let mut active_compressed: u32 = 0 as u32;
    let mut hsync_period_cycles_pclk: u32 = 0 as u32;
    let mut hsync_period_cycles_osc: u32 = 0 as u32;
    let mut esync_freq: u64 = 0 as u64;
    let mut osc_freq: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut x_: u16 = 0 as u16;
    let mut n_: i32 = 0 as i32;
    let mut d_: u32 = 0 as u32;
    let mut q: u16 = 0 as u16;
    let mut r: u16 = 0 as u16;
    let mut x___1: u32 = 0 as u32;
    let mut n___2: u64 = 0 as u64;
    let mut d___3: u64 = 0 as u64;
    let mut q__4: u32 = 0 as u32;
    let mut r__5: u32 = 0 as u32;
    let mut x___6: u16 = 0 as u16;
    let mut n___7: u32 = 0 as u32;
    let mut d___8: u32 = 0 as u32;
    let mut q__9: u16 = 0 as u16;
    let mut r__10: u16 = 0 as u16;
    let mut x___11: u32 = 0 as u32;
    let mut n___12: u32 = 0 as u32;
    let mut d___13: i32 = 0 as i32;
    let mut q__14: u32 = 0 as u32;
    let mut r__15: u32 = 0 as u32;
    let mut x___16: u16 = 0 as u16;
    let mut n___17: u32 = 0 as u32;
    let mut d___18: u32 = 0 as u32;
    let mut q__19: u16 = 0 as u16;
    let mut r__20: u16 = 0 as u16;
    let mut x___21: u32 = 0 as u32;
    let mut n___22: u32 = 0 as u32;
    let mut d___23: i32 = 0 as i32;
    let mut q__24: u32 = 0 as u32;
    let mut r__25: u32 = 0 as u32;
    '__lbl_exit: {
        vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
        sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        conn = (*(phys_enc)).connector;
        info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        esync_params = { let mut __init: intf_esync_params = core::mem::zeroed();
__init.avr_step_lines = (0 as u32);
__init };
        if (!((*(info)).esync_enabled)) {
            break '__lbl_exit;
        }
        if (!((((*((*(phys_enc)).hw_intf)).ops).prepare_backup_esync).is_some())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]esync enabled but hw functions not defined\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_setup_backup_esync_engine\0".as_ptr()) as *const u8), (840 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_kms = (*(phys_enc)).sde_kms;
        if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms catalog\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_setup_backup_esync_engine\0".as_ptr()) as *const u8), (846 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        hblank = ((((((((*(phys_enc)).cached_mode).htotal) as i32)).wrapping_sub(((((*(phys_enc)).cached_mode).hdisplay) as i32)))) as u32);
        active_compressed = { let mut x_: u16 = ((*(phys_enc)).cached_mode).hdisplay;
let mut n_: i32 = (100 as i32);
let mut d_: u32 = (*(phys_enc)).comp_ratio;
let mut q: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((((q) as i32)).wrapping_mul(n_))) as u32)).wrapping_add({ let __a: u32 = ((((((r) as i32)).wrapping_mul(n_))) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        hsync_period_cycles_pclk = ((hblank).wrapping_add(active_compressed));
        backup_params = (((&raw mut (*(phys_enc)).backup_esync_params)) as *mut backup_esync_params);
        memset(((backup_params) as *mut core::ffi::c_void), (0 as i32), (128u64));
        rc = sde_connector_clk_get_rate_esync(conn, (*(phys_enc)).intf_idx, (((&raw mut (esync_freq))) as *mut u64));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid esync clock frequency, rc: %d\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_setup_backup_esync_engine\0".as_ptr()) as *const u8), (859 as i32), rc) };
        }
        osc_freq = (*((*(sde_kms)).catalog)).osc_clk_rate;
        hsync_period_cycles_osc = (({ let mut x___1: u32 = hsync_period_cycles_pclk;
let mut n___2: u64 = osc_freq;
let mut d___3: u64 = esync_freq;
let mut q__4: u32 = (({ let __a: u64 = ((x___1) as u64); let __b: u64 = d___3; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
let mut r__5: u32 = (({ let __a: u64 = ((x___1) as u64); let __b: u64 = d___3; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
((((((q__4) as u64)).wrapping_mul(n___2))).wrapping_add({ let __a: u64 = ((((r__5) as u64)).wrapping_mul(n___2)); let __b: u64 = d___3; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as u32);
        (esync_params).avr_step_lines = { let mut x___6: u16 = ((*(phys_enc)).cached_mode).vtotal;
let mut n___7: u32 = ((*(vid_enc)).timing_params).vrefresh;
let mut d___8: u32 = ((*(sde_enc)).mode_info).avr_step_fps;
let mut q__9: u16 = (({ let __a: u32 = ((x___6) as u32); let __b: u32 = d___8; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r__10: u16 = (({ let __a: u32 = ((x___6) as u32); let __b: u32 = d___8; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q__9) as u32)).wrapping_mul(n___7))).wrapping_add({ let __a: u32 = ((((r__10) as u32)).wrapping_mul(n___7)); let __b: u32 = d___8; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (esync_params).emsync_pulse_width = { let mut x___11: u32 = (*(info)).esync_emsync_milli_pulse_width;
let mut n___12: u32 = hsync_period_cycles_osc;
let mut d___13: i32 = (1000 as i32);
let mut q__14: u32 = { let __a: u32 = x___11; let __b: u32 = ((d___13) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r__15: u32 = { let __a: u32 = x___11; let __b: u32 = ((d___13) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q__14).wrapping_mul(n___12))).wrapping_add({ let __a: u32 = ((r__15).wrapping_mul(n___12)); let __b: u32 = ((d___13) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (esync_params).emsync_period_lines = { let mut x___16: u16 = ((*(phys_enc)).cached_mode).vtotal;
let mut n___17: u32 = ((*(vid_enc)).timing_params).vrefresh;
let mut d___18: u32 = (*(info)).esync_emsync_fps;
let mut q__19: u16 = (({ let __a: u32 = ((x___16) as u32); let __b: u32 = d___18; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r__20: u16 = (({ let __a: u32 = ((x___16) as u32); let __b: u32 = d___18; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q__19) as u32)).wrapping_mul(n___17))).wrapping_add({ let __a: u32 = ((((r__20) as u32)).wrapping_mul(n___17)); let __b: u32 = d___18; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (esync_params).hsync_pulse_width = { let mut x___21: u32 = (*(info)).esync_hsync_milli_pulse_width;
let mut n___22: u32 = hsync_period_cycles_osc;
let mut d___23: i32 = (1000 as i32);
let mut q__24: u32 = { let __a: u32 = x___21; let __b: u32 = ((d___23) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r__25: u32 = { let __a: u32 = x___21; let __b: u32 = ((d___23) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q__24).wrapping_mul(n___22))).wrapping_add({ let __a: u32 = ((r__25).wrapping_mul(n___22)); let __b: u32 = ((d___23) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (esync_params).hsync_period_cycles = hsync_period_cycles_osc;
        (esync_params).align_backup = align;
        ((((*((*(phys_enc)).hw_intf)).ops).prepare_backup_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (esync_params))) as *mut intf_esync_params));
        memcpy((((((&raw mut (*(backup_params)).backup_mode)) as *mut drm_display_mode)) as *mut core::ffi::c_void), (((((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode)) as *const core::ffi::c_void), (120u64));
        (*(backup_params)).vrefresh = ((*(vid_enc)).timing_params).vrefresh;
        (*(backup_params)).avr_step_fps = ((*(sde_enc)).mode_info).avr_step_fps;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_setup_backup_esync_engine\0".as_ptr()) as *const u8), (884 as i32), (4 as i32), ((((*(backup_params)).backup_mode).htotal) as i32), ((((*(backup_params)).backup_mode).vtotal) as i32), (*(backup_params)).avr_step_fps, (3235823343 as u32));
    } // label: exit
    return (0 as i32);
    0 as i32
}

// source line 889
unsafe extern "C" fn sde_encoder_phys_vid_connect_te(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_intf).is_null()))))) || ((!(!((*(phys_enc)).parent).is_null())))) {
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!((((*(sde_enc)).disp_info).vrr_caps).vrr_support)) {
        return;
    }
    if (((*((*(phys_enc)).hw_intf)).ops).connect_external_te).is_some() {
        ((((*((*(phys_enc)).hw_intf)).ops).connect_external_te).unwrap_unchecked())((*(phys_enc)).hw_intf, enable);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_connect_te\0".as_ptr()) as *const u8), (904 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), (3235823343 as u32));
}

// source line 907
unsafe extern "C" fn sde_encoder_phys_vid_setup_vsync_source(mut phys_enc: *mut sde_encoder_phys, mut vsync_source: u32, mut disp_info: *mut msm_display_info) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_intf).is_null()))))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*(phys_enc)).connector).is_null())))) {
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!(sde_enc).is_null()))) || ((!((((*(sde_enc)).disp_info).vrr_caps).vrr_support)))) {
        return;
    }
    sde_conn = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if ((((((((*(disp_info)).is_te_using_watchdog_timer) as i32)) != 0) || (((((*(sde_conn)).panel_dead) as i32)) != 0))) && ((((*((*(phys_enc)).hw_intf)).ops).setup_vsync_source).is_some())) {
        vsync_source = (((15 as i32)) as u32);
        ((((*((*(phys_enc)).hw_intf)).ops).setup_vsync_source).unwrap_unchecked())((*(phys_enc)).hw_intf, ((*(sde_enc)).mode_info).frame_rate);
    } else {
        sde_encoder_helper_vsync_config(phys_enc, vsync_source);
    }
    if (((*((*(phys_enc)).hw_intf)).ops).vsync_sel).is_some() {
        ((((*((*(phys_enc)).hw_intf)).ops).vsync_sel).unwrap_unchecked())((*(phys_enc)).hw_intf, vsync_source);
    }
}

// source line 937
unsafe extern "C" fn sde_encoder_restore_state(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut ddev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut ctx: drm_modeset_acquire_ctx = core::mem::zeroed::<drm_modeset_acquire_ctx>();
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
                drm_enc = (((&raw mut (*(sde_enc)).base)) as *mut drm_encoder);
                sde_kms = sde_encoder_get_kms(drm_enc);
                ddev = (*(sde_kms)).dev;
                if (((!(!(ddev).is_null()))) || ((!(!((if ((!(ddev).is_null()) && (!((*(ddev)).dev_private).is_null())) { (*((((*(ddev)).dev_private) as *mut msm_drm_private))).kms } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms) })).is_null())))) {
                    return;
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_restore_state\0".as_ptr()) as *const u8), (954 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
                if ((((*(sde_enc)).vrr_info).current_state) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]No Stored state to restore\n\0".as_ptr()) as *const u8), ((b"sde_encoder_restore_state\0".as_ptr()) as *const u8), (956 as i32)) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_restore_state\0".as_ptr()) as *const u8), (957 as i32), ((-1i128) as i32), (60333 as i32), (3235823343 as u32));
                }
                if !(((*(sde_enc)).vrr_info).current_state).is_null() {
                    drm_mode_config_reset(ddev);
                }
                drm_modeset_acquire_init((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx), (0 as u32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = drm_modeset_lock_all_ctx(ddev, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                if ((ret) == (((35 as i32)).wrapping_neg())) {
                    drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                    __kforge_lbl = 1; continue '__kforge_sm;
                } else {
                    if ({ let mut __ret_warn_on: i32 = (((!((!((ret) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_13();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                if !(((*(sde_enc)).vrr_info).current_state).is_null() {
                    (*(((*(sde_enc)).vrr_info).current_state)).acquire_ctx = (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx);
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                            ret = drm_atomic_helper_commit_duplicated_state(((*(sde_enc)).vrr_info).current_state, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                            { {
}
_printk(((b"\x013[drm:%s:%d] duplicate commit return value : %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_restore_state\0".as_ptr()) as *const u8), (978 as i32), ret) };
                            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_restore_state\0".as_ptr()) as *const u8), (979 as i32), ((-1i128) as i32), ret, (3235823343 as u32));
                            if ((ret) != (((35 as i32)).wrapping_neg())) {
                                break '__kf_loop_1;
                            }
                            drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                        }
                    }
                    if ((ret) < ((0 as i32))) {
                        __drm_err(((b"failed to restore state, %d\n\0".as_ptr()) as *const u8), ret);
                    }
                    drm_atomic_commit_put(((*(sde_enc)).vrr_info).current_state);
                    ((*(sde_enc)).vrr_info).current_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: end
            2 => {
                drm_modeset_drop_locks((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                drm_modeset_acquire_fini((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 995
unsafe extern "C" fn sde_encoder_store_state(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut ctx: drm_modeset_acquire_ctx = core::mem::zeroed::<drm_modeset_acquire_ctx>();
    let mut ret: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
                drm_enc = (((&raw mut (*(sde_enc)).base)) as *mut drm_encoder);
                sde_kms = sde_encoder_get_kms(drm_enc);
                dev = (*(sde_kms)).dev;
                drm_modeset_acquire_init((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx), (0 as u32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = drm_modeset_lock_all_ctx(dev, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                if (ret) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(!(((*(sde_enc)).vrr_info).current_state).is_null())) {
                    ((*(sde_enc)).vrr_info).current_state = drm_atomic_helper_duplicate_state(dev, (((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_store_state\0".as_ptr()) as *const u8), (1018 as i32), ((-1i128) as i32), ((*(sde_enc)).vrr_info).current_state, (3235823343 as u32));
                    __kforge_lbl = 2; continue '__kforge_sm;
                    if IS_ERR_OR_NULL(((((*(sde_enc)).vrr_info).current_state) as *const core::ffi::c_void)) {
                        if !((*(sde_kms)).suspend_state).is_null() {
                            drm_atomic_commit_put((*(sde_kms)).suspend_state);
                            (*(sde_kms)).suspend_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: end
            2 => {
                if ((ret) == (((35 as i32)).wrapping_neg())) {
                    drm_modeset_backoff((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                drm_modeset_drop_locks((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                drm_modeset_acquire_fini((((&raw mut (ctx))) as *mut drm_modeset_acquire_ctx));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1039
unsafe extern "C" fn sde_encoder_phys_vid_freq_step(mut phys_enc: *mut sde_encoder_phys, mut commit_in_progress: i32) -> u32 {
    let mut fps: u32 = 0 as u32;
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut config: *mut msm_debugfs_freq_pattern = ((*(sde_enc)).vrr_info).debugfs_freq_pattern;
    fps = (*((*(config)).freq_stepping_seq).wrapping_offset(((*(config)).index) as isize));
    if (commit_in_progress) != 0 {
        (*(config)).index = (0 as u32);
        fps = (*((*(config)).freq_stepping_seq).wrapping_offset(((*(config)).index) as isize));
        { let __lp = ((&raw mut (*(config)).index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if (((*(config)).index) < ((*(config)).length)) {
            fps = (*((*(config)).freq_stepping_seq).wrapping_offset(((*(config)).index) as isize));
            { let __lp = ((&raw mut (*(config)).index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((*(config)).index) >= ((*(config)).length)) {
                fps = ((*(sde_enc)).mode_info).qsync_min_fps;
            }
        }
    }
    return fps;
}

// source line 1070
unsafe extern "C" fn sde_encoder_phys_wd_config(mut phys_enc: *mut sde_encoder_phys, mut commit_in_progress: i32) {
    let mut frame_rate: u32 = 0 as u32;
    let mut nominal_fps: u32 = 0 as u32;
    let mut min_fps: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!((((*(sde_enc)).disp_info).vrr_caps).arp_support)) {
        return;
    }
    nominal_fps = ((*(sde_enc)).mode_info).frame_rate;
    min_fps = ((*(sde_enc)).mode_info).qsync_min_fps;
    frame_rate = (((1 as i32)) as u32);
    if (((((*(sde_enc)).vrr_info).sim_arp_panel_mode).mode) == ((0 as u32))) {
        frame_rate = (({ let mut x_: i64 = (1000000 as i64);
let mut n_: i32 = (1 as i32);
let mut d_: u32 = ((((*(sde_enc)).vrr_info).debugfs_arp_te_in_ms).wrapping_mul((((1000 as i32)) as u32)));
let mut q: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as i64)))).wrapping_add({ let __a: i64 = ((r).wrapping_mul(((n_) as i64))); let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) }) as u32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wd_config\0".as_ptr()) as *const u8), (1085 as i32), (2 as i32), frame_rate, min_fps, (3235823343 as u32));
        frame_rate = (if ((frame_rate) > (min_fps)) { frame_rate } else { (((1 as i32)) as u32) });
    }
    if (((((*(sde_enc)).vrr_info).sim_arp_panel_mode).mode) == ((((1 as i32)) as u32))) {
        get_random_bytes((((((&raw mut (i))) as *mut u32)) as *mut core::ffi::c_void), (4u64));
        frame_rate = (({ let __a: u32 = i; let __b: u32 = ((((nominal_fps).wrapping_sub(min_fps))).wrapping_add((((1 as i32)) as u32))); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }).wrapping_add(min_fps));
    }
    if (((((*(sde_enc)).vrr_info).sim_arp_panel_mode).mode) == ((((2 as i32)) as u32))) {
        if (((*(((*(sde_enc)).vrr_info).debugfs_freq_pattern)).length) == ((0 as u32))) {
            return;
        }
        frame_rate = sde_encoder_phys_vid_freq_step(phys_enc, commit_in_progress);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_wd_config\0".as_ptr()) as *const u8), (1100 as i32), (2 as i32), (((*(sde_enc)).vrr_info).sim_arp_panel_mode).mode, frame_rate, ((*(sde_enc)).vrr_info).debugfs_arp_te_in_ms, (3235823343 as u32));
    ((((*(phys_enc)).ops).control_te).unwrap_unchecked())(phys_enc, ((0 as i32)) != 0);
    ((((*((*(phys_enc)).hw_intf)).ops).setup_vsync_source).unwrap_unchecked())((*(phys_enc)).hw_intf, frame_rate);
    ((((*((*(phys_enc)).hw_intf)).ops).vsync_sel).unwrap_unchecked())((*(phys_enc)).hw_intf, (((15 as i32)) as u32));
    ((((*(phys_enc)).ops).control_te).unwrap_unchecked())(phys_enc, ((1 as i32)) != 0);
}

// source line 1107
unsafe extern "C" fn sde_encoder_phys_vid_arp_transition_timer_cb(mut timer: *mut hrtimer) -> u32 {
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = { {
}
(((((((timer) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_vrr_cfg) };
    let mut phys_enc: *mut sde_encoder_phys = { {
}
(((((((vrr_cfg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2360 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys) };
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut disp_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_arp_transition_timer_cb\0".as_ptr()) as *const u8), (1118 as i32), (((!(!(phys_enc).is_null()))) as i32)) };
        return (0 as u32);
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    r#priv = (((*((*((*(phys_enc)).parent)).dev)).dev_private) as *mut msm_drm_private);
    disp_thread = (((((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset(((*((*(sde_enc)).crtc)).index) as isize))) as *mut msm_drm_thread);
    if (((((*(vrr_cfg)).arp_transition_state) as i32)) == ((1 as i32))) {
        (*(vrr_cfg)).arp_transition_state = (((2 as i32)) as u16);
        sde_encoder_store_state(phys_enc);
        sde_connector_update_cmd((*(phys_enc)).connector, (134217728 as u64), ((0 as i32)) != 0);
    }
    if (((((*(vrr_cfg)).arp_transition_state) as i32)) == ((3 as i32))) {
        (*(vrr_cfg)).arp_transition_state = (((4 as i32)) as u16);
        kthread_queue_work((((&raw mut (*(disp_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).self_refresh_work)) as *mut kthread_work));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_arp_transition_timer_cb\0".as_ptr()) as *const u8), (1137 as i32), (2 as i32), (1 as i32), (3235823343 as u32));
    return (0 as u32);
}

// source line 1142
unsafe extern "C" fn sde_encoder_phys_vid_freq_step_callback(mut timer: *mut hrtimer) -> u32 {
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = { {
}
(((((((timer) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_vrr_cfg) };
    let mut phys_enc: *mut sde_encoder_phys = { {
}
(((((((vrr_cfg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2360 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys) };
    let mut avr_mode: u32 = (0 as u32);
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_freq_step_callback\0".as_ptr()) as *const u8), (1153 as i32), (((!(!(phys_enc).is_null()))) as i32)) };
        return (0 as u32);
    }
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    if (!(!(vid_enc).is_null())) {
        return (0 as u32);
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((*(sde_enc)).disp_info).vrr_caps).arp_support {
        if (*(vrr_cfg)).arp_mode_hw_te {
            if (((((*(vrr_cfg)).arp_transition_state) as i32)) == ((4 as i32))) {
                (*(vrr_cfg)).arp_transition_state = (((3 as i32)) as u16);
                sde_encoder_restore_state(phys_enc);
            }
        } else {
            if (*(vrr_cfg)).arp_mode_sw_timer_mode {
                avr_mode = (if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
                if (((avr_mode) != 0) && ((((*(((*(vid_enc)).base).hw_intf)).ops).avr_trigger).is_some())) {
                    ((((*(((*(vid_enc)).base).hw_intf)).ops).avr_trigger).unwrap_unchecked())(((*(vid_enc)).base).hw_intf);
                }
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_freq_step_callback\0".as_ptr()) as *const u8), (1177 as i32), (2 as i32), (((((*(sde_enc)).disp_info).vrr_caps).arp_support) as i32), (((*(vrr_cfg)).arp_mode_hw_te) as i32), (3235823343 as u32));
    return (0 as u32);
}

// source line 1181
unsafe extern "C" fn sde_encoder_phys_vid_get_intf_ts(mut phys_enc: *mut sde_encoder_phys, mut intf_ts: *mut intf_timestamps) {
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut diff_emsync_vsync: u64 = (0 as u64);
    let mut diff_emsync_vsync_ns: u64 = (0 as u64);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    hw_intf = (*(phys_enc)).hw_intf;
    if (((*(hw_intf)).ops).get_vsync_timestamp).is_some() {
        (*(intf_ts)).mdp_vsync_counter = ((((*(hw_intf)).ops).get_vsync_timestamp).unwrap_unchecked())(hw_intf, ((1 as i32)) != 0);
    }
    if (((*(hw_intf)).ops).get_panel_vsync_timestamp).is_some() {
        (*(intf_ts)).panel_vsync_counter = ((((*(hw_intf)).ops).get_panel_vsync_timestamp).unwrap_unchecked())(hw_intf);
    }
    if (((*(hw_intf)).ops).get_esync_timestamp).is_some() {
        (*(intf_ts)).esync_counter = ((((*(hw_intf)).ops).get_esync_timestamp).unwrap_unchecked())(hw_intf);
    }
    if (((*(hw_intf)).ops).get_status).is_some() {
        ((((*(hw_intf)).ops).get_status).unwrap_unchecked())(hw_intf, (((&raw mut (intf_status))) as *mut intf_status));
    }
    if (((*(sde_enc)).disp_info).vrr_caps).video_psr_support {
        if (((*(intf_ts)).panel_vsync_counter) > ((*(intf_ts)).esync_counter)) {
            diff_emsync_vsync = (((*(intf_ts)).panel_vsync_counter).wrapping_sub((*(intf_ts)).esync_counter));
            diff_emsync_vsync_ns = { let __a: u64 = ((((((((diff_emsync_vsync).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((10 as i32)) as u64)))).wrapping_add((((192 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (((192 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_get_intf_ts\0".as_ptr()) as *const u8), (1220 as i32), (4 as i32), (intf_status).frame_count, (intf_status).line_count, (*(intf_ts)).esync_ts_ctrl, (((*(intf_ts)).mdp_vsync_counter) >> (((32 as i32)) as u32)), (*(intf_ts)).mdp_vsync_counter, (((*(intf_ts)).panel_vsync_counter) >> (((32 as i32)) as u32)), (*(intf_ts)).panel_vsync_counter, (((*(intf_ts)).esync_counter) >> (((32 as i32)) as u32)), (*(intf_ts)).esync_counter, diff_emsync_vsync_ns, (if ((diff_emsync_vsync_ns) > ((((100 as i32)) as u64))) { (60333 as i32) } else { (0 as i32) }), (3235823343 as u32));
        if ((diff_emsync_vsync_ns) > ((((100 as i32)) as u64))) {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"mipidata and esync not modulated ts: %llu %llu %llu %llu\n\0".as_ptr()) as *const u8), (*(intf_ts)).mdp_vsync_counter, (*(intf_ts)).panel_vsync_counter, (*(intf_ts)).esync_counter, diff_emsync_vsync_ns);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1229
unsafe extern "C" fn sde_encoder_phys_vid_esync_vsync_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    let mut intf_ts: intf_timestamps = { let mut __init: intf_timestamps = core::mem::zeroed();
__init.panel_vsync_counter = (0 as u64);
__init };
    if (!(!(phys_enc).is_null())) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"esync_vsync_irq\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(phys_enc)).parent_ops).handle_empulse_virt).is_some() {
        ((((*(phys_enc)).parent_ops).handle_empulse_virt).unwrap_unchecked())((*(phys_enc)).parent, phys_enc);
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_encoder_phys_vid_get_intf_ts(phys_enc, (((&raw mut (intf_ts))) as *mut intf_timestamps));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_esync_vsync_irq\0".as_ptr()) as *const u8), (1253 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), irq_idx, (((intf_ts).mdp_vsync_counter) >> (((32 as i32)) as u32)), (intf_ts).mdp_vsync_counter, (((intf_ts).panel_vsync_counter) >> (((32 as i32)) as u32)), (intf_ts).panel_vsync_counter, (((intf_ts).esync_counter) >> (((32 as i32)) as u32)), (intf_ts).esync_counter, (intf_status).esync_vsync_counter, (intf_status).esync_emsync_counter, atomic_read((((((&raw mut (*(phys_enc)).pending_esync_vsync_cnt)) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
    if atomic_add_unless((((&raw mut (*(phys_enc)).pending_esync_vsync_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32)) {
        __wake_up((((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"esync_vsync_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 1261
unsafe extern "C" fn sde_encoder_phys_vid_vblank_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut intf_status: intf_status = core::mem::zeroed::<intf_status>();
    let mut scc_status: sde_cesta_scc_status = core::mem::zeroed::<sde_cesta_scc_status>();
    let mut cesta_client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    let mut lock_flags: u64 = 0 as u64;
    let mut flush_register: u32 = 0 as u32;
    let mut reset_status: u32 = 0 as u32;
    let mut new_cnt: i32 = 0 as i32;
    let mut old_cnt: i32 = 0 as i32;
    let mut event: u32 = 0 as u32;
    let mut pend_ret_fence_cnt: i32 = 0 as i32;
    let mut fence_ready: u32 = 0 as u32;
    '__lbl_not_flushed: {
        phys_enc = ((arg) as *mut sde_encoder_phys);
        intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
        scc_status = { let mut __init: sde_cesta_scc_status = core::mem::zeroed();
__init.frame_region = (0 as u32);
__init };
        flush_register = (((!((0 as i32)))) as u32);
        reset_status = (0 as u32);
        new_cnt = ((1 as i32)).wrapping_neg();
        old_cnt = ((1 as i32)).wrapping_neg();
        event = (0 as u32);
        pend_ret_fence_cnt = (0 as i32);
        fence_ready = ((((1 as i32)).wrapping_neg()) as u32);
        if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null())))) {
            return;
        }
        cesta_client = sde_encoder_get_cesta_client((*(phys_enc)).parent);
        hw_ctl = (*(phys_enc)).hw_ctl;
        if (!(!(hw_ctl).is_null())) {
            return;
        }
        mi_sde_encoder_save_vsync_info(phys_enc);
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"vblank_irq\0".as_ptr()) as *const u8), (0 as i32));
        {
            {
                (1 as i32);
                lock_flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
            }
            {
            }
            {
            }
        }
        old_cnt = atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t));
        if (((*(hw_ctl)).ops).get_flush_register).is_some() {
            flush_register = ((((*(hw_ctl)).ops).get_flush_register).unwrap_unchecked())(hw_ctl);
        }
        if (flush_register) != 0 {
            break '__lbl_not_flushed;
        }
        new_cnt = ((atomic_add_unless((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32);
        pend_ret_fence_cnt = atomic_read((((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t)) as *const atomic_t));
        if (((((sde_encoder_phys_vid_is_master(phys_enc)) as i32)) != 0) && ((((atomic_add_unless((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32)) != 0)) {
            event = (((25 as u64)) as u32);
        }
    } // label: not_flushed
    if (((*(hw_ctl)).ops).get_reset).is_some() {
        reset_status = ((((*(hw_ctl)).ops).get_reset).unwrap_unchecked())(hw_ctl);
    }
    spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
    if (((event) != 0) && ((((*(phys_enc)).parent_ops).handle_frame_done).is_some())) {
        ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, event);
    }
    if (((*(phys_enc)).parent_ops).handle_vblank_virt).is_some() {
        ((((*(phys_enc)).parent_ops).handle_vblank_virt).unwrap_unchecked())((*(phys_enc)).parent, phys_enc);
    }
    if (((*((*(phys_enc)).hw_intf)).ops).get_status).is_some() {
        ((((*((*(phys_enc)).hw_intf)).ops).get_status).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (intf_status))) as *mut intf_status));
    }
    if (((flush_register) != 0) && ((((*(hw_ctl)).ops).get_hw_fence_status).is_some())) {
        fence_ready = ((((((*(hw_ctl)).ops).get_hw_fence_status).unwrap_unchecked())(hw_ctl)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_vblank_irq\0".as_ptr()) as *const u8), (1342 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), old_cnt, atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), (if (reset_status) != 0 { (60333 as i32) } else { (0 as i32) }), flush_register, event, atomic_read((((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t)) as *const atomic_t)), (intf_status).frame_count, (intf_status).line_count, fence_ready, (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
    if !(cesta_client).is_null() {
        sde_cesta_get_status(cesta_client, (((&raw mut (scc_status))) as *mut sde_cesta_scc_status));
    }
    sde_encoder_phys_wd_config(phys_enc, old_cnt);
    sde_encoder_handle_frequency_stepping(phys_enc, ((old_cnt) as u32));
    __wake_up((((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"vblank_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 1355
unsafe extern "C" fn sde_encoder_phys_vid_te_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut qsync_mode: u32 = 0 as u32;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null())))) {
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    drm_conn = (*((*(sde_enc)).cur_master)).connector;
    qsync_mode = (((if ((!((*(drm_conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((34 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_te_irq\0".as_ptr()) as *const u8), (1371 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), irq_idx, qsync_mode, (((((*(sde_enc)).disp_info).vrr_caps).arp_support) as i32), (((*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable) as i32), (3235823343 as u32));
    if (((((qsync_mode) != 0) && (((((((*(sde_enc)).disp_info).vrr_caps).arp_support) as i32)) != 0))) && ((!((*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable)))) {
        vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
        ((((*(((*(vid_enc)).base).hw_intf)).ops).avr_trigger).unwrap_unchecked())(((*(vid_enc)).base).hw_intf);
    }
}

// source line 1380
unsafe extern "C" fn sde_encoder_phys_vid_wb_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_wb_irq\0".as_ptr()) as *const u8), (1387 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), irq_idx, (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"WD irq!\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
}

// source line 1391
unsafe extern "C" fn sde_encoder_phys_vid_underrun_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    if (((*(phys_enc)).parent_ops).handle_underrun_virt).is_some() {
        ((((*(phys_enc)).parent_ops).handle_underrun_virt).unwrap_unchecked())((*(phys_enc)).parent, phys_enc);
    }
}

// source line 1403
unsafe extern "C" fn sde_encoder_phys_vid_esync_emsync_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    let mut intf_ts: intf_timestamps = { let mut __init: intf_timestamps = core::mem::zeroed();
__init.panel_vsync_counter = (0 as u64);
__init };
    if (!(!(phys_enc).is_null())) {
        return;
    }
    if (((*(phys_enc)).parent_ops).handle_empulse_virt).is_some() {
        ((((*(phys_enc)).parent_ops).handle_empulse_virt).unwrap_unchecked())((*(phys_enc)).parent, phys_enc);
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_encoder_phys_vid_get_intf_ts(phys_enc, (((&raw mut (intf_ts))) as *mut intf_timestamps));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_esync_emsync_irq\0".as_ptr()) as *const u8), (1424 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), irq_idx, (((intf_ts).mdp_vsync_counter) >> (((32 as i32)) as u32)), (intf_ts).mdp_vsync_counter, (((intf_ts).panel_vsync_counter) >> (((32 as i32)) as u32)), (intf_ts).panel_vsync_counter, (((intf_ts).esync_counter) >> (((32 as i32)) as u32)), (intf_ts).esync_counter, (intf_status).esync_vsync_counter, (intf_status).esync_emsync_counter, (3235823343 as u32));
}

// source line 1427
unsafe extern "C" fn sde_encoder_phys_vid_esync_backup_sim(mut timer: *mut hrtimer) -> u32 {
    let mut phys_enc: *mut sde_encoder_phys = { {
}
(((((((timer) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((920 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys) };
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    if (!(!(sde_enc).is_null())) {
        return (0 as u32);
    }
    if (((*(phys_enc)).parent_ops).handle_empulse_virt).is_some() {
        ((((*(phys_enc)).parent_ops).handle_empulse_virt).unwrap_unchecked())((*(phys_enc)).parent, phys_enc);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_esync_backup_sim\0".as_ptr()) as *const u8), (1440 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (8738 as i32), (3235823343 as u32));
    info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    hrtimer_forward_now(timer, ns_to_ktime((({ let __a: i64 = (((((1000000000 as i64)).wrapping_add((((*(info)).esync_emsync_fps) as i64)))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = (((*(info)).esync_emsync_fps) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)));
    return (((1 as i32)) as u32);
}

// source line 1447
unsafe extern "C" fn _sde_encoder_phys_vid_setup_irq_hw_idx(mut phys_enc: *mut sde_encoder_phys) {
    let mut irq: *mut sde_encoder_irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_encoder_irq);
    if (((*(irq)).irq_idx) < ((0 as i32))) {
        (*(irq)).hw_idx = (((*(phys_enc)).intf_idx) as i32);
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((2 as i32)) as isize))) as *mut sde_encoder_irq);
    if (((*(irq)).irq_idx) < ((0 as i32))) {
        (*(irq)).hw_idx = (((*(phys_enc)).intf_idx) as i32);
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((3 as i32)) as isize))) as *mut sde_encoder_irq);
    if (((*(irq)).irq_idx) < ((0 as i32))) {
        (*(irq)).hw_idx = (((*(phys_enc)).intf_idx) as i32);
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((22 as i32)) as isize))) as *mut sde_encoder_irq);
    if (((*(irq)).irq_idx) < ((0 as i32))) {
        (*(irq)).hw_idx = (((*(phys_enc)).intf_idx) as i32);
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((4 as i32)) as isize))) as *mut sde_encoder_irq);
    if (((*(irq)).irq_idx) < ((0 as i32))) {
        (*(irq)).hw_idx = (((*(phys_enc)).intf_idx) as i32);
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((5 as i32)) as isize))) as *mut sde_encoder_irq);
    if (((*(irq)).irq_idx) < ((0 as i32))) {
        (*(irq)).hw_idx = (((*(phys_enc)).intf_idx) as i32);
    }
}

// source line 1483
unsafe extern "C" fn sde_encoder_phys_vid_cont_splash_mode_set(mut phys_enc: *mut sde_encoder_phys, mut adj_mode: *mut drm_display_mode) {
    if (((!(!(phys_enc).is_null()))) || ((!(!(adj_mode).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_cont_splash_mode_set\0".as_ptr()) as *const u8), (1488 as i32)) };
        return;
    }
    (*(phys_enc)).cached_mode = (*(adj_mode));
    (*(phys_enc)).enable_state = (((4 as i32)) as u32);
    _sde_encoder_phys_vid_setup_irq_hw_idx(phys_enc);
    (*(phys_enc)).kickoff_timeout_ms = sde_encoder_helper_get_kickoff_timeout_ms((*(phys_enc)).parent);
}

// source line 1502
unsafe extern "C" fn sde_encoder_phys_vid_mode_set(mut phys_enc: *mut sde_encoder_phys, mut mode: *mut drm_display_mode, mut adj_mode: *mut drm_display_mode, mut reinit_mixers: *mut bool) {
    let mut rm: *mut sde_rm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rm);
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut i: i32 = 0 as i32;
    let mut instance: i32 = 0 as i32;
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).sde_kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder/kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_mode_set\0".as_ptr()) as *const u8), (1513 as i32)) };
        return;
    }
    rm = (((&raw mut (*((*(phys_enc)).sde_kms)).rm)) as *mut sde_rm);
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    if !(adj_mode).is_null() {
        (*(phys_enc)).cached_mode = (*(adj_mode));
        drm_mode_debug_printmodeline(((adj_mode) as *const drm_display_mode));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d caching mode:\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
    }
    instance = (if (((*(phys_enc)).split_role) == ((((3 as i32)) as u32))) { (1 as i32) } else { (0 as i32) });
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), ((*((*(phys_enc)).parent)).base).id, (((5 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (instance))) { break '__kf_loop_1; }
            if sde_rm_get_hw(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter)) {
                if ((!((*(phys_enc)).hw_ctl).is_null()) && ((((*(phys_enc)).hw_ctl) != (to_sde_hw_ctl((iter).hw))))) {
                    (*(reinit_mixers)) = ((1 as i32)) != 0;
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_mode_set\0".as_ptr()) as *const u8), (1535 as i32), ((-1i128) as i32), (*((*(phys_enc)).hw_ctl)).idx, (*(to_sde_hw_ctl((iter).hw))).idx, (3235823343 as u32));
                }
                (*(phys_enc)).hw_ctl = to_sde_hw_ctl((iter).hw);
            }
        }
    }
    if IS_ERR_OR_NULL((((*(phys_enc)).hw_ctl) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d failed to init ctl, %ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_mode_set\0".as_ptr()) as *const u8), (1542 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err((((*(phys_enc)).hw_ctl) as *const core::ffi::c_void))) };
        (*(phys_enc)).hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
        return;
    }
    sde_rm_init_hw_iter((((&raw mut (iter))) as *mut sde_rm_hw_iter), ((*((*(phys_enc)).parent)).base).id, (((8 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= (instance))) { break '__kf_loop_2; }
            if sde_rm_get_hw(rm, (((&raw mut (iter))) as *mut sde_rm_hw_iter)) {
                (*(phys_enc)).hw_intf = to_sde_hw_intf((iter).hw);
            }
        }
    }
    if IS_ERR_OR_NULL((((*(phys_enc)).hw_intf) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d failed to init intf: %ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_mode_set\0".as_ptr()) as *const u8), (1555 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err((((*(phys_enc)).hw_intf) as *const core::ffi::c_void))) };
        (*(phys_enc)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
        return;
    }
    _sde_encoder_phys_vid_setup_irq_hw_idx(phys_enc);
    (*(phys_enc)).kickoff_timeout_ms = sde_encoder_helper_get_kickoff_timeout_ms((*(phys_enc)).parent);
}

// source line 1566
unsafe extern "C" fn sde_encoder_phys_vid_control_vblank_irq(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut refcount: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        if (!(!(phys_enc).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_control_vblank_irq\0".as_ptr()) as *const u8), (1576 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((*(phys_enc)).vblank_ctl_lock);
        refcount = atomic_read((((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t)) as *const atomic_t));
        vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
        sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        if (!(sde_encoder_phys_vid_is_master(phys_enc))) {
            break '__lbl_end;
        }
        if (((!(enable))) && (((refcount) == ((0 as i32))))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d [%pS] enable=%d/%d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), core::ptr::null_mut::<core::ffi::c_void>(), ((enable) as i32), atomic_read((((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t)) as *const atomic_t)));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_control_vblank_irq\0".as_ptr()) as *const u8), (1600 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), atomic_read((((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
        if (((((enable) as i32)) != 0) && (((atomic_inc_return((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t))) == ((1 as i32))))) {
            ret = sde_encoder_helper_register_irq(phys_enc, (0 as u32));
            if (ret) != 0 {
                atomic_dec_return((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t));
            }
            if ((!(sde_enc).is_null()) && (((((((*(sde_enc)).disp_info).vrr_caps).vrr_support) as i32)) != 0)) {
                sde_encoder_helper_register_irq(phys_enc, (((22 as i32)) as u32));
                sde_encoder_helper_register_irq(phys_enc, (((3 as i32)) as u32));
            }
        } else {
            if (((!(enable))) && (((atomic_dec_return((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t))) == ((0 as i32))))) {
                ret = sde_encoder_helper_unregister_irq(phys_enc, (0 as u32));
                if (ret) != 0 {
                    atomic_inc_return((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t));
                }
                if ((!(sde_enc).is_null()) && (((((((*(sde_enc)).disp_info).vrr_caps).vrr_support) as i32)) != 0)) {
                    sde_encoder_helper_unregister_irq(phys_enc, (((22 as i32)) as u32));
                    sde_encoder_helper_unregister_irq(phys_enc, (((3 as i32)) as u32));
                }
            }
        }
    } // label: end
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d control vblank irq error %d, enable %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_control_vblank_irq\0".as_ptr()) as *const u8), (1625 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret, ((enable) as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_control_vblank_irq\0".as_ptr()) as *const u8), (1628 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), ((enable) as i32), refcount, (60333 as i32), (3235823343 as u32));
    }
    mutex_unlock((*(phys_enc)).vblank_ctl_lock);
    return ret;
    0 as i32
}

// source line 1634
unsafe extern "C" fn sde_encoder_phys_vid_register_esync_backup_sim(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut now_ns: u64 = 0 as u64;
    let mut last_ns: u64 = 0 as u64;
    let mut period_ns: u64 = 0 as u64;
    let mut sleep_duration_ns: u64 = 0 as u64;
    let mut esync_emsync_fps: u32 = 0 as u32;
    if enable {
        sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        if ((*(info)).vrr_caps).video_mrr_support {
            esync_emsync_fps = ((drm_mode_vrefresh((((((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode)) as *const drm_display_mode))) as u32);
        } else {
            esync_emsync_fps = (*(info)).esync_emsync_fps;
        }
        now_ns = ((ktime_to_ns(ktime_get())) as u64);
        last_ns = ((ktime_to_ns((*(phys_enc)).last_vsync_timestamp)) as u64);
        period_ns = (({ let __a: i64 = (((((1000000000 as i64)).wrapping_add(((esync_emsync_fps) as i64)))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = ((esync_emsync_fps) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
        sleep_duration_ns = ((period_ns).wrapping_sub({ let __a: u64 = ((now_ns).wrapping_sub(last_ns)); let __b: u64 = period_ns; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
        hrtimer_start((((&raw mut (*(phys_enc)).empulse_backup_timer)) as *mut hrtimer), ns_to_ktime(sleep_duration_ns), (((1 as i32)) as u32));
    } else {
        hrtimer_cancel((((&raw mut (*(phys_enc)).empulse_backup_timer)) as *mut hrtimer));
    }
}

// source line 1667
unsafe extern "C" fn sde_encoder_phys_vid_control_empulse_irq(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut refcount: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        if (!(!(phys_enc).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_control_empulse_irq\0".as_ptr()) as *const u8), (1677 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((*(phys_enc)).vblank_ctl_lock);
        refcount = atomic_read((((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t)) as *const atomic_t));
        vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
        sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        if (!(sde_encoder_phys_vid_is_master(phys_enc))) {
            break '__lbl_end;
        }
        if (((!(enable))) && (((refcount) <= ((0 as i32))))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d [%pS] enable=%d/%d rc_state:%d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), core::ptr::null_mut::<core::ffi::c_void>(), ((enable) as i32), atomic_read((((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t)) as *const atomic_t)), (*(sde_enc)).rc_state);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_control_empulse_irq\0".as_ptr()) as *const u8), (1703 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), atomic_read((((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t)) as *const atomic_t)), (((*(phys_enc)).empulse_notification_sim) as i32), (*(sde_enc)).rc_state, (3235823343 as u32));
        if (((((enable) as i32)) != 0) && (((atomic_inc_return((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t))) == ((1 as i32))))) {
            if (((*(sde_enc)).rc_state) == ((((2 as i32)) as u32))) {
                ret = sde_encoder_helper_register_irq(phys_enc, (((4 as i32)) as u32));
                if (ret) != 0 {
                    atomic_dec((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t));
                }
                (*(phys_enc)).empulse_notification_sim = ((0 as i32)) != 0;
            } else {
                sde_encoder_phys_vid_register_esync_backup_sim(phys_enc, ((1 as i32)) != 0);
                (*(phys_enc)).empulse_notification_sim = ((1 as i32)) != 0;
            }
        } else {
            if (((!(enable))) && (((atomic_dec_return((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t))) == ((0 as i32))))) {
                if (*(phys_enc)).empulse_notification_sim {
                    sde_encoder_phys_vid_register_esync_backup_sim(phys_enc, ((0 as i32)) != 0);
                    (*(phys_enc)).empulse_notification_sim = ((0 as i32)) != 0;
                } else {
                    ret = sde_encoder_helper_unregister_irq(phys_enc, (((4 as i32)) as u32));
                    if (ret) != 0 {
                        atomic_inc((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t));
                    }
                }
            }
        }
    } // label: end
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d control empulse irq error %d, enable %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_control_empulse_irq\0".as_ptr()) as *const u8), (1731 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret, ((enable) as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_control_empulse_irq\0".as_ptr()) as *const u8), (1734 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), ((enable) as i32), refcount, (60333 as i32), (3235823343 as u32));
    }
    mutex_unlock((*(phys_enc)).vblank_ctl_lock);
    return ret;
    0 as i32
}

// source line 1741
unsafe extern "C" fn sde_encoder_phys_vid_control_esync_vsync_irq(mut phys_enc: *mut sde_encoder_phys, mut enable: bool, mut acquire_lock: bool) -> i32 {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut refcount: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        if (!(!(phys_enc).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_control_esync_vsync_irq\0".as_ptr()) as *const u8), (1751 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if acquire_lock {
            mutex_lock((*(phys_enc)).vblank_ctl_lock);
        }
        refcount = atomic_read((((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t)) as *const atomic_t));
        vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
        sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        if (!(sde_encoder_phys_vid_is_master(phys_enc))) {
            break '__lbl_end;
        }
        if (((!(enable))) && (((refcount) <= ((0 as i32))))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d [%pS] enable=%d/%d rc state:%d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), core::ptr::null_mut::<core::ffi::c_void>(), ((enable) as i32), atomic_read((((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t)) as *const atomic_t)), (*(sde_enc)).rc_state);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_control_esync_vsync_irq\0".as_ptr()) as *const u8), (1780 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), atomic_read((((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t)) as *const atomic_t)), (((*(phys_enc)).empulse_notification_sim) as i32), (*(sde_enc)).rc_state, (3235823343 as u32));
        if (((((enable) as i32)) != 0) && (((atomic_inc_return((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t))) == ((1 as i32))))) {
            if (((*(sde_enc)).rc_state) == ((((2 as i32)) as u32))) {
                ret = sde_encoder_helper_register_irq(phys_enc, (((5 as i32)) as u32));
                if (ret) != 0 {
                    atomic_dec((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t));
                }
                (*(phys_enc)).empulse_notification_sim = ((0 as i32)) != 0;
            } else {
                sde_encoder_phys_vid_register_esync_backup_sim(phys_enc, ((1 as i32)) != 0);
                (*(phys_enc)).empulse_notification_sim = ((1 as i32)) != 0;
            }
        } else {
            if (((!(enable))) && (((atomic_dec_return((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t))) == ((0 as i32))))) {
                if (*(phys_enc)).empulse_notification_sim {
                    sde_encoder_phys_vid_register_esync_backup_sim(phys_enc, ((0 as i32)) != 0);
                    (*(phys_enc)).empulse_notification_sim = ((0 as i32)) != 0;
                } else {
                    ret = sde_encoder_helper_unregister_irq(phys_enc, (((5 as i32)) as u32));
                    if (ret) != 0 {
                        atomic_inc((((&raw mut (*(phys_enc)).empulse_irq_refcount)) as *mut atomic_t));
                    }
                }
            }
        }
    } // label: end
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d control empulse irq error %d, enable %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_control_esync_vsync_irq\0".as_ptr()) as *const u8), (1808 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret, ((enable) as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_control_esync_vsync_irq\0".as_ptr()) as *const u8), (1811 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), ((enable) as i32), refcount, (60333 as i32), (3235823343 as u32));
    }
    if acquire_lock {
        mutex_unlock((*(phys_enc)).vblank_ctl_lock);
    }
    return ret;
    0 as i32
}

// source line 1820
unsafe extern "C" fn sde_encoder_phys_vid_wait_dma_trigger(mut phys_enc: *mut sde_encoder_phys) -> bool {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut status: intf_status = core::mem::zeroed::<intf_status>();
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_wait_dma_trigger\0".as_ptr()) as *const u8), (1829 as i32)) };
        return ((0 as i32)) != 0;
    }
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    intf = (*(phys_enc)).hw_intf;
    ctl = (*(phys_enc)).hw_ctl;
    if (((!(!((*(phys_enc)).hw_intf).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw_intf %d hw_ctl %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_wait_dma_trigger\0".as_ptr()) as *const u8), (1838 as i32), (((((*(phys_enc)).hw_intf) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf)))) as i32), (((((*(phys_enc)).hw_ctl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl)))) as i32)) };
        return ((0 as i32)) != 0;
    }
    if (!((((*(intf)).ops).get_status).is_some())) {
        return ((0 as i32)) != 0;
    }
    ((((*(intf)).ops).get_status).unwrap_unchecked())(intf, (((&raw mut (status))) as *mut intf_status));
    return ((if ((((status).is_en) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 1851
unsafe extern "C" fn sde_encoder_phys_vid_enable(mut phys_enc: *mut sde_encoder_phys) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_skip_flush: {
        if (((((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*((*(phys_enc)).parent)).dev).is_null()))))) || ((!(!((*((*((*(phys_enc)).parent)).dev)).dev_private).is_null()))))) || ((!(!((*(phys_enc)).sde_kms).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder/device\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_enable\0".as_ptr()) as *const u8), (1861 as i32)) };
            return;
        }
        r#priv = (((*((*((*(phys_enc)).parent)).dev)).dev_private) as *mut msm_drm_private);
        vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
        intf = (*(phys_enc)).hw_intf;
        ctl = (*(phys_enc)).hw_ctl;
        if (((((!(!((*(phys_enc)).hw_intf).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null()))))) || ((!(!((*(phys_enc)).hw_pp).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw_intf %d hw_ctl %d hw_pp %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_enable\0".as_ptr()) as *const u8), (1872 as i32), (((!(!((*(phys_enc)).hw_intf).is_null()))) as i32), (((!(!((*(phys_enc)).hw_ctl).is_null()))) as i32), (((!(!((*(phys_enc)).hw_pp).is_null()))) as i32)) };
            return;
        }
        if (!((((*(ctl)).ops).update_bitmask).is_some())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw_ctl ops %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_enable\0".as_ptr()) as *const u8), (1876 as i32), (*(ctl)).idx) };
            return;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d \n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        if ({ let mut __ret_warn_on: i32 = (((!((!((!((((*((*(phys_enc)).hw_intf)).ops).enable_timing).is_some()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_14();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
            return;
        }
        if (!((*(phys_enc)).cont_splash_enabled)) {
            sde_encoder_helper_split_config(phys_enc, (*((*(phys_enc)).hw_intf)).idx);
        }
        sde_encoder_phys_vid_setup_timing_engine(phys_enc, ((0 as i32)) != 0);
        sde_encoder_phys_vid_setup_esync_engine(phys_enc, ((0 as i32)) != 0);
        if (((((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(ctl)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw const (*((*(ctl)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw const (*((*(ctl)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0))) && ((((sde_encoder_phys_needs_single_flush(phys_enc)) as i32)) != 0))) && ((!(sde_encoder_phys_vid_is_master(phys_enc))))) {
            break '__lbl_skip_flush;
        }
        if (*(phys_enc)).cont_splash_enabled {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d skipping intf flush bit set as cont. splash is enabled\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_skip_flush;
        }
        ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((7 as i32)) as u32), (*(intf)).idx, ((1 as i32)) != 0);
        if !((*((*(phys_enc)).hw_pp)).merge_3d).is_null() {
            ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((3 as i32)) as u32), (*((*((*(phys_enc)).hw_pp)).merge_3d)).idx, ((1 as i32)) != 0);
        }
        if (((((((*((*((*(phys_enc)).hw_intf)).cap)).r#type) == ((((10 as i32)) as u32)))) && ((((*(phys_enc)).comp_type) == ((((1 as i32)) as u32)))))) && (((*(phys_enc)).comp_ratio) != 0)) {
            ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((6 as i32)) as u32), (*(intf)).idx, ((1 as i32)) != 0);
        }
    } // label: skip_flush
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d update pending flush ctl %d intf %d role %d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(ctl)).idx).wrapping_sub((1 as i32))), (*(intf)).idx, (*(phys_enc)).split_role);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_enable\0".as_ptr()) as *const u8), (1930 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(phys_enc)).split_role, atomic_read((((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t)) as *const atomic_t)), (*(phys_enc)).enable_state, (3235823343 as u32));
    if (((*(phys_enc)).enable_state) == ((((1 as i32)) as u32))) {
        (*(phys_enc)).enable_state = (((2 as i32)) as u32);
    }
}

// source line 1937
unsafe extern "C" fn sde_encoder_phys_vid_destroy(mut phys_enc: *mut sde_encoder_phys) {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_destroy\0".as_ptr()) as *const u8), (1942 as i32)) };
        return;
    }
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d \n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    kfree(((vid_enc) as *const core::ffi::c_void));
}

// source line 1951
unsafe extern "C" fn sde_encoder_phys_vid_get_hw_resources(mut phys_enc: *mut sde_encoder_phys, mut hw_res: *mut sde_encoder_hw_resources, mut conn_state: *mut drm_connector_state) {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    if (((!(!(phys_enc).is_null()))) || ((!(!(hw_res).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), enc %d hw_res %d conn_state %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_get_hw_resources\0".as_ptr()) as *const u8), (1960 as i32), (((!(!(phys_enc).is_null()))) as i32), (((!(!(hw_res).is_null()))) as i32), (((!(!(conn_state).is_null()))) as i32)) };
        return;
    }
    if (((((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32)))) >= ((((13 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid intf idx:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_get_hw_resources\0".as_ptr()) as *const u8), (1965 as i32), (*(phys_enc)).intf_idx) };
        return;
    }
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d \n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    (*((((&raw mut (*(hw_res)).intfs)) as *mut u32)).wrapping_offset(((((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (((2 as i32)) as u32);
}

// source line 1974
unsafe extern "C" fn _sde_encoder_handle_flush_sync_timeout(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut wait_info: sde_encoder_wait_info = { let mut __init: sde_encoder_wait_info = core::mem::zeroed();
__init.wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
__init };
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut ret: i32 = 0 as i32;
    let mut flush_register: u32 = 0 as u32;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    flush_register = sde_encoder_helper_get_ctl_flush(phys_enc);
    if (!((flush_register) != 0)) {
        return (0 as i32);
    }
    (wait_info).wq = (((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head);
    (wait_info).atomic_cnt = (((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t);
    (wait_info).timeout_ms = (((*(phys_enc)).kickoff_timeout_ms) as i64);
    hw_ctl = (*(phys_enc)).hw_ctl;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_handle_flush_sync_timeout\0".as_ptr()) as *const u8), (2001 as i32), ((-1i128) as i32), flush_register, (13107 as i32), (3235823343 as u32));
    ret = sde_encoder_helper_wait_for_irq(phys_enc, (0 as u32), (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
    flush_register = sde_encoder_helper_get_ctl_flush(phys_enc);
    if (!((flush_register) != 0)) {
        return (0 as i32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_handle_flush_sync_timeout\0".as_ptr()) as *const u8), (2007 as i32), ((-1i128) as i32), ret, flush_register, (17476 as i32), (3235823343 as u32));
    if (((*(hw_ctl)).ops).enable_sync_mode).is_some() {
        ((((*(hw_ctl)).ops).enable_sync_mode).unwrap_unchecked())(hw_ctl, ((1 as i32)) != 0);
        ret = sde_encoder_helper_wait_for_irq(phys_enc, (0 as u32), (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
    }
    return ret;
}

// source line 2017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_vid_wait_for_esync_vsync(mut phys_enc: *mut sde_encoder_phys) {
    let mut wait_info: sde_encoder_wait_info = { let mut __init: sde_encoder_wait_info = core::mem::zeroed();
__init.wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
__init };
    let mut ret: i32 = (0 as i32);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_wait_for_esync_vsync\0".as_ptr()) as *const u8), (2024 as i32)) };
        return;
    }
    if (!((*(phys_enc)).wait_esync_vsync_irq)) {
        return;
    }
    atomic_inc_return((((&raw mut (*(phys_enc)).pending_esync_vsync_cnt)) as *mut atomic_t));
    (wait_info).wq = (((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head);
    (wait_info).atomic_cnt = (((&raw mut (*(phys_enc)).pending_esync_vsync_cnt)) as *mut atomic_t);
    (wait_info).timeout_ms = (((*(phys_enc)).kickoff_timeout_ms) as i64);
    ret = sde_encoder_helper_wait_for_irq(phys_enc, (((5 as i32)) as u32), (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wait for esync vsync failed,%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_wait_for_esync_vsync\0".as_ptr()) as *const u8), (2041 as i32), ret) };
    }
    (*(phys_enc)).wait_esync_vsync_irq = ((0 as i32)) != 0;
}

// source line 2046
unsafe extern "C" fn _sde_encoder_phys_vid_wait_for_vblank(mut phys_enc: *mut sde_encoder_phys, mut notify: bool) -> i32 {
    let mut wait_info: sde_encoder_wait_info = { let mut __init: sde_encoder_wait_info = core::mem::zeroed();
__init.wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
__init };
    let mut ret: i32 = (0 as i32);
    let mut new_cnt: i32 = 0 as i32;
    let mut event: u32 = (((26 as u64)) as u32);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut flush_register: u32 = (((60333 as i32)) as u32);
    let mut timeout: bool = ((0 as i32)) != 0;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid encoder\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_vid_wait_for_vblank\0".as_ptr()) as *const u8), (2060 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_ctl = (*(phys_enc)).hw_ctl;
    if (!(!(hw_ctl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    conn = (*(phys_enc)).connector;
    (wait_info).wq = (((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head);
    (wait_info).atomic_cnt = (((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t);
    (wait_info).timeout_ms = (((*(phys_enc)).kickoff_timeout_ms) as i64);
    ret = sde_encoder_helper_wait_for_irq(phys_enc, (0 as u32), (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
    if ((((ret) == (((110 as i32)).wrapping_neg()))) && (((*((*((*(phys_enc)).sde_kms)).catalog)).hw_fence_rev) != 0)) {
        ret = sde_encoder_helper_hw_fence_extended_wait(phys_enc, (*(phys_enc)).hw_ctl, (((&raw mut (wait_info))) as *mut sde_encoder_wait_info), (0 as i32));
    }
    if ((((((ret) == (((110 as i32)).wrapping_neg()))) && ((((sde_encoder_has_dpu_ctl_op_sync((*(phys_enc)).parent)) as i32)) != 0))) && ((((sde_encoder_helper_flush_in_sync_mode(phys_enc)) as i32)) != 0)) {
        ret = _sde_encoder_handle_flush_sync_timeout(phys_enc);
    }
    if ((ret) == (((110 as i32)).wrapping_neg())) {
        new_cnt = ((atomic_add_unless((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32);
        timeout = ((1 as i32)) != 0;
        flush_register = sde_encoder_helper_get_ctl_flush(phys_enc);
        if (!((flush_register) != 0)) {
            ret = (0 as i32);
        }
        if (((ret) != 0) && (((*((*((*(phys_enc)).sde_kms)).catalog)).hw_fence_rev) != 0)) {
            sde_encoder_helper_hw_fence_sw_override(phys_enc, hw_ctl);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_vid_wait_for_vblank\0".as_ptr()) as *const u8), (2110 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), new_cnt, flush_register, ret, (13107 as i32), (3235823343 as u32));
    }
    if (((((((((notify) as i32)) != 0) && ((((timeout) as i32)) != 0))) && ((((atomic_add_unless((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32)) != 0))) && ((((*(phys_enc)).parent_ops).handle_frame_done).is_some())) {
        ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, event);
        if ((((ret) == (((110 as i32)).wrapping_neg()))) && ((((sde_encoder_recovery_events_enabled((*(phys_enc)).parent)) as i32)) != 0)) {
            sde_connector_event_notify(conn, (2147483655 as u32), (((1u64)) as u32), (((2 as i32)) as u32));
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_vid_wait_for_vblank\0".as_ptr()) as *const u8), (2124 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), event, ((notify) as i32), ((timeout) as i32), ret, (if (ret) != 0 { (2989 as i32) } else { (0 as i32) }), (8738 as i32), (3235823343 as u32));
    if (!((ret) != 0)) {
        sde_encoder_clear_fence_error_in_progress(phys_enc);
    }
    return ret;
}

// source line 2132
unsafe extern "C" fn sde_encoder_phys_vid_wait_for_vblank(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    return _sde_encoder_phys_vid_wait_for_vblank(phys_enc, ((1 as i32)) != 0);
}

// source line 2138
unsafe extern "C" fn sde_encoder_phys_vid_update_txq(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!(sde_enc).is_null())) {
        return;
    }
    sde_encoder_helper_update_out_fence_txq(sde_enc, ((1 as i32)) != 0);
}

// source line 2152
unsafe extern "C" fn sde_encoder_phys_vid_wait_for_commit_done(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((sde_encoder_has_dpu_ctl_op_sync((*(phys_enc)).parent)) as i32)) != 0) && ((((*(phys_enc)).enable_state) == ((((3 as i32)) as u32))))) {
        (*(phys_enc)).enable_state = (((4 as i32)) as u32);
        return rc;
    }
    rc = _sde_encoder_phys_vid_wait_for_vblank(phys_enc, ((1 as i32)) != 0);
    if (rc) != 0 {
        sde_encoder_helper_phys_reset(phys_enc);
    }
    sde_encoder_phys_vid_update_txq(phys_enc);
    return rc;
}

// source line 2178
unsafe extern "C" fn sde_encoder_phys_vid_wait_for_vblank_no_notify(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    return _sde_encoder_phys_vid_wait_for_vblank(phys_enc, ((0 as i32)) != 0);
}

// source line 2184
unsafe extern "C" fn _sde_encoder_phys_vid_arp_ctrl(mut phys_enc: *mut sde_encoder_phys) {
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_vrr_cfg);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder parameters\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_vid_arp_ctrl\0".as_ptr()) as *const u8), (2192 as i32)) };
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!((((*(sde_enc)).disp_info).vrr_caps).arp_support)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"No ARP support\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    if ((!((*(phys_enc)).connector).is_null()) && (!((*((*(phys_enc)).connector)).state).is_null())) {
        c_state = { {
}
((((((((*((*(phys_enc)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
        if (!(!(c_state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector state\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_vid_arp_ctrl\0".as_ptr()) as *const u8), (2205 as i32)) };
            return;
        }
        match (((((*(vrr_cfg)).arp_transition_state) as i32)) as i128) {
            1 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Not expected transition\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_vid_arp_ctrl\0".as_ptr()) as *const u8), (2215 as i32)) };
                (*(vrr_cfg)).arp_transition_state = (((1 as i32)) as u16);
                sde_connector_update_cmd((*(phys_enc)).connector, (67108864 as u64), ((0 as i32)) != 0);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Not expected transition %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_vid_arp_ctrl\0".as_ptr()) as *const u8), (2222 as i32), (((*(vrr_cfg)).arp_transition_state) as i32)) };
                (*(vrr_cfg)).arp_transition_state = (((1 as i32)) as u16);
                hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).freq_step_timer)) as *mut hrtimer));
                hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).arp_transition_timer)) as *mut hrtimer));
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                (*(vrr_cfg)).arp_transition_state = (((1 as i32)) as u16);
                sde_connector_update_cmd((*(phys_enc)).connector, (67108864 as u64), ((0 as i32)) != 0);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unknown wait event %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_vid_arp_ctrl\0".as_ptr()) as *const u8), (2235 as i32), (((*(vrr_cfg)).arp_transition_state) as i32)) };
                return;
            },
        }
    }
}

// source line 2241
unsafe extern "C" fn sde_encoder_phys_vid_enact_updated_qsync_state(mut phys_enc: *mut sde_encoder_phys) {
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut cfg: sde_ctl_cesta_cfg = { let mut __init: sde_ctl_cesta_cfg = core::mem::zeroed();
__init.index = (0 as u32);
__init };
    let mut cesta_client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder parameters\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_enact_updated_qsync_state\0".as_ptr()) as *const u8), (2249 as i32)) };
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if ((!((*(phys_enc)).connector).is_null()) && (!((*((*(phys_enc)).connector)).state).is_null())) {
        c_state = { {
}
((((((((*((*(phys_enc)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
        if (!(!(c_state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector state\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_enact_updated_qsync_state\0".as_ptr()) as *const u8), (2257 as i32)) };
            return;
        }
        if ((!(sde_enc).is_null()) && (((((((*(sde_enc)).disp_info).vrr_caps).arp_support) as i32)) != 0)) {
            _sde_encoder_phys_vid_arp_ctrl(phys_enc);
        }
        if (((!(msm_is_mode_seamless_vrr((((((&raw mut (*(c_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode))))) && (((if !((*(phys_enc)).connector).is_null() { (((*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_updated) as i32) } else { (0 as i32) })) != 0)) {
            cesta_client = sde_encoder_get_cesta_client((*(phys_enc)).parent);
            if !(cesta_client).is_null() {
                _sde_encoder_phys_vid_setup_panic_ctrl(phys_enc);
                if (!(((if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) })) != 0)) {
                    (cfg).index = (*(cesta_client)).scc_index;
                    (cfg).vote_state = (0 as u32);
                    if ((!((*(phys_enc)).hw_ctl).is_null()) && ((((*((*(phys_enc)).hw_ctl)).ops).cesta_flush).is_some())) {
                        ((((*((*(phys_enc)).hw_ctl)).ops).cesta_flush).unwrap_unchecked())((*(phys_enc)).hw_ctl, (((&raw mut (cfg))) as *mut sde_ctl_cesta_cfg));
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_enact_updated_qsync_state\0".as_ptr()) as *const u8), (2284 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (cfg).index, (3235823343 as u32));
                }
            }
            _sde_encoder_phys_vid_avr_ctrl(phys_enc);
        }
    }
}

// source line 2292
unsafe extern "C" fn sde_encoder_phys_vid_prepare_for_kickoff(mut phys_enc: *mut sde_encoder_phys, mut params: *mut sde_encoder_kickoff_params) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut recovery_events: bool = false;
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut rc: i32 = 0 as i32;
    let mut irq_enable: i32 = 0 as i32;
    if (((((!(!(phys_enc).is_null()))) || ((!(!(params).is_null()))))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder/parameters\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_prepare_for_kickoff\0".as_ptr()) as *const u8), (2305 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    ctl = (*(phys_enc)).hw_ctl;
    if (!((((*(ctl)).ops).wait_reset_status).is_some())) {
        return (0 as i32);
    }
    conn = (*(phys_enc)).connector;
    if ((((!(sde_enc).is_null()) && (((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0))) && (((((*(phys_enc)).cont_splash_enabled) as i32)) != 0)) {
        sde_encoder_phys_vid_enact_updated_qsync_state(phys_enc);
    }
    recovery_events = sde_encoder_recovery_events_enabled((*(phys_enc)).parent);
    rc = ((((*(ctl)).ops).wait_reset_status).unwrap_unchecked())(ctl);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d ctl %d reset failure: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_prepare_for_kickoff\0".as_ptr()) as *const u8), (2330 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(ctl)).idx, rc) };
        { let __lp = ((&raw mut (*(vid_enc)).error_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        if (((*(vid_enc)).error_count) == ((1 as i32))) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_prepare_for_kickoff\0".as_ptr()) as *const u8), (2336 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (2989 as i32), (3235823343 as u32));
            mutex_lock((*(phys_enc)).vblank_ctl_lock);
            irq_enable = atomic_read((((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t)) as *const atomic_t));
            if (irq_enable) != 0 {
                sde_encoder_helper_unregister_irq(phys_enc, (0 as u32));
            }
            sde_dbg_dump((0 as u32), ((b"sde_encoder_phys_vid_prepare_for_kickoff\0".as_ptr()) as *const u8), (((16777215 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (irq_enable) != 0 {
                sde_encoder_helper_register_irq(phys_enc, (0 as u32));
            }
            mutex_unlock((*(phys_enc)).vblank_ctl_lock);
        }
        if recovery_events {
            sde_connector_event_notify(conn, (2147483655 as u32), (((1u64)) as u32), (((1 as i32)) as u32));
        } else {
            sde_dbg_dump((0 as u32), ((b"sde_encoder_phys_vid_prepare_for_kickoff\0".as_ptr()) as *const u8), (0 as u64), ((b"panic\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        (*(phys_enc)).enable_state = (((5 as i32)) as u32);
    } else {
        if (((((recovery_events) as i32)) != 0) && (((*(vid_enc)).error_count) != 0)) {
            sde_connector_event_notify(conn, (2147483655 as u32), (((1u64)) as u32), (0 as u32));
        }
        (*(vid_enc)).error_count = (0 as i32);
    }
    return rc;
}

// source line 2378
unsafe extern "C" fn sde_encoder_phys_vid_single_vblank_wait(mut phys_enc: *mut sde_encoder_phys) {
    let mut ret: i32 = 0 as i32;
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    let mut vid_enc: *mut sde_encoder_phys_vid = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    ret = sde_encoder_phys_vid_control_vblank_irq(phys_enc, ((1 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d failed to enable vblank irq: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_single_vblank_wait\0".as_ptr()) as *const u8), (2398 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_single_vblank_wait\0".as_ptr()) as *const u8), (2402 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), ret, (13107 as i32), (60333 as i32), (3235823343 as u32));
    } else {
        ret = _sde_encoder_phys_vid_wait_for_vblank(phys_enc, ((0 as i32)) != 0);
        if (ret) != 0 {
            atomic_set((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), (0 as i32));
            if ((!((*(phys_enc)).hw_intf).is_null()) && ((((*((*(phys_enc)).hw_intf)).ops).get_status).is_some())) {
                ((((*((*(phys_enc)).hw_intf)).ops).get_status).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (intf_status))) as *mut intf_status));
                ret = (if ((((intf_status).is_en) as i32)) != 0 { ret } else { (0 as i32) });
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d failure waiting for disable: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_single_vblank_wait\0".as_ptr()) as *const u8), (2413 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_single_vblank_wait\0".as_ptr()) as *const u8), (2417 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), ret, (17476 as i32), (((intf_status).is_en) as i32), (60333 as i32), (3235823343 as u32));
            }
        }
        sde_encoder_phys_vid_control_vblank_irq(phys_enc, ((0 as i32)) != 0);
    }
}

// source line 2424
unsafe extern "C" fn sde_encoder_phys_vid_timing_engine_disable_wait(mut phys_enc: *mut sde_encoder_phys) {
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    let mut lock_flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
        }
        {
        }
        {
        }
    }
    if sde_encoder_has_dpu_ctl_op_sync((*(phys_enc)).parent) {
        if sde_encoder_phys_has_role_master_dpu_master_intf(phys_enc) {
            if ((!((*(phys_enc)).hw_ctl).is_null()) && ((((*((*(phys_enc)).hw_ctl)).ops).setup_flush_sync).is_some())) {
                ((((*((*(phys_enc)).hw_ctl)).ops).setup_flush_sync).unwrap_unchecked())((*(phys_enc)).hw_ctl, ((1 as i32)) != 0, ((0 as i32)) != 0);
            }
        } else {
            if sde_encoder_phys_has_role_slave_dpu_master_intf(phys_enc) {
                if ((!((*(phys_enc)).hw_ctl).is_null()) && ((((*((*(phys_enc)).hw_ctl)).ops).setup_flush_sync).is_some())) {
                    ((((*((*(phys_enc)).hw_ctl)).ops).setup_flush_sync).unwrap_unchecked())((*(phys_enc)).hw_ctl, ((0 as i32)) != 0, ((0 as i32)) != 0);
                }
            }
        }
    }
    if (((((((sde_encoder_has_dpu_ctl_op_sync((*(phys_enc)).parent)) as i32)) != 0) && ((((sde_encoder_phys_has_role_slave_dpu_master_intf(phys_enc)) as i32)) != 0))) && ((((*((*(phys_enc)).hw_intf)).ops).enable_dpu_sync_ctrl).is_some())) {
        ((((*((*(phys_enc)).hw_intf)).ops).enable_dpu_sync_ctrl).unwrap_unchecked())((*(phys_enc)).hw_intf, (0 as u32));
    }
    ((((*((*(phys_enc)).hw_intf)).ops).enable_timing).unwrap_unchecked())((*(phys_enc)).hw_intf, (0 as u8));
    sde_encoder_phys_inc_pending(phys_enc);
    spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
    sde_encoder_phys_vid_single_vblank_wait(phys_enc);
    if (((*((*(phys_enc)).hw_intf)).ops).get_status).is_some() {
        ((((*((*(phys_enc)).hw_intf)).ops).get_status).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (intf_status))) as *mut intf_status));
    }
    if ((intf_status).is_en) != 0 {
        {
            {
                (1 as i32);
                lock_flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
            }
            {
            }
            {
            }
        }
        sde_encoder_phys_inc_pending(phys_enc);
        spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
        sde_encoder_phys_vid_single_vblank_wait(phys_enc);
    }
}

// source line 2471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_vid_idle_pc_enter(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut intf_cfg: *mut sde_hw_intf_cfg_v1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf_cfg_v1);
    let mut drm_conn: *mut drm_connector = (*(phys_enc)).connector;
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut rc: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!((((((((!((((*((*(phys_enc)).hw_intf)).ops).enable_timing).is_some()))) || ((!((((*((*(phys_enc)).hw_intf)).ops).enable_backup_esync).is_some()))))) || ((!((((*((*(phys_enc)).hw_intf)).ops).wait_for_esync_src_switch).is_some()))))) || ((!((((*((*(phys_enc)).hw_intf)).ops).enable_esync).is_some()))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_15();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_idle_pc_enter\0".as_ptr()) as *const u8), (2485 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    c_conn = { {
}
(((((((drm_conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    intf_cfg = (((&raw mut (*((*(sde_enc)).cur_master)).intf_cfg_v1)) as *mut sde_hw_intf_cfg_v1);
    (*(intf_cfg)).intf_count = (0 as u32);
    ((((*((*(phys_enc)).hw_intf)).ops).enable_infinite_vfp).unwrap_unchecked())((*(phys_enc)).hw_intf, ((1 as i32)) != 0);
    if ((!(drm_conn).is_null()) && ((((*(c_conn)).ops).avoid_cmd_transfer).is_some())) {
        ((((*(c_conn)).ops).avoid_cmd_transfer).unwrap_unchecked())((*(c_conn)).display, ((1 as i32)) != 0);
    }
    sde_encoder_phys_vid_timing_engine_disable_wait(phys_enc);
    if ((!(drm_conn).is_null()) && ((((*(c_conn)).ops).avoid_cmd_transfer).is_some())) {
        ((((*(c_conn)).ops).avoid_cmd_transfer).unwrap_unchecked())((*(c_conn)).display, ((0 as i32)) != 0);
    }
    sde_connector_osc_clk_ctrl(drm_conn, ((1 as i32)) != 0);
    sde_encoder_phys_vid_setup_backup_esync_engine(phys_enc, ((1 as i32)) != 0);
    ((((*((*(phys_enc)).hw_intf)).ops).enable_backup_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((1 as i32)) != 0);
    rc = ((((*((*(phys_enc)).hw_intf)).ops).wait_for_esync_src_switch).unwrap_unchecked())((*(phys_enc)).hw_intf, ((1 as i32)) != 0);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]esync source switch main->backup timed out\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_idle_pc_enter\0".as_ptr()) as *const u8), (2513 as i32)) };
        ((((*((*(phys_enc)).hw_intf)).ops).enable_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((0 as i32)) != 0);
        sde_encoder_phys_vid_setup_backup_esync_engine(phys_enc, ((0 as i32)) != 0);
        ((((*((*(phys_enc)).hw_intf)).ops).enable_backup_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((1 as i32)) != 0);
    } else {
        ((((*((*(phys_enc)).hw_intf)).ops).enable_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((0 as i32)) != 0);
    }
    sde_connector_esync_clk_ctrl(drm_conn, ((0 as i32)) != 0);
}

// source line 2524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_vid_idle_pc_exit(mut phys_enc: *mut sde_encoder_phys) {
    let mut drm_conn: *mut drm_connector = (*(phys_enc)).connector;
    let mut intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut backup_params: *mut backup_esync_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut backup_esync_params);
    let mut rc: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!((((((((!((((*((*(phys_enc)).hw_intf)).ops).enable_timing).is_some()))) || ((!((((*((*(phys_enc)).hw_intf)).ops).enable_backup_esync).is_some()))))) || ((!((((*((*(phys_enc)).hw_intf)).ops).wait_for_esync_src_switch).is_some()))))) || ((!((((*((*(phys_enc)).hw_intf)).ops).enable_esync).is_some()))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_16();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_idle_pc_exit\0".as_ptr()) as *const u8), (2538 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    intf = (*(phys_enc)).hw_intf;
    ctl = (*(phys_enc)).hw_ctl;
    backup_params = (((&raw mut (*(phys_enc)).backup_esync_params)) as *mut backup_esync_params);
    (*(phys_enc)).esync_pc_exit = ((1 as i32)) != 0;
    sde_connector_esync_clk_ctrl(drm_conn, ((1 as i32)) != 0);
    if (((((*(backup_params)).vrefresh) != ((0 as u32)))) && ((((*(backup_params)).vrefresh) != (((drm_mode_vrefresh((((((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode)) as *const drm_display_mode))) as u32))))) {
        (*(phys_enc)).wait_esync_vsync_irq = ((1 as i32)) != 0;
    }
    sde_encoder_phys_vid_setup_timing_engine(phys_enc, ((1 as i32)) != 0);
    sde_encoder_phys_vid_setup_esync_engine(phys_enc, ((1 as i32)) != 0);
    ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((7 as i32)) as u32), (*(intf)).idx, ((1 as i32)) != 0);
    if !((*((*(phys_enc)).hw_pp)).merge_3d).is_null() {
        ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((3 as i32)) as u32), (*((*((*(phys_enc)).hw_pp)).merge_3d)).idx, ((1 as i32)) != 0);
    }
    ((((*((*(phys_enc)).hw_intf)).ops).enable_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((1 as i32)) != 0);
    rc = ((((*((*(phys_enc)).hw_intf)).ops).wait_for_esync_src_switch).unwrap_unchecked())((*(phys_enc)).hw_intf, ((0 as i32)) != 0);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]esync source switch backup->main timed out\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_idle_pc_exit\0".as_ptr()) as *const u8), (2561 as i32)) };
        ((((*((*(phys_enc)).hw_intf)).ops).enable_backup_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((0 as i32)) != 0);
        sde_encoder_phys_vid_setup_backup_esync_engine(phys_enc, ((0 as i32)) != 0);
        ((((*((*(phys_enc)).hw_intf)).ops).enable_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((1 as i32)) != 0);
    } else {
        ((((*((*(phys_enc)).hw_intf)).ops).enable_backup_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((0 as i32)) != 0);
    }
    sde_connector_osc_clk_ctrl(drm_conn, ((0 as i32)) != 0);
}

// source line 2572
unsafe extern "C" fn sde_encoder_phys_vid_disable(mut phys_enc: *mut sde_encoder_phys) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_exit: {
        if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*((*(phys_enc)).parent)).dev).is_null()))))) || ((!(!((*((*((*(phys_enc)).parent)).dev)).dev_private).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder/device\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_disable\0".as_ptr()) as *const u8), (2581 as i32)) };
            return;
        }
        r#priv = (((*((*((*(phys_enc)).parent)).dev)).dev_private) as *mut msm_drm_private);
        sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
        if (((!(!((*(phys_enc)).hw_intf).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw_intf %d hw_ctl %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_disable\0".as_ptr()) as *const u8), (2591 as i32), (((!(!((*(phys_enc)).hw_intf).is_null()))) as i32), (((!(!((*(phys_enc)).hw_ctl).is_null()))) as i32)) };
            return;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d \n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        if ({ let mut __ret_warn_on: i32 = (((!((!((!((((*((*(phys_enc)).hw_intf)).ops).enable_timing).is_some()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_17();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
            return;
        } else {
            if (!(sde_encoder_phys_vid_is_master(phys_enc))) {
                break '__lbl_exit;
            }
        }
        if (((*(phys_enc)).enable_state) == ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]already disabled\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_disable\0".as_ptr()) as *const u8), (2603 as i32)) };
            return;
        }
        if sde_in_trusted_vm((((*(phys_enc)).sde_kms) as *const sde_kms)) {
            break '__lbl_exit;
        }
        sde_encoder_phys_vid_timing_engine_disable_wait(phys_enc);
        if (*(info)).esync_enabled {
            if (((*((*(phys_enc)).hw_intf)).ops).enable_esync).is_some() {
                ((((*((*(phys_enc)).hw_intf)).ops).enable_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((0 as i32)) != 0);
            }
            if (((*((*(phys_enc)).hw_intf)).ops).enable_backup_esync).is_some() {
                ((((*((*(phys_enc)).hw_intf)).ops).enable_backup_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((0 as i32)) != 0);
            }
        }
        if ((!(sde_enc).is_null()) && (((((((*(sde_enc)).disp_info).vrr_caps).vrr_support) as i32)) != 0)) {
            hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).freq_step_timer)) as *mut hrtimer));
            hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).backlight_timer)) as *mut hrtimer));
        }
        sde_encoder_helper_phys_disable(phys_enc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb));
    } // label: exit
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_disable\0".as_ptr()) as *const u8), (2627 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), atomic_read((((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t)) as *const atomic_t)), (*(phys_enc)).split_role, (3235823343 as u32));
    (*(phys_enc)).vfp_cached = (0 as i32);
    (*(phys_enc)).enable_state = (((1 as i32)) as u32);
}

// source line 2632
unsafe extern "C" fn sde_encoder_phys_vid_poll_for_active_region(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut timing: *mut intf_timing_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut intf_timing_params);
    let mut line_cnt: u32 = 0 as u32;
    let mut v_inactive: u32 = 0 as u32;
    let mut poll_time_us: u32 = 0 as u32;
    let mut trial: u32 = (0 as u32);
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_intf).is_null()))))) || ((!((((*((*(phys_enc)).hw_intf)).ops).get_line_count).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    timing = (((&raw mut (*(vid_enc)).timing_params)) as *mut intf_timing_params);
    if (((!((programmable_fetch_get_num_lines(vid_enc, ((timing) as *const intf_timing_params))) != 0))) || ((((*((*((*(phys_enc)).hw_intf)).cap)).r#type) != ((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    poll_time_us = { let __a: u32 = { let __a: u32 = (((((((1000000 as i32)) as u32)).wrapping_add((*(timing)).vrefresh))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (*(timing)).vrefresh; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    v_inactive = (((((*(timing)).v_front_porch).wrapping_add((*(timing)).v_back_porch))).wrapping_add((*(timing)).vsync_pulse_width));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            usleep_range(((poll_time_us) as u64), ((((poll_time_us).wrapping_add((((5 as i32)) as u32)))) as u64));
            line_cnt = ((((*((*(phys_enc)).hw_intf)).ops).get_line_count).unwrap_unchecked())((*(phys_enc)).hw_intf);
            { let __old = trial; let __nv = (__old).wrapping_add(1); trial = __nv; __old };
        }
        if !(((((trial) < ((((10 as i32)) as u32)))) && (((line_cnt) < (v_inactive))))) { break '__kf_loop_1; }
    }
    return (if ((trial) >= ((((10 as i32)) as u32))) { ((110 as i32)).wrapping_neg() } else { (0 as i32) });
}

// source line 2661
unsafe extern "C" fn sde_encoder_phys_vid_handle_post_kickoff(mut phys_enc: *mut sde_encoder_phys) {
    let mut lock_flags: u64 = 0 as u64;
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut info: *mut msm_display_info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    let mut drm_conn: *mut drm_connector = (*(phys_enc)).connector;
    let mut sde_conn: *mut sde_connector = { {
}
(((((((drm_conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut drm_conn_state: *mut drm_connector_state = (*(drm_conn)).state;
    let mut avr_mode: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_handle_post_kickoff\0".as_ptr()) as *const u8), (2675 as i32)) };
        return;
    }
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d enable_state %d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(phys_enc)).enable_state);
        } else {
            (0 as i32);
        }
    }
    if (((*(phys_enc)).enable_state) == ((((2 as i32)) as u32))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_handle_post_kickoff\0".as_ptr()) as *const u8), (2684 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (*(phys_enc)).split_role, (3235823343 as u32));
    }
    if (((*(phys_enc)).enable_state) == ((((2 as i32)) as u32))) {
        if (((((sde_encoder_phys_vid_is_master(phys_enc)) as i32)) != 0) && ((!(sde_encoder_phys_has_role_slave_dpu_master_intf(phys_enc))))) {
            if (*(info)).esync_enabled {
                ((((*((*(phys_enc)).hw_intf)).ops).enable_esync).unwrap_unchecked())((*(phys_enc)).hw_intf, ((1 as i32)) != 0);
                if (((*(sde_conn)).ops).dcs_cmd_tx).is_some() {
                    ((((*(sde_conn)).ops).dcs_cmd_tx).unwrap_unchecked())(drm_conn_state, (((25 as i32)) as u32));
                }
            }
            if (((*(sde_conn)).ops).avoid_cmd_transfer).is_some() {
                ((((*(sde_conn)).ops).avoid_cmd_transfer).unwrap_unchecked())((*(sde_conn)).display, ((1 as i32)) != 0);
            }
            {
                {
                    (1 as i32);
                    lock_flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
                }
                {
                }
                {
                }
            }
            ((((*((*(phys_enc)).hw_intf)).ops).enable_timing).unwrap_unchecked())((*(phys_enc)).hw_intf, (((1 as i32)) as u8));
            spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
            ret = ((sde_encoder_phys_vid_poll_for_active_region(phys_enc)) as u32);
            if (ret) != 0 {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d poll for active failed ret:%d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret);
                } else {
                    (0 as i32);
                }
            }
            if (((*(sde_conn)).ops).avoid_cmd_transfer).is_some() {
                ((((*(sde_conn)).ops).avoid_cmd_transfer).unwrap_unchecked())((*(sde_conn)).display, ((0 as i32)) != 0);
            }
            (*(phys_enc)).enable_state = (((4 as i32)) as u32);
        } else {
            if (((((((sde_encoder_has_dpu_ctl_op_sync((*(phys_enc)).parent)) as i32)) != 0) && ((((sde_encoder_phys_has_role_slave_dpu_master_intf(phys_enc)) as i32)) != 0))) && ((((*((*(phys_enc)).hw_intf)).ops).enable_dpu_sync_ctrl).is_some())) {
                {
                    {
                        (1 as i32);
                        lock_flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
                    }
                    {
                    }
                    {
                    }
                }
                ((((*((*(phys_enc)).hw_intf)).ops).enable_dpu_sync_ctrl).unwrap_unchecked())((*(phys_enc)).hw_intf, (((1 as i32)) as u32));
                spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
                (*(phys_enc)).enable_state = (((3 as i32)) as u32);
            }
        }
    }
    if (*(phys_enc)).esync_pc_exit {
        {
            {
                (1 as i32);
                lock_flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
            }
            {
            }
            {
            }
        }
        ((((*((*(phys_enc)).hw_intf)).ops).enable_timing).unwrap_unchecked())((*(phys_enc)).hw_intf, (((1 as i32)) as u8));
        spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
        ret = ((sde_encoder_phys_vid_poll_for_active_region(phys_enc)) as u32);
        if (ret) != 0 {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d poll for active failed ret:%d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret);
            } else {
                (0 as i32);
            }
        }
        if (((!((((*(sde_enc)).vrr_info).vhm_cmd_in_progress) != 0))) && ((((*(sde_conn)).ops).avoid_cmd_transfer).is_some())) {
            ((((*(sde_conn)).ops).avoid_cmd_transfer).unwrap_unchecked())((*(sde_conn)).display, ((0 as i32)) != 0);
        }
        (*(phys_enc)).esync_pc_exit = ((0 as i32)) != 0;
    }
    avr_mode = (if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
    if (((((avr_mode) != 0) && ((((*(((*(vid_enc)).base).hw_intf)).ops).avr_trigger).is_some()))) && ((!((*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable)))) {
        ((((*(((*(vid_enc)).base).hw_intf)).ops).avr_trigger).unwrap_unchecked())(((*(vid_enc)).base).hw_intf);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_handle_post_kickoff\0".as_ptr()) as *const u8), (2749 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (48059 as i32), (3235823343 as u32));
        if (((*(sde_enc)).disp_info).vrr_caps).video_psr_support {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]HW fence is disabled. Overriding TE monitor VHM case.\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_handle_post_kickoff\0".as_ptr()) as *const u8), (2751 as i32)) };
        }
    }
}

// source line 2755
unsafe extern "C" fn sde_encoder_phys_vid_prepare_for_commit(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!(sde_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_enc\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_prepare_for_commit\0".as_ptr()) as *const u8), (2761 as i32)) };
        return;
    }
    if (!(((((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0) && (((((*(phys_enc)).cont_splash_enabled) as i32)) != 0)))) {
        sde_encoder_phys_vid_enact_updated_qsync_state(phys_enc);
    }
}

// source line 2770
unsafe extern "C" fn sde_encoder_phys_vid_irq_control(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut ret: i32 = 0 as i32;
    if (!(!(phys_enc).is_null())) {
        return;
    }
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_irq_control\0".as_ptr()) as *const u8), (2782 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), ((enable) as i32), atomic_read((((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
    if enable {
        ret = sde_encoder_phys_vid_control_vblank_irq(phys_enc, ((1 as i32)) != 0);
        if (ret) != 0 {
            return;
        }
        sde_encoder_helper_register_irq(phys_enc, (((2 as i32)) as u32));
    } else {
        sde_encoder_phys_vid_control_vblank_irq(phys_enc, ((0 as i32)) != 0);
        sde_encoder_helper_unregister_irq(phys_enc, (((2 as i32)) as u32));
    }
}

// source line 2796
unsafe extern "C" fn sde_encoder_phys_vid_get_line_count(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    if (!(!(phys_enc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(sde_encoder_phys_vid_is_master(phys_enc))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*(phys_enc)).hw_intf).is_null()))) || ((!((((*((*(phys_enc)).hw_intf)).ops).get_line_count).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return ((((((*((*(phys_enc)).hw_intf)).ops).get_line_count).unwrap_unchecked())((*(phys_enc)).hw_intf)) as i32);
}

// source line 2811
unsafe extern "C" fn sde_encoder_phys_vid_get_underrun_line_count(mut phys_enc: *mut sde_encoder_phys) -> u32 {
    let mut underrun_linecount: u32 = (3954043821 as u32);
    let mut intf_intr_status: u32 = (3954043821 as u32);
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    if (!(!(phys_enc).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if (((!(sde_encoder_phys_vid_is_master(phys_enc)))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if (((*((*(phys_enc)).hw_intf)).ops).get_status).is_some() {
        ((((*((*(phys_enc)).hw_intf)).ops).get_status).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (intf_status))) as *mut intf_status));
    }
    if (((*((*(phys_enc)).hw_intf)).ops).get_underrun_line_count).is_some() {
        underrun_linecount = ((((*((*(phys_enc)).hw_intf)).ops).get_underrun_line_count).unwrap_unchecked())((*(phys_enc)).hw_intf);
    }
    if (((*((*(phys_enc)).hw_intf)).ops).get_intr_status).is_some() {
        intf_intr_status = ((((*((*(phys_enc)).hw_intf)).ops).get_intr_status).unwrap_unchecked())((*(phys_enc)).hw_intf);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_vid_get_underrun_line_count\0".as_ptr()) as *const u8), (2839 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), underrun_linecount, (intf_status).frame_count, (intf_status).line_count, intf_intr_status, (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
    return underrun_linecount;
}

// source line 2844
unsafe extern "C" fn sde_encoder_phys_vid_wait_for_active(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut mode: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut ln_cnt: u32 = 0 as u32;
    let mut min_ln_cnt: u32 = 0 as u32;
    let mut active_lns_cnt: u32 = 0 as u32;
    let mut retry: u32 = (((10 as i32)) as u32);
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    if (((!(!((*(phys_enc)).hw_intf).is_null()))) || ((!((((*((*(phys_enc)).hw_intf)).ops).get_line_count).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d invalid vid_enc params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_wait_for_active\0".as_ptr()) as *const u8), (2855 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    mode = (*(phys_enc)).cached_mode;
    min_ln_cnt = (((((((((mode).vtotal) as i32)).wrapping_sub((((mode).vsync_start) as i32)))).wrapping_add((((((mode).vsync_end) as i32)).wrapping_sub((((mode).vsync_start) as i32)))))) as u32);
    active_lns_cnt = (((mode).vdisplay) as u32);
    '__kf_loop_1: while (retry) != 0 {
        ln_cnt = ((((*((*(phys_enc)).hw_intf)).ops).get_line_count).unwrap_unchecked())((*(phys_enc)).hw_intf);
        if ((((ln_cnt) >= (min_ln_cnt))) && (((ln_cnt) < (((active_lns_cnt).wrapping_add(min_ln_cnt)))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d Needed lines left line_cnt=%d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ln_cnt);
                } else {
                    (0 as i32);
                }
            }
            return (0 as i32);
        }
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d line count is less. line_cnt = %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_wait_for_active\0".as_ptr()) as *const u8), (2877 as i32), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ln_cnt) };
        udelay((((500 as i32)) as u64));
        { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old };
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 2885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_vid_add_enc_to_minidump(mut phys_enc: *mut sde_encoder_phys) {
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    vid_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_vid) };
    sde_mini_dump_add_va_region(((b"sde_enc_phys_vid\0".as_ptr()) as *const u8), (((2984u64)) as u32), ((vid_enc) as *mut core::ffi::c_void));
}

// source line 2893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_vid_cesta_ctrl_cfg(mut phys_enc: *mut sde_encoder_phys, mut cfg: *mut sde_cesta_ctrl_cfg, mut req_flush: *mut bool, mut req_scc: *mut bool) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut qsync_en: bool = ((if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) })) != 0;
    let mut disable_hw_sleep: bool = ((*(sde_enc)).disp_info).disable_cesta_hw_sleep;
    (*(cfg)).enable = ((1 as i32)) != 0;
    (*(cfg)).avr_enable = qsync_en;
    (*(cfg)).intf = (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32)));
    (*(cfg)).auto_active_on_panic = ((1 as i32)) != 0;
    (*(cfg)).req_mode = (((if (((qsync_en) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    (*(cfg)).hw_sleep_enable = (!((((((*((*(phys_enc)).sde_kms)).splash_data).num_splash_displays) != 0) || ((((disable_hw_sleep) as i32)) != 0))));
    if (((((*(phys_enc)).split_role) == ((((1 as i32)) as u32)))) || ((((*(phys_enc)).split_role) == ((((2 as i32)) as u32))))) {
        (*(cfg)).dual_dsi = ((1 as i32)) != 0;
    }
    (*(req_flush)) = qsync_en;
    (*(req_scc)) = ((if !((*(phys_enc)).connector).is_null() { (((*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_updated) as i32) } else { (0 as i32) })) != 0;
}

// source line 2916
unsafe extern "C" fn sde_encoder_phys_vid_init_ops(mut ops: *mut sde_encoder_phys_ops, mut is_lb_enc: bool) {
    (*(ops)).is_master = Some(sde_encoder_phys_vid_is_master);
    (*(ops)).mode_fixup = Some(sde_encoder_phys_vid_mode_fixup);
    (*(ops)).destroy = Some(sde_encoder_phys_vid_destroy);
    if is_lb_enc {
        return;
    }
    (*(ops)).mode_set = Some(sde_encoder_phys_vid_mode_set);
    (*(ops)).cont_splash_mode_set = Some(sde_encoder_phys_vid_cont_splash_mode_set);
    (*(ops)).enable = Some(sde_encoder_phys_vid_enable);
    (*(ops)).disable = Some(sde_encoder_phys_vid_disable);
    (*(ops)).get_hw_resources = Some(sde_encoder_phys_vid_get_hw_resources);
    (*(ops)).control_vblank_irq = Some(sde_encoder_phys_vid_control_vblank_irq);
    (*(ops)).control_empulse_irq = Some(sde_encoder_phys_vid_control_empulse_irq);
    (*(ops)).control_esync_vsync_irq = Some(sde_encoder_phys_vid_control_esync_vsync_irq);
    (*(ops)).wait_for_commit_done = Some(sde_encoder_phys_vid_wait_for_commit_done);
    (*(ops)).wait_for_vblank = Some(sde_encoder_phys_vid_wait_for_vblank_no_notify);
    (*(ops)).wait_for_tx_complete = Some(sde_encoder_phys_vid_wait_for_vblank);
    (*(ops)).irq_control = Some(sde_encoder_phys_vid_irq_control);
    (*(ops)).prepare_for_kickoff = Some(sde_encoder_phys_vid_prepare_for_kickoff);
    (*(ops)).handle_post_kickoff = Some(sde_encoder_phys_vid_handle_post_kickoff);
    (*(ops)).needs_single_flush = Some(sde_encoder_phys_needs_single_flush);
    (*(ops)).control_te = Some(sde_encoder_phys_vid_connect_te);
    (*(ops)).setup_vsync_source = Some(sde_encoder_phys_vid_setup_vsync_source);
    (*(ops)).setup_misr = Some(sde_encoder_helper_setup_misr);
    (*(ops)).collect_misr = Some(sde_encoder_helper_collect_misr);
    (*(ops)).trigger_flush = Some(sde_encoder_helper_trigger_flush);
    (*(ops)).hw_reset = Some(sde_encoder_helper_hw_reset);
    (*(ops)).get_line_count = Some(sde_encoder_phys_vid_get_line_count);
    (*(ops)).get_intf_ts = Some(sde_encoder_phys_vid_get_intf_ts);
    (*(ops)).wait_dma_trigger = Some(sde_encoder_phys_vid_wait_dma_trigger);
    (*(ops)).wait_for_active = Some(sde_encoder_phys_vid_wait_for_active);
    (*(ops)).prepare_commit = Some(sde_encoder_phys_vid_prepare_for_commit);
    (*(ops)).get_underrun_line_count = Some(sde_encoder_phys_vid_get_underrun_line_count);
    (*(ops)).add_to_minidump = Some(sde_encoder_phys_vid_add_enc_to_minidump);
    (*(ops)).cesta_ctrl_cfg = Some(sde_encoder_phys_vid_cesta_ctrl_cfg);
    (*(ops)).idle_pc_enter = Some(sde_encoder_phys_vid_idle_pc_enter);
    (*(ops)).idle_pc_exit = Some(sde_encoder_phys_vid_idle_pc_exit);
}

// source line 2959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_vid_init(mut p: *mut sde_enc_phys_init_params, mut is_lb_display: bool) -> *mut sde_encoder_phys {
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut vid_enc: *mut sde_encoder_phys_vid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
    let mut hw_mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut irq: *mut sde_encoder_irq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_irq);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        '__lbl_skip_irq_init: {
            phys_enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
            vid_enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_vid);
            ret = (0 as i32);
            if (!(!(p).is_null())) {
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            vid_enc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2984u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2984u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_encoder_phys_vid);
            if (!(!(vid_enc).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            phys_enc = (((&raw mut (*(vid_enc)).base)) as *mut sde_encoder_phys);
            hw_mdp = sde_rm_get_mdp((((&raw mut (*((*(p)).sde_kms)).rm)) as *mut sde_rm));
            if IS_ERR_OR_NULL(((hw_mdp) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((hw_mdp) as *const core::ffi::c_void))) as i32);
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get mdptop\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_init\0".as_ptr()) as *const u8), (2984 as i32)) };
                break '__lbl_fail;
            }
            (*(phys_enc)).hw_mdptop = hw_mdp;
            (*(phys_enc)).intf_idx = (*(p)).intf_idx;
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d \n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            sde_encoder_phys_vid_init_ops((((&raw mut (*(phys_enc)).ops)) as *mut sde_encoder_phys_ops), is_lb_display);
            (*(phys_enc)).parent = (*(p)).parent;
            (*(phys_enc)).parent_ops = (*(p)).parent_ops;
            (*(phys_enc)).sde_kms = (*(p)).sde_kms;
            (*(phys_enc)).split_role = (*(p)).split_role;
            (*(phys_enc)).intf_mode = (((if (((is_lb_display) as i32)) != 0 { (0 as i32) } else { (2 as i32) })) as u32);
            (*(phys_enc)).enc_spinlock = (*(p)).enc_spinlock;
            (*(phys_enc)).vblank_ctl_lock = (*(p)).vblank_ctl_lock;
            (*(phys_enc)).comp_type = (*(p)).comp_type;
            (*(phys_enc)).kickoff_timeout_ms = (((84 as i32)) as u32);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((23 as i32)))) { break '__kf_loop_1; }
                    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset((i) as isize))) as *mut sde_encoder_irq);
                    INIT_LIST_HEAD((((&raw mut ((*(irq)).cb).list)) as *mut list_head));
                    (*(irq)).irq_idx = ((22 as i32)).wrapping_neg();
                    (*(irq)).hw_idx = ((22 as i32)).wrapping_neg();
                    ((*(irq)).cb).arg = ((phys_enc) as *mut core::ffi::c_void);
                }
            }
            if is_lb_display {
                break '__lbl_skip_irq_init;
            }
            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_encoder_irq);
            (*(irq)).name = ((b"vsync_irq\0".as_ptr()) as *const u8);
            (*(irq)).intr_type = (((9 as i32)) as u32);
            (*(irq)).intr_idx = (0 as u32);
            ((*(irq)).cb).func = Some(sde_encoder_phys_vid_vblank_irq);
            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((22 as i32)) as isize))) as *mut sde_encoder_irq);
            (*(irq)).name = ((b"te_deassert\0".as_ptr()) as *const u8);
            (*(irq)).intr_type = (((34 as i32)) as u32);
            (*(irq)).intr_idx = (((22 as i32)) as u32);
            ((*(irq)).cb).func = Some(sde_encoder_phys_vid_te_irq);
            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((3 as i32)) as isize))) as *mut sde_encoder_irq);
            (*(irq)).name = ((b"wd_irq\0".as_ptr()) as *const u8);
            (*(irq)).intr_type = (((16 as i32)) as u32);
            (*(irq)).intr_idx = (((3 as i32)) as u32);
            ((*(irq)).cb).func = Some(sde_encoder_phys_vid_wb_irq);
            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((2 as i32)) as isize))) as *mut sde_encoder_irq);
            (*(irq)).name = ((b"underrun\0".as_ptr()) as *const u8);
            (*(irq)).intr_type = (((8 as i32)) as u32);
            (*(irq)).intr_idx = (((2 as i32)) as u32);
            ((*(irq)).cb).func = Some(sde_encoder_phys_vid_underrun_irq);
            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((4 as i32)) as isize))) as *mut sde_encoder_irq);
            (*(irq)).name = ((b"esync_irq\0".as_ptr()) as *const u8);
            (*(irq)).intr_type = (((39 as i32)) as u32);
            (*(irq)).intr_idx = (((4 as i32)) as u32);
            ((*(irq)).cb).func = Some(sde_encoder_phys_vid_esync_emsync_irq);
            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((5 as i32)) as isize))) as *mut sde_encoder_irq);
            (*(irq)).name = ((b"esync_vsync_irq\0".as_ptr()) as *const u8);
            (*(irq)).intr_type = (((40 as i32)) as u32);
            (*(irq)).intr_idx = (((5 as i32)) as u32);
            ((*(irq)).cb).func = Some(sde_encoder_phys_vid_esync_vsync_irq);
            atomic_set((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), (0 as i32));
            {
                __init_waitqueue_head((((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head), ((b"&phys_enc->pending_kickoff_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
        } // label: skip_irq_init
        (*(phys_enc)).enable_state = (((1 as i32)) as u32);
        hrtimer_setup((((&raw mut ((*(phys_enc)).sde_vrr_cfg).freq_step_timer)) as *mut hrtimer), Some(sde_encoder_phys_vid_freq_step_callback), (1 as i32), (((1 as i32)) as u32));
        hrtimer_setup((((&raw mut ((*(phys_enc)).sde_vrr_cfg).arp_transition_timer)) as *mut hrtimer), Some(sde_encoder_phys_vid_arp_transition_timer_cb), (1 as i32), (((1 as i32)) as u32));
        hrtimer_setup((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer), Some(sde_encoder_phys_phys_self_refresh_helper), (1 as i32), (((1 as i32)) as u32));
        hrtimer_setup((((&raw mut ((*(phys_enc)).sde_vrr_cfg).backlight_timer)) as *mut hrtimer), Some(sde_encoder_phys_backlight_timer_cb), (1 as i32), (((1 as i32)) as u32));
        hrtimer_setup((((&raw mut (*(phys_enc)).empulse_backup_timer)) as *mut hrtimer), Some(sde_encoder_phys_vid_esync_backup_sim), (1 as i32), (((1 as i32)) as u32));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d created intf idx:%d\n\0".as_ptr()) as *const u8), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).parent).is_null())) { ((*(((*(vid_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if ((!(vid_enc).is_null()) && (!(((*(vid_enc)).base).hw_intf).is_null())) { (((*(((*(vid_enc)).base).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(p)).intf_idx);
            } else {
                (0 as i32);
            }
        }
        return phys_enc;
    } // label: fail
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to create encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_vid_init\0".as_ptr()) as *const u8), (3079 as i32)) };
    if !(vid_enc).is_null() {
        sde_encoder_phys_vid_destroy(phys_enc);
    }
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut sde_encoder_phys);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys)
}

