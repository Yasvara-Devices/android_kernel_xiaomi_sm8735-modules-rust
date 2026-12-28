// ===========================================================================
// LAYER 1: Module Core Logic — sde_encoder_phys_cmd
// Source: qcom/opensource/display-drivers/msm/sde/sde_encoder_phys_cmd.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t40_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

// source line 47
#[inline(always)]
unsafe extern "C" fn _sde_encoder_phys_cmd_get_idle_timeout(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut timeout: u32 = (*(phys_enc)).kickoff_timeout_ms;
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    return (((if ((((*(cmd_enc)).autorefresh).cfg).frame_count) != 0 { (((((*(cmd_enc)).autorefresh).cfg).frame_count).wrapping_mul(timeout)) } else { timeout })) as i32);
}

// source line 57
#[inline(always)]
unsafe extern "C" fn sde_encoder_phys_cmd_is_master(mut phys_enc: *mut sde_encoder_phys) -> bool {
    return ((if (((*(phys_enc)).split_role) != ((((3 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 63
unsafe extern "C" fn sde_encoder_phys_cmd_mode_fixup(mut phys_enc: *mut sde_encoder_phys, mut mode: *const drm_display_mode, mut adj_mode: *mut drm_display_mode) -> bool {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    if !(phys_enc).is_null() {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d \n\0".as_ptr()) as *const u8), (if ((!({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) }).is_null()) && (!(((*({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) })).base).parent).is_null())) { ((*(((*({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) })).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) }).is_null() { ((((*({ {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) })).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if sde_encoder_phys_has_role_slave_dpu_master_intf(phys_enc) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d interface sync not validated in cmd mode\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_mode_fixup\0".as_ptr()) as *const u8), (76 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 83
unsafe extern "C" fn _sde_encoder_phys_cmd_get_autorefresh_property(mut phys_enc: *mut sde_encoder_phys) -> u64 {
    let mut conn: *mut drm_connector = (*(phys_enc)).connector;
    if (((!(!(conn).is_null()))) || ((!(!((*(conn)).state).is_null())))) {
        return (0 as u64);
    }
    return (if ((!((*(conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((31 as i32)) as isize))).value } else { (0 as u64) });
}

// source line 95
unsafe extern "C" fn _sde_encoder_phys_cmd_config_autorefresh(mut phys_enc: *mut sde_encoder_phys, mut new_frame_count: u32) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut hw_pp: *mut sde_hw_pingpong = (*(phys_enc)).hw_pp;
    let mut hw_intf: *mut sde_hw_intf = (*(phys_enc)).hw_intf;
    let mut conn: *mut drm_connector = (*(phys_enc)).connector;
    let mut cfg_cur: *mut sde_hw_autorefresh = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_autorefresh);
    let mut cfg_nxt: sde_hw_autorefresh = core::mem::zeroed::<sde_hw_autorefresh>();
    if (((((((!(!(conn).is_null()))) || ((!(!((*(conn)).state).is_null()))))) || ((!(!(hw_pp).is_null()))))) || ((!(!(hw_intf).is_null())))) {
        return;
    }
    cfg_cur = (((&raw mut ((*(cmd_enc)).autorefresh).cfg)) as *mut sde_hw_autorefresh);
    memset((((((&raw mut (cfg_nxt))) as *mut sde_hw_autorefresh)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    (cfg_nxt).frame_count = new_frame_count;
    (cfg_nxt).enable = (((cfg_nxt).frame_count) != ((0 as u32)));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d autorefresh state %d->%d framecount %d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(cfg_cur)).enable) as i32), (((cfg_nxt).enable) as i32), (cfg_nxt).frame_count);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_config_autorefresh\0".as_ptr()) as *const u8), (119 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hw_pp)).idx, (*(hw_intf)).idx, (((*(cfg_cur)).enable) as i32), (((cfg_nxt).enable) as i32), (cfg_nxt).frame_count, (3235823343 as u32));
    if (((((cfg_nxt).enable) as i32)) == ((((*(cfg_cur)).enable) as i32))) {
        return;
    }
    memcpy(((cfg_cur) as *mut core::ffi::c_void), (((((&raw mut (cfg_nxt))) as *mut sde_hw_autorefresh)) as *const core::ffi::c_void), (8u64));
    if ((((((*(phys_enc)).has_intf_te) as i32)) != 0) && ((((*(hw_intf)).ops).setup_autorefresh).is_some())) {
        ((((*(hw_intf)).ops).setup_autorefresh).unwrap_unchecked())(hw_intf, cfg_cur);
    } else {
        if (((*(hw_pp)).ops).setup_autorefresh).is_some() {
            ((((*(hw_pp)).ops).setup_autorefresh).unwrap_unchecked())(hw_pp, cfg_cur);
        }
    }
}

// source line 133
unsafe extern "C" fn _sde_encoder_phys_cmd_update_flush_mask(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_intf).is_null()))))) || ((!(!((*(phys_enc)).hw_pp).is_null())))) {
        return;
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    ctl = (*(phys_enc)).hw_ctl;
    if (!(!(ctl).is_null())) {
        return;
    }
    if (!((((*(ctl)).ops).update_bitmask).is_some())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw_ctl ops %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_update_flush_mask\0".as_ptr()) as *const u8), (149 as i32), (*(ctl)).idx) };
        return;
    }
    ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((7 as i32)) as u32), (*(phys_enc)).intf_idx, ((1 as i32)) != 0);
    if !((*((*(phys_enc)).hw_pp)).merge_3d).is_null() {
        ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((3 as i32)) as u32), (*((*((*(phys_enc)).hw_pp)).merge_3d)).idx, ((1 as i32)) != 0);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d update pending flush ctl %d intf_idx %x\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(ctl)).idx).wrapping_sub((1 as i32))), (*(phys_enc)).intf_idx);
        } else {
            (0 as i32);
        }
    }
}

// source line 163
unsafe extern "C" fn _sde_encoder_phys_cmd_update_intf_cfg(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    ctl = (*(phys_enc)).hw_ctl;
    if (!(!(ctl).is_null())) {
        return;
    }
    if (((*(ctl)).ops).setup_intf_cfg).is_some() {
        let mut intf_cfg: sde_hw_intf_cfg = { let mut __init: sde_hw_intf_cfg = core::mem::zeroed();
__init.intf = (0 as u32);
__init };
        (intf_cfg).intf = (*(phys_enc)).intf_idx;
        (intf_cfg).intf_mode_sel = (((1 as i32)) as u32);
        (intf_cfg).stream_sel = (*(cmd_enc)).stream_sel;
        (intf_cfg).mode_3d = sde_encoder_helper_get_3d_blend_mode(phys_enc);
        ((((*(ctl)).ops).setup_intf_cfg).unwrap_unchecked())(ctl, (((&raw mut (intf_cfg))) as *mut sde_hw_intf_cfg));
    } else {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(ctl)).caps)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw const (*((*(ctl)).caps)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw const (*((*(ctl)).caps)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
            sde_encoder_helper_update_intf_cfg(phys_enc);
        }
    }
}

