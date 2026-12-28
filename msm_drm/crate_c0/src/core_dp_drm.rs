// ===========================================================================
// LAYER 1: Module Core Logic — dp_drm
// Source: qcom/opensource/display-drivers/msm/dp/dp_drm.c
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
    pub static dp_bridge_ops: drm_bridge_funcs = unsafe { { let mut __init: drm_bridge_funcs = core::mem::zeroed();
__init.attach = Some(dp_bridge_attach);
__init.mode_fixup = Some(dp_bridge_mode_fixup);
__init.atomic_pre_enable = Some(dp_bridge_pre_enable);
__init.atomic_enable = Some(dp_bridge_enable);
__init.atomic_disable = Some(dp_bridge_disable);
__init.atomic_post_disable = Some(dp_bridge_post_disable);
__init.atomic_create_state = Some(drm_atomic_helper_bridge_create_state);
__init.atomic_duplicate_state = Some(drm_atomic_helper_bridge_duplicate_state);
__init.atomic_destroy_state = Some(drm_atomic_helper_bridge_destroy_state);
__init.mode_set = Some(dp_bridge_mode_set);
__init } };
}
use __globals::dp_bridge_ops;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_to_drm_mode(mut dp_mode: *const dp_display_mode, mut drm_mode: *mut drm_display_mode) {
    let mut flags: u32 = (0 as u32);
    memset(((drm_mode) as *mut core::ffi::c_void), (0 as i32), (120u64));
    (*(drm_mode)).hdisplay = ((((*(dp_mode)).timing).h_active) as u16);
    (*(drm_mode)).hsync_start = (((((((*(drm_mode)).hdisplay) as u32)).wrapping_add(((*(dp_mode)).timing).h_front_porch))) as u16);
    (*(drm_mode)).hsync_end = (((((((*(drm_mode)).hsync_start) as u32)).wrapping_add(((*(dp_mode)).timing).h_sync_width))) as u16);
    (*(drm_mode)).htotal = (((((((*(drm_mode)).hsync_end) as u32)).wrapping_add(((*(dp_mode)).timing).h_back_porch))) as u16);
    (*(drm_mode)).hskew = ((((*(dp_mode)).timing).h_skew) as u16);
    (*(drm_mode)).vdisplay = ((((*(dp_mode)).timing).v_active) as u16);
    (*(drm_mode)).vsync_start = (((((((*(drm_mode)).vdisplay) as u32)).wrapping_add(((*(dp_mode)).timing).v_front_porch))) as u16);
    (*(drm_mode)).vsync_end = (((((((*(drm_mode)).vsync_start) as u32)).wrapping_add(((*(dp_mode)).timing).v_sync_width))) as u16);
    (*(drm_mode)).vtotal = (((((((*(drm_mode)).vsync_end) as u32)).wrapping_add(((*(dp_mode)).timing).v_back_porch))) as u16);
    (*(drm_mode)).clock = ((((*(dp_mode)).timing).pixel_clk_khz) as i32);
    if (((*(dp_mode)).timing).h_active_low) != 0 {
        { let __old = flags; let __nv = (__old | ((((2 as i32)) as u32))); flags = __nv; __nv };
    } else {
        { let __old = flags; let __nv = (__old | ((((1 as i32)) as u32))); flags = __nv; __nv };
    }
    if (((*(dp_mode)).timing).v_active_low) != 0 {
        { let __old = flags; let __nv = (__old | ((((8 as i32)) as u32))); flags = __nv; __nv };
    } else {
        { let __old = flags; let __nv = (__old | ((((4 as i32)) as u32))); flags = __nv; __nv };
    }
    (*(drm_mode)).flags = flags;
    (*(drm_mode)).r#type = (((72 as i32)) as u8);
    drm_mode_set_name(drm_mode);
}

