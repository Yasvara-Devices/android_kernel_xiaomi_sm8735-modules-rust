// ===========================================================================
// LAYER 1: Module Core Logic — dsi_drm
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_drm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t114_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut default_priv_info: dsi_display_mode_priv_info = unsafe { { let mut __init: dsi_display_mode_priv_info = core::mem::zeroed();
__init.panel_jitter_numer = (((2 as i32)) as u32);
__init.panel_jitter_denom = (((1 as i32)) as u32);
__init.panel_prefill_lines = (((25 as i32)) as u32);
__init.dsc_enabled = ((0 as i32)) != 0;
__init } };
    pub static dsi_bridge_ops: drm_bridge_funcs = unsafe { { let mut __init: drm_bridge_funcs = core::mem::zeroed();
__init.attach = Some(dsi_bridge_attach);
__init.mode_fixup = Some(dsi_bridge_mode_fixup);
__init.atomic_pre_enable = Some(dsi_bridge_pre_enable);
__init.atomic_enable = Some(dsi_bridge_enable);
__init.atomic_disable = Some(dsi_bridge_disable);
__init.atomic_post_disable = Some(dsi_bridge_post_disable);
__init.atomic_create_state = Some(drm_atomic_helper_bridge_create_state);
__init.atomic_duplicate_state = Some(drm_atomic_helper_bridge_duplicate_state);
__init.atomic_destroy_state = Some(drm_atomic_helper_bridge_destroy_state);
__init.mode_set = Some(dsi_bridge_mode_set);
__init } };
    pub static mut msm_spr_pack_type_str: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"\0".as_ptr()) as *const u8);
__init[1] = ((b"pentile\0".as_ptr()) as *const u8);
__init[2] = ((b"rgbw\0".as_ptr()) as *const u8);
__init[3] = ((b"yygm\0".as_ptr()) as *const u8);
__init[4] = ((b"yygw\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_spr_pack_type_mode_str: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"None\0".as_ptr()) as *const u8);
__init[1] = ((b"RG-BG Type A\0".as_ptr()) as *const u8);
__init[2] = ((b"BG-RG Type A\0".as_ptr()) as *const u8);
__init[3] = ((b"GR-GB Type A\0".as_ptr()) as *const u8);
__init[4] = ((b"GB-GR Type A\0".as_ptr()) as *const u8);
__init[5] = ((b"RG-BG Type B\0".as_ptr()) as *const u8);
__init[6] = ((b"BG-RG Type B\0".as_ptr()) as *const u8);
__init[7] = ((b"GR-GB Type B\0".as_ptr()) as *const u8);
__init[8] = ((b"GB-GR Type B\0".as_ptr()) as *const u8);
__init } };
}
use __globals::default_priv_info;
use __globals::dsi_bridge_ops;
use __globals::msm_spr_pack_type_str;
use __globals::msm_spr_pack_type_mode_str;

// source line 44
unsafe extern "C" fn convert_to_dsi_mode(mut drm_mode: *const drm_display_mode, mut dsi_mode: *mut dsi_display_mode) {
    memset(((dsi_mode) as *mut core::ffi::c_void), (0 as i32), (208u64));
    ((*(dsi_mode)).timing).h_active = (((*(drm_mode)).hdisplay) as u32);
    ((*(dsi_mode)).timing).h_back_porch = (((((((*(drm_mode)).htotal) as i32)).wrapping_sub((((*(drm_mode)).hsync_end) as i32)))) as u32);
    ((*(dsi_mode)).timing).h_sync_width = (((((*(drm_mode)).htotal) as u32)).wrapping_sub((((((*(drm_mode)).hsync_start) as u32)).wrapping_add(((*(dsi_mode)).timing).h_back_porch))));
    ((*(dsi_mode)).timing).h_front_porch = (((((((*(drm_mode)).hsync_start) as i32)).wrapping_sub((((*(drm_mode)).hdisplay) as i32)))) as u32);
    ((*(dsi_mode)).timing).h_skew = (((*(drm_mode)).hskew) as u32);
    ((*(dsi_mode)).timing).v_active = (((*(drm_mode)).vdisplay) as u32);
    ((*(dsi_mode)).timing).v_back_porch = (((((((*(drm_mode)).vtotal) as i32)).wrapping_sub((((*(drm_mode)).vsync_end) as i32)))) as u32);
    ((*(dsi_mode)).timing).v_sync_width = (((((*(drm_mode)).vtotal) as u32)).wrapping_sub((((((*(drm_mode)).vsync_start) as u32)).wrapping_add(((*(dsi_mode)).timing).v_back_porch))));
    ((*(dsi_mode)).timing).v_front_porch = (((((((*(drm_mode)).vsync_start) as i32)).wrapping_sub((((*(drm_mode)).vdisplay) as i32)))) as u32);
    ((*(dsi_mode)).timing).refresh_rate = ((drm_mode_vrefresh(drm_mode)) as u32);
    ((*(dsi_mode)).timing).h_sync_polarity = (!((!(((((*(drm_mode)).flags) & ((((1 as i32)) as u32)))) != 0))));
    ((*(dsi_mode)).timing).v_sync_polarity = (!((!(((((*(drm_mode)).flags) & ((((4 as i32)) as u32)))) != 0))));
}