// source line 191
unsafe extern "C" fn sde_encoder_override_tearcheck_rd_ptr(mut phys_enc: *mut sde_encoder_phys) {
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut info: [sde_hw_pp_vsync_info; 4] = { let mut __init: [sde_hw_pp_vsync_info; 4] = core::mem::zeroed();
__init[0].pp_idx = (0 as u32);
__init };
    let mut adjusted_tear_rd_ptr_line_cnt: u32 = 0 as u32;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        return;
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    hw_intf = (*(phys_enc)).hw_intf;
    mode = (((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode);
    adjusted_tear_rd_ptr_line_cnt = (((((((*(mode)).vdisplay) as u32)).wrapping_add((*(cmd_enc)).qsync_threshold_lines))).wrapping_add((((1 as i32)) as u32)));
    if ((!(hw_intf).is_null()) && ((((*(hw_intf)).ops).override_tear_rd_ptr_val).is_some())) {
        ((((*(hw_intf)).ops).override_tear_rd_ptr_val).unwrap_unchecked())(hw_intf, adjusted_tear_rd_ptr_line_cnt);
    }
    sde_encoder_helper_get_pp_line_count((*(phys_enc)).parent, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_override_tearcheck_rd_ptr\0".as_ptr()) as *const u8), (219 as i32), (4 as i32), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (((*(mode)).vdisplay) as i32), (*(cmd_enc)).qsync_threshold_lines, adjusted_tear_rd_ptr_line_cnt, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).rd_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).rd_ptr_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).wr_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).rd_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).rd_ptr_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).wr_ptr_line_count, (3235823343 as u32));
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_restore_tearcheck_rd_ptr(mut phys_enc: *mut sde_encoder_phys) {
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut info: [sde_hw_pp_vsync_info; 4] = { let mut __init: [sde_hw_pp_vsync_info; 4] = core::mem::zeroed();
__init[0].pp_idx = (0 as u32);
__init };
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut nominal_period_ns: i64 = 0 as i64;
    let mut nominal_line_time_ns: i64 = 0 as i64;
    let mut panel_scan_line_ts_ns: i64 = (0 as i64);
    let mut qsync_period_ns: i64 = 0 as i64;
    let mut time_into_frame_ns: i64 = 0 as i64;
    let mut qsync_timeout_lines: u32 = 0 as u32;
    let mut latency_margin_lines: u32 = (0 as u32);
    let mut restored_rd_ptr_lines: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut panel_scan_line: u16 = 0 as u16;
    let mut rc: i32 = 0 as i32;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_encoder_restore_tearcheck_rd_ptr\0".as_ptr()) as *const u8), (238 as i32)) };
        return;
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    mode = (((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode);
    hw_intf = (*(phys_enc)).hw_intf;
    c_conn = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    nominal_period_ns = (({ let mut x_: i32 = (1000000000 as i32);
let mut n_: i32 = (1 as i32);
let mut d_: i32 = drm_mode_vrefresh(((mode) as *const drm_display_mode));
let mut q: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: i32 = ((r).wrapping_mul(n_)); let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) }) as i64);
    qsync_period_ns = (({ let mut x_: i32 = (1000000000 as i32);
let mut n_: i32 = (1 as i32);
let mut d_: u32 = ((*(sde_enc)).mode_info).qsync_min_fps;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q).wrapping_mul(n_))) as u32)).wrapping_add({ let __a: u32 = ((((r).wrapping_mul(n_))) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i64);
    nominal_line_time_ns = { let mut x_: i32 = (1 as i32);
let mut n_: i64 = nominal_period_ns;
let mut d_: u16 = (*(mode)).vtotal;
let mut q: i32 = { let __a: i32 = x_; let __b: i32 = ((d_) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i32 = { let __a: i32 = x_; let __b: i32 = ((d_) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((((q) as i64)).wrapping_mul(n_))).wrapping_add({ let __a: i64 = ((((r) as i64)).wrapping_mul(n_)); let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) };
    qsync_timeout_lines = (((((((*(mode)).vtotal) as u32)).wrapping_add((*(cmd_enc)).qsync_threshold_lines))).wrapping_add((((1 as i32)) as u32)));
    if (((*(c_conn)).ops).get_panel_scan_line).is_some() {
        rc = ((((*(c_conn)).ops).get_panel_scan_line).unwrap_unchecked())((*(c_conn)).display, (((&raw mut (panel_scan_line))) as *mut u16), (((&raw mut (panel_scan_line_ts_ns))) as *mut i64));
        if (((rc) != 0) || (((((panel_scan_line) as u32)) >= (qsync_timeout_lines)))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d failed to get panel scan line, rc=%d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
                } else {
                    (0 as i32);
                }
            }
            panel_scan_line = ((qsync_timeout_lines) as u16);
        }
    } else {
        panel_scan_line = ((qsync_timeout_lines) as u16);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
        }
        {
        }
        {
        }
    }
    sde_encoder_helper_get_pp_line_count((*(phys_enc)).parent, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
    time_into_frame_ns = ((ktime_get()).wrapping_sub((*(phys_enc)).last_vsync_timestamp));
    if (panel_scan_line_ts_ns) != 0 {
        latency_margin_lines = (({ let mut x_: i32 = (1 as i32);
let mut n_: i64 = ((ktime_get()).wrapping_sub(panel_scan_line_ts_ns));
let mut d_: i64 = nominal_line_time_ns;
let mut q: i32 = (({ let __a: i64 = ((x_) as i64); let __b: i64 = d_; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: i64 = ((x_) as i64); let __b: i64 = d_; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as i64)).wrapping_mul(n_))).wrapping_add({ let __a: i64 = ((((r) as i64)).wrapping_mul(n_)); let __b: i64 = d_; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) }) as u32);
    }
    restored_rd_ptr_lines = ((((panel_scan_line) as u32)).wrapping_add(latency_margin_lines));
    if ((restored_rd_ptr_lines) >= (qsync_timeout_lines)) {
        restored_rd_ptr_lines = qsync_timeout_lines;
    }
    if ((!(hw_intf).is_null()) && ((((*(hw_intf)).ops).override_tear_rd_ptr_val).is_some())) {
        ((((*(hw_intf)).ops).override_tear_rd_ptr_val).unwrap_unchecked())(hw_intf, restored_rd_ptr_lines);
    }
    spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, flags);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_restore_tearcheck_rd_ptr\0".as_ptr()) as *const u8), (290 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), drm_mode_vrefresh(((mode) as *const drm_display_mode)), ((*(sde_enc)).mode_info).qsync_min_fps, (((*(mode)).vtotal) as i32), ((panel_scan_line) as i32), qsync_timeout_lines, latency_margin_lines, restored_rd_ptr_lines, ((((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).rd_ptr_line_count).wrapping_sub((((*(mode)).vdisplay) as u32))), ktime_to_us(time_into_frame_ns), (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d scan_line:%u rest_rd_ptr:%u rd_ptr:%u frame_ns:%llu\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((panel_scan_line) as i32), restored_rd_ptr_lines, ((((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).rd_ptr_line_count).wrapping_sub((((*(mode)).vdisplay) as u32))), ktime_to_us(time_into_frame_ns));
        } else {
            (0 as i32);
        }
    }
}

// source line 297
unsafe extern "C" fn _sde_encoder_phys_cmd_setup_sim_qsync_frame(mut phys_enc: *mut sde_encoder_phys, mut disp_info: *mut msm_display_info, mut frame: u32) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut flags: u64 = 0 as u64;
    let mut qsync_min_fps: u32 = (0 as u32);
    let mut nominal_fps: u32 = (0 as u32);
    let mut frame_rate: u32 = (0 as u32);
    let mut nominal_period_us: u32 = 0 as u32;
    let mut qsync_min_period_us: u32 = 0 as u32;
    let mut time_since_vsync_us: u32 = 0 as u32;
    let mut time_before_nominal_vsync_us: i32 = 0 as i32;
    let mut time_before_timeout_vsync_us: i32 = 0 as i32;
    let mut early_frame: bool = ((0 as i32)) != 0;
    let mut late_frame: bool = ((0 as i32)) != 0;
    let mut slow_frame: bool = ((0 as i32)) != 0;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_conn = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    conn = (*(phys_enc)).connector;
    nominal_fps = ((*(sde_enc)).mode_info).frame_rate;
    qsync_min_fps = ((*(sde_enc)).mode_info).qsync_min_fps;
    if (((!((nominal_fps) != 0))) || ((!((qsync_min_fps) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid fps values %d, %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_setup_sim_qsync_frame\0".as_ptr()) as *const u8), (319 as i32), nominal_fps, qsync_min_fps) };
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((*(phys_enc)).enc_spinlock));
        }
        {
        }
        {
        }
    }
    match ((frame) as i128) {
        0 => '__kf_sw_1: {
            frame_rate = nominal_fps;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            time_since_vsync_us = ((ktime_to_us(((ktime_get()).wrapping_sub((*(phys_enc)).last_vsync_timestamp)))) as u32);
            nominal_period_us = (({ let mut x_: i64 = (1000000 as i64);
let mut n_: i32 = (1 as i32);
let mut d_: u32 = nominal_fps;
let mut q: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as i64)))).wrapping_add({ let __a: i64 = ((r).wrapping_mul(((n_) as i64))); let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) }) as u32);
            time_before_nominal_vsync_us = ((((nominal_period_us).wrapping_sub(time_since_vsync_us))) as i32);
            qsync_min_period_us = (({ let mut x_: i64 = (1000000 as i64);
let mut n_: i32 = (1 as i32);
let mut d_: u32 = qsync_min_fps;
let mut q: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as i64)))).wrapping_add({ let __a: i64 = ((r).wrapping_mul(((n_) as i64))); let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) }) as u32);
            time_before_timeout_vsync_us = ((((qsync_min_period_us).wrapping_sub(time_since_vsync_us))) as i32);
            early_frame = ((if ((time_before_nominal_vsync_us) > ((0 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
            late_frame = ((if ((time_before_nominal_vsync_us) <= ((0 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
            slow_frame = ((if ((time_before_timeout_vsync_us) <= ((0 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
            if early_frame {
                frame_rate = (({ let mut x_: i64 = (1000000 as i64);
let mut n_: i32 = (1 as i32);
let mut d_: i32 = time_before_nominal_vsync_us;
let mut q: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as i64)))).wrapping_add({ let __a: i64 = ((r).wrapping_mul(((n_) as i64))); let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) }) as u32);
            } else {
                if (((((late_frame) as i32)) != 0) || ((((slow_frame) as i32)) != 0)) {
                    frame_rate = (((5000 as i32)) as u32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_setup_sim_qsync_frame\0".as_ptr()) as *const u8), (361 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), time_since_vsync_us, nominal_fps, qsync_min_fps, nominal_period_us, qsync_min_period_us, time_before_nominal_vsync_us, time_before_timeout_vsync_us, ((early_frame) as i32), ((late_frame) as i32), ((slow_frame) as i32), frame_rate, (3235823343 as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frame_rate = qsync_min_fps;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frame_rate = qsync_min_fps;
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid frame %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_setup_sim_qsync_frame\0".as_ptr()) as *const u8), (370 as i32), frame) };
            break '__kf_sw_1;
        },
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_setup_sim_qsync_frame\0".as_ptr()) as *const u8), (374 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), frame, qsync_min_fps, frame_rate, (3235823343 as u32));
    ((((*(phys_enc)).ops).control_te).unwrap_unchecked())(phys_enc, ((0 as i32)) != 0);
    ((((*((*(phys_enc)).hw_intf)).ops).setup_vsync_source).unwrap_unchecked())((*(phys_enc)).hw_intf, frame_rate);
    ((((*((*(phys_enc)).hw_intf)).ops).vsync_sel).unwrap_unchecked())((*(phys_enc)).hw_intf, (((15 as i32)) as u32));
    ((((*(phys_enc)).ops).control_te).unwrap_unchecked())(phys_enc, ((1 as i32)) != 0);
    (*(phys_enc)).sim_qsync_frame = frame;
    spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, flags);
}

// source line 383
unsafe extern "C" fn _sde_encoder_phys_cmd_process_sim_qsync_event(mut phys_enc: *mut sde_encoder_phys, mut event: u32) {
    let mut qsync_mode: u32 = (0 as u32);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(((*(sde_enc)).disp_info).is_te_using_watchdog_timer))) || ((!((((*(sde_enc)).mode_info).qsync_min_fps) != 0)))) {
        return;
    }
    qsync_mode = (if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_process_sim_qsync_event\0".as_ptr()) as *const u8), (396 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((ktime_to_us(ktime_get())).wrapping_sub(ktime_to_us((*(phys_enc)).last_vsync_timestamp))), qsync_mode, (*(phys_enc)).sim_qsync_frame, event, (3235823343 as u32));
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            if (qsync_mode) != 0 {
                _sde_encoder_phys_cmd_setup_sim_qsync_frame(phys_enc, (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info), (((1 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (qsync_mode) != 0 {
                _sde_encoder_phys_cmd_setup_sim_qsync_frame(phys_enc, (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info), (((2 as i32)) as u32));
            } else {
                if (((*(phys_enc)).sim_qsync_frame) != ((0 as u32))) {
                    _sde_encoder_phys_cmd_setup_sim_qsync_frame(phys_enc, (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info), (0 as u32));
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid event %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_process_sim_qsync_event\0".as_ptr()) as *const u8), (415 as i32), event) };
            break '__kf_sw_1;
        },
    }
}

// source line 420
unsafe extern "C" fn _sde_encoder_phys_signal_frame_done(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut scheduler_status: u32 = (4294965390 as u32);
    let mut event: u32 = (0 as u32);
    let mut info: [sde_hw_pp_vsync_info; 4] = { let mut __init: [sde_hw_pp_vsync_info; 4] = core::mem::zeroed();
__init[0].pp_idx = (0 as u32);
__init };
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    ctl = (*(phys_enc)).hw_ctl;
    if (!(!(ctl).is_null())) {
        return;
    }
    if (((((*(phys_enc)).parent_ops).handle_frame_done).is_some()) && ((((atomic_add_unless((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32)) != 0)) {
        event = (((9 as u64)) as u32);
        spin_lock((*(phys_enc)).enc_spinlock);
        ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, event);
        if ((*(cmd_enc)).frame_tx_timeout_report_cnt) != 0 {
            (*(phys_enc)).recovered = ((1 as i32)) != 0;
        }
        spin_unlock((*(phys_enc)).enc_spinlock);
    }
    if (((*(ctl)).ops).get_scheduler_status).is_some() {
        scheduler_status = ((((*(ctl)).ops).get_scheduler_status).unwrap_unchecked())(ctl);
    }
    sde_encoder_helper_get_pp_line_count((*(phys_enc)).parent, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_signal_frame_done\0".as_ptr()) as *const u8), (455 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(ctl)).idx).wrapping_sub((1 as i32))), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), event, scheduler_status, (((*(phys_enc)).autorefresh_disable_trans) as i32), ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).pp_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).intf_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).intf_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).wr_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).rd_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).pp_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).intf_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).intf_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).wr_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).rd_ptr_line_count, (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
    if (*(phys_enc)).autorefresh_disable_trans {
        if ((((!((*(phys_enc)).sde_kms).is_null()) && (((*((*((*(phys_enc)).sde_kms)).catalog)).hw_fence_rev) != 0))) && ((((*(ctl)).ops).trigger_output_fence_override).is_some())) {
            ((((*(ctl)).ops).trigger_output_fence_override).unwrap_unchecked())(ctl);
        }
        (*(phys_enc)).autorefresh_disable_trans = ((0 as i32)) != 0;
    }
    __wake_up((((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 473
unsafe extern "C" fn sde_encoder_phys_cmd_ctl_done_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut crtc_id: i32 = (0 as i32);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    if !((*(phys_enc)).parent).is_null() {
        crtc = (*((*(phys_enc)).parent)).crtc;
    }
    if !(crtc).is_null() {
        crtc_id = ((((*(crtc)).base).id) as i32);
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"ctl_done_irq\0".as_ptr()) as *const u8), (0 as i32));
    _sde_encoder_phys_signal_frame_done(phys_enc);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"ctl_done_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 497
unsafe extern "C" fn sde_encoder_phys_cmd_pp_tx_done_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null())))) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"pp_done_irq\0".as_ptr()) as *const u8), (0 as i32));
    _sde_encoder_phys_signal_frame_done(phys_enc);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"pp_done_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 511
unsafe extern "C" fn sde_encoder_phys_cmd_autorefresh_done_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut lock_flags: u64 = 0 as u64;
    let mut new_cnt: i32 = 0 as i32;
    if (!(!(cmd_enc).is_null())) {
        return;
    }
    phys_enc = (((&raw mut (*(cmd_enc)).base)) as *mut sde_encoder_phys);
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
    new_cnt = ((atomic_add_unless((((&raw mut ((*(cmd_enc)).autorefresh).kickoff_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32);
    spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_autorefresh_done_irq\0".as_ptr()) as *const u8), (528 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), new_cnt, (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
    if (new_cnt) != 0 {
        _sde_encoder_phys_signal_frame_done(phys_enc);
    }
    __wake_up((((&raw mut ((*(cmd_enc)).autorefresh).kickoff_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 537
unsafe extern "C" fn sde_encoder_phys_cmd_te_rd_ptr_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut scheduler_status: u32 = (4294965390 as u32);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut info: [sde_hw_pp_vsync_info; 4] = { let mut __init: [sde_hw_pp_vsync_info; 4] = core::mem::zeroed();
__init[0].pp_idx = (0 as u32);
__init };
    let mut te_timestamp: *mut sde_encoder_phys_cmd_te_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd_te_timestamp);
    let mut scc_status: sde_cesta_scc_status = { let mut __init: sde_cesta_scc_status = core::mem::zeroed();
__init.frame_region = (0 as u32);
__init };
    let mut cesta_client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    let mut lock_flags: u64 = 0 as u64;
    let mut fence_ready: u32 = (0 as u32);
    let mut crtc_id: i32 = (0 as i32);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    if (((((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*(phys_enc)).hw_pp).is_null()))))) || ((!(!((*(phys_enc)).hw_intf).is_null()))))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
        return;
    }
    if !((*(phys_enc)).parent).is_null() {
        crtc = (*((*(phys_enc)).parent)).crtc;
    }
    if !(crtc).is_null() {
        crtc_id = ((((*(crtc)).base).id) as i32);
    }
    mi_sde_encoder_save_vsync_info(phys_enc);
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"rd_ptr_irq\0".as_ptr()) as *const u8), (0 as i32));
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    ctl = (*(phys_enc)).hw_ctl;
    cesta_client = sde_encoder_get_cesta_client((*(phys_enc)).parent);
    if (((*(ctl)).ops).get_scheduler_status).is_some() {
        scheduler_status = ((((*(ctl)).ops).get_scheduler_status).unwrap_unchecked())(ctl);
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
    te_timestamp = { let mut head__: *mut list_head = (((&raw mut (*(cmd_enc)).te_timestamp_list)) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd_te_timestamp) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd_te_timestamp) }) };
    if !(te_timestamp).is_null() {
        list_del_init((((&raw mut (*(te_timestamp)).list)) as *mut list_head));
        (*(te_timestamp)).timestamp = ktime_get();
        list_add_tail((((&raw mut (*(te_timestamp)).list)) as *mut list_head), (((&raw mut (*(cmd_enc)).te_timestamp_list)) as *mut list_head));
    }
    spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
    if ((((scheduler_status) != ((((1 as i32)) as u32)))) && ((((*(ctl)).ops).get_hw_fence_status).is_some())) {
        fence_ready = ((((((*(ctl)).ops).get_hw_fence_status).unwrap_unchecked())(ctl)) as u32);
    }
    sde_encoder_helper_get_pp_line_count((*(phys_enc)).parent, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_te_rd_ptr_irq\0".as_ptr()) as *const u8), (591 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), scheduler_status, fence_ready, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).pp_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).intf_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).intf_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).wr_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).rd_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).pp_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).intf_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).intf_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).wr_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).rd_ptr_line_count, (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
    if !(cesta_client).is_null() {
        sde_cesta_get_status(cesta_client, (((&raw mut (scc_status))) as *mut sde_cesta_scc_status));
    }
    _sde_encoder_phys_cmd_process_sim_qsync_event(phys_enc, (((1 as i32)) as u32));
    if (((*(phys_enc)).parent_ops).handle_vblank_virt).is_some() {
        ((((*(phys_enc)).parent_ops).handle_vblank_virt).unwrap_unchecked())((*(phys_enc)).parent, phys_enc);
    }
    atomic_add_unless((((&raw mut (*(cmd_enc)).pending_vblank_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32));
    __wake_up((((&raw mut (*(cmd_enc)).pending_vblank_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"rd_ptr_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 606
unsafe extern "C" fn sde_encoder_phys_cmd_wr_ptr_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut event: u32 = (0 as u32);
    let mut qsync_mode: u32 = (0 as u32);
    let mut info: [sde_hw_pp_vsync_info; 4] = { let mut __init: [sde_hw_pp_vsync_info; 4] = core::mem::zeroed();
__init[0].pp_idx = (0 as u32);
__init };
    let mut crtc_id: i32 = (0 as i32);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
        return;
    }
    if !((*(phys_enc)).parent).is_null() {
        crtc = (*((*(phys_enc)).parent)).crtc;
    }
    if !(crtc).is_null() {
        crtc_id = ((((*(crtc)).base).id) as i32);
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"wr_ptr_irq\0".as_ptr()) as *const u8), (0 as i32));
    ctl = (*(phys_enc)).hw_ctl;
    qsync_mode = (if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
    if atomic_add_unless((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32)) {
        event = (((16 as u64)) as u32);
        if (((*(phys_enc)).parent_ops).handle_frame_done).is_some() {
            spin_lock((*(phys_enc)).enc_spinlock);
            ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, event);
            spin_unlock((*(phys_enc)).enc_spinlock);
        }
    }
    sde_encoder_helper_get_pp_line_count((*(phys_enc)).parent, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_wr_ptr_irq\0".as_ptr()) as *const u8), (645 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(ctl)).idx).wrapping_sub((1 as i32))), event, qsync_mode, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).pp_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).intf_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).intf_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).wr_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).rd_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).pp_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).intf_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).intf_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).wr_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).rd_ptr_line_count, (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
    if (((qsync_mode) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0)))) {
        sde_encoder_override_tearcheck_rd_ptr(phys_enc);
    }
    sde_encoder_handle_frequency_stepping(phys_enc, (((1 as i32)) as u32));
    __wake_up((((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"wr_ptr_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 658
unsafe extern "C" fn sde_encoder_phys_cmd_tear_detect_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (!(!(cmd_enc).is_null())) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"tear_detect_irq\0".as_ptr()) as *const u8), (0 as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_tear_detect_irq\0".as_ptr()) as *const u8), (672 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"tear_detect_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 677
unsafe extern "C" fn sde_encoder_phys_cmd_te_assert_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (!(!(cmd_enc).is_null())) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"te_assert_irq\0".as_ptr()) as *const u8), (0 as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_te_assert_irq\0".as_ptr()) as *const u8), (691 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"te_assert_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 696
unsafe extern "C" fn sde_encoder_phys_cmd_te_deassert_irq(mut arg: *mut core::ffi::c_void, mut irq_idx: i32) {
    let mut phys_enc: *mut sde_encoder_phys = ((arg) as *mut sde_encoder_phys);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (!(!(cmd_enc).is_null())) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"te_deassert_irq\0".as_ptr()) as *const u8), (0 as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_te_deassert_irq\0".as_ptr()) as *const u8), (710 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"te_deassert_irq\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 715
unsafe extern "C" fn _sde_encoder_phys_cmd_setup_irq_hw_idx(mut phys_enc: *mut sde_encoder_phys) {
    let mut irq: *mut sde_encoder_irq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_irq);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((((!(!((*(phys_enc)).sde_kms).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null()))))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args %d %d %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_setup_irq_hw_idx\0".as_ptr()) as *const u8), (723 as i32), (((!(!((*(phys_enc)).sde_kms).is_null()))) as i32), (((!(!((*(phys_enc)).hw_pp).is_null()))) as i32), (((!(!((*(phys_enc)).hw_ctl).is_null()))) as i32)) };
        return;
    }
    if ((((((*(phys_enc)).has_intf_te) as i32)) != 0) && ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid intf configuration\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_setup_irq_hw_idx\0".as_ptr()) as *const u8), (728 as i32)) };
        return;
    }
    sde_kms = (*(phys_enc)).sde_kms;
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((6 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).hw_idx = (*((*(phys_enc)).hw_ctl)).idx;
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((7 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).hw_idx = (*((*(phys_enc)).hw_ctl)).idx;
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((1 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).hw_idx = (((*((*(phys_enc)).hw_pp)).idx) as i32);
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((8 as i32)) as isize))) as *mut sde_encoder_irq);
    if (*(phys_enc)).has_intf_te {
        (*(irq)).hw_idx = (((*((*(phys_enc)).hw_intf)).idx) as i32);
    } else {
        (*(irq)).hw_idx = (((*((*(phys_enc)).hw_pp)).idx) as i32);
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((9 as i32)) as isize))) as *mut sde_encoder_irq);
    if (*(phys_enc)).has_intf_te {
        (*(irq)).hw_idx = (((*((*(phys_enc)).hw_intf)).idx) as i32);
    } else {
        (*(irq)).hw_idx = (((*((*(phys_enc)).hw_pp)).idx) as i32);
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((18 as i32)) as isize))) as *mut sde_encoder_irq);
    if (*(phys_enc)).has_intf_te {
        (*(irq)).hw_idx = (((*((*(phys_enc)).hw_intf)).idx) as i32);
    } else {
        (*(irq)).hw_idx = (((*((*(phys_enc)).hw_pp)).idx) as i32);
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((20 as i32)) as isize))) as *mut sde_encoder_irq);
    if (*(phys_enc)).has_intf_te {
        (*(irq)).hw_idx = (((*((*(phys_enc)).hw_intf)).idx) as i32);
    } else {
        (*(irq)).hw_idx = (((*((*(phys_enc)).hw_pp)).idx) as i32);
    }
    if (*(phys_enc)).has_intf_te {
        irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((21 as i32)) as isize))) as *mut sde_encoder_irq);
        (*(irq)).hw_idx = (((*((*(phys_enc)).hw_intf)).idx) as i32);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
            irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((22 as i32)) as isize))) as *mut sde_encoder_irq);
            (*(irq)).hw_idx = (((*((*(phys_enc)).hw_intf)).idx) as i32);
        }
    }
}