// source line 63
unsafe extern "C" fn dp_bridge_attach(mut dp_bridge: *mut drm_bridge, mut encoder: *mut drm_encoder, mut flags: u32) -> i32 {
    let mut bridge: *mut dp_bridge = { {
}
(((((((dp_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge) };
    if (!(!(dp_bridge).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_bridge_attach\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d][%d] attached\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d][%d] attached\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id);
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 79
unsafe extern "C" fn dp_bridge_pre_enable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut dp_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    if (!(!(drm_bridge).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge) };
    dp = (*(bridge)).display;
    if (!(!((*(bridge)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (!(!((*(bridge)).dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), ((b"dp_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    rc = (((*(dp)).set_mode).unwrap_unchecked())(dp, (*(bridge)).dp_panel, (((&raw mut (*(bridge)).dp_mode)) as *mut dp_display_mode));
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%d] failed to perform a mode set, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] failed to perform a mode set, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
        }
        return;
    }
    rc = (((*(dp)).prepare).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%d] DP display prepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display prepare failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
        }
        return;
    }
    (((*(dp)).set_stream_info).unwrap_unchecked())(dp, (*(bridge)).dp_panel, (0 as u32), (0 as u32), (0 as u32), (0 as u32), (0 as i32));
    rc = (((*(dp)).enable).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%d] DP display enable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
    }
}

// source line 128
unsafe extern "C" fn dp_bridge_enable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut dp_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    if (!(!(drm_bridge).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (!(!((*(bridge)).dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), ((b"dp_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp = (*(bridge)).display;
    rc = (((*(dp)).post_enable).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%d] DP display post enable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display post enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
    }
}

// source line 159
unsafe extern "C" fn dp_bridge_disable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut dp_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    if (!(!(drm_bridge).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (!(!((*(bridge)).dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), ((b"dp_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp = (*(bridge)).display;
    if (!(!(dp).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]dp is null\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]dp is null\n\0".as_ptr()) as *const u8), ((b"dp_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if !(dp).is_null() {
        sde_connector_helper_bridge_disable((*(bridge)).connector);
    }
    rc = (((*(dp)).pre_disable).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%d] DP display pre disable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display pre disable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
        }
    }
}

// source line 199
unsafe extern "C" fn dp_bridge_post_disable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut dp_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    if (!(!(drm_bridge).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (!(!((*(bridge)).dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), ((b"dp_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp = (*(bridge)).display;
    rc = (((*(dp)).disable).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%d] DP display disable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display disable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
        }
        return;
    }
    rc = (((*(dp)).unprepare).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%d] DP display unprepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display unprepare failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
        }
        return;
    }
}

// source line 239
unsafe extern "C" fn dp_bridge_mode_set(mut drm_bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *const drm_display_mode) {
    let mut bridge: *mut dp_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    if (((((!(!(drm_bridge).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(adjusted_mode).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_bridge_mode_set\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_bridge_mode_set\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (!(!((*(bridge)).dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), ((b"dp_bridge_mode_set\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp = (*(bridge)).display;
    (((*(dp)).convert_to_dp_mode).unwrap_unchecked())(dp, (*(bridge)).dp_panel, adjusted_mode, (((&raw mut (*(bridge)).dp_mode)) as *mut dp_display_mode));
    (((*(dp)).clear_reservation).unwrap_unchecked())(dp, (((*(bridge)).dp_panel) as *mut dp_panel));
}

// source line 270
unsafe extern "C" fn dp_bridge_mode_fixup(mut drm_bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *mut drm_display_mode) -> bool {
    let mut ret: bool = false;
    let mut dp_mode: dp_display_mode = core::mem::zeroed::<dp_display_mode>();
    let mut bridge: *mut dp_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        ret = ((1 as i32)) != 0;
        if (((((!(!(drm_bridge).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(adjusted_mode).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_bridge_mode_fixup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_bridge) };
        if (!(!((*(bridge)).connector).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_bridge_mode_fixup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        if (!(!((*(bridge)).dp_panel).is_null())) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), ((b"dp_bridge_mode_fixup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        dp = (*(bridge)).display;
        (((*(dp)).convert_to_dp_mode).unwrap_unchecked())(dp, (*(bridge)).dp_panel, mode, (((&raw mut (dp_mode))) as *mut dp_display_mode));
        (((*(dp)).clear_reservation).unwrap_unchecked())(dp, (((*(bridge)).dp_panel) as *mut dp_panel));
        convert_to_drm_mode((((((&raw mut (dp_mode))) as *mut dp_display_mode)) as *const dp_display_mode), adjusted_mode);
    } // label: end
    return ret;
    false
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_add_custom_mode(mut conn: *mut drm_connector, mut dp_mode: *mut dp_display_mode) -> i32 {
    let mut m: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut drm_mode: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    memset((((((&raw mut (drm_mode))) as *mut drm_display_mode)) as *mut core::ffi::c_void), (0 as i32), (120u64));
    convert_to_drm_mode(((dp_mode) as *const dp_display_mode), (((&raw mut (drm_mode))) as *mut drm_display_mode));
    m = drm_mode_duplicate((*(conn)).dev, (((((&raw mut (drm_mode))) as *mut drm_display_mode)) as *const drm_display_mode));
    if (!(!(m).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to add mode %ux%u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((drm_mode).hdisplay) as i32), (((drm_mode).vdisplay) as i32));
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to add mode %ux%u\n\0".as_ptr()) as *const u8), ((b"dp_connector_add_custom_mode\0".as_ptr()) as *const u8), (*(get_current())).pid, (((drm_mode).hdisplay) as i32), (((drm_mode).vdisplay) as i32)) };
        }
        return (0 as i32);
    }
    (*(m)).width_mm = ((((*(conn)).display_info).width_mm) as u16);
    (*(m)).height_mm = ((((*(conn)).display_info).height_mm) as u16);
    drm_mode_probed_add(conn, m);
    return (1 as i32);
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_failsafe_mode(mut dp_mode: *mut dp_display_mode) {
    static fail_safe: dp_panel_info = unsafe { { let mut __init: dp_panel_info = core::mem::zeroed();
__init.h_active = (((640 as i32)) as u32);
__init.v_active = (((480 as i32)) as u32);
__init.h_back_porch = (((48 as i32)) as u32);
__init.h_front_porch = (((16 as i32)) as u32);
__init.h_sync_width = (((96 as i32)) as u32);
__init.h_active_low = (((1 as i32)) as u32);
__init.v_back_porch = (((33 as i32)) as u32);
__init.v_front_porch = (((10 as i32)) as u32);
__init.v_sync_width = (((2 as i32)) as u32);
__init.v_active_low = (((1 as i32)) as u32);
__init.h_skew = (0 as u32);
__init.refresh_rate = (((60 as i32)) as u32);
__init.pixel_clk_khz = (((25175 as i32)) as u32);
__init.bpp = (((24 as i32)) as u32);
__init.widebus_en = ((1 as i32)) != 0;
__init } };
    memcpy((((((&raw mut (*(dp_mode)).timing)) as *mut dp_panel_info)) as *mut core::ffi::c_void), (((((&raw const (fail_safe))) as *const dp_panel_info)) as *const core::ffi::c_void), (768u64));
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_config_hdr(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut c_state: *mut sde_connector_state) -> i32 {
    let mut dp: *mut dp_display = ((display) as *mut dp_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((((!(!(display).is_null()))) || ((!(!(c_state).is_null()))))) || ((!(!(connector).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_connector_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid dp panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid dp panel\n\0".as_ptr()) as *const u8), ((b"dp_connector_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(dp)).config_hdr).unwrap_unchecked())(dp, (*(sde_conn)).drv_panel, (((&raw mut (*(c_state)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata), ((*(c_state)).dyn_hdr_meta).dynamic_hdr_update);
}

// source line 382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_set_colorspace(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) -> i32 {
    let mut dp_display: *mut dp_display = ((display) as *mut dp_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(dp_display).is_null()))) || ((!(!(connector).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        { {
}
_printk(((b"\x013invalid dp panel\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(dp_display)).set_colorspace).unwrap_unchecked())(dp_display, (*(sde_conn)).drv_panel, (*((*(connector)).state)).colorspace);
}

// source line 401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_post_init(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    '__lbl_end: {
        dp_display = ((display) as *mut dp_display);
        if (((!(!(dp_display).is_null()))) || ((!(!(connector).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(dp_display)).base_connector = connector;
        (*((*(dp_display)).bridge)).connector = connector;
        if ((*(dp_display)).post_init).is_some() {
            rc = (((*(dp_display)).post_init).unwrap_unchecked())(dp_display);
            if (rc) != 0 {
                break '__lbl_end;
            }
        }
        sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        (*((*(dp_display)).bridge)).dp_panel = (*(sde_conn)).drv_panel;
        rc = dp_mst_init(dp_display);
        if (*(dp_display)).dsc_cont_pps {
            ((*(sde_conn)).ops).update_pps = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut u8, *mut core::ffi::c_void) -> i32>::None);
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_get_mode_info(mut connector: *mut drm_connector, mut drm_mode: *const drm_display_mode, mut sub_mode: *mut msm_sub_mode, mut mode_info: *mut msm_mode_info, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut single_intf: u32 = (((1 as i32)) as u32);
    let mut no_enc: u32 = (0 as u32);
    let mut topology: *mut msm_display_topology = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_topology);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut dp_mode: dp_display_mode = core::mem::zeroed::<dp_display_mode>();
    let mut dp_disp: *mut dp_display = ((display) as *mut dp_display);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut avail_dp_res: msm_resource_caps_info = core::mem::zeroed::<msm_resource_caps_info>();
    let mut rc: i32 = (0 as i32);
    if (((((((((((((((!(!(drm_mode).is_null()))) || ((!(!(mode_info).is_null()))))) || ((!(!(avail_res).is_null()))))) || ((!(((*(avail_res)).max_mixer_width) != 0))))) || ((!(!(connector).is_null()))))) || ((!(!(display).is_null()))))) || ((!(!((*(connector)).dev).is_null()))))) || ((!(!((*((*(connector)).dev)).dev_private).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_connector_get_mode_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset(((mode_info) as *mut core::ffi::c_void), (0 as i32), (928u64));
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    dp_panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
    r#priv = (((*((*(connector)).dev)).dev_private) as *mut msm_drm_private);
    topology = (((&raw mut (*(mode_info)).topology)) as *mut msm_display_topology);
    rc = (((*(dp_disp)).get_available_dp_resources).unwrap_unchecked())(dp_disp, avail_res, (((&raw mut (avail_dp_res))) as *mut msm_resource_caps_info));
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]error getting max dp resources. rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error getting max dp resources. rc:%d\n\0".as_ptr()) as *const u8), ((b"dp_connector_get_mode_info\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        return rc;
    }
    rc = msm_get_mixer_count(r#priv, drm_mode, (((((&raw mut (avail_dp_res))) as *mut msm_resource_caps_info)) as *const msm_resource_caps_info), (((&raw mut (*(topology)).num_lm)) as *mut u32));
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]error getting mixer count. rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error getting mixer count. rc:%d\n\0".as_ptr()) as *const u8), ((b"dp_connector_get_mode_info\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        return rc;
    }
    (*(sde_conn)).lm_mask = (0 as u32);
    (*(topology)).num_enc = no_enc;
    (*(topology)).num_intf = single_intf;
    (*(mode_info)).frame_rate = ((drm_mode_vrefresh(drm_mode)) as u32);
    (*(mode_info)).vtotal = (((*(drm_mode)).vtotal) as u32);
    (*(mode_info)).wide_bus_en = (*(dp_panel)).widebus_en;
    (*(mode_info)).pclk_factor = (*(dp_panel)).pclk_factor;
    (((*(dp_disp)).convert_to_dp_mode).unwrap_unchecked())(dp_disp, ((dp_panel) as *mut core::ffi::c_void), drm_mode, (((&raw mut (dp_mode))) as *mut dp_display_mode));
    if (((dp_mode).timing).comp_info).enabled {
        memcpy((((((&raw mut (*(mode_info)).comp_info)) as *mut msm_compression_info)) as *mut core::ffi::c_void), (((((&raw mut ((dp_mode).timing).comp_info)) as *mut msm_compression_info)) as *const core::ffi::c_void), (688u64));
        (*(topology)).num_enc = (*(topology)).num_lm;
        (*(topology)).comp_type = ((*(mode_info)).comp_info).comp_type;
    }
    return (0 as i32);
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_get_info(mut connector: *mut drm_connector, mut info: *mut msm_display_info, mut data: *mut core::ffi::c_void) -> i32 {
    let mut display: *mut dp_display = ((data) as *mut dp_display);
    if (((((!(!(info).is_null()))) || ((!(!(display).is_null()))))) || ((!(!((*(display)).drm_dev).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_connector_get_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(info)).intf_type = (10 as i32);
    (*(info)).num_of_h_tiles = (((1 as i32)) as u32);
    (*((((&raw mut (*(info)).h_tile_instance)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*(info)).is_connected = (*(display)).is_sst_connected;
    (*(info)).curr_panel_mode = (((1 as i32)) as u32);
    (*(info)).capabilities = (((9 as i32)) as u32);
    if ((!(display).is_null()) && (((((*(display)).is_edp) as i32)) != 0)) {
        (*(info)).intf_type = (14 as i32);
        (*(info)).display_type = (((1 as i32)) as u32);
    } else {
        { let __lp = ((&raw mut (*(info)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    return (0 as i32);
}

// source line 533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_detect(mut conn: *mut drm_connector, mut force: bool, mut display: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (((3 as i32)) as u32);
    let mut info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    let mut dp_disp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut rc: i32 = 0 as i32;
    if (((!(!(conn).is_null()))) || ((!(!(display).is_null())))) {
        return status;
    }
    dp_disp = ((display) as *mut dp_display);
    memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
    rc = dp_connector_get_info(conn, (((&raw mut (info))) as *mut msm_display_info), display);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to get display info, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to get display info, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_connector_detect\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        return (((2 as i32)) as u32);
    }
    if ((((info).capabilities) & ((((4 as i32)) as u32)))) != 0 {
        status = (((if ((((info).is_connected) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as u32);
    } else {
        status = (((1 as i32)) as u32);
        rc = (((*(dp_disp)).edp_detect).unwrap_unchecked())(dp_disp);
        if (rc) != 0 {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]error in turning on panel power sequence rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error in turning on panel power sequence rc:%d\n\0".as_ptr()) as *const u8), ((b"dp_connector_detect\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            return (((3 as i32)) as u32);
        }
    }
    ((*(conn)).display_info).width_mm = (info).width_mm;
    ((*(conn)).display_info).height_mm = (info).height_mm;
    return status;
}

// source line 572
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_post_open(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) {
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    if (!(!(display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_connector_post_open\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp = ((display) as *mut dp_display);
    if ((*(dp)).post_open).is_some() {
        (((*(dp)).post_open).unwrap_unchecked())(dp);
    }
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_atomic_check(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut a_state: *mut drm_atomic_commit) -> i32 {
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut old_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut c_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    if (((((!(!(connector).is_null()))) || ((!(!(display).is_null()))))) || ((!(!(a_state).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    c_state = drm_atomic_get_new_connector_state(((a_state) as *const drm_atomic_commit), connector);
    old_state = drm_atomic_get_old_connector_state(((a_state) as *const drm_atomic_commit), connector);
    if (((!(!(old_state).is_null()))) || ((!(!(c_state).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((*(c_state)).colorspace) != ((*(old_state)).colorspace)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]colorspace has been updated\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]colorspace has been updated\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        (*(sde_conn)).colorspace_updated = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_get_modes(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut dp_mode: *mut dp_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_mode);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(connector).is_null()))) || ((!(!(display).is_null())))) {
        return (0 as i32);
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid dp panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid dp panel\n\0".as_ptr()) as *const u8), ((b"dp_connector_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as i32);
    }
    dp = ((display) as *mut dp_display);
    dp_mode = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((800u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((800u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_display_mode);
    if (!(!(dp_mode).is_null())) {
        return (0 as i32);
    }
    if (*(dp)).is_sst_connected {
        rc = (((*(dp)).get_modes).unwrap_unchecked())(dp, (*(sde_conn)).drv_panel, dp_mode);
        if (!((rc) != 0)) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[w][%-4d]failed to get DP sink modes, adding failsafe\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]failed to get DP sink modes, adding failsafe\0".as_ptr()) as *const u8), ((b"dp_connector_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            init_failsafe_mode(dp_mode);
        }
        if (((*(dp_mode)).timing).pixel_clk_khz) != 0 {
            rc = dp_connector_add_custom_mode(connector, dp_mode);
        }
    } else {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]No sink connected\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]No sink connected\n\0".as_ptr()) as *const u8), ((b"dp_connector_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    }
    kfree(((dp_mode) as *const core::ffi::c_void));
    return rc;
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_set_info_blob(mut connector: *mut drm_connector, mut info: *mut core::ffi::c_void, mut display: *mut core::ffi::c_void, mut mode_info: *mut msm_mode_info) -> i32 {
    let mut dp_display: *mut dp_display = ((display) as *mut dp_display);
    let mut display_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    (((*(dp_display)).get_display_type).unwrap_unchecked())(dp_display, (((&raw mut (display_type))) as *mut *const u8));
    sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"display type\0".as_ptr()) as *const u8), display_type);
    return (0 as i32);
}

// source line 678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_drm_bridge_init(mut data: *mut core::ffi::c_void, mut encoder: *mut drm_encoder, mut max_mixer_count: u32, mut max_dsc_count: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bridge: *mut dp_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_bridge);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        '__lbl_error_remove_bridge: {
            rc = (0 as i32);
            display = ((data) as *mut dp_display);
            r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
            dev = (*(display)).drm_dev;
            bridge = ((__devm_drm_bridge_alloc((*(dev)).dev, (1208u64), (0 as u64), (((&raw const (dp_bridge_ops))) as *const drm_bridge_funcs))) as *mut dp_bridge);
            if __kforge_is_err(((bridge) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((bridge) as *const core::ffi::c_void))) as i32);
                break '__lbl_error;
            }
            (*(bridge)).display = display;
            ((*(bridge)).base).encoder = encoder;
            drm_bridge_add((((&raw mut (*(bridge)).base)) as *mut drm_bridge));
            r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
            rc = drm_bridge_attach(encoder, (((&raw mut (*(bridge)).base)) as *mut drm_bridge), (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge), (0 as u32));
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to attach bridge, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to attach bridge, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_drm_bridge_init\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                }
                break '__lbl_error_remove_bridge;
            }
            rc = (((*(display)).request_irq).unwrap_unchecked())(display);
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]request_irq failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]request_irq failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_drm_bridge_init\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                }
                break '__lbl_error;
            }
            (*((((&raw mut (*(r#priv)).bridges)) as *mut *mut drm_bridge)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_bridges)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((&raw mut (*(bridge)).base)) as *mut drm_bridge);
            (*(display)).bridge = bridge;
            (*(display)).max_mixer_count = max_mixer_count;
            (*(display)).max_dsc_count = max_dsc_count;
            return (0 as i32);
        } // label: error_remove_bridge
        drm_bridge_remove((((&raw mut (*(bridge)).base)) as *mut drm_bridge));
    } // label: error
    return rc;
    0 as i32
}

// source line 725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_drm_bridge_deinit(mut data: *mut core::ffi::c_void) {
    let mut display: *mut dp_display = ((data) as *mut dp_display);
    let mut bridge: *mut dp_bridge = (*(display)).bridge;
    if !(bridge).is_null() {
        drm_bridge_remove((((&raw mut (*(bridge)).base)) as *mut drm_bridge));
    }
}

// source line 734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_mode_valid(mut connector: *mut drm_connector, mut mode: *mut drm_display_mode, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut vrefresh: i32 = 0 as i32;
    let mut dp_disp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut avail_dp_res: msm_resource_caps_info = core::mem::zeroed::<msm_resource_caps_info>();
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_validate_mode: {
        rc = (0 as i32);
        if (((((!(!(mode).is_null()))) || ((!(!(display).is_null()))))) || ((!(!(connector).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_connector_mode_valid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((-1i128) as i32);
        }
        sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (!(!((*(sde_conn)).drv_panel).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid dp panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid dp panel\n\0".as_ptr()) as *const u8), ((b"dp_connector_mode_valid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((-1i128) as i32);
        }
        dp_disp = ((display) as *mut dp_display);
        dp_panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
        vrefresh = drm_mode_vrefresh(((mode) as *const drm_display_mode));
        rc = (((*(dp_disp)).get_available_dp_resources).unwrap_unchecked())(dp_disp, avail_res, (((&raw mut (avail_dp_res))) as *mut msm_resource_caps_info));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]error getting max dp resources. rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error getting max dp resources. rc:%d\n\0".as_ptr()) as *const u8), ((b"dp_connector_mode_valid\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            return ((-1i128) as i32);
        }
        if (((((((((*(mode)).hdisplay) as i32)) == ((640 as i32)))) && ((((((*(mode)).vdisplay) as i32)) == ((480 as i32)))))) && ((((*(mode)).clock) == ((25175 as i32))))) {
            break '__lbl_validate_mode;
        }
        if ((((((*(dp_panel)).mode_override) as i32)) != 0) && ((((((((((((*(mode)).hdisplay) as i32)) != ((*(dp_panel)).hdisplay))) || ((((((*(mode)).vdisplay) as i32)) != ((*(dp_panel)).vdisplay))))) || (((vrefresh) != ((*(dp_panel)).vrefresh))))) || ((((*(mode)).picture_aspect_ratio) != ((((*(dp_panel)).aspect_ratio) as u32))))))) {
            return ((-2i128) as i32);
        } else {
            if (*(dp_panel)).mode_override {
                { let __lp = ((&raw mut (*(mode)).r#type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u8))); *__lp = __nv; __nv };
            }
        }
    } // label: validate_mode
    return (((*(dp_disp)).validate_mode).unwrap_unchecked())(dp_disp, (*(sde_conn)).drv_panel, mode, (((((&raw mut (avail_dp_res))) as *mut msm_resource_caps_info)) as *const msm_resource_caps_info));
    0 as i32
}

// source line 784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_update_pps(mut connector: *mut drm_connector, mut pps_cmd: *mut u8, mut display: *mut core::ffi::c_void) -> i32 {
    let mut dp_disp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(display).is_null()))) || ((!(!(connector).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_connector_update_pps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid dp panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid dp panel\n\0".as_ptr()) as *const u8), ((b"dp_connector_update_pps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((-1i128) as i32);
    }
    dp_disp = ((display) as *mut dp_display);
    return (((*(dp_disp)).update_pps).unwrap_unchecked())(dp_disp, connector, pps_cmd);
}

// source line 805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_connector_install_properties(mut display: *mut core::ffi::c_void, mut conn: *mut drm_connector) -> i32 {
    let mut dp_display: *mut dp_display = ((display) as *mut dp_display);
    let mut base_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut rc: i32 = 0 as i32;
    if (((!(!(display).is_null()))) || ((!(!(conn).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_connector_install_properties\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    base_conn = (*(dp_display)).base_connector;
    if (!(!((*(base_conn)).colorspace_property).is_null())) {
        rc = drm_mode_create_dp_colorspace_property(base_conn, (0 as u32));
        if (rc) != 0 {
            return rc;
        }
    } else {
        (*(conn)).colorspace_property = (*(base_conn)).colorspace_property;
    }
    drm_object_attach_property((((&raw mut (*(conn)).base)) as *mut drm_mode_object), (*(conn)).colorspace_property, (0 as u64));
    return (0 as i32);
}