// source line 73
unsafe extern "C" fn msm_parse_mode_priv_info(mut msm_mode: *const msm_display_mode, mut dsi_mode: *mut dsi_display_mode) {
    (*(dsi_mode)).priv_info = (((*(msm_mode)).private) as *mut dsi_display_mode_priv_info);
    if !((*(dsi_mode)).priv_info).is_null() {
        ((*(dsi_mode)).timing).dsc_enabled = (*((*(dsi_mode)).priv_info)).dsc_enabled;
        ((*(dsi_mode)).timing).dsc = (((&raw mut (*((*(dsi_mode)).priv_info)).dsc)) as *mut msm_display_dsc_info);
        ((*(dsi_mode)).timing).vdc_enabled = (*((*(dsi_mode)).priv_info)).vdc_enabled;
        ((*(dsi_mode)).timing).vdc = (((&raw mut (*((*(dsi_mode)).priv_info)).vdc)) as *mut msm_display_vdc_info);
        ((*(dsi_mode)).timing).pclk_scale = (*((*(dsi_mode)).priv_info)).pclk_scale;
        ((*(dsi_mode)).timing).clk_rate_hz = (*((*(dsi_mode)).priv_info)).clk_rate_hz;
    }
    if msm_is_mode_seamless(msm_mode) {
        { let __lp = ((&raw mut (*(dsi_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if msm_is_mode_dynamic_fps(msm_mode) {
        { let __lp = ((&raw mut (*(dsi_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if msm_needs_vblank_pre_modeset(msm_mode) {
        { let __lp = ((&raw mut (*(dsi_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if msm_is_mode_seamless_dms(msm_mode) {
        { let __lp = ((&raw mut (*(dsi_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if msm_is_mode_seamless_vrr(msm_mode) {
        { let __lp = ((&raw mut (*(dsi_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if msm_is_mode_seamless_poms_to_vid(msm_mode) {
        { let __lp = ((&raw mut (*(dsi_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if msm_is_mode_seamless_poms_to_cmd(msm_mode) {
        { let __lp = ((&raw mut (*(dsi_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if msm_is_mode_seamless_dyn_clk(msm_mode) {
        { let __lp = ((&raw mut (*(dsi_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if msm_is_mode_bpp_switch(msm_mode) {
        { let __lp = ((&raw mut (*(dsi_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_convert_to_drm_mode(mut dsi_mode: *const dsi_display_mode, mut drm_mode: *mut drm_display_mode) {
    let mut panel_caps: *mut u8 = ((b"vid\0".as_ptr()) as *mut u8);
    if ((((((*(dsi_mode)).panel_mode_caps) & ((((1 as i32)) as u32)))) != 0) && (((((*(dsi_mode)).panel_mode_caps) & ((((2 as i32)) as u32)))) != 0)) {
        panel_caps = ((b"vid_cmd\0".as_ptr()) as *mut u8);
    } else {
        if ((((*(dsi_mode)).panel_mode_caps) & ((((1 as i32)) as u32)))) != 0 {
            panel_caps = ((b"vid\0".as_ptr()) as *mut u8);
        } else {
            if ((((*(dsi_mode)).panel_mode_caps) & ((((2 as i32)) as u32)))) != 0 {
                panel_caps = ((b"cmd\0".as_ptr()) as *mut u8);
            }
        }
    }
    memset(((drm_mode) as *mut core::ffi::c_void), (0 as i32), (120u64));
    (*(drm_mode)).hdisplay = ((((*(dsi_mode)).timing).h_active) as u16);
    (*(drm_mode)).hsync_start = (((((((*(drm_mode)).hdisplay) as u32)).wrapping_add(((*(dsi_mode)).timing).h_front_porch))) as u16);
    (*(drm_mode)).hsync_end = (((((((*(drm_mode)).hsync_start) as u32)).wrapping_add(((*(dsi_mode)).timing).h_sync_width))) as u16);
    (*(drm_mode)).htotal = (((((((*(drm_mode)).hsync_end) as u32)).wrapping_add(((*(dsi_mode)).timing).h_back_porch))) as u16);
    (*(drm_mode)).hskew = ((((*(dsi_mode)).timing).h_skew) as u16);
    (*(drm_mode)).vdisplay = ((((*(dsi_mode)).timing).v_active) as u16);
    (*(drm_mode)).vsync_start = (((((((*(drm_mode)).vdisplay) as u32)).wrapping_add(((*(dsi_mode)).timing).v_front_porch))) as u16);
    (*(drm_mode)).vsync_end = (((((((*(drm_mode)).vsync_start) as u32)).wrapping_add(((*(dsi_mode)).timing).v_sync_width))) as u16);
    (*(drm_mode)).vtotal = (((((((*(drm_mode)).vsync_end) as u32)).wrapping_add(((*(dsi_mode)).timing).v_back_porch))) as u16);
    (*(drm_mode)).clock = (((((((((((*(drm_mode)).htotal) as i32)).wrapping_mul((((*(drm_mode)).vtotal) as i32)))) as u32)).wrapping_mul(((*(dsi_mode)).timing).refresh_rate))) as i32);
    { let __lp = ((&raw mut (*(drm_mode)).clock)) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (1000 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    if ((*(dsi_mode)).timing).h_sync_polarity {
        { let __lp = ((&raw mut (*(drm_mode)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((*(dsi_mode)).timing).v_sync_polarity {
        { let __lp = ((&raw mut (*(drm_mode)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    snprintf((((&raw mut (*(drm_mode)).name)) as *mut u8), (((32 as i32)) as u64), ((b"%dx%dx%d%s\0".as_ptr()) as *const u8), (((*(drm_mode)).hdisplay) as i32), (((*(drm_mode)).vdisplay) as i32), drm_mode_vrefresh(((drm_mode) as *const drm_display_mode)), panel_caps);
    if ((((*(dsi_mode)).mi_timing).ddic_mode) != ((0 as u32))) {
        snprintf(((((&raw mut (*(drm_mode)).name)) as *mut u8)).wrapping_offset((strlen((((((&raw mut (*(drm_mode)).name)) as *mut u8)) as *const u8))) as isize), (((((32 as i32)) as u64)).wrapping_sub(strlen((((((&raw mut (*(drm_mode)).name)) as *mut u8)) as *const u8)))), ((b"@%dx%d%s\0".as_ptr()) as *const u8), ((*(dsi_mode)).mi_timing).sf_refresh_rate, ((*(dsi_mode)).mi_timing).ddic_min_refresh_rate, get_ddic_mode_name(((*(dsi_mode)).mi_timing).ddic_mode));
    }
}

// source line 162
unsafe extern "C" fn dsi_convert_to_msm_mode(mut dsi_mode: *const dsi_display_mode, mut msm_mode: *mut msm_display_mode) {
    (*(msm_mode)).private_flags = (0 as u32);
    (*(msm_mode)).private = (((((*(dsi_mode)).priv_info) as *mut i32)) as *mut u32);
    if ((((*(dsi_mode)).dsi_mode_flags) & ((((1 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(msm_mode)).private_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(dsi_mode)).dsi_mode_flags) & ((((2 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(msm_mode)).private_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(dsi_mode)).dsi_mode_flags) & ((((4 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(msm_mode)).private_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(dsi_mode)).dsi_mode_flags) & ((((8 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(msm_mode)).private_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(dsi_mode)).dsi_mode_flags) & ((((16 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(msm_mode)).private_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(dsi_mode)).dsi_mode_flags) & ((((128 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(msm_mode)).private_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(dsi_mode)).dsi_mode_flags) & ((((256 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(msm_mode)).private_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(dsi_mode)).dsi_mode_flags) & ((((32 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(msm_mode)).private_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(dsi_mode)).dsi_mode_flags) & ((((512 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(msm_mode)).private_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 188
unsafe extern "C" fn dsi_bridge_attach(mut bridge: *mut drm_bridge, mut encoder: *mut drm_encoder, mut flags: u32) -> i32 {
    let mut c_bridge: *mut dsi_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    if (!(!(bridge).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%d] attached\n\0".as_ptr()) as *const u8), (*(c_bridge)).id);
    return (0 as i32);
}

// source line 205
unsafe extern "C" fn dsi_bridge_pre_enable(mut bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut c_bridge: *mut dsi_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    if (!(!(bridge).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return;
    }
    if (((((!(!(c_bridge).is_null()))) || ((!(!((*(c_bridge)).display).is_null()))))) || ((!(!((*((*(c_bridge)).display)).panel).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Incorrect bridge details\n\0".as_ptr()) as *const u8));
        return;
    }
    display = (*(c_bridge)).display;
    if drm_crtc_state::__bf_get_active_changed((((*((*((*(bridge)).encoder)).crtc)).state) as *const drm_crtc_state)) {
        atomic_set((((&raw mut (*((*((*(c_bridge)).display)).panel)).esd_recovery_pending)) as *mut atomic_t), (0 as i32));
    }
    rc = dsi_display_set_mode((*(c_bridge)).display, (((&raw mut (*(c_bridge)).dsi_mode)) as *mut dsi_display_mode), (0 as u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%d] failed to perform a mode set, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc);
        return;
    }
    if (((((*(c_bridge)).dsi_mode).dsi_mode_flags) & ((((49 as i32)) as u32)))) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%d] seamless pre-enable\n\0".as_ptr()) as *const u8), (*(c_bridge)).id);
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_prepare\0".as_ptr()) as *const u8), (0 as i32));
    rc = dsi_display_prepare((*(c_bridge)).display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%d] DSI display prepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc);
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_prepare\0".as_ptr()) as *const u8), (0 as i32));
        return;
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_prepare\0".as_ptr()) as *const u8), (0 as i32));
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_enable\0".as_ptr()) as *const u8), (0 as i32));
    rc = dsi_display_enable((*(c_bridge)).display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%d] DSI display enable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc);
        dsi_display_unprepare((*(c_bridge)).display);
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_enable\0".as_ptr()) as *const u8), (0 as i32));
    rc = dsi_display_splash_res_cleanup((*(c_bridge)).display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Continuous splash pipeline cleanup failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
    }
    sde_connector_update_panel_dead((*(display)).drm_conn, (!((*((*(display)).panel)).panel_initialized)));
}

// source line 274
unsafe extern "C" fn dsi_bridge_enable(mut bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut c_bridge: *mut dsi_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    if (!(!(bridge).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(c_bridge)).dsi_mode).dsi_mode_flags) & ((((49 as i32)) as u32)))) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%d] seamless enable\n\0".as_ptr()) as *const u8), (*(c_bridge)).id);
        return;
    }
    display = (*(c_bridge)).display;
    rc = dsi_display_post_enable(display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%d] DSI display post enabled failed, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc);
    }
    if !(display).is_null() {
        (*(display)).enabled = ((1 as i32)) != 0;
    }
    if ((!(display).is_null()) && (!((*(display)).drm_conn).is_null())) {
        sde_connector_helper_bridge_enable((*(display)).drm_conn);
        if (*(display)).poms_pending {
            (*(display)).poms_pending = ((0 as i32)) != 0;
            sde_connector_schedule_status_work((*(display)).drm_conn, ((1 as i32)) != 0);
        }
    }
    rc = mi_dsi_display_esd_irq_ctrl((*(c_bridge)).display, ((1 as i32)) != 0);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[%d] DSI display enable esd irq failed, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc) };
    }
}

// source line 319
unsafe extern "C" fn dsi_bridge_disable(mut bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut c_bridge: *mut dsi_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    if (!(!(bridge).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return;
    }
    display = (*(c_bridge)).display;
    if !(display).is_null() {
        (*(display)).enabled = ((0 as i32)) != 0;
    }
    rc = mi_dsi_display_esd_irq_ctrl((*(c_bridge)).display, ((0 as i32)) != 0);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[%d] DSI display disable esd irq failed, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc) };
    }
    if ((!(display).is_null()) && (!((*(display)).drm_conn).is_null())) {
        conn_state = { {
}
((((((((*((*(display)).drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
        if (!(!(conn_state).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return;
        }
        (*(display)).poms_pending = msm_is_mode_seamless_poms((((((&raw mut (*(conn_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode));
        sde_connector_helper_bridge_disable((*(display)).drm_conn);
    }
    rc = dsi_display_pre_disable((*(c_bridge)).display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%d] DSI display pre disable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc);
    }
}

// source line 363
unsafe extern "C" fn dsi_bridge_post_disable(mut bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut c_bridge: *mut dsi_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    if (!(!(bridge).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return;
    }
    display = (*(c_bridge)).display;
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_bridge_post_disable\0".as_ptr()) as *const u8), (0 as i32));
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_disable\0".as_ptr()) as *const u8), (0 as i32));
    rc = dsi_display_disable((*(c_bridge)).display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%d] DSI display disable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc);
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_disable\0".as_ptr()) as *const u8), (0 as i32));
        return;
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_disable\0".as_ptr()) as *const u8), (0 as i32));
    if ((!(display).is_null()) && (!((*(display)).drm_conn).is_null())) {
        sde_connector_helper_bridge_post_disable((*(display)).drm_conn);
    }
    rc = dsi_display_unprepare((*(c_bridge)).display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%d] DSI display unprepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc);
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_bridge_post_disable\0".as_ptr()) as *const u8), (0 as i32));
        return;
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_bridge_post_disable\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 401
unsafe extern "C" fn dsi_bridge_mode_set(mut bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *const drm_display_mode) {
    let mut rc: i32 = (0 as i32);
    let mut c_bridge: *mut dsi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_bridge);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (((((!(!(bridge).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(adjusted_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return;
    }
    c_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    if (!(!(c_bridge).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid dsi bridge\n\0".as_ptr()) as *const u8));
        return;
    }
    display = (*(c_bridge)).display;
    if (((((!(!(display).is_null()))) || ((!(!((*(display)).drm_conn).is_null()))))) || ((!(!((*((*(display)).drm_conn)).state).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display\n\0".as_ptr()) as *const u8));
        return;
    }
    memset((((((&raw mut (*(c_bridge)).dsi_mode)) as *mut dsi_display_mode)) as *mut core::ffi::c_void), (0 as i32), (208u64));
    convert_to_dsi_mode(adjusted_mode, (((&raw mut (*(c_bridge)).dsi_mode)) as *mut dsi_display_mode));
    conn = sde_encoder_get_connector((*(bridge)).dev, (*(bridge)).encoder);
    if (!(!(conn).is_null())) {
        return;
    }
    conn_state = { {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (!(!(conn_state).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid connector state\n\0".as_ptr()) as *const u8));
        return;
    }
    mi_sde_connector_state_get_mi_mode_info((((&raw mut (*(conn_state)).base)) as *mut drm_connector_state), (((&raw mut ((*(c_bridge)).dsi_mode).mi_timing)) as *mut mi_mode_info));
    msm_parse_mode_priv_info((((((&raw mut (*(conn_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode), (((&raw mut (*(c_bridge)).dsi_mode)) as *mut dsi_display_mode));
    rc = dsi_display_restore_bit_clk(display, (((&raw mut (*(c_bridge)).dsi_mode)) as *mut dsi_display_mode));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] bit clk rate cannot be restored\n\0".as_ptr()) as *const u8), (*(display)).name);
        return;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: clk_rate: %llu\n\0".as_ptr()) as *const u8), (((*(c_bridge)).dsi_mode).timing).clk_rate_hz);
}

// source line 455
unsafe extern "C" fn _dsi_bridge_mode_validate_and_fixup(mut bridge: *mut drm_bridge, mut crtc_state: *mut drm_crtc_state, mut display: *mut dsi_display, mut adj_mode: *mut dsi_display_mode) -> bool {
    let mut rc: i32 = (0 as i32);
    let mut c_bridge: *mut dsi_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    let mut cur_dsi_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut old_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut cur_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    if (((((!(!((*(bridge)).encoder).is_null()))) || ((!(!((*((*(bridge)).encoder)).crtc).is_null()))))) || ((!(!((*(crtc_state)).crtc).is_null())))) {
        return ((0 as i32)) != 0;
    }
    cur_mode = (((&raw mut (*((*((*(crtc_state)).crtc)).state)).mode)) as *mut drm_display_mode);
    old_conn_state = { {
}
((((((((*((*(display)).drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    convert_to_dsi_mode(((cur_mode) as *const drm_display_mode), (((&raw mut (cur_dsi_mode))) as *mut dsi_display_mode));
    msm_parse_mode_priv_info((((((&raw mut (*(old_conn_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode), (((&raw mut (cur_dsi_mode))) as *mut dsi_display_mode));
    (cur_dsi_mode).pixel_format_caps = ((*((*(display)).panel)).host_config).dst_format;
    if !((cur_dsi_mode).priv_info).is_null() {
        rc = dsi_display_restore_bit_clk(display, (((&raw mut (cur_dsi_mode))) as *mut dsi_display_mode));
        if (rc) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: couldn't restore dsi bit clk\0".as_ptr()) as *const u8));
            return (rc) != 0;
        }
    }
    rc = dsi_display_validate_mode_change((*(c_bridge)).display, (((&raw mut (cur_dsi_mode))) as *mut dsi_display_mode), adj_mode);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] seamless mode mismatch failure rc=%d\n\0".as_ptr()) as *const u8), (*((*(c_bridge)).display)).name, rc);
        return (rc) != 0;
    }
    if ((((((*(adj_mode)).dsi_mode_flags) & ((((8 as i32)) as u32)))) != 0) && ((((drm_crtc_state::__bf_get_active_changed(((crtc_state) as *const drm_crtc_state))) as i32)) != 0)) {
        { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    if (((((((((((!(dsi_display_mode_match((((((&raw mut (cur_dsi_mode))) as *mut dsi_display_mode)) as *const dsi_display_mode), adj_mode, (((3 as i32)) as u32))))) && ((!(((((*(adj_mode)).dsi_mode_flags) & ((((16 as i32)) as u32)))) != 0))))) && ((!(((((*(adj_mode)).dsi_mode_flags) & ((((32 as i32)) as u32)))) != 0))))) && ((!(((((*(adj_mode)).dsi_mode_flags) & ((((128 as i32)) as u32)))) != 0))))) && ((!(((((*(adj_mode)).dsi_mode_flags) & ((((256 as i32)) as u32)))) != 0))))) && ((((!(drm_crtc_state::__bf_get_active_changed(((crtc_state) as *const drm_crtc_state))))) || (((((*(display)).is_cont_splash_enabled) as i32)) != 0)))) {
        { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dsi_bridge_mode_validate_and_fixup\0".as_ptr()) as *const u8), (514 as i32), ((-1i128) as i32), (17476 as i32), ((*(adj_mode)).timing).h_active, ((*(adj_mode)).timing).v_active, ((*(adj_mode)).timing).refresh_rate, (*(adj_mode)).pixel_clk_khz, (*(adj_mode)).panel_mode_caps, (3235823343 as u32));
    }
    return (rc) != 0;
}

// source line 520
unsafe extern "C" fn dsi_bridge_mode_fixup(mut bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *mut drm_display_mode) -> bool {
    let mut rc: i32 = (0 as i32);
    let mut c_bridge: *mut dsi_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut dsi_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut panel_dsi_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut drm_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut new_sub_mode: msm_sub_mode = core::mem::zeroed::<msm_sub_mode>();
    crtc_state = { {
}
(((((((mode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc_state) };
    if (((((!(!(bridge).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(adjusted_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    display = (*(c_bridge)).display;
    if (((((!(!(display).is_null()))) || ((!(!((*(display)).drm_conn).is_null()))))) || ((!(!((*((*(display)).drm_conn)).state).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    drm_conn_state = drm_atomic_get_new_connector_state((((*(crtc_state)).state) as *const drm_atomic_commit), (*(display)).drm_conn);
    conn_state = { {
}
(((((((drm_conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (!(!(conn_state).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((!((*(display)).panel).is_null()) && ((!(((*((*(display)).panel)).num_timing_nodes) != 0)))) {
        (*(adjusted_mode)) = (*(mode));
        ((*(conn_state)).msm_mode).base = adjusted_mode;
        ((*(conn_state)).msm_mode).private = (((((((&raw mut (default_priv_info))) as *mut dsi_display_mode_priv_info)) as *mut i32)) as *mut u32);
        ((*(conn_state)).msm_mode).private_flags = (0 as u32);
        return ((1 as i32)) != 0;
    }
    convert_to_dsi_mode(mode, (((&raw mut (dsi_mode))) as *mut dsi_display_mode));
    msm_parse_mode_priv_info((((((&raw mut (*(conn_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode), (((&raw mut (dsi_mode))) as *mut dsi_display_mode));
    (new_sub_mode).dsc_mode = (((if ((!(drm_conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((drm_conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((43 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    (new_sub_mode).pixel_format_mode = (((if ((!(drm_conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((drm_conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((47 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    rc = dsi_display_find_mode(display, (((&raw mut (dsi_mode))) as *mut dsi_display_mode), (((&raw mut (new_sub_mode))) as *mut msm_sub_mode), (((&raw mut (panel_dsi_mode))) as *mut *mut dsi_display_mode));
    if (rc) != 0 {
        return (rc) != 0;
    }
    (dsi_mode).priv_info = (*(panel_dsi_mode)).priv_info;
    (dsi_mode).dsi_mode_flags = (*(panel_dsi_mode)).dsi_mode_flags;
    (dsi_mode).panel_mode_caps = (*(panel_dsi_mode)).panel_mode_caps;
    (dsi_mode).pixel_format_caps = (*(panel_dsi_mode)).pixel_format_caps;
    memcpy((((((&raw mut (dsi_mode).mi_timing)) as *mut mi_mode_info)) as *mut core::ffi::c_void), (((((&raw mut (*(panel_dsi_mode)).mi_timing)) as *mut mi_mode_info)) as *const core::ffi::c_void), (16u64));
    ((dsi_mode).timing).dsc_enabled = (*((dsi_mode).priv_info)).dsc_enabled;
    ((dsi_mode).timing).dsc = (((&raw mut (*((dsi_mode).priv_info)).dsc)) as *mut msm_display_dsc_info);
    rc = dsi_display_restore_bit_clk(display, (((&raw mut (dsi_mode))) as *mut dsi_display_mode));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] bit clk rate cannot be restored\n\0".as_ptr()) as *const u8), (*(display)).name);
        return ((0 as i32)) != 0;
    }
    rc = dsi_display_update_dyn_bit_clk(display, (((&raw mut (dsi_mode))) as *mut dsi_display_mode));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to update bit clock\n\0".as_ptr()) as *const u8), (*(display)).name);
        return ((0 as i32)) != 0;
    }
    rc = dsi_display_validate_mode((*(c_bridge)).display, (((&raw mut (dsi_mode))) as *mut dsi_display_mode), (((1 as i32)) as u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%d] mode is not valid, rc=%d\n\0".as_ptr()) as *const u8), (*(c_bridge)).id, rc);
        return ((0 as i32)) != 0;
    }
    rc = ((_dsi_bridge_mode_validate_and_fixup(bridge, crtc_state, display, (((&raw mut (dsi_mode))) as *mut dsi_display_mode))) as i32);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to validate dsi bridge mode.\n\0".as_ptr()) as *const u8), (*(display)).name);
        return ((0 as i32)) != 0;
    }
    if (((((drm_crtc_state::__bf_get_active_changed(((crtc_state) as *const drm_crtc_state))) as i32)) != 0) && (((((((((((dsi_mode).dsi_mode_flags) & ((((16 as i32)) as u32)))) != 0) || (((((dsi_mode).dsi_mode_flags) & ((((32 as i32)) as u32)))) != 0))) || (((((dsi_mode).dsi_mode_flags) & ((((128 as i32)) as u32)))) != 0))) || (((((dsi_mode).dsi_mode_flags) & ((((256 as i32)) as u32)))) != 0)))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: seamless upon active changed 0x%x %d\n\0".as_ptr()) as *const u8), (dsi_mode).dsi_mode_flags, ((drm_crtc_state::__bf_get_active_changed(((crtc_state) as *const drm_crtc_state))) as i32));
        return ((0 as i32)) != 0;
    }
    dsi_convert_to_drm_mode((((((&raw mut (dsi_mode))) as *mut dsi_display_mode)) as *const dsi_display_mode), adjusted_mode);
    dsi_convert_to_msm_mode((((((&raw mut (dsi_mode))) as *mut dsi_display_mode)) as *const dsi_display_mode), (((&raw mut (*(conn_state)).msm_mode)) as *mut msm_display_mode));
    return ((1 as i32)) != 0;
}

// source line 634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_drm_get_dfps_maxfps(mut display: *mut core::ffi::c_void) -> u32 {
    let mut dfps_maxfps: u32 = (0 as u32);
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if ((((((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null()))) && ((((*((*(dsi_display)).panel)).panel_mode) == ((((1 as i32)) as u32)))))) && (((((*((*(dsi_display)).panel)).dfps_caps).r#type) == ((((4 as i32)) as u32))))) {
        dfps_maxfps = ((*((*(dsi_display)).panel)).dfps_caps).max_refresh_rate;
    }
    return dfps_maxfps;
}

// source line 656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_get_lm_from_mode(mut display: *mut core::ffi::c_void, mut drm_mode: *const drm_display_mode) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut dsi_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut panel_dsi_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(dsi_display).is_null()))) || ((!(!(drm_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params %d %d\n\0".as_ptr()) as *const u8), (((!(!(display).is_null()))) as i32), (((!(!(drm_mode).is_null()))) as i32));
        return rc;
    }
    convert_to_dsi_mode(drm_mode, (((&raw mut (dsi_mode))) as *mut dsi_display_mode));
    rc = dsi_display_find_mode(dsi_display, (((&raw mut (dsi_mode))) as *mut dsi_display_mode), (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_sub_mode), (((&raw mut (panel_dsi_mode))) as *mut *mut dsi_display_mode));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: mode not found %d\n\0".as_ptr()) as *const u8), rc);
        drm_mode_debug_printmodeline(drm_mode);
        return rc;
    }
    return ((((*((*(panel_dsi_mode)).priv_info)).topology).num_lm) as i32);
}

// source line 679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_get_mode_info(mut connector: *mut drm_connector, mut drm_mode: *const drm_display_mode, mut sub_mode: *mut msm_sub_mode, mut mode_info: *mut msm_mode_info, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut partial_dsi_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut dsi_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut timing: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut src_bpp: i32 = 0 as i32;
    let mut tar_bpp: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (((!(!(drm_mode).is_null()))) || ((!(!(mode_info).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    convert_to_dsi_mode(drm_mode, (((&raw mut (partial_dsi_mode))) as *mut dsi_display_mode));
    rc = dsi_display_find_mode(dsi_display, (((&raw mut (partial_dsi_mode))) as *mut dsi_display_mode), sub_mode, (((&raw mut (dsi_mode))) as *mut *mut dsi_display_mode));
    if (((((((rc) != 0) || ((!(!((*(dsi_mode)).priv_info).is_null()))))) || ((!(!(dsi_display).is_null()))))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    memset(((mode_info) as *mut core::ffi::c_void), (0 as i32), (928u64));
    timing = (((&raw mut (*(dsi_mode)).timing)) as *mut dsi_mode_info);
    (*(mode_info)).frame_rate = ((*(dsi_mode)).timing).refresh_rate;
    (*(mode_info)).vtotal = (((((((*(timing)).v_active).wrapping_add((*(timing)).v_back_porch))).wrapping_add((*(timing)).v_sync_width))).wrapping_add((*(timing)).v_front_porch));
    (*(mode_info)).prefill_lines = (*((*(dsi_mode)).priv_info)).panel_prefill_lines;
    (*(mode_info)).jitter_numer = (*((*(dsi_mode)).priv_info)).panel_jitter_numer;
    (*(mode_info)).jitter_denom = (*((*(dsi_mode)).priv_info)).panel_jitter_denom;
    (*(mode_info)).dfps_maxfps = dsi_drm_get_dfps_maxfps(display);
    (*(mode_info)).panel_mode_caps = (*(dsi_mode)).panel_mode_caps;
    (*(mode_info)).bpp = (*(dsi_mode)).bpp;
    (*(mode_info)).pixel_format_caps = (*(dsi_mode)).pixel_format_caps;
    (*(mode_info)).mdp_transfer_time_us = (*((*(dsi_mode)).priv_info)).mdp_transfer_time_us;
    (*(mode_info)).mdp_transfer_time_us_min = (*((*(dsi_mode)).priv_info)).mdp_transfer_time_us_min;
    (*(mode_info)).mdp_transfer_time_us_max = (*((*(dsi_mode)).priv_info)).mdp_transfer_time_us_max;
    (*(mode_info)).disable_rsc_solver = (*((*(dsi_mode)).priv_info)).disable_rsc_solver;
    (*(mode_info)).qsync_min_fps = ((*(dsi_mode)).timing).qsync_min_fps;
    (*(mode_info)).avr_step_fps = ((*(dsi_mode)).timing).avr_step_fps;
    (*(mode_info)).wd_jitter = (*((*(dsi_mode)).priv_info)).wd_jitter;
    (*(mode_info)).te_pulse_width_us = ((*(dsi_mode)).timing).te_pulse_width_us;
    memcpy((((((&raw mut (*(mode_info)).topology)) as *mut msm_display_topology)) as *mut core::ffi::c_void), (((((&raw mut (*((*(dsi_mode)).priv_info)).topology)) as *mut msm_display_topology)) as *const core::ffi::c_void), (16u64));
    if (((*((*(dsi_mode)).priv_info)).bit_clk_list).count) != 0 {
        let mut dyn_clk_list: *mut msm_dyn_clk_list = (((&raw mut (*(mode_info)).dyn_clk_list)) as *mut msm_dyn_clk_list);
        (*(dyn_clk_list)).rates = ((*((*(dsi_mode)).priv_info)).bit_clk_list).rates;
        (*(dyn_clk_list)).count = ((*((*(dsi_mode)).priv_info)).bit_clk_list).count;
        (*(dyn_clk_list)).r#type = ((*((*(dsi_display)).panel)).dyn_clk_caps).r#type;
        (*(dyn_clk_list)).front_porches = ((*((*(dsi_mode)).priv_info)).bit_clk_list).front_porches;
        (*(dyn_clk_list)).pixel_clks_khz = ((*((*(dsi_mode)).priv_info)).bit_clk_list).pixel_clks_khz;
        rc = dsi_display_restore_bit_clk(dsi_display, dsi_mode);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] bit clk rate cannot be restored\n\0".as_ptr()) as *const u8), (*(dsi_display)).name);
            return rc;
        }
    }
    (*(mode_info)).freq_step_list = (((&raw mut (*((*(dsi_mode)).priv_info)).freq_step_list)) as *mut msm_freq_step_list);
    (*(mode_info)).clk_rate = ((*(dsi_mode)).timing).clk_rate_hz;
    if (*((*(dsi_mode)).priv_info)).dsc_enabled {
        ((*(mode_info)).comp_info).comp_type = (((1 as i32)) as u32);
        ((*(mode_info)).topology).comp_type = (((1 as i32)) as u32);
        memcpy((((((&raw mut ((*(mode_info)).comp_info).dsc_info)) as *mut msm_display_dsc_info)) as *mut core::ffi::c_void), (((((&raw mut (*((*(dsi_mode)).priv_info)).dsc)) as *mut msm_display_dsc_info)) as *const core::ffi::c_void), (212u64));
    } else {
        if (*((*(dsi_mode)).priv_info)).vdc_enabled {
            ((*(mode_info)).comp_info).comp_type = (((2 as i32)) as u32);
            ((*(mode_info)).topology).comp_type = (((2 as i32)) as u32);
            memcpy(((((msm_compression_info::__fld_ptr_vdc_info((((&raw mut (*(mode_info)).comp_info)) as *mut msm_compression_info))) as *mut msm_display_vdc_info)) as *mut core::ffi::c_void), (((((&raw mut (*((*(dsi_mode)).priv_info)).vdc)) as *mut msm_display_vdc_info)) as *const core::ffi::c_void), (664u64));
        }
    }
    if (((*(mode_info)).comp_info).comp_type) != 0 {
        tar_bpp = ((((*((*(dsi_mode)).priv_info)).pclk_scale).numer) as i32);
        src_bpp = ((((*((*(dsi_mode)).priv_info)).pclk_scale).denom) as i32);
        ((*(mode_info)).comp_info).comp_ratio = (({ let mut x_: i32 = (100 as i32);
let mut n_: i32 = src_bpp;
let mut d_: i32 = tar_bpp;
let mut q: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: i32 = ((r).wrapping_mul(n_)); let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) }) as u32);
        (*(mode_info)).wide_bus_en = (*((*(dsi_mode)).priv_info)).widebus_support;
    }
    if ((*((*(dsi_mode)).priv_info)).roi_caps).enabled {
        memcpy((((((&raw mut (*(mode_info)).roi_caps)) as *mut msm_roi_caps)) as *mut core::ffi::c_void), (((((&raw mut (*((*(dsi_mode)).priv_info)).roi_caps)) as *mut msm_roi_caps)) as *const core::ffi::c_void), (32u64));
    }
    (*(mode_info)).allowed_mode_switches = (*((*(dsi_mode)).priv_info)).allowed_mode_switch;
    memcpy((((((&raw mut (*(mode_info)).mi_mode_info)) as *mut mi_mode_info)) as *mut core::ffi::c_void), (((((&raw mut (*(dsi_mode)).mi_timing)) as *mut mi_mode_info)) as *const core::ffi::c_void), (16u64));
    return (0 as i32);
}

// source line 788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_get_qsync_min_fps(mut conn_state: *mut drm_connector_state) -> i32 {
    let mut sde_conn_state: *mut sde_connector_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    if (!(!(sde_conn_state).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    msm_mode = (((&raw mut (*(sde_conn_state)).msm_mode)) as *mut msm_display_mode);
    if (((!(!(msm_mode).is_null()))) || ((!(!((*(msm_mode)).private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    priv_info = (((*(msm_mode)).private) as *mut dsi_display_mode_priv_info);
    return (((*(priv_info)).qsync_min_fps) as i32);
}

// source line 805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_get_avr_step_fps(mut conn_state: *mut drm_connector_state) -> i32 {
    let mut sde_conn_state: *mut sde_connector_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    if (!(!(sde_conn_state).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    msm_mode = (((&raw mut (*(sde_conn_state)).msm_mode)) as *mut msm_display_mode);
    if (((!(!(msm_mode).is_null()))) || ((!(!((*(msm_mode)).private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    priv_info = (((*(msm_mode)).private) as *mut dsi_display_mode_priv_info);
    return (((*(priv_info)).avr_step_fps) as i32);
}

// source line 822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_dcs_cmd_tx(mut conn_state: *mut drm_connector_state, mut cmd: u32) -> i32 {
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    drm_conn = (*(conn_state)).connector;
    sde_conn = { {
}
(((((((drm_conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!(sde_conn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    display = (((*(sde_conn)).display) as *mut dsi_display);
    if (!(!(display).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return dsi_display_dcs_cmd_tx(display, cmd);
}

// source line 841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_set_info_blob(mut connector: *mut drm_connector, mut info: *mut core::ffi::c_void, mut display: *mut core::ffi::c_void, mut mode_info: *mut msm_mode_info) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut fmt: u32 = 0 as u32;
    let mut bpp: u32 = 0 as u32;
    '__lbl_end: {
        dsi_display = ((display) as *mut dsi_display);
        if (((!(!(info).is_null()))) || ((!(!(dsi_display).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(dsi_display)).drm_conn = connector;
        sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"display type\0".as_ptr()) as *const u8), (*(dsi_display)).display_type);
        match (((*(dsi_display)).r#type) as i128) {
            0 => '__kf_sw_1: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"display config\0".as_ptr()) as *const u8), ((b"single display\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"display config\0".as_ptr()) as *const u8), ((b"ext bridge\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"display config\0".as_ptr()) as *const u8), ((b"split display\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"display config\0".as_ptr()) as *const u8), ((b"split ext bridge\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: invalid display type:%d\n\0".as_ptr()) as *const u8), (*(dsi_display)).r#type);
                break '__kf_sw_1;
            },
        }
        if (!(!((*(dsi_display)).panel).is_null())) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: invalid panel data\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        panel = (*(dsi_display)).panel;
        sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"panel name\0".as_ptr()) as *const u8), (*(panel)).name);
        match (((*(panel)).panel_mode) as i128) {
            1 => '__kf_sw_2: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"panel mode\0".as_ptr()) as *const u8), ((b"video\0".as_ptr()) as *const u8));
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"panel mode\0".as_ptr()) as *const u8), ((b"command\0".as_ptr()) as *const u8));
                sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"mdp_transfer_time_us\0".as_ptr()) as *const u8), (((*(mode_info)).mdp_transfer_time_us) as i64));
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: invalid panel type:%d\n\0".as_ptr()) as *const u8), (*(panel)).panel_mode);
                break '__kf_sw_2;
            },
        }
        sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"qsync support\0".as_ptr()) as *const u8), (((if (((((*(panel)).qsync_caps).qsync_support) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) as *const u8));
        if (((*(panel)).qsync_caps).qsync_min_fps) != 0 {
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"qsync_fps\0".as_ptr()) as *const u8), ((((*(panel)).qsync_caps).qsync_min_fps) as i64));
        }
        sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"dfps support\0".as_ptr()) as *const u8), (((if (((((*(panel)).dfps_caps).dfps_support) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) as *const u8));
        if ((*(panel)).dfps_caps).dfps_support {
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"min_fps\0".as_ptr()) as *const u8), ((((*(panel)).dfps_caps).min_refresh_rate) as i64));
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"max_fps\0".as_ptr()) as *const u8), ((((*(panel)).dfps_caps).max_refresh_rate) as i64));
        }
        sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"dyn bitclk support\0".as_ptr()) as *const u8), (((if (((((*(panel)).dyn_clk_caps).dyn_clk_support) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) })) as *const u8));
        match ((((*(panel)).phy_props).rotation) as i128) {
            0 => '__kf_sw_3: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"panel orientation\0".as_ptr()) as *const u8), ((b"none\0".as_ptr()) as *const u8));
                break '__kf_sw_3;
            },
            2 => '__kf_sw_3: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"panel orientation\0".as_ptr()) as *const u8), ((b"horz flip\0".as_ptr()) as *const u8));
                break '__kf_sw_3;
            },
            3 => '__kf_sw_3: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"panel orientation\0".as_ptr()) as *const u8), ((b"vert flip\0".as_ptr()) as *const u8));
                break '__kf_sw_3;
            },
            1 => '__kf_sw_3: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"panel orientation\0".as_ptr()) as *const u8), ((b"horz & vert flip\0".as_ptr()) as *const u8));
                break '__kf_sw_3;
            },
            _ => '__kf_sw_3: {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: invalid panel rotation:%d\n\0".as_ptr()) as *const u8), ((*(panel)).phy_props).rotation);
                break '__kf_sw_3;
            },
        }
        match ((((*(panel)).bl_config).r#type) as i128) {
            0 => '__kf_sw_4: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"backlight type\0".as_ptr()) as *const u8), ((b"pwm\0".as_ptr()) as *const u8));
                break '__kf_sw_4;
            },
            1 => '__kf_sw_4: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"backlight type\0".as_ptr()) as *const u8), ((b"wled\0".as_ptr()) as *const u8));
                break '__kf_sw_4;
            },
            2 => '__kf_sw_4: {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"backlight type\0".as_ptr()) as *const u8), ((b"dcs\0".as_ptr()) as *const u8));
                break '__kf_sw_4;
            },
            _ => '__kf_sw_4: {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: invalid panel backlight type:%d\n\0".as_ptr()) as *const u8), ((*(panel)).bl_config).r#type);
                break '__kf_sw_4;
            },
        }
        sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"max os brightness\0".as_ptr()) as *const u8), ((((*(panel)).bl_config).brightness_max_level) as i64));
        sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"max panel backlight\0".as_ptr()) as *const u8), ((((*(panel)).bl_config).bl_max_level) as i64));
        if ((*(panel)).spr_info).enable {
            sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"spr_pack_type\0".as_ptr()) as *const u8), (*((((&raw mut (msm_spr_pack_type_str))) as *mut *const u8)).wrapping_offset((((*(panel)).spr_info).pack_type) as isize)));
            sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"spr_pack_type_mode\0".as_ptr()) as *const u8), (*((((&raw mut (msm_spr_pack_type_mode_str))) as *mut *const u8)).wrapping_offset((((*(panel)).spr_info).pack_type_mode) as isize)));
        }
        if ((!(mode_info).is_null()) && ((((((*(mode_info)).roi_caps).enabled) as i32)) != 0)) {
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"partial_update_num_roi\0".as_ptr()) as *const u8), ((((*(mode_info)).roi_caps).num_roi) as i64));
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"partial_update_xstart\0".as_ptr()) as *const u8), (((((*(mode_info)).roi_caps).align).xstart_pix_align) as i64));
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"partial_update_walign\0".as_ptr()) as *const u8), (((((*(mode_info)).roi_caps).align).width_pix_align) as i64));
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"partial_update_wmin\0".as_ptr()) as *const u8), (((((*(mode_info)).roi_caps).align).min_width) as i64));
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"partial_update_ystart\0".as_ptr()) as *const u8), (((((*(mode_info)).roi_caps).align).ystart_pix_align) as i64));
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"partial_update_halign\0".as_ptr()) as *const u8), (((((*(mode_info)).roi_caps).align).height_pix_align) as i64));
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"partial_update_hmin\0".as_ptr()) as *const u8), (((((*(mode_info)).roi_caps).align).min_height) as i64));
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"partial_update_roimerge\0".as_ptr()) as *const u8), ((((*(mode_info)).roi_caps).merge_rois) as i64));
        }
        fmt = (((*(dsi_display)).config).common_config).dst_format;
        bpp = ((dsi_ctrl_pixel_format_to_bpp(fmt)) as u32);
        sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"bit_depth\0".as_ptr()) as *const u8), ((bpp) as i64));
        if (*((*(dsi_display)).panel)).ctl_op_sync {
            sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"dpu_ctl_op_sync\0".as_ptr()) as *const u8), ((b"true\0".as_ptr()) as *const u8));
            sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"has_disp_in_other_core\0".as_ptr()) as *const u8), ((b"true\0".as_ptr()) as *const u8));
        }
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 1000
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_set_submode_blob_info(mut conn: *mut drm_connector, mut info: *mut core::ffi::c_void, mut display: *mut core::ffi::c_void, mut drm_mode: *mut drm_display_mode) {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut partial_dsi_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut preferred_submode_idx: i32 = ((22 as i32)).wrapping_neg();
    let mut dyn_clk_type: u32 = 0 as u32;
    let mut dyn_clk_types: [*mut u8; 5] = { let mut __init: [*mut u8; 5] = core::mem::zeroed();
__init[0] = ((b"none\0".as_ptr()) as *mut u8);
__init[1] = ((b"hfp\0".as_ptr()) as *mut u8);
__init[2] = ((b"vfp\0".as_ptr()) as *mut u8);
__init };
    if (((((!(!(conn).is_null()))) || ((!(!(display).is_null()))))) || ((!(!(drm_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return;
    }
    convert_to_dsi_mode(((drm_mode) as *const drm_display_mode), (((&raw mut (partial_dsi_mode))) as *mut dsi_display_mode));
    mutex_lock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    count = (((*((*(dsi_display)).panel)).num_display_modes) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            let mut dsi_mode: *mut dsi_display_mode = (((((*(dsi_display)).modes).wrapping_offset((i) as isize))) as *mut dsi_display_mode);
            let mut panel_mode_caps: u32 = (0 as u32);
            let mut pixel_format_caps: u32 = (0 as u32);
            let mut topo_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            if (!(dsi_display_mode_match((((((&raw mut (partial_dsi_mode))) as *mut dsi_display_mode)) as *const dsi_display_mode), dsi_mode, (((3 as i32)) as u32)))) {
                continue '__kf_loop_1;
            }
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"submode_idx\0".as_ptr()) as *const u8), ((i) as i64));
            if (*(dsi_mode)).is_preferred {
                preferred_submode_idx = i;
            }
            if ((((*(dsi_mode)).panel_mode_caps) & ((((2 as i32)) as u32)))) != 0 {
                { let __old = panel_mode_caps; let __nv = (__old | ((((2 as i32)) as u32))); panel_mode_caps = __nv; __nv };
            }
            if ((((*(dsi_mode)).panel_mode_caps) & ((((1 as i32)) as u32)))) != 0 {
                { let __old = panel_mode_caps; let __nv = (__old | ((((1 as i32)) as u32))); panel_mode_caps = __nv; __nv };
            }
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"panel_mode_capabilities\0".as_ptr()) as *const u8), ((panel_mode_caps) as i64));
            match (((*(dsi_mode)).pixel_format_caps) as i128) {
                3 => '__kf_sw_2: {
                    pixel_format_caps = (((1 as i32)) as u32);
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    pixel_format_caps = (((2 as i32)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"bpp_mode\0".as_ptr()) as *const u8), ((pixel_format_caps) as i64));
            sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"dsc_mode\0".as_ptr()) as *const u8), (((if ((((*((*(dsi_mode)).priv_info)).dsc_enabled) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as i64));
            topo_name = sde_conn_get_topology_name(conn, (*((*(dsi_mode)).priv_info)).topology);
            if !(topo_name).is_null() {
                sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"topology\0".as_ptr()) as *const u8), topo_name);
            }
            if (!((((*((*(dsi_mode)).priv_info)).bit_clk_list).count) != 0)) {
                continue '__kf_loop_1;
            }
            dyn_clk_type = ((*((*(dsi_display)).panel)).dyn_clk_caps).r#type;
            sde_kms_info_add_list(((info) as *mut sde_kms_info), ((b"dyn_bitclk_list\0".as_ptr()) as *const u8), ((*((*(dsi_mode)).priv_info)).bit_clk_list).rates, ((((*((*(dsi_mode)).priv_info)).bit_clk_list).count) as u64));
            sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"dyn_fp_type\0".as_ptr()) as *const u8), (((*((((&raw mut (dyn_clk_types))) as *mut *mut u8)).wrapping_offset((dyn_clk_type) as isize))) as *const u8));
            sde_kms_info_add_list(((info) as *mut sde_kms_info), ((b"dyn_fp_list\0".as_ptr()) as *const u8), ((*((*(dsi_mode)).priv_info)).bit_clk_list).front_porches, ((((*((*(dsi_mode)).priv_info)).bit_clk_list).count) as u64));
            sde_kms_info_add_list(((info) as *mut sde_kms_info), ((b"dyn_pclk_list\0".as_ptr()) as *const u8), ((*((*(dsi_mode)).priv_info)).bit_clk_list).pixel_clks_khz, ((((*((*(dsi_mode)).priv_info)).bit_clk_list).count) as u64));
        }
    }
    if ((preferred_submode_idx) >= ((0 as i32))) {
        sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"preferred_submode_idx\0".as_ptr()) as *const u8), ((preferred_submode_idx) as i64));
    }
    mutex_unlock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
}

// source line 1092
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_detect(mut conn: *mut drm_connector, mut force: bool, mut display: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (((3 as i32)) as u32);
    let mut info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    let mut rc: i32 = 0 as i32;
    if (((!(!(conn).is_null()))) || ((!(!(display).is_null())))) {
        return status;
    }
    memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
    rc = dsi_display_get_info(conn, (((&raw mut (info))) as *mut msm_display_info), display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get display info, rc=%d\n\0".as_ptr()) as *const u8), rc);
        return (((2 as i32)) as u32);
    }
    if ((((info).capabilities) & ((((4 as i32)) as u32)))) != 0 {
        status = (((if ((((info).is_connected) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as u32);
    } else {
        status = (((1 as i32)) as u32);
    }
    ((*(conn)).display_info).width_mm = (info).width_mm;
    ((*(conn)).display_info).height_mm = (info).height_mm;
    return status;
}

// source line 1123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_connector_put_modes(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((!(!(connector).is_null()))) || ((!(!(display).is_null())))) {
        return;
    }
    dsi_display = ((display) as *mut dsi_display);
    count = (((*((*(dsi_display)).panel)).num_display_modes) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            let mut dsi_mode: *mut dsi_display_mode = (((((*(dsi_display)).modes).wrapping_offset((i) as isize))) as *mut dsi_display_mode);
            dsi_display_put_mode(dsi_display, dsi_mode);
        }
    }
    kfree((((*(dsi_display)).modes) as *const core::ffi::c_void));
    (*(dsi_display)).modes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
}

// source line 1146
unsafe extern "C" fn dsi_drm_update_edid_name(mut edid: *mut edid, mut name: *const u8) -> i32 {
    let mut dtd: *mut u8 = (((((((((&raw mut (*(edid)).detailed_timings)) as *mut detailed_timing)).wrapping_offset(((3 as i32)) as isize))) as *mut detailed_timing)) as *mut u8);
    let mut standard_header: [u8; 5] = { let mut __init: [u8; 5] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (((254 as i32)) as u8);
__init[4] = (0 as u8);
__init };
    let mut dtd_size: u32 = (((18 as i32)) as u32);
    let mut header_size: u32 = (((5u64)) as u32);
    if (!(!(name).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((dtd) as *mut core::ffi::c_void), (((((&raw mut (standard_header))) as *mut u8)) as *const core::ffi::c_void), ((header_size) as u64));
    { let __old = dtd_size; let __nv = __old.wrapping_sub(header_size); dtd_size = __nv; __nv };
    dtd_size = { let mut __UNIQUE_ID_x__751: u32 = dtd_size;
let mut __UNIQUE_ID_y__752: u32 = ((strlen(name)) as u32);
(if ((__UNIQUE_ID_x__751) < (__UNIQUE_ID_y__752)) { __UNIQUE_ID_x__751 } else { __UNIQUE_ID_y__752 }) };
    memcpy((((dtd).wrapping_offset((header_size) as isize)) as *mut core::ffi::c_void), ((name) as *const core::ffi::c_void), ((dtd_size) as u64));
    return (0 as i32);
}

// source line 1167
unsafe extern "C" fn dsi_drm_update_dtd(mut edid: *mut edid, mut modes: *mut dsi_display_mode, mut modes_count: u32) {
    let mut i: u32 = 0 as u32;
    let mut count: u32 = { let mut __UNIQUE_ID_x__753: u32 = modes_count;
let mut __UNIQUE_ID_y__754: u32 = (((3 as i32)) as u32);
(if ((__UNIQUE_ID_x__753) < (__UNIQUE_ID_y__754)) { __UNIQUE_ID_x__753 } else { __UNIQUE_ID_y__754 }) };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            let mut dtd: *mut detailed_timing = (((((((&raw mut (*(edid)).detailed_timings)) as *mut detailed_timing)).wrapping_offset((i) as isize))) as *mut detailed_timing);
            let mut mode: *mut dsi_display_mode = ((((modes).wrapping_offset((i) as isize))) as *mut dsi_display_mode);
            let mut timing: *mut dsi_mode_info = (((&raw mut (*(mode)).timing)) as *mut dsi_mode_info);
            let mut pd: *mut detailed_pixel_timing = (((&raw mut (*(((&raw mut (*(dtd)).data)) as *mut __anon_rec_10bb453f038e)).pixel_data)) as *mut detailed_pixel_timing);
            let mut h_blank: u32 = (((((*(timing)).h_front_porch).wrapping_add((*(timing)).h_sync_width))).wrapping_add((*(timing)).h_back_porch));
            let mut v_blank: u32 = (((((*(timing)).v_front_porch).wrapping_add((*(timing)).v_sync_width))).wrapping_add((*(timing)).v_back_porch));
            let mut h_img: u32 = (0 as u32);
            let mut v_img: u32 = (0 as u32);
            core::ptr::write_unaligned(((&raw mut (*(dtd)).pixel_clock)) as *mut u16, (({ let __a: u32 = (*(mode)).pixel_clk_khz; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16));
            core::ptr::write_unaligned(((&raw mut (*(pd)).hactive_lo)) as *mut u8, (((((*(timing)).h_active) & ((((255 as i32)) as u32)))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).hblank_lo)) as *mut u8, ((((h_blank) & ((((255 as i32)) as u32)))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).hactive_hblank_hi)) as *mut u8, ((((((((h_blank) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) | ((((((((*(timing)).h_active) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) << (((4 as i32)) as u32))))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).vactive_lo)) as *mut u8, (((((*(timing)).v_active) & ((((255 as i32)) as u32)))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).vblank_lo)) as *mut u8, ((((v_blank) & ((((255 as i32)) as u32)))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).vactive_vblank_hi)) as *mut u8, ((((((((v_blank) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) | ((((((((*(timing)).v_active) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) << (((4 as i32)) as u32))))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).hsync_offset_lo)) as *mut u8, (((((*(timing)).h_front_porch) & ((((255 as i32)) as u32)))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).hsync_pulse_width_lo)) as *mut u8, (((((*(timing)).h_sync_width) & ((((255 as i32)) as u32)))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).vsync_offset_pulse_width_lo)) as *mut u8, (((((((((*(timing)).v_front_porch) & ((((15 as i32)) as u32)))) << (((4 as i32)) as u32))) | ((((*(timing)).v_sync_width) & ((((15 as i32)) as u32)))))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).hsync_vsync_offset_pulse_width_hi)) as *mut u8, (((((((((((((((*(timing)).h_front_porch) >> (((8 as i32)) as u32))) & ((((3 as i32)) as u32)))) << (((6 as i32)) as u32))) | ((((((((*(timing)).h_sync_width) >> (((8 as i32)) as u32))) & ((((3 as i32)) as u32)))) << (((4 as i32)) as u32))))) | ((((((((*(timing)).v_front_porch) >> (((4 as i32)) as u32))) & ((((3 as i32)) as u32)))) << (((2 as i32)) as u32))))) | ((((((*(timing)).v_sync_width) >> (((4 as i32)) as u32))) & ((((3 as i32)) as u32)))))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).width_mm_lo)) as *mut u8, ((((h_img) & ((((255 as i32)) as u32)))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).height_mm_lo)) as *mut u8, ((((v_img) & ((((255 as i32)) as u32)))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).width_height_mm_hi)) as *mut u8, ((((((((((h_img) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) << (((4 as i32)) as u32))) | (((((v_img) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).hborder)) as *mut u8, (0 as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).vborder)) as *mut u8, (0 as u8));
            core::ptr::write_unaligned(((&raw mut (*(pd)).misc)) as *mut u8, (0 as u8));
        }
    }
}

// source line 1219
unsafe extern "C" fn dsi_drm_update_checksum(mut edid: *mut edid) {
    let mut data: *mut u8 = ((edid) as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut sum: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((127 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __old = sum; let __nv = __old.wrapping_add((((*(data).wrapping_offset((i) as isize))) as u32)); sum = __nv; __nv };
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(edid)).checksum)) as *mut u8, (((((((256 as i32)) as u32)).wrapping_sub(((sum) & ((((255 as i32)) as u32)))))) as u8));
}

// source line 1230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_connector_get_modes(mut connector: *mut drm_connector, mut data: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut count: u32 = 0 as u32;
    let mut edid_size: u32 = 0 as u32;
    let mut modes: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut drm_mode: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut edid: edid = core::mem::zeroed::<edid>();
    let mut width_mm: u32 = 0 as u32;
    let mut height_mm: u32 = 0 as u32;
    let mut edid_buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut __UNIQUE_ID_x__755: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__756: u32 = 0 as u32;
    let mut m: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    '__lbl_end: {
        count = (0 as u32);
        modes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
        display = ((data) as *mut dsi_display);
        width_mm = ((*(connector)).display_info).width_mm;
        height_mm = ((*(connector)).display_info).height_mm;
        edid_buf = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((255 as i32)) as u8);
__init[2] = (((255 as i32)) as u8);
__init[3] = (((255 as i32)) as u8);
__init[4] = (((255 as i32)) as u8);
__init[5] = (((255 as i32)) as u8);
__init[6] = (((255 as i32)) as u8);
__init[7] = (0 as u8);
__init[8] = (((68 as i32)) as u8);
__init[9] = (((109 as i32)) as u8);
__init[10] = (((1 as i32)) as u8);
__init[11] = (0 as u8);
__init[12] = (((1 as i32)) as u8);
__init[13] = (0 as u8);
__init[14] = (0 as u8);
__init[15] = (0 as u8);
__init[16] = (((27 as i32)) as u8);
__init[17] = (((16 as i32)) as u8);
__init[18] = (((1 as i32)) as u8);
__init[19] = (((3 as i32)) as u8);
__init[20] = (((128 as i32)) as u8);
__init[21] = (0 as u8);
__init[22] = (0 as u8);
__init[23] = (((120 as i32)) as u8);
__init[24] = (((10 as i32)) as u8);
__init[25] = (((13 as i32)) as u8);
__init[26] = (((201 as i32)) as u8);
__init[27] = (((160 as i32)) as u8);
__init[28] = (((87 as i32)) as u8);
__init[29] = (((71 as i32)) as u8);
__init[30] = (((152 as i32)) as u8);
__init[31] = (((39 as i32)) as u8);
__init[32] = (((18 as i32)) as u8);
__init[33] = (((72 as i32)) as u8);
__init[34] = (((76 as i32)) as u8);
__init[35] = (0 as u8);
__init[36] = (0 as u8);
__init[37] = (0 as u8);
__init[38] = (((1 as i32)) as u8);
__init[39] = (((1 as i32)) as u8);
__init[40] = (((1 as i32)) as u8);
__init[41] = (((1 as i32)) as u8);
__init[42] = (((1 as i32)) as u8);
__init[43] = (((1 as i32)) as u8);
__init[44] = (((1 as i32)) as u8);
__init[45] = (((1 as i32)) as u8);
__init[46] = (((1 as i32)) as u8);
__init[47] = (((1 as i32)) as u8);
__init[48] = (((1 as i32)) as u8);
__init[49] = (((1 as i32)) as u8);
__init[50] = (((1 as i32)) as u8);
__init[51] = (((1 as i32)) as u8);
__init[52] = (((1 as i32)) as u8);
__init[53] = (((1 as i32)) as u8);
__init };
        edid_size = { let mut __UNIQUE_ID_x__755: u32 = (((128u64)) as u32);
let mut __UNIQUE_ID_y__756: u32 = (((128 as i32)) as u32);
(if ((__UNIQUE_ID_x__755) < (__UNIQUE_ID_y__756)) { __UNIQUE_ID_x__755 } else { __UNIQUE_ID_y__756 }) };
        memcpy((((((&raw mut (edid))) as *mut edid)) as *mut core::ffi::c_void), (((((&raw mut (edid_buf))) as *const u8)) as *const core::ffi::c_void), ((edid_size) as u64));
        rc = dsi_display_get_mode_count(display, (((&raw mut (count))) as *mut u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get num of modes, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_end;
        }
        rc = dsi_display_get_modes(display, (((&raw mut (modes))) as *mut *mut dsi_display_mode));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get modes, rc=%d\n\0".as_ptr()) as *const u8), rc);
            count = (0 as u32);
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
                memset((((((&raw mut (drm_mode))) as *mut drm_display_mode)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                dsi_convert_to_drm_mode(((((((modes).wrapping_offset((i) as isize))) as *mut dsi_display_mode)) as *const dsi_display_mode), (((&raw mut (drm_mode))) as *mut drm_display_mode));
                m = drm_mode_duplicate((*(connector)).dev, (((((&raw mut (drm_mode))) as *mut drm_display_mode)) as *const drm_display_mode));
                if (!(!(m).is_null())) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to add mode %ux%u\n\0".as_ptr()) as *const u8), (((drm_mode).hdisplay) as i32), (((drm_mode).vdisplay) as i32));
                    count = ((((12 as i32)).wrapping_neg()) as u32);
                    break '__lbl_end;
                }
                (*(m)).width_mm = ((((*(connector)).display_info).width_mm) as u16);
                (*(m)).height_mm = ((((*(connector)).display_info).height_mm) as u16);
                if (((*(display)).cmdline_timing) != (((1 as i32)).wrapping_neg())) {
                    if ((*(modes).wrapping_offset((i) as isize))).is_preferred {
                        { let __lp = ((&raw mut (*(m)).r#type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u8))); *__lp = __nv; __nv };
                    }
                } else {
                    if ((((*(modes).wrapping_offset((i) as isize))).mode_idx) == ((0 as u32))) {
                        { let __lp = ((&raw mut (*(m)).r#type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u8))); *__lp = __nv; __nv };
                    }
                }
                drm_mode_probed_add(connector, m);
            }
        }
        rc = dsi_drm_update_edid_name((((&raw mut (edid))) as *mut edid), (*((*(display)).panel)).name);
        if (rc) != 0 {
            count = (0 as u32);
            break '__lbl_end;
        }
        core::ptr::write_unaligned(((&raw mut (edid).width_cm)) as *mut u8, (({ let __a: u32 = ((*(connector)).display_info).width_mm; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8));
        core::ptr::write_unaligned(((&raw mut (edid).height_cm)) as *mut u8, (({ let __a: u32 = ((*(connector)).display_info).height_mm; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8));
        dsi_drm_update_dtd((((&raw mut (edid))) as *mut edid), modes, count);
        dsi_drm_update_checksum((((&raw mut (edid))) as *mut edid));
        rc = drm_connector_update_edid_property(connector, (((((&raw mut (edid))) as *mut edid)) as *const edid));
        if (rc) != 0 {
            count = (0 as u32);
        }
        ((*(connector)).display_info).width_mm = width_mm;
        ((*(connector)).display_info).height_mm = height_mm;
    } // label: end
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: MODE COUNT =%d\n\n\0".as_ptr()) as *const u8), count);
    return ((count) as i32);
    0 as i32
}

// source line 1321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_mode_valid(mut connector: *mut drm_connector, mut mode: *mut drm_display_mode, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut dsi_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut full_dsi_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut rc: i32 = 0 as i32;
    if (((!(!(connector).is_null()))) || ((!(!(mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((-1i128) as i32);
    }
    convert_to_dsi_mode(((mode) as *const drm_display_mode), (((&raw mut (dsi_mode))) as *mut dsi_display_mode));
    conn_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if !(conn_state).is_null() {
        msm_parse_mode_priv_info((((((&raw mut (*(conn_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode), (((&raw mut (dsi_mode))) as *mut dsi_display_mode));
    }
    rc = dsi_display_find_mode(((display) as *mut dsi_display), (((&raw mut (dsi_mode))) as *mut dsi_display_mode), (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_sub_mode), (((&raw mut (full_dsi_mode))) as *mut *mut dsi_display_mode));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: could not find mode %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).name)) as *mut u8));
        return ((-1i128) as i32);
    }
    rc = dsi_display_validate_mode(((display) as *mut dsi_display), full_dsi_mode, (((1 as i32)) as u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: mode not supported, rc=%d\n\0".as_ptr()) as *const u8), rc);
        return ((-2i128) as i32);
    }
    return (0 as i32);
}

// source line 1357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_pre_kickoff(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut params: *mut msm_display_kickoff_params) -> i32 {
    if (((((!(!(connector).is_null()))) || ((!(!(display).is_null()))))) || ((!(!(params).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return dsi_display_pre_kickoff(connector, ((display) as *mut dsi_display), params);
}

// source line 1369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_check_cmd_defined(mut display: *mut core::ffi::c_void, mut r#type: u32) -> bool {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut count: u32 = 0 as u32;
    let mut mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        return ((0 as i32)) != 0;
    }
    panel = (*(dsi_display)).panel;
    if (((!(!(panel).is_null()))) || ((!(!((*(panel)).cur_mode).is_null())))) {
        return ((0 as i32)) != 0;
    }
    mode = (*(panel)).cur_mode;
    count = ((*((((&raw mut (*((*(mode)).priv_info)).cmd_sets)) as *mut dsi_panel_cmd_set)).wrapping_offset((r#type) as isize))).count;
    return ((if (count) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 1389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_prepare_commit(mut display: *mut core::ffi::c_void, mut params: *mut msm_display_conn_params) -> i32 {
    if (((!(!(display).is_null()))) || ((!(!(params).is_null())))) {
        { {
}
_printk(((b"\x013Invalid params\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return dsi_display_pre_commit(display, params);
}

// source line 1400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_enable_event(mut connector: *mut drm_connector, mut event_idx: u32, mut enable: bool, mut display: *mut core::ffi::c_void) {
    let mut event_info: dsi_event_cb_info = core::mem::zeroed::<dsi_event_cb_info>();
    memset((((((&raw mut (event_info))) as *mut dsi_event_cb_info)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    (event_info).event_cb = Some(sde_connector_trigger_event);
    (event_info).event_usr_ptr = ((connector) as *mut core::ffi::c_void);
    dsi_display_enable_event(connector, ((display) as *mut dsi_display), event_idx, (((&raw mut (event_info))) as *mut dsi_event_cb_info), enable);
}

// source line 1414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_post_kickoff(mut connector: *mut drm_connector, mut params: *mut msm_display_conn_params) -> i32 {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
    let mut c_bridge: *mut dsi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_bridge);
    let mut adj_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut ctrl_version: i32 = 0 as i32;
    let mut pf_time_in_us: u32 = (0 as u32);
    let mut enable: bool = false;
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    if (((!(!(connector).is_null()))) || ((!(!((*(connector)).state).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid connector or connector state\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    encoder = (*((*(connector)).state)).best_encoder;
    if (!(!(encoder).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: best encoder is not available\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    bridge = drm_bridge_chain_get_first_bridge(encoder);
    if (!(!(bridge).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: bridge is not available\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    c_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    adj_mode = (*(c_bridge)).dsi_mode;
    display = (*(c_bridge)).display;
    dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
    pf_time_in_us = sde_encoder_get_programmed_fetch_time(encoder);
    if ((((adj_mode).dsi_mode_flags) & ((((16 as i32)) as u32)))) != 0 {
        m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        ctrl_version = (((*((*(m_ctrl)).ctrl)).version) as i32);
        rc = dsi_ctrl_timing_db_update((*(m_ctrl)).ctrl, ((0 as i32)) != 0, pf_time_in_us);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to dfps update  rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((ctrl_version) >= ((4 as i32)))) && (((((*(dyn_clk_caps)).maintain_const_fps) as i32)) != 0))) && (((((adj_mode).dsi_mode_flags) & ((((32 as i32)) as u32)))) != 0)) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    rc = dsi_ctrl_wait4dynamic_refresh_done((*(ctrl)).ctrl);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: wait4dfps refresh failed\n\0".as_ptr()) as *const u8));
                    }
                    dsi_phy_dynamic_refresh_clear((*(ctrl)).phy);
                    dsi_clk_disable_unprepare((((&raw mut ((*(display)).clock_info).pll_clks)) as *mut dsi_clk_link_set));
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                    continue '__kf_loop_2;
                }
                rc = dsi_ctrl_timing_db_update((*(ctrl)).ctrl, ((0 as i32)) != 0, pf_time_in_us);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to dfps update rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
        { let __lp = ((&raw mut ((*(c_bridge)).dsi_mode).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((16 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = ((&raw mut ((*(c_bridge)).dsi_mode).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((32 as i32)))) as u32))); *__lp = __nv; __nv };
    if (*(params)).qsync_update {
        enable = ((if (((*(params)).qsync_mode) > ((0 as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_3; }
                dsi_ctrl_setup_avr(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl, enable);
            }
        }
    }
    return (0 as i32);
}

// source line 1512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_drm_bridge_init(mut display: *mut dsi_display, mut dev: *mut drm_device, mut encoder: *mut drm_encoder) -> *mut dsi_bridge {
    let mut rc: i32 = 0 as i32;
    let mut bridge: *mut dsi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_bridge);
    '__lbl_error: {
        '__lbl_error_remove_bridge: {
            rc = (0 as i32);
            bridge = ((__devm_drm_bridge_alloc((*(dev)).dev, (600u64), (0 as u64), (((&raw const (dsi_bridge_ops))) as *const drm_bridge_funcs))) as *mut dsi_bridge);
            if __kforge_is_err(((bridge) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((bridge) as *const core::ffi::c_void))) as i32);
                break '__lbl_error;
            }
            (*(bridge)).display = display;
            ((*(bridge)).base).encoder = encoder;
            drm_bridge_add((((&raw mut (*(bridge)).base)) as *mut drm_bridge));
            rc = drm_bridge_attach(encoder, (((&raw mut (*(bridge)).base)) as *mut drm_bridge), (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge), (((1 as i32)) as u32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to attach bridge, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error_remove_bridge;
            }
            return bridge;
        } // label: error_remove_bridge
        drm_bridge_remove((((&raw mut (*(bridge)).base)) as *mut drm_bridge));
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dsi_bridge);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_bridge)
}

// source line 1544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_drm_bridge_cleanup(mut bridge: *mut dsi_bridge) {
    if !(bridge).is_null() {
        drm_bridge_remove((((&raw mut (*(bridge)).base)) as *mut drm_bridge));
    }
}

// source line 1550
unsafe extern "C" fn is_valid_poms_switch(mut mode_a: *mut dsi_display_mode, mut mode_b: *mut dsi_display_mode) -> bool {
    return ((((((((*(mode_a)).timing).refresh_rate) == (((*(mode_b)).timing).refresh_rate))) && (((((*(mode_a)).timing).v_active) == (((*(mode_b)).timing).v_active))))) && (((((*(mode_a)).timing).h_active) == (((*(mode_b)).timing).h_active))));
}

// source line 1563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_set_allowed_mode_switch(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) {
    let mut mode_idx: u32 = (0 as u32);
    let mut cmp_mode_idx: u32 = (0 as u32);
    let mut common_mode_caps: u32 = (0 as u32);
    let mut drm_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut cmp_drm_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut dsi_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut panel_dsi_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut cmp_panel_dsi_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut mode_list: *mut list_head = (((&raw mut (*(connector)).modes)) as *mut list_head);
    let mut disp: *mut dsi_display = ((display) as *mut dsi_display);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut mode_count: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut dsi_mode_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut cmp_dsi_mode_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut allow_switch: bool = ((0 as i32)) != 0;
    if (((!(!(disp).is_null()))) || ((!(!((*(disp)).panel).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid parameters\0".as_ptr()) as *const u8));
        return;
    }
    panel = (*(disp)).panel;
    {
        drm_mode = { {
}
((((((((*((((&raw mut (*(connector)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(drm_mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; drm_mode = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(drm_mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(connector)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = mode_count; let __nv = (__old).wrapping_add(1); mode_count = __nv; __old };
        }
    }
    {
        drm_mode = { {
}
((((((((*((((&raw mut (*(connector)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(drm_mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; drm_mode = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(drm_mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(connector)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            convert_to_dsi_mode(((drm_mode) as *const drm_display_mode), (((&raw mut (dsi_mode))) as *mut dsi_display_mode));
            rc = dsi_display_find_mode(((display) as *mut dsi_display), (((&raw mut (dsi_mode))) as *mut dsi_display_mode), (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_sub_mode), (((&raw mut (panel_dsi_mode))) as *mut *mut dsi_display_mode));
            if (rc) != 0 {
                return;
            }
            dsi_mode_info = (*(panel_dsi_mode)).priv_info;
            { let __lp = ((&raw mut (*(dsi_mode_info)).allowed_mode_switch)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((mode_idx) as u32))) as u32))); *__lp = __nv; __nv };
            if ((mode_idx) == (((((mode_count).wrapping_sub((1 as i32)))) as u32))) {
                break '__kf_loop_2;
            }
            mode_list = (*(mode_list)).next;
            cmp_mode_idx = (((1 as i32)) as u32);
            {
                cmp_drm_mode = { {
}
((((((((*(mode_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(cmp_drm_mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; cmp_drm_mode = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(cmp_drm_mode)).head)) as *mut list_head)) as *const list_head), ((mode_list) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    if (((((&raw mut (*(cmp_drm_mode)).head)) as *mut list_head)) == ((((&raw mut (*(connector)).modes)) as *mut list_head))) {
                        continue '__kf_loop_3;
                    }
                    convert_to_dsi_mode(((cmp_drm_mode) as *const drm_display_mode), (((&raw mut (dsi_mode))) as *mut dsi_display_mode));
                    rc = dsi_display_find_mode(((display) as *mut dsi_display), (((&raw mut (dsi_mode))) as *mut dsi_display_mode), (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_sub_mode), (((&raw mut (cmp_panel_dsi_mode))) as *mut *mut dsi_display_mode));
                    if (rc) != 0 {
                        return;
                    }
                    cmp_dsi_mode_info = (*(cmp_panel_dsi_mode)).priv_info;
                    allow_switch = ((0 as i32)) != 0;
                    common_mode_caps = (((*(panel_dsi_mode)).panel_mode_caps) & ((*(cmp_panel_dsi_mode)).panel_mode_caps));
                    if (((common_mode_caps) & ((((2 as i32)) as u32)))) != 0 {
                        allow_switch = ((1 as i32)) != 0;
                    } else {
                        if (((((common_mode_caps) & ((((1 as i32)) as u32)))) != 0) && ((((((((*(panel)).dfps_caps).dfps_support) as i32)) != 0) || ((((((*(panel)).dyn_clk_caps).dyn_clk_support) as i32)) != 0)))) {
                            allow_switch = ((1 as i32)) != 0;
                        } else {
                            if is_valid_poms_switch(panel_dsi_mode, cmp_panel_dsi_mode) {
                                allow_switch = ((1 as i32)) != 0;
                            }
                        }
                    }
                    if allow_switch {
                        { let __lp = ((&raw mut (*(dsi_mode_info)).allowed_mode_switch)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((((mode_idx).wrapping_add(cmp_mode_idx))) as u32))) as u32))); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(cmp_dsi_mode_info)).allowed_mode_switch)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((mode_idx) as u32))) as u32))); *__lp = __nv; __nv };
                    }
                    if ((((mode_idx).wrapping_add(cmp_mode_idx))) >= (((((mode_count).wrapping_sub((1 as i32)))) as u32))) {
                        break '__kf_loop_3;
                    }
                    { let __old = cmp_mode_idx; let __nv = (__old).wrapping_add(1); cmp_mode_idx = __nv; __old };
                }
            }
            { let __old = mode_idx; let __nv = (__old).wrapping_add(1); mode_idx = __nv; __old };
        }
    }
}

// source line 1650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_conn_set_dyn_bit_clk(mut connector: *mut drm_connector, mut value: u64) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    if (!(!(connector).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid connector\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    display = (((*(c_conn)).display) as *mut dsi_display);
    (*(display)).dyn_bit_clk = ((value) as u32);
    (*(display)).dyn_bit_clk_pending = ((1 as i32)) != 0;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_conn_set_dyn_bit_clk\0".as_ptr()) as *const u8), (1666 as i32), ((-1i128) as i32), (*(display)).dyn_bit_clk, (3235823343 as u32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: update dynamic bit clock rate to %u\n\0".as_ptr()) as *const u8), (*(display)).dyn_bit_clk);
    return (0 as i32);
}

