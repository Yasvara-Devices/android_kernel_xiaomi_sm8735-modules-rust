// ===========================================================================
// LAYER 1: Module Core Logic — msm_atomic
// Source: qcom/opensource/display-drivers/msm/msm_atomic.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c1_t16_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

// source line 43
unsafe extern "C" fn _msm_get_conn_state(mut crtc_state: *mut drm_crtc_state) -> *mut drm_connector_state {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    if (((!(!(crtc_state).is_null()))) || ((!(!((*(crtc_state)).crtc).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    }
    dev = (*((*(crtc_state)).crtc)).dev;
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        if (((drm_connector_mask(((conn) as *const drm_connector))) & ((*(crtc_state)).connector_mask))) != 0 {
            if (!(((!(conn_state).is_null()) && ((((*(conn)).connector_type) == ((15 as i32))))))) {
                conn_state = (*(conn)).state;
            }
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return conn_state;
}

// source line 68
#[inline(always)]
unsafe extern "C" fn _msm_seamless_for_crtc(mut state: *mut drm_atomic_commit, mut crtc_state: *mut drm_crtc_state, mut enable: bool) -> bool {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    let mut r#priv: *mut msm_drm_private = (((*((*(state)).dev)).dev_private) as *mut msm_drm_private);
    let mut i: i32 = (0 as i32);
    let mut conn_cnt: i32 = (0 as i32);
    if (((((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null()))))) || ((!(((*((*((*(r#priv)).kms)).funcs)).get_msm_mode).is_some())))) {
        return ((0 as i32)) != 0;
    }
    msm_mode = (((*((*((*(r#priv)).kms)).funcs)).get_msm_mode).unwrap_unchecked())(_msm_get_conn_state(crtc_state));
    if (!(!(msm_mode).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((((((((msm_is_mode_seamless(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((msm_is_mode_seamless_vrr(((msm_mode) as *const msm_display_mode))) as i32)) != 0))) || ((((msm_is_mode_seamless_poms(((msm_mode) as *const msm_display_mode))) as i32)) != 0))) || ((((msm_is_mode_seamless_dyn_clk(((msm_mode) as *const msm_display_mode))) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    if (((((msm_is_mode_seamless_dms(((msm_mode) as *const msm_display_mode))) as i32)) != 0) && ((!(enable)))) {
        return ((1 as i32)) != 0;
    }
    if (((((!(drm_crtc_state::__bf_get_mode_changed(((crtc_state) as *const drm_crtc_state))))) && ((((drm_crtc_state::__bf_get_connectors_changed(((crtc_state) as *const drm_crtc_state))) as i32)) != 0))) && (((((*(crtc_state)).active) as i32)) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(state)).num_connector))) { break '__kf_loop_1; }
                if (!(((!(((*((*(state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(state)).connectors).wrapping_offset((i) as isize))).ptr; connector = __v; __v }; connector }; { let __v: *mut drm_connector_state = ((*((*(state)).connectors).wrapping_offset((i) as isize))).old_state; conn_state = __v; __v } }; conn_state }; (1 as i32) }) != 0)))) {
                } else {
                    if (((((*(conn_state)).crtc) == ((*(crtc_state)).crtc))) || ((((*((*(connector)).state)).crtc) == ((*(crtc_state)).crtc)))) {
                        { let __old = conn_cnt; let __nv = (__old).wrapping_add(1); conn_cnt = __nv; __old };
                    }
                    if ((conn_cnt) > ((1 as i32))) {
                        return ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 111
#[inline(always)]
unsafe extern "C" fn _msm_seamless_for_conn(mut connector: *mut drm_connector, mut old_conn_state: *mut drm_connector_state, mut enable: bool) -> bool {
    let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    let mut r#priv: *mut msm_drm_private = (((*((*(connector)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(old_conn_state).is_null()))) || ((!(!((*(old_conn_state)).crtc).is_null())))) {
        return ((0 as i32)) != 0;
    }
    if (((((!(drm_crtc_state::__bf_get_mode_changed((((*((*(old_conn_state)).crtc)).state) as *const drm_crtc_state))))) && ((!(drm_crtc_state::__bf_get_active_changed((((*((*(old_conn_state)).crtc)).state) as *const drm_crtc_state))))))) && ((((drm_crtc_state::__bf_get_connectors_changed((((*((*(old_conn_state)).crtc)).state) as *const drm_crtc_state))) as i32)) != 0)) {
        if (((*(old_conn_state)).crtc) == ((*((*(connector)).state)).crtc)) {
            return ((1 as i32)) != 0;
        }
    }
    if enable {
        return ((0 as i32)) != 0;
    }
    if (((!(!((*((*(connector)).state)).crtc).is_null()))) && ((((drm_crtc_state::__bf_get_connectors_changed((((*((*(old_conn_state)).crtc)).state) as *const drm_crtc_state))) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (((((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null()))))) || ((!(((*((*((*(r#priv)).kms)).funcs)).get_msm_mode).is_some())))) {
        return ((0 as i32)) != 0;
    }
    msm_mode = (((*((*((*(r#priv)).kms)).funcs)).get_msm_mode).unwrap_unchecked())(_msm_get_conn_state((*((*(old_conn_state)).crtc)).state));
    if (!(!(msm_mode).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((((((((msm_is_mode_seamless(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((msm_is_mode_seamless_vrr(((msm_mode) as *const msm_display_mode))) as i32)) != 0))) || ((((msm_is_mode_seamless_dyn_clk(((msm_mode) as *const msm_display_mode))) as i32)) != 0))) || ((((msm_is_mode_seamless_dms(((msm_mode) as *const msm_display_mode))) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 152
unsafe extern "C" fn commit_destroy(mut c: *mut msm_commit) {
    let mut r#priv: *mut msm_drm_private = (((*((*(c)).dev)).dev_private) as *mut msm_drm_private);
    let mut crtc_mask: u32 = (*(c)).crtc_mask;
    let mut plane_mask: u32 = (*(c)).plane_mask;
    spin_lock((((&raw mut ((*(r#priv)).pending_crtcs_event).lock)) as *mut spinlock));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"end: %08x\n\0".as_ptr()) as *const u8), crtc_mask);
    { let __lp = ((&raw mut (*(r#priv)).pending_crtcs)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(crtc_mask)))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(r#priv)).pending_planes)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(plane_mask)))); *__lp = __nv; __nv };
    __wake_up_locked((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32));
    spin_unlock((((&raw mut ((*(r#priv)).pending_crtcs_event).lock)) as *mut spinlock));
    if (*(c)).nonblock {
        kfree(((c) as *const core::ffi::c_void));
    }
}

// source line 170
unsafe extern "C" fn msm_atomic_wait_for_commit_done(mut dev: *mut drm_device, mut old_state: *mut drm_atomic_commit) {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut new_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut r#priv: *mut msm_drm_private = (((*((*(old_state)).dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(old_state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
            if (!(((!(((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).new_state; new_crtc_state = __v; __v } }; new_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                if (!((*(new_crtc_state)).active)) {
                    continue '__kf_loop_1;
                }
                (((*((*(kms)).funcs)).wait_for_crtc_commit_done).unwrap_unchecked())(kms, crtc);
            }
        }
    }
}

// source line 189
unsafe extern "C" fn msm_disable_outputs(mut dev: *mut drm_device, mut old_state: *mut drm_atomic_commit) {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut old_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut i: i32 = 0 as i32;
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_disable\0".as_ptr()) as *const u8), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(old_state)).num_connector))) { break '__kf_loop_1; }
            if (!(((!(((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr; connector = __v; __v }; connector }; { let __v: *mut drm_connector_state = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).old_state; old_conn_state = __v; __v } }; old_conn_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut funcs: *const drm_encoder_helper_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_encoder_helper_funcs);
                let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
                let mut bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
                if (!(!((*(old_conn_state)).crtc).is_null())) {
                    continue '__kf_loop_1;
                }
                old_crtc_state = drm_atomic_get_old_crtc_state(((old_state) as *const drm_atomic_commit), (*(old_conn_state)).crtc);
                if (((!((*(old_crtc_state)).active))) || ((!(msm_atomic_needs_modeset((*((*(old_conn_state)).crtc)).state, _msm_get_conn_state((*((*(old_conn_state)).crtc)).state)))))) {
                    continue '__kf_loop_1;
                }
                encoder = (*(old_conn_state)).best_encoder;
                if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(encoder).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_atomic_2();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                    continue '__kf_loop_1;
                }
                if _msm_seamless_for_conn(connector, old_conn_state, ((0 as i32)) != 0) {
                    continue '__kf_loop_1;
                }
                funcs = (*(encoder)).helper_private;
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((4 as i32)) as u32), ((b"disabling [ENCODER:%d:%s]\n\0".as_ptr()) as *const u8), ((*(encoder)).base).id, (*(encoder)).name);
                bridge = drm_bridge_chain_get_first_bridge(encoder);
                drm_atomic_bridge_chain_disable(bridge, old_state);
                if ((!((*((*(connector)).state)).crtc).is_null()) && (((*(funcs)).prepare).is_some())) {
                    (((*(funcs)).prepare).unwrap_unchecked())(encoder);
                } else {
                    if ((*(funcs)).disable).is_some() {
                        (((*(funcs)).disable).unwrap_unchecked())(encoder);
                    } else {
                        (((*(funcs)).dpms).unwrap_unchecked())(encoder, (3 as i32));
                    }
                }
                drm_atomic_bridge_chain_post_disable(bridge, old_state);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(old_state)).dev)).mode_config).num_crtc))) { break '__kf_loop_2; }
            if (!(((!(((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut funcs: *const drm_crtc_helper_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_crtc_helper_funcs);
                if (!(msm_atomic_needs_modeset((*(crtc)).state, _msm_get_conn_state((*(crtc)).state)))) {
                    continue '__kf_loop_2;
                }
                if (!((*(old_crtc_state)).active)) {
                    continue '__kf_loop_2;
                }
                if (((!(drm_crtc_state::__bf_get_active_changed((((*(crtc)).state) as *const drm_crtc_state))))) && ((((_msm_seamless_for_crtc(old_state, (*(crtc)).state, ((0 as i32)) != 0)) as i32)) != 0)) {
                    continue '__kf_loop_2;
                }
                funcs = (*(crtc)).helper_private;
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((4 as i32)) as u32), ((b"disabling [CRTC:%d]\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
                if ((((((*((*(crtc)).state)).enable) as i32)) != 0) && (((*(funcs)).prepare).is_some())) {
                    (((*(funcs)).prepare).unwrap_unchecked())(crtc);
                } else {
                    if ((*(funcs)).disable).is_some() {
                        (((*(funcs)).disable).unwrap_unchecked())(crtc);
                    } else {
                        (((*(funcs)).dpms).unwrap_unchecked())(crtc, (3 as i32));
                    }
                }
            }
        }
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_disable\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 294
unsafe extern "C" fn msm_crtc_set_mode(mut dev: *mut drm_device, mut old_state: *mut drm_atomic_commit) {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut old_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(old_state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
            if (!(((!(((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut funcs: *const drm_crtc_helper_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_crtc_helper_funcs);
                if (!(drm_crtc_state::__bf_get_mode_changed((((*(crtc)).state) as *const drm_crtc_state)))) {
                    continue '__kf_loop_1;
                }
                funcs = (*(crtc)).helper_private;
                if ((((((*((*(crtc)).state)).enable) as i32)) != 0) && (((*(funcs)).mode_set_nofb).is_some())) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((4 as i32)) as u32), ((b"modeset on [CRTC:%d]\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
                    (((*(funcs)).mode_set_nofb).unwrap_unchecked())(crtc);
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(old_state)).num_connector))) { break '__kf_loop_2; }
            if (!(((!(((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr; connector = __v; __v }; connector }; { let __v: *mut drm_connector_state = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).old_state; old_conn_state = __v; __v } }; old_conn_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut funcs: *const drm_encoder_helper_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_encoder_helper_funcs);
                let mut new_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
                let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
                let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
                let mut adjusted_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
                let mut bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
                let mut crtc_in_loopback: bool = ((0 as i32)) != 0;
                if (!(!((*((*(connector)).state)).best_encoder).is_null())) {
                    continue '__kf_loop_2;
                }
                encoder = (*((*(connector)).state)).best_encoder;
                funcs = (*(encoder)).helper_private;
                new_crtc_state = (*((*((*(connector)).state)).crtc)).state;
                mode = (((&raw mut (*(new_crtc_state)).mode)) as *mut drm_display_mode);
                adjusted_mode = (((&raw mut (*(new_crtc_state)).adjusted_mode)) as *mut drm_display_mode);
                r#priv = (((*((*(connector)).dev)).dev_private) as *mut msm_drm_private);
                if ((((!(r#priv).is_null()) && (!((*(r#priv)).kms).is_null()))) && (((((((*((*((*(r#priv)).kms)).funcs)).in_loopback_mode).unwrap_unchecked())(new_crtc_state)) as i32)) != 0)) {
                    crtc_in_loopback = ((1 as i32)) != 0;
                }
                if (!((*(new_crtc_state)).active)) {
                    continue '__kf_loop_2;
                }
                if (((!(drm_crtc_state::__bf_get_mode_changed(((new_crtc_state) as *const drm_crtc_state))))) && ((((drm_crtc_state::__bf_get_connectors_changed(((new_crtc_state) as *const drm_crtc_state))) as i32)) != 0)) {
                    if (((((_msm_seamless_for_conn(connector, old_conn_state, ((0 as i32)) != 0)) as i32)) != 0) && ((!(crtc_in_loopback)))) {
                        continue '__kf_loop_2;
                    }
                } else {
                    if (!(drm_crtc_state::__bf_get_mode_changed(((new_crtc_state) as *const drm_crtc_state)))) {
                        if (!(msm_is_private_mode_changed(_msm_get_conn_state((*((*(old_conn_state)).crtc)).state)))) {
                            continue '__kf_loop_2;
                        }
                    }
                }
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((4 as i32)) as u32), ((b"modeset on [ENCODER:%d:%s]\n\0".as_ptr()) as *const u8), ((*(encoder)).base).id, (*(encoder)).name);
                trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_set_mode\0".as_ptr()) as *const u8), (0 as i32));
                if ((*(funcs)).mode_set).is_some() {
                    (((*(funcs)).mode_set).unwrap_unchecked())(encoder, mode, adjusted_mode);
                }
                if (!(crtc_in_loopback)) {
                    bridge = drm_bridge_chain_get_first_bridge(encoder);
                    drm_bridge_chain_mode_set(bridge, ((mode) as *const drm_display_mode), ((adjusted_mode) as *const drm_display_mode));
                }
                trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_set_mode\0".as_ptr()) as *const u8), (0 as i32));
            }
        }
    }
}

// source line 389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_atomic_helper_commit_modeset_disables(mut dev: *mut drm_device, mut old_state: *mut drm_atomic_commit) {
    msm_disable_outputs(dev, old_state);
    drm_atomic_helper_update_legacy_modeset_state(dev, old_state);
    msm_crtc_set_mode(dev, old_state);
}

// source line 413
unsafe extern "C" fn msm_atomic_helper_commit_modeset_enables(mut dev: *mut drm_device, mut old_state: *mut drm_atomic_commit) {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut new_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut new_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    let mut bridge_enable_count: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_enable\0".as_ptr()) as *const u8), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(old_state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
            if (!(((!(((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_crtc = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; { let __v: *mut drm_crtc_state = ((*((*(old_state)).crtcs).wrapping_offset((i) as isize))).new_state; new_crtc_state = __v; __v } }; new_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut funcs: *const drm_crtc_helper_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_crtc_helper_funcs);
                let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
                if (!(msm_atomic_needs_modeset(new_crtc_state, _msm_get_conn_state(new_crtc_state)))) {
                    continue '__kf_loop_1;
                }
                if (!((*(new_crtc_state)).active)) {
                    continue '__kf_loop_1;
                }
                if (((!(drm_crtc_state::__bf_get_active_changed((((*(crtc)).state) as *const drm_crtc_state))))) && ((((_msm_seamless_for_crtc(old_state, (*(crtc)).state, ((1 as i32)) != 0)) as i32)) != 0)) {
                    continue '__kf_loop_1;
                }
                funcs = (*(crtc)).helper_private;
                if (*((*(crtc)).state)).enable {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((4 as i32)) as u32), ((b"enabling [CRTC:%d]\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
                    if ((*(funcs)).atomic_enable).is_some() {
                        (((*(funcs)).atomic_enable).unwrap_unchecked())(crtc, old_state);
                    } else {
                        (((*(funcs)).commit).unwrap_unchecked())(crtc);
                    }
                }
                if (((!(!((*(kms)).funcs).is_null()))) || ((!(((*((*(kms)).funcs)).get_msm_mode).is_some())))) {
                    continue '__kf_loop_1;
                }
                msm_mode = (((*((*(kms)).funcs)).get_msm_mode).unwrap_unchecked())(_msm_get_conn_state(new_crtc_state));
                if (!(!(msm_mode).is_null())) {
                    continue '__kf_loop_1;
                }
                if msm_needs_vblank_pre_modeset(((msm_mode) as *const msm_display_mode)) {
                    drm_crtc_wait_one_vblank(crtc);
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(old_state)).num_connector))) { break '__kf_loop_2; }
            if (!(((!(((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr; connector = __v; __v }; connector }; { let __v: *mut drm_connector_state = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).new_state; new_conn_state = __v; __v } }; new_conn_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut funcs: *const drm_encoder_helper_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_encoder_helper_funcs);
                let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
                let mut old_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
                let mut bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
                if (!(!((*(new_conn_state)).best_encoder).is_null())) {
                    continue '__kf_loop_2;
                }
                if (((!((*((*((*(new_conn_state)).crtc)).state)).active))) || ((!(msm_atomic_needs_modeset((*((*(new_conn_state)).crtc)).state, _msm_get_conn_state((*((*(new_conn_state)).crtc)).state)))))) {
                    continue '__kf_loop_2;
                }
                old_conn_state = drm_atomic_get_old_connector_state(((old_state) as *const drm_atomic_commit), connector);
                if _msm_seamless_for_conn(connector, old_conn_state, ((1 as i32)) != 0) {
                    continue '__kf_loop_2;
                }
                encoder = (*((*(connector)).state)).best_encoder;
                funcs = (*(encoder)).helper_private;
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((4 as i32)) as u32), ((b"enabling [ENCODER:%d:%s]\n\0".as_ptr()) as *const u8), ((*(encoder)).base).id, (*(encoder)).name);
                bridge = drm_bridge_chain_get_first_bridge(encoder);
                drm_atomic_bridge_chain_pre_enable(bridge, old_state);
                { let __old = bridge_enable_count; let __nv = (__old).wrapping_add(1); bridge_enable_count = __nv; __nv };
                if ((*(funcs)).enable).is_some() {
                    (((*(funcs)).enable).unwrap_unchecked())(encoder);
                } else {
                    (((*(funcs)).commit).unwrap_unchecked())(encoder);
                }
            }
        }
    }
    if ((((!(kms).is_null()) && (!((*(kms)).funcs).is_null()))) && (((*((*(kms)).funcs)).commit).is_some())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((4 as i32)) as u32), ((b"triggering commit\n\0".as_ptr()) as *const u8));
        (((*((*(kms)).funcs)).commit).unwrap_unchecked())(kms, old_state);
    }
    if ((bridge_enable_count) == ((0 as i32))) {
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_enable\0".as_ptr()) as *const u8), (0 as i32));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(old_state)).num_connector))) { break '__kf_loop_3; }
            if (!(((!(((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).ptr; connector = __v; __v }; connector }; { let __v: *mut drm_connector_state = ((*((*(old_state)).connectors).wrapping_offset((i) as isize))).new_state; new_conn_state = __v; __v } }; new_conn_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
                let mut old_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
                let mut bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
                if (!(!((*(new_conn_state)).best_encoder).is_null())) {
                    continue '__kf_loop_3;
                }
                if (((!((*((*((*(new_conn_state)).crtc)).state)).active))) || ((!(msm_atomic_needs_modeset((*((*(new_conn_state)).crtc)).state, _msm_get_conn_state((*((*(new_conn_state)).crtc)).state)))))) {
                    continue '__kf_loop_3;
                }
                old_conn_state = drm_atomic_get_old_connector_state(((old_state) as *const drm_atomic_commit), connector);
                if _msm_seamless_for_conn(connector, old_conn_state, ((1 as i32)) != 0) {
                    continue '__kf_loop_3;
                }
                encoder = (*((*(connector)).state)).best_encoder;
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((4 as i32)) as u32), ((b"bridge enable enabling [ENCODER:%d:%s]\n\0".as_ptr()) as *const u8), ((*(encoder)).base).id, (*(encoder)).name);
                bridge = drm_bridge_chain_get_first_bridge(encoder);
                drm_atomic_bridge_chain_enable(bridge, old_state);
            }
        }
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_enable\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dma_resv_get_excl(mut new_plane_state: *mut drm_plane_state, mut msm_obj: *mut msm_gem_object) -> *mut dma_fence {
    let mut usage: u32 = 0 as u32;
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut new: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut ret: i32 = 0 as i32;
    let mut chain: *mut dma_fence_chain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_chain);
    let mut __obj_size: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        if (!(!(msm_obj).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
        }
        fence = dma_fence_get((*(new_plane_state)).fence);
        usage = (((if !(fence).is_null() { (0 as i32) } else { (1 as i32) })) as u32);
        ret = dma_resv_get_singleton((*(msm_obj)).resv, usage, (((&raw mut (new))) as *mut *mut dma_fence));
        if (ret) != 0 {
            break '__lbl_error;
        }
        if ((!(new).is_null()) && (!(fence).is_null())) {
            chain = { let mut __obj_size: u64 = size_mul((120u64), (((1 as i32)) as u64));
(({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(__obj_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(__obj_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dma_fence_chain) };
            if (!(!(chain).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            dma_fence_chain_init(chain, fence, new, (((1 as i32)) as u64));
            fence = (((&raw mut (*(chain)).base)) as *mut dma_fence);
        } else {
            if !(new).is_null() {
                fence = new;
            }
        }
    } // label: error
    dma_fence_put(fence);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence)
}

// source line 604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_atomic_prepare_fb(mut plane: *mut drm_plane, mut new_state: *mut drm_plane_state) -> i32 {
    let mut r#priv: *mut msm_drm_private = (((*((*(plane)).dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut i: i32 = 0 as i32;
    if (!(!((*(new_state)).fb).is_null())) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((((*((*((*(new_state)).fb)).format)).num_planes) as i32)))) { break '__kf_loop_1; }
            obj = msm_framebuffer_bo((*(new_state)).fb, i);
            msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
            fence = msm_dma_resv_get_excl(new_state, msm_obj);
            dma_fence_put((*(new_state)).fence);
            (*(new_state)).fence = fence;
        }
    }
    return msm_framebuffer_prepare((*(new_state)).fb, (*(kms)).aspace);
}

// source line 644
unsafe extern "C" fn complete_commit(mut c: *mut msm_commit) {
    let mut state: *mut drm_atomic_commit = (*(c)).state;
    let mut dev: *mut drm_device = (*(state)).dev;
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    drm_atomic_helper_wait_for_fences(dev, state, ((0 as i32)) != 0);
    (((*((*(kms)).funcs)).prepare_commit).unwrap_unchecked())(kms, state);
    msm_atomic_helper_commit_modeset_disables(dev, state);
    drm_atomic_helper_commit_planes(dev, state, (((1 as u64)) as u32));
    msm_atomic_helper_commit_modeset_enables(dev, state);
    msm_atomic_wait_for_commit_done(dev, state);
    drm_atomic_helper_cleanup_planes(dev, state);
    (((*((*(kms)).funcs)).complete_commit).unwrap_unchecked())(kms, state);
    drm_atomic_commit_put(state);
    commit_destroy(c);
}

// source line 686
unsafe extern "C" fn _msm_drm_commit_work_cb(mut work: *mut kthread_work) {
    let mut commit: *mut msm_commit = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_commit);
    if (!(!(work).is_null())) {
        __drm_err(((b"%s: Invalid commit work data!\n\0".as_ptr()) as *const u8), ((b"_msm_drm_commit_work_cb\0".as_ptr()) as *const u8));
        return;
    }
    commit = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_commit) };
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"complete_commit\0".as_ptr()) as *const u8), (0 as i32));
    complete_commit(commit);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"complete_commit\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 702
unsafe extern "C" fn commit_init(mut state: *mut drm_atomic_commit, mut nonblock: bool) -> *mut msm_commit {
    let mut c: *mut msm_commit = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_commit);
    if (!(!(c).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_commit);
    }
    (*(c)).dev = (*(state)).dev;
    (*(c)).state = state;
    (*(c)).nonblock = nonblock;
    {
        memset((((((&raw mut (*(c)).commit_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(c)).commit_work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(c)).commit_work)) as *mut kthread_work))).func = Some(_msm_drm_commit_work_cb);
    }
    return c;
}

// source line 720
unsafe extern "C" fn msm_atomic_commit_dispatch(mut dev: *mut drm_device, mut state: *mut drm_atomic_commit, mut commit: *mut msm_commit) {
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut old_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut new_crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut ret: i32 = ((125 as i32)).wrapping_neg();
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut nonblock: bool = (*(commit)).nonblock;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
            if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).old_state; old_crtc_state = __v; __v } }; old_crtc_state }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; new_crtc_state = __v; __v } }; new_crtc_state }; (1 as i32) }) != 0)))) {
            } else {
                if (((!((*(old_crtc_state)).active))) && ((!((*(new_crtc_state)).active)))) {
                    continue '__kf_loop_1;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(r#priv)).num_crtcs))) { break '__kf_loop_2; }
                        if ((((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((j) as isize))).crtc_id) == (((*(crtc)).base).id)) {
                            if !(((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((j) as isize))).thread).is_null() {
                                kthread_queue_work((((&raw mut ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((j) as isize))).worker)) as *mut kthread_worker), (((&raw mut (*(commit)).commit_work)) as *mut kthread_work));
                                ret = (0 as i32);
                            } else {
                                __drm_err(((b" Error for crtc_id: %d\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset((j) as isize))).crtc_id);
                                ret = ((22 as i32)).wrapping_neg();
                            }
                            break '__kf_loop_2;
                        }
                    }
                }
                if ((((j) as u32)) < ((*(r#priv)).num_crtcs)) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (ret) != 0 {
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            __drm_err(((b"failed to dispatch commit to any CRTC\n\0".as_ptr()) as *const u8));
        } else {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"empty crtc state\n\0".as_ptr()) as *const u8));
        }
        complete_commit(commit);
    } else {
        if (!(nonblock)) {
            kthread_flush_work((((&raw mut (*(commit)).commit_work)) as *mut kthread_work));
        }
    }
    if (!(nonblock)) {
        kfree(((commit) as *const core::ffi::c_void));
    }
}

// source line 801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_atomic_commit(mut dev: *mut drm_device, mut state: *mut drm_atomic_commit, mut nonblock: bool) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut c: *mut msm_commit = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_commit);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut old_plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut new_plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut obj: *mut drm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    let mut msm_obj: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut j: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wait: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut branch: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
                if (((!(!(r#priv).is_null()))) || (((((*(r#priv)).shutdown_in_progress) as i32)) != 0)) {
                    __drm_err(((b"priv is null or shutdwon is in-progress\n\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"atomic_commit\0".as_ptr()) as *const u8), (0 as i32));
                ret = drm_atomic_helper_prepare_planes(dev, state);
                if (ret) != 0 {
                    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"atomic_commit\0".as_ptr()) as *const u8), (0 as i32));
                    return ret;
                }
                c = commit_init(state, nonblock);
                if (!(!(c).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((*((*(state)).dev)).mode_config).num_crtc))) { break '__kf_loop_1; }
                        if (!(((!(((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_crtc = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).ptr; crtc = __v; __v }; crtc }; { let __v: *mut drm_crtc_state = ((*((*(state)).crtcs).wrapping_offset((i) as isize))).new_state; crtc_state = __v; __v } }; crtc_state }; (1 as i32) }) != 0)))) {
                        } else {
                            { let __lp = ((&raw mut (*(c)).crtc_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (drm_crtc_mask(((crtc) as *const drm_crtc)))); *__lp = __nv; __nv };
                        }
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((*((*(state)).dev)).mode_config).num_total_plane))) { break '__kf_loop_2; }
                        if (!(((!(((*((*(state)).planes).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_plane = ((*((*(state)).planes).wrapping_offset((i) as isize))).ptr; plane = __v; __v }; plane }; { let __v: *mut drm_plane_state = ((*((*(state)).planes).wrapping_offset((i) as isize))).old_state; old_plane_state = __v; __v } }; old_plane_state }; { let __v: *mut drm_plane_state = ((*((*(state)).planes).wrapping_offset((i) as isize))).new_state; new_plane_state = __v; __v } }; new_plane_state }; (1 as i32) }) != 0)))) {
                        } else {
                            if (((((*(new_plane_state)).fb) != ((*(old_plane_state)).fb))) && (!((*(new_plane_state)).fb).is_null())) {
                                {
                                    j = (0 as i32);
                                    let mut __kf_first_3: bool = true;
                                    '__kf_loop_3: loop {
                                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __nv }; }
                                        if !(((j) < ((((*((*((*(new_plane_state)).fb)).format)).num_planes) as i32)))) { break '__kf_loop_3; }
                                        obj = msm_framebuffer_bo((*(new_plane_state)).fb, j);
                                        msm_obj = { {
}
(((((((obj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
                                        fence = msm_dma_resv_get_excl(new_plane_state, msm_obj);
                                        dma_fence_put((*(new_plane_state)).fence);
                                        (*(new_plane_state)).fence = fence;
                                    }
                                }
                            }
                            { let __lp = ((&raw mut (*(c)).plane_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((drm_plane_index(((plane) as *const drm_plane))) as u32))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = drm_modeset_lock((((&raw mut ((*((*(state)).dev)).mode_config).connection_mutex)) as *mut drm_modeset_lock), (*(state)).acquire_ctx);
                if ((ret) == (((35 as i32)).wrapping_neg())) {
                    drm_modeset_backoff((*(state)).acquire_ctx);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                spin_lock((((&raw mut ((*(r#priv)).pending_crtcs_event).lock)) as *mut spinlock));
                ret = (if (((!(((((*(r#priv)).pending_crtcs) & ((*(c)).crtc_mask))) != 0))) && ((!(((((*(r#priv)).pending_planes) & ((*(c)).plane_mask))) != 0)))) { (0 as i32) } else { { let mut __ret: i32 = 0 as i32;
let mut __wait: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
__wait = { let mut __init: wait_queue_entry = core::mem::zeroed();
__init.private = ((get_current()) as *mut core::ffi::c_void);
__init.func = Some(autoremove_wake_function);
__init.entry.next = (((&raw mut (__wait).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (__wait).entry)) as *mut list_head);
__init };
'__kf_loop_104: loop {
    '__kf_dw_104: {
        __ret = do_wait_intr((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wait))) as *mut wait_queue_entry));
        if (__ret) != 0 {
            break '__kf_loop_104;
        }
    }
    if !((!((((!(((((*(r#priv)).pending_crtcs) & ((*(c)).crtc_mask))) != 0))) && ((!(((((*(r#priv)).pending_planes) & ((*(c)).plane_mask))) != 0))))))) { break '__kf_loop_104; }
}
__remove_wait_queue((((&raw mut (*(r#priv)).pending_crtcs_event)) as *mut wait_queue_head), (((&raw mut (__wait))) as *mut wait_queue_entry));
{
    {
    }
    {
        if ({ let mut branch: bool = arch_static_branch((((&raw mut (*((((&raw mut (__tracepoint_sched_set_state_tp).key)) as *mut static_key_false))).key)) as *mut static_key), ((0 as i32)) != 0);
((core::hint::unlikely(branch)) as i64) }) != 0 {
            __trace_set_current_state((0 as i32));
        }
    }
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((&raw mut (*(get_current())).__state)) as *mut u32)) as *mut u32)) as *mut u32, (0 as u32));
        }
    }
}
__ret } });
                if ((ret) == ((0 as i32))) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"start: %08x\n\0".as_ptr()) as *const u8), (*(c)).crtc_mask);
                    { let __lp = ((&raw mut (*(r#priv)).pending_crtcs)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(c)).crtc_mask)); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(r#priv)).pending_planes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(c)).plane_mask)); *__lp = __nv; __nv };
                }
                spin_unlock((((&raw mut ((*(r#priv)).pending_crtcs_event).lock)) as *mut spinlock));
                if (ret) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                { let mut __ret_warn_on: i32 = (((!((!(((drm_atomic_helper_swap_state(state, ((0 as i32)) != 0)) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_atomic_3();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                if ((((((!(r#priv).is_null()) && (!((*(r#priv)).kms).is_null()))) && (!((*((*(r#priv)).kms)).funcs).is_null()))) && (((*((*((*(r#priv)).kms)).funcs)).prepare_fence).is_some())) {
                    (((*((*((*(r#priv)).kms)).funcs)).prepare_fence).unwrap_unchecked())((*(r#priv)).kms, state);
                }
                drm_atomic_commit_get(state);
                msm_atomic_commit_dispatch(dev, state, c);
                trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"atomic_commit\0".as_ptr()) as *const u8), (0 as i32));
                return (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: err_free
            2 => {
                kfree(((c) as *const core::ffi::c_void));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: error
            3 => {
                drm_atomic_helper_cleanup_planes(dev, state);
                trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"atomic_commit\0".as_ptr()) as *const u8), (0 as i32));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_atomic_state_alloc(mut dev: *mut drm_device) -> *mut drm_atomic_commit {
    let mut state: *mut msm_kms_state = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_kms_state);
    if (((!(!(state).is_null()))) || (((drm_atomic_commit_init(dev, (((&raw mut (*(state)).base)) as *mut drm_atomic_commit))) < ((0 as i32))))) {
        kfree(((state) as *const core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit);
    }
    return (((&raw mut (*(state)).base)) as *mut drm_atomic_commit);
}

// source line 956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_atomic_state_clear(mut s: *mut drm_atomic_commit) {
    let mut state: *mut msm_kms_state = { {
}
(((((((s) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_kms_state) };
    drm_atomic_commit_default_clear((((&raw mut (*(state)).base)) as *mut drm_atomic_commit));
    kfree((((*(state)).state) as *const core::ffi::c_void));
    (*(state)).state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 965
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_atomic_state_free(mut state: *mut drm_atomic_commit) {
    kfree((((*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_kms_state) })).state) as *const core::ffi::c_void));
    drm_atomic_commit_default_release(state);
    kfree(((state) as *const core::ffi::c_void));
}

// source line 972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_atomic_commit_tail(mut state: *mut drm_atomic_commit) {
    let mut dev: *mut drm_device = (*(state)).dev;
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    (((*((*(kms)).funcs)).prepare_commit).unwrap_unchecked())(kms, state);
    drm_atomic_helper_commit_modeset_disables(dev, state);
    drm_atomic_helper_commit_planes(dev, state, (0 as u32));
    drm_atomic_helper_commit_modeset_enables(dev, state);
    if ((*((*(kms)).funcs)).commit).is_some() {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((4 as i32)) as u32), ((b"triggering commit\n\0".as_ptr()) as *const u8));
        (((*((*(kms)).funcs)).commit).unwrap_unchecked())(kms, state);
    }
    if (!(drm_atomic_commit::__bf_get_legacy_cursor_update(((state) as *const drm_atomic_commit)))) {
        msm_atomic_wait_for_commit_done(dev, state);
    }
    (((*((*(kms)).funcs)).complete_commit).unwrap_unchecked())(kms, state);
    drm_atomic_helper_wait_for_vblanks(dev, state);
    drm_atomic_helper_commit_hw_done(state);
    drm_atomic_helper_cleanup_planes(dev, state);
}