// source line 778
unsafe extern "C" fn sde_encoder_phys_cmd_cont_splash_mode_set(mut phys_enc: *mut sde_encoder_phys, mut adj_mode: *mut drm_display_mode) {
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    if (((!(!(phys_enc).is_null()))) || ((!(!(adj_mode).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_cont_splash_mode_set\0".as_ptr()) as *const u8), (787 as i32)) };
        return;
    }
    (*(phys_enc)).cached_mode = (*(adj_mode));
    (*(phys_enc)).enable_state = (((4 as i32)) as u32);
    if (((!(!((*(phys_enc)).hw_ctl).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid ctl:%d pp:%d\n\0".as_ptr()) as *const u8), (((((*(phys_enc)).hw_ctl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl)))) as i32), (((((*(phys_enc)).hw_pp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong)))) as i32));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if sde_encoder_phys_cmd_is_master(phys_enc) {
        cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
        hw_pp = (*(phys_enc)).hw_pp;
        hw_intf = (*(phys_enc)).hw_intf;
        if ((((((((*(phys_enc)).has_intf_te) as i32)) != 0) && (!(hw_intf).is_null()))) && ((((*(hw_intf)).ops).get_autorefresh).is_some())) {
            ((((*(hw_intf)).ops).get_autorefresh).unwrap_unchecked())(hw_intf, (((&raw mut ((*(cmd_enc)).autorefresh).cfg)) as *mut sde_hw_autorefresh));
        } else {
            if ((!(hw_pp).is_null()) && ((((*(hw_pp)).ops).get_autorefresh).is_some())) {
                ((((*(hw_pp)).ops).get_autorefresh).unwrap_unchecked())(hw_pp, (((&raw mut ((*(cmd_enc)).autorefresh).cfg)) as *mut sde_hw_autorefresh));
            }
        }
        if ((!(hw_intf).is_null()) && ((((*(hw_intf)).ops).reset_counter).is_some())) {
            ((((*(hw_intf)).ops).reset_counter).unwrap_unchecked())(hw_intf);
        }
    }
    _sde_encoder_phys_cmd_setup_irq_hw_idx(phys_enc);
}

// source line 822
unsafe extern "C" fn sde_encoder_phys_cmd_mode_set(mut phys_enc: *mut sde_encoder_phys, mut mode: *mut drm_display_mode, mut adj_mode: *mut drm_display_mode, mut reinit_mixers: *mut bool) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut rm: *mut sde_rm = (((&raw mut (*((*(phys_enc)).sde_kms)).rm)) as *mut sde_rm);
    let mut iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut i: i32 = 0 as i32;
    let mut instance: i32 = 0 as i32;
    if (((((!(!(phys_enc).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(adj_mode).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_mode_set\0".as_ptr()) as *const u8), (834 as i32)) };
        return;
    }
    (*(phys_enc)).cached_mode = (*(adj_mode));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d caching mode:\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    drm_mode_debug_printmodeline(((adj_mode) as *const drm_display_mode));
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
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_mode_set\0".as_ptr()) as *const u8), (850 as i32), ((-1i128) as i32), (*((*(phys_enc)).hw_ctl)).idx, (*(to_sde_hw_ctl((iter).hw))).idx, (3235823343 as u32));
                }
                (*(phys_enc)).hw_ctl = to_sde_hw_ctl((iter).hw);
            }
        }
    }
    if IS_ERR_OR_NULL((((*(phys_enc)).hw_ctl) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d failed to init ctl: %ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_mode_set\0".as_ptr()) as *const u8), (858 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err((((*(phys_enc)).hw_ctl) as *const core::ffi::c_void))) };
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
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d failed to init intf: %ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_mode_set\0".as_ptr()) as *const u8), (871 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err((((*(phys_enc)).hw_intf) as *const core::ffi::c_void))) };
        (*(phys_enc)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
        return;
    }
    _sde_encoder_phys_cmd_setup_irq_hw_idx(phys_enc);
    (*(phys_enc)).kickoff_timeout_ms = sde_encoder_helper_get_kickoff_timeout_ms((*(phys_enc)).parent);
}

// source line 882
unsafe extern "C" fn _sde_encoder_phys_cmd_handle_framedone_timeout(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut recovery_events: bool = false;
    let mut frame_event: u32 = 0 as u32;
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut pending_kickoff_cnt: u32 = 0 as u32;
    let mut lock_flags: u64 = 0 as u64;
    '__lbl_exit: {
        cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
        recovery_events = sde_encoder_recovery_events_enabled((*(phys_enc)).parent);
        frame_event = (((10 as u64)) as u32);
        if (((!(!((*(phys_enc)).hw_pp).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        conn = (*(phys_enc)).connector;
        if (!(atomic_add_unless((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32)))) {
            return (0 as i32);
        }
        { let __lp = ((&raw mut (*(cmd_enc)).frame_tx_timeout_report_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        pending_kickoff_cnt = ((((atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))).wrapping_add((1 as i32)))) as u32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_handle_framedone_timeout\0".as_ptr()) as *const u8), (910 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (*(cmd_enc)).frame_tx_timeout_report_cnt, pending_kickoff_cnt, frame_event, (3235823343 as u32));
        if (sde_connector_esd_status((*(phys_enc)).connector)) != 0 {
            break '__lbl_exit;
        }
        if (((*(cmd_enc)).frame_tx_timeout_report_cnt) == ((1 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d pp:%d kickoff timed out ctl %d koff_cnt %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_handle_framedone_timeout\0".as_ptr()) as *const u8), (922 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_ctl)).idx).wrapping_sub((1 as i32))), pending_kickoff_cnt) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_handle_framedone_timeout\0".as_ptr()) as *const u8), (924 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (2989 as i32), (3235823343 as u32));
            mutex_lock((*(phys_enc)).vblank_ctl_lock);
            sde_encoder_helper_unregister_irq(phys_enc, (((8 as i32)) as u32));
            if sde_kms_is_secure_session_inprogress((*(phys_enc)).sde_kms) {
                sde_dbg_dump((0 as u32), ((b"_sde_encoder_phys_cmd_handle_framedone_timeout\0".as_ptr()) as *const u8), (((16777215 as i32)) as u64), ((b"secure\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } else {
                sde_dbg_dump((0 as u32), ((b"_sde_encoder_phys_cmd_handle_framedone_timeout\0".as_ptr()) as *const u8), (((16777215 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            sde_encoder_helper_register_irq(phys_enc, (((8 as i32)) as u32));
            mutex_unlock((*(phys_enc)).vblank_ctl_lock);
        }
        if recovery_events {
            sde_connector_event_notify(conn, (2147483655 as u32), (((1u64)) as u32), (((1 as i32)) as u32));
        } else {
            if ((*(cmd_enc)).frame_tx_timeout_report_cnt) != 0 {
                sde_dbg_dump((0 as u32), ((b"_sde_encoder_phys_cmd_handle_framedone_timeout\0".as_ptr()) as *const u8), (0 as u64), ((b"panic\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        }
        (*(phys_enc)).enable_state = (((5 as i32)) as u32);
    } // label: exit
    if (((*(phys_enc)).parent_ops).handle_frame_done).is_some() {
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
        ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, frame_event);
        spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
    }
    return ((110 as i32)).wrapping_neg();
    0 as i32
}

// source line 959
unsafe extern "C" fn _sde_encoder_phys_is_ppsplit_slave(mut phys_enc: *mut sde_encoder_phys) -> bool {
    if (!(!(phys_enc).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((((_sde_encoder_phys_is_ppsplit(phys_enc)) as i32)) != 0) && ((((*(phys_enc)).split_role) == ((((3 as i32)) as u32)))));
}

// source line 969
unsafe extern "C" fn _sde_encoder_phys_is_disabling_ppsplit_slave(mut phys_enc: *mut sde_encoder_phys) -> bool {
    let mut old_top: u32 = 0 as u32;
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).connector).is_null()))))) || ((((*(phys_enc)).split_role) != ((((3 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    old_top = sde_connector_get_old_topology_name((*((*(phys_enc)).connector)).state);
    return ((old_top) == ((((10 as i32)) as u32)));
}

// source line 984
unsafe extern "C" fn _sde_encoder_phys_cmd_poll_write_pointer_started(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut info: sde_hw_pp_vsync_info = core::mem::zeroed::<sde_hw_pp_vsync_info>();
    let mut timeout_us: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
        hw_pp = (*(phys_enc)).hw_pp;
        hw_intf = (*(phys_enc)).hw_intf;
        timeout_us = (((20000 as i32)) as u32);
        ret = (0 as i32);
        if (((!(!(hw_pp).is_null()))) || ((!(!(hw_intf).is_null())))) {
            return (0 as i32);
        }
        if (*(phys_enc)).has_intf_te {
            if (((!((((*(hw_intf)).ops).get_vsync_info).is_some()))) || ((!((((*(hw_intf)).ops).poll_timeout_wr_ptr).is_some())))) {
                break '__lbl_end;
            }
        } else {
            if (((!((((*(hw_pp)).ops).get_vsync_info).is_some()))) || ((!((((*(hw_pp)).ops).poll_timeout_wr_ptr).is_some())))) {
                break '__lbl_end;
            }
        }
        if (*(phys_enc)).has_intf_te {
            ret = ((((*(hw_intf)).ops).get_vsync_info).unwrap_unchecked())(hw_intf, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
        } else {
            ret = ((((*(hw_pp)).ops).get_vsync_info).unwrap_unchecked())(hw_pp, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
        }
        if (ret) != 0 {
            return ret;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp:%d intf:%d rd_ptr %d wr_ptr %d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (info).rd_ptr_line_count, (info).wr_ptr_line_count);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_poll_write_pointer_started\0".as_ptr()) as *const u8), (1025 as i32), (4 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (info).wr_ptr_line_count, (3235823343 as u32));
        if (*(phys_enc)).has_intf_te {
            ret = ((((*(hw_intf)).ops).poll_timeout_wr_ptr).unwrap_unchecked())(hw_intf, timeout_us);
        } else {
            ret = ((((*(hw_pp)).ops).poll_timeout_wr_ptr).unwrap_unchecked())(hw_pp, timeout_us);
        }
        if (ret) != 0 {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_poll_write_pointer_started\0".as_ptr()) as *const u8), (1034 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), timeout_us, ret, (3235823343 as u32));
            sde_dbg_dump((0 as u32), ((b"_sde_encoder_phys_cmd_poll_write_pointer_started\0".as_ptr()) as *const u8), (((16777215 as i32)) as u64), ((b"panic\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 1042
unsafe extern "C" fn _sde_encoder_phys_cmd_is_ongoing_pptx(mut phys_enc: *mut sde_encoder_phys) -> bool {
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut info: sde_hw_pp_vsync_info = core::mem::zeroed::<sde_hw_pp_vsync_info>();
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    if (!(!(phys_enc).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (*(phys_enc)).has_intf_te {
        hw_intf = (*(phys_enc)).hw_intf;
        if (((!(!(hw_intf).is_null()))) || ((!((((*(hw_intf)).ops).get_vsync_info).is_some())))) {
            return ((0 as i32)) != 0;
        }
        ((((*(hw_intf)).ops).get_vsync_info).unwrap_unchecked())(hw_intf, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
    } else {
        hw_pp = (*(phys_enc)).hw_pp;
        if (((!(!(hw_pp).is_null()))) || ((!((((*(hw_pp)).ops).get_vsync_info).is_some())))) {
            return ((0 as i32)) != 0;
        }
        ((((*(hw_pp)).ops).get_vsync_info).unwrap_unchecked())(hw_pp, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_is_ongoing_pptx\0".as_ptr()) as *const u8), (1068 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), (info).wr_ptr_line_count, (info).intf_frame_count, ((((*(phys_enc)).cached_mode).vdisplay) as i32), (3235823343 as u32));
    if (((((info).wr_ptr_line_count) > ((0 as u32)))) && ((((info).wr_ptr_line_count) < (((((*(phys_enc)).cached_mode).vdisplay) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1077
unsafe extern "C" fn _sde_encoder_phys_cmd_is_scheduler_idle(mut phys_enc: *mut sde_encoder_phys) -> bool {
    let mut wr_ptr_wait_success: bool = ((1 as i32)) != 0;
    let mut lock_flags: u64 = 0 as u64;
    let mut ret: bool = ((0 as i32)) != 0;
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut ctl: *mut sde_hw_ctl = (*(phys_enc)).hw_ctl;
    let mut frame_trigger_mode: u32 = (*(phys_enc)).frame_trigger_mode;
    if sde_encoder_phys_cmd_is_master(phys_enc) {
        wr_ptr_wait_success = (*(cmd_enc)).wr_ptr_wait_success;
    }
    if (((((((((((((((wr_ptr_wait_success) as i32)) != 0) && (((frame_trigger_mode) == ((((2 as i32)) as u32)))))) && ((((*(ctl)).ops).get_scheduler_status).is_some()))) && ((((*(phys_enc)).parent_ops).handle_frame_done).is_some()))) && (((atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)))))) && ((((((((((*(ctl)).ops).get_scheduler_status).unwrap_unchecked())(ctl)) as u64)) & ((1 as u64)))) != 0))) && ((((atomic_add_unless((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32)) != 0)) {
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
        ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, (((9 as u64)) as u32));
        spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_is_scheduler_idle\0".as_ptr()) as *const u8), (1114 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
        ret = ((1 as i32)) != 0;
    }
    return ret;
}

// source line 1122
unsafe extern "C" fn _sde_encoder_phys_cmd_wait_for_idle(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut wait_info: sde_encoder_wait_info = { let mut __init: sde_encoder_wait_info = core::mem::zeroed();
__init.wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
__init };
    let mut intr_idx: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_wait_for_idle\0".as_ptr()) as *const u8), (1130 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((sde_encoder_check_ctl_done_support((*(phys_enc)).parent)) as i32)) != 0) && ((!(sde_encoder_phys_cmd_is_master(phys_enc))))) {
        return (0 as i32);
    }
    if ((atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))) > ((1 as i32))) {
        (wait_info).count_check = (((1 as i32)) as u32);
    }
    (wait_info).wq = (((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head);
    (wait_info).atomic_cnt = (((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t);
    (wait_info).timeout_ms = (((*(phys_enc)).kickoff_timeout_ms) as i64);
    if _sde_encoder_phys_is_ppsplit_slave(phys_enc) {
        return (0 as i32);
    }
    if _sde_encoder_phys_cmd_is_scheduler_idle(phys_enc) {
        return (0 as i32);
    }
    intr_idx = (((if (((sde_encoder_check_ctl_done_support((*(phys_enc)).parent)) as i32)) != 0 { (7 as i32) } else { (1 as i32) })) as u32);
    ret = sde_encoder_helper_wait_for_irq(phys_enc, intr_idx, (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
    if ((ret) == (((110 as i32)).wrapping_neg())) {
        if _sde_encoder_phys_cmd_is_scheduler_idle(phys_enc) {
            return (0 as i32);
        }
        _sde_encoder_phys_cmd_handle_framedone_timeout(phys_enc);
    }
    return ret;
}

// source line 1165
unsafe extern "C" fn _sde_encoder_phys_cmd_wait_for_autorefresh_done(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut wait_info: sde_encoder_wait_info = { let mut __init: sde_encoder_wait_info = core::mem::zeroed();
__init.wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
__init };
    let mut ret: i32 = (0 as i32);
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_wait_for_autorefresh_done\0".as_ptr()) as *const u8), (1174 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(sde_encoder_phys_cmd_is_master(phys_enc))) {
        return (0 as i32);
    }
    (wait_info).wq = (((&raw mut ((*(cmd_enc)).autorefresh).kickoff_wq)) as *mut wait_queue_head);
    (wait_info).atomic_cnt = (((&raw mut ((*(cmd_enc)).autorefresh).kickoff_cnt)) as *mut atomic_t);
    (wait_info).timeout_ms = ((_sde_encoder_phys_cmd_get_idle_timeout(phys_enc)) as i64);
    ret = sde_encoder_helper_wait_for_irq(phys_enc, (((9 as i32)) as u32), (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
    if (!((ret) != 0)) {
        ret = _sde_encoder_phys_cmd_poll_write_pointer_started(phys_enc);
    } else {
        sde_encoder_helper_report_irq_timeout(phys_enc, (((9 as i32)) as u32));
    }
    return ret;
}

// source line 1201
unsafe extern "C" fn sde_encoder_phys_cmd_control_vblank_irq(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) -> i32 {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut ret: i32 = 0 as i32;
    let mut refcount: u32 = 0 as u32;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    '__lbl_end: {
        cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
        ret = (0 as i32);
        if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_control_vblank_irq\0".as_ptr()) as *const u8), (1212 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_kms = (*(phys_enc)).sde_kms;
        mutex_lock((*(phys_enc)).vblank_ctl_lock);
        if (!(sde_encoder_phys_cmd_is_master(phys_enc))) {
            break '__lbl_end;
        }
        refcount = ((atomic_read((((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t)) as *const atomic_t))) as u32);
        if (((!(enable))) && (((refcount) == ((0 as u32))))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d [%pS] enable=%d/%d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), core::ptr::null_mut::<core::ffi::c_void>(), ((enable) as i32), refcount);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_control_vblank_irq\0".as_ptr()) as *const u8), (1233 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), ((enable) as i32), refcount, (3235823343 as u32));
        if (((((enable) as i32)) != 0) && (((atomic_inc_return((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t))) == ((1 as i32))))) {
            ret = sde_encoder_helper_register_irq(phys_enc, (((8 as i32)) as u32));
            if (ret) != 0 {
                atomic_dec_return((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t));
            }
        } else {
            if (((!(enable))) && (((atomic_dec_return((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t))) == ((0 as i32))))) {
                ret = sde_encoder_helper_unregister_irq(phys_enc, (((8 as i32)) as u32));
                if (ret) != 0 {
                    atomic_inc_return((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t));
                }
            }
        }
    } // label: end
    mutex_unlock((*(phys_enc)).vblank_ctl_lock);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d control vblank irq error %d, enable %d, refcount %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_control_vblank_irq\0".as_ptr()) as *const u8), (1252 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret, ((enable) as i32), refcount) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_control_vblank_irq\0".as_ptr()) as *const u8), (1255 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), ((enable) as i32), refcount, (60333 as i32), (3235823343 as u32));
    }
    return ret;
    0 as i32
}

// source line 1261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_cmd_dynamic_irq_control(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(phys_enc).is_null())) {
        return;
    }
    if (((((_sde_encoder_phys_is_ppsplit_slave(phys_enc)) as i32)) != 0) || ((((_sde_encoder_phys_is_disabling_ppsplit_slave(phys_enc)) as i32)) != 0)) {
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if enable {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            sde_encoder_helper_register_irq(phys_enc, (((20 as i32)) as u32));
        }
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((*(phys_enc)).has_intf_te) as i32)) != 0)) {
            sde_encoder_helper_register_irq(phys_enc, (((21 as i32)) as u32));
        }
        if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0))) && (((((*(phys_enc)).has_intf_te) as i32)) != 0)) {
            sde_encoder_helper_register_irq(phys_enc, (((22 as i32)) as u32));
        }
    } else {
        if ((if (((((!(!(phys_enc).is_null()))) || (false))) || (false)) { (0 as i32) } else { ((((((*((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((20 as i32)) as isize))).irq_idx) >= ((0 as i32)))) as i32) })) != 0 {
            sde_encoder_helper_unregister_irq(phys_enc, (((20 as i32)) as u32));
        }
        if ((if (((((!(!(phys_enc).is_null()))) || (false))) || (false)) { (0 as i32) } else { ((((((*((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((21 as i32)) as isize))).irq_idx) >= ((0 as i32)))) as i32) })) != 0 {
            sde_encoder_helper_unregister_irq(phys_enc, (((21 as i32)) as u32));
        }
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0) && (((if (((((!(!(phys_enc).is_null()))) || (false))) || (false)) { (0 as i32) } else { ((((((*((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((22 as i32)) as isize))).irq_idx) >= ((0 as i32)))) as i32) })) != 0)) {
            sde_encoder_helper_unregister_irq(phys_enc, (((22 as i32)) as u32));
        }
    }
}

// source line 1304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_cmd_irq_control(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut ctl_done_supported: bool = ((0 as i32)) != 0;
    if (!(!(phys_enc).is_null())) {
        return;
    }
    if (((((_sde_encoder_phys_is_ppsplit_slave(phys_enc)) as i32)) != 0) || ((((_sde_encoder_phys_is_disabling_ppsplit_slave(phys_enc)) as i32)) != 0)) {
        return;
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_irq_control\0".as_ptr()) as *const u8), (1324 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), ((enable) as i32), atomic_read((((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
    ctl_done_supported = sde_encoder_check_ctl_done_support((*(phys_enc)).parent);
    if enable {
        if (!(ctl_done_supported)) {
            sde_encoder_helper_register_irq(phys_enc, (((1 as i32)) as u32));
        }
        sde_encoder_phys_cmd_control_vblank_irq(phys_enc, ((1 as i32)) != 0);
        if sde_encoder_phys_cmd_is_master(phys_enc) {
            sde_encoder_helper_register_irq(phys_enc, (((18 as i32)) as u32));
            sde_encoder_helper_register_irq(phys_enc, (((9 as i32)) as u32));
            if ctl_done_supported {
                sde_encoder_helper_register_irq(phys_enc, (((7 as i32)) as u32));
            }
        }
    } else {
        if sde_encoder_phys_cmd_is_master(phys_enc) {
            sde_encoder_helper_unregister_irq(phys_enc, (((18 as i32)) as u32));
            sde_encoder_helper_unregister_irq(phys_enc, (((9 as i32)) as u32));
            if ctl_done_supported {
                sde_encoder_helper_unregister_irq(phys_enc, (((7 as i32)) as u32));
            }
        }
        sde_encoder_phys_cmd_control_vblank_irq(phys_enc, ((0 as i32)) != 0);
        if (!(ctl_done_supported)) {
            sde_encoder_helper_unregister_irq(phys_enc, (((1 as i32)) as u32));
        }
    }
}

// source line 1360
unsafe extern "C" fn _get_tearcheck_cfg(mut phys_enc: *mut sde_encoder_phys, mut t_lines: *mut u32, mut c_height: *mut u32, mut s_pos: *mut u32) {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut info: *mut msm_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mode_info);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut qsync_mode: u32 = 0 as u32;
    let mut qsync_time_ns: i64 = 0 as i64;
    let mut default_time_ns: i64 = 0 as i64;
    let mut default_line_time_ns: i64 = 0 as i64;
    let mut ept_time_ns: i64 = 0 as i64;
    let mut extra_time_ns: i64 = 0 as i64;
    let mut ept_extra_time_ns: i64 = 0 as i64;
    let mut qsync_l_bound_ns: i64 = 0 as i64;
    let mut qsync_u_bound_ns: i64 = 0 as i64;
    let mut threshold_lines: u32 = 0 as u32;
    let mut ept_threshold_lines: u32 = 0 as u32;
    let mut yres: u32 = 0 as u32;
    let mut default_fps: u32 = 0 as u32;
    let mut qsync_min_fps: u32 = 0 as u32;
    let mut ept_fps: u32 = 0 as u32;
    let mut adjusted_threshold_lines: u32 = 0 as u32;
    let mut cfg_height: u32 = 0 as u32;
    let mut start_pos: u32 = 0 as u32;
    let mut x_: i64 = 0 as i64;
    let mut n_: i32 = 0 as i32;
    let mut d_: u32 = 0 as u32;
    let mut q: i64 = 0 as i64;
    let mut r: i64 = 0 as i64;
    let mut x___1: i64 = 0 as i64;
    let mut n___2: i32 = 0 as i32;
    let mut d___3: u32 = 0 as u32;
    let mut q__4: i64 = 0 as i64;
    let mut r__5: i64 = 0 as i64;
    let mut x___6: i32 = 0 as i32;
    let mut n___7: i64 = 0 as i64;
    let mut d___8: u32 = 0 as u32;
    let mut q__9: i32 = 0 as i32;
    let mut r__10: i32 = 0 as i32;
    let mut x___11: i32 = 0 as i32;
    let mut n___12: i64 = 0 as i64;
    let mut d___13: i64 = 0 as i64;
    let mut q__14: i32 = 0 as i32;
    let mut r__15: i32 = 0 as i32;
    let mut x___16: i64 = 0 as i64;
    let mut n___17: i32 = 0 as i32;
    let mut d___18: u32 = 0 as u32;
    let mut q__19: i64 = 0 as i64;
    let mut r__20: i64 = 0 as i64;
    let mut x___21: i32 = 0 as i32;
    let mut n___22: i64 = 0 as i64;
    let mut d___23: i64 = 0 as i64;
    let mut q__24: i32 = 0 as i32;
    let mut r__25: i32 = 0 as i32;
    '__lbl_exit: {
        '__lbl_end: {
            conn = (*(phys_enc)).connector;
            cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
            sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
            info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
            mode = (((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode);
            ept_time_ns = (0 as i64);
            extra_time_ns = (0 as i64);
            ept_extra_time_ns = (0 as i64);
            ept_threshold_lines = (0 as u32);
            qsync_min_fps = (0 as u32);
            ept_fps = (0 as u32);
            (*(t_lines)) = { let __lp = (c_height) as *mut u32; let __v: u32 = { let __lp = (s_pos) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v }; *__lp = __v; __v };
            if (((((!(!(conn).is_null()))) || ((!(!((*(conn)).state).is_null()))))) || ((!(!((*(phys_enc)).sde_kms).is_null())))) {
                return;
            }
            if (((((*((*(phys_enc)).hw_intf)).ops).is_te_32bit_supported).is_some()) && ((((((((*((*(phys_enc)).hw_intf)).ops).is_te_32bit_supported).unwrap_unchecked())((*(phys_enc)).hw_intf)) as i32)) != 0)) {
                cfg_height = (4294967280 as u32);
            } else {
                cfg_height = (((65520 as i32)) as u32);
            }
            adjusted_threshold_lines = (((4 as i32)) as u32);
            start_pos = (((*(mode)).vdisplay) as u32);
            yres = (((*(mode)).vtotal) as u32);
            default_fps = ((drm_mode_vrefresh(((mode) as *const drm_display_mode))) as u32);
            qsync_mode = (if !(conn).is_null() { (*({ {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
            if ((qsync_mode) != ((((1 as i32)) as u32))) {
                break '__lbl_exit;
            }
            if (((*(phys_enc)).parent_ops).get_qsync_fps).is_some() {
                ((((*(phys_enc)).parent_ops).get_qsync_fps).unwrap_unchecked())((*(phys_enc)).parent, (((&raw mut (qsync_min_fps))) as *mut u32), (*(conn)).state, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector));
            }
            if (((((!((qsync_min_fps) != 0))) || ((!((default_fps) != 0))))) || ((!((yres) != 0)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d wrong qsync params %d %d %d\n\0".as_ptr()) as *const u8), ((b"_get_tearcheck_cfg\0".as_ptr()) as *const u8), (1406 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), qsync_min_fps, default_fps, yres) };
                break '__lbl_exit;
            } else {
                if ((qsync_min_fps) >= (default_fps)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d qsync fps:%d must be less than default:%d\n\0".as_ptr()) as *const u8), ((b"_get_tearcheck_cfg\0".as_ptr()) as *const u8), (1410 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), qsync_min_fps, default_fps) };
                    break '__lbl_exit;
                }
            }
            qsync_time_ns = { let mut x_: i64 = (1000000000 as i64);
let mut n_: i32 = (1 as i32);
let mut d_: u32 = qsync_min_fps;
let mut q: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i64 = { let __a: i64 = x_; let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as i64)))).wrapping_add({ let __a: i64 = ((r).wrapping_mul(((n_) as i64))); let __b: i64 = ((d_) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) };
            default_time_ns = { let mut x___1: i64 = (1000000000 as i64);
let mut n___2: i32 = (1 as i32);
let mut d___3: u32 = default_fps;
let mut q__4: i64 = { let __a: i64 = x___1; let __b: i64 = ((d___3) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r__5: i64 = { let __a: i64 = x___1; let __b: i64 = ((d___3) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q__4).wrapping_mul(((n___2) as i64)))).wrapping_add({ let __a: i64 = ((r__5).wrapping_mul(((n___2) as i64))); let __b: i64 = ((d___3) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) };
            sde_encoder_helper_get_jitter_bounds_ns(qsync_min_fps, (*(info)).jitter_numer, (*(info)).jitter_denom, (((&raw mut (qsync_l_bound_ns))) as *mut i64), (((&raw mut (qsync_u_bound_ns))) as *mut i64));
            if (((!((qsync_l_bound_ns) != 0))) || ((!((qsync_u_bound_ns) != 0)))) {
                qsync_l_bound_ns = { let __v: i64 = qsync_time_ns; qsync_u_bound_ns = __v; __v };
            }
            extra_time_ns = ((qsync_l_bound_ns).wrapping_sub(default_time_ns));
            default_line_time_ns = { let mut x___6: i32 = (1 as i32);
let mut n___7: i64 = default_time_ns;
let mut d___8: u32 = yres;
let mut q__9: i32 = (({ let __a: u32 = ((x___6) as u32); let __b: u32 = d___8; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r__10: i32 = (({ let __a: u32 = ((x___6) as u32); let __b: u32 = d___8; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q__9) as i64)).wrapping_mul(n___7))).wrapping_add({ let __a: i64 = ((((r__10) as i64)).wrapping_mul(n___7)); let __b: i64 = ((d___8) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) };
            threshold_lines = (({ let mut x___11: i32 = (1 as i32);
let mut n___12: i64 = extra_time_ns;
let mut d___13: i64 = default_line_time_ns;
let mut q__14: i32 = (({ let __a: i64 = ((x___11) as i64); let __b: i64 = d___13; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r__15: i32 = (({ let __a: i64 = ((x___11) as i64); let __b: i64 = d___13; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q__14) as i64)).wrapping_mul(n___12))).wrapping_add({ let __a: i64 = ((((r__15) as i64)).wrapping_mul(n___12)); let __b: i64 = d___13; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) }) as u32);
            adjusted_threshold_lines = ((threshold_lines) & ((!((((3 as i32)) as u32)))));
            if ((((adjusted_threshold_lines).wrapping_sub((((2 as i32)) as u32)))) > ((((4 as i32)) as u32))) {
                { let __old = adjusted_threshold_lines; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); adjusted_threshold_lines = __nv; __nv };
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*((*(phys_enc)).sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((36 as i32)) as u64), (((((&raw mut (*((*((*(phys_enc)).sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((36 as i32)) as u64), (((((&raw mut (*((*((*(phys_enc)).sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                { let __old = cfg_height; let __nv = __old.wrapping_sub(((start_pos).wrapping_add(threshold_lines))); cfg_height = __nv; __nv };
                ept_fps = (((if ((!((*(conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                if (!((ept_fps) != 0)) {
                    break '__lbl_end;
                } else {
                    if ((ept_fps) > (default_fps)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d EPT fps:%d must be less than default:%d\n\0".as_ptr()) as *const u8), ((b"_get_tearcheck_cfg\0".as_ptr()) as *const u8), (1449 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ept_fps, default_fps) };
                        break '__lbl_end;
                    }
                }
                ept_time_ns = { let mut x___16: i64 = (1000000000 as i64);
let mut n___17: i32 = (1 as i32);
let mut d___18: u32 = ept_fps;
let mut q__19: i64 = { let __a: i64 = x___16; let __b: i64 = ((d___18) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r__20: i64 = { let __a: i64 = x___16; let __b: i64 = ((d___18) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((q__19).wrapping_mul(((n___17) as i64)))).wrapping_add({ let __a: i64 = ((r__20).wrapping_mul(((n___17) as i64))); let __b: i64 = ((d___18) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) };
                ept_extra_time_ns = ((ept_time_ns).wrapping_sub(default_time_ns));
                ept_threshold_lines = (({ let mut x___21: i32 = (1 as i32);
let mut n___22: i64 = ept_extra_time_ns;
let mut d___23: i64 = default_line_time_ns;
let mut q__24: i32 = (({ let __a: i64 = ((x___21) as i64); let __b: i64 = d___23; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r__25: i32 = (({ let __a: i64 = ((x___21) as i64); let __b: i64 = d___23; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q__24) as i64)).wrapping_mul(n___22))).wrapping_add({ let __a: i64 = ((((r__25) as i64)).wrapping_mul(n___22)); let __b: i64 = d___23; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) }) as u32);
                { let __old = start_pos; let __nv = __old.wrapping_add(ept_threshold_lines); start_pos = __nv; __nv };
            }
        } // label: end
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d qsync mode:%u min_fps:%u ts:%llu jitter_ns:%llu/%llu jitter:%u/%u\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), qsync_mode, qsync_min_fps, qsync_time_ns, qsync_l_bound_ns, qsync_u_bound_ns, (*(info)).jitter_numer, (*(info)).jitter_denom);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d default fps:%u ts:%llu yres:%u line_time:%llu extra_time:%llu\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), default_fps, default_time_ns, yres, default_line_time_ns, extra_time_ns);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d ept_fps:%d ts:%llu ept_extra_time:%llu ept_threshold_lines:%u\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ept_fps, ept_time_ns, ept_extra_time_ns, ept_threshold_lines);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d threshold_lines:%u cfg_height:%u start_pos:%u\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), adjusted_threshold_lines, cfg_height, start_pos);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_get_tearcheck_cfg\0".as_ptr()) as *const u8), (1474 as i32), ((-1i128) as i32), qsync_mode, qsync_min_fps, default_fps, (*(info)).jitter_numer, (*(info)).jitter_denom, yres, extra_time_ns, default_line_time_ns, adjusted_threshold_lines, start_pos, cfg_height, ept_fps, (3235823343 as u32));
    } // label: exit
    (*(t_lines)) = adjusted_threshold_lines;
    (*(c_height)) = cfg_height;
    (*(s_pos)) = start_pos;
    return;
}

// source line 1484
unsafe extern "C" fn sde_encoder_phys_cmd_tearcheck_config(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut tc_cfg: sde_hw_tear_check = { let mut __init: sde_hw_tear_check = core::mem::zeroed();
__init.vsync_count = (0 as u32);
__init };
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut tc_enable: bool = ((1 as i32)) != 0;
    let mut vsync_hz: u32 = 0 as u32;
    let mut threshold: u32 = 0 as u32;
    let mut cfg_height: u32 = 0 as u32;
    let mut start_pos: u32 = 0 as u32;
    let mut qsync_mode: u32 = 0 as u32;
    let mut panel_dead: bool = ((0 as i32)) != 0;
    let mut vrefresh: i32 = 0 as i32;
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null()))))) || ((!(!((*(phys_enc)).hw_intf).is_null()))))) || ((!(!((*(phys_enc)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_tearcheck_config\0".as_ptr()) as *const u8), (1498 as i32)) };
        return;
    }
    mode = (((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode);
    qsync_mode = (if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
    panel_dead = sde_connector_panel_dead((*(phys_enc)).connector);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp %d, intf %d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))));
        } else {
            (0 as i32);
        }
    }
    if (*(phys_enc)).has_intf_te {
        if (((!((((*((*(phys_enc)).hw_intf)).ops).setup_tearcheck).is_some()))) || ((!((((*((*(phys_enc)).hw_intf)).ops).enable_tearcheck).is_some())))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d tearcheck not supported\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            return;
        }
    } else {
        if (((!((((*((*(phys_enc)).hw_pp)).ops).setup_tearcheck).is_some()))) || ((!((((*((*(phys_enc)).hw_pp)).ops).enable_tearcheck).is_some())))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d tearcheck not supported\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            return;
        }
    }
    sde_kms = (*(phys_enc)).sde_kms;
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid device\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_tearcheck_config\0".as_ptr()) as *const u8), (1525 as i32)) };
        return;
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    vrefresh = drm_mode_vrefresh(((mode) as *const drm_display_mode));
    vsync_hz = ((sde_power_clk_get_rate((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((b"vsync_clk\0".as_ptr()) as *mut u8))) as u32);
    if (((((!((vsync_hz) != 0))) || ((!(((*(mode)).vtotal) != 0))))) || ((!((vrefresh) != 0)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d invalid params - vsync_hz %u vtot %u vrefresh %u\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), vsync_hz, (((*(mode)).vtotal) as i32), vrefresh);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    (tc_cfg).vsync_count = { let __a: u32 = vsync_hz; let __b: u32 = (((((((*(mode)).vtotal) as i32)).wrapping_mul(vrefresh))) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (tc_cfg).hw_vsync_mode = (0 as u8);
    _get_tearcheck_cfg(phys_enc, (((&raw mut (threshold))) as *mut u32), (((&raw mut (cfg_height))) as *mut u32), (((&raw mut (start_pos))) as *mut u32));
    (tc_cfg).sync_threshold_start = threshold;
    (tc_cfg).sync_cfg_height = cfg_height;
    (tc_cfg).start_pos = start_pos;
    (tc_cfg).vsync_init_val = (((*(mode)).vdisplay) as u32);
    (tc_cfg).sync_threshold_continue = (((4 as i32)) as u32);
    (tc_cfg).rd_ptr_irq = (((((((*(mode)).vdisplay) as i32)).wrapping_add((1 as i32)))) as u32);
    (tc_cfg).wr_ptr_irq = (((1 as i32)) as u32);
    (tc_cfg).detect_ctrl = (((tc_cfg).vsync_init_val).wrapping_add((((20 as i32)) as u32)));
    (*(cmd_enc)).qsync_threshold_lines = (tc_cfg).sync_threshold_start;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d tc %d intf %d vsync_clk_speed_hz %u vtotal %u vrefresh %u\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), vsync_hz, (((*(mode)).vtotal) as i32), vrefresh);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d tc %d intf %d enable %u start_pos %u rd_ptr_irq %u wr_ptr_irq %u\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), ((tc_enable) as i32), (tc_cfg).start_pos, (tc_cfg).rd_ptr_irq, (tc_cfg).wr_ptr_irq);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d tc %d intf %d hw_vsync_mode %u vsync_count %u vsync_init_val %u\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (((tc_cfg).hw_vsync_mode) as i32), (tc_cfg).vsync_count, (tc_cfg).vsync_init_val);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d tc %d intf %d cfgheight %u thresh_start %u thresh_cont %u\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (tc_cfg).sync_cfg_height, (tc_cfg).sync_threshold_start, (tc_cfg).sync_threshold_continue);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_tearcheck_config\0".as_ptr()) as *const u8), (1590 as i32), ((-1i128) as i32), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), vsync_hz, (((*(mode)).vtotal) as i32), vrefresh, (3235823343 as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_tearcheck_config\0".as_ptr()) as *const u8), (1594 as i32), ((-1i128) as i32), ((tc_enable) as i32), (tc_cfg).start_pos, (tc_cfg).rd_ptr_irq, (tc_cfg).wr_ptr_irq, (((tc_cfg).hw_vsync_mode) as i32), (tc_cfg).vsync_count, (tc_cfg).vsync_init_val, (tc_cfg).sync_cfg_height, (tc_cfg).sync_threshold_start, (tc_cfg).sync_threshold_continue, (3235823343 as u32));
    if (*(phys_enc)).has_intf_te {
        ((((*((*(phys_enc)).hw_intf)).ops).setup_tearcheck).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (tc_cfg))) as *mut sde_hw_tear_check));
        ((((*((*(phys_enc)).hw_intf)).ops).enable_tearcheck).unwrap_unchecked())((*(phys_enc)).hw_intf, tc_enable);
    } else {
        ((((*((*(phys_enc)).hw_pp)).ops).setup_tearcheck).unwrap_unchecked())((*(phys_enc)).hw_pp, (((&raw mut (tc_cfg))) as *mut sde_hw_tear_check));
        ((((*((*(phys_enc)).hw_pp)).ops).enable_tearcheck).unwrap_unchecked())((*(phys_enc)).hw_pp, tc_enable);
    }
    if (((((qsync_mode) != 0) && ((((*(((*(cmd_enc)).base).hw_intf)).ops).enable_te_level_trigger).is_some()))) && ((!(((*(sde_enc)).disp_info).is_te_using_watchdog_timer)))) {
        ((((*(((*(cmd_enc)).base).hw_intf)).ops).enable_te_level_trigger).unwrap_unchecked())(((*(cmd_enc)).base).hw_intf, (((qsync_mode) != 0) && ((!(panel_dead)))));
    }
}

// source line 1613
unsafe extern "C" fn _sde_encoder_phys_cmd_pingpong_config(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null()))))) || ((!(!((*(phys_enc)).hw_pp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), enc %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_pingpong_config\0".as_ptr()) as *const u8), (1620 as i32), (((!(!(phys_enc).is_null()))) as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp %d, enabling mode:\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))));
        } else {
            (0 as i32);
        }
    }
    drm_mode_debug_printmodeline((((((&raw mut (*(phys_enc)).cached_mode)) as *mut drm_display_mode)) as *const drm_display_mode));
    if (!(_sde_encoder_phys_is_ppsplit_slave(phys_enc))) {
        _sde_encoder_phys_cmd_update_intf_cfg(phys_enc);
    }
    sde_encoder_phys_cmd_tearcheck_config(phys_enc);
}

// source line 1633
unsafe extern "C" fn sde_encoder_phys_cmd_enable_helper(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut qsync_mode: u32 = 0 as u32;
    '__lbl_skip_flush: {
        if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null()))))) || ((!(!((*(phys_enc)).hw_pp).is_null()))))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), encoder %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_enable_helper\0".as_ptr()) as *const u8), (1642 as i32), (((!(!(phys_enc).is_null()))) as i32)) };
            return;
        }
        sde_encoder_helper_split_config(phys_enc, (*(phys_enc)).intf_idx);
        _sde_encoder_phys_cmd_pingpong_config(phys_enc);
        hw_intf = (*(phys_enc)).hw_intf;
        if (((*(hw_intf)).ops).enable_compressed_input).is_some() {
            ((((*(hw_intf)).ops).enable_compressed_input).unwrap_unchecked())((*(phys_enc)).hw_intf, (((*(phys_enc)).comp_type) != ((0 as u32))), ((0 as i32)) != 0);
        }
        if (((*(hw_intf)).ops).enable_wide_bus).is_some() {
            ((((*(hw_intf)).ops).enable_wide_bus).unwrap_unchecked())(hw_intf, sde_encoder_is_widebus_enabled((*(phys_enc)).parent));
        }
        sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        if (*(sde_enc)).idle_pc_restore {
            qsync_mode = (if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
            if (((qsync_mode) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw const (*((*((*(phys_enc)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0)))) {
                (*(sde_enc)).restore_te_rd_ptr = ((1 as i32)) != 0;
            }
        }
        if (((((_sde_encoder_phys_is_ppsplit(phys_enc)) as i32)) != 0) && ((!(sde_encoder_phys_cmd_is_master(phys_enc))))) {
            break '__lbl_skip_flush;
        }
        _sde_encoder_phys_cmd_update_flush_mask(phys_enc);
    } // label: skip_flush
    return;
}

// source line 1688
unsafe extern "C" fn sde_encoder_phys_cmd_enable(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid phys encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_enable\0".as_ptr()) as *const u8), (1694 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp %d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))));
        } else {
            (0 as i32);
        }
    }
    if (((*(phys_enc)).enable_state) == ((((4 as i32)) as u32))) {
        if (!((*(phys_enc)).cont_splash_enabled)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]already enabled\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_enable\0".as_ptr()) as *const u8), (1702 as i32)) };
        }
        return;
    }
    sde_encoder_phys_cmd_enable_helper(phys_enc);
    (*(phys_enc)).enable_state = (((4 as i32)) as u32);
}

// source line 1710
unsafe extern "C" fn sde_encoder_phys_cmd_is_autorefresh_enabled(mut phys_enc: *mut sde_encoder_phys) -> bool {
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut cfg: sde_hw_autorefresh = core::mem::zeroed::<sde_hw_autorefresh>();
    let mut ret: i32 = 0 as i32;
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null()))))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        return ((0 as i32)) != 0;
    }
    if (!(sde_encoder_phys_cmd_is_master(phys_enc))) {
        return ((0 as i32)) != 0;
    }
    if (*(phys_enc)).has_intf_te {
        hw_intf = (*(phys_enc)).hw_intf;
        if (!((((*(hw_intf)).ops).get_autorefresh).is_some())) {
            return ((0 as i32)) != 0;
        }
        ret = ((((*(hw_intf)).ops).get_autorefresh).unwrap_unchecked())(hw_intf, (((&raw mut (cfg))) as *mut sde_hw_autorefresh));
    } else {
        hw_pp = (*(phys_enc)).hw_pp;
        if (!((((*(hw_pp)).ops).get_autorefresh).is_some())) {
            return ((0 as i32)) != 0;
        }
        ret = ((((*(hw_pp)).ops).get_autorefresh).unwrap_unchecked())(hw_pp, (((&raw mut (cfg))) as *mut sde_hw_autorefresh));
    }
    return ((if (ret) != 0 { (0 as i32) } else { (((cfg).enable) as i32) })) != 0;
}

// source line 1741
unsafe extern "C" fn sde_encoder_phys_cmd_connect_te(mut phys_enc: *mut sde_encoder_phys, mut enable: bool) {
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null()))))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        return;
    }
    if ((((((*(phys_enc)).has_intf_te) as i32)) != 0) && ((((*((*(phys_enc)).hw_intf)).ops).connect_external_te).is_some())) {
        ((((*((*(phys_enc)).hw_intf)).ops).connect_external_te).unwrap_unchecked())((*(phys_enc)).hw_intf, enable);
    } else {
        if (((*((*(phys_enc)).hw_pp)).ops).connect_external_te).is_some() {
            ((((*((*(phys_enc)).hw_pp)).ops).connect_external_te).unwrap_unchecked())((*(phys_enc)).hw_pp, enable);
        } else {
            return;
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_connect_te\0".as_ptr()) as *const u8), (1757 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), (3235823343 as u32));
}

// source line 1760
unsafe extern "C" fn sde_encoder_phys_cmd_te_get_line_count(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut line_count: u32 = 0 as u32;
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null()))))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(sde_encoder_phys_cmd_is_master(phys_enc))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (*(phys_enc)).has_intf_te {
        hw_intf = (*(phys_enc)).hw_intf;
        if (!((((*(hw_intf)).ops).get_line_count).is_some())) {
            return ((22 as i32)).wrapping_neg();
        }
        line_count = ((((*(hw_intf)).ops).get_line_count).unwrap_unchecked())(hw_intf);
    } else {
        hw_pp = (*(phys_enc)).hw_pp;
        if (!((((*(hw_pp)).ops).get_line_count).is_some())) {
            return ((22 as i32)).wrapping_neg();
        }
        line_count = ((((*(hw_pp)).ops).get_line_count).unwrap_unchecked())(hw_pp);
    }
    return ((line_count) as i32);
}

// source line 1790
unsafe extern "C" fn sde_encoder_phys_cmd_disable(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null()))))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_disable\0".as_ptr()) as *const u8), (1796 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp %d intf %d state %d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (*(phys_enc)).enable_state);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_disable\0".as_ptr()) as *const u8), (1805 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32))), (*(phys_enc)).enable_state, (3235823343 as u32));
    if (((*(phys_enc)).enable_state) == ((((1 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d already disabled\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_disable\0".as_ptr()) as *const u8), (1808 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    if (!(sde_in_trusted_vm((((*(phys_enc)).sde_kms) as *const sde_kms)))) {
        if ((((((*(phys_enc)).has_intf_te) as i32)) != 0) && ((((*((*(phys_enc)).hw_intf)).ops).enable_tearcheck).is_some())) {
            ((((*((*(phys_enc)).hw_intf)).ops).enable_tearcheck).unwrap_unchecked())((*(phys_enc)).hw_intf, ((0 as i32)) != 0);
        } else {
            if (((*((*(phys_enc)).hw_pp)).ops).enable_tearcheck).is_some() {
                ((((*((*(phys_enc)).hw_pp)).ops).enable_tearcheck).unwrap_unchecked())((*(phys_enc)).hw_pp, ((0 as i32)) != 0);
            }
        }
        if sde_encoder_phys_cmd_is_master(phys_enc) {
            sde_encoder_helper_phys_disable(phys_enc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_wb));
        }
        if (((*((*(phys_enc)).hw_intf)).ops).reset_counter).is_some() {
            ((((*((*(phys_enc)).hw_intf)).ops).reset_counter).unwrap_unchecked())((*(phys_enc)).hw_intf);
        }
    }
    memset((((((&raw mut ((*(cmd_enc)).autorefresh).cfg)) as *mut sde_hw_autorefresh)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    (*(phys_enc)).enable_state = (((1 as i32)) as u32);
}

// source line 1831
unsafe extern "C" fn sde_encoder_phys_cmd_destroy(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_destroy\0".as_ptr()) as *const u8), (1837 as i32)) };
        return;
    }
    kfree(((cmd_enc) as *const core::ffi::c_void));
}

// source line 1843
unsafe extern "C" fn sde_encoder_phys_cmd_get_hw_resources(mut phys_enc: *mut sde_encoder_phys, mut hw_res: *mut sde_encoder_hw_resources, mut conn_state: *mut drm_connector_state) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_get_hw_resources\0".as_ptr()) as *const u8), (1852 as i32)) };
        return;
    }
    if (((((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32)))) >= ((((13 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid intf idx:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_get_hw_resources\0".as_ptr()) as *const u8), (1857 as i32), (*(phys_enc)).intf_idx) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d \n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    (*((((&raw mut (*(hw_res)).intfs)) as *mut u32)).wrapping_offset(((((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (((1 as i32)) as u32);
}

// source line 1865
unsafe extern "C" fn _sde_encoder_phys_wait_for_vsync_on_autorefresh_busy(mut phys_enc: *mut sde_encoder_phys) {
    let mut autorefresh_status: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_intf).is_null()))))) || ((!((((*((*(phys_enc)).hw_intf)).ops).get_autorefresh_status).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wait_for_vsync_on_autorefresh_busy\0".as_ptr()) as *const u8), (1871 as i32)) };
        return;
    }
    autorefresh_status = ((((*((*(phys_enc)).hw_intf)).ops).get_autorefresh_status).unwrap_unchecked())((*(phys_enc)).hw_intf);
    if (autorefresh_status) != 0 {
        ret = sde_encoder_wait_for_event((*(phys_enc)).parent, (((2 as i32)) as u32));
        if (ret) != 0 {
            autorefresh_status = ((((*((*(phys_enc)).hw_intf)).ops).get_autorefresh_status).unwrap_unchecked())((*(phys_enc)).hw_intf);
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wait for vblank timed out, autorefresh_status:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_wait_for_vsync_on_autorefresh_busy\0".as_ptr()) as *const u8), (1882 as i32), autorefresh_status) };
        }
    }
}

// source line 1887
unsafe extern "C" fn sde_encoder_phys_cmd_prepare_for_kickoff(mut phys_enc: *mut sde_encoder_phys, mut params: *mut sde_encoder_kickoff_params) -> i32 {
    let mut tc_cfg: sde_hw_tear_check = { let mut __init: sde_hw_tear_check = core::mem::zeroed();
__init.vsync_count = (0 as u32);
__init };
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut ret: i32 = (0 as i32);
    let mut recovery_events: bool = false;
    let mut qsync_mode: u32 = (0 as u32);
    let mut panel_dead: bool = ((0 as i32)) != 0;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_prepare_for_kickoff\0".as_ptr()) as *const u8), (1901 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp %d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))));
        } else {
            (0 as i32);
        }
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    (*(phys_enc)).frame_trigger_mode = (*(params)).frame_trigger_mode;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_prepare_for_kickoff\0".as_ptr()) as *const u8), (1912 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(cmd_enc)).autorefresh).kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), (*(phys_enc)).frame_trigger_mode, (((*(phys_enc)).cont_splash_enabled) as i32), (13107 as i32), (3235823343 as u32));
    if (((*(phys_enc)).frame_trigger_mode) == ((0 as u32))) {
        ret = _sde_encoder_phys_cmd_wait_for_idle(phys_enc);
        if (ret) != 0 {
            atomic_set((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), (0 as i32));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_prepare_for_kickoff\0".as_ptr()) as *const u8), (1924 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (17476 as i32), (3235823343 as u32));
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed wait_for_idle: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_prepare_for_kickoff\0".as_ptr()) as *const u8), (1925 as i32), ret) };
        }
    }
    if (*(phys_enc)).cont_splash_enabled {
        _sde_encoder_phys_wait_for_vsync_on_autorefresh_busy(phys_enc);
    }
    if (*(phys_enc)).recovered {
        recovery_events = sde_encoder_recovery_events_enabled((*(phys_enc)).parent);
        if ((((*(cmd_enc)).frame_tx_timeout_report_cnt) != 0) && ((((recovery_events) as i32)) != 0)) {
            sde_connector_event_notify((*(phys_enc)).connector, (2147483655 as u32), (((1u64)) as u32), (0 as u32));
        }
        (*(cmd_enc)).frame_tx_timeout_report_cnt = (0 as i32);
        (*(phys_enc)).recovered = ((0 as i32)) != 0;
    }
    if ((if !((*(phys_enc)).connector).is_null() { (((*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_updated) as i32) } else { (0 as i32) })) != 0 {
        let mut threshold: u32 = 0 as u32;
        let mut cfg_height: u32 = 0 as u32;
        let mut start_pos: u32 = 0 as u32;
        _get_tearcheck_cfg(phys_enc, (((&raw mut (threshold))) as *mut u32), (((&raw mut (cfg_height))) as *mut u32), (((&raw mut (start_pos))) as *mut u32));
        (tc_cfg).sync_threshold_start = threshold;
        (tc_cfg).start_pos = start_pos;
        (*(cmd_enc)).qsync_threshold_lines = (tc_cfg).sync_threshold_start;
        if ((((((*(phys_enc)).has_intf_te) as i32)) != 0) && ((((*((*(phys_enc)).hw_intf)).ops).update_tearcheck).is_some())) {
            ((((*((*(phys_enc)).hw_intf)).ops).update_tearcheck).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (tc_cfg))) as *mut sde_hw_tear_check));
        } else {
            if (((*((*(phys_enc)).hw_pp)).ops).update_tearcheck).is_some() {
                ((((*((*(phys_enc)).hw_pp)).ops).update_tearcheck).unwrap_unchecked())((*(phys_enc)).hw_pp, (((&raw mut (tc_cfg))) as *mut sde_hw_tear_check));
            }
        }
        qsync_mode = (if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
        panel_dead = sde_connector_panel_dead((*(phys_enc)).connector);
        if (((((*(((*(cmd_enc)).base).hw_intf)).ops).enable_te_level_trigger).is_some()) && ((!(((*(sde_enc)).disp_info).is_te_using_watchdog_timer)))) {
            ((((*(((*(cmd_enc)).base).hw_intf)).ops).enable_te_level_trigger).unwrap_unchecked())(((*(cmd_enc)).base).hw_intf, (((qsync_mode) != 0) && ((!(panel_dead)))));
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_prepare_for_kickoff\0".as_ptr()) as *const u8), (1970 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (tc_cfg).sync_threshold_start, (tc_cfg).start_pos, qsync_mode, ((((*(sde_enc)).disp_info).is_te_using_watchdog_timer) as i32), ((panel_dead) as i32), (21845 as i32), (3235823343 as u32));
    }
    if (*(sde_enc)).restore_te_rd_ptr {
        sde_encoder_restore_tearcheck_rd_ptr(phys_enc);
        (*(sde_enc)).restore_te_rd_ptr = ((0 as i32)) != 0;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp:%d pending_cnt %d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)));
        } else {
            (0 as i32);
        }
    }
    return ret;
}

// source line 1984
unsafe extern "C" fn _sde_encoder_phys_cmd_needs_vsync_change(mut phys_enc: *mut sde_encoder_phys, mut profile_timestamp: i64) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut cur: *mut sde_encoder_phys_cmd_te_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd_te_timestamp);
    let mut prev: *mut sde_encoder_phys_cmd_te_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd_te_timestamp);
    let mut time_diff: i64 = 0 as i64;
    let mut info: *mut msm_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mode_info);
    let mut l_bound: i64 = (0 as i64);
    let mut u_bound: i64 = (0 as i64);
    let mut ret: bool = ((0 as i32)) != 0;
    let mut lock_flags: u64 = 0 as u64;
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    sde_encoder_helper_get_jitter_bounds_ns((*(info)).frame_rate, (*(info)).jitter_numer, (*(info)).jitter_denom, (((&raw mut (l_bound))) as *mut i64), (((&raw mut (u_bound))) as *mut i64));
    if (((!((l_bound) != 0))) || ((!((u_bound) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d invalid vsync jitter bounds\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_needs_vsync_change\0".as_ptr()) as *const u8), (2004 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((0 as i32)) != 0;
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
    {
        cur = { {
}
((((((((*((((&raw mut (*(cmd_enc)).te_timestamp_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd_te_timestamp) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_encoder_phys_cmd_te_timestamp = { {
}
(((((((((*(cur)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd_te_timestamp) }; cur = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cur)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cmd_enc)).te_timestamp_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((!(prev).is_null()) && ((((ktime_after((*(cur)).timestamp, profile_timestamp)) as i32)) != 0)) {
                time_diff = (((*(prev)).timestamp).wrapping_sub((*(cur)).timestamp));
                if ((((time_diff) < (l_bound))) || (((time_diff) > (u_bound)))) {
                    ret = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
            prev = cur;
        }
    }
    spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
    if ret {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d time_diff:%llu, prev:%llu, cur:%llu, jitter:%llu/%llu\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), time_diff, (*(prev)).timestamp, (*(cur)).timestamp, l_bound, u_bound);
            } else {
                (0 as i32);
            }
        }
        time_diff = div_s64(time_diff, (1000 as i32));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_needs_vsync_change\0".as_ptr()) as *const u8), (2031 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), { let mut __base: u32 = (((1000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((l_bound) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
l_bound = (({ let __a: u64 = ((l_bound) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i64);
__rem }, { let mut __base: u32 = (((1000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((u_bound) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
u_bound = (({ let __a: u64 = ((u_bound) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i64);
__rem }, ((time_diff) as u32), (60333 as i32), (3235823343 as u32));
    }
    return ret;
}

// source line 2037
unsafe extern "C" fn _sde_encoder_phys_cmd_wait_for_wr_ptr(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut wait_info: sde_encoder_wait_info = { let mut __init: sde_encoder_wait_info = core::mem::zeroed();
__init.wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
__init };
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut frame_pending: bool = ((1 as i32)) != 0;
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut lock_flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut timeout_ms: i32 = 0 as i32;
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_ctl).is_null()))))) || ((!(!((*(phys_enc)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_wait_for_wr_ptr\0".as_ptr()) as *const u8), (2050 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ctl = (*(phys_enc)).hw_ctl;
    c_conn = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    timeout_ms = (((*(phys_enc)).kickoff_timeout_ms) as i32);
    if (((((*(c_conn)).lp_mode) == ((1 as i32)))) || ((((*(c_conn)).lp_mode) == ((2 as i32))))) {
        timeout_ms = ((timeout_ms).wrapping_mul((2 as i32)));
    }
    (wait_info).wq = (((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head);
    (wait_info).atomic_cnt = (((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t);
    (wait_info).timeout_ms = ((timeout_ms) as i64);
    if _sde_encoder_phys_is_ppsplit_slave(phys_enc) {
        return (0 as i32);
    }
    ret = sde_encoder_helper_wait_for_irq(phys_enc, (((18 as i32)) as u32), (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
    if ((((ret) == (((110 as i32)).wrapping_neg()))) && (((((*((*((*(phys_enc)).sde_kms)).catalog)).hw_fence_rev) != 0) || (((((*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable) as i32)) != 0)))) {
        ret = sde_encoder_helper_hw_fence_extended_wait(phys_enc, ctl, (((&raw mut (wait_info))) as *mut sde_encoder_wait_info), (18 as i32));
    }
    if ((ret) == (((110 as i32)).wrapping_neg())) {
        let mut ctl: *mut sde_hw_ctl = (*(phys_enc)).hw_ctl;
        if ((!(ctl).is_null()) && ((((*(ctl)).ops).get_start_state).is_some())) {
            frame_pending = (((((*(ctl)).ops).get_start_state).unwrap_unchecked())(ctl)) != 0;
        }
        ret = (if (((((frame_pending) as i32)) != 0) || ((sde_connector_esd_status((*(phys_enc)).connector)) != 0)) { ret } else { (0 as i32) });
        if (!((ret) != 0)) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_wait_for_wr_ptr\0".as_ptr()) as *const u8), (2096 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (13107 as i32), (3235823343 as u32));
            if (((((sde_encoder_phys_cmd_is_master(phys_enc)) as i32)) != 0) && ((((atomic_add_unless((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32)) != 0)) {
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
                ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, (((16 as u64)) as u32));
                spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
            }
        }
        if (((ret) != 0) && (((((*((*((*(phys_enc)).sde_kms)).catalog)).hw_fence_rev) != 0) || (((((*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable) as i32)) != 0)))) {
            sde_encoder_helper_hw_fence_sw_override(phys_enc, ctl);
        }
    }
    (*(cmd_enc)).wr_ptr_wait_success = ((if ((ret) == ((0 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
    return ret;
}

// source line 2121
unsafe extern "C" fn sde_encoder_phys_cmd_wait_for_tx_complete(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    if (!(!(phys_enc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (((((sde_encoder_check_ctl_done_support((*(phys_enc)).parent)) as i32)) != 0) && ((!(sde_encoder_phys_cmd_is_master(phys_enc))))) {
        return (0 as i32);
    }
    if (!((atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_wait_for_tx_complete\0".as_ptr()) as *const u8), (2139 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))), (*(phys_enc)).enable_state, (3235823343 as u32));
        return (0 as i32);
    }
    rc = _sde_encoder_phys_cmd_wait_for_idle(phys_enc);
    if (rc) != 0 {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_wait_for_tx_complete\0".as_ptr()) as *const u8), (2146 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))), (3235823343 as u32));
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed wait_for_idle: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_wait_for_tx_complete\0".as_ptr()) as *const u8), (2147 as i32), rc) };
    }
    return rc;
}

// source line 2153
unsafe extern "C" fn _sde_encoder_phys_cmd_handle_wr_ptr_timeout(mut phys_enc: *mut sde_encoder_phys, mut profile_timestamp: i64) -> i32 {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut switch_te: bool = false;
    let mut ret: i32 = ((110 as i32)).wrapping_neg();
    let mut lock_flags: u64 = 0 as u64;
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    switch_te = _sde_encoder_phys_cmd_needs_vsync_change(phys_enc, profile_timestamp);
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_handle_wr_ptr_timeout\0".as_ptr()) as *const u8), (2168 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((switch_te) as i32), (4369 as i32), (3235823343 as u32));
    if sde_connector_panel_dead((*(phys_enc)).connector) {
        if (((((*(((*(cmd_enc)).base).hw_intf)).ops).enable_te_level_trigger).is_some()) && ((!(((*(sde_enc)).disp_info).is_te_using_watchdog_timer)))) {
            ((((*(((*(cmd_enc)).base).hw_intf)).ops).enable_te_level_trigger).unwrap_unchecked())(((*(cmd_enc)).base).hw_intf, ((0 as i32)) != 0);
        }
        ret = _sde_encoder_phys_cmd_wait_for_wr_ptr(phys_enc);
    } else {
        if switch_te {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d wr_ptr_irq wait failed, retry with WD TE\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            sde_encoder_helper_switch_vsync((*(phys_enc)).parent, ((1 as i32)) != 0);
            ret = _sde_encoder_phys_cmd_wait_for_wr_ptr(phys_enc);
            sde_encoder_helper_switch_vsync((*(phys_enc)).parent, ((0 as i32)) != 0);
        }
    }
    if ((ret) == (((110 as i32)).wrapping_neg())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d wr_ptr_irq wait failed, switch_te:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_phys_cmd_handle_wr_ptr_timeout\0".as_ptr()) as *const u8), (2196 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((switch_te) as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_cmd_handle_wr_ptr_timeout\0".as_ptr()) as *const u8), (2197 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((switch_te) as i32), (60333 as i32), (3235823343 as u32));
        if (((((sde_encoder_phys_cmd_is_master(phys_enc)) as i32)) != 0) && ((((atomic_add_unless((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32))) as i32)) != 0)) {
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
            ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, (((16 as u64)) as u32));
            spin_unlock_irqrestore((*(phys_enc)).enc_spinlock, lock_flags);
        }
        (*(phys_enc)).enable_state = (((5 as i32)) as u32);
    }
    (*(cmd_enc)).wr_ptr_wait_success = ((if ((ret) == ((0 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
    return ret;
}

// source line 2218
unsafe extern "C" fn sde_encoder_phys_cmd_wait_for_commit_done(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut pending_cnt: i32 = 0 as i32;
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut profile_timestamp: i64 = 0 as i64;
    let mut scheduler_status: u32 = 0 as u32;
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    '__lbl_wait_for_idle: {
        rc = (0 as i32);
        profile_timestamp = ktime_get();
        scheduler_status = (4294965390 as u32);
        if (!(!(phys_enc).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
        if (((((sde_encoder_check_ctl_done_support((*(phys_enc)).parent)) as i32)) != 0) && ((!(sde_encoder_phys_cmd_is_master(phys_enc))))) {
            return (0 as i32);
        }
        if sde_encoder_phys_cmd_is_master(phys_enc) {
            rc = _sde_encoder_phys_cmd_wait_for_wr_ptr(phys_enc);
            if ((rc) == (((110 as i32)).wrapping_neg())) {
                rc = _sde_encoder_phys_cmd_handle_wr_ptr_timeout(phys_enc, profile_timestamp);
                if ((rc) == (((110 as i32)).wrapping_neg())) {
                    break '__lbl_wait_for_idle;
                }
            }
            if (((*(cmd_enc)).autorefresh).cfg).enable {
                rc = _sde_encoder_phys_cmd_wait_for_autorefresh_done(phys_enc);
            }
            ctl = (*(phys_enc)).hw_ctl;
            if ((!(ctl).is_null()) && ((((*(ctl)).ops).get_scheduler_status).is_some())) {
                scheduler_status = ((((*(ctl)).ops).get_scheduler_status).unwrap_unchecked())(ctl);
            }
        }
        pending_cnt = atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t));
        if ((((((pending_cnt) > ((1 as i32)))) || ((((pending_cnt) != 0) && ((((((scheduler_status) as u64)) & ((1 as u64)))) != 0))))) || ((((!((rc) != 0))) && ((((*(phys_enc)).frame_trigger_mode) == ((((1 as i32)) as u32))))))) {
            break '__lbl_wait_for_idle;
        }
        return rc;
    } // label: wait_for_idle
    pending_cnt = atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pending_cnt))) { break '__kf_loop_1; }
            { let __old = rc; let __nv = (__old | (sde_encoder_wait_for_event((*(phys_enc)).parent, (((1 as i32)) as u32)))); rc = __nv; __nv };
        }
    }
    if (rc) != 0 {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_wait_for_commit_done\0".as_ptr()) as *const u8), (2281 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (*(phys_enc)).frame_trigger_mode, atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), (*(phys_enc)).enable_state, (((*(cmd_enc)).wr_ptr_wait_success) as i32), scheduler_status, rc, (3235823343 as u32));
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]pp:%d failed wait_for_idle: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_wait_for_commit_done\0".as_ptr()) as *const u8), (2283 as i32), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), rc) };
    }
    return rc;
    0 as i32
}

// source line 2289
unsafe extern "C" fn sde_encoder_phys_cmd_wait_for_vblank(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut wait_info: sde_encoder_wait_info = { let mut __init: sde_encoder_wait_info = core::mem::zeroed();
__init.wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
__init };
    if (!(!(phys_enc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    if (!(sde_encoder_phys_cmd_is_master(phys_enc))) {
        return rc;
    }
    (wait_info).wq = (((&raw mut (*(cmd_enc)).pending_vblank_wq)) as *mut wait_queue_head);
    (wait_info).atomic_cnt = (((&raw mut (*(cmd_enc)).pending_vblank_cnt)) as *mut atomic_t);
    (wait_info).timeout_ms = ((_sde_encoder_phys_cmd_get_idle_timeout(phys_enc)) as i64);
    atomic_inc((((&raw mut (*(cmd_enc)).pending_vblank_cnt)) as *mut atomic_t));
    rc = sde_encoder_helper_wait_for_irq(phys_enc, (((8 as i32)) as u32), (((&raw mut (wait_info))) as *mut sde_encoder_wait_info));
    return rc;
}

// source line 2317
unsafe extern "C" fn sde_encoder_phys_cmd_update_split_role(mut phys_enc: *mut sde_encoder_phys, mut role: u32) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut old_role: u32 = 0 as u32;
    let mut is_ppsplit: bool = false;
    if (!(!(phys_enc).is_null())) {
        return;
    }
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    old_role = (*(phys_enc)).split_role;
    is_ppsplit = _sde_encoder_phys_is_ppsplit(phys_enc);
    (*(phys_enc)).split_role = role;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d old role %d new role %d\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), old_role, role);
        } else {
            (0 as i32);
        }
    }
    if (((!((((((is_ppsplit) as i32)) != 0) && (((role) == ((0 as u32)))))))) && (((((role) == (old_role))) || (((role) == ((((4 as i32)) as u32))))))) {
        return;
    }
    sde_encoder_helper_split_config(phys_enc, (*(phys_enc)).intf_idx);
    _sde_encoder_phys_cmd_pingpong_config(phys_enc);
    _sde_encoder_phys_cmd_update_flush_mask(phys_enc);
}

// source line 2350
unsafe extern "C" fn _sde_encoder_autorefresh_disable_seq1(mut phys_enc: *mut sde_encoder_phys) {
    let mut trial: i32 = (0 as i32);
    let mut timeout_ms: u32 = (*(phys_enc)).kickoff_timeout_ms;
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            udelay((((2000 as i32)) as u64));
            if ((((((trial).wrapping_mul((2000 as i32)))) as i64)) > (((((timeout_ms) as i64)).wrapping_mul((1000 as i64))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d disable autorefresh failed\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_autorefresh_disable_seq1\0".as_ptr()) as *const u8), (2370 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                (*(phys_enc)).enable_state = (((5 as i32)) as u32);
                break '__kf_loop_1;
            }
            { let __old = trial; let __nv = (__old).wrapping_add(1); trial = __nv; __old };
        }
        if !(_sde_encoder_phys_cmd_is_ongoing_pptx(phys_enc)) { break '__kf_loop_1; }
    }
}

// source line 2380
unsafe extern "C" fn _sde_encoder_autorefresh_disable_seq2(mut phys_enc: *mut sde_encoder_phys) {
    let mut trial: i32 = (0 as i32);
    let mut hw_mdp: *mut sde_hw_mdp = (*(phys_enc)).hw_mdptop;
    let mut autorefresh_status: u32 = (0 as u32);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut tear_status: intf_tear_status = core::mem::zeroed::<intf_tear_status>();
    let mut hw_intf: *mut sde_hw_intf = (*(phys_enc)).hw_intf;
    if (((!((((*(hw_mdp)).ops).get_autorefresh_status).is_some()))) || ((!((((*(hw_intf)).ops).check_and_reset_tearcheck).is_some())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d autofresh disable seq2 not supported\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    autorefresh_status = ((((*(hw_mdp)).ops).get_autorefresh_status).unwrap_unchecked())(hw_mdp, (*(phys_enc)).intf_idx);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_autorefresh_disable_seq2\0".as_ptr()) as *const u8), (2410 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))), autorefresh_status, (13107 as i32), (3235823343 as u32));
    if (!((((((autorefresh_status) as u64)) & ((128 as u64)))) != 0)) {
        usleep_range((((25000 as i32)) as u64), (((25001 as i32)) as u64));
        autorefresh_status = ((((*(hw_mdp)).ops).get_autorefresh_status).unwrap_unchecked())(hw_mdp, (*(phys_enc)).intf_idx);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_autorefresh_disable_seq2\0".as_ptr()) as *const u8), (2419 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))), autorefresh_status, (17476 as i32), (3235823343 as u32));
    }
    '__kf_loop_1: while (((((autorefresh_status) as u64)) & ((128 as u64)))) != 0 {
        if (!((trial) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] enc:%d autofresh status:0x%x intf:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_autorefresh_disable_seq2\0".as_ptr()) as *const u8), (2425 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), autorefresh_status, (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32)))) };
            _sde_encoder_phys_cmd_config_autorefresh(phys_enc, (0 as u32));
        }
        usleep_range((((25000 as i32)) as u64), (((25001 as i32)) as u64));
        if ((((trial).wrapping_mul((25000 as i32)))) > ((1000000 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d disable autorefresh failed\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_autorefresh_disable_seq2\0".as_ptr()) as *const u8), (2435 as i32), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            sde_dbg_dump((0 as u32), ((b"_sde_encoder_autorefresh_disable_seq2\0".as_ptr()) as *const u8), (((16777215 as i32)) as u64), ((b"panic\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            break '__kf_loop_1;
        }
        { let __old = trial; let __nv = (__old).wrapping_add(1); trial = __nv; __old };
        autorefresh_status = ((((*(hw_mdp)).ops).get_autorefresh_status).unwrap_unchecked())(hw_mdp, (*(phys_enc)).intf_idx);
        ((((*(hw_intf)).ops).check_and_reset_tearcheck).unwrap_unchecked())(hw_intf, (((&raw mut (tear_status))) as *mut intf_tear_status));
        { {
}
_printk(((b"\x013[drm:%s:%d] enc:%d autofresh status:0x%x intf:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_autorefresh_disable_seq2\0".as_ptr()) as *const u8), (2446 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), autorefresh_status, (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32)))) };
        { {
}
_printk(((b"\x013[drm:%s:%d] tear_read_frame_count:%d tear_read_line_count:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_autorefresh_disable_seq2\0".as_ptr()) as *const u8), (2448 as i32), (tear_status).read_frame_count, (tear_status).read_line_count) };
        { {
}
_printk(((b"\x013[drm:%s:%d] tear_write_frame_count:%d tear_write_line_count:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_autorefresh_disable_seq2\0".as_ptr()) as *const u8), (2450 as i32), (tear_status).write_frame_count, (tear_status).write_line_count) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_autorefresh_disable_seq2\0".as_ptr()) as *const u8), (2453 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))), autorefresh_status, (tear_status).read_frame_count, (tear_status).read_line_count, (tear_status).write_frame_count, (tear_status).write_line_count, (3235823343 as u32));
    }
}

// source line 2457
unsafe extern "C" fn _sde_encoder_phys_disable_autorefresh(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(phys_enc).is_null()))) || ((!(sde_encoder_phys_cmd_is_master(phys_enc))))) {
        return;
    }
    if (!(sde_encoder_phys_cmd_is_autorefresh_enabled(phys_enc))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_phys_disable_autorefresh\0".as_ptr()) as *const u8), (2469 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))), (((((*(cmd_enc)).autorefresh).cfg).enable) as i32), (3235823343 as u32));
    sde_kms = (*(phys_enc)).sde_kms;
    sde_encoder_phys_cmd_connect_te(phys_enc, ((0 as i32)) != 0);
    _sde_encoder_phys_cmd_config_autorefresh(phys_enc, (0 as u32));
    (*(phys_enc)).autorefresh_disable_trans = ((1 as i32)) != 0;
    if ((((!(sde_kms).is_null()) && (!((*(sde_kms)).catalog).is_null()))) && ((((*((*(sde_kms)).catalog)).autorefresh_disable_seq) == ((0 as u32))))) {
        _sde_encoder_autorefresh_disable_seq1(phys_enc);
        _sde_encoder_autorefresh_disable_seq2(phys_enc);
    }
    sde_encoder_phys_cmd_connect_te(phys_enc, ((1 as i32)) != 0);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d autorefresh disabled successfully\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
}

// source line 2487
unsafe extern "C" fn sde_encoder_phys_cmd_prepare_commit(mut phys_enc: *mut sde_encoder_phys) {
    _sde_encoder_phys_disable_autorefresh(phys_enc);
    return;
}

// source line 2492
unsafe extern "C" fn sde_encoder_phys_cmd_trigger_start(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    let mut frame_cnt: u32 = 0 as u32;
    let mut info: [sde_hw_pp_vsync_info; 4] = { let mut __init: [sde_hw_pp_vsync_info; 4] = core::mem::zeroed();
__init[0].pp_idx = (0 as u32);
__init };
    if (!(!(phys_enc).is_null())) {
        return;
    }
    frame_cnt = ((_sde_encoder_phys_cmd_get_autorefresh_property(phys_enc)) as u32);
    if (frame_cnt) != 0 {
        _sde_encoder_phys_cmd_config_autorefresh(phys_enc, frame_cnt);
        atomic_inc((((&raw mut ((*(cmd_enc)).autorefresh).kickoff_cnt)) as *mut atomic_t));
    } else {
        sde_encoder_helper_trigger_start(phys_enc);
    }
    sde_encoder_helper_get_pp_line_count((*(phys_enc)).parent, (((&raw mut (info))) as *mut sde_hw_pp_vsync_info));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_cmd_trigger_start\0".as_ptr()) as *const u8), (2516 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), frame_cnt, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).pp_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).intf_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).intf_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).wr_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((0 as i32)) as isize))).rd_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).pp_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).intf_idx, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).intf_frame_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).wr_ptr_line_count, ((*((((&raw mut (info))) as *mut sde_hw_pp_vsync_info)).wrapping_offset(((1 as i32)) as isize))).rd_ptr_line_count, (3235823343 as u32));
    (*(cmd_enc)).wr_ptr_wait_success = ((0 as i32)) != 0;
}

// source line 2522
unsafe extern "C" fn sde_encoder_phys_cmd_handle_post_kickoff(mut phys_enc: *mut sde_encoder_phys) {
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_handle_post_kickoff\0".as_ptr()) as *const u8), (2525 as i32)) };
        return;
    }
    if sde_encoder_phys_cmd_is_master(phys_enc) {
        _sde_encoder_phys_cmd_process_sim_qsync_event(phys_enc, (0 as u32));
    }
}

// source line 2535
unsafe extern "C" fn _sde_encoder_phys_cmd_calculate_wd_params(mut phys_enc: *mut sde_encoder_phys) {
    let mut nominal_te_value: u32 = 0 as u32;
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut mode_info: *mut msm_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mode_info);
    let mut multiplier: u32 = (((1024 as i32)) as u32);
    let mut wd_jtr: intf_wd_jitter_params = core::mem::zeroed::<intf_wd_jitter_params>();
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    mode_info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    if (((((*(mode_info)).wd_jitter).jitter_type) & ((((2 as i32)) as u32)))) != 0 {
        (wd_jtr).jitter = { let mut x_: u32 = multiplier;
let mut n_: u32 = ((*(mode_info)).wd_jitter).inst_jitter_numer;
let mut d_: u32 = ((((*(mode_info)).wd_jitter).inst_jitter_denom).wrapping_mul((((100 as i32)) as u32)));
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        ((*(phys_enc)).wd_jitter).jitter = (wd_jtr).jitter;
    }
    if (((((*(mode_info)).wd_jitter).jitter_type) & ((((4 as i32)) as u32)))) != 0 {
        nominal_te_value = (({ let __a: u32 = (((19200000 as i32)) as u32); let __b: u32 = (((((16 as i32)) as u32)).wrapping_mul((*(mode_info)).frame_rate)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)));
        (wd_jtr).ltj_max = { let mut x_: u32 = nominal_te_value;
let mut n_: u32 = ((*(mode_info)).wd_jitter).ltj_max_numer;
let mut d_: u32 = ((((*(mode_info)).wd_jitter).ltj_max_denom).wrapping_mul((((100 as i32)) as u32)));
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        (wd_jtr).ltj_slope = { let mut x_: i32 = (65536 as i32);
let mut n_: u32 = (wd_jtr).ltj_max;
let mut d_: u32 = ((((*(mode_info)).wd_jitter).ltj_time_sec).wrapping_mul((*(mode_info)).frame_rate));
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        ((*(phys_enc)).wd_jitter).ltj_max = (wd_jtr).ltj_max;
        ((*(phys_enc)).wd_jitter).ltj_slope = (wd_jtr).ltj_slope;
    }
    ((((*((*(phys_enc)).hw_intf)).ops).configure_wd_jitter).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (*(phys_enc)).wd_jitter)) as *mut intf_wd_jitter_params));
}

// source line 2567
unsafe extern "C" fn sde_encoder_phys_cmd_store_ltj_values(mut phys_enc: *mut sde_encoder_phys) {
    if ((!(phys_enc).is_null()) && ((((*((*(phys_enc)).hw_intf)).ops).get_wd_ltj_status).is_some())) {
        ((((*((*(phys_enc)).hw_intf)).ops).get_wd_ltj_status).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (*(phys_enc)).wd_jitter)) as *mut intf_wd_jitter_params));
    }
}

// source line 2573
unsafe extern "C" fn sde_encoder_phys_cmd_setup_vsync_source(mut phys_enc: *mut sde_encoder_phys, mut vsync_source: u32, mut disp_info: *mut msm_display_info) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_intf).is_null())))) {
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!(sde_enc).is_null())) {
        return;
    }
    sde_conn = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if ((((((((*(disp_info)).is_te_using_watchdog_timer) as i32)) != 0) || (((((*(sde_conn)).panel_dead) as i32)) != 0))) && ((((*((*(phys_enc)).hw_intf)).ops).setup_vsync_source).is_some())) {
        vsync_source = (((15 as i32)) as u32);
        if (((*((*(phys_enc)).hw_intf)).ops).configure_wd_jitter).is_some() {
            _sde_encoder_phys_cmd_calculate_wd_params(phys_enc);
        }
        ((((*((*(phys_enc)).hw_intf)).ops).setup_vsync_source).unwrap_unchecked())((*(phys_enc)).hw_intf, ((*(sde_enc)).mode_info).frame_rate);
    } else {
        sde_encoder_helper_vsync_config(phys_enc, vsync_source);
    }
    if ((((((*(phys_enc)).has_intf_te) as i32)) != 0) && ((((*((*(phys_enc)).hw_intf)).ops).vsync_sel).is_some())) {
        ((((*((*(phys_enc)).hw_intf)).ops).vsync_sel).unwrap_unchecked())((*(phys_enc)).hw_intf, vsync_source);
    }
}

// source line 2604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_cmd_add_enc_to_minidump(mut phys_enc: *mut sde_encoder_phys) {
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    cmd_enc = { {
}
(((((((phys_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys_cmd) };
    sde_mini_dump_add_va_region(((b"sde_enc_phys_cmd\0".as_ptr()) as *const u8), (((3120u64)) as u32), ((cmd_enc) as *mut core::ffi::c_void));
}

// source line 2612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_cmd_cesta_ctrl_cfg(mut phys_enc: *mut sde_encoder_phys, mut cfg: *mut sde_cesta_ctrl_cfg, mut req_flush: *mut bool, mut req_scc: *mut bool) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut autorefresh_en: bool = (_sde_encoder_phys_cmd_get_autorefresh_property(phys_enc)) != 0;
    let mut disable_hw_sleep: bool = ((*(sde_enc)).disp_info).disable_cesta_hw_sleep;
    (*(cfg)).enable = ((1 as i32)) != 0;
    (*(cfg)).avr_enable = ((0 as i32)) != 0;
    (*(cfg)).intf = (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32)));
    (*(cfg)).auto_active_on_panic = autorefresh_en;
    (*(cfg)).req_mode = (0 as u32);
    (*(cfg)).hw_sleep_enable = (!((((((((autorefresh_en) as i32)) != 0) || ((((*((*(phys_enc)).sde_kms)).splash_data).num_splash_displays) != 0))) || ((((disable_hw_sleep) as i32)) != 0))));
    if (((((*(phys_enc)).split_role) == ((((1 as i32)) as u32)))) || ((((*(phys_enc)).split_role) == ((((2 as i32)) as u32))))) {
        (*(cfg)).dual_dsi = ((1 as i32)) != 0;
    }
    (*(req_flush)) = ((1 as i32)) != 0;
    (*(req_scc)) = ((((if !((*(phys_enc)).connector).is_null() { (((*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_updated) as i32) } else { (0 as i32) })) != 0) || ((((autorefresh_en) as i32)) != 0));
}

// source line 2636
unsafe extern "C" fn sde_encoder_phys_cmd_init_ops(mut ops: *mut sde_encoder_phys_ops) {
    (*(ops)).prepare_commit = Some(sde_encoder_phys_cmd_prepare_commit);
    (*(ops)).is_master = Some(sde_encoder_phys_cmd_is_master);
    (*(ops)).mode_set = Some(sde_encoder_phys_cmd_mode_set);
    (*(ops)).cont_splash_mode_set = Some(sde_encoder_phys_cmd_cont_splash_mode_set);
    (*(ops)).mode_fixup = Some(sde_encoder_phys_cmd_mode_fixup);
    (*(ops)).enable = Some(sde_encoder_phys_cmd_enable);
    (*(ops)).disable = Some(sde_encoder_phys_cmd_disable);
    (*(ops)).destroy = Some(sde_encoder_phys_cmd_destroy);
    (*(ops)).get_hw_resources = Some(sde_encoder_phys_cmd_get_hw_resources);
    (*(ops)).control_vblank_irq = Some(sde_encoder_phys_cmd_control_vblank_irq);
    (*(ops)).wait_for_commit_done = Some(sde_encoder_phys_cmd_wait_for_commit_done);
    (*(ops)).prepare_for_kickoff = Some(sde_encoder_phys_cmd_prepare_for_kickoff);
    (*(ops)).wait_for_tx_complete = Some(sde_encoder_phys_cmd_wait_for_tx_complete);
    (*(ops)).wait_for_vblank = Some(sde_encoder_phys_cmd_wait_for_vblank);
    (*(ops)).trigger_flush = Some(sde_encoder_helper_trigger_flush);
    (*(ops)).trigger_start = Some(sde_encoder_phys_cmd_trigger_start);
    (*(ops)).needs_single_flush = Some(sde_encoder_phys_needs_single_flush);
    (*(ops)).hw_reset = Some(sde_encoder_helper_hw_reset);
    (*(ops)).irq_control = Some(sde_encoder_phys_cmd_irq_control);
    (*(ops)).dynamic_irq_control = Some(sde_encoder_phys_cmd_dynamic_irq_control);
    (*(ops)).update_split_role = Some(sde_encoder_phys_cmd_update_split_role);
    (*(ops)).restore = Some(sde_encoder_phys_cmd_enable_helper);
    (*(ops)).control_te = Some(sde_encoder_phys_cmd_connect_te);
    (*(ops)).is_autorefresh_enabled = Some(sde_encoder_phys_cmd_is_autorefresh_enabled);
    (*(ops)).get_line_count = Some(sde_encoder_phys_cmd_te_get_line_count);
    (*(ops)).wait_for_active = (Option::<unsafe extern "C" fn(*mut sde_encoder_phys) -> i32>::None);
    (*(ops)).setup_vsync_source = Some(sde_encoder_phys_cmd_setup_vsync_source);
    (*(ops)).setup_misr = Some(sde_encoder_helper_setup_misr);
    (*(ops)).collect_misr = Some(sde_encoder_helper_collect_misr);
    (*(ops)).add_to_minidump = Some(sde_encoder_phys_cmd_add_enc_to_minidump);
    (*(ops)).disable_autorefresh = Some(_sde_encoder_phys_disable_autorefresh);
    (*(ops)).idle_pc_cache_display_status = Some(sde_encoder_phys_cmd_store_ltj_values);
    (*(ops)).handle_post_kickoff = Some(sde_encoder_phys_cmd_handle_post_kickoff);
    (*(ops)).cesta_ctrl_cfg = Some(sde_encoder_phys_cmd_cesta_ctrl_cfg);
    (*(ops)).wait_for_vsync_on_autorefresh_busy = Some(_sde_encoder_phys_wait_for_vsync_on_autorefresh_busy);
}

// source line 2677
#[inline(always)]
unsafe extern "C" fn sde_encoder_phys_cmd_intf_te_supported(mut sde_cfg: *const sde_mdss_cfg, mut idx: u32) -> bool {
    if ((!(sde_cfg).is_null()) && (((((idx).wrapping_sub((((1 as i32)) as u32)))) < ((*(sde_cfg)).intf_count)))) {
        return ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const ((*((((&raw const (*(sde_cfg)).intf)) as *const sde_intf_cfg)).wrapping_offset((((idx).wrapping_sub((((1 as i32)) as u32)))) as isize))).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw const ((*((((&raw const (*(sde_cfg)).intf)) as *const sde_intf_cfg)).wrapping_offset((((idx).wrapping_sub((((1 as i32)) as u32)))) as isize))).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw const ((*((((&raw const (*(sde_cfg)).intf)) as *const sde_intf_cfg)).wrapping_offset((((idx).wrapping_sub((((1 as i32)) as u32)))) as isize))).features)) as *const u64)) as *const u64))) as i32) })) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2686
unsafe extern "C" fn _sde_encoder_phys_cmd_init_irqs(mut phys_enc: *mut sde_encoder_phys) {
    let mut irq: *mut sde_encoder_irq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_irq);
    let mut i: i32 = 0 as i32;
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
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((6 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).name = ((b"ctl_start\0".as_ptr()) as *const u8);
    (*(irq)).intr_type = (((27 as i32)) as u32);
    (*(irq)).intr_idx = (((6 as i32)) as u32);
    ((*(irq)).cb).func = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None);
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((7 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).name = ((b"ctl_done\0".as_ptr()) as *const u8);
    (*(irq)).intr_type = (((28 as i32)) as u32);
    (*(irq)).intr_idx = (((7 as i32)) as u32);
    ((*(irq)).cb).func = Some(sde_encoder_phys_cmd_ctl_done_irq);
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((1 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).name = ((b"pp_done\0".as_ptr()) as *const u8);
    (*(irq)).intr_type = (((2 as i32)) as u32);
    (*(irq)).intr_idx = (((1 as i32)) as u32);
    ((*(irq)).cb).func = Some(sde_encoder_phys_cmd_pp_tx_done_irq);
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((8 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).intr_idx = (((8 as i32)) as u32);
    (*(irq)).name = ((b"te_rd_ptr\0".as_ptr()) as *const u8);
    if (*(phys_enc)).has_intf_te {
        (*(irq)).intr_type = (((29 as i32)) as u32);
    } else {
        (*(irq)).intr_type = (((3 as i32)) as u32);
    }
    ((*(irq)).cb).func = Some(sde_encoder_phys_cmd_te_rd_ptr_irq);
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((9 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).name = ((b"autorefresh_done\0".as_ptr()) as *const u8);
    if (*(phys_enc)).has_intf_te {
        (*(irq)).intr_type = (((31 as i32)) as u32);
    } else {
        (*(irq)).intr_type = (((5 as i32)) as u32);
    }
    (*(irq)).intr_idx = (((9 as i32)) as u32);
    ((*(irq)).cb).func = Some(sde_encoder_phys_cmd_autorefresh_done_irq);
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((18 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).intr_idx = (((18 as i32)) as u32);
    (*(irq)).name = ((b"wr_ptr\0".as_ptr()) as *const u8);
    if (*(phys_enc)).has_intf_te {
        (*(irq)).intr_type = (((30 as i32)) as u32);
    } else {
        (*(irq)).intr_type = (((4 as i32)) as u32);
    }
    ((*(irq)).cb).func = Some(sde_encoder_phys_cmd_wr_ptr_irq);
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((20 as i32)) as isize))) as *mut sde_encoder_irq);
    (*(irq)).intr_idx = (((20 as i32)) as u32);
    (*(irq)).name = ((b"te_tear_detect\0".as_ptr()) as *const u8);
    if (*(phys_enc)).has_intf_te {
        (*(irq)).intr_type = (((32 as i32)) as u32);
    } else {
        (*(irq)).intr_type = (((6 as i32)) as u32);
    }
    ((*(irq)).cb).func = Some(sde_encoder_phys_cmd_tear_detect_irq);
    if (*(phys_enc)).has_intf_te {
        irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((21 as i32)) as isize))) as *mut sde_encoder_irq);
        (*(irq)).intr_idx = (((21 as i32)) as u32);
        (*(irq)).name = ((b"te_assert\0".as_ptr()) as *const u8);
        (*(irq)).intr_type = (((33 as i32)) as u32);
        ((*(irq)).cb).func = Some(sde_encoder_phys_cmd_te_assert_irq);
        irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset(((22 as i32)) as isize))) as *mut sde_encoder_irq);
        (*(irq)).intr_idx = (((22 as i32)) as u32);
        (*(irq)).name = ((b"te_deassert\0".as_ptr()) as *const u8);
        (*(irq)).intr_type = (((34 as i32)) as u32);
        ((*(irq)).cb).func = Some(sde_encoder_phys_cmd_te_deassert_irq);
    }
}

// source line 2773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_cmd_init(mut p: *mut sde_enc_phys_init_params) -> *mut sde_encoder_phys {
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut cmd_enc: *mut sde_encoder_phys_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
    let mut hw_mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        '__lbl_fail_mdp_init: {
            phys_enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
            cmd_enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys_cmd);
            ret = (0 as i32);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"intf %d\n\0".as_ptr()) as *const u8), (((*(p)).intf_idx).wrapping_sub((((1 as i32)) as u32))));
                } else {
                    (0 as i32);
                }
            }
            cmd_enc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((3120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((3120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_encoder_phys_cmd);
            if (!(!(cmd_enc).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_init\0".as_ptr()) as *const u8), (2786 as i32)) };
                break '__lbl_fail;
            }
            phys_enc = (((&raw mut (*(cmd_enc)).base)) as *mut sde_encoder_phys);
            hw_mdp = sde_rm_get_mdp((((&raw mut (*((*(p)).sde_kms)).rm)) as *mut sde_rm));
            if IS_ERR_OR_NULL(((hw_mdp) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((hw_mdp) as *const core::ffi::c_void))) as i32);
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get mdptop\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_cmd_init\0".as_ptr()) as *const u8), (2794 as i32)) };
                break '__lbl_fail_mdp_init;
            }
            (*(phys_enc)).hw_mdptop = hw_mdp;
            (*(phys_enc)).intf_idx = (*(p)).intf_idx;
            (*(phys_enc)).parent = (*(p)).parent;
            (*(phys_enc)).parent_ops = (*(p)).parent_ops;
            (*(phys_enc)).sde_kms = (*(p)).sde_kms;
            (*(phys_enc)).split_role = (*(p)).split_role;
            (*(phys_enc)).intf_mode = (((1 as i32)) as u32);
            (*(phys_enc)).enc_spinlock = (*(p)).enc_spinlock;
            (*(phys_enc)).vblank_ctl_lock = (*(p)).vblank_ctl_lock;
            (*(cmd_enc)).stream_sel = (0 as i32);
            (*(phys_enc)).enable_state = (((1 as i32)) as u32);
            (*(phys_enc)).kickoff_timeout_ms = (((84 as i32)) as u32);
            sde_encoder_phys_cmd_init_ops((((&raw mut (*(phys_enc)).ops)) as *mut sde_encoder_phys_ops));
            (*(phys_enc)).comp_type = (*(p)).comp_type;
            (*(phys_enc)).has_intf_te = sde_encoder_phys_cmd_intf_te_supported((((*((*(phys_enc)).sde_kms)).catalog) as *const sde_mdss_cfg), (*(phys_enc)).intf_idx);
            _sde_encoder_phys_cmd_init_irqs(phys_enc);
            atomic_set((((&raw mut (*(phys_enc)).vblank_refcount)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(phys_enc)).pending_retire_fence_cnt)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(cmd_enc)).pending_vblank_cnt)) as *mut atomic_t), (0 as i32));
            {
                __init_waitqueue_head((((&raw mut (*(phys_enc)).pending_kickoff_wq)) as *mut wait_queue_head), ((b"&phys_enc->pending_kickoff_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                __init_waitqueue_head((((&raw mut (*(cmd_enc)).pending_vblank_wq)) as *mut wait_queue_head), ((b"&cmd_enc->pending_vblank_wq\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            atomic_set((((&raw mut ((*(cmd_enc)).autorefresh).kickoff_cnt)) as *mut atomic_t), (0 as i32));
            {
                __init_waitqueue_head((((&raw mut ((*(cmd_enc)).autorefresh).kickoff_wq)) as *mut wait_queue_head), ((b"&cmd_enc->autorefresh.kickoff_wq\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
            }
            INIT_LIST_HEAD((((&raw mut (*(cmd_enc)).te_timestamp_list)) as *mut list_head));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                    list_add((((&raw mut ((*((((&raw mut (*(cmd_enc)).te_timestamp)) as *mut sde_encoder_phys_cmd_te_timestamp)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(cmd_enc)).te_timestamp_list)) as *mut list_head));
                }
            }
            hrtimer_setup((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer), Some(sde_encoder_phys_phys_self_refresh_helper), (1 as i32), (((1 as i32)) as u32));
            hrtimer_setup((((&raw mut ((*(phys_enc)).sde_vrr_cfg).backlight_timer)) as *mut hrtimer), Some(sde_encoder_phys_backlight_timer_cb), (1 as i32), (((1 as i32)) as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d created\n\0".as_ptr()) as *const u8), (if ((!(cmd_enc).is_null()) && (!(((*(cmd_enc)).base).parent).is_null())) { ((*(((*(cmd_enc)).base).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(cmd_enc).is_null() { ((((*(cmd_enc)).base).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            return phys_enc;
        } // label: fail_mdp_init
        kfree(((cmd_enc) as *const core::ffi::c_void));
    } // label: fail
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut sde_encoder_phys);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys)
}

